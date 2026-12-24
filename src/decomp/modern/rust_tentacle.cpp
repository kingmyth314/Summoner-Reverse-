// The Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/tentacle.md, 2026-12-15): the glue of the module
// tentacle (the Tentacle Beast, game/unnamed_tentacle_beast_0x4c6480.cpp) for tools/link-build.mjs --rust /
// --rust-check. Empty without RUST_TENTACLE. Not original code.
//
// --rust (RUST_TENTACLE): each of the unit's 24 public names forwards to the Rust export rs_tentacle_<name>
// (src/rust/pathfinding/src/tentacle.rs), the experimental grab ([Experimental] TentacleGrab) included: the Rust
// reads the same switch (exp_tentacle_state, shared with the unit) and runs the grab's forms when it is on. The C++
// bodies, renamed cpp_<name> in the unit, are linked but not called. The Rust's call counters (and its event counters:
// the original's out-of-range accesses, the grab's steps) are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_TENTACLE_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 17 trace-only functions run the C++ only: they change AI modes and goals (set_mode, go_idle, goal_remove,
//     goals_clear, set_combat_mode_goal: the handle-slot pool, the party's AI), play moves, change the party leader or
//     the camera, deal damage or heal (add_hp, living_combat_test_defense / resolve_hit_vs), attach effects, send
//     network packets, move characters (the throw's ray, find_ground, the navigation-mesh snap) or take console input.
//     Their test is the frame-by-frame state trace of the --rust build against the plain build
//     (docs/future/repeatable-runs.md) and tools/rust-tentacle-difftest.mjs.
//   - the 7 check-mode functions run both sides: tentacle_beast_ai_select_action (with the switch on and off),
//     tentacle_begin_rise, tentacle_beast_unload, tentacle_find, tentacle_beast_battle_update (except in the test mode,
//     where it cycles the tentacles: the C++ alone), tentacle_get_attack_kind, tentacle_target_in_reach. Only the
//     outermost entry compares (the depth guard sends nested calls straight to the C++ body, counted as C++ calls). One
//     outermost call: the unit's whole state is saved (the four records, the fight globals, the move pointers, the
//     grab's five statics) with the rand state, the Rust runs, its state is kept and the saved state written back, the
//     C++ runs and its state stays, then the return value and the state are compared bytewise. Differences go to
//     experimental.log ("rust tentacle: <name> differs ..."; the first 10 per function, then every 1000th). The
//     Rust side's log lines (the grab's exp_log lines) are not written in a comparison: the C++ side writes them.
//   Calls out of the unit made by the check-mode functions, run twice: living_from_handle, living_combat::is_busy,
//   move_playing, distance_between_edges, charinfo_find_move, find_move, find_mesh_tag, distance (vecquat),
//   GameTimer::valid / elapsed (read only); GameTimer::SetTimeout / SetRandomTimeout / invalidate (the unit's timers,
//   inside the snapshot; SetRandomTimeout draws through the rand state); frand (the rand state);
//   character_instance::get_bone_world_transform (the grab's pickup point; writes its out-parameters, locals);
//   exp_ini_int (the first read of the switches: reads the ini). Other modules nested in a tentacle comparison run
//   under their own depth guards.
#ifdef RUST_TENTACLE
#ifndef RUST_TENTACLE_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/tentacle.rs, the public names tools/retire-aliases/tentacle.txt

