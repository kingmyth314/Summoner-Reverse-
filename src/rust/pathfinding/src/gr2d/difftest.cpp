// The differential test of the Rust port's gr2d module (2026-12-18, round 10; src/rust/notes/gr2d.md): the 63 ported
// functions of vsdk/gr.cpp and vsdk/gr_font.cpp on random states, the C++ reference body (cpp_<name>, the units compiled
// with RUST_GR2D) against the Rust export (rs_gr2d_<name>), with stand-ins for everything the units and the glue's shims
// call: the OpenGL, Direct3D and Glide back ends, the bitmaps, the files, the console, the window calls, new and delete.
// Each stand-in logs its call with its arguments (a draw call also the vertices' fields a back end reads and gr_screen
// as it was), so two sides that draw the same in the same order have the same log. After each side the log, the result
// and the world (both units' variables, the out-parameters, the vertices, the fonts' memory) are kept; the world is
// written back before the other side runs. Built and run by tools/rust-gr2d-difftest.mjs. Not original code; no game
// files.
//
//   gr2d-difftest.exe CASES SEED            prints one line per function and a total; exit code 1 if a case differed
//   gr2d-difftest-check.exe CASES SEED F    GR2D_TEST_CHECK: the same random calls through the public names of the check
//                                           build's glue (--rust-check), with planted fault F (0 none); prints the
//                                           glue's own report; exit code 0
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>
#include <string.h>
#include <stdint.h>
#include <new>
#include "engine/rust/gr2d_rust.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/gr/directx/gr_direct3d.h"
#include "vsdk/gr/glide/gr_glide.h"
#include "vsdk/gr/opengl/gr_opengl.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/bmpman/targautils.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/console.h"
#include "vsdk/os/frametime.h"
#include "vsdk/localize/localize.h"
#include "vsdk/vfile/file.h"
#include "modern/modern.h"
#include "experimental/experimental.h"

// ---- Other units' data ------------------------------------------------------------------------------------------------

float reported_frametime;
int d3d_fog_mode;
int localize_french_punct;
int exp_ws_clip_shifted;
int calling_a_command_function, doing_help_for_comand, checking_status_for_command;
unsigned int arg_type;
float command_argument_float;
char string_buffer[0x800];

// ---- The call log ------------------------------------------------------------------------------------------------------

static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
#define LOG_MAX 4096
struct log_t {
    int n;
    uint64_t h;
    uint64_t v[LOG_MAX];
};
static log_t log_c, log_r, *cur_log = &log_c;
static uint64_t case_seed;
static void lg(uint64_t x)
{
    cur_log->h = mix(cur_log->h ^ (x + 0x1234567ull * (uint64_t)(cur_log->n + 1)));
    if (cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n] = x;
    cur_log->n++;
}
static uint64_t hb(const void *p, size_t n)
{
    uint64_t h = 1469598103934665603ull;
    for (size_t i = 0; i < n; i++)
        h = (h ^ ((const unsigned char *)p)[i]) * 1099511628211ull;
    return h;
}
static uint64_t sh(const char *s) { return s ? hb(s, strlen(s)) : 0x5a5a; }
// A float's bits; every NaN the same (its sign and payload depend on an SSE operation's operand order).
static uint64_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return f != f ? 0x7fc00000u : u; }
static uint64_t mb(gr::Mode m) { uint32_t u; memcpy(&u, &m, 4); return u; }
// Answers that depend on the case and the arguments only (the check build's Rust does not repeat the back-end calls).
static uint64_t ans(uint64_t k) { return mix(case_seed * 0x9e3779b97f4a7c15ull + k * 1000003u); }
// One call: its number and gr_screen as it was.
static void call(int id) { lg(0x1000 + id); lg(hb(&gr_screen, sizeof gr_screen)); }
static void lgv(int nv, gr_vertex **verts)
{
    lg(nv);
    for (int i = 0; i < nv; i++) {
        const gr_vertex *v = verts[i];
        lg(fb(v->sx)); lg(fb(v->sy)); lg(fb(v->sw)); lg(fb(v->z)); lg(v->_unk1a);
        if (v->_unk1a & 1) { lg(fb(v->u)); lg(fb(v->v)); }
        if (v->_unk1a & 4) lg(v->r | v->g << 8 | v->b << 16);
        if (v->_unk1a & 8) lg(v->a);
    }
}

// ---- The stand-ins: the three back ends --------------------------------------------------------------------------------

#define S0(id, name) void name() { call(id); }
#define SI(id, name) void name(int a) { call(id); lg(a); }
#define SB(id, name) void name(bool a) { call(id); lg(a); }
#define SH(id, name) void name(HWND a) { call(id); lg((uint64_t)a); }
#define SBM(id, name)                                                                                                  \
    void name(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int s_h, gr::Mode m)                         \
    { call(id); lg(bm); lg(x); lg(y); lg(w); lg(h); lg(sx); lg(sy); lg(sw); lg(s_h); lg(mb(m)); }
#define SL(id, name)                                                                                                   \
    void name(float a, float b, float c, float d, gr::Mode m) { call(id); lg(fb(a)); lg(fb(b)); lg(fb(c)); lg(fb(d)); lg(mb(m)); }
#define ST(id, name) void name(int nv, gr_vertex **v, gr::Mode m) { call(id); lg(mb(m)); lgv(nv, v); }
#define SMP(id, name)                                                                                                  \
    void name(int nv, gr_multipass_vertex **v, int np, gr_tmapper_pass *p) { call(id); lg(nv); lg((uint64_t)v); lg(np); lg((uint64_t)p); }
