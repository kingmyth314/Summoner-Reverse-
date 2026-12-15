// engine/rust/goals_doors_rust.h - the Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/goals_doors.md,
// 2026-12-15): the goals and doors unit (game/unnamed_goals_doors_0x475180.cpp) also written in Rust
// (src/rust/pathfinding/src/goals_doors.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_GOALS_DOORS (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// Each of the unit's 65 ported functions sits in a window that renames its definition to cpp_<name> (the ai_state
// members become members of ai_state_gd_cpp, the lobj members of lobj_gd_cpp); modern/rust_goals_doors.cpp defines the
// public names. Left in C++ under their own names: lobj::lobj() (a constructor) and mp_handle_new_mon (it destroys
// characters). The unit's data (ai_goal_next_id) stays C++.
#ifndef ENGINE_RUST_GOALS_DOORS_RUST_H
#define ENGINE_RUST_GOALS_DOORS_RUST_H

#include <stddef.h>
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/unnamed_netsession_0x440b40.h"
#include "summoner/multi/unnamed_netpackets_0x441820.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
// The 64-bit numbers goals_doors.rs uses (its `layout` module).
static_assert(offsetof(Character, type) == 0x18 && offsetof(Character, pos) == 0x1c && offsetof(Character, handle) == 0x90
              && offsetof(Character, net_handle) == 0x9c && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, forward_speed) == 0x6fc
              && offsetof(Character, run_speed) == 0x718, "goals_doors_rust: Character");
static_assert(offsetof(ai_state, owner) == 0x50 && offsetof(ai_state, flags) == 0x58 && offsetof(ai_state, goals) == 0x98
              && offsetof(ai_state, cur_goal) == 0x1b0 && sizeof(ai_goal) == 0x38 && offsetof(ai_goal, type) == 0
              && offsetof(ai_goal, flags) == 4 && offsetof(ai_goal, id) == 8 && offsetof(ai_goal, time) == 0xc
              && offsetof(ai_goal, priority) == 0x10 && offsetof(ai_goal, pos) == 0x14 && offsetof(ai_goal, layer) == 0x20
              && offsetof(ai_goal, spell) == 0x24 && offsetof(ai_goal, target) == 0x28 && offsetof(ai_goal, arg) == 0x2c
              && offsetof(ai_goal, path) == 0x30, "goals_doors_rust: ai_state / ai_goal");
static_assert(offsetof(Player, handle) == 0x14 && offsetof(Player, flags) == 0x18 && offsetof(Player, mp_owner) == 0x20,
              "goals_doors_rust: Player");
static_assert(offsetof(mp_player, next) == 0 && offsetof(mp_player, addr) == 0x10 && offsetof(mp_player, flags) == 0x18
              && offsetof(mp_player, type) == 0x1c && offsetof(mp_player, id) == 0x24 && offsetof(mp_player, name) == 0x40
              && sizeof(mp_packet_info) == 0x28 && offsetof(mp_packet_info, sent) == 0x14 && MP_NEW_MON == 0x3e
              && MP_SRV_REQ == 0x3f && MP_HEADER_SIZE == 3 && MP_NET_HANDLE_MAP_SIZE == 1000, "goals_doors_rust: mp_player");
static_assert(offsetof(s3d_level, num_meshes) == 0x38 && offsetof(s3d_level, meshes) == 0x40
              && offsetof(s3d_level, num_navpoints) == 0x58 && offsetof(s3d_level, navpoints) == 0x60
              && offsetof(s3d_level, num_named_paths) == 0x68 && offsetof(s3d_level, named_paths) == 0x70
              && offsetof(s3d_level, num_vis_sets) == 0x88 && offsetof(s3d_level, vis_sets) == 0x90
              && offsetof(s3d_level, num_door_records) == 0xa8 && offsetof(s3d_level, door_records) == 0xb0
              && offsetof(s3d_level, door_names) == 0xb8 && offsetof(s3d_level, num_textured) == 0xc0
              && offsetof(s3d_level, textured) == 0xc8, "goals_doors_rust: s3d_level");
static_assert(sizeof(lobj) == 0x90 && offsetof(lobj, name) == 0 && offsetof(lobj, mesh) == 8 && offsetof(lobj, flags) == 0x10
              && offsetof(lobj, pos) == 0x28 && offsetof(lobj, orient) == 0x34 && offsetof(lobj, centre) == 0x58
              && offsetof(lobj, bbox_min) == 0x64 && offsetof(lobj, bbox_max) == 0x70 && offsetof(lobj, layers) == 0x88
              && offsetof(s3d_geometry, _unk30) == 0x4c, "goals_doors_rust: lobj");
