// The Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/small_bosses.md, 2026-12-14): the glue of the module
// small_bosses (game/unnamed_murod_0x4c5140.cpp, game/unnamed_murod_oni_0x4c5c20.cpp,
// game/unnamed_giant_salamanka_0x4c8030.cpp: the Murod, the Murod Oni and the Giant Salamanka) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_SMALL_BOSSES. Not original code.
//
// --rust (RUST_SMALL_BOSSES): each of the units' 51 public names forwards to the Rust export rs_<name>
// (src/rust/pathfinding/src/small_bosses.rs); the C++ bodies, renamed cpp_<name> in the units, are linked but not
// called. The Rust's call counters (and five event counters of the original's out-of-range accesses) are logged every
// 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_SMALL_BOSSES_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 20 trace-only functions run the C++ only: they change AI modes (ai_state::set_mode, go_idle, enter_combat:
//     the handle-slot pool, the combat target), play moves, cast spells, fire missiles, resolve hits, read the boss
//     tables (boss_ai_parse_table), take console input, release a bitmap, or build target lists through other modules
//     (boss_target_list_build: ai_score_target, the filters). Their test is the frame-by-frame state trace of the
//     --rust build against the plain build (docs/future/repeatable-runs.md) and tools/rust-small_bosses-difftest.mjs.
//   - the 31 check-mode functions run both sides. Only the outermost entry compares (the depth guard sends nested
//     calls straight to the C++ body, counted as C++ calls). One outermost call: the state the function can write is
//     saved (always the three units' state: the Murod's globals, `murod_oni` and its move pointers, `gsal` and its
//     bitmap; per function the character, the out-parameters, the boss_target, the rand state), the Rust runs, its
//     state is kept and the saved state written back, the C++ runs and its state stays, then return values and state
//     are compared bytewise. Differences go to experimental.log ("rust small_bosses: <name> differs ..."; the first 10
//     per function, then every 1000th).
//   - giant_salamanka_check_stage is compared except in the call that goes idle (HP <= 0 in a cutscene, not yet
//     hidden: go_idle changes the AI); that call runs the C++ alone (counted as a C++ call).
//   Calls out of the units made by the check-mode functions, run twice: living_from_handle, charinfo_find_anim,
//   navpoint_find, get_max_stat, has_status, move_finished, is_attacking / is_combat_sub16, distance_between_edges,
//   GameTimer::elapsed (read only); GameTimer::SetTimeout (writes the timer only, inside the snapshot); frand / rand
//   through the rand state (saved and restored); matrix::set_from_angles (the matrix module: writes the character's
//   orientation, inside the snapshot); vector3::normalize_safe_length (a local); character_instance's
//   get_bone_world_transform (the character_instance module; writes the out-parameters, which are inside the
//   snapshot or locals). Other modules nested in a small_bosses comparison run under their own depth guards.
#ifdef RUST_SMALL_BOSSES
#ifndef RUST_SMALL_BOSSES_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/small_bosses.rs, the public names tools/retire-aliases/small_bosses.txt

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/small_bosses_rust.h"
#include "engine/ai/pathfinding.h"
#include "engine/effects/fx.h"
#include "levelscripts/script_internal.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/ca/character.h"
#include "summoner/summoner.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_MUROD_START_LEAP, F_MUROD_AI_LEAP, F_MUROD_END_MOVE, F_MUROD_TRY_SELF_HEAL, F_MUROD_CAST_SPELL, F_MUROD_AI_IDLE,
    F_MUROD_UNLOAD, F_MUROD_BOSS_LOAD, F_MUROD_CHECK_STAGE, F_MUROD_SELECT_ACTION, F_MUROD_SET_ATTACK_TIMER,
    F_MUROD_AI_FRAME, F_MUROD_FILTER_TARGET,
    F_ONI_AI_IDLE, F_ONI_BOSS_LOAD, F_ONI_INIT_MOVE_TABLES, F_ONI_INIT_TIMERS, F_ONI_SELECT_ACTION,
    F_ONI_UPDATE_OFFENSE_POINTS, F_ONI_SET_ATTACK_TIMER, F_ONI_AI_FRAME, F_ONI_EVALUATE_TARGET,
    F_ONI_OFFENSE_POINT_REACHES, F_ONI_GET_ATTACK_KIND, F_ONI_COLLECT_AREA_HITS, F_ONI_APPLY_AREA_HITS,
    F_ONI_MOVE_IS_KICK, F_ONI_UNLOAD, F_ONI_CHECK_STAGE, F_ONI_FIRE_ATTACK, F_ONI_CAST_SPECIAL,
    F_CMD_GS_STAGE, F_CMD_GSAL_COMBAT, F_SET_LOCOMOTION_ANIMS, F_GSAL_PLACE_BOSS1, F_GSAL_PLACE_BOSS2,
    F_GSAL_PLACE_BOSS3, F_GSAL_SET_FLINCH, F_GSAL_BOSS_LOAD, F_GSAL_FREE_BITMAP, F_GSAL_CHECK_STAGE, F_GSAL_AI_IDLE,
    F_GSAL_AI_FRAME, F_GSAL_SELECT_ACTION, F_GSAL_GET_MISSILE_BONE, F_GSAL_MOVE_HAS_SPELL, F_GSAL_FIRE_ATTACK,
    F_GSAL_MOVE_PUSHES, F_GSAL_MOVE_KNOCKS_DOWN, F_GSAL_TARGET_IN_REACH, F_GSAL_STAGE_ATTACK_ENABLED,
    F_COUNT
};
static_assert(F_COUNT == RS_SB_FUNCTIONS, "rust_small_bosses: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "murod_start_leap", "murod_ai_leap", "murod_end_move", "murod_try_self_heal", "murod_cast_spell", "murod_ai_idle",
    "murod_unload", "murod_boss_load", "murod_check_stage", "murod_ai_select_action", "murod_set_attack_timer",
    "murod_ai_frame", "murod_filter_target",
    "murod_oni_ai_idle", "murod_oni_boss_load", "murod_oni_init_move_tables", "murod_oni_init_timers",
    "murod_oni_ai_select_action", "murod_oni_update_offense_points", "murod_oni_set_attack_timer", "murod_oni_ai_frame",
    "murod_oni_evaluate_target", "murod_oni_offense_point_reaches", "murod_oni_get_attack_kind",
    "murod_oni_collect_area_hits", "murod_oni_apply_area_hits", "murod_oni_move_is_kick", "murod_oni_unload",
    "murod_oni_check_stage", "murod_oni_fire_attack", "murod_oni_cast_special",
    "cmd_gs_stage", "cmd_gsal_combat", "character_set_locomotion_anims", "giant_salamanka_place_boss1",
    "giant_salamanka_place_boss2", "giant_salamanka_place_boss3", "giant_salamanka_set_flinch",
    "giant_salamanka_boss_load", "giant_salamanka_free_bitmap", "giant_salamanka_check_stage",
    "giant_salamanka_ai_idle", "giant_salamanka_ai_frame", "giant_salamanka_ai_select_action",
    "giant_salamanka_get_missile_bone", "giant_salamanka_move_has_spell", "giant_salamanka_fire_attack",
    "giant_salamanka_move_pushes", "giant_salamanka_move_knocks_down", "giant_salamanka_target_in_reach",
    "giant_salamanka_stage_attack_enabled",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 1, 0, 1,                       // Murod
    0, 0, 1, 1, 0, 1, 1, 0, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1,        // Murod Oni
    0, 0, 1, 1, 1, 1, 1, 0, 0, 1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 1,  // Giant Salamanka
};

