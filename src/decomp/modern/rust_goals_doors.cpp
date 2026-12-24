// The Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/goals_doors.md, 2026-12-15): the glue of the module
// goals_doors (game/unnamed_goals_doors_0x475180.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_GOALS_DOORS. Not original code.
//
// --rust (RUST_GOALS_DOORS): each of the unit's 65 ported public names forwards to the Rust export rs_goals_doors_<name>
// (src/rust/pathfinding/src/goals_doors.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not called.
// lobj::lobj() and mp_handle_new_mon stay C++. The Rust's call counters are logged every 5 s and at exit
// ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_GOALS_DOORS_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 18 trace-only functions run the C++ only: they free goal paths (goal_remove's ai_path_free, and every
//     function that reaches it), start the goal handlers (process_goals), move doors (door_start_move plays sounds and
//     writes the saved two-stage state; its callers), send or handle network packets, or write the pathfinder's cell
//     list and the ray-cast globals (door_find_floor_point). Their test is the frame-by-frame state trace of the --rust
//     build against the plain build (docs/future/repeatable-runs.md) and the out-of-game difftest
//     (tools/rust-goals_doors-difftest.mjs);
//   - the 47 check-mode functions run both sides (Rust first). Only the outermost entry compares (the depth guard sends
//     nested calls straight to the C++ body, counted as C++ calls). What each can write is in its snapshot below; none
//     draws random numbers. The callees they run twice are getters (Observed in the code, 2026-12-15): is_mode,
//     is_casting, is_combat_e_or_sneak_attack, path_get_destination, can_backstab_target (ai.cpp), living_from_handle,
//     get_team, has_status, is_dead_type, is_rider, get_mount, player_from_handle, Player::is_leader,
//     cutscene_script_is_active, nw_addr_equal, handle_to_index, obj_from_handle, savegame::two_stage_get (writes only
//     its two outputs), GameTimer::GetElapsedTime, quaternion_slerp and quaternion::to_matrix_b (their outputs),
//     pf_point_is_navigable (writes pf_cur_size / pf_cur_layer / pf_cur_graph through pf_select_graph: in pick_layer's
//     snapshot) and pf_layer_from_edges;
//   - two compared functions route a call to the C++ alone when it would change the world: ai_goal_evaluate on the
//     running goto-navpoint goal (12: the owner is put on the point and find_ground runs) and door_update when the
//     auto-close wait is over (door_start_move). Those calls are counted as C++ calls, not compared;
//   - the hot functions (more than a million calls in a scenario, reach.md) are sampled: the first 2,000 calls of each
//     are compared, then one in 64; the others run the C++ alone (counted as C++ calls).
#ifdef RUST_GOALS_DOORS
#ifndef RUST_GOALS_DOORS_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/goals_doors.rs, the public names tools/retire-aliases/goals_doors.txt

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/goals_doors_rust.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/net/net.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/level_info.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/multicontainer.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_MP_PLAYER_FIND_BY_ADDR, F_MP_PLAYER_FIND_BY_ID, F_MP_PLAYER_FIND_BY_NAME, F_MP_OBJ_FROM_NET_HANDLE,
    F_MP_LOCAL_HANDLE_FROM_NET, F_MP_HANDLE_TO_NET, F_MP_MAP_NET_HANDLE, F_MP_ALL_PLAYERS_HAVE_STATUS, F_PACK_ORIENTATION,
    F_UNPACK_ORIENTATION, F_BROADCAST_PACKET_3E, F_QUANTIZE, F_DEQUANTIZE, F_LOCALLY_CONTROLLED, F_GOAL_EVALUATE,
    F_GOAL_COMPARE, F_GOALS_SORT, F_REMOVE_TYPE9, F_REMOVE_TYPE1, F_REMOVE_TYPES_3_5, F_GOAL_FIND, F_TYPE_FIELDS,
    F_GOAL_ALLOC, F_GOAL_ADD, F_GOAL_REMOVE, F_GOALS_CLEAR, F_PROCESS_GOALS, F_GOALS_VALIDATE, F_HAS_GOAL_WITHOUT_FLAG20,
    F_GOALS_MARK_KEEP, F_REMOVE_UNMARKED, F_SERVICE_REQUEST, F_HANDLE_SRV_REQ, F_LOBJ_INDEX_COMPARE, F_NAME_PTR_COMPARE,
    F_DOOR_FROM_LOBJ, F_DOOR_IS_OPEN, F_LOBJ_DOOR_IS_OPEN, F_DOOR_IN_USE_RANGE, F_DOOR_FIND_FLOOR_POINT, F_DOOR_SET_OPEN,
    F_DOOR_SET_CLOSED, F_DOOR_TOGGLE_STATE, F_DOOR_START_MOVE, F_DOOR_UPDATE, F_DOOR_FIND_BY_NAME, F_LOBJ_IS_DOOR,
    F_DOOR_APPLY_SAVED_STATE, F_DOOR_IS_OPEN_BY_NAME, F_LOBJ_FIND_TEXTURED_RECORD, F_LEVEL_MARKER_FIND,
    F_LEVEL_VIS_RECORD_FIND, F_LEVEL_TRIGGER_RECORD_FIND, F_LOBJ_GET_LAYER, F_GET_LAYER_N, F_PICK_LAYER, F_SET_LAYER_N,
    F_LOBJ_INDEX_OUT_OF_RANGE, F_LOBJ_GET_BBOX, F_LOBJ_GET_BOUNDING_SPHERE, F_LOBJ_GET_COUNT, F_LOBJ_FROM_INDEX,
    F_LOBJ_FIND_BY_NAME, F_LOBJS_HIDE_BY_PREFIX, F_LOBJS_SHOW_BY_PREFIX, F_COUNT
};
static_assert(F_COUNT == RS_GD_FUNCS, "rust_goals_doors: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "mp_player_find_by_addr", "mp_player_find_by_id", "mp_player_find_by_name", "mp_obj_from_net_handle",
    "mp_local_handle_from_net", "mp_handle_to_net", "mp_map_net_handle", "mp_all_players_have_status",
    "matrix3_pack_orientation", "matrix3_unpack_orientation", "mp_broadcast_packet_3e", "mp_quantize_position",
    "mp_dequantize_position", "character_is_locally_controlled", "ai_goal_evaluate", "ai_goal_compare", "ai_goals_sort",
    "goals_remove_type9", "goals_remove_type1", "goals_remove_types_3_5", "goal_find", "ai_goal_type_fields", "goal_alloc",
    "goal_add", "goal_remove", "goals_clear", "process_goals", "ai_goals_validate", "has_goal_without_flag20",
    "goals_mark_keep", "goals_remove_unmarked", "ai_service_request", "mp_handle_srv_req", "lobj_index_compare",
    "name_ptr_stricmp_compare", "door_from_lobj", "door_is_open", "lobj_door_is_open", "door_in_use_range",
    "door_find_floor_point", "door_set_open", "door_set_closed", "door_toggle_state", "door_start_move", "door_update",
    "door_find_by_name", "lobj_is_door", "door_apply_saved_state", "door_is_open_by_name", "lobj_find_textured_record",
    "level_marker_find", "level_vis_record_find", "level_trigger_record_find", "lobj_get_layer", "lobj::get_layer_n",
    "lobj::pick_layer", "lobj::set_layer_n", "lobj_index_out_of_range", "lobj_get_bbox", "lobj_get_bounding_sphere",
    "lobj_get_count", "lobj_from_index", "lobj_find_by_name", "lobjs_hide_by_prefix", "lobjs_show_by_prefix",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0,
    1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
int goals_doors_cb_nw_addr_equal(const void *a, const void *b, bool check_port) { return nw_addr_equal(a, b, check_port); }
#ifndef RUST_GOALS_DOORS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int goals_doors_cb_handle_to_index(int h) { return handle_to_index(h); }
obj *goals_doors_cb_obj_from_handle(int h) { return obj_from_handle(h); }
Player *goals_doors_cb_player_from_handle(int h) { return player_from_handle(h); }
bool goals_doors_cb_player_is_leader(Player *p) { return p->is_leader() == true; }
#endif
void goals_doors_cb_mp_broadcast_packet(ubyte *data, int len, bool skip_flagged) { mp_broadcast_packet(data, len, skip_flagged); }
void goals_doors_cb_multi_send_packet(ubyte *data, int len, mp_player *to, bool flush) { multi_send_packet(data, len, to, flush); }
#ifndef RUST_GOALS_DOORS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool goals_doors_cb_is_mode(ai_state *s, int mode, int sub) { return s->is_mode(mode, sub) == true; }
bool goals_doors_cb_is_casting(ai_state *s) { return s->is_casting() == true; }
bool goals_doors_cb_is_combat_e_or_sneak_attack(ai_state *s) { return s->is_combat_e_or_sneak_attack() == true; }
bool goals_doors_cb_path_get_destination(ai_state *s, vector3 *out) { return s->path_get_destination(out); }
bool goals_doors_cb_can_backstab_target(ai_state *s, Character *t) { return s->can_backstab_target(t); }
Character *goals_doors_cb_living_from_handle(int h) { return living_from_handle(h); }
bool goals_doors_cb_cutscene_script_is_active() { return cutscene_script_is_active(); }
int goals_doors_cb_get_team(Character *c) { return c->get_team(); }
bool goals_doors_cb_has_status(Character *c, int id) { return c->has_status(id); }
bool goals_doors_cb_is_dead_type(Character *c) { return c->is_dead_type(); }
bool goals_doors_cb_is_rider(Character *c) { return c->is_rider(); }
Character *goals_doors_cb_get_mount(Character *c) { return c->get_mount(); }
void goals_doors_cb_set_6ac(Character *c, float v) { c->set_6ac(v); }
void goals_doors_cb_set_locomotion_speed(Character *c, float v) { c->set_locomotion_speed(v); }
void goals_doors_cb_find_ground(Character *c) { c->find_ground(); }
#endif
float goals_doors_cb_session_time() { return level_session_time; }
#ifndef RUST_GOALS_DOORS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void goals_doors_cb_ai_path_free(ai_path *p) { ai_path_free(p); }
void goals_doors_cb_set_speed_scale(Character *c, float speed, bool now) { c->set_speed_scale(speed, now); }
#endif
void goals_doors_cb_goal_do_attack(ai_state *s, int target, unsigned int flags) { s->goal_do_attack(target, flags); }
void goals_doors_cb_goal_do_follow(ai_state *s, int target) { s->goal_do_follow(target); }
void goals_doors_cb_goal_do_approach_party(ai_state *s, int target) { s->goal_do_approach_party(target); }
void goals_doors_cb_goal_do_cast_spell(ai_state *s, int spell) { s->goal_do_cast_spell(spell); }
void goals_doors_cb_goal_do_cast_at_target(ai_state *s, int spell, int target) { s->goal_do_cast_at_target(spell, target); }
void goals_doors_cb_goal_do_cast_at_point(ai_state *s, int spell, vector3 *pos, int layer) { s->goal_do_cast_at_point(spell, pos, layer); }
void goals_doors_cb_goal_do_combat_mode(ai_state *s) { s->goal_do_combat_mode(); }
void goals_doors_cb_goal_do_travel(ai_state *s, vector3 *pos, int layer, int priority, unsigned int flags)
{
    s->goal_do_travel(pos, layer, priority, flags);
}
void goals_doors_cb_goal_do_nothing(ai_state *s) { s->goal_do_nothing(); }
void goals_doors_cb_goal_do_move_to(ai_state *s, vector3 *pos, int layer, bool walk, ai_path *p) { s->goal_do_move_to(pos, layer, walk, p); }
#ifndef RUST_GOALS_DOORS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void goals_doors_cb_goal_do_move_to_timed(ai_state *s, vector3 *pos, int layer, float arg, bool walk)
{
    s->goal_do_move_to_timed(pos, layer, arg, walk);
}
void goals_doors_cb_goal_do_hide(ai_state *s) { s->goal_do_hide(); }
void goals_doors_cb_goal_do_sneak(ai_state *s) { s->goal_do_sneak(); }
void goals_doors_cb_goal_do_special_attack(ai_state *s, int target) { s->goal_do_special_attack(target); }
void goals_doors_cb_goal_do_pickup(ai_state *s, int target) { s->goal_do_pickup(target); }
void goals_doors_cb_game_pause(int a, int b) { game_pause(a, b); }
void goals_doors_cb_game_unpause() { game_unpause(); }
#endif
void goals_doors_cb_container_take_gold_server(int a, int b) { container_take_gold_server(a, b); }
void goals_doors_cb_container_request_open(int a, int b) { container_request_open(a, b); }
void goals_doors_cb_container_lockpick(int a, int b) { container_lockpick(a, b); }
void goals_doors_cb_door_find_by_mesh(int a, int b, int open) { door_find_by_mesh(a, b, open); }
void goals_doors_cb_door_pick_by_mesh(int a, int b) { door_pick_by_mesh(a, b); }
// The unknown type is only formatted into string_buffer, never printed (as the C++).
void goals_doors_cb_srv_req_unknown(int type) { sprintf(string_buffer, "WARNING: unknown service request type -- %d\n", type); }
#ifndef RUST_GOALS_DOORS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void goals_doors_cb_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }
void goals_doors_cb_two_stage_set(bool open, bool locked, lobj *l) { savegame_state.two_stage_set(open, locked, l); }
int goals_doors_cb_timer_elapsed_time(GameTimer *t) { return t->GetElapsedTime(); }
void goals_doors_cb_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
#endif
void goals_doors_cb_sound_play_3d_at(int handle, const vector3 *pos) { sound_play_3d_at(handle, pos); }
void goals_doors_cb_level_script_use(const char *name) { level_script_use(name); }
#ifndef RUST_GOALS_DOORS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int goals_doors_cb_pf_cells_in_box(int layer, int size, const vector2 *pt, float half) { return pf_cells_in_box(layer, size, pt, half); }
void goals_doors_cb_lobj_raycast(int index, lobj_ray *ray, lobj_hit *hit, bool clear) { lobj_raycast(index, ray, hit, clear); }
bool goals_doors_cb_pf_point_is_navigable(const vector3 *pos, int size, int layer) { return pf_point_is_navigable(pos, size, layer); }
int goals_doors_cb_pf_layer_from_edges(int a, int b, const vector3 *pos) { return pf_layer_from_edges(a, b, pos); }
void goals_doors_cb_quaternion_slerp(quaternion *out, const quaternion *a, const quaternion *b, float t) { quaternion_slerp(out, a, b, t); }
void goals_doors_cb_quaternion_to_matrix_b(const quaternion *q, matrix *out) { q->to_matrix_b(out); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "goals_doors", F_COUNT, fn_names, rs_goals_doors_counters, fn_checked);
#ifdef RUST_GOALS_DOORS_CHECK
// Calls a compared function sent to the C++ alone (it would change the world), and hot calls not sampled.
static unsigned long long routed_calls, sampled_out;
#endif

static int count_checked()
{
    int k = 0;
    for (int f = 0; f < F_COUNT; f++)
        k += fn_checked[f];
    return k;
}

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_GOALS_DOORS_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static void rust_goals_doors_report(const char *when)
{
    // The two event slots after the functions (src/rust/notes/goals_doors.md, "Undefined behaviour").
    char extra[256];
#ifdef RUST_GOALS_DOORS_CHECK
    snprintf(extra, sizeof extra,
             "; events: floor point with more than 4 door edges %llu, goal_alloc writes goals[-1] %llu; routed to the C++ "
             "alone %llu, not sampled %llu",
             rs_goals_doors_counters[F_COUNT], rs_goals_doors_counters[F_COUNT + 1], routed_calls, sampled_out);
#else
    snprintf(extra, sizeof extra, "; events: floor point with more than 4 door edges %llu, goal_alloc writes goals[-1] %llu",
             rs_goals_doors_counters[F_COUNT], rs_goals_doors_counters[F_COUNT + 1]);
#endif
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void rust_goals_doors_atexit() { rust_goals_doors_report("at exit"); }

void rust_goals_doors_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_goals_doors_atexit)) {
    case 1:
        if (check_build)
            exp_log("rust goals_doors: check mode (--rust-check): the goals and doors unit's %d check-mode functions run "
                    "the Rust and the C++ (the C++ result is used); its %d trace-only functions run the C++ alone",
                    count_checked(), F_COUNT - count_checked());
        else
            exp_log("rust goals_doors: --rust: the goals and doors unit's %d functions run in Rust", F_COUNT);
        break;
    case 2:
        rust_goals_doors_report("5 s");
        break;
    }
}
#else
void rust_goals_doors_frame() {}
#endif // FIXED_BUILD