static_assert(sizeof(door_info) == 0x98 && offsetof(door_info, lobj_index) == 0 && offsetof(door_info, named_path) == 4
              && offsetof(door_info, duration) == 8 && offsetof(door_info, closed_pos) == 0xc
              && offsetof(door_info, closed_orient) == 0x18 && offsetof(door_info, open_pos) == 0x28
              && offsetof(door_info, open_orient) == 0x34 && offsetof(door_info, timer) == 0x44
              && offsetof(door_info, _unk48) == 0x48 && offsetof(door_info, state) == 0x54
              && offsetof(door_info, open_sound) + offsetof(sound_ref, handle) == 0x68
              && offsetof(door_info, close_sound) + offsetof(sound_ref, handle) == 0x78 && sizeof(GameTimer) == 4,
              "goals_doors_rust: door_info");
static_assert(sizeof(s3d_door_name) == 0x10 && offsetof(s3d_door_name, door) == 8 && sizeof(s3d_navpoint) == 0x38
              && offsetof(s3d_navpoint, orient) == 8 && offsetof(s3d_navpoint, pos) == 0x2c && sizeof(s3d_vis_set) == 0x18
              && sizeof(s3d_named_path) == 0x18 && sizeof(s3d_textured_record) == 0x28 && offsetof(s3d_textured_record, lobj) == 0,
              "goals_doors_rust: s3d records");
static_assert(sizeof(pf_edge) == 0x18 && offsetof(pf_edge, a) == 0 && offsetof(pf_edge, b) == 8 && offsetof(pf_edge, flags) == 0x10
              && offsetof(pf_edge, door) == 0x12 && offsetof(pf_grid_cell, num_walls) == 4 && offsetof(pf_grid_cell, walls) == 8
              && PF_EDGE_DOOR == 2, "goals_doors_rust: pf_edge / pf_grid_cell");
static_assert(sizeof(lobj_ray) == 0x4c && offsetof(lobj_ray, dir) == 0xc && offsetof(lobj_ray, _unk18) == 0x18
              && offsetof(lobj_ray, flags) == 0x1c && offsetof(lobj_ray, require_flags) == 0x20
              && offsetof(lobj_ray, exclude_flags) == 0x24 && offsetof(lobj_ray, stop_t) == 0x28 && offsetof(lobj_ray, _unk2c) == 0x2c
              && offsetof(lobj_ray, min_radius) == 0x30 && sizeof(lobj_hit) == 0x2c && offsetof(lobj_hit, t) == 4,
              "goals_doors_rust: lobj_ray / lobj_hit");
static_assert(sizeof(matrix) == 0x24 && offsetof(matrix, uvec) == 0xc && offsetof(matrix, fvec) == 0x18 && sizeof(quaternion) == 0x10
              && sizeof(mp_packed_orient) == 0x14 && offsetof(mp_packed_orient, signs) == 0x10 && sizeof(ai_service_req) == 0xc
              && sizeof(pf_bounds) == 16 && offsetof(rect2d, max_y) == 0 && offsetof(rect2d, min_y) == 4
              && offsetof(rect2d, min_x) == 8 && offsetof(rect2d, max_x) == 12, "goals_doors_rust: small records");
static_assert(GF_MULTIPLAYER == 2 && GF_CONVERSATION == 0x100 && PF_HOLD == 4 && AI_FLAG_PLAYER_CONTROL == 1
              && CF_COMBAT_READY == 1 && CF_HIDDEN == 8 && CF_DEAD == 0x80 && AI_NO_SPELL == 0x6c && AI_STATE_DISABLED == 8
              && AI_STATE_CAST_SPELL == 4 && AI_STATE_SNEAKING == 10 && AI_STATE_HIDING == 9 && AI_STATE_COMBAT == 3
              && AI_STATE_SUMMONING == 6 && AI_STATE_IDLE == 1, "goals_doors_rust: constants");
#pragma clang diagnostic pop
#endif

// The C++ reference bodies of the members (the window device, src/rust/notes/README.md): classes derived from the
// public ones with no data of their own.
struct ai_state_gd_cpp : ai_state {
    void cpp_goals_remove_type9();
    void cpp_goals_remove_type1();
    void cpp_goals_remove_types_3_5();
    int cpp_goal_find(int mask, int type, int a, int b, int c, vector3 *d, int e, int f);
    int cpp_goal_alloc(int type, int priority, unsigned int flags, int target, vector3 *pos, int layer, int spell);
    int cpp_goal_add(int type, int priority, unsigned int flags, int target, vector3 *pos, int layer, int spell, float arg);
    bool cpp_goal_remove(int slot);
    void cpp_goals_clear();
    void cpp_process_goals();
    bool cpp_has_goal_without_flag20();
    void cpp_goals_mark_keep();
    void cpp_goals_remove_unmarked();
};
struct lobj_gd_cpp : lobj {
    int cpp_get_layer_n(int n);
    int cpp_pick_layer(const vector3 *pos, int r);
    void cpp_set_layer_n(int n, int layer);
};

