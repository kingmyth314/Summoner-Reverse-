// The Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/pyrul_machival.md, 2026-12-15): the glue of the module
// pyrul_machival (the bosses Pyrul and Machival, game/unnamed_pyrul_0x4b87c0.cpp and game/unnamed_machival_0x4c0c40.cpp)
// for tools/link-build.mjs --rust / --rust-check. Empty without RUST_PYRUL_MACHIVAL. Not original code.
//
// --rust (RUST_PYRUL_MACHIVAL): each of the units' 52 public names forwards to the Rust export rs_pyrul_machival_<name>
// (src/rust/pathfinding/src/pyrul_machival.rs); the C++ bodies, renamed cpp_<name> in the units, are linked but not
// called. The Rust's call counters (and seven event counters of the original's out-of-range accesses) are logged every
// 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_PYRUL_MACHIVAL_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 24 trace-only functions run the C++ only: they change AI modes (set_mode, go_idle, enter_combat), play
//     moves, cast spells, fire missiles, place ground effects, knock characters down, roll defences and resolve hits
//     (the combat records), read the boss tables (boss_ai_parse_table), take console input, or build target lists
//     through other modules (boss_target_list_build: ai_score_target, the filters). Their test is the frame-by-frame
//     state trace of the --rust build against the plain build (docs/future/repeatable-runs.md) and
//     tools/rust-pyrul_machival-difftest.mjs.
//   - the 28 check-mode functions run both sides. Only the outermost entry compares (the depth guard sends nested
//     calls straight to the C++ body, counted as C++ calls). One outermost call: the state the function can write is
//     saved (always both state objects `pyrul` and `machival` whole, the tail padding and the teleport table that an
//     overflowing hit list reaches included, and the 17 move pointers; per function the character, the
//     out-parameters, the boss_target, the rand state), the Rust runs, its state is kept and the saved state written
//     back, the C++ runs and its state stays, then return values and state are compared bytewise. Differences go to
//     experimental.log ("rust pyrul_machival: <name> differs ..."; the first 10 per function, then every 1000th).
//   - three carve-outs, as small_bosses' giant_salamanka_check_stage: pyrul_check_stage's call that goes idle (HP <= 0
//     in a cutscene, not yet hidden), pyrul_cast_special's casts (spells 0x4d-0x4f) and machival_knock_down_party with
//     the knock-down move (spell 0x3b) run the C++ alone (counted as C++ calls); their other calls are compared.
//   Calls out of the units made by the check-mode functions, run twice: living_from_handle, get_max_stat,
//   is_attacking / is_combat_sub16 / is_mode, distance_between_edges, move_finished, navpoint_find, offense_point_name,
//   GameTimer::elapsed (read only); GameTimer::SetTimeout (writes the timer only, inside the snapshot); frand / rand /
//   rand_int_range through the rand state (saved and restored); vector3::normalize_safe(_length) (vecquat; a local);
//   character_instance's get_bone_world_transform (writes the out-parameters, which are locals or inside the
//   snapshot). Other modules nested in a pyrul_machival comparison run under their own depth guards.
#ifdef RUST_PYRUL_MACHIVAL
#ifndef RUST_PYRUL_MACHIVAL_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/pyrul_machival.rs, the public names tools/retire-aliases/pyrul_machival.txt

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/pyrul_machival_rust.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/character.h"
#include "summoner/summoner.h"
#include "summoner/multi/multi.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_CMD_PYRUL_STAGE, F_CMD_PYRUL_COMBAT, F_PYRUL_TARGET_FILTER, F_PYRUL_TIMER_A_RESET, F_PYRUL_TIMER_B_RESET,
    F_PYRUL_STAGE1_RESET, F_PYRUL_UNLOAD, F_PYRUL_AI_IDLE, F_PYRUL_BOSS_LOAD, F_PYRUL_INIT_MOVE_PTRS,
    F_PYRUL_CHECK_STAGE, F_PYRUL_AI_FRAME, F_PYRUL_CHOOSE_ATTACK, F_PYRUL_TIMER_SET_RANDOM,
    F_PYRUL_UPDATE_ATTACK_POINTS, F_PYRUL_CAST_SPECIAL, F_PYRUL_GET_MISSILE_ORIGIN, F_PYRUL_FIRE_ATTACK,
    F_PYRUL_MOVE_RANGE, F_PYRUL_IS_OWN_MOVE, F_PYRUL_ATTACK_TEST_CLASS0, F_PYRUL_POINT_IN_ATTACK_CONE,
    F_PYRUL_ATTACK_TEST_CLASS2, F_PYRUL_RESOLVE_HIT, F_RANDOM_STUN_DURATION,
    F_CMD_MACHIVAL_COMBAT, F_MACH_FILTER_TARGET, F_MACH_OFFENSE_POINT_REACHES, F_MACH_RESET_TIMERS,
    F_MACH_FIND_TELEPORTS, F_MACH_AI_IDLE, F_MACH_BOSS_LOAD, F_MACH_INIT_MOVE_TABLES, F_MACH_AI_FRAME,
    F_MACH_COUNT_TARGETS_IN_REACH, F_MACH_PICK_RANDOM_PARTY_MEMBER, F_MACH_AI_SELECT_ACTION, F_MACH_SET_ATTACK_TIMER,
    F_MACH_UPDATE_OFFENSE_POINTS, F_MACH_CAST_SPELL_AT, F_MACH_CAST_SPELL, F_MACH_CHECK_STAGE, F_MACH_AI_MELEE,
    F_MACH_KNOCK_DOWN_PARTY, F_MACH_GET_ATTACK_KIND, F_MACH_ATTACK_TEST, F_MACH_COLLECT_AREA_HITS,
    F_MACH_APPLY_AREA_HITS, F_MACH_TELEPORT, F_MACH_AI_SPECIAL_MOVE, F_MACH_AI_WAIT_MOVE_END, F_MACH_UNLOAD,
    F_COUNT
};
static_assert(F_COUNT == RS_PM_FUNCTIONS, "rust_pyrul_machival: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "cmd_pyrul_stage", "cmd_pyrul_combat", "pyrul_target_filter", "pyrul_timer_a_reset", "pyrul_timer_b_reset",
    "pyrul_stage1_reset", "pyrul_unload", "pyrul_ai_idle", "pyrul_boss_load", "pyrul_init_move_ptrs",
    "pyrul_check_stage", "pyrul_ai_frame", "pyrul_choose_attack", "pyrul_timer_set_random",
    "pyrul_update_attack_points", "pyrul_cast_special", "pyrul_get_missile_origin", "pyrul_fire_attack",
    "pyrul_move_range", "pyrul_is_own_move", "pyrul_attack_test_class0", "pyrul_point_in_attack_cone",
    "pyrul_attack_test_class2", "pyrul_resolve_hit", "random_stun_duration",
    "cmd_machival_combat", "machival_filter_target", "machival_offense_point_reaches", "machival_reset_timers",
    "machival_find_teleports", "machival_ai_idle", "machival_boss_load", "machival_init_move_tables",
    "machival_ai_frame", "machival_count_targets_in_reach", "machival_pick_random_party_member",
    "machival_ai_select_action", "machival_set_attack_timer", "machival_update_offense_points",
    "machival_cast_spell_at", "machival_cast_spell", "machival_check_stage", "machival_ai_melee",
    "machival_knock_down_party", "machival_get_attack_kind", "machival_attack_test", "machival_collect_area_hits",
    "machival_apply_area_hits", "machival_teleport", "machival_ai_special_move", "machival_ai_wait_move_end",
    "machival_unload",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 1, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 1, 1, 1, 1, 0, 1, 1, 0, 1, 0, 0, 1,       // Pyrul
    0, 1, 1, 1, 1, 0, 0, 1, 0, 1, 1, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 1, // Machival
};

