// A character's triangles into its tile of the shadow atlas (round 21). The depth test keeps the surface farthest from the light.
#version 450
layout(push_constant) uniform Push { vec4 row[3]; } pc;   // model -> tile (NDC), depth
layout(location = 0) in vec3 in_pos;
void main()
{
    vec4 p = vec4(in_pos, 1.0);
    gl_Position = vec4(dot(pc.row[0], p), dot(pc.row[1], p), dot(pc.row[2], p), 1.0);
}
