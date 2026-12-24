// The Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/evil_joseph.md, 2026-12-15): the glue of the module
// evil_joseph (game/unnamed_evil_joseph_0x4c3470.cpp: the Evil Joseph boss and his helpers; and
// game/unnamed_cutscene_camera_0x493e50.cpp: the camera sequences) for tools/link-build.mjs --rust / --rust-check.
// Empty without RUST_EVIL_JOSEPH. Not original code.
//
// --rust (RUST_EVIL_JOSEPH): each of the 26 ported public names forwards to the Rust export rs_evil_joseph_<name>
// (src/rust/pathfinding/src/evil_joseph.rs); the C++ bodies, renamed cpp_<name> in the units, are linked but not
// called. The Rust's call counters (and three event counters of the original's out-of-range accesses) are logged every
// 5 s and at exit ([Debug] ExperimentalLog=1). Left in C++ (not ported): the constructors and destructors of the camera
// sequences, the virtual get_pos / get_orient, the GameTimer and key-pool static initialisers, the console_command
// object ccmd_darkjo_combat.
//
// --rust-check (RUST_EVIL_JOSEPH_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 8 trace-only functions run the C++ only: they print to the console (cmd_darkjo_combat), create characters
//     (spawn_helpers, boss_load, which also reads the boss table file), change AI modes and paths (ai_frame), build
//     target lists through other modules (ai_select_action: boss_target_list_build runs the scoring and the filters),
//     revive characters and run their animation (check_stage, boss_resurrect_full), destroy effects
//     (destroy_effects), or read a file (read_track: the File's position moves). Their test is the frame-by-frame
//     state trace of the --rust build against the plain build (docs/future/repeatable-runs.md) and
//     tools/rust-evil_joseph-difftest.mjs.
//   - the 18 check-mode functions run both sides. Only the outermost entry compares (the depth guard sends nested calls
//     straight to the C++ body, counted as C++ calls). One outermost call: the state it can write is saved (always the
//     Evil Joseph state: `evil_joseph`, its nine move pointers, the four loose words, evil_joseph_loaded, and the four
//     key pool counts of the camera; per function the character, the boss_target, the rand state, the camera shot or
//     blend, the pathfinding graph selection), the Rust runs, its state is kept and the saved state written back, the
//     C++ runs and its state stays, then return values and state are compared bytewise. Differences go to
//     experimental.log ("rust evil_joseph: <name> differs ..."; the first 10 per function, then every 1000th).
//   - evil_joseph_ai_idle is compared except while the combat flag is set (then it may call ai_state::enter_combat,
//     which changes the AI; the test cannot call get_current_move first, which is not a pure read);
//     evil_joseph_cast_special and evil_joseph_fire_attack except in the calls that cast (perform_spell_cast,
//     spell_cast_execute): those run the C++ alone (counted as C++ calls).
//   - cutscene_camera_sequence::sample reads the cutscene clock (timeGetTime, or the virtual clock of [Debug]
//     FixedFrameTime). The clock is read before the Rust and after the C++; when it moved in between (a millisecond
//     boundary), the call is not compared (counted: "sample: clock moved"), since the two sides may have seen two times.
//   Calls out of the units made by the check-mode functions, run twice: living_from_handle, navpoint_find,
//   get_current_move (reads); GameTimer::SetTimeout (the timer only, inside the snapshot); frand / rand / frand_range /
//   vector3::random_direction through the rand state (saved and restored); vector3::normalize_safe (a local);
//   pf_point_is_navigable (pf_select_graph writes pf_cur_size / pf_cur_layer / pf_cur_graph: in the snapshot); anim_track's
//   get_position / get_rotation (reads), quaternion::to_matrix_b, tcb_ease, matrix3::extract_angles (locals) and
//   set_from_angles (the blend's orientation, in the snapshot). Other modules nested in a comparison run under their
//   own depth guards. Round 1's camera module calls get_state, sample, time_left and advance through these public
//   names, also inside its own comparisons (its snapshot holds the sequence objects).
#if defined(RUST_EVIL_JOSEPH) && !defined(RUST_EVIL_JOSEPH_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/evil_joseph.rs has the callbacks

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include <windows.h>
#include <mmsystem.h>
#include "engine/rust/evil_joseph_rust.h"
#include "engine/ai/pathfinding.h"
#include "engine/spells/spells.h"
#include "engine/effects/fx.h"
#include "levelscripts/script_internal.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/vfile/file.h"
#include "vsdk/ca/character.h"
#include "summoner/summoner.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
// The Character fields evil_joseph_boss_load writes (the first attachment), as the Rust's CH_* offsets read them. Here,
// not in the header, so the units' VC6 and sweep builds are not touched.
static_assert(offsetof(Character, num_attachments) == 0x798 && offsetof(Character, attachments) == 0x79c
              && offsetof(Character, attachments[0].slot) == 0x79c && offsetof(Character, attachments[0].item_type) == 0x7a0,
              "rust_evil_joseph: Character attachments");
