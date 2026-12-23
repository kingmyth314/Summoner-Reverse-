// [Debug] TableImage=1: an image of the tables the parsers and loaders fill (Rust port round 12, step 0 device 5,
// helper_b, 2026-12-20; src/rust/notes/table_image.md). Not original code.
//
// A parser cannot run twice, so the Rust check mode does not cover it. This writes, after GameInit (the first
// exp_frame_end) and after every level load (exp_level_loaded), one hash per table and, for every table whose hash
// changed since its last point, one hash per record, to agent\tableimage.txt ([Debug] TableImageFile). Compare two
// files with tools/table-image-diff.mjs. [Debug] TableImageDump=NAME,NAME or "all" adds each record's fields
// ("D" lines) for those tables, so the diff names the field. [Debug] TableImageEvery=N adds a point every N frames of
// a repeatable run (exp_repro_frame), for the loaders that run neither at start nor at a level load (cutscenes,
// credits, the item cameras).
//
// A record is hashed field by field from clang's __builtin_dump_struct of its C++ type: names for free, padding never
// read. Numbers in decimal (floats exactly), char arrays to their NUL, arrays element by element (each element type
// in the registry below: an unregistered one is an "?unreg" value and an error line in the log, never a silent skip),
// a char * as its text when it points into a registered range or the exe image ("str?" when it does not: never
// followed), any other pointer as "&table[i]+off" (a registered table or pool), "&S:0xADDR+off" (the exe image, by
// the address table: the Sum.exe address, the same in every build), "fn" (function pointers: C++ and Rust differ by
// design), or "ptr?" (anything else, counted per table: the image says how many). Members named _unk* inside a union
// are skipped (they alias a pointer of the same union). FNV-1a 64 over "path=value" lines.
//
// Off by default; with the key at 0 the cost is one test per frame. Allocates with malloc only (the game's operator
// new uses the current memory pool).

#include <windows.h>
#include <stdio.h>
#include <string.h>
#include <stdarg.h>
#include <stdlib.h>
#include <ctype.h>
#include "modern/modern.h"

// --retire table_image (RUST_TABLE_IMAGE_RETIRED, round 14): the C++ writer leaves the exe; the Rust one writes alone.
#ifndef RUST_TABLE_IMAGE_RETIRED

// Round 14 stage 1 (2026-12-22): with the Rust writer (RUST_TABLE_IMAGE) this file is the C++ writer, kept whole as the
// reference; modern/rust_table_image.cpp defines the public names and calls these under [Debug] RustTraces 0 and 2.
#ifdef RUST_TABLE_IMAGE
#define modern_table_image_frame cpp_modern_table_image_frame
#define modern_table_image_level cpp_modern_table_image_level
#endif

#if defined(MODERN_BUILD) && defined(_WIN64) && defined(FIXED_BUILD)

#include "experimental/experimental.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/os/memory.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/snd/snd.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/skeleton.h"
#include "engine/objects/items.h"
#include "engine/spells/spells.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/gamesound/gamesound.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/unnamed_phoenix_0x497ac0.h"
#include "engine/ai/unnamed_serpent_0x495290.h"
#include "engine/ai/unnamed_giant_salamanka_0x4c8030.h"
#include "engine/ai/pathfinding.h"
#include "engine/camera/camera_sequence.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/conversation.h"
#include "summoner/automap.h"
#include "summoner/level_info.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "summoner/interface/interface.h"

// ---- the globals that no header declares (definitions: the units named) ----
extern char *credits_lines;                  // game/new_credits.cpp
extern int credits_line_count;
extern StringPool feedback_string_pool;      // game/gamesound.cpp
extern char events_string_buffer[0x8400];    // game/level_scripts.cpp
extern StringPool events_string_pool;
extern StringPool script_filenames_string_pool;
extern StringPool level_script_stringpool;
extern int events_int_pool_offset;
extern int quest_count;
extern int navpoint_count;
extern int script_object_count;
extern int level_item_count;
extern NoRlsAllocPool cutscene_alloc_pool;   // game/unnamed_cutscene_0x434900.cpp
extern new_icam_table inventory_cameras;     // game/new_inventory.cpp
extern new_icam_table status_cameras;        // game/new_status.cpp
extern unsigned char buysell_cameras[0x3628];// game/new_buysell.cpp
extern int pf_mem_size;                      // game/pathfinding.cpp
extern short *pf_word_pool;
extern pf_cell *pf_cell_pool;
extern pf_vis_node *pf_vis_node_pool;
extern pf_vis_node **pf_link_pool;
extern pf_bsp *pf_bsp_pool;
extern pf_grid_row *pf_grid_row_pool;
extern pf_grid_cell *pf_grid_cell_pool;
extern pf_edge **pf_edge_ref_pool;
extern int *pf_dword_pool;
extern StringPool cutscene_script_stringpool;// game/unnamed_cutscene_script_0x4ed050.cpp
extern StringPool charinfo_script_anim_pool; // game/characterinfo.cpp
extern StringPool ca_string_pool;            // vsdk/character.cpp
extern level_effect level_effects[];         // game/level_scripts_common.cpp
extern int level_effect_count;
extern level_ambient level_ambients[0x80];
extern int level_ambient_count;
extern level_trigger level_triggers[];
extern int level_trigger_count;
extern shopkeeper level_shopkeepers[];
extern int level_shopkeeper_count;
extern shop_item level_shop_items[];
extern int level_shop_item_count;
extern lc_entry lc_entries[50];
extern int lc_entry_count;
extern float level_fog_near, level_fog_far;
extern bool level_is_town;
extern char level_mempool_buffer[];          // game/s3d.cpp

// ---- FNV-1a 64 ----
typedef unsigned long long u64;
static const u64 FNV0 = 0xcbf29ce484222325ull;
static inline u64 fnv(u64 h, const void *p, size_t n)
{
    const unsigned char *b = (const unsigned char *)p;
    for (size_t i = 0; i < n; i++)
        h = (h ^ b[i]) * 0x100000001b3ull;
    return h;
}

// ---- settings and state ----
static int ti_state;          // 0 unread, 1 on, -1 off
static FILE *ti_file;
static char ti_dump_names[512];
static int ti_every;
static int ti_point;
static int ti_errors;         // unregistered types (logged once each)
static int ti_verbose;        // [Debug] TableImageVerbose=1: a log line before each table (to find a walker that faults)

static bool want_dump(const char *table)
{
    if (!ti_dump_names[0])
        return false;
    if (!strcmp(ti_dump_names, "all"))
        return true;
    size_t n = strlen(table);
    for (const char *p = ti_dump_names; (p = strstr(p, table)) != NULL; p += n)
        if ((p == ti_dump_names || p[-1] == ',') && (p[n] == 0 || p[n] == ','))
            return true;
    return false;
}

// ---- ranges: tables, pools and buffers a pointer can point into (rebuilt at every point) ----
struct ti_range { const char *name; unsigned long long lo, hi; size_t stride; bool mempool; };
static ti_range ranges[256];
static int num_ranges;
static unsigned long long image_lo, image_hi;

static void range_add(const char *name, const void *p, size_t size, size_t stride)
{
    if (!p || !size || num_ranges == (int)(sizeof ranges / sizeof ranges[0]))
        return;
    ti_range &r = ranges[num_ranges++];
    r.name = name;
    r.lo = (unsigned long long)(size_t)p;
    r.hi = r.lo + size;
    r.stride = stride;
    r.mempool = false;
}

static const ti_range *range_find(unsigned long long a)
{
    // the innermost (smallest) range that holds it: a table inside a pool wins
    const ti_range *best = NULL;
    for (int i = 0; i < num_ranges; i++)
        if (a >= ranges[i].lo && a < ranges[i].hi && (!best || ranges[i].hi - ranges[i].lo < best->hi - best->lo))
            best = &ranges[i];
    return best;
}

// The address table (the exe's .addr, as modern/host.cpp reads it): this exe's address -> the Sum.exe address.
struct addr_rev { unsigned long long va; unsigned int orig, size; };
static addr_rev *rev;
static int num_rev;

static void load_rev()
{
    char path[MAX_PATH];
    GetModuleFileNameA(NULL, path, MAX_PATH);
    char *dot = strrchr(path, '.');
    if (!dot)
        return;
    strcpy(dot, ".addr");
    FILE *f = fopen(path, "r");
    if (!f)
        return;
    long long slide = (long long)(size_t)GetModuleHandleA(NULL) - 0x400000;
    int cap = 16384;
    rev = (addr_rev *)malloc(cap * sizeof(addr_rev));
    unsigned int orig, size;
    unsigned long long va;
    while (rev && fscanf(f, "%x %x %I64x", &orig, &size, &va) == 3) {
        if (num_rev == cap)
            rev = (addr_rev *)realloc(rev, (cap *= 2) * sizeof(addr_rev));
        if (rev) {
            rev[num_rev].va = va + slide;
            rev[num_rev].orig = orig;
            rev[num_rev].size = size ? size : 1;
            num_rev++;
        }
    }
    fclose(f);
    if (rev)
        qsort(rev, num_rev, sizeof(addr_rev), [](const void *a, const void *b) {
            unsigned long long x = ((const addr_rev *)a)->va, y = ((const addr_rev *)b)->va;
            return x < y ? -1 : x > y;
        });
}

