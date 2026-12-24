// The Rust port, round 2 (docs/future/rust-port.md, src/rust/notes/ai_think.md, 2026-12-13): the glue of the module
// ai_think (game/unnamed_ai_think_0x4b5140.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_AI_THINK. Not original code.
//
// --rust (RUST_AI_THINK): each of the unit's 32 ported public names forwards to the Rust export rs_<name>
// (src/rust/pathfinding/src/ai_think.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not called.
// The Rust's call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_AI_THINK_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 23 trace-only functions run the C++ only: they change modes (set_mode releases handle slots, sends network
//     messages, starts cooldowns, adds goals), find paths (the path-node pool), add or remove goals, or deal with the
//     party's combat stance; running them twice would change the game. Their test is the frame-by-frame state trace
//     of the --rust build against the plain build (docs/future/repeatable-runs.md) and the out-of-game difftest
//     (tools/rust-ai_think-difftest.mjs).
//   - the 9 check-mode functions run both sides (Rust first). Only the outermost entry compares (the depth guard sends
//     nested calls straight to the C++ body, counted as C++ calls). What each can write is in the snapshot (below,
//     per function); none of them draws random numbers. The callees they run twice are getters (Observed in the code,
//     2026-12-13): living_from_handle, distance(_squared), vector3::normalize / normalize_safe, attack_slot_direction
//     (writes only its out-parameter), is_mode, is_enemy, has_status, status_value, get_skill, species_is_boss_b,
//     cutscene_script_is_active, count_engaged_attackers (goal_find), get_combat_style, has_line_of_sight_to
//     (lobj_raycast_draw_lists: the caller's ray and hit, as in the ghost_rider notes) and the combat module's
//     compared getter attack_rating. None of them enters gametarget.cpp or the Phoenix Rider unit (the other round-2
//     modules that call into this unit): those reach this unit from outside (goal handlers through process_goals),
//     where this unit's functions are trace-only or compare what their own snapshot holds.
#ifdef RUST_AI_THINK
#ifndef RUST_AI_THINK_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/ai_think.rs, the public names tools/retire-aliases/ai_think.txt

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/ai_think_rust.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/objects.h"
#include "engine/spells/spells.h"
#include "levelscripts/level_scripts.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/gametarget.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/multispell.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_GROUP_ASSIGN_FORMATION, F_FORMATION_SLOT_POSITION, F_SCORE_TARGET, F_RETALIATE_ON_HIT, F_PICK_ATTACK_TARGET,
    F_FOLLOW_REPATH, F_FOLLOW_CHARACTER, F_GOAL_DO_ATTACK, F_GOAL_DO_FOLLOW, F_GOAL_DO_TRAVEL, F_GOAL_DO_NOTHING,
    F_GOAL_DO_APPROACH_PARTY, F_GOAL_DO_COMBAT_MODE, F_GOAL_DO_CAST_SPELL, F_GOAL_DO_CAST_AT_TARGET,
    F_GOAL_DO_CAST_AT_POINT, F_GOAL_DO_MOVE_TO, F_GOAL_DO_MOVE_TO_TIMED, F_GOAL_DO_HIDE, F_GOAL_DO_SNEAK,
    F_GOAL_DO_SPECIAL_ATTACK, F_GOAL_DO_PICKUP, F_PARTY_FOLLOW_THINK, F_CLEAR_TARGET_AND_IDLE, F_CHOOSE_ATTACK_SLOT,
    F_PARTY_SPREAD_ATTACKERS, F_THINK_PARTY_UPDATE, F_THINK_IDLE, F_THINK_TRAVEL_WAIT, F_THINK_TRAVEL_ESCORT,
    F_THINK_COMBAT, F_THINK, F_COUNT
};
static_assert(F_COUNT == RS_AT_FUNCS, "rust_ai_think: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "group_assign_formation", "formation_slot_position", "ai_score_target", "retaliate_on_hit", "pick_attack_target",
    "follow_repath", "follow_character", "goal_do_attack", "goal_do_follow", "goal_do_travel", "goal_do_nothing",
    "goal_do_approach_party", "goal_do_combat_mode", "goal_do_cast_spell", "goal_do_cast_at_target",
    "goal_do_cast_at_point", "goal_do_move_to", "goal_do_move_to_timed", "goal_do_hide", "goal_do_sneak",
    "goal_do_special_attack", "goal_do_pickup", "party_follow_think", "clear_target_and_idle", "ai_choose_attack_slot",
    "party_spread_attackers", "think_party_update", "think_idle", "think_travel_wait", "think_travel_escort",
    "think_combat", "think",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 1, 1, 1, 0,
};

