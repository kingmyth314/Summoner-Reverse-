// The Rust port, round 1 (docs/future/rust-port.md, src/rust/notes/ghost_rider.md, 2026-12-13): the glue of the module
// ghost_rider (game/unnamed_ghost_rider_0x4b9e70.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_GHOST_RIDER. Not original code.
//
// --rust (RUST_GHOST_RIDER): each of the unit's 39 public names forwards to the Rust export rs_<name>
// (src/rust/pathfinding/src/ghost_rider.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not
// called. The Rust's call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
/// --rust-check (RUST_GHOST_RIDER_CHECK as well):
//   - the 21 trace-only functions run the C++ only (they spawn, cast, play sounds, change modes or animation sets, or
//     find paths: running them twice would change the game). Their test is the frame-by-frame state trace of the
//     --rust build against the plain build (docs/future/repeatable-runs.md).
//   - the 18 check-mode functions run both sides. Only the outermost entry compares (a depth counter sends nested
//     calls straight to the C++ body, counted as C++ calls). One outermost call: the state the function can write
//     is saved (always the fight state `ghost`, the nine move pointers, ghost_mount, ghost_loaded; per function the
//     out-parameter, the characters or combat records it writes, the geometry unit's globals, the rand state), the
//     Rust runs, its state is kept and the saved state written back, the C++ runs and its state stays, then return
//     values and state are compared bytewise. Differences go to experimental.log ("rust ghost_rider: <name> differs
//     ..."; the first 10 per function, then every 1000th).
//   Calls out of the unit made by the check-mode functions and run twice: living_from_handle, get_mount, get_rider,
//   has_status, vector3::normalize_safe_length (pure), character_instance::get_bone_world_transform (its bone cache
//   is keyed by the frame, so the second call reads what the first wrote), lobj_raycast (writes only the ray, the
//   hit and two .bss words nothing reads).
//
// The rand state (since 2026-12-13, the shared accessor of modern/repro_rand.h through engine/rust/rust_glue.h): the
// five functions that draw random numbers and write nothing the snapshot misses are compared with the rand state
// saved and written back like the rest (the two timers, ghost_choose_attack, ghost_choose_move_target,
// ghost_attack_test); ghost_wander_start stays trace-only (path_find_new). Until then all six were trace-only.
#ifdef RUST_GHOST_RIDER
#ifndef RUST_GHOST_RIDER_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/ghost_rider.rs, the public names the rows of tools/link-build.mjs

#include <string.h>
#include <stdio.h>
#include <stdarg.h>
#include <stdlib.h>
#include "engine/rust/ghost_rider_rust.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/spells/spells.h"
#include "engine/s3d/s3d.h"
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
    F_CMD_STAGE, F_CMD_UNLINK, F_CMD_COMBAT, F_FIND_RIDER, F_CMD_SOLO, F_FLOOR_BELOW, F_BOSS_LOAD, F_TIMER_SET_RANDOM,
    F_STAGE1_ANIMS, F_ANIMS_UNMOUNTED, F_SETUP_ANIMS, F_INIT_MOVE_PTRS, F_UNLOAD, F_SCRIPT_HOOK, F_SEAT_RIDER, F_AI_IDLE,
    F_WANDER_UPDATE, F_WANDER_START, F_CHOOSE_ATTACK, F_TIMER2_SET_RANDOM, F_UPDATE_ATTACK_POINTS, F_CHOOSE_MOVE_TARGET,
    F_AI_FRAME, F_UPDATE_STAGE, F_REMAP_IN, F_REMAP_OUT, F_FOOT_ANIMS, F_DISMOUNT, F_RIDE_ANIMS, F_CAST_SPECIAL,
    F_FIRE_ATTACK, F_TARGET_FLAGS, F_IS_OWN_MOVE, F_ATTACK_TEST, F_IN_ATTACK_CONE, F_RESOLVE_HIT, F_REVIVE_MINIONS,
    F_SET_SOLO, F_MINIONS_DEACTIVATE, F_COUNT
};
static_assert(F_COUNT == RS_GR_COUNTERS, "rust_ghost_rider: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "cmd_ghost_stage", "cmd_ghost_unlink", "cmd_ghost_combat", "ghost_find_rider", "cmd_ghost_solo",
    "ghost_find_floor_below", "ghost_rider_boss_load", "ghost_timer_set_random", "ghost_set_stage1_anims",
    "ghost_setup_anims_unmounted", "ghost_setup_anims", "ghost_init_move_ptrs", "ghost_unload", "ghost_script_hook",
    "ghost_seat_rider", "ghost_ai_idle", "ghost_wander_update", "ghost_wander_start", "ghost_choose_attack",
    "ghost_timer2_set_random", "ghost_update_attack_points", "ghost_choose_move_target", "ghost_ai_frame",
    "ghost_update_stage", "ghost_anim_remap_in", "ghost_anim_remap_out", "ghost_set_foot_anims", "ghost_dismount",
    "ghost_set_ride_anims", "ghost_cast_special", "ghost_fire_attack", "ghost_target_flags", "ghost_is_own_move",
    "ghost_attack_test", "ghost_point_in_attack_cone", "ghost_resolve_hit", "ghost_revive_minions", "ghost_set_solo",
    "ghost_minions_deactivate",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check). Since 2026-12-13 also compared:
