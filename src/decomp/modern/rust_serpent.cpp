// The Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/serpent.md, 2026-12-14): the glue of the module
// serpent (game/unnamed_serpent_0x495290.cpp, the Serpent Rider) for tools/link-build.mjs --rust / --rust-check.
// Empty without RUST_SERPENT. Not original code.
//
// --rust (RUST_SERPENT): each of the unit's 45 public names forwards to the Rust export rs_<name>
// (src/rust/pathfinding/src/serpent.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not called.
// The Rust's call counters (and three event counters for the original's out-of-range reads) are logged every 5 s and
// at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_SERPENT_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 23 trace-only functions run the C++ only: they change AI modes (ai_state::set_mode, go_idle, set_ai_active),
//     find paths, spawn the illusion parts, play moves and effects, change animation sets or the mount, roll defence
//     and deal damage (the whip), or take console input. Their test is the frame-by-frame state trace of the --rust
//     build against the plain build (docs/future/repeatable-runs.md) and tools/rust-serpent-difftest.mjs.
//   - the 22 check-mode functions run both sides. Only the outermost entry compares (the depth guard sends nested
//     calls straight to the C++ body, counted as C++ calls). One outermost call: the state the function can write is
//     saved (always the fight state `serpent`, the seven move ids, serpent_mount, serpent_boss_needs_setup; per
//     function the out-parameters, the ai_state, the characters, the instance's alpha byte, the rand state), the Rust
//     runs, its state is kept and the saved state written back, the C++ runs and its state stays, then return values
//     and state are compared bytewise. Differences go to experimental.log ("rust serpent: <name> differs ...").
//   Calls out of the unit made by the check-mode functions, run twice: living_from_handle / get_mount / get_rider,
//   charinfo_find_anim, status_time_left, ai_state::is_mode, distance_between_edges, normalize_safe of a local,
//   character_is_serpent_part, boss_move_target_in_range (read only); frand, rand_weighted_index, random_direction
//   (the rand state, saved and restored); pf_find_nearest_navigable_point (reads the graph, writes the caller's local);
//   GameTimer::SetTimeout / invalidate (the timer in `serpent`). Of the other round-3 modules these reach boss_ai
//   (rand_weighted_index, character_is_serpent_part, boss_move_target_in_range), vecquat (normalize_safe,
//   random_direction) and characters (status_time_left, distance_between_edges): all either read only or write only
//   what the snapshot holds (the rand state, a local of the caller).
#ifdef RUST_SERPENT
#ifndef RUST_SERPENT_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/serpent.rs, the public names tools/retire-aliases/serpent.txt

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/serpent_rust.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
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
    F_CMD_STAGE, F_CMD_UNLINK, F_GET_RIDER, F_CMD_SOLO, F_CMD_COMBAT, F_SET_FLINCH, F_SPAWN_RIDER, F_SETUP_ANIMS,
    F_DEACTIVATE_PARTS, F_BOSS_LOAD, F_CHECK_STAGE, F_UNLOAD, F_REMAP_IN, F_REMAP_OUT, F_SEAT_RIDER, F_AI_IDLE,
    F_TARGET_WEIGHT, F_PICK_TARGET, F_IS_ASLEEP, F_IS_BUSY, F_IS_BUSY_OR_ASLEEP, F_TIMER_A, F_TIMER_B, F_EVALUATE_TARGET,
    F_CHOOSE_ATTACK, F_WANDER_UPDATE, F_FREEZE_PARTY, F_ILLUSION_START, F_ILLUSION_UPDATE, F_PLACE_PARTS, F_WANDER_START,
    F_UPDATE_ALPHA, F_AI_FRAME, F_PART_INDEX, F_PART_DEACTIVATE, F_CHECK_TIMEOUT, F_FOOT_ANIMS, F_SCRIPT_HOOK,
    F_DISMOUNT, F_RIDE_ANIMS, F_CUTSCENE_WALK, F_WHIP_TEST, F_WHIP_RESOLVE, F_MOVE_IN_RANGE, F_SET_SOLO, F_COUNT
};
static_assert(F_COUNT == RS_SP_FUNCS, "rust_serpent: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "cmd_serpent_stage", "cmd_serpent_unlink", "serpent_get_rider", "cmd_serpent_solo", "cmd_serpent_combat",
    "serpent_rider_set_flinch", "serpent_spawn_rider", "serpent_setup_anims", "serpent_deactivate_parts",
    "serpent_boss_load", "serpent_check_stage", "serpent_unload", "serpent_anim_remap_in", "serpent_anim_remap_out",
    "serpent_seat_rider", "serpent_ai_idle", "serpent_target_weight", "serpent_pick_target", "serpent_part_is_asleep",
    "serpent_part_is_busy", "serpent_part_is_busy_or_asleep", "serpent_timer_a_set_random", "serpent_timer_b_set_random",
    "serpent_evaluate_target", "serpent_choose_attack", "serpent_wander_update", "serpent_illusion_freeze_party",
    "serpent_illusion_start", "serpent_illusion_update", "serpent_place_parts", "serpent_wander_start",
    "serpent_part_update_alpha", "serpent_ai_frame", "serpent_part_index", "boss_part_deactivate",
    "serpent_part_check_timeout", "serpent_set_foot_anims", "serpent_script_hook", "serpent_dismount",
    "serpent_set_ride_anims", "serpent_set_cutscene_walk_anim", "serpent_whip_test", "serpent_whip_resolve_hit",
    "serpent_move_in_range", "serpent_set_solo",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    0, 0, 0, 0, 0, 1, 0, 1, 0, 1, 0, 0, 0, 1, 1, 0, 1, 0, 0, 1, 0,
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_SERPENT_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_sp_process_command(int types) { process_command(types); }
void rs_cb_sp_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
Character *rs_cb_sp_living_from_handle(int h) { return living_from_handle(h); }
Character *rs_cb_sp_get_mount(Character *c) { return c->get_mount(); }
Character *rs_cb_sp_get_rider(Character *c) { return c->get_rider(); }
void rs_cb_sp_rider_unlink_mount(Character *c) { rider_unlink_mount(c); }
void rs_cb_sp_set_ai_active(Character *c, int on) { c->set_ai_active(on); }
void rs_cb_sp_find_ground(Character *c) { c->find_ground(); }
void rs_cb_sp_process_anim(Character *c, float frametime) { c->process_anim(frametime); }
void rs_cb_sp_update_locomotion_anim(Character *c) { c->update_locomotion_anim(); }
void rs_cb_sp_clear_state_anims(Character *c) { c->instance->clear_state_anims(); }
void rs_cb_sp_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }
void rs_cb_sp_get_set_time(Character *c, float *t, bool set) { c->instance->get_set_time(t, set); }
int rs_cb_sp_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }
void rs_cb_sp_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient,
                                   vector3 *out_pos)
{
    c->instance->get_bone_world_transform(bone, inst_orient, inst_pos, out_orient, out_pos);
}
float rs_cb_sp_get_anim_length(Character *c, int anim) { return c->instance->get_anim_length(anim); }
int rs_cb_sp_charinfo_find_anim(char_info *info, const char *name) { return charinfo_find_anim(info, name); }
int rs_cb_sp_charinfo_index_from_species(int species) { return charinfo_index_from_species(species); }
int rs_cb_sp_item_type_find(const char *name) { return item_type_find(name); }
Character *rs_cb_sp_living_entity_create(int type, int info, const vector3 *pos, const matrix *orient, bool a, int layer,
                                         int level, int unused, bool placed)
{
    return living_entity_create(type, info, pos, orient, a, layer, level, unused, placed);
}
#endif
const char *rs_cb_sp_level_filename() { return level_filename; }
#ifndef RUST_SERPENT_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_sp_boss_ensure_mount(Character *c) { return boss_ensure_mount(c); }
void rs_cb_sp_boss_release_mount(Character *c) { boss_release_mount(c); }
const char *rs_cb_sp_offense_point_name(int i) { return offense_point_name(i); }
void rs_cb_sp_boss_ai_parse_table(const char *name, int stages, boss_attack (*table)[BOSS_MAX_OFFENSE_POINTS], int n)
{
    boss_ai_parse_table(name, stages, table, n);
}
void rs_cb_sp_boss_rider_random_sound(vector3 *pos) { boss_rider_random_sound(pos); }
int rs_cb_sp_boss_target_list_build(Character *boss, boss_target *list, boss_threat *table) { return boss_target_list_build(boss, list, table); }
int rs_cb_sp_boss_target_list_find_b(boss_target *list, int count, int handle) { return boss_target_list_find_b(list, count, handle); }
int rs_cb_sp_boss_target_list_pick(boss_target *list, int count, boss_threat *table, int cur, bool exclude, unsigned int mask)
{
    return boss_target_list_pick(list, count, table, cur, exclude, mask);
}
int rs_cb_sp_rand_weighted_index(float *weights, int n) { return rand_weighted_index(weights, n); }
bool rs_cb_sp_boss_move_target_in_range(Character *boss, Character *t, boss_attack *m) { return boss_move_target_in_range(boss, t, m); }
bool rs_cb_sp_character_is_serpent_part(Character *c) { return character_is_serpent_part(c); }
int rs_cb_sp_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
int rs_cb_sp_status_time_left(Character *c, int id) { return c->status_time_left(id); }
float rs_cb_sp_distance_between_edges(Character *c, Character *other, bool a, int b) { return c->distance_between_edges(other, a, b); }
move_info *rs_cb_sp_find_move(Character *c, int category, int id) { return c->find_move(category, id); }
int rs_cb_sp_play_move(Character *c, int move, float speed, bool keep, bool clear_actions, bool held)
{
    return c->play_move(move, speed, keep, clear_actions, held);
}
int rs_cb_sp_fx_attach_to_character(const char *name, int handle, int tag, int source, bool a, bool b)
{
    return fx_attach_to_character(name, handle, tag, source, a, b);
}
void rs_cb_sp_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
void rs_cb_sp_timer_invalidate(GameTimer *t) { t->invalidate(); }
bool rs_cb_sp_timer_valid(GameTimer *t) { return t->valid(); }
bool rs_cb_sp_timer_elapsed(GameTimer *t) { return t->elapsed(); }
int rs_cb_sp_timer_remaining(GameTimer *t) { return t->GetRemainingTime(); }
float rs_cb_sp_frand() { return frand(); }
int rs_cb_sp_rand() { return rand(); }
#endif
bool rs_cb_sp_combat_is_busy(Character *c) { return c->combat.is_busy(); }
void rs_cb_sp_combat_set_special_skill(Character *c, int skill) { c->combat.set_special_skill_species89(skill); }
bool rs_cb_sp_test_defense(living_combat *c, living_combat *opp) { return living_combat_test_defense(c, opp); }
bool rs_cb_sp_resolve_hit_vs(living_combat *c, living_combat *opp) { return living_combat_resolve_hit_vs(c, opp); }
#ifndef RUST_SERPENT_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_sp_ai_is_mode(ai_state *s, int mode, int sub) { return s->is_mode(mode, sub); }
int rs_cb_sp_ai_set_mode(ai_state *s, int mode, int sub) { return s->set_mode(mode, sub); }
void rs_cb_sp_ai_go_idle(ai_state *s) { s->go_idle(); }
int rs_cb_sp_ai_count_attackers(ai_state *s) { return s->count_attackers(); }
bool rs_cb_sp_ai_follow_path(ai_state *s, float speed) { return s->follow_path(speed); }
ai_path *rs_cb_sp_ai_path_find_new(ai_state *s, vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias)
{
    return s->path_find_new(from, from_layer, to, to_layer, size, cost_bias);
}
void rs_cb_sp_ai_goals_remove_type1(ai_state *s) { s->goals_remove_type1(); }
bool rs_cb_sp_ai_combat_approach(ai_state *s, Character *t) { return s->combat_approach(t); }
void rs_cb_sp_ai_combat_melee_attack(ai_state *s, Character *t) { s->combat_melee_attack(t); }
void rs_cb_sp_ai_combat_close_in(ai_state *s, Character *t) { s->combat_close_in(t); }
void rs_cb_sp_ai_combat_ranged_attack(ai_state *s, Character *t) { s->combat_ranged_attack(t); }
void rs_cb_sp_normalize_safe(vector3 *v) { v->normalize_safe(); }
void rs_cb_sp_random_direction(vector3 *v) { v->random_direction(); }
bool rs_cb_sp_pf_find_nearest_navigable_point(vector3 *pos, int size, int layer) { return pf_find_nearest_navigable_point(pos, size, layer); }
bool rs_cb_sp_pf_point_is_navigable(const vector3 *pos, int size, int layer) { return pf_point_is_navigable(pos, size, layer); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "serpent", F_COUNT, fn_names, rs_serpent_counters, fn_checked);

