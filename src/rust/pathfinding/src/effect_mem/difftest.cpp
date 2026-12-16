// The differential test of the Rust port's effect_mem module (2026-12-15, round 5: src/rust/notes/effect_mem.md;
// tools/rust-effect_mem-difftest.mjs builds and runs it). Not original code, no game files.
//
// One instance of the data, as in the game: the unit compiled with RUST_EFFECT_MEM defines every global and gives the
// C++ reference bodies (cpp_<name>); the Rust library compiled alone (effect_mem/difftest_root.rs) reads and writes
// those globals; the glue (modern/rust_effect_mem.cpp, its public names renamed away) gives the Rust's shims. This
// file's public names call the C++ bodies, so a C++ body's calls inside the unit stay C++, as the Rust's stay Rust.
//
// The world evolves from case to case: effect bases with random names, categories, sizes, flags and data (node
// tables in a fake arena, with hashes of the effect names so effect_get_base finds some), the name tables, the stream
// slots, the users, the preload count, the Effects mempool, the seven record pools (live instances made and freed),
// fake vfx bases with their emitters and force tables, and scripted answers of every outside call (the stream queue
// and reads, the current mempool, effect_base_read's File, File::read_line's lines). Each case: one of the 37
// functions with random arguments, first the C++ body, then (from the same saved state, the mocks' scripts reset) the
// Rust export. Compared: the result, every byte of the unit's data, the pools and the fake arena, the ordered log of
// every outside call, and what printf wrote. Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <new>
#include "engine/rust/effect_mem_rust.h"
#include "engine/effects/effect_stream.h"
#include "vsdk/os/debug.h"
#include "vsdk/bmpman/bmpman.h"

// ---- a small generator (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return n <= 0 ? 0 : (int)(rnd() % (unsigned)n); }
static float rnd_f(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }

// ---- the call log ----
static char call_log[1 << 16];
static size_t log_len;
static void logf(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(call_log + log_len, sizeof call_log - log_len, fmt, ap);
    va_end(ap);
    if (n > 0 && log_len + n < sizeof call_log)
        log_len += n;
}

// ---- the fake arena (node tables, vfx bases, emitters, force tables; below 4 GB: the exe is linked low) ----
alignas(16) static char arena[0x40000];
alignas(16) static char heap[0x40000];   // operator new[]
alignas(16) static char scratch[0x200];   // the relocate cases' own base record and table
static size_t heap_top;

// ---- the scripts of the outside calls (reset before each side) ----
struct script {
    int update_seq[8];            // effect_stream_update's answers, then 0
    int update_pos;
    int queue_contains, queue_add; // answers
    int current_pool;             // 0 NULL, 1 level, 2 summon, 3 effects
    int open_fails, read_short;   // effect_base_read's File
    unsigned short hdr_nodes, hdr_version;
    int hdr_table, hdr_size;
    char lines[12][300];          // File::read_line
    int num_lines, line_pos;
};
static script S;
static void script_reset() { S.update_pos = 0; S.line_pos = 0; heap_top = 0; }

// ---- the mocks ----
alignas(16) static char zero_table[0x1000];
int effect_stream_queue_contains(const char *name) { logf("qc(%s)", name); return S.queue_contains; }
// A queued base whose data is still NULL gets an empty node table, as the stream would give it a buffer (so the
// effect_get_base after a load reads memory).
int effect_stream_queue_add(const char *name, Mempool *pool, void *target)
{
    logf("qa(%s,%p,%p)", name, pool, target);
    for (int i = 0; i < MAX_EFFECT_BASES; i++)
        if (effect_bases[i].name == name && effect_bases[i].data == NULL)
            effect_bases[i].data = zero_table;
    return S.queue_add;
}
int effect_stream_update()
{
    int v = S.update_pos < 8 ? S.update_seq[S.update_pos++] : 0;
    logf("up=%d", v);
    return v;
}
int effect_stream_start() { logf("start"); return 1; }
// The end of a load (effect_base_load): every base still without data gets the empty table, as a finished stream
// would leave them with a buffer (effect_get_base reads the table right after the load).
void effect_stream_reset()
{
    logf("reset");
    for (int i = 0; i < MAX_EFFECT_BASES; i++)
        if (effect_bases[i].data == NULL)
            effect_bases[i].data = zero_table;
}
static Mempool *cur_pool;
Mempool *get_current_mempool()
{
    logf("gcm");
    switch (S.current_pool) {
    case 1: return &level_mempool;
    case 2: return &summon_mempool;
    case 3: return &effects_mempool;
    }
    return NULL;
}
void set_current_mempool(Mempool *p) { logf("scm(%p)", p); cur_pool = p; }
void DebugError(const char *file, int line, const char *msg)
{
    printf("DebugError %s %d %s: the test must not reach it\n", file, line, msg);
    exit(3);
}
void bm_set_preload_on_load(int on) { logf("bm%d", on); }
void vfx_base::load_bitmaps(int flag) { logf("lb(%p,%d)", this, flag); }
void vfx_base::relocate_node(char *header_base, char *base) { logf("rn(%p,%p,%p)", this, header_base, base); }
int File::read_line(char *buf, int size, int min_ver)
{
    logf("rl(%d,%d)", size, min_ver);
    if (S.line_pos >= S.num_lines)
        return 0;
    strncpy(buf, S.lines[S.line_pos], size - 1);
    buf[size - 1] = 0;
    S.line_pos++;
    return (int)strlen(buf) + 1;
}
File::File() {}
File::~File() {}
static const char *opened;
int File::open(const char *name, int mode, int path_id)
{
    logf("open(%s,%d,%d)", name, mode, path_id);
    opened = name;
    return S.open_fails ? -1 : 0;
}
int File::read(void *buf, int len, int min_ver, int unused)
{
    logf("read(%d)", len);
    if (S.read_short)
        return len - 1;
    effect_base h;
    memset(&h, 0, sizeof h);
    h.num_nodes = S.hdr_nodes;
    h.version = S.hdr_version;
    h.table_size = S.hdr_table;
    h.size = S.hdr_size;
    // a preload base's header stays inside EFFECTS_PRELOAD_SIZE (rfx_preload loops in DebugError above it)
    for (int i = 0; i < MAX_EFFECT_BASES; i++)
        if (effect_bases[i].name == opened && effect_bases[i].category == EFFECT_CAT_PRELOAD)
            h.size = S.hdr_size & 0x3ffff;
    memcpy(buf, &h, len < (int)sizeof h ? len : (int)sizeof h);
    return len;
}
int vfx_instance::init_nodes(vfx_base *base, bool no_light, bool level)
{
    logf("in(%p,%p,%d,%d)", this, base, no_light, level);
    return 0;
}
void vfx_instance::release_nodes() { logf("rel(%p)", this); }
void vfx_light_desc::free_light() { logf("fl(%p)", this); }
void fx_rec4c::clear() { logf("clr(%p)", this); time = 0; }
void *operator new[](size_t n)
{
    logf("new(%lld)", (long long)n);
    if (n > sizeof heap - heap_top)
        return NULL;
    void *p = heap + heap_top;
    heap_top += (n + 15) & ~(size_t)15;
    return p;
}

