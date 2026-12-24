// The Rust port, round 14 stage 2 (2026-12-22): the glue of the host lane `display`: modern/display.cpp (the window modes,
// exclusive mode, the viewport mapping, captures), modern/gamma.cpp (the brightness pass, the ramp, the badge) and
// modern/host.cpp (the ini, the address table, the log) in Rust (src/rust/pathfinding/src/host_display.rs), for
// tools/link-build.mjs --rust / --rust-check / --retire. Empty without RUST_HOST_DISPLAY. Not original code. Notes:
// src/rust/notes/display_host.md.
//
// Under RUST_HOST_DISPLAY the three C++ units stay compiled whole with their public functions renamed cpp_* (a #define block
// after their includes), and this file defines the public C++ names (include/modern/modern.h), which every caller keeps:
// [Debug] RustHost (read by the Rust's modern_host_init, the first call of WinMain) picks the side, 1 the Rust (the default
// under --rust), 0 the C++. The extern "C" switches of host.cpp (modern_rust_host, modern_rust_traces,
// modern_rust_trace_path) are defined by the Rust itself (src/rust/notes/host-cnames.md, rule 1).
// Under RUST_HOST_DISPLAY_RETIRED (link-build --retire host_display) the C++ units are compiled out and this file calls the
// Rust alone.
//
// modern_log stays variadic C++ here (stable Rust cannot define a C variadic function): the message is formatted once with
// _vsnprintf, then the Rust (or, under RustHost=0, the C++ log through "%s") stamps and writes it. The result is the same line:
// a message longer than the C++'s 1,008 bytes is a time stamp alone in both (the C++'s _vsnprintf returns -1 there).
#if defined(RUST_HOST_DISPLAY) && !defined(RUST_HOST_DISPLAY_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <stdio.h>
#include <stdarg.h>
#include "vsdk/gr/gr.h"
#include "modern/modern.h"
#include "summoner/summoner.h"
#ifdef FIXED_BUILD
#include "experimental/experimental.h"
#endif
#include "modern/vk.h"

// C++ functions of other units (C++ linkage)
void modern_globals_image_winmain();    // modern/globals_image.cpp
void modern_startup_lists_winmain();    // modern/startup_lists.cpp
#if defined(FIXED_BUILD)
bool modern_pix_trace_wanted();          // modern/pix_trace.cpp: [Debug] PixTrace
void modern_pix_trace_gl(int w, int h);
#endif

extern "C" {
// ---- the Rust (host_display.rs) ----
int rs_host_display_on();                       // the Rust host runs this lane (RustHost=1 or retired)
void rs_host_display_init();                    // modern_host_init's first part: the paths and RustHost; all of it under 1
void rs_host_display_log(const char *msg);      // one formatted message: stamped and written
void *rs_host_display_sum_va(unsigned int a);
int rs_host_display_host();
const char *rs_host_display_dir();
const char *rs_host_display_ini_path();
const char *rs_host_display_save_folder();
int rs_host_display_ini_int(const char *section, const char *key, int def);
void rs_host_display_ini_str(const char *section, const char *key, const char *def, char *out, int size);
int rs_host_display_exclusive();
int rs_host_display_map(int *cw, int *ch, double *scale, int *off_x, int *off_y, int *menu_shift);
void rs_host_display_window_setup(HWND hwnd);
int rs_host_display_window_activate(HWND hwnd, int active);
int rs_host_display_choose_pixel_format(HDC dc, const PIXELFORMATDESCRIPTOR *pfd);
void rs_host_display_gl_viewport(int x, int y, int w, int h);
void rs_host_display_gl_read_pixels(int x, int y, int w, int h, unsigned format, unsigned type, void *data);
void rs_host_display_request_capture(const char *path, int full);
int rs_host_display_capture_pending();
int rs_host_display_capture_wanted();
void rs_host_display_capture_bgra(const unsigned char *bgra, int w, int h);
void rs_host_display_set_agent_cursor(int x, int y);
void rs_host_display_get_agent_cursor(int *x, int *y);
BOOL rs_host_display_swap_buffers(HDC dc);
BOOL rs_host_display_screen_to_client(HWND hwnd, POINT *p);
BOOL rs_host_display_client_to_screen(HWND hwnd, POINT *p);
void rs_host_display_brightness(HWND wnd, int cw, int ch);
float rs_host_display_brightness_pass_gamma(HWND wnd);
float rs_host_display_speed_badge_factor();
void rs_host_display_speed_badge(HDC dc, int cw, int ch, int off_x, int off_y, double scale);

// ---- the shims the Rust calls (dh_*) ----
int dh_game_w() { return gr_screen.max_w; }
int dh_game_h() { return gr_screen.max_h; }
int dh_state() { return gameseq_state_cur; }
int dh_full_panel()
{
#ifdef FIXED_BUILD
    return exp_ws_full_panel() ? 1 : 0;
#else
    return 0;
#endif
}
float dh_gamma() { return gr_gamma; }
const int *dh_gamma_ramp() { return gr_gamma_ramp; }
int dh_vk_active() { return modern_vk_active ? 1 : 0; }
void dh_vk_window_active(int active) { vk_window_active(active != 0); }
float dh_keys_speed_active() { return modern_keys_speed_active(); }
int dh_keys_speed_badge() { return modern_keys_speed_badge() ? 1 : 0; }
int dh_host_trace_on() { return modern_host_trace_on() ? 1 : 0; }
#ifdef RUST_HARNESS_RETIRED     // round 15: the Rust writer's own entry (repro_host/host_trace.rs)
void rs_host_trace_line(const char *line);
void dh_host_trace(const char *line) { rs_host_trace_line(line); }
#else
void dh_host_trace(const char *line) { modern_host_trace("%s", line); }
#endif
#ifndef RUST_HOST_DISPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void dh_host_trace_init() { modern_host_trace_init(); }
#endif
void dh_globals_image_winmain() { modern_globals_image_winmain(); }
void dh_startup_lists_winmain() { modern_startup_lists_winmain(); }
void dh_pix_trace_gl(int w, int h)
{
#if defined(FIXED_BUILD)
    if (modern_pix_trace_wanted())
        modern_pix_trace_gl(w, h);
#endif
}
#ifndef RUST_HOST_DISPLAY_RETIRED
// The C++ host's extern "C" switches (host.cpp, renamed), for the Rust's twins under RustHost=0.
int cpp_modern_rust_traces();
int cpp_modern_rust_trace_path(const char *path, char *out, int size);
int dh_cpp_rust_traces() { return cpp_modern_rust_traces(); }
int dh_cpp_rust_trace_path(const char *path, char *out, int size) { return cpp_modern_rust_trace_path(path, out, size); }
#endif
}