#include <string.h>
#include <stdio.h>
#include <stdarg.h>
#include "engine/rust/tentacle_rust.h"
#include "engine/ai/pathfinding.h"
#include "engine/effects/fx.h"
#include "engine/camera/camera.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/character.h"
#include "summoner/summoner.h"
#include "summoner/multi/multi.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_SELECT_ACTION, F_START_GRAB, F_AI_GRAB, F_START_RELEASE, F_AI_RELEASE, F_BEGIN_RISE, F_BEGIN_SINK, F_BOSS_LOAD,
    F_UNLOAD, F_AI_IDLE, F_AI_FRAME, F_FIND, F_CHECK_STAGE, F_SUBMERGE, F_RESURFACE, F_BATTLE_UPDATE, F_CYCLE,
    F_GET_ATTACK_KIND, F_COLLECT_AREA_HITS, F_APPLY_AREA_HITS, F_TARGET_IN_REACH, F_FRAME_HOOK, F_CMD_TENTACLES,
    F_CMD_TENTACLE_TEST,
    F_COUNT
};
static_assert(F_COUNT == RS_TN_FUNCTIONS, "rust_tentacle: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "tentacle_beast_ai_select_action", "tentacle_beast_start_grab", "tentacle_beast_ai_grab",
    "tentacle_beast_start_release", "tentacle_beast_ai_release", "tentacle_begin_rise", "tentacle_begin_sink",
    "tentacle_beast_boss_load", "tentacle_beast_unload", "tentacle_beast_ai_idle", "tentacle_beast_ai_frame",
    "tentacle_find", "tentacle_beast_check_stage", "tentacle_beast_tentacle_submerge",
    "tentacle_beast_tentacle_resurface", "tentacle_beast_battle_update", "tentacle_beast_cycle_tentacles",
    "tentacle_get_attack_kind", "tentacle_collect_area_hits", "tentacle_apply_area_hits", "tentacle_target_in_reach",
    "tentacle_beast_frame_hook", "cmd_tentacles", "cmd_tentacle_test",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    1, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 0,
};

// While the Rust side of a comparison runs, its log lines are dropped (the C++ side writes the same ones).
static bool rust_side_quiet;

#ifndef EXPERIMENTAL_BUILD
// A build without the experimental grab (a --rust build of another configuration): the unit has no grab statics, so
// the Rust's are defined here with the switch off (0, not read), and the Rust runs the original code throughout, as
// that build's C++ does.
int   exp_tentacle_state = 0;
float exp_tentacle_chance;
int   exp_tentacle_trace_on;
float exp_tentacle_throw_start_y[NUM_TENTACLES];
float exp_tentacle_flight_time[NUM_TENTACLES];
#endif

// ---- The shims (the Rust's calls out of the unit) ---------------------------------------------------------------------

