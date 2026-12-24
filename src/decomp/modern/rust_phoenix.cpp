// The Rust port, round 2 (docs/future/rust-port.md, src/rust/notes/phoenix.md, 2026-12-13): the glue of the module
// phoenix (game/unnamed_phoenix_0x497ac0.cpp, the Phoenix Rider) for tools/link-build.mjs --rust / --rust-check.
// Empty without RUST_PHOENIX. Not original code.
//
// --rust (RUST_PHOENIX): each of the unit's 38 public names forwards to the Rust export rs_<name>
// (src/rust/pathfinding/src/phoenix.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not called.
// The Rust's call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_PHOENIX_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 23 trace-only functions run the C++ only: they change AI modes (ai_state::set_mode releases the handle-slot
//     pool's slot, writes the mount's AI and the combat target), find paths (the path-node pool), play moves, cast
//     spells, play sounds, equip items, change animation sets or take console input. Their test is the
//     frame-by-frame state trace of the --rust build against the plain build (docs/future/repeatable-runs.md) and
//     tools/rust-phoenix-difftest.mjs.
//   - the 15 check-mode functions run both sides. Only the outermost entry compares (the depth guard sends nested
//     calls straight to the C++ body, counted as C++ calls). One outermost call: the state the function can write is
//     saved (always the fight state `phoenix`, the fifteen move pointers, phoenix_mount, phoenix_loaded; per function
//     the out-parameter, the rider and the mount, the target list, the rand state), the Rust runs, its state is kept
//     and the saved state written back, the C++ runs and its state stays, then return values and state are compared
//     bytewise. Differences go to experimental.log ("rust phoenix: <name> differs ..."; the first 10 per function,
//     then every 1000th).
//   Calls out of the unit made by the check-mode functions, run twice: living_list / get_mount / get_rider (read
//   only), charinfo_find_move (read only), frand through the rand state (saved and restored). None of them reaches
//   another round-2 module (ai_think, gametarget): nothing of theirs runs nested inside a phoenix snapshot.
#ifdef RUST_PHOENIX
#ifndef RUST_PHOENIX_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/phoenix.rs, the public names the rows of tools/link-build.mjs

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/phoenix_rust.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/spells/spells.h"
#include "engine/effects/fx.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/character.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/level_info.h"
#include "summoner/player/player.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_CMD_STAGE, F_CMD_UNLINK, F_FIND_RIDER, F_CMD_SOLO, F_CMD_COMBAT, F_SET_DIVE_POINT, F_REPOSITION_UPDATE,
    F_WANDER_UPDATE, F_TIMER_C4, F_END_MOVE_3A, F_END_MOVE_3B, F_SEAT_RIDER, F_BOSS_LOAD, F_SET_FLINCH, F_STAGE1_ANIMS,
    F_SETUP_ANIMS_WRAPPER, F_SETUP_ANIMS, F_UNLOAD, F_AI_IDLE, F_CHOOSE_ATTACK, F_TIMER_C0, F_PICK_WEIGHTED,
    F_THREAT_FIND, F_AI_FRAME, F_STAGE_TRANSITION, F_CHECK_STAGE, F_ATTACK_RANGE, F_CAST_SPECIAL, F_SPECIAL_STRIKE,
    F_SELECT_RANGED, F_REMAP_IN, F_REMAP_OUT, F_FOOT_ANIMS, F_SCRIPT_HOOK, F_DISMOUNT, F_RIDE_ANIMS, F_SET_SOLO,
    F_EVALUATE_TARGET, F_COUNT
};
static_assert(F_COUNT == RS_PX_COUNTERS, "rust_phoenix: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "cmd_phoenix_stage", "cmd_phoenix_unlink", "phoenix_find_rider", "cmd_phoenix_solo", "cmd_phoenix_combat",
    "phoenix_set_dive_point", "phoenix_reposition_update", "phoenix_wander_update", "phoenix_timer_c4_set_random",
    "phoenix_end_move_3a", "phoenix_end_move_3b", "phoenix_seat_rider", "phoenix_boss_load", "phoenix_rider_set_flinch",
    "phoenix_set_stage1_anims", "phoenix_setup_anims_wrapper", "phoenix_setup_anims", "phoenix_unload",
    "phoenix_ai_idle", "phoenix_choose_attack", "phoenix_timer_c0_set_random", "phoenix_pick_weighted_move",
    "phoenix_threat_find", "phoenix_ai_frame", "phoenix_stage_transition_move", "phoenix_check_stage",
    "phoenix_get_attack_range", "phoenix_cast_special", "phoenix_special_strike", "phoenix_select_ranged_move",
    "phoenix_anim_remap_in", "phoenix_anim_remap_out", "phoenix_set_foot_anims", "phoenix_script_hook",
    "phoenix_dismount", "phoenix_set_ride_anims", "phoenix_set_solo", "phoenix_evaluate_target",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 1, 0, 0, 0, 1, 0, 0, 1, 1, 1, 0, 1, 1, 0, 0, 1,
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_PHOENIX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_px_process_command(int types) { process_command(types); }
void rs_cb_px_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
Character *rs_cb_px_living_from_handle(int h) { return living_from_handle(h); }
Character *rs_cb_px_get_mount(Character *c) { return c->get_mount(); }
Character *rs_cb_px_get_rider(Character *c) { return c->get_rider(); }
bool rs_cb_px_ai_is_mode(ai_state *s, int mode, int sub) { return s->is_mode(mode, sub); }
int rs_cb_px_ai_set_mode(ai_state *s, int mode, int sub) { return s->set_mode(mode, sub); }
ai_path *rs_cb_px_ai_path_find_new(ai_state *s, vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias)
{
    return s->path_find_new(from, from_layer, to, to_layer, size, cost_bias);
}
bool rs_cb_px_ai_follow_path(ai_state *s, float speed) { return s->follow_path(speed); }
void rs_cb_px_ai_enter_combat(ai_state *s) { s->enter_combat(); }
int rs_cb_px_ai_count_attackers(ai_state *s) { return s->count_attackers(); }
void rs_cb_px_ai_go_idle(ai_state *s) { s->go_idle(); }
bool rs_cb_px_ai_combat_approach(ai_state *s, Character *t) { return s->combat_approach(t); }
void rs_cb_px_ai_combat_melee_attack(ai_state *s, Character *t) { s->combat_melee_attack(t); }
void rs_cb_px_ai_combat_close_in(ai_state *s, Character *t) { s->combat_close_in(t); }
void rs_cb_px_ai_combat_ranged_attack(ai_state *s, Character *t) { s->combat_ranged_attack(t); }
void rs_cb_px_ai_knock_down(ai_state *s, int ms) { s->knock_down(ms); }
bool rs_cb_px_pf_point_is_navigable(const vector3 *pos, int size, int layer) { return pf_point_is_navigable(pos, size, layer); }
void rs_cb_px_random_direction(vector3 *v) { v->random_direction(); }
void rs_cb_px_normalize(vector3 *v) { v->normalize(); }
void rs_cb_px_set_from_forward_up(matrix *m, const vector3 *fwd, const vector3 *up) { m->set_from_forward_up(*fwd, *up); }
float rs_cb_px_frand() { return frand(); }
float rs_cb_px_frand_range(float lo, float hi) { return frand_range(lo, hi); }
void rs_cb_px_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
void rs_cb_px_timer_invalidate(GameTimer *t) { t->invalidate(); }
bool rs_cb_px_timer_valid(GameTimer *t) { return t->valid(); }
bool rs_cb_px_timer_elapsed(GameTimer *t) { return t->elapsed(); }
void rs_cb_px_boss_rider_random_sound(vector3 *pos) { boss_rider_random_sound(pos); }
void rs_cb_px_get_set_time(Character *c, float *t, bool set) { c->instance->get_set_time(t, set); }
int rs_cb_px_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }
void rs_cb_px_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient,
                                   vector3 *out_pos)
{
    c->instance->get_bone_world_transform(bone, inst_orient, inst_pos, out_orient, out_pos);
}
#endif
const char *rs_cb_px_level_filename() { return level_filename; }
#ifndef RUST_PHOENIX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_px_boss_ensure_mount(Character *c) { return boss_ensure_mount(c); }
void rs_cb_px_boss_release_mount(Character *c) { boss_release_mount(c); }
int rs_cb_px_charinfo_find_anim(char_info *info, const char *name) { return charinfo_find_anim(info, name); }
move_info *rs_cb_px_charinfo_find_move(char_info *info, int category, int id, bool loaded_only)
{
    return charinfo_find_move(info, category, id, loaded_only);
}
const char *rs_cb_px_offense_point_name(int i) { return offense_point_name(i); }
void rs_cb_px_boss_ai_parse_table(const char *name, int stages, boss_attack (*table)[BOSS_MAX_OFFENSE_POINTS], int n)
{
    boss_ai_parse_table(name, stages, table, n);
}
int rs_cb_px_item_type_find(const char *name) { return item_type_find(name); }
item_info *rs_cb_px_item_create_weapon(int type) { return item_create_weapon(type); }
void rs_cb_px_character_equip_item(item_info **old1, item_info **old2, Character *c, int slot, item_info *item)
{
    character_equip_item(old1, old2, c, slot, item);
}
void rs_cb_px_item_free(item_info *item) { item_free(item); }
void *rs_cb_px_get_current_move(Character *c) { return c->get_current_move(); }
#endif
bool rs_cb_px_combat_is_busy(Character *c) { return c->combat.is_busy(); }
#ifndef RUST_PHOENIX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_px_fx_is_finished(int fx) { return fx_is_finished(fx, NULL); }
int rs_cb_px_boss_target_list_build(Character *boss, boss_target *list, boss_threat *table) { return boss_target_list_build(boss, list, table); }
int rs_cb_px_boss_target_list_find(boss_target *list, int count, int handle) { return boss_target_list_find(list, count, handle); }
move_info *rs_cb_px_find_move(Character *c, int category, int id) { return c->find_move(category, id); }
int rs_cb_px_play_move(Character *c, int move, float speed, bool keep, bool clear_actions, bool held)
{
    return c->play_move(move, speed, keep, clear_actions, held);
}
bool rs_cb_px_move_finished(Character *c, int move) { return c->move_finished(move); }
int rs_cb_px_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
int rs_cb_px_perform_spell_cast(Character *c, int spell, bool arg) { return c->perform_spell_cast(spell, arg); }
int rs_cb_px_fx_create_spell_effect_facing(int spell, int caster, int target) { return fx_create_spell_effect_facing(spell, caster, target); }
#endif
void rs_cb_px_get_hit_by_spell(Character *c, int spell, int source) { c->get_hit_by_spell(spell, source, NULL, NULL, 0, NULL, 0.0f, false); }
#ifndef RUST_PHOENIX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_px_spell_place_ground_effect(int spell, int caster, const vector3 *pos, int owner, const matrix *m)
{
    return spell_place_ground_effect(spell, caster, pos, owner, m);
}
#endif
int rs_cb_px_spell_fire_missile(int spell, int missile, Character *caster, Character *target)
{
    return spell_fire_missile(spell, missile, caster, target, NULL, NULL);
}
#ifndef RUST_PHOENIX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_px_clear_state_anims(Character *c) { c->instance->clear_state_anims(); }
void rs_cb_px_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }
void rs_cb_px_update_locomotion_anim(Character *c) { c->update_locomotion_anim(); }
void rs_cb_px_rider_unlink_mount(Character *c) { rider_unlink_mount(c); }
void rs_cb_px_process_anim(Character *c, float frametime) { c->process_anim(frametime); }
void rs_cb_px_find_ground(Character *c) { c->find_ground(); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "phoenix", F_COUNT, fn_names, rs_phoenix_counters, fn_checked);

