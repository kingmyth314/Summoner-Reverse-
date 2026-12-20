// The differential test of the Rust port's tables_game module (2026-12-20, round 12; src/rust/notes/tables_game.md): the
// ten table parsers, the C++ reference body (cpp_<name>, the units under RUST_TABLES_GAME) against the public name the
// glue defines (modern/rust_tables_game.cpp: its frame, then the Rust body), on
//   - every real table of the game the parsers read (items, materials, spells, experience, sounds, music, feedback,
//     credits, the *_boss.tbl, *_surfaces.tbl and *_dlg.tbl files), extracted by the .mjs from the test folder's
//     tables.vpp into build/tables_game-difftest/tables.bin (never into the repository); each real case must end
//     without DebugError, without a stub and with records parsed;
//   - made-up broken ones: a missing #End, a name that is too long, a full table, a number where text is expected,
//     a missing file, and random edits of the real tables (a line deleted, doubled or cut, a token replaced);
//   - a generated conversation table with every line, action and reference kind (the real tables lack some).
// Both sides start from the same bytes (every table, pool and buffer the parsers write is in the snapshot, the pools'
// memory included, so pointers into them are equal when the allocation order is); the real TextFile, StringPool and
// NoRlsAllocPool run (vsdk/parse.cpp, stringpool.cpp, norlsallocpool.cpp), so the files are read through the game's own
// parser. Every function of other code is a mock that logs its name and arguments; DebugError logs its line and text
// and ends the side (longjmp). Results, logs and state must be equal. Built and run by tools/rust-tables_game-difftest.mjs.
// Not original code; no game files.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <stddef.h>
#include <ctype.h>
#include <setjmp.h>
#include <windows.h>
#include <new>
#include "vsdk/os/debug.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/vfile/file.h"
#include "vsdk/vfile/packfile/file_packfile.h"
#include "vsdk/parse/parse.h"
#include "vsdk/snd/snd.h"
#include "engine/objects/items.h"
#include "engine/spells/spells.h"
#include "engine/ai/boss_ai.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/gamesound/gamesound.h"
#include "levelscripts/conversation.h"
#include "engine/rust/tables_game_rust.h"

// ---- The log --------------------------------------------------------------------------------------------------------
static char g_log[1 << 20];
static size_t g_len;
static bool g_in_case;
static int g_stub_hits;
static char g_stub_last[128];
static void L(const char *fmt, ...)
{
    if (!g_in_case)
        return;
    va_list a;
    va_start(a, fmt);
    if (g_len < sizeof g_log - 1024) {
        int n = vsnprintf(g_log + g_len, sizeof g_log - g_len, fmt, a);
        if (n > 0)
            g_len += (size_t)n;
        if (g_len > sizeof g_log - 1)
            g_len = sizeof g_log - 1;
    }
    va_end(a);
}
static const char *S(const char *s) { return s ? s : "(null)"; }
static unsigned hs(const char *s)
{
    unsigned h = 2166136261u;
    for (; s && *s; s++)
        h = (h ^ (unsigned char)tolower((unsigned char)*s)) * 16777619u;
    return h;
}
static unsigned long long g_rng;
static unsigned long long xs()
{
    unsigned long long x = g_rng;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    return g_rng = x;
}
static int ri(int lo, int hi) { return lo + (int)(xs() % (unsigned long long)(hi - lo + 1)); }

extern "C" long long difftest_stub_hit(const char *name)
{
    if (g_in_case) {
        g_stub_hits++;
        snprintf(g_stub_last, sizeof g_stub_last, "%s", name);
        L("STUB %s\n", name);
    }
    return 0;
}

static jmp_buf g_jmp;
static bool g_jmp_set;
void DebugError(const char *file, int line, const char *msg)
{
    L("DebugError %s %d %s\n", S(file), line, S(msg));
    if (g_jmp_set)
        longjmp(g_jmp, 1);
    fprintf(stderr, "DebugError outside a case: %s\n", S(msg));
    exit(4);
}

// ---- The heap: operator new from one bump buffer (both sides get the same addresses) -------------------------------
alignas(16) static unsigned char g_heap[8 << 20];
static size_t g_heap_off;
static void *bump(size_t n)
{
    size_t at = (g_heap_off + 15) & ~(size_t)15;
    if (at + n > sizeof g_heap) {
        fprintf(stderr, "difftest heap full\n");
        exit(5);
    }
    g_heap_off = at + n;
    return g_heap + at;
}
void *operator new(size_t n) { L("new %zu\n", n); return bump(n); }
void *operator new[](size_t n) { L("new[] %zu\n", n); return bump(n); }
void operator delete(void *) noexcept {}
void operator delete[](void *) noexcept {}
void operator delete(void *, size_t) noexcept {}
void operator delete[](void *, size_t) noexcept {}

