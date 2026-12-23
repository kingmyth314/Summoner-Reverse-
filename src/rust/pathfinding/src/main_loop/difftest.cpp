// The differential test of the Rust port's main_loop module (2026-12-20, round 12; src/rust/notes/main_loop.md): the
// C++ reference bodies (cpp_<name>, the units under RUST_MAIN_LOOP) against the Rust exports (rs_main_loop_<name>) on
// random fake worlds. Built and run by tools/rust-main_loop-difftest.mjs. Not original code; no game files.
//
// Every function the bodies call in other code is a mock that logs its name and its arguments in order: the hand-written
// ones below (those that write out-values or whose return value steers the body), and for every other one a mock the
// .mjs generates from the demangled name (arguments by type: integers by value, `char const*` by content, floats by
// value, pointers into the stack as "local", other pointers by address), which returns 0 or 1. The two sides must leave
// the same log, the same globals and the same return value. The public names of the ported functions are defined here as
// the C++ references, so the C++ bodies' nested calls run C++; the Rust's nested calls are Rust-internal.
//
// Modes (argv[3]): "frame" (default: the 18 sequencer functions on random worlds), "wait N" (frametime_wait_us with the
// Win32 timer functions mocked; N picks which of them exist; its statics are per process), "crash" (RecordExceptionInfo
// and hprintf on a made-up exception record, both sides in one process, real Win32, the two report texts compared with
// the time line masked).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <stddef.h>
#include <windows.h>
#include "vsdk/os/os.h"
#include "vsdk/os/console.h"
#include "vsdk/os/cmdline.h"
#include "vsdk/os/registry.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/exceptionhandler.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/vfile/file.h"
#include "vsdk/gr/gr.h"
#include "engine/objects/living_entity.h"
#include "engine/camera/camera.h"
#include "engine/ai/boss_ai.h"
#include "engine/rendering/levelrender.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/conversation.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/multisave.h"
#include "summoner/interface/new_pxochat.h"
#include "experimental/experimental.h"
#include "modern/modern.h"
#include "engine/rust/main_loop_rust.h"

// ---- the log and the per-case return stream --------------------------------------------------------------------
static char g_log[1 << 17];
static size_t g_len;
static bool g_in_case;
static void L(const char *fmt, ...)
{
    if (!g_in_case)
        return;
    va_list a;
    va_start(a, fmt);
    if (g_len < sizeof g_log - 512) {
        int n = vsnprintf(g_log + g_len, sizeof g_log - g_len, fmt, a);
        if (n > 0)
            g_len += (size_t)n;
        if (g_len > sizeof g_log - 1)
            g_len = sizeof g_log - 1;
    }
    va_end(a);
}
static unsigned long long g_ret, g_world;
static unsigned long long xs(unsigned long long *s)
{
    unsigned long long x = *s;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    return *s = x;
}
static int ri(int lo, int hi) { return lo + (int)(xs(&g_ret) % (unsigned long long)(hi - lo + 1)); }
static bool rb(int pct) { return (int)(xs(&g_ret) % 100) < pct; }
static int wi(int lo, int hi) { return lo + (int)(xs(&g_world) % (unsigned long long)(hi - lo + 1)); }
static bool wb(int pct) { return (int)(xs(&g_world) % 100) < pct; }
static float wf(float lo, float hi) { return lo + (hi - lo) * (float)(xs(&g_world) % 100000) / 100000.0f; }

static char *g_stack_lo, *g_stack_hi;   // the case's stack range: pointers into it print as "local"
static const char *P(const void *p, char *buf)
{
    if (!p)
        return "null";
    if ((char *)p >= g_stack_lo && (char *)p < g_stack_hi)
        return "local";
    snprintf(buf, 32, "%p", p);
    return buf;
}

// ---- the generated mocks' entry (tools/rust-main_loop-difftest.mjs writes the table and the stubs) -------------------
struct mock_regs {
    unsigned long long r[4];
    double x[4];
    unsigned long long s[4];
};
struct mock_desc {
    const char *name;   // demangled
    const char *kinds;  // one letter per argument slot: t this, i int, h short, c char, b bool, f float, d double, s string, p pointer, v by-value struct
};
extern "C" const mock_desc difftest_mocks[];
extern "C" unsigned long long difftest_mock(int idx, mock_regs *m)
{
    const mock_desc &d = difftest_mocks[idx];
    if (g_in_case) {
        char line[1024];
        int n = snprintf(line, sizeof line, "%s:", d.name);
        for (int k = 0; d.kinds[k] && k < 8 && n < (int)sizeof line - 300; k++) {
            unsigned long long v = k < 4 ? m->r[k] : m->s[k - 4];
            double x = k < 4 ? m->x[k] : 0.0;
            char pb[32];
            switch (d.kinds[k]) {
            case 'i': n += snprintf(line + n, sizeof line - n, " %d", (int)v); break;
            case 'h': n += snprintf(line + n, sizeof line - n, " %d", (int)(short)v); break;
            case 'c': n += snprintf(line + n, sizeof line - n, " %d", (int)(signed char)v); break;
            case 'b': n += snprintf(line + n, sizeof line - n, " %d", (int)(unsigned char)v); break;
            case 'f': {
                float f;
                if (k < 4) {
                    unsigned long long b;
                    memcpy(&b, &x, 8);
                    unsigned int lo = (unsigned int)b;
                    memcpy(&f, &lo, 4);
                } else {
                    unsigned int lo = (unsigned int)v;
                    memcpy(&f, &lo, 4);
                }
                n += snprintf(line + n, sizeof line - n, " %a", (double)f);
                break;
            }
            case 'd': n += snprintf(line + n, sizeof line - n, " %a", k < 4 ? x : 0.0); break;
            case 's': n += snprintf(line + n, sizeof line - n, " \"%.200s\"", v ? (const char *)v : "(null)"); break;
            case 'v': n += snprintf(line + n, sizeof line - n, " {struct}"); break;
            default: n += snprintf(line + n, sizeof line - n, " %s", P((const void *)v, pb)); break;
            }
        }
        L("%s\n", line);
    }
    return (unsigned long long)ri(0, 1);
}

