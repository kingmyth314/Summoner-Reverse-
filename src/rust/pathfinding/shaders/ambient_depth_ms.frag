// Every second pixel's z' (round 21); Antialiasing: the first sample stands for the pixel.
#version 450
#extension GL_GOOGLE_include_directive : require
#include "ambient.glsl"
layout(set = 0, binding = 0) uniform texture2DMS depth_picture;
layout(location = 0) out float z;
void main() { z = near_of(texelFetch(sampler2DMS(depth_picture, nearest), 2 * ivec2(gl_FragCoord.xy), 0).r); }
