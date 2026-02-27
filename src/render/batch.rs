use gl::types::*;
use crate::math::color::Color;
use crate::math::math::Vec2;
// use crate::render::texture::TextureId;

/// Один спрайт в батче — всё что нужно для одного quad'а
#[derive(Clone, Copy, Debug)]
pub struct SpriteInstance {
    pub pos:      Vec2,         // центр в мировых координатах
    pub size:     Vec2,         // ширина и высота
    pub rotation: f32,          // угол в радианах
    pub color:    [f32; 4],     // RGBA 0.0–1.0
    pub uv_min:   Vec2,         // UV левый нижний угол (для атласа)
    pub uv_max:   Vec2,         // UV правый верхний угол
    pub texture:  GLuint,       // GL texture id (0 = белая)
    pub z_order:  i32,          // слой (сортировка)
}

impl SpriteInstance {
    /// Простой цветной прямоугольник без текстуры
    pub fn rect(pos: Vec2, size: Vec2, color: Color) -> Self {
        Self {
            pos, size,
            rotation: 0.0,
            color:    color.to_f32(),
            uv_min:   Vec2::ZERO,
            uv_max:   Vec2::new(1.0, 1.0),
            texture:  0,
            z_order:  0,
        }
    }

    /// Спрайт с текстурой
    pub fn sprite(pos: Vec2, size: Vec2, texture: GLuint) -> Self {
        Self {
            pos, size,
            rotation: 0.0,
            color:    [1.0, 1.0, 1.0, 1.0],
            uv_min:   Vec2::ZERO,
            uv_max:   Vec2::new(1.0, 1.0),
            texture,
            z_order:  0,
        }
    }

    pub fn with_rotation(mut self, angle: f32) -> Self { self.rotation = angle; self }
    pub fn with_color(mut self, color: Color) -> Self { self.color = color.to_f32(); self }
    pub fn with_z(mut self, z: i32) -> Self { self.z_order = z; self }
    pub fn with_alpha(mut self, a: f32) -> Self { self.color[3] = a; self }
    pub fn with_uv(mut self, uv_min: Vec2, uv_max: Vec2) -> Self {
        self.uv_min = uv_min;
        self.uv_max = uv_max;
        self
    }
}

// ─── SpriteBatch — буфер спрайтов за кадр ────────────────────────────────

/// Принимает спрайты, группирует по текстуре, отправляет на GPU одним вызовом на группу
pub struct SpriteBatch {
    sprites: Vec<SpriteInstance>,
    // GPU буферы
    vao:     GLuint,
    vbo:     GLuint,
    ebo:     GLuint,
    // Максимальный размер батча
    max_sprites: usize,
}

/// Вершина в VBO: pos(2) + uv(2) + color(4) = 8 float
#[repr(C)]
struct Vertex {
    pos:   [f32; 2],
    uv:    [f32; 2],
    color: [f32; 4],
}

impl SpriteBatch {
    pub fn new(max_sprites: usize) -> Self {
        let (vao, vbo, ebo) = unsafe { setup_buffers(max_sprites) };
        Self {
            sprites: Vec::with_capacity(max_sprites),
            vao, vbo, ebo,
            max_sprites,
        }
    }

    /// Добавить спрайт в батч (вызывать в render-системах)
    pub fn push(&mut self, sprite: SpriteInstance) {
        if self.sprites.len() < self.max_sprites {
            self.sprites.push(sprite);
        }
    }

    /// Удобный метод: добавить прямоугольник
    pub fn draw_rect(&mut self, pos: Vec2, size: Vec2, color: Color) {
        self.push(SpriteInstance::rect(pos, size, color));
    }

    /// Удобный метод: добавить спрайт с текстурой
    pub fn draw_sprite(&mut self, pos: Vec2, size: Vec2, texture: GLuint, color: Color) {
        let mut s = SpriteInstance::sprite(pos, size, texture);
        s.color = color.to_f32();
        self.push(s);
    }

    /// Очистить батч (в начале кадра)
    pub fn clear(&mut self) {
        self.sprites.clear();
    }

    /// Сколько спрайтов в батче этот кадр
    pub fn count(&self) -> usize { self.sprites.len() }

