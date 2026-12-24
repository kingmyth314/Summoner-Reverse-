// The Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/ai.md, 2026-12-14): the glue of the module ai
// (game/ai.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_AI. Not original code.
//
// --rust (RUST_AI): each of the unit's 80 ported public names forwards to the Rust export rs_ai_<name>
// (src/rust/pathfinding/src/ai.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not called. The
// Rust's call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_AI_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 46 trace-only functions run the C++ only: they change modes (set_mode releases handle slots, sends network
//     messages, starts cooldowns, adds goals, draws rand), find or free paths (the path-node pool), add or remove goals,
//     play sounds and moves, or run the whole frame (ai_frame, ai_do_frame call every other AI unit). Running them twice
//     would change the game. Their test is the frame-by-frame state trace of the --rust build against the plain build
//     (docs/future/repeatable-runs.md) and the out-of-game difftest (tools/rust-ai-difftest.mjs).
//   - the 34 check-mode functions run both sides (Rust first). Only the outermost entry compares (the depth guard sends
//     nested calls straight to the C++ body, counted as C++ calls). What each can write is in the snapshot (per
//     function below); ai_update_perception alone draws random numbers (timer19c.SetRandomTimeout: rg_snap_rand). The
//     callees they run twice are getters or write only the function's own locals (Observed in the code, 2026-12-14):
//     living_from_handle, get_rider, get_mount, get_team, is_enemy, distance_between_edges, has_status,
//     boss_species_mounted_stage, goal_find, get_name, name_hash_nocase, obj_from_handle_b, effect_get_base, the
//     GameTimer getters and SetTimeout (Timestamp_ticker is the game clock, fixed within a call),
//     character_instance::get_bounding_sphere (two reads), vector3::unrotate / normalize (the local), gr_cull_sphere.
//     Other round-3 modules (ai_combat, ai_move, boss units, characters, vecquat) reach these functions from outside;
//     nested calls from their snapshots go to this module's public names, whose comparisons save and compare only what
//     they write themselves, or run the C++ alone (trace-only).
//   - ai_update_perception (8.4 million calls in the reach runs, a 2 KB snapshot) is compared in one call of 16
//     (AI_PERCEPTION_SAMPLE); the other calls run the C++ alone, counted as C++ calls.
#ifdef RUST_AI
#ifndef RUST_AI_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/ai.rs, the public names tools/retire-aliases/ai.txt

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include "engine/rust/ai_rust.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/objects.h"
#include "engine/effects/fx.h"
#include "engine/gamesound/gamesound.h"
#include "levelscripts/level_scripts.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/gr/gr.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/localize/localize.h"
#include "summoner/summoner.h"
#include "summoner/gametarget.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "summoner/multi/multi.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_CALL_FOR_HELP, F_INIT, F_SHUTDOWN, F_RESET, F_RESET_PARTY_MEMBER, F_COUNT_ATTACK_SLOTS_USED, F_ATTACK_SLOT_DIRECTION,
    F_PICK_ATTACK_SLOT, F_CLAIM_ATTACK_SLOT, F_OFFSET_POINT_SIDEWAYS, F_AI_FRAME, F_UPDATE_PERCEPTION, F_IS_TRAVELING_SUB0,
    F_IS_TRAVELING_SUB1, F_IS_FOLLOWING_LEADER, F_IS_COMBAT_E_OR_SNEAK_ATTACK, F_IS_ATTACKING, F_IS_COMBAT_SUB10,
    F_IS_COMBAT_SUB16_17, F_IS_COMBAT_SUB16, F_IS_CASTING, F_IS_COMBAT_SUB11, F_IS_MODE, F_SET_MODE, F_GET_MODE, F_SET_18,
    F_GET_COMBAT_STYLE, F_PATH_GET_DESTINATION, F_COUNT_ENGAGED_ATTACKERS, F_COUNT_ATTACKERS, F_CAN_BACKSTAB_TARGET,
    F_GO_INACTIVE, F_GO_IDLE, F_GO_MOUNT_IDLE, F_BEGIN_EMERGE, F_CLASS_DIE, F_TRAVEL_TO_XYZ, F_TRAVEL_TO_POINT, F_PATH_BEGIN,
    F_SET_PATH, F_PATH_FIND_NEW, F_PATH_FIND_APPEND, F_PATH_TO, F_ADD_TRAVEL, F_ADD_ATTACK, F_SET_COMBAT_MODE_GOAL,
    F_ADD_CAST_SPELL, F_ADD_CAST_AT_TARGET, F_ADD_CAST_AT_POINT, F_ADD_MOVE_TO, F_ADD_MOVE_TO_TIMED, F_ADD_SKILL_FROM_BEHIND,
    F_KNOCK_DOWN_LOCAL, F_KNOCK_DOWN, F_DISABLE_2F_LOCAL, F_DISABLE_2F, F_DISABLE_31, F_ADD_HIDE, F_ADD_SNEAK,
    F_ATTACK_TARGET, F_ATTACK_TARGET_SUB10, F_NET_ATTACK_TARGET, F_START_TRAVEL, F_CHARGE_TARGET, F_TRAVEL_TO_CURRENT_DEST,
    F_ENTER_SNEAKING, F_ENTER_HIDING, F_SAVE, F_LOAD, F_GLOBAL_INIT, F_DO_FRAME, F_ENTER_COMBAT, F_IS_DISABLED_2C,
    F_IS_KNOCKED_DOWN, F_IS_DISABLED_2E, F_IS_DISABLED_ANY, F_CAN_BE_KNOCKED_DOWN, F_CAST_TRACKS_RESET, F_CAST_TRACK_ADD,
    F_CAST_TRACK_COUNT, F_COUNT
};
static_assert(F_COUNT == RS_AI_FUNCS, "rust_ai: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "call_for_help", "init", "shutdown", "reset", "reset_party_member", "count_attack_slots_used", "attack_slot_direction",
    "pick_attack_slot", "claim_attack_slot", "offset_point_sideways", "ai_frame", "ai_update_perception",
    "is_traveling_sub0", "is_traveling_sub1", "is_following_leader", "is_combat_e_or_sneak_attack", "is_attacking",
    "is_combat_sub10", "is_combat_sub16_17", "is_combat_sub16", "is_casting", "is_combat_sub11", "is_mode", "set_mode",
    "get_mode", "set_18", "get_combat_style", "path_get_destination", "count_engaged_attackers", "count_attackers",
    "can_backstab_target", "go_inactive", "go_idle", "go_mount_idle", "begin_emerge", "class_die", "travel_to_xyz",
    "travel_to_point", "path_begin", "set_path", "path_find_new", "path_find_append", "path_to", "add_travel", "add_attack",
    "set_combat_mode_goal", "add_cast_spell", "add_cast_at_target", "add_cast_at_point", "add_move_to",
    "add_move_to_timed", "add_skill_from_behind", "knock_down_local", "knock_down", "disable_2f_local", "disable_2f",
    "disable_31", "add_hide", "add_sneak", "attack_target", "attack_target_sub10", "net_attack_target", "start_travel",
    "charge_target", "travel_to_current_dest", "enter_sneaking", "enter_hiding", "save", "load", "ai_global_init",
    "ai_do_frame", "enter_combat", "is_disabled_2c", "is_knocked_down", "is_disabled_2e", "is_disabled_any",
    "can_be_knocked_down", "cast_effect_tracks_reset", "cast_effect_track_add", "cast_effect_track_count",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 0, 0, 0, 1, 1, 1, 1, 1,   // call_for_help .. offset_point_sideways
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1,   // ai_frame .. is_combat_sub16
    1, 1, 1, 0, 1, 1, 1, 1, 1, 1,   // is_casting .. count_attackers
    1, 0, 0, 0, 0, 0, 0, 0, 0, 0,   // can_backstab_target .. set_path
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0,   // path_find_new .. add_move_to
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0,   // add_move_to_timed .. attack_target
    0, 0, 0, 0, 0, 0, 0, 1, 1, 0,   // attack_target_sub10 .. ai_global_init
    0, 0, 1, 1, 1, 1, 1, 1, 1, 1,   // ai_do_frame .. cast_effect_track_count
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_AI_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *rs_cb_ai_living_from_handle(int h) { return living_from_handle(h); }
Player *rs_cb_ai_player_from_handle(int h) { return player_from_handle(h); }
#endif
void rs_cb_ai_sound_play_3d_at(int sound, const vector3 *pos) { sound_play_3d_at(sound, pos); }
#ifndef RUST_AI_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_ai_get_team(Character *c) { return c->get_team(); }
Character *rs_cb_ai_get_mount(Character *c) { return c->get_mount(); }
Character *rs_cb_ai_get_rider(Character *c) { return c->get_rider(); }
bool rs_cb_ai_is_enemy(Character *c, Character *t) { return c->is_enemy(t); }
float rs_cb_ai_distance_between_edges(Character *c, Character *t, bool a, int b) { return c->distance_between_edges(t, a, b); }
float rs_cb_ai_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
void rs_cb_ai_add_goal9(Character *c, vector3 *pos, int layer, int priority, bool a) { c->ai_add_goal9(pos, layer, priority, a); }
void rs_cb_ai_set_6ac(Character *c, float v) { c->set_6ac(v); }
void rs_cb_ai_update_locomotion_anim(Character *c) { c->update_locomotion_anim(); }
void rs_cb_ai_process_anim(Character *c, float ft) { c->process_anim(ft); }
move_info *rs_cb_ai_find_move(Character *c, int category, int id) { return c->find_move(category, id); }
#endif
// begin_emerge passes the move record truncated to int, as the C++ (`(int)m`) does: kept.
int rs_cb_ai_play_move_emerge(Character *c, move_info *m) { return c->play_move((int)(intptr_t)m, 1.0f, 0, 0, 0); }
#ifndef RUST_AI_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_ai_kill(Character *c, int sub) { return c->kill(sub); }
void rs_cb_ai_set_flag_2_4(Character *c, int arg) { c->set_flag_2_4(arg); }
void rs_cb_ai_set_speed_scale(Character *c, float speed, bool now) { c->set_speed_scale(speed, now); }
bool rs_cb_ai_has_status(Character *c, int id) { return c->has_status(id); }
bool rs_cb_ai_suspended(Character *c) { return c->ai_suspended(); }
int rs_cb_ai_move_frame(Character *c, int flags, vector3 *dir) { return c->ai_move_frame(flags, dir); }
void rs_cb_ai_on_death(Character *c) { c->on_death(); }
const char *rs_cb_ai_get_name(Character *c) { return c->get_name(); }
int rs_cb_ai_name_hash_nocase(const char *name) { return name_hash_nocase(name); }
#endif
// The C++ passes the owner pointer truncated to int as the unused first argument: kept.
void rs_cb_ai_combat_set_target(Character *owner, Character *t) { owner->combat.set_target((int)(intptr_t)owner, t); }
#ifndef RUST_AI_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ai_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
void rs_cb_ai_timer_set_random(GameTimer *t, int min_ms, int max_ms) { t->SetRandomTimeout(min_ms, max_ms); }
bool rs_cb_ai_timer_elapsed(GameTimer *t) { return t->elapsed(); }
int rs_cb_ai_timer_remaining(GameTimer *t) { return t->GetRemainingTime(); }
int rs_cb_ai_timer_elapsed_time(GameTimer *t) { return t->GetElapsedTime(); }
void rs_cb_ai_timer_invalidate(GameTimer *t) { t->invalidate(); }
void rs_cb_ai_timer_reset(GameTimer *t) { t->reset(); }
bool rs_cb_ai_rtimer_valid(RealtimeTimer *t) { return t->valid(); }
bool rs_cb_ai_rtimer_elapsed(RealtimeTimer *t) { return t->elapsed(); }
void rs_cb_ai_rtimer_set(RealtimeTimer *t, int ms) { t->SetTimeout(ms); }
void rs_cb_ai_handle_slot_release(int h) { handle_slot_release(h); }
#endif
void rs_cb_ai_mp_send_swi_hide(Character *c) { mp_send_swi_hide(c); }
#ifndef RUST_AI_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ai_player_start_skill_cooldown(Character *c, int skill) { player_start_skill_cooldown(c, skill); }
float rs_cb_ai_frand_range(float lo, float hi) { return frand_range(lo, hi); }
#endif
void rs_cb_ai_mp_send_new_path(Character *c) { mp_send_new_path(c); }
void rs_cb_ai_mp_broadcast_ai_disable(Character *c, int kind, int ms) { mp_broadcast_ai_disable(c, kind, ms); }
void rs_cb_ai_mp_send_swi_2dir() { mp_send_swi_2dir(); }
void rs_cb_ai_mp_send_obj_update(Character *c, int a) { mp_send_obj_update(c, a); }
void rs_cb_ai_mp_send_swi_ndir() { mp_send_swi_ndir(); }
#ifndef RUST_AI_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ai_boss_ai_unload(ai_state *s) { s->boss_ai_unload(); }
void rs_cb_ai_boss_ai_load(ai_state *s) { s->boss_ai_load(); }
void rs_cb_ai_boss_ai_check_stage(ai_state *s) { s->boss_ai_check_stage(); }
void rs_cb_ai_boss_ai_idle_dispatch(ai_state *s) { s->boss_ai_idle_dispatch(); }
bool rs_cb_ai_boss_species_mounted_stage(int species) { return boss_species_mounted_stage(species); }
void rs_cb_ai_boss_ai_do_frame_hook(Character *c) { boss_ai_do_frame_hook(c); }
void rs_cb_ai_path_free(ai_path *p) { ai_path_free(p); }
ai_path *rs_cb_ai_path_find(const vector3 *from, int fl, vector3 *to, int tl, int size, float bias)
{
    return ai_path_find(from, fl, to, tl, size, bias);
}
bool rs_cb_ai_uses_pathfinding(Character *c) { return character_uses_pathfinding(c); }
void rs_cb_ai_pathfinding_init() { pathfinding_init(); }
void rs_cb_ai_goals_clear(ai_state *s) { s->goals_clear(); }
int rs_cb_ai_goal_find(ai_state *s, int mask, int type, int a, int b, int c, vector3 *d, int e, int f)
{
    return s->goal_find(mask, type, a, b, c, d, e, f);
}
bool rs_cb_ai_goal_remove(ai_state *s, int slot) { return s->goal_remove(slot); }
int rs_cb_ai_goal_alloc(ai_state *s, int type, int priority, unsigned int flags, int target, vector3 *pos, int layer, int spell)
{
    return s->goal_alloc(type, priority, flags, target, pos, layer, spell);
}
int rs_cb_ai_goal_add(ai_state *s, int type, int priority, unsigned int flags, int target, vector3 *pos, int layer, int spell,
                      float arg)
{
    return s->goal_add(type, priority, flags, target, pos, layer, spell, arg);
}
void rs_cb_ai_goals_remove_type1(ai_state *s) { s->goals_remove_type1(); }
void rs_cb_ai_hud_knocked_down() { hud_show_message(XSTR("Knocked Down!", 6)); }
void rs_cb_ai_fx_end_owned(int h, int destroy) { fx_end_owned(h, destroy); }
#endif
void rs_cb_ai_print_class_die(bool dies)
{
    if (dies)
        printf("AI_CLASS : DIE\n");
    else
        printf("AI_CLASS : OF_SHOULD_BE_DEAD\n");
}
#ifndef RUST_AI_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ai_think(ai_state *s) { s->think(); }
void rs_cb_ai_mode_hiding_frame(ai_state *s) { s->mode_hiding_frame(); }
void rs_cb_ai_mode_sneaking_frame(ai_state *s) { s->mode_sneaking_frame(); }
void rs_cb_ai_mode_traveling_frame(ai_state *s) { s->mode_traveling_frame(); }
void rs_cb_ai_mode_combat_frame(ai_state *s) { s->mode_combat_frame(); }
void rs_cb_ai_mode_cast_spell_frame(ai_state *s) { s->mode_cast_spell_frame(); }
void rs_cb_ai_summon_emerge_update(ai_state *s) { s->summon_emerge_update(); }
void rs_cb_ai_mode_disabled_frame(ai_state *s) { s->mode_disabled_frame(); }
bool rs_cb_ai_is_locally_controlled(Character *c) { return character_is_locally_controlled(c); }
int rs_cb_ai_timer_get(int scale) { return timer_get(scale); }
void rs_cb_ai_get_bounding_sphere(Character *c, vector3 *centre, float *radius) { c->instance->get_bounding_sphere(centre, radius); }
void rs_cb_ai_unrotate(vector3 *v, Character *c) { v->unrotate(c->orient); }
bool rs_cb_ai_gr_cull_sphere(const vector3 *centre, float radius, bool ignore_far) { return gr_cull_sphere(centre, radius, ignore_far); }
void rs_cb_ai_normalize(vector3 *v) { v->normalize(); }
void rs_cb_ai_normalize_safe(vector3 *v) { v->normalize_safe(); }
void rs_cb_ai_zero(vector3 *v) { v->zero(); }
bool rs_cb_ai_cutscene_script_is_active() { return cutscene_script_is_active(); }
void rs_cb_ai_groups_frame() { ai_groups_frame(); }
obj *rs_cb_ai_obj_from_handle_b(int h) { return obj_from_handle_b(h); }
vfx_base *rs_cb_ai_effect_get_base(int index) { return effect_get_base(index); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "ai", F_COUNT, fn_names, rs_ai_counters, fn_checked);

static int count_checked()
{
    int k = 0;
    for (int f = 0; f < F_COUNT; f++)
        k += fn_checked[f];
    return k;
}

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_AI_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static void rust_ai_report(const char *when)
{
    // The event slot after the functions (src/rust/notes/ai.md, "Undefined behaviour").
    char extra[96];
    snprintf(extra, sizeof extra, "; events: attack point index out of range %llu", rs_ai_counters[F_COUNT]);
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void rust_ai_atexit() { rust_ai_report("at exit"); }

void rust_ai_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_ai_atexit)) {
    case 1:
        if (check_build)
            exp_log("rust ai: check mode (--rust-check): the AI unit's %d check-mode functions run the Rust and the C++ (the "
                    "C++ result is used; ai_update_perception in one call of 16); its %d trace-only functions run the C++ "
                    "alone", count_checked(), F_COUNT - count_checked());
        else
            exp_log("rust ai: --rust: the AI unit's %d functions run in Rust", F_COUNT);
        break;
    case 2:
        rust_ai_report("5 s");
        break;
    }
}
#else
void rust_ai_frame() {}
#endif // FIXED_BUILD

