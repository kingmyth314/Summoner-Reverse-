// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module options (the options screen,
// screen 12: game/new_options.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_OPTIONS. Not
// original code. Notes: src/rust/notes/options.md.
//
// The public names of the unit's 36 functions are defined here (the unit's own bodies are cpp_<name> under RUST_OPTIONS,
// include/engine/rust/options_rust.h). --rust: each forwards to the Rust export rs_options_<name>. Check build
// (--rust-check), the outermost call only (the depth guard):
// - compared (30 functions: every one but the six below): the Rust first, in dry mode, on a snapshot of the unit's .bss
//   (options_mouse_mode, options_flags, options_edit, options_pressed_button, options_buttons) and of what the unit
//   writes outside it (Summoner_options, pxo_cfg_flags); the snapshot written back; the C++; the states and the two
//   lists of world calls compared; the game keeps the C++'s. In dry mode the Rust's world shims (the volumes, EAX, gamma,
//   pause, summoner_cfg_save, options_apply_detail, sounds, the screen change) record the call instead of making it;
//   the unit's own calls of the same functions are #defined to the recorders options_rec_* under RUST_OPTIONS_CHECK
//   (new_options.cpp), which record and then make the call (the registry module's device, notes/registry.md). So
//   nothing is applied, saved or played twice. The queries both sides make (game_is_paused, snd_is_eax_enabled,
//   gr_is_mode_supported, point_in_rect, mouse_was_pressed, mouse_is_down, ui_choice_popup_is_active) change nothing
//   (read in the source, 2026-12-17). A screen change (interface_set_screen) runs options_leave nested on the C++ side
//   only, which may write Summoner_options and pxo_cfg_flags: when either list holds a screen change, those two are
//   not compared, and the C++ recorder records nothing while the screen change runs.
// - trace-only (they load bitmaps or draw: the screen trace's draw hash and GrTrace check them): options_load_bitmaps,
//   options_draw and the four slider draws.
// No function of the unit draws a random number. Differences go to experimental.log ("rust options: <name> differs
// ..."), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// The planted faults (acceptance only, as status' RustStatusFault): the glue reads [Debug] RustOptionsFault at the first
// frame into the Rust's rs_options_fault (1 a state fault, 2 a draw fault: options.rs; 0 or absent in every normal run)
// and logs "PLANTED FAULT". Set it only through a scenario's #ini line. The C++ (plain, settled, and the check build's
// compared C++ side) has no fault.
#ifdef RUST_OPTIONS
#ifndef RUST_OPTIONS_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/options.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <stdio.h>
#include <string.h>
#include "vsdk/gr/gr.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/snd/snd.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/levelrender.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_options.h"
#include "summoner/multi/multi.h"
#include "engine/rust/options_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "experimental/ui_shift.h"   // Under FIXED_BUILD, gr_rect is the widescreen wrapper, as in the unit; keep it last

// The unit's .bss the glue reads (no header declares them).
extern int options_mouse_mode;
extern unsigned int options_flags;
extern SummonerOptions options_edit;
extern int options_pressed_button;
extern ui_button_state options_buttons[75];