S0(1, gr_opengl_clear) S0(2, gr_opengl_zbuffer_clear) S0(3, gr_opengl_set_viewport) S0(4, gr_opengl_set_color)
S0(5, gr_opengl_tcache_flush) S0(6, gr_opengl_flip) S0(7, gr_opengl_close)
SI(8, gr_opengl_mark_texture_dirty) SI(9, gr_opengl_tcache_free) SI(10, gr_opengl_set_fog)
SB(11, gr_opengl_set_antialias) SH(12, gr_opengl_init) SH(13, gr_opengl_init_context)
void gr_opengl_page_in(int bm, int stage) { call(14); lg(bm); lg(stage); }
SBM(15, gr_opengl_bitmap) SL(16, gr_opengl_line) ST(17, gr_opengl_tmapper)
int gr_opengl_read_backbuffer(int x, int y, int w, int h, ubyte *b) { call(18); lg(x); lg(y); lg(w); lg(h); lg((uint64_t)b); return (int)(ans(18) % 9); }
S0(21, gr_d3d_clear) S0(22, gr_d3d_zbuffer_clear) S0(23, gr_d3d_set_viewport) S0(24, gr_d3d_set_color)
S0(25, gr_d3d_tcache_flush) S0(26, gr_d3d_flip_thunk) S0(27, gr_d3d_close_thunk) S0(28, gr_d3d_set_gamma)
SI(29, gr_d3d_mark_texture_dirty) SI(30, gr_d3d_tcache_free) SI(31, gr_d3d_set_fog) SI(32, gr_d3d_page_in)
SB(33, gr_d3d_set_antialias) SB(34, gr_d3d_set_alpha_test) SH(35, gr_d3d_init)
SBM(36, gr_d3d_bitmap) SL(37, gr_d3d_line) ST(38, gr_d3d_tmapper) SMP(39, gr_d3d_tmapper_multipass)
int gr_d3d_read_backbuffer(int x, int y, int w, int h, void *b) { call(40); lg(x); lg(y); lg(w); lg(h); lg((uint64_t)b); return 3; }
bool gr_d3d_is_mode_supported(gr::Mode *m) { call(41); lg(mb(*m)); return ans(41) & 1; }
int gr_d3d_get_video_memory_mb() { call(42); return 32; }
S0(51, gr_glide_clear) S0(52, gr_glide_zbuffer_clear) S0(53, gr_glide_set_viewport)
S0(55, gr_glide_tcache_flush) S0(56, gr_glide_flip) S0(57, gr_glide_close) S0(58, gr_glide_set_gamma)
S0(59, gr_glide_deactivate)
SI(60, gr_glide_mark_texture_dirty) SI(61, gr_glide_tcache_free) SI(62, gr_glide_set_fog)
void gr_glide_page_in(int bm, int flags) { call(63); lg(bm); lg(flags); }
SB(64, gr_glide_set_antialias) SB(65, gr_glide_set_alpha_test) SH(66, gr_glide_init)
SBM(67, gr_glide_bitmap) SL(68, gr_glide_line) ST(69, gr_glide_tmapper) SMP(70, gr_glide_tmapper_multitexture)
int gr_glide_read_backbuffer(int x, int y, int w, int h, void *b) { call(71); lg(x); lg(y); lg(w); lg(h); lg((uint64_t)b); return 4; }
bool gr_glide_is_mode_supported(gr::Mode *m) { call(72); lg(mb(*m)); return ans(72) & 1; }
int gr_glide_get_video_memory_mb() { call(73); return 16; }

// ---- The stand-ins: other C++ ------------------------------------------------------------------------------------------

S0(80, gr_poly_buffer_flush)
void bm_get_dimensions(int bm, int *w, int *h)
{
    *w = (int)(ans(bm * 2 + 100) % 300);
    *h = (int)(ans(bm * 2 + 101) % 300);
    if (ans(bm + 102) % 20 == 0)
        *w = 0;
}
int bm_create(int format, int w, int h, void *data, void *palette, int a6)
{
    call(81); lg(format); lg(w); lg(h); lg(hb(data, (size_t)w * h * 2)); lg((uint64_t)palette); lg(a6);
    return (int)(ans(81) % 2800);
}
float gr_scale_by_far_clip(float f) { return f * 0.0123f + (float)(ans(82) % 3) * 0.25f; }
void exp_font_hires(Font *f) { call(83); lg(f - gr_fonts); f->bm_handle ^= 1; }
console_command::console_command(const char *, const char *, void (*)()) {}
void process_command(int types)
{
    call(84); lg(types);
    arg_type = (unsigned)(ans(84) & 0xc1);
    command_argument_float = (float)(ans(85) % 1000) / 77.0f;
}
void print_to_console(const char *s, int flags) { call(86); lg(sh(s)); lg(flags); }
bool modern_host() { return ans(87) & 1; }
void modern_window_setup(HWND h) { call(88); lg((uint64_t)h); }

// The fatal error: logged, then out of the call (VSDK_ERROR never returns).
static void *error_jump[5];
void DebugError(const char *file, int line, const char *msg)
{
    call(89); lg(sh(file)); lg(line); lg(sh(msg));
    __builtin_longjmp(error_jump, 1);
}

// The window calls (renamed by the tool's -D flags: t_<name>).
extern "C" {
BOOL WINAPI AdjustWindowRect(RECT *r, DWORD style, BOOL menu)
{
    call(90); lg(hb(r, 16)); lg(style); lg(menu);
    r->left -= 4; r->top -= 30; r->right += 4; r->bottom += 4;
    return TRUE;
}
BOOL WINAPI SystemParametersInfoA(UINT a, UINT b, PVOID p, UINT c)
{
    call(91); lg(a); lg(b); lg(c);
    RECT *r = (RECT *)p;
    r->left = (int)(ans(91) % 60); r->top = (int)(ans(92) % 60);
    r->right = r->left + (int)(ans(93) % 2600); r->bottom = r->top + (int)(ans(94) % 1500);
    return TRUE;
}
BOOL WINAPI ShowWindow(HWND h, int n) { call(95); lg((uint64_t)h); lg(n); return TRUE; }
LONG WINAPI SetWindowLongA(HWND h, int i, LONG v) { call(96); lg((uint64_t)h); lg(i); lg(v); return 0; }
BOOL WINAPI SetWindowPos(HWND h, HWND after, int x, int y, int w, int hh, UINT f)
{
    call(97); lg((uint64_t)h); lg((uint64_t)after); lg(x); lg(y); lg(w); lg(hh); lg(f);
    return TRUE;
}
HWND WINAPI SetActiveWindow(HWND h) { call(98); lg((uint64_t)h); return h; }
BOOL WINAPI SetForegroundWindow(HWND h) { call(99); lg((uint64_t)h); return TRUE; }
int WINAPI GetSystemMetrics(int i) { call(100); lg(i); return i == SM_CXSCREEN ? 1920 + (int)(ans(100) % 900) : 1080 + (int)(ans(101) % 500); }
DWORD WINAPI GetEnvironmentVariableA(LPCSTR name, LPSTR buf, DWORD n)
{
    static const char *const values[4] = { "", "0", "1", "27x" };
    call(102); lg(sh(name)); lg(n);
    strcpy(buf, values[ans(102) % 4]);
    return (DWORD)strlen(buf);
}
}

// ---- The memory: new[] from an arena that both sides get back, delete logged -------------------------------------------

#define ARENA (1 << 20)
alignas(16) static unsigned char arena[ARENA];
static size_t arena_at, arena_used;      // arena_used: the most a side took
static bool arena_on;
static void *arena_new(size_t n)
{
    if (!arena_on)
        return malloc(n ? n : 1);
    lg(0x2000); lg(n);
    void *p = arena + arena_at;
    arena_at += (n + 31) & ~(size_t)15;
    if (arena_at > ARENA) { printf("arena full\n"); exit(2); }
    return p;
}
static void arena_delete(void *p) noexcept
{
    if (!arena_on) {
        free(p);
        return;
    }
    lg(0x2001); lg((uint64_t)p);
}
void *operator new(size_t n) { return arena_new(n); }
void *operator new[](size_t n) { return arena_new(n); }
void operator delete(void *p) noexcept { arena_delete(p); }
void operator delete[](void *p) noexcept { arena_delete(p); }

// ---- The font file (gr_font_read_file stays C++ and runs on both sides) --------------------------------------------------