// ---- The shims (the Rust's calls out of the units) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_SMALL_BOSSES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *rs_cb_sb_living_from_handle(int h) { return living_from_handle(h); }
void rs_cb_sb_process_command(int types) { process_command(types); }
void rs_cb_sb_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
float rs_cb_sb_frand() { return frand(); }
int rs_cb_sb_rand() { return rand(); }
void rs_cb_sb_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
bool rs_cb_sb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
int rs_cb_sb_timer_remaining(GameTimer *t) { return t->GetRemainingTime(); }
int rs_cb_sb_ai_set_mode(ai_state *s, int mode, int sub) { return s->set_mode(mode, sub); }
void rs_cb_sb_ai_go_idle(ai_state *s) { s->go_idle(); }
void rs_cb_sb_ai_enter_combat(ai_state *s) { s->enter_combat(); }
int rs_cb_sb_ai_count_attackers(ai_state *s) { return s->count_attackers(); }
bool rs_cb_sb_ai_combat_approach(ai_state *s, Character *t) { return s->combat_approach(t); }
void rs_cb_sb_ai_combat_melee_attack(ai_state *s, Character *t) { s->combat_melee_attack(t); }
void rs_cb_sb_ai_combat_close_in(ai_state *s, Character *t) { s->combat_close_in(t); }
void rs_cb_sb_ai_claim_attack_slot(ai_state *s, Character *self, Character *attacker, int ms, int slot)
{
    s->claim_attack_slot(self, attacker, ms, slot);
}
void rs_cb_sb_ai_alert_guards(ai_state *s, Character *attacker) { s->alert_guards_of_target(attacker); }
int rs_cb_sb_ai_add_cast_at_target(ai_state *s, int spell, Character *target, int priority)
{
    return s->add_cast_at_target(spell, target, priority);
}
bool rs_cb_sb_ai_is_attacking(ai_state *s) { return s->is_attacking(); }
bool rs_cb_sb_ai_is_combat_sub16(ai_state *s) { return s->is_combat_sub16(); }
#endif
bool rs_cb_sb_combat_is_busy(Character *c) { return c->combat.is_busy(); }
bool rs_cb_sb_combat_update(Character *c, int move_id) { return c->combat.update(move_id); }
bool rs_cb_sb_combat_test_defense(living_combat *a, living_combat *b) { return living_combat_test_defense(a, b); }
bool rs_cb_sb_combat_resolve_hit_vs(living_combat *a, living_combat *b) { return living_combat_resolve_hit_vs(a, b); }
#ifndef RUST_SMALL_BOSSES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_sb_has_status(Character *c, int status) { return c->has_status(status); }
void *rs_cb_sb_get_current_move(Character *c) { return c->get_current_move(); }
move_info *rs_cb_sb_find_move(Character *c, int category, int id) { return c->find_move(category, id); }
int rs_cb_sb_play_move(Character *c, int move, float speed, bool keep, bool clear_actions, bool held)
{
    return c->play_move(move, speed, keep, clear_actions, held);
}
bool rs_cb_sb_move_finished(Character *c, int move) { return c->move_finished(move); }
void rs_cb_sb_set_6ac(Character *c, float v) { c->set_6ac(v); }
void rs_cb_sb_find_ground(Character *c) { c->find_ground(); }
int rs_cb_sb_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
float rs_cb_sb_distance_between_edges(Character *c, Character *other, bool a, int b) { return c->distance_between_edges(other, a, b); }
float rs_cb_sb_get_anim_elapsed(character_instance *inst, int anim) { return inst->get_anim_elapsed(anim); }
int rs_cb_sb_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }
void rs_cb_sb_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient,
                                   vector3 *out_pos)
{
    c->instance->get_bone_world_transform(bone, inst_orient, inst_pos, out_orient, out_pos);
}
void rs_cb_sb_set_from_forward(matrix *m, const vector3 *fwd) { m->set_from_forward(*fwd); }
void rs_cb_sb_set_from_angles(matrix *m, float p, float b, float h) { m->set_from_angles(p, b, h); }
float rs_cb_sb_normalize_length(vector3 *v) { return v->normalize_length(); }
float rs_cb_sb_normalize_safe_length(vector3 *v) { return v->normalize_safe_length(); }
bool rs_cb_sb_pf_point_is_navigable(const vector3 *pos, int size, int layer) { return pf_point_is_navigable(pos, size, layer); }
int rs_cb_sb_fx_count_spells_1a_1d_4e() { return fx_count_spells_1a_1d_4e(); }
int rs_cb_sb_fx_create_missile(int spell, const vector3 *start, const matrix *orient, int caster, int target)
{
    return fx_create_missile(spell, start, orient, caster, target);
}
int rs_cb_sb_boss_target_list_build(Character *boss, boss_target *list, boss_threat *table) { return boss_target_list_build(boss, list, table); }
int rs_cb_sb_boss_target_list_pick(boss_target *list, int count, boss_threat *table, int cur, bool exclude_cur, unsigned mask)
{
    return boss_target_list_pick(list, count, table, cur, exclude_cur, mask);
}
int rs_cb_sb_boss_target_list_find(boss_target *list, int count, int handle) { return boss_target_list_find(list, count, handle); }
const char *rs_cb_sb_offense_point_name(int i) { return offense_point_name(i); }
void rs_cb_sb_boss_ai_parse_table(const char *name, int stages, boss_attack (*table)[BOSS_MAX_OFFENSE_POINTS], int n)
{
    boss_ai_parse_table(name, stages, table, n);
}
int rs_cb_sb_charinfo_find_anim(char_info *info, const char *name) { return charinfo_find_anim(info, name); }
navpoint *rs_cb_sb_navpoint_find(const char *name) { return navpoint_find(name); }
void rs_cb_sb_bm_release(int bm) { bm_release(bm); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "small_bosses", F_COUNT, fn_names, rs_small_bosses_counters, fn_checked);

