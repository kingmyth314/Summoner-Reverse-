// The Rust port, round 12 (docs/future/rust-port.md, src/rust/notes/path_assets.md, 2026-12-20): the glue of the module
// path_assets (the path graph loader and the asset files: pathfinding_load_graph and its readers, fonts, cameras, effect
// bases, skeletons, cutscene files) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_PATH_ASSETS. Not
// original code.
//
// The data stays C++'s. The frame objects (File, TextFile, FileReader) are helper_a's device (file_objects_*).
//
// --rust (RUST_PATH_ASSETS): the 22 public names (and path_assets_face_uv_anim_relocate, the inline relocate's entry)
// forward to the Rust exports rs_path_assets_<name>; the C++ bodies, renamed cpp_<name> in the units, are linked but not
// called.
//
// --rust-check (RUST_PATH_ASSETS_CHECK as well), outermost calls only (the depth guard; the readers called by the C++
// reference loader reach their cpp_ bodies):
//   - pathfinding_load_graph: loaded twice into the same place. Before the Rust: the globals (snapshot), the level
//     pool's offset, the current pool and the pool bytes from that offset (up to 16 MB) are saved; progress_update is
//     muted for the Rust pass (counted). After the Rust: its pool region and the ai_path pool are copied out, the globals
//     and the pool bytes written back, the offset reset; then the C++ loads into the same addresses, so pointers compare
//     as bytes. Compared: the result, the end offset, the region byte by byte, the globals, the ai_path pool, the count
//     of progress_update calls (the C++'s from progress_update_count; File::open_found's own progress_update(1) runs for
//     real in the Rust pass: its one extra draw is this build's only). The file layer: each side opens, reads and closes
//     its own File (the slot is freed by close, the packfile stream released); the Rust pass's open leaves
//     file_last_path_id / file_last_ext as the C++ pass's open sets them (same file). FileTrace sees two opens here.
//   - ai_path_pool_init, pf_compute_graph_bounds, pathfinding_free_graph, new_icam_load, effect_base_read,
//     ca_load_preload_index, face_uv_anim_relocate: Rust, then C++ over the restored state (snapshot or malloc copies).
//   - gr_font_read_file: as the loader: the arrays are allocated twice; from a pool the offset is reset between the
//     sides (same addresses), from the heap the Rust's blocks are freed after the copy (contents compared).
//   - trace-only: charinfo_load_script_anim, add_skeleton, vim_load, vim_reload_bitmaps (skeletons and meshes in the
//     pools, characters' anims), cutscene::load_files (the camera tracks), cutscene_script_load (it unloads the old
//     script: actors deleted, objects created), effects_load_bases (string pool, effect pools), pathfinding_init
//     (atexit), pathfinding_atexit_free, and the readers when called outermost (only the loader calls them).
// Our own buffers are malloc'd, never new / std (operator new takes from the current pool during a load).
#if defined(RUST_PATH_ASSETS) && !defined(RUST_PATH_ASSETS_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/path_assets.rs has the callbacks

#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "engine/rust/path_assets_rust.h"
#include "engine/ai/pathfinding.h"
#include "engine/ai/ai.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/items.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/console.h"
#include "vsdk/bmpman/bmpman.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "levelscripts/level_scripts.h"
#include "engine/camera/camera_sequence.h"
#define RG_SNAP_BYTES 0x10000
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// helper_a's frame objects (device 1).
extern "C" {
void file_objects_File_ctor(void *p);
void file_objects_File_dtor(void *p);
}

// Declarations the headers do not export (pathfinding.cpp file-locals: their public names are defined below).
void pathfinding_atexit_free();
pf_edge *pf_read_edges(int *count, File *f, int max_edges);
void pf_read_typed_refs(File *f, int count, pf_bsp *nodes);
void pf_compute_graph_bounds();
void pf_read_edge_list(File *f, pf_grid_cell *cell);
void pf_read_region(File *f, pf_grid *grid);
void pf_skip_node_floats(File *f);
void avoid_reset();
void avoid_seglists_clear_refs();
void pf_select_graph(int size, int layer);
void ai_path_free(ai_path *p);
void cutscene_camera_tracks_clear();
void cutscene_script_unload();
void script_parse_navpoint(navpoint *nav, TextFile *tf);
void script_parse_objects(TextFile *tf, bool level);
int effects_parse_arr_line(File *f, int *line, char *name, int *category, unsigned int *num, char names[][ARR_NAME_LEN]);
void effects_init_pools();
move_info *characterinfo_add_move();
bool progress_update(int flags);
extern int progress_update_count;
extern int progress_current, progress_next_time;
extern void (*progress_callback)(int step, int flags);
extern StringPool charinfo_script_anim_pool;
extern StringPool effects_string_pool;
extern StringPool cutscene_script_stringpool;
extern navpoint cutscene_navpoints[];
extern int pf_cur_size, pf_cur_layer;
extern int pf_mem_size;
extern short *pf_word_pool;
extern pf_cell *pf_cell_pool;
extern pf_vis_node *pf_vis_node_pool;
extern pf_vis_node **pf_link_pool;
extern void *pf_pool_9c0;
extern pf_bsp *pf_bsp_pool;
extern pf_grid_row *pf_grid_row_pool;
extern pf_grid_cell *pf_grid_cell_pool;
extern pf_edge **pf_edge_ref_pool;
extern int *pf_dword_pool;
extern ai_path ai_path_nodes[AI_PATH_MAX_NODES];
extern Character living_list;
extern Character *cur_summon;

