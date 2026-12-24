// The Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/ai_combat.md, 2026-12-14): the glue of the module
// ai_combat (game/unnamed_ai_combat_0x4bce60.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_AI_COMBAT. Not original code.
//
// --rust (RUST_AI_COMBAT): each of the unit's 28 ported public names forwards to the Rust export rs_<name>
// (src/rust/pathfinding/src/ai_combat.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not called.
// The Rust's call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_AI_COMBAT_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 16 trace-only functions run the C++ only: they find paths (the path-node pool), change modes (set_mode
//     releases handle slots, sends network messages), add or remove goals, claim attack slots, turn the owner, start
//     moves and combat updates, or call the boss AI; running them twice would change the game. Their test is the
//     frame-by-frame state trace of the --rust build against the plain build (docs/future/repeatable-runs.md) and the
//     out-of-game difftest (tools/rust-ai_combat-difftest.mjs).
//   - the 12 check-mode functions run both sides (Rust first): within_attack_radius, ai_score_support_targets,
//     choose_support_spell, rate_spell_targets, the seven consider_* and choose_offensive_spell. Only the outermost
//     entry compares (the depth guard sends nested calls straight to the C++ body, counted as C++ calls). Each
//     snapshot holds the records it can write (the list, an appended record, *out, the choice and its count and
//     total) and the rand state. Their callees are getters (Observed in the code, 2026-12-14): can_cast_spell
//     (spell_get_group, has_status, find_move, spell_on_cooldown, get_skill), GameTimer::elapsed /
//     GetRemainingTime, get_max_stat, status_active, has_status, get_team, living_from_handle, count_engaged_attackers
//     (goal_find), get_combat_style, is_attacking, get_resistance, spell_target_value, attack_rating (the combat
//     module's compared getter), fx_count_spells_1a_1d_4e; frand draws from the rand state, which the snapshot
//     restores. No other module's function that writes runs inside them, so nested calls of other units (the AI
//     units of rounds 1-3 calling in) find nothing their own snapshots do not cover.
#ifdef RUST_AI_COMBAT
#ifndef RUST_AI_COMBAT_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/ai_combat.rs, the public names tools/retire-aliases/ai_combat.txt

