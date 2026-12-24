// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module game_misc (gameseq,
// level_complete, rand_levels, containers, handleslots, cutscene_script, effectstream, lobj_raycast) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_GAME_MISC. Not original code.
// Notes: src/rust/notes/game_misc.md.
//
// The public names of the 55 ported functions are defined here (the units' own are cpp_<name> under RUST_GAME_MISC,
// include/engine/rust/game_misc_rust.h). --rust: the Rust export rs_game_misc_<name>. Check build, per function:
// - compared (Rust first, outermost call only: the depth guard), when a snapshot holds everything the function writes:
//   the gameseq getters and setters (the four state variables), the four music-only random-level inits (level_music;
//   music_find_by_name only reads), containers_reset (the pool), obj_mark_for_delete (the flags word),
//   handle_slot_release (the slots; GameTimer::invalidate writes the timer only), the two cutscene getters, the
//   effect streamer's queue_add / queue_contains / next / file_type_from_ext / reset (the queue, its count, the
//   cursor, the state; effects_base_is_resident and file_get_ext only read) and push / pop of the mempool (the
//   current pool through get / set_current_mempool, saved and put back by hand, and the saved pointer), and all seven
//   ray functions (*ray, *hit and the two last-hit globals; the ix tests and vector3::rotated they call write only
//   their outputs and their own function-local temporaries, which each call writes before it reads);
// - trace-only (the C++ alone): GameTick (it runs the state handlers), the multiplayer functions (packets), the level
//   hooks that disable NPCs, build a party or change the save, containers_free_all and container_obj_create (object
//   deinit and linking), handle_slots_reset (it flushes the effect stream), cutscene_script_unload and _entries_frame
//   (actors, items, script entries, the camera) and the effect streamer's file functions (init, read_all_bases,
//   start, open_current, update, finish_entry, flush).
// Differences go to experimental.log ("rust game_misc: <name> differs ..."; the first 10 per function, then every
// 1000th), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
#ifdef RUST_GAME_MISC
#ifndef RUST_GAME_MISC_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/game_misc.rs, the public names tools/retire-aliases/game_misc.txt

#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include "vsdk/os/console.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/vfile/file.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/ix.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/ca/character_instance.h"
#include "engine/s3d/s3d.h"
#include "engine/rendering/levelrender.h"
#include "engine/effects/effect_stream.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "engine/ai/ai.h"
#include "engine/camera/camera.h"
#include "engine/gamesound/gamesound.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/script_internal.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/level_info.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/unnamed_netpackets_0x441820.h"
#include "summoner/multi/unnamed_netsession_0x440b40.h"
#include "summoner/multi/unnamed_level_complete_0x4b0960.h"
#include "engine/rust/game_misc_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// The units' globals the glue touches (no header).
struct game_misc_handle_slot_bytes { unsigned char b[0x38]; };
extern game_misc_handle_slot_bytes handle_slots[8];   // game/unnamed_handleslots_0x4a3640.cpp (its struct is local)

// ---- The layouts and constants the Rust assumes (src/rust/pathfinding/src/game_misc/ffi.rs) -------------------------
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(container) == GM_CONTAINER_SIZE && offsetof(container, type) == GM_CONTAINER_TYPE
              && offsetof(container, pos) == GM_CONTAINER_POS && offsetof(container, orient) == GM_CONTAINER_ORIENT
              && offsetof(container, obj_flags) == GM_CONTAINER_OBJ_FLAGS
              && offsetof(container, bound_radius) == GM_CONTAINER_BOUND_RADIUS
              && offsetof(container, num_items) == GM_CONTAINER_NUM_ITEMS && offsetof(container, user) == GM_CONTAINER_USER
              && offsetof(container, mesh_item_type) == GM_CONTAINER_MESH_ITEM_TYPE
              && offsetof(container, lock) == GM_CONTAINER_LOCK && offsetof(obj, obj_flags) == GM_OBJ_OBJ_FLAGS,
              "game_misc_rust: container");
static_assert(sizeof(matrix) == 0x24 && sizeof(s3d_face) == 0x14 && offsetof(s3d_face, normal) == 8, "game_misc_rust: face");
static_assert(sizeof(s3d_geom_block) == 0x20 && offsetof(s3d_geom_block, _unk04) == 8 && offsetof(s3d_geom_block, _unk08) == 0x10,
              "game_misc_rust: geom block");
static_assert(offsetof(s3d_geometry, vertices) == 0x10 && offsetof(s3d_geometry, faces) == 0x38
              && offsetof(s3d_geometry, block) == 0x58, "game_misc_rust: geometry");
static_assert(sizeof(lobj) == 0x90 && offsetof(lobj, mesh) == 8 && offsetof(lobj, flags) == 0x10 && offsetof(lobj, pos) == 0x28
              && offsetof(lobj, orient) == 0x34, "game_misc_rust: lobj");
static_assert(sizeof(lobj_ray) == 0x4c && offsetof(lobj_ray, _unk18) == 0x18 && offsetof(lobj_ray, flags) == 0x1c
              && offsetof(lobj_ray, require_flags) == 0x20 && offsetof(lobj_ray, stop_t) == 0x28 && offsetof(lobj_ray, face) == 0x2c
              && offsetof(lobj_ray, local_start) == 0x34 && offsetof(lobj_ray, local_dir) == 0x40, "game_misc_rust: lobj_ray");
static_assert(sizeof(lobj_hit) == 0x2c && offsetof(lobj_hit, t) == 4 && offsetof(lobj_hit, normal) == 0x14
              && offsetof(lobj_hit, _unk20) == 0x20 && offsetof(lobj_hit, face) == 0x24 && offsetof(lobj_hit, face_ptr) == 0x28,
              "game_misc_rust: lobj_hit");
static_assert(sizeof(ix_hit) == 0x10 && offsetof(ix_hit, t) == 0xc, "game_misc_rust: ix_hit");
static_assert(sizeof(effect_stream_entry) == 0x40 && offsetof(effect_stream_entry, target) == 0x30
              && offsetof(effect_stream_entry, pool) == 0x38, "game_misc_rust: effect_stream_entry");
