// The differential test of the Rust port's options module (2026-12-17, round 9; src/rust/notes/options.md): all 36
// functions of game/new_options.cpp (the options screen, screen 12) on random states, the C++ reference body
// (cpp_<name>, the unit compiled with RUST_OPTIONS) against the Rust export (rs_options_<name>), with stand-ins for every
// game function the unit and the glue's shims call. Each stand-in logs its call (an id and its arguments: numbers, float
// bits, the contents of the strings it was given, an id for a colour) and answers from a hash of the case seed and the
// call's position in the log, so two sides that make the same calls in the same order get the same answers and any
// other order shows. After each side the log, the return value and the world (every .bss variable of the unit, the
// button table, Summoner_options, pxo_cfg_flags) are kept; the world is written back before the other side runs. Built
// and run by tools/rust-options-difftest.mjs. Made from the status difftest (round 8). Not original code; no game files.
//
//   options-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "engine/rust/options_rust.h"
#include "vsdk/gr/gr.h"
#include "vsdk/os/key.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_options.h"
#include "summoner/multi/multi.h"

// ---- The unit's data (defined by the unit) ----------------------------------------------------------------------------

extern int options_mouse_mode;
extern unsigned int options_flags;
extern SummonerOptions options_edit;
extern int options_pressed_button;
extern ui_button_state options_buttons[75];
extern ui_button_def options_button_defs[75];

// ---- The other units' data the unit reads (defined here) ---------------------------------------------------------------

int game_flags;
int game_mouse_x, game_mouse_y;
int resolution_index;
int ui_hires;
const char *ui_bitmap_suffix_tga[2] = { "640.tga", "1024.tga" };
int path_interface;
bool gr_antialias_enabled;
gr::Mode gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3);
gr::Mode gr_rect_mode(0, 0, 0, 3, 0, 3);
gr::Mode gr_mode_lightmap_multitexture(4, 1, 3, 3, 4, 0);
Color ui_color_dark_green;
SummonerOptions Summoner_options;
pxo_config pxo_cfg;

// ---- The call log and the answers ----------------------------------------------------------------------------------

static uint64_t case_seed;
static int call_no;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t ans(int id) { return mix(case_seed * 0x9e3779b97f4a7c15ull + (uint64_t)call_no * 1000003u + (uint64_t)id); }
static int ans_int(int id, int n) { return (int)(ans(id) % (uint64_t)n); }
static bool ans_bool(int id, int pct) { return (int)(ans(id) % 100) < pct; }