// ---- the public names call the C++ bodies ----
void cmd_show_effect_mem() { cpp_cmd_show_effect_mem(); }
char *effect_base_alloc_stream_buffer(int index) { return cpp_effect_base_alloc_stream_buffer(index); }
int align_up_64(int value) { return cpp_align_up_64(value); }
void effect_base_finish_stream(int index) { cpp_effect_base_finish_stream(index); }
int vfx_preload_by_name(const char *name) { return cpp_vfx_preload_by_name(name); }
int vfx_find_name(const char *path) { return cpp_vfx_find_name(path); }
int rfx_preload(int index) { return cpp_rfx_preload(index); }
void effect_base_release(int index) { cpp_effect_base_release(index); }
int effect_base_load(int index) { return cpp_effect_base_load(index); }
int effects_alloc_stream_slot(int base) { return cpp_effects_alloc_stream_slot(base); }
int effects_find_stream_slot(int base) { return cpp_effects_find_stream_slot(base); }
char *effects_preload_slot_ptr(int slot) { return cpp_effects_preload_slot_ptr(slot); }
char *effects_stream_slot_ptr(int slot) { return cpp_effects_stream_slot_ptr(slot); }
int effect_base_queue_stream(int index, unsigned int *out_size, unsigned int *out_offset, bool queue, Mempool *pool)
{
    return cpp_effect_base_queue_stream(index, out_size, out_offset, queue, pool);
}
vfx_base *effect_get_base(int id) { return cpp_effect_get_base(id); }
int effects_get_num_bases() { return cpp_effects_get_num_bases(); }
int effects_find_base(const char *name) { return cpp_effects_find_base(name); }
void effect_base_set_info(unsigned int index, ushort num_nodes, int table_size, int size, ushort version)
{
    cpp_effect_base_set_info(index, num_nodes, table_size, size, version);
}
vfx_base *vfx_preload(const char *name, int *out_index) { return cpp_vfx_preload(name, out_index); }
void effect_base::relocate(char *base_addr, char *end) { static_cast<effect_base_em_cpp *>(this)->cpp_relocate(base_addr, end); }
void vfx_node_entry::relocate(char *base_addr, char *end) { static_cast<vfx_node_entry_em_cpp *>(this)->cpp_relocate(base_addr, end); }
int effects_parse_arr_line(File *f, int *line, char *name, int *category, unsigned int *num, char names[][ARR_NAME_LEN])
{
    return cpp_effects_parse_arr_line(f, line, name, category, num, names);
}
void effects_reset_level() { cpp_effects_reset_level(); }
void effects_init_pools() { cpp_effects_init_pools(); }
void effects_show_memory_usage() { cpp_effects_show_memory_usage(); }
vfx_instance *vfx_instance_create(vfx_base *base, int a, bool flag) { return cpp_vfx_instance_create(base, a, flag); }
void vfx_instance_free(vfx_instance *vi) { cpp_vfx_instance_free(vi); }
int effects_hash_name(const char *name) { return cpp_effects_hash_name(name); }
int effects_load_preload_rfx() { return cpp_effects_load_preload_rfx(); }
void effects_release_level_memory() { cpp_effects_release_level_memory(); }
void effects_release_range(char *start, int size) { cpp_effects_release_range(start, size); }
int effects_stub_ret1() { return cpp_effects_stub_ret1(); }
int vfx_all_resident(const char **names) { return cpp_vfx_all_resident(names); }
vfx_instance *vfx_load(const char *name, int a) { return cpp_vfx_load(name, a); }
bool effects_base_is_resident(const char *name) { return cpp_effects_base_is_resident(name); }
bool effect_is_cutscene_base(int name_index) { return cpp_effect_is_cutscene_base(name_index); }
void effects_release_cutscene_memory() { cpp_effects_release_cutscene_memory(); }

