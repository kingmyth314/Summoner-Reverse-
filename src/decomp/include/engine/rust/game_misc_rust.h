// engine/rust/game_misc_rust.h - Rust port round 7 (docs/future/rust-port.md, 2026-12-16): the module game_misc, eight
// small game units also written in Rust (src/rust/pathfinding, module game_misc), for the 64-bit player build only:
// game/unnamed_gameseq_0x401000.cpp (the state sequencer and GameTick), _level_complete_0x4b0960 (multiplayer level
// completion and the COM_SEQ packet), _rand_levels_0x4ee840 (seven random-encounter level scripts),
// _containers_0x489730, _handleslots_0x4a3640, _cutscene_script_0x4ed050, _effectstream_0x440400 and
// _lobj_raycast_0x4ae890. Not original source. Used only with RUST_GAME_MISC (tools/link-build.mjs --rust /
// --rust-check, clang x64). Notes: src/rust/notes/game_misc.md.
//
// The rename windows (in the eight units, under RUST_GAME_MISC): every ported function is defined as cpp_<name>, and
// the C++ bodies call their own unit's siblings as cpp_<name>; calls across units go through the public names.
// modern/rust_game_misc.cpp defines the public names: --rust: the Rust export rs_game_misc_<name>; check build: the
// compared functions run both sides (outermost call only), the others the C++ alone (trace-only).
// Left in C++ in every build: cutscene_script_load (File / TextFile locals with destructors) and the handle_slot
// constructor. Not ported (scope ledger): mp_level_find_boss, mp_level_complete_check (multiplayer only),
// cutscene_script_rewind_actors (the script editor only).
//
// The globals stay C++'s. The Rust reaches the units' own and the plain C++ globals by their names (Itanium names are
// not mangled for variables); every C++ function and every member it needs through the extern "C" shims
// game_misc_cb_* of modern/rust_game_misc.cpp. The 64-bit layouts the Rust mirrors are asserted there.
#ifndef ENGINE_RUST_GAME_MISC_RUST_H
#define ENGINE_RUST_GAME_MISC_RUST_H

class vector3;
class container;
class Mempool;
class Character;
struct lobj_ray;
struct lobj_hit;
struct s3d_face;
struct s3d_geometry;
class s3d_geom_block;
struct dialogue_action;
struct move_info;

// ---- The C++ reference bodies (the units under RUST_GAME_MISC), in the Rust counters' order ---------------------------
// gameseq
void cpp_gameseq_init();
void cpp_gameseq_set_state(int state);
int cpp_gameseq_get_state();
int cpp_gameseq_get_prev_state();
int cpp_gameseq_get_next_state();
int cpp_GameTick();
void cpp_GameStateSwap();
// level_complete
void cpp_mp_send_level_complete(int level);
void cpp_mp_handle_level_complete(unsigned char *data, void *from);
void cpp_mp_mark_level_complete(int level);
void cpp_mp_send_difficulty_complete(int difficulty);
void cpp_mp_handle_difficulty_complete(unsigned char *data, void *from);
void cpp_mp_mark_difficulty_complete(int difficulty);
void cpp_mp_send_living_combat(int attacker, int defender, unsigned char variant, move_info *defence, unsigned char hit,
                               unsigned char skill, bool special);
void cpp_mp_handle_combat_sequence(unsigned char *data, void *from);
// rand_levels
void cpp_ls_rand_iceland01_init();
void cpp_ls_rand_grasslandnite01_init();
void cpp_ls_rand_desertnite01_init();
void cpp_ls_rand_orenianite01_init();
void cpp_ls_rand_orenia01_init();
void cpp_ls_rand_grassland01_init();
void cpp_ls_rand_grassland01_action(dialogue_action *action);
void cpp_ls_rand_hillsnite01_init();
// containers
void cpp_containers_reset();
void cpp_containers_free_all();
container *cpp_container_obj_create(const vector3 *pos, float lock);
void cpp_obj_mark_for_delete(void *o);
// handleslots
void cpp_handle_slot_release(int handle);
void cpp_handle_slots_reset_thunk();
void cpp_handle_slots_reset();
// cutscene_script
void cpp_cutscene_script_unload();
void cpp_cutscene_script_entries_frame();
char *cpp_cutscene_script_table();
bool cpp_cutscene_script_is_active();
// effectstream
void cpp_effects_read_all_bases();
void cpp_effect_stream_init();
int cpp_effect_stream_queue_add(const char *name, Mempool *pool, void *target);
int cpp_effect_stream_queue_contains(const char *name);
int cpp_effect_stream_start();
int cpp_effect_stream_next();
int cpp_file_type_from_ext(const char *name);
int cpp_effect_stream_open_current();
void cpp_effect_stream_push_mempool(Mempool *pool);
void cpp_effect_stream_pop_mempool();
int cpp_effect_stream_update();
int cpp_effect_stream_finish_entry();
void cpp_effect_stream_reset();
void cpp_effect_stream_flush();
// lobj_raycast
void cpp_lobj_raycast(int lobj_index, lobj_ray *ray, lobj_hit *hit, bool clear);
void cpp_lobj_ray_test_geometry(s3d_face *face, s3d_geometry *g, int lobj_index, lobj_ray *ray, lobj_hit *hit);
void cpp_lobj_ray_test_faces(s3d_face *face, s3d_geometry *g, int lobj_index, lobj_ray *ray, lobj_hit *hit);
void cpp_lobj_sphere_test_faces(s3d_face *face, s3d_geometry *g, int lobj_index, lobj_ray *ray, lobj_hit *hit);
void cpp_lobj_raycast_bsp(s3d_geom_block *block, void *root, s3d_geometry *g, int lobj_index, lobj_ray *ray,
                          lobj_hit *hit);
