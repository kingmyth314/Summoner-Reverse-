// shadow_receive.glsl for a depth picture with one sample.
#version 450
#extension GL_GOOGLE_include_directive : require
#include "shadow_scene.glsl"
layout(set = 0, binding = 1) uniform texture2D depth_picture;
float depth_at(ivec2 p);
#define SAMPLES 1
#define SAMPLE 0
#include "shadow_receive.glsl"
float depth_at(ivec2 p) { return texelFetch(sampler2D(depth_picture, nearest), p, 0).r; }