static_assert(sizeof(script_action) == 0x20 && sizeof(script_object) == 0x708 && offsetof(script_object, timer) == 0x6d0
              && offsetof(script_object, num_actions) == 0x6d4 && offsetof(script_object, cur_action) == 0x6d8
              && offsetof(script_object, handle) == 0x6dc && offsetof(script_object, suspended) == 0x6e0,
              "game_misc_rust: script_object");
static_assert(sizeof(cutscene_saved_item) == 0x18 && offsetof(cutscene_saved_item, item) == 8
              && offsetof(cutscene_saved_item, slot) == 0x10, "game_misc_rust: cutscene_saved_item");
static_assert(sizeof(navpoint) == 0x30 && offsetof(navpoint, type) == 0x28, "game_misc_rust: navpoint");
static_assert(sizeof(GameStateHandlers) == 0x18 && sizeof(GameTimer) == 4 && sizeof(bool) == 1, "game_misc_rust: misc");
#pragma clang diagnostic pop
static_assert(GF_MULTIPLAYER == 2 && GF_CUTSCENE == 0x20 && NAVPOINT_TYPE_CUTSCENE == 1 && SCRIPT_ACTION_SYNCH == 0x17
              && SCRIPT_ACTION_SYNCH_TELEPORT == 0x18 && MP_NUM_PACKET_TYPES == 66 && MP_NUM_LEVELS == 26
              && MP_DIFFICULTY_BIT == 26 && MP_L_CMPLT == 0x3c && MP_D_CMPLT == 0x3d && MP_COM_SEQ == 0x22
              && MP_HEADER_SIZE == 3 && MP_MAX_PACKET == 0x200 && SKILL_BACKSTAB == 0x12 && SKILL_HEAL == 0x1c
              && SKILL_ICE == 0x21 && SKILL_FIRE == 0x20 && SPECIES_JOSEPH == 0 && AI_STATE_COMBAT == 3
              && PATH_ANY == 9999999 && EFFECT_STREAM_QUEUE_SIZE == 100 && EFFECT_STREAM_NAME_LEN == 40
              && EFFECT_STREAM_BUFFER_SIZE == 0x40000 && MAX_CUTSCENE_SCRIPT_OBJECTS == 32 && MAX_CONTAINERS == 40
              && OBJ_TYPE_CONTAINER == 11 && MAX_CUTSCENE_SAVED_ITEMS == 16, "game_misc_rust: constants");

// ---- The module ----------------------------------------------------------------------------------------------------

// The Rust counters' order (src/rust/pathfinding/src/game_misc.rs, C_*).
static const char *const fn_names[RS_GM_FUNCTIONS] = {
    "gameseq_init", "gameseq_set_state", "gameseq_get_state", "gameseq_get_prev_state", "gameseq_get_next_state",
    "GameTick", "GameStateSwap",
    "mp_send_level_complete", "mp_handle_level_complete", "mp_mark_level_complete", "mp_send_difficulty_complete",
    "mp_handle_difficulty_complete", "mp_mark_difficulty_complete", "mp_send_living_combat", "mp_handle_combat_sequence",
    "iceland01_init", "grasslandnite01_init", "desertnite01_init", "orenianite01_init", "orenia01_init",
    "grassland01_init", "grassland01_action", "hillsnite01_init",
    "containers_reset", "containers_free_all", "container_obj_create", "obj_mark_for_delete",
    "handle_slot_release", "handle_slots_reset_thunk", "handle_slots_reset",
    "cutscene_script_unload", "cutscene_script_entries_frame", "cutscene_script_table", "cutscene_script_is_active",
    "effects_read_all_bases", "effect_stream_init", "effect_stream_queue_add", "effect_stream_queue_contains",
    "effect_stream_start", "effect_stream_next", "file_type_from_ext", "effect_stream_open_current",
    "effect_stream_push_mempool", "effect_stream_pop_mempool", "effect_stream_update", "effect_stream_finish_entry",
    "effect_stream_reset", "effect_stream_flush",
    "lobj_raycast", "lobj_ray_test_geometry", "lobj_ray_test_faces", "lobj_sphere_test_faces", "lobj_raycast_bsp",
    "lobj_raycast_all", "lighting_sample_stub",
};
enum {
    K_GS_INIT, K_GS_SET, K_GS_GET, K_GS_PREV, K_GS_NEXT, K_TICK, K_SWAP,
    K_MP_SEND_L, K_MP_HANDLE_L, K_MP_MARK_L, K_MP_SEND_D, K_MP_HANDLE_D, K_MP_MARK_D, K_MP_SEND_C, K_MP_HANDLE_C,
    K_ICE, K_GRASSNITE, K_DESERTNITE, K_ORENIANITE, K_ORENIA, K_GRASS, K_GRASS_ACTION, K_HILLSNITE,
    K_CT_RESET, K_CT_FREE, K_CT_CREATE, K_MARK_DELETE,
    K_HS_RELEASE, K_HS_THUNK, K_HS_RESET,
    K_CS_UNLOAD, K_CS_FRAME, K_CS_TABLE, K_CS_ACTIVE,
    K_ES_READ_ALL, K_ES_INIT, K_ES_ADD, K_ES_CONTAINS, K_ES_START, K_ES_NEXT, K_ES_TYPE, K_ES_OPEN, K_ES_PUSH, K_ES_POP,
    K_ES_UPDATE, K_ES_FINISH, K_ES_RESET, K_ES_FLUSH,
    K_LR, K_LR_GEOM, K_LR_FACES, K_LR_SPHERE, K_LR_BSP, K_LR_ALL, K_LR_STUB,
    K_COUNT
};
static_assert(K_COUNT == RS_GM_FUNCTIONS, "game_misc: function count");
static const unsigned char fn_checked[RS_GM_FUNCTIONS] = {
    1, 1, 1, 1, 1, 0, 1,              // gameseq (GameTick trace-only)
    0, 0, 0, 0, 0, 0, 0, 0,           // level_complete
    1, 1, 1, 0, 0, 0, 0, 1,           // rand_levels (the music-only inits compared)
    1, 0, 0, 1,                       // containers
    1, 0, 0,                          // handle slots
    0, 0, 1, 1,                       // cutscene scripts
    0, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 0, 1, 0,   // effect streamer
    1, 1, 1, 1, 1, 1, 1,              // rays
};
RG_COUNTERS(RS_GM_FUNCTIONS);
RG_MODULE(M, "game_misc", RS_GM_FUNCTIONS, fn_names, rs_game_misc_counters, fn_checked);