#define LOG_MAX 4096
struct log_t {
    int n;
    uint64_t v[LOG_MAX];
};
static log_t *cur_log;
static void lg(uint64_t x)
{
    if (cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n++] = x;
}
static uint64_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static uint64_t sh(const char *s)
{
    if (!s)
        return 0x5a5a;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
static uint64_t mb(gr::Mode m) { uint32_t u; memcpy(&u, &m, 4); return u; }
static void call(int id) { lg(0x1000 + id); call_no++; }

// ---- The stand-ins ---------------------------------------------------------------------------------------------------

static const float scales[] = { 1.0f, 2.5f, 1.3333334f, 0.625f, 1.40625f, 0.7f, 1.6f, 2.0833333f, 0.0f, 3.1f };

float ui_get_scale() { call(1); return scales[ans_int(1, 10)]; }
int bm_load(const char *name, int path_id, int unk)
{
    call(2); lg(sh(name)); lg(path_id); lg(unk);
    return ans_bool(1, 10) ? -1 : ans_int(2, 2800);
}
void bm_get_dimensions(int bm, int *w, int *h)
{
    call(3); lg(bm);
    *w = ans_int(1, 2049) - 1;
    *h = ans_int(2, 2049) - 1;
}
bool game_is_paused() { call(4); return ans_bool(1, 50); }
void game_pause(int a, int b) { call(5); lg(a); lg(b); }
void game_unpause() { call(6); }
void snd_set_group_volume(int group, float volume) { call(7); lg(group); lg(fb(volume)); }
void music_set_volume(float volume) { call(8); lg(fb(volume)); }
bool snd_is_eax_enabled() { call(9); return ans_bool(1, 50); }
void eax_restore_reverb() { call(10); }
void eax_mute_reverb() { call(11); }
void gr_set_gamma(float gamma) { call(12); lg(fb(gamma)); }
bool gr_is_mode_supported(gr::Mode *mode) { call(13); lg(mode == &gr_mode_lightmap_multitexture); return ans_bool(1, 60); }
void summoner_cfg_save() { call(14); lg(fb(Summoner_options.sfx_volume)); lg(Summoner_options.cfg_3c); }
void options_apply_detail() { call(15); lg(Summoner_options.detail_24); lg(fb(Summoner_options.gamma_correction)); }
bool point_in_rect(int px, int py, int x, int y, int w, int h)
{
    call(16); lg(px); lg(py); lg(x); lg(y); lg(w); lg(h);
    if (ans_bool(1, 20))
        return ans_bool(2, 50);
    return px >= x && px <= x + w && py >= y && py <= y + h;
}
bool mouse_was_pressed(int button) { call(17); lg(button); return ans_bool(1, 50); }
bool mouse_is_down(int button) { call(18); lg(button); return ans_bool(1, 50); }
bool ui_choice_popup_is_active() { call(19); return ans_bool(1, 30); }
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    call(20); lg(handle); lg(fb(volume)); lg(fb(pan)); lg(unused); lg(group);
    return ans_int(1, 100);
}
void interface_set_screen(int id, void *arg) { call(21); lg(id); lg(arg != NULL); }
void gr_set_color(int r, int g, int b, int a) { call(22); lg(r); lg(g); lg(b); lg(a); }
void gr_set_color_ptr(Color *c) { call(23); lg(c == &ui_color_dark_green ? 1 : 0xbad); }
void ui_gr_rect(int x, int y, int w, int h, gr::Mode mode, float z) { call(24); lg(x); lg(y); lg(w); lg(h); lg(mb(mode)); lg(fb(z)); }
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { call(25); lg(bm); lg(x); lg(y); lg(mb(mode)); }
void ui_choice_popup_draw() { call(26); }
void options_draw_version() { call(27); }

// ---- The public names: the C++ bodies (the glue's own are renamed by the tool) -----------------------------------------

void options_load_bitmaps() { cpp_options_load_bitmaps(); }
void options_init(bool in_game) { cpp_options_init(in_game); }
void options_set_sfx_volume(float volume) { cpp_options_set_sfx_volume(volume); }
void options_set_music_volume(float volume) { cpp_options_set_music_volume(volume); }
void options_set_camera_speed(float speed) { cpp_options_set_camera_speed(speed); }
void options_apply_gamma(float gamma) { cpp_options_apply_gamma(gamma); }
void options_set_eax(bool on) { cpp_options_set_eax(on); }
void options_set_solo_confirm(bool on) { cpp_options_set_solo_confirm(on); }
void options_set_invert_camera(bool on) { cpp_options_set_invert_camera(on); }
void options_set_dialogue_camera(int mode) { cpp_options_set_dialogue_camera(mode); }
void options_set_cfg_3c(bool on) { cpp_options_set_cfg_3c(on); }
void options_set_combat_flag(bool on) { cpp_options_set_combat_flag(on); }
void options_set_party_model_detail(int level) { cpp_options_set_party_model_detail(level); }
void options_set_model_detail(int level) { cpp_options_set_model_detail(level); }
void options_set_texture_quality(int quality) { cpp_options_set_texture_quality(quality); }
void options_set_lightmaps_off(bool off) { cpp_options_set_lightmaps_off(off); }
void options_set_cfg_21(bool on) { cpp_options_set_cfg_21(on); }
void options_set_detail_24(int level) { cpp_options_set_detail_24(level); }
void options_set_fog_quality(int quality) { cpp_options_set_fog_quality(quality); }
void options_set_antialias(bool on) { cpp_options_set_antialias(on); }
void options_set_cfg_34(bool on) { cpp_options_set_cfg_34(on); }
void options_leave() { cpp_options_leave(); }
bool options_mouse_in_panel(int x, int y) { return cpp_options_mouse_in_panel(x, y); }
void options_apply_and_save() { cpp_options_apply_and_save(); }
void options_restore_volumes() { cpp_options_restore_volumes(); }
int options_frame(int key) { return cpp_options_frame(key); }
int options_handle_click(int key) { return cpp_options_handle_click(key); }
void options_close() { cpp_options_close(); }
void options_update_buttons() { cpp_options_update_buttons(); }
void options_button_action(int button) { cpp_options_button_action(button); }
void options_drag_sliders() { cpp_options_drag_sliders(); }
void options_draw() { cpp_options_draw(); }
void options_draw_sfx_slider() { cpp_options_draw_sfx_slider(); }
void options_draw_music_slider() { cpp_options_draw_music_slider(); }
void options_draw_camera_speed_slider() { cpp_options_draw_camera_speed_slider(); }
void options_draw_gamma_slider() { cpp_options_draw_gamma_slider(); }

