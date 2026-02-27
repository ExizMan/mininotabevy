use gl::types::*;

use crate::math::math::Vec2;
use crate::math::color::Color;
use crate::render::shader::{ShaderProgram, SPRITE_VERT, SPRITE_FRAG};
use crate::render::texture::TextureCache;
use crate::render::batch::{SpriteBatch, SpriteInstance};

/// Ортографическая матрица проекции (column-major для OpenGL)
fn ortho(left: f32, right: f32, bottom: f32, top: f32) -> [f32; 16] {
    let tx = -(right + left) / (right - left);
    let ty = -(top + bottom) / (top - bottom);
    [
        2.0/(right-left), 0.0,              0.0, 0.0,
        0.0,              2.0/(top-bottom), 0.0, 0.0,
        0.0,              0.0,             -1.0, 0.0,
        tx,               ty,               0.0, 1.0,
    ]
}

pub struct Renderer {
    pub width:  usize,
    pub height: usize,
    shader:        ShaderProgram,
    batch:         SpriteBatch,
    pub textures:  TextureCache,
    camera_offset: Vec2,
    clear_color:   Color,
}

impl Renderer {
    pub fn new(width: usize, height: usize) -> Self {
        let shader = ShaderProgram::from_source(SPRITE_VERT, SPRITE_FRAG)
            .expect("Failed to compile sprite shader");
        let batch    = SpriteBatch::new(65536);
        let textures = TextureCache::new();
        unsafe {
            gl::Enable(gl::BLEND);
            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
            gl::Viewport(0, 0, width as GLint, height as GLint);
        }
        Self { width, height, shader, batch, textures, camera_offset: Vec2::ZERO, clear_color: Color::BLACK }
    }

    pub fn set_camera(&mut self, offset: Vec2) { self.camera_offset = offset; }
    pub fn set_clear_color(&mut self, color: Color) { self.clear_color = color; }