static const addr_rev *rev_find(unsigned long long a)
{
    int lo = 0, hi = num_rev;
    while (lo < hi) {
        int mid = (lo + hi) / 2;
        if (rev[mid].va <= a)
            lo = mid + 1;
        else
            hi = mid;
    }
    if (lo == 0)
        return NULL;
    const addr_rev &r = rev[lo - 1];
    return a - r.va < r.size ? &r : NULL;
}

// ---- the current record ----
static u64 rec_hash;
static FILE *rec_dump;                 // D lines go here when set
static const char *rec_table;
static int rec_index;
static int rec_fallbacks;              // ptr? / str? in this table
static unsigned long long fb_addr;     // the last one's address (D lines only)
static const char *rec_skip;           // comma list of leaf names this table skips
static char path[1024];
static int path_len[32];
static int path_depth;
static bool path_union[32];

static bool skipped(const char *name)
{
    if (!rec_skip)
        return false;
    // "X.*": everything under the member X of the record (its nested fields)
    for (const char *p = rec_skip; (p = strstr(p, ".*")) != NULL; p += 2) {
        const char *b = p;
        while (b > rec_skip && b[-1] != ',') b--;
        size_t l = (size_t)(p - b);
        if (!strncmp(path, b, l) && (path[l] == 0 || path[l] == '.'))
            return true;
    }
    size_t n = strlen(name);
    for (const char *p = rec_skip; (p = strstr(p, name)) != NULL; p += n)
        if ((p == rec_skip || p[-1] == ',') && (p[n] == 0 || p[n] == ','))
            return true;
    return false;
}

static void emit(const char *name, const char *value)
{
    char line[1400];
    int n;
    if (path[0])
        n = _snprintf(line, sizeof line - 1, "%s.%s=%s", path, name, value);
    else
        n = _snprintf(line, sizeof line - 1, "%s=%s", name, value);
    if (n < 0 || n > (int)sizeof line - 2)
        n = (int)sizeof line - 2;
    line[n] = 0;
    rec_hash = fnv(rec_hash, line, n);
    rec_hash = fnv(rec_hash, "\n", 1);
    if (rec_dump) {
        // D <table> <index> <path> <value>: the path has no blanks; the value is the rest of the line
        char *eq = strchr(line, '=');
        *eq = 0;
        if (fb_addr)
            fprintf(rec_dump, "D %s %d %s %s @%llx\n", rec_table, rec_index, line, eq + 1, fb_addr);
        else
            fprintf(rec_dump, "D %s %d %s %s\n", rec_table, rec_index, line, eq + 1);
    }
    fb_addr = 0;
}

static void path_push(const char *name, bool is_union)
{
    if (path_depth >= 31)
        return;
    path_len[path_depth] = (int)strlen(path);
    path_union[path_depth] = is_union;
    path_depth++;
    size_t l = strlen(path);
    _snprintf(path + l, sizeof path - l - 1, "%s%s", l ? "." : "", name);
}

static void path_pop()
{
    if (path_depth > 0)
        path[path_len[--path_depth]] = 0;
}

static bool in_union()
{
    for (int i = 0; i < path_depth; i++)
        if (path_union[i])
            return true;
    return false;
}

// A pointer that resolves nowhere: "ptr?" / "str?", counted, and its address on the D line only (not hashed). Inside a
// union it is "alias" and not counted: another member of the union reads the same bytes (ItemType's armour textures
// over the weapon block).
static int raw_unresolved;    // the current field is "~name" in the table's list (2: a value outside a table)
static char raw_text[24];
static const char *fallback(const char *what, unsigned long long a)
{
    if (raw_unresolved == 2) {
        _snprintf(raw_text, sizeof raw_text, "raw:%llx", a);
        return raw_text;
    }
    if (in_union())
        return "alias";
    if (raw_unresolved) {
        // a value that is not an address in this field (the 64-bit build reads more than the file wrote): as a number
        _snprintf(raw_text, sizeof raw_text, "raw:%llx", a);
        return raw_text;
    }
    rec_fallbacks++;
    fb_addr = a;
    return what;
}

// a string: its text when the pointer is in a known range or the image (never a wild pointer)
static void fmt_str(char *out, size_t n, const char *s)
{
    if (!s) {
        _snprintf(out, n, "null");
        return;
    }
    unsigned long long a = (unsigned long long)(size_t)s, hi = 0;
    const ti_range *r = range_find(a);
    if (r)
        hi = r->hi;
    else if (a >= image_lo && a < image_hi)
        hi = image_hi;
    if (!hi) {
        _snprintf(out, n, "%s", fallback("str?", a));
        return;
    }
    size_t o = 0;
    out[o++] = '"';
    for (unsigned long long p = a; p < hi && o + 6 < n; p++) {
        unsigned char c = *(const unsigned char *)(size_t)p;
        if (!c)
            break;
        if (c < 0x21 || c > 0x7e || c == '"' || c == '\\')
            o += _snprintf(out + o, n - o, "\\x%02x", c);
        else
            out[o++] = (char)c;
    }
    out[o++] = '"';
    out[o] = 0;
}

static void fmt_ptr(char *out, size_t n, const void *p)
{
    unsigned long long a = (unsigned long long)(size_t)p;
    if (!a) {
        _snprintf(out, n, "0");
        return;
    }
    const ti_range *r = range_find(a);
    // a "~" field (numbers or pointers): only a table's record counts as a pointer (a number that falls into a memory pool
    // would name another offset in another build: pf_bsp's data, Observed 2026-12-20)
    if (raw_unresolved && (!r || !r->stride)) {
        // two 32-bit values in the 64-bit field (pf_bsp's data: 0x011e8260_011e9c28): each half against the tables
        const ti_range *h[2] = { range_find(a & 0xffffffffull), range_find(a >> 32) };
        if ((h[0] && h[0]->stride) || (h[1] && h[1]->stride)) {
            size_t k = 0;
            for (int i = 0; i < 2; i++) {
                unsigned long long v = i ? a >> 32 : a & 0xffffffffull;
                if (h[i] && h[i]->stride)
                    k += _snprintf(out + k, n - k, "%s&%s[%llu]+%llu", i ? ":" : "h:", h[i]->name, (v - h[i]->lo) / h[i]->stride, (v - h[i]->lo) % h[i]->stride);
                else
                    k += _snprintf(out + k, n - k, "%s%llx", i ? ":" : "h:", v);
            }
            return;
        }
        raw_unresolved = 2;
        _snprintf(out, n, "%s", fallback("ptr?", a));
        raw_unresolved = 1;
        return;
    }
    if (r) {
        unsigned long long off = a - r->lo;
        if (r->stride)
            _snprintf(out, n, "&%s[%llu]+%llu", r->name, off / r->stride, off % r->stride);
        else
            _snprintf(out, n, "&%s+%llu", r->name, off);
        return;
    }
    if (a >= image_lo && a < image_hi) {
        const addr_rev *v = rev_find(a);
        if (v)
            _snprintf(out, n, "&S:0x%x+%llu", v->orig, a - v->va);
        else
            _snprintf(out, n, "img");   // our own data (no Sum.exe address): position-dependent, not hashed further
        return;
    }
    _snprintf(out, n, "%s", fallback("ptr?", a));
}

// ---- the element-type registry (arrays inside records) ----
static int ti_cb(const char *fmt, ...);
struct ti_type { const char *name; size_t size; char kind; void (*dump)(const void *); };
#define TI_P(N, T, K) { N, sizeof(T), K, NULL },
#define TI_S(T) { #T, sizeof(T), 's', [](const void *p) { __builtin_dump_struct((const T *)p, &ti_cb); } },
static const ti_type ti_types[] = {
    TI_P("char", char, 'c') TI_P("signed char", signed char, 'i') TI_P("unsigned char", unsigned char, 'x')
    TI_P("ubyte", unsigned char, 'x') TI_P("BYTE", unsigned char, 'x') TI_P("sbyte", signed char, 'i')
    TI_P("short", short, 'i') TI_P("unsigned short", unsigned short, 'u') TI_P("ushort", unsigned short, 'u')
    TI_P("WORD", unsigned short, 'u') TI_P("int", int, 'i') TI_P("unsigned int", unsigned int, 'u')
    TI_P("uint", unsigned int, 'u') TI_P("DWORD", unsigned long, 'u') TI_P("long", long, 'i')
    TI_P("unsigned long", unsigned long, 'u') TI_P("ulong", unsigned long, 'u') TI_P("long long", long long, 'i')
    TI_P("unsigned long long", unsigned long long, 'u') TI_P("float", float, 'f') TI_P("double", double, 'd')
    TI_P("bool", bool, 'b') TI_P("BOOL", int, 'i')
    TI_S(xp_level_gain) TI_S(quaternion) TI_S(ca_trigger) TI_S(GameTimer) TI_S(vector3) TI_S(vector2) TI_S(matrix) TI_S(boss_attack) TI_S(sound_ref) TI_S(item_mod) TI_S(item_stat_mod)
    TI_S(script_action) TI_S(cutscene_camera_sequence) TI_S(rect2d) TI_S(item_charge_effect) TI_S(item_triggered_effect)
    TI_S(cutscene_effect) TI_S(cutscene_shot_effect) TI_S(cutscene_minitrack) TI_S(cutscene_fog) TI_S(cutscene_visset) TI_S(cutscene_fade)
};

static const ti_type *type_find(const char *name, size_t n)
{
    for (const ti_type &t : ti_types)
        if (strlen(t.name) == n && !memcmp(t.name, name, n))
            return &t;
    return NULL;
}