// ---- The files: real tables and the case's own, served through file_blast_buffer ---------------------------------
extern char *file_blast_buffer;   // vsdk/parse.cpp
struct tfile { char name[64]; char *data; int size; };
static tfile g_files[512];
static int g_nfiles;
static char *g_blast;              // the real files, each followed by a NUL, then the scratch area
static size_t g_blast_used, g_blast_cap;
static tfile g_case_file;          // the case's replacement (same name as a real file, or a new one); name[0] = 0: none
static char g_missing[64];         // a name the case hides
static tfile *fs_find(const char *name)
{
    if (g_missing[0] && !_stricmp(name, g_missing))
        return NULL;
    if (g_case_file.name[0] && !_stricmp(name, g_case_file.name))
        return &g_case_file;
    for (int i = 0; i < g_nfiles; i++)
        if (!_stricmp(g_files[i].name, name))
            return &g_files[i];
    return NULL;
}
static tfile *real_file(const char *name)
{
    for (int i = 0; i < g_nfiles; i++)
        if (!_stricmp(g_files[i].name, name))
            return &g_files[i];
    return NULL;
}
static char *g_scratch;            // in g_blast, after the real files
static const size_t SCRATCH = 2 << 20;
static void set_case_file(const char *name, const char *text, size_t len)
{
    if (len > SCRATCH - 1)
        len = SCRATCH - 1;
    memcpy(g_scratch, text, len);
    g_scratch[len] = 0;
    snprintf(g_case_file.name, sizeof g_case_file.name, "%s", name);
    g_case_file.data = g_scratch;
    g_case_file.size = (int)len;
}
int packfile_find_in_packfile(const char *vpp, const char *name, int *size, int *offset)
{
    tfile *f = fs_find(name);
    L("open %s %s\n", S(name), f ? "found" : "missing");
    if (!f)
        return 0;
    *size = f->size;
    *offset = (int)(f->data - file_blast_buffer);
    return 1;
}
void modern_ft_table_open(const char *, const char *, int) {}
// helper_a's device 1 (modern/rust_file_objects.cpp, rust_allocators.cpp: the C names over the public constructors), as
// those glue files define them, so the Rust frames (rs_tables_game_frame_*) run here as in the game.
extern "C" {
void file_objects_TextFile_ctor(void *p) { new (p) TextFile(); }
void file_objects_TextFile_dtor(void *p) { ((TextFile *)p)->~TextFile(); }
void file_objects_File_ctor(void *p) { new (p) File(); }
void file_objects_File_dtor(void *p) { ((File *)p)->~File(); }
void allocators_NoRlsAllocPool_ctor(void *p) { new (p) NoRlsAllocPool(); }
void allocators_NoRlsAllocPool_dtor(void *p) { ((NoRlsAllocPool *)p)->~NoRlsAllocPool(); }
}
File::File() { memset((void *)this, 0, sizeof *this); }
File::~File() {}
bool File::find(const char *name, int path_id)
{
    bool r = fs_find(name) != NULL;
    L("File::find %s %d -> %d\n", S(name), path_id, r);
    return r;
}
void file_strip_ext(char *out, const char *name)
{
    const char *dot = strrchr(name, '.');
    if (dot == NULL) {
        strcpy(out, name);
        return;
    }
    memcpy(out, name, dot - name);
    out[dot - name] = '\0';
}
int file_add_path(const char *dir, const char *exts) { L("file_add_path %s %s\n", S(dir), S(exts)); return 17; }

// ---- The other mocks --------------------------------------------------------------------------------------------------
int bm_find(const char *name)
{
    unsigned h = hs(name);
    int r = (h % 4 == 0) ? -1 : (int)(h % 1000);
    L("bm_find %s -> %d\n", S(name), r);
    return r;
}
int bm_load(const char *name, int path_id, int unk)
{
    int r = (int)(hs(name) % 700);
    L("bm_load %s %d %d -> %d\n", S(name), path_id, unk, r);
    return r;
}
static char g_lang[32] = "English";
char *localize_get_language_name() { L("localize_get_language_name\n"); return g_lang; }
char *localize_remap_charset(char *text, int to_font)
{
    L("localize_remap_charset %s %d\n", S(text), to_font);
    for (char *p = text; p && *p; p++)
        if ((unsigned char)*p == 0xe9)
            *p = 'e';
    return text;
}
void gr_get_string_size(int *w, int *h, const char *s, int len, int font)
{
    L("gr_get_string_size %s\n", S(s));
    *w = (int)strlen(s) * 7;
    *h = 12;
}
int gr_split_str(int *len_array, int *offset_array, const char *s, int max_w, int max_lines, char ignore_char, int font)
{
    L("gr_split_str %s %d %d\n", S(s), max_w, max_lines);
    int n = 0, at = 0, len = (int)strlen(s), per = max_w / 7 > 0 ? max_w / 7 : 1;
    while (at < len && n < max_lines) {
        int l = len - at < per ? len - at : per;
        offset_array[n] = at;
        len_array[n] = l;
        n++;
        at += l;
    }
    return n;
}
// snd_get_handle: the unit's body is behind the sound trace's wrapper (modern/sound_trace.h), so it is a mock here.
int snd_get_handle(const char *name, float min_range, float volume, float rolloff, int group, bool from_start)
{
    int r = (int)(hs(name) % 300);
    L("snd_get_handle %s %a %a %a %d %d -> %d\n", S(name), min_range, volume, rolloff, group, from_start, r);
    return r;
}
void gameseq_set_state(int state) { L("gameseq_set_state %d\n", state); }
void set_current_mempool(Mempool *pool) { L("set_current_mempool %p\n", (void *)pool); }
int name_hash_nocase(const char *name) { return (int)hs(name); }
int level_script_find(const char *name)
{
    int r = (int)(hs(name) % 50) - 5;
    L("level_script_find %s -> %d\n", S(name), r);
    return r;
}
int quest_find_by_name(const char *name)
{
    unsigned h = hs(name);
    int r = h % 4 == 0 ? -1 : (int)(h % 60);
    L("quest_find_by_name %s -> %d\n", S(name), r);
    return r;
}