void rust_ai_level_loaded() {}

static ai_state_ai_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_ai_cpp, s); }

#ifndef RUST_AI_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void ai_state::call_for_help() { rs_ai_call_for_help(this); }
void ai_state::init() { rs_ai_init(this); }
void ai_state::shutdown() { rs_ai_shutdown(this); }
void ai_state::reset() { rs_ai_reset(this); }
void ai_state::reset_party_member() { rs_ai_reset_party_member(this); }
int ai_state::count_attack_slots_used() { return rs_ai_count_attack_slots_used(this); }
void ai_state::attack_slot_direction(vector3 *out, int slot) { rs_ai_attack_slot_direction(this, out, slot); }
int ai_state::pick_attack_slot(Character *attacker) { return rs_ai_pick_attack_slot(this, attacker); }
void ai_state::claim_attack_slot(Character *self, Character *attacker, int ms, int slot)
{
    rs_ai_claim_attack_slot(this, self, attacker, ms, slot);
}
void ai_state::offset_point_sideways(const vector3 *pos, const vector3 *offset) { rs_ai_offset_point_sideways(this, pos, offset); }
void ai_frame(Character *c) { rs_ai_frame(c); }
bool ai_update_perception(Character *c) { return rs_ai_update_perception(c); }
bool ai_state::is_traveling_sub0() { return rs_ai_is_traveling_sub0(this); }
bool ai_state::is_traveling_sub1() { return rs_ai_is_traveling_sub1(this); }
bool ai_state::is_following_leader() { return rs_ai_is_following_leader(this); }
bool ai_state::is_combat_e_or_sneak_attack() { return rs_ai_is_combat_e_or_sneak_attack(this); }
bool ai_state::is_attacking() { return rs_ai_is_attacking(this); }
bool ai_state::is_combat_sub10() { return rs_ai_is_combat_sub10(this); }
bool ai_state::is_combat_sub16_17() { return rs_ai_is_combat_sub16_17(this); }
bool ai_state::is_combat_sub16() { return rs_ai_is_combat_sub16(this); }
bool ai_state::is_casting() { return rs_ai_is_casting(this); }
bool ai_state::is_combat_sub11() { return rs_ai_is_combat_sub11(this); }
bool ai_state::is_mode(int m, int sub) { return rs_ai_is_mode(this, m, sub); }
int ai_state::set_mode(int new_mode, int new_sub) { return rs_ai_set_mode(this, new_mode, new_sub); }
int ai_state::get_mode() { return rs_ai_get_mode(this); }
void ai_state::set_18(int style) { rs_ai_set_18(this, style); }
int ai_state::get_combat_style() { return rs_ai_get_combat_style(this); }
bool ai_state::path_get_destination(vector3 *out) { return rs_ai_path_get_destination(this, out); }
int ai_state::count_engaged_attackers(bool ignore_goals) { return rs_ai_count_engaged_attackers(this, ignore_goals); }
int ai_state::count_attackers() { return rs_ai_count_attackers(this); }
bool ai_state::can_backstab_target(Character *t) { return rs_ai_can_backstab_target(this, t); }
void ai_state::go_inactive() { rs_ai_go_inactive(this); }
void ai_state::go_idle() { rs_ai_go_idle(this); }
void ai_state::go_mount_idle() { rs_ai_go_mount_idle(this); }
void ai_state::begin_emerge() { rs_ai_begin_emerge(this); }
void ai_state::class_die() { rs_ai_class_die(this); }
void ai_state::travel_to_xyz(vector3 dest) { rs_ai_travel_to_xyz(this, &dest); }
void ai_state::travel_to_point(vector3 *pos, int n) { rs_ai_travel_to_point(this, pos, n); }
void ai_state::path_begin() { rs_ai_path_begin(this); }
ai_path *ai_state::set_path(vector3 *start, ai_path *p) { return rs_ai_set_path(this, start, p); }
ai_path *ai_state::path_find_new(vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias)
{
    return rs_ai_path_find_new(this, from, from_layer, to, to_layer, size, cost_bias);
}
ai_path *ai_state::path_find_append(vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias)
{
    return rs_ai_path_find_append(this, from, from_layer, to, to_layer, size, cost_bias);
}
int ai_state::path_to(vector3 *from, int from_layer, vector3 *to, int to_layer, int unused, int size, bool append, bool keep_flag)
{
    return rs_ai_path_to(this, from, from_layer, to, to_layer, unused, size, append, keep_flag);
}
int ai_state::add_travel(vector3 *pos, int layer, int priority, bool walk) { return rs_ai_add_travel(this, pos, layer, priority, walk); }
int ai_state::add_attack(Character *t, int priority) { return rs_ai_add_attack(this, t, priority); }
int ai_state::set_combat_mode_goal(bool on, int priority) { return rs_ai_set_combat_mode_goal(this, on, priority); }
int ai_state::add_cast_spell(int spell, int priority) { return rs_ai_add_cast_spell(this, spell, priority); }
int ai_state::add_cast_at_target(int spell, Character *t, int priority) { return rs_ai_add_cast_at_target(this, spell, t, priority); }
int ai_state::add_cast_at_point(int spell, vector3 *pos, int layer, int priority)
{
    return rs_ai_add_cast_at_point(this, spell, pos, layer, priority);
}
int ai_state::add_move_to(vector3 *pos, int layer, bool walk, int priority) { return rs_ai_add_move_to(this, pos, layer, walk, priority); }
int ai_state::add_move_to_timed(vector3 *pos, int layer, float f, bool walk, int ms)
{
    return rs_ai_add_move_to_timed(this, pos, layer, f, walk, ms);
}
int ai_state::add_skill_from_behind(Character *t, int priority) { return rs_ai_add_skill_from_behind(this, t, priority); }
int ai_state::knock_down_local(int ms) { return rs_ai_knock_down_local(this, ms); }
void ai_state::knock_down(int ms) { rs_ai_knock_down(this, ms); }
int ai_state::disable_2f_local() { return rs_ai_disable_2f_local(this); }
void ai_state::disable_2f() { rs_ai_disable_2f(this); }
void ai_state::disable_31() { rs_ai_disable_31(this); }
int ai_state::add_hide() { return rs_ai_add_hide(this); }
int ai_state::add_sneak() { return rs_ai_add_sneak(this); }
void ai_state::attack_target(Character *t) { rs_ai_attack_target(this, t); }
void ai_state::attack_target_sub10(Character *t) { rs_ai_attack_target_sub10(this, t); }
void ai_state::net_attack_target(Character *t) { rs_ai_net_attack_target(this, t); }
void ai_state::start_travel(bool walk) { rs_ai_start_travel(this, walk); }
void ai_state::charge_target(Character *t) { rs_ai_charge_target(this, t); }
void ai_state::travel_to_current_dest() { rs_ai_travel_to_current_dest(this); }
void ai_state::enter_sneaking() { rs_ai_enter_sneaking(this); }
void ai_state::enter_hiding(int enter) { rs_ai_enter_hiding(this, enter); }
int ai_state::save(ubyte *out) { return rs_ai_save(this, out); }
int ai_state::load(const ubyte *in) { return rs_ai_load(this, in); }
void ai_global_init() { rs_ai_global_init(); }
void ai_do_frame() { rs_ai_do_frame(); }
void ai_state::enter_combat() { rs_ai_enter_combat(this); }
bool ai_state::is_disabled_2c() { return rs_ai_is_disabled_2c(this); }
bool ai_state::is_knocked_down() { return rs_ai_is_knocked_down(this); }
bool ai_state::is_disabled_2e() { return rs_ai_is_disabled_2e(this); }
bool ai_state::is_disabled_any() { return rs_ai_is_disabled_any(this); }
bool ai_state::can_be_knocked_down() { return rs_ai_can_be_knocked_down(this); }
void cast_effect_tracks_reset() { rs_ai_cast_effect_tracks_reset(); }
void cast_effect_track_add(int spell, int handle) { rs_ai_cast_effect_track_add(spell, handle); }
int cast_effect_track_count() { return rs_ai_cast_effect_track_count(); }

