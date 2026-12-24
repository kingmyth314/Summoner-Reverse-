// The Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/cutscene.md, 2026-12-15): the glue of the module
// cutscene (game/unnamed_cutscene_0x434900.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_CUTSCENE. Not original code.
//
// --rust (RUST_CUTSCENE): each of the unit's 19 ported public names (11 free functions, 8 cutscene members) forwards
// to the Rust export rs_cutscene_<name> (src/rust/pathfinding/src/cutscene.rs); the C++ bodies, renamed cpp_<name> in
// the unit (the members to cutscene_cs_cpp, engine/rust/cutscene_rust.h), are linked but not called. The Rust's
// call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1), with four event counters (fogs[-1]
// read, saved actors past 175, a data path of 256 bytes or more, a handle index outside the object's arrays).
//
// --rust-check (RUST_CUTSCENE_CHECK as well):
//   - the 16 trace-only functions run the C++ only. Every one of them changes the world through code this module
//     cannot snapshot: the effect system (fx_attach_to_character, fx_add_effect, fx_create_*, fx_destroy, the pause and
//     resume), sounds and music, the file system's search paths (file_add_path / file_remove_path), the loading
//     screen, the level visibility overrides, the cutscene script, the camera's sequences, the AI (goals, idle),
//     character speed, AI activity, armour textures and item effects, the summon stash, the input lock, a level change
//     (game_change_level), a game state change, and TextFile's read position and the alloc pool (the $VisSet parser).
//     Their test is the frame-by-frame state trace of the --rust build against the plain build
//     (docs/future/repeatable-runs.md; what of the cutscene state the trace sees: src/rust/notes/cutscene.md) and the
//     module's difftest (tools/rust-cutscene-difftest.mjs).
//   - the 3 check-mode functions run both sides, the Rust first: cutscene::get_fog_distances (it only reads; the
//     snapshot is its two out floats), cutscene_end_special_cases (Snow_enabled) and cutscene_shutdown_stub (empty).
//     Only the outermost entry compares (the depth guard). None of them calls another module's code.
#if defined(RUST_CUTSCENE) && !defined(RUST_CUTSCENE_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/cutscene.rs has the callbacks