// ai_party_spread_attackers' function-static timer, for the Rust (the C++ body keeps its own static; in --rust it
// is never called, in --rust-check the function is trace-only). A GameTimer constructs to -1 as the static does at
// its first call; nothing else reads either.
extern "C" {
GameTimer rs_ai_think_spread_timer;
}

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_AI_THINK_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *rs_cb_at_living_from_handle(int h) { return living_from_handle(h); }
obj *rs_cb_at_obj_from_handle(int h) { return obj_from_handle(h); }
float rs_cb_at_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
float rs_cb_at_distance_squared(const vector3 *a, const vector3 *b) { return distance_squared(a, b); }
void rs_cb_at_normalize(vector3 *v) { v->normalize(); }
void rs_cb_at_normalize_safe(vector3 *v) { v->normalize_safe(); }
float rs_cb_at_normalize_length(vector3 *v) { return v->normalize_length(); }
bool rs_cb_at_species_is_boss_b(int species) { return species_is_boss_b(species); }
bool rs_cb_at_is_mode(ai_state *s, int mode, int sub) { return s->is_mode(mode, sub); }
bool rs_cb_at_is_enemy(Character *c, Character *o) { return c->is_enemy(o); }
bool rs_cb_at_has_status(Character *c, int id) { return c->has_status(id); }
float rs_cb_at_status_value(Character *c, int id) { return c->status_value(id); }
float rs_cb_at_get_skill(Character *c, int id) { return c->get_skill(id); }
bool rs_cb_at_cutscene_script_is_active() { return cutscene_script_is_active(); }
bool rs_cb_at_has_line_of_sight_to(Character *c, Character *t) { return c->has_line_of_sight_to(t); }
int rs_cb_at_count_engaged_attackers(ai_state *s, bool ignore_goals) { return s->count_engaged_attackers(ignore_goals); }
#endif
float rs_cb_at_attack_rating(Character *c) { return c->combat.attack_rating(); }
#ifndef RUST_AI_THINK_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_at_get_combat_style(ai_state *s) { return s->get_combat_style(); }
bool rs_cb_at_luminar_can_switch_target() { return luminar_can_switch_target(); }
#endif
bool rs_cb_at_mp_is_client() { return MP_IS_CLIENT() ? true : false; }
bool rs_cb_at_mp_is_host() { return MP_IS_HOST() ? true : false; }
#ifndef RUST_AI_THINK_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_at_is_locally_controlled(Character *c) { return character_is_locally_controlled(c); }
int rs_cb_at_add_attack(ai_state *s, Character *t, int priority) { return s->add_attack(t, priority); }
#endif
bool rs_cb_at_has_weapon_skill(Character *c) { return c->combat.has_weapon_skill(); }
#ifndef RUST_AI_THINK_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_at_get_team(Character *c) { return c->get_team(); }
bool rs_cb_at_path_get_destination(ai_state *s, vector3 *out) { return s->path_get_destination(out); }
int rs_cb_at_timer_remaining(GameTimer *t) { return t->GetRemainingTime(); }
void rs_cb_at_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
void rs_cb_at_timer_set_random(GameTimer *t, int min_ms, int max_ms) { t->SetRandomTimeout(min_ms, max_ms); }
bool rs_cb_at_timer_elapsed(GameTimer *t) { return t->elapsed(); }
bool rs_cb_at_timer_valid(GameTimer *t) { return t->valid(); }
int rs_cb_at_timer_elapsed_time(GameTimer *t) { return t->GetElapsedTime(); }
void rs_cb_at_timer_reset(GameTimer *t) { t->reset(); }
void rs_cb_at_timer_invalidate(GameTimer *t) { t->invalidate(); }
void rs_cb_at_predict_owner_position(ai_state *s, vector3 *out, float dt) { s->predict_owner_position(out, dt); }
#endif
int rs_cb_at_pf_trace_edge_crossings(const vector3 *p, int layer, const vector3 *dest) { return pf_trace_edge_crossings(p, layer, *dest); }
#ifndef RUST_AI_THINK_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float rs_cb_at_size_radius(Character *c) { return c->size_radius(); }
ai_path *rs_cb_at_path_find_new(ai_state *s, vector3 *from, int fl, vector3 *to, int tl, int size, float bias)
{
    return s->path_find_new(from, fl, to, tl, size, bias);
}
#endif
void rs_cb_at_mp_send_character_walk(Character *c, bool walk) { mp_send_character_walk(c, walk); }
void rs_cb_at_mp_send_character_attack(Character *c) { mp_send_character_attack(c); }
void rs_cb_at_mp_send_swi_hide(Character *c) { mp_send_swi_hide(c); }
void rs_cb_at_mp_send_swi_sneak(Character *c) { mp_send_swi_sneak(c); }
void rs_cb_at_mp_send_summon_quick(int h) { mp_send_summon_quick(h); }
#ifndef RUST_AI_THINK_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_at_set_mode(ai_state *s, int mode, int sub) { return s->set_mode(mode, sub); }
float rs_cb_at_get_698(Character *c) { return c->get_698(); }
void rs_cb_at_ai_path_free(ai_path *p) { ai_path_free(p); }
bool rs_cb_at_pf_find_nearest_navigable_point(vector3 *p, int size, int layer) { return pf_find_nearest_navigable_point(p, size, layer); }
ai_path *rs_cb_at_ai_path_find(const vector3 *from, int fl, vector3 *to, int tl, int size, float bias)
{
    return ai_path_find(from, fl, to, tl, size, bias);
}
float rs_cb_at_distance_between_edges(Character *c, Character *o) { return c->distance_between_edges(o, false, -1); }
int rs_cb_at_target_point_count(Character *c) { return character_target_point_count(c); }
int rs_cb_at_count_attack_slots_used(ai_state *s) { return s->count_attack_slots_used(); }
int rs_cb_at_goal_find(ai_state *s, int mask, int type, int a, int b, int c, vector3 *d, int e, int f)
{
    return s->goal_find(mask, type, a, b, c, d, e, f);
}
bool rs_cb_at_goal_remove(ai_state *s, int slot) { return s->goal_remove(slot); }
int rs_cb_at_goal_add(ai_state *s, int type, int priority, unsigned int flags, int target, vector3 *pos, int layer, int spell,
                      float arg)
{
    return s->goal_add(type, priority, flags, target, pos, layer, spell, arg);
}
#endif
// The C++ passes the owner pointer truncated to int as the unused first argument: kept.
void rs_cb_at_combat_set_target(Character *owner, Character *t) { owner->combat.set_target((int)(intptr_t)owner, t); }
void rs_cb_at_combat_set_38(Character *c, int skill) { c->combat.set_38(skill); }
#ifndef RUST_AI_THINK_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_at_call_for_help(ai_state *s) { s->call_for_help(); }
bool rs_cb_at_is_combat_e_or_sneak_attack(ai_state *s) { return s->is_combat_e_or_sneak_attack(); }
int rs_cb_at_set_combat_mode_goal(ai_state *s, bool on, int priority) { return s->set_combat_mode_goal(on, priority); }
void rs_cb_at_process_goals(ai_state *s) { s->process_goals(); }
void rs_cb_at_go_idle(ai_state *s) { s->go_idle(); }
bool rs_cb_at_combat_approach(ai_state *s, Character *t) { return s->combat_approach(t); }
Character *rs_cb_at_get_mount(Character *c) { return c->get_mount(); }
int rs_cb_at_path_to(ai_state *s, vector3 *from, int fl, vector3 *to, int tl, int unused, int size, bool append, bool keep)
{
    return s->path_to(from, fl, to, tl, unused, size, append, keep);
}
void rs_cb_at_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }
int rs_cb_at_add_sneak(ai_state *s) { return s->add_sneak(); }
void rs_cb_at_set_6ac(Character *c, float v) { c->set_6ac(v); }
ai_path *rs_cb_at_set_path(ai_state *s, vector3 *start, ai_path *p) { return s->set_path(start, p); }
void rs_cb_at_set_speed_scale(Character *c, float speed, bool now) { c->set_speed_scale(speed, now); }
void rs_cb_at_combat_mode_set(bool on) { combat_mode_set(on); }
void rs_cb_at_item_obj_pickup(obj *o, int flag) { item_obj_pickup((item_obj *)o, flag); }
bool rs_cb_at_is_attacking(ai_state *s) { return s->is_attacking(); }
void rs_cb_at_attack_slot_direction(ai_state *s, vector3 *out, int slot) { s->attack_slot_direction(out, slot); }
bool rs_cb_at_pf_point_is_navigable(const vector3 *p, int size, int layer) { return pf_point_is_navigable(p, size, layer); }
bool rs_cb_at_is_combat_sub16(ai_state *s) { return s->is_combat_sub16(); }
void rs_cb_at_claim_attack_slot(ai_state *s, Character *self, Character *attacker, int ms, int slot)
{
    s->claim_attack_slot(self, attacker, ms, slot);
}
void rs_cb_at_ai_add_goal9(Character *c, vector3 *p, int layer, int priority, bool a) { c->ai_add_goal9(p, layer, priority, a); }
#endif
int rs_cb_at_party_leader_handle() { return party_leader->handle; }
bool rs_cb_at_player_owner_is_local(int h) { return player_from_handle(h)->mp_owner == mp_local_player; }
#ifndef RUST_AI_THINK_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_at_summon_dismiss(int h) { summon_dismiss(h); }
bool rs_cb_at_is_following_leader(ai_state *s) { return s->is_following_leader(); }
int rs_cb_at_timer_get(int scale) { return timer_get(scale); }
#endif
// ai_think's profiler sums, in the C++'s order: think_a, think_c, then (the object under the mouse) think_b, think_d.
void rs_cb_at_prof_think(int a, int c, bool mouse_target)
{
    ai_prof_think_a_us += a;
    ai_prof_think_c_us += c;
    if (mouse_target) {
        ai_prof_think_b_us += a;
        ai_prof_think_d_us += c;
    }
}
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "ai_think", F_COUNT, fn_names, rs_ai_think_counters, fn_checked);

