// file_trace.cpp - the file trace: the bytes of every file the game writes (the saves) and the parsed records of its
// tables (round 6 pilot "save_check", 2026-12-16; src/rust/notes/save_check.md). Not original source. The 64-bit host
// (MODERN_BUILD); without FIXED_BUILD the hooks are empty.
//
// [Debug] FileTrace=1 (off by default; with it off nothing is opened or recorded) writes agent\filetrace.txt (or
// [Debug] FileTraceFile, relative to the game folder), compared with tools/file-trace-diff.mjs. Lines:
//     # filetrace 1
//     E <epoch>                                   a new epoch (a save load, the frame numbers of the StateTrace)
//     O <frame> <table file> <bytes> <fnv64>      a table file opened by TextFile::Open (its text, for reference)
//     F <frame> <file> size <n> h <fnv64>         a file written through File (File::open mode 2 ... File::close)
//       M <offset> <size> <section>               the save's sections (when the bytes are savegame_state's buffer)
//       X <offset> <hex>                          the bytes as written (before File's cipher), 32 per line
//     T <frame> <table> n <records> rs <bytes> h <fnv64> [same]
//       R <i> <hex>                               a record's bytes, pointer fields zeroed (and runtime fields: below)
//       P <i> <field> <text>                      a pointer field: the string, "-" for NULL, or what it points at
// <frame> is exp_repro_frame, or "-" before the first epoch (whose frame numbers depend on load times).
// The tables are read from the game's arrays at the end of the first frame after any TextFile::Open (and at the end of
// the first frame): items, materials, spells, experience, the character records with their move lists, the music
// tracks, the localized strings, the level script table (events.tbl hashes). A table whose bytes did not change since its last dump writes its T line with
// "same" and no records. The dump reads the public arrays, which are the same symbols when Rust owns the data
// (char_infos, move_infos, localize_strings: Rust statics under those names), so the C++ and the --rust builds dump
// alike.
// Runtime fields, not parse results, are zeroed and not printed: ItemType.mesh (paged in and out), the sound handles
// of sound_ref (loaded with the level), move_info.anim (the skeleton, loaded with the character).
// Hooks (all under MODERN_BUILD): vsdk/unnamed_vfile_0x5128b0.cpp (File::open_found's write branch, File::close),
// vsdk/unnamed_vfile_rw_0x525720.cpp (File::write), vsdk/parse.cpp (TextFile::Open), experimental/exp_hooks.cpp
// (exp_frame_end). File::write_line (text-mode files) is not recorded; no save uses it.
#ifdef MODERN_BUILD

#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include <stdarg.h>

#ifdef FIXED_BUILD
#include "modern/modern.h"
#include "modern/repro_time.h"
#include "vsdk/vfile/file.h"
#include "experimental/experimental.h"
#include "summoner/summoner.h"
#include "levelscripts/savegame.h"
#include "engine/objects/items.h"
#include "engine/spells/spells.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/gamesound/gamesound.h"
#include "vsdk/localize/localize.h"
#include "levelscripts/level_scripts.h"

extern alt_texture_set *alt_texture_lists[256];

// Round 14, stage 1 (src/rust/notes/traces_b.md): under RUST_TRACES_B the five entry points below are cpp_* (the C++
// writer, the reference) and modern/rust_traces_b.cpp defines the public names: each hands its event to the Rust writer
// (src/rust/pathfinding/src/traces_b/file.rs) when [Debug] RustTraces is 1 or 2, and always to this one, which opens no
// file under 1 (ft_init) and so only stamps the files' dates there.
#ifdef RUST_TRACES_B
extern "C" int tb_rust_traces();
#define modern_ft_file_open cpp_modern_ft_file_open
#define modern_ft_file_write cpp_modern_ft_file_write
#define modern_ft_file_close cpp_modern_ft_file_close
#define modern_ft_table_open cpp_modern_ft_table_open
#define modern_file_trace_frame cpp_modern_file_trace_frame
#endif
// link-build --retire traces_b (RUST_TRACES_B_RETIRED): this writer is left out; the glue calls the Rust writer only and
// stamps the files' dates itself.
#ifndef RUST_TRACES_B_RETIRED

static int ft_on = -1;          // -1: the keys not read yet
static FILE *ft_file;
static int ft_epoch_seen = -1;
static bool ft_tables_pending = true;

