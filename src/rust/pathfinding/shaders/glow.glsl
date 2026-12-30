// [Display] Glow (round 22): the passes after glow_light. glow_bright keeps what is bright, glow_blur spreads it, glow_picture lays it over the
// scene. Numbers: glow/math.rs.
layout(push_constant) uniform Push {
    vec2 to_uv;      // from this pass's pixels to 0..1
    vec2 step_;      // glow_blur: one pixel along the blur; glow_bright: one pixel of the light picture
    vec4 k;          // glow_bright: from where light counts and where it counts fully, the most; glow_blur: the spread in pixels, the reach;
};                   // glow_picture: the strength of the narrow and of the wide glow, the most
layout(set = 0, binding = 0) uniform texture2D first;
layout(set = 0, binding = 1) uniform texture2D second;
layout(set = 0, binding = 2) uniform sampler smooth_;
layout(location = 0) out vec4 out_color;
vec3 first_at(vec2 uv) { return textureLod(sampler2D(first, smooth_), uv, 0.0).rgb; }