#pragma clang diagnostic pop
#endif

enum {
    F_CMD_DARKJO_COMBAT, F_SPAWN_HELPERS, F_BOSS_LOAD, F_FIND_TELEPORTS, F_INIT_MOVE_TABLES, F_UNLOAD, F_AI_IDLE,
    F_AI_FRAME, F_CAST_SPECIAL, F_SELECT_ACTION, F_LIST_FIND, F_SET_ATTACK_TIMER, F_PICK_HELPER_SUMMON, F_CHECK_STAGE,
    F_CHECK_STAGE_B, F_RESURRECT_FULL, F_FIRE_ATTACK, F_FILTER_TARGET, F_GET_ATTACK_MOVE_ID, F_DESTROY_EFFECTS,
    F_CAM_GET_STATE, F_CAM_READ_TRACK, F_CAM_SAMPLE, F_CAM_TIME_LEFT, F_CAM_ADVANCE, F_CAM_TRACKS_CLEAR,
    F_COUNT
};
static_assert(F_COUNT == RS_EJ_FUNCTIONS, "rust_evil_joseph: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "cmd_darkjo_combat", "evil_joseph_spawn_helpers", "evil_joseph_boss_load", "evil_joseph_find_teleports",
    "evil_joseph_init_move_tables", "evil_joseph_unload", "evil_joseph_ai_idle", "evil_joseph_ai_frame",
    "evil_joseph_cast_special", "evil_joseph_ai_select_action", "boss_target_list_find", "evil_joseph_set_attack_timer",
    "evil_joseph_pick_helper_summon", "evil_joseph_check_stage", "evil_joseph_check_stage_b", "boss_resurrect_full",
    "evil_joseph_fire_attack", "evil_joseph_filter_target", "evil_joseph_get_attack_move_id",
    "evil_joseph_destroy_effects",
    "camera_sequence::get_state", "cutscene_camera_sequence::read_track", "cutscene_camera_sequence::sample",
    "camera_blend_sequence::time_left", "camera_blend_sequence::advance", "cutscene_camera_tracks_clear",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 0, 1, 1, 1, 1, 0, 1, 0, 1, 1, 1, 0, 1, 0, 1, 1, 1, 0,   // Evil Joseph
    1, 0, 1, 1, 1, 1,                                             // the camera sequences
};