// ---- The shims (the Rust's calls out of the units) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_PYRUL_MACHIVAL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *pyrul_machival_cb_living_from_handle(int h) { return living_from_handle(h); }
void pyrul_machival_cb_process_command(int types) { process_command(types); }
void pyrul_machival_cb_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
float pyrul_machival_cb_frand() { return frand(); }
int pyrul_machival_cb_rand() { return rand(); }
int pyrul_machival_cb_rand_int_range(int lo, int hi) { return rand_int_range(lo, hi); }
int pyrul_machival_cb_rand_weighted_index(float *weights, int n) { return rand_weighted_index(weights, n); }
void pyrul_machival_cb_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
void pyrul_machival_cb_timer_set_random(GameTimer *t, int lo, int hi) { t->SetRandomTimeout(lo, hi); }
void pyrul_machival_cb_timer_invalidate(GameTimer *t) { t->invalidate(); }
bool pyrul_machival_cb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
int pyrul_machival_cb_timer_get_elapsed(GameTimer *t) { return t->GetElapsedTime(); }
int pyrul_machival_cb_ai_set_mode(ai_state *s, int mode, int sub) { return s->set_mode(mode, sub); }
void pyrul_machival_cb_ai_go_idle(ai_state *s) { s->go_idle(); }
void pyrul_machival_cb_ai_enter_combat(ai_state *s) { s->enter_combat(); }
int pyrul_machival_cb_ai_count_attackers(ai_state *s) { return s->count_attackers(); }
bool pyrul_machival_cb_ai_combat_approach(ai_state *s, Character *t) { return s->combat_approach(t); }
void pyrul_machival_cb_ai_combat_melee_attack(ai_state *s, Character *t) { s->combat_melee_attack(t); }
void pyrul_machival_cb_ai_combat_close_in(ai_state *s, Character *t) { s->combat_close_in(t); }
bool pyrul_machival_cb_ai_combat_face_target(ai_state *s, Character *t) { return s->combat_face_target(t); }
int pyrul_machival_cb_ai_boss_get_attack_move_id(ai_state *s) { return s->boss_get_attack_move_id(); }
void pyrul_machival_cb_ai_claim_attack_slot(ai_state *s, Character *self, Character *attacker, int ms, int slot)
{
    s->claim_attack_slot(self, attacker, ms, slot);
}
void pyrul_machival_cb_ai_alert_guards(ai_state *s, Character *attacker) { s->alert_guards_of_target(attacker); }
int pyrul_machival_cb_ai_add_cast_at_target(ai_state *s, int spell, Character *target, int priority)
{
    return s->add_cast_at_target(spell, target, priority);
}
int pyrul_machival_cb_ai_add_cast_at_point(ai_state *s, int spell, vector3 *pos, int layer, int priority)
{
    return s->add_cast_at_point(spell, pos, layer, priority);
}
bool pyrul_machival_cb_ai_is_attacking(ai_state *s) { return s->is_attacking(); }
bool pyrul_machival_cb_ai_is_combat_sub16(ai_state *s) { return s->is_combat_sub16(); }
bool pyrul_machival_cb_ai_is_mode(ai_state *s, int mode, int sub) { return s->is_mode(mode, sub); }
void pyrul_machival_cb_ai_disable_2f(ai_state *s) { s->disable_2f(); }
bool pyrul_machival_cb_ai_can_be_knocked_down(ai_state *s) { return s->can_be_knocked_down(); }
void pyrul_machival_cb_ai_knock_down(ai_state *s, int ms) { s->knock_down(ms); }
#endif
bool pyrul_machival_cb_combat_is_busy(Character *c) { return c->combat.is_busy(); }
bool pyrul_machival_cb_combat_update(Character *c, int move_id) { return c->combat.update(move_id); }
bool pyrul_machival_cb_combat_test_defense(living_combat *a, living_combat *b) { return living_combat_test_defense(a, b); }
bool pyrul_machival_cb_combat_resolve_hit_vs(living_combat *a, living_combat *b) { return living_combat_resolve_hit_vs(a, b); }
#ifndef RUST_PYRUL_MACHIVAL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *pyrul_machival_cb_get_current_move(Character *c) { return c->get_current_move(); }
move_info *pyrul_machival_cb_find_move(Character *c, int category, int id) { return c->find_move(category, id); }
int pyrul_machival_cb_play_move(Character *c, int move, float speed, bool keep, bool clear_actions, bool held)
{
    return c->play_move(move, speed, keep, clear_actions, held);
}
bool pyrul_machival_cb_move_finished(Character *c, int move) { return c->move_finished(move); }
int pyrul_machival_cb_move_trigger_fired(Character *c, int trigger, bool latch) { return c->move_trigger_fired(trigger, latch); }
void pyrul_machival_cb_set_6ac(Character *c, float v) { c->set_6ac(v); }
int pyrul_machival_cb_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
float pyrul_machival_cb_distance_between_edges(Character *c, Character *other, bool a, int b) { return c->distance_between_edges(other, a, b); }
int pyrul_machival_cb_perform_spell_cast(Character *c, int spell, bool arg) { return c->perform_spell_cast(spell, arg); }
float pyrul_machival_cb_get_anim_elapsed(character_instance *inst, int anim) { return inst->get_anim_elapsed(anim); }
int pyrul_machival_cb_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }
void pyrul_machival_cb_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient,
                                            vector3 *out_pos)
{
    c->instance->get_bone_world_transform(bone, inst_orient, inst_pos, out_orient, out_pos);
}
void pyrul_machival_cb_set_from_forward(matrix *m, const vector3 *fwd) { m->set_from_forward(*fwd); }
void pyrul_machival_cb_set_from_forward_up(matrix *m, const vector3 *fwd, const vector3 *up) { m->set_from_forward_up(*fwd, *up); }
void pyrul_machival_cb_set_from_angles(matrix *m, float p, float b, float h) { m->set_from_angles(p, b, h); }
void pyrul_machival_cb_normalize(vector3 *v) { v->normalize(); }
void pyrul_machival_cb_normalize_safe(vector3 *v) { v->normalize_safe(); }
float pyrul_machival_cb_normalize_safe_length(vector3 *v) { return v->normalize_safe_length(); }
void pyrul_machival_cb_spell_cast_execute(Character *caster, int spell, int target, vector3 *pos, int layer, int a, int b, int c)
{
    spell_cast_execute(caster, spell, target, pos, layer, a, b, c);
}
int pyrul_machival_cb_spell_fire_missile(int spell, int missile, Character *caster, Character *target, const vector3 *start,
                                         const matrix *orient)
{
    return spell_fire_missile(spell, missile, caster, target, start, orient);
}
int pyrul_machival_cb_spell_place_ground_effect(int spell, int caster, const vector3 *pos, int owner, const matrix *orient)
{
    return spell_place_ground_effect(spell, caster, pos, owner, orient);
}
int pyrul_machival_cb_fx_count_spells_1a_1d_4e() { return fx_count_spells_1a_1d_4e(); }
int pyrul_machival_cb_boss_target_list_build(Character *boss, boss_target *list, boss_threat *table)
{
    return boss_target_list_build(boss, list, table);
}
int pyrul_machival_cb_boss_target_list_pick(boss_target *list, int count, boss_threat *table, int cur, bool exclude_cur, unsigned mask)
{
    return boss_target_list_pick(list, count, table, cur, exclude_cur, mask);
}
int pyrul_machival_cb_boss_target_list_find(boss_target *list, int count, int handle) { return boss_target_list_find(list, count, handle); }
const char *pyrul_machival_cb_offense_point_name(int i) { return offense_point_name(i); }
void pyrul_machival_cb_boss_ai_parse_table(const char *name, int stages, boss_attack (*table)[BOSS_MAX_OFFENSE_POINTS], int n)
{
    boss_ai_parse_table(name, stages, table, n);
}
navpoint *pyrul_machival_cb_navpoint_find(const char *name) { return navpoint_find(name); }
#endif
bool pyrul_machival_cb_mp_is_client() { return MP_IS_CLIENT(); }
bool pyrul_machival_cb_mp_is_host() { return MP_IS_HOST(); }
void pyrul_machival_cb_mp_send_swi_boss(Character *boss, int mode, int submode) { mp_send_swi_boss(boss, mode, submode); }
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "pyrul_machival", F_COUNT, fn_names, rs_pyrul_machival_counters, fn_checked);