static void unregistered(const char *type)
{
    // logged once per type name
    static char seen[4096];
    if (strstr(seen, type))
        return;
    size_t l = strlen(seen);
    _snprintf(seen + l, sizeof seen - l - 1, "|%s", type);
    ti_errors++;
    modern_log("table image: ERROR: unregistered element type \"%s\" (table %s, field %s): add it to ti_types", type,
               rec_table, path);
}

// A pointer into a pool (a range without records: items_alloc_pool, cutscene_alloc_pool, the memory pools) to a
// registered record type is written as that record, inline ("name=->" and its fields): what it points to, not where
// (an offset in a pool would do too, but this also names the fields). Pointers into tables stay "&table[i]".
static int follow_depth;
static bool try_follow(const char *type, size_t tlen, const char *name, const void *p)
{
    if (!p || follow_depth >= 3)
        return false;
    char base[160];
    if (tlen >= sizeof base)
        return false;
    memcpy(base, type, tlen);
    base[tlen] = 0;
    char *star = strrchr(base, '*');
    if (!star)
        return false;
    *star = 0;
    size_t n = strlen(base);
    while (n && base[n - 1] == ' ') base[--n] = 0;
    const char *b = base;
    if (!strncmp(b, "const ", 6)) b += 6;
    if (!strncmp(b, "struct ", 7)) b += 7;
    if (!strncmp(b, "class ", 6)) b += 6;
    if (strchr(b, '*') || strchr(b, '('))
        return false;
    const ti_type *t = type_find(b, strlen(b));
    if (!t || t->kind != 's')
        return false;
    unsigned long long a = (unsigned long long)(size_t)p;
    const ti_range *r = range_find(a);
    if (!r || r->stride || a + t->size > r->hi)
        return false;
    emit(name, "->");
    path_push(name, false);
    follow_depth++;
    t->dump(p);
    follow_depth--;
    path_pop();
    return true;
}

static void fmt_prim(char *out, size_t n, const ti_type *t, const void *p)
{
    switch (t->kind) {
    case 'c': case 'i':
        if (t->size == 1) _snprintf(out, n, "%d", *(const signed char *)p);
        else if (t->size == 2) _snprintf(out, n, "%d", *(const short *)p);
        else if (t->size == 4) _snprintf(out, n, "%d", *(const int *)p);
        else _snprintf(out, n, "%lld", *(const long long *)p);
        break;
    case 'x': case 'u': case 'b':
        if (t->size == 1) _snprintf(out, n, "%u", *(const unsigned char *)p);
        else if (t->size == 2) _snprintf(out, n, "%u", *(const unsigned short *)p);
        else if (t->size == 4) _snprintf(out, n, "%u", *(const unsigned int *)p);
        else _snprintf(out, n, "%llu", *(const unsigned long long *)p);
        break;
    case 'f': _snprintf(out, n, "%.9g", (double)*(const float *)p); break;
    case 'd': _snprintf(out, n, "%.17g", *(const double *)p); break;
    }
}

// An array field: "BASE[N][M] name" at p.
static void do_array(const char *type, const char *name, const void *p)
{
    // also a single record that is not trivially copyable (vector3 has its own copy constructor): clang passes it
    // as "*%p" like an array, with no [N] in its type
    const char *br = strchr(type, '[');
    bool single = !br;
    size_t blen = single ? strlen(type) : (size_t)(br - type);
    while (blen && type[blen - 1] == ' ')
        blen--;
    const char *base = type;
    if (blen > 6 && !memcmp(base, "const ", 6)) { base += 6; blen -= 6; }
    if (blen > 7 && !memcmp(base, "struct ", 7)) { base += 7; blen -= 7; }
    if (blen > 6 && !memcmp(base, "class ", 6)) { base += 6; blen -= 6; }
    size_t count = 1, last = 1;
    for (const char *d = br; d && *d == '['; d = strchr(d + 1, '[')) {
        last = strtoul(d + 1, NULL, 10);
        count *= last;
        if (!strchr(d + 1, '['))
            break;
    }
    char buf[1200];
    const unsigned char *b = (const unsigned char *)p;
    if (memchr(base, '*', blen) || memchr(base, '(', blen)) {
        // an array of pointers
        bool p32 = strstr(type, "__uptr") || strstr(type, "__ptr32");
        bool fn = memchr(base, '(', blen) != NULL;
        bool str = !fn && (!memcmp(base, "char", 4) || !memcmp(base, "unsigned char", 13) || !memcmp(base, "signed char", 11));
        size_t es = p32 ? 4 : 8;
        for (size_t i = 0; i < count; i++) {
            const void *v = p32 ? (const void *)(size_t)*(const unsigned int *)(b + i * es) : *(const void *const *)(b + i * es);
            char nm[200];
            _snprintf(nm, sizeof nm, "%s[%zu]", name, i);
            if (fn) emit(nm, v ? "fn" : "0");
            else if (str) { fmt_str(buf, sizeof buf, (const char *)v); emit(nm, buf); }
            else if (!try_follow(base, blen, nm, v)) { fmt_ptr(buf, sizeof buf, v); emit(nm, buf); }
        }
        return;
    }
    const ti_type *t = type_find(base, blen);
    if (!t) {
        char tn[200];
        _snprintf(tn, sizeof tn, "%.*s", (int)blen, base);
        unregistered(tn);
        emit(name, "?unreg");
        return;
    }
    if (t->kind == 'c') {
        // char rows: each row of the last dimension up to its NUL
        for (size_t r = 0; r < count / last; r++) {
            size_t o = 0;
            buf[o++] = '"';
            for (size_t i = 0; i < last && o + 6 < sizeof buf; i++) {
                unsigned char c = b[r * last + i];
                if (!c) break;
                if (c < 0x21 || c > 0x7e || c == '"' || c == '\\') o += _snprintf(buf + o, sizeof buf - o, "\\x%02x", c);
                else buf[o++] = (char)c;
            }
            buf[o++] = '"';
            buf[o] = 0;
            char nm[200];
            if (count == last) _snprintf(nm, sizeof nm, "%s", name);
            else _snprintf(nm, sizeof nm, "%s[%zu]", name, r);
            emit(nm, buf);
        }
        return;
    }
    if (t->kind == 's') {
        for (size_t i = 0; i < count; i++) {
            char nm[200];
            if (single) _snprintf(nm, sizeof nm, "%s", name);
            else _snprintf(nm, sizeof nm, "%s[%zu]", name, i);
            path_push(nm, false);
            t->dump(b + i * t->size);
            path_pop();
        }
        return;
    }
    // numbers: one line, 16 to a line
    for (size_t i0 = 0; i0 < count; i0 += 16) {
        size_t o = 0;
        for (size_t i = i0; i < count && i < i0 + 16 && o + 40 < sizeof buf; i++) {
            if (i > i0) buf[o++] = ',';
            fmt_prim(buf + o, sizeof buf - o, t, b + i * t->size);
            o += strlen(buf + o);
        }
        buf[o] = 0;
        char nm[200];
        if (count <= 16) _snprintf(nm, sizeof nm, "%s", name);
        else _snprintf(nm, sizeof nm, "%s[%zu]", name, i0);
        emit(nm, buf);
    }
}