// ---- The shims (the Rust's calls out of the units) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_EVIL_JOSEPH_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_evil_joseph_cb_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
int rs_evil_joseph_cb_charinfo_find_by_species(int species) { return charinfo_find_by_species(species); }
Character *rs_evil_joseph_cb_living_entity_create(int type, int info, const vector3 *pos, const matrix *orient, bool a,
                                                  int layer, int level, int unused, bool placed)
{
    return living_entity_create(type, info, pos, orient, a, layer, level, unused, placed);
}
void rs_evil_joseph_cb_set_ai_active(Character *c, int on) { c->set_ai_active(on); }
void *rs_evil_joseph_cb_get_current_move(Character *c) { return c->get_current_move(); }
int rs_evil_joseph_cb_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }
const char *rs_evil_joseph_cb_offense_point_name(int i) { return offense_point_name(i); }
int rs_evil_joseph_cb_item_type_find(const char *name) { return item_type_find(name); }
navpoint *rs_evil_joseph_cb_navpoint_find(const char *name) { return navpoint_find(name); }
void rs_evil_joseph_cb_boss_ai_parse_table(const char *name, int stages, boss_attack *table, int n)
{
    boss_ai_parse_table(name, stages, (boss_attack (*)[BOSS_MAX_OFFENSE_POINTS])table, n);
}
Character *rs_evil_joseph_cb_living_from_handle(int h) { return living_from_handle(h); }
obj *rs_evil_joseph_cb_obj_from_handle(int h) { return obj_from_handle(h); }
void rs_evil_joseph_cb_ai_enter_combat(ai_state *s) { s->enter_combat(); }
void rs_evil_joseph_cb_ai_go_idle(ai_state *s) { s->go_idle(); }
bool rs_evil_joseph_cb_ai_combat_approach(ai_state *s, Character *t) { return s->combat_approach(t); }
void *rs_evil_joseph_cb_ai_path_find_new(ai_state *s, vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float f)
{
    return s->path_find_new(from, from_layer, to, to_layer, size, f);
}
int rs_evil_joseph_cb_ai_set_mode(ai_state *s, int mode, int sub) { return s->set_mode(mode, sub); }
bool rs_evil_joseph_cb_ai_follow_path(ai_state *s, float speed) { return s->follow_path(speed); }
void rs_evil_joseph_cb_ai_combat_melee_attack(ai_state *s, Character *t) { s->combat_melee_attack(t); }
void rs_evil_joseph_cb_ai_combat_close_in(ai_state *s, Character *t) { s->combat_close_in(t); }
#endif
bool rs_evil_joseph_cb_combat_is_busy(Character *c) { return c->combat.is_busy(); }
#ifndef RUST_EVIL_JOSEPH_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_evil_joseph_cb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
void rs_evil_joseph_cb_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
int rs_evil_joseph_cb_boss_target_list_build(Character *boss, boss_target *list, boss_threat *table)
{
    return boss_target_list_build(boss, list, table);
}
int rs_evil_joseph_cb_boss_target_list_pick(boss_target *list, int count, boss_threat *table, int cur, bool exclude_cur,
                                            unsigned mask)
{
    return boss_target_list_pick(list, count, table, cur, exclude_cur, mask);
}
int rs_evil_joseph_cb_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
int rs_evil_joseph_cb_rand() { return rand(); }
float rs_evil_joseph_cb_frand() { return frand(); }
float rs_evil_joseph_cb_frand_range(float lo, float hi) { return frand_range(lo, hi); }
void rs_evil_joseph_cb_random_direction(vector3 *v) { v->random_direction(); }
void rs_evil_joseph_cb_normalize_safe(vector3 *v) { v->normalize_safe(); }
bool rs_evil_joseph_cb_pf_point_is_navigable(const vector3 *pos, int size, int layer) { return pf_point_is_navigable(pos, size, layer); }
int rs_evil_joseph_cb_perform_spell_cast(Character *c, int spell, bool arg) { return c->perform_spell_cast(spell, arg); }
int rs_evil_joseph_cb_get_move_effect(Character *c) { return c->get_move_effect(); }
float rs_evil_joseph_cb_vfx_time_left(vfx_instance *inst) { return inst->get_time_left(); }
void rs_evil_joseph_cb_resurrect(Character *c) { c->resurrect(); }
void rs_evil_joseph_cb_clear_state_anims(character_instance *inst) { inst->clear_state_anims(); }
void rs_evil_joseph_cb_clear_action_anims(character_instance *inst) { inst->clear_action_anims(); }
void rs_evil_joseph_cb_update_locomotion_anim(Character *c) { c->update_locomotion_anim(); }
void rs_evil_joseph_cb_instance_process(character_instance *inst, float dt, bool culled, int lod) { inst->process(dt, culled, lod); }
void rs_evil_joseph_cb_spell_cast_execute(Character *caster, int spell, int target, vector3 *pos, int layer, int a,
                                          int source_type, int b)
{
    spell_cast_execute(caster, spell, target, pos, layer, a, source_type, b);
}
void rs_evil_joseph_cb_fx_destroy(int handle) { fx_destroy(handle); }
#endif
// The camera shot and the blend.
float rs_evil_joseph_cb_file_read_float(File *f) { return f->read_float(0, 0); }
#ifndef RUST_EVIL_JOSEPH_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_evil_joseph_cb_file_read_int(File *f) { return f->read_int(0, 0); }
void rs_evil_joseph_cb_file_read_vector(File *f, vector3 *v) { f->read_vector(v, 0, &file_zero_vector); }
void rs_evil_joseph_cb_file_read_quaternion(File *f, quaternion *q) { f->read_quaternion(q, 0, &file_identity_quaternion); }
void rs_evil_joseph_cb_track_init_tangents(anim_track *t, bool looped) { t->init_tangents(looped); }
#endif
void rs_evil_joseph_cb_track_get_position(anim_track *t, int time, vector3 *out) { *out = t->get_position(time); }
void rs_evil_joseph_cb_track_get_rotation(anim_track *t, int time, bool squad, quaternion *out) { *out = t->get_rotation(time, squad); }
#ifndef RUST_EVIL_JOSEPH_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_evil_joseph_cb_quat_to_matrix_b(const quaternion *q, matrix *m) { q->to_matrix_b(m); }
#endif
// The cutscene clock as the unit reads it (FIXED_BUILD: exp_repro_time_ms, the virtual clock of [Debug] FixedFrameTime
// or timeGetTime; the unit's `#define timeGetTime exp_repro_time_ms`).
unsigned int rs_evil_joseph_cb_cutscene_clock()
{
#ifdef FIXED_BUILD
    return exp_repro_time_ms();
#else
    return timeGetTime();
#endif
}
unsigned int rs_evil_joseph_cb_cutscene_start_time() { return sequence_start_time; }
float rs_evil_joseph_cb_cutscene_time_offset() { return cutscene_time_offset; }
bool rs_evil_joseph_cb_g3_fixed()
{
#ifdef FIXED_BUILD
    return true;   // the G3 form of sample (the unsigned elapsed time)
#else
    return false;
#endif
}
#ifndef RUST_EVIL_JOSEPH_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float rs_evil_joseph_cb_tcb_ease(float t, float a, float b) { return tcb_ease(t, a, b); }
void rs_evil_joseph_cb_extract_angles(const matrix3 *m, float *p, float *b, float *h) { m->extract_angles(p, b, h); }
void rs_evil_joseph_cb_set_from_angles(matrix3 *m, float p, float b, float h) { m->set_from_angles(p, b, h); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "evil_joseph", F_COUNT, fn_names, rs_evil_joseph_counters, fn_checked);

