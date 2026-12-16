// engine/rust/effect_mem_rust.h - the Rust port, round 5 (docs/future/rust-port.md, src/rust/notes/effect_mem.md,
// 2026-12-15): the effect memory unit (vsdk/effect_mem.cpp) also written in Rust (src/rust/pathfinding/src/effect_mem.rs),
// for the 64-bit player build only. Not original source. Used only with RUST_EFFECT_MEM (tools/link-build.mjs
// --rust / --rust-check, clang x64).
//
// The data stays C++'s: the unit defines every global, the Rust reads and writes them under their C names. Each of
// the 37 ported functions sits in a window of the unit that renames its definition to cpp_<name> (the two members
// through the data-less classes below, the window device of src/rust/notes/README.md); modern/rust_effect_mem.cpp
// defines the public names. effect_base_read and effects_load_bases stay C++ (a File local with a destructor).
#ifndef ENGINE_RUST_EFFECT_MEM_RUST_H
#define ENGINE_RUST_EFFECT_MEM_RUST_H

#include <stddef.h>
#include "vsdk/geom/effect_mem.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/os/memory.h"

// The C++ reference bodies of the two members (the window device: no data of their own).
struct effect_base_em_cpp : effect_base {
    void cpp_relocate(char *base_addr, char *end);
};
struct vfx_node_entry_em_cpp : vfx_node_entry {
    void cpp_relocate(char *base_addr, char *end);
};

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
// The 64-bit numbers effect_mem.rs uses.
static_assert(sizeof(effect_base) == 0x14 && offsetof(effect_base, table_size) == 4 && offsetof(effect_base, data) == 0xc
              && offsetof(effect_base, name) == 0x10 && sizeof(vfx_node_entry) == 8 && offsetof(vfx_node_entry, base) == 4,
              "effect_mem_rust: effect_base");
static_assert(sizeof(Mempool) == 0x20 && offsetof(Mempool, destination) == 0 && offsetof(Mempool, size) == 8
              && offsetof(Mempool, offset) == 12 && offsetof(Mempool, name) == 16, "effect_mem_rust: Mempool");
static_assert(sizeof(vfx_instance) == 0x48 && offsetof(vfx_instance, id_bits) == 0 && offsetof(vfx_instance, category) == 8
              && offsetof(vfx_instance, length) == 0x14 && offsetof(vfx_instance, nodes) == 0x18
              && offsetof(vfx_instance, lights) == 0x1c && offsetof(vfx_instance, emitters) == 0x20
              && offsetof(vfx_instance, rec2c_list) == 0x28 && offsetof(vfx_instance, rec4c_list) == 0x2c
              && offsetof(vfx_instance, pos) == 0x30 && offsetof(vfx_instance, _unk3c) == 0x3c
              && offsetof(vfx_instance, next) == 0x40 && offsetof(vfx_instance, prev) == 0x44, "effect_mem_rust: vfx_instance");
static_assert(sizeof(fx_rec98) == 0x98 && offsetof(fx_rec98, next) == 0x90 && offsetof(fx_rec98, prev) == 0x94
              && sizeof(vfx_light_desc) == 0x30 && offsetof(vfx_light_desc, next) == 0x28 && offsetof(vfx_light_desc, prev) == 0x2c
              && sizeof(fx_rec4c) == 0x4c && offsetof(fx_rec4c, next) == 0x44 && offsetof(fx_rec4c, prev) == 0x48
              && sizeof(fx_rec2c) == 0x2c && offsetof(fx_rec2c, next) == 0x24 && offsetof(fx_rec2c, prev) == 0x28
              && sizeof(fx_rec28) == 0x28 && offsetof(fx_rec28, life) == 0 && offsetof(fx_rec28, next) == 0x20
              && offsetof(fx_rec28, prev) == 0x24 && sizeof(fx_recb0) == 0xb0 && offsetof(fx_recb0, links) == 0
              && offsetof(fx_recb0, particles) == 0x9c && offsetof(fx_recb0, next) == 0xa8 && offsetof(fx_recb0, prev) == 0xac,
              "effect_mem_rust: the record pools");