static unsigned char file_data[200000];
static int file_size, file_at, file_open_result;
File::File() {}
File::~File() {}
int File::open(const char *name, int mode, int path_id) { call(110); lg(sh(name)); lg(mode); lg(path_id); file_at = 0; return file_open_result; }
int File::close() { call(111); lg(file_at); return 0; }
int File::read(void *buf, int len, int, int)
{
    if (file_at + len > file_size) { printf("font file overrun\n"); exit(2); }
    memcpy(buf, file_data + file_at, len);
    file_at += len;
    return len;
}
char File::read_int8(int, char) { char v; read(&v, 1, 0, 0); return v; }
short File::read_int16(int, short) { short v; read(&v, 2, 0, 0); return v; }
int File::read_int(int, int) { int v; read(&v, 4, 0, 0); return v; }
unsigned int File::read_uint(int, unsigned int) { unsigned int v; read(&v, 4, 0, 0); return v; }
static void put(const void *p, int n) { memcpy(file_data + file_size, p, n); file_size += n; }
static void put_i(int v) { put(&v, 4); }

// Public names no header declares.
void cmd_level_fog();
void cmd_alpha_fog();
void cmd_gr_show_stats();
void cmd_antialiasing();

#ifndef GR2D_TEST_CHECK
// ---- The public names: the C++ bodies (they call each other by them) --------------------------------------------------

void cmd_level_fog() { cpp_cmd_level_fog(); }
void cmd_alpha_fog() { cpp_cmd_alpha_fog(); }
void cmd_gr_show_stats() { cpp_cmd_gr_show_stats(); }
void cmd_antialiasing() { cpp_cmd_antialiasing(); }
void gr_check_dual_monitors() { cpp_gr_check_dual_monitors(); }
int gr_screen_width() { return cpp_gr_screen_width(); }
int gr_screen_height() { return cpp_gr_screen_height(); }
void gr_draw_fade() { cpp_gr_draw_fade(); }
void Color::set(int r, int g, int b, int a) { static_cast<Color_gr2d_cpp *>(this)->cpp_set(r, g, b, a); }
void gr::set_clip(int x, int y, int w, int h) { gr::cpp_set_clip(x, y, w, h); }
void gr::reset_clip() { gr::cpp_reset_clip(); }
void gr_clear() { cpp_gr_clear(); }
void gr_flip() { cpp_gr_flip(); }
void gr_set_gamma(float gamma) { cpp_gr_set_gamma(gamma); }
void gr_set_color(int r, int g, int b, int a) { cpp_gr_set_color(r, g, b, a); }
void gr_set_texture(int bm, int bm2) { cpp_gr_set_texture(bm, bm2); }
void gr_bitmap_ex(int bm, int x, int y, int w, int h, int sx, int sy, gr::Mode mode) { cpp_gr_bitmap_ex(bm, x, y, w, h, sx, sy, mode); }
void gr_line(float x1, float y1, float x2, float y2, gr::Mode mode) { cpp_gr_line(x1, y1, x2, y2, mode); }
void gr_rect(int x, int y, int w, int h, gr::Mode mode, float z) { cpp_gr_rect(x, y, w, h, mode, z); }
void gr_tmapper(int nv, gr_vertex **verts, gr::Mode mode) { cpp_gr_tmapper(nv, verts, mode); }
int gr_read_backbuffer(int x, int y, int w, int h, void *buf) { return cpp_gr_read_backbuffer(x, y, w, h, buf); }
void gr_set_fog(bool e, int r, int g, int b, float n, float f) { cpp_gr_set_fog(e, r, g, b, n, f); }
void gr_set_antialias(bool on) { cpp_gr_set_antialias(on); }
void gr_close_fonts() { cpp_gr_close_fonts(); }
int gr_font_is_whitespace(char c) { return cpp_gr_font_is_whitespace(c); }
int gr_font_is_space(char c) { return cpp_gr_font_is_space(c); }
int gr_font_french_punct(char c) { return cpp_gr_font_french_punct(c); }
void gr_get_string_size(int *w, int *h, const char *s, int len, int font) { cpp_gr_get_string_size(w, h, s, len, font); }
int gr_font_get_char(char c, char next, int *w, int *s) { return cpp_gr_font_get_char(c, next, w, s); }
int gr_font_create(const char *name) { return cpp_gr_font_create(name); }
void gr_string(int x, int y, const char *s, int font, gr::Mode mode) { cpp_gr_string(x, y, s, font, mode); }
int gr_font_center_x(const char *s) { return cpp_gr_font_center_x(s); }
#endif

// ---- The world -----------------------------------------------------------------------------------------------------------

enum { MAX_NV = 40, MAX_PASS = 4, TEXT = 900, LINES = 40 };
static int out_i[8];
static Color out_color;
static gr_vertex vtx[MAX_NV];
static gr_vertex *vtx_list[MAX_NV];
struct mp_vertex { gr_vertex *v; gr_pass_vertex_data pass[MAX_PASS]; };
static mp_vertex mpv[MAX_NV];
static gr_multipass_vertex *mp_list[MAX_NV];
static gr_tmapper_pass passes[MAX_PASS];
static char text[TEXT + 8], font_name[32];
static int len_array[LINES + 4], offset_array[LINES + 4];
static gr::Mode arg_mode;
// The loaded fonts' tables; element 0 of chars and coords is what index -1 reads.
enum { NF = 3, NC = 224, NK = 600 };
static FontCharInfo font_chars[NF][NC + 1];
static int font_xs[NF][NC + 1], font_ys[NF][NC + 1];
static unsigned char font_kern[NF][(NK + 2) * 3];

static struct range { void *p; size_t n; const char *name; } ranges[] = {
#define R(v) { (void *)&(v), sizeof(v), #v }
    R(gr_screen), R(Gr_alpha_fog_ratio), R(Gr_level_fog_multiplier), R(gr_fade_level), R(gr_gamma), R(gr_gamma_percent),
    R(gr_fullscreen_rect), R(gr_color_gamma_lut), R(gr_fade_duration), R(gr_fade_time), R(gr_gamma_ramp),
    R(gr_antialias_enabled), R(gr_initialized), R(Gr_show_stats), R(cmd_antialiasing_on), R(gr_fade_state),
    R(gr_zbuffer_enabled), R(gr_fonts), R(gr_num_fonts), R(gr_current_font), R(gr_default_font), R(gr_text_pos_x),
    R(gr_text_pos_y), R(exp_ws_clip_shifted), R(arg_type), R(command_argument_float), R(string_buffer), R(out_i),
    R(out_color), R(vtx), R(mpv), R(passes), R(text), R(len_array), R(offset_array), R(arg_mode), R(arena_at),
#undef R
};
static size_t world_size()
{
    size_t n = 0;
    for (auto &r : ranges) n += r.n;
    return n;
}
static void world_get(unsigned char *b) { for (auto &r : ranges) { memcpy(b, r.p, r.n); b += r.n; } }
static void world_set(const unsigned char *b) { for (auto &r : ranges) { memcpy(r.p, b, r.n); b += r.n; } }

