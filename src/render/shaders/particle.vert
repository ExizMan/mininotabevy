#version 330 core

// Базовый квад (per-vertex)
layout(location = 0) in vec2 a_pos;

// Инстанс-данные (per-particle, через divisor=1)
layout(location = 1) in vec2  i_pos;      // позиция частицы
layout(location = 2) in float i_size;     // размер
layout(location = 3) in vec4  i_color;    // цвет + alpha
layout(location = 4) in float i_rotation; // угол поворота

uniform mat4 u_projection;

out vec4 v_color;

void main() {
    float c = cos(i_rotation);
    float s = sin(i_rotation);

    // Поворот + масштаб базового квада
    vec2 rotated = vec2(
        a_pos.x * c - a_pos.y * s,
        a_pos.x * s + a_pos.y * c
    ) * i_size;

    gl_Position = u_projection * vec4(i_pos + rotated, 0.0, 1.0);
    v_color = i_color;
}