// ---- hand-written mocks ----------------------------------------------------------------------------------------
static char pb1[32], pb2[32], pb3[32];
static const char *const savefolders[] = { NULL, "savetest", "saves\\x" };
const char *modern_save_folder() { const char *r = savefolders[ri(0, 2)]; L("modern_save_folder -> %s\n", r ? r : "null"); return r; }
int GameTick() { int r = rb(35) ? 3 : ri(0, 2); L("GameTick -> %d\n", r); return r; }
int interface_get_screen() { static const int s[] = { 0, 4, 9, 13, 20, 3, 21 }; int r = s[ri(0, 6)]; L("interface_get_screen -> %d\n", r); return r; }
int gr_load_font(const char *name, int n) { int r = ri(-1, 9); L("gr_load_font \"%s\" %d -> %d\n", name, n, r); return r; }
int file_add_path(const char *dir, const char *exts) { int r = ri(0, 40); L("file_add_path \"%s\" \"%s\" -> %d\n", dir, exts, r); return r; }
int timer_get(int scale) { int r = ri(0, 100000); L("timer_get %d -> %d\n", scale, r); return r; }
int gr_get_video_memory_mb() { int r = ri(4, 12); L("gr_get_video_memory_mb -> %d\n", r); return r; }
int exp_repro_game_seed() { int r = ri(-1, 5); L("exp_repro_game_seed -> %d\n", r); return r; }
int exp_ini_int(const char *s, const char *k, int def) { int r = ri(0, 1); L("exp_ini_int \"%s\" \"%s\" %d -> %d\n", s, k, def, r); return r; }
int level_script_load_steps(const char *name) { int r = ri(0, 50); L("level_script_load_steps \"%s\" -> %d\n", name, r); return r; }
int snd_get_handle(const char *name, float a, float b, float c, int d, bool e)
{
    int r = ri(0, 30);
    L("snd_get_handle \"%s\" %a %a %a %d %d -> %d\n", name, (double)a, (double)b, (double)c, d, e, r);
    return r;
}
int snd_play_streamed(int h, float v, float p) { int r = ri(-1, 30); L("snd_play_streamed %d %a %a -> %d\n", h, (double)v, (double)p, r); return r; }
float fog_get_near_current() { float r = (float)ri(0, 5000) / 7.0f; L("fog_get_near_current -> %a\n", (double)r); return r; }
float fog_get_far_current() { float r = (float)ri(0, 5000) / 3.0f; L("fog_get_far_current -> %a\n", (double)r); return r; }
int conversation_controller::frame() { int r = ri(0, 1); L("conversation_controller::frame %s -> %d\n", P(this, pb1), r); return r; }
int CmdLineParam::get_arg_int() { int r = ri(-5, 70000); L("CmdLineParam::get_arg_int %s -> %d\n", P(this, pb1), r); return r; }
int os_registry_read_dword(const char *sec, const char *key, DWORD *out, DWORD def)
{
    static const DWORD vals[] = { 640, 480, 800, 600, 1024, 768, 1366, 0, 2, 1, 3, (DWORD)-1, 7, 479, 639 };
    int r = ri(0, 2) ? 0 : 1;
    if (r == 0)
        *out = rb(25) ? def : vals[ri(0, 14)];
    else
        *out = def;   // the real function stores the default on failure (registry.cpp)
    L("os_registry_read_dword %s \"%s\" %s %u -> %d (%u)\n", sec ? sec : "null", key, P(out, pb1), def, r, *out);
    return r;
}
void os_registry_read_string(const char *sec, const char *key, char *out, const char *def)
{
    static const char *const sc[] = { "DirectSound", "EAX", "No Sound", "", "eax", "nO sOUND", "Aureal" };
    static const char *const vc[] = { "None", "3DFX Voodoo", "Direct 3D HAL", "none", "GeForce", "Direct 3D 3DFX" };
    const char *v = rb(20) ? def : !strcmp(key, "Soundcard") ? sc[ri(0, 6)] : vc[ri(0, 5)];
    strcpy(out, v);
    L("os_registry_read_string %s \"%s\" %s \"%s\" -> \"%s\"\n", sec ? sec : "null", key, P(out, pb1), def, out);
}
char *file_get_full_dir(int path, char *out)
{
    static const char *const d[] = { "C:\\Games\\Summoner", "", "D:\\x y\\z" };
    strcpy(out, d[ri(0, 2)]);
    L("file_get_full_dir %d %s -> \"%s\"\n", path, P(out, pb1), out);
    return out;
}
char *file_make_path(int id, const char *name, char *out)
{
    strcpy(out, rb(50) ? "C:\\Games\\Summoner" : "E:\\inst");
    L("file_make_path %d %s %s -> \"%s\"\n", id, name ? name : "null", P(out, pb1), out);
    return out;
}
void file_change_ext(char *out, const char *name, const char *ext)
{
    snprintf(out, 64, "%.40s%s", name, ext);
    L("file_change_ext %s \"%s\" \"%s\" -> \"%s\"\n", P(out, pb1), name, ext, out);
}
// level_script_read_town_characters is gameplay.cpp's own (another lane's parser): it runs for real on both sides, over
// the generated TextFile mocks.
int File::size(const char *name, int path)
{
    static const int s[] = { 0x40, 0x3f, 0x41, 0, -1, 12, 0x1000, -100 };
    int r = s[ri(0, 7)];
    L("File::size %s %s %d -> %d\n", P(this, pb1), name ? name : "null", path, r);
    return r;
}
int File::read(void *buf, int n, int a, int b)
{
    L("File::read %s %s %d %d %d\n", P(this, pb1), P(buf, pb2), n, a, b);
    unsigned char *p = (unsigned char *)buf;
    for (int i = 0; i < n && i < 0x40; i++) {
        static const unsigned char bytes[] = { 0, 1, 2, 0xff, 0x80, 0x3f };
        p[i] = bytes[ri(0, 5)];
    }
    return n;
}
// The fog timer: the C++ static and the Rust static both start at -1; the mocks act on the value as the real class does.
GameTimer::GameTimer() { value = -1; }   // the C++ static's first-call constructor (as timestamp.cpp)
bool GameTimer::valid() { bool r = rb(30) ? true : value >= 0; L("GameTimer::valid %d -> %d\n", value, r); return r; }
int GameTimer::GetElapsedTime() { int r = ri(0, 20000); L("GameTimer::GetElapsedTime %d -> %d\n", value, r); return r; }
void GameTimer::SetTimeout(int ms) { L("GameTimer::SetTimeout %d %d\n", value, ms); value = 1000 + ms; }
void GameTimer::invalidate() { L("GameTimer::invalidate %d\n", value); value = -1; }
static void logv(const char *what, const float *v, int n)
{
    L("  %s", what);
    for (int i = 0; i < n; i++)
        L(" %a", (double)v[i]);
    L("\n");
}
void snd_change_listener(vector3 *pos, vector3 *vel, matrix *orient)
{
    L("snd_change_listener\n");
    logv("pos", (float *)pos, 3);
    logv("vel", (float *)vel, 3);
    logv("orient", (float *)orient, 9);
}
void vfx_get_camera(vector3 *pos, quaternion *rot)
{
    float *p = (float *)pos, *q = (float *)rot;
    for (int i = 0; i < 3; i++)
        p[i] = (float)ri(-1000, 1000) / 64.0f;
    for (int i = 0; i < 4; i++)
        q[i] = (float)ri(-1000, 1000) / 1000.0f;
    L("vfx_get_camera %s %s\n", P(pos, pb1), P(rot, pb2));
}
void quaternion::to_matrix_b(matrix *out) const
{
    const float *q = (const float *)this;
    float *m = (float *)out;
    logv("to_matrix_b q", q, 4);
    for (int i = 0; i < 9; i++)
        m[i] = q[i % 4] * (float)(i + 1) + (float)ri(-3, 3);
}
matrix matrix::operator*(const matrix &b) const
{
    const float *a = (const float *)this, *c = (const float *)&b;
    logv("matrix* a", a, 9);
    logv("matrix* b", c, 9);
    matrix r;
    float *o = (float *)&r;
    for (int i = 0; i < 3; i++)
        for (int j = 0; j < 3; j++)
            o[i * 3 + j] = a[i * 3] * c[j] + a[i * 3 + 1] * c[3 + j] + a[i * 3 + 2] * c[6 + j];
    return r;
}
void gr_setup_3d(matrix *orient, vector3 *pos, float fov, bool a, int b)
{
    L("gr_setup_3d %a %d %d\n", (double)fov, a, b);
    logv("orient", (float *)orient, 9);
    logv("pos", (float *)pos, 3);
}
void world_mouse_frame(unsigned int *input, vector3 *pos)
{
    L("world_mouse_frame %s\n", P(input, pb1));
    logv("pos", (float *)pos, 3);
}
// printf (the "SYSTEM INIT TIME" line): logged instead of written.
extern "C" int printf(const char *fmt, ...)
{
    char b[512];
    va_list a;
    va_start(a, fmt);
    int n = vsnprintf(b, sizeof b, fmt, a);
    va_end(a);
    L("printf \"%s\"\n", b);
    return n;
}
// The Rust formats the line itself (glue::cfmt, round 15) and hands it to fwrite: logged as the same printf.
extern "C" size_t fwrite(const void *p, size_t size, size_t n, FILE *)
{
    L("printf \"%.*s\"\n", (int)(size * n), (const char *)p);
    return n;
}
// The Win32 calls the units make through import pointers, redirected by the .mjs (llvm-objcopy) to these.
static BOOL WINAPI mock_CreateProcessA(LPCSTR app, LPSTR cmd, LPSECURITY_ATTRIBUTES, LPSECURITY_ATTRIBUTES, BOOL inherit, DWORD flags,
                                       LPVOID env, LPCSTR dir, LPSTARTUPINFOA si, LPPROCESS_INFORMATION pi)
{
    unsigned h = 2166136261u;
    for (size_t i = 0; i < sizeof *si; i++)
        h = (h ^ ((unsigned char *)si)[i]) * 16777619u;
    L("CreateProcessA %s \"%s\" %d %#lx %s %s si %08x %s\n", app ? app : "null", cmd, inherit, (unsigned long)flags,
      env ? "env" : "null", dir ? dir : "null", h, P(pi, pb1));
    return rb(50);
}
static LPTOP_LEVEL_EXCEPTION_FILTER g_filter;
static LPTOP_LEVEL_EXCEPTION_FILTER WINAPI mock_SetUnhandledExceptionFilter(LPTOP_LEVEL_EXCEPTION_FILTER f)
{
    L("SetUnhandledExceptionFilter %s\n", f ? "filter" : "null");
    g_filter = f;
    return NULL;
}
extern "C" void *difftest_imp_CreateProcessA = (void *)mock_CreateProcessA;
extern "C" void *difftest_imp_SetUnhandledExceptionFilter = (void *)mock_SetUnhandledExceptionFilter;