// ---- the state compared and restored ----
struct range { const char *name; void *p; size_t n; };
#define R(v) { #v, (void *)&(v), sizeof(v) }
static range ranges[] = {
    R(effect_bases), R(effect_base_names), R(effect_base_record_index), R(effect_base_slot), R(effect_base_stream_users),
    R(effects_stream_slots), R(effects_stream_slots_saved), R(effects_stream_slots_b), R(effects_stream_slots_b_saved),
    R(effects_num_bases), R(effects_num_names), R(effects_preload_count), R(effects_mempool), R(level_mempool),
    R(summon_mempool), R(effects_stream_slot_next), R(effects_stream_slot_b_next), R(effects_level_mem_mark),
    R(effects_preload_done), R(vfx_last_mesh_instance), R(vfx_instance_free_list), R(fx_rec98_free_list),
    R(fx_rec30_free_list), R(fx_rec2c_free_list), R(fx_rec4c_free_list), R(fx_rec28_list), R(fx_recb0_list),
    R(fx_rec48_array), R(fx_rec98_array), R(fx_rec30_array), R(fx_rec2c_array), R(fx_rec4c_array), R(fx_rec28_array),
    R(fx_recb0_array), R(arena), R(heap), R(cur_pool), R(scratch),
};
enum { NR = sizeof ranges / sizeof ranges[0] };
static size_t total_bytes()
{
    size_t t = 0;
    for (int i = 0; i < NR; i++)
        t += ranges[i].n;
    return t;
}
static unsigned char *st_before, *st_cpp;
static void save(unsigned char *b)
{
    for (int i = 0; i < NR; i++) {
        memcpy(b, ranges[i].p, ranges[i].n);
        b += ranges[i].n;
    }
}
static void load(const unsigned char *b)
{
    for (int i = 0; i < NR; i++) {
        memcpy(ranges[i].p, b, ranges[i].n);
        b += ranges[i].n;
    }
}
// The first differing range and offset, or NULL.
static const char *diff_state(const unsigned char *b, size_t *off)
{
    for (int i = 0; i < NR; i++) {
        if (memcmp(b, ranges[i].p, ranges[i].n)) {
            size_t o = 0;
            while (((const unsigned char *)ranges[i].p)[o] == b[o])
                o++;
            *off = o;
            return ranges[i].name;
        }
        b += ranges[i].n;
    }
    return NULL;
}

// ---- the world ----
static const char *const NAME_POOL[] = {
    "fireball.vfx", "Fireball.vfx", "nar-smoke.vfx", "NAR-dust.vfx", "mi-spark.vfx", "Mi-glow.vfx", "world-rain.vfx",
    "WORLD-snow.vfx", "preload.rfx", "Preload.RFX", "level1.rfx", "spell_heal.vfx", "summon-ice.vfx", "a", "",
    "cutscene3.rfx", "char_joseph.rfx", "x\\y\\fireball.vfx", "dir\\nar-smoke.vfx", "verylongname_of_an_effect_file.vfx",
    "lights.vfx", "inv-lights1.vfx", "mi-", "worl", "nar", "\xe9t\xe9.vfx", "spark.vfx", "glow.vfx",
};
enum { NPOOL = sizeof NAME_POOL / sizeof NAME_POOL[0] };
static const char *pick_name() { return NAME_POOL[rnd_in(NPOOL)]; }