#ifdef RUST_SMALL_BOSSES_CHECK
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
// only; 0 expected in the game, small_bosses.md).
static const char *events_text()
{
    static char buf[256];
    snprintf(buf, sizeof buf, "; events (Rust): murod members>5 %llu, oni area hits>5 %llu, gsal candidates>5 %llu, "
             "gsal flinch stage out of 1-3 %llu, gsal stage out of 1-3 %llu",
             rs_small_bosses_counters[RS_SB_EV_MUROD_MEMBERS], rs_small_bosses_counters[RS_SB_EV_ONI_AREA_HITS],
             rs_small_bosses_counters[RS_SB_EV_GSAL_CANDIDATES], rs_small_bosses_counters[RS_SB_EV_GSAL_FLINCH],
             rs_small_bosses_counters[RS_SB_EV_GSAL_STAGE]);
    return buf;
}
// Six functions per line, "(c)" / "(t)" tags, the trace-only functions left out of the check build's Rust NOT CALLED
// line (README "Shared helpers").
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", events_text()); }

void rust_small_bosses_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        if (check_build)
            exp_log("rust small_bosses: check mode (--rust-check): the Murod, Murod Oni and Giant Salamanka units' %d "
                    "check-mode functions run the Rust and the C++ (the C++ result is used); their %d trace-only functions "
                    "run the C++ alone", count_checked(), F_COUNT - count_checked());
        else
            exp_log("rust small_bosses: --rust: the Murod, Murod Oni and Giant Salamanka units' %d functions run in Rust",
                    F_COUNT);
        break;
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", events_text());
        break;
    }
}
#else
void rust_small_bosses_frame() {}
#endif // FIXED_BUILD

