// The Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/ai_move.md, 2026-12-14): the glue of the module
// ai_move (game/unnamed_ai_move_0x4b1410.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_AI_MOVE. Not original code.
//
// --rust (RUST_AI_MOVE): each of the unit's 17 ported public names forwards to the Rust export rs_am_<name>
// (src/rust/pathfinding/src/ai_move.rs); the C++ bodies, renamed in the unit (engine/rust/ai_move_rust.h), are linked
// but not called. The Rust's call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_AI_MOVE_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 10 trace-only functions run the C++ only: turn_towards (plays the turn moves, turns the owner),
//     follow_path (the path-node pool, paths searched and freed, the speed), travel_steer_update (moves other party
//     members, adds goals), the six mode handlers and cast_spell_update (set_mode, moves, spells, effects, the
//     party hold). Their test is the frame-by-frame state trace of the --rust build against the plain build
//     (docs/future/repeatable-runs.md) and the out-of-game difftest (tools/rust-ai_move-difftest.mjs).
//   - the 7 check-mode functions run both sides (Rust first). Only the outermost entry compares (the depth guard
//     sends nested calls straight to the C++ body, counted as C++ calls). What each can write is in its snapshot
//     (below); steer_jitter draws one random number (frand_range), so its snapshot holds the rand state. The callees
//     they run twice are getters or write only what the snapshot holds (Observed in the code, 2026-12-14):
//     seg2d_segment_intersect / seg2d_closest_point (seg2d_denom / cross / param), pf_first_edge_crossing (the same),
//     avoid_segment_hits_prim (locals), pf_point_is_navigable (pf_select_graph: pf_cur_size / layer / graph),
//     living_from_handle, get_mount, is_mode, size_radius, get_speed, get_forward_velocity (its out-parameter),
//     distance_squared, vector3::normalize_safe (its vector), GameTimer::elapsed and SetTimeout (timer224, inside
//     the ai_state), timer_get (a QueryPerformanceCounter read). Modules of other rounds that run nested inside these
//     snapshots (pathfinding / pfgeom's compared functions, the characters' and AI's getters) save and restore
//     their own writes; the ones they share with this module (seg2d_*, pf_cur_*) are in this module's snapshot too.
#ifdef RUST_AI_MOVE
#ifndef RUST_AI_MOVE_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/ai_move.rs, the public names tools/retire-aliases/ai_move.txt

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/ai_move_rust.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/item_paging.h"
#include "engine/spells/spells.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/geom/vfx.h"
#include "summoner/summoner.h"
#include "summoner/gametarget.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

extern bool Use_turn_anims;
extern float ai_path_remaining;
extern float ai_wall_hit_dist;
extern pf_edge *ai_wall_hit_edge;
extern int ai_wall_hit_layer;
extern bool ai_wall_hit_obstacle;
extern vector2 *ai_wall_hit_a;
extern vector2 *ai_wall_hit_b;

enum {
    F_FIND_NEAREST_WALL_HIT, F_PROBE_MOVE_FOR_WALLS, F_CLOSEST_APPROACH_TIME, F_AVOID_CHARACTERS, F_STEER_JITTER,
    F_PATH_CLOSEST_POINT, F_WALL_AVOID_STEER, F_TURN_TOWARDS, F_FOLLOW_PATH, F_TRAVEL_STEER_UPDATE,
    F_MODE_TRAVELING_FRAME, F_MODE_CAST_SPELL_FRAME, F_SUMMON_EMERGE_UPDATE, F_CAST_SPELL_UPDATE,
    F_MODE_DISABLED_FRAME, F_MODE_HIDING_FRAME, F_MODE_SNEAKING_FRAME, F_COUNT
};
static_assert(F_COUNT == RS_AM_FUNCS, "rust_ai_move: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "ai_find_nearest_wall_hit", "ai_probe_move_for_walls", "closest_approach_time", "avoid_characters", "steer_jitter",
    "path_closest_point", "wall_avoid_steer", "turn_towards", "follow_path", "travel_steer_update",
    "mode_traveling_frame", "mode_cast_spell_frame", "summon_emerge_update", "cast_spell_update",
    "mode_disabled_frame", "mode_hiding_frame", "mode_sneaking_frame",
};
// 1 = compared in check mode, 0 = trace-only.
static const unsigned char fn_checked[F_COUNT] = { 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 };

// ---- The shims: every call of the Rust into other C++ ------------------------------------------------------------------