enum { NBASES_FAKE = 12, NDESC = 4 };
static vfx_base *fake_bases[NBASES_FAKE];
static size_t arena_top;
static char *arena_alloc(size_t n)
{
    n = (n + 15) & ~(size_t)15;
    if (arena_top + n > sizeof arena) {
        fprintf(stderr, "arena full\n");   // sanitize starts a new world well before
        exit(4);
    }
    char *p = arena + arena_top;
    arena_top += n;
    return p;
}
static void make_fake_bases()
{
    arena_top = 0;
    for (int i = 0; i < NBASES_FAKE; i++) {
        vfx_base *b = (vfx_base *)arena_alloc(sizeof(vfx_base));
        memset((void *)b, 0, sizeof(vfx_base));
        b->num_nodes = (short)rnd_in(6);
        b->num_lights = (short)rnd_in(4);
        b->num_emitters = (short)rnd_in(NDESC + 1);
        b->num_rec2c = (short)rnd_in(4);
        b->num_rec4c = (short)rnd_in(6);
        b->flags = (short)rnd();
        b->category = rnd_in(4) ? rnd_in(6) : 0;
        b->pos.x = rnd_f(-100, 100);
        b->pos.y = rnd_f(-100, 100);
        b->pos.z = rnd_f(-100, 100);
        b->_unk54 = rnd_f(0, 5);
        char *table = arena_alloc(6 * 0xa0);
        b->rec4c_table = table;
        vfx_emitter_desc *d = (vfx_emitter_desc *)arena_alloc(sizeof(vfx_emitter_desc) * NDESC);
        memset((void *)d, 0, sizeof(vfx_emitter_desc) * NDESC);
        for (int e = 0; e < NDESC; e++) {
            d[e].num_particles = rnd_in(8) ? rnd_in(40) : -rnd_in(3);
            d[e].num_links = rnd_in(4);
            for (int k = 0; k < 3; k++)
                d[e].links[k] = rnd_in(4) ? table + 0xa0 * rnd_in(8) + (rnd_in(10) ? 0 : rnd_in(0xa0)) : NULL;
            d[e].frames = rnd_in(10) ? rnd_in(20000) : (int)rnd();
            d[e].rate = rnd_in(10) ? rnd_f(-1, 3) : rnd_f(-1e6f, 1e6f);
        }
        b->emitters = d;
        fake_bases[i] = b;
    }
}
// A node table at data: num_nodes entries {hash, node}, then copies of two fake vfx bases (the nodes the entries
// name, as in a loaded file). Relative tables hold the nodes' offsets (effect_base_finish_stream relocates them).
static char *make_table(int num_nodes, bool relative)
{
    // room for 16 entries (zero past num_nodes): a later header or set_info may raise the count up to 16
    size_t tab = 8 * 17;
    if (num_nodes > 16)
        num_nodes = 16;
    char *data = arena_alloc(tab + 2 * sizeof(vfx_base));
    vfx_base *nodes = (vfx_base *)(data + tab);
    for (int k = 0; k < 2; k++)
        memcpy((void *)&nodes[k], (void *)fake_bases[rnd_in(NBASES_FAKE)], sizeof(vfx_base));
    vfx_node_entry *t = (vfx_node_entry *)data;
    memset(data, 0, tab);
    for (int i = 0; i < num_nodes; i++) {
        t[i].hash = rnd_in(3) ? cpp_effects_hash_name(pick_name()) : (int)rnd();
        int k = rnd_in(8);
        if (relative)
            *(unsigned int *)&t[i].base = k < 6 ? (unsigned int)((char *)&nodes[k & 1] - data) : 0;
        else
            t[i].base = k < 5 ? &nodes[k & 1] : k == 5 ? NULL : k == 6 ? fake_bases[rnd_in(NBASES_FAKE)] : (vfx_base *)(data - 64);
    }
    return data;
}
static void random_base(int i)
{
    effect_base *b = &effect_bases[i];
    b->name = NAME_POOL[rnd_in(NPOOL)];
    b->category = rnd_in(6);
    int k = rnd_in(10);
    int size = k < 4 ? rnd_in(0x3d000) : k < 7 ? 0x3d000 + rnd_in(0x3d000) : k < 9 ? 0x7a000 + rnd_in(0x100000) : rnd_in(0x800000);
    if (b->category == EFFECT_CAT_PRELOAD)
        size = rnd_in(0x40000);
    b->size = size;
    b->table_size = rnd_in(4) ? rnd_in(0x1000) : (int)rnd() >> 8;
    if (b->category == EFFECT_CAT_PRELOAD)
        b->table_size = rnd_in(0x1000);
    b->num_nodes = (ushort)rnd_in(7);
    b->version = rnd_in(4) ? 9 : (ushort)rnd_in(12);
    b->level = rnd_in(2);
    b->bitmaps_pending = rnd_in(2);
    b->big_slot = rnd_in(2);
    b->cutscene = rnd_in(3) == 0;
    b->streamed = rnd_in(4) == 0;
    b->resident = rnd_in(2);
    int d = rnd_in(8);
    if (b->streamed)
        d = 7;   // a streamed base's table is still relative
    else if (b->resident && (d == 4 || d == 7))
        d = 0;
    else if (!b->resident && d < 4)
        d = 7;   // a base not yet loaded has a fresh (relative) buffer, or none
    b->data = d < 4 ? make_table(b->num_nodes, false) : d == 4 ? NULL : d == 5 ? effects_stream_buffer + rnd_in(EFFECTS_CUTSCENE_SIZE)
              : d == 6 ? effects_mem_buffer + rnd_in(EFFECTS_PRELOAD_SIZE) : make_table(b->num_nodes, true);
}
// Keeps the state inside what the test can run: preload bases small enough (the C++ loops in DebugError above
// EFFECTS_PRELOAD_SIZE), slot values valid, record indexes inside the bases.
static void new_world();
static void sanitize()
{
    for (int i = 0; i < MAX_EFFECT_BASES; i++) {
        effect_base *b = &effect_bases[i];
        if (b->category == EFFECT_CAT_PRELOAD && (unsigned)cpp_align_up_64(b->size + b->table_size) > EFFECTS_PRELOAD_SIZE) {
            b->size = rnd_in(0x40000);
            b->table_size = rnd_in(0x1000);
        }
        // node tables stay inside the arena (effect_base_set_info's large counts are compared, then cut back here)
        if (b->num_nodes > 16)
            b->num_nodes = (ushort)rnd_in(8);
        // a resident or streamed base has its data (the game sets it before either bit)
        if ((b->resident || b->streamed) && b->data == NULL)
            b->data = make_table(b->num_nodes, !b->resident);
    }
    for (int i = 0; i < NUM_STREAM_SLOTS; i++)
        if (effects_stream_slots[i] >= effects_num_bases || effects_stream_slots[i] < -1)
            effects_stream_slots[i] = -1;
    for (int i = 0; i < NUM_BIG_SLOTS; i++)
        if (effects_stream_slots_b[i] >= effects_num_bases || effects_stream_slots_b[i] < -1)
            effects_stream_slots_b[i] = -1;
    for (int i = 0; i < NUM_STREAM_SLOTS; i++)
        if (effects_stream_slots_saved[i] >= effects_num_bases || effects_stream_slots_saved[i] < -1)
            effects_stream_slots_saved[i] = -1;
    for (int i = 0; i < NUM_BIG_SLOTS; i++)
        if (effects_stream_slots_b_saved[i] >= effects_num_bases || effects_stream_slots_b_saved[i] < -1)
            effects_stream_slots_b_saved[i] = -1;
    // the Effects mempool points into its buffer (rfx_preload makes base data of destination + offset)
    if (effects_mempool.destination < effects_mem_buffer || effects_mempool.destination >= effects_mem_buffer + sizeof effects_mem_buffer
        || effects_mempool.offset > 0x100000) {
        effects_mempool.destination = effects_mem_buffer + rnd_in(0x1000);
        effects_mempool.offset = rnd_in(0x1000);
    }
    if (effects_preload_count < 0 || effects_preload_count > 4)
        effects_preload_count = rnd_in(3);
    effects_stream_slot_next &= 5;
    effects_stream_slot_b_next &= 5;
    if (arena_top > sizeof arena - 0x10000)
        new_world();   // never reuse the arena under live tables
}
static void new_world()
{
    make_fake_bases();
    cpp_effects_init_pools();
    effects_num_bases = 1 + rnd_in(rnd_in(2) ? 20 : MAX_EFFECT_BASES);
    for (int i = 0; i < MAX_EFFECT_BASES; i++)
        random_base(i);
    effects_num_names = rnd_in(2) ? rnd_in(40) : rnd_in(MAX_EFFECT_NAMES + 1);
    for (int i = 0; i < MAX_EFFECT_NAMES; i++) {
        effect_base_names[i] = NAME_POOL[rnd_in(NPOOL)];
        effect_base_record_index[i] = (ubyte)rnd_in(effects_num_bases);
        effect_base_slot[i] = rnd_in(3) ? 0xff : (ubyte)rnd_in(8);
    }
    for (int i = 0; i < MAX_EFFECT_BASES; i++)
        effect_base_stream_users[i] = rnd_in(3) ? 0 : (ubyte)rnd_in(4);
    for (int i = 0; i < NUM_STREAM_SLOTS; i++) {
        effects_stream_slots[i] = rnd_in(3) ? -1 : rnd_in(effects_num_bases);
        effects_stream_slots_saved[i] = rnd_in(3) ? -1 : rnd_in(effects_num_bases);
    }
    for (int i = 0; i < NUM_BIG_SLOTS; i++) {
        effects_stream_slots_b[i] = rnd_in(3) ? -1 : rnd_in(effects_num_bases);
        effects_stream_slots_b_saved[i] = rnd_in(3) ? -1 : rnd_in(effects_num_bases);
    }
    effects_preload_count = rnd_in(2) ? 0 : rnd_in(3);
    effects_mempool.destination = effects_mem_buffer + rnd_in(0x1000);
    effects_mempool.size = rnd_in(2) ? rnd_in(0x100000) : rnd();
    effects_mempool.offset = rnd_in(2) ? rnd_in(0x1000) : rnd();
    strcpy(effects_mempool.name, "Effects");
    strcpy(level_mempool.name, "Level");
    strcpy(summon_mempool.name, "Summon");
    effects_stream_slot_next = rnd_in(8) & 5;
    effects_stream_slot_b_next = rnd_in(8) & 5;
    effects_level_mem_mark = rnd_in(2) ? rnd_in(EFFECTS_PRELOAD_SIZE) : (int)rnd();
    effects_preload_done = rnd_in(2);
    vfx_last_mesh_instance = rnd_in(2) ? &fx_rec98_array[rnd_in(384)] : NULL;
}
static void new_script()
{
    for (int i = 0; i < 8; i++)
        S.update_seq[i] = rnd_in(3) ? 1 : rnd_in(4);
    if (rnd_in(3) == 0)
        S.update_seq[0] = 0;
    S.queue_contains = rnd_in(4) == 0;
    S.queue_add = rnd_in(4) != 0;
    S.current_pool = rnd_in(4);
    S.open_fails = rnd_in(6) == 0;
    S.read_short = rnd_in(6) == 0;
    S.hdr_nodes = (ushort)rnd_in(7);
    S.hdr_version = rnd_in(4) ? 9 : (ushort)rnd_in(12);
    S.hdr_table = rnd_in(0x1000);
    S.hdr_size = rnd_in(0x100000);
    static const char *const cats[] = { "preload", "cutscene", "level", "spell", "character", "summon", "Level", "SPELL",
                                        "bogus", "" };
    S.num_lines = rnd_in(12);
    for (int l = 0; l < S.num_lines; l++) {
        char *p = S.lines[l];
        int n = 0;
        int kind = rnd_in(10);
        if (kind == 0) {
            n += snprintf(p + n, 300 - n, "; a comment");
        } else {
            n += snprintf(p + n, 300 - n, "%s%s", rnd_in(5) ? "" : "  ", rnd_in(20) ? pick_name() : "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz.rfx");
            n += snprintf(p + n, 300 - n, rnd_in(2) ? ": " : "\t");
            n += snprintf(p + n, 300 - n, "%s", cats[rnd_in(10)]);
            int names = rnd_in(6) ? rnd_in(5) : 28 + rnd_in(8);
            for (int k = 0; k < names && n < 280; k++)
                n += snprintf(p + n, 300 - n, "%s%s", rnd_in(2) ? ", " : " ",
                              rnd_in(30) ? (rnd_in(2) ? "fx" : pick_name()) : "a_name_longer_than_forty_characters_for_the_slot.vfx");
            if (rnd_in(4) == 0)
                n += snprintf(p + n, 300 - n, " ; tail, x");
            if (rnd_in(2))
                n += snprintf(p + n, 300 - n, "\r\n");
        }
    }
}