// The callback of __builtin_dump_struct: one call per line of its output (clang's formats, LLVM 16+).
static int ti_cb(const char *fmt, ...)
{
    struct arg { char conv; bool star; const char *s; long long i; double d; const void *p; };
    arg a[8];
    int n = 0;
    va_list ap;
    va_start(ap, fmt);
    for (const char *f = fmt; *f && n < 8; f++) {
        if (*f != '%')
            continue;
        if (f[1] == '%') { f++; continue; }
        bool star = f > fmt && f[-1] == '*';
        f++;
        while (*f && strchr("-+ #0", *f)) f++;
        while (isdigit((unsigned char)*f)) f++;
        if (*f == '.') { f++; while (isdigit((unsigned char)*f)) f++; }
        int len = 0;   // 1 h, 2 hh, 3 l, 4 ll, 5 z/j/t, 6 L
        if (*f == 'h') { len = 1; f++; if (*f == 'h') { len = 2; f++; } }
        else if (*f == 'l') { len = 3; f++; if (*f == 'l') { len = 4; f++; } }
        else if (*f == 'z' || *f == 'j' || *f == 't') { len = 5; f++; }
        else if (*f == 'L') { len = 6; f++; }
        arg &x = a[n++];
        x.conv = *f;
        x.star = star;
        x.s = NULL; x.i = 0; x.d = 0; x.p = NULL;
        switch (*f) {
        case 's': x.s = va_arg(ap, const char *); break;
        case 'd': case 'i':
            if (len == 4 || len == 5) x.i = va_arg(ap, long long);
            else if (len == 3) x.i = va_arg(ap, long);
            else { int v = va_arg(ap, int); x.i = len == 1 ? (short)v : len == 2 ? (signed char)v : v; }
            break;
        case 'u': case 'x': case 'X': case 'o': case 'c':
            if (len == 4 || len == 5) x.i = (long long)va_arg(ap, unsigned long long);
            else if (len == 3) x.i = va_arg(ap, unsigned long);
            else { unsigned v = va_arg(ap, unsigned); x.i = len == 1 ? (unsigned short)v : len == 2 ? (unsigned char)v : v; }
            break;
        case 'f': case 'F': case 'e': case 'E': case 'g': case 'G': case 'a': case 'A':
            x.d = len == 6 ? (double)va_arg(ap, long double) : va_arg(ap, double);
            break;
        case 'p': x.p = va_arg(ap, const void *); break;
        default: break;
        }
    }
    va_end(ap);

    if (!strcmp(fmt, "%s}\n")) { path_pop(); return 0; }
    // "%s%s %s =" (a nested record: indent, type, name) and "%s%s" (a base class: indent, type)
    size_t fl = strlen(fmt);
    if (n == 3 && fl >= 2 && fmt[fl - 1] == '=' && a[0].conv == 's' && a[2].conv == 's') {
        path_push(a[2].s, !strncmp(a[1].s, "union", 5));
        return 0;
    }
    if (n == 2 && !strcmp(fmt, "%s%s")) {
        path_push(a[1].s, false);
        return 0;
    }
    if (n < 4 || a[0].conv != 's' || a[1].conv != 's' || a[2].conv != 's')
        return 0;   // "%s" (the type at the top), " {", "}": nothing to hash
    const char *type = a[1].s, *name = a[2].s;
    const arg &v = a[n - 1];
    if (skipped(name) || !strncmp(name, "_pad", 4) || (in_union() && !strncmp(name, "_unk", 4)))
        return 0;
    {
        char tn[80];
        _snprintf(tn, sizeof tn, "~%s", name);
        raw_unresolved = skipped(tn);
    }
    char buf[1200];
    if (v.star && v.conv == 'p') {
        do_array(type, name, v.p);
        return 0;
    }
    switch (v.conv) {
    case 's':
        // only char * is text: clang passes unsigned char * (ubyte *, bone_weights) with %s too, and reading it to a NUL
        // ran into heap bytes (Observed 2026-12-20)
        if (strstr(type, "unsigned char") || !strncmp(type, "ubyte", 5) || !strncmp(type, "const ubyte", 11) || strstr(type, "signed char"))
            fmt_ptr(buf, sizeof buf, v.s);
        else
            fmt_str(buf, sizeof buf, v.s);
        break;
    case 'p':
        {
            // a PTR32 field (__ptr32 __uptr) reaches here with its upper half undefined (Observed 2026-12-20: door_info's
            // key read 0x3fc99999_01069288): only the low 32 bits are the pointer
            const void *pv = (strstr(type, "__uptr") || strstr(type, "__ptr32")) ? (const void *)(size_t)(unsigned int)(size_t)v.p : v.p;
            if (strchr(type, '(')) _snprintf(buf, sizeof buf, "%s", pv ? "fn" : "0");
            else if (try_follow(type, strlen(type), name, pv)) return 0;
            else fmt_ptr(buf, sizeof buf, pv);
        }
        break;
    case 'f': case 'F': case 'e': case 'E': case 'g': case 'G': case 'a': case 'A':
        if (!strcmp(type, "float")) _snprintf(buf, sizeof buf, "%.9g", (double)(float)v.d);
        else _snprintf(buf, sizeof buf, "%.17g", v.d);
        break;
    case 'u': case 'x': case 'X': case 'o': case 'c':
        _snprintf(buf, sizeof buf, "%llu", (unsigned long long)v.i);
        break;
    default:
        _snprintf(buf, sizeof buf, "%lld", v.i);
        break;
    }
    if (!strncmp(name, "_unk", 4) && !raw_unresolved && v.conv != 'f' && v.conv != 's' && v.conv != 'p') {
        // an "_unk" whole number that holds an address of the exe image or of a registered range is the int member of
        // an anonymous union over a pointer (clang's dump lists such members as the record's own: script_action's
        // _unk08 over its text, door_info's _unk5c/_unk60/_unk70; Observed 2026-12-20): hashed as the pointer
        unsigned long long a = (unsigned long long)v.i & 0xffffffffull;
        // (not into a memory pool: a number there would name another offset in another build)
        const ti_range *ur = a ? range_find(a) : NULL;
        if (ur ? !ur->mempool : (a >= image_lo && a < image_hi && !(a >= (unsigned long long)(size_t)level_mempool.destination &&
                                                                  a < (unsigned long long)(size_t)level_mempool.destination + level_mempool.size))) {
            char pb[200];
            fmt_ptr(pb, sizeof pb, (const void *)(size_t)a);
            _snprintf(buf, sizeof buf, "as-ptr:%s", pb);
        }
    }
    emit(name, buf);
    raw_unresolved = false;
    return 0;
}

// ---- the tables ----
// A table's walker calls rec() once per record (in a fixed order); each record's lines are hashed apart.
static u64 *rec_hashes;
static int rec_count, rec_cap;
static void rec_begin(int index)
{
    rec_index = index;
    raw_unresolved = false;
    rec_hash = FNV0;
    path[0] = 0;
    path_depth = 0;
}
static void rec_end()
{
    if (rec_count == rec_cap) {
        rec_cap = rec_cap ? rec_cap * 2 : 1024;
        rec_hashes = (u64 *)realloc(rec_hashes, rec_cap * sizeof(u64));
    }
    if (rec_hashes)
        rec_hashes[rec_count++] = rec_hash;
}
template <class T> static void rec(int index, const T *p)
{
    rec_begin(index);
    if (p)
        __builtin_dump_struct(p, &ti_cb);
    else
        emit("record", "null");
    rec_end();
}
template <class T> static void recs(const T *p, int count)
{
    for (int i = 0; i < count; i++)
        rec(i, p + i);
}
// raw bytes (buffers without pointers: string pools, file images), in records of 256 bytes
static void bytes(const void *p, size_t n)
{
    const unsigned char *b = (const unsigned char *)p;
    for (size_t o = 0, i = 0; o < n || i == 0; o += 256, i++) {
        rec_begin((int)i);
        char hex[600];
        size_t k = 0, m = n - o < 256 ? n - o : 256;
        for (size_t j = 0; j < m; j++)
            k += _snprintf(hex + k, sizeof hex - k, "%02x", b ? b[o + j] : 0);
        hex[k] = 0;
        emit("bytes", hex);
        rec_end();
        if (n == 0)
            break;
    }
}
static void str_pool(const StringPool &sp) { bytes(sp.pool, sp.pool && sp.length > 0 ? (size_t)sp.length : 0); }

static int clampi(int v, int hi) { return v < 0 ? 0 : v > hi ? hi : v; }
#define COUNTOF(a) ((int)(sizeof(a) / sizeof((a)[0])))

// The path graph's vis nodes: every graph's points and points_b (search fields skipped)
static void pf_vis_nodes()
{
    int k = 0;
    for (int s = 0; s < PF_NUM_SIZES; s++)
        for (int l = 0; l < PF_MAX_LAYERS; l++) {
            const pf_graph &g = pf_graphs[s][l];
            for (int i = 0; g.points && i < g.count; i++) rec(k++, &g.points[i]);
            for (int i = 0; g.points_b && i < g.count_b; i++) rec(k++, &g.points_b[i]);
        }
}
static void pf_links()
{
    int k = 0;
    char nm[64], buf[200];
    for (int s = 0; s < PF_NUM_SIZES; s++)
        for (int l = 0; l < PF_MAX_LAYERS; l++) {
            const pf_graph &g = pf_graphs[s][l];
            for (int pass = 0; pass < 2; pass++) {
                const pf_vis_node *pts = pass ? g.points_b : g.points;
                int c = pass ? g.count_b : g.count;
                for (int i = 0; pts && i < c; i++) {
                    rec_begin(k++);
                    for (int j = 0; pts[i].links && j < pts[i].num_links && j < 4096; j++) {
                        _snprintf(nm, sizeof nm, "l%d", j);
                        fmt_ptr(buf, sizeof buf, pts[i].links[j]);
                        emit(nm, buf);
                    }
                    rec_end();
                }
            }
        }
}
static void pf_cells()
{
    int k = 0;
    for (int s = 0; s < PF_NUM_SIZES; s++)
        for (int l = 0; l < PF_MAX_LAYERS; l++)
            for (const pf_cell *c = pf_graphs[s][l].cells; c && k < 1000000; c = c->next)
                rec(k++, c);
}
// The pools pathfinding_load_graph carves (all in level_mempool, consecutive): their record counts, summed from the
// graphs as the loader carved them (the *_remaining counters are 0 after a load).
struct pf_counts { int bsp, vis, links, rows, cells, edge_refs, dwords; };
static pf_counts pf_count()
{
    pf_counts c = {};
    for (int s = 0; s < PF_NUM_SIZES; s++)
        for (int l = 0; l < PF_MAX_LAYERS; l++) {
            const pf_graph &g = pf_graphs[s][l];
            c.bsp += g.num_bsp > 0 ? g.num_bsp : 0;
            c.vis += (g.count > 0 ? g.count : 0) + (g.count_b > 0 ? g.count_b : 0);
            for (int pass = 0; pass < 2; pass++) {
                const pf_vis_node *pts = pass ? g.points_b : g.points;
                int n = pass ? g.count_b : g.count;
                for (int i = 0; pts && i < n; i++) c.links += pts[i].num_links > 0 ? pts[i].num_links : 0;
            }
            c.rows += g.grid.num_rows > 0 ? g.grid.num_rows : 0;
            for (int r = 0; g.grid.rows && r < g.grid.num_rows; r++) {
                c.cells += g.grid.rows[r].num_cells;
                for (int k = 0; g.grid.rows[r].cells && k < g.grid.rows[r].num_cells; k++) c.edge_refs += g.grid.rows[r].cells[k].num_walls;
            }
        }
    for (int l = 0; l < PF_MAX_LAYERS; l++) c.dwords += pf_layer_lists[l].count > 0 ? pf_layer_lists[l].count : 0;
    return c;
}
// the BSP nodes in pool order (a walk of the trees visits shared subtrees again and again: 15 million records in one level)
// data is written only for types 1 (a node) and 2 (an edge) (pf_read_typed_refs, pathfinding.cpp:163): for type 3 it is
// never written and holds what level_mempool held before (it differed between runs: Observed 2026-12-20)
static void pf_bsps()
{
    if (!pf_bsp_pool)
        return;
    int n = pf_count().bsp;
    char b[200];
    for (int i = 0; i < n; i++) {
        const pf_bsp &x = pf_bsp_pool[i];
        rec_begin(i);
        _snprintf(b, sizeof b, "%d", x.type); emit("type", b);
        if (x.type == 1 || x.type == 2) { fmt_ptr(b, sizeof b, x.data); emit("data", b); }
        fmt_ptr(b, sizeof b, x.front); emit("front", b);
        fmt_ptr(b, sizeof b, x.back); emit("back", b);
        rec_end();
    }
}
static void pf_grid_walk()
{
    int k = 0;
    char nm[64], buf[200];
    for (int s = 0; s < PF_NUM_SIZES; s++)
        for (int l = 0; l < PF_MAX_LAYERS; l++) {
            const pf_grid &g = pf_graphs[s][l].grid;
            for (int r = 0; g.rows && r < g.num_rows; r++) {
                rec(k++, &g.rows[r]);
                for (int c = 0; g.rows[r].cells && c < g.rows[r].num_cells; c++) {
                    const pf_grid_cell &gc = g.rows[r].cells[c];
                    rec(k++, &gc);
                    rec_begin(k++);
                    for (int w = 0; gc.walls && w < gc.num_walls; w++) {
                        _snprintf(nm, sizeof nm, "w%d", w);
                        fmt_ptr(buf, sizeof buf, gc.walls[w]);
                        emit(nm, buf);
                    }
                    rec_end();
                }
            }
        }
}
static void pf_layer_list_items()
{
    char nm[64], buf[32];
    for (int l = 0; l < PF_MAX_LAYERS; l++) {
        rec_begin(l);
        for (int i = 0; pf_layer_lists[l].list && i < pf_layer_lists[l].count && i < 100000; i++) {
            _snprintf(nm, sizeof nm, "i%d", i);
            _snprintf(buf, sizeof buf, "%d", pf_layer_lists[l].list[i]);
            emit(nm, buf);
        }
        rec_end();
    }
}