#ifdef RUST_EVIL_JOSEPH_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static unsigned long long sample_clock_moved;   // check mode: sample calls not compared (the clock moved)

#ifdef FIXED_BUILD
static int count_checked()
{
    int k = 0;
    for (int f = 0; f < F_COUNT; f++)
        k += fn_checked[f];
    return k;
}
// The event counters after the function counters (Rust side only; 0 expected in the game, evil_joseph.md).
static const char *events_text()
{
    static char buf[256];
    snprintf(buf, sizeof buf, "; events (Rust): target list>5 %llu, camera position keys past the pools %llu, "
             "camera rotation keys past the pools %llu; sample: clock moved %llu",
             rs_evil_joseph_counters[RS_EJ_EV_LIST6], rs_evil_joseph_counters[RS_EJ_EV_POS_POOL],
             rs_evil_joseph_counters[RS_EJ_EV_ROT_POOL], sample_clock_moved);
    return buf;
}
// Six functions per line, "(c)" / "(t)" tags, the trace-only functions left out of the check build's Rust NOT CALLED
// line (README "Shared helpers").
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", events_text()); }

void rust_evil_joseph_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        if (check_build)
            exp_log("rust evil_joseph: check mode (--rust-check): the Evil Joseph and cutscene camera units' %d "
                    "check-mode functions run the Rust and the C++ (the C++ result is used); their %d trace-only functions "
                    "run the C++ alone", count_checked(), F_COUNT - count_checked());
        else
            exp_log("rust evil_joseph: --rust: the Evil Joseph and cutscene camera units' %d functions run in Rust", F_COUNT);
        break;
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", events_text());
        break;
    }
}
#else
void rust_evil_joseph_frame() {}
#endif // FIXED_BUILD