// ---- one case ----
enum {
    F_CMD_SHOW, F_ALLOC_STREAM_BUFFER, F_ALIGN_UP_64, F_FINISH_STREAM, F_PRELOAD_BY_NAME, F_FIND_NAME, F_RFX_PRELOAD,
    F_RELEASE, F_LOAD, F_ALLOC_SLOT, F_FIND_SLOT, F_PRELOAD_SLOT_PTR, F_STREAM_SLOT_PTR, F_QUEUE_STREAM, F_GET_BASE,
    F_GET_NUM_BASES, F_FIND_BASE, F_SET_INFO, F_VFX_PRELOAD, F_BASE_RELOCATE, F_ENTRY_RELOCATE, F_PARSE_ARR_LINE,
    F_RESET_LEVEL, F_INIT_POOLS, F_SHOW_USAGE, F_INSTANCE_CREATE, F_INSTANCE_FREE, F_HASH_NAME, F_LOAD_PRELOAD_RFX,
    F_RELEASE_LEVEL_MEMORY, F_RELEASE_RANGE, F_STUB_RET1, F_ALL_RESIDENT, F_VFX_LOAD, F_BASE_IS_RESIDENT,
    F_IS_CUTSCENE_BASE, F_RELEASE_CUTSCENE_MEMORY, F_COUNT
};
static const char *const fn_names[F_COUNT] = {
    "cmd_show_effect_mem", "effect_base_alloc_stream_buffer", "align_up_64", "effect_base_finish_stream",
    "vfx_preload_by_name", "vfx_find_name", "rfx_preload", "effect_base_release", "effect_base_load",
    "effects_alloc_stream_slot", "effects_find_stream_slot", "effects_preload_slot_ptr", "effects_stream_slot_ptr",
    "effect_base_queue_stream", "effect_get_base", "effects_get_num_bases", "effects_find_base", "effect_base_set_info",
    "vfx_preload", "effect_base_relocate", "vfx_node_entry_relocate", "effects_parse_arr_line", "effects_reset_level",
    "effects_init_pools", "effects_show_memory_usage", "vfx_instance_create", "vfx_instance_free", "effects_hash_name",
    "effects_load_preload_rfx", "effects_release_level_memory", "effects_release_range", "effects_stub_ret1",
    "vfx_all_resident", "vfx_load", "effects_base_is_resident", "effect_is_cutscene_base",
    "effects_release_cutscene_memory",
};