void rust_goals_doors_level_loaded() {}

static ai_state_gd_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_gd_cpp, s); }
static lobj_gd_cpp *cpp_lo(lobj *l) { return RG_CPP_REF(lobj_gd_cpp, l); }

#ifndef RUST_GOALS_DOORS_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

mp_player *mp_player_find_by_addr(const void *addr, bool check_port) { return rs_goals_doors_mp_player_find_by_addr(addr, check_port); }
mp_player *mp_player_find_by_id(int id) { return rs_goals_doors_mp_player_find_by_id(id); }
mp_player *mp_player_find_by_name(const char *name) { return rs_goals_doors_mp_player_find_by_name(name); }
obj *mp_obj_from_net_handle(int net_handle) { return rs_goals_doors_mp_obj_from_net_handle(net_handle); }
int mp_local_handle_from_net(int net_handle) { return rs_goals_doors_mp_local_handle_from_net(net_handle); }
int mp_handle_to_net(int handle) { return rs_goals_doors_mp_handle_to_net(handle); }
void mp_map_net_handle(int net_handle, int handle) { rs_goals_doors_mp_map_net_handle(net_handle, handle); }
bool mp_all_players_have_status(int status) { return rs_goals_doors_mp_all_players_have_status(status); }
void matrix3_pack_orientation(mp_packed_orient *out, const matrix *m) { rs_goals_doors_matrix3_pack_orientation(out, m); }
void matrix3_unpack_orientation(const mp_packed_orient *in, matrix *out) { rs_goals_doors_matrix3_unpack_orientation(in, out); }
void mp_broadcast_packet_3e() { rs_goals_doors_mp_broadcast_packet_3e(); }
void mp_quantize_position(short *x, short *y, short *z, vector3 pos) { rs_goals_doors_mp_quantize_position(x, y, z, &pos); }
vector3 mp_dequantize_position(ushort x, ushort y, ushort z)
{
    vector3 v;
    rs_goals_doors_mp_dequantize_position(&v, x, y, z);
    return v;
}
bool character_is_locally_controlled(Character *c) { return rs_goals_doors_character_is_locally_controlled(c); }
int ai_goal_evaluate(ai_state *ai, ai_goal *goal) { return rs_goals_doors_ai_goal_evaluate(ai, goal); }
int ai_goal_compare(const void *pa, const void *pb) { return rs_goals_doors_ai_goal_compare(pa, pb); }
void ai_goals_sort(ai_goal *goals) { rs_goals_doors_ai_goals_sort(goals); }
void ai_state::goals_remove_type9() { rs_goals_doors_goals_remove_type9(this); }
void ai_state::goals_remove_type1() { rs_goals_doors_goals_remove_type1(this); }
void ai_state::goals_remove_types_3_5() { rs_goals_doors_goals_remove_types_3_5(this); }
int ai_state::goal_find(int mask, int type, int a, int b, int c, vector3 *d, int e, int f)
{
    return rs_goals_doors_goal_find(this, mask, type, a, b, c, d, e, f);
}
unsigned int ai_goal_type_fields(int type) { return rs_goals_doors_ai_goal_type_fields(type); }
int ai_state::goal_alloc(int type, int priority, unsigned int flags, int target, vector3 *pos, int layer, int spell)
{
    return rs_goals_doors_goal_alloc(this, type, priority, flags, target, pos, layer, spell);
}
int ai_state::goal_add(int type, int priority, unsigned int flags, int target, vector3 *pos, int layer, int spell, float arg)
{
    return rs_goals_doors_goal_add(this, type, priority, flags, target, pos, layer, spell, arg);
}
bool ai_state::goal_remove(int slot) { return rs_goals_doors_goal_remove(this, slot); }
void ai_state::goals_clear() { rs_goals_doors_goals_clear(this); }
void ai_state::process_goals() { rs_goals_doors_process_goals(this); }
void ai_goals_validate(ai_state *ai) { rs_goals_doors_ai_goals_validate(ai); }
bool ai_state::has_goal_without_flag20() { return rs_goals_doors_has_goal_without_flag20(this); }
void ai_state::goals_mark_keep() { rs_goals_doors_goals_mark_keep(this); }
void ai_state::goals_remove_unmarked() { rs_goals_doors_goals_remove_unmarked(this); }
void ai_service_request(ai_service_req *req) { rs_goals_doors_ai_service_request(req); }
void mp_handle_srv_req(ubyte *data, void *from) { rs_goals_doors_mp_handle_srv_req(data, from); }
int lobj_index_compare(const void *a, const void *b) { return rs_goals_doors_lobj_index_compare(a, b); }
int name_ptr_stricmp_compare(const void *a, const void *b) { return rs_goals_doors_name_ptr_stricmp_compare(a, b); }
door_info *door_from_lobj(lobj *l) { return rs_goals_doors_door_from_lobj(l); }
bool door_is_open(door_info *d, float fraction) { return rs_goals_doors_door_is_open(d, fraction); }
bool lobj_door_is_open(lobj *l, float fraction) { return rs_goals_doors_lobj_door_is_open(l, fraction); }
bool door_in_use_range(Character *c, lobj *door) { return rs_goals_doors_door_in_use_range(c, door); }
void door_find_floor_point(lobj *l) { rs_goals_doors_door_find_floor_point(l); }
bool door_set_open(lobj *l, float close_delay, bool force, bool sound) { return rs_goals_doors_door_set_open(l, close_delay, force, sound); }
void door_set_closed(lobj *l) { rs_goals_doors_door_set_closed(l); }
bool door_toggle_state(lobj *l, bool force) { return rs_goals_doors_door_toggle_state(l, force); }
bool door_start_move(lobj *l, float close_delay, bool force, bool sound) { return rs_goals_doors_door_start_move(l, close_delay, force, sound); }
void door_update(lobj *l) { rs_goals_doors_door_update(l); }
int door_find_by_name(const char *name, lobj **out_lobj, door_info **out_door) { return rs_goals_doors_door_find_by_name(name, out_lobj, out_door); }
bool lobj_is_door(lobj *l) { return rs_goals_doors_lobj_is_door(l); }
void door_apply_saved_state(const char *name, bool open) { rs_goals_doors_door_apply_saved_state(name, open); }
bool door_is_open_by_name(const char *name, float fraction) { return rs_goals_doors_door_is_open_by_name(name, fraction); }
s3d_textured_record *lobj_find_textured_record(int lobj_index) { return rs_goals_doors_lobj_find_textured_record(lobj_index); }
bool level_marker_find(const char *name, vector3 *pos, matrix *orient) { return rs_goals_doors_level_marker_find(name, pos, orient); }
s3d_vis_set *level_vis_record_find(const char *name) { return rs_goals_doors_level_vis_record_find(name); }
s3d_named_path *level_trigger_record_find(const char *name) { return rs_goals_doors_level_trigger_record_find(name); }
int lobj_get_layer(int lobj_index) { return rs_goals_doors_lobj_get_layer(lobj_index); }
int lobj::get_layer_n(int n) { return rs_goals_doors_get_layer_n(this, n); }
int lobj::pick_layer(const vector3 *pos, int r) { return rs_goals_doors_pick_layer(this, pos, r); }
void lobj::set_layer_n(int n, int layer) { rs_goals_doors_set_layer_n(this, n, layer); }
bool lobj_index_out_of_range(int index) { return rs_goals_doors_lobj_index_out_of_range(index); }
void lobj_get_bbox(int index, vector3 *mins, vector3 *maxs) { rs_goals_doors_lobj_get_bbox(index, mins, maxs); }
void lobj_get_bounding_sphere(int index, vector3 *centre, float *radius) { rs_goals_doors_lobj_get_bounding_sphere(index, centre, radius); }
int lobj_get_count() { return rs_goals_doors_lobj_get_count(); }
lobj *lobj_from_index(int index) { return rs_goals_doors_lobj_from_index(index); }
int lobj_find_by_name(const char *name) { return rs_goals_doors_lobj_find_by_name(name); }
void lobjs_hide_by_prefix(const char *prefix) { rs_goals_doors_lobjs_hide_by_prefix(prefix); }
void lobjs_show_by_prefix(const char *prefix) { rs_goals_doors_lobjs_show_by_prefix(prefix); }

