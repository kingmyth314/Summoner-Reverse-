// The Rust port, round 5 (docs/future/rust-port.md, src/rust/notes/effect_mem.md, 2026-12-15): the glue of the module
// effect_mem (vsdk/effect_mem.cpp, the engine's effect memory) for tools/link-build.mjs --rust / --rust-check. Empty
// without RUST_EFFECT_MEM. Not original code.
//
// The data stays C++'s (the unit defines it; effect_mem.rs reads and writes it under the C names).
//
// --rust (RUST_EFFECT_MEM): each of the 37 public names forwards to the Rust export rs_effect_mem_<name>; the C++
// bodies, renamed cpp_<name> in the unit, are linked but not called. effect_base_read and effects_load_bases stay
// C++ (a File local with a destructor) and call the public names.
//
// --rust-check (RUST_EFFECT_MEM_CHECK as well): the Rust, then the C++ over the state restored from a snapshot; the
// C++ result is returned. Decided per call, before either side runs, by a read-only test of the state:
//   - always compared (they write nothing, or only what the snapshot holds): align_up_64, vfx_find_name,
//     effects_find_base, effects_get_num_bases, the two slot pointers, effects_hash_name, effects_base_is_resident,
//     effect_is_cutscene_base, vfx_all_resident, effects_stub_ret1, effects_show_memory_usage, cmd_show_effect_mem,
//     effect_base_set_info (effect_bases), effects_init_pools (the seven pools and their heads, about 340 KB);
//   - compared unless they would load or stream an effect file (effect_stream_*, effect_base_read, the bitmaps):
//     effect_base_release and the functions that release through it (effects_release_range,
//     effects_release_level_memory, effects_release_cutscene_memory, effects_reset_level, the two stream slot
//     allocators) unless a release would drop effects_preload_count to 0 (the cutscene cascade reloads the saved
//     stream bases); effect_get_base, vfx_preload, vfx_preload_by_name, rfx_preload, effect_base_load,
//     effects_load_preload_rfx when the base is already resident (or nothing would be loaded);
//     effect_base_queue_stream unless it queues; effect_base_alloc_stream_buffer unless it allocates (new[]);
//     effect_base_finish_stream unless it relocates. The other calls run the C++ alone (counted as C++ calls, not
//     compared);
//   - trace-only: vfx_instance_create / vfx_instance_free / vfx_load (the vfx unit's init_nodes / release_nodes, the
//     light system, the bitmaps, the level mempool), effects_parse_arr_line (the File and strtok's state), and the two
//     relocate members (they rewrite loaded effect data in place).
// effect_get_base's one write outside the snapshot, the returned node's category, is the same value on both sides
// (the base record's category, written before returning that node): the returned pointers and the category after
// each side are compared instead. Only the outermost call compares (the depth guard); no compared call reaches
// another module (all its callees are in this unit).
#if defined(RUST_EFFECT_MEM) && !defined(RUST_EFFECT_MEM_RETIRED)