// ghost_timer_set_random, ghost_choose_attack, ghost_timer2_set_random, ghost_choose_move_target, ghost_attack_test.
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 0, 1, 0, 1, 0, 1, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 1,
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_GHOST_RIDER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *rs_cb_gr_living_from_handle(int h) { return living_from_handle(h); }
Character *rs_cb_gr_obj_from_handle(int h) { return (Character *)obj_from_handle(h); }
Character *rs_cb_gr_get_mount(Character *c) { return c->get_mount(); }
Character *rs_cb_gr_get_rider(Character *c) { return c->get_rider(); }
bool rs_cb_gr_has_status(Character *c, int id) { return c->has_status(id); }
void *rs_cb_gr_get_current_move(Character *c) { return c->get_current_move(); }
#endif
bool rs_cb_gr_combat_is_busy(Character *c) { return c->combat.is_busy(); }
#ifndef RUST_GHOST_RIDER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_gr_set_ai_active(Character *c, int on) { c->set_ai_active(on); }
int rs_cb_gr_perform_spell_cast(Character *c, int spell, bool arg) { return c->perform_spell_cast(spell, arg); }
void rs_cb_gr_process_anim(Character *c, float frametime) { c->process_anim(frametime); }
void rs_cb_gr_find_ground(Character *c) { c->find_ground(); }
void rs_cb_gr_update_locomotion_anim(Character *c) { c->update_locomotion_anim(); }
int rs_cb_gr_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
void rs_cb_gr_clear_state_anims(Character *c) { c->instance->clear_state_anims(); }
void rs_cb_gr_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }
void rs_cb_gr_get_set_time(Character *c, float *t, bool set) { c->instance->get_set_time(t, set); }
int rs_cb_gr_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }
void rs_cb_gr_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient,
                                   vector3 *out_pos)
{
    c->instance->get_bone_world_transform(bone, inst_orient, inst_pos, out_orient, out_pos);
}
float rs_cb_gr_normalize_safe_length(vector3 *v) { return v->normalize_safe_length(); }
void rs_cb_gr_random_direction(vector3 *v) { v->random_direction(); }
float rs_cb_gr_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
float rs_cb_gr_frand() { return frand(); }
float rs_cb_gr_frand_range(float lo, float hi) { return frand_range(lo, hi); }
int rs_cb_gr_charinfo_find_anim(char_info *info, const char *name) { return charinfo_find_anim(info, name); }
int rs_cb_gr_charinfo_find_by_species(int species) { return charinfo_find_by_species(species); }
const char *rs_cb_gr_offense_point_name(int i) { return offense_point_name(i); }
bool rs_cb_gr_boss_ensure_mount(Character *c) { return boss_ensure_mount(c); }
void rs_cb_gr_boss_release_mount(Character *c) { boss_release_mount(c); }
void rs_cb_gr_boss_rider_random_sound(vector3 *pos) { boss_rider_random_sound(pos); }
void rs_cb_gr_boss_ai_parse_table(const char *name, int stages, boss_attack (*table)[BOSS_MAX_OFFENSE_POINTS], int n)
{
    boss_ai_parse_table(name, stages, table, n);
}
int rs_cb_gr_boss_target_list_build(Character *boss, boss_target *list, boss_threat *table) { return boss_target_list_build(boss, list, table); }
int rs_cb_gr_boss_target_list_pick(boss_target *list, int count, boss_threat *table, int cur, bool exclude_cur, unsigned int mask)
{
    return boss_target_list_pick(list, count, table, cur, exclude_cur, mask);
}
void rs_cb_gr_boss_resurrect_full(Character *c) { boss_resurrect_full(c); }
void rs_cb_gr_rider_unlink_mount(Character *c) { rider_unlink_mount(c); }
Character *rs_cb_gr_living_entity_create(int type, int info, const vector3 *pos, const matrix *orient, bool a, int layer,
                                         int level, int unused, bool placed)
{
    return living_entity_create(type, info, pos, orient, a, layer, level, unused, placed);
}
item_info *rs_cb_gr_item_create_weapon(int type) { return item_create_weapon(type); }
void rs_cb_gr_character_equip_item(item_info **old1, item_info **old2, Character *c, int slot, item_info *item)
{
    character_equip_item(old1, old2, c, slot, item);
}
void rs_cb_gr_item_free(item_info *item) { item_free(item); }
#endif
const char *rs_cb_gr_level_filename() { return level_filename; }
#ifndef RUST_GHOST_RIDER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_gr_spell_cast_execute(Character *caster, int spell, int target, vector3 *pos, int layer, int a, int source_type, int b)
{
    spell_cast_execute(caster, spell, target, pos, layer, a, source_type, b);
}
#endif
bool rs_cb_gr_test_defense(Character *c, Character *t) { return living_combat_test_defense(&c->combat, &t->combat); }
bool rs_cb_gr_resolve_hit_vs(Character *c, Character *t) { return living_combat_resolve_hit_vs(&c->combat, &t->combat); }
#ifndef RUST_GHOST_RIDER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_gr_pf_point_is_navigable(const vector3 *pos, int size, int layer) { return pf_point_is_navigable(pos, size, layer); }
#endif
layer_lobj_list *rs_cb_gr_layer_ground(int layer) { return level_layer_ground[layer]; }
int rs_cb_gr_layer_list_count(layer_lobj_list *list) { return list->count; }
int rs_cb_gr_layer_list_index(layer_lobj_list *list, int i) { return list->indices[i]; }
int rs_cb_gr_num_lobjs() { return num_lobjs; }
int rs_cb_gr_lobj_layer_n(int i, int n) { return lobjs[i].get_layer_n(n); }
#ifndef RUST_GHOST_RIDER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_gr_lobj_raycast(int index, lobj_ray *ray, lobj_hit *hit, bool clear) { lobj_raycast(index, ray, hit, clear); }
void rs_cb_gr_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
void rs_cb_gr_timer_set_random(GameTimer *t, int min_ms, int max_ms) { t->SetRandomTimeout(min_ms, max_ms); }
void rs_cb_gr_timer_invalidate(GameTimer *t) { t->invalidate(); }
bool rs_cb_gr_timer_elapsed(GameTimer *t) { return t->elapsed(); }
void rs_cb_gr_ai_enter_combat(ai_state *s) { s->enter_combat(); }
int rs_cb_gr_ai_set_mode(ai_state *s, int mode, int sub) { return s->set_mode(mode, sub); }
bool rs_cb_gr_ai_follow_path(ai_state *s, float speed) { return s->follow_path(speed); }
void rs_cb_gr_ai_go_idle(ai_state *s) { s->go_idle(); }
bool rs_cb_gr_ai_combat_approach(ai_state *s, Character *t) { return s->combat_approach(t); }
void rs_cb_gr_ai_combat_melee_attack(ai_state *s, Character *t) { s->combat_melee_attack(t); }
void rs_cb_gr_ai_combat_close_in(ai_state *s, Character *t) { s->combat_close_in(t); }
void rs_cb_gr_ai_combat_ranged_attack(ai_state *s, Character *t) { s->combat_ranged_attack(t); }
int rs_cb_gr_ai_count_attackers(ai_state *s) { return s->count_attackers(); }
ai_path *rs_cb_gr_ai_path_find_new(ai_state *s, vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias)
{
    return s->path_find_new(from, from_layer, to, to_layer, size, cost_bias);
}
void rs_cb_gr_process_command(int types) { process_command(types); }
void rs_cb_gr_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "ghost_rider", F_COUNT, fn_names, rs_ghost_rider_counters, fn_checked);