static const char *const fn_names[PA_F_COUNT] = {
#define X(E, n) #n,
    PATH_ASSETS_FUNCTIONS
#undef X
};
// 1: compared; 0: trace-only (above).
static const unsigned char fn_checked[PA_F_COUNT] = {
    0, 1, 0, 0, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 1, 0, 1, 1, 0, 0, 1,
};
RG_COUNTERS(PA_F_COUNT);
RG_MODULE(M, "path_assets", PA_F_COUNT, fn_names, rs_path_assets_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_PATH_ASSETS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report_extra(char *buf, size_t cap)
{
    snprintf(buf, cap, "; buffers the C++ overruns: %llu", rs_path_assets_counters[PA_EV_OVERFLOW]);
}
static void report(const char *when)
{
    char extra[96];
    report_extra(extra, sizeof extra);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }
void rust_path_assets_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        exp_log("rust path_assets: %s", check ? "check mode (--rust-check)" : "--rust");
        if (rs_path_assets_fault)
            exp_log("rust path_assets: PLANTED FAULT %d ([Debug] RustPathAssetsFault): a test run, not a game", rs_path_assets_fault);
    }
    if (r == 2)
        report("5 s");
}
void rust_path_assets_level_loaded() {}

// [Debug] RustPathAssetsFault: read once, before the first graph or icam load (the ini is read by then).
static void read_fault()
{
    static bool done;
    if (!done) {
        done = true;
        rs_path_assets_fault = exp_ini_int("Debug", "RustPathAssetsFault", 0);
    }
}

// ---- The shims (the Rust's calls out of the module) -----------------------------------------------------------------
#ifdef RUST_PATH_ASSETS_CHECK
static bool progress_muted;          // the Rust pass of the loader's check: progress_update is counted, not run
static int progress_muted_calls;
#endif