#ifndef RUST_HOST_DISPLAY_RETIRED
// ---- the C++ host (renamed cpp_* in its units) ----
void cpp_modern_host_init();
bool cpp_modern_host();
int cpp_modern_ini_int(const char *section, const char *key, int def);
void cpp_modern_ini_str(const char *section, const char *key, const char *def, char *out, int size);
const char *cpp_modern_dir();
const char *cpp_modern_ini_path();
const char *cpp_modern_save_folder();
void *cpp_modern_sum_va(unsigned int sum_addr);
void cpp_modern_log(const char *fmt, ...);
void cpp_modern_window_setup(HWND hwnd);
bool cpp_modern_window_activate(HWND hwnd, bool active);
bool cpp_modern_display_exclusive();
int WINAPI cpp_modern_choose_pixel_format(HDC dc, const PIXELFORMATDESCRIPTOR *pfd);
void cpp_modern_gl_viewport(int x, int y, int w, int h);
bool cpp_modern_display_map(int *cw, int *ch, double *scale, int *off_x, int *off_y, bool *menu_shift);
void cpp_modern_gl_read_pixels(int x, int y, int w, int h, unsigned format, unsigned type, void *data);
BOOL cpp_modern_swap_buffers(HDC dc);
BOOL cpp_modern_screen_to_client(HWND hwnd, POINT *p);
BOOL cpp_modern_client_to_screen(HWND hwnd, POINT *p);
void cpp_modern_request_capture(const char *path, bool full);
bool cpp_modern_capture_pending();
bool cpp_modern_capture_wanted();
void cpp_modern_capture_bgra(const unsigned char *bgra, int w, int h);
void cpp_modern_set_agent_cursor(int client_x, int client_y);
void cpp_modern_get_agent_cursor(int *client_x, int *client_y);
void cpp_modern_brightness(HWND wnd, int cw, int ch);
void cpp_modern_speed_badge(HDC dc, int cw, int ch, int off_x, int off_y, double scale);
float cpp_modern_brightness_pass_gamma(HWND wnd);
float cpp_modern_speed_badge_factor();
#define DH_CPP(call) \
    if (!rs_host_display_on()) \
        return call
#else
#define DH_CPP(call)
#endif

// ---- host.cpp's public names ----
void modern_host_init()
{
    rs_host_display_init();
#ifndef RUST_HOST_DISPLAY_RETIRED
    if (!rs_host_display_on())
        cpp_modern_host_init();
#endif
}

void modern_log(const char *fmt, ...)
{
    char msg[2048];
    va_list ap;
    va_start(ap, fmt);
    int r = _vsnprintf(msg, sizeof msg - 1, fmt, ap);
    va_end(ap);
    msg[r < 0 ? sizeof msg - 1 : r] = 0;
#ifndef RUST_HOST_DISPLAY_RETIRED
    if (!rs_host_display_on()) {
        cpp_modern_log("%s", msg);
        return;
    }
#endif
    rs_host_display_log(msg);
}

