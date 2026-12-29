// shadow_receive.glsl under [Display] Antialiasing: run once per sample, each with its own depth.
#version 450
#extension GL_GOOGLE_include_directive : require
#include "shadow_scene.glsl"
layout(set = 0, binding = 1) uniform texture2DMS depth_picture;
float depth_at(ivec2 p);
#include "shadow_receive.glsl"
float depth_at(ivec2 p) { return texelFetch(sampler2DMS(depth_picture, nearest), p, gl_SampleID).r; }