#include <string.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/ai_combat_rust.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/objects.h"
#include "engine/spells/spells.h"
#include "engine/effects/fx.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/summoner.h"
#include "summoner/gametarget.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_WITHIN_ATTACK_RADIUS, F_APPROACH_RANDOM_OFFSET, F_APPROACH_TARGET_POINT, F_APPROACH_ATTACK_SLOT,
    F_COMBAT_START_APPROACH, F_COMBAT_APPROACH, F_TOGGLE_READY_STANCE, F_CHASE_TARGET, F_COMBAT_CLOSE_IN,
    F_COMBAT_FACE_TARGET, F_COMBAT_MELEE_ATTACK, F_COMBAT_RANGED_ATTACK, F_COMBAT_FOLLOW_AND_STRIKE,
    F_COMBAT_CLOSE_STRIKE, F_SCORE_SUPPORT_TARGETS, F_CHOOSE_SUPPORT_SPELL, F_RATE_SPELL_TARGETS,
    F_CONSIDER_BLIND_OR_SILENCE, F_CONSIDER_AREA_SPELL, F_CONSIDER_POWER_LEECH, F_CONSIDER_DEATH, F_CONSIDER_POISON,
    F_CONSIDER_JADE_BEAM, F_CONSIDER_LIFE_DRAIN, F_CHOOSE_OFFENSIVE_SPELL, F_COMBAT_CAST_FRAME, F_ALERT_GUARDS,
    F_MODE_COMBAT_FRAME, F_COUNT
};
static_assert(F_COUNT == RS_AC_FUNCS, "rust_ai_combat: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "within_attack_radius", "approach_random_offset", "approach_target_point", "approach_attack_slot",
    "combat_start_approach", "combat_approach", "combat_toggle_ready_stance", "chase_target_until_in_range",
    "combat_close_in", "combat_face_target", "combat_melee_attack", "combat_ranged_attack", "combat_follow_and_strike",
    "combat_close_strike", "ai_score_support_targets", "choose_support_spell", "rate_spell_targets",
    "consider_blind_or_silence", "consider_area_spell", "consider_power_leech", "consider_death", "consider_poison",
    "consider_jade_beam", "consider_life_drain", "choose_offensive_spell", "combat_cast_frame", "alert_guards_of_target",
    "mode_combat_frame",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0,
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
// Character
#ifndef RUST_AI_COMBAT_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float rs_cb_ac_edges(Character *c, Character *o, bool a, int b) { return c->distance_between_edges(o, a, b); }
Character *rs_cb_ac_get_mount(Character *c) { return c->get_mount(); }
float rs_cb_ac_size_radius(Character *c) { return c->size_radius(); }
bool rs_cb_ac_get_attack_range(Character *c, float *out) { return c->get_attack_range(out); }
int rs_cb_ac_get_team(Character *c) { return c->get_team(); }
bool rs_cb_ac_has_status(Character *c, int id) { return c->has_status(id); }
bool rs_cb_ac_status_active(Character *c, int id) { return c->status_active(id); }
int rs_cb_ac_get_max_stat(Character *c, int s) { return c->get_max_stat(s); }
bool rs_cb_ac_can_cast_spell(Character *c, int spell) { return c->can_cast_spell(spell); }
bool rs_cb_ac_is_badly_hurt(Character *c) { return c->is_badly_hurt(); }
move_info *rs_cb_ac_find_move(Character *c, int cat, int id) { return c->find_move(cat, id); }
#endif
// The C++ passes the move pointer truncated to int (combat_toggle_ready_stance): kept.
int rs_cb_ac_play_move(Character *c, move_info *m, float speed, bool keep, bool clear, bool held)
{
    return c->play_move((int)(intptr_t)m, speed, keep, clear, held);
}
#ifndef RUST_AI_COMBAT_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_ac_move_finished(Character *c, int m) { return c->move_finished(m); }
int rs_cb_ac_move_trigger_fired(Character *c, int trigger, bool latch) { return c->move_trigger_fired(trigger, latch); }
move_info *rs_cb_ac_get_current_move(Character *c) { return c->get_current_move(); }
float rs_cb_ac_move_progress(Character *c, int m) { return c->move_progress(m); }
void rs_cb_ac_set_6ac(Character *c, float v) { c->set_6ac(v); }
int rs_cb_ac_is_moving(Character *c) { return c->is_moving(); }
bool rs_cb_ac_is_rider(Character *c) { return c->is_rider(); }
float rs_cb_ac_get_resistance(Character *c, int t) { return c->get_resistance(t); }
#endif
bool rs_cb_ac_combat_is_busy(Character *c) { return c->combat.is_busy(); }
bool rs_cb_ac_combat_update(Character *c, int m) { return c->combat.update(m); }
float rs_cb_ac_attack_rating(Character *c) { return c->combat.attack_rating(); }
void rs_cb_ac_sum_root_velocity(Character *c, vector3 *out) { *out = c->instance->sum_root_velocity(); }
void rs_cb_ac_bone_world(Character *c, int bone, matrix *out_orient, vector3 *out_pos)
{
    c->instance->get_bone_world_transform(bone, &c->orient, &c->pos, out_orient, out_pos);
}
// ai_state
#ifndef RUST_AI_COMBAT_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_ac_set_mode(ai_state *s, int m, int sub) { return s->set_mode(m, sub); }
void rs_cb_ac_go_idle(ai_state *s) { s->go_idle(); }
int rs_cb_ac_goal_find(ai_state *s, int mask, int type, int a, int b, int c, vector3 *d, int e, int f)
{
    return s->goal_find(mask, type, a, b, c, d, e, f);
}
bool rs_cb_ac_goal_remove(ai_state *s, int slot) { return s->goal_remove(slot); }
int rs_cb_ac_get_combat_style(ai_state *s) { return s->get_combat_style(); }
int rs_cb_ac_count_engaged_attackers(ai_state *s, bool ig) { return s->count_engaged_attackers(ig); }
void rs_cb_ac_predict_owner_position(ai_state *s, vector3 *out, float dt) { s->predict_owner_position(out, dt); }
void rs_cb_ac_attack_slot_direction(ai_state *s, vector3 *out, int slot) { s->attack_slot_direction(out, slot); }
int rs_cb_ac_pick_attack_slot(ai_state *s, Character *attacker) { return s->pick_attack_slot(attacker); }
void rs_cb_ac_claim_attack_slot(ai_state *s, Character *self, Character *attacker, int ms, int slot)
{
    s->claim_attack_slot(self, attacker, ms, slot);
}
ai_path *rs_cb_ac_path_find_new(ai_state *s, vector3 *from, int fl, vector3 *to, int tl, int size, float bias)
{
    return s->path_find_new(from, fl, to, tl, size, bias);
}
bool rs_cb_ac_follow_path(ai_state *s, float speed) { return s->follow_path(speed); }
bool rs_cb_ac_turn_towards(ai_state *s, vector3 *p, bool boss_rate) { return s->turn_towards(p, boss_rate); }
bool rs_cb_ac_is_disabled_any(ai_state *s) { return s->is_disabled_any(); }
void rs_cb_ac_go_mount_idle(ai_state *s) { s->go_mount_idle(); }
void rs_cb_ac_boss_get_move_range(ai_state *s, float *min, float *max) { s->boss_get_move_range(min, max); }
int rs_cb_ac_boss_get_attack_move_id(ai_state *s) { return s->boss_get_attack_move_id(); }
int rs_cb_ac_add_attack(ai_state *s, Character *t, int priority) { return s->add_attack(t, priority); }
bool rs_cb_ac_is_mode(ai_state *s, int m, int sub) { return s->is_mode(m, sub); }
void rs_cb_ac_process_goals(ai_state *s) { s->process_goals(); }
int rs_cb_ac_goal_do_cast_at_target(ai_state *s, int spell, int target) { return s->goal_do_cast_at_target(spell, target); }
bool rs_cb_ac_is_attacking(ai_state *s) { return s->is_attacking(); }
int rs_cb_ac_count_attackers(ai_state *s) { return s->count_attackers(); }
int rs_cb_ac_add_cast_spell(ai_state *s, int spell, int priority) { return s->add_cast_spell(spell, priority); }
int rs_cb_ac_add_cast_at_target(ai_state *s, int spell, Character *t, int priority) { return s->add_cast_at_target(spell, t, priority); }
void rs_cb_ac_retaliate_on_hit(ai_state *s, int attacker) { s->retaliate_on_hit(attacker); }
void rs_cb_ac_boss_ai_frame(ai_state *s) { s->boss_ai_frame(); }
void rs_cb_ac_goals_remove_type1(ai_state *s) { s->goals_remove_type1(); }
#endif
// GameTimer
#ifndef RUST_AI_COMBAT_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ac_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
bool rs_cb_ac_timer_elapsed(GameTimer *t) { return t->elapsed(); }
bool rs_cb_ac_timer_valid(GameTimer *t) { return t->valid(); }
int rs_cb_ac_timer_elapsed_time(GameTimer *t) { return t->GetElapsedTime(); }
int rs_cb_ac_timer_remaining(GameTimer *t) { return t->GetRemainingTime(); }
#endif
GameTimer *rs_cb_ac_spell_timer(int spell) { return &spell_global_timers[spell]; }
spell_info *rs_cb_ac_spell(int spell) { return &spells[spell]; }
// free functions
#ifndef RUST_AI_COMBAT_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_ac_is_locally_controlled(Character *c) { return character_is_locally_controlled(c); }
#endif
void rs_cb_ac_mp_send_character_walk(Character *c, bool walk) { mp_send_character_walk(c, walk); }
int rs_cb_ac_pf_trace_edge_crossings(const vector3 *p, int layer, const vector3 *dest) { return pf_trace_edge_crossings(p, layer, *dest); }
#ifndef RUST_AI_COMBAT_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_ac_target_point_count(Character *c) { return character_target_point_count(c); }
obj *rs_cb_ac_obj_from_handle(int h) { return obj_from_handle(h); }
Character *rs_cb_ac_living_from_handle(int h) { return living_from_handle(h); }
float rs_cb_ac_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
bool rs_cb_ac_pf_point_is_navigable(const vector3 *p, int size, int layer) { return pf_point_is_navigable(p, size, layer); }
void rs_cb_ac_vector2_from_xz(vector2 *out, const vector3 *v) { out->from_xz(v); }
bool rs_cb_ac_pf_straight_walk_clear(const vector2 *a, int al, const vector2 *b, int bl, int flags)
{
    return pf_straight_walk_clear(a, al, b, bl, flags);
}
#endif
ai_path *rs_cb_ac_ai_path_node_create_b(const vector3 *pos, int layer, ai_path *next) { return ai_path_node_create_b(*pos, layer, next); }
#ifndef RUST_AI_COMBAT_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ac_normalize(vector3 *v) { v->normalize(); }
void rs_cb_ac_normalize_safe(vector3 *v) { v->normalize_safe(); }
bool rs_cb_ac_pf_find_nearest_navigable_point(vector3 *p, int size, int layer) { return pf_find_nearest_navigable_point(p, size, layer); }
bool rs_cb_ac_boss_stage_attack_enabled(int species, int index) { return boss_stage_attack_enabled_dispatch(species, index); }
float rs_cb_ac_frand() { return frand(); }
float rs_cb_ac_frand_range(float lo, float hi) { return frand_range(lo, hi); }
float rs_cb_ac_spell_target_value(Character *c, int spell) { return spell_target_value(c, spell); }
int rs_cb_ac_fx_count_spells_1a_1d_4e() { return fx_count_spells_1a_1d_4e(); }
int rs_cb_ac_cast_effect_track_count() { return cast_effect_track_count(); }
bool rs_cb_ac_species_is_boss_b(int species) { return species_is_boss_b(species); }
#endif
bool rs_cb_ac_titus_turn_lock() { return titus_turn_lock == true; }
void rs_cb_ac_combat_frames_watched_inc() { ai_combat_frames_watched++; }
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "ai_combat", F_COUNT, fn_names, rs_ai_combat_counters, fn_checked);

