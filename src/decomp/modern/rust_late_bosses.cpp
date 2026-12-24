// The Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/late_bosses.md, 2026-12-15): the glue of the module
// late_bosses (the bosses Evil Urath, Luminar and Titus, game/unnamed_evil_urath_0x4c4170.cpp,
// unnamed_luminar_0x4c8d10.cpp, unnamed_titus_0x4c20e0.cpp) for tools/link-build.mjs --rust / --rust-check. Empty
// without RUST_LATE_BOSSES. Not original code.
//
// --rust (RUST_LATE_BOSSES): each of the units' 72 public names forwards to the Rust export rs_late_bosses_<name>
// (src/rust/pathfinding/src/late_bosses.rs); the C++ bodies, renamed cpp_<name> in the units, are linked but not
// called. The Rust's call counters (and four event counters of the original's out-of-range or unset reads) are logged
// every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_LATE_BOSSES_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 43 trace-only functions run the C++ only: they change AI modes (set_mode, go_idle, enter_combat, the path,
//     turn_towards), play moves, cast spells, start effects, deal damage or knock down, read the boss table
//     (boss_ai_parse_table), take console input, load or release a bitmap, walk the nav grid (pf_cells_along_segment
//     writes pf_grid_cell_results) or build target lists through other modules (boss_target_list_build). Their test
//     is the frame-by-frame state trace of the --rust build against the plain build (docs/future/repeatable-runs.md)
//     and tools/rust-late_bosses-difftest.mjs.
//   - the 29 check-mode functions run both sides. Only the outermost entry compares (the depth guard sends nested
//     calls straight to the C++ body, counted as C++ calls). One outermost call: the state the function can write is
//     saved (always its unit's globals: Evil Urath's 23, Luminar's 24, or `titus` and the eleven move pointers; per
//     function the owner, the boss_target, the out-parameters, the rand state), the Rust runs, its state is kept and
//     the saved state written back, the C++ runs and its state stays, then return values and state are compared
//     bytewise. Differences go to experimental.log ("rust late_bosses: <name> differs ..."; the first 10 per function,
//     then every 1000th).
//   - titus_check_stage is compared except in the call that goes idle (HP <= 0 in a cutscene, not yet hidden:
//     go_idle changes the AI); that call runs the C++ alone (counted as a C++ call).
//   Calls out of the units made by the check-mode functions, run twice: living_from_handle, navpoint_find,
//   get_max_stat, has_status, ai_state::is_mode / is_disabled_any / is_combat_e_or_sneak_attack,
//   move_trigger_time_left, Character::get_698 (read only); move_finished / get_current_move / move_playing (they
//   clear the character's cur_anim when its move has ended, living_entity.cpp 0x461450: that character is in the
//   snapshot; move_playing's out-parameter is a local),
//   GameTimer elapsed / valid / GetRemainingTime (read only), GameTimer SetTimeout / invalidate (the unit's timers,
//   inside the snapshot), frand / rand through the rand state (saved and restored), distance (the vector module),
//   get_bone_world_transform (the character_instance module; out-parameters inside the snapshot or locals),
//   pf_point_is_navigable / pf_find_nearest_navigable_point (the pathfinding module; writes only *out, inside the
//   snapshot). Other modules nested in a late_bosses comparison run under their own depth guards.
#ifdef RUST_LATE_BOSSES
#ifndef RUST_LATE_BOSSES_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/late_bosses.rs, the public names tools/retire-aliases/late_bosses.txt

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/late_bosses_rust.h"
#include "engine/effects/fx.h"
#include "engine/camera/camera.h"
#include "levelscripts/script_internal.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/ca/character.h"
#include "summoner/summoner.h"
#include "summoner/multi/multi.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    // Evil Urath
    F_CMD_URATH_COMBAT, F_URATH_LEAP_CHECK_PATH, F_URATH_PICK_TELEPORT_POINT, F_URATH_CAST_SPELL, F_URATH_FILTER_TARGET,
    F_LIST_FIND_B, F_URATH_LOAD_HOOK, F_URATH_UNLOAD, F_URATH_BOSS_LOAD, F_URATH_FIND_TELEPORTS, F_URATH_HOLD_HEIGHT,
    F_URATH_AI_IDLE, F_URATH_AI_FRAME, F_URATH_CHECK_STAGE, F_URATH_LEAP_START, F_URATH_LEAP_RISE, F_URATH_LEAP_TRAVEL,
    F_URATH_LEAP_LAND, F_URATH_SELECT_ACTION, F_URATH_SET_ATTACK_TIMER,
    // Luminar
    F_CMD_STAGE, F_LUM_BOSS_LOAD, F_LUM_FREE_BITMAP, F_LUM_FRAME_HOOK, F_LUM_SELECT_ACTION, F_LUM_AI_IDLE, F_LUM_AI_FRAME,
    F_LUM_CHOOSE_MELEE_MOVE, F_LUM_AI_MELEE, F_LUM_TRY_START_GRAB, F_LUM_GRAB_APPROACH, F_LUM_AI_GRAB, F_LUM_START_RELEASE,
    F_LUM_AI_RELEASE, F_LUM_TELEPORT_OUT, F_LUM_TELEPORT_IN, F_LUM_BEAM_MOVE_END, F_LUM_BEAM_START, F_LUM_BEAM_HIT,
    F_LUM_HOLD_ATTACK, F_LUM_CAN_SWITCH_TARGET, F_LUM_DELAY_NEXT_ATTACK, F_PREDICT_OWNER_POSITION,
    // Titus
    F_CMD_TITUS_STAGE, F_CMD_TITUS_COMBAT, F_TITUS_FILTER_TARGET, F_TITUS_ANY_WITHIN, F_TITUS_UPDATE_TURN_LOCK,
    F_TITUS_RESET_ATTACK_TIMERS, F_TITUS_RESET_STAGE_TIMERS, F_TITUS_STAGE1_RESET, F_TITUS_UNLOAD, F_TITUS_BOSS_LOAD,
    F_TITUS_INIT_MOVE_TABLES, F_TITUS_CHECK_STAGE, F_TITUS_END_ATTACK, F_TITUS_AI_FRAME, F_TITUS_SELECT_ACTION,
    F_TITUS_SET_ATTACK_TIMER, F_TITUS_UPDATE_OFFENSE_POINTS, F_TITUS_AI_IDLE, F_TITUS_GET_ATTACK_REACH,
    F_TITUS_KNOCK_DOWN_PARTY, F_TITUS_GET_ATTACK_KIND, F_TITUS_HOLD_ATTACK, F_TITUS_COLLECT_AREA_HITS,
    F_TITUS_APPLY_AREA_HITS, F_TITUS_AI_ROCK_ERUPT, F_TITUS_START_ROCK_ERUPT, F_TITUS_WAIT_ROCK_ERUPT_FX,
    F_TITUS_CAST_SPECIAL, F_TITUS_ROCK_ERUPT_DAMAGE,
    F_COUNT
};
static_assert(F_COUNT == RS_LB_FUNCTIONS, "rust_late_bosses: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "cmd_urath_combat", "evil_urath_leap_check_path", "evil_urath_pick_teleport_point", "evil_urath_cast_spell",
    "evil_urath_filter_target", "boss_target_list_find_b", "evil_urath_load_hook", "evil_urath_unload",
    "evil_urath_boss_load", "evil_urath_find_teleports", "evil_urath_hold_height", "evil_urath_ai_idle",
    "evil_urath_ai_frame", "evil_urath_check_stage", "evil_urath_ai_leap_start", "evil_urath_ai_leap_rise",
    "evil_urath_ai_leap_travel", "evil_urath_ai_leap_land", "evil_urath_ai_select_action", "evil_urath_set_attack_timer",
    "cmd_stage", "luminar_boss_load", "luminar_free_bitmap", "luminar_frame_hook", "luminar_ai_select_action",
    "luminar_ai_idle", "luminar_ai_frame", "luminar_choose_melee_move", "luminar_ai_melee", "luminar_try_start_grab",
    "luminar_ai_grab_approach", "luminar_ai_grab", "luminar_start_release", "luminar_ai_release", "luminar_teleport_out",
    "luminar_teleport_in", "luminar_ai_beam_move_end", "luminar_beam_start", "luminar_beam_hit", "luminar_hold_attack",
    "luminar_can_switch_target", "luminar_delay_next_attack", "predict_owner_position",
    "cmd_titus_stage", "cmd_titus_combat", "titus_filter_target", "titus_target_list_any_within",
    "titus_update_turn_lock", "titus_reset_attack_timers", "titus_reset_stage_timers", "titus_stage1_reset",
    "titus_unload", "titus_boss_load", "titus_init_move_tables", "titus_check_stage", "titus_end_attack",
    "titus_ai_frame", "titus_ai_select_action", "titus_set_attack_timer", "titus_update_offense_points",
    "titus_ai_idle", "titus_get_attack_reach", "titus_knock_down_party", "titus_get_attack_kind", "titus_hold_attack",
    "titus_collect_area_hits", "titus_apply_area_hits", "titus_ai_rock_erupt", "titus_start_rock_erupt",
    "titus_ai_wait_rock_erupt_fx", "titus_cast_special", "titus_rock_erupt_damage",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1,                          // Evil Urath (10 compared)
    0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1,                 // Luminar (5)
    0, 0, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 0, 0, 0, 1, 1, 0, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0,  // Titus (14)
};