// ---- Random states -------------------------------------------------------------------------------------------------------

static uint64_t rng;
static uint64_t rnd() { rng = rng * 6364136223846793005ull + 1442695040888963407ull; return mix(rng); }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static int rndr(int lo, int hi) { return lo + rndi(hi - lo + 1); }
static float rndf(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() % 1000000) / 1000000.0f; }

static void rnd_text(int max)
{
    static const char letters[] = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,'";
    int n = rndi(max + 1), i = 0;
    while (i < n) {
        int k = rndi(40);
        char c = letters[rndi(sizeof letters - 1)];
        if (k < 6) c = ' ';
        else if (k == 6) c = '\n';
        else if (k == 7) c = '-';
        else if (k == 8) c = ":?!"[rndi(3)];
        else if (k == 9 && rndi(3) == 0) c = '\t';
        else if (k == 10 && rndi(3) == 0) c = (char)rndr(1, 255);
        else if (k == 11) c = '$';
        text[i++] = c;
    }
    text[i] = 0;
}

static void rnd_screen(bool gl_only)
{
    for (size_t i = 0; i < sizeof gr_screen; i++)
        ((unsigned char *)&gr_screen)[i] = (unsigned char)rnd();
    int m = rndi(10);
    gr_screen.mode = gl_only || m < 6 ? GR_OPENGL : m < 8 ? GR_DIRECT3D : m < 9 ? GR_GLIDE : 0x50;
    gr_screen.window_mode = rndi(2) ? 200 : 201;
    static const int ws[4] = { 640, 800, 1024, 1366 }, hs[4] = { 480, 600, 768, 768 };
    int r = rndi(4);
    gr_screen.max_w = ws[r]; gr_screen.max_h = hs[r];
    gr_screen.offset_x = rndi(3) ? 0 : rndr(-100, 700); gr_screen.offset_y = rndi(3) ? 0 : rndr(-100, 700);
    gr_screen.clip_left = rndi(3) ? 0 : rndi(200); gr_screen.clip_top = rndi(3) ? 0 : rndi(200);
    gr_screen.clip_right = rndi(3) ? ws[r] - 1 : rndr(gr_screen.clip_left - 3, gr_screen.clip_left + 400);
    gr_screen.clip_bottom = rndi(3) ? hs[r] - 1 : rndr(gr_screen.clip_top - 3, gr_screen.clip_top + 400);
    gr_screen.clip_width = gr_screen.clip_right - gr_screen.clip_left + 1;
    gr_screen.clip_height = gr_screen.clip_bottom - gr_screen.clip_top + 1;
    gr_screen.aspect = rndf(0.5f, 2.0f);
    gr_screen.dual_monitors = rndi(2); gr_screen.fog_enabled = rndi(2); gr_screen.tint_enabled = rndi(2);
    gr_screen.vsync = rndi(2);
    if (rndi(3) == 0)
        gr_screen.current_color.r = gr_screen.current_color.g = gr_screen.current_color.b = 0;
}

static void rnd_fonts()
{
    memset(gr_fonts, 0, sizeof gr_fonts);
    gr_num_fonts = rndi(NF + 1);
    for (int n = 0; n < NF; n++) {
        Font *f = &gr_fonts[n];
        sprintf(f->filename, "font%d.vf", n);
        f->signature = rndi(8) ? 0x46 : 0;
        f->format = 15;
        f->num_chars = rndr(60, NC);
        f->first_ascii = rndi(3) ? 32 : rndr(30, 40);
        f->default_spacing = rndi(12);
        f->height = rndr(5, 30); f->height2 = rndr(3, 30);
        int k = 0;
        for (int i = 0; i <= f->num_chars; i++) {
            FontCharInfo *c = &font_chars[n][i];
            c->spacing = rndr(1, 20); c->width = rndr(0, 20);
            c->pixel_data_offset = 0; c->user_data = 0; c->kerning_entry = -1;
            font_xs[n][i] = rndr(-5, 250); font_ys[n][i] = rndr(-5, 250);
            // The pairs of glyph i - 1, sorted by the second character (both are signed chars in the file).
            if (i > 0 && i <= 128 && rndi(3) == 0 && k + 8 < NK) {
                c->kerning_entry = (short)k;
                int j = rndi(6), lim = f->num_chars < 128 ? f->num_chars : 128;
                for (int q = 0; q < 8 && j < lim; q++, j += rndr(1, 20)) {
                    font_kern[n][k * 3] = (unsigned char)(i - 1);
                    font_kern[n][k * 3 + 1] = (unsigned char)j;
                    font_kern[n][k * 3 + 2] = (unsigned char)rndr(-6, 6);
                    k++;
                }
            }
        }
        f->num_kern_pairs = k;
        for (int q = k * 3; q < (k + 2) * 3; q++)
            font_kern[n][q] = (unsigned char)rndi(100);
        f->kern_data = font_kern[n];
        f->chars = font_chars[n] + 1;
        f->char_x_coords = font_xs[n] + 1; f->char_y_coords = font_ys[n] + 1;
        f->pixel_data = rndi(2) ? (ubyte *)font_chars : NULL;
        f->palette = rndi(2) ? (int *)font_chars : NULL;
        f->bm_bits = rndi(2) ? (ushort *)font_chars : NULL;
        f->bm_handle = rndi(2800);
    }
    gr_default_font = &gr_fonts[rndi(NF)];
    gr_current_font = &gr_fonts[rndi(NF)];
}

// A font file; errors: also ones whose glyphs do not fit the bitmap, and a newer version (the fatal errors).
static void rnd_font_file(bool errors)
{
    file_size = 0;
    file_open_result = rndi(12) == 0 ? -1 : 0;
    int version = errors && rndi(40) == 0 ? 2 : rndi(3) ? 1 : 0;
    static const int formats[3] = { 0xf, 0x0f0f0f0f, -0x10 };
    int format = version == 0 ? 0xf : rndi(15) == 0 ? 7 : formats[rndi(3)];
    int nc = rndr(1, 40), height = rndr(1, 16), area = 0, widths[41];
    for (int i = 0; i < nc; i++) {
        widths[i] = rndr(0, 16);
        area += widths[i] * height;
    }
    int bytes = format == 0x0f0f0f0f ? area * 2 : area;
    int size = bytes + (rndi(3) ? 0 : rndi(40000));      // padding makes the larger bitmaps
    int np = format == 0x0f0f0f0f ? size / 2 : size, bw = np * 2 < 0x1000 ? 64 : np * 2 < 0x4000 ? 128 : 256;
    int x = 0, y = 0;
    bool fits = true;
    for (int i = 0; i < nc; i++) {
        if (widths[i] + x >= bw) { y += height; x = 0; }
        if (y + height > bw) fits = false;
        x += widths[i];
    }
    if (!fits && !errors)
        size = bytes + 20000;
    put_i(0x46); put_i(version);
    if (version) put_i(format);
    put_i(nc); put_i(32); put_i(5); put_i(height);
    int nk = rndi(4);
    put_i(nk);
    if (!version) { put_i(1); put_i(2); }
    put_i(size);
    for (int i = 0; i < nk * 3; i++) { unsigned char b = (unsigned char)rnd(); put(&b, 1); }
    int at = 0;
    for (int i = 0; i < nc; i++) {
        put_i(widths[i] + 1); put_i(widths[i]); put_i(at);
        short s = -1; put(&s, 2); put(&s, 2);
        at += widths[i] * height * (format == 0x0f0f0f0f ? 2 : 1);
    }
    for (int i = 0; i < size; i++) {
        unsigned char b = (unsigned char)(format == 0xf ? rndi(18) : rnd());
        put(&b, 1);
    }
    if (format == -0x10)
        for (int i = 0; i < 256; i++) put_i((int)rnd());
}

