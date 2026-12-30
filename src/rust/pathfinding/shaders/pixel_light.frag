// pixel_light.frag - gr.frag with the vertex colour worked out per pixel ([Display] PixelLight, src/rust/notes/r21-light.md).
#version 450
#extension GL_GOOGLE_include_directive : require
#include "light_block.glsl"

layout(push_constant) uniform PushConstants {   // gr.frag's
    vec2 scale;
    vec2 offset;
    uint flags;
    uint tex0;
    uint tex1;
    uint samplers;
    vec4 fog_color;
    float fog_start;
    float fog_end;
} pc;
const uint FLAG_TEXTURE0 = 1u;
const uint FLAG_TEXTURE1 = 2u;
const uint FLAG_FOG = 4u;

layout(set = 0, binding = 0) uniform texture2D images[4096];
layout(set = 0, binding = 1) uniform sampler samplers[2];

layout(location = 0) in vec4 v_color;
layout(location = 1) in vec3 v_uv0;
layout(location = 2) in vec3 v_place;
layout(location = 3) in vec4 v_normal;
layout(location = 4) in float v_fog_z;
layout(location = 5) flat in uint v_block;

layout(location = 0) out vec4 out_color;

// How long the mean of the corners' normals (each 1 long) must be to count in full; 0.5: they are 120 degrees apart.
const float AGREE = 0.5;

void main()
{
    vec4 c = v_color;
    uint head = floatBitsToUint(light_data[v_block].w);
    if ((head & 0xffu) != KIND_PLAIN && (head & AT_VERTEX) == 0u) {
        float len = length(v_normal.xyz);
        vec3 n = len > 0.0 ? v_normal.xyz * (v_normal.w / (len * v_uv0.z)) : vec3(0.0);
        // Corners that look to opposite sides (the two edges of a blade): the direction between them turns at once from one side to the other.
        // Where they disagree so much the normal gets shorter towards that place, so the light fades out and in.
        if ((head & 0xffu) == KIND_CHARACTER)
            n *= min(len / (v_normal.w * AGREE), 1.0);
        c = lit_colour(v_block, v_color, v_place / v_uv0.z, n);
    }
    // From here on gr.frag.
    if ((pc.flags & FLAG_TEXTURE0) != 0u) {
        vec4 t0 = textureProj(sampler2D(images[pc.tex0], samplers[pc.samplers & 1u]), v_uv0);
        if ((pc.flags & FLAG_TEXTURE1) != 0u) {
            c.rgb = mix(c.rgb, t0.rgb, t0.a);
            c *= textureProj(sampler2D(images[pc.tex1], samplers[(pc.samplers >> 1) & 1u]), v_place);
        } else {
            c *= t0;
        }
    }
    if (c.a <= 0.0)
        discard;
    if ((pc.flags & FLAG_FOG) != 0u) {
        float f = clamp((pc.fog_end - v_fog_z) / (pc.fog_end - pc.fog_start), 0.0, 1.0);
        c.rgb = mix(pc.fog_color.rgb, c.rgb, f);
    }
    out_color = c;
}