extern "C" {
#ifndef RUST_AI_MOVE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *rs_cb_am_living_from_handle(int h) { return living_from_handle(h); }
obj *rs_cb_am_obj_from_handle(int h) { return obj_from_handle(h); }
Player *rs_cb_am_player_from_handle(int h) { return player_from_handle(h); }
float rs_cb_am_size_radius(Character *c) { return c->size_radius(); }
void rs_cb_am_get_forward_velocity(Character *c, vector3 *out) { c->get_forward_velocity(out); }
float rs_cb_am_distance_squared(const vector3 *a, const vector3 *b) { return distance_squared(a, b); }
Character *rs_cb_am_get_mount(Character *c) { return c->get_mount(); }
Character *rs_cb_am_get_rider(Character *c) { return c->get_rider(); }
bool rs_cb_am_is_mount(Character *c) { return c->is_mount(); }
float rs_cb_am_get_speed(Character *c) { return c->get_speed(); }
float rs_cb_am_get_698(Character *c) { return c->get_698(); }
bool rs_cb_am_is_mode(ai_state *s, int mode, int sub) { return s->is_mode(mode, sub); }
int rs_cb_am_set_mode(ai_state *s, int mode, int sub) { return s->set_mode(mode, sub); }
void rs_cb_am_go_idle(ai_state *s) { s->go_idle(); }
bool rs_cb_am_is_attacking(ai_state *s) { return s->is_attacking(); }
void rs_cb_am_goals_remove_type9(ai_state *s) { s->goals_remove_type9(); }
ai_path *rs_cb_am_path_find_new(ai_state *s, vector3 *from, int fl, vector3 *to, int tl, int size, float bias)
{
    return s->path_find_new(from, fl, to, tl, size, bias);
}
int rs_cb_am_path_to(ai_state *s, vector3 *from, int fl, vector3 *to, int tl, int unused, int size, bool append, bool keep)
{
    return s->path_to(from, fl, to, tl, unused, size, append, keep);
}
void rs_cb_am_disable_31(ai_state *s) { s->disable_31(); }
bool rs_cb_am_goal_remove(ai_state *s, int slot) { return s->goal_remove(slot); }
int rs_cb_am_goal_find(ai_state *s, int mask, int type, int a, int b, int c, vector3 *d, int e, int f)
{
    return s->goal_find(mask, type, a, b, c, d, e, f);
}
float rs_cb_am_boss_turn_rate_override(ai_state *s) { return s->boss_turn_rate_override(); }
bool rs_cb_am_timer_elapsed(GameTimer *t) { return t->elapsed(); }
void rs_cb_am_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
void rs_cb_am_timer_set_random(GameTimer *t, int min_ms, int max_ms) { t->SetRandomTimeout(min_ms, max_ms); }
bool rs_cb_am_timer_valid(GameTimer *t) { return t->valid(); }
void rs_cb_am_timer_invalidate(GameTimer *t) { t->invalidate(); }
int rs_cb_am_timer_elapsed_time(GameTimer *t) { return t->GetElapsedTime(); }
void rs_cb_am_normalize_safe(vector3 *v) { v->normalize_safe(); }
void rs_cb_am_normalize(vector3 *v) { v->normalize(); }
float rs_cb_am_normalize_length(vector3 *v) { return v->normalize_length(); }
float rs_cb_am_normalize_safe_length(vector3 *v) { return v->normalize_safe_length(); }
void rs_cb_am_zero(vector3 *v) { v->zero(); }
void rs_cb_am_random_direction(vector3 *v) { v->random_direction(); }
void rs_cb_am_rotate_about_axis(vector3 *out, const vector3 *v, float angle, const vector3 *origin, const vector3 *axis)
{
    vector3_rotate_about_axis(out, v, angle, origin, axis);
}
bool rs_cb_am_pf_point_is_navigable(const vector3 *p, int size, int layer) { return pf_point_is_navigable(p, size, layer); }
bool rs_cb_am_pf_first_edge_crossing(const seg2d *seg, int layer, vector2 *hit, int *hit_layer)
{
    return pf_first_edge_crossing(seg, layer, hit, hit_layer);
}
int rs_cb_am_seg2d_segment_intersect(const seg2d *a, const seg2d *b, vector2 *out) { return seg2d_segment_intersect(a, b, out); }
bool rs_cb_am_avoid_segment_hits_prim(const avoid_obstacle *ob, const vector2 *a, const vector2 *b, float margin)
{
    return avoid_segment_hits_prim(ob, a, b, margin);
}
void rs_cb_am_seg2d_closest_point(vector2 *p, const seg2d *s, vector2 *out) { seg2d_closest_point(p, s, out); }
void rs_cb_am_pf_select_graph(int size, int layer) { pf_select_graph(size, layer); }
bool rs_cb_am_pf_straight_walk_clear(const vector2 *a, int al, const vector2 *b, int bl, int flags)
{
    return pf_straight_walk_clear(a, al, b, bl, flags);
}
ai_path *rs_cb_am_ai_path_pop_node(ai_path *p) { return ai_path_pop_node(p); }
ai_path *rs_cb_am_ai_path_find(const vector3 *from, int fl, vector3 *to, int tl, int size, float bias)
{
    return ai_path_find(from, fl, to, tl, size, bias);
}
void rs_cb_am_ai_path_free(ai_path *p) { ai_path_free(p); }
#endif
ai_path *rs_cb_am_ai_path_node_create_b(const vector3 *pos, int layer, ai_path *next) { return ai_path_node_create_b(*pos, layer, next); }
#ifndef RUST_AI_MOVE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_am_pf_check_direct_walk(const vector3 *from, const vector3 *to, int layer, int size, const float *max_len)
{
    return pf_check_direct_walk(from, to, layer, size, max_len);
}
#endif
int rs_cb_am_pf_trace_edge_crossings(const vector3 *p, int layer, const vector3 *dest) { return pf_trace_edge_crossings(p, layer, *dest); }
#ifndef RUST_AI_MOVE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_am_pf_find_nearest_navigable_point(vector3 *p, int size, int layer) { return pf_find_nearest_navigable_point(p, size, layer); }
float rs_cb_am_frand() { return frand(); }
float rs_cb_am_frand_range(float lo, float hi) { return frand_range(lo, hi); }
int rs_cb_am_timer_get(int scale) { return timer_get(scale); }
bool rs_cb_am_move_playing(Character *c, int anim, float *t) { return c->move_playing(anim, t); }
move_info *rs_cb_am_get_current_move(Character *c) { return c->get_current_move(); }
move_info *rs_cb_am_find_move(Character *c, int cat, int id) { return c->find_move(cat, id); }
int rs_cb_am_play_move(Character *c, int m, float speed, bool keep, bool clear, bool held) { return c->play_move(m, speed, keep, clear, held); }
void rs_cb_am_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }
void rs_cb_am_set_anim_speed(Character *c, int anim, float scale) { c->instance->set_anim_speed(anim, scale); }
void rs_cb_am_get_root_velocity(Character *c) { c->instance->get_root_velocity(); }
#endif
void rs_cb_am_sum_root_velocity(Character *c, vector3 *out)
{
    vector3 v;
    v = c->instance->sum_root_velocity();
    *out = v;
}
#ifndef RUST_AI_MOVE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_am_orthogonalize(Character *c) { c->orient.orthogonalize(); }
#endif
void rs_cb_am_orient_mul(Character *c, const matrix *rot) { c->orient = c->orient * *rot; }
#ifndef RUST_AI_MOVE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_am_set_from_angles(matrix *m, float p, float b, float h) { m->set_from_angles(p, b, h); }
void rs_cb_am_set_6ac(Character *c, float v) { c->set_6ac(v); }
float rs_cb_am_stopping_distance(Character *c, vector3 *out) { return c->stopping_distance(out); }
float rs_cb_am_distance_to_reach_speed(Character *c, float s) { return c->distance_to_reach_speed(s); }
float rs_cb_am_distance_to_reach_blend(Character *c, float b) { return c->distance_to_reach_blend(b); }
bool rs_cb_am_has_status(Character *c, int s) { return c->has_status(s); }
void rs_cb_am_ai_add_goal9(Character *c, vector3 *p, int layer, int pri, bool a) { c->ai_add_goal9(p, layer, pri, a); }
int rs_cb_am_move_trigger_fired(Character *c, int trig, bool latch) { return c->move_trigger_fired(trig, latch); }
bool rs_cb_am_move_finished(Character *c, int m) { return c->move_finished(m); }
int rs_cb_am_perform_spell_cast(Character *c, int spell, bool arg) { return c->perform_spell_cast(spell, arg); }
void rs_cb_am_status_effect_add(Character *c, int status, int ms, int spell, float value, int source, bool permanent)
{
    c->status_effect_add(status, ms, spell, value, source, permanent);
}
void rs_cb_am_clear_flag_2_4(Character *c) { c->clear_flag_2_4(); }
float rs_cb_am_move_progress(Character *c, int anim) { return c->move_progress(anim); }
void rs_cb_am_update_locomotion_anim(Character *c) { c->update_locomotion_anim(); }
void rs_cb_am_set_speed_scale(Character *c, float s, bool now) { c->set_speed_scale(s, now); }
bool rs_cb_am_is_locally_controlled(Character *c) { return character_is_locally_controlled(c); }
#endif
void rs_cb_am_mp_send_character_walk(Character *c, bool walk) { mp_send_character_walk(c, walk); }
#ifndef RUST_AI_MOVE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_am_summon_find_charinfo(int spell) { return summon_find_charinfo(spell); }
#endif
int rs_cb_am_mp_summon_try_claim() { return mp_summon_try_claim(); }
void rs_cb_am_mp_send_cast_anim(Character *c, int spell, bool flag) { mp_send_cast_anim(c, spell, flag); }
#ifndef RUST_AI_MOVE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_am_party_toggle_hold() { return party_toggle_hold(); }
void rs_cb_am_player_start_skill_cooldown(Character *c, int skill) { player_start_skill_cooldown(c, skill); }
int rs_cb_am_item_page_in(int type, int slot, int unused) { return item_page_in(type, slot, unused); }
item_info *rs_cb_am_item_create_weapon(int type) { return item_create_weapon(type); }
void rs_cb_am_character_equip_item(item_info **o1, item_info **o2, Character *c, int slot, item_info *item)
{
    character_equip_item(o1, o2, c, slot, item);
}
void rs_cb_am_spell_cast_execute(Character *c, int spell, int target, vector3 *p, int layer, int a, int st, int b)
{
    spell_cast_execute(c, spell, target, p, layer, a, st, b);
}
float rs_cb_am_fx_time_left(effect_object *fx) { return fx->instance->get_time_left(); }
void rs_cb_am_avoid_area_remove(int slot) { avoid_area_remove(slot); }
#endif
void rs_cb_am_print_destroying_aa() { printf("Destroying AA after emerge anim is over\n"); }
}