// The arguments of one call, drawn once and used by both sides.
struct args {
    int i, j;
    unsigned u;
    ushort s1, s2;
    bool flag;
    const char *name;
    char path[128];
    const char *names25[25];
    char *ptr;
    vfx_base *base;
    vfx_instance *vi;
    int pool;
};
// The outputs a call writes outside the compared state (the test's own buffers).
struct outs {
    long long r;
    unsigned out_size, out_offset;
    int out_index, line, category;
    unsigned num;
    char name[256];
    char names[40][ARR_NAME_LEN];
};
static char fake_file[64];
static Mempool *pool_arg(int k) { return k == 0 ? NULL : k == 1 ? &level_mempool : k == 2 ? &effects_mempool : &summon_mempool; }

static void draw_args(int f, args *a)
{
    memset(a, 0, sizeof *a);
    a->i = rnd_in(5) ? rnd_in(effects_num_bases) : rnd_in(MAX_EFFECT_BASES);
    a->j = rnd_in(effects_num_names > 0 ? effects_num_names : 1);
    a->u = rnd_in(4) ? (unsigned)rnd_in(effects_num_bases + 3) : rnd();
    a->s1 = rnd_in(8) ? (ushort)rnd_in(8) : (ushort)rnd();   // a large node count only now and then
    a->s2 = rnd_in(2) ? 9 : (ushort)rnd();
    a->flag = rnd_in(2);
    const char *n = pick_name();
    a->name = n;
    snprintf(a->path, sizeof a->path, "%s%s", rnd_in(3) ? "" : "data\\effects\\", n);
    for (int k = 0; k < 25; k++)
        a->names25[k] = rnd_in(3) ? pick_name() : NULL;
    a->base = fake_bases[rnd_in(NBASES_FAKE)];
    a->vi = &fx_rec48_array[rnd_in(48)];
    a->pool = rnd_in(4);
    if (f == F_ALIGN_UP_64 || f == F_PRELOAD_SLOT_PTR || f == F_STREAM_SLOT_PTR)
        a->i = rnd_in(3) ? rnd_in(20) - 4 : (int)rnd();
    if (f == F_ALIGN_UP_64)
        a->i = rnd_in(2) ? rnd_in(0x1000) : (int)rnd();
    if (f == F_RELEASE_RANGE) {
        int k = rnd_in(4);
        a->ptr = k == 0 ? effects_mem_buffer + rnd_in(0x511240) : k == 1 ? effects_stream_buffer : k == 2 ? arena + rnd_in(0x8000) : effects_mem_buffer;
        a->j = rnd_in(3) ? rnd_in(0x600000) : (int)rnd();
    }
    if (f == F_BASE_RELOCATE || f == F_ENTRY_RELOCATE) {
        a->ptr = rnd_in(4) ? scratch + rnd_in(0x100) : NULL;
        effect_base *b = (effect_base *)scratch;
        memset(scratch, 0, sizeof scratch);
        b->num_nodes = (ushort)rnd_in(rnd_in(8) ? 8 : 33);
        b->data = scratch + 0x40;
        for (int k = 0; k < 32; k++) {
            ((int *)(scratch + 0x40))[2 * k] = (int)rnd();
            ((unsigned *)(scratch + 0x40))[2 * k + 1] = rnd_in(4) ? (unsigned)rnd_in(0x80) : 0;
        }
    }
    if (f == F_INSTANCE_FREE && rnd_in(4) == 0)
        a->vi = (vfx_instance *)&fx_rec48_array[rnd_in(48)];
}