extern "C" {
#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int path_assets_File_open(File *f, const char *name, int mode, int path_id) { return f->open(name, mode, path_id); }
int path_assets_File_close(File *f) { return f->close(); }
int path_assets_File_read_int(File *f) { return f->read_int(0, 0); }
unsigned int path_assets_File_read_uint(File *f) { return f->read_uint(0, 0); }
unsigned short path_assets_File_read_uint16(File *f) { return f->read_uint16(0, 0); }
short path_assets_File_read_int16(File *f) { return f->read_int16(0, 0); }
char path_assets_File_read_int8(File *f) { return f->read_int8(0, 0); }
#endif
float path_assets_File_read_float(File *f) { return f->read_float(0, 0); }
#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool path_assets_File_read_bool(File *f, bool def) { return f->read_bool(0, def); }
#endif
int path_assets_File_read(File *f, void *buf, int len) { return f->read(buf, len, 0, 0); }
#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void path_assets_File_set_version(File *f, int v) { f->set_version(v); }
int path_assets_File_seek(File *f, int pos, int origin) { return f->seek(pos, origin); }
bool path_assets_File_eof(File *f) { return f->eof(); }
int path_assets_File_size(File *f, const char *name, int path_id) { return f->size(name, path_id); }
void path_assets_FileReader_attach_memory(FileReader *r, void *buf, int size) { r->attach_memory(buf, size); }
void path_assets_FileReader_attach_file(FileReader *r, File *f) { r->attach_file(f); }
void path_assets_TextFile_Expect(TextFile *tf, const char *s) { tf->Expect(s); }
bool path_assets_TextFile_Accept(TextFile *tf, const char *s) { return tf->Accept(s); }
bool path_assets_TextFile_Peek(TextFile *tf, const char *s) { return tf->Peek(s); }
#endif
void path_assets_TextFile_ParseString(TextFile *tf, char *buf, int max, char open, char close) { tf->ParseString(buf, max, open, close); }
#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float path_assets_TextFile_ParseFloat(TextFile *tf) { return tf->ParseFloat(); }
int path_assets_TextFile_ParseInt(TextFile *tf) { return tf->ParseInt(); }
void path_assets_TextFile_Close(TextFile *tf) { tf->Close(); }
#endif

#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void path_assets_debug_error(const char *file, int line, const char *msg) { DebugError(file, line, msg); }
void *path_assets_operator_new(size_t size) { return ::operator new(size); }
#endif
void *path_assets_operator_new_array(size_t size) { return ::operator new[](size); }
#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void path_assets_set_current_mempool(Mempool *pool) { set_current_mempool(pool); }
int path_assets_timer_get(int scale) { return timer_get(scale); }
void path_assets_file_change_ext(char *out, const char *name, const char *ext) { file_change_ext(out, name, ext); }
void path_assets_file_strip_ext(char *out, const char *name) { file_strip_ext(out, name); }
bool path_assets_progress_update(int flags)
{
#ifdef RUST_PATH_ASSETS_CHECK
    if (progress_muted) {
        // counted as progress_update counts itself (progress_update_count), without drawing
        if (progress_current == 0 && progress_next_time >= 0 && progress_callback != NULL)
            progress_muted_calls++;
        return false;
    }
#endif
    return progress_update(flags);
}
void path_assets_avoid_reset() { avoid_reset(); }
void path_assets_avoid_seglists_clear_refs() { avoid_seglists_clear_refs(); }
void path_assets_pf_select_graph(int size, int layer) { pf_select_graph(size, layer); }
#endif
bool path_assets_vector2_nearly_equal(const vector2 *a, const vector2 *b) { return vector2::nearly_equal(a, b); }
#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void path_assets_ai_path_free(ai_path *p) { ai_path_free(p); }
#endif
void path_assets_atexit_pathfinding() { atexit(pathfinding_atexit_free); }
#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int path_assets_item_type_find(const char *name) { return item_type_find(name); }
int path_assets_charinfo_find_by_name(const char *name) { return charinfo_find_by_name(name); }
void path_assets_cutscene_camera_tracks_clear() { cutscene_camera_tracks_clear(); }
void path_assets_cutscene_read_track(cutscene_camera_sequence *seq, File *f, float start) { seq->read_track(f, start); }
#endif
int path_assets_cutscene_path_id() { return cutscene_path_id; }
#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void path_assets_cutscene_script_unload() { cutscene_script_unload(); }
#endif
navpoint *path_assets_navpoint_at(int i) { return &cutscene_navpoints[i]; }
#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void path_assets_script_parse_navpoint(navpoint *nav, TextFile *tf) { script_parse_navpoint(nav, tf); }
void path_assets_script_parse_objects(TextFile *tf, bool level) { script_parse_objects(tf, level); }
#endif
const char *path_assets_level_filename() { return level_filename; }
#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int path_assets_cutscene_script_stringpool_length() { return cutscene_script_stringpool.GetLength(); }
#endif
skeleton *path_assets_skeleton_new(const char *filename, const char *name, bool is_state, int unused, bool root_rotation)
{
    return new skeleton(filename, name, is_state, unused, root_rotation);
}
#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool path_assets_skeleton_read(skeleton *s, FileReader *r, const char *name, int path_id) { return s->read(r, name, path_id); }
int path_assets_ca_preload_find(const char *name, int *offset, int *size) { return ca_preload_find(name, offset, size); }
#endif
int *path_assets_ca_preload_offsets() { return ca_preload_offsets; }
int *path_assets_ca_preload_sizes() { return ca_preload_sizes; }
#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
vim *path_assets_vim_load_file(FileReader *r, int bm_arg) { return vim_load_file(r, bm_arg); }
void path_assets_vim_read_header(FileReader *r, vim_header *hdr) { vim_read_header(r, hdr); }
int path_assets_vim_read(FileReader *r, vim *mesh, int reload, int bm_arg, vim_header *hdr) { return vim_read(r, mesh, reload, bm_arg, hdr); }
const char *path_assets_effects_add_unique(const char *s) { return effects_string_pool.AddUnique(s); }
void path_assets_effects_init_pools() { effects_init_pools(); }
int path_assets_effects_parse_arr_line(File *f, int *line, char *name, int *category, unsigned int *num, char names[][ARR_NAME_LEN])
{
    return effects_parse_arr_line(f, line, name, category, num, names);
}
ca_character *path_assets_ca_find_character(const char *name) { return ca_find_character(name); }
void path_assets_ca_lock_skeleton_count(ca_character *ca) { ca->lock_skeleton_count(); }
move_info *path_assets_characterinfo_add_move() { return characterinfo_add_move(); }
const char *path_assets_script_anim_pool_add(const char *s) { return charinfo_script_anim_pool.Add(s); }
void path_assets_instance_reset_anims(character_instance *ci, bool clear_weights) { ci->reset_anims(clear_weights); }
void path_assets_update_locomotion_anim(Character *c) { c->update_locomotion_anim(); }
#endif
Character *path_assets_living_list() { return &living_list; }
#ifndef RUST_PATH_ASSETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int path_assets_ca_character_add_skeleton(ca_character *ca, const char *filename, const char *name, bool is_state, int unused,
                                          bool check_dup, bool root_rotation)
{
    return ca->add_skeleton(filename, name, is_state, unused, check_dup, root_rotation);
}
#endif
void path_assets_vfx_channel_relocate(vfx_channel *ch, char *base) { ch->relocate(base); }
}