struct ft_hash {
    unsigned long long h;
    void bytes(const void *p, size_t n)
    {
        const unsigned char *b = (const unsigned char *)p;
        for (size_t i = 0; i < n; i++)
            h = (h ^ b[i]) * 1099511628211ull;
    }
};
static const unsigned long long FNV0 = 1469598103934665603ull;

static void ft_init()
{
    ft_on = 0;
    if (!modern_host() || modern_ini_int("Debug", "FileTrace", 0) == 0)
        return;
#ifdef RUST_TRACES_B
    if (tb_rust_traces() == 1)
        return;     // the Rust writer alone
#endif
    char name[MAX_PATH], path[MAX_PATH], dir[MAX_PATH];
    modern_ini_str("Debug", "FileTraceFile", "agent\\filetrace.txt", name, sizeof name);
    _snprintf(path, MAX_PATH, "%s\\%s", modern_dir(), name);
    path[MAX_PATH - 1] = 0;
    _snprintf(dir, MAX_PATH, "%s\\agent", modern_dir());
    dir[MAX_PATH - 1] = 0;
    CreateDirectoryA(dir, NULL);
    ft_file = fopen(path, "w");
    if (!ft_file) {
        modern_log("file trace: cannot write %s", path);
        return;
    }
    setvbuf(ft_file, NULL, _IOFBF, 1 << 18);
    fprintf(ft_file, "# filetrace 1\n");
    modern_log("file trace: %s", path);
    ft_on = 1;
}

static bool ft_active()
{
    if (ft_on < 0)
        ft_init();
    return ft_on == 1;
}

// The frame stamp, and an E line at each new epoch.
static void ft_frame_str(char *out, size_t cap)
{
    int epoch = exp_repro_epochs;
    if (epoch != ft_epoch_seen) {
        ft_epoch_seen = epoch;
        fprintf(ft_file, "E %d\n", epoch);
    }
    if (epoch == 0)
        _snprintf(out, cap, "-");
    else
        _snprintf(out, cap, "%d", exp_repro_frame);
    out[cap - 1] = 0;
}

// Printable, no white space, at most max characters ("~" for empty).
static void ft_word(char *out, size_t cap, const char *t, size_t max)
{
    size_t k = 0;
    if (t)
        for (size_t j = 0; t[j] && j < max && k + 1 < cap; j++) {
            unsigned char c = (unsigned char)t[j];
            out[k++] = (c <= ' ' || c >= 0x7f || c == '%') ? '_' : (char)c;
        }
    if (k == 0 && k + 1 < cap)
        out[k++] = '~';
    out[k] = 0;
}

static void ft_hex_lines(const unsigned char *p, size_t n, const char *tag, long long label)
{
    static const char hx[] = "0123456789abcdef";
    char line[80];
    for (size_t off = 0; off < n; off += 32) {
        size_t m = n - off < 32 ? n - off : 32, k = 0;
        for (size_t j = 0; j < m; j++) {
            line[k++] = hx[p[off + j] >> 4];
            line[k++] = hx[p[off + j] & 15];
        }
        line[k] = 0;
        if (label < 0)
            fprintf(ft_file, "%s %x %s\n", tag, (unsigned)off, line);
        else
            fprintf(ft_file, "%s %lld %s\n", tag, label, line);
    }
}

// ---- Files written ------------------------------------------------------------------------------------------------

struct ft_wfile {
    bool open;
    char name[MAX_PATH];
    unsigned char *data;
    size_t len, cap;
    bool is_save;
};
static ft_wfile ft_slots[8];

void modern_ft_file_open(int slot, const char *full_path)
{
    if (!ft_active() || slot < 0 || slot >= 8)
        return;
    ft_wfile *w = &ft_slots[slot];
    w->open = true;
    w->len = 0;
    w->is_save = false;
    // The path relative to the game folder: the two test folders (and a player's) give the same name.
    const char *dir = modern_dir();
    size_t dl = strlen(dir);
    const char *rel = full_path;
    if (_strnicmp(full_path, dir, dl) == 0 && (full_path[dl] == '\\' || full_path[dl] == '/'))
        rel = full_path + dl + 1;
    ft_word(w->name, sizeof w->name, rel, MAX_PATH - 1);
}