void rust_small_bosses_level_loaded() {}

static ai_state_sb_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_sb_cpp, s); }

#ifndef RUST_SMALL_BOSSES_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

bool ai_state::murod_start_leap() { return rs_murod_start_leap(this); }
void ai_state::murod_ai_leap() { rs_murod_ai_leap(this); }
void ai_state::murod_end_move() { rs_murod_end_move(this); }
bool ai_state::murod_try_self_heal() { return rs_murod_try_self_heal(this); }
void ai_state::murod_cast_spell(int spell, Character *target) { rs_murod_cast_spell(this, spell, target); }
void ai_state::murod_ai_idle() { rs_murod_ai_idle(this); }
void murod_unload() { rs_murod_unload(); }
void ai_state::murod_boss_load() { rs_murod_boss_load(this); }
void ai_state::murod_check_stage() { rs_murod_check_stage(this); }
int ai_state::murod_ai_select_action() { return rs_murod_ai_select_action(this); }
void murod_set_attack_timer(int min_ms, int max_ms) { rs_murod_set_attack_timer(min_ms, max_ms); }
void ai_state::murod_ai_frame() { rs_murod_ai_frame(this); }
void murod_filter_target(Character *boss, boss_target *t) { rs_murod_filter_target(boss, t); }
void ai_state::murod_oni_ai_idle() { rs_murod_oni_ai_idle(this); }
void ai_state::murod_oni_boss_load() { rs_murod_oni_boss_load(this); }
void murod_oni_init_move_tables() { rs_murod_oni_init_move_tables(); }
void murod_oni_init_timers(Character *c) { rs_murod_oni_init_timers(c); }
int ai_state::murod_oni_ai_select_action() { return rs_murod_oni_ai_select_action(this); }
void murod_oni_update_offense_points(Character *c) { rs_murod_oni_update_offense_points(c); }
void murod_oni_set_attack_timer(int min_ms, int max_ms) { rs_murod_oni_set_attack_timer(min_ms, max_ms); }
void ai_state::murod_oni_ai_frame() { rs_murod_oni_ai_frame(this); }
void murod_oni_evaluate_target(Character *boss, boss_target *t) { rs_murod_oni_evaluate_target(boss, t); }
bool murod_oni_offense_point_reaches(Character *c, boss_attack *move) { return rs_murod_oni_offense_point_reaches(c, move); }
int murod_oni_get_attack_kind(Character *c) { return rs_murod_oni_get_attack_kind(c); }
bool murod_oni_collect_area_hits(Character *c) { return rs_murod_oni_collect_area_hits(c); }
void murod_oni_apply_area_hits(Character *c) { rs_murod_oni_apply_area_hits(c); }
bool murod_oni_move_is_kick() { return rs_murod_oni_move_is_kick(); }
void murod_oni_unload() { rs_murod_oni_unload(); }
void ai_state::murod_oni_check_stage() { rs_murod_oni_check_stage(this); }
void murod_oni_fire_attack(Character *boss, Character *target) { rs_murod_oni_fire_attack(boss, target); }
bool murod_oni_cast_special(Character *c, int anim) { return rs_murod_oni_cast_special(c, anim); }
void cmd_gs_stage() { rs_cmd_gs_stage(); }
void cmd_gsal_combat() { rs_cmd_gsal_combat(); }
void character_set_locomotion_anims(Character *c, int anim) { rs_character_set_locomotion_anims(c, anim); }
void giant_salamanka_place_boss1(Character *c) { rs_giant_salamanka_place_boss1(c); }
void giant_salamanka_place_boss2(Character *c) { rs_giant_salamanka_place_boss2(c); }
void giant_salamanka_place_boss3(Character *c) { rs_giant_salamanka_place_boss3(c); }
void giant_salamanka_set_flinch(move_info *moves) { rs_giant_salamanka_set_flinch(moves); }
void ai_state::giant_salamanka_boss_load() { rs_giant_salamanka_boss_load(this); }
void giant_salamanka_free_bitmap() { rs_giant_salamanka_free_bitmap(); }
void ai_state::giant_salamanka_check_stage() { rs_giant_salamanka_check_stage(this); }
void ai_state::giant_salamanka_ai_idle() { rs_giant_salamanka_ai_idle(this); }
void ai_state::giant_salamanka_ai_frame() { rs_giant_salamanka_ai_frame(this); }
int ai_state::giant_salamanka_ai_select_action() { return rs_giant_salamanka_ai_select_action(this); }
void giant_salamanka_get_missile_bone(Character *c, matrix *orient, vector3 *pos) { rs_giant_salamanka_get_missile_bone(c, orient, pos); }
bool giant_salamanka_move_has_spell(int handle, int anim) { return rs_giant_salamanka_move_has_spell(handle, anim); }
void giant_salamanka_fire_attack(Character *boss, Character *target) { rs_giant_salamanka_fire_attack(boss, target); }
bool giant_salamanka_move_pushes() { return rs_giant_salamanka_move_pushes(); }
bool giant_salamanka_move_knocks_down() { return rs_giant_salamanka_move_knocks_down(); }
int giant_salamanka_target_in_reach(Character *boss, Character *target) { return rs_giant_salamanka_target_in_reach(boss, target); }
bool giant_salamanka_stage_attack_enabled(int index) { return rs_giant_salamanka_stage_attack_enabled(index); }