// ---- The public names ------------------------------------------------------------------------------------------------
#ifdef RUST_PATH_ASSETS_RETIRED
// link-build --retire: no reference bodies; the public names are one-jump forwarders.
#define PA_FWD(f, cpp, rs) return rs
#elif !defined(RUST_PATH_ASSETS_CHECK)
#define PA_FWD(f, cpp, rs) return rs
#else
#define PA_FWD(f, cpp, rs) RG_TRACE_ONLY(&M, f, cpp)
#endif

int charinfo_load_script_anim(char_info *info, const char *name, int path_id)
{
    PA_FWD(PA_F_CHARINFO_LOAD_SCRIPT_ANIM, cpp_charinfo_load_script_anim(info, name, path_id),
           rs_path_assets_charinfo_load_script_anim(info, name, path_id));
}
void pf_read_region(File *f, pf_grid *grid)
{
#ifdef RUST_PATH_ASSETS_CHECK
    RG_NESTED(&M, PA_F_PF_READ_REGION, cpp_pf_read_region(f, grid));
#endif
    PA_FWD(PA_F_PF_READ_REGION, cpp_pf_read_region(f, grid), rs_path_assets_pf_read_region(f, grid));
}
void pf_read_typed_refs(File *f, int count, pf_bsp *nodes)
{
#ifdef RUST_PATH_ASSETS_CHECK
    RG_NESTED(&M, PA_F_PF_READ_TYPED_REFS, cpp_pf_read_typed_refs(f, count, nodes));
#endif
    PA_FWD(PA_F_PF_READ_TYPED_REFS, cpp_pf_read_typed_refs(f, count, nodes), rs_path_assets_pf_read_typed_refs(f, count, nodes));
}
pf_edge *pf_read_edges(int *count, File *f, int max_edges)
{
#ifdef RUST_PATH_ASSETS_CHECK
    RG_NESTED(&M, PA_F_PF_READ_EDGES, cpp_pf_read_edges(count, f, max_edges));
#endif
    PA_FWD(PA_F_PF_READ_EDGES, cpp_pf_read_edges(count, f, max_edges), (pf_edge *)rs_path_assets_pf_read_edges(count, f, max_edges));
}
void pf_read_edge_list(File *f, pf_grid_cell *cell)
{
#ifdef RUST_PATH_ASSETS_CHECK
    RG_NESTED(&M, PA_F_PF_READ_EDGE_LIST, cpp_pf_read_edge_list(f, cell));
#endif
    PA_FWD(PA_F_PF_READ_EDGE_LIST, cpp_pf_read_edge_list(f, cell), rs_path_assets_pf_read_edge_list(f, cell));
}
void pf_skip_node_floats(File *f)
{
#ifdef RUST_PATH_ASSETS_CHECK
    RG_NESTED(&M, PA_F_PF_SKIP_NODE_FLOATS, cpp_pf_skip_node_floats(f));
#endif
    PA_FWD(PA_F_PF_SKIP_NODE_FLOATS, cpp_pf_skip_node_floats(f), rs_path_assets_pf_skip_node_floats(f));
}
void pathfinding_init()
{
    PA_FWD(PA_F_PATHFINDING_INIT, cpp_pathfinding_init(), rs_path_assets_pathfinding_init());
}
void pathfinding_atexit_free()
{
    PA_FWD(PA_F_PATHFINDING_ATEXIT_FREE, cpp_pathfinding_atexit_free(), rs_path_assets_pathfinding_atexit_free());
}
bool cutscene::load_files(cutscene_entry *e)
{
    PA_FWD(PA_F_CUTSCENE_LOAD_FILES, RG_CPP_REF(cutscene_pa_cpp, this)->cpp_load_files(e), rs_path_assets_cutscene_load_files(this, e));
}
bool cutscene_script_load(const char *name)
{
    PA_FWD(PA_F_CUTSCENE_SCRIPT_LOAD, cpp_cutscene_script_load(name), rs_path_assets_cutscene_script_load(name));
}
int ca_character::add_skeleton(const char *filename, const char *name, bool is_state, int unused, bool check_dup, bool root_rotation)
{
    PA_FWD(PA_F_ADD_SKELETON, RG_CPP_REF(ca_character_pa_cpp, this)->cpp_add_skeleton(filename, name, is_state, unused, check_dup, root_rotation),
           rs_path_assets_add_skeleton(this, filename, name, is_state, unused, check_dup, root_rotation));
}
int effects_load_bases()
{
    PA_FWD(PA_F_EFFECTS_LOAD_BASES, cpp_effects_load_bases(), rs_path_assets_effects_load_bases());
}
vim *vim_load(const char *name, int bm_arg)
{
    PA_FWD(PA_F_VIM_LOAD, cpp_vim_load(name, bm_arg), (vim *)rs_path_assets_vim_load(name, bm_arg));
}
void vim_reload_bitmaps(const char *name, vim *mesh)
{
    PA_FWD(PA_F_VIM_RELOAD_BITMAPS, cpp_vim_reload_bitmaps(name, mesh), rs_path_assets_vim_reload_bitmaps(name, mesh));
}