#include <windows.h>
#include <stdio.h>
#include <string.h>
#include "vsdk/os/console.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/parse/parse.h"
#include "vsdk/vfile/file.h"
#include "vsdk/gr/gr.h"
#include "vsdk/snd/snd.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "engine/camera/camera.h"
#include "engine/camera/camera_sequence.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/effects/fx.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/levelrender.h"
#include "levelscripts/level_scripts.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "engine/rust/cutscene_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_BIND_ACTORS, F_LOAD_SOUNDS, F_UNLOAD, F_SET_DATA_PATH, F_CLEAR_DATA_PATH, F_LOAD_DATA, F_GET_FOG_DISTANCES,
    F_APPLY_VIS_OVERRIDES, F_PARSE_VISSET, F_PLAY, F_START_SPECIAL_CASES, F_CLEANUP, F_END_SPECIAL_CASES,
    F_SEQUENCE_UPDATE, F_EVENTS_FRAME, F_SHUTDOWN_STUB, F_PLAY_ESCAPE, F_CHANGE_LEVEL_FOR, F_CMD_STOP_CUTSCENE, F_COUNT
};
static_assert(F_COUNT == RS_CS_COUNT, "rust_cutscene: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "cutscene::bind_actors", "cutscene::load_sounds", "cutscene::unload", "cutscene::set_data_path",
    "cutscene::clear_data_path", "cutscene::load_data", "cutscene::get_fog_distances", "cutscene::apply_vis_overrides",
    "cutscene_parse_visset", "cutscene_play", "cutscene_start_special_cases", "cutscene_cleanup",
    "cutscene_end_special_cases", "cutscene_sequence_update", "cutscene_events_frame", "cutscene_shutdown_stub",
    "cutscene_play_escape", "cutscene_change_level_for", "cmd_stop_cutscene",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0,
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------
extern "C" {
#ifndef RUST_CUTSCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
char *rs_cutscene_cb_get_name(Character *c) { return c->get_name(); }
int rs_cutscene_cb_fx_attach_to_character(const char *name, int handle, int tag, int source, bool a, bool b)
{
    return fx_attach_to_character(name, handle, tag, source, a, b);
}
int rs_cutscene_cb_fx_add_effect_zero(const char *name) { return fx_add_effect(name, &vector3_zero, &identity_matrix, 0); }
void rs_cutscene_cb_vfx_preload(const char *name) { vfx_preload(name, NULL); }
void rs_cutscene_cb_snd_level_page_in() { snd_level_page_in(); }
#endif
int rs_cutscene_cb_snd_get_handle(const char *name) { return snd_get_handle(name, 1.0f, 1.0f, 1.0f, 0, true); }
#ifndef RUST_CUTSCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cutscene_cb_fx_destroy(int h) { fx_destroy(h); }
void rs_cutscene_cb_snd_stop(int s) { snd_stop(s); }
void rs_cutscene_cb_snd_free(int s) { snd_free(s); }
int rs_cutscene_cb_file_add_path(const char *dir, const char *exts) { return file_add_path(dir, exts); }
void rs_cutscene_cb_file_remove_path(int id) { file_remove_path(id); }
void rs_cutscene_cb_draw_loading() { cutscene_draw_loading(); }
bool rs_cutscene_cb_load_files(cutscene *cs, cutscene_entry *e) { return cs->load_files(e); }
void rs_cutscene_cb_loading_finish() { cutscene_loading_finish(); }
void rs_cutscene_cb_level_vis_force_reset() { level_vis_force_reset(); }
void rs_cutscene_cb_level_vis_force_add(const char *name) { level_vis_force_add(name); }
bool rs_cutscene_cb_tf_accept(TextFile *tf, const char *s) { return tf->Accept(s); }
int rs_cutscene_cb_tf_parse_int(TextFile *tf) { return tf->ParseInt(); }
bool rs_cutscene_cb_tf_peek(TextFile *tf, const char *s) { return tf->Peek(s); }
int rs_cutscene_cb_tf_parse_string(TextFile *tf, char *dest, int size, char open, char close)
{
    return tf->ParseString(dest, size, open, close);
}
void *rs_cutscene_cb_pool_alloc(int size) { return cutscene_alloc_pool.Alloc(size); }
void rs_cutscene_cb_begin_loading(int total) { cutscene_begin_loading(total); }
void rs_cutscene_cb_summon_stash() { summon_stash_for_cutscene(); }
void rs_cutscene_cb_fx_destroy_spell_effects() { fx_destroy_spell_effects(); }
void rs_cutscene_cb_fx_pause() { fx_pause_for_cutscene(); }
void rs_cutscene_cb_ui_input_lock() { ui_input_lock(); }
float rs_cutscene_cb_fog_get_far_current() { return fog_get_far_current(); }
float rs_cutscene_cb_fog_get_near_current() { return fog_get_near_current(); }
void rs_cutscene_cb_level_ambient_pause_all() { level_ambient_pause_all(); }
int rs_cutscene_cb_music_get_current() { return music_get_current(); }
void rs_cutscene_cb_music_stop(int ms) { music_stop(ms); }
void rs_cutscene_cb_snd_stop_all() { snd_stop_all(); }
void rs_cutscene_cb_camera_clear_transform() { game_camera.set_sequence_transform(NULL, NULL); }
void rs_cutscene_cb_level_vis_force_begin() { level_vis_force_begin(); }
bool rs_cutscene_cb_script_load(const char *name) { return cutscene_script_load(name); }
void rs_cutscene_cb_goals_mark_keep(Character *c) { c->ai.goals_mark_keep(); }
void rs_cutscene_cb_clear_all_effects(Character *c) { c->clear_all_effects(); }
bool rs_cutscene_cb_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }
void rs_cutscene_cb_ai_go_idle(Character *c) { c->ai.go_idle(); }
int rs_cutscene_cb_name_hash_nocase(const char *s) { return name_hash_nocase(s); }
#endif
void rs_cutscene_cb_hover_tints_clear()
{
    hover_tint_set_object(NULL, 0, 0, 0);
    hover_tint_set_character(NULL, 0, 0, 0);
}
void rs_cutscene_cb_gr_set_vsync(bool on) { gr_set_vsync(on); }
#ifndef RUST_CUTSCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cutscene_cb_serpent_walk_anim() { serpent_set_cutscene_walk_anim(); }
void rs_cutscene_cb_snd_level_release() { snd_level_release(); }
void rs_cutscene_cb_snd_stop_fade(int s, int ms) { snd_stop_fade(s, ms); }
void rs_cutscene_cb_music_play(int m, bool loop) { music_play(m, loop); }
void rs_cutscene_cb_script_unload() { cutscene_script_unload(); }
void rs_cutscene_cb_set_speed_scale(Character *c, float speed, bool now) { c->set_speed_scale(speed, now); }
void rs_cutscene_cb_set_ai_active(Character *c, int on) { c->set_ai_active(on); }
void rs_cutscene_cb_set_armour_alt_texture(Character *c, bool on, bool force) { c->set_armour_alt_texture(on, force); }
void rs_cutscene_cb_refresh_item_status_effects(Character *c) { c->refresh_item_status_effects(); }
void rs_cutscene_cb_level_ambient_unpause_all() { level_ambient_unpause_all(); }
void rs_cutscene_cb_camera_end_sequence(bool restore) { game_camera.end_sequence(restore); }
void rs_cutscene_cb_fog_set_distances(float near_dist, float far_dist) { fog_set_distances(near_dist, far_dist); }
void rs_cutscene_cb_level_vis_force_end() { level_vis_force_end(); }
#endif
void rs_cutscene_cb_printf_int(const char *fmt, int v) { printf(fmt, v); }
void rs_cutscene_cb_printf(const char *fmt) { printf(fmt); }
#ifndef RUST_CUTSCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cutscene_cb_effects_release_cutscene_memory() { effects_release_cutscene_memory(); }
void rs_cutscene_cb_frametime_restore_limits() { frametime_restore_limits(); }
void rs_cutscene_cb_ui_input_unlock() { ui_input_unlock(); }
void rs_cutscene_cb_fx_resume() { fx_resume_after_cutscene(); }
void rs_cutscene_cb_summon_restore() { summon_restore_after_cutscene(); }
void rs_cutscene_cb_gr_fade_in(int ms) { gr_fade_in(ms); }
void rs_cutscene_cb_gr_fade_out(int ms) { gr_fade_out(ms); }
void rs_cutscene_cb_levelrender_fade_reset() { levelrender_fade_reset(); }
void rs_cutscene_cb_combat_mode_set(bool on) { combat_mode_set(on); }
bool rs_cutscene_cb_game_is_paused() { return game_is_paused(); }
#endif
// The cutscene clock: FIXED_BUILD's timeGetTime macro of the unit ([Debug] FixedFrameTime's virtual clock, else
// timeGetTime).
unsigned int rs_cutscene_cb_time_ms() { return exp_repro_time_ms(); }
#ifndef RUST_CUTSCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cutscene_cb_gameseq_set_state(int s) { gameseq_set_state(s); }
int rs_cutscene_cb_snd_play_streamed(int h, float volume, float pan) { return snd_play_streamed(h, volume, pan); }
void rs_cutscene_cb_camera_start_sequence(cutscene_camera_sequence *seq) { game_camera.start_sequence(seq); }
int rs_cutscene_cb_fx_create_world(const char *name, bool flag) { return fx_create_world(name, flag); }
char *rs_cutscene_cb_stristr(const char *s, const char *sub) { return stristr(s, sub); }
int rs_cutscene_cb_fx_create_at_camera(const char *name, bool flag) { return fx_create_at_camera(name, flag); }
obj *rs_cutscene_cb_obj_from_handle_b(int h) { return obj_from_handle_b(h); }
int rs_cutscene_cb_snd_play(int h, float volume, float pan, int a, int unused) { return snd_play(h, volume, pan, a, unused); }
void rs_cutscene_cb_script_entries_frame() { cutscene_script_entries_frame(); }
Character *rs_cutscene_cb_get_mount(Character *c) { return c->get_mount(); }
Character *rs_cutscene_cb_living_from_handle(int h) { return living_from_handle(h); }
void rs_cutscene_cb_game_change_level(const char *level, char *script) { game_change_level(level, script); }
#endif
}