static_assert(offsetof(vfx_base, num_nodes) == 4 && offsetof(vfx_base, num_lights) == 6 && offsetof(vfx_base, num_emitters) == 8
              && offsetof(vfx_base, num_rec2c) == 0xa && offsetof(vfx_base, num_rec4c) == 0xc && offsetof(vfx_base, flags) == 0x18
              && offsetof(vfx_base, category) == 0x1c && offsetof(vfx_base, emitters) == 0x28
              && offsetof(vfx_base, rec4c_table) == 0x34 && offsetof(vfx_base, pos) == 0x48 && offsetof(vfx_base, _unk54) == 0x54,
              "effect_mem_rust: vfx_base");
static_assert(sizeof(vfx_emitter_desc) == 0xe8 && offsetof(vfx_emitter_desc, links) == 0xc && offsetof(vfx_emitter_desc, frames) == 0x20
              && offsetof(vfx_emitter_desc, rate) == 0x24, "effect_mem_rust: vfx_emitter_desc");
static_assert(MAX_EFFECT_BASES == 192 && MAX_EFFECT_NAMES == 440 && MAX_ARR_NAMES == 32 && ARR_NAME_LEN == 41
              && NUM_STREAM_SLOTS == 8 && NUM_BIG_SLOTS == 6 && STREAM_SLOT_SIZE == 0x3d0c0 && BIG_SLOT_SIZE == 0x7a140
              && EFFECTS_PRELOAD_SIZE == 0x4c4c0 && EFFECT_CAT_LEVEL == 0 && EFFECT_CAT_PRELOAD == 1 && EFFECT_CAT_CUTSCENE == 3
              && EFFECT_CAT_CHARACTER == 5, "effect_mem_rust: constants");
#pragma clang diagnostic pop
#endif

// The C++ bodies (vsdk/effect_mem.cpp under RUST_EFFECT_MEM).
void cpp_cmd_show_effect_mem();
char *cpp_effect_base_alloc_stream_buffer(int index);
int cpp_align_up_64(int value);
void cpp_effect_base_finish_stream(int index);
int cpp_vfx_preload_by_name(const char *name);
int cpp_vfx_find_name(const char *path);
int cpp_rfx_preload(int index);
void cpp_effect_base_release(int index);
int cpp_effect_base_load(int index);
int cpp_effects_alloc_stream_slot(int base);
int cpp_effects_find_stream_slot(int base);
char *cpp_effects_preload_slot_ptr(int slot);
char *cpp_effects_stream_slot_ptr(int slot);
int cpp_effect_base_queue_stream(int index, unsigned int *out_size, unsigned int *out_offset, bool queue, Mempool *pool);
vfx_base *cpp_effect_get_base(int id);
int cpp_effects_get_num_bases();
int cpp_effects_find_base(const char *name);
void cpp_effect_base_set_info(unsigned int index, ushort num_nodes, int table_size, int size, ushort version);
vfx_base *cpp_vfx_preload(const char *name, int *out_index);
int cpp_effects_parse_arr_line(File *f, int *line, char *name, int *category, unsigned int *num, char names[][ARR_NAME_LEN]);
void cpp_effects_reset_level();
void cpp_effects_init_pools();
void cpp_effects_show_memory_usage();
vfx_instance *cpp_vfx_instance_create(vfx_base *base, int a, bool flag);
void cpp_vfx_instance_free(vfx_instance *vi);
int cpp_effects_hash_name(const char *name);
int cpp_effects_load_preload_rfx();
void cpp_effects_release_level_memory();
void cpp_effects_release_range(char *start, int size);
int cpp_effects_stub_ret1();
int cpp_vfx_all_resident(const char **names);
vfx_instance *cpp_vfx_load(const char *name, int a);
bool cpp_effects_base_is_resident(const char *name);
bool cpp_effect_is_cutscene_base(int name_index);
void cpp_effects_release_cutscene_memory();