#if !defined(RUST_PATH_ASSETS_CHECK) || defined(RUST_PATH_ASSETS_RETIRED)
int pathfinding_load_graph(const char *level_name) { read_fault(); return rs_path_assets_pathfinding_load_graph(level_name); }
void pathfinding_free_graph() { rs_path_assets_pathfinding_free_graph(); }
void pf_compute_graph_bounds() { rs_path_assets_pf_compute_graph_bounds(); }
void ai_path_pool_init() { rs_path_assets_ai_path_pool_init(); }
void new_icam_load(void *table, const char *filename) { read_fault(); rs_path_assets_new_icam_load(table, filename); }
void ca_load_preload_index(const char *name) { rs_path_assets_ca_load_preload_index(name); }
void effect_base_read(unsigned int index, int *a, int *b, int *c, int *d) { rs_path_assets_effect_base_read(index, a, b, c, d); }
bool gr_font_read_file(const char *name, Font *f) { return rs_path_assets_gr_font_read_file(name, f); }
extern "C" void path_assets_face_uv_anim_relocate(void *c, char *base) { rs_path_assets_face_uv_anim_relocate(c, base); }
#else
// ---- check mode -------------------------------------------------------------------------------------------------------
static rg_snapshot snap;

// Every global the loader (and its callees in this module, pf_select_graph, ai_path_pool_init) writes, but the pools.
static void snap_graph_globals()
{
    RG_SNAP_VAR(&snap, pf_layer_links);
    RG_SNAP_VAR(&snap, ai_path_free_list);
    RG_SNAP_VAR(&snap, ai_path_used);
    RG_SNAP_VAR(&snap, ai_path_peak_used);
    RG_SNAP_VAR(&snap, pf_bounds);
    RG_SNAP_VAR(&snap, pf_mem_size);
    RG_SNAP_VAR(&snap, pf_word_pool);
    RG_SNAP_VAR(&snap, pf_cell_pool);
    RG_SNAP_VAR(&snap, pf_vis_node_pool);
    RG_SNAP_VAR(&snap, pf_link_pool);
    RG_SNAP_VAR(&snap, pf_pool_9c0);
    RG_SNAP_VAR(&snap, pf_bsp_pool);
    RG_SNAP_VAR(&snap, pf_grid_row_pool);
    RG_SNAP_VAR(&snap, pf_grid_cell_pool);
    RG_SNAP_VAR(&snap, pf_edge_ref_pool);
    RG_SNAP_VAR(&snap, pf_dword_pool);
    RG_SNAP_VAR(&snap, pf_cell_pool_remaining);
    RG_SNAP_VAR(&snap, pf_vis_node_pool_remaining);
    RG_SNAP_VAR(&snap, pf_layer_lists);
    RG_SNAP_VAR(&snap, pf_graphs);
    RG_SNAP_VAR(&snap, pf_dword_pool_remaining);
    RG_SNAP_VAR(&snap, pf_cur_graph);
    RG_SNAP_VAR(&snap, pf_cur_size);
    RG_SNAP_VAR(&snap, pf_cur_layer);
    RG_SNAP_VAR(&snap, pf_row_pool_remaining);
    RG_SNAP_VAR(&snap, pf_link_pool_remaining);
    RG_SNAP_VAR(&snap, pf_bsp_pool_remaining);
    RG_SNAP_VAR(&snap, pf_region_pool_remaining);
    RG_SNAP_VAR(&snap, pf_word_pool_remaining);
    RG_SNAP_VAR(&snap, pf_edge_ref_pool_remaining);
    RG_SNAP_VAR(&snap, pf_unused_count_c90);
    RG_SNAP_VAR(&snap, pf_node_count);
    RG_SNAP_VAR(&snap, pf_edge_count);
    RG_SNAP_VAR(&snap, pf_border_edge_count);
    RG_SNAP_VAR(&snap, pf_wall_count);
    RG_SNAP_VAR(&snap, pf_nodes);
    RG_SNAP_VAR(&snap, pf_unk_cac);
    RG_SNAP_VAR(&snap, pf_edges);
    RG_SNAP_VAR(&snap, pf_border_edges);
    RG_SNAP_VAR(&snap, pf_walls);
    rg_snap_add(&snap, "string_buffer", string_buffer, 0x200);
    RG_SNAP_VAR(&snap, level_mempool);
}