// ---- The shims (the Rust's calls out of the units) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_LATE_BOSSES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *rs_late_bosses_cb_living_from_handle(int h) { return living_from_handle(h); }
void rs_late_bosses_cb_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
void rs_late_bosses_cb_process_command(int types) { process_command(types); }
float rs_late_bosses_cb_frand() { return frand(); }
int rs_late_bosses_cb_rand() { return rand(); }
void rs_late_bosses_cb_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
bool rs_late_bosses_cb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
int rs_late_bosses_cb_timer_remaining(GameTimer *t) { return t->GetRemainingTime(); }
int rs_late_bosses_cb_timer_elapsed_ms(GameTimer *t) { return t->GetElapsedTime(); }
bool rs_late_bosses_cb_timer_valid(GameTimer *t) { return t->valid(); }
void rs_late_bosses_cb_timer_invalidate(GameTimer *t) { t->invalidate(); }
void rs_late_bosses_cb_timer_reset(GameTimer *t) { t->reset(); }
int rs_late_bosses_cb_ai_set_mode(ai_state *s, int mode, int sub) { return s->set_mode(mode, sub); }
void rs_late_bosses_cb_ai_go_idle(ai_state *s) { s->go_idle(); }
void rs_late_bosses_cb_ai_enter_combat(ai_state *s) { s->enter_combat(); }
int rs_late_bosses_cb_ai_add_cast_at_target(ai_state *s, int spell, Character *target, int priority)
{
    return s->add_cast_at_target(spell, target, priority);
}
bool rs_late_bosses_cb_ai_turn_towards(ai_state *s, vector3 *point, bool boss_rate) { return s->turn_towards(point, boss_rate); }
void rs_late_bosses_cb_ai_combat_close_in(ai_state *s, Character *t) { s->combat_close_in(t); }
void rs_late_bosses_cb_ai_combat_melee_attack(ai_state *s, Character *t) { s->combat_melee_attack(t); }
bool rs_late_bosses_cb_ai_combat_approach(ai_state *s, Character *t) { return s->combat_approach(t); }
bool rs_late_bosses_cb_ai_combat_face_target(ai_state *s, Character *t) { return s->combat_face_target(t); }
void rs_late_bosses_cb_ai_claim_attack_slot(ai_state *s, Character *self, Character *attacker, int ms, int slot)
{
    s->claim_attack_slot(self, attacker, ms, slot);
}
void rs_late_bosses_cb_ai_alert_guards(ai_state *s, Character *attacker) { s->alert_guards_of_target(attacker); }
int rs_late_bosses_cb_ai_chase_target(ai_state *s, Character *t, float range) { return s->chase_target_until_in_range(t, range); }
void rs_late_bosses_cb_ai_offset_point_sideways(ai_state *s, const vector3 *pos, const vector3 *offset)
{
    s->offset_point_sideways(pos, offset);
}
bool rs_late_bosses_cb_ai_is_mode(ai_state *s, int mode, int sub) { return s->is_mode(mode, sub); }
bool rs_late_bosses_cb_ai_is_disabled_any(ai_state *s) { return s->is_disabled_any(); }
bool rs_late_bosses_cb_ai_is_combat_e_or_sneak_attack(ai_state *s) { return s->is_combat_e_or_sneak_attack(); }
bool rs_late_bosses_cb_ai_can_be_knocked_down(ai_state *s) { return s->can_be_knocked_down(); }
void rs_late_bosses_cb_ai_knock_down(ai_state *s, int ms) { s->knock_down(ms); }
void rs_late_bosses_cb_ai_path_free(ai_path *path) { ai_path_free(path); }
#endif
bool rs_late_bosses_cb_combat_is_busy(Character *c) { return c->combat.is_busy(); }
bool rs_late_bosses_cb_combat_update(Character *c, int move_id) { return c->combat.update(move_id); }
void rs_late_bosses_cb_combat_set_owner(Character *c, Character *o) { c->combat.set_owner(o); }
void rs_late_bosses_cb_combat_play_flinch(Character *c, int variant) { c->combat.play_flinch(variant); }
bool rs_late_bosses_cb_combat_test_defense(living_combat *a, living_combat *b) { return living_combat_test_defense(a, b); }
bool rs_late_bosses_cb_combat_resolve_hit_vs(living_combat *a, living_combat *b) { return living_combat_resolve_hit_vs(a, b); }
#ifndef RUST_LATE_BOSSES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_late_bosses_cb_has_status(Character *c, int status) { return c->has_status(status); }
void *rs_late_bosses_cb_get_current_move(Character *c) { return c->get_current_move(); }
move_info *rs_late_bosses_cb_find_move(Character *c, int category, int id) { return c->find_move(category, id); }
int rs_late_bosses_cb_play_move(Character *c, int move, float speed, bool keep, bool clear_actions, bool held)
{
    return c->play_move(move, speed, keep, clear_actions, held);
}
bool rs_late_bosses_cb_move_finished(Character *c, int move) { return c->move_finished(move); }
int rs_late_bosses_cb_move_trigger_fired(Character *c, int trigger, bool latch) { return c->move_trigger_fired(trigger, latch); }
bool rs_late_bosses_cb_move_playing(Character *c, int anim, float *t) { return c->move_playing(anim, t); }
float rs_late_bosses_cb_move_trigger_time_left(Character *c, int trigger) { return c->move_trigger_time_left(trigger); }
void rs_late_bosses_cb_set_6ac(Character *c, float v) { c->set_6ac(v); }
void rs_late_bosses_cb_find_ground(Character *c) { c->find_ground(); }
int rs_late_bosses_cb_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
float rs_late_bosses_cb_distance_between_edges(Character *c, Character *other, bool a, int b) { return c->distance_between_edges(other, a, b); }
bool rs_late_bosses_cb_add_hp(Character *c, float delta, int source, int a, bool from_net) { return c->add_hp(delta, source, a, from_net); }
void rs_late_bosses_cb_set_flag_2_4(Character *c, int v) { c->set_flag_2_4(v); }
void rs_late_bosses_cb_clear_flag_2_4(Character *c) { c->clear_flag_2_4(); }
void rs_late_bosses_cb_update_locomotion_anim(Character *c) { c->update_locomotion_anim(); }
float rs_late_bosses_cb_get_698(Character *c) { return c->get_698(); }
int rs_late_bosses_cb_perform_spell_cast(Character *c, int spell, bool arg) { return c->perform_spell_cast(spell, arg); }
float rs_late_bosses_cb_get_anim_elapsed(character_instance *inst, int anim) { return inst->get_anim_elapsed(anim); }
int rs_late_bosses_cb_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }
void rs_late_bosses_cb_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient,
                                            vector3 *out_pos)
{
    c->instance->get_bone_world_transform(bone, inst_orient, inst_pos, out_orient, out_pos);
}
void rs_late_bosses_cb_clear_state_anims(character_instance *inst) { inst->clear_state_anims(); }
void rs_late_bosses_cb_set_state_weight(character_instance *inst, int anim, float w) { inst->set_state_weight(anim, w); }
void rs_late_bosses_cb_ca_noop_2arg(character_instance *inst, int a, int b) { inst->ca_noop_2arg(a, b); }
void rs_late_bosses_cb_set_from_angles(matrix *m, float p, float b, float h) { m->set_from_angles(p, b, h); }
void rs_late_bosses_cb_set_from_forward(matrix *m, const vector3 *fwd) { m->set_from_forward(*fwd); }
void rs_late_bosses_cb_set_from_forward_up(matrix *m, const vector3 *fwd, const vector3 *up) { m->set_from_forward_up(*fwd, *up); }
void rs_late_bosses_cb_make_identity(matrix *m) { m->make_identity(); }
void rs_late_bosses_cb_v3_zero(vector3 *v) { v->zero(); }
void rs_late_bosses_cb_v3_normalize(vector3 *v) { v->normalize(); }
float rs_late_bosses_cb_v3_normalize_length(vector3 *v) { return v->normalize_length(); }
float rs_late_bosses_cb_v2_len(const vector2 *v) { return v->len(); }
float rs_late_bosses_cb_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
float rs_late_bosses_cb_distance_squared(const vector3 *a, const vector3 *b) { return distance_squared(a, b); }
bool rs_late_bosses_cb_pf_point_is_navigable(const vector3 *pos, int size, int layer) { return pf_point_is_navigable(pos, size, layer); }
bool rs_late_bosses_cb_pf_find_nearest_navigable_point(vector3 *pos, int size, int layer)
{
    return pf_find_nearest_navigable_point(pos, size, layer);
}
int rs_late_bosses_cb_pf_cells_along_segment(int layer, int size, const vector2 *a, const vector2 *b)
{
    return pf_cells_along_segment(layer, size, a, b);
}
bool rs_late_bosses_cb_seg2d_intersect_params(const vector2 *a, const vector2 *b, const vector2 *c, const vector2 *d, float *t,
                                              float *u)
{
    return seg2d_intersect_params(a, b, c, d, t, u);
}
int rs_late_bosses_cb_boss_target_list_build(Character *boss, boss_target *list, boss_threat *table)
{
    return boss_target_list_build(boss, list, table);
}
int rs_late_bosses_cb_boss_target_list_pick(boss_target *list, int count, boss_threat *table, int cur, bool exclude_cur,
                                            unsigned mask)
{
    return boss_target_list_pick(list, count, table, cur, exclude_cur, mask);
}
int rs_late_bosses_cb_rand_weighted_index(float *weights, int n) { return rand_weighted_index(weights, n); }
int rs_late_bosses_cb_rand_int_range(int lo, int hi) { return rand_int_range(lo, hi); }
const char *rs_late_bosses_cb_offense_point_name(int i) { return offense_point_name(i); }
void rs_late_bosses_cb_boss_ai_parse_table(const char *name, int stages, boss_attack (*table)[BOSS_MAX_OFFENSE_POINTS], int n)
{
    boss_ai_parse_table(name, stages, table, n);
}
navpoint *rs_late_bosses_cb_navpoint_find(const char *name) { return navpoint_find(name); }
int rs_late_bosses_cb_bm_load(const char *name, int a, int b) { return bm_load(name, a, b); }
void rs_late_bosses_cb_bm_release(int bm) { bm_release(bm); }
int rs_late_bosses_cb_fx_attach_to_character(const char *name, int handle, int tag, int source, bool a, bool b)
{
    return fx_attach_to_character(name, handle, tag, source, a, b);
}
int rs_late_bosses_cb_fx_add_effect(const char *name, const vector3 *pos, const matrix *orient, bool flag)
{
    return fx_add_effect(name, pos, orient, flag);
}
bool rs_late_bosses_cb_fx_is_finished(int fx) { return fx_is_finished(fx, NULL); }
int rs_late_bosses_cb_titus_rock_erupt_fx(int handle) { return titus_rock_erupt_fx(handle); }
void rs_late_bosses_cb_lobj_raycast_all(lobj_ray *ray, lobj_hit *hit) { lobj_raycast_all(ray, hit); }
#endif
bool rs_late_bosses_cb_mp_is_host() { return MP_IS_HOST(); }
bool rs_late_bosses_cb_mp_is_client() { return MP_IS_CLIENT(); }
void rs_late_bosses_cb_mp_send_swi_boss(Character *c, int mode, int sub) { mp_send_swi_boss(c, mode, sub); }
void rs_late_bosses_cb_mp_send_obj_update(Character *c, int a) { mp_send_obj_update(c, a); }
void rs_late_bosses_cb_spell_cast_execute(Character *caster, int spell, int target)
{
    spell_cast_execute(caster, spell, target, NULL, -1, 0, 0, 0);
}
#ifndef RUST_LATE_BOSSES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_late_bosses_cb_camera_set_target(Character *c) { game_camera.set_target(c); }
move_info *rs_late_bosses_cb_charinfo_find_move(char_info *info, int category, int id, bool loaded_only)
{
    return charinfo_find_move(info, category, id, loaded_only);
}
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "late_bosses", F_COUNT, fn_names, rs_late_bosses_counters, fn_checked);

