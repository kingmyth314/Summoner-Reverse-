// engine/rust/path_assets_rust.h - the Rust port, round 12 (src/rust/notes/path_assets.md, 2026-12-20): the module
// path_assets (the path graph loader and the asset files). The reference classes of the member windows, the cpp_*
// references, the Rust exports, the shims the Rust calls, and the x64 layout asserts the Rust mirrors rely on.
// Not original code. Included by the two units with member windows and by modern/rust_path_assets.cpp.
#ifndef ENGINE_RUST_PATH_ASSETS_RUST_H
#define ENGINE_RUST_PATH_ASSETS_RUST_H

#include <stddef.h>
#include "vsdk/vfile/file.h"
#include "vsdk/parse/parse.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/gr/gr_font.h"
#include "summoner/unnamed_cutscene_0x434900.h"

// The member windows' reference classes (no data of their own).
struct cutscene_pa_cpp : cutscene {
    bool cpp_load_files(cutscene_entry *e);
};
struct ca_character_pa_cpp : ca_character {
    int cpp_add_skeleton(const char *filename, const char *name, bool is_state, int unused, bool check_dup, bool root_rotation);
};

#ifndef RUST_PATH_ASSETS_RETIRED
// The C++ references (the units' bodies under the rename windows).
struct char_info;
struct pf_grid;
struct pf_grid_cell;
struct pf_edge;
struct pf_bsp;
struct vim;
int  cpp_charinfo_load_script_anim(char_info *info, const char *name, int path_id);
int  cpp_pathfinding_load_graph(const char *level_name);
void cpp_pf_read_region(File *f, pf_grid *grid);
void cpp_pf_read_typed_refs(File *f, int count, pf_bsp *nodes);
void cpp_pathfinding_free_graph();
void cpp_pf_compute_graph_bounds();
pf_edge *cpp_pf_read_edges(int *count, File *f, int max_edges);
void cpp_pf_read_edge_list(File *f, pf_grid_cell *cell);
void cpp_pathfinding_init();
void cpp_ai_path_pool_init();
void cpp_pf_skip_node_floats(File *f);
void cpp_pathfinding_atexit_free();
bool cpp_cutscene_script_load(const char *name);
void cpp_new_icam_load(void *table, const char *filename);
void cpp_ca_load_preload_index(const char *name);
int  cpp_effects_load_bases();
void cpp_effect_base_read(unsigned int index, int *out_nodes, int *out_table_size, int *out_size, int *out_version);
bool cpp_gr_font_read_file(const char *name, Font *f);
vim *cpp_vim_load(const char *name, int bm_arg);
void cpp_vim_reload_bitmaps(const char *name, vim *mesh);
#endif

// The function list (index = counter slot of src/rust/pathfinding/src/path_assets.rs).
#define PATH_ASSETS_FUNCTIONS \
    X(CHARINFO_LOAD_SCRIPT_ANIM, charinfo_load_script_anim) \
    X(PATHFINDING_LOAD_GRAPH, pathfinding_load_graph) \
    X(PF_READ_REGION, pf_read_region) \
    X(PF_READ_TYPED_REFS, pf_read_typed_refs) \
    X(PATHFINDING_FREE_GRAPH, pathfinding_free_graph) \
    X(PF_COMPUTE_GRAPH_BOUNDS, pf_compute_graph_bounds) \
    X(PF_READ_EDGES, pf_read_edges) \
    X(PF_READ_EDGE_LIST, pf_read_edge_list) \
    X(PATHFINDING_INIT, pathfinding_init) \
    X(AI_PATH_POOL_INIT, ai_path_pool_init) \
    X(PF_SKIP_NODE_FLOATS, pf_skip_node_floats) \
    X(PATHFINDING_ATEXIT_FREE, pathfinding_atexit_free) \
    X(CUTSCENE_LOAD_FILES, cutscene_load_files) \
    X(CUTSCENE_SCRIPT_LOAD, cutscene_script_load) \
    X(NEW_ICAM_LOAD, new_icam_load) \
    X(ADD_SKELETON, add_skeleton) \
    X(CA_LOAD_PRELOAD_INDEX, ca_load_preload_index) \
    X(EFFECTS_LOAD_BASES, effects_load_bases) \
    X(EFFECT_BASE_READ, effect_base_read) \
    X(GR_FONT_READ_FILE, gr_font_read_file) \
    X(VIM_LOAD, vim_load) \
    X(VIM_RELOAD_BITMAPS, vim_reload_bitmaps) \
    X(FACE_UV_ANIM_RELOCATE, face_uv_anim_relocate)