// The C++ bodies of the free functions (game/unnamed_goals_doors_0x475180.cpp under RUST_GOALS_DOORS).
mp_player *cpp_mp_player_find_by_addr(const void *addr, bool check_port);
mp_player *cpp_mp_player_find_by_id(int id);
mp_player *cpp_mp_player_find_by_name(const char *name);
obj *cpp_mp_obj_from_net_handle(int net_handle);
int cpp_mp_local_handle_from_net(int net_handle);
int cpp_mp_handle_to_net(int handle);
void cpp_mp_map_net_handle(int net_handle, int handle);
bool cpp_mp_all_players_have_status(int status);
void cpp_matrix3_pack_orientation(mp_packed_orient *out, const matrix *m);
void cpp_matrix3_unpack_orientation(const mp_packed_orient *in, matrix *out);
void cpp_mp_broadcast_packet_3e();
void cpp_mp_quantize_position(short *x, short *y, short *z, vector3 pos);
vector3 cpp_mp_dequantize_position(ushort x, ushort y, ushort z);
bool cpp_character_is_locally_controlled(Character *c);
int cpp_ai_goal_evaluate(ai_state *ai, ai_goal *goal);
int cpp_ai_goal_compare(const void *pa, const void *pb);
void cpp_ai_goals_sort(ai_goal *goals);
unsigned int cpp_ai_goal_type_fields(int type);
void cpp_ai_goals_validate(ai_state *ai);
void cpp_ai_service_request(ai_service_req *req);
void cpp_mp_handle_srv_req(ubyte *data, void *from);
int cpp_lobj_index_compare(const void *a, const void *b);
int cpp_name_ptr_stricmp_compare(const void *a, const void *b);
door_info *cpp_door_from_lobj(lobj *l);
bool cpp_door_is_open(door_info *d, float fraction);
bool cpp_lobj_door_is_open(lobj *l, float fraction);
bool cpp_door_in_use_range(Character *c, lobj *door);
void cpp_door_find_floor_point(lobj *l);
bool cpp_door_set_open(lobj *l, float close_delay, bool force, bool sound);
void cpp_door_set_closed(lobj *l);
bool cpp_door_toggle_state(lobj *l, bool force);
bool cpp_door_start_move(lobj *l, float close_delay, bool force, bool sound);
void cpp_door_update(lobj *l);
int cpp_door_find_by_name(const char *name, lobj **out_lobj, door_info **out_door);
bool cpp_lobj_is_door(lobj *l);
void cpp_door_apply_saved_state(const char *name, bool open);
bool cpp_door_is_open_by_name(const char *name, float fraction);
s3d_textured_record *cpp_lobj_find_textured_record(int lobj_index);
bool cpp_level_marker_find(const char *name, vector3 *pos, matrix *orient);
s3d_vis_set *cpp_level_vis_record_find(const char *name);
s3d_named_path *cpp_level_trigger_record_find(const char *name);
int cpp_lobj_get_layer(int lobj_index);
bool cpp_lobj_index_out_of_range(int index);
void cpp_lobj_get_bbox(int index, vector3 *mins, vector3 *maxs);
void cpp_lobj_get_bounding_sphere(int index, vector3 *centre, float *radius);
int cpp_lobj_get_count();
lobj *cpp_lobj_from_index(int index);
int cpp_lobj_find_by_name(const char *name);
void cpp_lobjs_hide_by_prefix(const char *prefix);
void cpp_lobjs_show_by_prefix(const char *prefix);

