#version 330 core

in vec4 v_color;
out vec4 frag_color;

void main() {
    // Круглая частица через дистанцию от центра квада
    // (используем gl_PointCoord если захотим точки, здесь квады)
    frag_color = v_color;
    if (frag_color.a < 0.01) discard;
}
