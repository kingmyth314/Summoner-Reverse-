// rust_host_vk_draw.cpp - the glue of round 14's lane vk_b (2026-12-22; src/rust/notes/vk_host.md): the Vulkan back end's
// drawing half in Rust (src/rust/pathfinding/src/host_vk_draw/, cargo feature host_vk_draw). Not original source.
//
// No code: the Rust defines the public names of vk_dispatch.cpp, vk_draw.cpp, vk_tcache.cpp, vk_scene_level.cpp and
// vk_scene_mesh.cpp itself (their C++ is the reference, cpp_<name>, under RUST_HOST_VK_DRAW). This unit only asserts that the
// structures the Rust mirrors have the layout the Rust asserts (the same numbers, host_vk_shared.rs and host_vk_draw/ffi.rs),
// so a change to vk_internal.h or gr.h stops the build here. Empty under --retire (round 15).
#if defined(_WIN64) && defined(MODERN_VULKAN) && defined(RUST_HOST_VK_DRAW) && !defined(RUST_HOST_VK_DRAW_RETIRED)
#include <stddef.h>
#include "vk_internal.h"
#include "vsdk/gr/gr.h"
#include "vsdk/ca/unnamed_ca_mesh_0x50af80.h"
#include "engine/s3d/s3d.h"

static_assert(sizeof(vk_context) == 1672, "vk_context");
static_assert(offsetof(vk_context, device) == 1360 && offsetof(vk_context, swap_format) == 1408, "vk_context");
static_assert(offsetof(vk_context, target_extent) == 1424 && offsetof(vk_context, depth_format) == 1584, "vk_context");
static_assert(offsetof(vk_context, samples) == 1616 && offsetof(vk_context, fse_wanted) == 1648, "vk_context");
static_assert(offsetof(vk_context, validation_errors) == 1668, "vk_context");
static_assert(offsetof(vk_context, gpu_props) + offsetof(VkPhysicalDeviceProperties, limits) +
              offsetof(VkPhysicalDeviceLimits, maxImageDimension2D) == 316, "vk_context");
static_assert(sizeof(vk_buffer) == 32 && sizeof(vk_frame) == 112 && offsetof(vk_frame, vertices) == 32, "vk_frame");
static_assert(offsetof(vk_frame, index_used) == 104, "vk_frame");
static_assert(sizeof(vk_frame_stats) == 64 && offsetof(vk_frame_stats, present_ms) == 56, "vk_frame_stats");
static_assert(sizeof(vk_vertex) == 48 && offsetof(vk_vertex, color) == 12 && offsetof(vk_vertex, uv1) == 32, "vk_vertex");
static_assert(sizeof(gr__Screen) == 0xa8 && offsetof(gr__Screen, offset_x) == 0x2c, "gr__Screen");
static_assert(offsetof(gr__Screen, current_color) == 0x54 && offsetof(gr__Screen, fog_color) == 0x61, "gr__Screen");
static_assert(offsetof(gr__Screen, fog_near) == 0x68 && offsetof(gr__Screen, tint_enabled) == 0x90, "gr__Screen");
static_assert(offsetof(gr__Screen, max_bitmap_w) == 0x3c && offsetof(gr__Screen, clip_bottom) == 0x50, "gr__Screen");
static_assert(sizeof(gr::Mode) == 4, "gr::Mode is passed as one dword (u32 in the Rust)");
static_assert(sizeof(gr_vertex) == 0x30 && offsetof(gr_vertex, sw) == 0x14 && offsetof(gr_vertex, r) == 0x2c, "gr_vertex");
static_assert(sizeof(ca_mesh_tri) == 0x10, "ca_mesh_tri");
static_assert(offsetof(s3d_level, lightmap_bms) == 216 && offsetof(s3d_level, texture_bms) == 224, "s3d_level");
#endif