// ---- The module record and the report ------------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "ai_move", F_COUNT, fn_names, rs_ai_move_counters, fn_checked);

static int count_checked()
{
    int k = 0;
    for (int f = 0; f < F_COUNT; f++)
        k += fn_checked[f];
    return k;
}

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_AI_MOVE_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static void rust_ai_move_report(const char *when)
{
    // The two event slots after the functions (src/rust/notes/ai_move.md, "Undefined behaviour").
    char extra[200];
    snprintf(extra, sizeof extra, "; events: turn factor index out of range %llu, sneak entered without its move %llu",
             rs_ai_move_counters[F_COUNT], rs_ai_move_counters[F_COUNT + 1]);
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void rust_ai_move_atexit() { rust_ai_move_report("at exit"); }

void rust_ai_move_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_ai_move_atexit)) {
    case 1:
        if (check_build)
            exp_log("rust ai_move: check mode (--rust-check): the AI movement unit's %d check-mode functions run the Rust "
                    "and the C++ (the C++ result is used); its %d trace-only functions run the C++ alone", count_checked(),
                    F_COUNT - count_checked());
        else
            exp_log("rust ai_move: --rust: the AI movement unit's %d functions run in Rust", F_COUNT);
        break;
    case 2:
        rust_ai_move_report("5 s");
        break;
    }
}
#else
void rust_ai_move_frame() {}
#endif // FIXED_BUILD

