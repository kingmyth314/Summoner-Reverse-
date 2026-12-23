// rust_host_vk_device.cpp - round 14 stage 2 (vk_a, 2026-12-22): the glue of the Vulkan device and post passes in Rust
// (src/rust/pathfinding/src/host_vk_device/, notes src/rust/notes/vk_host.md). Not original source. Empty unless
// RUST_HOST_VK_DEVICE (with the Vulkan SDK, MODERN_VULKAN).
//
// - vk_log: vk_internal.h's variadic (the Rust cannot define one), the body vk_device.cpp has without the define;
// - vkh_*: C-linkage shims to the C++ host functions the Rust calls (modern.h's have C++ linkage) and to vk.h's entries
//   of the other lane (vk_b), so the Rust calls them whatever their linkage;
// - vk.h's six entries of vk_device.cpp (vk_init, vk_init_context, vk_gr_init, vk_gr_opengl_close, vk_gr_opengl_flip,
//   vk_window_active), C++ linkage: [Debug] RustHost picks the Rust (rs_vk_*) or the C++ (cpp_vk_*); under
//   RUST_HOST_VK_DEVICE_RETIRED only the Rust.
// vk_internal.h's own functions need nothing here: they have C linkage, and the Rust defines the public names.
#if defined(_WIN64) && defined(MODERN_VULKAN) && defined(RUST_HOST_VK_DEVICE)
#include <stdio.h>
#include <stdarg.h>
#include "vk_internal.h"
#include <stddef.h>

// The Rust's mirrors (host_vk_shared.rs asserts the same numbers): the C++ layout of the shared state.
static_assert(sizeof(vk_buffer) == 32, "vk_buffer");
static_assert(sizeof(vk_frame) == 112 && offsetof(vk_frame, vertices) == 32 && offsetof(vk_frame, indices) == 72, "vk_frame");
static_assert(sizeof(vk_frame_stats) == 64 && offsetof(vk_frame_stats, stalls) == 24, "vk_frame_stats");
static_assert(offsetof(vk_context, gpu_props) == 16 && offsetof(vk_context, mem_props) == 840 &&
              offsetof(vk_context, device) == 1360 && offsetof(vk_context, hwnd) == 1392 &&
              offsetof(vk_context, swap_format) == 1408 && offsetof(vk_context, render_scale) == 1420 &&
              offsetof(vk_context, target_extent) == 1424 && offsetof(vk_context, image_count) == 1448 &&
              offsetof(vk_context, images) == 1456 && offsetof(vk_context, depth_format) == 1584 &&
              offsetof(vk_context, samples) == 1616 && offsetof(vk_context, fse_wanted) == 1648 &&
              offsetof(vk_context, messenger) == 1656 && offsetof(vk_context, validation_errors) == 1668 &&
              sizeof(vk_context) == 1672, "vk_context");

// vk_log's formatting for the Rust's lines (MS _vsnprintf, as vk_log): the Rust passes its buffer and 1023.
extern "C" int vkh_fmt(char *buf, size_t cap, const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = _vsnprintf(buf, cap, fmt, ap);
    va_end(ap);
    return n;
}

void vk_log(const char *fmt, ...)
{
    char buf[1024];
    va_list ap;
    va_start(ap, fmt);
    _vsnprintf(buf, sizeof buf - 1, fmt, ap);
    va_end(ap);
    buf[sizeof buf - 1] = 0;
    modern_log("vulkan: %s", buf);
}

#ifdef FIXED_BUILD
bool modern_pix_trace_wanted();          // modern/pix_trace.cpp (or traces_a's glue): [Debug] PixTrace
unsigned char *modern_pix_trace_buffer(int w, int h);
void modern_pix_trace_picture(const unsigned char *px, int w, int h, bool bottom_up, const char *renderer);
#endif