static int count_checked()
{
    int k = 0;
    for (int f = 0; f < F_COUNT; f++)
        k += fn_checked[f];
    return k;
}

#ifdef FIXED_BUILD
// The counters since the start: totals, every function as "name rust calls/C++ calls/differences" (zeros too, with
// t = trace-only, c = check mode), then the functions nobody called, by side (in check mode the trace-only functions
// have no Rust side: only their C++ count says anything).
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void rust_ghost_rider_report(const char *when)
{
#ifdef RUST_GHOST_RIDER_CHECK
    rg_report(&M, &report_fmt, true, when, NULL);
#else
    rg_report(&M, &report_fmt, false, when, NULL);
#endif
}
static void rust_ghost_rider_atexit() { rust_ghost_rider_report("at exit"); }

void rust_ghost_rider_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_ghost_rider_atexit)) {
    case 1:
#ifdef RUST_GHOST_RIDER_CHECK
        exp_log("rust ghost_rider: check mode (--rust-check): the Ghost Rider unit's %d check-mode functions run the Rust and "
                "the C++ (the C++ result is used); its %d trace-only functions run the C++ alone", count_checked(),
                F_COUNT - count_checked());
#else
        exp_log("rust ghost_rider: --rust: the Ghost Rider unit's 39 functions run in Rust");
#endif
        break;
    case 2:
        rust_ghost_rider_report("5 s");
        break;
    }
}
#else
void rust_ghost_rider_frame() {}
#endif // FIXED_BUILD