#else // RUST_SMALL_BOSSES_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

// Starts an outermost comparison: the three units' state (every check-mode function may write some of it); the caller
// adds its character, out-parameters or the rand state, then calls rg_snap_save.
static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, murod_engaged);
    RG_SNAP_VAR(&snap, murod_threat_table);
    RG_SNAP_VAR(&snap, murod_target_handle);
    RG_SNAP_VAR(&snap, murod_casting_spell);
    RG_SNAP_VAR(&snap, murod_action22_count);
    RG_SNAP_VAR(&snap, murod_last_health);
    RG_SNAP_VAR(&snap, murod_move_anim);
    RG_SNAP_VAR(&snap, murod_leap_dest);
    RG_SNAP_VAR(&snap, murod_leap_dir);
    RG_SNAP_VAR(&snap, murod_attack_timer);
    RG_SNAP_VAR(&snap, murod_leap_timer);
    RG_SNAP_VAR(&snap, murod_heal_timer);
    RG_SNAP_VAR(&snap, murod_spell_timer);
    RG_SNAP_VAR(&snap, murod_oni);
    RG_SNAP_VAR(&snap, murod_oni_move_0); RG_SNAP_VAR(&snap, murod_oni_move_1); RG_SNAP_VAR(&snap, murod_oni_move_2);
    RG_SNAP_VAR(&snap, murod_oni_move_3); RG_SNAP_VAR(&snap, murod_oni_move_4);
    RG_SNAP_VAR(&snap, murod_oni_248c000);
    RG_SNAP_VAR(&snap, gsal);
    RG_SNAP_VAR(&snap, giant_salamanka_bitmap);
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
unsigned long long rust_small_bosses_differences() { return rg_total_diffs(&M); }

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

