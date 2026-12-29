// light_block.glsl - the per-pixel light's data and formulas ([Display] PixelLight, round 21, src/rust/notes/r21-light.md). For #include.
//
// Set 1, binding 0 is the frame's vertex ring as an array of vec4. Every draw writes one block into it and names it by gl_InstanceIndex (the
// draw's firstInstance), as the index of its first vec4 (host_vk_draw/pixel_light.rs, `Block`):
//   [0]     ambient colour; w: bits 0-7 the kind, bits 8-15 the number of lights, bit 16 light at the vertices ([Debug] PixelLight=1)
//   [1]     the grey picture's tint; w: 1 on, 0 off
//   [2..4]  object space to world space, three rows (x, y, z, translation): for shadows; the light itself is worked out in object space
//   [5+4i]  light i: position (object space), inner radius
//   [6+4i]  its colour (times the intensity), outer radius
//   [7+4i]  a spot's direction, as the game keeps it (from the target to the light); w: 0 point, 1 spot
//   [8+4i]  the spot's cos_a (inside it: full), cos_b (outside it: nothing), a number for shadows (-1 none), 0
// Kind 0: no light, the vertex colour as gr.frag. 1: a character or item (lights.rs, shade_point). 2: a level face lit by its vertices and
// spells. 3: the additive pass of a level face with a lightmap (levelrender.rs, sum_point_lights).
layout(set = 1, binding = 0, std430) readonly buffer LightData { vec4 light_data[]; };

const uint KIND_PLAIN = 0u;
const uint KIND_CHARACTER = 1u;
const uint KIND_LEVEL = 2u;
const uint KIND_LEVEL_ADD = 3u;
const uint AT_VERTEX = 0x10000u;

// The original works its colours out in bytes, cut off, not rounded. Only the check mode does the same: per pixel it would show as bands.
vec3 cut(vec3 c, uint head)
{
    return (head & AT_VERTEX) != 0u ? floor(c * 255.0 + 0.001) / 255.0 : c;
}

// How much of light `at` reaches the point, by distance: 1 inside the inner radius, 0 at the outer one.
float range_fade(float dist, float inner, float outer)
{
    return dist < inner ? 1.0 : 1.0 - (dist - inner) / (outer - inner);
}

// lights.rs shade_point and shade_spot, without a projected picture (such an object keeps the original's light).
vec3 character_light(uint base, uint head, vec3 p, vec3 n)
{
    vec3 sum = light_data[base].rgb;
    uint count = (head >> 8) & 0xffu;
    for (uint i = 0u; i < count; i++) {
        uint at = base + 5u + 4u * i;
        vec4 where = light_data[at], colour = light_data[at + 1u], dir = light_data[at + 2u];
        vec3 d = where.xyz - p;
        float toward = dot(n, d), dist = length(d);
        if (toward <= 0.0 || dist >= colour.w)
            continue;
        float f = toward / dist;
        float lit = f * range_fade(dist, where.w, colour.w);
        if (dir.w != 0.0) {
            vec2 cone = light_data[at + 3u].xy;
            float c = dot(d, dir.xyz) / dist;
            if (!(c < cone.y))
                continue;
            if (c > cone.x)
                lit = min(lit, f * (1.0 - (c - cone.x) / (cone.y - cone.x)));
        }
        sum += lit * colour.rgb;
    }
    sum = cut(clamp(sum, 0.0, 1.0), head);
    vec4 tint = light_data[base + 1u];
    if (tint.w != 0.0)
        sum = cut(tint.rgb * min((sum.r + sum.g + sum.b) * 0.75, 1.0), head);
    return sum;
}

// levelrender.rs sum_point_lights (the intensity and its 0.75 are in the colour).
vec3 level_light(uint base, uint head, vec3 p, vec3 n)
{
    vec3 sum = vec3(0.0);
    uint count = (head >> 8) & 0xffu;
    for (uint i = 0u; i < count; i++) {
        uint at = base + 5u + 4u * i;
        vec4 where = light_data[at], colour = light_data[at + 1u];
        vec3 d = where.xyz - p;
        float dist = length(d);
        if (dist > colour.w)
            continue;
        float f = dist < 1.0 ? 1.0 : dot(n, d) / dist;
        if (f <= 0.0)
            continue;
        sum += min(f * range_fade(dist, where.w, colour.w) * colour.rgb, 1.0);
    }
    return cut(min(sum, 1.0), head);
}

// The fragment's (or, in the check mode, the vertex's) colour. `colour`: the vertex colour. In the additive pass its red says that all three
// parts take the light's red, as the original does for a triangle that is not cut at the screen's edge (D5804).
vec4 lit_colour(uint base, vec4 colour, vec3 p, vec3 n)
{
    uint head = floatBitsToUint(light_data[base].w), kind = head & 0xffu;
    if (kind == KIND_CHARACTER)
        return vec4(character_light(base, head, p, n), colour.a);
    if (kind == KIND_LEVEL)
        return vec4(min(colour.rgb + level_light(base, head, p, n), 1.0), colour.a);
    if (kind == KIND_LEVEL_ADD) {
        vec3 l = level_light(base, head, p, n);
        return vec4(colour.r > 0.5 ? l.rrr : l, colour.a);
    }
    return colour;
}