// The conversation of the level: speakers -> topics (with their ref lists) -> lines -> actions, in list order.
template <class T> static void chain(int &k, const T *p)
{
    for (int g = 0; p && g < 100000; p = p->next, g++)
        rec(k++, p);
}
static void conversation_walk()
{
    int k = 0;
    const conversation &c = conversation_db;
    rec_begin(k++);
    char nm[32], buf[600];
    _snprintf(buf, sizeof buf, "%u", c.name_count);
    emit("name_count", buf);
    for (unsigned i = 0; i < c.name_count && i < 128; i++) {
        _snprintf(nm, sizeof nm, "names[%u]", i);
        fmt_str(buf, sizeof buf, c.names[i]);
        emit(nm, buf);
    }
    rec_end();
    for (const conversation_speaker *s = c.speakers; s && k < 1000000; s = s->next) {
        rec(k++, s);
        for (const conversation_topic *t = s->topics; t && k < 1000000; t = t->next) {
            rec(k++, t);
            for (const conversation_line *l = t->lines; l && k < 1000000; l = l->next) {
                rec(k++, l);
                // the actions by hand: name and flag share their bytes with ints (anonymous unions, which clang's dump
                // lists as plain members), so each is read only for the kinds that set it (conversation.h)
                for (const dialogue_action *a = l->actions; a && k < 1000000; a = a->next) {
                    rec_begin(k++);
                    char b[600];
                    _snprintf(b, sizeof b, "%d %d %d", a->kind, a->value, a->species); emit("kind_value_species", b);
                    if (a->kind >= 6 && a->kind <= 12) { fmt_str(b, sizeof b, a->name); emit("name", b); }
                    if (a->kind == 8 || a->kind == 10) { fmt_str(b, sizeof b, a->flag); emit("flag", b); }
                    fmt_ptr(b, sizeof b, a->next); emit("next", b);
                    rec_end();
                }
            }
            chain(k, t->add_topics); chain(k, t->remove_topics); chain(k, t->add_initial_topics);
            chain(k, t->remove_initial_topics); chain(k, t->hide_topics); chain(k, t->unhide_topics);
            chain(k, t->hide_quests); chain(k, t->unhide_quests); chain(k, t->set_important);
            chain(k, t->clear_important); chain(k, t->set_hail_topics);
        }
    }
}

// The fields events_parse_table and level_parse_automap_table write in level_script_table (the rest is static
// data with function pointers), and the hash lists they point to.
static void level_script_fields()
{
    char buf[64], nm[32];
    for (int i = 0; i < NUM_LEVEL_SCRIPTS; i++) {
        const level_script_info &s = level_script_table[i];
        rec_begin(i);
        fmt_str(buf, sizeof buf, s.name); emit("name", buf);
        struct { const char *n; int c; const unsigned int *h; } l[3] = {
            { "flag", s.num_flags, s.flag_hashes }, { "int", s.num_ints, s.int_hashes }, { "float", s.num_floats, s.float_hashes } };
        for (auto &x : l) {
            _snprintf(nm, sizeof nm, "num_%ss", x.n); _snprintf(buf, sizeof buf, "%d", x.c); emit(nm, buf);
            _snprintf(nm, sizeof nm, "%s_hashes", x.n); fmt_ptr(buf, sizeof buf, x.h); emit(nm, buf);
            for (int j = 0; x.h && j < x.c && j < 4096; j++) {
                _snprintf(nm, sizeof nm, "%s[%d]", x.n, j); _snprintf(buf, sizeof buf, "%u", x.h[j]); emit(nm, buf);
            }
        }
        _snprintf(buf, sizeof buf, "%d", s.automap_layers); emit("automap_layers", buf);
        rec_end();
    }
}

// The cutscene table: each entry and the blocks it points to (all in cutscene_alloc_pool)
static void cutscene_table()
{
    int k = 0;
    for (int i = 0; i < clampi(cutscene_num_entries, MAX_CUTSCENES); i++) {
        const cutscene_entry &e = cutscene_entries[i];
        rec(k++, &e);   // its blocks (effects, shots, minitracks, fogs, vis sets, fades) inline: try_follow
    }
}

// Fonts: the record and its heap blocks (kerning, characters, pixels, palette)
static void font_table()
{
    int k = 0;
    for (int i = 0; i < MAX_FONTS; i++) {
        const Font &f = gr_fonts[i];
        rec(k++, &f);
        if (!f.signature)
            continue;
        for (int c = 0; f.chars && c < f.num_chars && c < 1024; c++) rec(k++, &f.chars[c]);
        int kb = f.num_kern_pairs * 3;
        if (f.kern_data && kb > 0) bytes(f.kern_data, (size_t)kb), k++;
        if (f.pixel_data && f.pixel_data_size > 0) bytes(f.pixel_data, (size_t)f.pixel_data_size), k++;
        if (f.palette && f.format == FONT_FORMAT_PAL8) bytes(f.palette, 256 * sizeof(int)), k++;
    }
}

// The item cameras (new_icam_load): the used part of each 0x3628-byte table
static void icam(const unsigned char *t)
{
    int count = clampi(*(const int *)t, 0x200);
    rec_begin(0);
    char buf[200];
    _snprintf(buf, sizeof buf, "%d", *(const int *)t); emit("count", buf);
    char fn[0x22]; memcpy(fn, t + 4, 0x21); fn[0x21] = 0; fmt_str(buf, sizeof buf, NULL);
    { char q[100]; _snprintf(q, sizeof q, "\"%s\"", fn); emit("filename", q); }
    rec_end();
    // is_item[0x200] +0x25, ushort index[0x200] +0x226, vector3 offset[0x200] +0x628, vector3 pbh[0x200] +0x1e28
    for (int i = 0; i < count; i++) {
        rec_begin(i + 1);
        const float *o = (const float *)(t + 0x628) + i * 3, *pb = (const float *)(t + 0x1e28) + i * 3;
        _snprintf(buf, sizeof buf, "%u %u %.9g %.9g %.9g %.9g %.9g %.9g", t[0x25 + i], ((const unsigned short *)(t + 0x226))[i],
                  o[0], o[1], o[2], pb[0], pb[1], pb[2]);
        emit("entry", buf);
        rec_end();
    }
}

// The character table of the animation system: loaded characters and their skeletons' headers
static void ca_char_table()
{
    int k = 0;
    for (int i = 0; i < CA_MAX_CHARACTERS; i++) {
        const ca_character &c = ca_characters[i];
        if (!(c.flags & CA_LOADED))
            continue;
        rec(k++, &c);
        // not the skeletons themselves: a character that stays CA_LOADED over a level change keeps pointers into the
        // emptied level_mempool, and its skeletons then read whatever the next level put there (Observed 2026-12-20:
        // rot_keys, morphs and trigger names of garbage, different per build and per run). Their pointers are hashed
        // as level_mempool offsets in the record.
    }
}