// ---- The state: every table, pool and buffer the parsers write ------------------------------------------------------
extern char items_alloc_buffer[];
extern char feedback_string_buffer[];
extern StringPool feedback_string_pool;
extern int surface_default;
void credits_parse_table();
extern unsigned int items_table_checksum;
extern int spell_sound_path;
extern char *credits_lines;
extern int credits_line_count;
extern snd_sound sounds[SND_MAX_SOUNDS];
extern char string_buffer[];
static conversation *g_conv;
alignas(16) static unsigned char g_conv_mem[sizeof(conversation)];
alignas(16) static unsigned char g_conv_storage[8 << 20];   // the game's pool is 128 KB; Miniquests_dlg.tbl (246 KB, not loaded by the game) needs more
alignas(16) static boss_attack g_boss_table[4][BOSS_MAX_OFFENSE_POINTS];

struct region { void *p; size_t n; };
static region g_regions[64];
static int g_nregions;
static void add_region(void *p, size_t n) { g_regions[g_nregions].p = p; g_regions[g_nregions].n = n; g_nregions++; }
struct snapshot { unsigned char *b; size_t n; };
static snapshot base, st0, stA, stB;
static size_t total_bytes() { size_t t = 0; for (int i = 0; i < g_nregions; i++) t += g_regions[i].n; return t; }
static void take(snapshot *s)
{
    size_t t = total_bytes();
    if (!s->b) { s->b = (unsigned char *)malloc(t); s->n = t; }
    size_t at = 0;
    for (int i = 0; i < g_nregions; i++) { memcpy(s->b + at, g_regions[i].p, g_regions[i].n); at += g_regions[i].n; }
}
static void put(const snapshot *s)
{
    size_t at = 0;
    for (int i = 0; i < g_nregions; i++) { memcpy(g_regions[i].p, s->b + at, g_regions[i].n); at += g_regions[i].n; }
}
static const char *g_region_names[64];
static const char *diff(const snapshot *a, const snapshot *b)
{
    static char why[200];
    size_t at = 0;
    for (int i = 0; i < g_nregions; i++) {
        if (memcmp(a->b + at, b->b + at, g_regions[i].n)) {
            size_t k = 0;
            while (a->b[at + k] == b->b[at + k])
                k++;
            snprintf(why, sizeof why, "state %s at +0x%zx: C++ %02x Rust %02x", g_region_names[i], k, a->b[at + k], b->b[at + k]);
            return why;
        }
        at += g_regions[i].n;
    }
    return NULL;
}
#define REG(name, p, n) do { g_region_names[g_nregions] = name; add_region((void *)(p), (n)); } while (0)
static void register_state()
{
    REG("item_types", item_types, sizeof(ItemType) * MAX_ITEM_TYPES);
    REG("num_item_types", &num_item_types, sizeof num_item_types);
    REG("items_alloc_pool", &items_alloc_pool, sizeof items_alloc_pool);
    REG("items_alloc_buffer", items_alloc_buffer, POOL64(0x12000));
    REG("items_table_checksum", &items_table_checksum, 4);
    REG("materials", materials, sizeof(material) * MAX_MATERIALS);
    REG("spells", spells, sizeof(spell_info) * MAX_SPELLS);
    REG("spell_groups", spell_groups, sizeof(spell_group) * NUM_SPELL_GROUPS);
    REG("spell_effects", spell_effects, sizeof(spell_effect) * MAX_SPELL_EFFECTS);
    REG("spell_string_pool", &spell_string_pool, sizeof spell_string_pool);
    REG("spell_string_pool.pool", spell_string_pool.pool, 0x3000);
    REG("spell_sound_path", &spell_sound_path, 4);
    REG("xp_level_table", xp_level_table, sizeof(xp_level) * NUM_XP_LEVELS);
    REG("music_tracks", music_tracks, sizeof(music_track) * MAX_MUSIC_TRACKS);
    REG("num_music_tracks", &num_music_tracks, 4);
    REG("feedback_string_pool", &feedback_string_pool, sizeof feedback_string_pool);
    REG("feedback_string_buffer", feedback_string_buffer, 0x1400);
    REG("surface_sound_table", surface_sound_table, sizeof(int) * MAX_SURFACES * MAX_SURFACES);
    REG("surface_types", tables_game_gs_d.surface_types, sizeof(surface_type) * MAX_SURFACE_TYPES);
    REG("num_surface_types", tables_game_gs_d.num_surface_types, 4);
    REG("feedback_first_sound", tables_game_gs_d.feedback_first_sound, MAX_FEEDBACK_PARTY * MAX_FEEDBACK_EVENTS);
    REG("feedback_sound_count", tables_game_gs_d.feedback_sound_count, MAX_FEEDBACK_PARTY * MAX_FEEDBACK_EVENTS);
    REG("feedback_chance", tables_game_gs_d.feedback_chance, MAX_FEEDBACK_PARTY * MAX_FEEDBACK_EVENTS);
    REG("num_feedback_sounds", tables_game_gs_d.num_feedback_sounds, 4);
    REG("feedback_sounds", tables_game_gs_d.feedback_sounds, sizeof(int) * MAX_FEEDBACK_SOUNDS);
    REG("surface_default", &surface_default, 4);
    REG("sounds", sounds, sizeof(snd_sound) * SND_MAX_SOUNDS);
    REG("string_buffer", string_buffer, 0x400);
    REG("credits_lines", &credits_lines, sizeof credits_lines);
    REG("credits_line_count", &credits_line_count, 4);
    REG("heap offset", &g_heap_off, sizeof g_heap_off);
    REG("conversation", g_conv_mem, sizeof g_conv_mem);
    REG("conversation storage", g_conv_storage, sizeof g_conv_storage);
    REG("boss table", g_boss_table, sizeof g_boss_table);
}
// The heap after the base world: compared up to the larger of the two offsets after a case.
static size_t g_heap_base, g_heap_high;
static void heap_clear()
{
    if (g_heap_high > g_heap_base)
        memset(g_heap + g_heap_base, 0, g_heap_high - g_heap_base);
}