extern "C" {
int vkh_ini_int(const char *section, const char *key, int def) { return modern_ini_int(section, key, def); }
void vkh_ini_str(const char *section, const char *key, const char *def, char *out, int size)
{
    modern_ini_str(section, key, def, out, size);
}
// The line is formatted by the Rust as vk_log formats it (_snprintf into 1023 bytes); logged as vk_log logs it.
void vkh_log_line(const char *line) { modern_log("vulkan: %s", line); }
int vkh_host_trace_on() { return modern_host_trace_on() ? 1 : 0; }
#ifdef RUST_HARNESS_RETIRED     // round 15: the Rust writer's own entry (repro_host/host_trace.rs)
void rs_host_trace_line(const char *line);
void vkh_host_trace_line(const char *line) { rs_host_trace_line(line); }
#else
void vkh_host_trace_line(const char *line) { modern_host_trace("%s", line); }
#endif
int vkh_display_exclusive() { return modern_display_exclusive() ? 1 : 0; }
int vkh_display_map(int *cw, int *ch, double *scale, int *off_x, int *off_y, int *menu_shift)
{
    bool ms = false;
    bool r = modern_display_map(cw, ch, scale, off_x, off_y, &ms);
    *menu_shift = ms ? 1 : 0;
    return r ? 1 : 0;
}
int vkh_capture_wanted() { return modern_capture_wanted() ? 1 : 0; }
void vkh_capture_bgra(const unsigned char *bgra, int w, int h) { modern_capture_bgra(bgra, w, h); }
#ifdef FIXED_BUILD
int vkh_pix_trace_wanted() { return modern_pix_trace_wanted() ? 1 : 0; }
unsigned char *vkh_pix_trace_buffer(int w, int h) { return modern_pix_trace_buffer(w, h); }
void vkh_pix_trace_picture(const unsigned char *px, int w, int h, int bottom_up, const char *renderer)
{
    modern_pix_trace_picture(px, w, h, bottom_up != 0, renderer);
}
#else
int vkh_pix_trace_wanted() { return 0; }
unsigned char *vkh_pix_trace_buffer(int, int) { return NULL; }
void vkh_pix_trace_picture(const unsigned char *, int, int, int, const char *) {}
#endif
float vkh_brightness_pass_gamma(HWND wnd) { return modern_brightness_pass_gamma(wnd); }
float vkh_speed_badge_factor() { return modern_speed_badge_factor(); }
int vkh_gr_screen_max_h() { return gr_screen.max_h; }
// vk_b's vk.h entries that vk_init_context and vk_gr_opengl_flip call.
void vkh_mode_invalidate() { vk_gr_opengl_get_current_mode()->invalidate(); }
void vkh_tcache_unbind(int stage) { vk_gr_opengl_tcache_set(-1, NULL, NULL, stage); }
void vkh_set_viewport() { vk_gr_opengl_set_viewport(); }
void vkh_texture_init() { vk_gr_opengl_texture_init(); }
void vkh_tcache_frame() { vk_gr_opengl_tcache_frame(); }

// The Rust's vk.h entries (host_vk_device/device.rs).
int rs_vk_init(HWND hwnd);
void rs_vk_init_context(HWND hwnd);
void rs_vk_gr_init(HWND hwnd);
void rs_vk_window_active(int active);
void rs_vk_gr_opengl_close();
void rs_vk_gr_opengl_flip();
}

#ifdef RUST_HOST_VK_DEVICE_RETIRED
#define VKH_PICK(rs_call, cpp_call) rs_call
#else
// vk_device.cpp's, renamed (vk_device_cnames.h, which gives them C linkage).
extern "C" {
bool cpp_vk_init(HWND hwnd);
void cpp_vk_init_context(HWND hwnd);
void cpp_vk_gr_init(HWND hwnd);
void cpp_vk_window_active(bool active);
void cpp_vk_gr_opengl_close();
void cpp_vk_gr_opengl_flip();
}
#define VKH_PICK(rs_call, cpp_call) (modern_rust_host() ? (rs_call) : (cpp_call))
#endif

bool vk_init(HWND hwnd) { return VKH_PICK(rs_vk_init(hwnd) != 0, cpp_vk_init(hwnd)); }
void vk_init_context(HWND hwnd) { VKH_PICK(rs_vk_init_context(hwnd), cpp_vk_init_context(hwnd)); }
void vk_gr_init(HWND hwnd) { VKH_PICK(rs_vk_gr_init(hwnd), cpp_vk_gr_init(hwnd)); }
void vk_window_active(bool active) { VKH_PICK(rs_vk_window_active(active ? 1 : 0), cpp_vk_window_active(active)); }
void vk_gr_opengl_close() { VKH_PICK(rs_vk_gr_opengl_close(), cpp_vk_gr_opengl_close()); }
void vk_gr_opengl_flip() { VKH_PICK(rs_vk_gr_opengl_flip(), cpp_vk_gr_opengl_flip()); }
#endif
