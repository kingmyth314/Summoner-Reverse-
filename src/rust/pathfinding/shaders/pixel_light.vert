// pixel_light.vert - gr.vert for the draws with light per pixel ([Display] PixelLight, src/rust/notes/r21-light.md).
// The same screen position as gr.vert, letter for letter: passes of one face drawn with either must meet at the same depth.
// The place and the normal (object space) go along multiplied by 1/z, as the texture coordinates do; the fragment shader divides.
#version 450
#extension GL_GOOGLE_include_directive : require
#include "light_block.glsl"

layout(push_constant) uniform PushConstants {   // gr.vert's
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
const uint FLAG_TEXTURE1 = 2u;

layout(location = 0) in vec3 in_pos;
layout(location = 1) in vec4 in_color;
layout(location = 2) in vec3 in_uv0;      // u / z, v / z, 1 / z
layout(location = 3) in vec3 in_place;    // object space; with two textures (kind 0) the second one's u / z, v / z, 1 / z
layout(location = 4) in vec3 in_normal;

layout(location = 0) out vec4 v_color;
layout(location = 1) out vec3 v_uv0;
layout(location = 2) out vec3 v_place;
layout(location = 3) out vec4 v_normal;   // w: the normal's length / z (the original does not make every normal one long)
layout(location = 4) out float v_fog_z;
layout(location = 5) flat out uint v_block;

void main()
{
    gl_Position = vec4(in_pos.xy * pc.scale + pc.offset, (1.0 - in_pos.z) * 0.5, 1.0);
    v_uv0 = in_uv0;
    v_place = (pc.flags & FLAG_TEXTURE1) != 0u ? in_place : in_place * in_uv0.z;
    v_normal = vec4(in_normal, length(in_normal)) * in_uv0.z;
    v_fog_z = abs(in_pos.z);
    v_block = uint(gl_InstanceIndex);
    v_color = in_color;
    // A character's colour has no use of its own: the light at the corner goes with it, for where the corners' normals disagree.
    uint head = floatBitsToUint(light_data[v_block].w);
    if ((head & AT_VERTEX) != 0u || (head & 0xffu) == KIND_CHARACTER)
        v_color = lit_colour(v_block, in_color, in_place, in_normal);
}