#ifdef RUST_SERPENT_CHECK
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
// The three event counters after the functions' (serpent_rust.h): the original's out-of-range reads, expected 0.
static void events_line(const char *when)
{
    exp_log("rust serpent: %s: events (Rust side): stage-3 list[-1] read %llu, NULL pick candidate %llu, target list "
            "over five %llu", when, rs_serpent_counters[RS_SP_EV_CUR_MISSING], rs_serpent_counters[RS_SP_EV_NULL_CANDIDATE],
            rs_serpent_counters[RS_SP_EV_LIST_OVER]);
}
// Six functions per line, "(c)" / "(t)" tags, the trace-only functions left out of the check build's Rust NOT CALLED
// line (README "Shared helpers").
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit()
{
    rg_report(&M, &report_fmt, check_build, "at exit", NULL);
    events_line("at exit");
}

void rust_serpent_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        if (check_build)
            exp_log("rust serpent: check mode (--rust-check): the Serpent Rider unit's %d check-mode functions run the "
                    "Rust and the C++ (the C++ result is used); its %d trace-only functions run the C++ alone",
                    count_checked(), F_COUNT - count_checked());
        else
            exp_log("rust serpent: --rust: the Serpent Rider unit's %d functions run in Rust", F_COUNT);
        break;
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", NULL);
        events_line("5 s");
        break;
    }
}
#else
void rust_serpent_frame() {}
#endif // FIXED_BUILD