// set_mode, play_move, set_6ac (the AI, the animation): the leap and its end.
bool ai_state::murod_start_leap() { TRACE_ONLY(F_MUROD_START_LEAP, cpp_ai(this)->cpp_murod_start_leap()); }
void ai_state::murod_ai_leap() { TRACE_ONLY(F_MUROD_AI_LEAP, cpp_ai(this)->cpp_murod_ai_leap()); }
void ai_state::murod_end_move() { TRACE_ONLY(F_MUROD_END_MOVE, cpp_ai(this)->cpp_murod_end_move()); }
// play_move, add_cast_at_target (the AI's goals).
bool ai_state::murod_try_self_heal() { TRACE_ONLY(F_MUROD_TRY_SELF_HEAL, cpp_ai(this)->cpp_murod_try_self_heal()); }
void ai_state::murod_cast_spell(int spell, Character *target)
{
    TRACE_ONLY(F_MUROD_CAST_SPELL, cpp_ai(this)->cpp_murod_cast_spell(spell, target));
}
void ai_state::murod_ai_idle() { TRACE_ONLY(F_MUROD_AI_IDLE, cpp_ai(this)->cpp_murod_ai_idle()); }
// boss_target_list_build (ai_score_target, the filters), the leap and the casts.
int ai_state::murod_ai_select_action() { TRACE_ONLY(F_MUROD_SELECT_ACTION, cpp_ai(this)->cpp_murod_ai_select_action()); }
void ai_state::murod_ai_frame() { TRACE_ONLY(F_MUROD_AI_FRAME, cpp_ai(this)->cpp_murod_ai_frame()); }
void ai_state::murod_oni_ai_idle() { TRACE_ONLY(F_ONI_AI_IDLE, cpp_ai(this)->cpp_murod_oni_ai_idle()); }
// boss_ai_parse_table reads the table file.
void ai_state::murod_oni_boss_load() { TRACE_ONLY(F_ONI_BOSS_LOAD, cpp_ai(this)->cpp_murod_oni_boss_load()); }
int ai_state::murod_oni_ai_select_action() { TRACE_ONLY(F_ONI_SELECT_ACTION, cpp_ai(this)->cpp_murod_oni_ai_select_action()); }
void ai_state::murod_oni_ai_frame() { TRACE_ONLY(F_ONI_AI_FRAME, cpp_ai(this)->cpp_murod_oni_ai_frame()); }
// living_combat_test_defense rolls the defence (the combat records of the boss and the members, the combat module's).
bool murod_oni_collect_area_hits(Character *c) { TRACE_ONLY(F_ONI_COLLECT_AREA_HITS, cpp_murod_oni_collect_area_hits(c)); }
// living_combat_resolve_hit_vs: damage.
void murod_oni_apply_area_hits(Character *c) { TRACE_ONLY(F_ONI_APPLY_AREA_HITS, cpp_murod_oni_apply_area_hits(c)); }
// The console's argument parser; the console's print.
void cmd_gs_stage() { TRACE_ONLY(F_CMD_GS_STAGE, cpp_cmd_gs_stage()); }
void cmd_gsal_combat() { TRACE_ONLY(F_CMD_GSAL_COMBAT, cpp_cmd_gsal_combat()); }
void ai_state::giant_salamanka_boss_load() { TRACE_ONLY(F_GSAL_BOSS_LOAD, cpp_ai(this)->cpp_giant_salamanka_boss_load()); }
// bm_release (never reached: nothing loads the bitmap).
void giant_salamanka_free_bitmap() { TRACE_ONLY(F_GSAL_FREE_BITMAP, cpp_giant_salamanka_free_bitmap()); }
// combat.update, claim_attack_slot, alert_guards_of_target, set_mode, go_idle.
void ai_state::giant_salamanka_ai_frame() { TRACE_ONLY(F_GSAL_AI_FRAME, cpp_ai(this)->cpp_giant_salamanka_ai_frame()); }
// fx_create_missile.
void giant_salamanka_fire_attack(Character *boss, Character *target)
{
    TRACE_ONLY(F_GSAL_FIRE_ATTACK, cpp_giant_salamanka_fire_attack(boss, target));
}

// ---- The check-mode functions ---------------------------------------------------------------------------------------