// The file statics of game/gamesound.cpp, by their link symbols in this exe's own symbol table (round 13, 2026-12-21). Until
// then they were found through the address table, which has no row for a file static (tools/addr-table.mjs): the Sum.exe
// address landed inside a neighbouring row, so settled and --rust read other bytes (the same in both), and a build whose data
// Rust defines read others again (game agent and helper_a, requests.md, 2026-12-21). A static Rust defines carries the data tool's
// name "<unit>$<symbol>"; it is looked up first, then the C++ one. NULL when neither is in the table.
static void *ti_symbol(const char *unit, const char *sym)
{
    static unsigned char *img;          // the exe file
    static unsigned symp, nsym, strs;
    static bool tried;
    if (!tried) {
        tried = true;
        char path[MAX_PATH];
        GetModuleFileNameA(NULL, path, MAX_PATH);
        FILE *f = fopen(path, "rb");
        if (f) {
            fseek(f, 0, SEEK_END);
            long n = ftell(f);
            fseek(f, 0, SEEK_SET);
            img = (unsigned char *)malloc(n);
            if (img && fread(img, 1, n, f) != (size_t)n) { free(img); img = NULL; }
            fclose(f);
        }
        if (img) {
            unsigned e = *(unsigned *)(img + 0x3c);
            symp = *(unsigned *)(img + e + 12);
            nsym = *(unsigned *)(img + e + 16);
            strs = symp + nsym * 18;
        }
        if (!img || !symp)
            modern_log("table image: no symbol table in the exe; the gamesound statics are not read");
    }
    if (!img || !symp)
        return NULL;
    const unsigned char *m = (const unsigned char *)GetModuleHandleA(NULL);
    const IMAGE_NT_HEADERS *nt = (const IMAGE_NT_HEADERS *)(m + ((const IMAGE_DOS_HEADER *)m)->e_lfanew);
    const IMAGE_SECTION_HEADER *sec = IMAGE_FIRST_SECTION(nt);
    char want[2][160];
    _snprintf(want[0], sizeof want[0], "%s$%s", unit, sym);
    _snprintf(want[1], sizeof want[1], "%s", sym);
    for (int w = 0; w < 2; w++)
        for (unsigned i = 0; i < nsym; i++) {
            const unsigned char *s = img + symp + i * 18;
            short secn = *(const short *)(s + 12);
            char shortname[9] = "";
            const char *name = shortname;
            if (*(const unsigned *)s) memcpy(shortname, s, 8);
            else name = (const char *)img + strs + *(const unsigned *)(s + 4);
            if (secn > 0 && secn <= nt->FileHeader.NumberOfSections && !strcmp(name, want[w]))
                return (void *)(m + sec[secn - 1].VirtualAddress + *(const unsigned *)(s + 8));
            i += s[17];
        }
    return NULL;
}
static void *gs(const char *sym) { return ti_symbol("game_gamesound", sym); }