static int count_checked()
{
    int k = 0;
    for (int f = 0; f < F_COUNT; f++)
        k += fn_checked[f];
    return k;
}

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_AI_COMBAT_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static void rust_ai_combat_report(const char *when)
{
    // The two event slots after the functions (src/rust/notes/ai_combat.md, "Undefined behaviour").
    char extra[160];
    snprintf(extra, sizeof extra, "; events: attack point -1 %llu, healer list overrun %llu",
             rs_ai_combat_counters[F_COUNT], rs_ai_combat_counters[F_COUNT + 1]);
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void rust_ai_combat_atexit() { rust_ai_combat_report("at exit"); }

void rust_ai_combat_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_ai_combat_atexit)) {
    case 1:
        if (check_build)
            exp_log("rust ai_combat: check mode (--rust-check): the AI combat unit's %d check-mode functions run the Rust "
                    "and the C++ (the C++ result is used); its %d trace-only functions run the C++ alone", count_checked(),
                    F_COUNT - count_checked());
        else
            exp_log("rust ai_combat: --rust: the AI combat unit's %d functions run in Rust", F_COUNT);
        break;
    case 2:
        rust_ai_combat_report("5 s");
        break;
    }
}
#else
void rust_ai_combat_frame() {}
#endif // FIXED_BUILD