// frametime_wait_us' Win32 calls (mode "wait"): which timer functions exist is fixed per process (its statics).
static int g_wait_mode;
static HANDLE WINAPI mock_CreateWaitableTimerExW(LPSECURITY_ATTRIBUTES, LPCWSTR, DWORD flags, DWORD access)
{
    L("CreateWaitableTimerExW %#lx %#lx\n", (unsigned long)flags, (unsigned long)access);
    return g_wait_mode == 3 ? NULL : (HANDLE)(intptr_t)0x1234;
}
static BOOL WINAPI mock_SetWaitableTimer(HANDLE h, const LARGE_INTEGER *due, LONG period, void *, void *, BOOL resume)
{
    BOOL r = rb(70);
    L("SetWaitableTimer %p %lld %ld %d -> %d\n", h, (long long)due->QuadPart, (long)period, resume, r);
    return r;
}
static HMODULE WINAPI mock_GetModuleHandleA(LPCSTR name) { L("GetModuleHandleA \"%s\"\n", name); return (HMODULE)(intptr_t)0x777; }
static FARPROC WINAPI mock_GetProcAddress(HMODULE m, LPCSTR name)
{
    FARPROC r = NULL;
    if (!strcmp(name, "CreateWaitableTimerExW") && (g_wait_mode == 0 || g_wait_mode == 3))
        r = (FARPROC)mock_CreateWaitableTimerExW;
    if (!strcmp(name, "SetWaitableTimer") && g_wait_mode != 2)
        r = (FARPROC)mock_SetWaitableTimer;
    L("GetProcAddress %p \"%s\" -> %s\n", m, name, r ? "fn" : "null");
    return r;
}
static DWORD WINAPI mock_WaitForSingleObject(HANDLE h, DWORD ms) { L("WaitForSingleObject %p %lu\n", h, (unsigned long)ms); return 0; }
extern "C" void *difftest_imp_GetModuleHandleA = (void *)mock_GetModuleHandleA;
extern "C" void *difftest_imp_GetProcAddress = (void *)mock_GetProcAddress;
extern "C" void *difftest_imp_WaitForSingleObject = (void *)mock_WaitForSingleObject;
extern "C" HMODULE WINAPI difftest_GetModuleHandleA(LPCSTR n) { return mock_GetModuleHandleA(n); }
extern "C" FARPROC WINAPI difftest_GetProcAddress(HMODULE m, LPCSTR n) { return mock_GetProcAddress(m, n); }
extern "C" DWORD WINAPI difftest_WaitForSingleObject(HANDLE h, DWORD ms) { return mock_WaitForSingleObject(h, ms); }