#ifdef RUST_PYRUL_MACHIVAL_CHECK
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
// The event counters after the function counters: the original's out-of-range accesses that the Rust met (Rust side
// only; pyrul_machival.md). The offense point -1 of every retail move is expected in the game; the others 0.
static const char *events_text()
{
    static char buf[320];
    snprintf(buf, sizeof buf, "; events (Rust): pyrul list>5 %llu, pyrul hits>5 %llu, pyrul offense point outside 0-9 %llu, "
             "machival list>5 %llu, machival hits>5 %llu, machival party>5 %llu, machival offense point outside 0-9 %llu",
             rs_pyrul_machival_counters[RS_PM_EV_PYRUL_LIST], rs_pyrul_machival_counters[RS_PM_EV_PYRUL_HITS],
             rs_pyrul_machival_counters[RS_PM_EV_PYRUL_POINT], rs_pyrul_machival_counters[RS_PM_EV_MACH_LIST],
             rs_pyrul_machival_counters[RS_PM_EV_MACH_HITS], rs_pyrul_machival_counters[RS_PM_EV_MACH_PARTY],
             rs_pyrul_machival_counters[RS_PM_EV_MACH_POINT]);
    return buf;
}
// Six functions per line, "(c)" / "(t)" tags, the trace-only functions left out of the check build's Rust NOT CALLED
// line (README "Shared helpers").
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", events_text()); }