static int count_checked()
{
    int k = 0;
    for (int f = 0; f < F_COUNT; f++)
        k += fn_checked[f];
    return k;
}

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_AI_THINK_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static void rust_ai_think_report(const char *when)
{
    // The two event slots after the functions (src/rust/notes/ai_think.md, "Undefined behaviour").
    char extra[160];
    snprintf(extra, sizeof extra, "; events: spread slot out of range %llu, choose_attack_slot without a best slot %llu",
             rs_ai_think_counters[F_COUNT], rs_ai_think_counters[F_COUNT + 1]);
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void rust_ai_think_atexit() { rust_ai_think_report("at exit"); }

void rust_ai_think_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_ai_think_atexit)) {
    case 1:
        if (check_build)
            exp_log("rust ai_think: check mode (--rust-check): the AI think unit's %d check-mode functions run the Rust and "
                    "the C++ (the C++ result is used); its %d trace-only functions run the C++ alone", count_checked(),
                    F_COUNT - count_checked());
        else
            exp_log("rust ai_think: --rust: the AI think unit's %d functions run in Rust", F_COUNT);
        break;
    case 2:
        rust_ai_think_report("5 s");
        break;
    }
}
#else
void rust_ai_think_frame() {}
#endif // FIXED_BUILD

void rust_ai_think_level_loaded() {}

