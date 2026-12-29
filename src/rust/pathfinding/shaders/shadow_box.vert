// The box a character's shadow can reach, one instance per character; its far sides are drawn, so it also works with the viewer inside (round 21).
#version 450
#extension GL_GOOGLE_include_directive : require
#include "shadow_scene.glsl"
layout(location = 0) flat out uint v_caster;
const int CORNERS[36] = int[36](0, 2, 1, 1, 2, 3, 4, 5, 6, 5, 7, 6, 0, 1, 4, 1, 5, 4, 2, 6, 3, 3, 6, 7, 0, 4, 2, 2, 4, 6, 1, 3, 5, 3, 7, 5);
void main()
{
    Caster c = casters[gl_InstanceIndex];
    int k = CORNERS[gl_VertexIndex];
    vec3 s = vec3((k & 1) != 0 ? 1.0 : -1.0, (k & 2) != 0 ? 1.0 : -1.0, (k & 4) != 0 ? 1.0 : -1.0);
    vec4 p = vec4(c.centre.xyz + s.x * c.ax.xyz + s.y * c.ay.xyz + s.z * c.az.xyz, 1.0);
    gl_Position = vec4(dot(clip[0], p), dot(clip[1], p), dot(clip[2], p), dot(clip[3], p));
    v_caster = uint(gl_InstanceIndex);
}