struct ti_table { const char *name; void (*walk)(); const char *skip; };
#define T_ARR(N, A, C, SKIP) { N, [] { recs(A, clampi((C), COUNTOF(A))); }, SKIP },
#define T_OBJ(N, O, SKIP) { N, [] { rec(0, &(O)); }, SKIP },
static const ti_table ti_tables[] = {
    // tables_game (GameInit)
    T_ARR("materials", materials, COUNTOF(materials), NULL)
    // ItemType's union at +0x68 (32-bit; weapon block / armour_textures[2][4][4] of PTR32) is skipped in item_types and
    // hashed in item_union by kind: 0 the weapon block, 1 the 32 texture names, otherwise neither (lead, 2026-12-20:
    // read the other way it invents differences, e.g. two texture pointers read as one "weapon_triggered_effect").
    T_ARR("item_types", item_types, num_item_types, "mesh,bitmap,armour_textures,weapon,damage,weapon_flags,weapon_skill,speed,attack_radius,weight,drop_tag1,drop_tag2,render_distance,weapon_class,damage_type,elemental_damage,weapon_triggered_effect,weapon.*")
    { "item_union", [] {
        char b[300], nm[48];
        for (int i = 0; i < clampi(num_item_types, MAX_ITEM_TYPES); i++) {
            rec_begin(i);
            if (item_types[i].kind == 0) {
                path_push("weapon", false);
                __builtin_dump_struct(&item_types[i].weapon, &ti_cb);
                path_pop();
            }
            if (item_types[i].kind == 1)
                for (int h = 0; h < 2; h++) for (int m = 0; m < 4; m++) for (int q = 0; q < 4; q++) {
                    _snprintf(nm, sizeof nm, "t[%d][%d][%d]", h, m, q);
                    fmt_str(b, sizeof b, item_types[i].armour_textures[h][m][q]);
                    emit(nm, b);
                }
            rec_end();
        }
      }, NULL },
    { "items_alloc_pool", [] { bytes(items_alloc_pool.start, items_alloc_pool.start ? (size_t)(items_alloc_pool.current - items_alloc_pool.start) : 0); }, NULL },
    T_ARR("spells", spells, COUNTOF(spells), "handle")
    T_ARR("spell_groups", spell_groups, COUNTOF(spell_groups), NULL)
    { "spell_string_pool", [] { str_pool(spell_string_pool); }, NULL },
    T_ARR("xp_levels", xp_level_table, COUNTOF(xp_level_table), NULL)
    { "credits", [] {
        // the NUL-separated lines up to the double NUL (the block's tail is never written)
        size_t n = 0;
        if (credits_lines) while (n + 1 < 0x2000 && (credits_lines[n] || credits_lines[n + 1])) n++;
        bytes(credits_lines, credits_lines ? n + 1 : 0);
        rec_begin(1000000); char b[32]; _snprintf(b, sizeof b, "%d", credits_line_count); emit("line_count", b); rec_end();
      }, NULL },
    { "surface_types", [] {
        const int *t = (const int *)gs("_ZL13surface_types"), *n = (const int *)gs("_ZL17num_surface_types");
        rec_begin(0); char b[64]; _snprintf(b, sizeof b, "%d", n ? *n : -1); emit("num_surface_types", b); rec_end();
        for (int i = 0; t && n && i < clampi(*n, 64); i++) {
            rec_begin(i + 1); _snprintf(b, sizeof b, "%d", t[i * 2 + 1]); emit("surface", b); rec_end();   // bitmap +0: a handle (skipped)
        }
      }, NULL },
    { "surface_sound_table", [] { bytes(surface_sound_table, sizeof surface_sound_table); }, NULL },
    T_ARR("music_tracks", music_tracks, num_music_tracks, NULL)
    { "feedback", [] {
        const unsigned char *first = (const unsigned char *)gs("_ZL20feedback_first_sound"),
                            *count = (const unsigned char *)gs("_ZL20feedback_sound_count"),
                            *chance = (const unsigned char *)gs("_ZL15feedback_chance");
        const unsigned *num = (const unsigned *)gs("_ZL19num_feedback_sounds");
        rec_begin(0); char b[64]; _snprintf(b, sizeof b, "%d", num ? (int)*num : -1); emit("num_feedback_sounds", b); rec_end();
        bytes(first, first ? 64 : 0);
        bytes(count, count ? 64 : 0);
        bytes(chance, chance ? 64 : 0);
      }, NULL },
    { "feedback_string_pool", [] { str_pool(feedback_string_pool); }, NULL },
    { "sounds", [] { int n = 0; while (n < SND_MAX_SOUNDS && sounds[n].name[0]) n++; recs(sounds, n); }, "handle,loaded,level_refs,load_failed" },
    { "boss_evil_joseph", [] { recs(&evil_joseph.moves[0][0], COUNTOF(evil_joseph.moves) * BOSS_MAX_OFFENSE_POINTS); }, NULL },
    { "boss_ghost_rider", [] { recs(&ghost.attacks[0][0], COUNTOF(ghost.attacks) * BOSS_MAX_OFFENSE_POINTS); }, NULL },
    { "boss_giant_salamanka", [] { recs(&gsal.moves[0][0], COUNTOF(gsal.moves) * BOSS_MAX_OFFENSE_POINTS); }, NULL },
    { "boss_machival", [] { recs(&machival.attacks[0][0], COUNTOF(machival.attacks) * BOSS_MAX_OFFENSE_POINTS); }, NULL },
    { "boss_murod_oni", [] { recs(&murod_oni.moves[0][0], COUNTOF(murod_oni.moves) * BOSS_MAX_OFFENSE_POINTS); }, NULL },
    { "boss_phoenix", [] { recs(&phoenix.attacks[0][0], COUNTOF(phoenix.attacks) * BOSS_MAX_OFFENSE_POINTS); }, NULL },
    { "boss_pyrul", [] { recs(&pyrul.attacks[0][0], COUNTOF(pyrul.attacks) * BOSS_MAX_OFFENSE_POINTS); }, NULL },
    { "boss_serpent", [] { recs(&serpent.attacks[0][0], COUNTOF(serpent.attacks) * BOSS_MAX_OFFENSE_POINTS); }, NULL },
    { "boss_titus", [] { recs(&titus.moves[0][0], COUNTOF(titus.moves) * BOSS_MAX_OFFENSE_POINTS); }, NULL },
    { "conversation", conversation_walk, "_unk00,_unk04,_unk0c,_unk10" },   // dialogue_action's int aliases of its anonymous unions
    // tables_levels
    { "level_scripts", level_script_fields, NULL },
    { "events_int_pool", [] { bytes(events_int_pool, (size_t)clampi(events_int_pool_offset, (int)sizeof events_int_pool)); }, NULL },
    { "quests", [] {
        // steps[] is an unnamed struct (no name for the registry): field by field here
        char b[600], nm[48];
        for (int i = 0; i < clampi(quest_count, MAX_QUESTS); i++) {
            const quest_info &q = quest_table[i];
            rec_begin(i);
            fmt_str(b, sizeof b, q.name); emit("name", b);
            _snprintf(b, sizeof b, "%u %u %d", q.side_quest, q.num_steps, q.invalidate_step); emit("side_steps_invalidate", b);
            for (int j = 0; j < 12; j++) {
                _snprintf(nm, sizeof nm, "steps[%d].text", j); fmt_str(b, sizeof b, q.steps[j].text); emit(nm, b);
                _snprintf(nm, sizeof nm, "steps[%d].flag_hash", j); _snprintf(b, sizeof b, "%u", q.steps[j].flag_hash); emit(nm, b);
            }
            rec_end();
        }
      }, NULL },
    { "events_string_pool", [] { str_pool(events_string_pool); }, NULL },
    { "conversation_save_table", [] {
        // CONVERSATION_SAVE_INFO's stride: four void * per record (0x10 bytes in the 32-bit exe, 0x20 here)
        for (int i = 0; i < 357; i++) rec(i, CONVERSATION_SAVE_INFO(i / 7, i % 7));
      }, NULL },
    { "script_filenames_string_pool", [] { str_pool(script_filenames_string_pool); }, NULL },
    T_ARR("level_effects", level_effects, level_effect_count, "handle")
    T_ARR("level_ambients", level_ambients, level_ambient_count, "emitter")
    T_ARR("level_triggers", level_triggers, level_trigger_count, NULL)
    T_ARR("level_shopkeepers", level_shopkeepers, level_shopkeeper_count, NULL)
    T_ARR("level_shop_items", level_shop_items, level_shop_item_count, NULL)
    { "level_info", [] {
        rec(0, &level_info);
        rec_begin(1); char b[96]; _snprintf(b, sizeof b, "%.9g %.9g %d", (double)level_fog_near, (double)level_fog_far, (int)level_is_town);
        emit("fog_near_far_town", b); rec_end();
      }, "layer_maps,session_time" },
    { "level_script_stringpool", [] { str_pool(level_script_stringpool); }, NULL },
    T_ARR("navpoints", navpoints, navpoint_count, NULL)
    T_ARR("script_objects", script_objects, script_object_count, "path,timer,handle")
    T_ARR("lc_entries", lc_entries, lc_entry_count, NULL)
    { "doors", [] { recs(level_s3d.door_records, level_s3d.door_records ? level_s3d.num_door_records : 0); }, "_unk78" },   // run-time heap pointers in an unnamed byte block (Observed 2026-12-20)
    T_ARR("level_items", level_items, level_item_count, NULL)
    { "cutscenes", cutscene_table, NULL },
    T_ARR("automap_labels", automap_labels, automap_num_labels, NULL)
    // path_assets
    { "pf_nodes", [] { recs(pf_nodes, pf_nodes ? pf_node_count : 0); }, NULL },
    { "pf_edges", [] { recs(pf_edges, pf_edges ? pf_edge_count : 0); }, "search_id,_pad0b" },
    { "pf_walls", [] { recs(pf_walls, pf_walls ? pf_wall_count : 0); }, NULL },
    T_ARR("pf_layer_lists", pf_layer_lists, PF_MAX_LAYERS, NULL)
    { "pf_layer_list_items", pf_layer_list_items, NULL },
    { "pf_graphs", [] { recs(&pf_graphs[0][0], PF_NUM_SIZES * PF_MAX_LAYERS); }, NULL },
    { "pf_vis_nodes", pf_vis_nodes, "next_open,parent,g,f" },
    { "pf_links", pf_links, NULL },
    { "pf_cells", pf_cells, "_unk08" },   // never written by the loader, read nowhere (name scan of game/pathfinding*.cpp): stale level_mempool bytes
    { "pf_bsp", pf_bsps, NULL },
    { "pf_grid", pf_grid_walk, NULL },   // a few rows' cells point outside the cell pool (heap, or two floats): ptr?, counted (notes)
    { "pf_misc", [] {
        rec(0, &pf_bounds);
        bytes(pf_layer_links, sizeof pf_layer_links);
        rec_begin(2); char b[96]; _snprintf(b, sizeof b, "%d %d %d %d %d", pf_mem_size, pf_node_count, pf_edge_count, pf_border_edge_count, pf_wall_count);
        emit("counts", b); rec_end();
      }, NULL },
    { "fonts", font_table, "bm_handle,char_x_coords,char_y_coords,bm_bits,kern_data,chars,pixel_data,palette" },
    { "icam_inventory", [] { icam((const unsigned char *)&inventory_cameras); }, NULL },
    { "icam_status", [] { icam((const unsigned char *)&status_cameras); }, NULL },
    { "icam_buysell", [] { icam(buysell_cameras); }, NULL },
    T_ARR("effect_bases", effect_bases, effects_num_bases, "data,level,bitmaps_pending,big_slot,cutscene,streamed,resident")
    { "effect_base_names", [] {
        char b[300], nm[32];
        for (int i = 0; i < clampi(effects_num_names, MAX_EFFECT_NAMES); i++) {
            rec_begin(i); fmt_str(b, sizeof b, effect_base_names[i]); emit("name", b);
            _snprintf(nm, sizeof nm, "%u", effect_base_record_index[i]); emit("record_index", nm); rec_end();
        }
      }, NULL },
    { "effects_string_pool", [] { str_pool(effects_string_pool); }, NULL },
    { "ca_preload", [] {
        rec(0, &ca_preload_tbl);
        rec_begin(1); char b[64]; _snprintf(b, sizeof b, "%d %d", ca_preload_count, ca_preload_size); emit("count_size", b); rec_end();
        bytes(ca_preload_data, (size_t)clampi(ca_preload_size, (int)sizeof ca_preload_data));
      }, NULL },
    { "ca_characters", ca_char_table, "next,prev" },   // the skeleton list links (run-time addresses; the 48-level run differed there between runs)
    { "ca_string_pool", [] { str_pool(ca_string_pool); }, NULL },
    { "cutscene_script", [] {
        recs(cutscene_script_objects, clampi(cutscene_script_object_count, COUNTOF(cutscene_script_objects)));
      }, "path,timer,handle" },
    T_ARR("cutscene_navpoints", cutscene_navpoints, cutscene_navpoint_count, NULL)
    { "cutscene_script_stringpool", [] { str_pool(cutscene_script_stringpool); }, NULL },
    { "charinfo_script_anim_pool", [] { str_pool(charinfo_script_anim_pool); }, NULL },
};
#define NUM_TABLES COUNTOF(ti_tables)
static u64 last_hash[NUM_TABLES];
static bool have_last[NUM_TABLES];