extern "C" {
#ifndef RUST_TENTACLE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *rs_tentacle_cb_living_from_handle(int h) { return living_from_handle(h); }
float rs_tentacle_cb_frand() { return frand(); }
int rs_tentacle_cb_ini_int(const char *section, const char *key, int def) { return exp_ini_int(section, key, def); }
#endif
// exp_log's text: formatted here as exp_log formats it (_vsnprintf into 1,024 bytes; the Rust passes the unit's
// format and arguments) and written as one "%s" line, as the unit's exp_tentacle_trace does.
void rs_tentacle_cb_log(const char *fmt, ...)
{
    char line[1024];
    va_list ap;

    if (rust_side_quiet)
        return;
    va_start(ap, fmt);
    _vsnprintf(line, sizeof line - 1, fmt, ap);
    va_end(ap);
    line[sizeof line - 1] = 0;
    exp_log("%s", line);
}
#ifndef RUST_TENTACLE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_tentacle_cb_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
void rs_tentacle_cb_timer_set_random(GameTimer *t, int min_ms, int max_ms) { t->SetRandomTimeout(min_ms, max_ms); }
void rs_tentacle_cb_timer_invalidate(GameTimer *t) { t->invalidate(); }
bool rs_tentacle_cb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
bool rs_tentacle_cb_timer_valid(GameTimer *t) { return t->valid(); }
#endif
bool rs_tentacle_cb_combat_is_busy(Character *c) { return c->combat.is_busy(); }
void rs_tentacle_cb_combat_set_owner(Character *c, Character *owner) { c->combat.set_owner(owner); }
bool rs_tentacle_cb_combat_update(Character *c, int move_id) { return c->combat.update(move_id); }
bool rs_tentacle_cb_combat_test_defense(living_combat *a, living_combat *b) { return living_combat_test_defense(a, b); }
bool rs_tentacle_cb_combat_resolve_hit_vs(living_combat *a, living_combat *b) { return living_combat_resolve_hit_vs(a, b); }
#ifndef RUST_TENTACLE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_tentacle_cb_move_playing(Character *c, int anim, float *t) { return c->move_playing(anim, t); }
move_info *rs_tentacle_cb_find_move(Character *c, int category, int id) { return c->find_move(category, id); }
int rs_tentacle_cb_play_move(Character *c, int move, float speed, bool keep, bool clear_actions, bool held)
{
    return c->play_move(move, speed, keep, clear_actions, held);
}
bool rs_tentacle_cb_move_finished(Character *c, int move) { return c->move_finished(move); }
int rs_tentacle_cb_move_trigger_fired(Character *c, int trigger, bool latch) { return c->move_trigger_fired(trigger, latch); }
move_info *rs_tentacle_cb_get_current_move(Character *c) { return c->get_current_move(); }
float rs_tentacle_cb_distance_between_edges(Character *c, Character *other, bool a, int b) { return c->distance_between_edges(other, a, b); }
int rs_tentacle_cb_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
void rs_tentacle_cb_update_locomotion_anim(Character *c) { c->update_locomotion_anim(); }
void rs_tentacle_cb_set_flag_2_4(Character *c, int arg) { c->set_flag_2_4(arg); }
void rs_tentacle_cb_clear_flag_2_4(Character *c) { c->clear_flag_2_4(); }
void rs_tentacle_cb_find_ground(Character *c) { c->find_ground(); }
bool rs_tentacle_cb_add_hp(Character *c, float delta, int source, int a, bool from_net) { return c->add_hp(delta, source, a, from_net); }
int rs_tentacle_cb_ai_set_mode(ai_state *s, int mode, int sub) { return s->set_mode(mode, sub); }
void rs_tentacle_cb_ai_go_idle(ai_state *s) { s->go_idle(); }
bool rs_tentacle_cb_ai_is_mode(ai_state *s, int mode, int sub) { return s->is_mode(mode, sub); }
bool rs_tentacle_cb_ai_is_combat_e_or_sneak_attack(ai_state *s) { return s->is_combat_e_or_sneak_attack(); }
bool rs_tentacle_cb_ai_combat_toggle_ready_stance(ai_state *s) { return s->combat_toggle_ready_stance(); }
int rs_tentacle_cb_ai_goal_find(ai_state *s, int mask, int type, int a, int b, int c, vector3 *d, int e, int f)
{
    return s->goal_find(mask, type, a, b, c, d, e, f);
}
bool rs_tentacle_cb_ai_goal_remove(ai_state *s, int slot) { return s->goal_remove(slot); }
void rs_tentacle_cb_ai_goals_clear(ai_state *s) { s->goals_clear(); }
int rs_tentacle_cb_ai_set_combat_mode_goal(ai_state *s, bool on, int priority) { return s->set_combat_mode_goal(on, priority); }
move_info *rs_tentacle_cb_charinfo_find_move(char_info *info, int category, int id, bool loaded_only)
{
    return charinfo_find_move(info, category, id, loaded_only);
}
void rs_tentacle_cb_clear_state_anims(character_instance *inst) { inst->clear_state_anims(); }
void rs_tentacle_cb_set_state_weight(character_instance *inst, int anim, float weight) { inst->set_state_weight(anim, weight); }
void rs_tentacle_cb_bone_world_transform(character_instance *inst, int bone, matrix *inst_orient, vector3 *inst_pos,
                                         matrix *out_orient, vector3 *out_pos)
{
    inst->get_bone_world_transform(bone, inst_orient, inst_pos, out_orient, out_pos);
}
int rs_tentacle_cb_find_mesh_tag(ca_character *ca, const char *name) { return ca->find_mesh_tag(name); }
void rs_tentacle_cb_vector3_zero(vector3 *v) { v->zero(); }
void rs_tentacle_cb_make_identity(matrix *m) { m->make_identity(); }
void rs_tentacle_cb_set_from_forward_up(matrix *m, const vector3 *fwd, const vector3 *up) { m->set_from_forward_up(*fwd, *up); }
float rs_tentacle_cb_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
void rs_tentacle_cb_party_set_leader(Player *p) { party_set_leader(p); }
void rs_tentacle_cb_camera_set_target(Character *c) { game_camera.set_target(c); }
void rs_tentacle_cb_camera_snap_to_target(bool update_target, bool full) { game_camera.snap_to_target(update_target, full); }
int rs_tentacle_cb_fx_attach_to_character(const char *effect, int handle, int tag, int source, bool a, bool b)
{
    return fx_attach_to_character(effect, handle, tag, source, a, b);
}
#endif
bool rs_tentacle_cb_mp_is_host() { return MP_IS_HOST() ? true : false; }
void rs_tentacle_cb_mp_send_obj_update(Character *c, int a) { mp_send_obj_update(c, a); }
void rs_tentacle_cb_mp_send_swi_boss(Character *c, int mode, int sub) { mp_send_swi_boss(c, mode, sub); }
#ifndef RUST_TENTACLE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_tentacle_cb_lobj_raycast_all(lobj_ray *ray, lobj_hit *hit) { lobj_raycast_all(ray, hit); }
bool rs_tentacle_cb_pf_point_is_navigable(const vector3 *pos, int size, int layer) { return pf_point_is_navigable(pos, size, layer); }
bool rs_tentacle_cb_pf_find_nearest_navigable_point(vector3 *pos, int size, int layer)
{
    return pf_find_nearest_navigable_point(pos, size, layer);
}
navpoint *rs_tentacle_cb_navpoint_find(const char *name) { return navpoint_find(name); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "tentacle", F_COUNT, fn_names, rs_tentacle_counters, fn_checked);

#ifdef RUST_TENTACLE_CHECK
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
// The event counters after the function counters (Rust side only): the original's out-of-range accesses (0 expected in
// the game, tentacle.md) and the experimental grab's steps.
static const char *events_text()
{
    static char buf[320];
    snprintf(buf, sizeof buf, "; events (Rust): record past the array %llu, fifth hit %llu, cycle index out of 0-3 %llu; "
             "grab: picks %llu, takes %llu, throws %llu, landings %llu, drops %llu",
             rs_tentacle_counters[RS_TN_EV_RECORD_PAST_END], rs_tentacle_counters[RS_TN_EV_HITS_PAST_END],
             rs_tentacle_counters[RS_TN_EV_CYCLE_INDEX], rs_tentacle_counters[RS_TN_EV_GRAB_PICK],
             rs_tentacle_counters[RS_TN_EV_GRAB_TAKE], rs_tentacle_counters[RS_TN_EV_THROW],
             rs_tentacle_counters[RS_TN_EV_LANDING], rs_tentacle_counters[RS_TN_EV_DROP]);
    return buf;
}
// Six functions per line, "(c)" / "(t)" tags, the trace-only functions left out of the check build's Rust NOT CALLED
// line (README "Shared helpers").
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", events_text()); }

void rust_tentacle_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        if (check_build)
            exp_log("rust tentacle: check mode (--rust-check): the Tentacle Beast unit's %d check-mode functions run the "
                    "Rust and the C++ (the C++ result is used); its %d trace-only functions run the C++ alone",
                    count_checked(), F_COUNT - count_checked());
        else
            exp_log("rust tentacle: --rust: the Tentacle Beast unit's %d functions run in Rust (the experimental grab "
                    "included)", F_COUNT);
        break;
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", events_text());
        break;
    }
}
#else
void rust_tentacle_frame() {}
#endif // FIXED_BUILD