static void rnd_world(int f, bool gl_only, bool errors)
{
    rnd_screen(gl_only);
    rnd_fonts();
    Gr_alpha_fog_ratio = rndf(0.0f, 1.0f); Gr_level_fog_multiplier = rndf(0.2f, 3.0f);
    gr_fade_state = rndi(3);
    gr_fade_level = rndi(3) == 0 ? -1.0f : rndi(20) == 0 ? rndf(1.0f, 3.0f) : rndf(0.0f, 1.0f);
    gr_fade_duration = rndf(0.01f, 2.0f);
    gr_fade_time = rndf(0.0f, 2.0f);
    reported_frametime = rndf(0.0f, 0.1f);
    if (rndi(20) == 0) { reported_frametime = gr_fade_duration = 0.5f; gr_fade_time = 0.0f; }   // the exact end of the fade
    gr_gamma = rndf(0.3f, 3.0f); gr_gamma_percent = rndi(300);
    for (int i = 0; i < 256; i++) { gr_gamma_ramp[i] = rndi(256); gr_color_gamma_lut[i] = rndf(0, 255); }
    gr_antialias_enabled = rndi(2); gr_initialized = rndi(2); cmd_antialiasing_on = rndi(2); gr_zbuffer_enabled = rndi(2);
    Gr_show_stats = rndi(3);
    gr_text_pos_x = rndi(500); gr_text_pos_y = rndi(500);
    exp_ws_clip_shifted = rndi(2);
    d3d_fog_mode = rndi(5);
    localize_french_punct = rndi(2);
    calling_a_command_function = rndi(2); doing_help_for_comand = rndi(2); checking_status_for_command = rndi(2);
    arg_type = 0; command_argument_float = 0; memset(string_buffer, 0, sizeof string_buffer);
    memset(&gr_fullscreen_rect, 0x11, sizeof gr_fullscreen_rect);
    for (int i = 0; i < 8; i++) out_i[i] = 0x7777;
    for (size_t i = 0; i < sizeof vtx; i++) ((unsigned char *)vtx)[i] = (unsigned char)rnd();
    for (int i = 0; i < MAX_NV; i++) {
        vtx_list[i] = &vtx[i];
        for (size_t k = 0; k < sizeof mpv[i].pass; k++) ((unsigned char *)mpv[i].pass)[k] = (unsigned char)rnd();
        mpv[i].v = &vtx[i];
        mp_list[i] = (gr_multipass_vertex *)&mpv[i];
    }
    for (int p = 0; p < MAX_PASS; p++) {
        gr_tmapper_pass *q = &passes[p];
        uint32_t m = (uint32_t)rnd() & 0x3fffffff; memcpy(&q->mode, &m, 4);
        q->bitmap = rndi(2800);
        q->enabled = rndi(2); q->vertex_color = rndi(2); q->vertex_alpha = rndi(2);
        q->stage = 0; q->sectioned = 0;
        q->r = (ubyte)rnd(); q->g = (ubyte)rnd(); q->b = (ubyte)rnd(); q->a = (ubyte)rnd();
    }
    memset(text, 0, sizeof text);
    rnd_text(f == G2_SPLIT_STR ? 400 : 80);
    memset(len_array, 0x33, sizeof len_array); memset(offset_array, 0x44, sizeof offset_array);
    uint32_t m = (uint32_t)rnd() & 0x3fffffff;
    if (f == G2_BITMAP_FLOAT)
        m &= ~0x1cu;        // one texture, as its callers' modes: a multitexture mode would read the never-written u2, v2
    memcpy(&arg_mode, &m, 4);
    if (f == G2_FONT_CREATE || f == G2_LOAD_FONT) {
        rnd_font_file(errors);
        sprintf(font_name, "font%d.vf", rndi(5));
        if (errors && rndi(40) == 0) {
            gr_num_fonts = MAX_FONTS;       // "Too many fonts" (unless the name is one of the loaded ones)
            for (int i = NF; i < MAX_FONTS; i++) { strcpy(gr_fonts[i].filename, "other"); gr_fonts[i].signature = 1; }
        }
        if (rndi(3) == 0)
            gr_default_font = NULL;
    }
    if ((f == G2_GET_FONT_HEIGHT || f == G2_GET_FONT_HEIGHT2) && rndi(5) == 0)
        gr_default_font = NULL;
    arena_at = 0;
}

static const char *const fn_names[G2_COUNT] = {
    "cmd_level_fog", "cmd_alpha_fog", "cmd_gr_show_stats", "cmd_antialiasing", "gr_init", "gr_check_dual_monitors",
    "gr_set_vsync", "gr_screen_width", "gr_screen_height", "gr_deactivate", "gr_fade_out", "gr_fade_in",
    "gr_get_fade_level", "gr_draw_fade", "gr_close", "Color::set", "gr::set_clip", "gr_get_aspect", "gr_get_clip",
    "gr::reset_clip", "gr_clear", "gr_page_in", "gr_flip", "gr_zbuffer_clear", "gr_set_gamma", "gr_set_color",
    "gr_set_color_ptr", "gr_set_alpha", "gr_set_texture", "gr_mark_texture_dirty", "gr_bitmap_ex", "gr_bitmap_stretched",
    "gr_bitmap", "gr_bitmap_float", "gr_line", "gr_rect", "gr_is_mode_supported", "gr_get_video_memory_mb", "gr_tmapper",
    "gr_tmapper_multipass", "gr_noop_507d20", "gr_read_backbuffer", "gr_set_fog", "gr_set_tint", "gr_tcache_flush",
    "gr_tcache_free", "rgb_to_lightened_grey", "gr_set_antialias", "gr_set_alpha_test", "gr_close_fonts",
    "gr_font_is_whitespace", "gr_font_is_space", "gr_font_french_punct", "gr_get_font_height", "gr_get_font_height2",
    "gr_get_string_size", "gr_font_get_char", "gr_load_font", "gr_font_create", "gr_string", "gr_font_center_x",
    "gr_font_fit_string", "gr_split_str",
};