// ---- The world ------------------------------------------------------------------------------------------------------

struct range { void *p; size_t n; };
#define R(v) { (void *)&(v), sizeof(v) }
static range ranges[] = {
    R(options_mouse_mode), R(options_flags), R(options_edit), R(options_pressed_button), R(options_buttons),
    R(options_button_defs), R(Summoner_options), R(pxo_cfg.flags),
};
#undef R
static size_t world_size()
{
    size_t n = 0;
    for (auto &r : ranges)
        n += r.n;
    return n;
}
static void world_get(unsigned char *w)
{
    for (auto &r : ranges) {
        memcpy(w, r.p, r.n);
        w += r.n;
    }
}
static void world_set(const unsigned char *w)
{
    for (auto &r : ranges) {
        memcpy(r.p, w, r.n);
        w += r.n;
    }
}

static uint64_t rng;
static uint64_t rnd() { rng = mix(rng + 0x9e3779b97f4a7c15ull); return rng; }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static float rndf(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() % 1000001) / 1000000.0f; }
static const int keys[] = { 0, 0, 0, KEY_ESC, KEY_ESC, 0x02, 0x11, 0x2f, 0x31, 0xd2 };

// A float value: in range, on the steps of 0.1, at the clamps, outside, or NaN.
static float rnd_value(float lo, float hi)
{
    switch (rndi(8)) {
    case 0: return lo;
    case 1: return hi;
    case 2: return lo + (float)rndi(11) * 0.1f * (hi - lo);
    case 3: return rndf(lo - 1.0f, hi + 1.0f);
    case 4: return rndi(10) ? rndf(lo, hi) : __builtin_nanf("");
    default: return rndf(lo, hi);
    }
}
static void random_options(SummonerOptions *o)
{
    unsigned char *raw = (unsigned char *)o;
    for (size_t i = 0; i < sizeof *o; i++)
        raw[i] = (unsigned char)rnd();   // the padding too (a struct copy keeps it or not: the world compares it)
    o->sfx_volume = rnd_value(0.0f, 1.0f);
    o->music_volume = rnd_value(0.0f, 1.0f);
    o->eax = rndi(2);
    o->invert_camera = rndi(2);
    o->unk_0a = rndi(2);
    o->unk_0b = rndi(2);
    o->combat_flag = rndi(2);
    o->solo_confirm = rndi(2);
    o->dialogue_camera = rndi(5) - 1;
    o->detail_14 = rndi(5) - 1;
    o->detail_18 = rndi(5) - 1;
    o->texture_quality = rndi(5) - 1;
    o->lightmaps_off = rndi(2);
    o->cfg_21 = rndi(2);
    o->detail_24 = rndi(5) - 1;
    o->fog_quality = rndi(5) - 1;
    o->antialias = rndi(2);
    o->gamma_correction = rnd_value(0.7f, 2.2f);
    o->cfg_34 = rndi(2);
    o->camera_speed = rnd_value(1.0f, 2.0f);
    o->cfg_3c = rndi(2);
}