static const char *const fn_names[RS_OPTIONS_COUNT] = {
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
// 1 = compared, 0 = trace-only.
static const unsigned char fn_checked[RS_OPTIONS_COUNT] = {
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0,
};
RG_COUNTERS(RS_OPTIONS_COUNT);
RG_MODULE(M, "options", RS_OPTIONS_COUNT, fn_names, rs_options_counters, fn_checked);
#ifdef RUST_OPTIONS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

// ---- The world-call recorder (check build) ---------------------------------------------------------------------------

// Side 0 = the Rust (dry: the call is recorded, not made), side 1 = the C++ (recorded, then made); -1 = not recording.
enum { W_SND_GROUP_VOLUME = 1, W_MUSIC_VOLUME, W_EAX_RESTORE, W_EAX_MUTE, W_GAMMA, W_PAUSE, W_UNPAUSE, W_CFG_SAVE,
       W_APPLY_DETAIL, W_SOUND, W_SCREEN };
static const char *const w_names[] = { "?", "snd_set_group_volume", "music_set_volume", "eax_restore_reverb",
                                       "eax_mute_reverb", "gr_set_gamma", "game_pause", "game_unpause",
                                       "summoner_cfg_save", "options_apply_detail", "game_play_sound",
                                       "interface_set_screen" };
struct rec_entry {
    int id;
    long long a, b, c;
};
#define REC_MAX 96
static rec_entry rec_log[2][REC_MAX];
static int rec_n[2];
static int rec_side = -1;
static int rec_pause;       // > 0 while a recorded screen change runs (its nested calls are not this call's)
static unsigned long long rec_dry_calls, rec_screen_changes;

static inline long long fbits(float f) { return (long long)rg_fbits(f); }
static void rec_add(int side, int id, long long a = 0, long long b = 0, long long c = 0)
{
    int n = rec_n[side]++;
    if (n < REC_MAX)
        rec_log[side][n] = { id, a, b, c };
}
// The Rust side of a comparison: the call is only recorded.
static inline bool dry() { return check && rec_side == 0; }
// The C++ side: the recorders log the unit's calls.
static inline bool rec_cpp() { return rec_side == 1 && rec_pause == 0; }

#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report(const char *when)
{
    char extra[200];
    snprintf(extra, sizeof extra, "; world calls recorded in dry mode (Rust) %llu, compared calls with a screen change %llu",
             rec_dry_calls, rec_screen_changes);
    rg_report(&M, &fmt, check, when, check ? extra : NULL);
}
static void report_at_exit() { report("at exit"); }

void rust_options_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        rs_options_fault = exp_ini_int("Debug", "RustOptionsFault", 0);
        if (rs_options_fault)
            exp_log("rust options: PLANTED FAULT %d ([Debug] RustOptionsFault): a test run, not a game", rs_options_fault);
        exp_log("rust options: %s", check ? "check mode (--rust-check)" : "--rust");
    }
    if (r == 2)
        report("5 s");
}
void rust_options_level_loaded() {}
#endif

// ---- The shims (the Rust's calls out of the unit) ------------------------------------------------------------------

static_assert(sizeof(gr::Mode) == 4, "rust_options: gr::Mode is one dword");
static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m = gr_bitmap_wrap_mode;
    memcpy(&m, &bits, sizeof bits);
    return m;
}

extern "C" {
// Queries (both sides make them; none writes anything).
#ifndef RUST_OPTIONS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float options_cb_ui_get_scale() { return ui_get_scale(); }
int options_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void options_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
bool options_cb_game_is_paused() { return game_is_paused(); }
#endif
#ifndef RUST_OPTIONS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool options_cb_snd_is_eax_enabled() { return snd_is_eax_enabled(); }
#endif
#ifndef RUST_OPTIONS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool options_cb_lightmap_multitexture_supported() { return gr_is_mode_supported(&gr_mode_lightmap_multitexture); }
bool options_cb_point_in_rect(int px, int py, int x, int y, int w, int h) { return point_in_rect(px, py, x, y, w, h); }
bool options_cb_mouse_was_pressed(int button) { return mouse_was_pressed(button); }
bool options_cb_mouse_is_down(int button) { return mouse_is_down(button); }
bool options_cb_ui_choice_popup_is_active() { return ui_choice_popup_is_active(); }
#endif
#ifndef RUST_OPTIONS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
unsigned int *options_cb_pxo_cfg_flags_ptr() { return &pxo_cfg_flags; }
#endif

// The world: in dry mode (the Rust side of a comparison) recorded only.
#define DRY(...)                                                                                                       \
    do {                                                                                                               \
        if (dry()) {                                                                                                   \
            rec_add(0, __VA_ARGS__);                                                                                   \
            rec_dry_calls++;                                                                                           \
            return;                                                                                                    \
        }                                                                                                              \
    } while (0)
#ifndef RUST_OPTIONS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void options_cb_snd_set_group_volume(int group, float volume) { DRY(W_SND_GROUP_VOLUME, group, fbits(volume)); snd_set_group_volume(group, volume); }
#endif
#ifndef RUST_OPTIONS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void options_cb_music_set_volume(float volume) { DRY(W_MUSIC_VOLUME, fbits(volume)); music_set_volume(volume); }
#endif
#ifndef RUST_OPTIONS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void options_cb_eax_restore_reverb() { DRY(W_EAX_RESTORE); eax_restore_reverb(); }
void options_cb_eax_mute_reverb() { DRY(W_EAX_MUTE); eax_mute_reverb(); }
#endif
#ifndef RUST_OPTIONS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void options_cb_gr_set_gamma(float gamma) { DRY(W_GAMMA, fbits(gamma)); gr_set_gamma(gamma); }
void options_cb_game_pause(int a, int b) { DRY(W_PAUSE, a, b); game_pause(a, b); }
void options_cb_game_unpause() { DRY(W_UNPAUSE); game_unpause(); }
void options_cb_summoner_cfg_save() { DRY(W_CFG_SAVE); summoner_cfg_save(); }
void options_cb_options_apply_detail() { DRY(W_APPLY_DETAIL); options_apply_detail(); }
void options_cb_interface_set_screen(int id, void *arg) { DRY(W_SCREEN, id, (long long)(size_t)arg); interface_set_screen(id, arg); }
int options_cb_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    if (dry()) {
        rec_add(0, W_SOUND, handle, (fbits(volume) << 32) | (unsigned)fbits(pan), ((long long)unused << 32) | (unsigned)group);
        rec_dry_calls++;
        return 0;   // the unit ignores the result
    }
    return game_play_sound(handle, volume, pan, unused, group);
}
#endif
#undef DRY