void rust_ghost_rider_level_loaded() {}

#if defined(RUST_GHOST_RIDER_RETIRED)
// Round 7 (2026-12-16; src/rust/notes/retire.md): link-build --retire ghost_rider links the 39 public names straight
// to their Rust exports (lld's /alternatename, one per name, from the RETIRE table of tools/link-build.mjs), so no C++
// forwarder is compiled; the unit's C++ bodies are compiled out, and there is no check build. What stays here: the
// shims above (the Rust's calls into the C++ game) and the counters' report.
#else
static ai_state_gr_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_gr_cpp, s); }
#endif

#if defined(RUST_GHOST_RIDER_RETIRED)
#elif !defined(RUST_GHOST_RIDER_CHECK)

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void cmd_ghost_stage() { rs_cmd_ghost_stage(); }
void cmd_ghost_unlink() { rs_cmd_ghost_unlink(); }
void cmd_ghost_combat() { rs_cmd_ghost_combat(); }
Character *ghost_find_rider() { return rs_ghost_find_rider(); }
void cmd_ghost_solo() { rs_cmd_ghost_solo(); }
void ghost_find_floor_below(Character *unused, int layer, vector3 *pos) { rs_ghost_find_floor_below(unused, layer, pos); }
void ai_state::ghost_rider_boss_load() { rs_ghost_rider_boss_load(this); }
void ghost_timer_set_random(int min_ms, int max_ms) { rs_ghost_timer_set_random(min_ms, max_ms); }
void ghost_set_stage1_anims(Character *c) { rs_ghost_set_stage1_anims(c); }
void ghost_setup_anims_unmounted(Character *c) { rs_ghost_setup_anims_unmounted(c); }
void ghost_setup_anims(Character *c) { rs_ghost_setup_anims(c); }
void ghost_init_move_ptrs() { rs_ghost_init_move_ptrs(); }
void ghost_unload() { rs_ghost_unload(); }
void ghost_script_hook(Character *c) { rs_ghost_script_hook(c); }
bool ai_state::ghost_seat_rider() { return rs_ghost_seat_rider(this); }
void ai_state::ghost_ai_idle() { rs_ghost_ai_idle(this); }
void ai_state::ghost_wander_update() { rs_ghost_wander_update(this); }
bool ai_state::ghost_wander_start() { return rs_ghost_wander_start(this); }
int ai_state::ghost_choose_attack() { return rs_ghost_choose_attack(this); }
void ghost_timer2_set_random(int min_ms, int max_ms) { rs_ghost_timer2_set_random(min_ms, max_ms); }
void ghost_update_attack_points(Character *c) { rs_ghost_update_attack_points(c); }
void ghost_choose_move_target(Character *boss) { rs_ghost_choose_move_target(boss); }
void ai_state::ghost_ai_frame() { rs_ghost_ai_frame(this); }
void ai_state::ghost_update_stage() { rs_ghost_update_stage(this); }
void ghost_anim_remap_in(Character *c, int *anims) { rs_ghost_anim_remap_in(c, anims); }
void ghost_anim_remap_out(Character *c, int *anims) { rs_ghost_anim_remap_out(c, anims); }
void ghost_set_foot_anims(Character *c) { rs_ghost_set_foot_anims(c); }
void ghost_dismount(Character *c) { rs_ghost_dismount(c); }
void ghost_set_ride_anims(Character *c) { rs_ghost_set_ride_anims(c); }
bool ghost_cast_special(Character *c, int anim) { return rs_ghost_cast_special(c, anim); }
void ghost_fire_attack(Character *boss, Character *target) { rs_ghost_fire_attack(boss, target); }
void ghost_target_flags(Character *boss, boss_target *t) { rs_ghost_target_flags(boss, t); }
int ghost_is_own_move(Character *c) { return rs_ghost_is_own_move(c); }
bool ghost_attack_test(Character *c) { return rs_ghost_attack_test(c); }
bool ghost_point_in_attack_cone(Character *c, boss_attack *move) { return rs_ghost_point_in_attack_cone(c, move); }
void ghost_resolve_hit(Character *c) { rs_ghost_resolve_hit(c); }
void ghost_revive_minions() { rs_ghost_revive_minions(); }
void ghost_set_solo(Character *rider) { rs_ghost_set_solo(rider); }
void ghost_minions_deactivate() { rs_ghost_minions_deactivate(); }