#ifdef RUST_LATE_BOSSES_CHECK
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
// The event counters after the function counters: the original's out-of-range or unset reads that the Rust met (Rust
// side only; 0 expected in the game, late_bosses.md).
static const char *events_text()
{
    static char buf[256];
    snprintf(buf, sizeof buf, "; events (Rust): urath list>5 %llu, titus list>5 %llu, titus area hits>5 %llu, "
             "luminar melee no move %llu",
             rs_late_bosses_counters[RS_LB_EV_URATH_LIST], rs_late_bosses_counters[RS_LB_EV_TITUS_LIST],
             rs_late_bosses_counters[RS_LB_EV_TITUS_AREA_HITS], rs_late_bosses_counters[RS_LB_EV_MELEE_NO_MOVE]);
    return buf;
}
// Six functions per line, "(c)" / "(t)" tags, the trace-only functions left out of the check build's Rust NOT CALLED
// line (README "Shared helpers").
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", events_text()); }

void rust_late_bosses_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        if (check_build)
            exp_log("rust late_bosses: check mode (--rust-check): the Evil Urath, Luminar and Titus units' %d check-mode "
                    "functions run the Rust and the C++ (the C++ result is used); their %d trace-only functions run the "
                    "C++ alone", count_checked(), F_COUNT - count_checked());
        else
            exp_log("rust late_bosses: --rust: the Evil Urath, Luminar and Titus units' %d functions run in Rust", F_COUNT);
        break;
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", events_text());
        break;
    }
}
#else
void rust_late_bosses_frame() {}
#endif // FIXED_BUILD