static ai_state_at_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_at_cpp, s); }

#ifndef RUST_AI_THINK_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void ai_state::group_assign_formation() { rs_group_assign_formation(this); }
void ai_state::formation_slot_position(vector3 *out, const vector3 *base, const vector3 *dir, int slot)
{
    rs_formation_slot_position(this, out, base, dir, slot);
}
void ai_score_target(ai_target_query *q, bool boss_list) { rs_ai_score_target(q, boss_list); }
void ai_state::retaliate_on_hit(int attacker) { rs_retaliate_on_hit(this, attacker); }
void ai_state::pick_attack_target(int max_attackers) { rs_pick_attack_target(this, max_attackers); }
int ai_state::follow_repath(Character *self, Character *target) { return rs_follow_repath(this, self, target); }
int ai_state::follow_character(Character *t) { return rs_follow_character(this, t); }
int ai_state::goal_do_attack(int target_handle, unsigned int goal_flags) { return rs_goal_do_attack(this, target_handle, goal_flags); }
int ai_state::goal_do_follow(int target_handle) { return rs_goal_do_follow(this, target_handle); }
int ai_state::goal_do_travel(vector3 *pos, int layer, int priority, unsigned int goal_flags)
{
    return rs_goal_do_travel(this, pos, layer, priority, goal_flags);
}
int ai_state::goal_do_nothing() { return rs_goal_do_nothing(this); }
int ai_state::goal_do_approach_party(int target_handle) { return rs_goal_do_approach_party(this, target_handle); }
int ai_state::goal_do_combat_mode() { return rs_goal_do_combat_mode(this); }
int ai_state::goal_do_cast_spell(int spell) { return rs_goal_do_cast_spell(this, spell); }
int ai_state::goal_do_cast_at_target(int spell, int target_handle) { return rs_goal_do_cast_at_target(this, spell, target_handle); }
int ai_state::goal_do_cast_at_point(int spell, vector3 *pos, int layer) { return rs_goal_do_cast_at_point(this, spell, pos, layer); }
int ai_state::goal_do_move_to(vector3 *pos, int layer, bool walk, ai_path *p) { return rs_goal_do_move_to(this, pos, layer, walk, p); }
void ai_state::goal_do_move_to_timed(vector3 *pos, int layer, float arg, bool walk) { rs_goal_do_move_to_timed(this, pos, layer, arg, walk); }
void ai_state::goal_do_hide() { rs_goal_do_hide(this); }
void ai_state::goal_do_sneak() { rs_goal_do_sneak(this); }
void ai_state::goal_do_special_attack(int target_handle) { rs_goal_do_special_attack(this, target_handle); }
void ai_state::goal_do_pickup(int target_handle) { rs_goal_do_pickup(this, target_handle); }
void ai_state::party_follow_think() { rs_party_follow_think(this); }
void ai_state::clear_target_and_idle() { rs_clear_target_and_idle(this); }
float ai_choose_attack_slot(Character *attacker, Character *target) { return rs_ai_choose_attack_slot(attacker, target); }
void ai_state::party_spread_attackers() { rs_party_spread_attackers(this); }
void ai_state::think_party_update() { rs_think_party_update(this); }
void ai_state::think_idle() { rs_think_idle(this); }
void ai_state::think_travel_wait() { rs_think_travel_wait(this); }
void ai_state::think_travel_escort() { rs_think_travel_escort(this); }
void ai_state::think_combat() { rs_think_combat(this); }
void ai_state::think() { rs_think(this); }