static long long run(int f, const args &a, outs *o, bool rust)
{
    memset(o, 0, sizeof *o);
    o->line = 7;
    o->category = 99;
    memset(o->names, 'z', sizeof o->names);
    memset(o->name, 'z', sizeof o->name);
    unsigned *osz = &o->out_size, *oof = &o->out_offset;
    switch (f) {
    case F_CMD_SHOW: rust ? rs_effect_mem_cmd_show_effect_mem() : cpp_cmd_show_effect_mem(); return 0;
    case F_ALLOC_STREAM_BUFFER:
        return (long long)(rust ? rs_effect_mem_effect_base_alloc_stream_buffer(a.i) : cpp_effect_base_alloc_stream_buffer(a.i));
    case F_ALIGN_UP_64: return rust ? rs_effect_mem_align_up_64(a.i) : cpp_align_up_64(a.i);
    case F_FINISH_STREAM: rust ? rs_effect_mem_effect_base_finish_stream(a.i) : cpp_effect_base_finish_stream(a.i); return 0;
    case F_PRELOAD_BY_NAME: return rust ? rs_effect_mem_vfx_preload_by_name(a.path) : cpp_vfx_preload_by_name(a.path);
    case F_FIND_NAME: {
        const char *p = rnd_in(20) ? a.path : NULL;
        return rust ? rs_effect_mem_vfx_find_name(a.flag ? a.path : p) : cpp_vfx_find_name(a.flag ? a.path : p);
    }
    case F_RFX_PRELOAD: return rust ? rs_effect_mem_rfx_preload(a.i) : cpp_rfx_preload(a.i);
    case F_RELEASE: rust ? rs_effect_mem_effect_base_release(a.i) : cpp_effect_base_release(a.i); return 0;
    case F_LOAD: return rust ? rs_effect_mem_effect_base_load(a.i) : cpp_effect_base_load(a.i);
    case F_ALLOC_SLOT: return rust ? rs_effect_mem_effects_alloc_stream_slot(a.i) : cpp_effects_alloc_stream_slot(a.i);
    case F_FIND_SLOT: return rust ? rs_effect_mem_effects_find_stream_slot(a.i) : cpp_effects_find_stream_slot(a.i);
    case F_PRELOAD_SLOT_PTR: return (long long)(rust ? rs_effect_mem_effects_preload_slot_ptr(a.i) : cpp_effects_preload_slot_ptr(a.i));
    case F_STREAM_SLOT_PTR: return (long long)(rust ? rs_effect_mem_effects_stream_slot_ptr(a.i) : cpp_effects_stream_slot_ptr(a.i));
    case F_QUEUE_STREAM: {
        int idx = a.flag ? a.i : (int)a.u - 2;
        return rust ? rs_effect_mem_effect_base_queue_stream(idx, osz, oof, a.s1 & 1, pool_arg(a.pool))
                    : cpp_effect_base_queue_stream(idx, osz, oof, a.s1 & 1, pool_arg(a.pool));
    }
    case F_GET_BASE: return (long long)(rust ? rs_effect_mem_effect_get_base(a.j) : cpp_effect_get_base(a.j));
    case F_GET_NUM_BASES: return rust ? rs_effect_mem_effects_get_num_bases() : cpp_effects_get_num_bases();
    case F_FIND_BASE: return rust ? rs_effect_mem_effects_find_base(a.name) : cpp_effects_find_base(a.name);
    case F_SET_INFO: {
        rust ? rs_effect_mem_effect_base_set_info(a.u, a.s1, a.j * 37 - 5, (int)(a.u * 2654435761u), a.s2)
             : cpp_effect_base_set_info(a.u, a.s1, a.j * 37 - 5, (int)(a.u * 2654435761u), a.s2);
        return 0;
    }
    case F_VFX_PRELOAD:
        return (long long)(rust ? rs_effect_mem_vfx_preload(a.path, a.flag ? &o->out_index : NULL)
                                : cpp_vfx_preload(a.path, a.flag ? &o->out_index : NULL));
    case F_BASE_RELOCATE: {
        effect_base *b = (effect_base *)scratch;
        rust ? rs_effect_mem_effect_base_relocate(b, a.ptr, arena + 0x40)
             : static_cast<effect_base_em_cpp *>(b)->cpp_relocate(a.ptr, arena + 0x40);
        return 0;
    }
    case F_ENTRY_RELOCATE: {
        vfx_node_entry *e = (vfx_node_entry *)(scratch + 0x40 + 8 * (a.j & 31));
        rust ? rs_effect_mem_vfx_node_entry_relocate(e, a.ptr, arena + 0x80)
             : static_cast<vfx_node_entry_em_cpp *>(e)->cpp_relocate(a.ptr, arena + 0x80);
        return 0;
    }
    case F_PARSE_ARR_LINE:
        return rust ? rs_effect_mem_effects_parse_arr_line((File *)fake_file, &o->line, o->name, &o->category, &o->num, (char *)o->names)
                    : cpp_effects_parse_arr_line((File *)fake_file, &o->line, o->name, &o->category, &o->num, o->names);
    case F_RESET_LEVEL: rust ? rs_effect_mem_effects_reset_level() : cpp_effects_reset_level(); return 0;
    case F_INIT_POOLS: rust ? rs_effect_mem_effects_init_pools() : cpp_effects_init_pools(); return 0;
    case F_SHOW_USAGE: rust ? rs_effect_mem_effects_show_memory_usage() : cpp_effects_show_memory_usage(); return 0;
    case F_INSTANCE_CREATE:
        return (long long)(rust ? rs_effect_mem_vfx_instance_create(a.base, a.i - 3, a.flag) : cpp_vfx_instance_create(a.base, a.i - 3, a.flag));
    case F_INSTANCE_FREE: rust ? rs_effect_mem_vfx_instance_free(a.vi) : cpp_vfx_instance_free(a.vi); return 0;
    case F_HASH_NAME: return rust ? rs_effect_mem_effects_hash_name(a.path) : cpp_effects_hash_name(a.path);
    case F_LOAD_PRELOAD_RFX: return rust ? rs_effect_mem_effects_load_preload_rfx() : cpp_effects_load_preload_rfx();
    case F_RELEASE_LEVEL_MEMORY: rust ? rs_effect_mem_effects_release_level_memory() : cpp_effects_release_level_memory(); return 0;
    case F_RELEASE_RANGE: rust ? rs_effect_mem_effects_release_range(a.ptr, a.j) : cpp_effects_release_range(a.ptr, a.j); return 0;
    case F_STUB_RET1: return rust ? rs_effect_mem_effects_stub_ret1() : cpp_effects_stub_ret1();
    case F_ALL_RESIDENT:
        return rust ? rs_effect_mem_vfx_all_resident((const char **)a.names25) : cpp_vfx_all_resident((const char **)a.names25);
    case F_VFX_LOAD: return (long long)(rust ? rs_effect_mem_vfx_load(a.path, a.i - 2) : cpp_vfx_load(a.path, a.i - 2));
    case F_BASE_IS_RESIDENT: return rust ? rs_effect_mem_effects_base_is_resident(a.name) : cpp_effects_base_is_resident(a.name);
    case F_IS_CUTSCENE_BASE: return rust ? rs_effect_mem_effect_is_cutscene_base(a.j) : cpp_effect_is_cutscene_base(a.j);
    case F_RELEASE_CUTSCENE_MEMORY:
        rust ? rs_effect_mem_effects_release_cutscene_memory() : cpp_effects_release_cutscene_memory();
        return 0;
    }
    return 0;
}