void modern_ft_file_write(int slot, const void *buf, int len)
{
    if (ft_on != 1 || slot < 0 || slot >= 8 || !ft_slots[slot].open || len <= 0)
        return;
    ft_wfile *w = &ft_slots[slot];
    if (w->len + len > w->cap) {
        size_t nc = w->cap ? w->cap : 1 << 16;
        while (nc < w->len + len)
            nc *= 2;
        unsigned char *nd = (unsigned char *)realloc(w->data, nc);
        if (!nd)
            return;
        w->data = nd;
        w->cap = nc;
    }
    memcpy(w->data + w->len, buf, len);
    if (w->len == 0 && buf == savegame_state.buffer && len == savegame_state.used)
        w->is_save = true;
    w->len += len;
}

static void ft_section(const char *name, const ubyte *data, int size)
{
    if (!data || !savegame_state.buffer)
        return;
    fprintf(ft_file, "M %x %x %s\n", (unsigned)(data - savegame_state.buffer), (unsigned)size, name);
}

void modern_ft_file_close(int slot)
{
    // Whether FileTrace is on or not: a file written in a repeatable run gets the fixed clock's date (modern/repro_time.h).
    if (slot >= 0 && slot < FILE_MAX_OPEN && (file_slots[slot].mode & FILE_WRITE))
        modern_repro_stamp(file_slots[slot].fp);
    if (ft_on != 1 || slot < 0 || slot >= 8 || !ft_slots[slot].open)
        return;
    ft_wfile *w = &ft_slots[slot];
    w->open = false;
    ft_hash h = { FNV0 };
    h.bytes(w->data, w->len);
    char fr[16];
    ft_frame_str(fr, sizeof fr);
    fprintf(ft_file, "F %s %s size %u h %016llx\n", fr, w->name, (unsigned)w->len, h.h);
    if (w->is_save) {
        savegame &s = savegame_state;
        ft_section("header", s.header.data, s.header.size);
        ft_section("thumbnail", s.thumbnail.data, s.thumbnail.size);
        if (s.visit_counts)
            ft_section("visit_counts", (const ubyte *)s.visit_counts, SAVEGAME_NUM_LEVELS * 4);
        char nm[48];
        for (int l = 0; l < SAVEGAME_NUM_LEVELS; l++) {
            _snprintf(nm, sizeof nm, "level_data[%d]", l);
            ft_section(nm, s.levels[l].data, s.levels[l].size);
        }
        for (int l = 0; l < SAVEGAME_NUM_LEVELS; l++)
            for (int k = 0; k < SAVEGAME_NUM_SLOTS; k++)
                if (s.conversations[l][k].size) {
                    _snprintf(nm, sizeof nm, "conversation[%d][%d]", l, k);
                    ft_section(nm, s.conversations[l][k].data, s.conversations[l][k].size);
                }
        ft_section("items", s.items.data, s.items.size);
        ft_section("inventory", s.inventory.data, s.inventory.size);
        ft_section("living", s.living.data, s.living.size);
        ft_section("camera", s.camera.data, s.camera.size);
        ft_section("item_objects", s.item_objects.data, s.item_objects.size);
        ft_section("quest_flags", s.quest_flags.data, s.quest_flags.size);
        ft_section("level_item_hashes", s.level_item_hashes.data, s.level_item_hashes.size);
        ft_section("two_stage", s.two_stage.data, s.two_stage.size);
        ft_section("map_labels", s.map_labels.data, s.map_labels.size);
        ft_section("hot_buttons", s.hot_buttons.data, s.hot_buttons.size);
    }
    ft_hex_lines(w->data, w->len, "X", -1);
    fflush(ft_file);
}

// ---- Tables -------------------------------------------------------------------------------------------------------

void modern_ft_table_open(const char *name, const char *text, int size)
{
    if (!ft_active())
        return;
    ft_tables_pending = true;
    ft_hash h = { FNV0 };
    if (text && size > 0)
        h.bytes(text, size);
    char fr[16], nm[MAX_PATH];
    ft_frame_str(fr, sizeof fr);
    ft_word(nm, sizeof nm, name, MAX_PATH - 1);
    fprintf(ft_file, "O %s %s %d %016llx\n", fr, nm, size, h.h);
}

