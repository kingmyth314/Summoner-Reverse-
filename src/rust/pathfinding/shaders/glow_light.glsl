// [Display] Glow (round 22): what adds light to the scene (fire, spells, lamps), drawn once more into a small picture of its own.
// The Rust game's own; not original source. The vertices, textures and first constants are those of gr.vert and gr.frag.
layout(push_constant) uniform Push {
    vec2 scale;
    vec2 offset;
    uint flags;      // gr.frag's, and the two below
    uint tex0;
    uint tex1;
    uint samplers;
    vec4 fog_color;
    float fog_start;
    float fog_end;
    vec2 to_depth;   // from this picture's pixels to those of the depth picture
};
const uint TEXTURE = 1u, FOG = 4u, TIMES_ALPHA = 256u, BEHIND = 512u, LAMP = 1024u;
layout(set = 0, binding = 0) uniform texture2D images[4096];
layout(set = 0, binding = 1) uniform sampler ways[2];
layout(location = 0) in vec4 v_color;
layout(location = 1) in vec4 v_uv0;
layout(location = 3) in float v_fog_z;
layout(location = 0) out vec4 out_color;
void main()
{
    // As the depth test: nothing that something else hides.
    if ((flags & BEHIND) != 0u && gl_FragCoord.z > depth_at(ivec2(gl_FragCoord.xy * to_depth)) + 1e-6) discard;
    vec4 c = v_color;
    if ((flags & TEXTURE) != 0u) c *= textureProj(sampler2D(images[tex0], ways[samplers & 1u]), v_uv0.xyw);
    if ((flags & TIMES_ALPHA) != 0u) c.rgb *= c.a;
    if ((flags & LAMP) != 0u) c.rgb *= 2.0; // some lamps are dark crystals
    if ((flags & FOG) != 0u) c.rgb *= clamp((fog_end - v_fog_z) / (fog_end - fog_start), 0.0, 1.0);
    out_color = vec4(c.rgb, 0.0);
}
