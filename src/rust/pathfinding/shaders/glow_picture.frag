// The glow over the scene (round 22), blended ONE_MINUS_DST_COLOR, ONE: a bright place takes little of it and nothing is burnt out.
#version 450
#extension GL_GOOGLE_include_directive : require
#include "glow.glsl"
void main()
{
    vec2 uv = gl_FragCoord.xy * to_uv;
    vec3 c = k.x * first_at(uv) + k.y * textureLod(sampler2D(second, smooth_), uv, 0.0).rgb;
    if (max(max(c.r, c.g), c.b) < 0.002) discard;
    c = k.z * (1.0 - exp(-c / k.z));
    // Half a step of the picture's 256 as noise, so that no rings show in a dark place.
    float n = fract(52.9829189 * fract(dot(floor(gl_FragCoord.xy), vec2(0.06711056, 0.00583715))));
    out_color = vec4(max(c + (n - 0.5) / 255.0, 0.0), 0.0);
}