#ifdef RUST_PHOENIX_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

#ifdef FIXED_BUILD
static int count_checked()
{
    int k = 0;
    for (int f = 0; f < F_COUNT; f++)
        k += fn_checked[f];
    return k;
}
// Six functions per line, "(c)" / "(t)" tags, the trace-only functions left out of the check build's Rust NOT CALLED
// line (README "Shared helpers").
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", NULL); }

void rust_phoenix_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        if (check_build)
            exp_log("rust phoenix: check mode (--rust-check): the Phoenix Rider unit's %d check-mode functions run the Rust "
                    "and the C++ (the C++ result is used); its %d trace-only functions run the C++ alone", count_checked(),
                    F_COUNT - count_checked());
        else
            exp_log("rust phoenix: --rust: the Phoenix Rider unit's %d functions run in Rust", F_COUNT);
        break;
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", NULL);
        break;
    }
}
#else
void rust_phoenix_frame() {}
#endif // FIXED_BUILD

void rust_phoenix_level_loaded() {}

#if defined(RUST_PHOENIX_RETIRED)
// Round 7 (2026-12-16; src/rust/notes/retire.md): link-build --retire phoenix links the 38 public names straight to
// their Rust exports (lld's /alternatename, one per name, from the RETIRE table of tools/link-build.mjs), so no C++
// forwarder is compiled; the unit's C++ bodies are compiled out, and there is no check build. What stays here: the
// shims above (the Rust's calls into the C++ game) and the counters' report.
#else
static ai_state_px_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_px_cpp, s); }
#endif