// The Rust exports (src/rust/pathfinding/src/effect_mem.rs).
#define RS_EFFECT_MEM_FUNCS 37
#define RS_EFFECT_MEM_COUNT 39   // the functions, then two events (the parser's overflows)
extern "C" {
extern unsigned long long rs_effect_mem_counters[RS_EFFECT_MEM_COUNT];
void rs_effect_mem_cmd_show_effect_mem();
char *rs_effect_mem_effect_base_alloc_stream_buffer(int index);
int rs_effect_mem_align_up_64(int value);
void rs_effect_mem_effect_base_finish_stream(int index);
int rs_effect_mem_vfx_preload_by_name(const char *name);
int rs_effect_mem_vfx_find_name(const char *path);
int rs_effect_mem_rfx_preload(int index);
void rs_effect_mem_effect_base_release(int index);
int rs_effect_mem_effect_base_load(int index);
int rs_effect_mem_effects_alloc_stream_slot(int base);
int rs_effect_mem_effects_find_stream_slot(int base);
char *rs_effect_mem_effects_preload_slot_ptr(int slot);
char *rs_effect_mem_effects_stream_slot_ptr(int slot);
int rs_effect_mem_effect_base_queue_stream(int index, unsigned int *out_size, unsigned int *out_offset, bool queue, Mempool *pool);
vfx_base *rs_effect_mem_effect_get_base(int id);
int rs_effect_mem_effects_get_num_bases();
int rs_effect_mem_effects_find_base(const char *name);
void rs_effect_mem_effect_base_set_info(unsigned int index, ushort num_nodes, int table_size, int size, ushort version);
vfx_base *rs_effect_mem_vfx_preload(const char *name, int *out_index);
void rs_effect_mem_effect_base_relocate(effect_base *b, char *base_addr, char *end);
void rs_effect_mem_vfx_node_entry_relocate(vfx_node_entry *e, char *base_addr, char *end);
int rs_effect_mem_effects_parse_arr_line(File *f, int *line, char *name, int *category, unsigned int *num, char *names);
void rs_effect_mem_effects_reset_level();
void rs_effect_mem_effects_init_pools();
void rs_effect_mem_effects_show_memory_usage();
vfx_instance *rs_effect_mem_vfx_instance_create(vfx_base *base, int a, bool flag);
void rs_effect_mem_vfx_instance_free(vfx_instance *vi);
int rs_effect_mem_effects_hash_name(const char *name);
int rs_effect_mem_effects_load_preload_rfx();
void rs_effect_mem_effects_release_level_memory();
void rs_effect_mem_effects_release_range(char *start, int size);
int rs_effect_mem_effects_stub_ret1();
int rs_effect_mem_vfx_all_resident(const char **names);
vfx_instance *rs_effect_mem_vfx_load(const char *name, int a);
bool rs_effect_mem_effects_base_is_resident(const char *name);
bool rs_effect_mem_effect_is_cutscene_base(int name_index);
void rs_effect_mem_effects_release_cutscene_memory();
}

// The unit's pools and heads the check mode's snapshots name (defined in vsdk/effect_mem.cpp; not in effect_mem.h).
extern fx_rec48 fx_rec48_array[48];
extern fx_rec98 fx_rec98_array[384];
extern fx_rec30 fx_rec30_array[32];
extern fx_rec2c fx_rec2c_array[64];
extern fx_rec4c fx_rec4c_array[128];
extern fx_rec28 fx_rec28_array[6000];
extern fx_recb0 fx_recb0_array[128];
extern fx_rec48 *vfx_instance_free_list;
extern fx_rec98 *fx_rec98_free_list;
extern fx_rec30 *fx_rec30_free_list;
extern fx_rec2c *fx_rec2c_free_list;
extern fx_rec4c *fx_rec4c_free_list;
extern fx_rec28 *fx_rec28_list;
extern fx_recb0 *fx_recb0_list;
extern int effects_stream_slot_next;
extern int effects_stream_slot_b_next;
extern int effects_level_mem_mark;
extern bool effects_preload_done;

#endif
