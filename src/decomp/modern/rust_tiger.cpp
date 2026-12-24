// The Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/tiger.md, 2026-12-14): the glue of the module tiger
// (game/unnamed_tiger_0x499e50.cpp, the Tiger Rider) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_TIGER. Not original code.
//
// --rust (RUST_TIGER): each of the unit's 50 public names forwards to the Rust export rs_<name>
// (src/rust/pathfinding/src/tiger.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not called.
// The Rust's call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_TIGER_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 23 trace-only functions run the C++ only: they change AI modes (ai_state::set_mode releases the handle-slot
//     pool's slot, writes the mount's AI and the combat target), find paths (the path-node pool), play moves, run
//     the melee update and the attack slots, cast the roar, play sounds, create / equip / free items, change the mount
//     or the animation instance, or take console input. Their test is the frame-by-frame state trace of the --rust
//     build against the plain build (docs/future/repeatable-runs.md) and tools/rust-tiger-difftest.mjs.
//   - the 27 check-mode functions run both sides. Only the outermost entry compares (the depth guard sends nested
//     calls straight to the C++ body, counted as C++ calls). One outermost call: the state the function can write is
//     saved (always the fight state `tiger`, tiger_mount, tiger_wander_misses; per function the character(s), the
//     out-parameter, the blend set, the rand state, the pathfinding geometry unit's globals), the Rust runs, its state
//     is kept and the saved state written back, the C++ runs and its state stays, then return values and state are
//     compared bytewise. Differences go to experimental.log ("rust tiger: <name> differs ..."; the first 10 per
//     function, then every 1000th).
//   Calls out of the unit made by the check-mode functions, run twice: living_list / get_mount / get_rider /
//   living_from_handle (read only), charinfo_find_anim / charinfo_find_move / find_move (read only), GameTimer
//   elapsed (read) and SetTimeout / SetRandomTimeout (the timer in `tiger`; the random one draws rand),
//   distance_between_edges (read only), move_trigger_mark (the character's trigger latches), random_direction /
//   frand / frand_range / rand (the rand state), pf_point_is_navigable (the geometry unit's scratch globals, saved),
//   and three other modules' compared functions, which compare themselves inside our snapshot and restore what they
//   change: ai_think's ai_score_target (writes only its query, on the caller's stack), combat's living_combat::is_busy
//   (reads), pfgeom's pf_point_is_navigable.
#ifdef RUST_TIGER
#ifndef RUST_TIGER_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/tiger.rs, the public names tools/retire-aliases/tiger.txt

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/tiger_rust.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/spells/spells.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/ix.h"
#include "vsdk/ca/character.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/level_info.h"
#include "summoner/player/player.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_CMD_STAGE, F_CMD_UNLINK, F_CMD_COMBAT, F_FIND_RIDER, F_CMD_SOLO, F_CUR_MOVE_INDEX, F_RIDE_STAND_ANIMS,
    F_STAGE1_ANIMS, F_STAGE2_ANIMS, F_SET_FLINCH, F_EQUIP_WEAPON, F_SWAP_WEAPON, F_SETUP_ANIMS, F_RIDE_ANIMS,
    F_CHECK_STAGE, F_PICK_WANDER_POINT, F_WANDER_START, F_INIT_MOVE_TABLE, F_LOAD_ANIMS, F_RESET_B58, F_RESET_B50,
    F_RESET_B54, F_RESET_MOVE_STATE, F_CACHE_MOVE_B8, F_BOSS_LOAD, F_UNLOAD, F_SEAT_RIDER, F_AI_IDLE, F_THREAT_FIND,
    F_PICK_TARGET, F_CHOOSE_ATTACK, F_PATH_TO_TARGET, F_COMBAT_UPDATE, F_APPROACH_TARGET, F_WANDER_UPDATE,
    F_REPOSITION_UPDATE, F_AI_FRAME, F_REMAP_IN, F_REMAP_OUT, F_STAGE_MOVE_UPDATE, F_FOOT_ANIMS, F_BOSS_DISMOUNT,
    F_DISMOUNT, F_SCRIPT_HOOK, F_MOVE_DONE_HOOK, F_MOVE_IN_RANGE, F_ATTACK_RANGE, F_RESTORE_RIDE_ANIMS, F_MOVE_TRIGGER,
    F_SET_SOLO, F_COUNT
};
static_assert(F_COUNT == RS_TG_FUNCS, "rust_tiger: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "cmd_tiger_stage", "cmd_tiger_unlink", "cmd_tiger_combat", "tiger_find_rider", "cmd_tiger_solo",
    "tiger_current_move_index", "tiger_set_ride_stand_anims", "tiger_set_stage1_anims", "tiger_set_stage2_anims",
    "tiger_rider_set_flinch", "tiger_equip_weapon", "tiger_swap_weapon", "tiger_setup_anims", "tiger_set_ride_anims",
    "tiger_check_stage", "tiger_pick_wander_point", "tiger_wander_start", "tiger_init_move_table", "tiger_load_anims",
    "tiger_reset_b58", "tiger_reset_b50", "tiger_reset_b54", "tiger_reset_move_state", "tiger_cache_move_b8",
    "tiger_boss_load", "tiger_unload", "tiger_seat_rider", "tiger_ai_idle", "tiger_threat_find", "tiger_pick_target",
    "tiger_choose_attack", "tiger_path_to_target", "tiger_combat_update", "tiger_approach_target",
    "tiger_wander_update", "tiger_reposition_update", "tiger_ai_frame", "tiger_anim_remap_in", "tiger_anim_remap_out",
    "tiger_stage_move_update", "tiger_set_foot_anims", "boss_dismount", "tiger_dismount", "tiger_script_hook",
    "tiger_move_done_hook", "tiger_move_in_range", "tiger_get_attack_range", "tiger_restore_ride_anims",
    "tiger_move_trigger", "tiger_set_solo",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 0, 1, 0, 1, 1, 1, 1, 1,   // cmd_stage .. set_flinch
    0, 0, 0, 0, 0, 1, 0, 1, 1, 1,   // equip_weapon .. reset_b58
    1, 1, 1, 1, 0, 0, 0, 0, 1, 1,   // reset_b50 .. pick_target
    1, 0, 0, 0, 0, 0, 0, 1, 1, 0,   // choose_attack .. stage_move_update
    0, 1, 1, 1, 1, 1, 1, 1, 1, 0,   // set_foot_anims .. set_solo
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_TIGER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_tg_process_command(int types) { process_command(types); }
void rs_cb_tg_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
Character *rs_cb_tg_living_from_handle(int h) { return living_from_handle(h); }
Character *rs_cb_tg_get_mount(Character *c) { return c->get_mount(); }
Character *rs_cb_tg_get_rider(Character *c) { return c->get_rider(); }
void rs_cb_tg_rider_unlink_mount(Character *c) { rider_unlink_mount(c); }
bool rs_cb_tg_boss_ensure_mount(Character *c) { return boss_ensure_mount(c); }
void rs_cb_tg_boss_release_mount(Character *c) { boss_release_mount(c); }
int rs_cb_tg_item_type_find(const char *name) { return item_type_find(name); }
item_info *rs_cb_tg_item_create_weapon(int type) { return item_create_weapon(type); }
void rs_cb_tg_character_equip_item(item_info **old1, item_info **old2, Character *c, int slot, item_info *item)
{
    character_equip_item(old1, old2, c, slot, item);
}
void rs_cb_tg_item_free(item_info *item) { item_free(item); }
void rs_cb_tg_clear_state_anims(Character *c) { c->instance->clear_state_anims(); }
void rs_cb_tg_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }
void rs_cb_tg_update_locomotion_anim(Character *c) { c->update_locomotion_anim(); }
int rs_cb_tg_charinfo_find_anim(char_info *info, const char *name) { return charinfo_find_anim(info, name); }
move_info *rs_cb_tg_charinfo_find_move(char_info *info, int category, int id, bool loaded_only)
{
    return charinfo_find_move(info, category, id, loaded_only);
}
int rs_cb_tg_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
bool rs_cb_tg_move_finished(Character *c, int move) { return c->move_finished(move); }
void rs_cb_tg_random_direction(vector3 *v) { v->random_direction(); }
void rs_cb_tg_normalize_safe(vector3 *v) { v->normalize_safe(); }
float rs_cb_tg_normalize_safe_length(vector3 *v) { return v->normalize_safe_length(); }
void rs_cb_tg_normalize(vector3 *v) { v->normalize(); }
float rs_cb_tg_frand() { return frand(); }
float rs_cb_tg_frand_range(float lo, float hi) { return frand_range(lo, hi); }
int rs_cb_tg_rand() { return rand(); }
bool rs_cb_tg_pf_point_is_navigable(const vector3 *pos, int size, int layer) { return pf_point_is_navigable(pos, size, layer); }
ai_path *rs_cb_tg_ai_path_find_new(ai_state *s, vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias)
{
    return s->path_find_new(from, from_layer, to, to_layer, size, cost_bias);
}
int rs_cb_tg_ai_set_mode(ai_state *s, int mode, int sub) { return s->set_mode(mode, sub); }
void rs_cb_tg_ai_go_idle(ai_state *s) { s->go_idle(); }
void rs_cb_tg_ai_go_mount_idle(ai_state *s) { s->go_mount_idle(); }
bool rs_cb_tg_ai_follow_path(ai_state *s, float speed) { return s->follow_path(speed); }
void rs_cb_tg_ai_enter_combat(ai_state *s) { s->enter_combat(); }
bool rs_cb_tg_ai_combat_approach(ai_state *s, Character *t) { return s->combat_approach(t); }
void rs_cb_tg_ai_combat_melee_attack(ai_state *s, Character *t) { s->combat_melee_attack(t); }
void rs_cb_tg_ai_combat_close_in(ai_state *s, Character *t) { s->combat_close_in(t); }
void rs_cb_tg_ai_combat_ranged_attack(ai_state *s, Character *t) { s->combat_ranged_attack(t); }
void rs_cb_tg_ai_claim_attack_slot(ai_state *s, Character *self, Character *attacker, int ms, int slot)
{
    s->claim_attack_slot(self, attacker, ms, slot);
}
void rs_cb_tg_ai_alert_guards_of_target(ai_state *s, Character *attacker) { s->alert_guards_of_target(attacker); }
bool rs_cb_tg_ai_turn_towards(ai_state *s, vector3 *point, bool boss_rate) { return s->turn_towards(point, boss_rate); }
void rs_cb_tg_ai_score_target(ai_target_query *q, bool boss_list) { ai_score_target(q, boss_list); }
move_info *rs_cb_tg_find_move(Character *c, int category, int id) { return c->find_move(category, id); }
void rs_cb_tg_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
void rs_cb_tg_timer_set_random(GameTimer *t, int lo, int hi) { t->SetRandomTimeout(lo, hi); }
void rs_cb_tg_timer_invalidate(GameTimer *t) { t->invalidate(); }
bool rs_cb_tg_timer_valid(GameTimer *t) { return t->valid(); }
bool rs_cb_tg_timer_elapsed(GameTimer *t) { return t->elapsed(); }
int rs_cb_tg_timer_remaining(GameTimer *t) { return t->GetRemainingTime(); }
int rs_cb_tg_timer_elapsed_time(GameTimer *t) { return t->GetElapsedTime(); }
void rs_cb_tg_boss_rider_random_sound(vector3 *pos) { boss_rider_random_sound(pos); }
void rs_cb_tg_get_set_time(Character *c, float *t, bool set) { c->instance->get_set_time(t, set); }
int rs_cb_tg_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }
void rs_cb_tg_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient,
                                   vector3 *out_pos)
{
    c->instance->get_bone_world_transform(bone, inst_orient, inst_pos, out_orient, out_pos);
}
#endif
const char *rs_cb_tg_level_filename() { return level_filename; }
#ifndef RUST_TIGER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *rs_cb_tg_get_current_move(Character *c) { return c->get_current_move(); }
#endif
bool rs_cb_tg_combat_is_busy(Character *c) { return c->combat.is_busy(); }
bool rs_cb_tg_combat_update(Character *c, int move_id) { return c->combat.update(move_id); }
void rs_cb_tg_get_hit_by_spell(Character *c, int spell, int source) { c->get_hit_by_spell(spell, source, NULL, NULL, 0, NULL, 0.0f, false); }
#ifndef RUST_TIGER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float rs_cb_tg_ix_point_linesegment(const vector3 *p, const vector3 *a, const vector3 *b, vector3 *closest)
{
    return ix_point_linesegment(p, a, b, closest);
}
float rs_cb_tg_distance_between_edges(Character *c, Character *other, bool flat, int point)
{
    return c->distance_between_edges(other, flat, point);
}
int rs_cb_tg_play_move(Character *c, int move, float speed, bool keep, bool clear_actions, bool held)
{
    return c->play_move(move, speed, keep, clear_actions, held);
}
int rs_cb_tg_move_trigger_fired(Character *c, int trigger, bool latch) { return c->move_trigger_fired(trigger, latch); }
float rs_cb_tg_move_progress(Character *c, int anim) { return c->move_progress(anim); }
void rs_cb_tg_move_trigger_mark(Character *c, int trigger) { c->move_trigger_mark(trigger); }
void rs_cb_tg_process_anim(Character *c, float frametime) { c->process_anim(frametime); }
void rs_cb_tg_find_ground(Character *c) { c->find_ground(); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "tiger", F_COUNT, fn_names, rs_tiger_counters, fn_checked);