// ---- The cases --------------------------------------------------------------------------------------------------------
enum { F_BOSS, F_MUSIC, F_SURF, F_ITEMS, F_MAT, F_CREDITS, F_SPELLS, F_CONV, F_XP, F_SOUNDS, F_N };
static const char *const fn_name[F_N] = {
    "boss_ai_parse_table", "music_feedback_parse_tables", "surfaces_parse_table", "items_parse_table",
    "materials_parse_table", "credits_parse_table", "spells_parse_table", "conversation::parse_table",
    "experience_parse_table", "sounds_parse_table",
};
static int g_side;
static long long g_result;
static char g_arg[128];            // the boss file, the level name, the script name
static int g_boss_stages;
static void run_fn(int f)
{
    switch (f) {
    case F_BOSS:
        if (g_side == 0) cpp_boss_ai_parse_table(g_arg, g_boss_stages, g_boss_table, 10);
        else boss_ai_parse_table(g_arg, g_boss_stages, g_boss_table, 10);
        break;
    case F_MUSIC: if (g_side == 0) cpp_music_feedback_parse_tables(); else music_feedback_parse_tables(); break;
    case F_SURF: if (g_side == 0) cpp_surfaces_parse_table(g_arg); else surfaces_parse_table(g_arg); break;
    case F_ITEMS: if (g_side == 0) cpp_items_parse_table(); else items_parse_table(); break;
    case F_MAT: if (g_side == 0) cpp_materials_parse_table(); else materials_parse_table(); break;
    case F_CREDITS: if (g_side == 0) cpp_credits_parse_table(); else credits_parse_table(); break;
    case F_SPELLS: if (g_side == 0) cpp_spells_parse_table(); else spells_parse_table(); break;
    case F_CONV:
        g_result = g_side == 0 ? static_cast<conversation_tg_cpp *>(g_conv)->cpp_parse_table(g_arg) : g_conv->parse_table(g_arg);
        break;
    case F_XP: if (g_side == 0) cpp_experience_parse_table(); else experience_parse_table(); break;
    case F_SOUNDS: if (g_side == 0) cpp_sounds_parse_table(); else sounds_parse_table(); break;
    }
}
static volatile int g_f;
__attribute__((noinline)) static void run_side(int f, int side)
{
    g_side = side;
    g_len = 0;
    g_stub_hits = 0;
    g_result = 0;
    g_in_case = true;
    g_jmp_set = true;
    g_f = f;
    if (getenv("TG_DIFFTEST_TRACE"))
        fprintf(stderr, "  side %d\n", side);
    if (setjmp(g_jmp) == 0)
        run_fn(g_f);
    else
        L("(ended by DebugError)\n");
    g_jmp_set = false;
    g_in_case = false;
}

// The main file of each parser (the per-level ones take g_arg).
static const char *main_file(int f)
{
    switch (f) {
    case F_MUSIC: return xs() & 1 ? "music.tbl" : "feedback.tbl";
    case F_ITEMS: return "items.tbl";
    case F_MAT: return "materials.tbl";
    case F_CREDITS: return "credits.tbl";
    case F_SPELLS: return "spells.tbl";
    case F_XP: return "experience.tbl";
    case F_SOUNDS: return "sounds.tbl";
    }
    return NULL;
}
static const char *g_boss_files[] = { "darkjo_boss.tbl", "ghost_rider_boss.tbl", "gsal_boss.tbl", "machival_boss.tbl",
                                      "murod_oni_boss.tbl", "phoenix_boss.tbl", "pyrul_boss.tbl", "serp_boss.tbl", "titus_boss.tbl" };
static const int g_boss_stage_counts[] = { 1, 3, 3, 1, 1, 3, 3, 3, 3 };
static int g_surf_files[256], g_nsurf, g_dlg_files[256], g_ndlg;