#else // RUST_AI_THINK_CHECK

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
unsigned long long rust_ai_think_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

void ai_state::retaliate_on_hit(int attacker) { TRACE_ONLY(F_RETALIATE_ON_HIT, cpp_ai(this)->cpp_retaliate_on_hit(attacker)); }
void ai_state::pick_attack_target(int max_attackers) { TRACE_ONLY(F_PICK_ATTACK_TARGET, cpp_ai(this)->cpp_pick_attack_target(max_attackers)); }
int ai_state::follow_repath(Character *self, Character *target) { TRACE_ONLY(F_FOLLOW_REPATH, cpp_ai(this)->cpp_follow_repath(self, target)); }
int ai_state::follow_character(Character *t) { TRACE_ONLY(F_FOLLOW_CHARACTER, cpp_ai(this)->cpp_follow_character(t)); }
int ai_state::goal_do_attack(int target_handle, unsigned int goal_flags)
{
    TRACE_ONLY(F_GOAL_DO_ATTACK, cpp_ai(this)->cpp_goal_do_attack(target_handle, goal_flags));
}
int ai_state::goal_do_follow(int target_handle) { TRACE_ONLY(F_GOAL_DO_FOLLOW, cpp_ai(this)->cpp_goal_do_follow(target_handle)); }
int ai_state::goal_do_travel(vector3 *pos, int layer, int priority, unsigned int goal_flags)
{
    TRACE_ONLY(F_GOAL_DO_TRAVEL, cpp_ai(this)->cpp_goal_do_travel(pos, layer, priority, goal_flags));
}
int ai_state::goal_do_approach_party(int target_handle)
{
    TRACE_ONLY(F_GOAL_DO_APPROACH_PARTY, cpp_ai(this)->cpp_goal_do_approach_party(target_handle));
}
int ai_state::goal_do_combat_mode() { TRACE_ONLY(F_GOAL_DO_COMBAT_MODE, cpp_ai(this)->cpp_goal_do_combat_mode()); }
int ai_state::goal_do_cast_spell(int spell) { TRACE_ONLY(F_GOAL_DO_CAST_SPELL, cpp_ai(this)->cpp_goal_do_cast_spell(spell)); }
int ai_state::goal_do_cast_at_target(int spell, int target_handle)
{
    TRACE_ONLY(F_GOAL_DO_CAST_AT_TARGET, cpp_ai(this)->cpp_goal_do_cast_at_target(spell, target_handle));
}
int ai_state::goal_do_cast_at_point(int spell, vector3 *pos, int layer)
{
    TRACE_ONLY(F_GOAL_DO_CAST_AT_POINT, cpp_ai(this)->cpp_goal_do_cast_at_point(spell, pos, layer));
}
int ai_state::goal_do_move_to(vector3 *pos, int layer, bool walk, ai_path *p)
{
    TRACE_ONLY(F_GOAL_DO_MOVE_TO, cpp_ai(this)->cpp_goal_do_move_to(pos, layer, walk, p));
}
void ai_state::goal_do_move_to_timed(vector3 *pos, int layer, float arg, bool walk)
{
    TRACE_ONLY(F_GOAL_DO_MOVE_TO_TIMED, cpp_ai(this)->cpp_goal_do_move_to_timed(pos, layer, arg, walk));
}
void ai_state::goal_do_hide() { TRACE_ONLY(F_GOAL_DO_HIDE, cpp_ai(this)->cpp_goal_do_hide()); }
void ai_state::goal_do_sneak() { TRACE_ONLY(F_GOAL_DO_SNEAK, cpp_ai(this)->cpp_goal_do_sneak()); }
void ai_state::goal_do_special_attack(int target_handle)
{
    TRACE_ONLY(F_GOAL_DO_SPECIAL_ATTACK, cpp_ai(this)->cpp_goal_do_special_attack(target_handle));
}
void ai_state::goal_do_pickup(int target_handle) { TRACE_ONLY(F_GOAL_DO_PICKUP, cpp_ai(this)->cpp_goal_do_pickup(target_handle)); }
void ai_state::party_follow_think() { TRACE_ONLY(F_PARTY_FOLLOW_THINK, cpp_ai(this)->cpp_party_follow_think()); }
void ai_state::clear_target_and_idle() { TRACE_ONLY(F_CLEAR_TARGET_AND_IDLE, cpp_ai(this)->cpp_clear_target_and_idle()); }
void ai_state::party_spread_attackers() { TRACE_ONLY(F_PARTY_SPREAD_ATTACKERS, cpp_ai(this)->cpp_party_spread_attackers()); }
void ai_state::think_party_update() { TRACE_ONLY(F_THINK_PARTY_UPDATE, cpp_ai(this)->cpp_think_party_update()); }
void ai_state::think() { TRACE_ONLY(F_THINK, cpp_ai(this)->cpp_think()); }

