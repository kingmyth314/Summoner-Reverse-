// The shading over the picture at full size (round 21): of the half-size pixels round this one, those of its surface.
// Blended ONE, SRC_ALPHA: the picture times alpha, plus the fog's part of what that takes away, so it fades with the fog.
layout(set = 0, binding = 1) uniform texture2D depths;
layout(set = 0, binding = 2) uniform texture2D darks;
layout(location = 0) out vec4 out_color;
void main()
{
    ivec2 p = ivec2(gl_FragCoord.xy), q = p >> 1, odd = p & 1, last = textureSize(sampler2D(depths, nearest), 0) - 1;
    // Most pixels have no shading: out before the full depth picture is read. With what is there, the four that could count.
    vec4 near = textureGather(sampler2D(darks, nearest), (vec2(q) + 1.0) / vec2(last + 1));
    if (max(max(near.x, near.y), max(near.z, near.w)) * shade.x < 0.004) discard;
    float z = near_of(depth_at(p));
    if (z <= 0.0) discard;
    float sum = 0.0, all = 0.0;
    for (int y = 0; y <= odd.y; y++)
        for (int x = 0; x <= odd.x; x++) {
            ivec2 h = min(q + ivec2(x, y), last);
            float w = 1.0 / (0.002 + abs(texelFetch(sampler2D(depths, nearest), h, 0).r / z - 1.0));
            sum += w * texelFetch(sampler2D(darks, nearest), h, 0).r;
            all += w;
        }
    float s = shade.x * sum / all;
    if (s < 0.004) discard;
    float fogged = fog.w * (1.0 - clamp((range.y - z) / (range.y - range.x), 0.0, 1.0));
    out_color = vec4(fog.rgb * fogged * s, 1.0 - s);
}