// RecordExceptionInfo as modern_crash_filter's callee in "frame" mode (the crash itself is mode "crash").
int RecordExceptionInfo(PEXCEPTION_POINTERS data, const char *message)
{
    int r = ri(0, 1);
    L("RecordExceptionInfo %s \"%s\" -> %d\n", P(data, pb1), message, r);
    return r;
}

// helper_a's device 1 C names (modern/rust_file_objects.cpp defines them the same way; that glue is not linked here).
#include <new>
extern "C" void file_objects_File_ctor(void *p) { new (p) File(); }
extern "C" void file_objects_File_dtor(void *p) { ((File *)p)->~File(); }

// ---- the world ------------------------------------------------------------------------------------------------------
alignas(16) static unsigned char fake_character[sizeof(Character)];
Character *cur_character = (Character *)fake_character;
extern int path_root, path_data, path_multicache, path_interface, path_maps_characters, path_maps_effects, path_maps_items,
    path_maps_levels, path_tables, path_scripts, path_tables_characterinfo, path_players, path_savegame, path_tables_levels,
    path_movies;
extern int font_small, font_main, font_bones_small, resolution_index;
extern bool cmdline_directsound3d, cmdline_flag_60ad6d, cmdline_flag_60ad6e, cmdline_eax, cmdline_pack;
extern int console_sound_handle, console_sound_buffer;
extern uint resolution_table[3][2];
extern float level_time;
extern int level_load_num_steps, level_load_start_time, gameplay_no_render_60a630, levelrender_d3d_vertex_buffer_pos;
extern bool move_target_decal_visible, Render_3d_obstacles;