void rust_serpent_level_loaded() {}

static ai_state_sp_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_sp_cpp, s); }

#ifndef RUST_SERPENT_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void cmd_serpent_stage() { rs_cmd_serpent_stage(); }
void cmd_serpent_unlink() { rs_cmd_serpent_unlink(); }
Character *serpent_get_rider() { return rs_serpent_get_rider(); }
void cmd_serpent_solo() { rs_cmd_serpent_solo(); }
void cmd_serpent_combat() { rs_cmd_serpent_combat(); }
void serpent_rider_set_flinch(move_info *moves) { rs_serpent_rider_set_flinch(moves); }
void serpent_spawn_rider(Character *c) { rs_serpent_spawn_rider(c); }
void serpent_setup_anims(Character *c) { rs_serpent_setup_anims(c); }
void serpent_deactivate_parts(Character *c) { rs_serpent_deactivate_parts(c); }
void ai_state::serpent_boss_load() { rs_serpent_boss_load(this); }
void ai_state::serpent_check_stage() { rs_serpent_check_stage(this); }
void serpent_unload() { rs_serpent_unload(); }
void serpent_anim_remap_in(Character *c, int *anims) { rs_serpent_anim_remap_in(c, anims); }
void serpent_anim_remap_out(Character *c, int *anims) { rs_serpent_anim_remap_out(c, anims); }
bool ai_state::serpent_seat_rider() { return rs_serpent_seat_rider(this); }
void ai_state::serpent_ai_idle() { rs_serpent_ai_idle(this); }
float serpent_target_weight(int species) { return rs_serpent_target_weight(species); }
int serpent_pick_target(boss_target *list, int count) { return rs_serpent_pick_target(list, count); }
bool serpent_part_is_asleep(boss_target *list, int i) { return rs_serpent_part_is_asleep(list, i); }
bool serpent_part_is_busy(boss_target *list, bool asleep, int i) { return rs_serpent_part_is_busy(list, asleep, i); }
bool serpent_part_is_busy_or_asleep(boss_target *list, int i) { return rs_serpent_part_is_busy_or_asleep(list, i); }
void serpent_timer_a_set_random(int lo, int hi) { rs_serpent_timer_a_set_random(lo, hi); }
void serpent_timer_b_set_random(int lo, int hi) { rs_serpent_timer_b_set_random(lo, hi); }
void serpent_evaluate_target(Character *boss, boss_target *t) { rs_serpent_evaluate_target(boss, t); }
int ai_state::serpent_choose_attack() { return rs_serpent_choose_attack(this); }
void ai_state::serpent_wander_update() { rs_serpent_wander_update(this); }
void serpent_illusion_freeze_party() { rs_serpent_illusion_freeze_party(); }
void ai_state::serpent_illusion_start() { rs_serpent_illusion_start(this); }
void ai_state::serpent_illusion_update() { rs_serpent_illusion_update(this); }
bool ai_state::serpent_place_parts() { return rs_serpent_place_parts(this); }
bool ai_state::serpent_wander_start() { return rs_serpent_wander_start(this); }
void serpent_part_update_alpha(Character *c) { rs_serpent_part_update_alpha(c); }
void ai_state::serpent_ai_frame() { rs_serpent_ai_frame(this); }
int serpent_part_index(Character *c) { return rs_serpent_part_index(c); }
void boss_part_deactivate(Character *c) { rs_boss_part_deactivate(c); }
void ai_state::serpent_part_check_timeout() { rs_serpent_part_check_timeout(this); }
void serpent_set_foot_anims(Character *c) { rs_serpent_set_foot_anims(c); }
void serpent_script_hook(Character *c) { rs_serpent_script_hook(c); }
void serpent_dismount(Character *c) { rs_serpent_dismount(c); }
void serpent_set_ride_anims(Character *c) { rs_serpent_set_ride_anims(c); }
void serpent_set_cutscene_walk_anim() { rs_serpent_set_cutscene_walk_anim(); }
bool serpent_whip_test(Character *boss) { return rs_serpent_whip_test(boss); }
void serpent_whip_resolve_hit(Character *boss) { rs_serpent_whip_resolve_hit(boss); }
bool serpent_move_in_range(Character *boss, Character *target) { return rs_serpent_move_in_range(boss, target); }
void serpent_set_solo(Character *rider) { rs_serpent_set_solo(rider); }

