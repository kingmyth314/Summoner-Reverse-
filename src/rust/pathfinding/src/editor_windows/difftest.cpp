// The differential test of the Rust port's editor_windows module (2026-12-21, round 13; src/rust/notes/editor_windows.md):
// the lane's 42 functions of game/unnamed_script_editor_0x4de0b0.cpp, the C++ reference body (cpp_<name>, the unit
// compiled with RUST_EDITOR_WINDOWS) against the Rust export (rs_editor_windows_<name>), on random states, with stand-ins
// for every function outside the unit they call (the gadgets, the list box, files, sounds, doors, characters, the save
// state). Each stand-in logs its call (an id, `this`, the arguments, the contents of the strings it was given) and
// answers from a hash of the case seed and the call's position in the log, so two sides that make the same calls in the
// same order get the same answers and any other order shows. After each side the log, the return value and the world
// (every data object the unit defines, the other units' data defined here, the fake objects and pools) are kept; the
// world is written back before the other side runs. Built and run by tools/rust-editor_windows-difftest.mjs (made from
// the options difftest, round 9). Not original code; no game files.
//
//   editor_windows-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <new>
#include "engine/rust/editor_windows_rust.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/os/key.h"
#include "vsdk/snd/snd.h"
#include "vsdk/vfile/file.h"
#include "vsdk/ui/ui.h"
#include "vsdk/ui/ui_gadgets.h"
#include "vsdk/ui/ui_container.h"
#include "vsdk/ui/window.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/rendering/levelrender.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/level_info.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/script_internal.h"
#include "levelscripts/savegame.h"
#include "vsdk/os/plainstring.h"

// ---- The other units' data the lane reads (defined here) --------------------------------------------------------------

float character_size_radii[4];
extern const float character_size_heights[4];
const float character_size_heights[4] = { 1.6f, 1.95f, 2.7f, 4.5f };
int font_small;
char_info char_infos[256];
int num_char_infos;
ItemType item_types[MAX_ITEM_TYPES];
int num_item_types;
level_info_block level_info;
script_object cutscene_script_objects[MAX_CUTSCENE_SCRIPT_OBJECTS];
int cutscene_script_object_count;
script_object script_objects[MAX_SCRIPT_OBJECTS];
int script_object_count;
char string_buffer[4096];
level_item_rec level_items[MAX_LEVEL_ITEMS];
int level_item_count;
snd_sound sounds[SND_MAX_SOUNDS];
level_ambient level_ambients[0x80];
lc_entry lc_entries[50];
int lc_entry_count;
int ui_key;
Character *cur_character;
int cur_level_index;
level_script_info level_script_table[NUM_LEVEL_SCRIPTS];
const char *locomotion_anim_names[NUM_LOCO_ANIMS];
const char *script_action_names[33];
alignas(16) unsigned char the_cutscene_bytes[sizeof(cutscene)] __asm__("the_cutscene");
alignas(16) unsigned char obj_active_list_bytes[sizeof(obj)] __asm__("obj_active_list");

// ---- The call log and the answers ----------------------------------------------------------------------------------

static uint64_t case_seed;
static int call_no;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t ans(int id) { return mix(case_seed * 0x9e3779b97f4a7c15ull + (uint64_t)call_no * 1000003u + (uint64_t)id); }
static int ans_int(int id, int n) { return (int)(ans(id) % (uint64_t)n); }
static bool ans_bool(int id, int pct) { return (int)(ans(id) % 100) < pct; }