#else // RUST_GOALS_DOORS_CHECK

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
unsigned long long rust_goals_doors_differences() { return rg_total_diffs(&M); }

// The sampling of the hot functions: the first 2,000 calls compared, then one in 64.
static unsigned long long seen[F_COUNT];
static bool sampled(int f)
{
    unsigned long long n = ++seen[f];
    if (n <= 2000 || n % 64 == 0)
        return true;
    sampled_out++;
    return false;
}

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)
// A hot function's guard: nested or not sampled, the C++ alone.
#define NESTED_SAMPLED(F, expr)                                                                                        \
    do {                                                                                                               \
        if (rg_nested(&M, F))                                                                                          \
            return expr;                                                                                               \
        if (!sampled(F)) {                                                                                             \
            M.cpp[F]++;                                                                                                \
            return expr;                                                                                               \
        }                                                                                                              \
    } while (0)

// A function that writes nothing but returns a value: R is the result type, CK its check, RS / CPP the two calls.
#define GD_PURE(F, R, CK, RS, CPP)                                                                                        \
    {                                                                                                                  \
        rg_check c;                                                                                                    \
        ck_begin(&c, F);                                                                                               \
        rg_snap_save(&snap);                                                                                           \
        R r = RS;                                                                                                      \
        ck_mid(&c);                                                                                                    \
        R k = CPP;                                                                                                     \
        CK(&c, "result", r, k);                                                                                        \
        ck_end(&c);                                                                                                    \
        return k;                                                                                                      \
    }

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

