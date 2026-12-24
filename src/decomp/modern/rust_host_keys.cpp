// The Rust port, round 14 stage 2 (2026-12-22, src/rust/notes/keys_host.md): the glue of the keys host, modern/keys.cpp and
// experimental/controller.cpp in Rust (src/rust/pathfinding/src/host_keys.rs, host_keys/controller.rs). Not original code.
//
// Under RUST_HOST_KEYS this file defines the public names the game, the harness and the other host units call
// (modern_key_bind ... modern_keys_init, exp_controller_init / _frame, ExpControllerSetSynthetic / ExpControllerSyntheticDone)
// and picks the side with [Debug] RustHost: 1 the Rust (rs_host_keys_*), 0 the C++ reference bodies, which keys.cpp and
// controller.cpp then name cpp_* (src/rust/notes/host-cnames.md). Under RUST_HOST_KEYS_RETIRED (link-build --retire host_keys)
// the two units are compiled out and the public names call the Rust alone.
//
// It also gives the Rust its calls into the C++ side (host_keys_c_*): the host's settings, log and HostTrace (modern/host.cpp,
// host_trace.cpp), exp_log and exp_ini_* (experimental/exp_config.cpp), the game's input (key_mark, mouse_mark_button,
// mouse_set_pos, os_*), the console, the cheat keys, and the addresses of the globals it reads and writes.
#if defined(MODERN_BUILD) && defined(RUST_HOST_KEYS) && !defined(RUST_HOST_KEYS_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>
#include "modern/modern.h"
#include "vsdk/os/os.h"
#include "vsdk/os/key.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/console.h"
#include "vsdk/os/frametime.h"
#include "summoner/summoner.h"
#ifdef FIXED_BUILD
#include "experimental/experimental.h"
#endif

extern int key_layout;   // 0x25daa50 (vsdk/unnamed_key_0x5093a0.cpp)

extern "C" {
// The Rust (host_keys.rs, host_keys/controller.rs).
void rs_host_keys_init();
int rs_host_keys_bind(int code);
int rs_host_keys_physical(int code);
void rs_host_keys_mark_raw(int code, int down);
void rs_host_keys_mouse_button(int button, int down);
void rs_host_keys_agent_speed(int on);
float rs_host_keys_speed_active();
int rs_host_keys_speed_badge();
void rs_host_keys_controller_init();
void rs_host_keys_controller_frame();
void rs_host_keys_set_synthetic(int lx, int ly, int rx, int ry, unsigned buttons, unsigned long ms);
int rs_host_keys_synthetic_done();
}

#ifdef RUST_HOST_KEYS_RETIRED
#define HK_RUST() 1
#else
#define HK_RUST() (modern_rust_host() != 0)
// The C++ reference bodies (keys.cpp, controller.cpp under RUST_HOST_KEYS).
void cpp_modern_keys_init();
int cpp_modern_key_bind(int code);
int cpp_modern_key_physical(int code);
void cpp_modern_mouse_button(int button, bool down);
void cpp_modern_key_mark_raw(int code, int down);
void cpp_modern_keys_agent_speed(bool on);
float cpp_modern_keys_speed_active();
bool cpp_modern_keys_speed_badge();
#ifdef FIXED_BUILD
void cpp_exp_controller_init();
void cpp_exp_controller_frame();
extern "C" void __cdecl cpp_ExpControllerSetSynthetic(int lx, int ly, int rx, int ry, unsigned buttons, unsigned long ms);
extern "C" int __cdecl cpp_ExpControllerSyntheticDone();
#endif
#endif

// ---- the public names ------------------------------------------------------------------------------------------------

void modern_keys_init()
{
    if (HK_RUST()) rs_host_keys_init();
#ifndef RUST_HOST_KEYS_RETIRED
    else cpp_modern_keys_init();
#endif
}

int modern_key_bind(int code)
{
#ifndef RUST_HOST_KEYS_RETIRED
    if (!HK_RUST()) return cpp_modern_key_bind(code);
#endif
    return rs_host_keys_bind(code);
}

int modern_key_physical(int code)
{
#ifndef RUST_HOST_KEYS_RETIRED
    if (!HK_RUST()) return cpp_modern_key_physical(code);
#endif
    return rs_host_keys_physical(code);
}

void modern_mouse_button(int button, bool down)
{
#ifndef RUST_HOST_KEYS_RETIRED
    if (!HK_RUST()) { cpp_modern_mouse_button(button, down); return; }
#endif
    rs_host_keys_mouse_button(button, down ? 1 : 0);
}

void modern_key_mark_raw(int code, int down)
{
#ifndef RUST_HOST_KEYS_RETIRED
    if (!HK_RUST()) { cpp_modern_key_mark_raw(code, down); return; }
#endif
    rs_host_keys_mark_raw(code, down);
}

void modern_keys_agent_speed(bool on)
{
#ifndef RUST_HOST_KEYS_RETIRED
    if (!HK_RUST()) { cpp_modern_keys_agent_speed(on); return; }
#endif
    rs_host_keys_agent_speed(on ? 1 : 0);
}

float modern_keys_speed_active()
{
#ifndef RUST_HOST_KEYS_RETIRED
    if (!HK_RUST()) return cpp_modern_keys_speed_active();
#endif
    return rs_host_keys_speed_active();
}