// ---- The shims (the Rust's calls out of the units) ------------------------------------------------------------------

extern "C" {
// GameTick
void game_misc_cb_repro_tick()
{
#ifdef FIXED_BUILD
    exp_repro_tick();
#endif
}
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void game_misc_cb_clear_frame_flag_77c() { ClearFrameFlag5bd77c(); }
void game_misc_cb_clear_frame_flag_504() { ClearFrameFlag5bd504(); }
void game_misc_cb_frame_done() { FrameDone(); }
void game_misc_cb_mouse_update() { mouse_update(); }
void game_misc_cb_mouse_get_pos()
{
#ifdef FIXED_BUILD
    exp_ws_mouse_tick(&game_mouse_x, &game_mouse_y, &game_mouse_z);
#else
    mouse_get_pos(&game_mouse_x, &game_mouse_y, &game_mouse_z);
#endif
}
void game_misc_cb_frame_begin()
{
#ifdef FIXED_BUILD
    exp_frame_begin();
#endif
}
#endif
int game_misc_cb_packet_sent(int t) { return mp_packet_table[t].sent; }
void game_misc_cb_packet_sent_set(int t, int v) { mp_packet_table[t].sent = v; }
void game_misc_cb_multi_do_frame() { multi_do_frame(); }
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int game_misc_cb_effect_stream_update() { return effect_stream_update(); }
#endif
void game_misc_cb_packet_print(int t, int sent) { sprintf(string_buffer, "Packet type %d created %d time(s)\n", t, sent); }
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void game_misc_cb_editor_dialogs_free_closed() { editor_dialogs_free_closed(); }
void game_misc_cb_exp_frame_end()
{
#ifdef FIXED_BUILD
    exp_frame_end();
#endif
}
void game_misc_cb_frame_end() { FrameEnd(); }
#endif
// GameTimer
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void game_misc_cb_timer_invalidate(GameTimer *t) { t->invalidate(); }
bool game_misc_cb_timer_valid(GameTimer *t) { return t->valid(); }
bool game_misc_cb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
#endif
// handle slots
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void game_misc_cb_effect_stream_flush() { effect_stream_flush(); }
#endif
// containers
// Through the vtable, as the 64-bit C++ calls it (Observed in clang's code: `call *(%rax)`; VC6 calls 0x46a920 directly).
void game_misc_cb_container_deinit(container *c) { c->deinit(); }
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float game_misc_cb_frand_range(float lo, float hi) { return frand_range(lo, hi); }
int game_misc_cb_item_type_find(const char *name) { return item_type_find(name); }
void game_misc_cb_obj_link_new(container *c, int type) { c->link_new(type); }
void game_misc_cb_set_from_axis_angle(matrix *m, const vector3 *axis, float angle) { m->set_from_axis_angle(*axis, angle); }
#endif
// cutscene scripts and characters
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void game_misc_cb_character_equip_item(item_info **old1, item_info **old2, Character *c, int slot, item_info *item)
{
    character_equip_item(old1, old2, c, slot, item);
}
item_info *game_misc_cb_character_unequip_slot(Character *c, int slot) { return character_unequip_slot(c, slot, 1); }
void game_misc_cb_item_free(item_info *item) { item_free(item); }
#endif
Character *game_misc_cb_living_sentinel() { return &living_list; }
Character *game_misc_cb_char_live_next(Character *c) { return c->live_next; }
navpoint *game_misc_cb_char_start_navpoint(Character *c) { return (navpoint *)c->start_navpoint; }
int game_misc_cb_char_type(Character *c) { return c->type; }
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void game_misc_cb_char_deinit(Character *c) { c->deinit(); }
#endif
int game_misc_cb_char_cutscene_object(Character *c) { return c->cutscene_object; }
void game_misc_cb_char_set_cutscene_object(Character *c, int v) { c->cutscene_object = v; }
unsigned game_misc_cb_char_flags(Character *c) { return c->flags; }
void game_misc_cb_char_set_flags(Character *c, unsigned v) { c->flags = v; }
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void game_misc_cb_char_ai_reset(Character *c) { c->ai.reset(); }
void game_misc_cb_char_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }
void game_misc_cb_script_entry_advance(script_object *so, Character *c) { script_entry_advance(so, c); }
bool game_misc_cb_script_entry_check_done(script_object *so, Character *c) { return script_entry_check_done(so, c); }
void game_misc_cb_script_entry_jump_to_sequence(script_object *so, Character *c) { script_entry_jump_to_sequence(so, c); }
void game_misc_cb_cutscene_stringpool_reset() { cutscene_script_stringpool.Reset(); }
#endif
void game_misc_cb_camera_target_cur_character()
{
    game_camera.set_target(cur_character);
    game_camera.snap_to_target(1, 1);
}
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *game_misc_cb_living_from_handle(int h) { return living_from_handle(h); }
#endif
bool game_misc_cb_cutscene_sequence_started() { return cutscene_sequence_started; }
// effect streamer
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int game_misc_cb_effects_get_num_bases() { return effects_get_num_bases(); }
void game_misc_cb_effect_base_read(unsigned i, int *a, int *b, int *c, int *d) { effect_base_read(i, a, b, c, d); }
const char *game_misc_cb_file_get_ext(const char *name) { return file_get_ext(name); }
bool game_misc_cb_effects_base_is_resident(const char *name) { return effects_base_is_resident(name); }
int game_misc_cb_file_open(const char *name, int mode, int path) { return effect_stream_file.open(name, mode, path); }
int game_misc_cb_file_size() { return effect_stream_file.size(NULL, PATH_ANY); }
int game_misc_cb_file_seek(int pos, int origin) { return effect_stream_file.seek(pos, origin); }
#endif
int game_misc_cb_file_read(void *buf, int len, int min_ver, int unused) { return effect_stream_file.read(buf, len, min_ver, unused); }
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool game_misc_cb_file_is_open() { return effect_stream_file.is_open(); }
int game_misc_cb_file_close() { return effect_stream_file.close(); }
int game_misc_cb_file_async_status() { return effect_stream_file.get_async_status(); }
int game_misc_cb_effects_find_base(const char *name) { return effects_find_base(name); }
char *game_misc_cb_effect_base_alloc_stream_buffer(int i) { return effect_base_alloc_stream_buffer(i); }
void game_misc_cb_effect_base_finish_stream(int i) { effect_base_finish_stream(i); }
Mempool *game_misc_cb_get_current_mempool() { return get_current_mempool(); }
void game_misc_cb_set_current_mempool(Mempool *p) { set_current_mempool(p); }
#endif
// The .mvf / .vim reads over effect_stream_buffer (the C++'s FileReader local, attached to the buffer).
void game_misc_cb_skeleton_read(void *target, int size)
{
    FileReader reader;
    reader.attach_memory(effect_stream_buffer, size);
    ((skeleton *)target)->read(&reader, NULL, -1);
}
void *game_misc_cb_vim_load(int size)
{
    FileReader reader;
    reader.attach_memory(effect_stream_buffer, size);
    return vim_load_file(&reader, -1);
}
// level objects and the ray tests
lobj *game_misc_cb_lobjs() { return lobjs; }
int game_misc_cb_num_lobjs() { return num_lobjs; }
void game_misc_cb_rotated(const vector3 *v, const matrix *m, vector3 *out) { *out = v->rotated(*m); }
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool game_misc_cb_ix_ray_polygon(ix_hit *out, const vector3 *p, const vector3 *d, const vector3 *q, const vector3 *n)
{
    return ix_ray_polygon(out, p, d, q, n);
}
bool game_misc_cb_ix_point_in_polygon(const vector3 *p, int n, vector3 **verts, vector3 *pl)
{
    return ix_point_in_polygon(p, n, verts, (plane *)pl);
}
bool game_misc_cb_ix_sphere_polygon_plane(vector3 *out, const vector3 *p0, const vector3 *d, float r, const vector3 *n,
                                          const vector3 *pp, float *t, float *span)
{
    return ix_sphere_polygon_plane(out, p0, d, r, n, pp, t, span);
}
bool game_misc_cb_ix_sphere_polygon(vector3 *hit, const vector3 *p0, const vector3 *d, float r, int n, vector3 **verts, float *t)
{
    return ix_sphere_polygon(hit, p0, d, r, n, verts, t);
}
#endif
// level scripts
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int game_misc_cb_music_find_by_name(const char *name) { return music_find_by_name(name); }
#endif
const char *game_misc_cb_level_script_name() { return level_script_name; }
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int game_misc_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
void game_misc_cb_npc_set_disabled(const char *name, bool disabled) { script_npc_set_disabled(name, disabled); }
void game_misc_cb_npc_goto_label(const char *name, int label) { script_npc_goto_label(name, label); }
void game_misc_cb_game_stage_set(int stage) { game_stage_set(stage); }
void game_misc_cb_party_set_level(int level) { party_set_level(level); }
Character *game_misc_cb_party_member_join(const char *name, int level, bool leader, bool place, int idx)
{
    return party_member_join(name, level, leader, place, idx);
}
item_info *game_misc_cb_item_create_by_name(const char *name) { return item_create_by_name(name); }
void game_misc_cb_party_inventory_add_item(item_info *item, int a, int b) { party_inventory_add_item(item, a, b); }
#endif
void game_misc_cb_char_set_skill(Character *c, int skill, int v) { c->skill[skill] = (ubyte)v; }
Character *game_misc_cb_cur_character() { return cur_character; }
int game_misc_cb_char_species(Character *c) { return c->info->species; }
const char *game_misc_cb_action_name(dialogue_action *a) { return a->name; }
// multiplayer
bool game_misc_cb_mp_is_host() { return MP_IS_HOST(); }
bool game_misc_cb_mp_is_client() { return MP_IS_CLIENT(); }
void game_misc_cb_mp_broadcast_packet(ubyte *data, ushort size, bool skip) { mp_broadcast_packet(data, size, skip); }
void game_misc_cb_mp_broadcast_packet_buffered(ubyte *data, ushort size, bool skip)
{
    mp_broadcast_packet_buffered(data, size, skip);
}
void game_misc_cb_multi_send_packet_buffered(ubyte *data, ushort size, bool flush)
{
    multi_send_packet_buffered(data, size, NULL, flush);
}
mp_player *game_misc_cb_mp_player_sentinel() { return &mp_player_list; }
mp_player *game_misc_cb_mp_player_next(mp_player *p) { return p->next; }
unsigned game_misc_cb_mp_player_profile_flags(mp_player *p) { return p->profile_flags; }
void game_misc_cb_mp_player_set_profile_flags(mp_player *p, unsigned v) { p->profile_flags = v; }
int game_misc_cb_move_info_category(move_info *m) { return (char)m->category; }
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *game_misc_cb_mp_obj_from_net_handle(int h) { return (Character *)mp_obj_from_net_handle(h); }
void game_misc_cb_ai_net_attack_target(Character *a, Character *t) { a->ai.net_attack_target(t); }
void game_misc_cb_ai_attack_target_sub10(Character *a, Character *t) { a->ai.attack_target_sub10(t); }
void game_misc_cb_ai_attack_target(Character *a, Character *t) { a->ai.attack_target(t); }
bool game_misc_cb_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }
#endif
int game_misc_cb_ai_target(Character *c) { return c->ai.target; }
int game_misc_cb_char_handle(Character *c) { return c->handle; }
void game_misc_cb_print_resetting(Character *t, Character *a) { printf("resetting %s to attack %s\n", t->name, a->name); }
#ifndef RUST_GAME_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void game_misc_cb_ai_go_idle(Character *c) { c->ai.go_idle(); }
#endif
void game_misc_cb_apply_net_exchange(Character *a, int hit, int variant, int defence, int skill, bool special)
{
    a->combat.apply_net_exchange(hit, variant, defence, skill, special);
}
void game_misc_cb_mp_forward_cur_packet_buffered(void *from) { mp_forward_cur_packet_buffered(from); }
}