// The generated conversation: every line kind, action kind and reference kind.
static const char g_gen_dlg[] =
    "$Character: \"Alpha\"\r\n+Move in time: 2500\r\n+Move out time: 900\r\n+Flags: \"Cflag_NoAbort\" \"Cflag_Important\"\r\n"
    "+Topic: {Hello#1}\r\n+Shop\r\n+Hidden\r\n"
    "+PCText: {Hi there}\r\n+Trigger: \"trig1\"\r\n+Event: \"ev1\"\r\n"
    "+NPCText: \"Alpha\" {Welcome}\r\n+Unhide by item: {Later} \"Short Sword\"\r\n+Unhide by gold: {Later} 50\r\n"
    "+Unhide by event: {Later} \"lenele\" \"flag1\"\r\n+NPCText: \"Stranger\" {Who}\r\n+NPCText: {Plain}\r\n"
    "+JosephText: {J}\r\n+Hide by item: {Later} \"Club\"\r\n+Hide by gold: {Later} 10\r\n+Hide by event: {Later} \"iona\" \"flag2\"\r\n"
    "+RosalindText: {R}\r\n+AddXP: 100 \"Joseph\"\r\n+AddXP: 50\r\n+FleceText: {F}\r\n+AddSP: 3 \"Flece\"\r\n"
    "+JekharText: {K}\r\n+AdjustGP: -20\r\n+Gain item: \"Club\"\r\n+Lose item: \"Short Sword\"\r\n"
    "+Add topic: {Later} {Hello#1} {Bye} To: \"Beta\"\r\n+Remove topic: {Later} From: \"Beta\"\r\n+Add initial topic: {Later}\r\n"
    "+Remove initial topic: {Later}\r\n+Hide topic: {Later}\r\n+Unhide topic: {Later}\r\n+Hide quest: { \"Quest A\" }\r\n"
    "+Unhide quest: {\"Quest B\" }\r\n+Set important\r\n+Clear important: \"Beta\"\r\n+Set important: \"Nobody\"\r\n"
    "+Set hail topic: {Later} For: \"Beta\"\r\n"
    "+Topic: {Later}\r\n+NPCText: {Later text}\r\n+Farewell\r\n"
    "+Topic: {Bye}\r\n+PCText: {Bye}\r\n+Clear important\r\n"
    "$Initial topics: {Hello#1} {Bye}\r\n"
    "$Character: \"Beta\"\r\n+Topic: {Other}\r\n+PCText: {x}\r\n+Add topic: {Later} To: \"Alpha\"\r\n+Topic: {\"Farewell.\"}\r\n+PCText: {y}\r\n"
    "$Initial topics: {Other}\r\n$End\r\n";

// A random edit of a table (the made-up broken cases).
static char g_edit[4 << 20];
static size_t edit_table(const char *src, size_t n, int kind)
{
    size_t len = n < sizeof g_edit - 4096 ? n : sizeof g_edit - 4096;
    memcpy(g_edit, src, len);
    g_edit[len] = 0;
    if (len == 0)
        return 0;
    size_t at = (size_t)ri(0, (int)len - 1);
    // the line around `at`
    size_t ls = at, le = at;
    while (ls > 0 && g_edit[ls - 1] != '\n') ls--;
    while (le < len && g_edit[le] != '\n') le++;
    if (le < len) le++;
    switch (kind) {
    case 0: // delete the line
        memmove(g_edit + ls, g_edit + le, len - le);
        return len - (le - ls);
    case 1: // double the line
        memmove(g_edit + le + (le - ls), g_edit + le, len - le);
        memcpy(g_edit + le, g_edit + ls, le - ls);
        return len + (le - ls);
    case 2: // cut the file there (a missing #End)
        return at;
    case 3: { // a token replaced: a number where text is expected, text where a number is
        static const char *const toks[] = { "12", "-3", "4.5", "\"x\"", "word", "{t}", "#End", "$Name:", "\"\"", "+Flags:" };
        const char *t = toks[ri(0, 9)];
        size_t ts = at;
        while (ts < len && isspace((unsigned char)g_edit[ts])) ts++;
        size_t te = ts;
        while (te < len && !isspace((unsigned char)g_edit[te])) te++;
        size_t tl = strlen(t);
        memmove(g_edit + ts + tl, g_edit + te, len - te);
        memcpy(g_edit + ts, t, tl);
        return len - (te - ts) + tl;
    }
    case 4: { // a name that is too long: a quoted string of 300 to 1500 characters
        int ln = ri(300, 1500);
        char *q = (char *)memchr(g_edit + at, '"', len - at);
        if (!q) q = (char *)memchr(g_edit + at, '{', len - at);
        if (!q) return len;
        size_t qs = (size_t)(q - g_edit) + 1;
        memmove(g_edit + qs + ln, g_edit + qs, len - qs);
        for (int i = 0; i < ln; i++) g_edit[qs + i] = (char)('a' + i % 26);
        return len + ln;
    }
    case 5: { // a full table: the first record block repeated many times (past the table's bound)
        char *r = strstr(g_edit, "$Name:");
        if (!r) return len;
        char *r2 = strstr(r + 6, "$Name:");
        if (!r2) return len;
        size_t bs = (size_t)(r - g_edit), bl = (size_t)(r2 - r);
        int times = ri(60, 700);
        if (len + bl * times > sizeof g_edit - 4096) times = (int)((sizeof g_edit - 4096 - len) / bl);
        memmove(g_edit + bs + bl * times, g_edit + bs, len - bs);
        for (int i = 0; i < times; i++) memcpy(g_edit + bs + bl * i, g_edit + bs + bl * times, bl);
        return len + bl * times;
    }
    }
    return len;
}