void rust_ai_combat_level_loaded() {}

static ai_state_ac_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_ac_cpp, s); }

#ifndef RUST_AI_COMBAT_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

bool ai_state::within_attack_radius(float dist) { return rs_ac_within_attack_radius(this, dist); }
bool ai_state::approach_random_offset(Character *t) { return rs_ac_approach_random_offset(this, t); }
bool ai_state::approach_target_point(Character *t) { return rs_ac_approach_target_point(this, t); }
bool ai_state::approach_attack_slot(Character *t) { return rs_ac_approach_attack_slot(this, t); }
bool ai_state::combat_start_approach(Character *t, bool random_offset) { return rs_ac_combat_start_approach(this, t, random_offset); }
bool ai_state::combat_approach(Character *t) { return rs_ac_combat_approach(this, t); }
bool ai_state::combat_toggle_ready_stance() { return rs_ac_combat_toggle_ready_stance(this); }
int ai_state::chase_target_until_in_range(Character *t, float range) { return rs_ac_chase_target_until_in_range(this, t, range); }
void ai_state::combat_close_in(Character *t) { rs_ac_combat_close_in(this, t); }
bool ai_state::combat_face_target(Character *t) { return rs_ac_combat_face_target(this, t); }
void ai_state::combat_melee_attack(Character *t) { rs_ac_combat_melee_attack(this, t); }
void ai_state::combat_ranged_attack(Character *t) { rs_ac_combat_ranged_attack(this, t); }
void ai_state::combat_follow_and_strike(Character *t) { rs_ac_combat_follow_and_strike(this, t); }
void ai_state::combat_close_strike(Character *t) { rs_ac_combat_close_strike(this, t); }
float ai_score_support_targets(boss_target *list, int count, int heal, int cure) { return rs_ac_ai_score_support_targets(list, count, heal, cure); }
int ai_state::choose_support_spell(boss_target *list, int count, boss_target **out) { return rs_ac_choose_support_spell(this, list, count, out); }
void ai_state::rate_spell_targets(int spell, boss_target *t, ai_spell_choice *out, int *count, float *total)
{
    rs_ac_rate_spell_targets(this, spell, t, out, count, total);
}
int ai_state::consider_blind_or_silence(boss_target *list, int count, boss_target **out) { return rs_ac_consider_blind_or_silence(this, list, count, out); }
int ai_state::consider_area_spell(int spell, boss_target *list, int count) { return rs_ac_consider_area_spell(this, spell, list, count); }
int ai_state::consider_power_leech(boss_target *list, int count, boss_target *cur) { return rs_ac_consider_power_leech(this, list, count, cur); }
int ai_state::consider_death(boss_target *list, int count, boss_target *cur) { return rs_ac_consider_death(this, list, count, cur); }
int ai_state::consider_poison(boss_target *list, int count, boss_target *cur) { return rs_ac_consider_poison(this, list, count, cur); }
int ai_state::consider_jade_beam(boss_target *list, int count, boss_target *cur) { return rs_ac_consider_jade_beam(this, list, count, cur); }
int ai_state::consider_life_drain(boss_target *list, int count, boss_target *cur) { return rs_ac_consider_life_drain(this, list, count, cur); }
int ai_state::choose_offensive_spell(boss_target *list, int count, boss_target **out) { return rs_ac_choose_offensive_spell(this, list, count, out); }
void ai_state::combat_cast_frame(Character *t) { rs_ac_combat_cast_frame(this, t); }
void ai_state::alert_guards_of_target(Character *attacker) { rs_ac_alert_guards_of_target(this, attacker); }
void ai_state::mode_combat_frame() { rs_ac_mode_combat_frame(this); }