void rust_late_bosses_level_loaded() {}

static ai_state_lb_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_lb_cpp, s); }

#ifndef RUST_LATE_BOSSES_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void cmd_urath_combat() { rs_late_bosses_cmd_urath_combat(); }
bool evil_urath_leap_check_path(Character *boss, int layer, float *dist) { return rs_late_bosses_evil_urath_leap_check_path(boss, layer, dist); }
void evil_urath_pick_teleport_point() { rs_late_bosses_evil_urath_pick_teleport_point(); }
void ai_state::evil_urath_cast_spell(int spell, Character *target) { rs_late_bosses_evil_urath_cast_spell(this, spell, target); }
void evil_urath_filter_target(Character *boss, boss_target *t) { rs_late_bosses_evil_urath_filter_target(boss, t); }
int boss_target_list_find_b(boss_target *list, int count, int handle) { return rs_late_bosses_boss_target_list_find_b(list, count, handle); }
void evil_urath_load_hook() { rs_late_bosses_evil_urath_load_hook(); }
void evil_urath_unload() { rs_late_bosses_evil_urath_unload(); }
void ai_state::evil_urath_boss_load() { rs_late_bosses_evil_urath_boss_load(this); }
void evil_urath_find_teleports() { rs_late_bosses_evil_urath_find_teleports(); }
void ai_state::evil_urath_hold_height() { rs_late_bosses_evil_urath_hold_height(this); }
void ai_state::evil_urath_ai_idle() { rs_late_bosses_evil_urath_ai_idle(this); }
void ai_state::evil_urath_ai_frame() { rs_late_bosses_evil_urath_ai_frame(this); }
void ai_state::evil_urath_check_stage() { rs_late_bosses_evil_urath_check_stage(this); }
void ai_state::evil_urath_ai_leap_start() { rs_late_bosses_evil_urath_ai_leap_start(this); }
void ai_state::evil_urath_ai_leap_rise() { rs_late_bosses_evil_urath_ai_leap_rise(this); }
void ai_state::evil_urath_ai_leap_travel() { rs_late_bosses_evil_urath_ai_leap_travel(this); }
void ai_state::evil_urath_ai_leap_land() { rs_late_bosses_evil_urath_ai_leap_land(this); }
int ai_state::evil_urath_ai_select_action() { return rs_late_bosses_evil_urath_ai_select_action(this); }
void evil_urath_set_attack_timer(int min_ms, int max_ms) { rs_late_bosses_evil_urath_set_attack_timer(min_ms, max_ms); }
void cmd_stage() { rs_late_bosses_cmd_stage(); }
void ai_state::luminar_boss_load() { rs_late_bosses_luminar_boss_load(this); }
void luminar_free_bitmap() { rs_late_bosses_luminar_free_bitmap(); }
void luminar_frame_hook(Character *c) { rs_late_bosses_luminar_frame_hook(c); }
void ai_state::luminar_ai_select_action(Character *t) { rs_late_bosses_luminar_ai_select_action(this, t); }
void ai_state::luminar_ai_idle() { rs_late_bosses_luminar_ai_idle(this); }
void ai_state::luminar_ai_frame() { rs_late_bosses_luminar_ai_frame(this); }
int ai_state::luminar_choose_melee_move(Character *t) { return rs_late_bosses_luminar_choose_melee_move(this, t); }
bool ai_state::luminar_ai_melee(Character *t) { return rs_late_bosses_luminar_ai_melee(this, t); }
bool ai_state::luminar_try_start_grab(Character *t) { return rs_late_bosses_luminar_try_start_grab(this, t); }
bool ai_state::luminar_ai_grab_approach(Character *t) { return rs_late_bosses_luminar_ai_grab_approach(this, t); }
void ai_state::luminar_ai_grab(Character *t) { rs_late_bosses_luminar_ai_grab(this, t); }
void ai_state::luminar_start_release() { rs_late_bosses_luminar_start_release(this); }
void ai_state::luminar_ai_release() { rs_late_bosses_luminar_ai_release(this); }
bool ai_state::luminar_teleport_out() { return rs_late_bosses_luminar_teleport_out(this); }
void ai_state::luminar_teleport_in() { rs_late_bosses_luminar_teleport_in(this); }
void ai_state::luminar_ai_beam_move_end() { rs_late_bosses_luminar_ai_beam_move_end(this); }
bool ai_state::luminar_beam_start(Character *t) { return rs_late_bosses_luminar_beam_start(this, t); }
void ai_state::luminar_beam_hit(Character *t) { rs_late_bosses_luminar_beam_hit(this, t); }
bool luminar_hold_attack(Character *boss, Character *target) { return rs_late_bosses_luminar_hold_attack(boss, target); }
bool luminar_can_switch_target() { return rs_late_bosses_luminar_can_switch_target(); }
void luminar_delay_next_attack(Character *c) { rs_late_bosses_luminar_delay_next_attack(c); }
void ai_state::predict_owner_position(vector3 *out, float seconds) { rs_late_bosses_predict_owner_position(this, out, seconds); }
void cmd_titus_stage() { rs_late_bosses_cmd_titus_stage(); }
void cmd_titus_combat() { rs_late_bosses_cmd_titus_combat(); }
void titus_filter_target(boss_target *t) { rs_late_bosses_titus_filter_target(t); }
bool titus_target_list_any_within(boss_target *list, int count, float range) { return rs_late_bosses_titus_target_list_any_within(list, count, range); }
void titus_update_turn_lock(Character *c) { rs_late_bosses_titus_update_turn_lock(c); }
void titus_reset_attack_timers(Character *c) { rs_late_bosses_titus_reset_attack_timers(c); }
void titus_reset_stage_timers(Character *c) { rs_late_bosses_titus_reset_stage_timers(c); }
void titus_stage1_reset(Character *c) { rs_late_bosses_titus_stage1_reset(c); }
void titus_unload() { rs_late_bosses_titus_unload(); }
void ai_state::titus_boss_load() { rs_late_bosses_titus_boss_load(this); }
void titus_init_move_tables() { rs_late_bosses_titus_init_move_tables(); }
void ai_state::titus_check_stage() { rs_late_bosses_titus_check_stage(this); }
void titus_end_attack(Character *c) { rs_late_bosses_titus_end_attack(c); }
void ai_state::titus_ai_frame() { rs_late_bosses_titus_ai_frame(this); }
int ai_state::titus_ai_select_action() { return rs_late_bosses_titus_ai_select_action(this); }
void titus_set_attack_timer(int min_ms, int max_ms) { rs_late_bosses_titus_set_attack_timer(min_ms, max_ms); }
void titus_update_offense_points(Character *c) { rs_late_bosses_titus_update_offense_points(c); }
void ai_state::titus_ai_idle() { rs_late_bosses_titus_ai_idle(this); }
float titus_get_attack_reach(Character *c) { return rs_late_bosses_titus_get_attack_reach(c); }
void titus_knock_down_party(Character *boss, Character *target) { rs_late_bosses_titus_knock_down_party(boss, target); }
int titus_get_attack_kind(Character *c) { return rs_late_bosses_titus_get_attack_kind(c); }
bool titus_hold_attack(Character *boss, Character *target) { return rs_late_bosses_titus_hold_attack(boss, target); }
bool titus_collect_area_hits(Character *c) { return rs_late_bosses_titus_collect_area_hits(c); }
void titus_apply_area_hits(Character *c) { rs_late_bosses_titus_apply_area_hits(c); }
void ai_state::titus_ai_rock_erupt() { rs_late_bosses_titus_ai_rock_erupt(this); }
void ai_state::titus_start_rock_erupt() { rs_late_bosses_titus_start_rock_erupt(this); }
void ai_state::titus_ai_wait_rock_erupt_fx() { rs_late_bosses_titus_ai_wait_rock_erupt_fx(this); }
bool titus_cast_special(Character *c, int anim) { return rs_late_bosses_titus_cast_special(c, anim); }
void titus_rock_erupt_damage(const vector3 *pos, int source) { rs_late_bosses_titus_rock_erupt_damage(pos, source); }