#else // RUST_GHOST_RIDER_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

// Starts an outermost comparison: the state every check-mode function may write (the fight state `ghost`, the nine
// move pointers, ghost_mount, ghost_loaded); the caller adds its out-parameter, characters or the rand state, then
// calls ck_save.
static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, ghost);
    RG_SNAP_VAR(&snap, ghost_move_1_0); RG_SNAP_VAR(&snap, ghost_move_1_1); RG_SNAP_VAR(&snap, ghost_move_1_2);
    RG_SNAP_VAR(&snap, ghost_move_2_0); RG_SNAP_VAR(&snap, ghost_move_2_1); RG_SNAP_VAR(&snap, ghost_move_2_2);
    RG_SNAP_VAR(&snap, ghost_move_3_0); RG_SNAP_VAR(&snap, ghost_move_3_1); RG_SNAP_VAR(&snap, ghost_move_3_2);
    RG_SNAP_VAR(&snap, ghost_mount);
    RG_SNAP_VAR(&snap, ghost_loaded);
}
// The pathfinding geometry unit's globals, which pf_point_is_navigable writes (pf_select_graph's current graph, and
// the geometry tests' scratch values). Both sides call it; without this the Rust side's last call would be the state
// the C++ side starts from.
static void add_pfgeom_state()
{
    RG_SNAP_VAR(&snap, seg2d_denom); RG_SNAP_VAR(&snap, seg2d_cross); RG_SNAP_VAR(&snap, seg2d_param);
    RG_SNAP_VAR(&snap, pf_cur_layer); RG_SNAP_VAR(&snap, pf_cur_size); RG_SNAP_VAR(&snap, pf_cur_graph);
    RG_SNAP_VAR(&snap, pf_grid_cell_results); RG_SNAP_VAR(&snap, pf_grid_cell_count);
}
static void ck_save() { rg_snap_save(&snap); }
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
unsigned long long rust_ghost_rider_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)
#define ck_i rg_ck_i
#define ck_p rg_ck_p

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