void cpp_lobj_raycast_all(lobj_ray *ray, lobj_hit *hit);
void cpp_lighting_sample_stub(int lobj, int face, const float *point, unsigned char *r, unsigned char *g,
                              unsigned char *b);

// ---- The Rust exports (src/rust/pathfinding/src/game_misc.rs and game_misc/*.rs), in the counters' order (C_*) -------
#define RS_GM_FUNCTIONS 55
#define RS_GM_COUNTERS 60
extern "C" {
void rs_game_misc_gameseq_init();
void rs_game_misc_gameseq_set_state(int state);
int rs_game_misc_gameseq_get_state();
int rs_game_misc_gameseq_get_prev_state();
int rs_game_misc_gameseq_get_next_state();
int rs_game_misc_game_tick();
void rs_game_misc_game_state_swap();
void rs_game_misc_mp_send_level_complete(int level);
void rs_game_misc_mp_handle_level_complete(unsigned char *data, void *from);
void rs_game_misc_mp_mark_level_complete(int level);
void rs_game_misc_mp_send_difficulty_complete(int difficulty);
void rs_game_misc_mp_handle_difficulty_complete(unsigned char *data, void *from);
void rs_game_misc_mp_mark_difficulty_complete(int difficulty);
void rs_game_misc_mp_send_living_combat(int attacker, int defender, unsigned char variant, move_info *defence,
                                        unsigned char hit, unsigned char skill, bool special);
void rs_game_misc_mp_handle_combat_sequence(unsigned char *data, void *from);
void rs_game_misc_rand_iceland01_init();
void rs_game_misc_rand_grasslandnite01_init();
void rs_game_misc_rand_desertnite01_init();
void rs_game_misc_rand_orenianite01_init();
void rs_game_misc_rand_orenia01_init();
void rs_game_misc_rand_grassland01_init();
void rs_game_misc_rand_grassland01_action(dialogue_action *action);
void rs_game_misc_rand_hillsnite01_init();
void rs_game_misc_containers_reset();
void rs_game_misc_containers_free_all();
container *rs_game_misc_container_obj_create(const vector3 *pos, float lock);
void rs_game_misc_obj_mark_for_delete(void *o);
void rs_game_misc_handle_slot_release(int handle);
void rs_game_misc_handle_slots_reset_thunk();
void rs_game_misc_handle_slots_reset();
void rs_game_misc_cutscene_script_unload();
void rs_game_misc_cutscene_script_entries_frame();
char *rs_game_misc_cutscene_script_table();
bool rs_game_misc_cutscene_script_is_active();
void rs_game_misc_effects_read_all_bases();
void rs_game_misc_effect_stream_init();
int rs_game_misc_effect_stream_queue_add(const char *name, Mempool *pool, void *target);
int rs_game_misc_effect_stream_queue_contains(const char *name);
int rs_game_misc_effect_stream_start();
int rs_game_misc_effect_stream_next();
int rs_game_misc_file_type_from_ext(const char *name);
int rs_game_misc_effect_stream_open_current();
void rs_game_misc_effect_stream_push_mempool(Mempool *pool);
void rs_game_misc_effect_stream_pop_mempool();
int rs_game_misc_effect_stream_update();
int rs_game_misc_effect_stream_finish_entry();
void rs_game_misc_effect_stream_reset();
void rs_game_misc_effect_stream_flush();
void rs_game_misc_lobj_raycast(int lobj_index, lobj_ray *ray, lobj_hit *hit, bool clear);
void rs_game_misc_lobj_ray_test_geometry(s3d_face *face, s3d_geometry *g, int lobj_index, lobj_ray *ray, lobj_hit *hit);
void rs_game_misc_lobj_ray_test_faces(s3d_face *face, s3d_geometry *g, int lobj_index, lobj_ray *ray, lobj_hit *hit);
void rs_game_misc_lobj_sphere_test_faces(s3d_face *face, s3d_geometry *g, int lobj_index, lobj_ray *ray, lobj_hit *hit);
void rs_game_misc_lobj_raycast_bsp(s3d_geom_block *block, void *root, s3d_geometry *g, int lobj_index, lobj_ray *ray,
                                   lobj_hit *hit);
void rs_game_misc_lobj_raycast_all(lobj_ray *ray, lobj_hit *hit);
void rs_game_misc_lighting_sample_stub(int lobj, int face, const float *point, unsigned char *r, unsigned char *g,
                                       unsigned char *b);
extern unsigned long long rs_game_misc_counters[RS_GM_COUNTERS];
}

// The 64-bit offsets the Rust mirrors use (asserted in modern/rust_game_misc.cpp with offsetof).
#define GM_CONTAINER_SIZE 0x138
#define GM_CONTAINER_TYPE 0x18
#define GM_CONTAINER_POS 0x1c
#define GM_CONTAINER_ORIENT 0x48
#define GM_CONTAINER_OBJ_FLAGS 0x94
#define GM_CONTAINER_BOUND_RADIUS 0x98
#define GM_CONTAINER_NUM_ITEMS 0x128
#define GM_CONTAINER_USER 0x12c
#define GM_CONTAINER_MESH_ITEM_TYPE 0x130
#define GM_CONTAINER_LOCK 0x134
#define GM_OBJ_OBJ_FLAGS 0x94

#endif // ENGINE_RUST_GAME_MISC_RUST_H
