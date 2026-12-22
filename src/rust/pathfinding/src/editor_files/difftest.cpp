// The differential test of the Rust port's editor_files module (2026-12-21, round 13; src/rust/notes/editor_files.md): the
// lane's 54 functions on made-up worlds, the C++ reference body (cpp_<name>, the editor units compiled with RUST_EDITOR_FILES,
// RUST_EDITOR_WINDOWS and RUST_EDITOR_WORLD) against the Rust export (rs_editor_files_<name>), with stand-ins for every function
// they call. Each stand-in logs its call (an id, its arguments: strings by content, pointers by what they point at) and answers
// from a hash of the case seed and the call's position in the log, so two sides that make the same calls in the same order get the
// same answers. File::write_line logs every line written, so the written files are compared line for line. After each side the
// log, the result and the world (script objects, navpoints, characters, the editor's globals, the list boxes' entry rings, the
// dialog list, everything operator new returned) are kept; the world is written back before the other side runs. Built and run by
// tools/rust-editor_files-difftest.mjs. Not original code; no game files.
//
//   editor_files-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <windows.h>
#include <setjmp.h>
#include "vsdk/os/stringpool.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/snd/snd.h"
#include "vsdk/vfile/file.h"
#include "vsdk/parse/parse.h"
#include "vsdk/ui/ui.h"
#include "vsdk/ui/ui_gadgets.h"
#include "vsdk/ui/window.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "engine/gamesound/gamesound.h"
#include "engine/s3d/s3d.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "summoner/unnamed_script_editor_0x4de0b0.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/script_internal.h"
#include "engine/rust/editor_files_rust.h"

#pragma GCC diagnostic ignored "-Wdelete-non-abstract-non-virtual-dtor"

// ---- The arenas -------------------------------------------------------------------------------------------------------------
// Below 4 GB (script_action::text and door_info::key are 32-bit pointers). W: the world of a case (built once, saved, written back
// before each side); D: what the sides allocate (operator new, StringPool::Add, file lists, new entries), reset before each side, so
// both sides get the same addresses.
static unsigned char *W, *D;
static size_t w_pos, d_pos;
static const size_t W_SIZE = 4 << 20, D_SIZE = 4 << 20;
static void *walloc(size_t n)
{
    n = (n + 15) & ~(size_t)15;
    void *p = W + w_pos;
    w_pos += n;
    if (w_pos > W_SIZE) { fprintf(stderr, "world arena full\n"); exit(2); }
    memset(p, 0, n);
    return p;
}
static void *dalloc(size_t n)
{
    n = (n + 15) & ~(size_t)15;
    void *p = D + d_pos;
    memset(p, 0xcd, n);
    d_pos += n;
    if (d_pos > D_SIZE) { fprintf(stderr, "dynamic arena full\n"); exit(2); }
    return p;
}
static char *wstr(const char *s)
{
    char *p = (char *)walloc(strlen(s) + 1);
    strcpy(p, s);
    return p;
}

// ---- The call log and the answers ----------------------------------------------------------------------------------------------
static uint64_t case_seed;
static int call_no;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t ans(int id) { return mix(case_seed * 0x9e3779b97f4a7c15ull + (uint64_t)call_no * 1000003u + (uint64_t)id); }
static int ans_int(int id, int n) { return (int)(ans(id) % (uint64_t)n); }

