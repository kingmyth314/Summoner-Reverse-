// engine/rust/skeleton_rust.h - the Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/skeleton.md,
// 2026-12-15): the .vim meshes and .mvf skeletons (vsdk/skeleton.cpp) and the base characters (vsdk/character.cpp)
// also written in Rust (src/rust/pathfinding/src/skeleton.rs), for the 64-bit player build only. Not original source.
// Used only with RUST_SKELETON (tools/link-build.mjs --rust / --rust-check, clang x64) and by
// tools/rust-skeleton-difftest.mjs.
//
// With RUST_SKELETON each ported function of the two units (48 of 62: all but the constructors, the destructors and
// the five functions with a File / FileReader local) sits in a window: a member's C++ body becomes a member
// cpp_<name> of the reference classes below (derived from the public class, no data of their own: the window device
// of src/rust/notes/README.md, "Shared helpers"), a free function's becomes cpp_<name>. One exception:
// skeleton::read's window renames only the class (a `#define read` would also rename the `r->read(...)` calls in its
// body), and skeleton_sk_cpp declares a member `read` that hides the public one. The calls inside the bodies keep the
// public names, which modern/rust_skeleton.cpp defines (forwarding to the Rust export rs_skeleton_<name>, or with
// RUST_SKELETON_CHECK running both sides).
//
// The Rust mirrors vim, vim_header, vim_submesh, ca_skin, ca_bone_ext, vim_tag, skeleton, anim_track, the key records,
// ca_character and ca_mesh; the asserts below hold those numbers (64-bit), and skeleton.rs carries the same ones.
#ifndef ENGINE_RUST_SKELETON_RUST_H
#define ENGINE_RUST_SKELETON_RUST_H

#include <stddef.h>
#include "vsdk/ca/skeleton.h"
#include "vsdk/ca/character.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(vim) == 0x68 && offsetof(vim, data) == 4 && offsetof(vim, submeshes) == 8
              && offsetof(vim, num_submeshes) == 0xc && offsetof(vim, textures) == 0x10
              && offsetof(vim, num_textures) == 0x28 && offsetof(vim, flags) == 0x2c
              && offsetof(vim, num_vertices) == 0x30 && offsetof(vim, _unk34) == 0x34 && offsetof(vim, skin) == 0x38
              && offsetof(vim, center) == 0x50 && offsetof(vim, radius) == 0x5c && offsetof(vim, tags) == 0x60
              && offsetof(vim, num_tags) == 0x64, "skeleton_rust: vim");
static_assert(sizeof(vim_header) == 0x24 && offsetof(vim_header, num_submeshes) == 0xc
              && offsetof(vim_header, center) == 0x10 && offsetof(vim_header, radius) == 0x1c
              && offsetof(vim_header, data_size) == 0x20, "skeleton_rust: vim_header");
static_assert(sizeof(vim_submesh) == 0x30 && offsetof(vim_submesh, vertex_extra) == 0x1c
              && offsetof(vim_submesh, size0) == 0x20 && offsetof(vim_submesh, size6) == 0x2c,
              "skeleton_rust: vim_submesh");
static_assert(sizeof(ca_skin) == 0x18 && offsetof(ca_skin, bones) == 4 && offsetof(ca_skin, num_ext) == 0xc
              && offsetof(ca_skin, ext) == 0x10 && offsetof(ca_skin, root_bone) == 0x14 && sizeof(ca_bone) == 0xa0
              && sizeof(ca_bone_ext) == 0x38 && sizeof(vim_tag) == 0x60 && offsetof(vim_tag, orient) == 0x44
              && offsetof(vim_tag, pos) == 0x54, "skeleton_rust: skin / tags");
static_assert(sizeof(skeleton) == 0xd0 && offsetof(skeleton, filename) == 8 && offsetof(skeleton, num_rot_keys) == 0x48
              && offsetof(skeleton, name) == 0x58 && offsetof(skeleton, is_state) == 0x5c
              && offsetof(skeleton, root_rotation) == 0x5d && offsetof(skeleton, start) == 0x60
              && offsetof(skeleton, root_disp) == 0x68 && offsetof(skeleton, root_rot) == 0x74
              && offsetof(skeleton, num_bones) == 0x84 && offsetof(skeleton, bone_weights) == 0x88
              && offsetof(skeleton, tracks) == 0x8c && offsetof(skeleton, num_morph_frames) == 0x90
              && offsetof(skeleton, num_morphs) == 0x94 && offsetof(skeleton, morph_ids) == 0x98
              && offsetof(skeleton, morphs) == 0x9c && offsetof(skeleton, fade_in) == 0xa0
              && offsetof(skeleton, triggers) == 0xa8, "skeleton_rust: skeleton");