// ---- The public names ------------------------------------------------------------------------------------------------

#ifndef RUST_GAME_MISC_CHECK

void gameseq_init() { rs_game_misc_gameseq_init(); }
void gameseq_set_state(int state) { rs_game_misc_gameseq_set_state(state); }
int gameseq_get_state() { return rs_game_misc_gameseq_get_state(); }
int gameseq_get_prev_state() { return rs_game_misc_gameseq_get_prev_state(); }
int gameseq_get_next_state() { return rs_game_misc_gameseq_get_next_state(); }
int GameTick() { return rs_game_misc_game_tick(); }
void GameStateSwap() { rs_game_misc_game_state_swap(); }
void mp_send_level_complete(int level) { rs_game_misc_mp_send_level_complete(level); }
void mp_handle_level_complete(ubyte *data, void *from) { rs_game_misc_mp_handle_level_complete(data, from); }
void mp_mark_level_complete(int level) { rs_game_misc_mp_mark_level_complete(level); }
void mp_send_difficulty_complete(int d) { rs_game_misc_mp_send_difficulty_complete(d); }
void mp_handle_difficulty_complete(ubyte *data, void *from) { rs_game_misc_mp_handle_difficulty_complete(data, from); }
void mp_mark_difficulty_complete(int d) { rs_game_misc_mp_mark_difficulty_complete(d); }
void mp_send_living_combat(int attacker, int defender, ubyte variant, move_info *defence, ubyte hit, ubyte skill, bool special)
{
    rs_game_misc_mp_send_living_combat(attacker, defender, variant, defence, hit, skill, special);
}
void mp_handle_combat_sequence(ubyte *data, void *from) { rs_game_misc_mp_handle_combat_sequence(data, from); }
void ls_rand_iceland01_init() { rs_game_misc_rand_iceland01_init(); }
void ls_rand_grasslandnite01_init() { rs_game_misc_rand_grasslandnite01_init(); }
void ls_rand_desertnite01_init() { rs_game_misc_rand_desertnite01_init(); }
void ls_rand_orenianite01_init() { rs_game_misc_rand_orenianite01_init(); }
void ls_rand_orenia01_init() { rs_game_misc_rand_orenia01_init(); }
void ls_rand_grassland01_init() { rs_game_misc_rand_grassland01_init(); }
void ls_rand_grassland01_action(dialogue_action *action) { rs_game_misc_rand_grassland01_action(action); }
void ls_rand_hillsnite01_init() { rs_game_misc_rand_hillsnite01_init(); }
void containers_reset() { rs_game_misc_containers_reset(); }
void containers_free_all() { rs_game_misc_containers_free_all(); }
container *container_obj_create(const vector3 *pos, float lock) { return rs_game_misc_container_obj_create(pos, lock); }
void obj_mark_for_delete(void *o) { rs_game_misc_obj_mark_for_delete(o); }
void handle_slot_release(int handle) { rs_game_misc_handle_slot_release(handle); }
void handle_slots_reset_thunk() { rs_game_misc_handle_slots_reset_thunk(); }
void handle_slots_reset() { rs_game_misc_handle_slots_reset(); }
void cutscene_script_unload() { rs_game_misc_cutscene_script_unload(); }
void cutscene_script_entries_frame() { rs_game_misc_cutscene_script_entries_frame(); }
char *cutscene_script_table() { return rs_game_misc_cutscene_script_table(); }
bool cutscene_script_is_active() { return rs_game_misc_cutscene_script_is_active(); }
void effects_read_all_bases() { rs_game_misc_effects_read_all_bases(); }
void effect_stream_init() { rs_game_misc_effect_stream_init(); }
int effect_stream_queue_add(const char *name, Mempool *pool, void *target) { return rs_game_misc_effect_stream_queue_add(name, pool, target); }
int effect_stream_queue_contains(const char *name) { return rs_game_misc_effect_stream_queue_contains(name); }
int effect_stream_start() { return rs_game_misc_effect_stream_start(); }
int effect_stream_next() { return rs_game_misc_effect_stream_next(); }
int file_type_from_ext(const char *name) { return rs_game_misc_file_type_from_ext(name); }
int effect_stream_open_current() { return rs_game_misc_effect_stream_open_current(); }
void effect_stream_push_mempool(Mempool *pool) { rs_game_misc_effect_stream_push_mempool(pool); }
void effect_stream_pop_mempool() { rs_game_misc_effect_stream_pop_mempool(); }
int effect_stream_update() { return rs_game_misc_effect_stream_update(); }
int effect_stream_finish_entry() { return rs_game_misc_effect_stream_finish_entry(); }
void effect_stream_reset() { rs_game_misc_effect_stream_reset(); }
void effect_stream_flush() { rs_game_misc_effect_stream_flush(); }
void lobj_raycast(int i, lobj_ray *ray, lobj_hit *hit, bool clear) { rs_game_misc_lobj_raycast(i, ray, hit, clear); }
void lobj_ray_test_geometry(s3d_face *f, s3d_geometry *g, int i, lobj_ray *ray, lobj_hit *hit)
{
    rs_game_misc_lobj_ray_test_geometry(f, g, i, ray, hit);
}
void lobj_ray_test_faces(s3d_face *f, s3d_geometry *g, int i, lobj_ray *ray, lobj_hit *hit)
{
    rs_game_misc_lobj_ray_test_faces(f, g, i, ray, hit);
}
void lobj_sphere_test_faces(s3d_face *f, s3d_geometry *g, int i, lobj_ray *ray, lobj_hit *hit)
{
    rs_game_misc_lobj_sphere_test_faces(f, g, i, ray, hit);
}
void lobj_raycast_bsp(s3d_geom_block *b, void *root, s3d_geometry *g, int i, lobj_ray *ray, lobj_hit *hit)
{
    rs_game_misc_lobj_raycast_bsp(b, root, g, i, ray, hit);
}
void lobj_raycast_all(lobj_ray *ray, lobj_hit *hit) { rs_game_misc_lobj_raycast_all(ray, hit); }
void lighting_sample_stub(int l, int f, const float *p, ubyte *r, ubyte *g, ubyte *b)
{
    rs_game_misc_lighting_sample_stub(l, f, p, r, g, b);
}