// ---- The module, the report -------------------------------------------------------------------------------------------
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "cutscene", F_COUNT, fn_names, rs_cutscene_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_CUTSCENE_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report(const char *when)
{
    char extra[256];
    snprintf(extra, sizeof extra, "; events: fogs[-1] %llu, saved actors past 175 %llu, data path >= 256 bytes %llu, "
                                  "handle index outside the arrays %llu",
             rs_cutscene_counters[19], rs_cutscene_counters[20], rs_cutscene_counters[21], rs_cutscene_counters[22]);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_cutscene_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust cutscene: %s", check ? "check mode (--rust-check): 3 compared, 16 trace-only" : "--rust");
    if (r == 2)
        report("5 s");
}
void rust_cutscene_level_loaded() {}

#define CPP_THIS RG_CPP_REF(cutscene_cs_cpp, this)

#ifndef RUST_CUTSCENE_CHECK
// ---- --rust: the public names forward to the Rust ----------------------------------------------------------------------
bool cutscene::bind_actors(cutscene_entry *e) { return rs_cutscene_bind_actors(this, e); }
bool cutscene::load_sounds(cutscene_entry *e) { return rs_cutscene_load_sounds(this, e); }
void cutscene::unload() { rs_cutscene_unload(this); }
int cutscene::set_data_path(const char *name) { return rs_cutscene_set_data_path(this, name); }
void cutscene::clear_data_path() { rs_cutscene_clear_data_path(this); }
bool cutscene::load_data(cutscene_entry *e) { return rs_cutscene_load_data(this, e); }
void cutscene::get_fog_distances(float *near_out, float *far_out) { rs_cutscene_get_fog_distances(this, near_out, far_out); }
void cutscene::apply_vis_overrides() { rs_cutscene_apply_vis_overrides(this); }
int cutscene_parse_visset(cutscene_entry *e, TextFile *tf) { return rs_cutscene_parse_visset(e, tf); }
void cutscene_play(const char *name) { rs_cutscene_play(name); }
void cutscene_start_special_cases(const char *name) { rs_cutscene_start_special_cases(name); }
void cutscene_cleanup() { rs_cutscene_cleanup(); }
void cutscene_end_special_cases(const char *name) { rs_cutscene_end_special_cases(name); }
void cutscene_sequence_update() { rs_cutscene_sequence_update(); }
void cutscene_events_frame() { rs_cutscene_events_frame(); }
void cutscene_shutdown_stub() { rs_cutscene_shutdown_stub(); }
void cutscene_play_escape() { rs_cutscene_play_escape(); }
void cutscene_change_level_for(const char *name) { rs_cutscene_change_level_for(name); }
void cmd_stop_cutscene() { rs_cutscene_cmd_stop_cutscene(); }