void murod_unload() { CHECK_VOID(F_MUROD_UNLOAD, (void)0, rs_murod_unload(), cpp_murod_unload()); }
// The Murod's globals, the owner's flags; SetTimeout writes only the timers.
void ai_state::murod_boss_load()
{
    CHECK_VOID(F_MUROD_BOSS_LOAD, ck_char(owner, "owner"), rs_murod_boss_load(this), cpp_ai(this)->cpp_murod_boss_load());
}
void ai_state::murod_check_stage()
{
    CHECK_VOID(F_MUROD_CHECK_STAGE, (void)0, rs_murod_check_stage(this), cpp_ai(this)->cpp_murod_check_stage());
}
void murod_set_attack_timer(int min_ms, int max_ms)
{
    CHECK_VOID(F_MUROD_SET_ATTACK_TIMER, rg_snap_rand(&snap), rs_murod_set_attack_timer(min_ms, max_ms),
               cpp_murod_set_attack_timer(min_ms, max_ms));
}
void murod_filter_target(Character *boss, boss_target *t)
{
    CHECK_VOID(F_MUROD_FILTER_TARGET, rg_snap_add(&snap, "*t", t, sizeof *t), rs_murod_filter_target(boss, t),
               cpp_murod_filter_target(boss, t));
}
void murod_oni_init_move_tables()
{
    CHECK_VOID(F_ONI_INIT_MOVE_TABLES, (void)0, rs_murod_oni_init_move_tables(), cpp_murod_oni_init_move_tables());
}
void murod_oni_init_timers(Character *ch)
{
    CHECK_VOID(F_ONI_INIT_TIMERS, (void)0, rs_murod_oni_init_timers(ch), cpp_murod_oni_init_timers(ch));
}
// The offense points in `murod_oni` (get_bone_world_transform writes only its out-parameters, locals here).
void murod_oni_update_offense_points(Character *ch)
{
    CHECK_VOID(F_ONI_UPDATE_OFFENSE_POINTS, (void)0, rs_murod_oni_update_offense_points(ch), cpp_murod_oni_update_offense_points(ch));
}
void murod_oni_set_attack_timer(int min_ms, int max_ms)
{
    CHECK_VOID(F_ONI_SET_ATTACK_TIMER, rg_snap_rand(&snap), rs_murod_oni_set_attack_timer(min_ms, max_ms),
               cpp_murod_oni_set_attack_timer(min_ms, max_ms));
}
// *t; murod_oni_offense_point_reaches is this module's (nested: the C++).
void murod_oni_evaluate_target(Character *boss, boss_target *t)
{
    CHECK_VOID(F_ONI_EVALUATE_TARGET, rg_snap_add(&snap, "*t", t, sizeof *t), rs_murod_oni_evaluate_target(boss, t),
               cpp_murod_oni_evaluate_target(boss, t));
}
bool murod_oni_offense_point_reaches(Character *ch, boss_attack *move)
{
    CHECK_INT(F_ONI_OFFENSE_POINT_REACHES, bool, (void)0, rs_murod_oni_offense_point_reaches(ch, move),
              cpp_murod_oni_offense_point_reaches(ch, move));
}
int murod_oni_get_attack_kind(Character *ch)
{
    CHECK_INT(F_ONI_GET_ATTACK_KIND, int, (void)0, rs_murod_oni_get_attack_kind(ch), cpp_murod_oni_get_attack_kind(ch));
}
bool murod_oni_move_is_kick() { CHECK_INT(F_ONI_MOVE_IS_KICK, bool, (void)0, rs_murod_oni_move_is_kick(), cpp_murod_oni_move_is_kick()); }
void murod_oni_unload() { CHECK_VOID(F_ONI_UNLOAD, (void)0, rs_murod_oni_unload(), cpp_murod_oni_unload()); }
void ai_state::murod_oni_check_stage()
{
    CHECK_VOID(F_ONI_CHECK_STAGE, (void)0, rs_murod_oni_check_stage(this), cpp_ai(this)->cpp_murod_oni_check_stage());
}
void murod_oni_fire_attack(Character *boss, Character *target)
{
    CHECK_VOID(F_ONI_FIRE_ATTACK, (void)0, rs_murod_oni_fire_attack(boss, target), cpp_murod_oni_fire_attack(boss, target));
}
bool murod_oni_cast_special(Character *ch, int anim)
{
    CHECK_INT(F_ONI_CAST_SPECIAL, bool, (void)0, rs_murod_oni_cast_special(ch, anim), cpp_murod_oni_cast_special(ch, anim));
}
// The character's eight locomotion slots.
void character_set_locomotion_anims(Character *ch, int anim)
{
    CHECK_VOID(F_SET_LOCOMOTION_ANIMS, ck_char(ch, "character"), rs_character_set_locomotion_anims(ch, anim),
               cpp_character_set_locomotion_anims(ch, anim));
}
// The character's slots, position and orientation (set_from_angles: the matrix module's).
void giant_salamanka_place_boss1(Character *ch)
{
    CHECK_VOID(F_GSAL_PLACE_BOSS1, ck_char(ch, "character"), rs_giant_salamanka_place_boss1(ch), cpp_giant_salamanka_place_boss1(ch));
}
void giant_salamanka_place_boss2(Character *ch)
{
    CHECK_VOID(F_GSAL_PLACE_BOSS2, ck_char(ch, "character"), rs_giant_salamanka_place_boss2(ch), cpp_giant_salamanka_place_boss2(ch));
}
void giant_salamanka_place_boss3(Character *ch)
{
    CHECK_VOID(F_GSAL_PLACE_BOSS3, ck_char(ch, "character"), rs_giant_salamanka_place_boss3(ch), cpp_giant_salamanka_place_boss3(ch));
}
// The flinch slots of `gsal` (a stage digit outside 1-3 writes outside them: the game's table has 1-3).
void giant_salamanka_set_flinch(move_info *moves)
{
    CHECK_VOID(F_GSAL_SET_FLINCH, (void)0, rs_giant_salamanka_set_flinch(moves), cpp_giant_salamanka_set_flinch(moves));
}
// `gsal` and the owner (the placements); the call that goes idle runs the C++ alone.
void ai_state::giant_salamanka_check_stage()
{
    if (owner->hp <= 0.0f && (game_flags & GF_CUTSCENE) && !(owner->flags & CF_HIDDEN))
        TRACE_ONLY(F_GSAL_CHECK_STAGE, cpp_ai(this)->cpp_giant_salamanka_check_stage());
    CHECK_VOID(F_GSAL_CHECK_STAGE, ck_char(owner, "owner"), rs_giant_salamanka_check_stage(this),
               cpp_ai(this)->cpp_giant_salamanka_check_stage());
}
void ai_state::giant_salamanka_ai_idle()
{
    CHECK_VOID(F_GSAL_AI_IDLE, (void)0, rs_giant_salamanka_ai_idle(this), cpp_ai(this)->cpp_giant_salamanka_ai_idle());
}
// `gsal` (the offense points, the current move, the target) and the rand state (frand, rand).
int ai_state::giant_salamanka_ai_select_action()
{
    CHECK_INT(F_GSAL_SELECT_ACTION, int, rg_snap_rand(&snap), rs_giant_salamanka_ai_select_action(this),
              cpp_ai(this)->cpp_giant_salamanka_ai_select_action());
}
void giant_salamanka_get_missile_bone(Character *ch, matrix *orient, vector3 *pos)
{
    CHECK_VOID(F_GSAL_GET_MISSILE_BONE,
               (rg_snap_add(&snap, "*orient", orient, sizeof *orient), rg_snap_add(&snap, "*pos", pos, sizeof *pos)),
               rs_giant_salamanka_get_missile_bone(ch, orient, pos), cpp_giant_salamanka_get_missile_bone(ch, orient, pos));
}
bool giant_salamanka_move_has_spell(int handle, int anim)
{
    CHECK_INT(F_GSAL_MOVE_HAS_SPELL, bool, (void)0, rs_giant_salamanka_move_has_spell(handle, anim),
              cpp_giant_salamanka_move_has_spell(handle, anim));
}
bool giant_salamanka_move_pushes()
{
    CHECK_INT(F_GSAL_MOVE_PUSHES, bool, (void)0, rs_giant_salamanka_move_pushes(), cpp_giant_salamanka_move_pushes());
}
bool giant_salamanka_move_knocks_down()
{
    CHECK_INT(F_GSAL_MOVE_KNOCKS_DOWN, bool, (void)0, rs_giant_salamanka_move_knocks_down(), cpp_giant_salamanka_move_knocks_down());
}
int giant_salamanka_target_in_reach(Character *boss, Character *target)
{
    CHECK_INT(F_GSAL_TARGET_IN_REACH, int, (void)0, rs_giant_salamanka_target_in_reach(boss, target),
              cpp_giant_salamanka_target_in_reach(boss, target));
}
bool giant_salamanka_stage_attack_enabled(int index)
{
    CHECK_INT(F_GSAL_STAGE_ATTACK_ENABLED, bool, (void)0, rs_giant_salamanka_stage_attack_enabled(index),
              cpp_giant_salamanka_stage_attack_enabled(index));
}

#endif // RUST_SMALL_BOSSES_CHECK

#endif // RUST_SMALL_BOSSES_RETIRED
#endif // RUST_SMALL_BOSSES