#else // RUST_GAME_MISC_CHECK

static rg_snapshot snap;

// One comparison with the snapshot built by `add` (Rust first; the result of each side through `rs` / `cpp`).
#define GM_COMPARE(F, RT, ADD, RS_CALL, CPP_CALL, CK)                                                                    \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP_CALL);                                                                                    \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_clear(&snap);                                                                                          \
        ADD;                                                                                                           \
        rg_snap_save(&snap);                                                                                           \
        RT r = RS_CALL;                                                                                                \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        RT v = CPP_CALL;                                                                                               \
        CK;                                                                                                            \
        rg_snap_compare(&snap, &k, true);                                                                              \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
        return v;                                                                                                      \
    } while (0)
// The same for a void function.
#define GM_COMPARE_V(F, ADD, RS_CALL, CPP_CALL)                                                                          \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP_CALL);                                                                                    \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_clear(&snap);                                                                                          \
        ADD;                                                                                                           \
        rg_snap_save(&snap);                                                                                           \
        RS_CALL;                                                                                                       \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        CPP_CALL;                                                                                                      \
        rg_snap_compare(&snap, &k, true);                                                                              \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
    } while (0)

static void snap_gameseq()
{
    RG_SNAP_VAR(&snap, gameseq_state_cur);
    RG_SNAP_VAR(&snap, gameseq_state_prev);
    RG_SNAP_VAR(&snap, gameseq_state_next);
    RG_SNAP_VAR(&snap, gameseq_state_pending);
}