enum {
#define X(E, n) PA_F_##E,
    PATH_ASSETS_FUNCTIONS
#undef X
    PA_F_COUNT,
    PA_EV_OVERFLOW = PA_F_COUNT,
    PA_COUNT
};

extern "C" {
// The Rust (src/rust/pathfinding/src/path_assets.rs).
extern unsigned long long rs_path_assets_counters[PA_COUNT];
extern int rs_path_assets_fault;   // [Debug] RustPathAssetsFault (planted faults of the acceptance runs)
int  rs_path_assets_charinfo_load_script_anim(void *info, const char *name, int path_id);
int  rs_path_assets_pathfinding_load_graph(const char *level_name);
void rs_path_assets_pf_read_region(File *f, void *grid);
void rs_path_assets_pf_read_typed_refs(File *f, int count, void *nodes);
void rs_path_assets_pathfinding_free_graph();
void rs_path_assets_pf_compute_graph_bounds();
void *rs_path_assets_pf_read_edges(int *count, File *f, int max_edges);
void rs_path_assets_pf_read_edge_list(File *f, void *cell);
void rs_path_assets_pathfinding_init();
void rs_path_assets_ai_path_pool_init();
void rs_path_assets_pf_skip_node_floats(File *f);
void rs_path_assets_pathfinding_atexit_free();
bool rs_path_assets_cutscene_load_files(void *cs, void *e);
bool rs_path_assets_cutscene_script_load(const char *name);
void rs_path_assets_new_icam_load(void *table, const char *filename);
int  rs_path_assets_add_skeleton(void *ca, const char *filename, const char *name, bool is_state, int unused, bool check_dup,
                                 bool root_rotation);
void rs_path_assets_ca_load_preload_index(const char *name);
int  rs_path_assets_effects_load_bases();
void rs_path_assets_effect_base_read(unsigned int index, int *out_nodes, int *out_table_size, int *out_size, int *out_version);
bool rs_path_assets_gr_font_read_file(const char *name, Font *f);
void *rs_path_assets_vim_load(const char *name, int bm_arg);
void rs_path_assets_vim_reload_bitmaps(const char *name, void *mesh);
void rs_path_assets_face_uv_anim_relocate(void *c, char *base);

// The public entry of the inline vfx_face_uv_anim::relocate (vsdk/geom/vfx.h): rust_vfx.cpp's shim calls it under
// RUST_PATH_ASSETS (the lead's permission, 2026-12-20).
void path_assets_face_uv_anim_relocate(void *c, char *base);

// effect_mem.cpp's accessors of its statics (the unit, under RUST_PATH_ASSETS).
void path_assets_effects_reset_statics();
void path_assets_effects_string_pool_init();
}

// ---- x64 layouts the Rust mirrors use (path_assets.rs: the structs and the offset constants) ----------------------------
#ifdef _WIN64
#include "engine/ai/pathfinding.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/objects/living_entity.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/os/memory.h"
static_assert(sizeof(File) == 0x118 && sizeof(TextFile) == 0x58 && sizeof(FileReader) == 0x20, "frame objects");
static_assert(sizeof(pf_edge) == 24 && offsetof(pf_edge, flags) == 16 && offsetof(pf_edge, door) == 18 && offsetof(pf_edge, search_id) == 20, "pf_edge");
static_assert(sizeof(pf_wall) == 32 && offsetof(pf_wall, layer_a) == 16 && offsetof(pf_wall, next) == 24, "pf_wall");
static_assert(sizeof(pf_vis_node) == 64 && offsetof(pf_vis_node, flags) == 8 && offsetof(pf_vis_node, num_links) == 12 &&
              offsetof(pf_vis_node, links) == 16 && offsetof(pf_vis_node, edges) == 24, "pf_vis_node");