void rust_ai_move_level_loaded() {}

static ai_state_am_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_am_cpp, s); }

#ifndef RUST_AI_MOVE_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

bool ai_find_nearest_wall_hit(vector2 *from, vector2 *to, vector3 *dir, int size, int layer, bool obstacles)
{
    return rs_am_ai_find_nearest_wall_hit(from, to, dir, size, layer, obstacles);
}
bool ai_probe_move_for_walls(vector3 *pos, vector3 *move, int size, int layer, bool obstacles)
{
    return rs_am_ai_probe_move_for_walls(pos, move, size, layer, obstacles);
}
float closest_approach_time(vector3 *va, vector3 *vb, obj *a, obj *b) { return rs_am_closest_approach_time(va, vb, a, b); }
bool ai_state::avoid_characters() { return rs_am_avoid_characters(this); }
void ai_state::steer_jitter(float dt) { rs_am_steer_jitter(this, dt); }
void ai_state::path_closest_point(float max_dist) { rs_am_path_closest_point(this, max_dist); }
void ai_state::wall_avoid_steer() { rs_am_wall_avoid_steer(this); }
bool ai_state::turn_towards(vector3 *point, bool boss_rate) { return rs_am_turn_towards(this, point, boss_rate); }
bool ai_state::follow_path(float speed) { return rs_am_follow_path(this, speed); }
void ai_state::travel_steer_update() { rs_am_travel_steer_update(this); }
void ai_state::mode_traveling_frame() { rs_am_mode_traveling_frame(this); }
void ai_state::mode_cast_spell_frame() { rs_am_mode_cast_spell_frame(this); }
void ai_state::summon_emerge_update() { rs_am_summon_emerge_update(this); }
void ai_state::cast_spell_update() { rs_am_cast_spell_update(this); }
void ai_state::mode_disabled_frame() { rs_am_mode_disabled_frame(this); }
void ai_state::mode_hiding_frame() { rs_am_mode_hiding_frame(this); }
void ai_state::mode_sneaking_frame() { rs_am_mode_sneaking_frame(this); }