void mp_broadcast_packet_3e() { TRACE_ONLY(F_BROADCAST_PACKET_3E, cpp_mp_broadcast_packet_3e()); }
void ai_state::goals_remove_type9() { TRACE_ONLY(F_REMOVE_TYPE9, cpp_ai(this)->cpp_goals_remove_type9()); }
void ai_state::goals_remove_type1() { TRACE_ONLY(F_REMOVE_TYPE1, cpp_ai(this)->cpp_goals_remove_type1()); }
void ai_state::goals_remove_types_3_5() { TRACE_ONLY(F_REMOVE_TYPES_3_5, cpp_ai(this)->cpp_goals_remove_types_3_5()); }
int ai_state::goal_add(int type, int priority, unsigned int flags, int target, vector3 *pos, int layer, int spell, float arg)
{
    TRACE_ONLY(F_GOAL_ADD, cpp_ai(this)->cpp_goal_add(type, priority, flags, target, pos, layer, spell, arg));
}
bool ai_state::goal_remove(int slot) { TRACE_ONLY(F_GOAL_REMOVE, cpp_ai(this)->cpp_goal_remove(slot)); }
void ai_state::goals_clear() { TRACE_ONLY(F_GOALS_CLEAR, cpp_ai(this)->cpp_goals_clear()); }
void ai_state::process_goals() { TRACE_ONLY(F_PROCESS_GOALS, cpp_ai(this)->cpp_process_goals()); }
void ai_goals_validate(ai_state *ai) { TRACE_ONLY(F_GOALS_VALIDATE, cpp_ai_goals_validate(ai)); }
void ai_state::goals_remove_unmarked() { TRACE_ONLY(F_REMOVE_UNMARKED, cpp_ai(this)->cpp_goals_remove_unmarked()); }
void ai_service_request(ai_service_req *req) { TRACE_ONLY(F_SERVICE_REQUEST, cpp_ai_service_request(req)); }
void mp_handle_srv_req(ubyte *data, void *from) { TRACE_ONLY(F_HANDLE_SRV_REQ, cpp_mp_handle_srv_req(data, from)); }
void door_find_floor_point(lobj *l) { TRACE_ONLY(F_DOOR_FIND_FLOOR_POINT, cpp_door_find_floor_point(l)); }
bool door_set_open(lobj *l, float close_delay, bool force, bool sound)
{
    TRACE_ONLY(F_DOOR_SET_OPEN, cpp_door_set_open(l, close_delay, force, sound));
}
void door_set_closed(lobj *l) { TRACE_ONLY(F_DOOR_SET_CLOSED, cpp_door_set_closed(l)); }
bool door_toggle_state(lobj *l, bool force) { TRACE_ONLY(F_DOOR_TOGGLE_STATE, cpp_door_toggle_state(l, force)); }
bool door_start_move(lobj *l, float close_delay, bool force, bool sound)
{
    TRACE_ONLY(F_DOOR_START_MOVE, cpp_door_start_move(l, close_delay, force, sound));
}
void door_apply_saved_state(const char *name, bool open) { TRACE_ONLY(F_DOOR_APPLY_SAVED_STATE, cpp_door_apply_saved_state(name, open)); }