#else // RUST_LATE_BOSSES_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;
enum { U_URATH, U_LUMINAR, U_TITUS };

// Starts an outermost comparison: the unit's state (every check-mode function of the unit may write some of it); the
// caller adds its character, out-parameters or the rand state, then calls rg_snap_save.
static void ck_begin(rg_check *c, int f, int unit)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
    switch (unit) {
    case U_URATH:
        RG_SNAP_VAR(&snap, evil_urath_248bd00);
        RG_SNAP_VAR(&snap, evil_urath_248bd04);
        RG_SNAP_VAR(&snap, evil_urath_leap_flags);
        RG_SNAP_VAR(&snap, evil_urath_combat_enabled);
        RG_SNAP_VAR(&snap, evil_urath_threat_table);
        RG_SNAP_VAR(&snap, evil_urath_unused_moves);
        RG_SNAP_VAR(&snap, evil_urath_current_move);
        RG_SNAP_VAR(&snap, evil_urath_pending_mode);
        RG_SNAP_VAR(&snap, evil_urath_target_handle);
        RG_SNAP_VAR(&snap, evil_urath_attack_timer);
        RG_SNAP_VAR(&snap, evil_urath_leap_target);
        RG_SNAP_VAR(&snap, evil_urath_teleports_a);
        RG_SNAP_VAR(&snap, evil_urath_teleports_b);
        RG_SNAP_VAR(&snap, evil_urath_teleports_c);
        RG_SNAP_VAR(&snap, evil_urath_248bf00);
        RG_SNAP_VAR(&snap, evil_urath_leap_rise_speed);
        RG_SNAP_VAR(&snap, evil_urath_leap_fall_speed);
        RG_SNAP_VAR(&snap, evil_urath_leap_height);
        RG_SNAP_VAR(&snap, evil_urath_leap_start_y);
        RG_SNAP_VAR(&snap, evil_urath_leap_peak_y);
        RG_SNAP_VAR(&snap, evil_urath_casting_spell);
        RG_SNAP_VAR(&snap, evil_urath_cast_anim);
        RG_SNAP_VAR(&snap, evil_urath_248bf24);
        break;
    case U_LUMINAR:
        RG_SNAP_VAR(&snap, luminar_beam_bm);
        RG_SNAP_VAR(&snap, luminar_move_anim);
        RG_SNAP_VAR(&snap, luminar_248cdb4);
        RG_SNAP_VAR(&snap, luminar_stage);
        RG_SNAP_VAR(&snap, luminar_forced_stage);
        RG_SNAP_VAR(&snap, luminar_bite_tag_pos);
        RG_SNAP_VAR(&snap, luminar_pickup_tag_pos);
        RG_SNAP_VAR(&snap, luminar_melee_reach);
        RG_SNAP_VAR(&snap, luminar_pickup_reach);
        RG_SNAP_VAR(&snap, luminar_grabbed_handle);
        RG_SNAP_VAR(&snap, luminar_thrown_handle);
        RG_SNAP_VAR(&snap, luminar_release_timer);
        RG_SNAP_VAR(&snap, luminar_teleport_timer);
        RG_SNAP_VAR(&snap, luminar_beam_timer);
        RG_SNAP_VAR(&snap, luminar_throw_velocity);
        RG_SNAP_VAR(&snap, luminar_grab_release_health);
        RG_SNAP_VAR(&snap, luminar_throw_gravity);
        RG_SNAP_VAR(&snap, luminar_grab_cooldown);
        RG_SNAP_VAR(&snap, luminar_beam_hit_done);
        RG_SNAP_VAR(&snap, luminar_beam_fx_variant);
        RG_SNAP_VAR(&snap, luminar_teleport_dest);
        RG_SNAP_VAR(&snap, luminar_teleport_dir);
        RG_SNAP_VAR(&snap, luminar_retarget_timer);
        RG_SNAP_VAR(&snap, luminar_attack_timer);
        break;
    default:
        RG_SNAP_VAR(&snap, titus);
        RG_SNAP_VAR(&snap, titus_move_0); RG_SNAP_VAR(&snap, titus_move_1); RG_SNAP_VAR(&snap, titus_move_2);
        RG_SNAP_VAR(&snap, titus_move_10); RG_SNAP_VAR(&snap, titus_move_11); RG_SNAP_VAR(&snap, titus_move_12);
        RG_SNAP_VAR(&snap, titus_move_13); RG_SNAP_VAR(&snap, titus_move_20); RG_SNAP_VAR(&snap, titus_move_21);
        RG_SNAP_VAR(&snap, titus_move_22); RG_SNAP_VAR(&snap, titus_move_23);
        break;
    }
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
unsigned long long rust_late_bosses_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// One compared call of a function without a result: `extra` adds its ranges.
#define CHECK_VOID(F, U, extra, rs_call, cpp_call)                                                                    \
    do {                                                                                                              \
        NESTED(F, cpp_call);                                                                                          \
        rg_check c;                                                                                                   \
        ck_begin(&c, F, U);                                                                                           \
        extra;                                                                                                        \
        rg_snap_save(&snap);                                                                                          \
        rs_call;                                                                                                      \
        ck_mid(&c);                                                                                                   \
        cpp_call;                                                                                                     \
        ck_end(&c);                                                                                                   \
    } while (0)