// Draws (the widescreen wrappers under FIXED_BUILD: ui_shift.h, included last, makes gr_rect ui_gr_rect, as the unit's
// own call).
#ifndef RUST_OPTIONS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void options_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void options_cb_gr_set_color_ptr(void *c) { gr_set_color_ptr((Color *)c); }
void options_cb_gr_rect(int x, int y, int w, int h, unsigned mode, float z) { gr_rect(x, y, w, h, mode_of(mode), z); }
void options_cb_ui_bitmap_scaled(int bm, int x, int y, unsigned mode) { ui_bitmap_scaled(bm, x, y, mode_of(mode)); }
void options_cb_ui_choice_popup_draw() { ui_choice_popup_draw(); }
void options_cb_options_draw_version() { options_draw_version(); }
#endif
}

// ---- The public names -----------------------------------------------------------------------------------------------

#ifndef RUST_OPTIONS_CHECK

void options_load_bitmaps() { rs_options_load_bitmaps(); }
void options_init(bool in_game) { rs_options_init(in_game); }
void options_set_sfx_volume(float volume) { rs_options_set_sfx_volume(volume); }
void options_set_music_volume(float volume) { rs_options_set_music_volume(volume); }
void options_set_camera_speed(float speed) { rs_options_set_camera_speed(speed); }
void options_apply_gamma(float gamma) { rs_options_apply_gamma(gamma); }
void options_set_eax(bool on) { rs_options_set_eax(on); }
void options_set_solo_confirm(bool on) { rs_options_set_solo_confirm(on); }
void options_set_invert_camera(bool on) { rs_options_set_invert_camera(on); }
void options_set_dialogue_camera(int mode) { rs_options_set_dialogue_camera(mode); }
void options_set_cfg_3c(bool on) { rs_options_set_cfg_3c(on); }
void options_set_combat_flag(bool on) { rs_options_set_combat_flag(on); }
void options_set_party_model_detail(int level) { rs_options_set_party_model_detail(level); }
void options_set_model_detail(int level) { rs_options_set_model_detail(level); }
void options_set_texture_quality(int quality) { rs_options_set_texture_quality(quality); }
void options_set_lightmaps_off(bool off) { rs_options_set_lightmaps_off(off); }
void options_set_cfg_21(bool on) { rs_options_set_cfg_21(on); }
void options_set_detail_24(int level) { rs_options_set_detail_24(level); }
void options_set_fog_quality(int quality) { rs_options_set_fog_quality(quality); }
void options_set_antialias(bool on) { rs_options_set_antialias(on); }
void options_set_cfg_34(bool on) { rs_options_set_cfg_34(on); }
void options_leave() { rs_options_leave(); }
bool options_mouse_in_panel(int x, int y) { return rs_options_mouse_in_panel(x, y); }
void options_apply_and_save() { rs_options_apply_and_save(); }
void options_restore_volumes() { rs_options_restore_volumes(); }
int options_frame(int key) { return rs_options_frame(key); }
int options_handle_click(int key) { return rs_options_handle_click(key); }
void options_close() { rs_options_close(); }
void options_update_buttons() { rs_options_update_buttons(); }
void options_button_action(int button) { rs_options_button_action(button); }
void options_drag_sliders() { rs_options_drag_sliders(); }
void options_draw() { rs_options_draw(); }
void options_draw_sfx_slider() { rs_options_draw_sfx_slider(); }
void options_draw_music_slider() { rs_options_draw_music_slider(); }
void options_draw_camera_speed_slider() { rs_options_draw_camera_speed_slider(); }
void options_draw_gamma_slider() { rs_options_draw_gamma_slider(); }

