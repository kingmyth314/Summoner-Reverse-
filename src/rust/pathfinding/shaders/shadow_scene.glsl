// The data of [Display] Shadows=Real, as real_shadows/vk.rs writes it once per frame (round 21). The Rust game's own; not original source.
struct Caster {
    vec4 row[3];    // world -> across the tile (0 to 1), down the tile (0 to 1), units along the light
    vec4 tile;      // the tile in the atlas: origin, size (0 to 1)
    vec4 centre;    // the box the shadow can reach; w: how dark, 0 to 1
    vec4 ax;        // its half axes; w: the tile's depth 0, in units along the light
    vec4 ay;        // w: the tile's depth 1 minus its depth 0
    vec4 az;        // w: the tile's width in units
    vec4 to_light;  // w: the height of the lowest point of the character
    vec4 fade;      // units below that point: the shadow starts to fade, is gone
    uvec4 others;   // x: the casters whose boxes touch this one
};
layout(std430, set = 0, binding = 3) readonly buffer Scene {
    vec4 eye;       // w: view z = w / z', z' the depth the game gives a vertex (gr.vert)
    vec4 ray0;      // the ray through a pixel, for a view z of 1: ray0 + x * rayx + y * rayy
    vec4 rayx;
    vec4 rayy;
    vec4 clip[4];   // world -> clip space, rows
    vec4 fog;       // w: 1 when the fog is on
    vec4 fog_range; // start, end, as gr.frag's
    Caster casters[];
};