#if defined(RUST_PHOENIX_RETIRED)
#elif !defined(RUST_PHOENIX_CHECK)

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void cmd_phoenix_stage() { rs_cmd_phoenix_stage(); }
void cmd_phoenix_unlink() { rs_cmd_phoenix_unlink(); }
Character *phoenix_find_rider() { return rs_phoenix_find_rider(); }
void cmd_phoenix_solo() { rs_cmd_phoenix_solo(); }
void cmd_phoenix_combat() { rs_cmd_phoenix_combat(); }
void ai_state::phoenix_set_dive_point() { rs_phoenix_set_dive_point(this); }
bool ai_state::phoenix_reposition_update() { return rs_phoenix_reposition_update(this); }
void ai_state::phoenix_wander_update() { rs_phoenix_wander_update(this); }
void phoenix_timer_c4_set_random(int lo, int hi) { rs_phoenix_timer_c4_set_random(lo, hi); }
void ai_state::phoenix_end_move_3a() { rs_phoenix_end_move_3a(this); }
void ai_state::phoenix_end_move_3b() { rs_phoenix_end_move_3b(this); }
bool ai_state::phoenix_seat_rider() { return rs_phoenix_seat_rider(this); }
void ai_state::phoenix_boss_load() { rs_phoenix_boss_load(this); }
void phoenix_rider_set_flinch(move_info *moves) { rs_phoenix_rider_set_flinch(moves); }
void phoenix_set_stage1_anims(Character *c) { rs_phoenix_set_stage1_anims(c); }
void phoenix_setup_anims_wrapper(Character *c) { rs_phoenix_setup_anims_wrapper(c); }
void phoenix_setup_anims(Character *c) { rs_phoenix_setup_anims(c); }
void phoenix_unload() { rs_phoenix_unload(); }
void ai_state::phoenix_ai_idle() { rs_phoenix_ai_idle(this); }
int ai_state::phoenix_choose_attack() { return rs_phoenix_choose_attack(this); }
void phoenix_timer_c0_set_random(int lo, int hi) { rs_phoenix_timer_c0_set_random(lo, hi); }
int phoenix_pick_weighted_move(boss_target *list, int count, int cur_target, bool exclude_cur, bool far_only)
{
    return rs_phoenix_pick_weighted_move(list, count, cur_target, exclude_cur, far_only);
}
int phoenix_threat_find(int handle) { return rs_phoenix_threat_find(handle); }
void ai_state::phoenix_ai_frame() { rs_phoenix_ai_frame(this); }
void ai_state::phoenix_stage_transition_move() { rs_phoenix_stage_transition_move(this); }
void ai_state::phoenix_check_stage() { rs_phoenix_check_stage(this); }
bool phoenix_get_attack_range(Character *c, float *out) { return rs_phoenix_get_attack_range(c, out); }
bool phoenix_cast_special(Character *c, int anim) { return rs_phoenix_cast_special(c, anim); }
void phoenix_special_strike(Character *boss, Character *target) { rs_phoenix_special_strike(boss, target); }
move_info *phoenix_select_ranged_move(Character *c) { return rs_phoenix_select_ranged_move(c); }
void phoenix_anim_remap_in(Character *c, int *anims) { rs_phoenix_anim_remap_in(c, anims); }
void phoenix_anim_remap_out(Character *c, int *anims) { rs_phoenix_anim_remap_out(c, anims); }
void phoenix_set_foot_anims(Character *c) { rs_phoenix_set_foot_anims(c); }
void phoenix_script_hook(Character *c) { rs_phoenix_script_hook(c); }
void phoenix_dismount(Character *c) { rs_phoenix_dismount(c); }
void phoenix_set_ride_anims(Character *c) { rs_phoenix_set_ride_anims(c); }
void phoenix_set_solo(Character *rider) { rs_phoenix_set_solo(rider); }
void phoenix_evaluate_target(Character *boss, boss_target *t) { rs_phoenix_evaluate_target(boss, t); }