struct wvar {
    const char *name;
    void *p;
    size_t n;
};
static wvar world[96];
static int nworld;
static void W(const char *name, void *p, size_t n) { world[nworld++] = { name, p, n }; }
static void world_list()
{
    const main_loop_data &d = main_loop_d;
    W("game_flags", d.m_game_flags, 4);
    W("mp_netgame_state", d.m_mp_netgame_state, 4);
    W("d3d_use_vertex_buffer", d.m_d3d_use_vertex_buffer, 1);
    W("d3d_vertex_buffer_pos", d.m_d3d_vertex_buffer_pos, 4);
    W("levelrender_d3d_vertex_buffer_pos", d.m_levelrender_d3d_vertex_buffer_pos, 4);
    W("level_session_time", d.m_level_session_time, 4);
    W("level_time", d.m_level_time, 4);
    W("reported_frametime", d.m_reported_frametime, 4);
    W("camera_view_pos", d.m_camera_view_pos, 12);
    W("camera_view_orient", d.m_camera_view_orient, 36);
    W("camera_fov", d.m_camera_fov, 4);
    W("cutscene_active_count", d.m_cutscene_active_count, 4);
    W("cutscene_frametime", d.m_cutscene_frametime, 4);
    W("player_input", d.m_player_input, 12);
    W("gameplay_no_render_60a630", d.m_gameplay_no_render_60a630, 4);
    W("move_target_decal_visible", d.m_move_target_decal_visible, 1);
    W("Render_3d_obstacles", d.m_Render_3d_obstacles, 1);
    W("cursor_visible", d.m_cursor_visible, 1);
    W("font_small", d.m_font_small, 4);
    W("font_main", d.m_font_main, 4);
    W("font_bones_small", d.m_font_bones_small, 4);
    for (int i = 0; i < 8; i++)
        W("level_mem[i]", d.m_level_mem[i], 4);
    W("level_filename", d.m_level_filename, 32);
    W("level_script_name", d.m_level_script_name, 32);
    W("level_prev_filename", d.m_level_prev_filename, 32);
    W("level_is_town", d.m_level_is_town, 1);
    W("level_load_num_steps", d.m_level_load_num_steps, 4);
    W("level_load_start_time", d.m_level_load_start_time, 4);
    for (int i = 0; i < 19; i++)
        W("paths[i]", d.m_paths[i], 4);
    W("resolution_index", d.m_resolution_index, 4);
    W("cmdline_directsound3d", d.m_cmdline_directsound3d, 1);
    W("cmdline_flag_60ad6d", d.m_cmdline_flag_60ad6d, 1);
    W("cmdline_flag_60ad6e", d.m_cmdline_flag_60ad6e, 1);
    W("cmdline_eax", d.m_cmdline_eax, 1);
    W("cmdline_pack", d.m_cmdline_pack, 1);
    W("console_sound_handle", d.m_console_sound_handle, 4);
    W("console_sound_buffer", d.m_console_sound_buffer, 4);
    W("Summoner_options", d.m_options, sizeof(SummonerOptions));
    W("resolution_table", d.m_resolution_table, 24);
    W("mp_net_port", d.m_mp_net_port, 2);
    W("ci_root_to_position", d.m_ci_root_to_position, 1);
    W("S3d_load_lightmaps", d.m_S3d_load_lightmaps, 1);
    W("gr_antialias_enabled", d.m_gr_antialias_enabled, 1);
    W("pxo_cfg_flags", d.m_pxo_cfg_flags, 4);
    W("pxo_run_updater_on_exit", d.m_pxo_run_updater_on_exit, 4);
    W("calling_a_command_function", d.m_calling_a_command_function, 4);
    W("doing_help_for_comand", d.m_doing_help_for_comand, 4);
    W("checking_status_for_command", d.m_checking_status_for_command, 4);
    W("command_argument_float", d.m_command_argument_float, 4);
    W("string_buffer", d.m_string_buffer, 256);
    W("next_arg", d.m_next_arg, 64);
    W("cur_character->layer", &cur_character->layer, 4);
}
static void randomize_world()
{
    const main_loop_data &d = main_loop_d;
    for (int i = 0; i < nworld; i++) {
        unsigned char *p = (unsigned char *)world[i].p;
        for (size_t k = 0; k < world[i].n; k++)
            p[k] = (unsigned char)wi(0, 255);
    }
    static const int flags[] = { 0, 1, 2, 0x20, 0x21, 0x22, 0x80, 0x100, 0x101, 0x400, 0x4000, 0x4121, 0x502 };
    *d.m_game_flags = flags[wi(0, 12)] | (wb(30) ? wi(0, 0xffff) : 0);
    *d.m_mp_netgame_state = wi(3, 7);
    *d.m_d3d_use_vertex_buffer = wb(50);
    *d.m_level_session_time = wf(0, 500);
    *d.m_level_time = wf(0, 5000);
    *d.m_reported_frametime = wf(0, 0.25f);
    for (int i = 0; i < 3; i++)
        d.m_camera_view_pos[i] = wf(-500, 500);
    for (int i = 0; i < 9; i++)
        d.m_camera_view_orient[i] = wf(-1, 1);
    *d.m_camera_fov = wf(0.5f, 1.5f);
    *d.m_cutscene_active_count = wb(30) ? wi(1, 3) : 0;
    *d.m_cutscene_frametime = wf(0, 0.1f);
    *d.m_gameplay_no_render_60a630 = wi(0, 2);
    *d.m_move_target_decal_visible = wb(50);
    *d.m_Render_3d_obstacles = wb(50);
    *d.m_cursor_visible = wb(50);
    strcpy(d.m_level_filename, wb(50) ? "masad" : "lenele1d");
    strcpy(d.m_level_script_name, wb(50) ? "masad" : "lenele1d");
    strcpy(d.m_level_prev_filename, "worldmap1");
    *d.m_level_is_town = wb(50);
    *d.m_resolution_index = wi(0, 3);
    uint def[3][2] = { { 640, 480 }, { 800, 600 }, { 1024, 768 } };
    memcpy(d.m_resolution_table, def, sizeof def);
    *d.m_cmdline_directsound3d = wb(20);
    *d.m_cmdline_flag_60ad6d = wb(10);
    *d.m_cmdline_flag_60ad6e = wb(10);
    *d.m_cmdline_eax = wb(20);
    *d.m_cmdline_pack = wb(50);
    *d.m_ci_root_to_position = wb(50);
    *d.m_S3d_load_lightmaps = wb(50);
    *d.m_gr_antialias_enabled = wb(50);
    *d.m_pxo_run_updater_on_exit = wb(50);
    *d.m_calling_a_command_function = wb(60);
    *d.m_doing_help_for_comand = wb(40);
    *d.m_checking_status_for_command = wb(40);
    *d.m_command_argument_float = wf(0.5f, 2.5f);
    snprintf(d.m_next_arg, 64, "%s", wb(50) ? "wolong_caverns_speartrap_up" : "nosuch");
    memset(d.m_string_buffer, 0, 256);
    // Summoner_options: random bytes kept (bools from a file can hold any byte); floats made finite.
    SummonerOptions *o = d.m_options;
    o->gamma_correction = wf(0.7f, 2.2f);
    o->sfx_volume = wf(0, 1);
    o->music_volume = wf(0, 1);
    o->camera_speed = wf(1, 2);
}