// Set up a case: which parser, which file, which edit. Returns false if the case cannot run.
enum { K_REAL, K_EDIT, K_MISSING, K_GEN };
struct case_desc { int f; int kind; int edit; char file[64]; };
static bool prepare(case_desc *c)
{
    g_case_file.name[0] = 0;
    g_missing[0] = 0;
    const char *file = NULL;
    switch (c->f) {
    case F_BOSS: { int i = ri(0, 8); snprintf(g_arg, sizeof g_arg, "%s", g_boss_files[i]); g_boss_stages = g_boss_stage_counts[i]; file = g_arg; break; }
    case F_SURF: { if (!g_nsurf) return false; file = g_files[g_surf_files[ri(0, g_nsurf - 1)]].name; snprintf(g_arg, sizeof g_arg, "%.*s.lvl", (int)(strlen(file) - 13), file); break; }
    case F_CONV: { if (!g_ndlg) return false; file = g_files[g_dlg_files[ri(0, g_ndlg - 1)]].name; snprintf(g_arg, sizeof g_arg, "%.*s", (int)(strlen(file) - 8), file); break; }
    default: file = main_file(c->f); break;
    }
    if (c->kind == K_GEN) {
        snprintf(g_arg, sizeof g_arg, "gen");
        set_case_file("gen_dlg.tbl", g_gen_dlg, sizeof g_gen_dlg - 1);
        snprintf(c->file, sizeof c->file, "gen_dlg.tbl");
        if (xs() & 1) {
            size_t n = edit_table(g_gen_dlg, sizeof g_gen_dlg - 1, ri(0, 4));
            set_case_file("gen_dlg.tbl", g_edit, n);
        }
        return true;
    }
    snprintf(c->file, sizeof c->file, "%s", file);
    tfile *rf = real_file(file);
    if (!rf)
        return false;
    if (c->kind == K_MISSING) {
        snprintf(g_missing, sizeof g_missing, "%s", file);
        return true;
    }
    if (c->kind == K_EDIT) {
        // a full table only where the parser bounds it (items: the stack record; feedback: DebugError 695); music.tbl,
        // the surfaces and sounds.tbl have no bound and the C++ writes past the table (not a case)
        if (c->edit == 5 && !(c->f == F_ITEMS || !_stricmp(file, "feedback.tbl")))
            c->edit = 1;
        size_t n = edit_table(rf->data, (size_t)rf->size, c->edit);
        set_case_file(file, g_edit, n);
        if (getenv("TG_DIFFTEST_TRACE")) { FILE *fp = fopen("edit.tbl", "wb"); if (fp) { fwrite(g_edit, 1, n, fp); fclose(fp); } }
    }
    return true;
}
// The parsers whose missing file is a case: the others read a NULL buffer (the C++ and the original fault there).
static bool missing_ok(int f) { return f == F_BOSS || f == F_SURF || f == F_CREDITS || f == F_CONV || f == F_SOUNDS; }

// A real case must parse records: the count each parser leaves.
static bool real_ok(int f, char *why, size_t n)
{
    switch (f) {
    case F_ITEMS: if (num_item_types > 0) return true; break;
    case F_MUSIC: if (num_music_tracks > 0 && *tables_game_gs_d.num_feedback_sounds > 0) return true; break;
    case F_SURF: return true;   // the default and the pairs (a level may list none)
    case F_CREDITS: if (credits_line_count > 0) return true; break;
    case F_CONV: if (g_result == 0 && g_conv->speakers) return true; break;
    case F_BOSS: if (g_boss_table[0][0].enabled == 1) return true; break;
    case F_SPELLS: if (spells[MAX_SPELLS - 1].name) return true; break;
    case F_MAT: if (materials[MAX_MATERIALS - 1].id == MAX_MATERIALS - 1) return true; break;
    case F_XP: if (xp_level_table[NUM_XP_LEVELS - 1].xp > 0) return true; break;
    case F_SOUNDS: if (sounds[0].name[0]) return true; break;
    }
    snprintf(why, n, "no records parsed");
    return false;
}

// ---- main -----------------------------------------------------------------------------------------------------------
static char log_c[sizeof g_log];
static long long calls[F_N], diffs[F_N], errs[F_N];
static bool load_tables(const char *path)
{
    FILE *fp = fopen(path, "rb");
    if (!fp)
        return false;
    fseek(fp, 0, SEEK_END);
    long sz = ftell(fp);
    fseek(fp, 0, SEEK_SET);
    unsigned char *blob = (unsigned char *)malloc(sz);
    fread(blob, 1, sz, fp);
    fclose(fp);
    g_blast_cap = (size_t)sz + 512 * 2 + SCRATCH + 16;
    g_blast = (char *)malloc(g_blast_cap);
    unsigned count;
    memcpy(&count, blob, 4);
    size_t at = 4;
    for (unsigned i = 0; i < count && g_nfiles < 512; i++) {
        tfile *f = &g_files[g_nfiles++];
        size_t nl = strlen((char *)blob + at);
        snprintf(f->name, sizeof f->name, "%s", (char *)blob + at);
        at += nl + 1;
        unsigned fs;
        memcpy(&fs, blob + at, 4);
        at += 4;
        f->data = g_blast + g_blast_used;
        f->size = (int)fs;
        memcpy(f->data, blob + at, fs);
        f->data[fs] = 0;
        g_blast_used += fs + 1;
        at += fs;
        size_t l = strlen(f->name);
        if (l > 13 && !_stricmp(f->name + l - 13, "_surfaces.tbl"))
            g_surf_files[g_nsurf++] = g_nfiles - 1;
        if (l > 8 && !_stricmp(f->name + l - 8, "_dlg.tbl"))
            g_dlg_files[g_ndlg++] = g_nfiles - 1;
    }
    g_scratch = g_blast + g_blast_used;
    free(blob);
    return true;
}