#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "engine/rust/effect_mem_rust.h"
#include "engine/effects/effect_stream.h"
#include "vsdk/os/debug.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/memory.h"
// The seven pools fit one snapshot (effects_init_pools, effects_reset_level).
#define RG_SNAP_BYTES 0x58000
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_CMD_SHOW, F_ALLOC_STREAM_BUFFER, F_ALIGN_UP_64, F_FINISH_STREAM, F_PRELOAD_BY_NAME, F_FIND_NAME, F_RFX_PRELOAD,
    F_RELEASE, F_LOAD, F_ALLOC_SLOT, F_FIND_SLOT, F_PRELOAD_SLOT_PTR, F_STREAM_SLOT_PTR, F_QUEUE_STREAM, F_GET_BASE,
    F_GET_NUM_BASES, F_FIND_BASE, F_SET_INFO, F_VFX_PRELOAD, F_BASE_RELOCATE, F_ENTRY_RELOCATE, F_PARSE_ARR_LINE,
    F_RESET_LEVEL, F_INIT_POOLS, F_SHOW_USAGE, F_INSTANCE_CREATE, F_INSTANCE_FREE, F_HASH_NAME, F_LOAD_PRELOAD_RFX,
    F_RELEASE_LEVEL_MEMORY, F_RELEASE_RANGE, F_STUB_RET1, F_ALL_RESIDENT, F_VFX_LOAD, F_BASE_IS_RESIDENT,
    F_IS_CUTSCENE_BASE, F_RELEASE_CUTSCENE_MEMORY, F_COUNT
};
static_assert(F_COUNT == RS_EFFECT_MEM_FUNCS, "rust_effect_mem: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "cmd_show_effect_mem", "effect_base_alloc_stream_buffer", "align_up_64", "effect_base_finish_stream",
    "vfx_preload_by_name", "vfx_find_name", "rfx_preload", "effect_base_release", "effect_base_load",
    "effects_alloc_stream_slot", "effects_find_stream_slot", "effects_preload_slot_ptr", "effects_stream_slot_ptr",
    "effect_base_queue_stream", "effect_get_base", "effects_get_num_bases", "effects_find_base", "effect_base_set_info",
    "vfx_preload", "effect_base::relocate", "vfx_node_entry::relocate", "effects_parse_arr_line", "effects_reset_level",
    "effects_init_pools", "effects_show_memory_usage", "vfx_instance_create", "vfx_instance_free", "effects_hash_name",
    "effects_load_preload_rfx", "effects_release_level_memory", "effects_release_range", "effects_stub_ret1",
    "vfx_all_resident", "vfx_load", "effects_base_is_resident", "effect_is_cutscene_base",
    "effects_release_cutscene_memory",
};
// 1: compared (always or per call, above); 0: trace-only.
static const unsigned char fn_checked[F_COUNT] = {
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1,
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_EFFECT_MEM_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_effect_mem_cb_queue_contains(const char *name) { return effect_stream_queue_contains(name); }
int rs_effect_mem_cb_queue_add(const char *name, Mempool *pool, void *target) { return effect_stream_queue_add(name, pool, target); }
int rs_effect_mem_cb_stream_update() { return effect_stream_update(); }
int rs_effect_mem_cb_stream_start() { return effect_stream_start(); }
void rs_effect_mem_cb_stream_reset() { effect_stream_reset(); }
Mempool *rs_effect_mem_cb_get_current_mempool() { return get_current_mempool(); }
void rs_effect_mem_cb_set_current_mempool(Mempool *pool) { set_current_mempool(pool); }
void rs_effect_mem_cb_debug_error(const char *file, int line, const char *msg) { DebugError(file, line, msg); }
void rs_effect_mem_cb_bm_set_preload_on_load(int on) { bm_set_preload_on_load(on); }
void rs_effect_mem_cb_load_bitmaps(vfx_base *b, int flag) { b->load_bitmaps(flag); }
void rs_effect_mem_cb_relocate_node(vfx_base *b, char *header_base, char *base) { b->relocate_node(header_base, base); }
int rs_effect_mem_cb_read_line(File *f, char *buf, int size, int min_ver) { return f->read_line(buf, size, min_ver); }
#endif
// The unit passes vfx_instance_create's int `a` to init_nodes' bool (converted there; the same here).
int rs_effect_mem_cb_init_nodes(vfx_instance *vi, vfx_base *b, int a, bool level) { return vi->init_nodes(b, a, level); }
#ifndef RUST_EFFECT_MEM_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_effect_mem_cb_release_nodes(vfx_instance *vi) { vi->release_nodes(); }
void rs_effect_mem_cb_free_light(vfx_light_desc *l) { l->free_light(); }
void rs_effect_mem_cb_rec4c_clear(fx_rec4c *r) { r->clear(); }
#endif
// new char[b->size + b->table_size]: the int count as the unit writes it.
char *rs_effect_mem_cb_new_chars(int n) { return new char[n]; }
#ifndef RUST_EFFECT_MEM_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_effect_mem_cb_base_read(unsigned int index, int *nodes, int *table_size, int *size, int *version)
{
    effect_base_read(index, nodes, table_size, size, version);
}
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "effect_mem", F_COUNT, fn_names, rs_effect_mem_counters, fn_checked);
#ifdef RUST_EFFECT_MEM_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report(const char *when)
{
    char extra[160];
    snprintf(extra, sizeof extra, "; events: parse 33 names %llu, parse long token %llu",
             rs_effect_mem_counters[F_COUNT], rs_effect_mem_counters[F_COUNT + 1]);
    rg_report(&M, &fmt, check_build, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_effect_mem_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust effect_mem: %s", check_build ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        report("5 s");
}
void rust_effect_mem_level_loaded() {}

#ifndef RUST_EFFECT_MEM_CHECK
// ---- --rust: the public names are the Rust ------------------------------------------------------------------------

void cmd_show_effect_mem() { rs_effect_mem_cmd_show_effect_mem(); }
char *effect_base_alloc_stream_buffer(int index) { return rs_effect_mem_effect_base_alloc_stream_buffer(index); }
int align_up_64(int value) { return rs_effect_mem_align_up_64(value); }
void effect_base_finish_stream(int index) { rs_effect_mem_effect_base_finish_stream(index); }
int vfx_preload_by_name(const char *name) { return rs_effect_mem_vfx_preload_by_name(name); }
int vfx_find_name(const char *path) { return rs_effect_mem_vfx_find_name(path); }
int rfx_preload(int index) { return rs_effect_mem_rfx_preload(index); }
void effect_base_release(int index) { rs_effect_mem_effect_base_release(index); }
int effect_base_load(int index) { return rs_effect_mem_effect_base_load(index); }
int effects_alloc_stream_slot(int base) { return rs_effect_mem_effects_alloc_stream_slot(base); }
int effects_find_stream_slot(int base) { return rs_effect_mem_effects_find_stream_slot(base); }
char *effects_preload_slot_ptr(int slot) { return rs_effect_mem_effects_preload_slot_ptr(slot); }
char *effects_stream_slot_ptr(int slot) { return rs_effect_mem_effects_stream_slot_ptr(slot); }
int effect_base_queue_stream(int index, unsigned int *out_size, unsigned int *out_offset, bool queue, Mempool *pool)
{
    return rs_effect_mem_effect_base_queue_stream(index, out_size, out_offset, queue, pool);
}
vfx_base *effect_get_base(int id) { return rs_effect_mem_effect_get_base(id); }
int effects_get_num_bases() { return rs_effect_mem_effects_get_num_bases(); }
int effects_find_base(const char *name) { return rs_effect_mem_effects_find_base(name); }
void effect_base_set_info(unsigned int index, ushort num_nodes, int table_size, int size, ushort version)
{
    rs_effect_mem_effect_base_set_info(index, num_nodes, table_size, size, version);
}
vfx_base *vfx_preload(const char *name, int *out_index) { return rs_effect_mem_vfx_preload(name, out_index); }
void effect_base::relocate(char *base_addr, char *end) { rs_effect_mem_effect_base_relocate(this, base_addr, end); }
void vfx_node_entry::relocate(char *base_addr, char *end) { rs_effect_mem_vfx_node_entry_relocate(this, base_addr, end); }
int effects_parse_arr_line(File *f, int *line, char *name, int *category, unsigned int *num, char names[][ARR_NAME_LEN])
{
    return rs_effect_mem_effects_parse_arr_line(f, line, name, category, num, (char *)names);
}
void effects_reset_level() { rs_effect_mem_effects_reset_level(); }
void effects_init_pools() { rs_effect_mem_effects_init_pools(); }
void effects_show_memory_usage() { rs_effect_mem_effects_show_memory_usage(); }
vfx_instance *vfx_instance_create(vfx_base *base, int a, bool flag) { return rs_effect_mem_vfx_instance_create(base, a, flag); }
void vfx_instance_free(vfx_instance *vi) { rs_effect_mem_vfx_instance_free(vi); }
int effects_hash_name(const char *name) { return rs_effect_mem_effects_hash_name(name); }
int effects_load_preload_rfx() { return rs_effect_mem_effects_load_preload_rfx(); }
void effects_release_level_memory() { rs_effect_mem_effects_release_level_memory(); }
void effects_release_range(char *start, int size) { rs_effect_mem_effects_release_range(start, size); }
int effects_stub_ret1() { return rs_effect_mem_effects_stub_ret1(); }
int vfx_all_resident(const char **names) { return rs_effect_mem_vfx_all_resident(names); }
vfx_instance *vfx_load(const char *name, int a) { return rs_effect_mem_vfx_load(name, a); }
bool effects_base_is_resident(const char *name) { return rs_effect_mem_effects_base_is_resident(name); }
bool effect_is_cutscene_base(int name_index) { return rs_effect_mem_effect_is_cutscene_base(name_index); }
void effects_release_cutscene_memory() { rs_effect_mem_effects_release_cutscene_memory(); }

#else
// ---- --rust-check ---------------------------------------------------------------------------------------------------

static rg_snapshot snap;

// Snapshot parts.
static void snap_bases()
{
    RG_SNAP_VAR(&snap, effect_bases);
    RG_SNAP_VAR(&snap, effects_preload_count);
}
static void snap_pools()
{
    RG_SNAP_VAR(&snap, fx_rec48_array);
    RG_SNAP_VAR(&snap, fx_rec98_array);
    RG_SNAP_VAR(&snap, fx_rec30_array);
    RG_SNAP_VAR(&snap, fx_rec2c_array);
    RG_SNAP_VAR(&snap, fx_rec4c_array);
    RG_SNAP_VAR(&snap, fx_rec28_array);
    RG_SNAP_VAR(&snap, fx_recb0_array);
    RG_SNAP_VAR(&snap, vfx_instance_free_list);
    RG_SNAP_VAR(&snap, fx_rec98_free_list);
    RG_SNAP_VAR(&snap, fx_rec30_free_list);
    RG_SNAP_VAR(&snap, fx_rec2c_free_list);
    RG_SNAP_VAR(&snap, fx_rec4c_free_list);
    RG_SNAP_VAR(&snap, fx_rec28_list);
    RG_SNAP_VAR(&snap, fx_recb0_list);
}

// The read-only tests: would the call load or stream an effect file?
static bool get_base_loads(int id)
{
    effect_base *b = &effect_bases[effect_base_record_index[id]];
    return !b->resident && !(effects_preload_count && !b->cutscene && b->category != EFFECT_CAT_CUTSCENE);
}
// effect_base_release reloads the saved stream bases when it takes effects_preload_count to 0.
static bool release_cascades(int index) { return effect_bases[index].category == EFFECT_CAT_CUTSCENE && effects_preload_count == 1; }
// n releases of cutscene-category bases take the count from c to max(c - n, 0): 0 when n >= c > 0.
static bool range_cascades(char *start, int size)
{
    if (!effects_preload_count)
        return false;
    int n = 0;
    for (unsigned int i = 0; i < (unsigned int)effects_num_bases; i++)
        if (effect_bases[i].resident && effect_bases[i].category == EFFECT_CAT_CUTSCENE) {
            int off = effect_bases[i].data - start;
            if (off >= 0 && off < size)
                n++;
        }
    return n >= effects_preload_count;
}
static bool reset_cascades()
{
    if (!effects_preload_count)
        return false;
    int n = 0;
    for (int i = 0; i < MAX_EFFECT_BASES; i++)
        if (effect_bases[i].category == EFFECT_CAT_CUTSCENE && effect_bases[i].resident)
            n++;
    return n >= effects_preload_count;
}
// A slot allocator may release the base in any slot it scans.
static bool slots_cascade(const int *slots, int n)
{
    if (effects_preload_count != 1)
        return false;
    for (int i = 0; i < n; i++)
        if (slots[i] >= MAX_EFFECT_BASES || (slots[i] >= 0 && effect_bases[slots[i]].category == EFFECT_CAT_CUTSCENE))
            return true;
    return false;
}

#define CK_BEGIN(F)                                                                                                      \
    rg_check k;                                                                                                          \
    rg_begin(&k, &M, F);                                                                                                 \
    rg_snap_clear(&snap)
#define CK_MID(F)                                                                                                        \
    rg_snap_mid(&snap);                                                                                                  \
    M.cpp[F]++
#define CK_END()                                                                                                         \
    do {                                                                                                                 \
        rg_snap_compare(&snap, &k, true);                                                                                \
        if (rg_end(&k))                                                                                                  \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                                \
    } while (0)
// A call that runs the C++ alone (nested, or one that would load a file).
#define CPP_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)

void cmd_show_effect_mem()
{
    RG_NESTED(&M, F_CMD_SHOW, cpp_cmd_show_effect_mem());
    CK_BEGIN(F_CMD_SHOW);
    rg_snap_save(&snap);
    rs_effect_mem_cmd_show_effect_mem();
    CK_MID(F_CMD_SHOW);
    cpp_cmd_show_effect_mem();
    CK_END();
}

char *effect_base_alloc_stream_buffer(int index)
{
    RG_NESTED(&M, F_ALLOC_STREAM_BUFFER, cpp_effect_base_alloc_stream_buffer(index));
    effect_base *b = &effect_bases[index];
    if (!b->resident && !b->streamed && b->data == NULL)
        CPP_ONLY(F_ALLOC_STREAM_BUFFER, cpp_effect_base_alloc_stream_buffer(index));   // new[]
    CK_BEGIN(F_ALLOC_STREAM_BUFFER);
    RG_SNAP_VAR(&snap, effect_bases);
    RG_SNAP_VAR(&snap, effects_mempool);
    RG_SNAP_VAR(&snap, effect_base_stream_users);
    rg_snap_save(&snap);
    char *r = rs_effect_mem_effect_base_alloc_stream_buffer(index);
    CK_MID(F_ALLOC_STREAM_BUFFER);
    char *v = cpp_effect_base_alloc_stream_buffer(index);
    rg_ck_p(&k, "result", r, v);
    CK_END();
    return v;
}

int align_up_64(int value)
{
    RG_NESTED(&M, F_ALIGN_UP_64, cpp_align_up_64(value));
    CK_BEGIN(F_ALIGN_UP_64);
    rg_snap_save(&snap);
    int r = rs_effect_mem_align_up_64(value);
    CK_MID(F_ALIGN_UP_64);
    int v = cpp_align_up_64(value);
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

void effect_base_finish_stream(int index)
{
    RG_NESTED(&M, F_FINISH_STREAM, cpp_effect_base_finish_stream(index));
    effect_base *b = &effect_bases[index];
    if (!b->resident && b->streamed)
        CPP_ONLY(F_FINISH_STREAM, cpp_effect_base_finish_stream(index));   // relocates the loaded data
    CK_BEGIN(F_FINISH_STREAM);
    RG_SNAP_VAR(&snap, effect_bases);
    RG_SNAP_VAR(&snap, effects_mempool);
    rg_snap_save(&snap);
    rs_effect_mem_effect_base_finish_stream(index);
    CK_MID(F_FINISH_STREAM);
    cpp_effect_base_finish_stream(index);
    CK_END();
}

int vfx_preload_by_name(const char *name)
{
    RG_NESTED(&M, F_PRELOAD_BY_NAME, cpp_vfx_preload_by_name(name));
    int id = cpp_vfx_find_name(name);
    if (id >= 0) {
        effect_base *b = &effect_bases[effect_base_record_index[id]];
        if (!b->resident && !b->streamed)
            CPP_ONLY(F_PRELOAD_BY_NAME, cpp_vfx_preload_by_name(name));   // rfx_preload
    }
    CK_BEGIN(F_PRELOAD_BY_NAME);
    rg_snap_save(&snap);
    int r = rs_effect_mem_vfx_preload_by_name(name);
    CK_MID(F_PRELOAD_BY_NAME);
    int v = cpp_vfx_preload_by_name(name);
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

int vfx_find_name(const char *path)
{
    RG_NESTED(&M, F_FIND_NAME, cpp_vfx_find_name(path));
    CK_BEGIN(F_FIND_NAME);
    rg_snap_save(&snap);
    int r = rs_effect_mem_vfx_find_name(path);
    CK_MID(F_FIND_NAME);
    int v = cpp_vfx_find_name(path);
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

int rfx_preload(int index)
{
    RG_NESTED(&M, F_RFX_PRELOAD, cpp_rfx_preload(index));
    if (!effect_bases[index].resident)
        CPP_ONLY(F_RFX_PRELOAD, cpp_rfx_preload(index));
    CK_BEGIN(F_RFX_PRELOAD);
    rg_snap_save(&snap);
    int r = rs_effect_mem_rfx_preload(index);
    CK_MID(F_RFX_PRELOAD);
    int v = cpp_rfx_preload(index);
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

void effect_base_release(int index)
{
    RG_NESTED(&M, F_RELEASE, cpp_effect_base_release(index));
    if (release_cascades(index))
        CPP_ONLY(F_RELEASE, cpp_effect_base_release(index));
    CK_BEGIN(F_RELEASE);
    snap_bases();
    rg_snap_save(&snap);
    rs_effect_mem_effect_base_release(index);
    CK_MID(F_RELEASE);
    cpp_effect_base_release(index);
    CK_END();
}

int effect_base_load(int index)
{
    RG_NESTED(&M, F_LOAD, cpp_effect_base_load(index));
    if (!effect_bases[index].resident)
        CPP_ONLY(F_LOAD, cpp_effect_base_load(index));
    CK_BEGIN(F_LOAD);
    rg_snap_save(&snap);
    int r = rs_effect_mem_effect_base_load(index);
    CK_MID(F_LOAD);
    int v = cpp_effect_base_load(index);
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

int effects_alloc_stream_slot(int base)
{
    RG_NESTED(&M, F_ALLOC_SLOT, cpp_effects_alloc_stream_slot(base));
    if (slots_cascade(effects_stream_slots_b, NUM_BIG_SLOTS))
        CPP_ONLY(F_ALLOC_SLOT, cpp_effects_alloc_stream_slot(base));
    CK_BEGIN(F_ALLOC_SLOT);
    snap_bases();
    RG_SNAP_VAR(&snap, effects_stream_slots_b);
    RG_SNAP_VAR(&snap, effects_stream_slot_b_next);
    rg_snap_save(&snap);
    int r = rs_effect_mem_effects_alloc_stream_slot(base);
    CK_MID(F_ALLOC_SLOT);
    int v = cpp_effects_alloc_stream_slot(base);
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

int effects_find_stream_slot(int base)
{
    RG_NESTED(&M, F_FIND_SLOT, cpp_effects_find_stream_slot(base));
    if (slots_cascade(effects_stream_slots, NUM_STREAM_SLOTS))
        CPP_ONLY(F_FIND_SLOT, cpp_effects_find_stream_slot(base));
    CK_BEGIN(F_FIND_SLOT);
    snap_bases();
    RG_SNAP_VAR(&snap, effects_stream_slots);
    RG_SNAP_VAR(&snap, effects_stream_slot_next);
    rg_snap_save(&snap);
    int r = rs_effect_mem_effects_find_stream_slot(base);
    CK_MID(F_FIND_SLOT);
    int v = cpp_effects_find_stream_slot(base);
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

char *effects_preload_slot_ptr(int slot)
{
    RG_NESTED(&M, F_PRELOAD_SLOT_PTR, cpp_effects_preload_slot_ptr(slot));
    CK_BEGIN(F_PRELOAD_SLOT_PTR);
    rg_snap_save(&snap);
    char *r = rs_effect_mem_effects_preload_slot_ptr(slot);
    CK_MID(F_PRELOAD_SLOT_PTR);
    char *v = cpp_effects_preload_slot_ptr(slot);
    rg_ck_p(&k, "result", r, v);
    CK_END();
    return v;
}

char *effects_stream_slot_ptr(int slot)
{
    RG_NESTED(&M, F_STREAM_SLOT_PTR, cpp_effects_stream_slot_ptr(slot));
    CK_BEGIN(F_STREAM_SLOT_PTR);
    rg_snap_save(&snap);
    char *r = rs_effect_mem_effects_stream_slot_ptr(slot);
    CK_MID(F_STREAM_SLOT_PTR);
    char *v = cpp_effects_stream_slot_ptr(slot);
    rg_ck_p(&k, "result", r, v);
    CK_END();
    return v;
}

int effect_base_queue_stream(int index, unsigned int *out_size, unsigned int *out_offset, bool queue, Mempool *pool)
{
    RG_NESTED(&M, F_QUEUE_STREAM, cpp_effect_base_queue_stream(index, out_size, out_offset, queue, pool));
    if (queue && index >= 0 && index < effects_num_bases)
        CPP_ONLY(F_QUEUE_STREAM, cpp_effect_base_queue_stream(index, out_size, out_offset, queue, pool));   // queues a read
    CK_BEGIN(F_QUEUE_STREAM);
    rg_snap_add(&snap, "out_size", out_size, sizeof *out_size);
    rg_snap_add(&snap, "out_offset", out_offset, sizeof *out_offset);
    rg_snap_save(&snap);
    int r = rs_effect_mem_effect_base_queue_stream(index, out_size, out_offset, queue, pool);
    CK_MID(F_QUEUE_STREAM);
    int v = cpp_effect_base_queue_stream(index, out_size, out_offset, queue, pool);
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

vfx_base *effect_get_base(int id)
{
    RG_NESTED(&M, F_GET_BASE, cpp_effect_get_base(id));
    if (get_base_loads(id))
        CPP_ONLY(F_GET_BASE, cpp_effect_get_base(id));
    CK_BEGIN(F_GET_BASE);
    RG_SNAP_VAR(&snap, effect_base_slot);
    rg_snap_save(&snap);
    vfx_base *r = rs_effect_mem_effect_get_base(id);
    int rcat = r ? r->category : 0;
    CK_MID(F_GET_BASE);
    vfx_base *v = cpp_effect_get_base(id);
    rg_ck_p(&k, "result", r, v);
    if (r && v)
        rg_ck_i(&k, "category", rcat, v->category);
    CK_END();
    return v;
}

int effects_get_num_bases()
{
    RG_NESTED(&M, F_GET_NUM_BASES, cpp_effects_get_num_bases());
    CK_BEGIN(F_GET_NUM_BASES);
    rg_snap_save(&snap);
    int r = rs_effect_mem_effects_get_num_bases();
    CK_MID(F_GET_NUM_BASES);
    int v = cpp_effects_get_num_bases();
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

int effects_find_base(const char *name)
{
    RG_NESTED(&M, F_FIND_BASE, cpp_effects_find_base(name));
    CK_BEGIN(F_FIND_BASE);
    rg_snap_save(&snap);
    int r = rs_effect_mem_effects_find_base(name);
    CK_MID(F_FIND_BASE);
    int v = cpp_effects_find_base(name);
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

void effect_base_set_info(unsigned int index, ushort num_nodes, int table_size, int size, ushort version)
{
    RG_NESTED(&M, F_SET_INFO, cpp_effect_base_set_info(index, num_nodes, table_size, size, version));
    CK_BEGIN(F_SET_INFO);
    RG_SNAP_VAR(&snap, effect_bases);
    rg_snap_save(&snap);
    rs_effect_mem_effect_base_set_info(index, num_nodes, table_size, size, version);
    CK_MID(F_SET_INFO);
    cpp_effect_base_set_info(index, num_nodes, table_size, size, version);
    CK_END();
}

vfx_base *vfx_preload(const char *name, int *out_index)
{
    RG_NESTED(&M, F_VFX_PRELOAD, cpp_vfx_preload(name, out_index));
    int id = cpp_vfx_find_name(name);
    if (id >= 0 && get_base_loads(id))
        CPP_ONLY(F_VFX_PRELOAD, cpp_vfx_preload(name, out_index));
    CK_BEGIN(F_VFX_PRELOAD);
    RG_SNAP_VAR(&snap, effect_base_slot);
    if (out_index)
        rg_snap_add(&snap, "out_index", out_index, sizeof *out_index);
    rg_snap_save(&snap);
    vfx_base *r = rs_effect_mem_vfx_preload(name, out_index);
    int rcat = r ? r->category : 0;
    CK_MID(F_VFX_PRELOAD);
    vfx_base *v = cpp_vfx_preload(name, out_index);
    rg_ck_p(&k, "result", r, v);
    if (r && v)
        rg_ck_i(&k, "category", rcat, v->category);
    CK_END();
    return v;
}

void effect_base::relocate(char *base_addr, char *end)
{
    RG_TRACE_ONLY(&M, F_BASE_RELOCATE, RG_CPP_REF(effect_base_em_cpp, this)->cpp_relocate(base_addr, end));
}
void vfx_node_entry::relocate(char *base_addr, char *end)
{
    RG_TRACE_ONLY(&M, F_ENTRY_RELOCATE, RG_CPP_REF(vfx_node_entry_em_cpp, this)->cpp_relocate(base_addr, end));
}
int effects_parse_arr_line(File *f, int *line, char *name, int *category, unsigned int *num, char names[][ARR_NAME_LEN])
{
    RG_TRACE_ONLY(&M, F_PARSE_ARR_LINE, cpp_effects_parse_arr_line(f, line, name, category, num, names));
}

void effects_reset_level()
{
    RG_NESTED(&M, F_RESET_LEVEL, cpp_effects_reset_level());
    if (reset_cascades())
        CPP_ONLY(F_RESET_LEVEL, cpp_effects_reset_level());
    CK_BEGIN(F_RESET_LEVEL);
    snap_bases();
    RG_SNAP_VAR(&snap, effects_stream_slots);
    RG_SNAP_VAR(&snap, effects_stream_slots_b);
    RG_SNAP_VAR(&snap, effect_base_stream_users);
    snap_pools();
    rg_snap_save(&snap);
    rs_effect_mem_effects_reset_level();
    CK_MID(F_RESET_LEVEL);
    cpp_effects_reset_level();
    CK_END();
}

void effects_init_pools()
{
    RG_NESTED(&M, F_INIT_POOLS, cpp_effects_init_pools());
    CK_BEGIN(F_INIT_POOLS);
    snap_pools();
    rg_snap_save(&snap);
    rs_effect_mem_effects_init_pools();
    CK_MID(F_INIT_POOLS);
    cpp_effects_init_pools();
    CK_END();
}

void effects_show_memory_usage()
{
    RG_NESTED(&M, F_SHOW_USAGE, cpp_effects_show_memory_usage());
    CK_BEGIN(F_SHOW_USAGE);
    rg_snap_save(&snap);
    rs_effect_mem_effects_show_memory_usage();
    CK_MID(F_SHOW_USAGE);
    cpp_effects_show_memory_usage();
    CK_END();
}

vfx_instance *vfx_instance_create(vfx_base *base, int a, bool flag)
{
    RG_TRACE_ONLY(&M, F_INSTANCE_CREATE, cpp_vfx_instance_create(base, a, flag));
}
void vfx_instance_free(vfx_instance *vi) { RG_TRACE_ONLY(&M, F_INSTANCE_FREE, cpp_vfx_instance_free(vi)); }

int effects_hash_name(const char *name)
{
    RG_NESTED(&M, F_HASH_NAME, cpp_effects_hash_name(name));
    CK_BEGIN(F_HASH_NAME);
    rg_snap_save(&snap);
    int r = rs_effect_mem_effects_hash_name(name);
    CK_MID(F_HASH_NAME);
    int v = cpp_effects_hash_name(name);
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

int effects_load_preload_rfx()
{
    RG_NESTED(&M, F_LOAD_PRELOAD_RFX, cpp_effects_load_preload_rfx());
    if (!effects_preload_done)
        for (unsigned int i = 0; i < (unsigned int)effects_num_bases; i++)
            if (!effect_bases[i].resident && !_stricmp("preload.rfx", effect_bases[i].name))
                CPP_ONLY(F_LOAD_PRELOAD_RFX, cpp_effects_load_preload_rfx());
    CK_BEGIN(F_LOAD_PRELOAD_RFX);
    rg_snap_save(&snap);
    int r = rs_effect_mem_effects_load_preload_rfx();
    CK_MID(F_LOAD_PRELOAD_RFX);
    int v = cpp_effects_load_preload_rfx();
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

void effects_release_level_memory()
{
    RG_NESTED(&M, F_RELEASE_LEVEL_MEMORY, cpp_effects_release_level_memory());
    unsigned int off = effects_preload_done ? effects_level_mem_mark : 0;
    if (range_cascades(effects_mem_buffer + off, sizeof(effects_mem_buffer) - off))
        CPP_ONLY(F_RELEASE_LEVEL_MEMORY, cpp_effects_release_level_memory());
    CK_BEGIN(F_RELEASE_LEVEL_MEMORY);
    snap_bases();
    RG_SNAP_VAR(&snap, effects_mempool);
    rg_snap_save(&snap);
    rs_effect_mem_effects_release_level_memory();
    CK_MID(F_RELEASE_LEVEL_MEMORY);
    cpp_effects_release_level_memory();
    CK_END();
}

void effects_release_range(char *start, int size)
{
    RG_NESTED(&M, F_RELEASE_RANGE, cpp_effects_release_range(start, size));
    if (range_cascades(start, size))
        CPP_ONLY(F_RELEASE_RANGE, cpp_effects_release_range(start, size));
    CK_BEGIN(F_RELEASE_RANGE);
    snap_bases();
    rg_snap_save(&snap);
    rs_effect_mem_effects_release_range(start, size);
    CK_MID(F_RELEASE_RANGE);
    cpp_effects_release_range(start, size);
    CK_END();
}

int effects_stub_ret1()
{
    RG_NESTED(&M, F_STUB_RET1, cpp_effects_stub_ret1());
    CK_BEGIN(F_STUB_RET1);
    rg_snap_save(&snap);
    int r = rs_effect_mem_effects_stub_ret1();
    CK_MID(F_STUB_RET1);
    int v = cpp_effects_stub_ret1();
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

int vfx_all_resident(const char **names)
{
    RG_NESTED(&M, F_ALL_RESIDENT, cpp_vfx_all_resident(names));
    CK_BEGIN(F_ALL_RESIDENT);
    rg_snap_save(&snap);
    int r = rs_effect_mem_vfx_all_resident(names);
    CK_MID(F_ALL_RESIDENT);
    int v = cpp_vfx_all_resident(names);
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

vfx_instance *vfx_load(const char *name, int a) { RG_TRACE_ONLY(&M, F_VFX_LOAD, cpp_vfx_load(name, a)); }

bool effects_base_is_resident(const char *name)
{
    RG_NESTED(&M, F_BASE_IS_RESIDENT, cpp_effects_base_is_resident(name));
    CK_BEGIN(F_BASE_IS_RESIDENT);
    rg_snap_save(&snap);
    bool r = rs_effect_mem_effects_base_is_resident(name);
    CK_MID(F_BASE_IS_RESIDENT);
    bool v = cpp_effects_base_is_resident(name);
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

bool effect_is_cutscene_base(int name_index)
{
    RG_NESTED(&M, F_IS_CUTSCENE_BASE, cpp_effect_is_cutscene_base(name_index));
    CK_BEGIN(F_IS_CUTSCENE_BASE);
    rg_snap_save(&snap);
    bool r = rs_effect_mem_effect_is_cutscene_base(name_index);
    CK_MID(F_IS_CUTSCENE_BASE);
    bool v = cpp_effect_is_cutscene_base(name_index);
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}

void effects_release_cutscene_memory()
{
    RG_NESTED(&M, F_RELEASE_CUTSCENE_MEMORY, cpp_effects_release_cutscene_memory());
    if (effects_preload_count && range_cascades(effects_stream_buffer, EFFECTS_CUTSCENE_SIZE))
        CPP_ONLY(F_RELEASE_CUTSCENE_MEMORY, cpp_effects_release_cutscene_memory());
    CK_BEGIN(F_RELEASE_CUTSCENE_MEMORY);
    snap_bases();
    rg_snap_save(&snap);
    rs_effect_mem_effects_release_cutscene_memory();
    CK_MID(F_RELEASE_CUTSCENE_MEMORY);
    cpp_effects_release_cutscene_memory();
    CK_END();
}
#endif // RUST_EFFECT_MEM_CHECK

#endif // RUST_EFFECT_MEM