#else // RUST_AI_CHECK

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
unsigned long long rust_ai_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)
#define AI_PERCEPTION_SAMPLE 16

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

void ai_state::call_for_help() { TRACE_ONLY(F_CALL_FOR_HELP, cpp_ai(this)->cpp_call_for_help()); }
void ai_state::init() { TRACE_ONLY(F_INIT, cpp_ai(this)->cpp_init()); }
void ai_state::shutdown() { TRACE_ONLY(F_SHUTDOWN, cpp_ai(this)->cpp_shutdown()); }
void ai_state::reset() { TRACE_ONLY(F_RESET, cpp_ai(this)->cpp_reset()); }
void ai_state::reset_party_member() { TRACE_ONLY(F_RESET_PARTY_MEMBER, cpp_ai(this)->cpp_reset_party_member()); }
void ai_frame(Character *c) { TRACE_ONLY(F_AI_FRAME, cpp_ai_frame(c)); }
int ai_state::set_mode(int new_mode, int new_sub) { TRACE_ONLY(F_SET_MODE, cpp_ai(this)->cpp_set_mode(new_mode, new_sub)); }
void ai_state::go_inactive() { TRACE_ONLY(F_GO_INACTIVE, cpp_ai(this)->cpp_go_inactive()); }
void ai_state::go_idle() { TRACE_ONLY(F_GO_IDLE, cpp_ai(this)->cpp_go_idle()); }
void ai_state::go_mount_idle() { TRACE_ONLY(F_GO_MOUNT_IDLE, cpp_ai(this)->cpp_go_mount_idle()); }
void ai_state::begin_emerge() { TRACE_ONLY(F_BEGIN_EMERGE, cpp_ai(this)->cpp_begin_emerge()); }
void ai_state::class_die() { TRACE_ONLY(F_CLASS_DIE, cpp_ai(this)->cpp_class_die()); }
void ai_state::travel_to_xyz(vector3 dest) { TRACE_ONLY(F_TRAVEL_TO_XYZ, cpp_ai(this)->cpp_travel_to_xyz(dest)); }
void ai_state::travel_to_point(vector3 *pos, int n) { TRACE_ONLY(F_TRAVEL_TO_POINT, cpp_ai(this)->cpp_travel_to_point(pos, n)); }
void ai_state::path_begin() { TRACE_ONLY(F_PATH_BEGIN, cpp_ai(this)->cpp_path_begin()); }
ai_path *ai_state::set_path(vector3 *start, ai_path *p) { TRACE_ONLY(F_SET_PATH, cpp_ai(this)->cpp_set_path(start, p)); }
ai_path *ai_state::path_find_new(vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias)
{
    TRACE_ONLY(F_PATH_FIND_NEW, cpp_ai(this)->cpp_path_find_new(from, from_layer, to, to_layer, size, cost_bias));
}
ai_path *ai_state::path_find_append(vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias)
{
    TRACE_ONLY(F_PATH_FIND_APPEND, cpp_ai(this)->cpp_path_find_append(from, from_layer, to, to_layer, size, cost_bias));
}
int ai_state::path_to(vector3 *from, int from_layer, vector3 *to, int to_layer, int unused, int size, bool append, bool keep_flag)
{
    TRACE_ONLY(F_PATH_TO, cpp_ai(this)->cpp_path_to(from, from_layer, to, to_layer, unused, size, append, keep_flag));
}
int ai_state::add_travel(vector3 *pos, int layer, int priority, bool walk)
{
    TRACE_ONLY(F_ADD_TRAVEL, cpp_ai(this)->cpp_add_travel(pos, layer, priority, walk));
}
int ai_state::add_attack(Character *t, int priority) { TRACE_ONLY(F_ADD_ATTACK, cpp_ai(this)->cpp_add_attack(t, priority)); }
int ai_state::set_combat_mode_goal(bool on, int priority)
{
    TRACE_ONLY(F_SET_COMBAT_MODE_GOAL, cpp_ai(this)->cpp_set_combat_mode_goal(on, priority));
}
int ai_state::add_cast_spell(int spell, int priority) { TRACE_ONLY(F_ADD_CAST_SPELL, cpp_ai(this)->cpp_add_cast_spell(spell, priority)); }
int ai_state::add_cast_at_target(int spell, Character *t, int priority)
{
    TRACE_ONLY(F_ADD_CAST_AT_TARGET, cpp_ai(this)->cpp_add_cast_at_target(spell, t, priority));
}
int ai_state::add_cast_at_point(int spell, vector3 *pos, int layer, int priority)
{
    TRACE_ONLY(F_ADD_CAST_AT_POINT, cpp_ai(this)->cpp_add_cast_at_point(spell, pos, layer, priority));
}
int ai_state::add_move_to(vector3 *pos, int layer, bool walk, int priority)
{
    TRACE_ONLY(F_ADD_MOVE_TO, cpp_ai(this)->cpp_add_move_to(pos, layer, walk, priority));
}
int ai_state::add_move_to_timed(vector3 *pos, int layer, float f, bool walk, int ms)
{
    TRACE_ONLY(F_ADD_MOVE_TO_TIMED, cpp_ai(this)->cpp_add_move_to_timed(pos, layer, f, walk, ms));
}
int ai_state::add_skill_from_behind(Character *t, int priority)
{
    TRACE_ONLY(F_ADD_SKILL_FROM_BEHIND, cpp_ai(this)->cpp_add_skill_from_behind(t, priority));
}
int ai_state::knock_down_local(int ms) { TRACE_ONLY(F_KNOCK_DOWN_LOCAL, cpp_ai(this)->cpp_knock_down_local(ms)); }
void ai_state::knock_down(int ms) { TRACE_ONLY(F_KNOCK_DOWN, cpp_ai(this)->cpp_knock_down(ms)); }
int ai_state::disable_2f_local() { TRACE_ONLY(F_DISABLE_2F_LOCAL, cpp_ai(this)->cpp_disable_2f_local()); }
void ai_state::disable_2f() { TRACE_ONLY(F_DISABLE_2F, cpp_ai(this)->cpp_disable_2f()); }
void ai_state::disable_31() { TRACE_ONLY(F_DISABLE_31, cpp_ai(this)->cpp_disable_31()); }
int ai_state::add_hide() { TRACE_ONLY(F_ADD_HIDE, cpp_ai(this)->cpp_add_hide()); }
int ai_state::add_sneak() { TRACE_ONLY(F_ADD_SNEAK, cpp_ai(this)->cpp_add_sneak()); }
void ai_state::attack_target(Character *t) { TRACE_ONLY(F_ATTACK_TARGET, cpp_ai(this)->cpp_attack_target(t)); }
void ai_state::attack_target_sub10(Character *t) { TRACE_ONLY(F_ATTACK_TARGET_SUB10, cpp_ai(this)->cpp_attack_target_sub10(t)); }
void ai_state::net_attack_target(Character *t) { TRACE_ONLY(F_NET_ATTACK_TARGET, cpp_ai(this)->cpp_net_attack_target(t)); }
void ai_state::start_travel(bool walk) { TRACE_ONLY(F_START_TRAVEL, cpp_ai(this)->cpp_start_travel(walk)); }
void ai_state::charge_target(Character *t) { TRACE_ONLY(F_CHARGE_TARGET, cpp_ai(this)->cpp_charge_target(t)); }
void ai_state::travel_to_current_dest() { TRACE_ONLY(F_TRAVEL_TO_CURRENT_DEST, cpp_ai(this)->cpp_travel_to_current_dest()); }
void ai_state::enter_sneaking() { TRACE_ONLY(F_ENTER_SNEAKING, cpp_ai(this)->cpp_enter_sneaking()); }
void ai_state::enter_hiding(int enter) { TRACE_ONLY(F_ENTER_HIDING, cpp_ai(this)->cpp_enter_hiding(enter)); }
void ai_global_init() { TRACE_ONLY(F_GLOBAL_INIT, cpp_ai_global_init()); }
void ai_do_frame() { TRACE_ONLY(F_DO_FRAME, cpp_ai_do_frame()); }
void ai_state::enter_combat() { TRACE_ONLY(F_ENTER_COMBAT, cpp_ai(this)->cpp_enter_combat()); }