static void build_ranges()
{
    num_ranges = 0;
#define R_ARR(N, A) range_add(N, A, sizeof(A), sizeof((A)[0]));
    R_ARR("materials", materials) R_ARR("item_types", item_types) R_ARR("spells", spells)
    R_ARR("spell_groups", spell_groups) R_ARR("xp_levels", xp_level_table) R_ARR("music_tracks", music_tracks)
    R_ARR("sounds", sounds) R_ARR("level_scripts", level_script_table) R_ARR("quests", quest_table)
    R_ARR("navpoints", navpoints) R_ARR("script_objects", script_objects) R_ARR("level_items", level_items)
    R_ARR("level_triggers", level_triggers) R_ARR("level_shop_items", level_shop_items)
    R_ARR("lc_entries", lc_entries) R_ARR("cutscenes", cutscene_entries) R_ARR("automap_labels", automap_labels)
    R_ARR("cutscene_navpoints", cutscene_navpoints) R_ARR("cutscene_script", cutscene_script_objects)
    R_ARR("effect_bases", effect_bases) R_ARR("fonts", gr_fonts) R_ARR("ca_characters", ca_characters)
    R_ARR("char_infos", char_infos) R_ARR("events_int_pool", events_int_pool) R_ARR("move_infos", move_infos)
    R_ARR("ca_preload_data", ca_preload_data)
    range_add("events_string_buffer", events_string_buffer, sizeof events_string_buffer, 0);
    if (pf_nodes) range_add("pf_nodes", pf_nodes, (size_t)pf_node_count * sizeof(*pf_nodes), sizeof(*pf_nodes));
    if (pf_edges) range_add("pf_edges", pf_edges, (size_t)pf_edge_count * sizeof(*pf_edges), sizeof(*pf_edges));
    if (pf_walls) range_add("pf_walls", pf_walls, (size_t)pf_wall_count * sizeof(*pf_walls), sizeof(*pf_walls));
    if (pf_nodes || pf_bsp_pool) {
        pf_counts c = pf_count();
        if (pf_bsp_pool) range_add("pf_bsp", pf_bsp_pool, (size_t)c.bsp * sizeof(pf_bsp), sizeof(pf_bsp));
        if (pf_cell_pool) {
            int cells = 0;
            for (int s2 = 0; s2 < PF_NUM_SIZES; s2++)
                for (int l = 0; l < PF_MAX_LAYERS; l++)
                    for (const pf_cell *q = pf_graphs[s2][l].cells; q && cells < 1000000; q = q->next) cells++;
            range_add("pf_cells", pf_cell_pool, (size_t)cells * sizeof(pf_cell), sizeof(pf_cell));
        }
        if (pf_vis_node_pool) range_add("pf_vis_nodes", pf_vis_node_pool, (size_t)c.vis * sizeof(pf_vis_node), sizeof(pf_vis_node));
        if (pf_link_pool) range_add("pf_link_pool", pf_link_pool, (size_t)c.links * sizeof(*pf_link_pool), sizeof(*pf_link_pool));
        if (pf_grid_row_pool) range_add("pf_grid_rows", pf_grid_row_pool, (size_t)c.rows * sizeof(pf_grid_row), sizeof(pf_grid_row));
        if (pf_grid_cell_pool) range_add("pf_grid_cells", pf_grid_cell_pool, (size_t)c.cells * sizeof(pf_grid_cell), sizeof(pf_grid_cell));
        if (pf_edge_ref_pool) range_add("pf_edge_refs", pf_edge_ref_pool, (size_t)c.edge_refs * sizeof(*pf_edge_ref_pool), sizeof(*pf_edge_ref_pool));
        if (pf_dword_pool) range_add("pf_dwords", pf_dword_pool, (size_t)c.dwords * sizeof(int), sizeof(int));
    }
    if (level_s3d.door_records)
        range_add("doors", level_s3d.door_records, (size_t)level_s3d.num_door_records * sizeof(door_info), sizeof(door_info));
    // pools and buffers
    const StringPool *sps[] = { &spell_string_pool, &feedback_string_pool, &events_string_pool, &script_filenames_string_pool,
                                &level_script_stringpool, &cutscene_script_stringpool, &effects_string_pool,
                                &charinfo_script_anim_pool, &ca_string_pool, &charinfo_string_pool };
    static const char *const spn[] = { "spell_string_pool", "feedback_string_pool", "events_string_pool",
                                       "script_filenames_string_pool", "level_script_stringpool", "cutscene_script_stringpool",
                                       "effects_string_pool", "charinfo_script_anim_pool", "ca_string_pool", "charinfo_string_pool" };
    for (int i = 0; i < COUNTOF(sps); i++)
        if (sps[i]->pool && sps[i]->max_length > 0)
            range_add(spn[i], sps[i]->pool, (size_t)sps[i]->max_length, 0);
    if (items_alloc_pool.start)
        range_add("items_alloc_pool", items_alloc_pool.start, items_alloc_pool.block_size, 0);
    if (cutscene_alloc_pool.start)
        range_add("cutscene_alloc_pool", cutscene_alloc_pool.start, cutscene_alloc_pool.block_size, 0);
    if (conversation_db.pool.start)
        range_add("conversation_pool", conversation_db.pool.start, conversation_db.pool.block_size, 0);
    const Mempool *mps[] = { &level_mempool, &summon_mempool, &effects_mempool, &joseph_char_mempool, &joseph_model_mempool,
                             &jekhar_char_mempool, &jekhar_model_mempool, &flece_char_mempool, &flece_model_mempool,
                             &rosalind_char_mempool, &rosalind_model_mempool };
    static const char *const mpn[] = { "level_mempool", "summon_mempool", "effects_mempool", "joseph_char_mempool",
                                       "joseph_model_mempool", "jekhar_char_mempool", "jekhar_model_mempool", "flece_char_mempool",
                                       "flece_model_mempool", "rosalind_char_mempool", "rosalind_model_mempool" };
    for (int i = 0; i < COUNTOF(mps); i++)
        if (mps[i]->destination && mps[i]->size) {
            range_add(mpn[i], mps[i]->destination, mps[i]->size, 0);
            ranges[num_ranges - 1].mempool = true;
        }
}

// A fault inside a walker: the table, record and field in the log (the game still crashes; this names the walker).
static volatile int ti_taking;
static LONG CALLBACK ti_veh(EXCEPTION_POINTERS *e)
{
    if (ti_taking && e->ExceptionRecord->ExceptionCode >= 0xC0000000u) {
        ti_taking = 0;
        modern_log("table image: FAULT 0x%lx at rva 0x%llx reading 0x%llx in table %s record %d field %s",
                   (unsigned long)e->ExceptionRecord->ExceptionCode, (unsigned long long)((char *)e->ExceptionRecord->ExceptionAddress - (char *)GetModuleHandleA(NULL)),
                   (unsigned long long)e->ExceptionRecord->ExceptionInformation[1], rec_table ? rec_table : "-", rec_index, path);
    }
    return EXCEPTION_CONTINUE_SEARCH;
}

static void ti_init()
{
    ti_state = -1;
    if (!modern_host() || modern_ini_int("Debug", "TableImage", 0) == 0)
        return;
    char name[MAX_PATH], file[MAX_PATH];
    modern_ini_str("Debug", "TableImageFile", "agent\\tableimage.txt", name, sizeof name);
    modern_ini_str("Debug", "TableImageDump", "", ti_dump_names, sizeof ti_dump_names);
    ti_every = modern_ini_int("Debug", "TableImageEvery", 0);
    ti_verbose = modern_ini_int("Debug", "TableImageVerbose", 0);
    _snprintf(file, MAX_PATH, "%s\\agent", modern_dir());
    CreateDirectoryA(file, NULL);
    _snprintf(file, MAX_PATH, "%s\\%s", modern_dir(), name);
    file[MAX_PATH - 1] = 0;
    ti_file = fopen(file, "w");
    if (!ti_file) {
        modern_log("table image: cannot write %s", file);
        return;
    }
    setvbuf(ti_file, NULL, _IOFBF, 1 << 20);
    HMODULE m = GetModuleHandleA(NULL);
    const IMAGE_NT_HEADERS *nt = (const IMAGE_NT_HEADERS *)((const char *)m + ((const IMAGE_DOS_HEADER *)m)->e_lfanew);
    image_lo = (unsigned long long)(size_t)m;
    image_hi = image_lo + nt->OptionalHeader.SizeOfImage;
    load_rev();
    AddVectoredExceptionHandler(1, ti_veh);
    fprintf(ti_file, "# tableimage 1: %d tables\n", NUM_TABLES);
    ti_state = 1;
    modern_log("table image: on, %d tables, to %s (dump: %s; every %d frames)", NUM_TABLES, file,
               ti_dump_names[0] ? ti_dump_names : "none", ti_every);
}

static void ti_take(const char *kind, const char *label)
{
    ti_taking = 1;
    build_ranges();
    fprintf(ti_file, "P %d %s%s%s\n", ti_point++, kind, label ? " " : "", label ? label : "");
    int changed = 0, fallbacks = 0;
    for (int t = 0; t < NUM_TABLES; t++) {
        rec_table = ti_tables[t].name;
        rec_skip = ti_tables[t].skip;
        rec_count = 0;
        rec_fallbacks = 0;
        rec_dump = NULL;
        if (ti_verbose)
            modern_log("table image: %s", rec_table);
        ti_tables[t].walk();
        u64 h = fnv(FNV0, &rec_count, sizeof rec_count);
        if (rec_hashes)
            h = fnv(h, rec_hashes, rec_count * sizeof(u64));
        fprintf(ti_file, "T %s %d %016llx%s", rec_table, rec_count, h, rec_fallbacks ? "" : "\n");
        if (rec_fallbacks)
            fprintf(ti_file, " fallbacks %d\n", rec_fallbacks);
        fallbacks += rec_fallbacks;
        if (!have_last[t] || last_hash[t] != h) {
            changed++;
            for (int i = 0; i < rec_count; i++)
                fprintf(ti_file, "R %s %d %016llx\n", rec_table, i, rec_hashes[i]);
            if (want_dump(rec_table)) {
                // the same walk again, now writing the fields (it reads the same memory: the same lines)
                rec_dump = ti_file;
                rec_count = 0;
                ti_tables[t].walk();
                rec_dump = NULL;
            }
        }
        last_hash[t] = h;
        have_last[t] = true;
    }
    rec_table = NULL;
    ti_taking = 0;
    fflush(ti_file);
    modern_log("table image: point %d %s %s: %d tables changed, %d pointers not resolved, %d type errors", ti_point - 1,
               kind, label ? label : "", changed, fallbacks, ti_errors);
}

void modern_table_image_frame()
{
    if (ti_state == 0)
        ti_init();
    if (ti_state != 1)
        return;
    static bool init_done;
    if (!init_done) {
        init_done = true;
        ti_take("init", NULL);
        return;
    }
    if (ti_every > 0 && exp_repro_epochs > 0 && exp_repro_frame > 0 && exp_repro_frame % ti_every == 0) {
        char b[32];
        _snprintf(b, sizeof b, "%d", exp_repro_frame);
        ti_take("frame", b);
    }
}

void modern_table_image_level(bool ok)
{
    if (ti_state == 0)
        ti_init();
    if (ti_state != 1 || !ok)
        return;
    char b[64];
    _snprintf(b, sizeof b, "%s", level_info.filename[0] ? level_info.filename : "?");
    for (char *c = b; *c; c++)
        if (*c == ' ')
            *c = '_';
    ti_take("level", b);
}

#else
void modern_table_image_frame() {}
void modern_table_image_level(bool) {}
#endif

#endif // RUST_TABLE_IMAGE_RETIRED
