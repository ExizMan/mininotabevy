use gl::types::*;
use std::ffi::CString;
use std::ptr;

/// Скомпилированная и слинкованная шейдерная программа
pub struct ShaderProgram {
    pub id: GLuint,
}

impl ShaderProgram {
    /// Скомпилировать программу из исходников вершинного и фрагментного шейдеров
    pub fn from_source(vert_src: &str, frag_src: &str) -> Result<Self, String> {
        let vert = compile_shader(vert_src, gl::VERTEX_SHADER)?;
        let frag = compile_shader(frag_src, gl::FRAGMENT_SHADER)?;
        let program = link_program(vert, frag)?;

        // Шейдеры слинкованы — объекты можно удалить
        unsafe {
            gl::DeleteShader(vert);
            gl::DeleteShader(frag);
        }

        Ok(Self { id: program })
    }

    /// Активировать программу
    pub fn bind(&self) {
        unsafe { gl::UseProgram(self.id); }
    }

    /// Найти location uniform-переменной
    pub fn uniform_location(&self, name: &str) -> GLint {
        let c_name = CString::new(name).expect("uniform name has null byte");
        unsafe { gl::GetUniformLocation(self.id, c_name.as_ptr()) }
    }

    // ── Установка uniform-значений ─────────────────────────────────────────

    pub fn set_int(&self, name: &str, value: i32) {
        unsafe { gl::Uniform1i(self.uniform_location(name), value); }
    }

    pub fn set_float(&self, name: &str, value: f32) {
        unsafe { gl::Uniform1f(self.uniform_location(name), value); }
    }

    pub fn set_vec4(&self, name: &str, x: f32, y: f32, z: f32, w: f32) {
        unsafe { gl::Uniform4f(self.uniform_location(name), x, y, z, w); }
    }

    /// Установить матрицу 4×4 (column-major, как принято в OpenGL)
    pub fn set_mat4(&self, name: &str, matrix: &[f32; 16]) {
        unsafe {
            gl::UniformMatrix4fv(
                self.uniform_location(name),
                1,
                gl::FALSE,
                matrix.as_ptr(),
            );
        }
    }
}

impl Drop for ShaderProgram {
    fn drop(&mut self) {
        unsafe { gl::DeleteProgram(self.id); }
    }
}

// ─── Вспомогательные функции ──────────────────────────────────────────────

fn compile_shader(source: &str, shader_type: GLenum) -> Result<GLuint, String> {
    unsafe {
        let shader = gl::CreateShader(shader_type);
        let c_src  = CString::new(source).expect("shader source has null byte");

        gl::ShaderSource(shader, 1, &c_src.as_ptr(), ptr::null());
        gl::CompileShader(shader);

        // Проверка ошибок
        let mut success = gl::FALSE as GLint;
        gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut success);

        if success != gl::TRUE as GLint {
            let mut len = 0;
            gl::GetShaderiv(shader, gl::INFO_LOG_LENGTH, &mut len);
            let mut log = vec![0u8; len as usize];
            gl::GetShaderInfoLog(shader, len, ptr::null_mut(), log.as_mut_ptr() as *mut i8);
            gl::DeleteShader(shader);
            let type_name = if shader_type == gl::VERTEX_SHADER { "VERTEX" } else { "FRAGMENT" };
            return Err(format!(
                "{} shader compile error:\n{}",
                type_name,
                String::from_utf8_lossy(&log)
            ));
        }

        Ok(shader)
    }
}

fn link_program(vert: GLuint, frag: GLuint) -> Result<GLuint, String> {
    unsafe {
        let program = gl::CreateProgram();
        gl::AttachShader(program, vert);
        gl::AttachShader(program, frag);
        gl::LinkProgram(program);

        let mut success = gl::FALSE as GLint;
        gl::GetProgramiv(program, gl::LINK_STATUS, &mut success);

        if success != gl::TRUE as GLint {
            let mut len = 0;
            gl::GetProgramiv(program, gl::INFO_LOG_LENGTH, &mut len);
            let mut log = vec![0u8; len as usize];
            gl::GetProgramInfoLog(program, len, ptr::null_mut(), log.as_mut_ptr() as *mut i8);
            gl::DeleteProgram(program);
            return Err(format!(
                "Program link error:\n{}",
                String::from_utf8_lossy(&log)
            ));
        }

        Ok(program)
    }
}

// ─── Встроенные шейдеры (embed в бинарник) ───────────────────────────────

pub const SPRITE_VERT: &str = include_str!("shaders/sprite.vert");
pub const SPRITE_FRAG: &str = include_str!("shaders/sprite.frag");
pub const PARTICLE_VERT: &str = include_str!("shaders/particle.vert");
pub const PARTICLE_FRAG: &str = include_str!("shaders/particle.frag");