void rust_tentacle_level_loaded() {}

static ai_state_tn_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_tn_cpp, s); }

#ifndef RUST_TENTACLE_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

int ai_state::tentacle_beast_ai_select_action() { return rs_tentacle_beast_ai_select_action(this); }
void ai_state::tentacle_beast_start_grab() { rs_tentacle_beast_start_grab(this); }
void ai_state::tentacle_beast_ai_grab(Character *victim) { rs_tentacle_beast_ai_grab(this, victim); }
void ai_state::tentacle_beast_start_release() { rs_tentacle_beast_start_release(this); }
void ai_state::tentacle_beast_ai_release() { rs_tentacle_beast_ai_release(this); }
void tentacle_begin_rise(tentacle_info *t) { rs_tentacle_begin_rise(t); }
void tentacle_begin_sink(tentacle_info *t, int ms) { rs_tentacle_begin_sink(t, ms); }
void ai_state::tentacle_beast_boss_load() { rs_tentacle_beast_boss_load(this); }
void tentacle_beast_unload() { rs_tentacle_beast_unload(); }
void ai_state::tentacle_beast_ai_idle() { rs_tentacle_beast_ai_idle(this); }
void ai_state::tentacle_beast_ai_frame() { rs_tentacle_beast_ai_frame(this); }
tentacle_info *tentacle_find(Character *c) { return rs_tentacle_find(c); }
void ai_state::tentacle_beast_check_stage() { rs_tentacle_beast_check_stage(this); }
void tentacle_beast_tentacle_submerge(tentacle_info *t) { rs_tentacle_beast_tentacle_submerge(t); }
void tentacle_beast_tentacle_resurface(tentacle_info *t) { rs_tentacle_beast_tentacle_resurface(t); }
void tentacle_beast_battle_update() { rs_tentacle_beast_battle_update(); }
void tentacle_beast_cycle_tentacles() { rs_tentacle_beast_cycle_tentacles(); }
int tentacle_get_attack_kind(Character *c) { return rs_tentacle_get_attack_kind(c); }
bool tentacle_collect_area_hits(Character *c) { return rs_tentacle_collect_area_hits(c); }
void tentacle_apply_area_hits(Character *c) { rs_tentacle_apply_area_hits(c); }
bool tentacle_target_in_reach(Character *boss, Character *target) { return rs_tentacle_target_in_reach(boss, target); }
void tentacle_beast_frame_hook(Character *c) { rs_tentacle_beast_frame_hook(c); }
void cmd_tentacles() { rs_tentacle_cmd_tentacles(); }
void cmd_tentacle_test() { rs_tentacle_cmd_tentacle_test(); }