#define LOG_MAX 16384
struct log_t {
    int n;
    uint64_t v[LOG_MAX];
};
static log_t log_a, log_b;
static log_t *cur_log;
static void lg(uint64_t x)
{
    if (!cur_log)
        return;
    if (cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n++] = x;
}
static uint64_t sh(const char *s)
{
    if (!s)
        return 0x5a5a;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
static void call(int id) { lg(0x1000 + id); call_no++; }

// Frame objects (File, TextFile, file lists) get an id in the order they are constructed on a side.
static const void *frames[64];
static int n_frames;
static int frame_id(const void *p)
{
    for (int i = 0; i < n_frames; i++)
        if (frames[i] == p)
            return i;
    return -1;
}
static uint64_t lp(const void *p)
{
    uintptr_t u = (uintptr_t)p;
    if (!p)
        return 0;
    if (u >= (uintptr_t)W && u < (uintptr_t)W + W_SIZE)
        return 0x1000000000ull + (u - (uintptr_t)W);
    if (u >= (uintptr_t)D && u < (uintptr_t)D + D_SIZE)
        return 0x2000000000ull + (u - (uintptr_t)D);
    int f = frame_id(p);
    if (f >= 0)
        return 0x3000000000ull + f;
    // A global of the exe (the same on both sides), or a stack buffer (different: logged as one marker).
    extern char __ImageBase;
    if (u >= (uintptr_t)&__ImageBase && u < (uintptr_t)&__ImageBase + 0x10000000)
        return u;
    return 0x4000000000ull;
}

// ---- The world ----------------------------------------------------------------------------------------------------------------
// Data that no linked unit defines and that the auto stubs (64 KB of zeros) would not fit or fill.
script_object script_objects[MAX_SCRIPT_OBJECTS];
int script_object_count;
script_object cutscene_script_objects[MAX_CUTSCENE_SCRIPT_OBJECTS];
int cutscene_script_object_count;
navpoint navpoints[MAX_NAVPOINTS];
int navpoint_count;
navpoint cutscene_navpoints[MAX_CUTSCENE_NAVPOINTS];
int cutscene_navpoint_count;
ItemType item_types[MAX_ITEM_TYPES];
level_script_info level_script_table[NUM_LEVEL_SCRIPTS];
const char *script_action_names[NUM_SCRIPT_ACTIONS] = {
    "walk to", "run to", "move through", "wait at", "wander", "wander for", "do state", "play action", "play .mvf",
    "play effect", "turn hostile", "wait for go", "say", "die", "label", "goto", "no block", "trigger", "trigger nav",
    "trigger visit", "teleport to", "pass go", "show/hide", "synch", "synch teleport", "follow", "combat mode", "mount anim",
    "dismount anim", "replace weapon", "guard spline", "replace armor", "one hand",
};
const char *locomotion_anim_names[NUM_LOCO_ANIMS] = {
    "stand", "norm_walk", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9", "a10", "a11", "a12", "a13", "a14", "a15", "a16", "statscreen",
};
const char *script_navpoint_type_names[4] = { "level", "cutscene", "camera", "ambient sound" };
const char *team_names[4] = { "Friendly", "Neutral", "Hostile", "Evil" };
extern Character living_list, living_list_inactive;    // data stubs of the tool
extern level_info_block level_info;
extern s3d_level level_s3d;
extern lc_entry lc_entries[50];
extern int lc_entry_count;
extern level_ambient level_ambients[0x80];
extern int level_ambient_count;
extern snd_sound sounds[SND_MAX_SOUNDS];
extern level_item_rec level_items[MAX_LEVEL_ITEMS];
extern int level_item_count;
extern int cur_level_index;
extern bool level_is_town;
extern int ui_key;
extern ui_gadget *ui_current_gadget;
extern int path_scripts, path_tables, path_tables_levels, font_small;
extern Character *cur_character;
extern editor_dialog editor_dialog_list;
extern int editor_dialog_count;
extern Color editor_dialog_colors[6];

// The world's own records.
#define N_CHARS 10
static Character *chars[N_CHARS + 2];   // + the two list heads
static char_info *infos[4];
static const char *char_names[N_CHARS];
static move_info *moves;
static door_info *wdoors;
static int n_doors;
static bool latched_world;              // ui_button::is_latched of the cutscene button (a world value, not a hash)
static bool moves_all;                  // charinfo_find_move finds every move (for the kinds that dereference it)
static bool files_nonempty;             // file_find_files finds at least one file
static ui_listbox_entry *lb_selected[4];  // ui_listbox::get_selected per list box
static ui_listbox *lbs[4];
static int lb_index(ui_listbox *lb)
{
    for (int i = 0; i < 4; i++)
        if (lbs[i] == lb)
            return i;
    return -1;
}
static ui_listbox_entry fallback_entry;
static void *entry_vt[1];
static int n_lines_file;                // the TextFile's lines

// The saved world: named ranges, written back before each side and compared after it.
struct range {
    const char *name;
    void *p;
    size_t n;
    unsigned char *a, *b, *save;
    size_t *dyn;          // the size in use (the arenas), else n
    size_t na, nb;        // the sizes kept after each side
};
static range ranges[64];
static int n_ranges;
static void add_range(const char *name, void *p, size_t n)
{
    range &r = ranges[n_ranges++];
    r.name = name;
    r.p = p;
    r.n = n;
    r.a = (unsigned char *)malloc(n);
    r.b = (unsigned char *)malloc(n);
    r.save = (unsigned char *)malloc(n);
    r.dyn = NULL;
}
static size_t rsize(const range &r) { return r.dyn ? *r.dyn : r.n; }
#define RANGE(v) add_range(#v, (void *)&(v), sizeof(v))
// The allocation arena is not saved: each side starts with it filled with 0xcd up to the high-water mark.
static size_t d_hwm;
static void world_save()
{
    for (int i = 0; i < n_ranges; i++)
        if (ranges[i].p != D)
            memcpy(ranges[i].save, ranges[i].p, rsize(ranges[i]));
}
static void world_restore()
{
    for (int i = 0; i < n_ranges; i++)
        if (ranges[i].p != D)
            memcpy(ranges[i].p, ranges[i].save, rsize(ranges[i]));
    memset(D, 0xcd, d_hwm);
}
// A frame object's address (a stack address, different on the two sides) stored in the arenas, e.g. a file list node's link to
// its head, is replaced by its construction index before the bytes are kept.
static void normalize_frames(unsigned char *p, size_t n)
{
    for (size_t k = 0; k + 8 <= n; k += 8) {
        uint64_t v;
        memcpy(&v, p + k, 8);
        int f = frame_id((const void *)v);
        if (f >= 0) {
            v = 0x3000000000ull + f;
            memcpy(p + k, &v, 8);
        }
    }
}
static void world_keep(bool a)
{
    if (d_pos > d_hwm)
        d_hwm = d_pos;
    normalize_frames(D, d_pos);
    normalize_frames(W, w_pos);
    for (int i = 0; i < n_ranges; i++) {
        size_t n = ranges[i].p == D ? d_pos : rsize(ranges[i]);
        memcpy(a ? ranges[i].a : ranges[i].b, ranges[i].p, n);
        (a ? ranges[i].na : ranges[i].nb) = n;
    }
}

// ---- The stand-ins --------------------------------------------------------------------------------------------------------------
void *operator new(size_t n) { call(1); lg(n); void *p = dalloc(n); memset(p, 0xcd, n); return p; }
void operator delete(void *p) noexcept { call(2); lg(lp(p)); }
void operator delete(void *p, size_t) noexcept { call(2); lg(lp(p)); }

void Color::set(int r, int g, int b, int a) { call(3); lg(lp(this)); lg(r); lg(g); lg(b); lg(a); unsigned char *c = (unsigned char *)this; c[0] = (unsigned char)r; c[1] = (unsigned char)g; c[2] = (unsigned char)b; c[3] = (unsigned char)a; }
void gr_get_string_size(int *w, int *h, const char *s, int len, int font)
{
    call(4); lg(sh(s)); lg(len); lg(font);
    *w = (int)strlen(s) * 7 + ans_int(1, 3);
    *h = 12 + ans_int(2, 20);
}
int gr_split_str(int *lens, int *offs, const char *s, int max_w, int max_lines, char ignore, int font)
{
    call(5); lg(sh(s)); lg(max_w); lg(max_lines); lg(ignore); lg(font);
    int n = (int)strlen(s), k = 0, at = 0;
    if (n == 0)
        return 0;
    int step = 5 + ans_int(1, 40);
    while (at < n && k < max_lines) {
        int l = n - at < step ? n - at : step;
        offs[k] = at;
        lens[k] = l;
        at += l;
        k++;
    }
    return k;
}
int gr_screen_width() { call(6); return 1280; }
int gr_screen_height() { call(7); return 720; }
ui_window::ui_window() { call(8); lg(lp(this)); }
ui_window::~ui_window() { call(9); lg(lp(this)); }
void ui_window::init(int x, int y, int w, int h, int id, int flags) { call(10); lg(lp(this)); lg(x); lg(y); lg(w); lg(h); lg(id); lg(flags); }
void ui_window::dtor() { call(11); lg(lp(this)); }
bool ui_window::is_disabled() { call(12); lg(lp(this)); return ans_int(1, 3) != 0; }
ui_static::ui_static() { call(13); lg(lp(this)); }
void ui_static::create(ui_element *parent, int x, int y, int w, int h, int id, bool owned) { call(14); lg(lp(this)); lg(lp(parent)); lg(x); lg(y); lg(w); lg(h); lg(id); lg(owned); }
void ui_static::set_text(const char *t) { call(15); lg(lp(this)); lg(sh(t)); }
ui_button::ui_button() { call(16); lg(lp(this)); }
void ui_button::create(ui_element *parent, int x, int y, int w, int h, int id, int flags, bool owned) { call(17); lg(lp(this)); lg(lp(parent)); lg(x); lg(y); lg(w); lg(h); lg(id); lg(flags); lg(owned); }
void ui_button::set_text(const char *t) { call(18); lg(lp(this)); lg(sh(t)); }
void ui_button::press() { call(19); lg(lp(this)); }
bool ui_button::is_latched()
{
    call(20); lg(lp(this));
    if (this == &script_editor_cutscene_button)
        return latched_world;
    return ans_int(1, 2);
}
void ui_button::set_latched(bool v) { call(21); lg(lp(this)); lg(v); }
void ui_button::toggle_latched() { call(22); lg(lp(this)); }
ui_state_bitmap::~ui_state_bitmap() { call(23); lg(lp(this)); }
ui_gadget::~ui_gadget() { call(24); lg(lp(this)); }
void ui_element::set_hidden(bool v) { call(25); lg(lp(this)); lg(v); }
void ui_element::set_visible(bool v) { call(26); lg(lp(this)); lg(v); }
void ui_element::set_enabled(bool v) { call(27); lg(lp(this)); lg(v); }
void ui_element::set_disabled(bool v) { call(28); lg(lp(this)); lg(v); }
void ui_gadget::set_focus() { call(29); lg(lp(this)); }
bool ui_gadget::is_shown() { call(30); lg(lp(this)); return ans_int(1, 2); }
bool ui_checkbox::is_checked() { call(31); lg(lp(this)); return ans_int(1, 2); }
void ui_checkbox::set_checked(bool v) { call(32); lg(lp(this)); lg(v); }
static const char *texts[] = { "", "masad", "barbarian-intro", "12", "-3", "0", "Mulik", "abc def", "7", "wander_x", "Aoqi", "1" };
char *ui_inputbox::get_text()
{
    call(33); lg(lp(this));
    static char buf[16][64];
    static int k;
    char *b = buf[k++ & 15];
    strcpy(b, texts[ans_int(1, (int)(sizeof texts / sizeof texts[0]))]);
    return b;
}
int ui_inputbox::set_text(const char *t) { call(34); lg(lp(this)); lg(sh(t)); return 1; }
// The list boxes: rings of entries the world builds; add_entry appends a D-arena entry.
void entry_set_text_standin(ui_listbox_entry *e, const char *s) { call(35); lg(lp(e)); lg(sh(s)); }
void ui_listbox::clear() { call(36); lg(lp(this)); }
ui_listbox_entry *ui_listbox::add_entry(const char *text, int font, int indent, int wrap_indent, int line_spacing)
{
    call(37); lg(lp(this)); lg(sh(text)); lg(font); lg(indent); lg(wrap_indent); lg(line_spacing);
    ui_listbox_entry *e = (ui_listbox_entry *)dalloc(sizeof(ui_listbox_entry));
    memset((void *)e, 0, sizeof *e);
    *(void **)e = entry_vt;
    e->text = (char *)dalloc(strlen(text) + 1);
    strcpy(e->text, text);
    e->data = -1;
    e->prev = entries.prev;
    e->next = &entries;
    entries.prev->next = e;
    entries.prev = e;
    return e;
}
void ui_listbox::select_entry(ui_listbox_entry *e, bool s) { call(38); lg(lp(this)); lg(lp(e)); lg(s); }
ui_listbox_entry *ui_listbox::get_selected()
{
    call(39); lg(lp(this));
    int i = lb_index(this);
    return i >= 0 && lb_selected[i] ? lb_selected[i] : &fallback_entry;
}
void ui_listbox::set_hscroll(int pos) { call(40); lg(lp(this)); lg(pos); }
void ui_listbox::set_vscroll(int pos, bool force) { call(41); lg(lp(this)); lg(pos); lg(force); }
void ui_listbox::recalc_content_size() { call(42); lg(lp(this)); }
void ui_listbox::clear_selection() { call(43); lg(lp(this)); }
void ui_listbox::set_sorted(bool v) { call(44); lg(lp(this)); lg(v); }
void ui_listbox_entry::set_font(int font) { call(45); lg(lp(this)); lg(font); }
// "" only where the caller can take it (script_editor_close): a name without "_cscript.tbl" crashes show_script_dialog (strstr's NULL
// written to, the original's bug).
static bool allow_empty_table;
static const char *tables[] = { "barbarian-intro_cscript.tbl", "x_cscript.tbl", "Act2-Outro_cscript.tbl", "" };
char *cutscene_script_table() { call(46); static char b[64]; strcpy(b, tables[ans_int(1, allow_empty_table ? 4 : 3)]); return b; }
bool cutscene_script_is_active() { call(47); return ans_int(1, 2); }
void cutscene_script_unload() { call(48); }
bool cutscene_script_load(const char *n) { call(49); lg(sh(n)); return ans_int(1, 2); }
void cutscene::unload() { call(50); lg(lp(this)); }
int cutscene::set_data_path(const char *n) { call(51); lg(lp(this)); lg(sh(n)); return ans_int(1, 3) - 1; }
void level_script_reload() { call(52); }
void ui_pop_group() { call(53); }
void camera::set_target(Character *c) { call(54); lg(lp(this)); lg(lp(c)); }
void game_pause(int a, int b) { call(55); lg(a); lg(b); }
bool character_is_serpent_part(Character *c) { call(56); lg(lp(c)); return ans_int(1, 2); }
char *Character::get_name()
{
    call(57); lg(lp(this));
    for (int i = 0; i < N_CHARS; i++)
        if (chars[i] == this)
            return (char *)char_names[i];
    return (char *)"?";
}
int Character::get_team() { call(58); lg(lp(this)); return ans_int(1, 4); }
char *StringPool::Add(const char *s) { call(59); lg(lp(this)); lg(sh(s)); char *p = (char *)dalloc(strlen(s) + 1); strcpy(p, s); return p; }
move_info *charinfo_find_move_any(char_info *info, int anim, bool loaded)
{
    call(60); lg(lp(info)); lg(anim); lg(loaded);
    return ans_int(1, 3) ? &moves[ans_int(2, 8)] : NULL;
}
move_info *charinfo_find_move(char_info *info, int cat, int id, bool loaded)
{
    call(61); lg(lp(info)); lg(cat); lg(id); lg(loaded);
    if (moves_all)
        return &moves[ans_int(2, 8)];
    return ans_int(1, 4) == 0 ? &moves[ans_int(2, 8)] : NULL;
}
int charinfo_load_script_anim(char_info *info, const char *name, int path_id) { call(62); lg(lp(info)); lg(sh(name)); lg(path_id); return ans_int(1, 50) - 1; }
static const char *file_names[] = { "masad_script.tbl", "barbarian-intro_cscript.tbl", "a.mvf", "b.vfx", "x_cscript.tbl", "sewer_script.tbl" };
void file_find_files(file_find_list *list, int path_id, const char *pattern, int flags, void *cb)
{
    call(63); lg(lp(list)); lg(path_id); lg(sh(pattern)); lg(flags); lg(lp(cb));
    if (frame_id(list) < 0 && n_frames < 64)
        frames[n_frames++] = list;
    list->next = list->prev = (file_find_node *)list;
    int n = files_nonempty ? 1 + ans_int(1, 4) : ans_int(1, 4);
    for (int i = 0; i < n; i++) {
        file_find_node *node = (file_find_node *)dalloc(sizeof(file_find_node));
        memset((void *)node, 0, sizeof *node);
        strcpy(node->name, file_names[ans_int(2 + i, 6)]);
        if (cb && !((bool (*)(file_find_node *))cb)(node))
            continue;
        node->prev = list->prev;
        node->next = (file_find_node *)list;
        list->prev->next = node;
        list->prev = node;
    }
}
char *int_to_string(char *buf, int size, int v) { call(64); lg(size); lg(v); snprintf(buf, size, "%d", v); return buf; }
item_info *item_create_weapon(int t) { call(65); lg(t); return ans_int(1, 2) ? (item_info *)dalloc(16) : NULL; }
void character_equip_item(item_info **o1, item_info **o2, Character *c, int slot, item_info *item)
{
    call(66); lg(lp(c)); lg(slot); lg(lp(item));
    *o1 = ans_int(1, 2) ? (item_info *)dalloc(16) : NULL;
    *o2 = ans_int(2, 2) ? (item_info *)dalloc(16) : NULL;
}
void item_free(item_info *i) { call(67); lg(lp(i)); }
void str_copy_append_32(char *out, const char *base, const char *suffix) { call(68); lg(sh(base)); lg(sh(suffix)); snprintf(out, 0x20, "%s%s", base, suffix); }
bool filename_has_cscript_suffix(const char *name) { call(69); lg(sh(name)); size_t n = strlen(name); return n >= 12 && strcmp(name + n - 12, "_cscript.tbl") == 0; }
door_info *door_from_lobj(lobj *l) { call(70); lg(lp(l)); return &wdoors[ans_int(1, n_doors)]; }
// The block is filled with pointers to "?" (script_write_level_script's unset last name slot, the original's bug, reads one).
void *NoRlsAllocPool::Alloc(int n)
{
    call(71); lg(lp(this)); lg(n);
    if (!ans_int(1, 5))
        return NULL;
    void *p = dalloc(n > 0 ? n : 1);
    for (int i = 0; i + 8 <= n; i += 8)
        *(const char **)((char *)p + i) = "?";
    return p;
}
void NoRlsAllocPool::Init(void *buf, int n) { call(72); lg(lp(this)); lg(lp(buf)); lg(n); }
void vector3_to_cstr(char *buf, int n, const vector3 *v, int prec) { call(73); lg(prec); snprintf(buf, n, "< %.*f, %.*f, %.*f >", prec, v->x, prec, v->y, prec, v->z); }
void matrix3_to_cstr(char *buf, int n, const matrix *m, int prec)
{
    call(74); lg(prec);
    const float *f = (const float *)m;
    snprintf(buf, n, "[ %.*f %.*f %.*f / %.*f %.*f %.*f / %.*f %.*f %.*f ]", prec, f[0], prec, f[1], prec, f[2], prec, f[3], prec,
             f[4], prec, f[5], prec, f[6], prec, f[7], prec, f[8]);
}
void matrix::set_from_angles(float p, float b, float h)
{
    call(75); lg(*(uint32_t *)&p); lg(*(uint32_t *)&b); lg(*(uint32_t *)&h);
    float *f = (float *)this;
    float s = sinf(h), c = cosf(h);
    f[0] = c; f[1] = -0.0f; f[2] = -s; f[3] = -0.0f; f[4] = 1.0f; f[5] = 0.0f * s; f[6] = s; f[7] = -sinf(0.0f); f[8] = c;
}
// File and TextFile (frame objects).
File::File() { call(76); if (n_frames < 64) frames[n_frames++] = this; lg(lp(this)); }
File::~File() { call(77); lg(lp(this)); }
bool File::find(const char *name, int path_id) { call(78); lg(lp(this)); lg(sh(name)); lg(path_id); return ans_int(1, 4) == 0; }
int File::get_attributes(const char *name, int path_id) { call(79); lg(lp(this)); lg(sh(name)); lg(path_id); return ans_int(1, 4) == 0 ? 2 : 0; }
int File::open(const char *name, int mode, int path_id) { call(80); lg(lp(this)); lg(sh(name)); lg(mode); lg(path_id); return ans_int(1, 8) == 0 ? -1 : 0; }
int File::close() { call(81); lg(lp(this)); return ans_int(1, 8) == 0 ? -2 : 0; }
void File::write_line(const char *text, int len) { call(82); lg(lp(this)); lg(sh(text)); lg(len); }
int File::Delete(const char *name, int path_id) { call(83); lg(lp(this)); lg(sh(name)); lg(path_id); return ans_int(1, 8) == 0 ? -3 : 0; }
int File::make_backup(const char *new_name, const char *name, int path_id) { call(84); lg(lp(this)); lg(sh(new_name)); lg(sh(name)); lg(path_id); return ans_int(1, 8) == 0 ? -4 : 0; }
static int tf_line;
static bool tf_after_skip;
TextFile::TextFile() { call(85); if (n_frames < 64) frames[n_frames++] = this; lg(lp(this)); tf_line = 0; tf_after_skip = false; }
TextFile::~TextFile() { call(86); lg(lp(this)); }
int TextFile::Open(const char *name, int path_id) { call(87); lg(lp(this)); lg(sh(name)); lg(path_id); return ans_int(1, 4) == 0 ? -1 : 0; }
void TextFile::Close() { call(88); lg(lp(this)); }
// Before SkipTo: n_lines_file lines (one of them now and then this level's "#Level:" line), then "#Ambient Sounds" and "#End" by
// turns, so both copy loops end (C221's endless loop is the editor scenario's, not the test's). After SkipTo: n_lines_file lines,
// then the end of the file.
bool TextFile::ReadLine(char *dest, int n)
{
    call(89); lg(lp(this)); lg(n);
    int k = tf_line++;
    if (tf_after_skip) {
        if (k >= n_lines_file) {
            strcpy(dest, "");
            return false;
        }
        snprintf(dest, n, "rest %d %s", k, texts[ans_int(2, (int)(sizeof texts / sizeof texts[0]))]);
        return true;
    }
    if (k == n_lines_file / 2 && ans_int(3, 2))
        snprintf(dest, n, "#Level: \"%s\"", level_script_table[cur_level_index].name);
    else if (k >= n_lines_file)
        strcpy(dest, ((k - n_lines_file) & 1) ^ ans_int(4, 2) ? "#End" : "#Ambient Sounds");
    else
        snprintf(dest, n, "line %d %s", k, texts[ans_int(2, (int)(sizeof texts / sizeof texts[0]))]);
    return true;
}
bool TextFile::SkipTo(const char *s, const char *stop) { call(90); lg(lp(this)); lg(sh(s)); lg(sh(stop)); tf_line = 0; tf_after_skip = true; return ans_int(1, 2); }
bool TextFile::Accept(const char *s) { call(91); lg(lp(this)); lg(sh(s)); return ans_int(1, 3) != 0; }
void TextFile::Expect(const char *s) { call(92); lg(lp(this)); lg(sh(s)); }
bool TextFile::Peek(const char *s) { call(93); lg(lp(this)); lg(sh(s)); return ans_int(1, 2); }
int TextFile::ParseInt() { call(94); lg(lp(this)); return ans_int(1, 10); }
int TextFile::ParseString(char *dest, int n, char o, char c)
{
    call(95); lg(lp(this)); lg(n); lg(o); lg(c);
    int k = ans_int(1, 4);
    const char *s = k == 0 ? level_info.script_name : k == 1 ? level_info.filename : texts[ans_int(2, (int)(sizeof texts / sizeof texts[0]))];
    snprintf(dest, n, "%s", s);
    return (int)strlen(dest);
}
// The other lanes' functions this lane calls.
void script_editor_show_selection_panel() { call(96); }
void script_editor_fill_action_list() { call(97); }
void script_editor_fill_action_lists() { call(98); }
void script_editor_focus_selection() { call(99); }
void script_editor_set_status(const char *t) { call(100); lg(sh(t)); }
void navpoint_set_name() { call(101); }
int sound_emitter_get_sound(int e) { call(102); lg(e); return ans_int(1, 20); }
int sound_emitter_get_repeat_delay(int e) { call(103); lg(e); return ans_int(1, 100000) - 50; }
ui_gadget *ui_window::find_gadget_by_id(int id)
{
    call(104); lg(lp(this)); lg(id);
    editor_dialog *d = editor_dialog_list.next;
    int k = ans_int(1, 6);
    if (k == 0 || d == &editor_dialog_list)
        return NULL;
    if (k <= 3)
        return (ui_gadget *)d->buttons[k - 1];
    return (ui_gadget *)&script_editor_save_button;
}
// The three deletes the Rust calls (the glue's bodies).
extern "C" {
void editor_files_cb_delete_window(ui_window *w) { delete w; }
void editor_files_cb_delete_static(ui_static *s) { delete s; }
void editor_files_cb_delete_button(ui_button *b) { delete b; }
}
// The dialog callbacks the world stores.
static bool dlg_cb0(int e, int v) { call(105); lg(e); lg(v); return ans_int(1, 2); }
static bool dlg_cb1(int e, int v) { call(106); lg(e); lg(v); return ans_int(1, 2); }
static bool dlg_cb2(int e, int v) { call(107); lg(e); lg(v); return ans_int(1, 2); }
extern "C" void exp_log(const char *, ...) {}

// The public names of the lane's functions: logged, then the C++ body (nested calls, as in the game's check build).
#define PUBV(ret, n, params, args, ...) ret n params { call(200 + __VA_ARGS__); return cpp_##n args; }
PUBV(void, editor_dialog_init, (), (), 0)
PUBV(ui_window *, editor_dialog_show, (int w, const char *t, const char *x, int b, editor_dialog_callback c0, editor_dialog_callback c1, editor_dialog_callback c2, int f), (w, t, x, b, c0, c1, c2, f), 1)
bool editor_dialog_handle_event(int e, int v) { call(202); lg(e); lg(v); return cpp_editor_dialog_handle_event(e, v); }
PUBV(void, editor_dialogs_free_closed, (), (), 3)
void editor_dialog_destroy(editor_dialog *d) { call(204); lg(lp(d)); cpp_editor_dialog_destroy(d); }
int qsort_cmp_strptr(const void *a, const void *b) { call(205); return cpp_qsort_cmp_strptr(a, b); }
bool script_character_uses_navpoint(Character *c, navpoint *np) { call(206); lg(lp(c)); lg(lp(np)); return cpp_script_character_uses_navpoint(c, np); }
PUBV(void, cmd_remove_nav, (), (), 7)
PUBV(void, script_remove_redundant_npc_navpoints, (), (), 8)
PUBV(void, script_editor_close, (), (), 9)
PUBV(void, script_editor_sync_cutscene_button, (), (), 10)
void script_editor_store_string(script_action *a, const char *s) { call(211); lg(lp(a)); lg(sh(s)); cpp_script_editor_store_string(a, s); }
void script_action_format(char *n, char *ar, script_action *a, Character *c) { call(212); lg(lp(a)); lg(lp(c)); cpp_script_action_format(n, ar, a, c); }
PUBV(void, script_editor_show_script_dialog, (), (), 13)
PUBV(void, script_editor_list_scripts, (), (), 14)
bool script_editor_list_scripts_filter_cb(file_find_node *node) { call(215); lg(sh(node->name)); return cpp_script_editor_list_scripts_filter_cb(node); }
bool script_editor_action_type_allowed(int t, Character *c) { call(216); lg(t); lg(lp(c)); return cpp_script_editor_action_type_allowed(t, c); }
PUBV(void, script_editor_delete_selected_action, (), (), 17)
PUBV(void, script_editor_apply_action_params, (), (), 18)
PUBV(void, script_create, (), (), 19)
navpoint *script_editor_default_action_navpoint() { call(220); return cpp_script_editor_default_action_navpoint(); }
PUBV(int, script_save_files, (), (), 21)
void script_save(int r) { call(222); lg(r); cpp_script_save(r); }
int script_write_level_script(const char *f, bool l) { call(223); lg(sh(f)); lg(l); return cpp_script_write_level_script(f, l); }
int script_write_level_table(const char *t, const char *x) { call(224); lg(sh(t)); lg(sh(x)); return cpp_script_write_level_table(t, x); }
int level_items_write_table(const char *t) { call(225); lg(sh(t)); return cpp_level_items_write_table(t); }
void script_write_navpoint(File *f, navpoint *np) { call(226); lg(lp(f)); lg(lp(np)); cpp_script_write_navpoint(f, np); }
bool script_write_objects(File *f, Character *c, bool l) { call(227); lg(lp(f)); lg(lp(c)); lg(l); return cpp_script_write_objects(f, c, l); }
PUBV(bool, script_editor_load_selected_script, (), (), 28)
#define PUBCB(n, k) bool n(int e, int v) { call(230 + k); lg(e); lg(v); return cpp_##n(e, v); }
PUBCB(script_editor_save_button_cb, 0) PUBCB(script_editor_on_load, 1) PUBCB(script_editor_cutscene_button_cb, 2)
PUBCB(script_editor_add_action_cb, 3) PUBCB(script_editor_delete_action_cb, 4) PUBCB(script_editor_action_up_cb, 5)
PUBCB(script_editor_action_down_cb, 6) PUBCB(script_editor_change_cb, 7) PUBCB(script_editor_edit_button_cb, 8)
PUBCB(script_editor_new_ok_cb, 9) PUBCB(script_editor_new_cancel_cb, 10) PUBCB(script_editor_new_listbox_cb, 11)
PUBCB(script_editor_action_window_cb, 12) PUBCB(script_editor_save_name_cb, 13) PUBCB(script_editor_save_kind_radio_cb, 14)
PUBCB(script_editor_save_ok_cb, 15) PUBCB(script_editor_save_cancel_cb, 16) PUBCB(script_editor_script_name_cb, 17)
PUBCB(script_editor_load_listbox_cb, 18) PUBCB(script_editor_load_kind_radio_cb, 19) PUBCB(script_editor_load_ok_cb, 20)
PUBCB(script_editor_load_cancel_cb, 21) PUBCB(script_editor_params_window_cb, 22) PUBCB(script_editor_params_ok_cb, 23)
PUBCB(script_editor_params_cancel_cb, 24)

// ---- Building a world ---------------------------------------------------------------------------------------------------------
static ui_button *buttons_with_ids[] = {
    &script_editor_save_button, &script_editor_load_button, &script_editor_append_action_button, &script_editor_insert_action_button,
    &script_editor_delete_action_button, &script_editor_action_up_button, &script_editor_action_down_button,
    &script_editor_change_button, &script_editor_action_ok_button, &script_editor_action_cancel_button,
    &script_editor_save_ok_button, &script_editor_save_cancel_button, &script_editor_load_ok_button, &script_editor_load_cancel_button,
};
static int rnd_state;
static uint64_t rng;
static int R(int n) { rng = mix(rng + 0x9e3779b97f4a7c15ull); return (int)(rng % (uint64_t)n); }

static void link_entry_ring(ui_listbox *lb, int n, int sel)
{
    ui_listbox_entry *h = &lb->entries;
    h->next = h->prev = h;
    ui_listbox_entry *chosen = NULL;
    for (int i = 0; i < n; i++) {
        ui_listbox_entry *e = (ui_listbox_entry *)walloc(sizeof(ui_listbox_entry));
        *(void **)e = entry_vt;
        e->data = i;
        e->y = i * 14;
        e->text = wstr(file_names[R(6)]);
        e->prev = h->prev;
        e->next = h;
        h->prev->next = e;
        h->prev = e;
        if (i == sel)
            chosen = e;
    }
    lb_selected[lb_index(lb)] = chosen;
}

static void make_action(script_action *a)
{
    memset(a, 0, sizeof *a);
    a->type = R(NUM_SCRIPT_ACTIONS);
    a->nav = navpoint_count > 0 ? &navpoints[R(navpoint_count)] : &cutscene_navpoints[0];
    a->text = R(4) ? wstr(texts[R(12)]) : NULL;
    a->arg0c = a->type == SCRIPT_ACTION_DO_STATE ? R(NUM_LOCO_ANIMS) : (a->type == 0x1d || a->type == 0x1f) ? R(40) - 3 : R(100) - 10;
    a->arg10 = R(100) - 1;
    a->flag14 = (ubyte)R(2);
}

static void build_world()
{
    w_pos = 0;
    // Navpoints.
    navpoint_count = R(4) ? 1 + R(30) : 0;
    for (int i = 0; i < MAX_NAVPOINTS && i < 40; i++) {
        navpoint *np = &navpoints[i];
        memset(np, 0, sizeof *np);
        static const char *nfmt[] = { "$npc%03d", "$npc%03d", "$npc%03d", "$npc%03d", "", "$player1-%02d", "$NPC%03d", "$npx%02d" };
        snprintf(np->name, sizeof np->name, nfmt[R(8)], R(200));
        np->heading = (float)(R(1000) - 500) * 0.01f;
        np->pos.x = (float)(R(40000) - 20000) * 0.01f;
        np->pos.y = R(5) ? (float)(R(4000) - 2000) * 0.01f : -0.0f;
        np->pos.z = (float)(R(40000) - 20000) * 0.01f;
        np->layer = R(5) - 1;
        np->type = R(4);
    }
    latched_world = R(2);
    cutscene_navpoint_count = latched_world ? 1 + R(8) : R(8);
    for (int i = 0; i < cutscene_navpoint_count; i++) {
        navpoint *np = &cutscene_navpoints[i];
        memset(np, 0, sizeof *np);
        snprintf(np->name, sizeof np->name, "$c_npc%02d", i);
        np->heading = (float)(R(600) - 300) * 0.01f;
        np->pos.x = (float)(R(1000) - 500) * 0.1f;
        np->type = R(2) ? 1 : R(4);
    }
    // Char infos, moves, characters.
    for (int i = 0; i < 4; i++) {
        infos[i] = (char_info *)walloc(sizeof(char_info));
        infos[i]->name = wstr(i == 0 ? "Joseph" : i == 1 ? "Rat" : i == 2 ? "Barbarian Fighter" : "Serpent");
        static const int sp[] = { 0x58, 5, 0x57, 0x5a, 0x5b, 0x56 };
        infos[i]->species = i == 3 ? 0x59 : i == 0 ? 0 : sp[R(6)];
        infos[i]->team = R(4);
    }
    moves = (move_info *)walloc(8 * sizeof(move_info));
    for (int i = 0; i < 8; i++) {
        moves[i].anim = R(60) - 1;
        moves[i].id = R(30);
    }
    static const char *names[] = { "Joseph", "Mulik", "Rat#$npc001", "Barbarian Fighter#$npc037", "Mulik", "Aoqi", "Zed", "Rat", "Flece", "Bellias" };
    Character *heads[2] = { &living_list, &living_list_inactive };
    for (int h = 0; h < 2; h++)
        heads[h]->live_next = heads[h]->live_prev = heads[h];
    for (int i = 0; i < N_CHARS; i++) {
        Character *c = (Character *)walloc(sizeof(Character));
        chars[i] = c;
        char_names[i] = names[R(10)];
        c->type = R(4) ? (R(2) ? 4 : 5) : (R(3) ? 7 : R(2) ? 9 : 6);
        c->flags = (R(6) == 0 ? 0x100 : 0) | (R(4) == 0 ? 0x40 : 0) | (R(2) ? 0x400000 : 0);
        c->info = infos[R(4)];
        c->handle = 100 + i;
        int k = R(5);
        c->start_navpoint = k == 0 ? NULL : k == 1 && cutscene_navpoint_count ? (void *)&cutscene_navpoints[R(cutscene_navpoint_count)]
                          : navpoint_count ? (void *)&navpoints[R(navpoint_count)] : NULL;
        for (int j = 0; j < NUM_LOCO_ANIMS; j++)
            c->loco_anims[j] = R(3) ? -1 : R(20);
        c->level = (short)R(30);
        c->script_object = -1;
        c->cutscene_object = -1;
        Character *head = heads[R(3) == 0];
        c->live_prev = head->live_prev;
        c->live_next = head;
        head->live_prev->live_next = c;
        head->live_prev = c;
    }
    // Script objects.
    script_object_count = R(6) ? R(8) : (R(2) ? MAX_SCRIPT_OBJECTS : 0);
    cutscene_script_object_count = R(6) ? R(6) : (R(2) ? MAX_CUTSCENE_SCRIPT_OBJECTS : 0);
    for (int t = 0; t < 2; t++) {
        script_object *tab = t ? cutscene_script_objects : script_objects;
        int n = t ? cutscene_script_object_count : script_object_count;
        for (int i = 0; i < n && i < 12; i++) {
            script_object *so = &tab[i];
            memset((void *)so, 0, sizeof *so);
            so->end_mode = t ? 2 : 0;
            so->num_actions = R(8) ? R(10) : (R(2) ? 54 : 0);
            for (int a = 0; a < so->num_actions; a++)
                make_action(&so->actions[a]);
            so->handle = 100 + R(N_CHARS + 2);
            so->hidden = (ubyte)R(2);
            so->trigger_level = R(3) ? -1 : R(NUM_LEVEL_SCRIPTS);
            snprintf(so->trigger, sizeof so->trigger, "flag%d", R(100));
            so->cur_action = R(3) - 1;
        }
    }
    // Levels, items, sounds, wdoors, clicks, ambients.
    for (int i = 0; i < NUM_LEVEL_SCRIPTS; i++)
        level_script_table[i].name = i % 3 == 0 ? "masad" : i % 3 == 1 ? "sewer" : "lenele";
    cur_level_index = R(NUM_LEVEL_SCRIPTS);
    strcpy(level_info.filename, R(2) ? "masad" : "sewer");
    strcpy(level_info.script_name, R(3) ? level_info.filename : "masad2");
    level_is_town = R(2);
    for (int i = 0; i < 40; i++)
        item_types[i].name = i % 2 ? "Short Sword" : "Aesik's Sword";
    level_item_count = R(6);
    for (int i = 0; i < level_item_count; i++) {
        level_item_rec *li = &level_items[i];
        memset(li, 0, sizeof *li);
        snprintf(li->name, sizeof li->name, "item%d", i);
        strcpy(li->script, R(2) ? level_info.script_name : "other");
        li->type = &item_types[R(40)];
        li->count = R(4);
        li->navpoint = R(3) && navpoint_count ? &navpoints[R(navpoint_count)] : NULL;
        li->flag_level = R(3) ? -1 : R(NUM_LEVEL_SCRIPTS);
        strcpy(li->flag, "got_it");
    }
    for (int i = 0; i < 20; i++) {
        snprintf(sounds[i].name, sizeof sounds[i].name, "amb%02d.wav", i);
        sounds[i].min_range = (float)R(1000) * 0.1f;
        sounds[i].volume = (float)R(100) * 0.01f;
        sounds[i].rolloff = (float)R(500) * 0.05f;
    }
    n_doors = 1 + R(3);
    wdoors = (door_info *)walloc(n_doors * sizeof(door_info));
    for (int i = 0; i < n_doors; i++) {
        door_info *d = &wdoors[i];
        d->open_sound.name = R(2) ? wstr("door-open.wav") : NULL;
        d->close_sound.name = R(2) ? wstr("door-close.wav") : NULL;
        for (int k = 0; k < 3; k++) {
            d->open_sound.params[k] = (ubyte)R(256);
            d->close_sound.params[k] = (ubyte)R(256);
        }
        d->state = R(16);
        d->lock = (float)R(10000) * 0.01f;
        // door_info::key is a 32-bit pointer: its item type in the world arena (below 4 GB).
        if (R(2)) {
            ItemType *k = (ItemType *)walloc(sizeof(ItemType));
            k->name = wstr(R(2) ? "Lab Key" : "Rusty Key");
            d->key = k;
        } else {
            d->key = NULL;
        }
    }
    level_s3d.num_meshes = R(6);
    level_s3d.meshes = (lobj *)walloc((level_s3d.num_meshes + 1) * sizeof(lobj));
    for (int i = 0; i < level_s3d.num_meshes; i++) {
        level_s3d.meshes[i].name = wstr(R(2) ? "LAB-Rm1-SDoor01" : "chest01");
        level_s3d.meshes[i].flags = R(2) ? 0x100 : 0x80;
    }
    lc_entry_count = R(5);
    for (int i = 0; i < lc_entry_count; i++) {
        lc_entries[i].object = R(3) && level_s3d.num_meshes ? &level_s3d.meshes[R(level_s3d.num_meshes)] : NULL;
        strcpy(lc_entries[i].name, R(2) ? "" : "You found it");
        lc_entries[i].gold = R(3) - 1;
    }
    level_ambient_count = R(6);
    for (int i = 0; i < level_ambient_count; i++) {
        level_ambients[i].emitter = R(4) - 1;
        level_ambients[i].pos = navpoint_count && R(2) ? navpoints[R(navpoint_count)].pos : vector3();
    }
    // The editor's state.
    for (unsigned i = 0; i < sizeof buttons_with_ids / sizeof buttons_with_ids[0]; i++)
        buttons_with_ids[i]->id = 1000 + (int)i;
    script_editor_new_listbox.id = 2000;
    script_editor_action_type_listbox.id = 2001;
    lbs[0] = &script_editor_action_listbox;
    lbs[1] = &script_editor_action_type_listbox;
    lbs[2] = &script_editor_new_listbox;
    lbs[3] = &script_editor_load_listbox;
    for (int i = 0; i < 4; i++)
        lb_selected[i] = NULL;
    script_editor_cur_script = NULL;
    script_editor_cur_action = NULL;
    int n_lines = 0;
    if (R(5)) {
        script_object *tab = latched_world && R(2) ? cutscene_script_objects : script_objects;
        int cnt = tab == script_objects ? script_object_count : cutscene_script_object_count;
        if (cnt > 0 && cnt <= 12) {
            script_editor_cur_script = &tab[R(cnt)];
            if (script_editor_cur_script->num_actions == 0)
                script_editor_cur_script->num_actions = 1 + R(5);
            for (int a = 0; a < script_editor_cur_script->num_actions; a++)
                if (script_editor_cur_script->actions[a].nav == NULL)
                    make_action(&script_editor_cur_script->actions[a]);
            n_lines = script_editor_cur_script->num_actions;
        }
    }
    link_entry_ring(&script_editor_action_listbox, n_lines, n_lines ? R(n_lines) : -1);
    if (n_lines && R(6)) {
        // cur_action: one of the action list's lines (data = its index).
        ui_listbox_entry *e = script_editor_action_listbox.entries.next;
        for (int k = R(n_lines); k > 0; k--)
            e = e->next;
        script_editor_cur_action = e;
    }
    link_entry_ring(&script_editor_action_type_listbox, 1 + R(6), 0);
    for (ui_listbox_entry *e = script_editor_action_type_listbox.entries.next; e != &script_editor_action_type_listbox.entries; e = e->next)
        e->data = R(NUM_SCRIPT_ACTIONS);
    link_entry_ring(&script_editor_new_listbox, 1 + R(4), R(4) ? 0 : -1);
    link_entry_ring(&script_editor_load_listbox, R(5), 0);
    if (!lb_selected[3])
        lb_selected[3] = NULL;
    script_editor_action_listbox.hscroll = R(50);
    script_editor_action_listbox.vscroll = R(200);
    script_editor_sel.kind = R(3);
    script_editor_sel.object = chars[R(N_CHARS)];
    script_editor_hover.kind = R(3);
    script_editor_sel_action_index = R(5);
    script_editor_action_list_kind = 1 + R(10);
    script_editor_param_field_count = 1 + R(5);
    script_editor_new_selection = R(10);
    script_editor_insert_action = R(2);
    script_editor_lists_dirty = R(2);
    script_editor_ui_created = R(2);
    script_ambients_dirty = R(2);
    script_level_items_dirty = R(2);
    script_editor_save_name_inputbox.max_length = 99;
    ui_key = R(3) == 0 ? 0x1c : R(2) ? 0x01 : (R(2) ? 0x0f : 0x30);
    ui_current_gadget = R(2) ? (ui_gadget *)&script_editor_param_inputboxes[R(5)] : NULL;
    cur_character = chars[0];
    moves_all = false;
    files_nonempty = R(2);
    n_lines_file = 1 + R(12);
    // The dialogs: a list of a few, each with its window in a ring of windows.
    editor_dialog_list.next = editor_dialog_list.prev = &editor_dialog_list;
    ui_window *wh = (ui_window *)walloc(sizeof(ui_window));
    wh->next = wh->prev = wh;
    int nd = R(4);
    for (int i = 0; i < nd; i++) {
        editor_dialog *d = (editor_dialog *)walloc(sizeof(editor_dialog));
        d->closed = R(2);
        d->window = (ui_window *)walloc(sizeof(ui_window));
        d->window->prev = wh->prev;
        d->window->next = wh;
        wh->prev->next = d->window;
        wh->prev = d->window;
        d->title = R(2) ? (ui_static *)walloc(sizeof(ui_static)) : NULL;
        d->text = (ui_static *)walloc(sizeof(ui_static));
        for (int k = 0; k < 3; k++)
            d->buttons[k] = R(4) ? (ui_button *)walloc(sizeof(ui_button)) : NULL;
        d->callbacks[0] = R(3) ? dlg_cb0 : NULL;
        d->callbacks[1] = R(3) ? dlg_cb1 : NULL;
        d->callbacks[2] = R(3) ? dlg_cb2 : NULL;
        // The third button calls callbacks[1] when callbacks[2] is set (the original's bug): never a NULL one.
        if (d->callbacks[2] && !d->callbacks[1])
            d->callbacks[1] = dlg_cb1;
        d->prev = editor_dialog_list.prev;
        d->next = &editor_dialog_list;
        editor_dialog_list.prev->next = d;
        editor_dialog_list.prev = d;
    }
    editor_dialog_count = R(20);
}

// ---- The functions under test -----------------------------------------------------------------------------------------------------
enum {
    K_VOID, K_INT, K_BOOL, K_PTR
};
struct fn_t {
    const char *name;
    int id;
    uint64_t (*rs)(int, int);
    uint64_t (*cpp)(int, int);
};
static char out_a[2][0x400], out_b[2][0x400];   // script_action_format's outputs
static int cur_side;
static script_action *pick_action()
{
    script_object *so = script_editor_cur_script ? script_editor_cur_script : &script_objects[0];
    if (so->num_actions <= 0) {
        so->num_actions = 1;
        make_action(&so->actions[0]);
    }
    return &so->actions[R(so->num_actions)];
}
static int arg_e, arg_v, arg_i;
static script_action *arg_a;
static Character *arg_c;
static navpoint *arg_np;
static char arg_s[64];
static const char *arg_title;
static editor_dialog_callback arg_cb1;
static int ev_pick()
{
    static const int evs[] = { 0x0c, 0x0c, 0x0c, 0x13, 0x14, 0x15, 0x18, 0x19, 0x0a, 0x0f, 0x03 };
    return evs[R(sizeof evs / sizeof evs[0])];
}
static int val_pick()
{
    if (R(4) == 0)
        return R(3000);
    if (R(5) == 0)
        return R(2) ? 2000 : 2001;
    return 1000 + R((int)(sizeof buttons_with_ids / sizeof buttons_with_ids[0]));
}
static File *fake_file = (File *)0;
#define FCB(n, ID) { #n, ID, [](int e, int v) -> uint64_t { return rs_editor_files_##n(e, v); }, [](int e, int v) -> uint64_t { return cpp_##n(e, v); } }
static uint64_t cv_int(int x) { return (uint64_t)(int64_t)x; }
static uint64_t cv_bool(bool x) { return x; }
static uint64_t cv_ptr(const void *p) { return lp(p); }
static const fn_t fns[] = {
    { "editor_dialog_show", RS_EF_EDITOR_DIALOG_SHOW,
      [](int e, int v) -> uint64_t { return lp(rs_editor_files_editor_dialog_show(200 + arg_i, arg_title, arg_s, e, dlg_cb0, arg_cb1, NULL, v)); },
      [](int e, int v) -> uint64_t { return lp(cpp_editor_dialog_show(200 + arg_i, arg_title, arg_s, e, dlg_cb0, arg_cb1, NULL, v)); } },
    { "editor_dialog_destroy", RS_EF_EDITOR_DIALOG_DESTROY,
      [](int, int) -> uint64_t { if (editor_dialog_list.next != &editor_dialog_list) rs_editor_files_editor_dialog_destroy(editor_dialog_list.next); return 0; },
      [](int, int) -> uint64_t { if (editor_dialog_list.next != &editor_dialog_list) cpp_editor_dialog_destroy(editor_dialog_list.next); return 0; } },
    FCB(editor_dialog_handle_event, RS_EF_EDITOR_DIALOG_HANDLE_EVENT),
    { "editor_dialog_init", RS_EF_EDITOR_DIALOG_INIT, [](int, int) -> uint64_t { rs_editor_files_editor_dialog_init(); return 0; }, [](int, int) -> uint64_t { cpp_editor_dialog_init(); return 0; } },
    { "editor_dialogs_free_closed", RS_EF_EDITOR_DIALOGS_FREE_CLOSED, [](int, int) -> uint64_t { rs_editor_files_editor_dialogs_free_closed(); return 0; }, [](int, int) -> uint64_t { cpp_editor_dialogs_free_closed(); return 0; } },
    { "script_write_level_script", RS_EF_SCRIPT_WRITE_LEVEL_SCRIPT, [](int e, int) -> uint64_t { return cv_int(rs_editor_files_script_write_level_script(arg_s, e & 1)); }, [](int e, int) -> uint64_t { return cv_int(cpp_script_write_level_script(arg_s, e & 1)); } },
    { "level_items_write_table", RS_EF_LEVEL_ITEMS_WRITE_TABLE, [](int, int) -> uint64_t { return cv_int(rs_editor_files_level_items_write_table("3.int")); }, [](int, int) -> uint64_t { return cv_int(cpp_level_items_write_table("3.int")); } },
    { "script_write_objects", RS_EF_SCRIPT_WRITE_OBJECTS, [](int e, int) -> uint64_t { return cv_bool(rs_editor_files_script_write_objects(fake_file, arg_c, e & 1)); }, [](int e, int) -> uint64_t { return cv_bool(cpp_script_write_objects(fake_file, arg_c, e & 1)); } },
    { "script_create", RS_EF_SCRIPT_CREATE, [](int, int) -> uint64_t { rs_editor_files_script_create(); return 0; }, [](int, int) -> uint64_t { cpp_script_create(); return 0; } },
    { "script_write_level_table", RS_EF_SCRIPT_WRITE_LEVEL_TABLE, [](int, int) -> uint64_t { return cv_int(rs_editor_files_script_write_level_table("masad.tbl", "0.int")); }, [](int, int) -> uint64_t { return cv_int(cpp_script_write_level_table("masad.tbl", "0.int")); } },
    FCB(script_editor_edit_button_cb, RS_EF_SCRIPT_EDITOR_EDIT_BUTTON_CB),
    { "script_editor_apply_action_params", RS_EF_SCRIPT_EDITOR_APPLY_ACTION_PARAMS, [](int, int) -> uint64_t { rs_editor_files_script_editor_apply_action_params(); return 0; }, [](int, int) -> uint64_t { cpp_script_editor_apply_action_params(); return 0; } },
    { "script_save_files", RS_EF_SCRIPT_SAVE_FILES, [](int, int) -> uint64_t { return cv_int(rs_editor_files_script_save_files()); }, [](int, int) -> uint64_t { return cv_int(cpp_script_save_files()); } },
    { "script_editor_action_type_allowed", RS_EF_SCRIPT_EDITOR_ACTION_TYPE_ALLOWED, [](int, int) -> uint64_t { return cv_bool(rs_editor_files_script_editor_action_type_allowed(arg_i, arg_c)); }, [](int, int) -> uint64_t { return cv_bool(cpp_script_editor_action_type_allowed(arg_i, arg_c)); } },
    { "script_remove_redundant_npc_navpoints", RS_EF_SCRIPT_REMOVE_REDUNDANT_NPC_NAVPOINTS, [](int, int) -> uint64_t { rs_editor_files_script_remove_redundant_npc_navpoints(); return 0; }, [](int, int) -> uint64_t { cpp_script_remove_redundant_npc_navpoints(); return 0; } },
    { "script_action_format", RS_EF_SCRIPT_ACTION_FORMAT,
      [](int, int) -> uint64_t { memset(out_b, 0x55, sizeof out_b); rs_editor_files_script_action_format(out_b[0], out_b[1], arg_a, arg_c); return sh(out_b[0]) ^ (sh(out_b[1]) * 3); },
      [](int, int) -> uint64_t { memset(out_a, 0x55, sizeof out_a); cpp_script_action_format(out_a[0], out_a[1], arg_a, arg_c); return sh(out_a[0]) ^ (sh(out_a[1]) * 3); } },
    FCB(script_editor_script_name_cb, RS_EF_SCRIPT_EDITOR_SCRIPT_NAME_CB),
    { "script_editor_delete_selected_action", RS_EF_SCRIPT_EDITOR_DELETE_SELECTED_ACTION, [](int, int) -> uint64_t { rs_editor_files_script_editor_delete_selected_action(); return 0; }, [](int, int) -> uint64_t { cpp_script_editor_delete_selected_action(); return 0; } },
    { "script_write_navpoint", RS_EF_SCRIPT_WRITE_NAVPOINT, [](int, int) -> uint64_t { rs_editor_files_script_write_navpoint(fake_file, arg_np); return 0; }, [](int, int) -> uint64_t { cpp_script_write_navpoint(fake_file, arg_np); return 0; } },
    FCB(script_editor_params_ok_cb, RS_EF_SCRIPT_EDITOR_PARAMS_OK_CB),
    { "script_save", RS_EF_SCRIPT_SAVE, [](int, int) -> uint64_t { rs_editor_files_script_save(arg_i); return 0; }, [](int, int) -> uint64_t { cpp_script_save(arg_i); return 0; } },
    FCB(script_editor_add_action_cb, RS_EF_SCRIPT_EDITOR_ADD_ACTION_CB),
    { "script_editor_list_scripts_filter_cb", RS_EF_SCRIPT_EDITOR_LIST_SCRIPTS_FILTER_CB,
      [](int, int) -> uint64_t { file_find_node n; memset((void *)&n, 0, sizeof n); strcpy(n.name, arg_s); return cv_bool(rs_editor_files_script_editor_list_scripts_filter_cb(&n)); },
      [](int, int) -> uint64_t { file_find_node n; memset((void *)&n, 0, sizeof n); strcpy(n.name, arg_s); return cv_bool(cpp_script_editor_list_scripts_filter_cb(&n)); } },
    FCB(script_editor_save_name_cb, RS_EF_SCRIPT_EDITOR_SAVE_NAME_CB),
    FCB(script_editor_params_window_cb, RS_EF_SCRIPT_EDITOR_PARAMS_WINDOW_CB),
    { "script_editor_show_script_dialog", RS_EF_SCRIPT_EDITOR_SHOW_SCRIPT_DIALOG, [](int, int) -> uint64_t { rs_editor_files_script_editor_show_script_dialog(); return 0; }, [](int, int) -> uint64_t { cpp_script_editor_show_script_dialog(); return 0; } },
    { "script_character_uses_navpoint", RS_EF_SCRIPT_CHARACTER_USES_NAVPOINT, [](int, int) -> uint64_t { return cv_bool(rs_editor_files_script_character_uses_navpoint(arg_c, arg_np)); }, [](int, int) -> uint64_t { return cv_bool(cpp_script_character_uses_navpoint(arg_c, arg_np)); } },
    FCB(script_editor_action_down_cb, RS_EF_SCRIPT_EDITOR_ACTION_DOWN_CB),
    FCB(script_editor_action_up_cb, RS_EF_SCRIPT_EDITOR_ACTION_UP_CB),
    { "script_editor_list_scripts", RS_EF_SCRIPT_EDITOR_LIST_SCRIPTS, [](int, int) -> uint64_t { rs_editor_files_script_editor_list_scripts(); return 0; }, [](int, int) -> uint64_t { cpp_script_editor_list_scripts(); return 0; } },
    FCB(script_editor_save_kind_radio_cb, RS_EF_SCRIPT_EDITOR_SAVE_KIND_RADIO_CB),
    { "script_editor_close", RS_EF_SCRIPT_EDITOR_CLOSE, [](int, int) -> uint64_t { rs_editor_files_script_editor_close(); return 0; }, [](int, int) -> uint64_t { cpp_script_editor_close(); return 0; } },
    { "script_editor_store_string", RS_EF_SCRIPT_EDITOR_STORE_STRING, [](int, int) -> uint64_t { rs_editor_files_script_editor_store_string(arg_a, arg_s); return 0; }, [](int, int) -> uint64_t { cpp_script_editor_store_string(arg_a, arg_s); return 0; } },
    { "script_editor_load_selected_script", RS_EF_SCRIPT_EDITOR_LOAD_SELECTED_SCRIPT, [](int, int) -> uint64_t { return cv_bool(rs_editor_files_script_editor_load_selected_script()); }, [](int, int) -> uint64_t { return cv_bool(cpp_script_editor_load_selected_script()); } },
    FCB(script_editor_delete_action_cb, RS_EF_SCRIPT_EDITOR_DELETE_ACTION_CB),
    FCB(script_editor_action_window_cb, RS_EF_SCRIPT_EDITOR_ACTION_WINDOW_CB),
    FCB(script_editor_load_listbox_cb, RS_EF_SCRIPT_EDITOR_LOAD_LISTBOX_CB),
    { "script_editor_default_action_navpoint", RS_EF_SCRIPT_EDITOR_DEFAULT_ACTION_NAVPOINT, [](int, int) -> uint64_t { return cv_ptr(rs_editor_files_script_editor_default_action_navpoint()); }, [](int, int) -> uint64_t { return cv_ptr(cpp_script_editor_default_action_navpoint()); } },
    FCB(script_editor_cutscene_button_cb, RS_EF_SCRIPT_EDITOR_CUTSCENE_BUTTON_CB),
    FCB(script_editor_save_ok_cb, RS_EF_SCRIPT_EDITOR_SAVE_OK_CB),
    FCB(script_editor_save_button_cb, RS_EF_SCRIPT_EDITOR_SAVE_BUTTON_CB),
    FCB(script_editor_on_load, RS_EF_SCRIPT_EDITOR_ON_LOAD),
    FCB(script_editor_new_listbox_cb, RS_EF_SCRIPT_EDITOR_NEW_LISTBOX_CB),
    FCB(script_editor_new_ok_cb, RS_EF_SCRIPT_EDITOR_NEW_OK_CB),
    FCB(script_editor_load_ok_cb, RS_EF_SCRIPT_EDITOR_LOAD_OK_CB),
    FCB(script_editor_new_cancel_cb, RS_EF_SCRIPT_EDITOR_NEW_CANCEL_CB),
    FCB(script_editor_save_cancel_cb, RS_EF_SCRIPT_EDITOR_SAVE_CANCEL_CB),
    FCB(script_editor_load_cancel_cb, RS_EF_SCRIPT_EDITOR_LOAD_CANCEL_CB),
    FCB(script_editor_params_cancel_cb, RS_EF_SCRIPT_EDITOR_PARAMS_CANCEL_CB),
    FCB(script_editor_change_cb, RS_EF_SCRIPT_EDITOR_CHANGE_CB),
    FCB(script_editor_load_kind_radio_cb, RS_EF_SCRIPT_EDITOR_LOAD_KIND_RADIO_CB),
    { "script_editor_sync_cutscene_button", RS_EF_SCRIPT_EDITOR_SYNC_CUTSCENE_BUTTON, [](int, int) -> uint64_t { rs_editor_files_script_editor_sync_cutscene_button(); return 0; }, [](int, int) -> uint64_t { cpp_script_editor_sync_cutscene_button(); return 0; } },
    { "qsort_cmp_strptr", RS_EF_QSORT_CMP_STRPTR,
      [](int, int) -> uint64_t { const char *a = arg_s, *b = char_names[arg_i % N_CHARS]; int r = rs_editor_files_qsort_cmp_strptr(&a, &b); return (uint64_t)(r < 0 ? -1 : r > 0); },
      [](int, int) -> uint64_t { const char *a = arg_s, *b = char_names[arg_i % N_CHARS]; int r = cpp_qsort_cmp_strptr(&a, &b); return (uint64_t)(r < 0 ? -1 : r > 0); } },
    { "cmd_remove_nav", RS_EF_CMD_REMOVE_NAV, [](int, int) -> uint64_t { rs_editor_files_cmd_remove_nav(); return 0; }, [](int, int) -> uint64_t { cpp_cmd_remove_nav(); return 0; } },
};
static const int N_FNS = (int)(sizeof fns / sizeof fns[0]);

// The callbacks' own gadget and events, most of the time (a random id rarely passes their tests).
static void prefer(int button, const int *evs, int n)
{
    if (R(4) == 0)
        return;
    if (button >= 0)
        arg_v = button >= 2000 ? button : 1000 + button;
    if (n)
        arg_e = evs[R(n)];
}
static void prefer_args(int f)
{
    static const int press[] = { 0x0c }, save_name[] = { 0x14, 0x15 }, radio[] = { 0x13 }, lbx[] = { 0x18, 0x19 },
                     cutscene[] = { 0x0c, 0x0f }, awin[] = { 0x19, 0x0a }, key[] = { 0x14 };
    switch (f) {
    case RS_EF_SCRIPT_EDITOR_SAVE_BUTTON_CB: prefer(0, press, 1); break;
    case RS_EF_SCRIPT_EDITOR_ON_LOAD: prefer(1, press, 1); break;
    case RS_EF_SCRIPT_EDITOR_ADD_ACTION_CB: prefer(2 + R(2), press, 1); break;
    case RS_EF_SCRIPT_EDITOR_DELETE_ACTION_CB: prefer(4, press, 1); break;
    case RS_EF_SCRIPT_EDITOR_ACTION_UP_CB: prefer(5, press, 1); break;
    case RS_EF_SCRIPT_EDITOR_ACTION_DOWN_CB: prefer(6, press, 1); break;
    case RS_EF_SCRIPT_EDITOR_CHANGE_CB: prefer(7, press, 1); break;
    case RS_EF_SCRIPT_EDITOR_ACTION_WINDOW_CB: if (R(2)) prefer(2001, awin, 2); else prefer(8 + R(2), press, 1); break;
    case RS_EF_SCRIPT_EDITOR_SAVE_OK_CB: prefer(10, press, 1); break;
    case RS_EF_SCRIPT_EDITOR_SAVE_CANCEL_CB: prefer(11, press, 1); break;
    case RS_EF_SCRIPT_EDITOR_LOAD_OK_CB: prefer(12, press, 1); break;
    case RS_EF_SCRIPT_EDITOR_LOAD_CANCEL_CB: prefer(13, press, 1); break;
    case RS_EF_SCRIPT_EDITOR_NEW_LISTBOX_CB: prefer(2000, lbx + 1, 1); break;
    case RS_EF_SCRIPT_EDITOR_SAVE_NAME_CB: case RS_EF_SCRIPT_EDITOR_SCRIPT_NAME_CB: prefer(-1, save_name, 2); break;
    case RS_EF_SCRIPT_EDITOR_SAVE_KIND_RADIO_CB: case RS_EF_SCRIPT_EDITOR_LOAD_KIND_RADIO_CB: prefer(-1, radio, 1); break;
    case RS_EF_SCRIPT_EDITOR_LOAD_LISTBOX_CB: prefer(-1, lbx, 2); break;
    case RS_EF_SCRIPT_EDITOR_PARAMS_WINDOW_CB: prefer(-1, key, 1); break;
    case RS_EF_SCRIPT_EDITOR_CUTSCENE_BUTTON_CB: prefer(-1, cutscene, 2); break;
    case RS_EF_SCRIPT_EDITOR_EDIT_BUTTON_CB: case RS_EF_SCRIPT_EDITOR_NEW_OK_CB: case RS_EF_SCRIPT_EDITOR_NEW_CANCEL_CB:
    case RS_EF_SCRIPT_EDITOR_PARAMS_OK_CB: case RS_EF_SCRIPT_EDITOR_PARAMS_CANCEL_CB: prefer(-1, press, 1); break;
    case RS_EF_SCRIPT_EDITOR_ACTION_TYPE_ALLOWED:
        // Mostly the types with a test, and for mount / dismount a species at the edges of 0x57..0x5a.
        if (R(4)) {
            static const int special[] = { 6, 7, 8, 9, 0x17, 0x18, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20 };
            arg_i = special[R(12)];
            if ((arg_i == 0x1b || arg_i == 0x1c) && R(2))
                arg_c->info->species = 0x56 + R(6);
        }
        break;
    case RS_EF_SCRIPT_CHARACTER_USES_NAVPOINT:
        if (R(2) && arg_c->start_navpoint)
            arg_np = (navpoint *)arg_c->start_navpoint;
        break;
    }
    if (f == RS_EF_SCRIPT_EDITOR_EDIT_BUTTON_CB && script_editor_cur_script && script_editor_cur_action && R(4)) {
        // Mostly an action type that has parameters.
        static const int types[] = { 3, 4, 5, 10, 12, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 30, 32 };
        script_editor_cur_script->actions[script_editor_cur_action->data].type = types[R(19)];
    }
}

// Inputs that would make the original crash or read memory no side owns (the original's bugs, kept in both): kept out.
static bool fixup(int f)
{
    switch (f) {
    case RS_EF_SCRIPT_EDITOR_DEFAULT_ACTION_NAVPOINT:
    case RS_EF_SCRIPT_CREATE:
        // latched with no cutscene navpoint and a level navpoint: the NULL read (build_world keeps it out already).
        if (f == RS_EF_SCRIPT_CREATE) {
            files_nonempty = true;
            moves_all = R(2);
            if (script_editor_sel.object == NULL)
                return false;
        }
        return true;
    case RS_EF_SCRIPT_EDITOR_APPLY_ACTION_PARAMS:
        if (!script_editor_cur_script || !script_editor_cur_action || !lb_selected[0])
            return false;
        if (script_editor_action_list_kind == 3 || script_editor_action_list_kind == 9)
            moves_all = true;
        if (script_editor_action_list_kind == 1)
            files_nonempty = true;
        return true;
    case RS_EF_SCRIPT_EDITOR_DELETE_SELECTED_ACTION:
    case RS_EF_SCRIPT_EDITOR_DELETE_ACTION_CB:
        // Half the time the script is emptied by this deletion, inside script_objects or a cutscene record (outside it).
        if (script_editor_cur_script && lb_selected[0] && R(2)) {
            if (R(2) && cutscene_script_object_count > 0 && cutscene_script_object_count <= 12)
                script_editor_cur_script = &cutscene_script_objects[R(cutscene_script_object_count)];
            else if (script_object_count > 0 && script_object_count <= 12)
                script_editor_cur_script = &script_objects[R(script_object_count)];
            script_editor_cur_script->num_actions = 1;
            make_action(&script_editor_cur_script->actions[0]);
            lb_selected[0]->data = 0;
        }
        return script_editor_cur_script && lb_selected[0];
    case RS_EF_SCRIPT_EDITOR_ACTION_UP_CB:
    case RS_EF_SCRIPT_EDITOR_ACTION_DOWN_CB:
    case RS_EF_SCRIPT_EDITOR_PARAMS_OK_CB:
        return script_editor_cur_script && script_editor_cur_action;
    case RS_EF_SCRIPT_EDITOR_EDIT_BUTTON_CB:
        return true;
    case RS_EF_SCRIPT_EDITOR_SHOW_SCRIPT_DIALOG:
    case RS_EF_SCRIPT_EDITOR_SAVE_BUTTON_CB:
        // A cutscene table name without "_cscript.tbl": strstr's NULL written to (both crash).
        return true;
    case RS_EF_SCRIPT_EDITOR_CUTSCENE_BUTTON_CB:
    case RS_EF_SCRIPT_EDITOR_ACTION_WINDOW_CB:
        return true;
    case RS_EF_SCRIPT_EDITOR_ADD_ACTION_CB:
        return script_editor_sel.object != NULL;
    default:
        return true;
    }
}

// A crash in a case (an access violation in either side) jumps back to the case loop: both sides crashing is counted apart (an
// input the original crashes on too), one side crashing is a difference.
// _setjmp with a NULL frame: longjmp restores the registers and unwinds nothing (it is called from the vectored handler).
static jmp_buf crash_jb;
static volatile bool in_case;
static LONG WINAPI on_crash(EXCEPTION_POINTERS *e)
{
    DWORD code = e->ExceptionRecord->ExceptionCode;
    if (in_case && (code == EXCEPTION_ACCESS_VIOLATION || code == EXCEPTION_INT_DIVIDE_BY_ZERO || code == EXCEPTION_ILLEGAL_INSTRUCTION)) {
        in_case = false;
        longjmp(crash_jb, 1);
    }
    return EXCEPTION_CONTINUE_SEARCH;
}

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 10000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    AddVectoredExceptionHandler(1, on_crash);
    bool trace = getenv("DT_TRACE") != NULL;
    W = (unsigned char *)VirtualAlloc((void *)0x30000000, W_SIZE, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    D = (unsigned char *)VirtualAlloc((void *)0x38000000, D_SIZE, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!W || !D) { fprintf(stderr, "VirtualAlloc below 4 GB failed\n"); return 2; }
    memset(D, 0xcd, D_SIZE);
    entry_vt[0] = (void *)entry_set_text_standin;
    *(void **)&fallback_entry = entry_vt;
    fallback_entry.data = 0;
    chars[N_CHARS] = &living_list;
    chars[N_CHARS + 1] = &living_list_inactive;
    // The world ranges.
    add_range("W", W, W_SIZE);
    ranges[0].dyn = &w_pos;
    add_range("D", D, D_SIZE);
    RANGE(script_objects); RANGE(script_object_count); RANGE(cutscene_script_objects); RANGE(cutscene_script_object_count);
    RANGE(navpoints); RANGE(navpoint_count); RANGE(cutscene_navpoints); RANGE(cutscene_navpoint_count);
    add_range("living_list", &living_list, sizeof(Character));
    add_range("living_list_inactive", &living_list_inactive, sizeof(Character));
    RANGE(script_editor_cur_script); RANGE(script_editor_cur_action); RANGE(script_editor_sel_action_index);
    RANGE(script_editor_action_list_kind); RANGE(script_editor_param_field_count); RANGE(script_editor_new_selection);
    RANGE(script_editor_insert_action); RANGE(script_editor_lists_dirty); RANGE(script_editor_ui_created);
    RANGE(script_ambients_dirty); RANGE(script_level_items_dirty); RANGE(script_editor_sel); RANGE(script_editor_hover);
    RANGE(editor_dialog_list); RANGE(editor_dialog_count); RANGE(editor_dialog_colors);
    add_range("string_buffer", string_buffer, 0x400);
    RANGE(script_editor_action_listbox); RANGE(script_editor_action_type_listbox); RANGE(script_editor_new_listbox);
    RANGE(script_editor_load_listbox); RANGE(script_editor_save_name_inputbox);
    RANGE(level_items); RANGE(lc_entries); RANGE(level_ambients);

    static unsigned long long calls[64], diffs[64], both_crashed[64];
    int first_shown = 0;
    for (int c = 0; c < cases; c++) {
        int f = c % N_FNS;
        rng = mix(seed * 0x51ed27ull + (uint64_t)c);
        case_seed = mix(rng ^ 0xabcdef);
        build_world();
        // Arguments.
        arg_e = ev_pick();
        arg_v = val_pick();
        arg_i = R(40) - 3;
        arg_a = pick_action();
        arg_c = chars[R(N_CHARS)];
        arg_np = R(3) && cutscene_navpoint_count ? &cutscene_navpoints[R(cutscene_navpoint_count)] : navpoint_count ? &navpoints[R(navpoint_count)] : &navpoints[0];
        static const char *ss[] = { "masad_script.tbl", "barbarian-intro_cscript.tbl", "", "New Dialogue Text", "x", "Mulik", "a much longer text than any in the pool", "abc_cscript.tbl" };
        strcpy(arg_s, ss[R(8)]);
        arg_title = R(4) ? "Error!" : NULL;
        arg_cb1 = R(2) ? dlg_cb1 : NULL;
        if (fns[f].id == RS_EF_EDITOR_DIALOG_SHOW) {
            arg_e = R(6);
            arg_v = R(2) ? 0xb : 0;
        }
        if (fns[f].id == RS_EF_SCRIPT_SAVE)
            arg_i = R(9) - 1;
        if (fns[f].id == RS_EF_SCRIPT_EDITOR_ACTION_TYPE_ALLOWED)
            arg_i = R(NUM_SCRIPT_ACTIONS + 2) - 1;
        if (fns[f].id == RS_EF_SCRIPT_ACTION_FORMAT || fns[f].id == RS_EF_SCRIPT_EDITOR_STORE_STRING)
            arg_a = pick_action();
        allow_empty_table = fns[f].id == RS_EF_SCRIPT_EDITOR_CLOSE;
        prefer_args(fns[f].id);
        if (!fixup(fns[f].id))
            continue;
        world_save();
        // The C++ first, then the Rust.
        int calls_seen = 0;
        bool crashed[2];
        for (int side = 0; side < 2; side++) {
            world_restore();
            d_pos = 0;
            n_frames = 0;
            tf_line = 0;
            tf_after_skip = false;
            call_no = 0;
            cur_side = side;
            cur_log = side ? &log_b : &log_a;
            cur_log->n = 0;
            if (trace) { fprintf(stderr, "case %d %s side %d\n", c, fns[f].name, side); fflush(stderr); }
            uint64_t r;
            crashed[side] = false;
            if (_setjmp(crash_jb, NULL) == 0) {
                in_case = true;
                r = side ? fns[f].rs(arg_e, arg_v) : fns[f].cpp(arg_e, arg_v);
                in_case = false;
            } else {
                crashed[side] = true;
                r = 0xdeadull;
            }
            lg(0xffff0000ull);
            lg(r);
            world_keep(side == 0);
            calls_seen = cur_log->n;
        }
        (void)calls_seen;
        calls[f]++;
        if (crashed[0] && crashed[1]) {
            both_crashed[f]++;
            continue;
        }
        bool differ = crashed[0] != crashed[1] || log_a.n != log_b.n || memcmp(log_a.v, log_b.v, log_a.n * sizeof(uint64_t)) != 0;
        const char *where = "log";
        int at = -1;
        if (differ) {
            for (int i = 0; i < log_a.n && i < log_b.n; i++)
                if (log_a.v[i] != log_b.v[i]) { at = i; break; }
        } else {
            for (int i = 0; i < n_ranges; i++)
                if (ranges[i].na != ranges[i].nb || memcmp(ranges[i].a, ranges[i].b, ranges[i].na) != 0) {
                    differ = true;
                    where = ranges[i].name;
                    for (size_t k = 0; k < ranges[i].na && k < ranges[i].nb; k++)
                        if (ranges[i].a[k] != ranges[i].b[k]) { at = (int)k; break; }
                    break;
                }
        }
        if (differ) {
            diffs[f]++;
            if (first_shown < 20) {
                first_shown++;
                printf("DIFF %s case %d: %s at %d (C++ %d entries, Rust %d)%s", fns[f].name, c, where, at, log_a.n, log_b.n,
                       crashed[0] ? " C++ crashed" : crashed[1] ? " Rust crashed" : "");
                if (at >= 0 && !strcmp(where, "log"))
                    printf(" cpp %llx rs %llx", at < log_a.n ? (unsigned long long)log_a.v[at] : 0ull, at < log_b.n ? (unsigned long long)log_b.v[at] : 0ull);
                printf("\n");
            }
        }
    }
    unsigned long long total = 0, tc = 0;
    for (int f = 0; f < N_FNS; f++) {
        printf("  %-40s %8llu calls %8llu differences%s\n", fns[f].name, calls[f], diffs[f], both_crashed[f] ? " (some cases crashed on both sides)" : "");
        if (both_crashed[f])
            printf("  %-40s %8llu crashed on both sides\n", "", both_crashed[f]);
        total += diffs[f];
        tc += calls[f];
    }
    printf("editor_files difftest total: %llu calls, %llu differences\n", tc, total);
    return total ? 1 : 0;
}
