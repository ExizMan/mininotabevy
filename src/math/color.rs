/// RGB цвет (0–255)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const WHITE:  Color = Color { r: 255, g: 255, b: 255 };
    pub const BLACK:  Color = Color { r: 0,   g: 0,   b: 0   };
    pub const RED:    Color = Color { r: 220, g: 50,  b: 50  };
    pub const GREEN:  Color = Color { r: 50,  g: 220, b: 80  };
    pub const BLUE:   Color = Color { r: 60,  g: 140, b: 255 };
    pub const YELLOW: Color = Color { r: 255, g: 220, b: 50  };
    pub const GRAY:   Color = Color { r: 100, g: 100, b: 100 };

    pub fn rgb(r: u8, g: u8, b: u8) -> Self { Self { r, g, b } }

    /// Упаковать в u32 (legacy)
    pub fn to_u32(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    /// [r, g, b, a] как f32 0.0–1.0 — нужно для OpenGL
    pub fn to_f32(self) -> [f32; 4] {
        [self.r as f32 / 255.0, self.g as f32 / 255.0, self.b as f32 / 255.0, 1.0]
    }

    /// То же, но с произвольной альфой
    pub fn to_f32_alpha(self, alpha: f32) -> [f32; 4] {
        [self.r as f32 / 255.0, self.g as f32 / 255.0, self.b as f32 / 255.0, alpha]
    }
}