// The Rust exports (src/rust/pathfinding/src/goals_doors.rs), in the unit's address order.
extern "C" {
mp_player *rs_goals_doors_mp_player_find_by_addr(const void *addr, bool check_port);
mp_player *rs_goals_doors_mp_player_find_by_id(int id);
mp_player *rs_goals_doors_mp_player_find_by_name(const char *name);
obj *rs_goals_doors_mp_obj_from_net_handle(int net_handle);
int rs_goals_doors_mp_local_handle_from_net(int net_handle);
int rs_goals_doors_mp_handle_to_net(int handle);
void rs_goals_doors_mp_map_net_handle(int net_handle, int handle);
bool rs_goals_doors_mp_all_players_have_status(int status);
void rs_goals_doors_matrix3_pack_orientation(mp_packed_orient *out, const matrix *m);
void rs_goals_doors_matrix3_unpack_orientation(const mp_packed_orient *in, matrix *out);
void rs_goals_doors_mp_broadcast_packet_3e();
void rs_goals_doors_mp_quantize_position(short *x, short *y, short *z, const vector3 *pos);     // pos by pointer
void rs_goals_doors_mp_dequantize_position(vector3 *out, ushort x, ushort y, ushort z);        // result by pointer
bool rs_goals_doors_character_is_locally_controlled(Character *c);
int rs_goals_doors_ai_goal_evaluate(ai_state *ai, ai_goal *goal);
int rs_goals_doors_ai_goal_compare(const void *pa, const void *pb);
void rs_goals_doors_ai_goals_sort(ai_goal *goals);
void rs_goals_doors_goals_remove_type9(ai_state *s);
void rs_goals_doors_goals_remove_type1(ai_state *s);
void rs_goals_doors_goals_remove_types_3_5(ai_state *s);
int rs_goals_doors_goal_find(ai_state *s, int mask, int type, int a, int b, int c, vector3 *d, int e, int f);
unsigned int rs_goals_doors_ai_goal_type_fields(int type);
int rs_goals_doors_goal_alloc(ai_state *s, int type, int priority, unsigned int flags, int target, vector3 *pos, int layer,
                              int spell);
int rs_goals_doors_goal_add(ai_state *s, int type, int priority, unsigned int flags, int target, vector3 *pos, int layer,
                            int spell, float arg);
bool rs_goals_doors_goal_remove(ai_state *s, int slot);
void rs_goals_doors_goals_clear(ai_state *s);
void rs_goals_doors_process_goals(ai_state *s);
void rs_goals_doors_ai_goals_validate(ai_state *ai);
bool rs_goals_doors_has_goal_without_flag20(ai_state *s);
void rs_goals_doors_goals_mark_keep(ai_state *s);
void rs_goals_doors_goals_remove_unmarked(ai_state *s);
void rs_goals_doors_ai_service_request(ai_service_req *req);
void rs_goals_doors_mp_handle_srv_req(ubyte *data, void *from);
int rs_goals_doors_lobj_index_compare(const void *a, const void *b);
int rs_goals_doors_name_ptr_stricmp_compare(const void *a, const void *b);
door_info *rs_goals_doors_door_from_lobj(lobj *l);
bool rs_goals_doors_door_is_open(door_info *d, float fraction);
bool rs_goals_doors_lobj_door_is_open(lobj *l, float fraction);
bool rs_goals_doors_door_in_use_range(Character *c, lobj *door);
void rs_goals_doors_door_find_floor_point(lobj *l);
bool rs_goals_doors_door_set_open(lobj *l, float close_delay, bool force, bool sound);
void rs_goals_doors_door_set_closed(lobj *l);
bool rs_goals_doors_door_toggle_state(lobj *l, bool force);
bool rs_goals_doors_door_start_move(lobj *l, float close_delay, bool force, bool sound);
void rs_goals_doors_door_update(lobj *l);
int rs_goals_doors_door_find_by_name(const char *name, lobj **out_lobj, door_info **out_door);
bool rs_goals_doors_lobj_is_door(lobj *l);
void rs_goals_doors_door_apply_saved_state(const char *name, bool open);
bool rs_goals_doors_door_is_open_by_name(const char *name, float fraction);
s3d_textured_record *rs_goals_doors_lobj_find_textured_record(int lobj_index);
bool rs_goals_doors_level_marker_find(const char *name, vector3 *pos, matrix *orient);
s3d_vis_set *rs_goals_doors_level_vis_record_find(const char *name);
s3d_named_path *rs_goals_doors_level_trigger_record_find(const char *name);
int rs_goals_doors_lobj_get_layer(int lobj_index);
int rs_goals_doors_get_layer_n(lobj *l, int n);
int rs_goals_doors_pick_layer(lobj *l, const vector3 *pos, int r);
void rs_goals_doors_set_layer_n(lobj *l, int n, int layer);
bool rs_goals_doors_lobj_index_out_of_range(int index);
void rs_goals_doors_lobj_get_bbox(int index, vector3 *mins, vector3 *maxs);
void rs_goals_doors_lobj_get_bounding_sphere(int index, vector3 *centre, float *radius);
int rs_goals_doors_lobj_get_count();
lobj *rs_goals_doors_lobj_from_index(int index);
int rs_goals_doors_lobj_find_by_name(const char *name);
void rs_goals_doors_lobjs_hide_by_prefix(const char *prefix);
void rs_goals_doors_lobjs_show_by_prefix(const char *prefix);

// One counter per function in the order above, then the two events (goals_doors.rs).
#define RS_GD_FUNCS 65
#define RS_GD_COUNTERS 67
extern unsigned long long rs_goals_doors_counters[RS_GD_COUNTERS];
}

#endif