// ---- the cases -----------------------------------------------------------------------------------------------------
enum { T_STATE_GAME_FRAME, T_GAME_RENDER_FRAME, T_LEVEL_LOAD, T_LOAD_SETTINGS, T_GAME_INIT, T_SETUP_DATA_PATHS, T_GAME_CLEANUP,
       T_CMD_PLAY_SOUND, T_SUMMONER_CFG_LOAD, T_LAUNCH_UPDATER, T_CMD_GAMMA, T_CMDLINE_READ_PARAMS, T_SUMMONER_CFG_SAVE,
       T_CMD_STOP_SOUND, T_MAIN_LOOP, T_CONSOLE_SOUND_STOP, T_WIN_MAIN, T_GAME_SHUTDOWN_SYSTEMS, T_COUNT };
static const char *const tnames[T_COUNT] = {
    "state_game_frame", "game_render_frame", "level_load", "LoadSettings", "GameInit", "setup_data_paths", "game_cleanup",
    "cmd_play_sound", "summoner_cfg_load", "launch_updater", "cmd_gamma", "cmdline_read_params", "summoner_cfg_save",
    "cmd_stop_sound", "MainLoop", "console_sound_stop", "WinMain", "game_shutdown_systems",
};

// The public names: the C++ references (nested calls of a C++ body run C++).
void state_game_frame() { cpp_state_game_frame(); }
void game_render_frame() { cpp_game_render_frame(); }
bool level_load() { return cpp_level_load(); }
void LoadSettings() { cpp_LoadSettings(); }
void GameInit() { cpp_GameInit(); }
void setup_data_paths() { cpp_setup_data_paths(); }
void game_cleanup() { cpp_game_cleanup(); }
void cmd_play_sound() { cpp_cmd_play_sound(); }
void summoner_cfg_load() { cpp_summoner_cfg_load(); }
void launch_updater() { cpp_launch_updater(); }
void cmd_gamma() { cpp_cmd_gamma(); }
void cmdline_read_params() { cpp_cmdline_read_params(); }
void summoner_cfg_save() { cpp_summoner_cfg_save(); }
void cmd_stop_sound() { cpp_cmd_stop_sound(); }
int MainLoop() { return cpp_MainLoop(); }
void console_sound_stop() { cpp_console_sound_stop(); }
void game_shutdown_systems() { cpp_game_shutdown_systems(); }
void mem_time_frametime_wait_us(int us) { cpp_mem_time_frametime_wait_us(us); }

static bool g_trace;
static long long run_side(int t, bool rust)
{
    long long r = 0;
    if (g_trace)
        fprintf(stderr, "[%s %s]\n", tnames[t], rust ? "rust" : "c++");
    g_filter = NULL;
    switch (t) {
    case T_STATE_GAME_FRAME: rust ? rs_main_loop_state_game_frame() : cpp_state_game_frame(); break;
    case T_GAME_RENDER_FRAME: rust ? rs_main_loop_game_render_frame() : cpp_game_render_frame(); break;
    case T_LEVEL_LOAD: r = rust ? rs_main_loop_level_load() : cpp_level_load(); break;
    case T_LOAD_SETTINGS: rust ? rs_main_loop_LoadSettings() : cpp_LoadSettings(); break;
    case T_GAME_INIT: rust ? rs_main_loop_GameInit() : cpp_GameInit(); break;
    case T_SETUP_DATA_PATHS: rust ? rs_main_loop_setup_data_paths() : cpp_setup_data_paths(); break;
    case T_GAME_CLEANUP: rust ? rs_main_loop_game_cleanup() : cpp_game_cleanup(); break;
    case T_CMD_PLAY_SOUND: rust ? rs_main_loop_cmd_play_sound() : cpp_cmd_play_sound(); break;
    case T_SUMMONER_CFG_LOAD: rust ? rs_main_loop_summoner_cfg_load() : cpp_summoner_cfg_load(); break;
    case T_LAUNCH_UPDATER: rust ? rs_main_loop_launch_updater() : cpp_launch_updater(); break;
    case T_CMD_GAMMA: rust ? rs_main_loop_cmd_gamma() : cpp_cmd_gamma(); break;
    case T_CMDLINE_READ_PARAMS: rust ? rs_main_loop_cmdline_read_params() : cpp_cmdline_read_params(); break;
    case T_SUMMONER_CFG_SAVE: rust ? rs_main_loop_summoner_cfg_save() : cpp_summoner_cfg_save(); break;
    case T_CMD_STOP_SOUND: rust ? rs_main_loop_cmd_stop_sound() : cpp_cmd_stop_sound(); break;
    case T_MAIN_LOOP: r = rust ? rs_main_loop_MainLoop() : cpp_MainLoop(); break;
    case T_CONSOLE_SOUND_STOP: rust ? rs_main_loop_console_sound_stop() : cpp_console_sound_stop(); break;
    case T_WIN_MAIN: r = rust ? rs_main_loop_WinMain(NULL, NULL, NULL, 1) : cpp_WinMain(NULL, NULL, NULL, 1); break;
    case T_GAME_SHUTDOWN_SYSTEMS: rust ? rs_main_loop_game_shutdown_systems() : cpp_game_shutdown_systems(); break;
    }
    // modern_crash_filter: WinMain installed it (the mock kept it): call it with a made-up record.
    if (g_filter) {
        if (g_trace)
            fprintf(stderr, "[filter]\n");
        EXCEPTION_POINTERS ep = {};
        LONG v = g_filter(&ep);
        L("filter -> %ld\n", (long)v);
    }
    return r;
}