// ---- The check-mode functions ---------------------------------------------------------------------------------------

mp_player *mp_player_find_by_addr(const void *addr, bool check_port)
{
    NESTED(F_MP_PLAYER_FIND_BY_ADDR, cpp_mp_player_find_by_addr(addr, check_port));
    GD_PURE(F_MP_PLAYER_FIND_BY_ADDR, mp_player *, rg_ck_p, rs_goals_doors_mp_player_find_by_addr(addr, check_port),
         cpp_mp_player_find_by_addr(addr, check_port));
}
mp_player *mp_player_find_by_id(int id)
{
    NESTED(F_MP_PLAYER_FIND_BY_ID, cpp_mp_player_find_by_id(id));
    GD_PURE(F_MP_PLAYER_FIND_BY_ID, mp_player *, rg_ck_p, rs_goals_doors_mp_player_find_by_id(id), cpp_mp_player_find_by_id(id));
}
mp_player *mp_player_find_by_name(const char *name)
{
    NESTED(F_MP_PLAYER_FIND_BY_NAME, cpp_mp_player_find_by_name(name));
    GD_PURE(F_MP_PLAYER_FIND_BY_NAME, mp_player *, rg_ck_p, rs_goals_doors_mp_player_find_by_name(name),
         cpp_mp_player_find_by_name(name));
}
obj *mp_obj_from_net_handle(int net_handle)
{
    NESTED(F_MP_OBJ_FROM_NET_HANDLE, cpp_mp_obj_from_net_handle(net_handle));
    GD_PURE(F_MP_OBJ_FROM_NET_HANDLE, obj *, rg_ck_p, rs_goals_doors_mp_obj_from_net_handle(net_handle),
         cpp_mp_obj_from_net_handle(net_handle));
}
int mp_local_handle_from_net(int net_handle)
{
    NESTED(F_MP_LOCAL_HANDLE_FROM_NET, cpp_mp_local_handle_from_net(net_handle));
    GD_PURE(F_MP_LOCAL_HANDLE_FROM_NET, int, rg_ck_i, rs_goals_doors_mp_local_handle_from_net(net_handle),
         cpp_mp_local_handle_from_net(net_handle));
}
int mp_handle_to_net(int handle)
{
    NESTED(F_MP_HANDLE_TO_NET, cpp_mp_handle_to_net(handle));
    GD_PURE(F_MP_HANDLE_TO_NET, int, rg_ck_i, rs_goals_doors_mp_handle_to_net(handle), cpp_mp_handle_to_net(handle));
}
// Writes the map entry and the object's net handle (both found as the function finds them).
void mp_map_net_handle(int net_handle, int handle)
{
    NESTED(F_MP_MAP_NET_HANDLE, cpp_mp_map_net_handle(net_handle, handle));
    rg_check c;
    ck_begin(&c, F_MP_MAP_NET_HANDLE);
    if (net_handle >= 0 && handle >= 0) {
        int index = handle_to_index(net_handle);
        if (index >= 0 && index < MP_NET_HANDLE_MAP_SIZE)
            rg_snap_add(&snap, "map[index]", &mp_net_handle_map[index], sizeof(int));
        obj *o = obj_from_handle(handle);
        if (o)
            rg_snap_add(&snap, "o->net_handle", &o->net_handle, sizeof o->net_handle);
    }
    rg_snap_save(&snap);
    rs_goals_doors_mp_map_net_handle(net_handle, handle);
    ck_mid(&c);
    cpp_mp_map_net_handle(net_handle, handle);
    ck_end(&c);
}
bool mp_all_players_have_status(int status)
{
    NESTED(F_MP_ALL_PLAYERS_HAVE_STATUS, cpp_mp_all_players_have_status(status));
    GD_PURE(F_MP_ALL_PLAYERS_HAVE_STATUS, bool, rg_ck_i, rs_goals_doors_mp_all_players_have_status(status),
         cpp_mp_all_players_have_status(status));
}
void matrix3_pack_orientation(mp_packed_orient *out, const matrix *m)
{
    NESTED(F_PACK_ORIENTATION, cpp_matrix3_pack_orientation(out, m));
    rg_check c;
    ck_begin(&c, F_PACK_ORIENTATION);
    rg_snap_add(&snap, "*out", out, sizeof *out);
    rg_snap_save(&snap);
    rs_goals_doors_matrix3_pack_orientation(out, m);
    ck_mid(&c);
    cpp_matrix3_pack_orientation(out, m);
    ck_end(&c);
}
void matrix3_unpack_orientation(const mp_packed_orient *in, matrix *out)
{
    NESTED(F_UNPACK_ORIENTATION, cpp_matrix3_unpack_orientation(in, out));
    rg_check c;
    ck_begin(&c, F_UNPACK_ORIENTATION);
    rg_snap_add(&snap, "*out", out, sizeof *out);
    rg_snap_save(&snap);
    rs_goals_doors_matrix3_unpack_orientation(in, out);
    ck_mid(&c);
    cpp_matrix3_unpack_orientation(in, out);
    ck_end(&c);
}
void mp_quantize_position(short *x, short *y, short *z, vector3 pos)
{
    NESTED(F_QUANTIZE, cpp_mp_quantize_position(x, y, z, pos));
    rg_check c;
    ck_begin(&c, F_QUANTIZE);
    rg_snap_add(&snap, "*x", x, sizeof *x);
    rg_snap_add(&snap, "*y", y, sizeof *y);
    rg_snap_add(&snap, "*z", z, sizeof *z);
    rg_snap_save(&snap);
    rs_goals_doors_mp_quantize_position(x, y, z, &pos);
    ck_mid(&c);
    cpp_mp_quantize_position(x, y, z, pos);
    ck_end(&c);
}
vector3 mp_dequantize_position(ushort x, ushort y, ushort z)
{
    NESTED(F_DEQUANTIZE, cpp_mp_dequantize_position(x, y, z));
    rg_check c;
    ck_begin(&c, F_DEQUANTIZE);
    rg_snap_save(&snap);
    vector3 r;
    rs_goals_doors_mp_dequantize_position(&r, x, y, z);
    ck_mid(&c);
    vector3 k = cpp_mp_dequantize_position(x, y, z);
    rg_ck_floats(&c, "result", &r.x, &k.x, 3);
    ck_end(&c);
    return k;
}
bool character_is_locally_controlled(Character *ch)
{
    NESTED_SAMPLED(F_LOCALLY_CONTROLLED, cpp_character_is_locally_controlled(ch));
    GD_PURE(F_LOCALLY_CONTROLLED, bool, rg_ck_i, rs_goals_doors_character_is_locally_controlled(ch),
         cpp_character_is_locally_controlled(ch));
}
// The verdict only; the running goto-navpoint goal (12) moves its owner when the path is gone, so it is routed.
int ai_goal_evaluate(ai_state *ai, ai_goal *goal)
{
    NESTED(F_GOAL_EVALUATE, cpp_ai_goal_evaluate(ai, goal));
    if (goal->type == AI_GOAL_GOTO_NAVPOINT && goal->id == ai->cur_goal) {
        routed_calls++;
        M.cpp[F_GOAL_EVALUATE]++;
        return cpp_ai_goal_evaluate(ai, goal);
    }
    rg_check c;
    ck_begin(&c, F_GOAL_EVALUATE);
    rg_snap_add(&snap, "*goal", goal, sizeof *goal);
    rg_snap_save(&snap);
    int r = rs_goals_doors_ai_goal_evaluate(ai, goal);
    ck_mid(&c);
    int k = cpp_ai_goal_evaluate(ai, goal);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}