#else // RUST_SERPENT_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

// Starts an outermost comparison: the state every check-mode function may write (the fight state, the seven move ids,
// serpent_mount, serpent_boss_needs_setup); the caller adds its out-parameters, characters or the rand state, then
// calls rg_snap_save.
static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, serpent);
    RG_SNAP_VAR(&snap, serpent_attack_anim_a); RG_SNAP_VAR(&snap, serpent_attack_anim_b);
    RG_SNAP_VAR(&snap, serpent_attack_anim_c); RG_SNAP_VAR(&snap, serpent_attack_anim_d);
    RG_SNAP_VAR(&snap, serpent_attack_anim_e); RG_SNAP_VAR(&snap, serpent_attack_anim_f);
    RG_SNAP_VAR(&snap, serpent_illusion_anim);
    RG_SNAP_VAR(&snap, serpent_mount);
    RG_SNAP_VAR(&snap, serpent_boss_needs_setup);
}
static void ck_mid(rg_check *c)
{
    rg_snap_mid(&snap);
    M.cpp[c->f]++;
}
static void ck_end(rg_check *c)
{
    rg_snap_compare(&snap, c, true);
    if (rg_end(c))
        rg_log_diff(c, "compared calls):%s", c->why);
}
unsigned long long rust_serpent_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