#else
// ---- --rust-check -----------------------------------------------------------------------------------------------------
static rg_snapshot snap;

// Trace-only: the C++ alone.
bool cutscene::bind_actors(cutscene_entry *e) { RG_TRACE_ONLY(&M, F_BIND_ACTORS, CPP_THIS->cpp_bind_actors(e)); }
bool cutscene::load_sounds(cutscene_entry *e) { RG_TRACE_ONLY(&M, F_LOAD_SOUNDS, CPP_THIS->cpp_load_sounds(e)); }
void cutscene::unload() { RG_TRACE_ONLY(&M, F_UNLOAD, CPP_THIS->cpp_unload()); }
int cutscene::set_data_path(const char *name) { RG_TRACE_ONLY(&M, F_SET_DATA_PATH, CPP_THIS->cpp_set_data_path(name)); }
void cutscene::clear_data_path() { RG_TRACE_ONLY(&M, F_CLEAR_DATA_PATH, CPP_THIS->cpp_clear_data_path()); }
bool cutscene::load_data(cutscene_entry *e) { RG_TRACE_ONLY(&M, F_LOAD_DATA, CPP_THIS->cpp_load_data(e)); }
void cutscene::apply_vis_overrides() { RG_TRACE_ONLY(&M, F_APPLY_VIS_OVERRIDES, CPP_THIS->cpp_apply_vis_overrides()); }
int cutscene_parse_visset(cutscene_entry *e, TextFile *tf) { RG_TRACE_ONLY(&M, F_PARSE_VISSET, cpp_cutscene_parse_visset(e, tf)); }
void cutscene_play(const char *name) { RG_TRACE_ONLY(&M, F_PLAY, cpp_cutscene_play(name)); }
void cutscene_start_special_cases(const char *name) { RG_TRACE_ONLY(&M, F_START_SPECIAL_CASES, cpp_cutscene_start_special_cases(name)); }
void cutscene_cleanup() { RG_TRACE_ONLY(&M, F_CLEANUP, cpp_cutscene_cleanup()); }
void cutscene_sequence_update() { RG_TRACE_ONLY(&M, F_SEQUENCE_UPDATE, cpp_cutscene_sequence_update()); }
void cutscene_events_frame() { RG_TRACE_ONLY(&M, F_EVENTS_FRAME, cpp_cutscene_events_frame()); }
void cutscene_play_escape() { RG_TRACE_ONLY(&M, F_PLAY_ESCAPE, cpp_cutscene_play_escape()); }
void cutscene_change_level_for(const char *name) { RG_TRACE_ONLY(&M, F_CHANGE_LEVEL_FOR, cpp_cutscene_change_level_for(name)); }
void cmd_stop_cutscene() { RG_TRACE_ONLY(&M, F_CMD_STOP_CUTSCENE, cpp_cmd_stop_cutscene()); }