int ai_goal_compare(const void *pa, const void *pb)
{
    NESTED_SAMPLED(F_GOAL_COMPARE, cpp_ai_goal_compare(pa, pb));
    GD_PURE(F_GOAL_COMPARE, int, rg_ck_i, rs_goals_doors_ai_goal_compare(pa, pb), cpp_ai_goal_compare(pa, pb));
}
// The five slots (qsort's comparator, the public ai_goal_compare, is nested on the C++ side).
void ai_goals_sort(ai_goal *goals)
{
    NESTED(F_GOALS_SORT, cpp_ai_goals_sort(goals));
    rg_check c;
    ck_begin(&c, F_GOALS_SORT);
    rg_snap_add(&snap, "goals[5]", goals, 5 * sizeof(ai_goal));
    rg_snap_save(&snap);
    rs_goals_doors_ai_goals_sort(goals);
    ck_mid(&c);
    cpp_ai_goals_sort(goals);
    ck_end(&c);
}
int ai_state::goal_find(int mask, int type, int a, int b, int cc, vector3 *d, int e, int f)
{
    NESTED_SAMPLED(F_GOAL_FIND, cpp_ai(this)->cpp_goal_find(mask, type, a, b, cc, d, e, f));
    GD_PURE(F_GOAL_FIND, int, rg_ck_i, rs_goals_doors_goal_find(this, mask, type, a, b, cc, d, e, f),
         cpp_ai(this)->cpp_goal_find(mask, type, a, b, cc, d, e, f));
}
unsigned int ai_goal_type_fields(int type)
{
    NESTED_SAMPLED(F_TYPE_FIELDS, cpp_ai_goal_type_fields(type));
    GD_PURE(F_TYPE_FIELDS, unsigned int, rg_ck_i, rs_goals_doors_ai_goal_type_fields(type), cpp_ai_goal_type_fields(type));
}
// The whole ai_state (the slots, and goals[-1] with every slot kept), the next goal id, and the leader's player record.
int ai_state::goal_alloc(int type, int priority, unsigned int flags, int target, vector3 *pos, int layer, int spell)
{
    NESTED(F_GOAL_ALLOC, cpp_ai(this)->cpp_goal_alloc(type, priority, flags, target, pos, layer, spell));
    rg_check c;
    ck_begin(&c, F_GOAL_ALLOC);
    rg_snap_add(&snap, "ai_state", this, sizeof(ai_state));
    RG_SNAP_VAR(&snap, ai_goal_next_id);
    if (owner->type == 7) {
        Player *p = player_from_handle(owner->handle);
        if (p)
            rg_snap_add(&snap, "player->flags", &p->flags, sizeof p->flags);
    }
    rg_snap_save(&snap);
    int r = rs_goals_doors_goal_alloc(this, type, priority, flags, target, pos, layer, spell);
    ck_mid(&c);
    int k = cpp_ai(this)->cpp_goal_alloc(type, priority, flags, target, pos, layer, spell);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}