void cmd_serpent_stage() { TRACE_ONLY(F_CMD_STAGE, cpp_cmd_serpent_stage()); }
void cmd_serpent_solo() { TRACE_ONLY(F_CMD_SOLO, cpp_cmd_serpent_solo()); }
void cmd_serpent_combat() { TRACE_ONLY(F_CMD_COMBAT, cpp_cmd_serpent_combat()); }
// living_entity_create (the parts), boss_ensure_mount / boss_release_mount (the mount), set_ai_active, go_idle.
void serpent_spawn_rider(Character *c) { TRACE_ONLY(F_SPAWN_RIDER, cpp_serpent_spawn_rider(c)); }
void serpent_setup_anims(Character *c) { TRACE_ONLY(F_SETUP_ANIMS, cpp_serpent_setup_anims(c)); }
void serpent_deactivate_parts(Character *c) { TRACE_ONLY(F_DEACTIVATE_PARTS, cpp_serpent_deactivate_parts(c)); }
void ai_state::serpent_boss_load() { TRACE_ONLY(F_BOSS_LOAD, cpp_ai(this)->cpp_serpent_boss_load()); }
void ai_state::serpent_check_stage() { TRACE_ONLY(F_CHECK_STAGE, cpp_ai(this)->cpp_serpent_check_stage()); }
// boss_rider_random_sound (a sound, the rand state), the instances' animation time.
bool ai_state::serpent_seat_rider() { TRACE_ONLY(F_SEAT_RIDER, cpp_ai(this)->cpp_serpent_seat_rider()); }
// set_mode (handle slots, the combat target), boss_target_list_build (ai_score_target), the offense points' bones.
int ai_state::serpent_choose_attack() { TRACE_ONLY(F_CHOOSE_ATTACK, cpp_ai(this)->cpp_serpent_choose_attack()); }
void ai_state::serpent_wander_update() { TRACE_ONLY(F_WANDER_UPDATE, cpp_ai(this)->cpp_serpent_wander_update()); }
void serpent_illusion_freeze_party() { TRACE_ONLY(F_FREEZE_PARTY, cpp_serpent_illusion_freeze_party()); }
void ai_state::serpent_illusion_start() { TRACE_ONLY(F_ILLUSION_START, cpp_ai(this)->cpp_serpent_illusion_start()); }
void ai_state::serpent_illusion_update() { TRACE_ONLY(F_ILLUSION_UPDATE, cpp_ai(this)->cpp_serpent_illusion_update()); }
// path_find_new writes the path-node pool and the AI's path.
bool ai_state::serpent_wander_start() { TRACE_ONLY(F_WANDER_START, cpp_ai(this)->cpp_serpent_wander_start()); }
void ai_state::serpent_ai_frame() { TRACE_ONLY(F_AI_FRAME, cpp_ai(this)->cpp_serpent_ai_frame()); }
void boss_part_deactivate(Character *c) { TRACE_ONLY(F_PART_DEACTIVATE, cpp_boss_part_deactivate(c)); }
void ai_state::serpent_part_check_timeout() { TRACE_ONLY(F_CHECK_TIMEOUT, cpp_ai(this)->cpp_serpent_part_check_timeout()); }
void serpent_set_foot_anims(Character *c) { TRACE_ONLY(F_FOOT_ANIMS, cpp_serpent_set_foot_anims(c)); }
void serpent_set_ride_anims(Character *c) { TRACE_ONLY(F_RIDE_ANIMS, cpp_serpent_set_ride_anims(c)); }
// living_combat_test_defense rolls the defence (combat records, the rand state).
bool serpent_whip_test(Character *boss) { TRACE_ONLY(F_WHIP_TEST, cpp_serpent_whip_test(boss)); }
void serpent_whip_resolve_hit(Character *boss) { TRACE_ONLY(F_WHIP_RESOLVE, cpp_serpent_whip_resolve_hit(boss)); }
void serpent_set_solo(Character *rider) { TRACE_ONLY(F_SET_SOLO, cpp_serpent_set_solo(rider)); }