// ---- The check-mode functions ---------------------------------------------------------------------------------------

// The leader's formation: writes its own ai_state (formation_slot, group), every member's ai.formation_slot, and the
// four ai_formation_* globals. The members are the living entities whose AI group is the owner's (read before the
// call, as the function reads them).
void ai_state::group_assign_formation()
{
    NESTED(F_GROUP_ASSIGN_FORMATION, cpp_ai(this)->cpp_group_assign_formation());
    rg_check c;
    ck_begin(&c, F_GROUP_ASSIGN_FORMATION);
    rg_snap_add(&snap, "self", this, sizeof(ai_state));
    for (Character *m = living_list.live_next; m != &living_list; m = m->live_next)
        if (m->ai.group == owner->ai.group && &m->ai != this)
            rg_snap_add(&snap, "member.formation_slot", &m->ai.formation_slot, sizeof m->ai.formation_slot);
    RG_SNAP_VAR(&snap, ai_formation_slot);
    RG_SNAP_VAR(&snap, ai_formation_member_pos);
    RG_SNAP_VAR(&snap, ai_formation_slot_pos);
    RG_SNAP_VAR(&snap, ai_formation_count);
    rg_snap_save(&snap);
    rs_group_assign_formation(this);
    ck_mid(&c);
    cpp_ai(this)->cpp_group_assign_formation();
    ck_end(&c);
}