void rust_evil_joseph_level_loaded() {}
unsigned long long rust_evil_joseph_differences() { return rg_total_diffs(&M); }

static ai_state_ej_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_ej_cpp, s); }
// The helper summon spells (the unit's EJ_IS_SUMMON_SPELL): 0x5c, 0x5e, 0x5f, 0x60.
#define EJ_IS_SUMMON(s) ((s) == 0x5c || ((s) > 0x5d && (s) <= 0x60))

#ifndef RUST_EVIL_JOSEPH_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void cmd_darkjo_combat() { rs_evil_joseph_cmd_darkjo_combat(); }
void evil_joseph_spawn_helpers(Character *boss) { rs_evil_joseph_spawn_helpers(boss); }
void ai_state::evil_joseph_boss_load() { rs_evil_joseph_boss_load(this); }
void evil_joseph_find_teleports() { rs_evil_joseph_find_teleports(); }
void evil_joseph_init_move_tables() { rs_evil_joseph_init_move_tables(); }
void evil_joseph_unload() { rs_evil_joseph_unload(); }
void ai_state::evil_joseph_ai_idle() { rs_evil_joseph_ai_idle(this); }
void ai_state::evil_joseph_ai_frame() { rs_evil_joseph_ai_frame(this); }
bool evil_joseph_cast_special(Character *c, int anim) { return rs_evil_joseph_cast_special(c, anim); }
int ai_state::evil_joseph_ai_select_action() { return rs_evil_joseph_ai_select_action(this); }
int boss_target_list_find(boss_target *list, int count, int handle) { return rs_evil_joseph_boss_target_list_find(list, count, handle); }
void evil_joseph_set_attack_timer(int min_ms, int max_ms) { rs_evil_joseph_set_attack_timer(min_ms, max_ms); }
void evil_joseph_pick_helper_summon(Character *boss) { rs_evil_joseph_pick_helper_summon(boss); }
void ai_state::evil_joseph_check_stage() { rs_evil_joseph_check_stage(this); }
void ai_state::evil_joseph_check_stage_b() { rs_evil_joseph_check_stage_b(this); }
void boss_resurrect_full(Character *c) { rs_evil_joseph_boss_resurrect_full(c); }
void evil_joseph_fire_attack(Character *boss, Character *target) { rs_evil_joseph_fire_attack(boss, target); }
void evil_joseph_filter_target(Character *boss, boss_target *t) { rs_evil_joseph_filter_target(boss, t); }
int evil_joseph_get_attack_move_id() { return rs_evil_joseph_get_attack_move_id(); }
void evil_joseph_destroy_effects() { rs_evil_joseph_destroy_effects(); }
int camera_sequence::get_state() { return rs_evil_joseph_cam_get_state(this); }
void cutscene_camera_sequence::read_track(File *f, float shot_start) { rs_evil_joseph_cam_read_track(this, f, shot_start); }
void cutscene_camera_sequence::sample() { rs_evil_joseph_cam_sample(this); }
float camera_blend_sequence::time_left() { return rs_evil_joseph_cam_time_left(this); }
void camera_blend_sequence::advance(float dt) { rs_evil_joseph_cam_advance(this, dt); }
void cutscene_camera_tracks_clear() { rs_evil_joseph_cam_tracks_clear(); }

#else // RUST_EVIL_JOSEPH_CHECK

// ---- --rust-check ----------------------------------------------------------------------------------------------------

static rg_snapshot snap;