// ---- One call -------------------------------------------------------------------------------------------------------------

struct args_t {
    int i[9];
    float f[5];
    bool b;
    char c, c2;
    const char *s;
};

// The C++ body or the Rust export; in the check build's test the public name. The result as 64 bits.
#ifdef GR2D_TEST_CHECK
#define CALL(cpp, rs, pub) (pub)
#else
#define CALL(cpp, rs, pub) (rust ? (rs) : (cpp))
#endif
#define V(id, name, rsname, A) case id: CALL(cpp_##name A, rs_gr2d_##rsname A, name A); return 0;
#define MV(id, name, rsname, A, AU) case id: CALL(cpp_##name A, rs_gr2d_##rsname AU, name A); return 0;
#define RI(id, name, rsname, A) case id: return (long long)CALL(cpp_##name A, rs_gr2d_##rsname A, name A);
#define RF(id, name, rsname, A) case id: return (long long)fb(CALL(cpp_##name A, rs_gr2d_##rsname A, name A));
static long long call_fn(int f, bool rust, const args_t &a)
{
    const int *i = a.i;
    const float *x = a.f;
    gr::Mode m = arg_mode;
    unsigned u = (unsigned)mb(m);
    switch (f) {
    V(G2_CMD_LEVEL_FOG, cmd_level_fog, cmd_level_fog, ())
    V(G2_CMD_ALPHA_FOG, cmd_alpha_fog, cmd_alpha_fog, ())
    V(G2_CMD_GR_SHOW_STATS, cmd_gr_show_stats, cmd_gr_show_stats, ())
    V(G2_CMD_ANTIALIASING, cmd_antialiasing, cmd_antialiasing, ())
    RI(G2_INIT, gr_init, init, (i[0], i[1], i[2], i[3], (HWND)(intptr_t)i[4], x[0], a.b))
    V(G2_CHECK_DUAL_MONITORS, gr_check_dual_monitors, check_dual_monitors, ())
    V(G2_SET_VSYNC, gr_set_vsync, set_vsync, (a.b))
    RI(G2_SCREEN_WIDTH, gr_screen_width, screen_width, ())
    RI(G2_SCREEN_HEIGHT, gr_screen_height, screen_height, ())
    V(G2_DEACTIVATE, gr_deactivate, deactivate, ())
    V(G2_FADE_OUT, gr_fade_out, fade_out, (i[0]))
    V(G2_FADE_IN, gr_fade_in, fade_in, (i[0]))
    RF(G2_GET_FADE_LEVEL, gr_get_fade_level, get_fade_level, ())
    V(G2_DRAW_FADE, gr_draw_fade, draw_fade, ())
    V(G2_CLOSE, gr_close, close, ())
    case G2_COLOR_SET:
        CALL(static_cast<Color_gr2d_cpp *>(&out_color)->cpp_set(i[0], i[1], i[2], i[3]),
             rs_gr2d_color_set(&out_color, i[0], i[1], i[2], i[3]), out_color.set(i[0], i[1], i[2], i[3]));
        return 0;
    case G2_SET_CLIP:
        CALL(gr::cpp_set_clip(i[0], i[1], i[2], i[3]), rs_gr2d_set_clip(i[0], i[1], i[2], i[3]), gr::set_clip(i[0], i[1], i[2], i[3]));
        return 0;
    RF(G2_GET_ASPECT, gr_get_aspect, get_aspect, ())
    V(G2_GET_CLIP, gr_get_clip, get_clip, (&out_i[0], &out_i[1], &out_i[2], &out_i[3]))
    case G2_RESET_CLIP:
        CALL(gr::cpp_reset_clip(), rs_gr2d_reset_clip(), gr::reset_clip());
        return 0;
    V(G2_CLEAR, gr_clear, clear, ())
    V(G2_PAGE_IN, gr_page_in, page_in, (i[0], i[1]))
    V(G2_FLIP, gr_flip, flip, ())
    V(G2_ZBUFFER_CLEAR, gr_zbuffer_clear, zbuffer_clear, (a.b))
    V(G2_SET_GAMMA, gr_set_gamma, set_gamma, (x[0]))
    V(G2_SET_COLOR, gr_set_color, set_color, (i[0], i[1], i[2], i[3]))
    V(G2_SET_COLOR_PTR, gr_set_color_ptr, set_color_ptr, (&out_color))
    V(G2_SET_ALPHA, gr_set_alpha, set_alpha, (i[0]))
    V(G2_SET_TEXTURE, gr_set_texture, set_texture, (i[0], i[1]))
    V(G2_MARK_TEXTURE_DIRTY, gr_mark_texture_dirty, mark_texture_dirty, (i[0]))
    MV(G2_BITMAP_EX, gr_bitmap_ex, bitmap_ex, (i[0], i[1], i[2], i[3], i[4], i[5], i[6], m), (i[0], i[1], i[2], i[3], i[4], i[5], i[6], u))
    MV(G2_BITMAP_STRETCHED, gr_bitmap_stretched, bitmap_stretched, (i[0], i[1], i[2], i[3], i[4], i[5], i[6], i[7], i[8], m),
       (i[0], i[1], i[2], i[3], i[4], i[5], i[6], i[7], i[8], u))
    MV(G2_BITMAP, gr_bitmap, bitmap, (i[0], i[1], i[2], m), (i[0], i[1], i[2], u))
    MV(G2_BITMAP_FLOAT, gr_bitmap_float, bitmap_float, (i[0], x[0], x[1], x[2], x[3], m), (i[0], x[0], x[1], x[2], x[3], u))
    MV(G2_LINE, gr_line, line, (x[0], x[1], x[2], x[3], m), (x[0], x[1], x[2], x[3], u))
    MV(G2_RECT, gr_rect, rect, (i[0], i[1], i[2], i[3], m, x[0]), (i[0], i[1], i[2], i[3], u, x[0]))
    RI(G2_IS_MODE_SUPPORTED, gr_is_mode_supported, is_mode_supported, (&arg_mode))
    RI(G2_GET_VIDEO_MEMORY_MB, gr_get_video_memory_mb, get_video_memory_mb, ())
    MV(G2_TMAPPER, gr_tmapper, tmapper, (i[0], vtx_list, m), (i[0], vtx_list, u))
    V(G2_TMAPPER_MULTIPASS, gr_tmapper_multipass, tmapper_multipass, (i[0], mp_list, i[1], passes))
    V(G2_NOOP_507D20, gr_noop_507d20, noop_507d20, (i[0]))
    RI(G2_READ_BACKBUFFER, gr_read_backbuffer, read_backbuffer, (i[0], i[1], i[2], i[3], text))
    V(G2_SET_FOG, gr_set_fog, set_fog, (a.b, i[0], i[1], i[2], x[0], x[1]))
    V(G2_SET_TINT, gr_set_tint, set_tint, (a.b, x[0], x[1], x[2]))
    V(G2_TCACHE_FLUSH, gr_tcache_flush, tcache_flush, ())
    V(G2_TCACHE_FREE, gr_tcache_free, tcache_free, (i[0]))
    RF(G2_RGB_TO_LIGHTENED_GREY, rgb_to_lightened_grey, rgb_to_lightened_grey, (x[0], x[1], x[2]))
    V(G2_SET_ANTIALIAS, gr_set_antialias, set_antialias, (a.b))
    V(G2_SET_ALPHA_TEST, gr_set_alpha_test, set_alpha_test, (a.b))
    V(G2_CLOSE_FONTS, gr_close_fonts, close_fonts, ())
    RI(G2_FONT_IS_WHITESPACE, gr_font_is_whitespace, font_is_whitespace, (a.c))
    RI(G2_FONT_IS_SPACE, gr_font_is_space, font_is_space, (a.c))
    RI(G2_FONT_FRENCH_PUNCT, gr_font_french_punct, font_french_punct, (a.c))
    RI(G2_GET_FONT_HEIGHT, gr_get_font_height, get_font_height, (i[0]))
    RI(G2_GET_FONT_HEIGHT2, gr_get_font_height2, get_font_height2, (i[0]))
    V(G2_GET_STRING_SIZE, gr_get_string_size, get_string_size, (&out_i[0], &out_i[1], a.s, i[1], i[0]))
    RI(G2_FONT_GET_CHAR, gr_font_get_char, font_get_char, (a.c, a.c2, &out_i[0], &out_i[1]))
    RI(G2_LOAD_FONT, gr_load_font, load_font, (font_name, i[1]))
    RI(G2_FONT_CREATE, gr_font_create, font_create, (font_name))
    MV(G2_STRING, gr_string, string, (i[1], i[2], a.s, i[0], m), (i[1], i[2], a.s, i[0], u))
    RI(G2_FONT_CENTER_X, gr_font_center_x, font_center_x, (text))
    case G2_FONT_FIT_STRING: {
        char *r = CALL(cpp_gr_font_fit_string(&out_i[0], text, i[1], i[0]), rs_gr2d_font_fit_string(&out_i[0], text, i[1], i[0]),
                       gr_font_fit_string(&out_i[0], text, i[1], i[0]));
        return r ? r - text : -1;
    }
    RI(G2_SPLIT_STR, gr_split_str, split_str, (len_array, offset_array, text, i[1], i[2], a.c, i[0]))
    }
    printf("function %d not called\n", f);
    exit(2);
}

