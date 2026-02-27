use crate::math::math::Vec2;
use crate::math::color::Color;

/// Позиция + масштаб (центр объекта в экранных координатах)
#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub pos:   Vec2,
    pub size:  Vec2,
}

impl Transform {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { pos: Vec2::new(x, y), size: Vec2::new(w, h) }
    }

    pub fn left(&self)   -> f32 { self.pos.x - self.size.x / 2.0 }
    pub fn right(&self)  -> f32 { self.pos.x + self.size.x / 2.0 }
    pub fn top(&self)    -> f32 { self.pos.y - self.size.y / 2.0 }
    pub fn bottom(&self) -> f32 { self.pos.y + self.size.y / 2.0 }
}

/// Скорость объекта (пикселей/сек)
#[derive(Debug, Clone, Copy, Default)]
pub struct Velocity {
    pub x: f32,
    pub y: f32,
}

impl Velocity {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }

    pub fn as_vec2(&self) -> Vec2 { Vec2::new(self.x, self.y) }

    pub fn speed(&self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    /// Сохранить направление, установить новую скорость
    pub fn set_speed(&mut self, speed: f32) {
        let s = self.speed();
        if s > 0.0 { self.x = self.x / s * speed; self.y = self.y / s * speed; }
    }
}

/// Внешний вид — цвет прямоугольника
#[derive(Debug, Clone, Copy)]
pub struct Sprite {
    pub color: Color,
}

impl Sprite {
    pub fn new(color: Color) -> Self { Self { color } }
}

// ── Маркеры-теги ──────────────────────────────────────────────────────────

/// Управляется игроком
#[derive(Debug, Clone, Copy)]
pub struct Player;

/// Управляется ИИ
#[derive(Debug, Clone, Copy)]
pub struct AiPaddle;

/// Мяч
#[derive(Debug, Clone, Copy)]
pub struct Ball;
