use std::time::Instant;
use std::num::NonZeroU32;

use winit::{
    event::{Event, WindowEvent, KeyEvent, ElementState},
    event_loop::{EventLoop, ControlFlow},
    window::WindowBuilder,
    keyboard::PhysicalKey,
};
use glutin::{
    context::ContextAttributesBuilder,
    config::ConfigTemplateBuilder,
    display::GetGlDisplay,
    prelude::*,
    surface::{SurfaceAttributesBuilder, WindowSurface},
};
use glutin_winit::DisplayBuilder;
use raw_window_handle::HasRawWindowHandle;

// ─── Исправленные пути под твою структуру папок ───────────────────────────
use crate::input::input::Input;
use crate::render::renderer::Renderer;
use crate::kernel::world::World;
use crate::kernel::events::EventBus;

// ─── Context — передаётся в каждую систему ────────────────────────────────

pub struct Context<'a> {
    pub world:    &'a mut World,
    pub input:    &'a Input,
    pub renderer: &'a mut Renderer,
    pub events:   &'a mut EventBus,
    pub dt:       f32,
    pub time:     f32,
}

pub type System = fn(&mut Context);

// ─── Конфигурация окна ────────────────────────────────────────────────────

pub struct AppConfig {
    pub width:  u32,
    pub height: u32,
    pub title:  String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self { width: 800, height: 600, title: "micro_engine".into() }
    }
}

// ─── App — builder + game loop ────────────────────────────────────────────

pub struct App {
    config:  AppConfig,
    startup: Vec<System>,
    update:  Vec<System>,
    render:  Vec<System>,
    world:   World,
    events:  EventBus,
}

impl App {
    pub fn new() -> Self {
        Self {
            config:  AppConfig::default(),
            startup: Vec::new(),
            update:  Vec::new(),
            render:  Vec::new(),
            world:   World::new(),
            events:  EventBus::new(),
        }
    }

    pub fn window(mut self, width: u32, height: u32, title: &str) -> Self {
        self.config.width  = width;
        self.config.height = height;
        self.config.title  = title.into();
        self
    }

    /// target_fps игнорируется — winit сам управляет скоростью через Poll
    pub fn target_fps(self, _fps: usize) -> Self { self }

    pub fn add_startup_system(mut self, s: System) -> Self { self.startup.push(s); self }
    pub fn add_system       (mut self, s: System) -> Self { self.update.push(s);  self }
    pub fn add_render_system(mut self, s: System) -> Self { self.render.push(s);  self }