static_assert(sizeof(pf_cell) == 48 && offsetof(pf_cell, edges) == 8 && offsetof(pf_cell, bounds) == 20 && offsetof(pf_cell, next) == 40, "pf_cell");
static_assert(sizeof(pf_bsp) == 32 && offsetof(pf_bsp, data) == 8 && offsetof(pf_bsp, back) == 24, "pf_bsp");
static_assert(sizeof(pf_grid_cell) == 16 && offsetof(pf_grid_cell, walls) == 8, "pf_grid_cell");
static_assert(sizeof(pf_grid_row) == 16 && offsetof(pf_grid_row, cells) == 8, "pf_grid_row");
static_assert(sizeof(pf_grid) == 56 && offsetof(pf_grid, num_rows) == 32 && offsetof(pf_grid, rows) == 40 && offsetof(pf_grid, _unk28) == 48, "pf_grid");
static_assert(sizeof(pf_graph) == 128 && offsetof(pf_graph, points) == 16 && offsetof(pf_graph, bsp) == 40 &&
              offsetof(pf_graph, cells) == 48 && offsetof(pf_graph, grid) == 56, "pf_graph");
static_assert(sizeof(pf_layer_list) == 16 && sizeof(ai_path) == 48 && offsetof(ai_path, next) == 40, "pf_layer_list, ai_path");
static_assert(sizeof(Mempool) == 32 && offsetof(Mempool, offset) == 12, "Mempool");
static_assert(sizeof(Font) == 144 && offsetof(Font, kern_data) == 72 && offsetof(Font, palette) == 96 && offsetof(Font, bm_bits) == 136, "Font");
static_assert(sizeof(FontCharInfo) == 16 && FONT_FORMAT_PAL8 == -0x10 && FONT_FORMAT_ALPHA4 == 0xF, "FontCharInfo");
static_assert(sizeof(effect_base) == 20 && offsetof(effect_base, data) == 12 && offsetof(effect_base, name) == 16, "effect_base");
static_assert(sizeof(vfx_face_uv_anim) == 72 && sizeof(vfx_channel) == 12, "vfx_face_uv_anim");
static_assert(offsetof(cutscene, path_id) == 8 && offsetof(cutscene, time_offset) == 12 && offsetof(cutscene, end_time) == 16 &&
              offsetof(cutscene, num_sequences) == 24 && offsetof(cutscene, sequences) == 32 && offsetof(cutscene, cur_sequence) == 6032 &&
              offsetof(cutscene, cur_fade_event) == 6034 && sizeof(cutscene_camera_sequence) == 120 &&
              offsetof(cutscene_camera_sequence, end) == 20, "cutscene");
static_assert(offsetof(cutscene_entry, num_cameras) == 32 && offsetof(cutscene_entry, cameras) == 40, "cutscene_entry");
static_assert(offsetof(skeleton, filename) == 8 && offsetof(skeleton, start) == 96, "skeleton");
static_assert(offsetof(ca_character, num_anims) == 72 && offsetof(ca_character, skeletons) == 88 && sizeof(((ca_character *)0)->skeletons[0]) == 8, "ca_character");
static_assert(offsetof(char_info, moves) == 96 && sizeof(((char_info *)0)->moves[0]) == 8 && offsetof(char_info, alt_parent) == 800, "char_info");
static_assert(offsetof(move_info, anim_file) == 8 && offsetof(move_info, anim) == 16 && offsetof(move_info, anim_class) == 20 &&
              offsetof(move_info, category) == 24 && offsetof(move_info, id) == 28 && offsetof(move_info, variant) == 32 &&
              offsetof(move_info, triggers) == 36 && offsetof(move_info, sound) == 64 && offsetof(move_info, next) == 80 &&
              offsetof(move_info, effect) == 96 && offsetof(sound_ref, handle) == 8, "move_info");
static_assert(offsetof(Character, instance) == 808 && offsetof(Character, live_next) == 816 && offsetof(Character, flags) == 832, "Character");
static_assert(offsetof(character_instance, character) == 64 && offsetof(character_instance, times) == 72 &&
              offsetof(character_instance, weights) == 80, "character_instance");
static_assert(sizeof(vim_header) == 0x24, "vim_header");
static_assert(MAX_ARR_NAMES == 32 && ARR_NAME_LEN == 41 && CA_PRELOAD_DATA_SIZE == 0x100000 && CA_MAX_SKELETONS == 100, "limits");
#endif

#endif // ENGINE_RUST_PATH_ASSETS_RUST_H