#ifdef RUST_TIGER_CHECK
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
static void report(const char *when)
{
    // The event slot after the functions (src/rust/notes/tiger.md, "Undefined behaviour"): counted by the Rust side.
    char extra[120];
    snprintf(extra, sizeof extra, "; events: pick_target group over 5 members %llu", rs_tiger_counters[RS_TG_EV_GROUP_OVER_5]);
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_tiger_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        if (check_build)
            exp_log("rust tiger: check mode (--rust-check): the Tiger Rider unit's %d check-mode functions run the Rust "
                    "and the C++ (the C++ result is used); its %d trace-only functions run the C++ alone", count_checked(),
                    F_COUNT - count_checked());
        else
            exp_log("rust tiger: --rust: the Tiger Rider unit's %d functions run in Rust", F_COUNT);
        break;
    case 2:
        report("5 s");
        break;
    }
}
#else
void rust_tiger_frame() {}
#endif // FIXED_BUILD

void rust_tiger_level_loaded() {}

static ai_state_tg_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_tg_cpp, s); }

#ifndef RUST_TIGER_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void cmd_tiger_stage() { rs_cmd_tiger_stage(); }
void cmd_tiger_unlink() { rs_cmd_tiger_unlink(); }
void cmd_tiger_combat() { rs_cmd_tiger_combat(); }
Character *tiger_find_rider() { return rs_tiger_find_rider(); }
void cmd_tiger_solo() { rs_cmd_tiger_solo(); }
int tiger_current_move_index() { return rs_tiger_current_move_index(); }
void tiger_set_ride_stand_anims(Character *c) { rs_tiger_set_ride_stand_anims(c); }
void tiger_set_stage1_anims(Character *c) { rs_tiger_set_stage1_anims(c); }
void tiger_set_stage2_anims(Character *c) { rs_tiger_set_stage2_anims(c); }
void tiger_rider_set_flinch(move_info *moves) { rs_tiger_rider_set_flinch(moves); }
void tiger_equip_weapon(Character *c, bool on_foot) { rs_tiger_equip_weapon(c, on_foot); }
void tiger_swap_weapon(Character *c) { rs_tiger_swap_weapon(c); }
void tiger_setup_anims(Character *c) { rs_tiger_setup_anims(c); }
void tiger_set_ride_anims(Character *c) { rs_tiger_set_ride_anims(c); }
void ai_state::tiger_check_stage() { rs_tiger_check_stage(this); }
bool tiger_pick_wander_point(Character *self, Character *target, int tries, float rmin, float rmax, float dot_min,
                             float dot_max, float min_dist)
{
    return rs_tiger_pick_wander_point(self, target, tries, rmin, rmax, dot_min, dot_max, min_dist);
}
bool ai_state::tiger_wander_start(int target_handle) { return rs_tiger_wander_start(this, target_handle); }
void tiger_init_move_table() { rs_tiger_init_move_table(); }
void tiger_load_anims(Character *c) { rs_tiger_load_anims(c); }
void tiger_reset_b58() { rs_tiger_reset_b58(); }
void tiger_reset_b50() { rs_tiger_reset_b50(); }
void tiger_reset_b54() { rs_tiger_reset_b54(); }
void tiger_reset_move_state() { rs_tiger_reset_move_state(); }
void tiger_cache_move_b8(Character *c) { rs_tiger_cache_move_b8(c); }
void ai_state::tiger_boss_load() { rs_tiger_boss_load(this); }
void tiger_unload() { rs_tiger_unload(); }
bool ai_state::tiger_seat_rider() { return rs_tiger_seat_rider(this); }
void ai_state::tiger_ai_idle() { rs_tiger_ai_idle(this); }
int tiger_threat_find(int handle) { return rs_tiger_threat_find(handle); }
int tiger_pick_target(Character *boss) { return rs_tiger_pick_target(boss); }
int ai_state::tiger_choose_attack() { return rs_tiger_choose_attack(this); }
ai_path *tiger_path_to_target(Character *self, Character *t) { return rs_tiger_path_to_target(self, t); }
void ai_state::tiger_combat_update(Character *t) { rs_tiger_combat_update(this, t); }
void ai_state::tiger_approach_target(Character *t) { rs_tiger_approach_target(this, t); }
void ai_state::tiger_wander_update() { rs_tiger_wander_update(this); }
void ai_state::tiger_reposition_update(Character *t) { rs_tiger_reposition_update(this, t); }
void ai_state::tiger_ai_frame() { rs_tiger_ai_frame(this); }
void tiger_anim_remap_in(Character *c, int *anims) { rs_tiger_anim_remap_in(c, anims); }
void tiger_anim_remap_out(Character *c, int *anims) { rs_tiger_anim_remap_out(c, anims); }
bool ai_state::tiger_stage_move_update() { return rs_tiger_stage_move_update(this); }
void tiger_set_foot_anims(Character *c) { rs_tiger_set_foot_anims(c); }
void boss_dismount(Character *c) { rs_boss_dismount(c); }
void tiger_dismount(Character *c) { rs_tiger_dismount(c); }
void tiger_script_hook(Character *c) { rs_tiger_script_hook(c); }
void tiger_move_done_hook(Character *c) { rs_tiger_move_done_hook(c); }
int tiger_move_in_range(Character *boss, Character *target) { return rs_tiger_move_in_range(boss, target); }
bool tiger_get_attack_range(Character *c, float *out) { return rs_tiger_get_attack_range(c, out); }
void tiger_restore_ride_anims(Character *rider) { rs_tiger_restore_ride_anims(rider); }
bool tiger_move_trigger(Character *c) { return rs_tiger_move_trigger(c); }
void tiger_set_solo(Character *rider) { rs_tiger_set_solo(rider); }

