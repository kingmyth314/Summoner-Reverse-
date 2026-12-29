// What a character's shadow darkens (round 21): the pixel's place in the world from the depth picture, then the character's tile.
// Blended ONE, SRC_ALPHA: the picture times alpha, plus the fog's part of what that takes away, so a shadow fades with the fog.
layout(set = 0, binding = 0) uniform texture2D atlas;
layout(set = 0, binding = 2) uniform sampler nearest;
layout(location = 0) flat in uint v_caster;
layout(location = 0) out vec4 out_color;

// Under Antialiasing a pixel's samples share these, each with its own turn; the resolve puts them together.
int search = max(12 / SAMPLES, 6), taps = max(32 / SAMPLES, 8);
const float GOLDEN = 2.39996323;

// The vertex depth z' at a pixel; 0 where nothing was drawn.
float near_of(ivec2 p) { return max(1.0 - 2.0 * depth_at(p), 0.0); }
vec3 world_of(vec2 frag, float z) { return eye.xyz + (eye.w / z) * (ray0.xyz + frag.x * rayx.xyz + frag.y * rayy.xyz); }

// The surface's normal, from the side of each axis that belongs to the same surface: on one surface z' is linear across the screen, so the
// two next pixels on that side point at this one's z' (at a boot on the ground the nearer neighbour alone can be the boot).
vec3 normal_of(vec3 p, float z)
{
    ivec2 q = ivec2(gl_FragCoord.xy);
    float l = near_of(q - ivec2(1, 0)), r = near_of(q + ivec2(1, 0)), u = near_of(q - ivec2(0, 1)), d = near_of(q + ivec2(0, 1));
    float ll = near_of(q - ivec2(2, 0)), rr = near_of(q + ivec2(2, 0)), uu = near_of(q - ivec2(0, 2)), dd = near_of(q + ivec2(0, 2));
    vec3 dx = abs(2.0 * l - ll - z) < abs(2.0 * r - rr - z) ? p - world_of(gl_FragCoord.xy - vec2(1, 0), max(l, 1e-9)) : world_of(gl_FragCoord.xy + vec2(1, 0), max(r, 1e-9)) - p;
    vec3 dy = abs(2.0 * u - uu - z) < abs(2.0 * d - dd - z) ? p - world_of(gl_FragCoord.xy - vec2(0, 1), max(u, 1e-9)) : world_of(gl_FragCoord.xy + vec2(0, 1), max(d, 1e-9)) - p;
    vec3 n = normalize(cross(dx, dy));
    return dot(n, eye.xyz - p) < 0.0 ? -n : n;
}

vec2 disc(int i, int n, float turn) { float a = float(i) * GOLDEN + turn; return sqrt((float(i) + 0.5) / float(n)) * vec2(cos(a), sin(a)); }

// The pixel's normal costs the most, and most pixels of a box are not in its shadow: it is worked out when first needed.
vec3 normal_known;
bool normal_there = false;

// How much caster c darkens the point p, 0 to 1.
float shadow_of(uint i, vec3 p, float z, float slack, float turn)
{
    Caster c = casters[i];
    vec4 q = vec4(p, 1.0);
    vec2 uv = vec2(dot(c.row[0], q), dot(c.row[1], q));
    float s = dot(c.row[2], q) - c.ax.w;
    if (any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0))) || s < 0.0)
        return 0.0;
    float dark = c.centre.w * (1.0 - smoothstep(c.fade.x, c.fade.y, c.to_light.w - p.y));
    if (dark <= 0.0)
        return 0.0;
    vec2 texel = 1.0 / vec2(textureSize(sampler2D(atlas, nearest), 0));
    vec2 lo = c.tile.xy + texel, hi = c.tile.xy + c.tile.zw - texel;
    float limit = (s - slack) / c.ay.w;     // the farthest surface nearer than this darkens the point
    // How far behind the character the point is: the softness grows with it.
    float sum = 0.0, count = 0.0;
    for (int k = 0; k < search; k++) {
        vec2 at = clamp(c.tile.xy + (uv + disc(k, search, turn) * (0.16 / c.az.w)) * c.tile.zw, lo, hi);
        float m = textureLod(sampler2D(atlas, nearest), at, 0.0).r;
        if (m > 0.0 && m < limit) { sum += s - m * c.ay.w; count += 1.0; }
    }
    if (count == 0.0)
        return 0.0;
    if (!normal_there) {
        normal_known = normal_of(p, z);
        normal_there = true;
    }
    dark *= smoothstep(0.02, 0.3, dot(normal_known, c.to_light.xyz));
    if (dark <= 0.0)
        return 0.0;
    float radius = clamp(0.012 + 0.07 * sum / count, 0.015, 0.16) / c.az.w;
    float covered = 0.0;
    vec2 size = vec2(textureSize(sampler2D(atlas, nearest), 0));
    for (int k = 0; k < taps; k++) {
        vec2 at = clamp(c.tile.xy + (uv + disc(k, taps, turn) * radius) * c.tile.zw, lo, hi);
        vec4 m = textureGather(sampler2D(atlas, nearest), at);
        vec4 in_shadow = vec4(greaterThan(m, vec4(0.0))) * vec4(lessThan(m, vec4(limit)));
        vec2 f = fract(at * size - 0.5);
        covered += mix(mix(in_shadow.w, in_shadow.z, f.x), mix(in_shadow.x, in_shadow.y, f.x), f.y);
    }
    return dark * covered / float(taps);
}

void main()
{
    float z = near_of(ivec2(gl_FragCoord.xy));
    if (z <= 0.0)
        discard;
    vec3 p = world_of(gl_FragCoord.xy, z);
    float view_z = eye.w / z;
    float slack = 0.01 + 4.0 * view_z * view_z / (eye.w * 8388608.0);   // and a few steps of a 24-bit depth
    float turn = 0.7 * float(SAMPLE) + 6.2831853 * fract(52.9829189 * fract(dot(floor(gl_FragCoord.xy), vec2(0.06711056, 0.00583715))));
    float s = shadow_of(v_caster, p, z, slack, turn);
    if (s <= 0.0)
        discard;
    // Where several shadows meet only the darkest counts, drawn by its own box.
    for (uint m = casters[v_caster].others.x; m != 0u; m &= m - 1u) {
        uint j = uint(findLSB(m));
        float t = shadow_of(j, p, z, slack, turn);
        if (t > s || (t == s && j < v_caster))
            discard;
    }
    float fogged = fog.w * (1.0 - clamp((fog_range.y - z) / (fog_range.y - fog_range.x), 0.0, 1.0));
    out_color = vec4(fog.rgb * fogged * s, 1.0 - s);
}