// One table dump: records are copied, masked and hashed into a text buffer first, so an unchanged table writes only
// its T line.
struct ft_out {
    char *p;
    size_t len, cap;
    void add(const char *s, size_t n)
    {
        if (len + n + 1 > cap) {
            size_t nc = cap ? cap : 1 << 16;
            while (nc < len + n + 1)
                nc *= 2;
            char *np = (char *)realloc(p, nc);
            if (!np)
                return;
            p = np;
            cap = nc;
        }
        memcpy(p + len, s, n);
        len += n;
        p[len] = 0;
    }
    void addf(const char *fmt, ...)
    {
        char b[1200];
        va_list ap;
        va_start(ap, fmt);
        int n = _vsnprintf(b, sizeof b, fmt, ap);
        va_end(ap);
        if (n < 0 || n >= (int)sizeof b)
            n = (int)sizeof b - 1;
        b[sizeof b - 1] = 0;
        add(b, (size_t)n);
    }
    void hex(const char *tag, int i, const unsigned char *d, size_t n)
    {
        static const char hx[] = "0123456789abcdef";
        char line[80];
        for (size_t off = 0; off < n; off += 32) {
            size_t m = n - off < 32 ? n - off : 32, k = 0;
            for (size_t j = 0; j < m; j++) {
                line[k++] = hx[d[off + j] >> 4];
                line[k++] = hx[d[off + j] & 15];
            }
            line[k] = 0;
            addf("%s %d %s\n", tag, i, line);
        }
    }
};

struct ft_rec {
    ft_out *o;
    int i;
    unsigned char buf[0x1000];
    size_t size;
    void begin(ft_out *out, int index, const void *rec, size_t n)
    {
        o = out;
        i = index;
        size = n < sizeof buf ? n : sizeof buf;
        memcpy(buf, rec, size);
    }
    void zero(size_t off, size_t n)
    {
        if (off <= size && n <= size - off)       // off (size_t)-1: a field outside the record
            memset(buf + off, 0, n);
    }
    void str(size_t off, const char *field, const char *s)
    {
        zero(off, sizeof(void *));
        char w[1024];
        if (!s)
            o->addf("P %d %s -\n", i, field);
        else {
            ft_word(w, sizeof w, s, 1000);
            o->addf("P %d %s %s\n", i, field, w);
        }
    }
    void text(const char *field, const char *s)
    {
        char w[1024];
        ft_word(w, sizeof w, s, 1000);
        o->addf("P %d %s %s\n", i, field, s ? w : "-");
    }
    // A pointer to a block without pointers: its bytes.
    void block(size_t off, const char *field, const void *p, size_t n)
    {
        zero(off, sizeof(void *));
        if (!p) {
            o->addf("P %d %s -\n", i, field);
            return;
        }
        char line[600];
        static const char hx[] = "0123456789abcdef";
        size_t k = 0;
        const unsigned char *b = (const unsigned char *)p;
        for (size_t j = 0; j < n && k + 3 < sizeof line; j++) {
            line[k++] = hx[b[j] >> 4];
            line[k++] = hx[b[j] & 15];
        }
        line[k] = 0;
        o->addf("P %d %s %s\n", i, field, line);
    }
    void index(size_t off, const char *field, long long idx, bool null)
    {
        zero(off, sizeof(void *));
        if (null)
            o->addf("P %d %s -\n", i, field);
        else
            o->addf("P %d %s #%lld\n", i, field, idx);
    }
    void end() { o->hex("R", i, buf, size); }
};

// The last dump's hash per table, to write "same" for an unchanged table.
static unsigned long long ft_last_hash[16];
static bool ft_have_last[16];

static void ft_emit(int id, const char *fr, const char *name, int n, size_t rs, ft_out *o)
{
    ft_hash h = { FNV0 };
    if (o->p)
        h.bytes(o->p, o->len);
    bool same = ft_have_last[id] && ft_last_hash[id] == h.h;
    fprintf(ft_file, "T %s %s n %d rs %u h %016llx%s\n", fr, name, n, (unsigned)rs, h.h, same ? " same" : "");
    if (!same && o->p)
        fwrite(o->p, 1, o->len, ft_file);
    ft_last_hash[id] = h.h;
    ft_have_last[id] = true;
    free(o->p);
}

