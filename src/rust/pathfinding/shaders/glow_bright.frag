// Half the light picture's size, and only what is bright (round 22). Averaged first: a spark one pixel wide does not flicker.
#version 450
#extension GL_GOOGLE_include_directive : require
#include "glow.glsl"
void main()
{
    vec2 uv = gl_FragCoord.xy * to_uv;
    vec3 c = 0.25 * (first_at(uv - step_) + first_at(uv + step_) + first_at(uv + vec2(step_.x, -step_.y)) + first_at(uv + vec2(-step_.x, step_.y)));
    float m = max(max(c.r, c.g), c.b);
    out_color = vec4(c * smoothstep(k.x, k.y, m) * min(1.0, k.z / max(m, 1e-4)), 0.0);
}