static unsigned char snap0[1 << 15], snapC[1 << 15], snapR[1 << 15];
static size_t snap_size()
{
    size_t n = 0;
    for (int i = 0; i < nworld; i++)
        n += world[i].n;
    return n;
}
static void snap(unsigned char *buf)
{
    for (int i = 0; i < nworld; i++) {
        memcpy(buf, world[i].p, world[i].n);
        buf += world[i].n;
    }
}
static void unsnap(const unsigned char *buf)
{
    for (int i = 0; i < nworld; i++) {
        memcpy(world[i].p, buf, world[i].n);
        buf += world[i].n;
    }
}
static const char *snap_diff(const unsigned char *a, const unsigned char *b)
{
    for (int i = 0; i < nworld; i++) {
        if (memcmp(a, b, world[i].n))
            return world[i].name;
        a += world[i].n;
        b += world[i].n;
    }
    return NULL;
}

static char logC[sizeof g_log];
static size_t lenC;

static int frame_mode(long long cases, unsigned long long seed)
{
    world_list();
    if (snap_size() > sizeof snap0) {
        fprintf(stderr, "world too large\n");
        return 2;
    }
    long long calls[T_COUNT] = {}, diffs[T_COUNT] = {};
    long long total = 0;
    g_world = seed * 0x9E3779B97F4A7C15ull + 1;
    for (long long c = 0; c < cases; c++) {
        int t = (int)(c % T_COUNT);
        randomize_world();
        unsigned long long rs = xs(&g_world) | 1;
        snap(snap0);
        char here;
        g_stack_hi = &here + 64;
        g_stack_lo = &here - (1 << 20);
        // C++
        g_ret = rs;
        g_len = 0;
        g_in_case = true;
        long long rc = run_side(t, false);
        g_in_case = false;
        memcpy(logC, g_log, g_len);
        lenC = g_len;
        snap(snapC);
        // Rust, from the same world
        unsnap(snap0);
        g_ret = rs;
        g_len = 0;
        g_in_case = true;
        long long rr = run_side(t, true);
        g_in_case = false;
        snap(snapR);
        calls[t]++;
        const char *bad = NULL;
        if (rc != rr)
            bad = "result";
        else if (lenC != g_len || memcmp(logC, g_log, g_len))
            bad = "call log";
        else
            bad = snap_diff(snapC, snapR);
        if (bad) {
            diffs[t]++;
            total++;
            if (diffs[t] <= 2) {
                size_t i = 0;
                while (i < lenC && i < g_len && logC[i] == g_log[i])
                    i++;
                size_t from = i > 300 ? i - 300 : 0;
                fprintf(stderr, "case %lld %s: %s differs (results %lld / %lld)\n  c++ : %.*s\n  rust: %.*s\n", c, tnames[t], bad, rc, rr,
                        (int)(lenC - from < 700 ? lenC - from : 700), logC + from, (int)(g_len - from < 700 ? g_len - from : 700),
                        g_log + from);
            }
        }
        unsnap(snapC);   // carry the C++'s world on (statics like the fog timer follow the C++ side)
    }
    fprintf(stderr, "main_loop difftest (frame mode): %lld cases\n", cases);
    for (int t = 0; t < T_COUNT; t++)
        fprintf(stderr, "  %-24s %lld calls %lld differences\n", tnames[t], calls[t], diffs[t]);
    fprintf(stderr, "main_loop difftest: %lld differences\n", total);
    return total ? 1 : 0;
}

static int wait_mode(long long cases, unsigned long long seed, int mode)
{
    g_wait_mode = mode;
    long long diffs = 0;
    g_ret = seed | 1;
    for (long long c = 0; c < cases; c++) {
        int us = (int)(xs(&g_ret) % 40000) - 1000;
        unsigned long long rs = xs(&g_ret) | 1;
        unsigned long long keep = g_ret;
        char here;
        g_stack_hi = &here + 64;
        g_stack_lo = &here - (1 << 20);
        g_ret = rs;
        g_len = 0;
        g_in_case = true;
        cpp_mem_time_frametime_wait_us(us);
        g_in_case = false;
        memcpy(logC, g_log, g_len);
        lenC = g_len;
        g_ret = rs;
        g_len = 0;
        g_in_case = true;
        rs_main_loop_mem_time_frametime_wait_us(us);
        g_in_case = false;
        if (lenC != g_len || memcmp(logC, g_log, g_len)) {
            if (++diffs <= 2)
                fprintf(stderr, "case %lld (us %d): call log differs\n  c++ : %.*s\n  rust: %.*s\n", c, us, (int)lenC, logC, (int)g_len, g_log);
        }
        g_ret = keep;
    }
    fprintf(stderr, "main_loop difftest (wait mode %d): %lld cases\n", mode, cases);
    fprintf(stderr, "  %-24s %lld calls %lld differences\n", "frametime_wait_us", cases, diffs);
    fprintf(stderr, "  %-24s %lld calls %lld differences\n", "mem_time_frametime_wait_us", cases, diffs);
    fprintf(stderr, "main_loop difftest: %lld differences\n", diffs);
    return diffs ? 1 : 0;
}

