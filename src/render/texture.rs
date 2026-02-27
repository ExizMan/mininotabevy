use gl::types::*;
use std::collections::HashMap;
use std::path::Path;

/// OpenGL текстура
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureId(pub GLuint);

impl TextureId {
    /// "Белая" текстура 1×1 — используется для рисования цветных примитивов
    pub fn white() -> Self { TextureId(0) }
}

/// Метаданные текстуры
#[derive(Debug, Clone, Copy)]
pub struct TextureInfo {
    pub id:     TextureId,
    pub width:  u32,
    pub height: u32,
}

/// Кэш текстур — загружает каждый файл один раз
pub struct TextureCache {
    textures: HashMap<String, TextureInfo>,
    white:    GLuint,  // 1×1 белая текстура
}

impl TextureCache {
    pub fn new() -> Self {
        let white = create_white_texture();
        Self {
            textures: HashMap::new(),
            white,
        }
    }

    /// Загрузить текстуру из PNG/JPEG файла. Возвращает её id.
    pub fn load(&mut self, path: &str) -> Result<TextureInfo, String> {
        if let Some(&info) = self.textures.get(path) {
            return Ok(info);
        }

        let info = load_texture_from_file(path)?;
        self.textures.insert(path.to_string(), info);
        Ok(info)
    }

    /// Загрузить текстуру из сырых RGBA байт (например для процедурных атласов)
    pub fn load_from_bytes(
        &mut self,
        key:    &str,
        data:   &[u8],
        width:  u32,
        height: u32,
    ) -> TextureInfo {
        if let Some(&info) = self.textures.get(key) {
            return info;
        }
        let info = upload_rgba(data, width, height);
        self.textures.insert(key.to_string(), info);
        info
    }

    /// id белой текстуры (для цветных прямоугольников без картинки)
    pub fn white_id(&self) -> GLuint { self.white }

    /// Получить инфо по ключу (если уже загружено)
    pub fn get(&self, path: &str) -> Option<TextureInfo> {
        self.textures.get(path).copied()
    }
}

impl Drop for TextureCache {
    fn drop(&mut self) {
        unsafe {
            for info in self.textures.values() {
                gl::DeleteTextures(1, &info.id.0);
            }
            gl::DeleteTextures(1, &self.white);
        }
    }
}

// ─── Внутренние функции ───────────────────────────────────────────────────

fn load_texture_from_file(path: &str) -> Result<TextureInfo, String> {
    let img = image::open(Path::new(path))
        .map_err(|e| format!("Cannot load texture '{}': {}", path, e))?
        .to_rgba8();

    let (width, height) = img.dimensions();
    let data = img.into_raw();

    Ok(upload_rgba(&data, width, height))
}

fn upload_rgba(data: &[u8], width: u32, height: u32) -> TextureInfo {
    unsafe {
        let mut tex: GLuint = 0;
        gl::GenTextures(1, &mut tex);
        gl::BindTexture(gl::TEXTURE_2D, tex);

        // Параметры фильтрации
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::NEAREST as GLint);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::NEAREST as GLint);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE as GLint);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as GLint);

        gl::TexImage2D(
            gl::TEXTURE_2D,
            0,
            gl::RGBA as GLint,
            width as GLint,
            height as GLint,
            0,
            gl::RGBA,
            gl::UNSIGNED_BYTE,
            data.as_ptr() as *const _,
        );

        gl::BindTexture(gl::TEXTURE_2D, 0);

        TextureInfo { id: TextureId(tex), width, height }
    }
}

fn create_white_texture() -> GLuint {
    let data = [255u8; 4]; // 1×1 белый RGBA пиксель
    upload_rgba(&data, 1, 1).id.0
}
