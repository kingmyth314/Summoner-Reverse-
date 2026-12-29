// ambient_picture.glsl (round 21); Antialiasing: the first sample stands for the pixel.
#version 450
#extension GL_GOOGLE_include_directive : require
#include "ambient.glsl"
layout(set = 0, binding = 0) uniform texture2DMS depth_picture;
float depth_at(ivec2 p) { return texelFetch(sampler2DMS(depth_picture, nearest), p, 0).r; }
#include "ambient_picture.glsl"