#else

// The recorders of the unit's own world calls (new_options.cpp #defines its calls to these under RUST_OPTIONS_CHECK).
void options_rec_snd_set_group_volume(int group, float volume)
{
    if (rec_cpp())
        rec_add(1, W_SND_GROUP_VOLUME, group, fbits(volume));
    snd_set_group_volume(group, volume);
}
void options_rec_music_set_volume(float volume)
{
    if (rec_cpp())
        rec_add(1, W_MUSIC_VOLUME, fbits(volume));
    music_set_volume(volume);
}
void options_rec_eax_restore_reverb()
{
    if (rec_cpp())
        rec_add(1, W_EAX_RESTORE);
    eax_restore_reverb();
}
void options_rec_eax_mute_reverb()
{
    if (rec_cpp())
        rec_add(1, W_EAX_MUTE);
    eax_mute_reverb();
}
void options_rec_gr_set_gamma(float gamma)
{
    if (rec_cpp())
        rec_add(1, W_GAMMA, fbits(gamma));
    gr_set_gamma(gamma);
}
void options_rec_game_pause(int a, int b)
{
    if (rec_cpp())
        rec_add(1, W_PAUSE, a, b);
    game_pause(a, b);
}
void options_rec_game_unpause()
{
    if (rec_cpp())
        rec_add(1, W_UNPAUSE);
    game_unpause();
}
void options_rec_summoner_cfg_save()
{
    if (rec_cpp())
        rec_add(1, W_CFG_SAVE);
    summoner_cfg_save();
}
void options_rec_options_apply_detail()
{
    if (rec_cpp())
        rec_add(1, W_APPLY_DETAIL);
    options_apply_detail();
}
int options_rec_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    if (rec_cpp())
        rec_add(1, W_SOUND, handle, (fbits(volume) << 32) | (unsigned)fbits(pan), ((long long)unused << 32) | (unsigned)group);
    return game_play_sound(handle, volume, pan, unused, group);
}
void options_rec_interface_set_screen(int id, void *arg)
{
    if (rec_cpp())
        rec_add(1, W_SCREEN, id, (long long)(size_t)arg);
    rec_pause++;
    interface_set_screen(id, arg);
    rec_pause--;
}

static rg_snapshot snap, snap_out;

// The unit's .bss, and (snap_out) what the unit writes outside it: Summoner_options and pxo_cfg_flags (Accept).
static void snap_unit()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, options_mouse_mode);
    RG_SNAP_VAR(&snap, options_flags);
    RG_SNAP_VAR(&snap, options_edit);
    RG_SNAP_VAR(&snap, options_pressed_button);
    RG_SNAP_VAR(&snap, options_buttons);
    rg_snap_save(&snap);
    rg_snap_clear(&snap_out);
    RG_SNAP_VAR(&snap_out, Summoner_options);
    rg_snap_add(&snap_out, "pxo_cfg_flags", &pxo_cfg_flags, sizeof pxo_cfg_flags);
    rg_snap_save(&snap_out);
}

static bool has_screen_change(int side)
{
    for (int i = 0; i < rec_n[side] && i < REC_MAX; i++)
        if (rec_log[side][i].id == W_SCREEN)
            return true;
    return false;
}