// ---- mode "crash" ------------------------------------------------------------------------------------------------
static size_t file_size(const char *path)
{
    FILE *f = fopen(path, "rb");
    if (!f)
        return 0;
    fseek(f, 0, SEEK_END);
    size_t n = (size_t)ftell(f);
    fclose(f);
    return n;
}
static char *read_range(const char *path, size_t from, size_t to)
{
    FILE *f = fopen(path, "rb");
    char *b = (char *)calloc(to - from + 1, 1);
    if (f) {
        fseek(f, (long)from, SEEK_SET);
        fread(b, 1, to - from, f);
        fclose(f);
    }
    return b;
}
static void mask_time(char *t)
{
    char *p = strstr(t, "Error occurred at ");
    if (p)
        for (p += 18; *p && *p != '.'; p++)
            *p = '#';
}
static int crash_mode(unsigned long long seed)
{
    char exe[MAX_PATH], log[MAX_PATH];
    GetModuleFileNameA(NULL, exe, MAX_PATH);
    strcpy(log, exe);
    char *slash = strrchr(log, '\\');
    strcpy(slash ? slash + 1 : log, "errorlog.txt");
    // Warm-up: the calls the report makes, so a DLL loaded on first use is in both module lists.
    char un[200];
    DWORD uns = sizeof un;
    GetUserNameA(un, &uns);
    SYSTEM_INFO si;
    GetSystemInfo(&si);
    MEMORYSTATUS ms;
    ms.dwLength = sizeof ms;
    GlobalMemoryStatus(&ms);
    FILETIME ft, lft;
    GetSystemTimeAsFileTime(&ft);
    FileTimeToLocalFileTime(&ft, &lft);
    WORD dd, tt;
    FileTimeToDosDateTime(&lft, &dd, &tt);
    // The made-up record: code bytes and a "stack" of two pages, both filled from the seed.
    unsigned char *code = (unsigned char *)VirtualAlloc(NULL, 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    unsigned int *stack = (unsigned int *)VirtualAlloc(NULL, 8192 + 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    g_ret = seed | 1;
    for (int i = 0; i < 4096; i++)
        code[i] = (unsigned char)xs(&g_ret);
    for (int i = 0; i < 3072; i++)
        stack[i] = (unsigned int)xs(&g_ret);
    static const DWORD codes[] = { 0xc0000005, 0xc0000094, 0x80000003, 0xe06d7363, 0x12345678, 0xc00000fd };
    EXCEPTION_RECORD er = {};
    er.ExceptionCode = codes[seed % 6];
    er.NumberParameters = (DWORD)((seed / 6) % 3);         // independent of the code (an access violation with 2 parameters)
    er.ExceptionInformation[0] = (seed / 18) & 1 ? 1 : 0;   // write / read
    er.ExceptionInformation[1] = 0xdeadbeef00ull + seed;
    CONTEXT cx = {};
    cx.Rip = (DWORD64)(code + (seed % 64));
    cx.Rsp = (DWORD64)(stack + (seed % 1500));
    cx.Rax = xs(&g_ret);
    cx.Rbx = xs(&g_ret);
    cx.Rcx = xs(&g_ret);
    cx.Rdx = xs(&g_ret);
    cx.Rsi = xs(&g_ret);
    cx.Rdi = xs(&g_ret);
    cx.Rbp = xs(&g_ret);
    cx.EFlags = 0x246;
    cx.SegCs = 0x33;
    cx.SegSs = 0x2b;
    EXCEPTION_POINTERS ep = { &er, &cx };
    const char *msg = seed & 8 ? "Summoner Main Thread" : "difftest %s %d";
    size_t a = file_size(log);
    int vc = cpp_RecordExceptionInfo(&ep, msg);
    size_t b = file_size(log);
    int vr = rs_main_loop_RecordExceptionInfo(&ep, msg);
    size_t c = file_size(log);
    // The second call of each side returns at once (its been-here flag).
    int vc2 = cpp_RecordExceptionInfo(&ep, msg);
    int vr2 = rs_main_loop_RecordExceptionInfo(&ep, msg);
    size_t d2 = file_size(log);
    char *tc = read_range(log, a, b), *tr = read_range(log, b, c);
    mask_time(tc);
    mask_time(tr);
    int diffs = 0;
    if (vc != vr || vc2 != vr2 || d2 != c) {
        fprintf(stderr, "crash: results %d/%d, again %d/%d, size after the second calls %zu (was %zu)\n", vc, vr, vc2, vr2, d2, c);
        diffs++;
    }
    if (b - a != c - b || strcmp(tc, tr) || b == a) {
        size_t i = 0;
        while (tc[i] && tc[i] == tr[i])
            i++;
        size_t from = i > 200 ? i - 200 : 0;
        fprintf(stderr, "crash: report differs (%zu vs %zu bytes) at byte %zu\n  c++ : %.400s\n  rust: %.400s\n", b - a, c - b, i,
                tc + from, tr + from);
        diffs++;
    }
    fprintf(stderr, "main_loop difftest (crash mode, seed %llu): report %zu bytes\n", seed, b - a);
    fprintf(stderr, "  %-24s %d calls %d differences\n", "RecordExceptionInfo", 2, diffs);
    fprintf(stderr, "  %-24s %d calls %d differences\n", "hprintf", 1, diffs);
    fprintf(stderr, "main_loop difftest: %d differences\n", diffs);
    return diffs ? 1 : 0;
}

int main(int argc, char **argv)
{
    long long cases = argc > 1 ? atoll(argv[1]) : 20000;
    unsigned long long seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    const char *mode = argc > 3 ? argv[3] : "frame";
    g_trace = getenv("DIFFTEST_TRACE") != NULL;
    if (!strcmp(mode, "wait"))
        return wait_mode(cases, seed, argc > 4 ? atoi(argv[4]) : 0);
    if (!strcmp(mode, "crash"))
        return crash_mode(seed);
    return frame_mode(cases, seed);
}