static __attribute__((noinline)) long long run_jump(int f, bool rust, const args_t &a)
{
    arena_on = f == G2_LOAD_FONT || f == G2_FONT_CREATE || f == G2_CLOSE_FONTS || f == G2_CLOSE;
    if (__builtin_setjmp(error_jump)) {
        arena_on = false;
        return 0xdead;      // left by the fatal error
    }
    long long v = call_fn(f, rust, a);
    arena_on = false;
    return v;
}

// __builtin_longjmp does not bring back the callee-saved xmm6 to xmm15 (Win64), so after a fatal error the caller's
// hoisted constants were garbage: the random floats came out constant or infinite and the float functions went
// untested (found by the mutants, 2026-12-18; naming the registers as clobbered was not enough). Saved and restored here.
static __attribute__((noinline)) long long run(int f, bool rust, const args_t &a)
{
    alignas(16) unsigned char keep[160];
#define XMM_ALL(op) op(0, 6) op(16, 7) op(32, 8) op(48, 9) op(64, 10) op(80, 11) op(96, 12) op(112, 13) op(128, 14) op(144, 15)
#define XMM_OUT(at, n) "movaps %%xmm" #n ", " #at "(%0)\n\t"
#define XMM_IN(at, n) "movaps " #at "(%0), %%xmm" #n "\n\t"
    __asm__ volatile(XMM_ALL(XMM_OUT) : : "r"(keep) : "memory");
    long long v = run_jump(f, rust, a);
    __asm__ volatile(XMM_ALL(XMM_IN) : : "r"(keep) : "memory");
    return v;
}

