// glow_light.glsl (round 22); a depth picture with samples (Antialiasing): the first of each pixel.
#version 450
#extension GL_GOOGLE_include_directive : require
layout(set = 1, binding = 0) uniform texture2DMS depth_picture;
layout(set = 1, binding = 2) uniform sampler smooth_;
float depth_at(ivec2 p) { return texelFetch(sampler2DMS(depth_picture, smooth_), p, 0).r; }
#include "glow_light.glsl"