// printf's output of one side (stdout goes to a file).
static FILE *out_file;
static long out_mark;
static void out_begin()
{
    fflush(stdout);
    out_mark = ftell(stdout);
}
static size_t out_end(char *buf, size_t cap)
{
    fflush(stdout);
    long end = ftell(stdout);
    size_t n = (size_t)(end - out_mark);
    if (n > cap)
        n = cap;
    FILE *r = fopen("build/effect_mem-difftest/stdout.txt", "rb");
    if (!r)
        return 0;
    fseek(r, out_mark, SEEK_SET);
    n = fread(buf, 1, n, r);
    fclose(r);
    fseek(stdout, out_mark, SEEK_SET);   // the next side writes over it
    return n;
}

static unsigned long long calls[F_COUNT], diffs[F_COUNT];

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    rng_state = 0x9e3779b97f4a7c15ull ^ (uint64_t)(argc > 2 ? atoll(argv[2]) : 1);
    bool trace = argc > 3 && !strcmp(argv[3], "trace");
    if (!freopen("build/effect_mem-difftest/stdout.txt", "w+b", stdout)) {
        fprintf(stderr, "cannot redirect stdout\n");
        return 2;
    }
    setvbuf(stdout, NULL, _IOFBF, 1 << 16);
    size_t tb = total_bytes();
    st_before = (unsigned char *)malloc(tb);
    st_cpp = (unsigned char *)malloc(tb);
    static char log_cpp[sizeof call_log], out_cpp[1 << 15], out_rs[1 << 15];
    unsigned long long total_diffs = 0;
    new_world();
    for (long c = 0; c < cases; c++) {
        if (c % 500 == 0)
            new_world();
        else if (rnd_in(40) == 0)
            random_base(rnd_in(MAX_EFFECT_BASES));
        sanitize();
        new_script();
        // weighted: the pool functions more often, so live instances build up
        int f = rnd_in(4) == 0 ? (rnd_in(2) ? F_INSTANCE_CREATE : F_INSTANCE_FREE) : rnd_in(F_COUNT);
        if (f == F_INIT_POOLS && rnd_in(4))
            f = F_GET_BASE;
        args a;
        draw_args(f, &a);
        uint64_t rng_keep = rng_state;
        outs oc, orr;
        if (trace)
            fprintf(stderr, "case %ld %s\n", c, fn_names[f]);

        save(st_before);
        script_reset();
        log_len = 0;
        out_begin();
        long long rc = run(f, a, &oc, false);
        size_t nc = out_end(out_cpp, sizeof out_cpp);
        memcpy(log_cpp, call_log, log_len);
        size_t lc = log_len;
        save(st_cpp);

        load(st_before);
        rng_state = rng_keep;
        script_reset();
        log_len = 0;
        out_begin();
        long long rr = run(f, a, &orr, true);
        size_t nr = out_end(out_rs, sizeof out_rs);

        calls[f]++;
        char why[512];
        why[0] = 0;
        size_t off = 0;
        const char *d = diff_state(st_cpp, &off);
        if (rr != rc)
            snprintf(why, sizeof why, "result rs %llx cpp %llx", (unsigned long long)rr, (unsigned long long)rc);
        else if (d)
            snprintf(why, sizeof why, "state %s +0x%zx", d, off);
        else if (lc != log_len || memcmp(log_cpp, call_log, lc))
            snprintf(why, sizeof why, "call log rs [%.*s] cpp [%.*s]", (int)(log_len < 200 ? log_len : 200), call_log,
                     (int)(lc < 200 ? lc : 200), log_cpp);
        else if (nc != nr || memcmp(out_cpp, out_rs, nc))
            snprintf(why, sizeof why, "printf output rs [%.*s] cpp [%.*s]", (int)(nr < 120 ? nr : 120), out_rs, (int)(nc < 120 ? nc : 120), out_cpp);
        else if (memcmp(&oc, &orr, sizeof oc))
            snprintf(why, sizeof why, "outputs");
        if (why[0]) {
            if (diffs[f]++ < 5)
                fprintf(stderr, "case %ld %s: %s\n", c, fn_names[f], why);
            total_diffs++;
        }
        load(st_cpp);   // the game goes on with the C++ side's state
        if (trace)
            for (int i = 0; i < MAX_EFFECT_BASES; i++) {
                effect_base *b = &effect_bases[i];
                if (!b->data)
                    continue;
                for (int n = 0; n < b->num_nodes; n++) {
                    unsigned v = *(unsigned *)(b->data + 8 * n + 4);
                    if (v && (int)v > (int)(size_t)b->data && (v < (unsigned)(size_t)arena || v >= (unsigned)(size_t)(arena + sizeof arena)))
                        fprintf(stderr, "case %ld %s: base %d data %p node %d = %08x (res %d str %d)\n", c, fn_names[f], i, b->data, n, v, b->resident, b->streamed);
                }
            }
    }
    fprintf(stderr, "effect_mem difftest: %llu differences in %ld cases\n", total_diffs, cases);
    for (int f = 0; f < F_COUNT; f++)
        fprintf(stderr, "  %-34s %llu calls %llu differences\n", fn_names[f], calls[f], diffs[f]);
    fprintf(stderr, "  events: parse 33 names %llu, parse long token %llu\n", rs_effect_mem_counters[F_COUNT],
            rs_effect_mem_counters[F_COUNT + 1]);
    return total_diffs ? 1 : 0;
}