static void rnd_args(int f, args_t &a, bool errors)
{
    for (int k = 0; k < 9; k++) a.i[k] = rndi(8) ? rndr(-50, 900) : rndr(-3000, 3000);
    for (int k = 0; k < 5; k++) a.f[k] = rndi(8) ? rndf(-100.0f, 1100.0f) : rndf(-1.0f, 1.0f) * 1e6f;
    a.b = rndi(3) != 0;
    static const char cs[] = " \t\n:?!-A\0z";
    a.c = rndi(2) ? cs[rndi(10)] : (char)rnd();
    a.c2 = rndi(4) == 0 ? cs[rndi(10)] : (char)rndr(32, 250);
    a.s = text;
    switch (f) {
    case G2_INIT: {
        static const int wm[4] = { 200, 201, 202, 7 }, md[4] = { GR_OPENGL, GR_OPENGL, GR_DIRECT3D, GR_GLIDE };
        a.i[0] = rndr(320, 2600); a.i[1] = rndr(200, 1500);
        a.i[2] = md[rndi(errors ? 4 : 2)];
        a.i[3] = wm[errors && rndi(10) == 0 ? 3 : rndi(3)];
        a.i[4] = rndi(4) ? 0x1234 : 0;
        break;
    }
    case G2_FADE_OUT: case G2_FADE_IN: a.i[0] = rndi(4) ? rndr(1, 5000) : rndr(-2, 1); break;
    case G2_SET_CLIP:
        a.i[0] = rndr(-200, 1500); a.i[1] = rndr(-200, 1000); a.i[2] = rndr(-5, 1500); a.i[3] = rndr(-5, 1000);
        if (rndi(4) == 0) a.i[2] = gr_screen.max_w - a.i[0] + rndr(-1, 1);
        if (rndi(4) == 0) a.i[3] = gr_screen.max_h - a.i[1] + rndr(-1, 1);
        break;
    case G2_SET_GAMMA: a.f[0] = rndi(10) ? rndf(0.2f, 4.0f) : 1.0f; break;
    case G2_SET_COLOR: case G2_COLOR_SET:
        for (int k = 0; k < 4; k++) a.i[k] = rndi(10) ? rndi(256) : rndr(-300, 600);
        if (f == G2_SET_COLOR && rndi(2)) {     // the present colour, perhaps one part of it off
            a.i[0] = gr_color.r; a.i[1] = gr_color.g; a.i[2] = gr_color.b; a.i[3] = gr_color.a;
            if (rndi(2)) a.i[rndi(4)] ^= rndi(2) ? 1 : 0x100;
        }
        break;
    case G2_SET_COLOR_PTR: { uint32_t v = (uint32_t)rnd(); memcpy(&out_color, &v, 4); break; }
    case G2_BITMAP_EX:
        a.i[0] = rndi(2800); a.i[1] = rndr(-100, 900); a.i[2] = rndr(-100, 700); a.i[3] = rndr(-2, 300); a.i[4] = rndr(-2, 300);
        if (rndi(6) == 0) a.i[3] = rndr(0, 3);
        a.i[5] = rndi(2) ? 0 : rndr(-40, 200); a.i[6] = rndi(2) ? 0 : rndr(-40, 200);
        break;
    case G2_BITMAP: a.i[0] = rndi(2800); a.i[1] = rndr(-200, 900); a.i[2] = rndr(-200, 700); break;
    case G2_BITMAP_FLOAT: a.i[0] = rndi(2800); a.f[2] = rndf(0.0f, 3.0f); a.f[3] = rndf(-7.0f, 7.0f); break;
    case G2_LINE:
        for (int k = 0; k < 4; k++)
            if (rndi(2)) a.f[k] = (float)rndr(-100, 1100);
        if (rndi(8) == 0) a.f[2] = a.f[0];
        if (rndi(8) == 0) a.f[3] = a.f[1];
        break;
    case G2_RECT:
        a.i[0] = rndr(-200, 1000); a.i[1] = rndr(-200, 800); a.i[2] = rndr(-200, 600); a.i[3] = rndr(-200, 600);
        if (rndi(6) == 0) a.i[2] = rndr(-1, 1);
        if (rndi(6) == 0) a.i[3] = rndr(-1, 1);
        break;
    case G2_TMAPPER: a.i[0] = rndi(MAX_NV + 1); break;
    case G2_TMAPPER_MULTIPASS: a.i[0] = rndi(20) ? rndi(9) : rndr(0, 32); a.i[1] = rndi(MAX_PASS + 1); break;
    case G2_SET_FOG:
        for (int k = 0; k < 3; k++) a.i[k] = rndi(256);
        a.f[0] = rndf(-5.0f, 200.0f); a.f[1] = rndi(8) ? rndf(0.0f, 600.0f) : rndf(-10.0f, 5.0f);
        break;
    case G2_RGB_TO_LIGHTENED_GREY: for (int k = 0; k < 3; k++) a.f[k] = rndf(0.0f, 255.0f); break;
    case G2_GET_FONT_HEIGHT: case G2_GET_FONT_HEIGHT2: a.i[0] = rndr(-1, NF - 1); break;
    case G2_GET_STRING_SIZE:
        a.i[0] = rndr(-1, NF - 1); a.i[1] = rndi(2) ? -1 : rndi(90);
        if (rndi(20) == 0) a.s = NULL;
        break;
    case G2_LOAD_FONT: a.i[1] = rndr(-2, 20); break;
    case G2_STRING:
        a.i[0] = rndr(-1, NF - 1); a.i[1] = rndi(3) ? rndr(-50, 600) : GR_CENTER_X; a.i[2] = rndr(-50, 500);
        if (rndi(20) == 0) a.s = NULL;
        break;
    case G2_FONT_FIT_STRING: a.i[0] = rndr(-1, NF - 1); a.i[1] = rndi(6) ? rndr(0, 500) : rndr(500, 3000); break;
    case G2_SPLIT_STR:
        a.i[0] = rndr(-1, NF - 1); a.i[1] = rndr(5, 600); a.i[2] = rndi(8) ? rndr(1, LINES) : rndi(3);
        a.c = rndi(2) ? 0 : '$';
        break;
    }
}

#ifdef GR2D_TEST_CHECK

static int logged;
void exp_log(const char *fmt, ...)
{
    char line[2048];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(line, sizeof line, fmt, ap);
    va_end(ap);
    if (strstr(line, " differs ") && ++logged > 12)
        return;
    printf("%s\n", line);
}
int exp_ini_int(const char *, const char *, int) { return rs_gr2d_fault; }

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 630000;
    rng = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    rs_gr2d_fault = argc > 3 ? atoi(argv[3]) : 0;
    for (long cs = 0; cs < cases; cs++) {
        int f = (int)(cs % G2_COUNT);
        rnd_world(f, true, false);
        args_t a;
        rnd_args(f, a, false);
        case_seed = rnd();
        cur_log = &log_c; log_c.n = 0; log_c.h = 0;
        run(f, false, a);
    }
    rust_gr2d_frame();      // its banner; the report follows at exit
    return 0;
}

#else

void exp_log(const char *, ...) {}
int exp_ini_int(const char *, const char *, int) { return 0; }

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 1260000;
    unsigned long long seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    rng = seed;
    static long calls[G2_COUNT], diffs[G2_COUNT];
    long total = 0;
    size_t ws = world_size();
    unsigned char *w0 = (unsigned char *)malloc(ws), *wc = (unsigned char *)malloc(ws), *wr = (unsigned char *)malloc(ws);
    static unsigned char arena_c[ARENA];
    for (long cs = 0; cs < cases; cs++) {
        int f = (int)(cs % G2_COUNT);
        rnd_world(f, false, true);
        args_t a;
        rnd_args(f, a, true);
        for (float x : a.f)
            if (!(x >= -1e6f && x <= 1e6f)) {
                printf("bad random input %g in case %ld: the test is broken\n", x, cs);
                return 2;
            }
        world_get(w0);
        case_seed = rnd();

        memset(arena, 0xcd, arena_used);        // fresh memory is not zero
        cur_log = &log_c; log_c.n = 0; log_c.h = 0;
        long long vc = run(f, false, a);
        world_get(wc);
        size_t used_c = arena_at;
        if (arena_used < used_c) arena_used = used_c;
        memcpy(arena_c, arena, used_c);

        world_set(w0);
        memset(arena, 0xee, arena_used);        // and not what the other side had: a read of it shows
        cur_log = &log_r; log_r.n = 0; log_r.h = 0;
        long long vr = run(f, true, a);
        world_get(wr);
        if (arena_used < arena_at) arena_used = arena_at;

        calls[f]++;
        bool same_log = log_c.n == log_r.n && log_c.h == log_r.h;
        bool same_world = !memcmp(wc, wr, ws);
        if (vc != vr || !same_log || !same_world) {
            if (diffs[f] < 3) {
                int at = 0;
                while (at < log_c.n && at < log_r.n && at < LOG_MAX - 1 && log_c.v[at] == log_r.v[at])
                    at++;
                printf("  differs: %s case %ld: result %llx / %llx, log %d / %d (first at %d: %llx / %llx), world %s\n", fn_names[f], cs,
                       vc, vr, log_c.n, log_r.n, at, (unsigned long long)log_c.v[at], (unsigned long long)log_r.v[at],
                       same_world ? "same" : "differs");
                size_t o = 0, base = 0;
                while (o < ws && wc[o] == wr[o])
                    o++;
                for (auto &r : ranges) {
                    if (o < base + r.n) {
                        printf("    %s +0x%x: %02x / %02x\n", r.name, (unsigned)(o - base), wc[o], wr[o]);
                        break;
                    }
                    base += r.n;
                }
            }
            diffs[f]++;
            total++;
        }
    }
    printf("gr2d difftest: %ld cases, seed %llu\n", cases, seed);
    for (int f = 0; f < G2_COUNT; f++)
        printf("  %-28s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("gr2d difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
#endif