#define LOG_MAX 8192
struct log_t {
    int n;
    uint64_t v[LOG_MAX];
};
static log_t *cur_log;
static void lg(uint64_t x)
{
    if (cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n++] = x;
}
static uint64_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static uint64_t sh(const char *s)
{
    if (!s)
        return 0x5a5a;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
static void lp(const void *p) { lg((uint64_t)(uintptr_t)p); }
static void call(int id, const void *self = NULL) { lg(0x1000 + id); lp(self); call_no++; }

// ---- The pools the stand-ins answer from (part of the world) -------------------------------------------------------

#define ENTRY_SIZE sizeof(ui_listbox_entry)
#define POOL_ENTRIES 512
alignas(16) static unsigned char entry_pool[POOL_ENTRIES][ENTRY_SIZE];   // add_entry's answers
static int entry_pool_n;
#define RING_ENTRIES 160
alignas(16) static unsigned char ring_pool[RING_ENTRIES][ENTRY_SIZE];    // the list boxes' existing entries
#define TEXTS 64
static char text_pool[TEXTS][48];                                        // get_text's answers
static int text_pool_n;
#define NODES 64
alignas(16) static file_find_node node_pool[NODES];                      // file_find_files' answers
static int node_pool_n;
static char names[48][24];                                               // the fixed names (entries, items, ...)
#define FAKES 4
alignas(16) static unsigned char fake_chars[FAKES][sizeof(Character)];
alignas(16) static navpoint fake_navs[FAKES];
alignas(16) static unsigned char fake_lobjs[FAKES][sizeof(lobj)];
alignas(16) static unsigned char fake_doors[FAKES][sizeof(door_info)];
alignas(16) static unsigned char fake_items[FAKES][sizeof(item_obj)];
static int deleted[NODES * 2];
static int deleted_n;

// ---- The stand-ins: the gadgets -------------------------------------------------------------------------------------

void ui_window::init(int x, int y, int w, int h, int id, int flags) { call(1, this); lg(x); lg(y); lg(w); lg(h); lg(id); lg(flags); }
void ui_element::set_disabled(bool d) { call(2, this); lg(d); }
void ui_element::set_enabled(bool e) { call(3, this); lg(e); }
void ui_element::set_hidden(bool h) { call(4, this); lg(h); }
void ui_element::set_visible(bool s) { call(5, this); lg((unsigned char)s); }
void ui_gadget::set_disabled(bool d) { call(6, this); lg(d); }
void ui_gadget::set_enabled(bool e) { call(7, this); lg(e); }
void ui_gadget::set_parent(ui_gadget *p) { call(8, this); lp(p); }
void ui_gadget::set_hotkey(int key, int slot) { call(9, this); lg(key); lg(slot); }
void ui_gadget::set_focus() { call(10, this); }
void ui_gadget::clear_focus() { call(11, this); }
bool ui_gadget::is_shown() { call(12, this); return ans_bool(1, 50); }
void ui_button::create(ui_element *w, int x, int y, int bw, int h, int id, int flags, bool owned)
{
    call(13, this); lp(w); lg(x); lg(y); lg(bw); lg(h); lg(id); lg(flags); lg(owned);
}
void ui_button::set_text(const char *t) { call(14, this); lg(sh(t)); }
bool ui_button::is_latched() { call(15, this); return ans_bool(1, 50); }
void ui_button::set_latched(bool l) { call(16, this); lg(l); }
void ui_static::create(ui_element *w, int x, int y, int sw, int h, int id, bool owned)
{
    call(17, this); lp(w); lg(x); lg(y); lg(sw); lg(h); lg(id); lg(owned);
}
void ui_static::set_text(const char *t) { call(18, this); lg(sh(t)); }
void ui_inputbox::create(ui_element *w, int x, int y, int iw, int h, int id, int flags, bool owned)
{
    call(19, this); lp(w); lg(x); lg(y); lg(iw); lg(h); lg(id); lg(flags); lg(owned);
}
int ui_inputbox::set_text(const char *t) { call(20, this); lg(sh(t)); return ans_int(1, 2); }
int ui_inputbox::set_valid_chars(const char *c) { call(21, this); lg(sh(c)); return 1; }
// The typed text: a number, an entry's name (whole, or the start of it), or other text.
char *ui_inputbox::get_text()
{
    call(22, this);
    char *t = text_pool[text_pool_n++ % TEXTS];
    int k = ans_int(1, 10);
    if (k < 5) {
        static const char *const nums[] = { "0", "1", "0.05", "0.1", "2.5", "-3", "12", "999", "1001", "7.25", "", "100",
                                            "0.0", "abc", "1e3", "64", "0.15", "0.19", "0.2", "0.25", "0.12", "0.18", "1000", "0" };
        strcpy(t, nums[ans_int(2, 24)]);
    } else if (k < 9) {   // 5..8
        const char *n = names[ans_int(3, 48)];
        int len = (int)strlen(n);
        int cut = k < 7 ? len : ans_int(4, len + 1);
        memcpy(t, n, cut);
        t[cut] = 0;
        if (ans_bool(5, 20) && t[0])
            t[0] = (char)(t[0] ^ 0x20);   // another case
    } else {
        strcpy(t, "zz-none");
    }
    return t;
}
void ui_container::create(ui_element *w, int x, int y, int cw, int h, int id, int flags, bool owned)
{
    call(23, this); lp(w); lg(x); lg(y); lg(cw); lg(h); lg(id); lg(flags); lg(owned);
}
void ui_radio_button::create(ui_gadget *p, int x, int y, int bw, int bh, const char *label, int lx, int ly, int font, int id,
                             bool owned)
{
    call(24, this); lp(p); lg(x); lg(y); lg(bw); lg(bh); lg(sh(label)); lg(lx); lg(ly); lg(font); lg(id); lg(owned);
}
void ui_checkbox::create(ui_element *w, int x, int y, int bw, int bh, const char *label, int lx, int ly, int font,
                         bool checked, int id, bool owned)
{
    call(25, this); lp(w); lg(x); lg(y); lg(bw); lg(bh); lg(sh(label)); lg(lx); lg(ly); lg(font); lg(checked); lg(id);
    lg(owned);
}
void ui_checkbox::set_checked(bool c) { call(26, this); lg(c); }
// The byte as it is (D6601): 0, 1, or now and then 2.
bool ui_checkbox::is_checked()
{
    call(27, this);
    unsigned char b = (unsigned char)(ans_bool(1, 45) ? 1 : ans_bool(2, 10) ? 2 : 0);
    bool r;
    memcpy(&r, &b, 1);
    return r;
}
void NoRlsAllocPool::Init(void *buf, int size) { call(28, this); lp(buf); lg(size); }
void RealtimeTimer::SetTimeout(int ms) { call(29, this); lg(ms); }
void ui_push_group() { call(30); }
void Color::set(int r, int g, int b, int a) { call(31, this); lg(r); lg(g); lg(b); lg(a); }
ui_gadget *ui_window::find_gadget_by_id(int id)
{
    call(32, this); lg(id);
    // A gadget of the window (one of the boxes the callbacks test for), or another, or none.
    static ui_gadget *const boxes[] = {
        &script_editor_ambient_min_range_inputbox, &script_editor_ambient_volume_inputbox,
        &script_editor_ambient_rolloff_inputbox, &script_editor_ambient_loop_delay_inputbox,
        &script_editor_door_open_min_range_inputbox, &script_editor_door_close_min_range_inputbox,
        &script_editor_door_open_volume_inputbox, &script_editor_door_close_volume_inputbox,
        &script_editor_door_open_rolloff_inputbox, &script_editor_door_close_rolloff_inputbox,
        &script_editor_door_lock_value_inputbox, &script_editor_ambient_name_inputbox,
    };
    // Mostly a box of this window.
    int k = ans_int(1, 16);
    if (k < 12) {
        if (this == &script_editor_ambient_window)
            k = (int[]){ 0, 1, 2, 3, 11 }[ans_int(2, 5)];
        else if (this == &script_editor_door_window)
            k = 4 + ans_int(2, 6);
        else if (this == &script_editor_door_lock_window)
            k = 10;
        return boxes[k];
    }
    return k == 12 ? (ui_gadget *)&script_editor_door_skill_inputbox : k == 13 ? (ui_gadget *)&script_editor_door_lock_value_inputbox
                   : boxes[ans_int(3, 12)];
}

// ---- The list box ------------------------------------------------------------------------------------------------

void ui_listbox::create(ui_element *w, int x, int y, int lw, int h, int cw, int ch, int id, int flags, bool owned)
{
    call(40, this); lp(w); lg(x); lg(y); lg(lw); lg(h); lg(cw); lg(ch); lg(id); lg(flags); lg(owned);
}
ui_listbox_entry *ui_listbox::add_entry(const char *text, int font, int indent, int wrap, int spacing)
{
    call(41, this); lg(sh(text)); lg(font); lg(indent); lg(wrap); lg(spacing);
    ui_listbox_entry *e = (ui_listbox_entry *)entry_pool[entry_pool_n++ % POOL_ENTRIES];
    // The text's hash in the text field (the world compares it): a text entry copies the text, so only its contents matter.
    e->text = (char *)(uintptr_t)sh(text);
    return e;
}
void ui_listbox::clear() { call(42, this); }
void ui_listbox::select_entry(ui_listbox_entry *e, bool s) { call(43, this); lp(e); lg(s); }
bool ui_listbox::select_by_data(int data, bool s) { call(44, this); lg(data); lg(s); return ans_bool(1, 50); }
bool ui_listbox::select_by_text(const char *t, bool s) { call(45, this); lg(sh(t)); lg(s); return ans_bool(1, 50); }
void ui_listbox::clear_selection() { call(46, this); }
// An entry of its ring, or one of the pool, or none (only for the functions that test for none: the others read the
// selection of a list box event, which has one).
static bool selected_may_be_null;
static int ring_used;   // the ring entries in use (each has a text)
ui_listbox_entry *ui_listbox::get_selected()
{
    call(47, this);
    ui_listbox_entry *e = entries.next;
    int k = ans_int(1, 6);
    if (k == 0 && !selected_may_be_null)
        k = 1;
    if (k == 0 || e == &entries)
        return k == 0 ? NULL : (ui_listbox_entry *)ring_pool[ans_int(2, ring_used)];
    for (int i = ans_int(3, 4); i > 0 && e->next != &entries; i--)
        e = e->next;
    return e;
}
void ui_listbox::set_vscroll(int pos, bool force) { call(48, this); lg(pos); lg(force); }
void ui_listbox::set_sorted(bool s) { call(49, this); lg(s); }
void ui_listbox_entry::set_font(int f) { call(50, this); lg(f); }

// ---- Files, sounds, doors, items, characters, the save state -----------------------------------------------------

int file_add_path(const char *path, const char *ext) { call(60); lg(sh(path)); lg(sh(ext)); return ans_int(1, 40); }
void file_remove_path(int id) { call(61); lg(id); }
void file_get_filename(char *out, const char *path)
{
    call(62); lg(sh(path));
    const char *s = strrchr(path, '\\');
    strcpy(out, s ? s + 1 : path);
}
void file_find_files(file_find_list *list, int path_id, const char *pattern, int flags, void *filter)
{
    call(63); lg(path_id); lg(sh(pattern)); lg(flags); lp(filter);
    int n = ans_int(1, 6);
    file_find_node *head = (file_find_node *)list, *last = head;
    for (int i = 0; i < n; i++) {
        file_find_node *node = &node_pool[node_pool_n++ % NODES];
        strcpy(node->name, names[ans_int(2 + i, 48)]);
        last->next = node;
        node->prev = last;
        last = node;
    }
    last->next = head;
    head->prev = last;
}
void operator delete(void *p) noexcept
{
    call(64);
    lg(((uintptr_t)p - (uintptr_t)node_pool) / sizeof(file_find_node));
    if (deleted_n < NODES * 2)
        deleted[deleted_n++] = (int)(((uintptr_t)p - (uintptr_t)node_pool) / sizeof(file_find_node));
}
void operator delete(void *p, size_t) noexcept { operator delete(p); }
int level_ambient_find_at(const vector3 *pos) { call(65); lp(pos); return ans_int(1, 5) - 1; }
void level_ambient_remove(int i) { call(66); lg(i); }
void level_ambient_add(int snd, const vector3 *pos, int delay) { call(67); lg(snd); lp(pos); lg(delay); }
int snd_get_handle(const char *name, float mr, float v, float r, int group, bool from_start)
{
    call(68); lg(sh(name)); lg(fb(mr)); lg(fb(v)); lg(fb(r)); lg(group); lg(from_start);
    return ans_int(1, 4) - 1;
}
int sound_emitter_get_sound(int e) { call(69); lg(e); return ans_int(1, 8); }
int sound_emitter_get_repeat_delay(int e) { call(70); lg(e); return ans_bool(2, 20) ? 0x7fffffff - ans_int(3, 1000) : ans_int(1, 100000); }
door_info *door_from_lobj(lobj *l) { call(71); lp(l); return (door_info *)fake_doors[ans_int(1, FAKES)]; }
const char *StringPool::AddUnique(const char *s) { call(72, this); lg(sh(s)); return names[ans_int(1, 48)]; }
void sound_ref_load(sound_ref *r, bool f) { call(73); lp(r); lg(f); lg(sh(r->name)); lg(r->params[0]); lg(r->params[1]); lg(r->params[2]); }
void savegame::two_stage_get(bool *open, bool *locked, lobj *obj)
{
    call(74, this); lp(obj);
    *open = ans_bool(1, 50);
    *locked = ans_bool(2, 50);
}
void savegame::two_stage_set(bool open, bool locked, lobj *obj) { call(75, this); lg(open); lg(locked); lp(obj); }
int savegame::level_item_add(const char *name) { call(76, this); lg(sh(name)); return 1; }
int savegame::level_item_remove(const char *name) { call(77, this); lg(sh(name)); return 1; }
int item_type_find(const char *name) { call(78); lg(sh(name)); return ans_int(1, 9) - 1; }
void lc_entry_clear(lobj *l) { call(79); lp(l); }
bool navpoint_get_position(const char *name, vector3 *pos, matrix *orient)
{
    call(80); lg(sh(name));
    pos->x = (float)ans_int(1, 100); pos->y = 1.5f; pos->z = -2.0f;
    memset(orient, 0, sizeof(matrix));
    return ans_bool(2, 80);
}
item_info *item_create_by_name(const char *name) { call(81); lg(sh(name)); return (item_info *)(uintptr_t)(0x1000 + ans_int(1, 5)); }
container *level_item_spawn(item_info *item, const vector3 *pos, const matrix *orient, int count, int index, int unk)
{
    call(82); lp(item); lg(fb(pos->x)); lg(fb(pos->y)); lg(fb(pos->z)); lg(count); lg(index); lg(unk);
    for (int i = 0; i < 9; i++)
        lg(fb(((const float *)orient)[i]));
    return (container *)(uintptr_t)(0x2000 + ans_int(1, 7));
}
int Character::get_team() { call(83, this); return ans_int(1, 6) - 1; }
void Character::set_team(int t) { call(84, this); lg(t); }
int Character::get_max_stat(int s) { call(85, this); lg(s); return ans_int(1, 500); }
int xp_for_level(int level) { call(86); lg(level); return level * 1000 + 7; }
move_info *charinfo_find_move(char_info *info, int kind, int id, bool loaded)
{
    call(87); lp(info); lg(kind); lg(id); lg(loaded);
    static move_info moves[4];
    if (ans_bool(1, 40))
        return NULL;
    move_info *m = &moves[ans_int(2, 4)];
    m->anim_file = names[ans_int(3, 48)];
    return m;
}
bool character_species_can_use_type(Character *c, ItemType *t) { call(88); lp(c); lp(t); return ans_bool(1, 60); }
bool cutscene_script_is_active() { call(89); return ans_bool(1, 50); }
static void fake_deinit(obj *o) { call(91, o); }
// navpoint_set_name's (the unit's, called by script_editor_clear_selection): deterministic.
void trim_whitespace(char *dest, const char *src, int max_length) { call(92); lg(sh(src)); lg(max_length); strcpy(dest, src ? src : ""); }
void Character::set_name(const char *name) { call(93, this); lg(sh(name)); }
navpoint *navpoint_find(const char *name) { call(94); lg(sh(name)); return ans_bool(1, 30) ? &fake_navs[0] : NULL; }

// ---- The public names: the C++ bodies -----------------------------------------------------------------------------

bool script_editor_decimal_filter_cb(const char *t, char c) { return cpp_script_editor_decimal_filter_cb(t, c); }
void script_editor_create_ui() { cpp_script_editor_create_ui(); }
#define PUB(n) bool script_editor_##n(int e, int v) { return cpp_script_editor_##n(e, v); }
PUB(mode_button_cb) PUB(ambient_name_cb) PUB(ambient_listbox_cb) PUB(ambient_field_cb) PUB(ambient_ok) PUB(ambient_cancel_cb)
PUB(choice_ok_cb) PUB(choice_cancel_cb) PUB(choice_listbox_cb) PUB(door_sound_radio_cb) PUB(door_sound_inputbox_cb)
PUB(door_sound_listbox_cb) PUB(door_field_cb) PUB(door_locked_cb) PUB(door_skill_cb) PUB(door_key_cb) PUB(door_key_listbox_cb)
PUB(door_ok) PUB(door_cancel_cb) PUB(door_item_cb) PUB(door_lock_item_listbox_cb) PUB(door_lock_give_checkbox_cb)
PUB(door_lock_value_cb) PUB(door_lock_ok_cb) PUB(door_lock_remove_cb) PUB(creature_level_cb) PUB(creature_ok)
PUB(creature_cancel_cb) PUB(level_item_cb) PUB(level_item_listbox_cb) PUB(level_item_count_cb) PUB(level_item_ok)
PUB(level_item_cancel_cb)
#undef PUB
void script_editor_show_creature_info(Character *c) { cpp_script_editor_show_creature_info(c); }
void script_editor_show_level_item(navpoint *np) { cpp_script_editor_show_level_item(np); }
void script_editor_list_ambient_sounds(navpoint *np) { cpp_script_editor_list_ambient_sounds(np); }
void script_editor_list_door_sounds(lobj *l) { cpp_script_editor_list_door_sounds(l); }
void script_editor_show_door_lock(lobj *l) { cpp_script_editor_show_door_lock(l); }
void script_editor_fill_action_list() { cpp_script_editor_fill_action_list(); }
void script_editor_fill_action_lists() { cpp_script_editor_fill_action_lists(); }

extern "C" {
bool rs_editor_windows_decimal_filter_cb(const char *text, char c);
void rs_editor_windows_create_ui();
#define EW_CB(n) bool rs_editor_windows_##n(int event, int value);
EW_CB(mode_button_cb) EW_CB(ambient_name_cb) EW_CB(ambient_listbox_cb) EW_CB(ambient_field_cb) EW_CB(ambient_ok)
EW_CB(ambient_cancel_cb) EW_CB(choice_ok_cb) EW_CB(choice_cancel_cb) EW_CB(choice_listbox_cb) EW_CB(door_sound_radio_cb)
EW_CB(door_sound_inputbox_cb) EW_CB(door_sound_listbox_cb) EW_CB(door_field_cb) EW_CB(door_locked_cb) EW_CB(door_skill_cb)
EW_CB(door_key_cb) EW_CB(door_key_listbox_cb) EW_CB(door_ok) EW_CB(door_cancel_cb) EW_CB(door_item_cb)
EW_CB(door_lock_item_listbox_cb) EW_CB(door_lock_give_checkbox_cb) EW_CB(door_lock_value_cb) EW_CB(door_lock_ok_cb)
EW_CB(door_lock_remove_cb) EW_CB(creature_level_cb) EW_CB(creature_ok) EW_CB(creature_cancel_cb) EW_CB(level_item_cb)
EW_CB(level_item_listbox_cb) EW_CB(level_item_count_cb) EW_CB(level_item_ok) EW_CB(level_item_cancel_cb)
#undef EW_CB
void rs_editor_windows_show_creature_info(Character *c);
void rs_editor_windows_show_level_item(navpoint *np);
void rs_editor_windows_list_ambient_sounds(navpoint *np);
void rs_editor_windows_list_door_sounds(lobj *l);
void rs_editor_windows_show_door_lock(lobj *l);
void rs_editor_windows_fill_action_list();
void rs_editor_windows_fill_action_lists();
extern int rs_editor_windows_fault;
}

// ---- The world ------------------------------------------------------------------------------------------------------

struct wrange { void *p; unsigned long long n; };
extern "C" const wrange world_unit[];   // every data object the unit defines (generated by the tool)
extern "C" const int world_unit_count;
static const wrange world_here[] = {
#define R(v) { (void *)&(v), sizeof(v) }
    R(character_size_radii), R(font_small), R(char_infos), R(num_char_infos), R(item_types), R(num_item_types),
    R(level_info), R(cutscene_script_objects), R(cutscene_script_object_count), R(script_objects),
    R(script_object_count), R(string_buffer), R(level_items), R(level_item_count), R(sounds), R(level_ambients),
    R(lc_entries), R(lc_entry_count), R(ui_key), R(cur_character), R(cur_level_index), R(level_script_table),
    R(locomotion_anim_names), R(the_cutscene_bytes), R(obj_active_list_bytes), R(entry_pool), R(entry_pool_n),
    R(ring_pool), R(text_pool), R(text_pool_n), R(node_pool), R(node_pool_n), R(fake_chars), R(fake_navs),
    R(fake_lobjs), R(fake_doors), R(fake_items), R(deleted), R(deleted_n),
#undef R
};
static size_t world_size()
{
    size_t n = 0;
    for (int i = 0; i < world_unit_count; i++)
        n += world_unit[i].n;
    for (auto &r : world_here)
        n += r.n;
    return n;
}
static void world_get(unsigned char *w)
{
    for (int i = 0; i < world_unit_count; i++) {
        memcpy(w, world_unit[i].p, world_unit[i].n);
        w += world_unit[i].n;
    }
    for (auto &r : world_here) {
        memcpy(w, r.p, r.n);
        w += r.n;
    }
}
static void world_put(const unsigned char *w)
{
    for (int i = 0; i < world_unit_count; i++) {
        memcpy(world_unit[i].p, w, world_unit[i].n);
        w += world_unit[i].n;
    }
    for (auto &r : world_here) {
        memcpy(r.p, w, r.n);
        w += r.n;
    }
}
// Where in the world the first difference is (for the report).
static const char *world_where(size_t off, size_t *rel)
{
    for (int i = 0; i < world_unit_count; i++) {
        if (off < world_unit[i].n) {
            *rel = off;
            return "unit object";
        }
        off -= world_unit[i].n;
    }
    static const char *const here[] = { "character_size_radii", "font_small", "char_infos", "num_char_infos", "item_types",
        "num_item_types", "level_info", "cutscene_script_objects", "cutscene_script_object_count", "script_objects",
        "script_object_count", "string_buffer", "level_items", "level_item_count", "sounds", "level_ambients",
        "lc_entries", "lc_entry_count", "ui_key", "cur_character", "cur_level_index", "level_script_table",
        "locomotion_anim_names", "the_cutscene", "obj_active_list", "entry_pool", "entry_pool_n", "ring_pool",
        "text_pool", "text_pool_n", "node_pool", "node_pool_n", "fake_chars", "fake_navs", "fake_lobjs", "fake_doors",
        "fake_items", "deleted", "deleted_n" };
    int k = 0;
    for (auto &r : world_here) {
        if (off < r.n) {
            *rel = off;
            return here[k];
        }
        off -= r.n;
        k++;
    }
    *rel = off;
    return "?";
}

// ---- A random world ------------------------------------------------------------------------------------------------

static uint64_t rng;
static uint64_t rnd() { rng = rng * 6364136223846793005ull + 1442695040888963407ull; return mix(rng); }
static int ri(int n) { return (int)(rnd() % (uint64_t)n); }

// Every list box of the unit, its ring of existing entries set up.
static ui_listbox *const listboxes[] = {
    &script_editor_action_listbox, &script_editor_new_listbox, &script_editor_action_type_listbox,
    &script_editor_load_listbox, &script_editor_ambient_listbox, &script_editor_choice_listbox,
    &script_editor_door_open_sound_listbox, &script_editor_door_close_sound_listbox, &script_editor_door_key_listbox,
    &script_editor_door_lock_item_listbox, &script_editor_level_item_listbox,
};
// Every gadget and window an id is tested on.
static ui_element *const id_elements[] = {
    &script_editor_mode_button, &script_editor_ambient_ok_button, &script_editor_ambient_cancel_button,
    &script_editor_choice_ok_button, &script_editor_choice_cancel_button, &script_editor_choice_listbox,
    &script_editor_door_opening_radio, &script_editor_door_closing_radio, &script_editor_door_sound_inputbox,
    &script_editor_door_open_sound_listbox, &script_editor_door_close_sound_listbox, &script_editor_door_locked_checkbox,
    &script_editor_door_lock_give_checkbox, &script_editor_door_skill_inputbox, &script_editor_door_key_inputbox,
    &script_editor_door_lock_item_inputbox, &script_editor_door_key_listbox, &script_editor_door_lock_item_listbox,
    &script_editor_door_ok_button, &script_editor_door_lock_ok_button, &script_editor_door_lock_remove_button,
    &script_editor_door_cancel_button, &script_editor_creature_level_inputbox, &script_editor_creature_ok_button,
    &script_editor_creature_cancel_button, &script_editor_level_item_name_inputbox, &script_editor_level_item_listbox,
    &script_editor_level_item_count_inputbox, &script_editor_level_item_ok_button, &script_editor_level_item_cancel_button,
};

static void random_world()
{
    memset(entry_pool, 0, sizeof entry_pool);
    entry_pool_n = text_pool_n = node_pool_n = deleted_n = 0;
    memset(text_pool, 0, sizeof text_pool);
    memset(node_pool, 0, sizeof node_pool);
    for (int i = 0; i < 48; i++) {
        static const char *const stems[] = { "door", "Door", "gold", "key", "Sword", "amb", "wind", "Water", "creak" };
        snprintf(names[i], sizeof names[i], "%s%d.wav", stems[i % 9], ri(4));
        if (i % 5 == 0)
            snprintf(names[i], sizeof names[i], "Doors\\%s%d", stems[i % 9], ri(3));
    }
    for (int i = 0; i < 4; i++)
        character_size_radii[i] = (float)(0.1 + ri(1000) / 300.0);
    font_small = ri(5);
    num_char_infos = ri(6);
    for (int i = 0; i < 256; i++) {
        char_infos[i].name = names[ri(48)];
        char_infos[i].level = ri(8) == 0 ? 0 : ri(30);
        char_infos[i].max_hp = (short)ri(900);
        char_infos[i].max_ap = (short)ri(400);
        for (int k = 0; k < 0x54; k++)
            char_infos[i].skill[k] = (unsigned char)ri(256);
    }
    num_item_types = ri(12);
    for (int i = 0; i < 16; i++) {
        item_types[i].name = names[ri(48)];
        item_types[i].kind = ri(4);
        item_types[i].slot = ri(10);
        if (ri(6) == 0)
            item_types[i].name = "gold";
    }
    snprintf(level_info.script_name, sizeof level_info.script_name, "lvl%d", ri(9));
    // Script objects with safe actions (script_action_format's real body reads them).
    for (int set = 0; set < 2; set++) {
        script_object *objs = set ? cutscene_script_objects : script_objects;
        int n = set ? MAX_CUTSCENE_SCRIPT_OBJECTS : 8;
        for (int i = 0; i < n; i++) {
            objs[i].handle = ri(6);
            objs[i].num_actions = ri(10) == 0 ? 54 : ri(9) == 0 ? 53 : ri(6);
            for (int a = 0; a < 8; a++) {
                script_action *sa = &objs[i].actions[a];
                sa->type = ri(0x21);
                sa->nav = &fake_navs[ri(FAKES)];
                sa->text = names[ri(48)];
                sa->arg0c = sa->type == 6 ? ri(NUM_LOCO_ANIMS) : (sa->type == 0x1d || sa->type == 0x1f) ? ri(num_item_types + 1) - 1 : ri(50);
                sa->arg10 = ri(9);
                sa->flag14 = (unsigned char)ri(2);
            }
            if (objs[i].num_actions > 8)
                for (int a = 8; a < 54; a++)
                    objs[i].actions[a] = objs[i].actions[a % 8];
        }
    }
    script_object_count = ri(5) == 0 ? 200 : ri(8);
    cutscene_script_object_count = ri(8);
    for (int i = 0; i < MAX_LEVEL_ITEMS; i++) {
        snprintf(level_items[i].name, sizeof level_items[i].name, "lvl%d-%03d", ri(3), ri(4));
        level_items[i].type = &item_types[ri(16)];
        level_items[i].count = ri(10) == 0 ? 0 : ri(99);
        level_items[i].navpoint = &fake_navs[ri(FAKES)];
    }
    level_item_count = ri(5) == 0 ? MAX_LEVEL_ITEMS : ri(12);
    for (int i = 0; i < 8; i++) {
        snprintf(sounds[i].name, sizeof sounds[i].name, "ambient\\%s", names[ri(48)]);
        sounds[i].min_range = (float)(ri(200) / 7.0);
        sounds[i].volume = (float)(ri(100) / 99.0);
        sounds[i].rolloff = (float)(ri(50) / 3.0);
    }
    for (int i = 0; i < 4; i++)
        level_ambients[i].emitter = ri(20);
    lc_entry_count = ri(6);
    for (int i = 0; i < 6; i++) {
        lc_entries[i].object = (lobj *)fake_lobjs[ri(FAKES)];
        snprintf(lc_entries[i].name, sizeof lc_entries[i].name, "%s", names[ri(48)]);
        lc_entries[i].gold = ri(3) == 0 ? 0 : ri(4) == 0 ? 1 : ri(5000);
    }
    ui_key = (int[]){ KEY_TAB, KEY_ENTER, KEY_ESC, 0x30, 0 }[ri(5)];
    cur_level_index = ri(NUM_LEVEL_SCRIPTS);
    for (int i = 0; i < NUM_LEVEL_SCRIPTS; i++)
        level_script_table[i].name = names[ri(48)];
    for (int i = 0; i < NUM_LOCO_ANIMS; i++)
        locomotion_anim_names[i] = names[ri(48)];
    for (int i = 0; i < 33; i++)
        script_action_names[i] = names[ri(48)];
    ((cutscene *)the_cutscene_bytes)->path_id = ri(30);
    // The fakes.
    for (int i = 0; i < FAKES; i++) {
        Character *c = (Character *)fake_chars[i];
        memset(c, 0, sizeof(Character));
        c->handle = ri(6);
        c->flags = ri(2) ? 0x400000u : 0x1000u;
        c->level = (short)ri(40);
        c->info = &char_infos[ri(8)];
        for (int k = 0; k < NUM_LOCO_ANIMS; k++)
            c->loco_anims[k] = ri(3) - 1;
        for (int k = 0; k < 0x5c; k++)
            c->skill[k] = (unsigned char)ri(256);
        snprintf(fake_navs[i].name, sizeof fake_navs[i].name, "nav%d", ri(9));
        fake_navs[i].level_item = ri(4) == 0 ? -1 : ri(level_item_count ? level_item_count : 1);
        fake_navs[i].pos.x = (float)ri(100);
        lobj *l = (lobj *)fake_lobjs[i];
        memset(l, 0, sizeof(lobj));
        l->name = names[ri(48)];
        door_info *d = (door_info *)fake_doors[i];
        memset(d, 0, sizeof(door_info));
        d->state = (unsigned)ri(16);
        d->lock = (float)(ri(1100) / 100.0);
        d->key = ri(3) ? &item_types[ri(16)] : NULL;
        for (int s = 0; s < 2; s++) {
            sound_ref *r = s ? &d->close_sound : &d->open_sound;
            r->name = ri(3) ? names[ri(48) / 5 * 5] : NULL;   // the "Doors\..." names have a backslash
            r->handle = ri(9);
            for (int k = 0; k < 3; k++)
                r->params[k] = (unsigned char)ri(256);
        }
    }
    cur_character = (Character *)fake_chars[ri(FAKES)];
    // obj_active_list: a ring of the item objects (vtable slot 0 = fake_deinit).
    static void *fake_vtable[4] = { (void *)fake_deinit, NULL, NULL, NULL };
    obj *head = (obj *)obj_active_list_bytes;
    obj *last = head;
    for (int i = 0; i < FAKES; i++) {
        item_obj *o = (item_obj *)fake_items[i];
        memset(o, 0, sizeof(item_obj));
        *(void ***)o = fake_vtable;
        o->type = ri(3) ? OBJ_TYPE_ITEM : 2;
        o->level_item = ri(6) - 1;
        last->next = o;
        o->prev = last;
        last = o;
    }
    last->next = head;
    head->prev = last;
    // The unit's objects: zero, then the fields the lane tests.
    for (int i = 0; i < world_unit_count; i++)
        memset(world_unit[i].p, 0, world_unit[i].n);
    for (ui_element *e : id_elements)
        e->id = ri(0x18);
    int r = 0;
    for (ui_listbox *l : listboxes) {
        ui_listbox_entry *h = &l->entries, *prev = h;
        int n = ri(7);
        for (int i = 0; i < n && r < RING_ENTRIES; i++) {
            ui_listbox_entry *e = (ui_listbox_entry *)ring_pool[r++];
            memset(e, 0, ENTRY_SIZE);
            e->text = names[ri(48)];
            e->y = ri(400);
            e->data = ri(10) - 1;
            prev->next = e;
            e->prev = prev;
            prev = e;
        }
        prev->next = h;
        h->prev = prev;
    }
    ring_used = r > 0 ? r : 1;
    if (r == 0) {
        memset(ring_pool[0], 0, ENTRY_SIZE);
        ((ui_listbox_entry *)ring_pool[0])->text = names[0];
    }
    script_editor_mode = ri(SE_NUM_MODES);
    for (int i = 0; i < SE_NUM_MODES; i++)
        script_editor_mode_names[i] = names[ri(48)];
    script_editor_sel_action_index = ri(10);
    script_editor_sel.kind = ri(5);
    script_ambients_dirty = ri(2);
    script_level_items_dirty = (bool)ri(2);
    // cur_script / cur_action for the action lists.
    script_editor_cur_script = &script_objects[ri(8)];
    ui_listbox_entry *ca = (ui_listbox_entry *)ring_pool[RING_ENTRIES - 1];
    ca->data = ri(8);
    script_editor_cur_action = ca;
}

// The nodes' links to the list head (a local of the function under test, at another address on each side) set to 1.
static void scrub_nodes()
{
    for (auto &n : node_pool) {
        if ((uintptr_t)n.next - (uintptr_t)node_pool >= sizeof node_pool)
            n.next = (file_find_node *)1;
        if ((uintptr_t)n.prev - (uintptr_t)node_pool >= sizeof node_pool)
            n.prev = (file_find_node *)1;
    }
}

// ---- The runs ------------------------------------------------------------------------------------------------------

enum { F_DECIMAL, F_CREATE, F_CB_FIRST, F_CB_LAST = F_CB_FIRST + 32, F_SHOW_CREATURE, F_SHOW_LEVEL_ITEM, F_LIST_AMBIENT,
       F_LIST_DOOR, F_SHOW_DOOR_LOCK, F_FILL_LIST, F_FILL_LISTS, F_COUNT };
typedef bool (*cbfn)(int, int);
struct cb_pair { const char *name; cbfn cpp, rs; };
#define CBP(n) { "script_editor_" #n, cpp_script_editor_##n, rs_editor_windows_##n }
static const cb_pair cbs[33] = {
    CBP(mode_button_cb), CBP(ambient_name_cb), CBP(ambient_listbox_cb), CBP(ambient_field_cb), CBP(ambient_ok),
    CBP(ambient_cancel_cb), CBP(choice_ok_cb), CBP(choice_cancel_cb), CBP(choice_listbox_cb), CBP(door_sound_radio_cb),
    CBP(door_sound_inputbox_cb), CBP(door_sound_listbox_cb), CBP(door_field_cb), CBP(door_locked_cb), CBP(door_skill_cb),
    CBP(door_key_cb), CBP(door_key_listbox_cb), CBP(door_ok), CBP(door_cancel_cb), CBP(door_item_cb),
    CBP(door_lock_item_listbox_cb), CBP(door_lock_give_checkbox_cb), CBP(door_lock_value_cb), CBP(door_lock_ok_cb),
    CBP(door_lock_remove_cb), CBP(creature_level_cb), CBP(creature_ok), CBP(creature_cancel_cb), CBP(level_item_cb),
    CBP(level_item_listbox_cb), CBP(level_item_count_cb), CBP(level_item_ok), CBP(level_item_cancel_cb),
};
#undef CBP
// The gadget whose id each callback tests (the order of cbs; NULL: the callback tests no id, or finds the gadget by it).
static ui_element *cb_gadget(int k)
{
    ui_element *const g[33] = {
        &script_editor_mode_button, NULL, NULL, NULL, &script_editor_ambient_ok_button, &script_editor_ambient_cancel_button,
        &script_editor_choice_ok_button, &script_editor_choice_cancel_button, &script_editor_choice_listbox,
        ri(2) ? (ui_element *)&script_editor_door_opening_radio : &script_editor_door_closing_radio,
        &script_editor_door_sound_inputbox,
        ri(2) ? (ui_element *)&script_editor_door_open_sound_listbox : &script_editor_door_close_sound_listbox,
        NULL, &script_editor_door_locked_checkbox, &script_editor_door_skill_inputbox, &script_editor_door_key_inputbox,
        &script_editor_door_key_listbox, &script_editor_door_ok_button, &script_editor_door_cancel_button,
        &script_editor_door_lock_item_inputbox, &script_editor_door_lock_item_listbox, &script_editor_door_lock_give_checkbox,
        NULL, &script_editor_door_lock_ok_button, &script_editor_door_lock_remove_button, &script_editor_creature_level_inputbox,
        &script_editor_creature_ok_button, &script_editor_creature_cancel_button, &script_editor_level_item_name_inputbox,
        &script_editor_level_item_listbox, &script_editor_level_item_count_inputbox, &script_editor_level_item_ok_button,
        &script_editor_level_item_cancel_button,
    };
    return g[k];
}
static const char *fname(int f)
{
    static const char *const other[] = { "script_editor_show_creature_info", "script_editor_show_level_item",
        "script_editor_list_ambient_sounds", "script_editor_list_door_sounds", "script_editor_show_door_lock",
        "script_editor_fill_action_list", "script_editor_fill_action_lists" };
    if (f == F_DECIMAL)
        return "script_editor_decimal_filter_cb";
    if (f == F_CREATE)
        return "script_editor_create_ui";
    if (f >= F_CB_FIRST && f <= F_CB_LAST)
        return cbs[f - F_CB_FIRST].name;
    return other[f - F_SHOW_CREATURE];
}

struct args_t {
    int event, value;
    char text[16];
    char c;
    int fake;
};
static long long run_one(int f, bool rust, const args_t &a)
{
    switch (f) {
    case F_DECIMAL:
        return rust ? rs_editor_windows_decimal_filter_cb(a.text, a.c) : cpp_script_editor_decimal_filter_cb(a.text, a.c);
    case F_CREATE:
        rust ? rs_editor_windows_create_ui() : cpp_script_editor_create_ui();
        return 0;
    case F_SHOW_CREATURE:
        rust ? rs_editor_windows_show_creature_info((Character *)fake_chars[a.fake])
             : cpp_script_editor_show_creature_info((Character *)fake_chars[a.fake]);
        return 0;
    case F_SHOW_LEVEL_ITEM:
        rust ? rs_editor_windows_show_level_item(&fake_navs[a.fake]) : cpp_script_editor_show_level_item(&fake_navs[a.fake]);
        return 0;
    case F_LIST_AMBIENT:
        rust ? rs_editor_windows_list_ambient_sounds(&fake_navs[a.fake]) : cpp_script_editor_list_ambient_sounds(&fake_navs[a.fake]);
        return 0;
    case F_LIST_DOOR:
        rust ? rs_editor_windows_list_door_sounds((lobj *)fake_lobjs[a.fake]) : cpp_script_editor_list_door_sounds((lobj *)fake_lobjs[a.fake]);
        return 0;
    case F_SHOW_DOOR_LOCK:
        rust ? rs_editor_windows_show_door_lock((lobj *)fake_lobjs[a.fake]) : cpp_script_editor_show_door_lock((lobj *)fake_lobjs[a.fake]);
        return 0;
    case F_FILL_LIST:
        rust ? rs_editor_windows_fill_action_list() : cpp_script_editor_fill_action_list();
        return 0;
    case F_FILL_LISTS:
        rust ? rs_editor_windows_fill_action_lists() : cpp_script_editor_fill_action_lists();
        return 0;
    default: {
        const cb_pair &p = cbs[f - F_CB_FIRST];
        return (rust ? p.rs : p.cpp)(a.event, a.value);
    }
    }
}

static log_t log_a, log_b;
int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    size_t ws = world_size();
    unsigned char *w0 = (unsigned char *)malloc(ws), *wa = (unsigned char *)malloc(ws), *wb = (unsigned char *)malloc(ws);
    long calls[F_COUNT] = { 0 }, diffs[F_COUNT] = { 0 };
    int shown = 0;
    rng = seed * 0x9e3779b97f4a7c15ull;
    for (long n = 0; n < cases; n++) {
        int f = (int)(n % F_COUNT);
        random_world();
        args_t a;
        static const int events[] = { 4, 0x0c, 0x13, 0x14, 0x15, 0x18, 0x19, 0x12, 3 };
        a.event = ri(8) ? events[ri(9)] : ri(0x20);
        if (ri(4) == 0)
            a.event = UI_EVENT_PRESSED;
        if (f >= F_CB_FIRST && f <= F_CB_LAST && strstr(fname(f), "field_cb") && ri(2))
            a.event = 4;
        // Often the id of a gadget the callbacks test for.
        a.value = ri(10) < 6 ? id_elements[ri((int)(sizeof id_elements / sizeof id_elements[0]))]->id : ri(0x18);
        if (f >= F_CB_FIRST && f <= F_CB_LAST && ri(10) < 7)
            if (ui_element *g = cb_gadget(f - F_CB_FIRST))
                a.value = g->id;
        static const char *const texts[] = { "", "1", "1.", "1.5", "12.25", ".", "a.b", "..", "3" };
        strcpy(a.text, texts[ri(9)]);
        a.c = "0.5a"[ri(4)];
        a.fake = ri(FAKES);
        script_editor_sel.object = f == F_LIST_DOOR || f == F_SHOW_DOOR_LOCK || ri(3) == 0 ? (void *)fake_lobjs[a.fake]
                                   : ri(2) ? (void *)fake_chars[a.fake] : (void *)&fake_navs[a.fake];
        // The callbacks that read a character, a navpoint or a door object get one of that kind.
        if (f >= F_CB_FIRST && f <= F_CB_LAST) {
            const char *nm = cbs[f - F_CB_FIRST].name;
            if (strstr(nm, "creature_ok"))
                script_editor_sel.object = fake_chars[a.fake];
            else if (strstr(nm, "ambient_ok") || strstr(nm, "level_item_ok"))
                script_editor_sel.object = &fake_navs[a.fake];
            else if (strstr(nm, "door"))
                script_editor_sel.object = fake_lobjs[a.fake];
        }
        if (f == F_FILL_LIST || f == F_FILL_LISTS || f == F_SHOW_CREATURE)
            script_editor_sel.object = ri(10) == 0 && f == F_FILL_LIST ? NULL : (void *)fake_chars[a.fake];
        // show_door_lock reads the record at NULL when the object has none (the game bug): give it one.
        if (f == F_SHOW_DOOR_LOCK || (f >= F_CB_FIRST && strstr(fname(f), "door_lock_ok"))) {
            lc_entries[0].object = (lobj *)fake_lobjs[a.fake];
            if (lc_entry_count == 0)
                lc_entry_count = 1;
        }
        selected_may_be_null = f >= F_CB_FIRST && f <= F_CB_LAST &&
            (strstr(fname(f), "door_sound_radio") || strstr(fname(f), "door_ok") || strstr(fname(f), "level_item_ok"));
        world_get(w0);
        long long ra, rb;
        case_seed = (uint64_t)n * 7919u + seed;
        call_no = 0;
        log_a.n = 0;
        cur_log = &log_a;
        ra = run_one(f, false, a);
        scrub_nodes();
        world_get(wa);
        world_put(w0);
        call_no = 0;
        log_b.n = 0;
        cur_log = &log_b;
        rb = run_one(f, true, a);
        scrub_nodes();
        world_get(wb);
        calls[f]++;
        bool d = ra != rb || log_a.n != log_b.n || memcmp(log_a.v, log_b.v, log_a.n * sizeof(uint64_t)) != 0 ||
                 memcmp(wa, wb, ws) != 0;
        if (d) {
            diffs[f]++;
            if (shown < 12) {
                shown++;
                printf("case %ld %s: result %lld / %lld, log %d / %d", n, fname(f), ra, rb, log_a.n, log_b.n);
                for (int i = 0; i < log_a.n && i < log_b.n; i++)
                    if (log_a.v[i] != log_b.v[i]) {
                        printf(", first log difference at %d: %llx / %llx", i, (unsigned long long)log_a.v[i],
                               (unsigned long long)log_b.v[i]);
                        if (getenv("EW_DEBUG"))
                            for (int j = i > 12 ? i - 12 : 0; j < i + 4; j++)
                                printf("\n    [%d] %llx %llx", j, (unsigned long long)log_a.v[j], (unsigned long long)log_b.v[j]);
                        break;
                    }
                for (size_t i = 0; i < ws; i++)
                    if (wa[i] != wb[i]) {
                        size_t rel;
                        const char *where = world_where(i, &rel);
                        printf(", first world difference in %s +%zu: %02x / %02x", where, rel, wa[i], wb[i]);
                        break;
                    }
                printf("\n");
            }
        }
    }
    long total = 0, td = 0;
    for (int f = 0; f < F_COUNT; f++) {
        printf("  %-45s %ld calls %ld differences\n", fname(f), calls[f], diffs[f]);
        total += calls[f];
        td += diffs[f];
    }
    printf("editor_windows difftest total: %ld calls, %ld differences\n", total, td);
    return td ? 1 : 0;
}