void rust_pyrul_machival_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        if (check_build)
            exp_log("rust pyrul_machival: check mode (--rust-check): the Pyrul and Machival units' %d check-mode functions "
                    "run the Rust and the C++ (the C++ result is used); their %d trace-only functions run the C++ alone",
                    count_checked(), F_COUNT - count_checked());
        else
            exp_log("rust pyrul_machival: --rust: the Pyrul and Machival units' %d functions run in Rust", F_COUNT);
        break;
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", events_text());
        break;
    }
}
#else
void rust_pyrul_machival_frame() {}
#endif // FIXED_BUILD

void rust_pyrul_machival_level_loaded() {}

static ai_state_pm_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_pm_cpp, s); }

#ifndef RUST_PYRUL_MACHIVAL_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void cmd_pyrul_stage() { rs_pyrul_machival_cmd_pyrul_stage(); }
void cmd_pyrul_combat() { rs_pyrul_machival_cmd_pyrul_combat(); }
void pyrul_target_filter(Character *boss, boss_target *t) { rs_pyrul_machival_pyrul_target_filter(boss, t); }
void pyrul_timer_a_reset(Character *c) { rs_pyrul_machival_pyrul_timer_a_reset(c); }
void pyrul_timer_b_reset(Character *c) { rs_pyrul_machival_pyrul_timer_b_reset(c); }
void pyrul_stage1_reset(Character *c) { rs_pyrul_machival_pyrul_stage1_reset(c); }
void pyrul_unload() { rs_pyrul_machival_pyrul_unload(); }
void ai_state::pyrul_ai_idle() { rs_pyrul_machival_pyrul_ai_idle(this); }
void ai_state::pyrul_boss_load() { rs_pyrul_machival_pyrul_boss_load(this); }
void pyrul_init_move_ptrs() { rs_pyrul_machival_pyrul_init_move_ptrs(); }
void ai_state::pyrul_check_stage() { rs_pyrul_machival_pyrul_check_stage(this); }
void ai_state::pyrul_ai_frame() { rs_pyrul_machival_pyrul_ai_frame(this); }
int ai_state::pyrul_choose_attack() { return rs_pyrul_machival_pyrul_choose_attack(this); }
void pyrul_timer_set_random(int min_ms, int max_ms) { rs_pyrul_machival_pyrul_timer_set_random(min_ms, max_ms); }
void pyrul_update_attack_points(Character *c) { rs_pyrul_machival_pyrul_update_attack_points(c); }
bool pyrul_cast_special(Character *c, int anim) { return rs_pyrul_machival_pyrul_cast_special(c, anim); }
void pyrul_get_missile_origin(Character *c, matrix *orient, vector3 *pos) { rs_pyrul_machival_pyrul_get_missile_origin(c, orient, pos); }
void pyrul_fire_attack(Character *boss, Character *target) { rs_pyrul_machival_pyrul_fire_attack(boss, target); }
float pyrul_move_range(Character *c) { return rs_pyrul_machival_pyrul_move_range(c); }
int pyrul_is_own_move(Character *c) { return rs_pyrul_machival_pyrul_is_own_move(c); }
bool pyrul_attack_test_class0(Character *c) { return rs_pyrul_machival_pyrul_attack_test_class0(c); }
bool pyrul_point_in_attack_cone(Character *c, boss_attack *move) { return rs_pyrul_machival_pyrul_point_in_attack_cone(c, move); }
bool pyrul_attack_test_class2(Character *c) { return rs_pyrul_machival_pyrul_attack_test_class2(c); }
void pyrul_resolve_hit(Character *c) { rs_pyrul_machival_pyrul_resolve_hit(c); }
int random_stun_duration() { return rs_pyrul_machival_random_stun_duration(); }
void cmd_machival_combat() { rs_pyrul_machival_cmd_machival_combat(); }
void machival_filter_target(Character *boss, boss_target *t) { rs_pyrul_machival_machival_filter_target(boss, t); }
bool machival_offense_point_reaches(Character *c, boss_attack *move) { return rs_pyrul_machival_machival_offense_point_reaches(c, move); }
void machival_reset_timers() { rs_pyrul_machival_machival_reset_timers(); }
void machival_find_teleports() { rs_pyrul_machival_machival_find_teleports(); }
void ai_state::machival_ai_idle() { rs_pyrul_machival_machival_ai_idle(this); }
void ai_state::machival_boss_load() { rs_pyrul_machival_machival_boss_load(this); }
void machival_init_move_tables() { rs_pyrul_machival_machival_init_move_tables(); }
void ai_state::machival_ai_frame() { rs_pyrul_machival_machival_ai_frame(this); }
void machival_count_targets_in_reach(Character *boss, int *in_reach, int *in_melee, int *in_move1, boss_target *list, int count)
{
    rs_pyrul_machival_machival_count_targets_in_reach(boss, in_reach, in_melee, in_move1, list, count);
}
int machival_pick_random_party_member() { return rs_pyrul_machival_machival_pick_random_party_member(); }
int ai_state::machival_ai_select_action() { return rs_pyrul_machival_machival_ai_select_action(this); }
void machival_set_attack_timer(int min_ms, int max_ms) { rs_pyrul_machival_machival_set_attack_timer(min_ms, max_ms); }
void machival_update_offense_points(Character *c) { rs_pyrul_machival_machival_update_offense_points(c); }
void ai_state::machival_cast_spell_at(int spell, vector3 *pos, int layer) { rs_pyrul_machival_machival_cast_spell_at(this, spell, pos, layer); }
void ai_state::machival_cast_spell(int spell, Character *target) { rs_pyrul_machival_machival_cast_spell(this, spell, target); }
void ai_state::machival_check_stage() { rs_pyrul_machival_machival_check_stage(this); }
void ai_state::machival_ai_melee(Character *target) { rs_pyrul_machival_machival_ai_melee(this, target); }
void machival_knock_down_party(Character *boss, Character *target) { rs_pyrul_machival_machival_knock_down_party(boss, target); }
int machival_get_attack_kind() { return rs_pyrul_machival_machival_get_attack_kind(); }
bool machival_attack_test(Character *c) { return rs_pyrul_machival_machival_attack_test(c); }
bool machival_collect_area_hits(Character *c) { return rs_pyrul_machival_machival_collect_area_hits(c); }
void machival_apply_area_hits(Character *c) { rs_pyrul_machival_machival_apply_area_hits(c); }
bool ai_state::machival_teleport(int index) { return rs_pyrul_machival_machival_teleport(this, index); }
void ai_state::machival_ai_special_move() { rs_pyrul_machival_machival_ai_special_move(this); }
void ai_state::machival_ai_wait_move_end() { rs_pyrul_machival_machival_ai_wait_move_end(this); }
void machival_unload() { rs_pyrul_machival_machival_unload(); }