int main(int argc, char **argv)
{
    long long cases = argc > 1 ? atoll(argv[1]) : 20000;
    unsigned long long seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    const char *tables = argc > 3 ? argv[3] : NULL;
    const char *only = getenv("TG_DIFFTEST_ONLY");
    bool trace = getenv("TG_DIFFTEST_TRACE") != NULL;
    freopen("NUL", "w", stdout);
    if (!tables || !load_tables(tables)) {
        // no game folder: the made-up conversation only
        g_blast_cap = SCRATCH + 16;
        g_blast = (char *)malloc(g_blast_cap);
        g_scratch = g_blast;
    }
    file_blast_buffer = g_blast;
    g_conv = new (g_conv_mem) conversation();
    g_conv->pool.Init(g_conv_storage, sizeof g_conv_storage);
    register_state();

    // The base world: the parsers the others read (spells for spell_find_by_name, items for item_type_find), the C++.
    items_alloc_pool.Init(items_alloc_buffer, POOL64(0x12000));
    g_jmp_set = true;
    if (setjmp(g_jmp) == 0 && real_file("spells.tbl")) {
        cpp_spells_parse_table();
        cpp_materials_parse_table();
        cpp_items_parse_table();
        cpp_sounds_parse_table();
    }
    g_jmp_set = false;
    g_heap_base = g_heap_high = g_heap_off;
    take(&base);

    long long total = 0, real_fail = 0, stub_cases = 0, nerr = 0;
    char first_real_fail[300] = "";
    // 1. every real table once (each parser on each of its files), 2. the made-up cases
    case_desc list_real[600];
    int nreal = 0;
    if (g_nfiles) {
        for (int f = 0; f < F_N; f++) {
            if (f == F_BOSS) { for (int i = 0; i < 9; i++) { list_real[nreal].f = f; list_real[nreal].kind = K_REAL; list_real[nreal].edit = i; nreal++; } }
            else if (f == F_SURF) { for (int i = 0; i < g_nsurf; i++) { list_real[nreal].f = f; list_real[nreal].kind = K_REAL; list_real[nreal].edit = i; nreal++; } }
            else if (f == F_CONV) { for (int i = 0; i < g_ndlg; i++) { list_real[nreal].f = f; list_real[nreal].kind = K_REAL; list_real[nreal].edit = i; nreal++; } }
            else if (f == F_MUSIC) { list_real[nreal].f = f; list_real[nreal].kind = K_REAL; list_real[nreal].edit = 0; nreal++; }
            else { list_real[nreal].f = f; list_real[nreal].kind = K_REAL; list_real[nreal].edit = 0; nreal++; }
        }
    }
    long long ncases = nreal + cases;
    for (long long k = 0; k < ncases; k++) {
        case_desc c;
        g_rng = (seed * 0x9E3779B97F4A7C15ull) ^ ((unsigned long long)k * 0xD1B54A32D192ED03ull) ^ 0x1234567ull;
        if (!g_rng) g_rng = 1;
        for (int i = 0; i < 4; i++) xs();
        if (k < nreal) {
            c = list_real[k];
        } else {
            c.f = (int)(xs() % F_N);
            int r = ri(0, 99);
            c.kind = r < 8 ? K_MISSING : (r < 22 && c.f == F_CONV) ? K_GEN : (!g_nfiles ? K_GEN : K_EDIT);
            if (c.kind == K_GEN) c.f = F_CONV;
            if (c.kind == K_MISSING && !missing_ok(c.f)) c.kind = K_EDIT;
            c.edit = ri(0, 5);
        }
        if (only && strcmp(only, fn_name[c.f]))
            continue;
        put(&base);
        if (c.kind == K_REAL) {
            // the real file of this case, in order
            g_case_file.name[0] = 0;
            g_missing[0] = 0;
            if (c.f == F_BOSS) { snprintf(g_arg, sizeof g_arg, "%s", g_boss_files[c.edit]); g_boss_stages = g_boss_stage_counts[c.edit]; snprintf(c.file, sizeof c.file, "%s", g_arg); }
            else if (c.f == F_SURF) { const char *fn = g_files[g_surf_files[c.edit]].name; snprintf(g_arg, sizeof g_arg, "%.*s.lvl", (int)(strlen(fn) - 13), fn); snprintf(c.file, sizeof c.file, "%s", fn); }
            else if (c.f == F_CONV) { const char *fn = g_files[g_dlg_files[c.edit]].name; snprintf(g_arg, sizeof g_arg, "%.*s", (int)(strlen(fn) - 8), fn); snprintf(c.file, sizeof c.file, "%s", fn); }
            else snprintf(c.file, sizeof c.file, "%s", fn_name[c.f]);
            if (c.f == F_BOSS && !real_file(g_arg)) continue;
        } else if (!prepare(&c)) {
            continue;
        }
        if (trace)
            fprintf(stderr, "case %lld %s kind %d edit %d %s\n", k, fn_name[c.f], c.kind, c.edit, c.file);
        g_conv->pool.Init(g_conv_storage, sizeof g_conv_storage);   // the conversation starts empty
        if (c.f == F_ITEMS) {
            // as items_init: an empty table and pool (the base world holds the items for item_type_find)
            num_item_types = 0;
            items_table_checksum = 0;
            items_alloc_pool.Init(items_alloc_buffer, POOL64(0x12000));
        }
        take(&st0);
        heap_clear();
        // C++
        run_side(c.f, 0);
        long long res_c = g_result;
        int stubs_c = g_stub_hits;
        size_t len_c = g_len;
        memcpy(log_c, g_log, g_len);
        log_c[len_c] = 0;
        bool err_c = strstr(log_c, "(ended by DebugError)") != NULL;
        char why_real[100] = "";
        bool ok_c = c.kind != K_REAL || (!err_c && !stubs_c && real_ok(c.f, why_real, sizeof why_real));
        size_t heap_c = g_heap_off;
        take(&stA);
        unsigned char *heap_copy = (unsigned char *)malloc(heap_c - g_heap_base + 1);
        memcpy(heap_copy, g_heap + g_heap_base, heap_c - g_heap_base);
        if (heap_c > g_heap_high) g_heap_high = heap_c;
        if (trace)
            fprintf(stderr, "  C++ log tail: %s\n", log_c + (len_c > 400 ? len_c - 400 : 0));
        put(&st0);
        heap_clear();
        // Rust
        run_side(c.f, 1);
        take(&stB);
        if (g_heap_off > g_heap_high) g_heap_high = g_heap_off;
        calls[c.f]++;
        total++;
        if (err_c) { nerr++; errs[c.f]++; }
        if (stubs_c || g_stub_hits) stub_cases++;
        const char *why = NULL;
        static char wbuf[400];
        if (res_c != g_result) {
            snprintf(wbuf, sizeof wbuf, "result C++ %lld Rust %lld", res_c, g_result);
            why = wbuf;
        } else if (len_c != g_len || memcmp(log_c, g_log, g_len)) {
            size_t i = 0;
            while (i < len_c && i < g_len && log_c[i] == g_log[i]) i++;
            size_t s0 = i > 80 ? i - 80 : 0;
            snprintf(wbuf, sizeof wbuf, "log at %zu: C++ \"%.120s\" Rust \"%.120s\"", i, log_c + s0, g_log + s0);
            for (char *p = wbuf; *p; p++) if (*p == '\n' || *p == '\r') *p = '|';
            why = wbuf;
        } else if ((why = diff(&stA, &stB)) != NULL) {
        } else if (g_heap_off != heap_c || memcmp(heap_copy, g_heap + g_heap_base, heap_c - g_heap_base)) {
            why = "heap blocks (operator new) differ";
        }
        free(heap_copy);
        if (why) {
            diffs[c.f]++;
            if (diffs[c.f] <= 3)
                fprintf(stderr, "DIFF case %lld %s (%s, kind %d, edit %d): %s\n", k, fn_name[c.f], c.file, c.kind, c.edit, why);
            if (trace && diffs[c.f] <= 1)
                fprintf(stderr, "--- C++ log:\n%.*s--- Rust log:\n%.*s---\n", (int)(len_c > 4000 ? 4000 : len_c), log_c, (int)(g_len > 4000 ? 4000 : g_len), g_log);
        }
        if (!ok_c) {
            real_fail++;
            if (!first_real_fail[0])
                snprintf(first_real_fail, sizeof first_real_fail, "%s on %s: %s%s%s", fn_name[c.f], c.file, err_c ? "DebugError " : "",
                         stubs_c ? g_stub_last : "", why_real);
            if (getenv("TG_DIFFTEST_ERRLOG"))
                fprintf(stderr, "real case failed: %s on %s\n%.*s\n", fn_name[c.f], c.file, (int)(len_c > 1500 ? 1500 : len_c), log_c + (len_c > 1500 ? len_c - 1500 : 0));
        }
    }
    long long td = 0;
    for (int f = 0; f < F_N; f++) td += diffs[f];
    fprintf(stderr, "tables_game difftest: %lld differences in %lld cases (%d real tables, %lld real cases failed%s%s; %lld ended by "
            "DebugError; %lld reached a stub)\n", td, total, nreal, real_fail, first_real_fail[0] ? ": first " : "", first_real_fail, nerr, stub_cases);
    for (int f = 0; f < F_N; f++)
        fprintf(stderr, "  %-30s %lld calls %lld differences (%lld ended by DebugError)\n", fn_name[f], calls[f], diffs[f], errs[f]);
    return td || real_fail ? 1 : 0;
}