#else // RUST_TIGER_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

// Starts an outermost comparison: the state every check-mode function may write (the fight state, tiger_mount,
// tiger_wander_misses); the caller adds its characters, out-parameters or the rand state, then calls rg_snap_save.
static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, tiger);
    RG_SNAP_VAR(&snap, tiger_mount);
    RG_SNAP_VAR(&snap, tiger_wander_misses);
}
// The pathfinding geometry unit's globals, which pf_point_is_navigable writes (as ghost_rider's glue).
static void add_pfgeom_state()
{
    RG_SNAP_VAR(&snap, seg2d_denom); RG_SNAP_VAR(&snap, seg2d_cross); RG_SNAP_VAR(&snap, seg2d_param);
    RG_SNAP_VAR(&snap, pf_cur_layer); RG_SNAP_VAR(&snap, pf_cur_size); RG_SNAP_VAR(&snap, pf_cur_graph);
    RG_SNAP_VAR(&snap, pf_grid_cell_results); RG_SNAP_VAR(&snap, pf_grid_cell_count);
}
static void add_char(const char *name, Character *ch)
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
unsigned long long rust_tiger_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

void cmd_tiger_stage() { TRACE_ONLY(F_CMD_STAGE, cpp_cmd_tiger_stage()); }
void cmd_tiger_unlink() { TRACE_ONLY(F_CMD_UNLINK, cpp_cmd_tiger_unlink()); }
void cmd_tiger_combat() { TRACE_ONLY(F_CMD_COMBAT, cpp_cmd_tiger_combat()); }
void cmd_tiger_solo() { TRACE_ONLY(F_CMD_SOLO, cpp_cmd_tiger_solo()); }
// Items (create, equip, free), the mount (boss_ensure_mount can create one, boss_release_mount), the instance's
// animation lists.
void tiger_equip_weapon(Character *c, bool on_foot) { TRACE_ONLY(F_EQUIP_WEAPON, cpp_tiger_equip_weapon(c, on_foot)); }
void tiger_swap_weapon(Character *c) { TRACE_ONLY(F_SWAP_WEAPON, cpp_tiger_swap_weapon(c)); }
void tiger_setup_anims(Character *c) { TRACE_ONLY(F_SETUP_ANIMS, cpp_tiger_setup_anims(c)); }
void tiger_set_ride_anims(Character *c) { TRACE_ONLY(F_RIDE_ANIMS, cpp_tiger_set_ride_anims(c)); }
void ai_state::tiger_check_stage() { TRACE_ONLY(F_CHECK_STAGE, cpp_ai(this)->cpp_tiger_check_stage()); }
// path_find_new writes the path-node pool and the AI's path; set_mode the handle slots, the mount's AI.
bool ai_state::tiger_wander_start(int target_handle) { TRACE_ONLY(F_WANDER_START, cpp_ai(this)->cpp_tiger_wander_start(target_handle)); }
void ai_state::tiger_boss_load() { TRACE_ONLY(F_BOSS_LOAD, cpp_ai(this)->cpp_tiger_boss_load()); }
void tiger_unload() { TRACE_ONLY(F_UNLOAD, cpp_tiger_unload()); }   // item_free (a second run would free twice)
bool ai_state::tiger_seat_rider() { TRACE_ONLY(F_SEAT_RIDER, cpp_ai(this)->cpp_tiger_seat_rider()); }   // a sound
void ai_state::tiger_ai_idle() { TRACE_ONLY(F_AI_IDLE, cpp_ai(this)->cpp_tiger_ai_idle()); }   // enter_combat
ai_path *tiger_path_to_target(Character *self, Character *t) { TRACE_ONLY(F_PATH_TO_TARGET, cpp_tiger_path_to_target(self, t)); }
// The roar (get_hit_by_spell), living_combat::update, the attack slots, set_mode, follow_path, turn_towards.
void ai_state::tiger_combat_update(Character *t) { TRACE_ONLY(F_COMBAT_UPDATE, cpp_ai(this)->cpp_tiger_combat_update(t)); }
void ai_state::tiger_approach_target(Character *t) { TRACE_ONLY(F_APPROACH_TARGET, cpp_ai(this)->cpp_tiger_approach_target(t)); }
void ai_state::tiger_wander_update() { TRACE_ONLY(F_WANDER_UPDATE, cpp_ai(this)->cpp_tiger_wander_update()); }
void ai_state::tiger_reposition_update(Character *t) { TRACE_ONLY(F_REPOSITION_UPDATE, cpp_ai(this)->cpp_tiger_reposition_update(t)); }
void ai_state::tiger_ai_frame() { TRACE_ONLY(F_AI_FRAME, cpp_ai(this)->cpp_tiger_ai_frame()); }
bool ai_state::tiger_stage_move_update() { TRACE_ONLY(F_STAGE_MOVE_UPDATE, cpp_ai(this)->cpp_tiger_stage_move_update()); }   // play_move
void tiger_set_foot_anims(Character *c) { TRACE_ONLY(F_FOOT_ANIMS, cpp_tiger_set_foot_anims(c)); }
void tiger_set_solo(Character *rider) { TRACE_ONLY(F_SET_SOLO, cpp_tiger_set_solo(rider)); }