static void ft_sound(ft_rec &r, size_t off, const char *field, const sound_ref *s)
{
    char f[64];
    _snprintf(f, sizeof f, "%s.name", field);
    f[sizeof f - 1] = 0;
    r.str(off + offsetof(sound_ref, name), f, s->name);
    r.zero(off + offsetof(sound_ref, handle), sizeof(int));
}

#define OFS(type, member) offsetof(type, member)

static void ft_dump_items(const char *fr)
{
    ft_out o = {};
    int n = num_item_types;
    if (n < 0 || n > MAX_ITEM_TYPES)
        n = 0;
    char f[64];
    for (int i = 0; i < n; i++) {
        const ItemType *t = &item_types[i];
        ft_rec r;
        r.begin(&o, i, t, sizeof *t);
        r.str(OFS(ItemType, name), "name", t->name);
        r.str(OFS(ItemType, model), "model", t->model);
        r.zero(OFS(ItemType, mesh), sizeof(void *));
        r.str(OFS(ItemType, animation), "animation", t->animation);
        for (int k = 0; k < 4; k++) {
            _snprintf(f, sizeof f, "skill_mods[%d]", k);
            r.block(OFS(ItemType, skill_mods) + k * sizeof(void *), f, t->skill_mods[k], sizeof(item_mod));
            _snprintf(f, sizeof f, "resist_mods[%d]", k);
            r.block(OFS(ItemType, resist_mods) + k * sizeof(void *), f, t->resist_mods[k], sizeof(item_mod));
        }
        for (int k = 0; k < 2; k++) {
            _snprintf(f, sizeof f, "stat_mods[%d]", k);
            r.block(OFS(ItemType, stat_mods) + k * sizeof(void *), f, t->stat_mods[k], sizeof(item_stat_mod));
        }
        r.block(OFS(ItemType, charge_effect), "charge_effect", t->charge_effect, sizeof(item_charge_effect));
        if (t->kind == 1) {
            // Armour: the union holds the texture names (PTR32 fields: 4 bytes in the 64-bit build).
            for (int a = 0; a < 2; a++)
                for (int b = 0; b < 4; b++)
                    for (int c = 0; c < 4; c++) {
                        size_t off = OFS(ItemType, armour_textures) + ((a * 4 + b) * 4 + c) * sizeof(t->armour_textures[0][0][0]);
                        _snprintf(f, sizeof f, "armour_textures[%d][%d][%d]", a, b, c);
                        const char *s = t->armour_textures[a][b][c];
                        r.zero(off, sizeof(t->armour_textures[0][0][0]));
                        r.text(f, s);
                    }
        } else {
            r.block(OFS(ItemType, weapon_triggered_effect), "weapon_triggered_effect", t->weapon_triggered_effect,
                    sizeof(item_triggered_effect));
        }
        r.block(OFS(ItemType, armour_triggered_effect), "armour_triggered_effect", t->armour_triggered_effect,
                sizeof(item_triggered_effect));
        r.str(OFS(ItemType, description), "description", t->description);
        r.end();
    }
    ft_emit(0, fr, "items", n, sizeof(ItemType), &o);
}

static void ft_dump_materials(const char *fr)
{
    ft_out o = {};
    for (int i = 0; i < MAX_MATERIALS; i++) {
        ft_rec r;
        r.begin(&o, i, &materials[i], sizeof materials[i]);
        r.end();
    }
    ft_emit(1, fr, "materials", MAX_MATERIALS, sizeof(material), &o);
}

static void ft_dump_spells(const char *fr)
{
    ft_out o = {};
    for (int i = 0; i < MAX_SPELLS; i++) {
        const spell_info *s = &spells[i];
        ft_rec r;
        r.begin(&o, i, s, sizeof *s);
        r.str(OFS(spell_info, name), "name", s->name);
        r.str(OFS(spell_info, cast_effect), "cast_effect", s->cast_effect);
        ft_sound(r, OFS(spell_info, cast_sound), "cast_sound", &s->cast_sound);
        r.str(OFS(spell_info, hit_effect), "hit_effect", s->hit_effect);
        ft_sound(r, OFS(spell_info, hit_sound), "hit_sound", &s->hit_sound);
        r.str(OFS(spell_info, preloaded_hit_effect), "preloaded_hit_effect", s->preloaded_hit_effect);
        r.str(OFS(spell_info, misc_effect), "misc_effect", s->misc_effect);
        ft_sound(r, OFS(spell_info, misc_sound), "misc_sound", &s->misc_sound);
        r.str(OFS(spell_info, banish_effect), "banish_effect", s->banish_effect);
        ft_sound(r, OFS(spell_info, banish_sound), "banish_sound", &s->banish_sound);
        r.end();
    }
    ft_emit(2, fr, "spells", MAX_SPELLS, sizeof(spell_info), &o);
}