#else // RUST_AI_MOVE_CHECK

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
unsigned long long rust_ai_move_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// What the segment tests and the graph selection write (pfgeom: seg2d_* by every intersection, pf_cur_* by
// pf_select_graph), and the wall-hit record of this unit.
static void snap_geometry()
{
    RG_SNAP_VAR(&snap, seg2d_denom);
    RG_SNAP_VAR(&snap, seg2d_cross);
    RG_SNAP_VAR(&snap, seg2d_param);
    RG_SNAP_VAR(&snap, pf_cur_size);
    RG_SNAP_VAR(&snap, pf_cur_layer);
    RG_SNAP_VAR(&snap, pf_cur_graph);
}
static void snap_wall_hit()
{
    RG_SNAP_VAR(&snap, ai_wall_hit_dist);
    RG_SNAP_VAR(&snap, ai_wall_hit_edge);
    RG_SNAP_VAR(&snap, ai_wall_hit_layer);
    RG_SNAP_VAR(&snap, ai_wall_hit_obstacle);
    RG_SNAP_VAR(&snap, ai_wall_hit_a);
    RG_SNAP_VAR(&snap, ai_wall_hit_b);
}

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

bool ai_state::turn_towards(vector3 *point, bool boss_rate) { TRACE_ONLY(F_TURN_TOWARDS, cpp_ai(this)->cpp_turn_towards(point, boss_rate)); }
bool ai_state::follow_path(float speed) { TRACE_ONLY(F_FOLLOW_PATH, cpp_ai(this)->follow_path(speed)); }
void ai_state::travel_steer_update() { TRACE_ONLY(F_TRAVEL_STEER_UPDATE, cpp_ai(this)->cpp_travel_steer_update()); }
void ai_state::mode_traveling_frame() { TRACE_ONLY(F_MODE_TRAVELING_FRAME, cpp_ai(this)->cpp_mode_traveling_frame()); }
void ai_state::mode_cast_spell_frame() { TRACE_ONLY(F_MODE_CAST_SPELL_FRAME, cpp_ai(this)->cpp_mode_cast_spell_frame()); }
void ai_state::summon_emerge_update() { TRACE_ONLY(F_SUMMON_EMERGE_UPDATE, cpp_ai(this)->cpp_summon_emerge_update()); }
void ai_state::cast_spell_update() { TRACE_ONLY(F_CAST_SPELL_UPDATE, cpp_ai(this)->cpp_cast_spell_update()); }
void ai_state::mode_disabled_frame() { TRACE_ONLY(F_MODE_DISABLED_FRAME, cpp_ai(this)->cpp_mode_disabled_frame()); }
void ai_state::mode_hiding_frame() { TRACE_ONLY(F_MODE_HIDING_FRAME, cpp_ai(this)->cpp_mode_hiding_frame()); }
void ai_state::mode_sneaking_frame() { TRACE_ONLY(F_MODE_SNEAKING_FRAME, cpp_ai(this)->cpp_mode_sneaking_frame()); }

// ---- The check-mode functions -------------------------------------------------------------------------------------------

// Writes the wall-hit record (and seg2d_* through the intersections).
bool ai_find_nearest_wall_hit(vector2 *from, vector2 *to, vector3 *dir, int size, int layer, bool obstacles)
{
    NESTED(F_FIND_NEAREST_WALL_HIT, cpp_ai_find_nearest_wall_hit(from, to, dir, size, layer, obstacles));
    rg_check c;
    ck_begin(&c, F_FIND_NEAREST_WALL_HIT);
    snap_geometry();
    snap_wall_hit();
    rg_snap_save(&snap);
    bool r = rs_am_ai_find_nearest_wall_hit(from, to, dir, size, layer, obstacles);
    ck_mid(&c);
    bool k = cpp_ai_find_nearest_wall_hit(from, to, dir, size, layer, obstacles);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}
