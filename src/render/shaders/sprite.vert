#version 330 core

// Атрибуты вершины (per-vertex)
layout(location = 0) in vec2  a_pos;       // позиция в NDC после трансформации
layout(location = 1) in vec2  a_uv;        // UV координаты текстуры
layout(location = 2) in vec4  a_color;     // цвет (tint)

// Uniform
uniform mat4 u_projection;  // ортографическая проекция

// Выход во фрагментный шейдер
out vec2 v_uv;
out vec4 v_color;

void main() {
    gl_Position = u_projection * vec4(a_pos, 0.0, 1.0);
    v_uv    = a_uv;
    v_color = a_color;
}