#else // RUST_PYRUL_MACHIVAL_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

// Starts an outermost comparison: both units' state (every check-mode function may write some of it); the caller adds
// its character, out-parameters or the rand state, then calls rg_snap_save.
static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, pyrul);
    RG_SNAP_VAR(&snap, pyrul_move_1_0); RG_SNAP_VAR(&snap, pyrul_move_1_1); RG_SNAP_VAR(&snap, pyrul_move_1_2);
    RG_SNAP_VAR(&snap, pyrul_move_2_0); RG_SNAP_VAR(&snap, pyrul_move_2_1); RG_SNAP_VAR(&snap, pyrul_move_2_2);
    RG_SNAP_VAR(&snap, pyrul_move_2_3); RG_SNAP_VAR(&snap, pyrul_move_3_0); RG_SNAP_VAR(&snap, pyrul_move_3_1);
    RG_SNAP_VAR(&snap, pyrul_move_3_2); RG_SNAP_VAR(&snap, pyrul_move_3_3);
    RG_SNAP_VAR(&snap, machival);
    RG_SNAP_VAR(&snap, machival_move_melee); RG_SNAP_VAR(&snap, machival_move_1); RG_SNAP_VAR(&snap, machival_move_2);
    RG_SNAP_VAR(&snap, machival_move_3); RG_SNAP_VAR(&snap, machival_move_4); RG_SNAP_VAR(&snap, machival_move_5);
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
unsigned long long rust_pyrul_machival_differences() { return rg_total_diffs(&M); }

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