void cmd_ghost_stage() { TRACE_ONLY(F_CMD_STAGE, cpp_cmd_ghost_stage()); }
void cmd_ghost_unlink() { TRACE_ONLY(F_CMD_UNLINK, cpp_cmd_ghost_unlink()); }
void cmd_ghost_combat() { TRACE_ONLY(F_CMD_COMBAT, cpp_cmd_ghost_combat()); }
void cmd_ghost_solo() { TRACE_ONLY(F_CMD_SOLO, cpp_cmd_ghost_solo()); }
void ai_state::ghost_rider_boss_load() { TRACE_ONLY(F_BOSS_LOAD, cpp_ai(this)->cpp_ghost_rider_boss_load()); }
void ghost_set_stage1_anims(Character *c) { TRACE_ONLY(F_STAGE1_ANIMS, cpp_ghost_set_stage1_anims(c)); }
void ghost_setup_anims_unmounted(Character *c) { TRACE_ONLY(F_ANIMS_UNMOUNTED, cpp_ghost_setup_anims_unmounted(c)); }
void ghost_setup_anims(Character *c) { TRACE_ONLY(F_SETUP_ANIMS, cpp_ghost_setup_anims(c)); }
bool ai_state::ghost_seat_rider() { TRACE_ONLY(F_SEAT_RIDER, cpp_ai(this)->cpp_ghost_seat_rider()); }
void ai_state::ghost_ai_idle() { TRACE_ONLY(F_AI_IDLE, cpp_ai(this)->cpp_ghost_ai_idle()); }
void ai_state::ghost_wander_update() { TRACE_ONLY(F_WANDER_UPDATE, cpp_ai(this)->cpp_ghost_wander_update()); }
// path_find_new writes the path-node pool and the AI's path, and the mount's set_mode changes its AI: not covered.
bool ai_state::ghost_wander_start() { TRACE_ONLY(F_WANDER_START, cpp_ai(this)->cpp_ghost_wander_start()); }
void ai_state::ghost_ai_frame() { TRACE_ONLY(F_AI_FRAME, cpp_ai(this)->cpp_ghost_ai_frame()); }
void ai_state::ghost_update_stage() { TRACE_ONLY(F_UPDATE_STAGE, cpp_ai(this)->cpp_ghost_update_stage()); }
void ghost_set_foot_anims(Character *c) { TRACE_ONLY(F_FOOT_ANIMS, cpp_ghost_set_foot_anims(c)); }
void ghost_set_ride_anims(Character *c) { TRACE_ONLY(F_RIDE_ANIMS, cpp_ghost_set_ride_anims(c)); }
bool ghost_cast_special(Character *c, int anim) { TRACE_ONLY(F_CAST_SPECIAL, cpp_ghost_cast_special(c, anim)); }
void ghost_fire_attack(Character *boss, Character *target) { TRACE_ONLY(F_FIRE_ATTACK, cpp_ghost_fire_attack(boss, target)); }
void ghost_resolve_hit(Character *c) { TRACE_ONLY(F_RESOLVE_HIT, cpp_ghost_resolve_hit(c)); }
void ghost_revive_minions() { TRACE_ONLY(F_REVIVE_MINIONS, cpp_ghost_revive_minions()); }
void ghost_set_solo(Character *rider) { TRACE_ONLY(F_SET_SOLO, cpp_ghost_set_solo(rider)); }

// ---- The check-mode functions ---------------------------------------------------------------------------------------

Character *ghost_find_rider()
{
    NESTED(F_FIND_RIDER, cpp_ghost_find_rider());
    rg_check c;
    ck_begin(&c, F_FIND_RIDER);
    ck_save();
    Character *r = rs_ghost_find_rider();
    ck_mid(&c);
    Character *k = cpp_ghost_find_rider();
    ck_p(&c, "result", r, k);
    ck_end(&c);
    return k;
}

void ghost_find_floor_below(Character *unused, int layer, vector3 *pos)
{
    NESTED(F_FLOOR_BELOW, cpp_ghost_find_floor_below(unused, layer, pos));
    rg_check c;
    ck_begin(&c, F_FLOOR_BELOW);
    rg_snap_add(&snap, "*pos", pos, sizeof *pos);
    ck_save();
    rs_ghost_find_floor_below(unused, layer, pos);
    ck_mid(&c);
    cpp_ghost_find_floor_below(unused, layer, pos);
    ck_end(&c);
}

// The two timers: frand() through the rand state, the timer in `ghost` (SetTimeout writes only the timer; the
// ticker it reads is the frame's).
void ghost_timer_set_random(int min_ms, int max_ms)
{
    NESTED(F_TIMER_SET_RANDOM, cpp_ghost_timer_set_random(min_ms, max_ms));
    rg_check c;
    ck_begin(&c, F_TIMER_SET_RANDOM);
    rg_snap_rand(&snap);
    ck_save();
    rs_ghost_timer_set_random(min_ms, max_ms);
    ck_mid(&c);
    cpp_ghost_timer_set_random(min_ms, max_ms);
    ck_end(&c);
}

void ghost_timer2_set_random(int min_ms, int max_ms)
{
    NESTED(F_TIMER2_SET_RANDOM, cpp_ghost_timer2_set_random(min_ms, max_ms));
    rg_check c;
    ck_begin(&c, F_TIMER2_SET_RANDOM);
    rg_snap_rand(&snap);
    ck_save();
    rs_ghost_timer2_set_random(min_ms, max_ms);
    ck_mid(&c);
    cpp_ghost_timer2_set_random(min_ms, max_ms);
    ck_end(&c);
}