static_assert(sizeof(anim_track) == 0x2c && offsetof(anim_track, num_rot_keys) == 2 && offsetof(anim_track, pos_keys) == 8
              && offsetof(anim_track, rot_keys) == 0xc && sizeof(anim_rot_key) == 0x14 && offsetof(anim_rot_key, q) == 4
              && offsetof(anim_rot_key, tangent) == 0xc && offsetof(anim_rot_key, ease_in) == 0xf
              && sizeof(anim_pos_key) == 0x28 && sizeof(anim_vec_key) == 0x10 && sizeof(skeleton_morph) == 0xc
              && offsetof(skeleton_morph, keys) == 4 && offsetof(skeleton_morph, _unk08) == 8 && sizeof(ca_trigger) == 8,
              "skeleton_rust: tracks and keys");
static_assert(sizeof(ca_character) == 0x3a0 && offsetof(ca_character, flags) == 0x44
              && offsetof(ca_character, num_anims) == 0x48 && offsetof(ca_character, saved_num_anims) == 0x4c
              && offsetof(ca_character, _unk050) == 0x50 && offsetof(ca_character, skeletons) == 0x58
              && offsetof(ca_character, mesh) == 0x378 && offsetof(ca_character, lods) == 0x380
              && offsetof(ca_character, _unk1f0) == 0x390 && offsetof(ca_character, pool) == 0x398,
              "skeleton_rust: ca_character");
static_assert(sizeof(ca_mesh) == 0x40 && offsetof(ca_mesh, skin) == 8 && offsetof(ca_mesh, filename) == 0x10
              && offsetof(ca_mesh, vim) == 0x30 && offsetof(ca_mesh, shadow) == 0x38 && sizeof(ca_preload_entry) == 0x48
              && offsetof(ca_preload_header, entries) == 0x10 && sizeof(ca_vertex_weights) == 8,
              "skeleton_rust: ca_mesh / preload");
#pragma clang diagnostic pop
#endif

// The C++ reference bodies of the ported members (the two units under RUST_SKELETON).
struct skeleton_sk_cpp : skeleton {
    vector3 cpp_get_root_velocity();
    quaternion cpp_get_root_rotation(float t);
    bool read(FileReader *r, const char *name, int path_id);   // not renamed (see above)
};
struct ca_vertex_weights_sk_cpp : ca_vertex_weights {
    void cpp_add(ubyte bone, ubyte weight);
    void cpp_clear_b(int a, int b);
};
struct ca_character_sk_cpp : ca_character {
    void cpp_free_skeletons();
    void cpp_free_skeleton(int index);
    void cpp_lock_skeleton_count();
    void cpp_unlock_skeleton_count();
    void cpp_add_skeleton_trigger(int anim, const char *name, float frame);
    void cpp_ensure_skeleton_trigger(int anim, const char *name, float frame);
    void cpp_set_skeleton_trigger_time(int anim, const char *name, float frame);
    bool cpp_load_shadow(const char *name, ca_mesh *m);
    int cpp_find_state_skeleton(const char *name);
    int cpp_find_action_skeleton(const char *name);
    int cpp_find_mesh_tag(const char *name);
    int cpp_report_memory();
    void cpp_reload_mesh(int lod);
    void cpp_replace_texture(int index, const char *file);
    int cpp_get_lod_index();
};
void cpp_ui_stub_ret_543030();
vim *cpp_vim_alloc();
void cpp_vim_free(vim *mesh);
int cpp_vim_write_header(vim *mesh, File *f);
void cpp_vim_read_header(FileReader *r, vim_header *hdr);
int cpp_vim_read(FileReader *r, vim *mesh, int reload, int bm_arg, vim_header *hdr);
vim *cpp_vim_load_file(FileReader *r, int bm_arg);
void cpp_vim_copy_bitmaps(vim *dst, const vim *src);
void cpp_vim_save_bitmaps(const vim *mesh);
void cpp_vim_restore_bitmaps(vim *mesh);
int cpp_vim_find_tag(vim *mesh, const char *name);
void cpp_vim_get_tag_transform(vim *mesh, int index, vector3 *pos, matrix *orient);
int cpp_vim_bitmaps_loaded(vim *mesh);
void cpp_ca_init_globals_2ee4598();
void cpp_ca_close_globals_544a40();
int cpp_skeleton_read_tag_record(FileReader *r, anim_pos_key *key);
int cpp_skeleton_read_tag_records(FileReader *r, anim_pos_key *keys, unsigned int n);
void cpp_ca_init(int pool_size);
void cpp_character_clear(ca_character *c);
void cpp_ca_close();
void cpp_character_unload(ca_character *c);
ca_character *cpp_ca_find_character(const char *name);
ca_character *cpp_character_load(const char *const *names, int num_names, bool keep_loaded, int unused,
                                 Mempool *model_pool, Mempool *char_pool);
ca_character *cpp_character_create_base(const char *const *names, int num_names, Mempool *model_pool,
                                        Mempool *char_pool);