static void ft_dump_experience(const char *fr)
{
    ft_out o = {};
    for (int i = 0; i < NUM_XP_LEVELS; i++) {
        ft_rec r;
        r.begin(&o, i, &xp_level_table[i], sizeof xp_level_table[i]);
        r.end();
    }
    ft_emit(3, fr, "experience", NUM_XP_LEVELS, sizeof(xp_level), &o);
}

static void ft_dump_charinfo(const char *fr)
{
    ft_out o = {};
    int n = num_char_infos;
    if (n < 0 || n > 256)
        n = 0;
    char f[64];
    for (int i = 0; i < n; i++) {
        const char_info *c = &char_infos[i];
        ft_rec r;
        r.begin(&o, i, c, sizeof *c);
        r.str(OFS(char_info, name), "name", c->name);
        r.str(OFS(char_info, portrait), "portrait", c->portrait);
        r.str(OFS(char_info, texture_effect), "texture_effect", c->texture_effect);
        r.str(OFS(char_info, vfx), "vfx", c->vfx);
        ft_sound(r, OFS(char_info, alert_sound), "alert_sound", &c->alert_sound);
        for (int k = 0; k < 0x10; k++) {
            _snprintf(f, sizeof f, "prop_tags[%d]", k);
            r.str(OFS(char_info, prop_tags) + k * sizeof(void *), f, c->prop_tags[k]);
        }
        r.index(OFS(char_info, cast_spells), "cast_spells", c->cast_spells ? (long long)(c->cast_spells - charinfo_cast_spells) : 0,
                c->cast_spells == NULL);
        r.str(OFS(char_info, light_pos), "light_pos", c->light_pos);
        r.zero(OFS(char_info, alt_textures), sizeof(void *));
        r.text("alt_textures", c->alt_textures ? c->alt_textures->name : NULL);
        r.index(OFS(char_info, alt_parent), "alt_parent", c->alt_parent ? (long long)(c->alt_parent - char_infos) : 0,
                c->alt_parent == NULL);
        // The move lists: one P line per move, its bytes with the pointers and the runtime fields zeroed, then its strings.
        for (int k = 0; k < 0x10; k++) {
            r.zero(OFS(char_info, moves) + k * sizeof(void *), sizeof(void *));
            int j = 0;
            for (const move_info *m = (const move_info *)c->moves[k]; m && j < 512; m = m->next, j++) {
                move_info copy = *m;
                copy.action = NULL;
                copy.anim_file = NULL;
                copy.anim = 0;
                copy.sound.name = NULL;
                copy.sound.handle = 0;
                copy.next = NULL;
                copy.hit_tag = NULL;
                copy.effect = NULL;
                _snprintf(f, sizeof f, "moves[%d][%d]", k, j);
                r.block((size_t)-1, f, &copy, sizeof copy);
                char a[4][300];
                ft_word(a[0], sizeof a[0], m->action, 280);
                ft_word(a[1], sizeof a[1], m->anim_file, 280);
                ft_word(a[2], sizeof a[2], m->hit_tag, 280);
                ft_word(a[3], sizeof a[3], m->effect, 280);
                char sn[300];
                ft_word(sn, sizeof sn, m->sound.name, 280);
                o.addf("P %d moves[%d][%d].s %s %s %s %s %s\n", i, k, j, m->action ? a[0] : "-", m->anim_file ? a[1] : "-",
                       m->hit_tag ? a[2] : "-", m->effect ? a[3] : "-", m->sound.name ? sn : "-");
            }
        }
        r.end();
    }
    ft_emit(4, fr, "charinfo", n, sizeof(char_info), &o);
}