// ---- The check-mode functions ---------------------------------------------------------------------------------------

// The serpent and its mount (their link fields).
void cmd_serpent_unlink()
{
    NESTED(F_CMD_UNLINK, cpp_cmd_serpent_unlink());
    rg_check c;
    ck_begin(&c, F_CMD_UNLINK);
    Character *rider = living_from_handle(serpent_handle);
    Character *mount = rider ? rider->get_mount() : NULL;
    if (rider)
        rg_snap_add(&snap, "rider", rider, sizeof(Character));
    if (mount && mount != rider)
        rg_snap_add(&snap, "mount", mount, sizeof(Character));
    rg_snap_save(&snap);
    rs_cmd_serpent_unlink();
    ck_mid(&c);
    cpp_cmd_serpent_unlink();
    ck_end(&c);
}

Character *serpent_get_rider()
{
    NESTED(F_GET_RIDER, cpp_serpent_get_rider());
    rg_check c;
    ck_begin(&c, F_GET_RIDER);
    rg_snap_save(&snap);
    Character *r = rs_serpent_get_rider();
    ck_mid(&c);
    Character *k = cpp_serpent_get_rider();
    rg_ck_p(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// Writes the flinch slots of `serpent` (a well-formed table keeps the stage index in 0..2).
void serpent_rider_set_flinch(move_info *moves)
{
    NESTED(F_SET_FLINCH, cpp_serpent_rider_set_flinch(moves));
    rg_check c;
    ck_begin(&c, F_SET_FLINCH);
    rg_snap_save(&snap);
    rs_serpent_rider_set_flinch(moves);
    ck_mid(&c);
    cpp_serpent_rider_set_flinch(moves);
    ck_end(&c);
}

void serpent_unload()
{
    NESTED(F_UNLOAD, cpp_serpent_unload());
    rg_check c;
    ck_begin(&c, F_UNLOAD);
    rg_snap_save(&snap);
    rs_serpent_unload();
    ck_mid(&c);
    cpp_serpent_unload();
    ck_end(&c);
}

void serpent_anim_remap_in(Character *ch, int *anims)
{
    NESTED(F_REMAP_IN, cpp_serpent_anim_remap_in(ch, anims));
    rg_check c;
    ck_begin(&c, F_REMAP_IN);
    rg_snap_save(&snap);
    rs_serpent_anim_remap_in(ch, anims);
    ck_mid(&c);
    cpp_serpent_anim_remap_in(ch, anims);
    ck_end(&c);
}

void serpent_anim_remap_out(Character *ch, int *anims)
{
    NESTED(F_REMAP_OUT, cpp_serpent_anim_remap_out(ch, anims));
    rg_check c;
    ck_begin(&c, F_REMAP_OUT);
    rg_snap_add(&snap, "anims", anims, sizeof(loco_blend_set));
    rg_snap_save(&snap);
    rs_serpent_anim_remap_out(ch, anims);
    ck_mid(&c);
    cpp_serpent_anim_remap_out(ch, anims);
    ck_end(&c);
}

// The ai_state's flags and serpent_part_busy (serpent_part_index is this module's: nested, the C++).
void ai_state::serpent_ai_idle()
{
    NESTED(F_AI_IDLE, cpp_ai(this)->cpp_serpent_ai_idle());
    rg_check c;
    ck_begin(&c, F_AI_IDLE);
    rg_snap_add(&snap, "ai_state", this, sizeof(ai_state));
    rg_snap_save(&snap);
    rs_serpent_ai_idle(this);
    ck_mid(&c);
    cpp_ai(this)->cpp_serpent_ai_idle();
    ck_end(&c);
}

float serpent_target_weight(int species)
{
    NESTED(F_TARGET_WEIGHT, cpp_serpent_target_weight(species));
    rg_check c;
    ck_begin(&c, F_TARGET_WEIGHT);
    rg_snap_save(&snap);
    float r = rs_serpent_target_weight(species);
    ck_mid(&c);
    float k = cpp_serpent_target_weight(species);
    rg_ck_f(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// rand_weighted_index draws one frand (the rand state).
int serpent_pick_target(boss_target *list, int count)
{
    NESTED(F_PICK_TARGET, cpp_serpent_pick_target(list, count));
    rg_check c;
    ck_begin(&c, F_PICK_TARGET);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    int r = rs_serpent_pick_target(list, count);
    ck_mid(&c);
    int k = cpp_serpent_pick_target(list, count);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

bool serpent_part_is_asleep(boss_target *list, int i)
{
    NESTED(F_IS_ASLEEP, cpp_serpent_part_is_asleep(list, i));
    rg_check c;
    ck_begin(&c, F_IS_ASLEEP);
    rg_snap_save(&snap);
    bool r = rs_serpent_part_is_asleep(list, i);
    ck_mid(&c);
    bool k = cpp_serpent_part_is_asleep(list, i);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

bool serpent_part_is_busy(boss_target *list, bool asleep, int i)
{
    NESTED(F_IS_BUSY, cpp_serpent_part_is_busy(list, asleep, i));
    rg_check c;
    ck_begin(&c, F_IS_BUSY);
    rg_snap_save(&snap);
    bool r = rs_serpent_part_is_busy(list, asleep, i);
    ck_mid(&c);
    bool k = cpp_serpent_part_is_busy(list, asleep, i);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

bool serpent_part_is_busy_or_asleep(boss_target *list, int i)
{
    NESTED(F_IS_BUSY_OR_ASLEEP, cpp_serpent_part_is_busy_or_asleep(list, i));
    rg_check c;
    ck_begin(&c, F_IS_BUSY_OR_ASLEEP);
    rg_snap_save(&snap);
    bool r = rs_serpent_part_is_busy_or_asleep(list, i);
    ck_mid(&c);
    bool k = cpp_serpent_part_is_busy_or_asleep(list, i);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// The two timers: frand() through the rand state, the timer in `serpent`.
void serpent_timer_a_set_random(int lo, int hi)
{
    NESTED(F_TIMER_A, cpp_serpent_timer_a_set_random(lo, hi));
    rg_check c;
    ck_begin(&c, F_TIMER_A);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    rs_serpent_timer_a_set_random(lo, hi);
    ck_mid(&c);
    cpp_serpent_timer_a_set_random(lo, hi);
    ck_end(&c);
}

void serpent_timer_b_set_random(int lo, int hi)
{
    NESTED(F_TIMER_B, cpp_serpent_timer_b_set_random(lo, hi));
    rg_check c;
    ck_begin(&c, F_TIMER_B);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    rs_serpent_timer_b_set_random(lo, hi);
    ck_mid(&c);
    cpp_serpent_timer_b_set_random(lo, hi);
    ck_end(&c);
}

// The target record's flags (status_time_left, is_mode, distance_between_edges read; normalize_safe on a local).
void serpent_evaluate_target(Character *boss, boss_target *t)
{
    NESTED(F_EVALUATE_TARGET, cpp_serpent_evaluate_target(boss, t));
    rg_check c;
    ck_begin(&c, F_EVALUATE_TARGET);
    rg_snap_add(&snap, "*t", t, sizeof *t);
    rg_snap_save(&snap);
    rs_serpent_evaluate_target(boss, t);
    ck_mid(&c);
    cpp_serpent_evaluate_target(boss, t);
    ck_end(&c);
}

// random_direction (the rand state), pf_find_nearest_navigable_point (the graph read, a local written), the part
// points and two timers in `serpent`.
bool ai_state::serpent_place_parts()
{
    NESTED(F_PLACE_PARTS, cpp_ai(this)->cpp_serpent_place_parts());
    rg_check c;
    ck_begin(&c, F_PLACE_PARTS);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    bool r = rs_serpent_place_parts(this);
    ck_mid(&c);
    bool k = cpp_ai(this)->cpp_serpent_place_parts();
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// The instance's alpha byte (character_is_serpent_part and is_mode read).
void serpent_part_update_alpha(Character *ch)
{
    NESTED(F_UPDATE_ALPHA, cpp_serpent_part_update_alpha(ch));
    rg_check c;
    ck_begin(&c, F_UPDATE_ALPHA);
    rg_snap_add(&snap, "alpha", &ch->instance->_unkb4, 1);
    rg_snap_save(&snap);
    rs_serpent_part_update_alpha(ch);
    ck_mid(&c);
    cpp_serpent_part_update_alpha(ch);
    ck_end(&c);
}

int serpent_part_index(Character *ch)
{
    NESTED(F_PART_INDEX, cpp_serpent_part_index(ch));
    rg_check c;
    ck_begin(&c, F_PART_INDEX);
    rg_snap_save(&snap);
    int r = rs_serpent_part_index(ch);
    ck_mid(&c);
    int k = cpp_serpent_part_index(ch);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

void serpent_script_hook(Character *ch)
{
    NESTED(F_SCRIPT_HOOK, cpp_serpent_script_hook(ch));
    rg_check c;
    ck_begin(&c, F_SCRIPT_HOOK);
    rg_snap_save(&snap);
    rs_serpent_script_hook(ch);
    ck_mid(&c);
    cpp_serpent_script_hook(ch);
    ck_end(&c);
}

void serpent_dismount(Character *ch)
{
    NESTED(F_DISMOUNT, cpp_serpent_dismount(ch));
    rg_check c;
    ck_begin(&c, F_DISMOUNT);
    Character *mount = ch->get_mount();
    rg_snap_add(&snap, "rider", ch, sizeof(Character));
    if (mount && mount != ch)
        rg_snap_add(&snap, "mount", mount, sizeof(Character));
    rg_snap_save(&snap);
    rs_serpent_dismount(ch);
    ck_mid(&c);
    cpp_serpent_dismount(ch);
    ck_end(&c);
}

// The serpent's stand slots (charinfo_find_anim reads).
void serpent_set_cutscene_walk_anim()
{
    NESTED(F_CUTSCENE_WALK, cpp_serpent_set_cutscene_walk_anim());
    rg_check c;
    ck_begin(&c, F_CUTSCENE_WALK);
    Character *rider = living_from_handle(serpent_handle);
    if (rider)
        rg_snap_add(&snap, "rider", rider, sizeof(Character));
    rg_snap_save(&snap);
    rs_serpent_set_cutscene_walk_anim();
    ck_mid(&c);
    cpp_serpent_set_cutscene_walk_anim();
    ck_end(&c);
}

bool serpent_move_in_range(Character *boss, Character *target)
{
    NESTED(F_MOVE_IN_RANGE, cpp_serpent_move_in_range(boss, target));
    rg_check c;
    ck_begin(&c, F_MOVE_IN_RANGE);
    rg_snap_save(&snap);
    bool r = rs_serpent_move_in_range(boss, target);
    ck_mid(&c);
    bool k = cpp_serpent_move_in_range(boss, target);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

#endif // RUST_SERPENT_CHECK

#endif // RUST_SERPENT_RETIRED
#endif // RUST_SERPENT