// Starts an outermost comparison: the units' own state (every check-mode function may write some of it); the caller
// adds its character, out-parameters or the rand state, then calls rg_snap_save.
static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, evil_joseph);
    RG_SNAP_VAR(&snap, evil_joseph_move_0); RG_SNAP_VAR(&snap, evil_joseph_move_1); RG_SNAP_VAR(&snap, evil_joseph_move_2);
    RG_SNAP_VAR(&snap, evil_joseph_move_3); RG_SNAP_VAR(&snap, evil_joseph_move_4); RG_SNAP_VAR(&snap, evil_joseph_move_5);
    RG_SNAP_VAR(&snap, evil_joseph_move_6); RG_SNAP_VAR(&snap, evil_joseph_move_7); RG_SNAP_VAR(&snap, evil_joseph_move_8);
    RG_SNAP_VAR(&snap, evil_joseph_248b9a4); RG_SNAP_VAR(&snap, evil_joseph_248b9a8); RG_SNAP_VAR(&snap, evil_joseph_248b9ac);
    RG_SNAP_VAR(&snap, evil_joseph_248b9b0);
    RG_SNAP_VAR(&snap, evil_joseph_loaded);
    RG_SNAP_VAR(&snap, cutscene_cam_keys40_count); RG_SNAP_VAR(&snap, cutscene_cam_keys20_count);
    RG_SNAP_VAR(&snap, cutscene_cam_keys12_count); RG_SNAP_VAR(&snap, cutscene_cam_keys8_count);
}
static void ck_char(Character *ch, const char *name)
{
    if (ch)
        rg_snap_add(&snap, name, ch, sizeof(Character));
}
// After the Rust: its state is kept, the saved state written back for the C++.
static void ck_mid(rg_check *c)
{
    rg_snap_mid(&snap);
    M.cpp[c->f]++;
}
// After the C++: the state against the Rust's, byte by byte (first differing dword of each range), and the rand state.
static void ck_end(rg_check *c)
{
    rg_snap_compare(&snap, c, true);
    if (rg_end(c))
        rg_log_diff(c, "compared calls):%s", c->why);
}

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// One compared call of a function without a result: `extra` adds its ranges.
#define CHECK_VOID(F, extra, rs_call, cpp_call)                                                                       \
    do {                                                                                                              \
        NESTED(F, cpp_call);                                                                                          \
        rg_check c;                                                                                                   \
        ck_begin(&c, F);                                                                                              \
        extra;                                                                                                        \
        rg_snap_save(&snap);                                                                                          \
        rs_call;                                                                                                      \
        ck_mid(&c);                                                                                                   \
        cpp_call;                                                                                                     \
        ck_end(&c);                                                                                                   \
    } while (0)
// One compared call with an int / bool result.
#define CHECK_INT(F, T, extra, rs_call, cpp_call)                                                                     \
    do {                                                                                                              \
        NESTED(F, cpp_call);                                                                                          \
        rg_check c;                                                                                                   \
        ck_begin(&c, F);                                                                                              \
        extra;                                                                                                        \
        rg_snap_save(&snap);                                                                                          \
        T r = rs_call;                                                                                                \
        ck_mid(&c);                                                                                                   \
        T k = cpp_call;                                                                                               \
        rg_ck_i(&c, "result", r, k);                                                                                  \
        ck_end(&c);                                                                                                   \
        return k;                                                                                                     \
    } while (0)

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

// The console's print.
void cmd_darkjo_combat() { TRACE_ONLY(F_CMD_DARKJO_COMBAT, cpp_cmd_darkjo_combat()); }
// living_entity_create (four characters), set_ai_active.
void evil_joseph_spawn_helpers(Character *boss) { TRACE_ONLY(F_SPAWN_HELPERS, cpp_evil_joseph_spawn_helpers(boss)); }
// boss_ai_parse_table reads the table file; spawn_helpers.
void ai_state::evil_joseph_boss_load() { TRACE_ONLY(F_BOSS_LOAD, cpp_ai(this)->cpp_evil_joseph_boss_load()); }
// go_idle, set_mode, path_find_new, follow_path, the combat moves (the AI); the select below.
void ai_state::evil_joseph_ai_frame() { TRACE_ONLY(F_AI_FRAME, cpp_ai(this)->cpp_evil_joseph_ai_frame()); }
// boss_target_list_build (ai_score_target, the filters through boss_ai's dispatchers).
int ai_state::evil_joseph_ai_select_action() { TRACE_ONLY(F_SELECT_ACTION, cpp_ai(this)->cpp_evil_joseph_ai_select_action()); }
// boss_resurrect_full on the helpers.
void ai_state::evil_joseph_check_stage() { TRACE_ONLY(F_CHECK_STAGE, cpp_ai(this)->cpp_evil_joseph_check_stage()); }
// Character::resurrect, the animation instance's clear / process, set_ai_active.
void boss_resurrect_full(Character *c) { TRACE_ONLY(F_RESURRECT_FULL, cpp_boss_resurrect_full(c)); }
// fx_destroy.
void evil_joseph_destroy_effects() { TRACE_ONLY(F_DESTROY_EFFECTS, cpp_evil_joseph_destroy_effects()); }
// The File's read position moves.
void cutscene_camera_sequence::read_track(File *f, float shot_start)
{
    TRACE_ONLY(F_CAM_READ_TRACK, RG_CPP_REF(cutscene_camera_sequence_ej_cpp, this)->cpp_read_track(f, shot_start));
}

