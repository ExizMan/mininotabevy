#version 330 core

in vec2 v_uv;
in vec4 v_color;

uniform sampler2D u_texture;
uniform float     u_use_texture;  // 1.0 = текстура, 0.0 = чистый цвет

out vec4 frag_color;

void main() {
    vec4 tex = texture(u_texture, v_uv);

    // Если use_texture == 0, используем белый пиксель (цвет не меняется)
    vec4 base = mix(vec4(1.0), tex, u_use_texture);

    frag_color = base * v_color;

    // Отбрасываем прозрачные пиксели
    if (frag_color.a < 0.01) discard;
}