#else // RUST_PHOENIX_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

// Starts an outermost comparison: the state every check-mode function may write (the fight state, the fifteen move
// pointers, phoenix_mount, phoenix_loaded); the caller adds its out-parameter, characters or the rand state, then
// calls rg_snap_save.
static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, phoenix);
    RG_SNAP_VAR(&snap, phoenix_move_s1_0); RG_SNAP_VAR(&snap, phoenix_move_s1_1); RG_SNAP_VAR(&snap, phoenix_move_s1_2);
    RG_SNAP_VAR(&snap, phoenix_move_s2_0); RG_SNAP_VAR(&snap, phoenix_move_s2_1); RG_SNAP_VAR(&snap, phoenix_move_s2_2);
    RG_SNAP_VAR(&snap, phoenix_move_s2_3); RG_SNAP_VAR(&snap, phoenix_move_s2_4); RG_SNAP_VAR(&snap, phoenix_move_s3_0);
    RG_SNAP_VAR(&snap, phoenix_move_s3_1); RG_SNAP_VAR(&snap, phoenix_move_s3_2); RG_SNAP_VAR(&snap, phoenix_move_s3_3);
    RG_SNAP_VAR(&snap, phoenix_move_s3_4); RG_SNAP_VAR(&snap, phoenix_move_s3_5); RG_SNAP_VAR(&snap, phoenix_move_s3_6);
    RG_SNAP_VAR(&snap, phoenix_mount);
    RG_SNAP_VAR(&snap, phoenix_loaded);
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
unsigned long long rust_phoenix_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