void *modern_sum_va(unsigned int sum_addr) { DH_CPP(cpp_modern_sum_va(sum_addr)); return rs_host_display_sum_va(sum_addr); }
bool modern_host() { DH_CPP(cpp_modern_host()); return rs_host_display_host() != 0; }
const char *modern_dir() { DH_CPP(cpp_modern_dir()); return rs_host_display_dir(); }
const char *modern_ini_path() { DH_CPP(cpp_modern_ini_path()); return rs_host_display_ini_path(); }
const char *modern_save_folder() { DH_CPP(cpp_modern_save_folder()); return rs_host_display_save_folder(); }
int modern_ini_int(const char *section, const char *key, int def)
{
    DH_CPP(cpp_modern_ini_int(section, key, def));
    return rs_host_display_ini_int(section, key, def);
}
void modern_ini_str(const char *section, const char *key, const char *def, char *out, int size)
{
    DH_CPP(cpp_modern_ini_str(section, key, def, out, size));
    rs_host_display_ini_str(section, key, def, out, size);
}

// ---- display.cpp's ----
bool modern_display_exclusive() { DH_CPP(cpp_modern_display_exclusive()); return rs_host_display_exclusive() != 0; }
bool modern_display_map(int *cw, int *ch, double *scale, int *off_x, int *off_y, bool *menu_shift)
{
    DH_CPP(cpp_modern_display_map(cw, ch, scale, off_x, off_y, menu_shift));
    int shift = 0;
    if (!rs_host_display_map(cw, ch, scale, off_x, off_y, &shift))
        return false;
    *menu_shift = shift != 0;
    return true;
}
void modern_window_setup(HWND hwnd) { DH_CPP(cpp_modern_window_setup(hwnd)); rs_host_display_window_setup(hwnd); }
bool modern_window_activate(HWND hwnd, bool active)
{
    DH_CPP(cpp_modern_window_activate(hwnd, active));
    return rs_host_display_window_activate(hwnd, active ? 1 : 0) != 0;
}
int WINAPI modern_choose_pixel_format(HDC dc, const PIXELFORMATDESCRIPTOR *pfd)
{
    DH_CPP(cpp_modern_choose_pixel_format(dc, pfd));
    return rs_host_display_choose_pixel_format(dc, pfd);
}
void modern_gl_viewport(int x, int y, int w, int h) { DH_CPP(cpp_modern_gl_viewport(x, y, w, h)); rs_host_display_gl_viewport(x, y, w, h); }
void modern_gl_read_pixels(int x, int y, int w, int h, unsigned format, unsigned type, void *data)
{
    DH_CPP(cpp_modern_gl_read_pixels(x, y, w, h, format, type, data));
    rs_host_display_gl_read_pixels(x, y, w, h, format, type, data);
}
void modern_request_capture(const char *path, bool full)
{
    DH_CPP(cpp_modern_request_capture(path, full));
    rs_host_display_request_capture(path, full ? 1 : 0);
}
bool modern_capture_pending() { DH_CPP(cpp_modern_capture_pending()); return rs_host_display_capture_pending() != 0; }
bool modern_capture_wanted() { DH_CPP(cpp_modern_capture_wanted()); return rs_host_display_capture_wanted() != 0; }
void modern_capture_bgra(const unsigned char *bgra, int w, int h) { DH_CPP(cpp_modern_capture_bgra(bgra, w, h)); rs_host_display_capture_bgra(bgra, w, h); }
void modern_set_agent_cursor(int x, int y) { DH_CPP(cpp_modern_set_agent_cursor(x, y)); rs_host_display_set_agent_cursor(x, y); }
void modern_get_agent_cursor(int *x, int *y) { DH_CPP(cpp_modern_get_agent_cursor(x, y)); rs_host_display_get_agent_cursor(x, y); }
BOOL modern_swap_buffers(HDC dc) { DH_CPP(cpp_modern_swap_buffers(dc)); return rs_host_display_swap_buffers(dc); }
BOOL modern_screen_to_client(HWND hwnd, POINT *p) { DH_CPP(cpp_modern_screen_to_client(hwnd, p)); return rs_host_display_screen_to_client(hwnd, p); }
BOOL modern_client_to_screen(HWND hwnd, POINT *p) { DH_CPP(cpp_modern_client_to_screen(hwnd, p)); return rs_host_display_client_to_screen(hwnd, p); }

// ---- gamma.cpp's ----
void modern_brightness(HWND wnd, int cw, int ch) { DH_CPP(cpp_modern_brightness(wnd, cw, ch)); rs_host_display_brightness(wnd, cw, ch); }
float modern_brightness_pass_gamma(HWND wnd) { DH_CPP(cpp_modern_brightness_pass_gamma(wnd)); return rs_host_display_brightness_pass_gamma(wnd); }
float modern_speed_badge_factor() { DH_CPP(cpp_modern_speed_badge_factor()); return rs_host_display_speed_badge_factor(); }
void modern_speed_badge(HDC dc, int cw, int ch, int off_x, int off_y, double scale)
{
    DH_CPP(cpp_modern_speed_badge(dc, cw, ch, off_x, off_y, scale));
    rs_host_display_speed_badge(dc, cw, ch, off_x, off_y, scale);
}

#endif