bool ai_state::has_goal_without_flag20()
{
    NESTED_SAMPLED(F_HAS_GOAL_WITHOUT_FLAG20, cpp_ai(this)->cpp_has_goal_without_flag20());
    GD_PURE(F_HAS_GOAL_WITHOUT_FLAG20, bool, rg_ck_i, rs_goals_doors_has_goal_without_flag20(this),
         cpp_ai(this)->cpp_has_goal_without_flag20());
}
void ai_state::goals_mark_keep()
{
    NESTED(F_GOALS_MARK_KEEP, cpp_ai(this)->cpp_goals_mark_keep());
    rg_check c;
    ck_begin(&c, F_GOALS_MARK_KEEP);
    rg_snap_add(&snap, "goals[5]", goals, sizeof goals);
    rg_snap_save(&snap);
    rs_goals_doors_goals_mark_keep(this);
    ck_mid(&c);
    cpp_ai(this)->cpp_goals_mark_keep();
    ck_end(&c);
}
int lobj_index_compare(const void *a, const void *b)
{
    NESTED_SAMPLED(F_LOBJ_INDEX_COMPARE, cpp_lobj_index_compare(a, b));
    GD_PURE(F_LOBJ_INDEX_COMPARE, int, rg_ck_i, rs_goals_doors_lobj_index_compare(a, b), cpp_lobj_index_compare(a, b));
}
int name_ptr_stricmp_compare(const void *a, const void *b)
{
    NESTED(F_NAME_PTR_COMPARE, cpp_name_ptr_stricmp_compare(a, b));
    GD_PURE(F_NAME_PTR_COMPARE, int, rg_ck_i, rs_goals_doors_name_ptr_stricmp_compare(a, b), cpp_name_ptr_stricmp_compare(a, b));
}
door_info *door_from_lobj(lobj *l)
{
    NESTED_SAMPLED(F_DOOR_FROM_LOBJ, cpp_door_from_lobj(l));
    GD_PURE(F_DOOR_FROM_LOBJ, door_info *, rg_ck_p, rs_goals_doors_door_from_lobj(l), cpp_door_from_lobj(l));
}
bool door_is_open(door_info *d, float fraction)
{
    NESTED(F_DOOR_IS_OPEN, cpp_door_is_open(d, fraction));
    GD_PURE(F_DOOR_IS_OPEN, bool, rg_ck_i, rs_goals_doors_door_is_open(d, fraction), cpp_door_is_open(d, fraction));
}
bool lobj_door_is_open(lobj *l, float fraction)
{
    NESTED(F_LOBJ_DOOR_IS_OPEN, cpp_lobj_door_is_open(l, fraction));
    GD_PURE(F_LOBJ_DOOR_IS_OPEN, bool, rg_ck_i, rs_goals_doors_lobj_door_is_open(l, fraction), cpp_lobj_door_is_open(l, fraction));
}
bool door_in_use_range(Character *ch, lobj *door)
{
    NESTED(F_DOOR_IN_USE_RANGE, cpp_door_in_use_range(ch, door));
    GD_PURE(F_DOOR_IN_USE_RANGE, bool, rg_ck_i, rs_goals_doors_door_in_use_range(ch, door), cpp_door_in_use_range(ch, door));
}
// The level object's pose and the door record (state bits, timer); routed when the auto-close wait is over (it then
// starts a move: sound, saved state).
void door_update(lobj *l)
{
    NESTED_SAMPLED(F_DOOR_UPDATE, cpp_door_update(l));
    door_info *d = (l->flags & 0x100) ? cpp_door_from_lobj(l) : NULL;
    if (d && d->close_wait && d->timer.GetElapsedTime() >= (int)d->close_delay - 1) {
        routed_calls++;
        M.cpp[F_DOOR_UPDATE]++;
        cpp_door_update(l);
        return;
    }
    rg_check c;
    ck_begin(&c, F_DOOR_UPDATE);
    rg_snap_add(&snap, "*l", l, sizeof *l);
    if (d)
        rg_snap_add(&snap, "*d", d, sizeof *d);
    rg_snap_save(&snap);
    rs_goals_doors_door_update(l);
    ck_mid(&c);
    cpp_door_update(l);
    ck_end(&c);
}
int door_find_by_name(const char *name, lobj **out_lobj, door_info **out_door)
{
    NESTED(F_DOOR_FIND_BY_NAME, cpp_door_find_by_name(name, out_lobj, out_door));
    rg_check c;
    ck_begin(&c, F_DOOR_FIND_BY_NAME);
    rg_snap_add(&snap, "*out_lobj", out_lobj, sizeof *out_lobj);
    rg_snap_add(&snap, "*out_door", out_door, sizeof *out_door);
    rg_snap_save(&snap);
    int r = rs_goals_doors_door_find_by_name(name, out_lobj, out_door);
    ck_mid(&c);
    int k = cpp_door_find_by_name(name, out_lobj, out_door);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}