void cmd_phoenix_stage() { TRACE_ONLY(F_CMD_STAGE, cpp_cmd_phoenix_stage()); }
void cmd_phoenix_unlink() { TRACE_ONLY(F_CMD_UNLINK, cpp_cmd_phoenix_unlink()); }
void cmd_phoenix_solo() { TRACE_ONLY(F_CMD_SOLO, cpp_cmd_phoenix_solo()); }
void cmd_phoenix_combat() { TRACE_ONLY(F_CMD_COMBAT, cpp_cmd_phoenix_combat()); }
// path_find_new writes the path-node pool and the AI's path; set_mode the handle slots, the mount's AI.
bool ai_state::phoenix_reposition_update() { TRACE_ONLY(F_REPOSITION_UPDATE, cpp_ai(this)->cpp_phoenix_reposition_update()); }
void ai_state::phoenix_wander_update() { TRACE_ONLY(F_WANDER_UPDATE, cpp_ai(this)->cpp_phoenix_wander_update()); }
void ai_state::phoenix_end_move_3a() { TRACE_ONLY(F_END_MOVE_3A, cpp_ai(this)->cpp_phoenix_end_move_3a()); }
void ai_state::phoenix_end_move_3b() { TRACE_ONLY(F_END_MOVE_3B, cpp_ai(this)->cpp_phoenix_end_move_3b()); }
bool ai_state::phoenix_seat_rider() { TRACE_ONLY(F_SEAT_RIDER, cpp_ai(this)->cpp_phoenix_seat_rider()); }
void ai_state::phoenix_boss_load() { TRACE_ONLY(F_BOSS_LOAD, cpp_ai(this)->cpp_phoenix_boss_load()); }
void phoenix_set_stage1_anims(Character *c) { TRACE_ONLY(F_STAGE1_ANIMS, cpp_phoenix_set_stage1_anims(c)); }
void phoenix_setup_anims_wrapper(Character *c) { TRACE_ONLY(F_SETUP_ANIMS_WRAPPER, cpp_phoenix_setup_anims_wrapper(c)); }
void phoenix_setup_anims(Character *c) { TRACE_ONLY(F_SETUP_ANIMS, cpp_phoenix_setup_anims(c)); }
void ai_state::phoenix_ai_idle() { TRACE_ONLY(F_AI_IDLE, cpp_ai(this)->cpp_phoenix_ai_idle()); }
// set_mode (handle slots, the mount's AI, the combat target), boss_target_list_build (ai_score_target, the
// ai_think module's), the offense points' bone transforms: not covered by a snapshot of this module.
int ai_state::phoenix_choose_attack() { TRACE_ONLY(F_CHOOSE_ATTACK, cpp_ai(this)->cpp_phoenix_choose_attack()); }
void ai_state::phoenix_ai_frame() { TRACE_ONLY(F_AI_FRAME, cpp_ai(this)->cpp_phoenix_ai_frame()); }
void ai_state::phoenix_stage_transition_move() { TRACE_ONLY(F_STAGE_TRANSITION, cpp_ai(this)->cpp_phoenix_stage_transition_move()); }
void ai_state::phoenix_check_stage() { TRACE_ONLY(F_CHECK_STAGE, cpp_ai(this)->cpp_phoenix_check_stage()); }
bool phoenix_cast_special(Character *c, int anim) { TRACE_ONLY(F_CAST_SPECIAL, cpp_phoenix_cast_special(c, anim)); }
void phoenix_special_strike(Character *boss, Character *target) { TRACE_ONLY(F_SPECIAL_STRIKE, cpp_phoenix_special_strike(boss, target)); }
void phoenix_set_foot_anims(Character *c) { TRACE_ONLY(F_FOOT_ANIMS, cpp_phoenix_set_foot_anims(c)); }
void phoenix_set_ride_anims(Character *c) { TRACE_ONLY(F_RIDE_ANIMS, cpp_phoenix_set_ride_anims(c)); }
void phoenix_set_solo(Character *rider) { TRACE_ONLY(F_SET_SOLO, cpp_phoenix_set_solo(rider)); }