void ghost_init_move_ptrs()
{
    NESTED(F_INIT_MOVE_PTRS, cpp_ghost_init_move_ptrs());
    rg_check c;
    ck_begin(&c, F_INIT_MOVE_PTRS);
    ck_save();
    rs_ghost_init_move_ptrs();
    ck_mid(&c);
    cpp_ghost_init_move_ptrs();
    ck_end(&c);
}

void ghost_unload()
{
    NESTED(F_UNLOAD, cpp_ghost_unload());
    rg_check c;
    ck_begin(&c, F_UNLOAD);
    ck_save();
    rs_ghost_unload();
    ck_mid(&c);
    cpp_ghost_unload();
    ck_end(&c);
}

void ghost_script_hook(Character *ch)
{
    NESTED(F_SCRIPT_HOOK, cpp_ghost_script_hook(ch));
    rg_check c;
    ck_begin(&c, F_SCRIPT_HOOK);
    ck_save();
    rs_ghost_script_hook(ch);
    ck_mid(&c);
    cpp_ghost_script_hook(ch);
    ck_end(&c);
}

// The move choice. Writes `ghost` (the move, the target, the timers, the attack points, the summon), the owner's
// combat state (COMBAT_IDLE when idle but busy), the rand state (frand, SetRandomTimeout, boss_target_list_pick,
// the summon point), and through ghost_choose_move_target's pf_point_is_navigable the geometry unit's globals. The
// rest it reaches reads only (Observed in the code 2026-12-13: boss_target_list_build, ai_score_target, which writes
// its query; count_attackers, count_engaged_attackers; has_line_of_sight_to through lobj_raycast_draw_lists, which
// writes the caller's ray and hit, Inferred below lobj_raycast as in the camera's notes); combat.is_busy and
// attack_rating are the combat module's compared getters, which compare themselves and write nothing outside their
// records.
int ai_state::ghost_choose_attack()
{
    NESTED(F_CHOOSE_ATTACK, cpp_ai(this)->cpp_ghost_choose_attack());
    rg_check c;
    ck_begin(&c, F_CHOOSE_ATTACK);
    rg_snap_add(&snap, "owner", owner, sizeof(Character));
    add_pfgeom_state();
    rg_snap_rand(&snap);
    ck_save();
    int r = rs_ghost_choose_attack(this);
    ck_mid(&c);
    int k = cpp_ai(this)->cpp_ghost_choose_attack();
    ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

void ghost_update_attack_points(Character *ch)
{
    NESTED(F_UPDATE_ATTACK_POINTS, cpp_ghost_update_attack_points(ch));
    rg_check c;
    ck_begin(&c, F_UPDATE_ATTACK_POINTS);
    ck_save();
    rs_ghost_update_attack_points(ch);
    ck_mid(&c);
    cpp_ghost_update_attack_points(ch);
    ck_end(&c);
}

// The summon: writes `ghost` (the minion, the move, the summon point), the rand state (frand, frand_range,
// random_direction), the geometry unit's globals (pf_point_is_navigable); ghost_find_floor_below's ray writes only
// its locals and two .bss words nothing reads (see the top).
void ghost_choose_move_target(Character *boss)
{
    NESTED(F_CHOOSE_MOVE_TARGET, cpp_ghost_choose_move_target(boss));
    rg_check c;
    ck_begin(&c, F_CHOOSE_MOVE_TARGET);
    add_pfgeom_state();
    rg_snap_rand(&snap);
    ck_save();
    rs_ghost_choose_move_target(boss);
    ck_mid(&c);
    cpp_ghost_choose_move_target(boss);
    ck_end(&c);
}

void ghost_anim_remap_in(Character *ch, int *anims)
{
    NESTED(F_REMAP_IN, cpp_ghost_anim_remap_in(ch, anims));
    rg_check c;
    ck_begin(&c, F_REMAP_IN);
    ck_save();
    rs_ghost_anim_remap_in(ch, anims);
    ck_mid(&c);
    cpp_ghost_anim_remap_in(ch, anims);
    ck_end(&c);
}

void ghost_anim_remap_out(Character *ch, int *anims)
{
    NESTED(F_REMAP_OUT, cpp_ghost_anim_remap_out(ch, anims));
    rg_check c;
    ck_begin(&c, F_REMAP_OUT);
    rg_snap_add(&snap, "anims", anims, sizeof(loco_blend_set));
    ck_save();
    rs_ghost_anim_remap_out(ch, anims);
    ck_mid(&c);
    cpp_ghost_anim_remap_out(ch, anims);
    ck_end(&c);
}

void ghost_dismount(Character *ch)
{
    NESTED(F_DISMOUNT, cpp_ghost_dismount(ch));
    rg_check c;
    ck_begin(&c, F_DISMOUNT);
    Character *mount = ch->get_mount();
    rg_snap_add(&snap, "rider", ch, sizeof(Character));
    if (mount && mount != ch)
        rg_snap_add(&snap, "mount", mount, sizeof(Character));
    ck_save();
    rs_ghost_dismount(ch);
    ck_mid(&c);
    cpp_ghost_dismount(ch);
    ck_end(&c);
}

void ghost_target_flags(Character *boss, boss_target *t)
{
    NESTED(F_TARGET_FLAGS, cpp_ghost_target_flags(boss, t));
    rg_check c;
    ck_begin(&c, F_TARGET_FLAGS);
    rg_snap_add(&snap, "*t", t, sizeof *t);
    ck_save();
    rs_ghost_target_flags(boss, t);
    ck_mid(&c);
    cpp_ghost_target_flags(boss, t);
    ck_end(&c);
}

int ghost_is_own_move(Character *ch)
{
    NESTED(F_IS_OWN_MOVE, cpp_ghost_is_own_move(ch));
    rg_check c;
    ck_begin(&c, F_IS_OWN_MOVE);
    ck_save();
    int r = rs_ghost_is_own_move(ch);
    ck_mid(&c);
    int k = cpp_ghost_is_own_move(ch);
    ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// The hit test: writes ghost_num_hits / ghost_hits (in `ghost`) and, through living_combat_test_defense (the combat
// module's compared function: it writes the two records and their opponents' and draws rand), the combat records of
// the attacker, of each member of cur_character's AI group and of their opponents, and the rand state.
bool ghost_attack_test(Character *ch)
{
    NESTED(F_ATTACK_TEST, cpp_ghost_attack_test(ch));
    rg_check c;
    ck_begin(&c, F_ATTACK_TEST);
    rg_snap_add(&snap, "attacker.combat", &ch->combat, sizeof(living_combat));
    if (ch->combat.opponent)
        rg_snap_add(&snap, "attacker.combat.opponent", ch->combat.opponent, sizeof(living_combat));
    ai_group *group = cur_character ? cur_character->ai.group : NULL;
    for (int i = 0; group && i < group->count && i < 6; i++) {
        Character *t = living_from_handle(group->members[i]);
        if (!t)
            continue;
        rg_snap_add(&snap, "member.combat", &t->combat, sizeof(living_combat));
        if (t->combat.opponent)
            rg_snap_add(&snap, "member.combat.opponent", t->combat.opponent, sizeof(living_combat));
    }
    rg_snap_rand(&snap);
    ck_save();
    bool r = rs_ghost_attack_test(ch);
    ck_mid(&c);
    bool k = cpp_ghost_attack_test(ch);
    ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

bool ghost_point_in_attack_cone(Character *ch, boss_attack *move)
{
    NESTED(F_IN_ATTACK_CONE, cpp_ghost_point_in_attack_cone(ch, move));
    rg_check c;
    ck_begin(&c, F_IN_ATTACK_CONE);
    ck_save();
    bool r = rs_ghost_point_in_attack_cone(ch, move);
    ck_mid(&c);
    bool k = cpp_ghost_point_in_attack_cone(ch, move);
    ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

void ghost_minions_deactivate()
{
    NESTED(F_MINIONS_DEACTIVATE, cpp_ghost_minions_deactivate());
    rg_check c;
    ck_begin(&c, F_MINIONS_DEACTIVATE);
    // the six minions (jadetemple repeats the servants' handles: a character is saved once)
    static const char *const names[6] = { "undead[0]", "bone_mages[0]", "bone_servants[0]", "undead[1]", "bone_mages[1]",
                                          "bone_servants[1]" };
    for (int i = 0; i < 2; i++) {
        int h[3] = { ghost_undead[i], ghost_bone_mages[i], ghost_bone_servants[i] };
        for (int j = 0; j < 3; j++)
            rg_snap_add(&snap, names[i * 3 + j], living_from_handle(h[j]), sizeof(Character));
    }
    ck_save();
    rs_ghost_minions_deactivate();
    ck_mid(&c);
    cpp_ghost_minions_deactivate();
    ck_end(&c);
}

#endif // RUST_GHOST_RIDER_CHECK

#endif // RUST_GHOST_RIDER_RETIRED
#endif // RUST_GHOST_RIDER