void gameseq_init() { GM_COMPARE_V(K_GS_INIT, snap_gameseq(), rs_game_misc_gameseq_init(), cpp_gameseq_init()); }
void gameseq_set_state(int s) { GM_COMPARE_V(K_GS_SET, snap_gameseq(), rs_game_misc_gameseq_set_state(s), cpp_gameseq_set_state(s)); }
int gameseq_get_state()
{
    GM_COMPARE(K_GS_GET, int, (void)0, rs_game_misc_gameseq_get_state(), cpp_gameseq_get_state(), rg_ck_i(&k, "result", r, v));
}
int gameseq_get_prev_state()
{
    GM_COMPARE(K_GS_PREV, int, (void)0, rs_game_misc_gameseq_get_prev_state(), cpp_gameseq_get_prev_state(),
               rg_ck_i(&k, "result", r, v));
}
int gameseq_get_next_state()
{
    GM_COMPARE(K_GS_NEXT, int, (void)0, rs_game_misc_gameseq_get_next_state(), cpp_gameseq_get_next_state(),
               rg_ck_i(&k, "result", r, v));
}
int GameTick() { RG_TRACE_ONLY(&M, K_TICK, cpp_GameTick()); }
void GameStateSwap() { GM_COMPARE_V(K_SWAP, snap_gameseq(), rs_game_misc_game_state_swap(), cpp_GameStateSwap()); }

void mp_send_level_complete(int level) { RG_TRACE_ONLY(&M, K_MP_SEND_L, cpp_mp_send_level_complete(level)); }
void mp_handle_level_complete(ubyte *data, void *from) { RG_TRACE_ONLY(&M, K_MP_HANDLE_L, cpp_mp_handle_level_complete(data, from)); }
void mp_mark_level_complete(int level) { RG_TRACE_ONLY(&M, K_MP_MARK_L, cpp_mp_mark_level_complete(level)); }
void mp_send_difficulty_complete(int d) { RG_TRACE_ONLY(&M, K_MP_SEND_D, cpp_mp_send_difficulty_complete(d)); }
void mp_handle_difficulty_complete(ubyte *data, void *from)
{
    RG_TRACE_ONLY(&M, K_MP_HANDLE_D, cpp_mp_handle_difficulty_complete(data, from));
}
void mp_mark_difficulty_complete(int d) { RG_TRACE_ONLY(&M, K_MP_MARK_D, cpp_mp_mark_difficulty_complete(d)); }
void mp_send_living_combat(int attacker, int defender, ubyte variant, move_info *defence, ubyte hit, ubyte skill, bool special)
{
    RG_TRACE_ONLY(&M, K_MP_SEND_C, cpp_mp_send_living_combat(attacker, defender, variant, defence, hit, skill, special));
}
void mp_handle_combat_sequence(ubyte *data, void *from) { RG_TRACE_ONLY(&M, K_MP_HANDLE_C, cpp_mp_handle_combat_sequence(data, from)); }