#else // RUST_AI_COMBAT_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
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
unsigned long long rust_ai_combat_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

bool ai_state::approach_random_offset(Character *t) { TRACE_ONLY(F_APPROACH_RANDOM_OFFSET, cpp_ai(this)->cpp_approach_random_offset(t)); }
bool ai_state::approach_target_point(Character *t) { TRACE_ONLY(F_APPROACH_TARGET_POINT, cpp_ai(this)->cpp_approach_target_point(t)); }
bool ai_state::approach_attack_slot(Character *t) { TRACE_ONLY(F_APPROACH_ATTACK_SLOT, cpp_ai(this)->cpp_approach_attack_slot(t)); }
bool ai_state::combat_start_approach(Character *t, bool random_offset)
{
    TRACE_ONLY(F_COMBAT_START_APPROACH, cpp_ai(this)->cpp_combat_start_approach(t, random_offset));
}
bool ai_state::combat_approach(Character *t) { TRACE_ONLY(F_COMBAT_APPROACH, cpp_ai(this)->cpp_combat_approach(t)); }
bool ai_state::combat_toggle_ready_stance() { TRACE_ONLY(F_TOGGLE_READY_STANCE, cpp_ai(this)->cpp_combat_toggle_ready_stance()); }
int ai_state::chase_target_until_in_range(Character *t, float range)
{
    TRACE_ONLY(F_CHASE_TARGET, cpp_ai(this)->cpp_chase_target_until_in_range(t, range));
}
void ai_state::combat_close_in(Character *t) { TRACE_ONLY(F_COMBAT_CLOSE_IN, cpp_ai(this)->cpp_combat_close_in(t)); }
bool ai_state::combat_face_target(Character *t) { TRACE_ONLY(F_COMBAT_FACE_TARGET, cpp_ai(this)->cpp_combat_face_target(t)); }
void ai_state::combat_melee_attack(Character *t) { TRACE_ONLY(F_COMBAT_MELEE_ATTACK, cpp_ai(this)->cpp_combat_melee_attack(t)); }
void ai_state::combat_ranged_attack(Character *t) { TRACE_ONLY(F_COMBAT_RANGED_ATTACK, cpp_ai(this)->cpp_combat_ranged_attack(t)); }
void ai_state::combat_follow_and_strike(Character *t) { TRACE_ONLY(F_COMBAT_FOLLOW_AND_STRIKE, cpp_ai(this)->cpp_combat_follow_and_strike(t)); }
void ai_state::combat_close_strike(Character *t) { TRACE_ONLY(F_COMBAT_CLOSE_STRIKE, cpp_ai(this)->cpp_combat_close_strike(t)); }
void ai_state::combat_cast_frame(Character *t) { TRACE_ONLY(F_COMBAT_CAST_FRAME, cpp_ai(this)->cpp_combat_cast_frame(t)); }
void ai_state::alert_guards_of_target(Character *attacker) { TRACE_ONLY(F_ALERT_GUARDS, cpp_ai(this)->cpp_alert_guards_of_target(attacker)); }
void ai_state::mode_combat_frame() { TRACE_ONLY(F_MODE_COMBAT_FRAME, cpp_ai(this)->cpp_mode_combat_frame()); }

