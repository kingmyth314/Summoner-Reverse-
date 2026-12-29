// [Display] AmbientShade (round 21): soft shading where surfaces meet, from the depth picture. The Rust game's own; not original source.
// ambient_depth: every second pixel's depth. ambient_shade: how much of the space before a surface is taken. ambient_blur: across, then down.
// ambient_picture: over the picture. Numbers: ambient_shade/math.rs.
layout(push_constant) uniform Push {
    vec4 ray0;      // the way from the eye to a pixel's point at view z 1: ray0 + x * rayx + y * rayy; w: view z = w / z'
    vec4 rayx;      // w: the reach in half-size pixels at view z 1
    vec4 rayy;
    vec4 fog;       // w: 1 when the fog is on
    vec4 range;     // the fog's start and end, the shading's distances
    vec4 shade;     // strength, reach in units, the most half-size pixels
    vec4 blur;      // the blur's step, its weights at 1 and 2 pixels
};
layout(set = 0, binding = 3) uniform sampler nearest;

// The vertex depth z' from the depth picture's value; 0 where nothing was drawn.
float near_of(float depth) { return max(1.0 - 2.0 * depth, 0.0); }
