// Five pixels in a row, of the same surface only (round 21).
#version 450
#extension GL_GOOGLE_include_directive : require
#include "ambient.glsl"
layout(set = 0, binding = 1) uniform texture2D depths;
layout(set = 0, binding = 2) uniform texture2D darks;
layout(location = 0) out float dark;
// 0 outside the picture: nothing there.
float at(ivec2 q) { return all(greaterThanEqual(q, ivec2(0))) && all(lessThan(q, textureSize(sampler2D(depths, nearest), 0))) ? texelFetch(sampler2D(depths, nearest), q, 0).r : 0.0; }
void main()
{
    ivec2 q = ivec2(gl_FragCoord.xy), d = ivec2(blur.xy);
    float z = at(q), sum = texelFetch(sampler2D(darks, nearest), q, 0).r, all = 1.0;
    if (z <= 0.0) { dark = 0.0; return; }
    float a = at(q - d), b = at(q + d);
    float slope = abs(z - a) < abs(b - z) ? z - a : b - z;      // z' is linear on a surface, also on a floor seen from the side
    for (int i = -2; i <= 2; i++) {
        if (i == 0) continue;
        float o = i == -1 ? a : i == 1 ? b : at(q + i * d);
        float w = (abs(i) == 1 ? blur.z : blur.w) * max(1.0 - abs(o - z - float(i) * slope) / (0.02 * z), 0.0);
        if (w > 0.0) sum += w * texelFetch(sampler2D(darks, nearest), q + i * d, 0).r;
        all += w;
    }
    dark = sum / all;
}