#else // RUST_TENTACLE_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

// Starts an outermost comparison: the unit's whole state (every check-mode function may write some of it); the caller
// adds the rand state, then calls rg_snap_save.
static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, tentacle_move_2);
    RG_SNAP_VAR(&snap, tentacle_beast_tentacles);
    RG_SNAP_VAR(&snap, tentacle_beast_grab_timer);
    RG_SNAP_VAR(&snap, tentacle_beast_battle_started);
    RG_SNAP_VAR(&snap, tentacle_beast_grab_ready);
    RG_SNAP_VAR(&snap, tentacle_beast_tentacles_lost);
    RG_SNAP_VAR(&snap, tentacle_move_1);
    RG_SNAP_VAR(&snap, tentacle_beast_tentacles_up);
    RG_SNAP_VAR(&snap, tentacle_last_cycled);
    RG_SNAP_VAR(&snap, tentacle_move_87);
    RG_SNAP_VAR(&snap, tentacle_move_86);
    RG_SNAP_VAR(&snap, tentacle_beast_active_tentacle);
    RG_SNAP_VAR(&snap, tentacle_beast_loaded);
    RG_SNAP_VAR(&snap, tentacle_test_mode);
    RG_SNAP_VAR(&snap, exp_tentacle_state);
    RG_SNAP_VAR(&snap, exp_tentacle_chance);
    RG_SNAP_VAR(&snap, exp_tentacle_trace_on);
    RG_SNAP_VAR(&snap, exp_tentacle_throw_start_y);
    RG_SNAP_VAR(&snap, exp_tentacle_flight_time);
}
// The Rust side runs quiet; after it its state is kept, the saved state written back for the C++.
static void ck_save(rg_check *c)
{
    (void)c;
    rg_snap_save(&snap);
    rust_side_quiet = true;
}
static void ck_mid(rg_check *c)
{
    rust_side_quiet = false;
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
unsigned long long rust_tentacle_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// One compared call of a function without a result: `extra` adds its ranges.
#define CHECK_VOID(F, extra, rs_call, cpp_call)                                                                       \
    do {                                                                                                              \
        NESTED(F, cpp_call);                                                                                          \
        rg_check c;                                                                                                   \
        ck_begin(&c, F);                                                                                              \
        extra;                                                                                                        \
        ck_save(&c);                                                                                                  \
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
        ck_save(&c);                                                                                                  \
        T r = rs_call;                                                                                                \
        ck_mid(&c);                                                                                                   \
        T k = cpp_call;                                                                                               \
        rg_ck_i(&c, "result", r, k);                                                                                  \
        ck_end(&c);                                                                                                   \
        return k;                                                                                                     \
    } while (0)

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

// play_move, set_mode (the AI's mode and the handle-slot pool), the party leader, the victim's anims and flags.
void ai_state::tentacle_beast_start_grab() { TRACE_ONLY(F_START_GRAB, cpp_ai(this)->cpp_tentacle_beast_start_grab()); }
void ai_state::tentacle_beast_ai_grab(Character *victim)
{
    TRACE_ONLY(F_AI_GRAB, cpp_ai(this)->cpp_tentacle_beast_ai_grab(victim));
}
// play_move, set_mode, the network packets.
void ai_state::tentacle_beast_start_release() { TRACE_ONLY(F_START_RELEASE, cpp_ai(this)->cpp_tentacle_beast_start_release()); }
// go_idle, the camera, the throw.
void ai_state::tentacle_beast_ai_release() { TRACE_ONLY(F_AI_RELEASE, cpp_ai(this)->cpp_tentacle_beast_ai_release()); }
// The party's goals (goal_remove, go_idle); the release; the grab's put-down.
void tentacle_begin_sink(tentacle_info *t, int ms) { TRACE_ONLY(F_BEGIN_SINK, cpp_tentacle_begin_sink(t, ms)); }
// go_idle, living_combat::set_owner.
void ai_state::tentacle_beast_boss_load() { TRACE_ONLY(F_BOSS_LOAD, cpp_ai(this)->cpp_tentacle_beast_boss_load()); }
void ai_state::tentacle_beast_ai_idle() { TRACE_ONLY(F_AI_IDLE, cpp_ai(this)->cpp_tentacle_beast_ai_idle()); }
// set_mode, go_idle, combat.update, the squeeze tick (add_hp).
void ai_state::tentacle_beast_ai_frame() { TRACE_ONLY(F_AI_FRAME, cpp_ai(this)->cpp_tentacle_beast_ai_frame()); }
// The release, the death move, the dive and the surfacing.
void ai_state::tentacle_beast_check_stage() { TRACE_ONLY(F_CHECK_STAGE, cpp_ai(this)->cpp_tentacle_beast_check_stage()); }
// goals_clear, set_combat_mode_goal, fx_attach_to_character.
void tentacle_beast_tentacle_submerge(tentacle_info *t) { TRACE_ONLY(F_SUBMERGE, cpp_tentacle_beast_tentacle_submerge(t)); }
void tentacle_beast_tentacle_resurface(tentacle_info *t) { TRACE_ONLY(F_RESURFACE, cpp_tentacle_beast_tentacle_resurface(t)); }
// tentacle_begin_sink.
void tentacle_beast_cycle_tentacles() { TRACE_ONLY(F_CYCLE, cpp_tentacle_beast_cycle_tentacles()); }
// living_combat_test_defense rolls the defence (the combat records, the combat module's); resolve_hit_vs: damage.
bool tentacle_collect_area_hits(Character *c) { TRACE_ONLY(F_COLLECT_AREA_HITS, cpp_tentacle_collect_area_hits(c)); }
void tentacle_apply_area_hits(Character *c) { TRACE_ONLY(F_APPLY_AREA_HITS, cpp_tentacle_apply_area_hits(c)); }
// The held victim's position, the throw's ray and landing (go_idle, find_ground, play_move).
void tentacle_beast_frame_hook(Character *c) { TRACE_ONLY(F_FRAME_HOOK, cpp_tentacle_beast_frame_hook(c)); }
// The party's positions, the leader, the camera, the tentacles' dives.
void cmd_tentacles() { TRACE_ONLY(F_CMD_TENTACLES, cpp_cmd_tentacles()); }
void cmd_tentacle_test() { TRACE_ONLY(F_CMD_TENTACLE_TEST, cpp_cmd_tentacle_test()); }

// ---- The check-mode functions ---------------------------------------------------------------------------------------

// The records (the active one's move, target, think timer), the grab gate and its timer, the rand state (frand, the
// think timer's SetRandomTimeout).
int ai_state::tentacle_beast_ai_select_action()
{
    CHECK_INT(F_SELECT_ACTION, int, rg_snap_rand(&snap), rs_tentacle_beast_ai_select_action(this),
              cpp_ai(this)->cpp_tentacle_beast_ai_select_action());
}
void tentacle_begin_rise(tentacle_info *t) { CHECK_VOID(F_BEGIN_RISE, (void)0, rs_tentacle_begin_rise(t), cpp_tentacle_begin_rise(t)); }
void tentacle_beast_unload() { CHECK_VOID(F_UNLOAD, (void)0, rs_tentacle_beast_unload(), cpp_tentacle_beast_unload()); }
tentacle_info *tentacle_find(Character *c)
{
    NESTED(F_FIND, cpp_tentacle_find(c));
    rg_check k;
    ck_begin(&k, F_FIND);
    ck_save(&k);
    tentacle_info *r = rs_tentacle_find(c);
    ck_mid(&k);
    tentacle_info *v = cpp_tentacle_find(c);
    rg_ck_p(&k, "result", r, v);
    ck_end(&k);
    return v;
}
// The grab gate; in the test mode it cycles the tentacles (tentacle_begin_sink): the C++ alone.
void tentacle_beast_battle_update()
{
    if (tentacle_test_mode == true)
        TRACE_ONLY(F_BATTLE_UPDATE, cpp_tentacle_beast_battle_update());
    CHECK_VOID(F_BATTLE_UPDATE, (void)0, rs_tentacle_beast_battle_update(), cpp_tentacle_beast_battle_update());
}
int tentacle_get_attack_kind(Character *ch)
{
    CHECK_INT(F_GET_ATTACK_KIND, int, (void)0, rs_tentacle_get_attack_kind(ch), cpp_tentacle_get_attack_kind(ch));
}
bool tentacle_target_in_reach(Character *boss, Character *target)
{
    CHECK_INT(F_TARGET_IN_REACH, bool, (void)0, rs_tentacle_target_in_reach(boss, target),
              cpp_tentacle_target_in_reach(boss, target));
}

#endif // RUST_TENTACLE_CHECK

#endif // RUST_TENTACLE_RETIRED
#endif // RUST_TENTACLE
