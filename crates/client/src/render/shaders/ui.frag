#version 450

layout(location = 0) in vec2 frag_uv;
layout(location = 1) in vec4 frag_color;
layout(location = 2) flat in uint quad_type;

layout(set = 0, binding = 0) uniform sampler2D font_atlas;
layout(set = 0, binding = 1) uniform sampler2D toolbar;

layout(location = 0) out vec4 out_color;

const uint SOLID = 0u;
const uint TEXT = 1u;
const uint IMAGE = 2u;

void main() {
    if (quad_type == SOLID) {
        out_color = frag_color;
    } else if (quad_type == TEXT) {
        float alpha = texture(font_atlas, frag_uv).r;
        out_color = vec4(frag_color.rgb, frag_color.a * alpha);
    } else if (quad_type == IMAGE) {
        vec4 toolbar_color = texture(toolbar, frag_uv);
        out_color = frag_color * toolbar_color;
    }
        
}