void ls_rand_iceland01_init()
{
    GM_COMPARE_V(K_ICE, RG_SNAP_VAR(&snap, level_music), rs_game_misc_rand_iceland01_init(), cpp_ls_rand_iceland01_init());
}
void ls_rand_grasslandnite01_init()
{
    GM_COMPARE_V(K_GRASSNITE, RG_SNAP_VAR(&snap, level_music), rs_game_misc_rand_grasslandnite01_init(),
                 cpp_ls_rand_grasslandnite01_init());
}
void ls_rand_desertnite01_init()
{
    GM_COMPARE_V(K_DESERTNITE, RG_SNAP_VAR(&snap, level_music), rs_game_misc_rand_desertnite01_init(),
                 cpp_ls_rand_desertnite01_init());
}
void ls_rand_orenianite01_init() { RG_TRACE_ONLY(&M, K_ORENIANITE, cpp_ls_rand_orenianite01_init()); }
void ls_rand_orenia01_init() { RG_TRACE_ONLY(&M, K_ORENIA, cpp_ls_rand_orenia01_init()); }
void ls_rand_grassland01_init() { RG_TRACE_ONLY(&M, K_GRASS, cpp_ls_rand_grassland01_init()); }
void ls_rand_grassland01_action(dialogue_action *action) { RG_TRACE_ONLY(&M, K_GRASS_ACTION, cpp_ls_rand_grassland01_action(action)); }
void ls_rand_hillsnite01_init()
{
    GM_COMPARE_V(K_HILLSNITE, RG_SNAP_VAR(&snap, level_music), rs_game_misc_rand_hillsnite01_init(),
                 cpp_ls_rand_hillsnite01_init());
}

void containers_reset()
{
    GM_COMPARE_V(K_CT_RESET, rg_snap_add(&snap, "containers", containers, sizeof containers), rs_game_misc_containers_reset(),
                 cpp_containers_reset());
}
void containers_free_all() { RG_TRACE_ONLY(&M, K_CT_FREE, cpp_containers_free_all()); }
container *container_obj_create(const vector3 *pos, float lock) { RG_TRACE_ONLY(&M, K_CT_CREATE, cpp_container_obj_create(pos, lock)); }
void obj_mark_for_delete(void *o)
{
    GM_COMPARE_V(K_MARK_DELETE, rg_snap_add(&snap, "obj_flags", &((obj *)o)->obj_flags, 4), rs_game_misc_obj_mark_for_delete(o),
                 cpp_obj_mark_for_delete(o));
}

void handle_slot_release(int handle)
{
    GM_COMPARE_V(K_HS_RELEASE, rg_snap_add(&snap, "handle_slots", handle_slots, sizeof handle_slots),
                 rs_game_misc_handle_slot_release(handle), cpp_handle_slot_release(handle));
}
void handle_slots_reset_thunk() { RG_TRACE_ONLY(&M, K_HS_THUNK, cpp_handle_slots_reset_thunk()); }
void handle_slots_reset() { RG_TRACE_ONLY(&M, K_HS_RESET, cpp_handle_slots_reset()); }

void cutscene_script_unload() { RG_TRACE_ONLY(&M, K_CS_UNLOAD, cpp_cutscene_script_unload()); }
void cutscene_script_entries_frame() { RG_TRACE_ONLY(&M, K_CS_FRAME, cpp_cutscene_script_entries_frame()); }
char *cutscene_script_table()
{
    GM_COMPARE(K_CS_TABLE, char *, (void)0, rs_game_misc_cutscene_script_table(), cpp_cutscene_script_table(),
               rg_ck_p(&k, "result", r, v));
}
bool cutscene_script_is_active()
{
    GM_COMPARE(K_CS_ACTIVE, bool, (void)0, rs_game_misc_cutscene_script_is_active(), cpp_cutscene_script_is_active(),
               rg_ck_i(&k, "result", r, v));
}

static void snap_queue()
{
    rg_snap_add(&snap, "effect_stream_queue", effect_stream_queue, sizeof effect_stream_queue);
    RG_SNAP_VAR(&snap, effect_stream_queue_count);
    RG_SNAP_VAR(&snap, effect_stream_state);
    RG_SNAP_VAR(&snap, effect_stream_cur);
}
void effects_read_all_bases() { RG_TRACE_ONLY(&M, K_ES_READ_ALL, cpp_effects_read_all_bases()); }
void effect_stream_init() { RG_TRACE_ONLY(&M, K_ES_INIT, cpp_effect_stream_init()); }
int effect_stream_queue_add(const char *name, Mempool *pool, void *target)
{
    GM_COMPARE(K_ES_ADD, int, snap_queue(), rs_game_misc_effect_stream_queue_add(name, pool, target),
               cpp_effect_stream_queue_add(name, pool, target), rg_ck_i(&k, "result", r, v));
}
int effect_stream_queue_contains(const char *name)
{
    GM_COMPARE(K_ES_CONTAINS, int, (void)0, rs_game_misc_effect_stream_queue_contains(name), cpp_effect_stream_queue_contains(name),
               rg_ck_i(&k, "result", r, v));
}
int effect_stream_start() { RG_TRACE_ONLY(&M, K_ES_START, cpp_effect_stream_start()); }
int effect_stream_next()
{
    GM_COMPARE(K_ES_NEXT, int, snap_queue(), rs_game_misc_effect_stream_next(), cpp_effect_stream_next(), rg_ck_i(&k, "result", r, v));
}
int file_type_from_ext(const char *name)
{
    GM_COMPARE(K_ES_TYPE, int, (void)0, rs_game_misc_file_type_from_ext(name), cpp_file_type_from_ext(name),
               rg_ck_i(&k, "result", r, v));
}
int effect_stream_open_current() { RG_TRACE_ONLY(&M, K_ES_OPEN, cpp_effect_stream_open_current()); }
// push / pop: the current mempool is the memory unit's (get / set_current_mempool), saved and put back by hand.
static void check_mempool(int f, void (*rs)(Mempool *), void (*cpp)(Mempool *), void (*rs0)(), void (*cpp0)(), Mempool *pool)
{
    if (rg_nested(&M, f)) {
        cpp ? cpp(pool) : cpp0();
        return;
    }
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, effect_stream_saved_mempool);
    rg_snap_save(&snap);
    Mempool *cur0 = get_current_mempool();
    rs ? rs(pool) : rs0();
    Mempool *cur_rs = get_current_mempool();
    rg_snap_mid(&snap);
    set_current_mempool(cur0);
    M.cpp[f]++;
    cpp ? cpp(pool) : cpp0();
    rg_ck_p(&k, "current mempool", cur_rs, get_current_mempool());
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}
void effect_stream_push_mempool(Mempool *pool)
{
    check_mempool(K_ES_PUSH, rs_game_misc_effect_stream_push_mempool, cpp_effect_stream_push_mempool, NULL, NULL, pool);
}
void effect_stream_pop_mempool()
{
    check_mempool(K_ES_POP, NULL, NULL, rs_game_misc_effect_stream_pop_mempool, cpp_effect_stream_pop_mempool, NULL);
}
int effect_stream_update() { RG_TRACE_ONLY(&M, K_ES_UPDATE, cpp_effect_stream_update()); }
int effect_stream_finish_entry() { RG_TRACE_ONLY(&M, K_ES_FINISH, cpp_effect_stream_finish_entry()); }
void effect_stream_reset() { GM_COMPARE_V(K_ES_RESET, snap_queue(), rs_game_misc_effect_stream_reset(), cpp_effect_stream_reset()); }
void effect_stream_flush() { RG_TRACE_ONLY(&M, K_ES_FLUSH, cpp_effect_stream_flush()); }