// The console's argument parser; the console's print.
void cmd_pyrul_stage() { TRACE_ONLY(F_CMD_PYRUL_STAGE, cpp_cmd_pyrul_stage()); }
void cmd_pyrul_combat() { TRACE_ONLY(F_CMD_PYRUL_COMBAT, cpp_cmd_pyrul_combat()); }
void cmd_machival_combat() { TRACE_ONLY(F_CMD_MACHIVAL_COMBAT, cpp_cmd_machival_combat()); }
// enter_combat, go_idle, set_mode (the AI).
void ai_state::pyrul_ai_idle() { TRACE_ONLY(F_PYRUL_AI_IDLE, cpp_ai(this)->cpp_pyrul_ai_idle()); }
void ai_state::machival_ai_idle() { TRACE_ONLY(F_MACH_AI_IDLE, cpp_ai(this)->cpp_machival_ai_idle()); }
// boss_ai_parse_table reads the table file.
void ai_state::pyrul_boss_load() { TRACE_ONLY(F_PYRUL_BOSS_LOAD, cpp_ai(this)->cpp_pyrul_boss_load()); }
void ai_state::machival_boss_load() { TRACE_ONLY(F_MACH_BOSS_LOAD, cpp_ai(this)->cpp_machival_boss_load()); }
// The combat approach / melee / close-in, go_idle; the target lists (boss_target_list_build: ai_score_target, the
// filters), the casts and the teleport.
void ai_state::pyrul_ai_frame() { TRACE_ONLY(F_PYRUL_AI_FRAME, cpp_ai(this)->cpp_pyrul_ai_frame()); }
int ai_state::pyrul_choose_attack() { TRACE_ONLY(F_PYRUL_CHOOSE_ATTACK, cpp_ai(this)->cpp_pyrul_choose_attack()); }
void ai_state::machival_ai_frame() { TRACE_ONLY(F_MACH_AI_FRAME, cpp_ai(this)->cpp_machival_ai_frame()); }
int ai_state::machival_ai_select_action() { TRACE_ONLY(F_MACH_AI_SELECT_ACTION, cpp_ai(this)->cpp_machival_ai_select_action()); }
// Spells: missiles, ground effects, casts; pushback (disable_2f).
void pyrul_fire_attack(Character *boss, Character *target) { TRACE_ONLY(F_PYRUL_FIRE_ATTACK, cpp_pyrul_fire_attack(boss, target)); }
// living_combat_test_defense rolls the defence (the combat records); living_combat_resolve_hit_vs: damage.
bool pyrul_attack_test_class0(Character *c) { TRACE_ONLY(F_PYRUL_ATTACK_TEST_CLASS0, cpp_pyrul_attack_test_class0(c)); }
bool pyrul_attack_test_class2(Character *c) { TRACE_ONLY(F_PYRUL_ATTACK_TEST_CLASS2, cpp_pyrul_attack_test_class2(c)); }
void pyrul_resolve_hit(Character *c) { TRACE_ONLY(F_PYRUL_RESOLVE_HIT, cpp_pyrul_resolve_hit(c)); }
bool machival_attack_test(Character *c) { TRACE_ONLY(F_MACH_ATTACK_TEST, cpp_machival_attack_test(c)); }
bool machival_collect_area_hits(Character *c) { TRACE_ONLY(F_MACH_COLLECT_AREA_HITS, cpp_machival_collect_area_hits(c)); }
void machival_apply_area_hits(Character *c) { TRACE_ONLY(F_MACH_APPLY_AREA_HITS, cpp_machival_apply_area_hits(c)); }
// play_move and the cast goals.
void ai_state::machival_cast_spell_at(int spell, vector3 *pos, int layer)
{
    TRACE_ONLY(F_MACH_CAST_SPELL_AT, cpp_ai(this)->cpp_machival_cast_spell_at(spell, pos, layer));
}
void ai_state::machival_cast_spell(int spell, Character *target)
{
    TRACE_ONLY(F_MACH_CAST_SPELL, cpp_ai(this)->cpp_machival_cast_spell(spell, target));
}
// combat.update, claim_attack_slot, alert_guards_of_target.
void ai_state::machival_ai_melee(Character *target) { TRACE_ONLY(F_MACH_AI_MELEE, cpp_ai(this)->cpp_machival_ai_melee(target)); }
// play_move, set_mode, set_6ac, the multiplayer message; the move and position of the boss.
bool ai_state::machival_teleport(int index) { TRACE_ONLY(F_MACH_TELEPORT, cpp_ai(this)->cpp_machival_teleport(index)); }
void ai_state::machival_ai_special_move() { TRACE_ONLY(F_MACH_AI_SPECIAL_MOVE, cpp_ai(this)->cpp_machival_ai_special_move()); }
void ai_state::machival_ai_wait_move_end() { TRACE_ONLY(F_MACH_AI_WAIT_MOVE_END, cpp_ai(this)->cpp_machival_ai_wait_move_end()); }

