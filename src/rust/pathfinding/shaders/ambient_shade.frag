// How much of the space before a surface other surfaces take, 0 to 1, at half size (round 21).
#version 450
#extension GL_GOOGLE_include_directive : require
#include "ambient.glsl"
layout(set = 0, binding = 1) uniform texture2D depths;
layout(location = 0) out float dark;
// A spiral over the disc of size 1.
const int COUNT = 8;
const vec2 DISC[COUNT] = vec2[COUNT](vec2(0.2500, 0.0000), vec2(-0.3193, 0.2925), vec2(0.0489, -0.5569), vec2(0.4024, 0.5249),
                                     vec2(-0.7385, -0.1306), vec2(0.6996, -0.4450), vec2(-0.2340, 0.8705), vec2(-0.4463, -0.8593));

// 0 outside the picture: nothing there.
float at(ivec2 q) { return all(greaterThanEqual(q, ivec2(0))) && all(lessThan(q, textureSize(sampler2D(depths, nearest), 0))) ? texelFetch(sampler2D(depths, nearest), q, 0).r : 0.0; }
// The way from the eye to what half-size pixel q shows.
vec3 way(ivec2 q, float z) { vec2 f = vec2(2 * q) + 0.5; return (ray0.w / z) * (ray0.xyz + f.x * rayx.xyz + f.y * rayy.xyz); }

// The step to the next pixel on the side that is the same surface: there z' is linear, so two pixels point at this one.
vec3 side(ivec2 q, ivec2 d, vec3 p, float z)
{
    float a = at(q - d), b = at(q + d), aa = at(q - 2 * d), bb = at(q + 2 * d);
    return abs(2.0 * a - aa - z) < abs(2.0 * b - bb - z) ? p - way(q - d, max(a, 1e-9)) : way(q + d, max(b, 1e-9)) - p;
}

void main()
{
    ivec2 q = ivec2(gl_FragCoord.xy);
    float z = at(q);
    dark = 0.0;
    if (z <= 0.0) return;
    float view_z = ray0.w / z, far = 1.0 - smoothstep(range.z, range.w, view_z);
    if (far <= 0.0) return;
    vec3 p = way(q, z);
    vec3 n = normalize(cross(side(q, ivec2(1, 0), p, z), side(q, ivec2(0, 1), p, z)));
    if (dot(n, p) > 0.0) n = -n;
    vec2 reach = min(vec2(rayx.w, rayy.w) / view_z, vec2(shade.z));
    // 16 turns in squares of 4 x 4: the blur makes them one
    int cell = (q.x & 3) * 4 + (q.y & 3);
    float turn = 6.2831853 / 16.0 * float((cell * 7) & 15), slack = 0.02 + 0.003 * view_z, sum = 0.0;
    vec2 c = vec2(cos(turn), sin(turn));
    for (int i = 0; i < COUNT; i++) {
        vec2 t = DISC[i];
        ivec2 s = q + ivec2(round(reach * vec2(t.x * c.x - t.y * c.y, t.x * c.y + t.y * c.x)));
        float o = at(s);
        if (o <= 0.0) continue;
        vec3 v = way(s, o) - p;
        float d2 = dot(v, v);
        sum += max(dot(v, n) - slack, 0.0) / (d2 + 0.01) * clamp((1.21 - d2 / (shade.y * shade.y)) / 0.96, 0.0, 1.0);
    }
    dark = clamp(sum * 1.7 / float(COUNT), 0.0, 1.0) * far;
}