// The slider rectangles (the unit's .rdata, per resolution): the cursor is put on them.
extern const int options_sfx_slider_pos[3][2], options_sfx_slider_size[3][2], options_music_slider_pos[3][2],
    options_music_slider_size[3][2], options_camera_slider_pos[3][2], options_camera_slider_size[3][2],
    options_gamma_slider_pos[3][2], options_gamma_slider_size[3][2];

static ui_button_def defs0[75];

static void random_world()
{
    memcpy(options_button_defs, defs0, sizeof defs0);
    if (rndi(10) == 0)   // now and then a table entry with other flags (the table is .data)
        options_button_defs[rndi(74)].flags = rndi(8);   // not 74: flag 1 there would act on record 75, past the array
    for (int i = 0; i < 75; i++) {
        ui_button_state *b = &options_buttons[i];
        b->flags = rndi(8);
        b->bitmap = rndi(2801) - 1;
        b->x = rndi(1100) - 50;
        b->y = rndi(800) - 50;
        b->w = rndi(300);
        b->h = rndi(200);
    }
    options_mouse_mode = rndi(6) - 1;
    options_flags = (unsigned)rndi(8);
    options_pressed_button = rndi(10) == 0 ? rndi(78) - 2 : (rndi(2) ? 1 + 2 * rndi(37) : rndi(75));   // -2..75
    if (rndi(4) == 0)
        options_pressed_button = (int[]){ 1, 2, 19, 70, 71, 73 }[rndi(6)];
    random_options(&options_edit);
    random_options(&Summoner_options);
    pxo_cfg.flags = (unsigned)rnd();
    game_flags = (int)(rnd() & 0x800f);
    resolution_index = rndi(3);
    ui_hires = rndi(2);
    path_interface = rndi(40);
    gr_antialias_enabled = rndi(2);
    uint32_t m = (uint32_t)rnd(); memcpy(&gr_bitmap_wrap_mode, &m, 4);
    m = (uint32_t)rnd(); memcpy(&gr_rect_mode, &m, 4);
    // Now and then a knob at the start of its slider (the fill's width -1, 0 or 1: the draws' w > 0 test).
    if (rndi(4) == 0) {
        static const int knob[4] = { 1, 2, 19, 70 };
        const int (*const kpos[4])[2] = { options_sfx_slider_pos, options_music_slider_pos, options_camera_slider_pos,
                                          options_gamma_slider_pos };
        int k = rndi(4);
        ui_button_state *b = &options_buttons[knob[k]];
        b->x = kpos[k][resolution_index][0] - b->w / 2 + rndi(3) - 1;
    }
    // The cursor near a target.
    int kind = rndi(4);
    if (kind == 0) {
        int on = rndi(75);
        game_mouse_x = options_buttons[on].x + rndi(options_buttons[on].w + 1);
        game_mouse_y = options_buttons[on].y + rndi(options_buttons[on].h + 1);
    } else if (kind == 1) {
        const int (*pos)[2], (*size)[2];
        switch (rndi(4)) {
        case 0: pos = options_sfx_slider_pos; size = options_sfx_slider_size; break;
        case 1: pos = options_music_slider_pos; size = options_music_slider_size; break;
        case 2: pos = options_camera_slider_pos; size = options_camera_slider_size; break;
        default: pos = options_gamma_slider_pos; size = options_gamma_slider_size; break;
        }
        game_mouse_x = pos[resolution_index][0] + rndi(size[resolution_index][0] + 40) - 20;
        game_mouse_y = pos[resolution_index][1] + rndi(30) - 10;
    } else {
        game_mouse_x = rndi(1100) - 50;
        game_mouse_y = rndi(800) - 50;
    }
}