static void ft_dump_music(const char *fr)
{
    ft_out o = {};
    int n = num_music_tracks;
    if (n < 0 || n > MAX_MUSIC_TRACKS)
        n = 0;
    for (int i = 0; i < n; i++) {
        ft_rec r;
        r.begin(&o, i, &music_tracks[i], sizeof music_tracks[i]);
        r.str(OFS(music_track, name), "name", music_tracks[i].name);
        r.str(OFS(music_track, filename), "filename", music_tracks[i].filename);
        r.end();
    }
    ft_emit(5, fr, "music", n, sizeof(music_track), &o);
}

// The level script table: events.tbl's flag / int / float name hashes per level (events_parse_table) and the automap
// layers. The function pointers differ between builds (C++ or Rust bodies): only NULL or not is printed.
static void ft_hashes(ft_rec &r, size_t off, const char *field, const unsigned int *h, int n)
{
    r.zero(off, sizeof(void *));
    if (!h || n <= 0 || n > 4096) {
        r.o->addf("P %d %s %s\n", r.i, field, h ? "?" : "-");
        return;
    }
    char f[64];
    for (int k = 0; k < n; k += 64) {
        _snprintf(f, sizeof f, "%s[%d]", field, k);
        f[sizeof f - 1] = 0;
        r.block((size_t)-1, f, h + k, (size_t)((n - k < 64 ? n - k : 64) * 4));
    }
}

static void ft_dump_level_scripts(const char *fr)
{
    ft_out o = {};
    for (int i = 0; i < NUM_LEVEL_SCRIPTS; i++) {
        const level_script_info *l = &level_script_table[i];
        ft_rec r;
        r.begin(&o, i, l, sizeof *l);
        r.str(OFS(level_script_info, name), "name", l->name);
        r.index(OFS(level_script_info, init), "init", 1, l->init == NULL);
        r.index(OFS(level_script_info, frame), "frame", 1, l->frame == NULL);
        r.index(OFS(level_script_info, leave), "leave", 1, l->leave == NULL);
        r.index(OFS(level_script_info, use), "use", 1, l->use == NULL);
        r.index(OFS(level_script_info, unused14), "unused14", 1, l->unused14 == NULL);
        r.index(OFS(level_script_info, action), "action", 1, l->action == NULL);
        r.str(OFS(level_script_info, music), "music", l->music);
        ft_hashes(r, OFS(level_script_info, flag_hashes), "flag_hashes", l->flag_hashes, l->num_flags);
        ft_hashes(r, OFS(level_script_info, int_hashes), "int_hashes", l->int_hashes, l->num_ints);
        ft_hashes(r, OFS(level_script_info, float_hashes), "float_hashes", l->float_hashes, l->num_floats);
        r.end();
    }
    ft_emit(7, fr, "level_scripts", NUM_LEVEL_SCRIPTS, sizeof(level_script_info), &o);
}

static void ft_dump_strings(const char *fr)
{
    ft_out o = {};
    for (int i = 0; i < 1000; i++) {
        ft_rec r;
        r.begin(&o, i, &localize_strings[i], sizeof(char *));
        r.str(0, "text", localize_strings[i]);
        // No R line: the record is the one pointer.
    }
    ft_emit(6, fr, "strings", 1000, sizeof(char *), &o);
}

static void ft_dump_tables()
{
    char fr[16];
    ft_frame_str(fr, sizeof fr);
    ft_dump_items(fr);
    ft_dump_materials(fr);
    ft_dump_spells(fr);
    ft_dump_experience(fr);
    ft_dump_charinfo(fr);
    ft_dump_music(fr);
    ft_dump_strings(fr);
    ft_dump_level_scripts(fr);
    fflush(ft_file);
}

// exp_frame_end (experimental/exp_hooks.cpp), once per frame.
void modern_file_trace_frame()
{
    if (!ft_active())
        return;
    if (ft_tables_pending) {
        ft_tables_pending = false;
        ft_dump_tables();
    }
}

#endif  // RUST_TRACES_B_RETIRED
#else   // MODERN_BUILD without FIXED_BUILD: the hooks are empty.

void modern_ft_file_open(int, const char *) {}
void modern_ft_file_write(int, const void *, int) {}
void modern_ft_file_close(int) {}
void modern_ft_table_open(const char *, const char *, int) {}
void modern_file_trace_frame() {}

#endif
#endif