// ---- The check-mode functions ---------------------------------------------------------------------------------------

// Writes nothing.
bool ai_state::within_attack_radius(float dist)
{
    NESTED(F_WITHIN_ATTACK_RADIUS, cpp_ai(this)->cpp_within_attack_radius(dist));
    rg_check c;
    ck_begin(&c, F_WITHIN_ATTACK_RADIUS);
    rg_snap_save(&snap);
    bool r = rs_ac_within_attack_radius(this, dist);
    ck_mid(&c);
    bool k = cpp_ai(this)->cpp_within_attack_radius(dist);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// The records' flags and scores.
float ai_score_support_targets(boss_target *list, int count, int heal, int cure)
{
    NESTED(F_SCORE_SUPPORT_TARGETS, cpp_ai_score_support_targets(list, count, heal, cure));
    rg_check c;
    ck_begin(&c, F_SCORE_SUPPORT_TARGETS);
    if (count > 0)
        rg_snap_add(&snap, "list", list, sizeof *list * count);
    rg_snap_save(&snap);
    float r = rs_ac_ai_score_support_targets(list, count, heal, cure);
    ck_mid(&c);
    float k = cpp_ai_score_support_targets(list, count, heal, cure);
    rg_ck_f(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// The records, *out and the rand state (frand once or twice).
int ai_state::choose_support_spell(boss_target *list, int count, boss_target **out)
{
    NESTED(F_CHOOSE_SUPPORT_SPELL, cpp_ai(this)->cpp_choose_support_spell(list, count, out));
    rg_check c;
    ck_begin(&c, F_CHOOSE_SUPPORT_SPELL);
    if (count > 0)
        rg_snap_add(&snap, "list", list, sizeof *list * count);
    rg_snap_add(&snap, "*out", out, sizeof *out);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    int r = rs_ac_choose_support_spell(this, list, count, out);
    ck_mid(&c);
    int k = cpp_ai(this)->cpp_choose_support_spell(list, count, out);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// The appended choice, the count and the total.
void ai_state::rate_spell_targets(int spell, boss_target *t, ai_spell_choice *out, int *count, float *total)
{
    NESTED(F_RATE_SPELL_TARGETS, cpp_ai(this)->cpp_rate_spell_targets(spell, t, out, count, total));
    rg_check c;
    ck_begin(&c, F_RATE_SPELL_TARGETS);
    rg_snap_add(&snap, "out[*count]", out + *count, sizeof *out);
    rg_snap_add(&snap, "*count", count, sizeof *count);
    rg_snap_add(&snap, "*total", total, sizeof *total);
    rg_snap_save(&snap);
    rs_ac_rate_spell_targets(this, spell, t, out, count, total);
    ck_mid(&c);
    cpp_ai(this)->cpp_rate_spell_targets(spell, t, out, count, total);
    ck_end(&c);
}

// The records (flags, scores), *out and the rand state.
int ai_state::consider_blind_or_silence(boss_target *list, int count, boss_target **out)
{
    NESTED(F_CONSIDER_BLIND_OR_SILENCE, cpp_ai(this)->cpp_consider_blind_or_silence(list, count, out));
    rg_check c;
    ck_begin(&c, F_CONSIDER_BLIND_OR_SILENCE);
    if (count > 0)
        rg_snap_add(&snap, "list", list, sizeof *list * count);
    rg_snap_add(&snap, "*out", out, sizeof *out);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    int r = rs_ac_consider_blind_or_silence(this, list, count, out);
    ck_mid(&c);
    int k = cpp_ai(this)->cpp_consider_blind_or_silence(list, count, out);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// Only the rand state.
int ai_state::consider_area_spell(int spell, boss_target *list, int count)
{
    NESTED(F_CONSIDER_AREA_SPELL, cpp_ai(this)->cpp_consider_area_spell(spell, list, count));
    rg_check c;
    ck_begin(&c, F_CONSIDER_AREA_SPELL);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    int r = rs_ac_consider_area_spell(this, spell, list, count);
    ck_mid(&c);
    int k = cpp_ai(this)->cpp_consider_area_spell(spell, list, count);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// The five weighted consider functions: the records' scores and the rand state.
#define CONSIDER(F, name)                                                                                              \
    int ai_state::name(boss_target *list, int count, boss_target *cur)                                                 \
    {                                                                                                                  \
        NESTED(F, cpp_ai(this)->cpp_##name(list, count, cur));                                                         \
        rg_check c;                                                                                                    \
        ck_begin(&c, F);                                                                                               \
        if (count > 0)                                                                                                 \
            rg_snap_add(&snap, "list", list, sizeof *list * count);                                                    \
        rg_snap_rand(&snap);                                                                                           \
        rg_snap_save(&snap);                                                                                           \
        int r = rs_ac_##name(this, list, count, cur);                                                                     \
        ck_mid(&c);                                                                                                    \
        int k = cpp_ai(this)->cpp_##name(list, count, cur);                                                            \
        rg_ck_i(&c, "result", r, k);                                                                                   \
        ck_end(&c);                                                                                                    \
        return k;                                                                                                      \
    }
CONSIDER(F_CONSIDER_POWER_LEECH, consider_power_leech)
CONSIDER(F_CONSIDER_DEATH, consider_death)
CONSIDER(F_CONSIDER_POISON, consider_poison)
CONSIDER(F_CONSIDER_JADE_BEAM, consider_jade_beam)
CONSIDER(F_CONSIDER_LIFE_DRAIN, consider_life_drain)

// The records (with the one it may append below 10), *out and the rand state.
int ai_state::choose_offensive_spell(boss_target *list, int count, boss_target **out)
{
    NESTED(F_CHOOSE_OFFENSIVE_SPELL, cpp_ai(this)->cpp_choose_offensive_spell(list, count, out));
    rg_check c;
    ck_begin(&c, F_CHOOSE_OFFENSIVE_SPELL);
    int n = count < 10 ? count + 1 : count;
    if (n > 0)
        rg_snap_add(&snap, "list", list, sizeof *list * n);
    rg_snap_add(&snap, "*out", out, sizeof *out);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    int r = rs_ac_choose_offensive_spell(this, list, count, out);
    ck_mid(&c);
    int k = cpp_ai(this)->cpp_choose_offensive_spell(list, count, out);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

#endif // RUST_AI_COMBAT_CHECK

#endif // RUST_AI_COMBAT_RETIRED
#endif // RUST_AI_COMBAT