bool modern_keys_speed_badge()
{
#ifndef RUST_HOST_KEYS_RETIRED
    if (!HK_RUST()) return cpp_modern_keys_speed_badge();
#endif
    return rs_host_keys_speed_badge() != 0;
}

#ifdef FIXED_BUILD
void exp_controller_init()
{
#ifndef RUST_HOST_KEYS_RETIRED
    if (!HK_RUST()) { cpp_exp_controller_init(); return; }
#endif
    rs_host_keys_controller_init();
}

void exp_controller_frame()
{
#ifndef RUST_HOST_KEYS_RETIRED
    if (!HK_RUST()) { cpp_exp_controller_frame(); return; }
#endif
    rs_host_keys_controller_frame();
}

extern "C" __declspec(dllexport) void __cdecl ExpControllerSetSynthetic(int lx, int ly, int rx, int ry, unsigned buttons, unsigned long ms)
{
#ifndef RUST_HOST_KEYS_RETIRED
    if (!HK_RUST()) { cpp_ExpControllerSetSynthetic(lx, ly, rx, ry, buttons, ms); return; }
#endif
    rs_host_keys_set_synthetic(lx, ly, rx, ry, buttons, ms);
}

extern "C" __declspec(dllexport) int __cdecl ExpControllerSyntheticDone()
{
#ifndef RUST_HOST_KEYS_RETIRED
    if (!HK_RUST()) return cpp_ExpControllerSyntheticDone();
#endif
    return rs_host_keys_synthetic_done();
}
#endif

// ---- the Rust's calls into the C++ side ------------------------------------------------------------------------------

struct host_keys_globals {
    int *gameseq_state_cur, *game_flags;
    float *frametime_divisor;
    int *key_layout, *mouse_screen_w, *mouse_screen_h;
    bool *mouse_inited;
    int *game_mouse_x, *game_mouse_y, *mouse_x, *mouse_y;
};

extern "C" {
void host_keys_c_log(const char *s) { modern_log("%s", s); }
#ifdef FIXED_BUILD
void host_keys_c_exp_log(const char *s) { exp_log("%s", s); }
#ifndef RUST_HOST_KEYS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int host_keys_c_exp_ini_int(const char *sec, const char *key, int def) { return exp_ini_int(sec, key, def); }
int host_keys_c_exp_ini_string(const char *sec, const char *key, const char *def, char *out, int n) { return exp_ini_string(sec, key, def, out, n); }
void host_keys_c_cheats_load_keys() { exp_cheats_load_keys(); }
void host_keys_c_cheat_key(int scan) { exp_cheat_key(scan); }
#endif
#else
void host_keys_c_exp_log(const char *) {}
int host_keys_c_exp_ini_int(const char *, const char *, int def) { return def; }
int host_keys_c_exp_ini_string(const char *, const char *, const char *def, char *out, int n) { lstrcpynA(out, def, n); return 0; }
void host_keys_c_cheats_load_keys() {}
void host_keys_c_cheat_key(int) {}
#endif
int host_keys_c_host() { return modern_host() ? 1 : 0; }
const char *host_keys_c_ini_path() { return modern_ini_path(); }
const char *host_keys_c_dir() { return modern_dir(); }
int host_keys_c_ini_int(const char *sec, const char *key, int def) { return modern_ini_int(sec, key, def); }
void host_keys_c_ini_str(const char *sec, const char *key, const char *def, char *out, int size) { modern_ini_str(sec, key, def, out, size); }
int host_keys_c_trace_on() { return modern_host_trace_on() ? 1 : 0; }
#ifdef RUST_HARNESS_RETIRED     // round 15: the Rust writer's own entry (repro_host/host_trace.rs)
void rs_host_trace_line(const char *line);
void host_keys_c_trace(const char *s) { rs_host_trace_line(s); }
#else
void host_keys_c_trace(const char *s) { modern_host_trace("%s", s); }
#endif
#ifndef RUST_HOST_KEYS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void host_keys_c_key_mark(int code, int down, int latency) { key_mark(code, down, latency); }
#endif
void host_keys_c_mouse_mark_button(int button, int down) { mouse_mark_button(button, down != 0); }
#ifndef RUST_HOST_KEYS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void host_keys_c_mouse_set_pos(int x, int y) { mouse_set_pos(x, y); }
HWND host_keys_c_main_wnd() { return os_get_main_wnd(); }
#endif
int host_keys_c_foreground() { return os_foreground() ? 1 : 0; }
#ifndef RUST_HOST_KEYS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void host_keys_c_add_msg_handler(void (*h)(UINT, WPARAM, LPARAM)) { os_add_msg_handler(h); }
#endif
int host_keys_c_execute_command_line(const char *line) { return execute_command_line(line); }
const host_keys_globals *host_keys_c_globals()
{
    static const host_keys_globals g = { &gameseq_state_cur, &game_flags, &frametime_divisor, &key_layout, &mouse_screen_w,
                                         &mouse_screen_h, &mouse_inited, &game_mouse_x, &game_mouse_y, &mouse_x, &mouse_y };
    return &g;
}
}

#endif
