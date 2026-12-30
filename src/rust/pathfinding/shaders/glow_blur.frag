// One direction of a Gaussian blur (round 22).
#version 450
#extension GL_GOOGLE_include_directive : require
#include "glow.glsl"
void main()
{
    vec2 uv = gl_FragCoord.xy * to_uv;
    int reach = int(k.y);
    vec3 sum = first_at(uv);
    float all = 1.0;
    for (int i = 1; i <= reach; i++) {
        float x = float(i) / k.x, w = exp(-0.5 * x * x);
        sum += w * (first_at(uv + float(i) * step_) + first_at(uv - float(i) * step_));
        all += 2.0 * w;
    }
    out_color = vec4(sum / all, 0.0);
}