#define PA_POOL_CAP (16u << 20)
static unsigned char *pool_pre, *pool_rs, *paths_rs;

static void note_bytes(rg_check *k, const char *what, const unsigned char *a, const unsigned char *b, size_t n)
{
    if (!memcmp(a, b, n))
        return;
    size_t o = 0;
    while (o < n && a[o] == b[o])
        o++;
    size_t d = 0;
    for (size_t i = o; i < n; i++)
        d += a[i] != b[i];
    rg_note(k, " %s +0x%zx rs %02x cpp %02x (%zu bytes differ);", what, o, a[o], b[o], d);
}

int pathfinding_load_graph(const char *level_name)
{
    read_fault();
    RG_NESTED(&M, PA_F_PATHFINDING_LOAD_GRAPH, cpp_pathfinding_load_graph(level_name));
    rg_check k;
    rg_begin(&k, &M, PA_F_PATHFINDING_LOAD_GRAPH);
    if (!pool_pre) {
        pool_pre = (unsigned char *)malloc(PA_POOL_CAP);
        pool_rs = (unsigned char *)malloc(PA_POOL_CAP);
        paths_rs = (unsigned char *)malloc(sizeof(ai_path_nodes));
    }
    Mempool *cur0 = get_current_mempool();
    unsigned int off0 = level_mempool.offset;
    size_t room = level_mempool.size > off0 ? level_mempool.size - off0 : 0;
    size_t saved = room < PA_POOL_CAP ? room : PA_POOL_CAP;
    memcpy(pool_pre, level_mempool.destination + off0, saved);
    rg_snap_clear(&snap);
    snap_graph_globals();
    rg_snap_save(&snap);
    // File::open_found calls progress_update(1) itself (the real one, also in the Rust pass): counted from
    // progress_update_count, which is then put back for the C++ pass.
    int pc_rs0 = progress_update_count;
    progress_muted = true;
    progress_muted_calls = 0;
    int r = rs_path_assets_pathfinding_load_graph(level_name);
    progress_muted = false;
    int progress_rs = progress_muted_calls + (progress_update_count - pc_rs0);
    progress_update_count = pc_rs0;
    unsigned int off_rs = level_mempool.offset;
    size_t used_rs = off_rs - off0;
    size_t cmp_rs = used_rs < saved ? used_rs : saved;
    memcpy(pool_rs, level_mempool.destination + off0, cmp_rs);
    memcpy(paths_rs, ai_path_nodes, sizeof(ai_path_nodes));
    rg_snap_mid(&snap);                                    // the Rust's globals kept, the saved ones written back
    memcpy(level_mempool.destination + off0, pool_pre, saved);
    level_mempool.offset = off0;
    set_current_mempool(cur0);
    int pc0 = progress_update_count;
    M.cpp[PA_F_PATHFINDING_LOAD_GRAPH]++;
    int v = cpp_pathfinding_load_graph(level_name);
    rg_ck_i(&k, "result", r, v);
    rg_ck_i(&k, "pool end offset", off_rs, level_mempool.offset);
    rg_ck_i(&k, "progress_update calls", progress_rs, progress_update_count - pc0);
    if (used_rs > saved)
        rg_note(&k, " graph larger than the %u bytes saved;", PA_POOL_CAP);
    if (level_mempool.offset == off_rs)
        note_bytes(&k, "graph pool region", pool_rs, (const unsigned char *)level_mempool.destination + off0, cmp_rs);
    note_bytes(&k, "ai_path_nodes", paths_rs, (const unsigned char *)ai_path_nodes, sizeof(ai_path_nodes));
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void ai_path_pool_init()
{
    RG_NESTED(&M, PA_F_AI_PATH_POOL_INIT, cpp_ai_path_pool_init());
    rg_check k;
    rg_begin(&k, &M, PA_F_AI_PATH_POOL_INIT);
    if (!paths_rs)
        paths_rs = (unsigned char *)malloc(sizeof(ai_path_nodes));
    unsigned char *pre = (unsigned char *)malloc(sizeof(ai_path_nodes));
    memcpy(pre, ai_path_nodes, sizeof(ai_path_nodes));
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, ai_path_free_list);
    RG_SNAP_VAR(&snap, ai_path_used);
    RG_SNAP_VAR(&snap, ai_path_peak_used);
    rg_snap_save(&snap);
    rs_path_assets_ai_path_pool_init();
    memcpy(paths_rs, ai_path_nodes, sizeof(ai_path_nodes));
    rg_snap_mid(&snap);
    memcpy(ai_path_nodes, pre, sizeof(ai_path_nodes));
    free(pre);
    M.cpp[PA_F_AI_PATH_POOL_INIT]++;
    cpp_ai_path_pool_init();
    note_bytes(&k, "ai_path_nodes", paths_rs, (const unsigned char *)ai_path_nodes, sizeof(ai_path_nodes));
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void pathfinding_free_graph()
{
    RG_NESTED(&M, PA_F_PATHFINDING_FREE_GRAPH, cpp_pathfinding_free_graph());
    rg_check k;
    rg_begin(&k, &M, PA_F_PATHFINDING_FREE_GRAPH);
    rg_snap_clear(&snap);
    snap_graph_globals();
    rg_snap_save(&snap);
    rs_path_assets_pathfinding_free_graph();             // avoid_seglists_clear_refs: idempotent, both sides run it
    rg_snap_mid(&snap);
    M.cpp[PA_F_PATHFINDING_FREE_GRAPH]++;
    cpp_pathfinding_free_graph();
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void pf_compute_graph_bounds()
{
    RG_NESTED(&M, PA_F_PF_COMPUTE_GRAPH_BOUNDS, cpp_pf_compute_graph_bounds());
    rg_check k;
    rg_begin(&k, &M, PA_F_PF_COMPUTE_GRAPH_BOUNDS);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, pf_bounds);
    RG_SNAP_VAR(&snap, pf_cur_graph);
    RG_SNAP_VAR(&snap, pf_cur_size);
    RG_SNAP_VAR(&snap, pf_cur_layer);
    rg_snap_save(&snap);
    rs_path_assets_pf_compute_graph_bounds();
    rg_snap_mid(&snap);
    M.cpp[PA_F_PF_COMPUTE_GRAPH_BOUNDS]++;
    cpp_pf_compute_graph_bounds();
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void new_icam_load(void *table, const char *filename)
{
    read_fault();
    RG_NESTED(&M, PA_F_NEW_ICAM_LOAD, cpp_new_icam_load(table, filename));
    rg_check k;
    rg_begin(&k, &M, PA_F_NEW_ICAM_LOAD);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "new_icam table", table, 0x3628);
    rg_snap_save(&snap);
    rs_path_assets_new_icam_load(table, filename);
    rg_snap_mid(&snap);
    M.cpp[PA_F_NEW_ICAM_LOAD]++;
    cpp_new_icam_load(table, filename);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void effect_base_read(unsigned int index, int *a, int *b, int *c, int *d)
{
    RG_NESTED(&M, PA_F_EFFECT_BASE_READ, cpp_effect_base_read(index, a, b, c, d));
    rg_check k;
    rg_begin(&k, &M, PA_F_EFFECT_BASE_READ);
    rg_snap_clear(&snap);
    if (index < (unsigned int)effects_num_bases)
        rg_snap_add(&snap, "effect_bases[index]", &effect_bases[index], sizeof(effect_base));
    rg_snap_add(&snap, "out_nodes", a, sizeof *a);
    rg_snap_add(&snap, "out_table_size", b, sizeof *b);
    rg_snap_add(&snap, "out_size", c, sizeof *c);
    rg_snap_add(&snap, "out_version", d, sizeof *d);
    rg_snap_save(&snap);
    rs_path_assets_effect_base_read(index, a, b, c, d);
    rg_snap_mid(&snap);
    M.cpp[PA_F_EFFECT_BASE_READ]++;
    cpp_effect_base_read(index, a, b, c, d);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void ca_load_preload_index(const char *name)
{
    RG_NESTED(&M, PA_F_CA_LOAD_PRELOAD_INDEX, cpp_ca_load_preload_index(name));
    rg_check k;
    rg_begin(&k, &M, PA_F_CA_LOAD_PRELOAD_INDEX);
    unsigned char *pre = (unsigned char *)malloc(CA_PRELOAD_DATA_SIZE), *rs = (unsigned char *)malloc(CA_PRELOAD_DATA_SIZE);
    memcpy(pre, ca_preload_data, CA_PRELOAD_DATA_SIZE);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, ca_preload_loaded);
    RG_SNAP_VAR(&snap, ca_preload_count);
    RG_SNAP_VAR(&snap, ca_preload_size);
    RG_SNAP_VAR(&snap, ca_preload_tbl);
    rg_snap_save(&snap);
    rs_path_assets_ca_load_preload_index(name);
    memcpy(rs, ca_preload_data, CA_PRELOAD_DATA_SIZE);
    rg_snap_mid(&snap);
    memcpy(ca_preload_data, pre, CA_PRELOAD_DATA_SIZE);
    M.cpp[PA_F_CA_LOAD_PRELOAD_INDEX]++;
    cpp_ca_load_preload_index(name);
    note_bytes(&k, "ca_preload_data", rs, ca_preload_data, CA_PRELOAD_DATA_SIZE);
    free(pre);
    free(rs);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

// The font's arrays (by the Font's counts; the C++'s sizes).
static void font_arrays(const Font *f, const void *p[4], size_t n[4])
{
    p[0] = f->kern_data; n[0] = f->kern_data ? (size_t)f->num_kern_pairs * 3 : 0;
    p[1] = f->chars; n[1] = f->chars ? (size_t)f->num_chars * sizeof(FontCharInfo) : 0;
    p[2] = f->pixel_data; n[2] = f->pixel_data ? (size_t)f->pixel_data_size : 0;
    p[3] = f->palette; n[3] = (f->format == FONT_FORMAT_PAL8 && f->palette) ? 0x400 : 0;
}

bool gr_font_read_file(const char *name, Font *fo)
{
    RG_NESTED(&M, PA_F_GR_FONT_READ_FILE, cpp_gr_font_read_file(name, fo));
    rg_check k;
    rg_begin(&k, &M, PA_F_GR_FONT_READ_FILE);
    Mempool *pool = get_current_mempool();
    unsigned int off0 = pool ? pool->offset : 0;
    Font pre, rsf;
    memcpy(&pre, fo, sizeof pre);
    bool r = rs_path_assets_gr_font_read_file(name, fo);
    memcpy(&rsf, fo, sizeof rsf);
    const void *rp[4];
    size_t rn[4];
    unsigned char *rcopy[4];
    font_arrays(&rsf, rp, rn);
    // only arrays this call allocated (a failed open leaves the old pointers: not ours to copy or free)
    bool fresh = r;
    for (int i = 0; i < 4; i++) {
        rcopy[i] = NULL;
        if (fresh && rn[i]) {
            rcopy[i] = (unsigned char *)malloc(rn[i]);
            memcpy(rcopy[i], rp[i], rn[i]);
        }
    }
    unsigned int off_rs = pool ? pool->offset : 0;
    if (fresh) {
        if (pool)
            pool->offset = off0;
        else
            for (int i = 0; i < 4; i++)
                if (rp[i] && (i != 3 || rn[3]))
                    ::operator delete((void *)rp[i]);
    }
    memcpy(fo, &pre, sizeof pre);
    M.cpp[PA_F_GR_FONT_READ_FILE]++;
    bool v = cpp_gr_font_read_file(name, fo);
    rg_ck_i(&k, "result", r, v);
    if (pool)
        rg_ck_i(&k, "pool offset", off_rs, pool->offset);
    // the record: pointers compare as bytes from a pool (same addresses), else only for being null or not
    Font a = rsf, b = *fo;
    if (!pool) {
        a.kern_data = (ubyte *)(a.kern_data != NULL); b.kern_data = (ubyte *)(b.kern_data != NULL);
        a.chars = (FontCharInfo *)(a.chars != NULL); b.chars = (FontCharInfo *)(b.chars != NULL);
        a.pixel_data = (ubyte *)(a.pixel_data != NULL); b.pixel_data = (ubyte *)(b.pixel_data != NULL);
        a.palette = (int *)(a.palette != NULL); b.palette = (int *)(b.palette != NULL);
    }
    note_bytes(&k, "Font", (const unsigned char *)&a, (const unsigned char *)&b, sizeof a);
    const void *cp[4];
    size_t cn[4];
    font_arrays(fo, cp, cn);
    static const char *const an[4] = { "kern_data", "chars", "pixel_data", "palette" };
    for (int i = 0; i < 4; i++) {
        if (!fresh)
            continue;
        rg_ck_i(&k, an[i], (long long)rn[i], (long long)cn[i]);
        if (rn[i] && rn[i] == cn[i])
            note_bytes(&k, an[i], rcopy[i], (const unsigned char *)cp[i], rn[i]);
        free(rcopy[i]);
    }
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

extern "C" void path_assets_face_uv_anim_relocate(void *c, char *base)
{
    RG_NESTED(&M, PA_F_FACE_UV_ANIM_RELOCATE, ((vfx_face_uv_anim *)c)->relocate(base));
    rg_check k;
    rg_begin(&k, &M, PA_F_FACE_UV_ANIM_RELOCATE);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "vfx_face_uv_anim", c, sizeof(vfx_face_uv_anim));
    rg_snap_save(&snap);
    rs_path_assets_face_uv_anim_relocate(c, base);
    rg_snap_mid(&snap);
    M.cpp[PA_F_FACE_UV_ANIM_RELOCATE]++;
    ((vfx_face_uv_anim *)c)->relocate(base);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}
#endif // RUST_PATH_ASSETS_CHECK

#endif // RUST_PATH_ASSETS