    /// Отправить всё на GPU
    /// Вызывать после того как все спрайты добавлены
    pub fn flush(&mut self, white_texture: GLuint) {
        if self.sprites.is_empty() { return; }

        // Сортировка по z_order, потом по texture (минимизируем смену текстуры)
        self.sprites.sort_unstable_by(|a, b| {
            a.z_order.cmp(&b.z_order).then(a.texture.cmp(&b.texture))
        });

        // Строим вершины для каждого спрайта
        let mut vertices: Vec<Vertex> = Vec::with_capacity(self.sprites.len() * 4);
        let mut indices:  Vec<u32>    = Vec::with_capacity(self.sprites.len() * 6);

        let mut current_tex = u32::MAX;
        let mut draw_calls: Vec<(GLuint, usize, usize)> = Vec::new(); // (tex, start_idx, count)
        let mut draw_start = 0usize;

        for (i, s) in self.sprites.iter().enumerate() {
            let tex = if s.texture == 0 { white_texture } else { s.texture };

            // Новая текстура = новый draw call
            if tex != current_tex {
                if i > 0 {
                    draw_calls.push((current_tex, draw_start, i - draw_start));
                }
                current_tex = tex;
                draw_start = i;
            }

            // Четыре вершины квада
            let hw = s.size.x / 2.0;
            let hh = s.size.y / 2.0;

            // Локальные позиции вершин (без трансформации)
            let corners = [
                Vec2::new(-hw, -hh), // bottom-left
                Vec2::new( hw, -hh), // bottom-right
                Vec2::new( hw,  hh), // top-right
                Vec2::new(-hw,  hh), // top-left
            ];
            let uvs = [
                Vec2::new(s.uv_min.x, s.uv_max.y),
                Vec2::new(s.uv_max.x, s.uv_max.y),
                Vec2::new(s.uv_max.x, s.uv_min.y),
                Vec2::new(s.uv_min.x, s.uv_min.y),
            ];

            let c = s.rotation.cos();
            let sn = s.rotation.sin();

            let base = vertices.len() as u32;
            for (corner, uv) in corners.iter().zip(uvs.iter()) {
                let rotated = Vec2::new(
                    corner.x * c - corner.y * sn,
                    corner.x * sn + corner.y * c,
                );
                vertices.push(Vertex {
                    pos:   [s.pos.x + rotated.x, s.pos.y + rotated.y],
                    uv:    [uv.x, uv.y],
                    color: s.color,
                });
            }

            // Два треугольника на квад
            indices.extend_from_slice(&[
                base, base+1, base+2,
                base, base+2, base+3,
            ]);
        }

        // Последний батч
        if draw_start < self.sprites.len() {
            draw_calls.push((current_tex, draw_start, self.sprites.len() - draw_start));
        }

        // Загружаем данные в GPU
        unsafe {
            gl::BindVertexArray(self.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
            gl::BufferSubData(
                gl::ARRAY_BUFFER,
                0,
                (vertices.len() * std::mem::size_of::<Vertex>()) as isize,
                vertices.as_ptr() as *const _,
            );
            gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, self.ebo);
            gl::BufferSubData(
                gl::ELEMENT_ARRAY_BUFFER,
                0,
                (indices.len() * std::mem::size_of::<u32>()) as isize,
                indices.as_ptr() as *const _,
            );
        }

        // Draw calls — один на каждую текстуру
        unsafe {
            for (tex, start, count) in &draw_calls {
                gl::BindTexture(gl::TEXTURE_2D, *tex);
                gl::DrawElements(
                    gl::TRIANGLES,
                    (*count * 6) as GLint,
                    gl::UNSIGNED_INT,
                    (*start * 6 * std::mem::size_of::<u32>()) as *const _,
                );
            }
            gl::BindVertexArray(0);
        }
    }
}

impl Drop for SpriteBatch {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &self.vao);
            gl::DeleteBuffers(1, &self.vbo);
            gl::DeleteBuffers(1, &self.ebo);
        }
    }
}

unsafe fn setup_buffers(max_sprites: usize) -> (GLuint, GLuint, GLuint) {
    let mut vao = 0u32;
    let mut vbo = 0u32;
    let mut ebo = 0u32;

    gl::GenVertexArrays(1, &mut vao);
    gl::GenBuffers(1, &mut vbo);
    gl::GenBuffers(1, &mut ebo);

    gl::BindVertexArray(vao);

    // VBO: 4 вершины на спрайт
    gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
    gl::BufferData(
        gl::ARRAY_BUFFER,
        (max_sprites * 4 * std::mem::size_of::<Vertex>()) as isize,
        std::ptr::null(),
        gl::DYNAMIC_DRAW,
    );

    // EBO: 6 индексов на спрайт (2 треугольника)
    gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, ebo);
    gl::BufferData(
        gl::ELEMENT_ARRAY_BUFFER,
        (max_sprites * 6 * std::mem::size_of::<u32>()) as isize,
        std::ptr::null(),
        gl::DYNAMIC_DRAW,
    );

    let stride = std::mem::size_of::<Vertex>() as GLint;

    // layout(location=0) vec2 a_pos
    gl::EnableVertexAttribArray(0);
    gl::VertexAttribPointer(0, 2, gl::FLOAT, gl::FALSE, stride, 0 as *const _);

    // layout(location=1) vec2 a_uv
    gl::EnableVertexAttribArray(1);
    gl::VertexAttribPointer(1, 2, gl::FLOAT, gl::FALSE, stride, (2 * 4) as *const _);

    // layout(location=2) vec4 a_color
    gl::EnableVertexAttribArray(2);
    gl::VertexAttribPointer(2, 4, gl::FLOAT, gl::FALSE, stride, (4 * 4) as *const _);

    gl::BindVertexArray(0);

    (vao, vbo, ebo)
}