ca_mesh *cpp_ca_preload_alloc_slot();
void cpp_character_release(ca_character *c);
void cpp_character_release_all();
int cpp_ca_preload_find(const char *name, int *offset, int *size);

// The Rust exports (src/rust/pathfinding/src/skeleton.rs). `this` first; a result returned by value comes back through
// an out pointer after it. Order = the counters' order (modern/rust_skeleton.cpp's function table).
#define RS_SKELETON_FN_COUNT 48       // functions; the counters array has RS_SKELETON_EVENTS event slots after them
#define RS_SKELETON_EVENTS 8
#define RS_SKELETON_COUNTERS (RS_SKELETON_FN_COUNT + RS_SKELETON_EVENTS)
extern "C" {
extern unsigned long long rs_skeleton_counters[RS_SKELETON_COUNTERS];
void rs_skeleton_ui_stub_ret_543030();
vim *rs_skeleton_vim_alloc();
void rs_skeleton_vim_free(vim *mesh);
int rs_skeleton_vim_write_header(vim *mesh, File *f);
void rs_skeleton_vim_read_header(FileReader *r, vim_header *hdr);
int rs_skeleton_vim_read(FileReader *r, vim *mesh, int reload, int bm_arg, vim_header *hdr);
vim *rs_skeleton_vim_load_file(FileReader *r, int bm_arg);
void rs_skeleton_vim_copy_bitmaps(vim *dst, const vim *src);
void rs_skeleton_vim_save_bitmaps(const vim *mesh);
void rs_skeleton_vim_restore_bitmaps(vim *mesh);
int rs_skeleton_vim_find_tag(vim *mesh, const char *name);
void rs_skeleton_vim_get_tag_transform(vim *mesh, int index, vector3 *pos, matrix *orient);
int rs_skeleton_vim_bitmaps_loaded(vim *mesh);
void rs_skeleton_get_root_velocity(skeleton *s, vector3 *out);
void rs_skeleton_get_root_rotation(skeleton *s, quaternion *out, float t);
bool rs_skeleton_read(skeleton *s, FileReader *r, const char *name, int path_id);
void rs_skeleton_ca_init_globals();
void rs_skeleton_ca_close_globals();
int rs_skeleton_read_tag_record(FileReader *r, anim_pos_key *key);
int rs_skeleton_read_tag_records(FileReader *r, anim_pos_key *keys, unsigned int n);
void rs_skeleton_vw_add(ca_vertex_weights *w, ubyte bone, ubyte weight);
void rs_skeleton_vw_clear_b(ca_vertex_weights *w, int a, int b);
void rs_skeleton_free_skeletons(ca_character *c);
void rs_skeleton_free_skeleton(ca_character *c, int index);
void rs_skeleton_lock_skeleton_count(ca_character *c);
void rs_skeleton_unlock_skeleton_count(ca_character *c);
void rs_skeleton_add_skeleton_trigger(ca_character *c, int anim, const char *name, float frame);
void rs_skeleton_ensure_skeleton_trigger(ca_character *c, int anim, const char *name, float frame);
void rs_skeleton_set_skeleton_trigger_time(ca_character *c, int anim, const char *name, float frame);
bool rs_skeleton_load_shadow(ca_character *c, const char *name, ca_mesh *m);
int rs_skeleton_find_state_skeleton(ca_character *c, const char *name);
int rs_skeleton_find_action_skeleton(ca_character *c, const char *name);
int rs_skeleton_find_mesh_tag(ca_character *c, const char *name);
int rs_skeleton_report_memory(ca_character *c);
void rs_skeleton_reload_mesh(ca_character *c, int lod);
void rs_skeleton_replace_texture(ca_character *c, int index, const char *file);
int rs_skeleton_get_lod_index(ca_character *c);
void rs_skeleton_ca_init(int pool_size);
void rs_skeleton_character_clear(ca_character *c);
void rs_skeleton_ca_close();
void rs_skeleton_character_unload(ca_character *c);
ca_character *rs_skeleton_ca_find_character(const char *name);
ca_character *rs_skeleton_character_load(const char *const *names, int num_names, bool keep_loaded, int unused,
                                         Mempool *model_pool, Mempool *char_pool);
ca_character *rs_skeleton_character_create_base(const char *const *names, int num_names, Mempool *model_pool,
                                                Mempool *char_pool);
ca_mesh *rs_skeleton_ca_preload_alloc_slot();
void rs_skeleton_character_release(ca_character *c);
void rs_skeleton_character_release_all();
int rs_skeleton_ca_preload_find(const char *name, int *offset, int *size);
}

// The check build's difference count and per-function counters (modern/rust_skeleton.cpp; the difftest reads them).
unsigned long long rust_skeleton_differences();
void rust_skeleton_function_counts(int f, unsigned long long *rust, unsigned long long *cpp, unsigned long long *checks,
                                   unsigned long long *diffs);
const char *rust_skeleton_function_name(int f);

#endif