void ai_state::formation_slot_position(vector3 *out, const vector3 *base, const vector3 *dir, int slot)
{
    NESTED(F_FORMATION_SLOT_POSITION, cpp_ai(this)->cpp_formation_slot_position(out, base, dir, slot));
    rg_check c;
    ck_begin(&c, F_FORMATION_SLOT_POSITION);
    rg_snap_add(&snap, "*out", out, sizeof *out);
    rg_snap_save(&snap);
    rs_formation_slot_position(this, out, base, dir, slot);
    ck_mid(&c);
    cpp_ai(this)->cpp_formation_slot_position(out, base, dir, slot);
    ck_end(&c);
}

// The query is the only thing it writes (see the top for its callees).
void ai_score_target(ai_target_query *q, bool boss_list)
{
    NESTED(F_SCORE_TARGET, cpp_ai_score_target(q, boss_list));
    rg_check c;
    ck_begin(&c, F_SCORE_TARGET);
    rg_snap_add(&snap, "*q", q, sizeof *q);
    rg_snap_save(&snap);
    rs_ai_score_target(q, boss_list);
    ck_mid(&c);
    cpp_ai_score_target(q, boss_list);
    ck_end(&c);
}

int ai_state::goal_do_nothing()
{
    NESTED(F_GOAL_DO_NOTHING, cpp_ai(this)->cpp_goal_do_nothing());
    rg_check c;
    ck_begin(&c, F_GOAL_DO_NOTHING);
    rg_snap_save(&snap);
    int r = rs_goal_do_nothing(this);
    ck_mid(&c);
    int k = cpp_ai(this)->cpp_goal_do_nothing();
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// Writes nothing but its locals (attack_slot_direction and normalize_safe write only them).
float ai_choose_attack_slot(Character *attacker, Character *target)
{
    NESTED(F_CHOOSE_ATTACK_SLOT, cpp_ai_choose_attack_slot(attacker, target));
    rg_check c;
    ck_begin(&c, F_CHOOSE_ATTACK_SLOT);
    rg_snap_save(&snap);
    float r = rs_ai_choose_attack_slot(attacker, target);
    ck_mid(&c);
    float k = cpp_ai_choose_attack_slot(attacker, target);
    rg_ck_f(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// The four empty think hooks.
#define EMPTY_HOOK(F, name)                                                                                            \
    void ai_state::name()                                                                                              \
    {                                                                                                                  \
        NESTED(F, cpp_ai(this)->cpp_##name());                                                                         \
        rg_check c;                                                                                                    \
        ck_begin(&c, F);                                                                                               \
        rg_snap_save(&snap);                                                                                           \
        rs_##name(this);                                                                                               \
        ck_mid(&c);                                                                                                    \
        cpp_ai(this)->cpp_##name();                                                                                    \
        ck_end(&c);                                                                                                    \
    }
EMPTY_HOOK(F_THINK_IDLE, think_idle)
EMPTY_HOOK(F_THINK_TRAVEL_WAIT, think_travel_wait)
EMPTY_HOOK(F_THINK_TRAVEL_ESCORT, think_travel_escort)
EMPTY_HOOK(F_THINK_COMBAT, think_combat)

#endif // RUST_AI_THINK_CHECK

#endif // RUST_AI_THINK_RETIRED
#endif // RUST_AI_THINK