// ---- The check-mode functions ---------------------------------------------------------------------------------------

// A compared function of no argument state beyond `tiger` (the common snapshot): one line each.
#define CHECK_VOID(F, rs_call, cpp_call)                                                                                   \
    do {                                                                                                                   \
        NESTED(F, cpp_call);                                                                                               \
        rg_check c;                                                                                                        \
        ck_begin(&c, F);                                                                                                   \
        rg_snap_save(&snap);                                                                                               \
        rs_call;                                                                                                           \
        ck_mid(&c);                                                                                                        \
        cpp_call;                                                                                                          \
        ck_end(&c);                                                                                                        \
    } while (0)

Character *tiger_find_rider()
{
    NESTED(F_FIND_RIDER, cpp_tiger_find_rider());
    rg_check c;
    ck_begin(&c, F_FIND_RIDER);
    rg_snap_save(&snap);
    Character *r = rs_tiger_find_rider();
    ck_mid(&c);
    Character *k = cpp_tiger_find_rider();
    rg_ck_p(&c, "result", r, k);
    ck_end(&c);
    return k;
}

int tiger_current_move_index()
{
    NESTED(F_CUR_MOVE_INDEX, cpp_tiger_current_move_index());
    rg_check c;
    ck_begin(&c, F_CUR_MOVE_INDEX);
    rg_snap_save(&snap);
    int r = rs_tiger_current_move_index();
    ck_mid(&c);
    int k = cpp_tiger_current_move_index();
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// The animation-set writers: the character's slots.
static void check_char_fn(int f, Character *ch, void (*rs)(Character *), void (*cpp)(Character *))
{
    rg_check c;
    ck_begin(&c, f);
    add_char("c", ch);
    rg_snap_save(&snap);
    rs(ch);
    ck_mid(&c);
    cpp(ch);
    ck_end(&c);
}
void tiger_set_ride_stand_anims(Character *ch)
{
    NESTED(F_RIDE_STAND_ANIMS, cpp_tiger_set_ride_stand_anims(ch));
    check_char_fn(F_RIDE_STAND_ANIMS, ch, rs_tiger_set_ride_stand_anims, cpp_tiger_set_ride_stand_anims);
}
void tiger_set_stage1_anims(Character *ch)
{
    NESTED(F_STAGE1_ANIMS, cpp_tiger_set_stage1_anims(ch));
    check_char_fn(F_STAGE1_ANIMS, ch, rs_tiger_set_stage1_anims, cpp_tiger_set_stage1_anims);
}
void tiger_set_stage2_anims(Character *ch)
{
    NESTED(F_STAGE2_ANIMS, cpp_tiger_set_stage2_anims(ch));
    check_char_fn(F_STAGE2_ANIMS, ch, rs_tiger_set_stage2_anims, cpp_tiger_set_stage2_anims);
}
// rider_unlink_mount written out: the rider and the mount.
static void check_dismount(int f, Character *ch, void (*rs)(Character *), void (*cpp)(Character *))
{
    rg_check c;
    ck_begin(&c, f);
    Character *mount = ch->get_mount();
    add_char("rider", ch);
    if (mount != ch)
        add_char("mount", mount);
    rg_snap_save(&snap);
    rs(ch);
    ck_mid(&c);
    cpp(ch);
    ck_end(&c);
}
void boss_dismount(Character *ch)
{
    NESTED(F_BOSS_DISMOUNT, cpp_boss_dismount(ch));
    check_dismount(F_BOSS_DISMOUNT, ch, rs_boss_dismount, cpp_boss_dismount);
}
void tiger_dismount(Character *ch)
{
    NESTED(F_DISMOUNT, cpp_tiger_dismount(ch));
    check_dismount(F_DISMOUNT, ch, rs_tiger_dismount, cpp_tiger_dismount);
}
void tiger_script_hook(Character *ch)
{
    NESTED(F_SCRIPT_HOOK, cpp_tiger_script_hook(ch));
    check_char_fn(F_SCRIPT_HOOK, ch, rs_tiger_script_hook, cpp_tiger_script_hook);
}
// Writes `tiger` only (the spear count, weapon_ready).
void tiger_move_done_hook(Character *ch)
{
    CHECK_VOID(F_MOVE_DONE_HOOK, rs_tiger_move_done_hook(ch), cpp_tiger_move_done_hook(ch));
}
// The rider's ready slots and one attachment slot (4 - spear uses left: inside the Character for 0..4 uses; the game
// keeps 0..4, Inferred in tiger.md).
void tiger_restore_ride_anims(Character *rider)
{
    NESTED(F_RESTORE_RIDE_ANIMS, cpp_tiger_restore_ride_anims(rider));
    check_char_fn(F_RESTORE_RIDE_ANIMS, rider, rs_tiger_restore_ride_anims, cpp_tiger_restore_ride_anims);
}

// Writes the flinch slots of `tiger` (the stage index from the $Action is not bounded: a well-formed table keeps it in
// 0..2, which `tiger` covers).
void tiger_rider_set_flinch(move_info *moves)
{
    CHECK_VOID(F_SET_FLINCH, rs_tiger_rider_set_flinch(moves), cpp_tiger_rider_set_flinch(moves));
}

// The wander point (in `tiger`): random_direction, frand_range (rand), pf_point_is_navigable (the geometry globals).
bool tiger_pick_wander_point(Character *self, Character *target, int tries, float rmin, float rmax, float dot_min,
                             float dot_max, float min_dist)
{
    NESTED(F_PICK_WANDER_POINT, cpp_tiger_pick_wander_point(self, target, tries, rmin, rmax, dot_min, dot_max, min_dist));
    rg_check c;
    ck_begin(&c, F_PICK_WANDER_POINT);
    add_pfgeom_state();
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    bool r = rs_tiger_pick_wander_point(self, target, tries, rmin, rmax, dot_min, dot_max, min_dist);
    ck_mid(&c);
    bool k = cpp_tiger_pick_wander_point(self, target, tries, rmin, rmax, dot_min, dot_max, min_dist);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

void tiger_init_move_table()
{
    CHECK_VOID(F_INIT_MOVE_TABLE, rs_tiger_init_move_table(), cpp_tiger_init_move_table());
}
void tiger_load_anims(Character *ch)
{
    CHECK_VOID(F_LOAD_ANIMS, rs_tiger_load_anims(ch), cpp_tiger_load_anims(ch));
}
void tiger_reset_b58()
{
    CHECK_VOID(F_RESET_B58, rs_tiger_reset_b58(), cpp_tiger_reset_b58());
}
void tiger_reset_b50()
{
    CHECK_VOID(F_RESET_B50, rs_tiger_reset_b50(), cpp_tiger_reset_b50());
}
void tiger_reset_b54()
{
    CHECK_VOID(F_RESET_B54, rs_tiger_reset_b54(), cpp_tiger_reset_b54());
}
void tiger_reset_move_state()
{
    CHECK_VOID(F_RESET_MOVE_STATE, rs_tiger_reset_move_state(), cpp_tiger_reset_move_state());
}
// find_move reads the char_info's move lists.
void tiger_cache_move_b8(Character *ch)
{
    CHECK_VOID(F_CACHE_MOVE_B8, rs_tiger_cache_move_b8(ch), cpp_tiger_cache_move_b8(ch));
}

int tiger_threat_find(int handle)
{
    NESTED(F_THREAT_FIND, cpp_tiger_threat_find(handle));
    rg_check c;
    ck_begin(&c, F_THREAT_FIND);
    rg_snap_save(&snap);
    int r = rs_tiger_threat_find(handle);
    ck_mid(&c);
    int k = cpp_tiger_threat_find(handle);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// One frand; ai_score_target (ai_think's) writes only its query; the threat timers are read.
int tiger_pick_target(Character *boss)
{
    NESTED(F_PICK_TARGET, cpp_tiger_pick_target(boss));
    rg_check c;
    ck_begin(&c, F_PICK_TARGET);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    int r = rs_tiger_pick_target(boss);
    ck_mid(&c);
    int k = cpp_tiger_pick_target(boss);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// Writes `tiger` (the move, the target, the target timer), the owner's combat state; draws rand (frand, rand,
// SetRandomTimeout, tiger_pick_target's frand). combat.is_busy is the combat module's compared getter.
int ai_state::tiger_choose_attack()
{
    NESTED(F_CHOOSE_ATTACK, cpp_ai(this)->cpp_tiger_choose_attack());
    rg_check c;
    ck_begin(&c, F_CHOOSE_ATTACK);
    add_char("owner", owner);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    int r = rs_tiger_choose_attack(this);
    ck_mid(&c);
    int k = cpp_ai(this)->cpp_tiger_choose_attack();
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

void tiger_anim_remap_in(Character *ch, int *anims)
{
    CHECK_VOID(F_REMAP_IN, rs_tiger_anim_remap_in(ch, anims), cpp_tiger_anim_remap_in(ch, anims));
}

void tiger_anim_remap_out(Character *ch, int *anims)
{
    NESTED(F_REMAP_OUT, cpp_tiger_anim_remap_out(ch, anims));
    rg_check c;
    ck_begin(&c, F_REMAP_OUT);
    rg_snap_add(&snap, "anims", anims, sizeof(loco_blend_set));
    rg_snap_save(&snap);
    rs_tiger_anim_remap_out(ch, anims);
    ck_mid(&c);
    cpp_tiger_anim_remap_out(ch, anims);
    ck_end(&c);
}

// distance_between_edges reads (point -1: no bone transform).
int tiger_move_in_range(Character *boss, Character *target)
{
    NESTED(F_MOVE_IN_RANGE, cpp_tiger_move_in_range(boss, target));
    rg_check c;
    ck_begin(&c, F_MOVE_IN_RANGE);
    rg_snap_save(&snap);
    int r = rs_tiger_move_in_range(boss, target);
    ck_mid(&c);
    int k = cpp_tiger_move_in_range(boss, target);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

bool tiger_get_attack_range(Character *ch, float *out)
{
    NESTED(F_ATTACK_RANGE, cpp_tiger_get_attack_range(ch, out));
    rg_check c;
    ck_begin(&c, F_ATTACK_RANGE);
    rg_snap_add(&snap, "*out", out, sizeof *out);
    rg_snap_save(&snap);
    bool r = rs_tiger_get_attack_range(ch, out);
    ck_mid(&c);
    bool k = cpp_tiger_get_attack_range(ch, out);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// move_trigger_mark writes the character's trigger latches.
bool tiger_move_trigger(Character *ch)
{
    NESTED(F_MOVE_TRIGGER, cpp_tiger_move_trigger(ch));
    rg_check c;
    ck_begin(&c, F_MOVE_TRIGGER);
    add_char("c", ch);
    rg_snap_save(&snap);
    bool r = rs_tiger_move_trigger(ch);
    ck_mid(&c);
    bool k = cpp_tiger_move_trigger(ch);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

#endif // RUST_TIGER_CHECK

#endif // RUST_TIGER_RETIRED
#endif // RUST_TIGER