// ---- The check-mode functions ---------------------------------------------------------------------------------------

Character *phoenix_find_rider()
{
    NESTED(F_FIND_RIDER, cpp_phoenix_find_rider());
    rg_check c;
    ck_begin(&c, F_FIND_RIDER);
    rg_snap_save(&snap);
    Character *r = rs_phoenix_find_rider();
    ck_mid(&c);
    Character *k = cpp_phoenix_find_rider();
    rg_ck_p(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// Reads cur_character's and the owner's positions, writes the dive point (in `phoenix`).
void ai_state::phoenix_set_dive_point()
{
    NESTED(F_SET_DIVE_POINT, cpp_ai(this)->cpp_phoenix_set_dive_point());
    rg_check c;
    ck_begin(&c, F_SET_DIVE_POINT);
    rg_snap_save(&snap);
    rs_phoenix_set_dive_point(this);
    ck_mid(&c);
    cpp_ai(this)->cpp_phoenix_set_dive_point();
    ck_end(&c);
}

// The two timers: frand() through the rand state, the timer in `phoenix` (SetTimeout writes only the timer; the
// ticker it reads is the frame's).
void phoenix_timer_c4_set_random(int lo, int hi)
{
    NESTED(F_TIMER_C4, cpp_phoenix_timer_c4_set_random(lo, hi));
    rg_check c;
    ck_begin(&c, F_TIMER_C4);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    rs_phoenix_timer_c4_set_random(lo, hi);
    ck_mid(&c);
    cpp_phoenix_timer_c4_set_random(lo, hi);
    ck_end(&c);
}

void phoenix_timer_c0_set_random(int lo, int hi)
{
    NESTED(F_TIMER_C0, cpp_phoenix_timer_c0_set_random(lo, hi));
    rg_check c;
    ck_begin(&c, F_TIMER_C0);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    rs_phoenix_timer_c0_set_random(lo, hi);
    ck_mid(&c);
    cpp_phoenix_timer_c0_set_random(lo, hi);
    ck_end(&c);
}

// Writes the flinch slots of `phoenix` (the stage index from the $Action is not bounded: a well-formed table keeps it
// in 0..2, which `phoenix` covers).
void phoenix_rider_set_flinch(move_info *moves)
{
    NESTED(F_SET_FLINCH, cpp_phoenix_rider_set_flinch(moves));
    rg_check c;
    ck_begin(&c, F_SET_FLINCH);
    rg_snap_save(&snap);
    rs_phoenix_rider_set_flinch(moves);
    ck_mid(&c);
    cpp_phoenix_rider_set_flinch(moves);
    ck_end(&c);
}

void phoenix_unload()
{
    NESTED(F_UNLOAD, cpp_phoenix_unload());
    rg_check c;
    ck_begin(&c, F_UNLOAD);
    rg_snap_save(&snap);
    rs_phoenix_unload();
    ck_mid(&c);
    cpp_phoenix_unload();
    ck_end(&c);
}

// Writes the list's scores (count entries), draws one frand; phoenix_threat_find is this module's (nested: the C++).
int phoenix_pick_weighted_move(boss_target *list, int count, int cur_target, bool exclude_cur, bool far_only)
{
    NESTED(F_PICK_WEIGHTED, cpp_phoenix_pick_weighted_move(list, count, cur_target, exclude_cur, far_only));
    rg_check c;
    ck_begin(&c, F_PICK_WEIGHTED);
    if (count > 0)
        rg_snap_add(&snap, "list", list, sizeof(boss_target) * (size_t)count);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    int r = rs_phoenix_pick_weighted_move(list, count, cur_target, exclude_cur, far_only);
    ck_mid(&c);
    int k = cpp_phoenix_pick_weighted_move(list, count, cur_target, exclude_cur, far_only);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

int phoenix_threat_find(int handle)
{
    NESTED(F_THREAT_FIND, cpp_phoenix_threat_find(handle));
    rg_check c;
    ck_begin(&c, F_THREAT_FIND);
    rg_snap_save(&snap);
    int r = rs_phoenix_threat_find(handle);
    ck_mid(&c);
    int k = cpp_phoenix_threat_find(handle);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

bool phoenix_get_attack_range(Character *ch, float *out)
{
    NESTED(F_ATTACK_RANGE, cpp_phoenix_get_attack_range(ch, out));
    rg_check c;
    ck_begin(&c, F_ATTACK_RANGE);
    rg_snap_add(&snap, "*out", out, sizeof *out);
    rg_snap_save(&snap);
    bool r = rs_phoenix_get_attack_range(ch, out);
    ck_mid(&c);
    bool k = cpp_phoenix_get_attack_range(ch, out);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

move_info *phoenix_select_ranged_move(Character *ch)
{
    NESTED(F_SELECT_RANGED, cpp_phoenix_select_ranged_move(ch));
    rg_check c;
    ck_begin(&c, F_SELECT_RANGED);
    rg_snap_save(&snap);
    move_info *r = rs_phoenix_select_ranged_move(ch);
    ck_mid(&c);
    move_info *k = cpp_phoenix_select_ranged_move(ch);
    rg_ck_p(&c, "result", r, k);
    ck_end(&c);
    return k;
}

void phoenix_anim_remap_in(Character *ch, int *anims)
{
    NESTED(F_REMAP_IN, cpp_phoenix_anim_remap_in(ch, anims));
    rg_check c;
    ck_begin(&c, F_REMAP_IN);
    rg_snap_save(&snap);
    rs_phoenix_anim_remap_in(ch, anims);
    ck_mid(&c);
    cpp_phoenix_anim_remap_in(ch, anims);
    ck_end(&c);
}

void phoenix_anim_remap_out(Character *ch, int *anims)
{
    NESTED(F_REMAP_OUT, cpp_phoenix_anim_remap_out(ch, anims));
    rg_check c;
    ck_begin(&c, F_REMAP_OUT);
    rg_snap_add(&snap, "anims", anims, sizeof(loco_blend_set));
    rg_snap_save(&snap);
    rs_phoenix_anim_remap_out(ch, anims);
    ck_mid(&c);
    cpp_phoenix_anim_remap_out(ch, anims);
    ck_end(&c);
}

void phoenix_script_hook(Character *ch)
{
    NESTED(F_SCRIPT_HOOK, cpp_phoenix_script_hook(ch));
    rg_check c;
    ck_begin(&c, F_SCRIPT_HOOK);
    rg_snap_save(&snap);
    rs_phoenix_script_hook(ch);
    ck_mid(&c);
    cpp_phoenix_script_hook(ch);
    ck_end(&c);
}

void phoenix_dismount(Character *ch)
{
    NESTED(F_DISMOUNT, cpp_phoenix_dismount(ch));
    rg_check c;
    ck_begin(&c, F_DISMOUNT);
    Character *mount = ch->get_mount();
    rg_snap_add(&snap, "rider", ch, sizeof(Character));
    if (mount && mount != ch)
        rg_snap_add(&snap, "mount", mount, sizeof(Character));
    rg_snap_save(&snap);
    rs_phoenix_dismount(ch);
    ck_mid(&c);
    cpp_phoenix_dismount(ch);
    ck_end(&c);
}

void phoenix_evaluate_target(Character *boss, boss_target *t)
{
    NESTED(F_EVALUATE_TARGET, cpp_phoenix_evaluate_target(boss, t));
    rg_check c;
    ck_begin(&c, F_EVALUATE_TARGET);
    rg_snap_add(&snap, "*t", t, sizeof *t);
    rg_snap_save(&snap);
    rs_phoenix_evaluate_target(boss, t);
    ck_mid(&c);
    cpp_phoenix_evaluate_target(boss, t);
    ck_end(&c);
}

#endif // RUST_PHOENIX_CHECK

#endif // RUST_PHOENIX_RETIRED
#endif // RUST_PHOENIX