bool lobj_is_door(lobj *l)
{
    NESTED(F_LOBJ_IS_DOOR, cpp_lobj_is_door(l));
    GD_PURE(F_LOBJ_IS_DOOR, bool, rg_ck_i, rs_goals_doors_lobj_is_door(l), cpp_lobj_is_door(l));
}
bool door_is_open_by_name(const char *name, float fraction)
{
    NESTED(F_DOOR_IS_OPEN_BY_NAME, cpp_door_is_open_by_name(name, fraction));
    GD_PURE(F_DOOR_IS_OPEN_BY_NAME, bool, rg_ck_i, rs_goals_doors_door_is_open_by_name(name, fraction),
         cpp_door_is_open_by_name(name, fraction));
}
s3d_textured_record *lobj_find_textured_record(int lobj_index)
{
    NESTED(F_LOBJ_FIND_TEXTURED_RECORD, cpp_lobj_find_textured_record(lobj_index));
    GD_PURE(F_LOBJ_FIND_TEXTURED_RECORD, s3d_textured_record *, rg_ck_p, rs_goals_doors_lobj_find_textured_record(lobj_index),
         cpp_lobj_find_textured_record(lobj_index));
}
bool level_marker_find(const char *name, vector3 *pos, matrix *orient)
{
    NESTED(F_LEVEL_MARKER_FIND, cpp_level_marker_find(name, pos, orient));
    rg_check c;
    ck_begin(&c, F_LEVEL_MARKER_FIND);
    rg_snap_add(&snap, "*pos", pos, sizeof *pos);
    rg_snap_add(&snap, "*orient", orient, sizeof *orient);
    rg_snap_save(&snap);
    bool r = rs_goals_doors_level_marker_find(name, pos, orient);
    ck_mid(&c);
    bool k = cpp_level_marker_find(name, pos, orient);
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}
s3d_vis_set *level_vis_record_find(const char *name)
{
    NESTED(F_LEVEL_VIS_RECORD_FIND, cpp_level_vis_record_find(name));
    GD_PURE(F_LEVEL_VIS_RECORD_FIND, s3d_vis_set *, rg_ck_p, rs_goals_doors_level_vis_record_find(name),
         cpp_level_vis_record_find(name));
}
s3d_named_path *level_trigger_record_find(const char *name)
{
    NESTED(F_LEVEL_TRIGGER_RECORD_FIND, cpp_level_trigger_record_find(name));
    GD_PURE(F_LEVEL_TRIGGER_RECORD_FIND, s3d_named_path *, rg_ck_p, rs_goals_doors_level_trigger_record_find(name),
         cpp_level_trigger_record_find(name));
}
int lobj_get_layer(int lobj_index)
{
    NESTED(F_LOBJ_GET_LAYER, cpp_lobj_get_layer(lobj_index));
    GD_PURE(F_LOBJ_GET_LAYER, int, rg_ck_i, rs_goals_doors_lobj_get_layer(lobj_index), cpp_lobj_get_layer(lobj_index));
}
int lobj::get_layer_n(int n)
{
    NESTED(F_GET_LAYER_N, cpp_lo(this)->cpp_get_layer_n(n));
    GD_PURE(F_GET_LAYER_N, int, rg_ck_i, rs_goals_doors_get_layer_n(this, n), cpp_lo(this)->cpp_get_layer_n(n));
}
// pf_point_is_navigable selects the graph (pf_cur_size, pf_cur_layer, pf_cur_graph).
int lobj::pick_layer(const vector3 *pos, int r)
{
    NESTED(F_PICK_LAYER, cpp_lo(this)->cpp_pick_layer(pos, r));
    rg_check c;
    ck_begin(&c, F_PICK_LAYER);
    RG_SNAP_VAR(&snap, pf_cur_size);
    RG_SNAP_VAR(&snap, pf_cur_layer);
    RG_SNAP_VAR(&snap, pf_cur_graph);
    rg_snap_save(&snap);
    int rr = rs_goals_doors_pick_layer(this, pos, r);
    ck_mid(&c);
    int k = cpp_lo(this)->cpp_pick_layer(pos, r);
    rg_ck_i(&c, "result", rr, k);
    ck_end(&c);
    return k;
}
void lobj::set_layer_n(int n, int layer)
{
    NESTED(F_SET_LAYER_N, cpp_lo(this)->cpp_set_layer_n(n, layer));
    rg_check c;
    ck_begin(&c, F_SET_LAYER_N);
    rg_snap_add(&snap, "layers[n]", &layers[n], 1);
    rg_snap_save(&snap);
    rs_goals_doors_set_layer_n(this, n, layer);
    ck_mid(&c);
    cpp_lo(this)->cpp_set_layer_n(n, layer);
    ck_end(&c);
}
bool lobj_index_out_of_range(int index)
{
    NESTED_SAMPLED(F_LOBJ_INDEX_OUT_OF_RANGE, cpp_lobj_index_out_of_range(index));
    GD_PURE(F_LOBJ_INDEX_OUT_OF_RANGE, bool, rg_ck_i, rs_goals_doors_lobj_index_out_of_range(index),
         cpp_lobj_index_out_of_range(index));
}
void lobj_get_bbox(int index, vector3 *mins, vector3 *maxs)
{
    NESTED(F_LOBJ_GET_BBOX, cpp_lobj_get_bbox(index, mins, maxs));
    rg_check c;
    ck_begin(&c, F_LOBJ_GET_BBOX);
    rg_snap_add(&snap, "*mins", mins, sizeof *mins);
    rg_snap_add(&snap, "*maxs", maxs, sizeof *maxs);
    rg_snap_save(&snap);
    rs_goals_doors_lobj_get_bbox(index, mins, maxs);
    ck_mid(&c);
    cpp_lobj_get_bbox(index, mins, maxs);
    ck_end(&c);
}
void lobj_get_bounding_sphere(int index, vector3 *centre, float *radius)
{
    NESTED(F_LOBJ_GET_BOUNDING_SPHERE, cpp_lobj_get_bounding_sphere(index, centre, radius));
    rg_check c;
    ck_begin(&c, F_LOBJ_GET_BOUNDING_SPHERE);
    rg_snap_add(&snap, "*centre", centre, sizeof *centre);
    rg_snap_add(&snap, "*radius", radius, sizeof *radius);
    rg_snap_save(&snap);
    rs_goals_doors_lobj_get_bounding_sphere(index, centre, radius);
    ck_mid(&c);
    cpp_lobj_get_bounding_sphere(index, centre, radius);
    ck_end(&c);
}
int lobj_get_count()
{
    NESTED(F_LOBJ_GET_COUNT, cpp_lobj_get_count());
    GD_PURE(F_LOBJ_GET_COUNT, int, rg_ck_i, rs_goals_doors_lobj_get_count(), cpp_lobj_get_count());
}
lobj *lobj_from_index(int index)
{
    NESTED_SAMPLED(F_LOBJ_FROM_INDEX, cpp_lobj_from_index(index));
    GD_PURE(F_LOBJ_FROM_INDEX, lobj *, rg_ck_p, rs_goals_doors_lobj_from_index(index), cpp_lobj_from_index(index));
}
int lobj_find_by_name(const char *name)
{
    NESTED(F_LOBJ_FIND_BY_NAME, cpp_lobj_find_by_name(name));
    GD_PURE(F_LOBJ_FIND_BY_NAME, int, rg_ck_i, rs_goals_doors_lobj_find_by_name(name), cpp_lobj_find_by_name(name));
}

// Hide / show write the flags of every level object: too many ranges for rg_snapshot, so the flags are saved, restored
// and compared here (a level with more than GD_MAX_FLAGS objects runs the C++ alone, counted as routed).
#define GD_MAX_FLAGS 16384
static unsigned int flags_before[GD_MAX_FLAGS], flags_rust[GD_MAX_FLAGS];
static void prefix_check(int f, const char *prefix, void (*rs)(const char *), void (*cpp)(const char *))
{
    int n = num_lobjs;
    if (n < 0 || n > GD_MAX_FLAGS) {
        routed_calls++;
        M.cpp[f]++;
        cpp(prefix);
        return;
    }
    rg_check c;
    ck_begin(&c, f);
    for (int i = 0; i < n; i++)
        flags_before[i] = lobjs[i].flags;
    rs(prefix);
    for (int i = 0; i < n; i++) {
        flags_rust[i] = lobjs[i].flags;
        lobjs[i].flags = flags_before[i];
    }
    M.cpp[f]++;
    cpp(prefix);
    for (int i = 0; i < n; i++)
        if (flags_rust[i] != lobjs[i].flags) {
            rg_note(&c, " lobjs[%d].flags rs %08x cpp %08x;", i, flags_rust[i], lobjs[i].flags);
            break;
        }
    ck_end(&c);
}
void lobjs_hide_by_prefix(const char *prefix)
{
    NESTED(F_LOBJS_HIDE_BY_PREFIX, cpp_lobjs_hide_by_prefix(prefix));
    prefix_check(F_LOBJS_HIDE_BY_PREFIX, prefix, rs_goals_doors_lobjs_hide_by_prefix, cpp_lobjs_hide_by_prefix);
}
void lobjs_show_by_prefix(const char *prefix)
{
    NESTED(F_LOBJS_SHOW_BY_PREFIX, cpp_lobjs_show_by_prefix(prefix));
    prefix_check(F_LOBJS_SHOW_BY_PREFIX, prefix, rs_goals_doors_lobjs_show_by_prefix, cpp_lobjs_show_by_prefix);
}

#endif // RUST_GOALS_DOORS_CHECK

#endif // RUST_GOALS_DOORS_RETIRED
#endif // RUST_GOALS_DOORS