// Compared: the Rust first, then the C++ (its result stays).
void cutscene::get_fog_distances(float *near_out, float *far_out)
{
    RG_NESTED(&M, F_GET_FOG_DISTANCES, CPP_THIS->cpp_get_fog_distances(near_out, far_out));
    rg_check k;
    rg_begin(&k, &M, F_GET_FOG_DISTANCES);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "near", near_out, sizeof *near_out);
    rg_snap_add(&snap, "far", far_out, sizeof *far_out);
    rg_snap_save(&snap);
    rs_cutscene_get_fog_distances(this, near_out, far_out);
    rg_snap_mid(&snap);
    M.cpp[F_GET_FOG_DISTANCES]++;
    CPP_THIS->cpp_get_fog_distances(near_out, far_out);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s shot %d fogs %d", k.why, (int)cur_sequence, data ? (int)data->num_fogs : -1);
}
void cutscene_end_special_cases(const char *name)
{
    RG_NESTED(&M, F_END_SPECIAL_CASES, cpp_cutscene_end_special_cases(name));
    rg_check k;
    rg_begin(&k, &M, F_END_SPECIAL_CASES);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, Snow_enabled);
    rg_snap_save(&snap);
    rs_cutscene_end_special_cases(name);
    rg_snap_mid(&snap);
    M.cpp[F_END_SPECIAL_CASES]++;
    cpp_cutscene_end_special_cases(name);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s name %s", k.why, name ? name : "(null)");
}
void cutscene_shutdown_stub()
{
    RG_NESTED(&M, F_SHUTDOWN_STUB, cpp_cutscene_shutdown_stub());
    rg_check k;
    rg_begin(&k, &M, F_SHUTDOWN_STUB);
    rs_cutscene_shutdown_stub();
    M.cpp[F_SHUTDOWN_STUB]++;
    cpp_cutscene_shutdown_stub();
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}
#endif // RUST_CUTSCENE_CHECK

#endif // RUST_CUTSCENE