    pub fn clear(&mut self) {
        let c = self.clear_color;
        unsafe {
            gl::ClearColor(c.r as f32/255.0, c.g as f32/255.0, c.b as f32/255.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
        }
        self.batch.clear();
    }

    pub fn present(&mut self) {
        let ox = self.camera_offset.x;
        let oy = self.camera_offset.y;
        let w  = self.width  as f32;
        let h  = self.height as f32;
        let projection = ortho(ox, ox + w, oy + h, oy);

        self.shader.bind();
        self.shader.set_mat4("u_projection", &projection);
        self.shader.set_int("u_texture", 0);
        self.shader.set_float("u_use_texture", 0.0);
        unsafe { gl::ActiveTexture(gl::TEXTURE0); }

        let white = self.textures.white_id();
        self.batch.flush(white);
    }

    pub fn draw_rect(&mut self, pos: Vec2, size: Vec2, color: Color) {
        self.batch.push(SpriteInstance::rect(pos, size, color));
    }

    pub fn draw_rect_rotated(&mut self, pos: Vec2, size: Vec2, rotation: f32, color: Color) {
        self.batch.push(SpriteInstance::rect(pos, size, color).with_rotation(rotation));
    }

    pub fn draw_sprite(&mut self, pos: Vec2, size: Vec2, texture_id: GLuint, tint: Color) {
        self.batch.push(SpriteInstance::sprite(pos, size, texture_id).with_color(tint));
    }

    pub fn draw_sprite_ex(&mut self, pos: Vec2, size: Vec2, texture: GLuint,
        tint: Color, rotation: f32, alpha: f32, z: i32) {
        self.batch.push(
            SpriteInstance::sprite(pos, size, texture)
                .with_color(tint).with_rotation(rotation).with_alpha(alpha).with_z(z)
        );
    }

    pub fn draw_atlas_sprite(&mut self, pos: Vec2, size: Vec2, texture: GLuint,
        atlas_w: u32, atlas_h: u32, src_x: u32, src_y: u32, src_w: u32, src_h: u32) {
        let aw = atlas_w as f32;
        let ah = atlas_h as f32;
        let uv_min = Vec2::new(src_x as f32 / aw, src_y as f32 / ah);
        let uv_max = Vec2::new((src_x+src_w) as f32 / aw, (src_y+src_h) as f32 / ah);
        self.batch.push(SpriteInstance::sprite(pos, size, texture).with_uv(uv_min, uv_max));
    }

    pub fn draw_line(&mut self, from: Vec2, to: Vec2, thickness: f32, color: Color) {
        let dx = to.x - from.x;
        let dy = to.y - from.y;
        let len = (dx*dx + dy*dy).sqrt();
        if len < 0.001 { return; }
        let angle  = dy.atan2(dx);
        let center = Vec2::new((from.x+to.x)/2.0, (from.y+to.y)/2.0);
        self.batch.push(SpriteInstance::rect(center, Vec2::new(len, thickness), color).with_rotation(angle));
    }

    pub fn draw_circle_filled(&mut self, center: Vec2, radius: f32, color: Color) {
        self.draw_rect(center, Vec2::splat(radius * 2.0), color);
    }

    pub fn draw_rect_outline(&mut self, pos: Vec2, size: Vec2, color: Color, thickness: f32) {
        let hw = size.x / 2.0;
        let hh = size.y / 2.0;
        self.draw_rect(Vec2::new(pos.x,      pos.y - hh), Vec2::new(size.x, thickness), color);
        self.draw_rect(Vec2::new(pos.x,      pos.y + hh), Vec2::new(size.x, thickness), color);
        self.draw_rect(Vec2::new(pos.x - hw, pos.y),      Vec2::new(thickness, size.y), color);
        self.draw_rect(Vec2::new(pos.x + hw, pos.y),      Vec2::new(thickness, size.y), color);
    }

    pub fn draw_text(&mut self, text: &str, pos: Vec2, scale: f32, color: Color) {
        let char_w = 6.0 * scale;
        let mut x = pos.x;
        for ch in text.chars() {
            if ch == ' ' { x += char_w; continue; }
            if let Some(bitmap) = char_bitmap(ch) {
                for (row, &bits) in bitmap.iter().enumerate() {
                    for col in 0..5usize {
                        if bits & (1 << (4 - col)) != 0 {
                            let px = x + col as f32 * scale + scale / 2.0;
                            let py = pos.y + row as f32 * scale + scale / 2.0;
                            self.draw_rect(Vec2::new(px, py), Vec2::splat(scale), color);
                        }
                    }
                }
            }
            x += char_w;
        }
    }

    pub fn draw_number(&mut self, n: u32, pos: Vec2, scale: f32, color: Color) {
        self.draw_text(&n.to_string(), pos, scale, color);
    }

    pub fn load_texture(&mut self, path: &str) -> Result<GLuint, String> {
        self.textures.load(path).map(|info| info.id.0)
    }

    pub fn sprite_count(&self) -> usize { self.batch.count() }

    pub fn resize(&mut self, width: usize, height: usize) {
        self.width  = width;
        self.height = height;
        unsafe { gl::Viewport(0, 0, width as GLint, height as GLint); }
    }
}

fn char_bitmap(ch: char) -> Option<[u8; 7]> {
    let c = ch.to_ascii_uppercase();
    Some(match c {
        '0'..='9' => {
            const D: [[u8;7];10] = [
                [0b01110,0b10001,0b10001,0b10001,0b10001,0b10001,0b01110],
                [0b00100,0b01100,0b00100,0b00100,0b00100,0b00100,0b01110],
                [0b01110,0b10001,0b00001,0b00110,0b01000,0b10000,0b11111],
                [0b01110,0b10001,0b00001,0b00110,0b00001,0b10001,0b01110],
                [0b00010,0b00110,0b01010,0b10010,0b11111,0b00010,0b00010],
                [0b11111,0b10000,0b11110,0b00001,0b00001,0b10001,0b01110],
                [0b00110,0b01000,0b10000,0b11110,0b10001,0b10001,0b01110],
                [0b11111,0b00001,0b00010,0b00100,0b01000,0b01000,0b01000],
                [0b01110,0b10001,0b10001,0b01110,0b10001,0b10001,0b01110],
                [0b01110,0b10001,0b10001,0b01111,0b00001,0b00010,0b01100],
            ];
            D[(c as u8 - b'0') as usize]
        }
        'A' => [0b01110,0b10001,0b10001,0b11111,0b10001,0b10001,0b10001],
        'B' => [0b11110,0b10001,0b10001,0b11110,0b10001,0b10001,0b11110],
        'C' => [0b01110,0b10001,0b10000,0b10000,0b10000,0b10001,0b01110],
        'D' => [0b11100,0b10010,0b10001,0b10001,0b10001,0b10010,0b11100],
        'E' => [0b11111,0b10000,0b10000,0b11110,0b10000,0b10000,0b11111],
        'F' => [0b11111,0b10000,0b10000,0b11110,0b10000,0b10000,0b10000],
        'G' => [0b01110,0b10001,0b10000,0b10111,0b10001,0b10001,0b01110],
        'H' => [0b10001,0b10001,0b10001,0b11111,0b10001,0b10001,0b10001],
        'I' => [0b01110,0b00100,0b00100,0b00100,0b00100,0b00100,0b01110],
        'J' => [0b00001,0b00001,0b00001,0b00001,0b00001,0b10001,0b01110],
        'K' => [0b10001,0b10010,0b10100,0b11000,0b10100,0b10010,0b10001],
        'L' => [0b10000,0b10000,0b10000,0b10000,0b10000,0b10000,0b11111],
        'M' => [0b10001,0b11011,0b10101,0b10001,0b10001,0b10001,0b10001],
        'N' => [0b10001,0b11001,0b10101,0b10011,0b10001,0b10001,0b10001],
        'O' => [0b01110,0b10001,0b10001,0b10001,0b10001,0b10001,0b01110],
        'P' => [0b11110,0b10001,0b10001,0b11110,0b10000,0b10000,0b10000],
        'R' => [0b11110,0b10001,0b10001,0b11110,0b10100,0b10010,0b10001],
        'S' => [0b01111,0b10000,0b10000,0b01110,0b00001,0b00001,0b11110],
        'T' => [0b11111,0b00100,0b00100,0b00100,0b00100,0b00100,0b00100],
        'U' => [0b10001,0b10001,0b10001,0b10001,0b10001,0b10001,0b01110],
        'V' => [0b10001,0b10001,0b10001,0b10001,0b10001,0b01010,0b00100],
        'W' => [0b10001,0b10001,0b10001,0b10101,0b10101,0b11011,0b10001],
        'X' => [0b10001,0b01010,0b00100,0b00100,0b00100,0b01010,0b10001],
        'Y' => [0b10001,0b10001,0b01010,0b00100,0b00100,0b00100,0b00100],
        'Z' => [0b11111,0b00001,0b00010,0b00100,0b01000,0b10000,0b11111],
        ':' => [0b00000,0b00100,0b00100,0b00000,0b00100,0b00100,0b00000],
        '!' => [0b00100,0b00100,0b00100,0b00100,0b00000,0b00000,0b00100],
        '-' => [0b00000,0b00000,0b00000,0b11111,0b00000,0b00000,0b00000],
        '.' => [0b00000,0b00000,0b00000,0b00000,0b00000,0b00000,0b00100],
        '/' => [0b00001,0b00010,0b00100,0b00100,0b01000,0b10000,0b00000],
        _    => return None,
    })
}