// ---- The check-mode functions ---------------------------------------------------------------------------------------

// The teleport navpoints in `evil_joseph` (navpoint_find reads).
void evil_joseph_find_teleports()
{
    CHECK_VOID(F_FIND_TELEPORTS, (void)0, rs_evil_joseph_find_teleports(), cpp_evil_joseph_find_teleports());
}
void evil_joseph_init_move_tables()
{
    CHECK_VOID(F_INIT_MOVE_TABLES, (void)0, rs_evil_joseph_init_move_tables(), cpp_evil_joseph_init_move_tables());
}
void evil_joseph_unload() { CHECK_VOID(F_UNLOAD, (void)0, rs_evil_joseph_unload(), cpp_evil_joseph_unload()); }
// The owner's combat state and flags (and cur_anim: get_current_move); with the combat flag set the C++ runs alone.
void ai_state::evil_joseph_ai_idle()
{
    // (No get_current_move call in this test: it is not a pure read, move_playing clears cur_anim when the move has
    // ended. With the flag set the call may enter combat, so all of those run the C++ alone.)
    if (evil_joseph_combat_enabled == true)
        TRACE_ONLY(F_AI_IDLE, cpp_ai(this)->cpp_evil_joseph_ai_idle());
    CHECK_VOID(F_AI_IDLE, ck_char(owner, "owner"), rs_evil_joseph_ai_idle(this), cpp_ai(this)->cpp_evil_joseph_ai_idle());
}
// The call that casts (a helper summon) runs the C++ alone.
bool evil_joseph_cast_special(Character *ch, int anim)
{
    if (evil_joseph_current_move && EJ_IS_SUMMON(evil_joseph_current_move->spell))
        TRACE_ONLY(F_CAST_SPECIAL, cpp_evil_joseph_cast_special(ch, anim));
    CHECK_INT(F_CAST_SPECIAL, bool, (void)0, rs_evil_joseph_cast_special(ch, anim), cpp_evil_joseph_cast_special(ch, anim));
}
int boss_target_list_find(boss_target *list, int count, int handle)
{
    CHECK_INT(F_LIST_FIND, int, (void)0, rs_evil_joseph_boss_target_list_find(list, count, handle),
              cpp_boss_target_list_find(list, count, handle));
}
void evil_joseph_set_attack_timer(int min_ms, int max_ms)
{
    CHECK_VOID(F_SET_ATTACK_TIMER, rg_snap_rand(&snap), rs_evil_joseph_set_attack_timer(min_ms, max_ms),
               cpp_evil_joseph_set_attack_timer(min_ms, max_ms));
}
// `evil_joseph` (the summon handle, point and move), the rand state (rand, frand_range, random_direction) and the
// pathfinding graph selection (pf_point_is_navigable's pf_select_graph: pf_cur_size, pf_cur_layer, pf_cur_graph).
void evil_joseph_pick_helper_summon(Character *boss)
{
    CHECK_VOID(F_PICK_HELPER_SUMMON,
               (rg_snap_rand(&snap), RG_SNAP_VAR(&snap, pf_cur_size), RG_SNAP_VAR(&snap, pf_cur_layer),
                RG_SNAP_VAR(&snap, pf_cur_graph)),
               rs_evil_joseph_pick_helper_summon(boss), cpp_evil_joseph_pick_helper_summon(boss));
}
void ai_state::evil_joseph_check_stage_b()
{
    CHECK_VOID(F_CHECK_STAGE_B, (void)0, rs_evil_joseph_check_stage_b(this), cpp_ai(this)->cpp_evil_joseph_check_stage_b());
}
// The call that casts (spell_cast_execute) runs the C++ alone.
void evil_joseph_fire_attack(Character *boss, Character *target)
{
    if (evil_joseph_current_move && EJ_IS_SUMMON(evil_joseph_current_move->spell))
        TRACE_ONLY(F_FIRE_ATTACK, cpp_evil_joseph_fire_attack(boss, target));
    CHECK_VOID(F_FIRE_ATTACK, (void)0, rs_evil_joseph_fire_attack(boss, target), cpp_evil_joseph_fire_attack(boss, target));
}
void evil_joseph_filter_target(Character *boss, boss_target *t)
{
    CHECK_VOID(F_FILTER_TARGET, rg_snap_add(&snap, "*t", t, sizeof *t), rs_evil_joseph_filter_target(boss, t),
               cpp_evil_joseph_filter_target(boss, t));
}
int evil_joseph_get_attack_move_id()
{
    CHECK_INT(F_GET_ATTACK_MOVE_ID, int, (void)0, rs_evil_joseph_get_attack_move_id(), cpp_evil_joseph_get_attack_move_id());
}
int camera_sequence::get_state()
{
    CHECK_INT(F_CAM_GET_STATE, int, (void)0, rs_evil_joseph_cam_get_state(this),
              RG_CPP_REF(camera_sequence_ej_cpp, this)->cpp_get_state());
}
// The shot's sampled view; compared only when the cutscene clock read the same before the Rust and after the C++.
void cutscene_camera_sequence::sample()
{
    cutscene_camera_sequence_ej_cpp *k = RG_CPP_REF(cutscene_camera_sequence_ej_cpp, this);
    NESTED(F_CAM_SAMPLE, k->cpp_sample());
    rg_check c;
    ck_begin(&c, F_CAM_SAMPLE);
    rg_snap_add(&snap, "shot", this, sizeof *this);
    rg_snap_save(&snap);
    unsigned int t0 = rs_evil_joseph_cb_cutscene_clock();
    rs_evil_joseph_cam_sample(this);
    ck_mid(&c);
    k->cpp_sample();
    unsigned int t1 = rs_evil_joseph_cb_cutscene_clock();
    if (t0 != t1) {
        // Two clock values: the sides may have sampled two times. Not compared (the C++ state stays).
        sample_clock_moved++;
        M.checks[F_CAM_SAMPLE]--;
        M.depth--;
        return;
    }
    ck_end(&c);
}
float camera_blend_sequence::time_left()
{
    NESTED(F_CAM_TIME_LEFT, RG_CPP_REF(camera_blend_sequence_ej_cpp, this)->cpp_time_left());
    rg_check c;
    ck_begin(&c, F_CAM_TIME_LEFT);
    rg_snap_save(&snap);
    float r = rs_evil_joseph_cam_time_left(this);
    ck_mid(&c);
    float k = RG_CPP_REF(camera_blend_sequence_ej_cpp, this)->cpp_time_left();
    rg_ck_f(&c, "result", r, k);
    ck_end(&c);
    return k;
}
// The blend's fields (set_from_angles: the matrix module's, into its orientation).
void camera_blend_sequence::advance(float dt)
{
    CHECK_VOID(F_CAM_ADVANCE, rg_snap_add(&snap, "blend", this, sizeof *this), rs_evil_joseph_cam_advance(this, dt),
               RG_CPP_REF(camera_blend_sequence_ej_cpp, this)->cpp_advance(dt));
}
void cutscene_camera_tracks_clear()
{
    CHECK_VOID(F_CAM_TRACKS_CLEAR, (void)0, rs_evil_joseph_cam_tracks_clear(), cpp_cutscene_camera_tracks_clear());
}

#endif // RUST_EVIL_JOSEPH_CHECK

#endif // RUST_EVIL_JOSEPH