enum { F_COUNT = RS_OPTIONS_COUNT };
static const char *const fn_names[F_COUNT] = {
    "options_load_bitmaps", "options_init", "options_set_sfx_volume", "options_set_music_volume",
    "options_set_camera_speed", "options_apply_gamma", "options_set_eax", "options_set_solo_confirm",
    "options_set_invert_camera", "options_set_dialogue_camera", "options_set_cfg_3c", "options_set_combat_flag",
    "options_set_party_model_detail", "options_set_model_detail", "options_set_texture_quality",
    "options_set_lightmaps_off", "options_set_cfg_21", "options_set_detail_24", "options_set_fog_quality",
    "options_set_antialias", "options_set_cfg_34", "options_leave", "options_mouse_in_panel", "options_apply_and_save",
    "options_restore_volumes", "options_frame", "options_handle_click", "options_close", "options_update_buttons",
    "options_button_action", "options_drag_sliders", "options_draw", "options_draw_sfx_slider",
    "options_draw_music_slider", "options_draw_camera_speed_slider", "options_draw_gamma_slider",
};

// One side of a call: returns the function's int result (0 for void).
static long long run(int f, bool rust, int a, float x)
{
#define V(id, name, ...) case id: rust ? rs_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__); return 0;
#define RT(id, name, ...) case id: return rust ? rs_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__);
    switch (f) {
    V(RS_OPTIONS_LOAD_BITMAPS, options_load_bitmaps)
    V(RS_OPTIONS_INIT, options_init, a != 0)
    V(RS_OPTIONS_SET_SFX_VOLUME, options_set_sfx_volume, x)
    V(RS_OPTIONS_SET_MUSIC_VOLUME, options_set_music_volume, x)
    V(RS_OPTIONS_SET_CAMERA_SPEED, options_set_camera_speed, x)
    V(RS_OPTIONS_APPLY_GAMMA, options_apply_gamma, x)
    V(RS_OPTIONS_SET_EAX, options_set_eax, a != 0)
    V(RS_OPTIONS_SET_SOLO_CONFIRM, options_set_solo_confirm, a != 0)
    V(RS_OPTIONS_SET_INVERT_CAMERA, options_set_invert_camera, a != 0)
    V(RS_OPTIONS_SET_DIALOGUE_CAMERA, options_set_dialogue_camera, a)
    V(RS_OPTIONS_SET_CFG_3C, options_set_cfg_3c, a != 0)
    V(RS_OPTIONS_SET_COMBAT_FLAG, options_set_combat_flag, a != 0)
    V(RS_OPTIONS_SET_PARTY_MODEL_DETAIL, options_set_party_model_detail, a)
    V(RS_OPTIONS_SET_MODEL_DETAIL, options_set_model_detail, a)
    V(RS_OPTIONS_SET_TEXTURE_QUALITY, options_set_texture_quality, a)
    V(RS_OPTIONS_SET_LIGHTMAPS_OFF, options_set_lightmaps_off, a != 0)
    V(RS_OPTIONS_SET_CFG_21, options_set_cfg_21, a != 0)
    V(RS_OPTIONS_SET_DETAIL_24, options_set_detail_24, a)
    V(RS_OPTIONS_SET_FOG_QUALITY, options_set_fog_quality, a)
    V(RS_OPTIONS_SET_ANTIALIAS, options_set_antialias, a != 0)
    V(RS_OPTIONS_SET_CFG_34, options_set_cfg_34, a != 0)
    V(RS_OPTIONS_LEAVE, options_leave)
    RT(RS_OPTIONS_MOUSE_IN_PANEL, options_mouse_in_panel, a, (int)x)
    V(RS_OPTIONS_APPLY_AND_SAVE, options_apply_and_save)
    V(RS_OPTIONS_RESTORE_VOLUMES, options_restore_volumes)
    RT(RS_OPTIONS_FRAME, options_frame, a)
    RT(RS_OPTIONS_HANDLE_CLICK, options_handle_click, a)
    V(RS_OPTIONS_CLOSE, options_close)
    V(RS_OPTIONS_UPDATE_BUTTONS, options_update_buttons)
    V(RS_OPTIONS_BUTTON_ACTION, options_button_action, a)
    V(RS_OPTIONS_DRAG_SLIDERS, options_drag_sliders)
    V(RS_OPTIONS_DRAW, options_draw)
    V(RS_OPTIONS_DRAW_SFX_SLIDER, options_draw_sfx_slider)
    V(RS_OPTIONS_DRAW_MUSIC_SLIDER, options_draw_music_slider)
    V(RS_OPTIONS_DRAW_CAMERA_SPEED_SLIDER, options_draw_camera_speed_slider)
    V(RS_OPTIONS_DRAW_GAMMA_SLIDER, options_draw_gamma_slider)
    }
#undef V
#undef RT
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    memcpy(defs0, options_button_defs, sizeof defs0);

    size_t ws = world_size();
    unsigned char *w0 = (unsigned char *)malloc(ws), *wc = (unsigned char *)malloc(ws), *wr = (unsigned char *)malloc(ws);
    static log_t log_c, log_r;
    long calls[F_COUNT] = { 0 }, diffs[F_COUNT] = { 0 };
    long total = 0;
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    for (long c = 0; c < cases; c++) {
        int f = (int)(c % F_COUNT);
        random_world();
        int a;
        float x = 0.0f;
        if (f == RS_OPTIONS_FRAME || f == RS_OPTIONS_HANDLE_CLICK)
            a = keys[rndi((int)(sizeof keys / sizeof keys[0]))];
        else if (f == RS_OPTIONS_BUTTON_ACTION)
            a = rndi(78) - 2;
        else if (f == RS_OPTIONS_SET_DIALOGUE_CAMERA || f == RS_OPTIONS_SET_PARTY_MODEL_DETAIL || f == RS_OPTIONS_SET_MODEL_DETAIL
                 || f == RS_OPTIONS_SET_TEXTURE_QUALITY || f == RS_OPTIONS_SET_DETAIL_24 || f == RS_OPTIONS_SET_FOG_QUALITY)
            a = rndi(6) - 2;
        else if (f == RS_OPTIONS_MOUSE_IN_PANEL) {
            a = rndi(2000) - 500;
            x = (float)(rndi(2000) - 500);
        } else
            a = rndi(2);
        if (f == RS_OPTIONS_SET_SFX_VOLUME || f == RS_OPTIONS_SET_MUSIC_VOLUME)
            x = rnd_value(0.0f, 1.0f);
        else if (f == RS_OPTIONS_SET_CAMERA_SPEED)
            x = rnd_value(1.0f, 2.0f);
        else if (f == RS_OPTIONS_APPLY_GAMMA)
            x = rnd_value(0.7f, 2.2f);
        world_get(w0);
        case_seed = rnd();

        cur_log = &log_c; log_c.n = 0; call_no = 0;
        long long vc = run(f, false, a, x);
        world_get(wc);

        world_set(w0);
        cur_log = &log_r; log_r.n = 0; call_no = 0;
        long long vr = run(f, true, a, x);
        world_get(wr);

        calls[f]++;
        bool same_log = log_c.n == log_r.n && !memcmp(log_c.v, log_r.v, sizeof(uint64_t) * log_c.n);
        bool same_world = !memcmp(wc, wr, ws);
        if (vc != vr || !same_log || !same_world) {
            if (diffs[f] < 3) {
                int at = 0;
                while (at < log_c.n && at < log_r.n && log_c.v[at] == log_r.v[at])
                    at++;
                printf("  differs: %s case %ld (a %d, x %08llx): result %lld / %lld, log %d / %d (first at %d: %llx / %llx), world %s\n",
                       fn_names[f], c, a, (unsigned long long)fb(x), vc, vr, log_c.n, log_r.n, at,
                       at < log_c.n ? (unsigned long long)log_c.v[at] : 0ull,
                       at < log_r.n ? (unsigned long long)log_r.v[at] : 0ull, same_world ? "same" : "differs");
                if (!same_world) {
                    size_t o = 0;
                    while (o < ws && wc[o] == wr[o])
                        o++;
                    size_t base = 0;
                    for (auto &r : ranges) {
                        if (o < base + r.n) {
                            printf("    world range %d +%zu: %02x / %02x\n", (int)(&r - ranges), o - base, wc[o], wr[o]);
                            break;
                        }
                        base += r.n;
                    }
                }
            }
            diffs[f]++;
            total++;
        }
    }
    printf("options difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < F_COUNT; f++)
        printf("  %-38s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("options difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