// The two lists of world calls: the same calls with the same arguments in the same order.
static void compare_lists(rg_check *k)
{
    if (rec_n[0] > REC_MAX || rec_n[1] > REC_MAX)
        rg_note(k, " world calls past the log (%d / %d);", rec_n[0], rec_n[1]);
    int n = rec_n[0] < rec_n[1] ? rec_n[0] : rec_n[1];
    if (n > REC_MAX)
        n = REC_MAX;
    for (int i = 0; i < n; i++) {
        const rec_entry &r = rec_log[0][i], &c = rec_log[1][i];
        if (r.id != c.id || r.a != c.a || r.b != c.b || r.c != c.c) {
            rg_note(k, " world call %d: rs %s(%llx, %llx, %llx) cpp %s(%llx, %llx, %llx);", i, w_names[r.id], r.a, r.b, r.c,
                    w_names[c.id], c.a, c.b, c.c);
            return;
        }
    }
    if (rec_n[0] != rec_n[1])
        rg_note(k, " world calls rs %d cpp %d (first extra: %s);", rec_n[0], rec_n[1],
                w_names[rec_n[0] > rec_n[1] ? rec_log[0][n].id : rec_log[1][n].id]);
}

static void finish(rg_check *k)
{
    rec_side = -1;
    rg_snap_compare(&snap, k, true);
    bool screen = has_screen_change(0) || has_screen_change(1);
    if (screen)
        rec_screen_changes++;
    else
        rg_snap_compare(&snap_out, k, true);
    compare_lists(k);
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

#define TRACE_ONLY(id, call) RG_TRACE_ONLY(&M, id, call)

// The compared forms: the Rust (dry) on the snapshot, the snapshot written back, the C++ (recorded).
#define COMPARE_BEGIN(id)                                                                                              \
    rg_check k;                                                                                                        \
    rg_begin(&k, &M, id);                                                                                              \
    snap_unit();                                                                                                       \
    rec_n[0] = rec_n[1] = 0;                                                                                           \
    rec_pause = 0;                                                                                                     \
    rec_side = 0
#define COMPARE_MID(id)                                                                                                \
    rg_snap_mid(&snap);                                                                                                \
    rg_snap_mid(&snap_out);                                                                                            \
    rec_side = 1;                                                                                                      \
    M.cpp[id]++
#define COMPARE_VOID(id, rs_call, cpp_call)                                                                            \
    do {                                                                                                               \
        COMPARE_BEGIN(id);                                                                                             \
        rs_call;                                                                                                       \
        COMPARE_MID(id);                                                                                               \
        cpp_call;                                                                                                      \
        finish(&k);                                                                                                    \
    } while (0)
#define COMPARE_RET(T, id, rs_call, cpp_call)                                                                          \
    do {                                                                                                               \
        COMPARE_BEGIN(id);                                                                                             \
        T r = rs_call;                                                                                                 \
        COMPARE_MID(id);                                                                                               \
        T v = cpp_call;                                                                                                \
        rg_ck_i(&k, "result", (long long)r, (long long)v);                                                             \
        finish(&k);                                                                                                    \
        return v;                                                                                                      \
    } while (0)

// ---- Trace-only -----------------------------------------------------------------------------------------------------

void options_load_bitmaps() { TRACE_ONLY(RS_OPTIONS_LOAD_BITMAPS, cpp_options_load_bitmaps()); }
void options_draw() { TRACE_ONLY(RS_OPTIONS_DRAW, cpp_options_draw()); }
void options_draw_sfx_slider() { TRACE_ONLY(RS_OPTIONS_DRAW_SFX_SLIDER, cpp_options_draw_sfx_slider()); }
void options_draw_music_slider() { TRACE_ONLY(RS_OPTIONS_DRAW_MUSIC_SLIDER, cpp_options_draw_music_slider()); }
void options_draw_camera_speed_slider() { TRACE_ONLY(RS_OPTIONS_DRAW_CAMERA_SPEED_SLIDER, cpp_options_draw_camera_speed_slider()); }
void options_draw_gamma_slider() { TRACE_ONLY(RS_OPTIONS_DRAW_GAMMA_SLIDER, cpp_options_draw_gamma_slider()); }

// ---- Compared -------------------------------------------------------------------------------------------------------

#define COMPARED_VOID0(name, ID)                                                                                       \
    void name()                                                                                                        \
    {                                                                                                                  \
        RG_NESTED(&M, ID, cpp_##name());                                                                               \
        COMPARE_VOID(ID, rs_##name(), cpp_##name());                                                                   \
    }
#define COMPARED_VOID1(name, ID, T)                                                                                    \
    void name(T a)                                                                                                     \
    {                                                                                                                  \
        RG_NESTED(&M, ID, cpp_##name(a));                                                                              \
        COMPARE_VOID(ID, rs_##name(a), cpp_##name(a));                                                                 \
    }
COMPARED_VOID1(options_init, RS_OPTIONS_INIT, bool)
COMPARED_VOID1(options_set_sfx_volume, RS_OPTIONS_SET_SFX_VOLUME, float)
COMPARED_VOID1(options_set_music_volume, RS_OPTIONS_SET_MUSIC_VOLUME, float)
COMPARED_VOID1(options_set_camera_speed, RS_OPTIONS_SET_CAMERA_SPEED, float)
COMPARED_VOID1(options_apply_gamma, RS_OPTIONS_APPLY_GAMMA, float)
COMPARED_VOID1(options_set_eax, RS_OPTIONS_SET_EAX, bool)
COMPARED_VOID1(options_set_solo_confirm, RS_OPTIONS_SET_SOLO_CONFIRM, bool)
COMPARED_VOID1(options_set_invert_camera, RS_OPTIONS_SET_INVERT_CAMERA, bool)
COMPARED_VOID1(options_set_dialogue_camera, RS_OPTIONS_SET_DIALOGUE_CAMERA, int)
COMPARED_VOID1(options_set_cfg_3c, RS_OPTIONS_SET_CFG_3C, bool)
COMPARED_VOID1(options_set_combat_flag, RS_OPTIONS_SET_COMBAT_FLAG, bool)
COMPARED_VOID1(options_set_party_model_detail, RS_OPTIONS_SET_PARTY_MODEL_DETAIL, int)
COMPARED_VOID1(options_set_model_detail, RS_OPTIONS_SET_MODEL_DETAIL, int)
COMPARED_VOID1(options_set_texture_quality, RS_OPTIONS_SET_TEXTURE_QUALITY, int)
COMPARED_VOID1(options_set_lightmaps_off, RS_OPTIONS_SET_LIGHTMAPS_OFF, bool)
COMPARED_VOID1(options_set_cfg_21, RS_OPTIONS_SET_CFG_21, bool)
COMPARED_VOID1(options_set_detail_24, RS_OPTIONS_SET_DETAIL_24, int)
COMPARED_VOID1(options_set_fog_quality, RS_OPTIONS_SET_FOG_QUALITY, int)
COMPARED_VOID1(options_set_antialias, RS_OPTIONS_SET_ANTIALIAS, bool)
COMPARED_VOID1(options_set_cfg_34, RS_OPTIONS_SET_CFG_34, bool)
COMPARED_VOID0(options_leave, RS_OPTIONS_LEAVE)
COMPARED_VOID0(options_apply_and_save, RS_OPTIONS_APPLY_AND_SAVE)
COMPARED_VOID0(options_restore_volumes, RS_OPTIONS_RESTORE_VOLUMES)
COMPARED_VOID0(options_close, RS_OPTIONS_CLOSE)
COMPARED_VOID0(options_update_buttons, RS_OPTIONS_UPDATE_BUTTONS)
COMPARED_VOID1(options_button_action, RS_OPTIONS_BUTTON_ACTION, int)
COMPARED_VOID0(options_drag_sliders, RS_OPTIONS_DRAG_SLIDERS)

bool options_mouse_in_panel(int x, int y)
{
    RG_NESTED(&M, RS_OPTIONS_MOUSE_IN_PANEL, cpp_options_mouse_in_panel(x, y));
    COMPARE_RET(bool, RS_OPTIONS_MOUSE_IN_PANEL, rs_options_mouse_in_panel(x, y), cpp_options_mouse_in_panel(x, y));
}

int options_frame(int key)
{
    RG_NESTED(&M, RS_OPTIONS_FRAME, cpp_options_frame(key));
    COMPARE_RET(int, RS_OPTIONS_FRAME, rs_options_frame(key), cpp_options_frame(key));
}

int options_handle_click(int key)
{
    RG_NESTED(&M, RS_OPTIONS_HANDLE_CLICK, cpp_options_handle_click(key));
    COMPARE_RET(int, RS_OPTIONS_HANDLE_CLICK, rs_options_handle_click(key), cpp_options_handle_click(key));
}

#endif // RUST_OPTIONS_CHECK

#endif // RUST_OPTIONS_RETIRED
#endif // RUST_OPTIONS