    pub fn run(mut self) {
        // ── Event loop ────────────────────────────────────────────────────
        let event_loop = EventLoop::new().expect("Failed to create event loop");

        let window_builder = WindowBuilder::new()
            .with_title(&self.config.title)
            .with_inner_size(winit::dpi::PhysicalSize::new(
                self.config.width,
                self.config.height,
            ))
            .with_resizable(false);

        // ── OpenGL конфигурация ───────────────────────────────────────────
        let template        = ConfigTemplateBuilder::new().with_alpha_size(8);
        let display_builder = DisplayBuilder::new().with_window_builder(Some(window_builder));

        let (window, gl_config) = display_builder
            .build(&event_loop, template, |mut configs| {
                configs.next().expect("No suitable OpenGL config found")
            })
            .expect("Failed to build display");

        let window     = window.expect("Window creation failed");
        let raw_handle = unsafe { window.raw_window_handle() };
        let gl_display = gl_config.display();

        // ── OpenGL контекст ───────────────────────────────────────────────
        let context_attrs = ContextAttributesBuilder::new()
            .with_context_api(glutin::context::ContextApi::OpenGl(Some(
                glutin::context::Version::new(3, 3),
            )))
            .build(Some(raw_handle));

        let gl_context = unsafe {
            gl_display
                .create_context(&gl_config, &context_attrs)
                .expect("Failed to create OpenGL context")
        };

        let surface_attrs = window
            .build_surface_attributes(SurfaceAttributesBuilder::<WindowSurface>::new());

        let gl_surface = unsafe {
            gl_display
                .create_window_surface(&gl_config, &surface_attrs)
                .expect("Failed to create window surface")
        };

        let gl_context = gl_context
            .make_current(&gl_surface)
            .expect("Failed to make OpenGL context current");

        // ── Загрузка OpenGL функций ───────────────────────────────────────
        gl::load_with(|s| {
            gl_display.get_proc_address(
                std::ffi::CString::new(s).unwrap().as_c_str(),
            ) as *const _
        });

        // ── Инициализация движка ──────────────────────────────────────────
        let w = self.config.width  as usize;
        let h = self.config.height as usize;

        let mut renderer = Renderer::new(w, h);
        let mut input    = Input::new();
        let start        = Instant::now();
        let mut last     = Instant::now();

        // Startup-системы (один раз)
        {
            let mut ctx = Context {
                world:    &mut self.world,
                input:    &input,
                renderer: &mut renderer,
                events:   &mut self.events,
                dt: 0.0, time: 0.0,
            };
            for s in &self.startup { s(&mut ctx); }
        }

        // Переносим данные в замыкание event loop
        let update_systems = self.update;
        let render_systems = self.render;
        let mut world      = self.world;
        let mut events     = self.events;

        // ── Главный цикл ──────────────────────────────────────────────────
        event_loop.run(move |event, elwt| {
            elwt.set_control_flow(ControlFlow::Poll);

            match event {
                // Закрытие окна
                Event::WindowEvent {
                    event: WindowEvent::CloseRequested, ..
                } => {
                    elwt.exit();
                }

                // Клавиатура
                Event::WindowEvent {
                    event: WindowEvent::KeyboardInput {
                        event: KeyEvent { physical_key, state, .. }, ..
                    }, ..
                } => {
                    if let PhysicalKey::Code(key_code) = physical_key {
                        input.handle_key(key_code, state == ElementState::Pressed);
                        if key_code == winit::keyboard::KeyCode::Escape
                            && state == ElementState::Pressed
                        {
                            elwt.exit();
                        }
                    }
                }

                // Ресайз окна
                Event::WindowEvent {
                    event: WindowEvent::Resized(size), ..
                } => {
                    renderer.resize(size.width as usize, size.height as usize);
                    let _ = gl_surface.resize(
                        &gl_context,
                        NonZeroU32::new(size.width) .unwrap_or(NonZeroU32::new(1).unwrap()),
                        NonZeroU32::new(size.height).unwrap_or(NonZeroU32::new(1).unwrap()),
                    );
                }

                // Кадр — нет событий в очереди, можно рисовать
                Event::AboutToWait => {
                    let now  = Instant::now();
                    let dt   = now.duration_since(last).as_secs_f32().min(0.05);
                    last     = now;
                    let time = start.elapsed().as_secs_f32();

                    // Сбрасываем just_pressed / just_released
                    input.end_frame();

                    // Update-системы
                    {
                        let mut ctx = Context {
                            world: &mut world, input: &input,
                            renderer: &mut renderer, events: &mut events,
                            dt, time,
                        };
                        for s in &update_systems { s(&mut ctx); }
                    }

                    world.flush_despawn();
                    events.flush();

                    // Render-системы (заполняют SpriteBatch)
                    {
                        let mut ctx = Context {
                            world: &mut world, input: &input,
                            renderer: &mut renderer, events: &mut events,
                            dt, time,
                        };
                        for s in &render_systems { s(&mut ctx); }
                    }

                    // GPU: отправляем батч → swap buffers
                    renderer.present();
                    gl_surface.swap_buffers(&gl_context).expect("swap_buffers failed");

                    window.request_redraw();
                }

                _ => {}
            }
        }).expect("Event loop error");
    }
}