// The same, through pf_first_edge_crossing (seg2d_*); pos and move are only read.
bool ai_probe_move_for_walls(vector3 *pos, vector3 *move, int size, int layer, bool obstacles)
{
    NESTED(F_PROBE_MOVE_FOR_WALLS, cpp_ai_probe_move_for_walls(pos, move, size, layer, obstacles));
    rg_check c;
    ck_begin(&c, F_PROBE_MOVE_FOR_WALLS);
    snap_geometry();
    snap_wall_hit();
    rg_snap_save(&snap);
    bool r = rs_am_ai_probe_move_for_walls(pos, move, size, layer, obstacles);
    ck_mid(&c);
    bool k = cpp_ai_probe_move_for_walls(pos, move, size, layer, obstacles);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}
// Writes nothing.
float closest_approach_time(vector3 *va, vector3 *vb, obj *a, obj *b)
{
    NESTED(F_CLOSEST_APPROACH_TIME, cpp_closest_approach_time(va, vb, a, b));
    rg_check c;
    ck_begin(&c, F_CLOSEST_APPROACH_TIME);
    rg_snap_save(&snap);
    float r = rs_am_closest_approach_time(va, vb, a, b);
    ck_mid(&c);
    float k = cpp_closest_approach_time(va, vb, a, b);
    rg_ck_f(&c, "result", r, k);
    ck_end(&c);
    return k;
}
// Writes the ai_state (avoid_handle, steer_side, travel_dest, path_flags, path_started), pf_cur_* through
// pf_point_is_navigable.
bool ai_state::avoid_characters()
{
    NESTED(F_AVOID_CHARACTERS, cpp_ai(this)->cpp_avoid_characters());
    rg_check c;
    ck_begin(&c, F_AVOID_CHARACTERS);
    rg_snap_add(&snap, "ai_state", this, sizeof(ai_state));
    snap_geometry();
    rg_snap_save(&snap);
    bool r = rs_am_avoid_characters(this);
    ck_mid(&c);
    bool k = cpp_ai(this)->cpp_avoid_characters();
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}
// Writes steer_offset and travel_dest; draws one random number.
void ai_state::steer_jitter(float dt)
{
    NESTED(F_STEER_JITTER, cpp_ai(this)->cpp_steer_jitter(dt));
    rg_check c;
    ck_begin(&c, F_STEER_JITTER);
    rg_snap_add(&snap, "ai_state", this, sizeof(ai_state));
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    rs_am_steer_jitter(this, dt);
    ck_mid(&c);
    cpp_ai(this)->cpp_steer_jitter(dt);
    ck_end(&c);
}
// Writes travel_dest (x, z); seg2d_* through seg2d_closest_point.
void ai_state::path_closest_point(float max_dist)
{
    NESTED(F_PATH_CLOSEST_POINT, cpp_ai(this)->cpp_path_closest_point(max_dist));
    rg_check c;
    ck_begin(&c, F_PATH_CLOSEST_POINT);
    rg_snap_add(&snap, "ai_state", this, sizeof(ai_state));
    snap_geometry();
    rg_snap_save(&snap);
    rs_am_path_closest_point(this, max_dist);
    ck_mid(&c);
    cpp_ai(this)->cpp_path_closest_point(max_dist);
    ck_end(&c);
}
// Writes the ai_state (travel_dest, steer_side, steer_offset, path_flags, timer224) and, through the probe, the
// wall-hit record and seg2d_*.
void ai_state::wall_avoid_steer()
{
    NESTED(F_WALL_AVOID_STEER, cpp_ai(this)->cpp_wall_avoid_steer());
    rg_check c;
    ck_begin(&c, F_WALL_AVOID_STEER);
    rg_snap_add(&snap, "ai_state", this, sizeof(ai_state));
    snap_geometry();
    snap_wall_hit();
    rg_snap_save(&snap);
    rs_am_wall_avoid_steer(this);
    ck_mid(&c);
    cpp_ai(this)->cpp_wall_avoid_steer();
    ck_end(&c);
}

#endif // RUST_AI_MOVE_CHECK

#endif // RUST_AI_MOVE_RETIRED
#endif // RUST_AI_MOVE