// One compared call with an int / bool result.
#define CHECK_INT(F, U, T, extra, rs_call, cpp_call)                                                                  \
    do {                                                                                                              \
        NESTED(F, cpp_call);                                                                                          \
        rg_check c;                                                                                                   \
        ck_begin(&c, F, U);                                                                                           \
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

// The console (argument parser, print).
void cmd_urath_combat() { TRACE_ONLY(F_CMD_URATH_COMBAT, cpp_cmd_urath_combat()); }
void cmd_stage() { TRACE_ONLY(F_CMD_STAGE, cpp_cmd_stage()); }
void cmd_titus_stage() { TRACE_ONLY(F_CMD_TITUS_STAGE, cpp_cmd_titus_stage()); }
void cmd_titus_combat() { TRACE_ONLY(F_CMD_TITUS_COMBAT, cpp_cmd_titus_combat()); }
// pf_cells_along_segment writes pf_grid_cell_results (the pathfinding geometry's).
bool evil_urath_leap_check_path(Character *boss, int layer, float *dist)
{
    TRACE_ONLY(F_URATH_LEAP_CHECK_PATH, cpp_evil_urath_leap_check_path(boss, layer, dist));
}
// play_move, add_cast_at_target.
void ai_state::evil_urath_cast_spell(int spell, Character *target)
{
    TRACE_ONLY(F_URATH_CAST_SPELL, cpp_ai(this)->cpp_evil_urath_cast_spell(spell, target));
}
// enter_combat, set_mode, go_idle, turn_towards, find_ground; boss_target_list_build (ai_score_target, the filters).
void ai_state::evil_urath_ai_idle() { TRACE_ONLY(F_URATH_AI_IDLE, cpp_ai(this)->cpp_evil_urath_ai_idle()); }
void ai_state::evil_urath_ai_frame() { TRACE_ONLY(F_URATH_AI_FRAME, cpp_ai(this)->cpp_evil_urath_ai_frame()); }
void ai_state::evil_urath_ai_leap_start() { TRACE_ONLY(F_URATH_LEAP_START, cpp_ai(this)->cpp_evil_urath_ai_leap_start()); }
void ai_state::evil_urath_ai_leap_rise() { TRACE_ONLY(F_URATH_LEAP_RISE, cpp_ai(this)->cpp_evil_urath_ai_leap_rise()); }
void ai_state::evil_urath_ai_leap_travel() { TRACE_ONLY(F_URATH_LEAP_TRAVEL, cpp_ai(this)->cpp_evil_urath_ai_leap_travel()); }
void ai_state::evil_urath_ai_leap_land() { TRACE_ONLY(F_URATH_LEAP_LAND, cpp_ai(this)->cpp_evil_urath_ai_leap_land()); }
int ai_state::evil_urath_ai_select_action() { TRACE_ONLY(F_URATH_SELECT_ACTION, cpp_ai(this)->cpp_evil_urath_ai_select_action()); }
// bm_load / bm_release, go_idle, combat.set_owner; the throw (go_idle, play_move, find_ground, the level ray).
void ai_state::luminar_boss_load() { TRACE_ONLY(F_LUM_BOSS_LOAD, cpp_ai(this)->cpp_luminar_boss_load()); }
void luminar_free_bitmap() { TRACE_ONLY(F_LUM_FREE_BITMAP, cpp_luminar_free_bitmap()); }
void luminar_frame_hook(Character *c) { TRACE_ONLY(F_LUM_FRAME_HOOK, cpp_luminar_frame_hook(c)); }
// The AI modes, moves, effects, damage, the camera, multiplayer messages.
void ai_state::luminar_ai_select_action(Character *t) { TRACE_ONLY(F_LUM_SELECT_ACTION, cpp_ai(this)->cpp_luminar_ai_select_action(t)); }
void ai_state::luminar_ai_idle() { TRACE_ONLY(F_LUM_AI_IDLE, cpp_ai(this)->cpp_luminar_ai_idle()); }
void ai_state::luminar_ai_frame() { TRACE_ONLY(F_LUM_AI_FRAME, cpp_ai(this)->cpp_luminar_ai_frame()); }
bool ai_state::luminar_ai_melee(Character *t) { TRACE_ONLY(F_LUM_AI_MELEE, cpp_ai(this)->cpp_luminar_ai_melee(t)); }
bool ai_state::luminar_try_start_grab(Character *t) { TRACE_ONLY(F_LUM_TRY_START_GRAB, cpp_ai(this)->cpp_luminar_try_start_grab(t)); }
bool ai_state::luminar_ai_grab_approach(Character *t) { TRACE_ONLY(F_LUM_GRAB_APPROACH, cpp_ai(this)->cpp_luminar_ai_grab_approach(t)); }
void ai_state::luminar_ai_grab(Character *t) { TRACE_ONLY(F_LUM_AI_GRAB, cpp_ai(this)->cpp_luminar_ai_grab(t)); }
void ai_state::luminar_start_release() { TRACE_ONLY(F_LUM_START_RELEASE, cpp_ai(this)->cpp_luminar_start_release()); }
void ai_state::luminar_ai_release() { TRACE_ONLY(F_LUM_AI_RELEASE, cpp_ai(this)->cpp_luminar_ai_release()); }
bool ai_state::luminar_teleport_out() { TRACE_ONLY(F_LUM_TELEPORT_OUT, cpp_ai(this)->cpp_luminar_teleport_out()); }
void ai_state::luminar_teleport_in() { TRACE_ONLY(F_LUM_TELEPORT_IN, cpp_ai(this)->cpp_luminar_teleport_in()); }
void ai_state::luminar_ai_beam_move_end() { TRACE_ONLY(F_LUM_BEAM_MOVE_END, cpp_ai(this)->cpp_luminar_ai_beam_move_end()); }
bool ai_state::luminar_beam_start(Character *t) { TRACE_ONLY(F_LUM_BEAM_START, cpp_ai(this)->cpp_luminar_beam_start(t)); }
void ai_state::luminar_beam_hit(Character *t) { TRACE_ONLY(F_LUM_BEAM_HIT, cpp_ai(this)->cpp_luminar_beam_hit(t)); }
// boss_ai_parse_table reads the table file.
void ai_state::titus_boss_load() { TRACE_ONLY(F_TITUS_BOSS_LOAD, cpp_ai(this)->cpp_titus_boss_load()); }
// go_idle, enter_combat, set_mode, the combat calls, boss_target_list_build.
void titus_end_attack(Character *c) { TRACE_ONLY(F_TITUS_END_ATTACK, cpp_titus_end_attack(c)); }
void ai_state::titus_ai_frame() { TRACE_ONLY(F_TITUS_AI_FRAME, cpp_ai(this)->cpp_titus_ai_frame()); }
int ai_state::titus_ai_select_action() { TRACE_ONLY(F_TITUS_SELECT_ACTION, cpp_ai(this)->cpp_titus_ai_select_action()); }
void ai_state::titus_ai_idle() { TRACE_ONLY(F_TITUS_AI_IDLE, cpp_ai(this)->cpp_titus_ai_idle()); }
// spell_cast_execute, knock_down; the defence roll (both combat records); damage; the effect; casts.
void titus_knock_down_party(Character *boss, Character *target) { TRACE_ONLY(F_TITUS_KNOCK_DOWN_PARTY, cpp_titus_knock_down_party(boss, target)); }
bool titus_collect_area_hits(Character *c) { TRACE_ONLY(F_TITUS_COLLECT_AREA_HITS, cpp_titus_collect_area_hits(c)); }
void titus_apply_area_hits(Character *c) { TRACE_ONLY(F_TITUS_APPLY_AREA_HITS, cpp_titus_apply_area_hits(c)); }
void ai_state::titus_ai_rock_erupt() { TRACE_ONLY(F_TITUS_AI_ROCK_ERUPT, cpp_ai(this)->cpp_titus_ai_rock_erupt()); }
void ai_state::titus_start_rock_erupt() { TRACE_ONLY(F_TITUS_START_ROCK_ERUPT, cpp_ai(this)->cpp_titus_start_rock_erupt()); }
void ai_state::titus_ai_wait_rock_erupt_fx() { TRACE_ONLY(F_TITUS_WAIT_ROCK_ERUPT_FX, cpp_ai(this)->cpp_titus_ai_wait_rock_erupt_fx()); }
bool titus_cast_special(Character *c, int anim) { TRACE_ONLY(F_TITUS_CAST_SPECIAL, cpp_titus_cast_special(c, anim)); }
void titus_rock_erupt_damage(const vector3 *pos, int source) { TRACE_ONLY(F_TITUS_ROCK_ERUPT_DAMAGE, cpp_titus_rock_erupt_damage(pos, source)); }

// ---- The check-mode functions ---------------------------------------------------------------------------------------

// Evil Urath: the leap target and the rand state.
void evil_urath_pick_teleport_point()
{
    CHECK_VOID(F_URATH_PICK_TELEPORT_POINT, U_URATH, rg_snap_rand(&snap), rs_late_bosses_evil_urath_pick_teleport_point(),
               cpp_evil_urath_pick_teleport_point());
}
void evil_urath_filter_target(Character *boss, boss_target *t)
{
    CHECK_VOID(F_URATH_FILTER_TARGET, U_URATH, rg_snap_add(&snap, "*t", t, sizeof *t), rs_late_bosses_evil_urath_filter_target(boss, t),
               cpp_evil_urath_filter_target(boss, t));
}
int boss_target_list_find_b(boss_target *list, int count, int handle)
{
    CHECK_INT(F_LIST_FIND_B, U_URATH, int, (void)0, rs_late_bosses_boss_target_list_find_b(list, count, handle),
              cpp_boss_target_list_find_b(list, count, handle));
}
void evil_urath_load_hook() { CHECK_VOID(F_URATH_LOAD_HOOK, U_URATH, (void)0, rs_late_bosses_evil_urath_load_hook(), cpp_evil_urath_load_hook()); }
void evil_urath_unload() { CHECK_VOID(F_URATH_UNLOAD, U_URATH, (void)0, rs_late_bosses_evil_urath_unload(), cpp_evil_urath_unload()); }
// The unit's globals, the owner's flags and AP; navpoint_find only looks up.
void ai_state::evil_urath_boss_load()
{
    CHECK_VOID(F_URATH_BOSS_LOAD, U_URATH, ck_char(owner, "owner"), rs_late_bosses_evil_urath_boss_load(this),
               cpp_ai(this)->cpp_evil_urath_boss_load());
}
void evil_urath_find_teleports()
{
    CHECK_VOID(F_URATH_FIND_TELEPORTS, U_URATH, (void)0, rs_late_bosses_evil_urath_find_teleports(), cpp_evil_urath_find_teleports());
}
void ai_state::evil_urath_hold_height()
{
    CHECK_VOID(F_URATH_HOLD_HEIGHT, U_URATH, ck_char(owner, "owner"), rs_late_bosses_evil_urath_hold_height(this),
               cpp_ai(this)->cpp_evil_urath_hold_height());
}
// move_finished -> move_playing clears the owner's cur_anim when its move has ended (living_entity.cpp 0x461450): the
// owner is in the snapshot.
void ai_state::evil_urath_check_stage()
{
    CHECK_VOID(F_URATH_CHECK_STAGE, U_URATH, ck_char(owner, "owner"), rs_late_bosses_evil_urath_check_stage(this), cpp_ai(this)->cpp_evil_urath_check_stage());
}
void evil_urath_set_attack_timer(int min_ms, int max_ms)
{
    CHECK_VOID(F_URATH_SET_ATTACK_TIMER, U_URATH, rg_snap_rand(&snap), rs_late_bosses_evil_urath_set_attack_timer(min_ms, max_ms),
               cpp_evil_urath_set_attack_timer(min_ms, max_ms));
}
// Luminar: frand through the rand state; distance is the vector module's.
int ai_state::luminar_choose_melee_move(Character *t)
{
    CHECK_INT(F_LUM_CHOOSE_MELEE_MOVE, U_LUMINAR, int, rg_snap_rand(&snap), rs_late_bosses_luminar_choose_melee_move(this, t),
              cpp_ai(this)->cpp_luminar_choose_melee_move(t));
}
// get_current_move / move_playing clear the character's cur_anim when its move has ended: the character is in the
// snapshot.
bool luminar_hold_attack(Character *boss, Character *target)
{
    CHECK_INT(F_LUM_HOLD_ATTACK, U_LUMINAR, bool, ck_char(boss, "boss"), rs_late_bosses_luminar_hold_attack(boss, target), cpp_luminar_hold_attack(boss, target));
}
bool luminar_can_switch_target()
{
    CHECK_INT(F_LUM_CAN_SWITCH_TARGET, U_LUMINAR, bool, (void)0, rs_late_bosses_luminar_can_switch_target(), cpp_luminar_can_switch_target());
}
void luminar_delay_next_attack(Character *ch)
{
    CHECK_VOID(F_LUM_DELAY_NEXT_ATTACK, U_LUMINAR, ck_char(ch, "character"), rs_late_bosses_luminar_delay_next_attack(ch), cpp_luminar_delay_next_attack(ch));
}
// *out (pf_find_nearest_navigable_point writes only it).
void ai_state::predict_owner_position(vector3 *out, float seconds)
{
    CHECK_VOID(F_PREDICT_OWNER_POSITION, U_LUMINAR, rg_snap_add(&snap, "*out", out, sizeof *out),
               rs_late_bosses_predict_owner_position(this, out, seconds), cpp_ai(this)->cpp_predict_owner_position(out, seconds));
}
// Titus: `titus` and the move pointers.
void titus_filter_target(boss_target *t)
{
    CHECK_VOID(F_TITUS_FILTER_TARGET, U_TITUS, rg_snap_add(&snap, "*t", t, sizeof *t), rs_late_bosses_titus_filter_target(t), cpp_titus_filter_target(t));
}
bool titus_target_list_any_within(boss_target *list, int count, float range)
{
    CHECK_INT(F_TITUS_ANY_WITHIN, U_TITUS, bool, (void)0, rs_late_bosses_titus_target_list_any_within(list, count, range),
              cpp_titus_target_list_any_within(list, count, range));
}
void titus_update_turn_lock(Character *ch)
{
    CHECK_VOID(F_TITUS_UPDATE_TURN_LOCK, U_TITUS, (void)0, rs_late_bosses_titus_update_turn_lock(ch), cpp_titus_update_turn_lock(ch));
}
void titus_reset_attack_timers(Character *ch)
{
    CHECK_VOID(F_TITUS_RESET_ATTACK_TIMERS, U_TITUS, (void)0, rs_late_bosses_titus_reset_attack_timers(ch), cpp_titus_reset_attack_timers(ch));
}
void titus_reset_stage_timers(Character *ch)
{
    CHECK_VOID(F_TITUS_RESET_STAGE_TIMERS, U_TITUS, (void)0, rs_late_bosses_titus_reset_stage_timers(ch), cpp_titus_reset_stage_timers(ch));
}
void titus_stage1_reset(Character *ch) { CHECK_VOID(F_TITUS_STAGE1_RESET, U_TITUS, (void)0, rs_late_bosses_titus_stage1_reset(ch), cpp_titus_stage1_reset(ch)); }
void titus_unload() { CHECK_VOID(F_TITUS_UNLOAD, U_TITUS, (void)0, rs_late_bosses_titus_unload(), cpp_titus_unload()); }
void titus_init_move_tables()
{
    CHECK_VOID(F_TITUS_INIT_MOVE_TABLES, U_TITUS, (void)0, rs_late_bosses_titus_init_move_tables(), cpp_titus_init_move_tables());
}
// The call that goes idle runs the C++ alone.
void ai_state::titus_check_stage()
{
    if (owner->hp <= 0.0f && (game_flags & GF_CUTSCENE) && !(owner->flags & CF_HIDDEN))
        TRACE_ONLY(F_TITUS_CHECK_STAGE, cpp_ai(this)->cpp_titus_check_stage());
    CHECK_VOID(F_TITUS_CHECK_STAGE, U_TITUS, ck_char(owner, "owner"), rs_late_bosses_titus_check_stage(this),
               cpp_ai(this)->cpp_titus_check_stage());
}
void titus_set_attack_timer(int min_ms, int max_ms)
{
    CHECK_VOID(F_TITUS_SET_ATTACK_TIMER, U_TITUS, rg_snap_rand(&snap), rs_late_bosses_titus_set_attack_timer(min_ms, max_ms),
               cpp_titus_set_attack_timer(min_ms, max_ms));
}
// The offense points in `titus` (get_bone_world_transform writes only its out-parameters, locals here).
void titus_update_offense_points(Character *ch)
{
    CHECK_VOID(F_TITUS_UPDATE_OFFENSE_POINTS, U_TITUS, (void)0, rs_late_bosses_titus_update_offense_points(ch), cpp_titus_update_offense_points(ch));
}
float titus_get_attack_reach(Character *ch)
{
    NESTED(F_TITUS_GET_ATTACK_REACH, cpp_titus_get_attack_reach(ch));
    rg_check c;
    ck_begin(&c, F_TITUS_GET_ATTACK_REACH, U_TITUS);
    rg_snap_save(&snap);
    float r = rs_late_bosses_titus_get_attack_reach(ch);
    ck_mid(&c);
    float k = cpp_titus_get_attack_reach(ch);
    rg_ck_f(&c, "result", r, k);
    ck_end(&c);
    return k;
}
int titus_get_attack_kind(Character *ch)
{
    CHECK_INT(F_TITUS_GET_ATTACK_KIND, U_TITUS, int, (void)0, rs_late_bosses_titus_get_attack_kind(ch), cpp_titus_get_attack_kind(ch));
}
bool titus_hold_attack(Character *boss, Character *target)
{
    CHECK_INT(F_TITUS_HOLD_ATTACK, U_TITUS, bool, ck_char(boss, "boss"), rs_late_bosses_titus_hold_attack(boss, target), cpp_titus_hold_attack(boss, target));
}

#endif // RUST_LATE_BOSSES_CHECK

#endif // RUST_LATE_BOSSES_RETIRED
#endif // RUST_LATE_BOSSES