// ---- The check-mode functions ---------------------------------------------------------------------------------------

// A getter of the ai_state that writes nothing: both sides, the results compared.
#define GETTER(F, type, name, ck)                                                                                      \
    type ai_state::name()                                                                                              \
    {                                                                                                                  \
        NESTED(F, cpp_ai(this)->cpp_##name());                                                                         \
        rg_check c;                                                                                                    \
        ck_begin(&c, F);                                                                                               \
        rg_snap_save(&snap);                                                                                           \
        type r = rs_ai_##name(this);                                                                                   \
        ck_mid(&c);                                                                                                    \
        type k = cpp_ai(this)->cpp_##name();                                                                           \
        ck(&c, "result", r, k);                                                                                        \
        ck_end(&c);                                                                                                    \
        return k;                                                                                                      \
    }
GETTER(F_COUNT_ATTACK_SLOTS_USED, int, count_attack_slots_used, rg_ck_i)
GETTER(F_IS_TRAVELING_SUB0, bool, is_traveling_sub0, rg_ck_i)
GETTER(F_IS_TRAVELING_SUB1, bool, is_traveling_sub1, rg_ck_i)
GETTER(F_IS_FOLLOWING_LEADER, bool, is_following_leader, rg_ck_i)
GETTER(F_IS_COMBAT_E_OR_SNEAK_ATTACK, bool, is_combat_e_or_sneak_attack, rg_ck_i)
GETTER(F_IS_ATTACKING, bool, is_attacking, rg_ck_i)
GETTER(F_IS_COMBAT_SUB10, bool, is_combat_sub10, rg_ck_i)
GETTER(F_IS_COMBAT_SUB16_17, bool, is_combat_sub16_17, rg_ck_i)
GETTER(F_IS_COMBAT_SUB16, bool, is_combat_sub16, rg_ck_i)
GETTER(F_IS_CASTING, bool, is_casting, rg_ck_i)
GETTER(F_IS_COMBAT_SUB11, bool, is_combat_sub11, rg_ck_i)
GETTER(F_GET_MODE, int, get_mode, rg_ck_i)
GETTER(F_GET_COMBAT_STYLE, int, get_combat_style, rg_ck_i)
GETTER(F_COUNT_ATTACKERS, int, count_attackers, rg_ck_i)
GETTER(F_IS_DISABLED_2C, bool, is_disabled_2c, rg_ck_i)
GETTER(F_IS_KNOCKED_DOWN, bool, is_knocked_down, rg_ck_i)
GETTER(F_IS_DISABLED_2E, bool, is_disabled_2e, rg_ck_i)
GETTER(F_IS_DISABLED_ANY, bool, is_disabled_any, rg_ck_i)
GETTER(F_CAN_BE_KNOCKED_DOWN, bool, can_be_knocked_down, rg_ck_i)

bool ai_state::is_mode(int m, int sub)
{
    NESTED(F_IS_MODE, cpp_ai(this)->cpp_is_mode(m, sub));
    rg_check c;
    ck_begin(&c, F_IS_MODE);
    rg_snap_save(&snap);
    bool r = rs_ai_is_mode(this, m, sub);
    ck_mid(&c);
    bool k = cpp_ai(this)->cpp_is_mode(m, sub);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

int ai_state::count_engaged_attackers(bool ignore_goals)
{
    NESTED(F_COUNT_ENGAGED_ATTACKERS, cpp_ai(this)->cpp_count_engaged_attackers(ignore_goals));
    rg_check c;
    ck_begin(&c, F_COUNT_ENGAGED_ATTACKERS);
    rg_snap_save(&snap);
    int r = rs_ai_count_engaged_attackers(this, ignore_goals);
    ck_mid(&c);
    int k = cpp_ai(this)->cpp_count_engaged_attackers(ignore_goals);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

int ai_state::pick_attack_slot(Character *attacker)
{
    NESTED(F_PICK_ATTACK_SLOT, cpp_ai(this)->cpp_pick_attack_slot(attacker));
    rg_check c;
    ck_begin(&c, F_PICK_ATTACK_SLOT);
    rg_snap_save(&snap);
    int r = rs_ai_pick_attack_slot(this, attacker);
    ck_mid(&c);
    int k = cpp_ai(this)->cpp_pick_attack_slot(attacker);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

bool ai_state::can_backstab_target(Character *t)
{
    NESTED(F_CAN_BACKSTAB_TARGET, cpp_ai(this)->cpp_can_backstab_target(t));
    rg_check c;
    ck_begin(&c, F_CAN_BACKSTAB_TARGET);
    rg_snap_save(&snap);
    bool r = rs_ai_can_backstab_target(this, t);
    ck_mid(&c);
    bool k = cpp_ai(this)->cpp_can_backstab_target(t);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// Writes only *out (another slot: nothing).
void ai_state::attack_slot_direction(vector3 *out, int slot)
{
    NESTED(F_ATTACK_SLOT_DIRECTION, cpp_ai(this)->cpp_attack_slot_direction(out, slot));
    rg_check c;
    ck_begin(&c, F_ATTACK_SLOT_DIRECTION);
    rg_snap_add(&snap, "*out", out, sizeof *out);
    rg_snap_save(&snap);
    rs_ai_attack_slot_direction(this, out, slot);
    ck_mid(&c);
    cpp_ai(this)->cpp_attack_slot_direction(out, slot);
    ck_end(&c);
}

// Writes the five attacker slots (handles and timers).
void ai_state::claim_attack_slot(Character *self, Character *attacker, int ms, int slot)
{
    NESTED(F_CLAIM_ATTACK_SLOT, cpp_ai(this)->cpp_claim_attack_slot(self, attacker, ms, slot));
    rg_check c;
    ck_begin(&c, F_CLAIM_ATTACK_SLOT);
    rg_snap_add(&snap, "attackers", attackers, sizeof attackers);
    rg_snap_save(&snap);
    rs_ai_claim_attack_slot(this, self, attacker, ms, slot);
    ck_mid(&c);
    cpp_ai(this)->cpp_claim_attack_slot(self, attacker, ms, slot);
    ck_end(&c);
}

// Writes travel_dest (normalize works on a local).
void ai_state::offset_point_sideways(const vector3 *pos, const vector3 *offset)
{
    NESTED(F_OFFSET_POINT_SIDEWAYS, cpp_ai(this)->cpp_offset_point_sideways(pos, offset));
    rg_check c;
    ck_begin(&c, F_OFFSET_POINT_SIDEWAYS);
    RG_SNAP_VAR(&snap, travel_dest);
    rg_snap_save(&snap);
    rs_ai_offset_point_sideways(this, pos, offset);
    ck_mid(&c);
    cpp_ai(this)->cpp_offset_point_sideways(pos, offset);
    ck_end(&c);
}

// Writes the character (its AI flags, frame time, flags, timer19c) and draws rand (timer19c.SetRandomTimeout). One
// call in AI_PERCEPTION_SAMPLE is compared; the rest run the C++ alone.
bool ai_update_perception(Character *ch)
{
    static unsigned sample;
    NESTED(F_UPDATE_PERCEPTION, cpp_ai_update_perception(ch));
    if (sample++ % AI_PERCEPTION_SAMPLE) {
        M.cpp[F_UPDATE_PERCEPTION]++;
        return cpp_ai_update_perception(ch);
    }
    rg_check c;
    ck_begin(&c, F_UPDATE_PERCEPTION);
    rg_snap_add(&snap, "character", ch, sizeof(Character));
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    bool r = rs_ai_update_perception(ch);
    ck_mid(&c);
    bool k = cpp_ai_update_perception(ch);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

void ai_state::set_18(int style)
{
    NESTED(F_SET_18, cpp_ai(this)->cpp_set_18(style));
    rg_check c;
    ck_begin(&c, F_SET_18);
    RG_SNAP_VAR(&snap, combat_style);
    rg_snap_save(&snap);
    rs_ai_set_18(this, style);
    ck_mid(&c);
    cpp_ai(this)->cpp_set_18(style);
    ck_end(&c);
}

bool ai_state::path_get_destination(vector3 *out)
{
    NESTED(F_PATH_GET_DESTINATION, cpp_ai(this)->cpp_path_get_destination(out));
    rg_check c;
    ck_begin(&c, F_PATH_GET_DESTINATION);
    rg_snap_add(&snap, "*out", out, sizeof *out);
    rg_snap_save(&snap);
    bool r = rs_ai_path_get_destination(this, out);
    ck_mid(&c);
    bool k = cpp_ai(this)->cpp_path_get_destination(out);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// Writes out[0..n): 4 bytes, or 244 for a monster or an NPC (the type is read before, as the function reads it).
int ai_state::save(ubyte *out)
{
    NESTED(F_SAVE, cpp_ai(this)->cpp_save(out));
    rg_check c;
    ck_begin(&c, F_SAVE);
    rg_snap_add(&snap, "out", out, owner->type == 5 || owner->type == 4 ? 4 + 5 * 48 : 4);
    rg_snap_save(&snap);
    int r = rs_ai_save(this, out);
    ck_mid(&c);
    int k = cpp_ai(this)->cpp_save(out);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

// Writes combat_style and the goals (the whole ai_state is saved).
int ai_state::load(const ubyte *in)
{
    NESTED(F_LOAD, cpp_ai(this)->cpp_load(in));
    rg_check c;
    ck_begin(&c, F_LOAD);
    rg_snap_add(&snap, "self", this, sizeof(ai_state));
    rg_snap_save(&snap);
    int r = rs_ai_load(this, in);
    ck_mid(&c);
    int k = cpp_ai(this)->cpp_load(in);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

void cast_effect_tracks_reset()
{
    NESTED(F_CAST_TRACKS_RESET, cpp_cast_effect_tracks_reset());
    rg_check c;
    ck_begin(&c, F_CAST_TRACKS_RESET);
    RG_SNAP_VAR(&snap, cast_effect_tracks);
    rg_snap_save(&snap);
    rs_ai_cast_effect_tracks_reset();
    ck_mid(&c);
    cpp_cast_effect_tracks_reset();
    ck_end(&c);
}

void cast_effect_track_add(int spell, int handle)
{
    NESTED(F_CAST_TRACK_ADD, cpp_cast_effect_track_add(spell, handle));
    rg_check c;
    ck_begin(&c, F_CAST_TRACK_ADD);
    RG_SNAP_VAR(&snap, cast_effect_tracks);
    rg_snap_save(&snap);
    rs_ai_cast_effect_track_add(spell, handle);
    ck_mid(&c);
    cpp_cast_effect_track_add(spell, handle);
    ck_end(&c);
}

int cast_effect_track_count()
{
    NESTED(F_CAST_TRACK_COUNT, cpp_cast_effect_track_count());
    rg_check c;
    ck_begin(&c, F_CAST_TRACK_COUNT);
    rg_snap_save(&snap);
    int r = rs_ai_cast_effect_track_count();
    ck_mid(&c);
    int k = cpp_cast_effect_track_count();
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}

#endif // RUST_AI_CHECK

#endif // RUST_AI_RETIRED
#endif // RUST_AI