// The rays: *ray (local_start / local_dir), *hit and the two last-hit globals.
static void snap_ray(lobj_ray *ray, lobj_hit *hit)
{
    rg_snap_add(&snap, "ray", ray, sizeof *ray);
    rg_snap_add(&snap, "hit", hit, sizeof *hit);
    RG_SNAP_VAR(&snap, lobj_last_hit_face);
    RG_SNAP_VAR(&snap, lobj_last_hit_index);
}
void lobj_raycast(int i, lobj_ray *ray, lobj_hit *hit, bool clear)
{
    GM_COMPARE_V(K_LR, snap_ray(ray, hit), rs_game_misc_lobj_raycast(i, ray, hit, clear), cpp_lobj_raycast(i, ray, hit, clear));
}
void lobj_ray_test_geometry(s3d_face *f, s3d_geometry *g, int i, lobj_ray *ray, lobj_hit *hit)
{
    GM_COMPARE_V(K_LR_GEOM, snap_ray(ray, hit), rs_game_misc_lobj_ray_test_geometry(f, g, i, ray, hit),
                 cpp_lobj_ray_test_geometry(f, g, i, ray, hit));
}
void lobj_ray_test_faces(s3d_face *f, s3d_geometry *g, int i, lobj_ray *ray, lobj_hit *hit)
{
    GM_COMPARE_V(K_LR_FACES, snap_ray(ray, hit), rs_game_misc_lobj_ray_test_faces(f, g, i, ray, hit),
                 cpp_lobj_ray_test_faces(f, g, i, ray, hit));
}
void lobj_sphere_test_faces(s3d_face *f, s3d_geometry *g, int i, lobj_ray *ray, lobj_hit *hit)
{
    GM_COMPARE_V(K_LR_SPHERE, snap_ray(ray, hit), rs_game_misc_lobj_sphere_test_faces(f, g, i, ray, hit),
                 cpp_lobj_sphere_test_faces(f, g, i, ray, hit));
}
void lobj_raycast_bsp(s3d_geom_block *b, void *root, s3d_geometry *g, int i, lobj_ray *ray, lobj_hit *hit)
{
    GM_COMPARE_V(K_LR_BSP, snap_ray(ray, hit), rs_game_misc_lobj_raycast_bsp(b, root, g, i, ray, hit),
                 cpp_lobj_raycast_bsp(b, root, g, i, ray, hit));
}
void lobj_raycast_all(lobj_ray *ray, lobj_hit *hit)
{
    GM_COMPARE_V(K_LR_ALL, snap_ray(ray, hit), rs_game_misc_lobj_raycast_all(ray, hit), cpp_lobj_raycast_all(ray, hit));
}
void lighting_sample_stub(int l, int f, const float *p, ubyte *r, ubyte *g, ubyte *b)
{
    GM_COMPARE_V(K_LR_STUB, (rg_snap_add(&snap, "r", r, 1), rg_snap_add(&snap, "g", g, 1), rg_snap_add(&snap, "b", b, 1)),
                 rs_game_misc_lighting_sample_stub(l, f, p, r, g, b), cpp_lighting_sample_stub(l, f, p, r, g, b));
}

// For tools/rust-game_misc-difftest.mjs: the totals of the comparisons, and per function.
extern "C" void rs_game_misc_check_function(int f, unsigned long long *checks, unsigned long long *diffs)
{
    *checks = fn_checks[f];
    *diffs = fn_diffs[f];
}

#endif // RUST_GAME_MISC_CHECK

// ---- The counters' report (both modes; engine/rust/rust_glue.h) ------------------------------------------------------

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_GAME_MISC_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static void rust_game_misc_report(const char *when)
{
    const unsigned long long *ev = rs_game_misc_counters + RS_GM_FUNCTIONS;
    char extra[260];
    snprintf(extra, sizeof extra, "; events: BSP stack full %llu, .mvf/.vim entries %llu, container create NULL %llu, "
             "GameTick multiplayer %llu, cutscene object freed %llu", ev[0], ev[1], ev[2], ev[3], ev[4]);
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void rust_game_misc_atexit() { rust_game_misc_report("at exit"); }

void rust_game_misc_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_game_misc_atexit)) {
    case 1:
        exp_log(check_build ? "rust game_misc: check mode (--rust-check): 29 functions (the gameseq getters and setters, the "
                              "rays, the effect queue, the music-only level inits, ...) run the C++ and the Rust and compare; "
                              "the other 26 run the C++ only"
                            : "rust game_misc: --rust: gameseq, GameTick, the rays, the effect streamer, the cutscene driver, "
                              "the containers, the handle slots, seven random-level scripts and the multiplayer level "
                              "packets (55 functions) run in Rust");
        break;
    case 2:
        rust_game_misc_report("5 s");
        break;
    }
}
#else
void rust_game_misc_frame() {}
#endif // FIXED_BUILD

void rust_game_misc_level_loaded() {}

#endif // RUST_GAME_MISC_RETIRED
#endif // RUST_GAME_MISC