// ---- The check-mode functions ---------------------------------------------------------------------------------------

// *t (is_attacking, is_combat_sub16, distance_between_edges read only).
void pyrul_target_filter(Character *boss, boss_target *t)
{
    CHECK_VOID(F_PYRUL_TARGET_FILTER, rg_snap_add(&snap, "*t", t, sizeof *t), rs_pyrul_machival_pyrul_target_filter(boss, t),
               cpp_pyrul_target_filter(boss, t));
}
void pyrul_timer_a_reset(Character *ch)
{
    CHECK_VOID(F_PYRUL_TIMER_A_RESET, (void)0, rs_pyrul_machival_pyrul_timer_a_reset(ch), cpp_pyrul_timer_a_reset(ch));
}
void pyrul_timer_b_reset(Character *ch)
{
    CHECK_VOID(F_PYRUL_TIMER_B_RESET, (void)0, rs_pyrul_machival_pyrul_timer_b_reset(ch), cpp_pyrul_timer_b_reset(ch));
}
void pyrul_stage1_reset(Character *ch)
{
    CHECK_VOID(F_PYRUL_STAGE1_RESET, (void)0, rs_pyrul_machival_pyrul_stage1_reset(ch), cpp_pyrul_stage1_reset(ch));
}
void pyrul_unload() { CHECK_VOID(F_PYRUL_UNLOAD, (void)0, rs_pyrul_machival_pyrul_unload(), cpp_pyrul_unload()); }
void pyrul_init_move_ptrs()
{
    CHECK_VOID(F_PYRUL_INIT_MOVE_PTRS, (void)0, rs_pyrul_machival_pyrul_init_move_ptrs(), cpp_pyrul_init_move_ptrs());
}
// `pyrul` and the owner; the call that goes idle runs the C++ alone.
void ai_state::pyrul_check_stage()
{
    if (owner->hp <= 0.0f && (game_flags & GF_CUTSCENE) && !(owner->flags & CF_HIDDEN))
        TRACE_ONLY(F_PYRUL_CHECK_STAGE, cpp_ai(this)->cpp_pyrul_check_stage());
    CHECK_VOID(F_PYRUL_CHECK_STAGE, ck_char(owner, "owner"), rs_pyrul_machival_pyrul_check_stage(this),
               cpp_ai(this)->cpp_pyrul_check_stage());
}
void pyrul_timer_set_random(int min_ms, int max_ms)
{
    CHECK_VOID(F_PYRUL_TIMER_SET_RANDOM, rg_snap_rand(&snap), rs_pyrul_machival_pyrul_timer_set_random(min_ms, max_ms),
               cpp_pyrul_timer_set_random(min_ms, max_ms));
}
// The offense points in `pyrul` (get_bone_world_transform writes only its out-parameters, locals here).
void pyrul_update_attack_points(Character *ch)
{
    CHECK_VOID(F_PYRUL_UPDATE_ATTACK_POINTS, (void)0, rs_pyrul_machival_pyrul_update_attack_points(ch),
               cpp_pyrul_update_attack_points(ch));
}
// The casts (spells 0x4d-0x4f: a cast goal or perform_spell_cast) run the C++ alone; the rest is compared.
bool pyrul_cast_special(Character *ch, int anim)
{
    boss_attack *m = pyrul_cur_move;
    if (m && (m->spell == 0x4d || m->spell == 0x4e || m->spell == 0x4f))
        TRACE_ONLY(F_PYRUL_CAST_SPECIAL, cpp_pyrul_cast_special(ch, anim));
    CHECK_INT(F_PYRUL_CAST_SPECIAL, bool, (void)0, rs_pyrul_machival_pyrul_cast_special(ch, anim), cpp_pyrul_cast_special(ch, anim));
}
void pyrul_get_missile_origin(Character *ch, matrix *orient, vector3 *pos)
{
    CHECK_VOID(F_PYRUL_GET_MISSILE_ORIGIN,
               (rg_snap_add(&snap, "*orient", orient, sizeof *orient), rg_snap_add(&snap, "*pos", pos, sizeof *pos)),
               rs_pyrul_machival_pyrul_get_missile_origin(ch, orient, pos), cpp_pyrul_get_missile_origin(ch, orient, pos));
}
// A float result: compared by bits (rg_ck_f).
float pyrul_move_range(Character *ch)
{
    NESTED(F_PYRUL_MOVE_RANGE, cpp_pyrul_move_range(ch));
    rg_check c;
    ck_begin(&c, F_PYRUL_MOVE_RANGE);
    rg_snap_save(&snap);
    float r = rs_pyrul_machival_pyrul_move_range(ch);
    ck_mid(&c);
    float k = cpp_pyrul_move_range(ch);
    rg_ck_f(&c, "result", r, k);
    ck_end(&c);
    return k;
}
int pyrul_is_own_move(Character *ch)
{
    CHECK_INT(F_PYRUL_IS_OWN_MOVE, int, (void)0, rs_pyrul_machival_pyrul_is_own_move(ch), cpp_pyrul_is_own_move(ch));
}
bool pyrul_point_in_attack_cone(Character *ch, boss_attack *move)
{
    CHECK_INT(F_PYRUL_POINT_IN_ATTACK_CONE, bool, (void)0, rs_pyrul_machival_pyrul_point_in_attack_cone(ch, move),
              cpp_pyrul_point_in_attack_cone(ch, move));
}
// rand_int_range draws frand (the rand state).
int random_stun_duration()
{
    CHECK_INT(F_RANDOM_STUN_DURATION, int, rg_snap_rand(&snap), rs_pyrul_machival_random_stun_duration(), cpp_random_stun_duration());
}
// *t; machival_offense_point_reaches is this module's (nested: the C++).
void machival_filter_target(Character *boss, boss_target *t)
{
    CHECK_VOID(F_MACH_FILTER_TARGET, rg_snap_add(&snap, "*t", t, sizeof *t), rs_pyrul_machival_machival_filter_target(boss, t),
               cpp_machival_filter_target(boss, t));
}
bool machival_offense_point_reaches(Character *ch, boss_attack *move)
{
    CHECK_INT(F_MACH_OFFENSE_POINT_REACHES, bool, (void)0, rs_pyrul_machival_machival_offense_point_reaches(ch, move),
              cpp_machival_offense_point_reaches(ch, move));
}
void machival_reset_timers()
{
    CHECK_VOID(F_MACH_RESET_TIMERS, rg_snap_rand(&snap), rs_pyrul_machival_machival_reset_timers(), cpp_machival_reset_timers());
}
// navpoint_find reads the level's navpoints.
void machival_find_teleports()
{
    CHECK_VOID(F_MACH_FIND_TELEPORTS, (void)0, rs_pyrul_machival_machival_find_teleports(), cpp_machival_find_teleports());
}
void machival_init_move_tables()
{
    CHECK_VOID(F_MACH_INIT_MOVE_TABLES, (void)0, rs_pyrul_machival_machival_init_move_tables(), cpp_machival_init_move_tables());
}
// The three counts (the caller's locals).
void machival_count_targets_in_reach(Character *boss, int *in_reach, int *in_melee, int *in_move1, boss_target *list, int count)
{
    CHECK_VOID(F_MACH_COUNT_TARGETS_IN_REACH,
               (rg_snap_add(&snap, "*in_reach", in_reach, sizeof *in_reach), rg_snap_add(&snap, "*in_melee", in_melee, sizeof *in_melee),
                rg_snap_add(&snap, "*in_move1", in_move1, sizeof *in_move1)),
               rs_pyrul_machival_machival_count_targets_in_reach(boss, in_reach, in_melee, in_move1, list, count),
               cpp_machival_count_targets_in_reach(boss, in_reach, in_melee, in_move1, list, count));
}
int machival_pick_random_party_member()
{
    CHECK_INT(F_MACH_PICK_RANDOM_PARTY_MEMBER, int, rg_snap_rand(&snap), rs_pyrul_machival_machival_pick_random_party_member(),
              cpp_machival_pick_random_party_member());
}
void machival_set_attack_timer(int min_ms, int max_ms)
{
    CHECK_VOID(F_MACH_SET_ATTACK_TIMER, rg_snap_rand(&snap), rs_pyrul_machival_machival_set_attack_timer(min_ms, max_ms),
               cpp_machival_set_attack_timer(min_ms, max_ms));
}
void machival_update_offense_points(Character *ch)
{
    CHECK_VOID(F_MACH_UPDATE_OFFENSE_POINTS, (void)0, rs_pyrul_machival_machival_update_offense_points(ch),
               cpp_machival_update_offense_points(ch));
}
void ai_state::machival_check_stage()
{
    CHECK_VOID(F_MACH_CHECK_STAGE, (void)0, rs_pyrul_machival_machival_check_stage(this), cpp_ai(this)->cpp_machival_check_stage());
}
// The knock-down move (spell 0x3b: frand, knock_down) runs the C++ alone; any other move returns at once (compared).
void machival_knock_down_party(Character *boss, Character *target)
{
    boss_attack *m = machival_current_move;
    if (m && m->spell == 0x3b)
        TRACE_ONLY(F_MACH_KNOCK_DOWN_PARTY, cpp_machival_knock_down_party(boss, target));
    CHECK_VOID(F_MACH_KNOCK_DOWN_PARTY, (void)0, rs_pyrul_machival_machival_knock_down_party(boss, target),
               cpp_machival_knock_down_party(boss, target));
}
int machival_get_attack_kind()
{
    CHECK_INT(F_MACH_GET_ATTACK_KIND, int, (void)0, rs_pyrul_machival_machival_get_attack_kind(), cpp_machival_get_attack_kind());
}
void machival_unload() { CHECK_VOID(F_MACH_UNLOAD, (void)0, rs_pyrul_machival_machival_unload(), cpp_machival_unload()); }

#endif // RUST_PYRUL_MACHIVAL_CHECK

#endif // RUST_PYRUL_MACHIVAL_RETIRED
#endif // RUST_PYRUL_MACHIVAL
