// The differential test of the Rust port's inventory module (2026-12-17, round 8; src/rust/notes/inventory.md): all 93
// functions of game/new_inventory.cpp (the inventory screen, screen 1) and game/unnamed_item_info_popup_0x418580.cpp
// (the item info popup) on random states, the C++ reference body (cpp_<name>, the units compiled with RUST_INVENTORY)
// against the Rust export (rs_inventory_<name>), with stand-ins for every game function the units and the glue's shims
// call. Each stand-in logs its call (an id and its arguments: numbers, float bits, the contents of the strings and
// stack records it was given, pointers into the test's world as they are: both sides run on the same world memory)
// and answers from a hash of the case seed and the call's position in the log, so two sides that make the same calls
// in the same order get the same answers and any other order shows. After each side the log, the return value and the
// world (the two units' .bss and tables, the party inventory, the test characters, the clip origin, the pick and
// "use item" globals) are kept; the world is written back before the other side runs. Built and run by
// tools/rust-inventory-difftest.mjs. Not original code; no game files.
//
//   inventory-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "engine/rust/inventory_rust.h"
#include "vsdk/gr/gr.h"
#include "vsdk/os/key.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/frametime.h"
#include "vsdk/localize/localize.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_inventory.h"
#include "summoner/interface/new_skill.h"
#include "summoner/interface/unnamed_item_info_popup_0x418580.h"
#include "summoner/multi/multi.h"
#include "engine/ai/ai.h"
#include "engine/objects/item_paging.h"
#include "engine/gamesound/gamesound.h"
#include "levelscripts/level_scripts.h"

// ---- The units' data (defined by the units; the data of other units comes from the tool's zeroed stubs) ------------

extern int inventory_scroll_pos, inventory_pressed_button, inventory_scrollbar_w, inventory_scrollbar_h;
extern int inventory_item_actions[5], inventory_drag_start_mouse_y, inventory_row_count;
extern bool inventory_selection_is_list_row;
extern int inventory_saved_view_x, inventory_saved_view_y;
extern char *inventory_action_menu_strings[5];
extern int inventory_mouse_mode, inventory_item_action_count, inventory_scrollbar_bm, inventory_scrollbar_bm_w;
extern int inventory_scrollbar_bm_h, inventory_selected_row;
extern RealtimeTimer inventory_repeat_timer;
extern int inventory_drag_start_thumb_y;
extern bool inventory_item_action_enabled[5], inventory_scrollbar_visible;
extern int inventory_paused_game, inventory_scrollbar_x, inventory_scrollbar_y;
extern bool inventory_open_mode;
extern ui_button_state inventory_buttons[45];
extern ui_button_def inventory_button_defs[45];

extern "C" {
extern void (*const inventory_cb_ptr_confirm_destroy_cb)(int);
}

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
static uint64_t mb(gr::Mode m) { uint32_t u; memcpy(&u, &m, 4); return u; }
static uint64_t pv(const void *p) { return (uint64_t)(uintptr_t)p; }
static void lfloats(const void *p, int n) { const float *f = (const float *)p; for (int i = 0; i < n; i++) lg(fb(f[i])); }
static void call(int id) { lg(0x1000 + id); call_no++; }

// ---- The world's objects ---------------------------------------------------------------------------------------------

enum { NCHARS = 4, NTYPES = 24, NCHARGED = 16, NITEMS = 64, NPLAYERS = 4, NSPELLS = 48 };
alignas(16) static unsigned char chars_mem[NCHARS][0x900];
alignas(16) static unsigned char infos_mem[NCHARS][0x400];
alignas(16) static unsigned char inst_mem[NCHARS][0x100];
alignas(16) static unsigned char players_mem[NPLAYERS][0x200];
static item_info items[NITEMS];
static item_charge_effect charges[NTYPES];
static char type_names[NTYPES][40];
static char info_names[NCHARS][16];
static char strings[1000][24];
static float test_pos[3], test_orient[9];
static char ring_texts[6][200];

static Character *chr(int i) { return (Character *)chars_mem[i]; }
static Player *ply(int i) { return (Player *)players_mem[i]; }

// ---- The stand-ins ---------------------------------------------------------------------------------------------------

static const float scales[] = { 1.0f, 2.5f, 1.3333334f, 0.625f, 1.40625f, 0.7f, 1.6f, 2.0833333f, 0.0f, 3.1f };

void new_icam_load(void *table, const char *name) { call(1); lg(pv(table)); lg(sh(name)); }
void new_icam_get(void *table, const char *name, matrix *orient, vector3 *pos)
{
    call(2); lg(pv(table)); lg(sh(name));
    float *o = (float *)orient, *p = (float *)pos;
    for (int i = 0; i < 9; i++) o[i] = (float)(ans_int(100 + i, 2001) - 1000) / 100.0f;
    for (int i = 0; i < 3; i++) p[i] = (float)(ans_int(110 + i, 2001) - 1000) / 100.0f;
}
float ui_get_scale() { call(3); return scales[ans_int(1, 10)]; }
bool progress_update(int flags) { call(4); lg(flags); return ans_bool(2, 50); }
int bm_load(const char *name, int path_id, int unk)
{
    call(5); lg(sh(name)); lg(path_id); lg(unk);
    return ans_bool(3, 10) ? -1 : ans_int(4, 2800);
}
void bm_get_dimensions(int bm, int *w, int *h)
{
    call(6); lg(bm);
    *w = ans_int(5, 2049) - 1;
    *h = ans_int(6, 2049) - 1;
}
bool game_is_paused() { call(7); return ans_bool(7, 50); }
void game_pause(int a, int b) { call(8); lg(a); lg(b); }
void game_unpause() { call(9); }
void ui_screen_stop_player() { call(10); }
void statscreen_refresh_anim(Character *c) { call(11); lg(pv(c)); }
void interface_set_screen(int id, void *arg) { call(12); lg(id); lg(pv(arg)); }
void item_paging_find_player_slot(Character *c, int *s1, int *s2)
{
    call(13); lg(pv(c));
    *s1 = ans_int(8, 12) - 1;
    *s2 = ans_int(9, 12) - 1;
}
int item_page_in(int type, int slot, int unused) { call(14); lg(type); lg(slot); lg(unused); return ans_int(10, 3); }
void item_page_out_all(int slot) { call(15); lg(slot); }
int party_inventory_find_first_in_category(int cat, party_inventory_entry *list, int count)
{
    call(16); lg(cat); lg(pv(list)); lg(count);
    if (count <= 0 || ans_bool(11, 25))
        return -1;
    return ans_int(12, count);
}
bool item_is_identified(item_info *item) { call(17); lg(pv(item)); return ans_bool(13, 70); }
bool item_type_is_identified(ItemType *t) { call(18); lg(pv(t)); return ans_bool(14, 70); }
int party_count_active() { call(19); return ans_int(15, 5); }
void shop_set_shopkeeper_from_char(void *c) { call(20); lg(pv(c)); }
bool ui_message_box_is_active() { call(21); return ans_bool(16, 15); }
bool point_in_rect(int px, int py, int x, int y, int w, int h)
{
    call(22); lg(px); lg(py); lg(x); lg(y); lg(w); lg(h);
    return px >= x && px < x + w && py >= y && py < y + h;
}
bool interface_input_ready() { call(23); return ans_bool(17, 60); }
bool mouse_was_double_clicked(int b) { call(24); lg(b); return ans_bool(18, 25); }
bool mouse_was_pressed(int b) { call(25); lg(b); return ans_bool(19, 35); }
bool mouse_is_down(int b) { call(26); lg(b); return ans_bool(20, 50); }
void mouse_get_delta(int *dx, int *dy, int *dz)
{
    call(27);
    *dx = ans_int(21, 7) - 3;
    *dy = ans_int(22, 7) - 3;
    *dz = ans_bool(23, 50) ? 0 : ans_int(24, 5) - 2;
}
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    call(28); lg(handle); lg(fb(volume)); lg(fb(pan)); lg(unused); lg(group);
    return ans_int(25, 100);
}
char *localize_string_or_invalid(char **p)
{
    call(29); lg(pv(p)); lg(sh(*p));
    return *p ? *p : (char *)"INVALID";
}
void ui_choice_popup_show(const char *title, int x, int y, int num, char **items_, int a, int b, int c)
{
    call(30); lg(sh(title)); lg(x); lg(y); lg(num);
    for (int i = 0; i < num && i < 5; i++)
        lg(sh(items_[i]));
    lg(pv(items_)); lg(a); lg(b); lg((uint32_t)c);
}
int ui_choice_popup_frame(int key) { call(31); lg(key); return ans_int(26, 8) - 3; }   // -3..4
void ui_choice_popup_draw() { call(32); }
RealtimeTimer::RealtimeTimer() { value = 0; }
void RealtimeTimer::invalidate() { call(33); lg(pv(this)); }
void RealtimeTimer::SetTimeout(int ms) { call(34); lg(pv(this)); lg(ms); }
bool RealtimeTimer::valid() { call(35); lg(pv(this)); return ans_bool(27, 50); }
bool RealtimeTimer::elapsed() { call(36); lg(pv(this)); return ans_bool(28, 50); }
bool GameTimer::elapsed() { call(37); lg(pv(this)); return ans_bool(29, 60); }
int gr_get_font_height(int font) { call(38); lg(font); return ans_int(30, 30) + 1; }
bool ui_has_owner_character() { call(39); return ans_bool(31, 50); }
bool item_has_magic_info(item_info *item) { call(40); lg(pv(item)); return ans_bool(32, 50); }
bool item_can_destroy(item_info *item) { call(41); lg(pv(item)); return ans_bool(33, 70); }
bool skill_is_available(int skill, Character *c) { call(42); lg(skill); lg(pv(c)); return ans_bool(34, 50); }
Character *living_from_handle(int handle)
{
    call(43); lg(handle);
    return ans_bool(35, 20) ? NULL : chr(ans_int(36, NCHARS));
}
void item_get_display_name(char *buf, ItemType *t)
{
    call(44); lg(pv(t));
    static const char *const n[] = { "Short Sword", "", "Ring of Fire", "A very long display name of an item (x)", "Bone Jerkin" };
    strcpy(buf, n[ans_int(37, 5)]);
}
void ui_tooltip_set(int x, int y, int w, int h, const char *text) { call(45); lg(x); lg(y); lg(w); lg(h); lg(sh(text)); }
void statscreen_show_prev_member(bool skip) { call(46); lg(skip); }
void statscreen_show_next_member(bool skip) { call(47); lg(skip); }
bool character_use_inventory_item(Character *c, party_inventory_entry *e, int handle, void *point, int arg)
{
    call(48); lg(pv(c)); lg(pv(e)); lg(handle); lg(pv(point)); lg(arg);
    return ans_bool(38, 50);
}
bool character_use_equipped_item(Character *c, int slot, int handle, void *point, int arg)
{
    call(49); lg(pv(c)); lg(slot); lg(handle); lg(pv(point)); lg(arg);
    return ans_bool(39, 50);
}
void ui_clear_pick_overrides() { call(50); }
int ai_state::add_cast_spell(int spell, int priority) { call(51); lg(pv(this)); lg(spell); lg(priority); return ans_int(40, 3); }
void world_pick_set_skill_filter(int skill) { call(52); lg(skill); }
void world_pick_clear_filter() { call(53); }
float Character::get_skill(int skill)
{
    call(54); lg(pv(this)); lg(skill);
    return ans_bool(41, 20) ? 0.0f : (float)ans_int(42, 100) / 4.0f;
}
bool character_use_skill(int skill, void *target, Character *user) { call(55); lg(skill); lg(pv(target)); lg(pv(user)); return ans_bool(43, 60); }
void ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                         void (*callback)(int), int flags)
{
    call(56); lg(sh(title)); lg(sh(text)); lg(x); lg(y); lg(num_buttons);
    for (int i = 0; i < num_buttons && i < 4; i++)
        lg(sh(buttons[i]));
    // The C++ passes the public name, the Rust the glue's pointer to it: the same function.
    if (!callback)
        lg(0);
    else if (callback == inventory_confirm_destroy_cb || callback == inventory_cb_ptr_confirm_destroy_cb)
        lg(1);
    else
        lg(0xbad);
    lg(flags);
}
void party_inventory_remove(int slot, bool free_item, int sort) { call(57); lg(slot); lg(free_item); lg(sort); }
bool character_meets_item_requirements(Character *c, ItemType *t) { call(58); lg(pv(c)); lg(pv(t)); return ans_bool(44, 70); }
int items_same_type(item_info *a, item_info *b) { call(59); lg(pv(a)); lg(pv(b)); return ans_bool(45, 20); }
void character_equip_item(item_info **o1, item_info **o2, Character *c, int slot, item_info *item)
{
    call(60); lg(pv(c)); lg(slot); lg(pv(item));
    *o1 = ans_bool(46, 50) ? NULL : &items[ans_int(47, NITEMS)];
    *o2 = ans_bool(48, 70) ? NULL : &items[ans_int(49, NITEMS)];
}
item_info *item_create_by_name(const char *name) { call(61); lg(sh(name)); return ans_bool(50, 10) ? NULL : &items[ans_int(51, NITEMS)]; }
void mp_send_equip_item(Character *c, int slot, int type) { call(62); lg(pv(c)); lg(slot); lg(type); }
void party_inventory_add_item(item_info *item, int count, int sort) { call(63); lg(pv(item)); lg(count); lg(sort); }
item_info *character_unequip_slot(Character *c, int slot, bool update_model)
{
    call(64); lg(pv(c)); lg(slot); lg(update_model);
    return ans_bool(52, 30) ? NULL : &items[ans_int(53, NITEMS)];
}
void mp_send_unequip_item(Character *c, int slot) { call(65); lg(pv(c)); lg(slot); }
void item_free(item_info *item) { call(66); lg(pv(item)); }
void gr_set_color(int r, int g, int b, int a) { call(67); lg(r); lg(g); lg(b); lg(a); }
void gr_set_color_ptr(Color *c) { call(68); lg(pv(c)); }
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { call(69); lg(bm); lg(x); lg(y); lg(mb(mode)); }
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode) { call(70); lg(x); lg(y); lg(sh(s)); lg(font); lg(mb(mode)); }
void gr_get_string_size(int *out_w, int *out_h, const char *s, int len, int font)
{
    call(71); lg(sh(s)); lg(len); lg(font);
    *out_w = ans_int(54, 600);
    *out_h = ans_int(55, 40);
}
int item_type_shop_category(int t) { call(72); lg(t); return ans_int(56, 7) - 1; }
bool character_can_equip_item(Character *c, item_info *item) { call(73); lg(pv(c)); lg(pv(item)); return ans_bool(57, 60); }
// The 3D calls log the clip origin too (the view functions move it; the draw lands there).
void ui_3d_begin(vector3 *pos) { call(74); lfloats(pos, 3); lg((uint32_t)gr_screen.offset_x); lg((uint32_t)gr_screen.offset_y); }
void ui_3d_end() { call(75); }
void matrix::make_identity()
{
    call(76);
    float *m = (float *)this;
    for (int i = 0; i < 9; i++) m[i] = (i % 4 == 0) ? 1.0f : 0.0f;
}
void gr_setup_3d(matrix *orient, vector3 *pos, float fov, bool zbuffer, int a5)
{
    call(77); lfloats(orient, 9); lfloats(pos, 3); lg(fb(fov)); lg(zbuffer); lg(a5);
}
void ca_render_set_mesh(void *mesh) { call(78); lg(pv(mesh)); }
// The light record's fields (not _unk0c, which the constructor leaves alone and nothing here reads).
static void llight(gr_light_desc *l, bool tint = true)
{
    lg((uint32_t)l->_unk00); lg((uint32_t)l->_unk04); lg((uint32_t)l->_unk08); lg(pv(l->appearance)); lg(fb(l->f14));
    lg(tint ? (l->tint[0] | l->tint[1] << 8 | l->tint[2] << 16) : 0); lg(pv(l->model_prefix));
}
void ca_render_mesh(vector3 *pos, matrix *orient, gr_light_desc *light)
{
    call(79); lfloats(pos, 3); lfloats(orient, 9); llight(light); lg((uint32_t)gr_screen.offset_x); lg((uint32_t)gr_screen.offset_y);
}
gr_light_desc::gr_light_desc()
{
    call(80);
    _unk04 = -1; _unk00 = 0; _unk08 = 0xff; appearance = NULL; f14 = -1.0f; model_prefix = NULL;
}
void character_instance::process(float frametime, bool culled, int lod) { call(81); lg(pv(this)); lg(fb(frametime)); lg(culled); lg(lod); }
bool character_wearing_servant_disguise(Character *c) { call(82); lg(pv(c)); return ans_bool(58, 50); }
void character_instance::get_bone_world_transform(int bone, matrix *io, vector3 *ip, matrix *oo, vector3 *op)
{
    call(83); lg(pv(this)); lg(bone); lfloats(io, 9); lfloats(ip, 3);
    float *o = (float *)oo, *p = (float *)op;
    for (int i = 0; i < 9; i++) o[i] = (float)(ans_int(120 + i, 201) - 100) / 10.0f;
    for (int i = 0; i < 3; i++) p[i] = (float)(ans_int(130 + i, 201) - 100) / 10.0f;
}
void *charinfo_get_multi_appearance(char_info *info) { call(84); lg(pv(info)); return (void *)(uintptr_t)(0x7000 + ans_int(59, 100)); }
const char *Character::hero_model_prefix() { call(85); lg(pv(this)); return (const char *)(uintptr_t)(ans_int(60, 8)); }
// character_instance::render writes the tint before it reads it (vsdk/unnamed_ca_render_0x520420.cpp): not logged.
void character_instance::render(vector3 *pos, matrix *orient, gr_light_desc *light) { call(86); lg(pv(this)); lfloats(pos, 3); lfloats(orient, 9); llight(light, false); }
char *localize_item_name(const char *name) { call(87); lg(sh(name)); static char b[2][40] = { "Localized", "" }; return b[ans_int(61, 2)]; }
char *ring_format_info(item_info *item) { call(88); lg(pv(item)); return ring_texts[ans_int(62, 6)]; }
item_info *item_create(int type) { call(89); lg(type); return ans_bool(63, 15) ? NULL : &items[ans_int(64, NITEMS)]; }
void ui_gr_rect(int x, int y, int w, int h, gr::Mode mode, float z) { call(90); lg(x); lg(y); lg(w); lg(h); lg(mb(mode)); lg(fb(z)); }
int ui_gr_screen_width() { call(91); return 640 + ans_int(65, 2000); }
int ui_gr_screen_height() { call(92); return 480 + ans_int(66, 1000); }
void ui_gr_get_clip(int *x, int *y, int *w, int *h)
{
    call(93);
    *x = ans_int(67, 100); *y = ans_int(68, 100); *w = ans_int(69, 1000); *h = ans_int(70, 1000);
}
namespace gr {
void ui_set_clip(int x, int y, int w, int h) { call(94); lg(x); lg(y); lg(w); lg(h); }
}

// ---- The public names: the C++ bodies (the glue's own are renamed by the tool) -----------------------------------------

#include "public.inc"

// ---- The world ------------------------------------------------------------------------------------------------------

struct range { void *p; size_t n; };
static range ranges[128];
static int nranges;
static size_t world_size;
static void addr(void *p, size_t n) { ranges[nranges].p = p; ranges[nranges].n = n; nranges++; world_size += n; }
#define ADDV(v) addr((void *)&(v), sizeof(v))
static void world_ranges()
{
    ADDV(inventory_scroll_pos); ADDV(inventory_pressed_button); ADDV(inventory_scrollbar_w); ADDV(inventory_scrollbar_h);
    ADDV(inventory_item_actions); ADDV(inventory_drag_start_mouse_y); ADDV(inventory_row_count);
    ADDV(inventory_selection_is_list_row); ADDV(inventory_saved_view_x); ADDV(inventory_saved_view_y);
    ADDV(inventory_action_menu_strings); ADDV(inventory_mouse_mode); ADDV(inventory_item_action_count);
    ADDV(inventory_scrollbar_bm); ADDV(inventory_scrollbar_bm_w); ADDV(inventory_scrollbar_bm_h);
    ADDV(inventory_selected_row); ADDV(inventory_repeat_timer); ADDV(inventory_drag_start_thumb_y);
    ADDV(inventory_item_action_enabled); ADDV(inventory_scrollbar_visible); ADDV(inventory_paused_game);
    ADDV(inventory_scrollbar_x); ADDV(inventory_scrollbar_y); ADDV(inventory_open_mode); ADDV(inventory_buttons);
    ADDV(inventory_button_defs);
    ADDV(item_info_popup_buttons); ADDV(item_info_popup_button_defs); ADDV(item_info_popup_visible);
    ADDV(item_info_popup_drag_start_thumb); ADDV(item_info_popup_line_count); ADDV(item_info_popup_scrollbar_x);
    ADDV(item_info_popup_scrollbar_y); ADDV(item_info_popup_drag_start_y); ADDV(item_info_popup_mouse_mode);
    ADDV(item_info_popup_item); ADDV(item_info_popup_source); ADDV(item_info_popup_text);
    ADDV(item_info_popup_pressed_button); ADDV(item_info_popup_repeat_timer); ADDV(item_info_popup_saved_view_x);
    ADDV(item_info_popup_saved_view_y); ADDV(item_info_popup_scrollbar_bm_w); ADDV(item_info_popup_scrollbar_bm_h);
    ADDV(item_info_popup_scrollbar_bm); ADDV(item_info_popup_scrollbar_w); ADDV(item_info_popup_scrollbar_h);
    ADDV(item_info_popup_scrollbar_visible); ADDV(item_info_popup_scroll_pos);
    addr(party_inventory, sizeof(party_inventory_entry) * 64);
    ADDV(party_inventory_count); ADDV(party_gold); ADDV(game_flags);
    addr(chars_mem, sizeof chars_mem);
    addr(items, sizeof items);
    ADDV(gr_screen.offset_x); ADDV(gr_screen.offset_y);
    ADDV(ui_pick_screen_override_on); ADDV(ui_pick_world_override_on); ADDV(ui_pick_override_x); ADDV(ui_pick_override_y);
    ADDV(ui_pick_world_override_pos); ADDV(ui_pending_use_skill); ADDV(ui_using_list_item); ADDV(ui_using_list_item_entry);
    ADDV(ui_using_equipped_item); ADDV(ui_using_equipped_slot); ADDV(hud_target_mode);
    ADDV(status_character); ADDV(cur_character);
}
static void world_get(unsigned char *w)
{
    for (int i = 0; i < nranges; i++) { memcpy(w, ranges[i].p, ranges[i].n); w += ranges[i].n; }
}
static void world_set(const unsigned char *w)
{
    for (int i = 0; i < nranges; i++) { memcpy(ranges[i].p, w, ranges[i].n); w += ranges[i].n; }
}

static ui_button_def original_defs[45], original_pdefs[7];

static uint64_t rng;
static uint64_t rnd() { rng = mix(rng + 0x9e3779b97f4a7c15ull); return rng; }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }

static const char *const bnames[] = { "", "Inv-Bkgrnd", "Icon-ArrwUPHilite", "x", "LongNameWithoutAnyDot_0123456789ab" };
static const char *const tnames[] = { "Nodachi", "Bone Jerkin", "Thief's Torque", "Short Sword", "Warding Necklace",
                                      "Red Dragon Scale", "Leather Gauntlets", "Healing Draught", "Swordsman's Torque",
                                      "Nodach", "Necklace of Anshu", "" };
static const int keys[] = { 0, 0, 0, 0, KEY_ESC, KEY_ESC, KEY_I, KEY_Q, KEY_R, KEY_B, 0x02, 0x11, 0x3b, 0xd1 };

static bool needs_charges(int f)
{
    return f == RS_INV_INVENTORY_USE_SELECTED_ITEM || f == RS_INV_INVENTORY_POPUP_RESULT || f == RS_INV_INVENTORY_FRAME;
}

static void random_world(int f)
{
    memcpy(inventory_button_defs, original_defs, sizeof original_defs);
    memcpy(item_info_popup_button_defs, original_pdefs, sizeof original_pdefs);
    resolution_index = rndi(3);
    ui_hires = rndi(2);
    path_interface = rndi(40);
    cur_level_index = rndi(8) == 0 ? 4 : rndi(8) == 0 ? 0x18 : rndi(60);
    game_flags = (int)(rnd() & 0x800f);
    party_gold = rndi(4) == 0 ? -rndi(1000) : rndi(100000000);
    reported_frametime = (float)rndi(100) / 1000.0f;
    *(int *)&num_item_types = NTYPES - rndi(4);
    uint32_t m = (uint32_t)rnd(); memcpy(&gr_bitmap_wrap_mode, &m, 4);
    m = (uint32_t)rnd(); memcpy(&gr_string_mode, &m, 4);
    m = (uint32_t)rnd(); memcpy(&gr_rect_mode, &m, 4);
    gr_screen.offset_x = rndi(200) - 100;
    gr_screen.offset_y = rndi(200) - 100;

    // Item types: 0..15 with a charge effect, 16..23 without.
    for (int t = 0; t < NTYPES; t++) {
        ItemType *it = &item_types[t];
        strcpy(type_names[t], tnames[rndi(12)]);
        it->name = type_names[t];
        it->kind = rndi(4) - (rndi(10) == 0);
        it->mesh = rndi(4) ? (vim *)(uintptr_t)(0x9000 + t) : NULL;
        it->slot = rndi(12) - 1;
        charges[t].spell = rndi(NSPELLS);
        charges[t].self_only = (unsigned char)(rndi(3) == 0);
        it->charge_effect = t < NCHARGED ? &charges[t] : NULL;
    }
    for (int s = 0; s < NSPELLS; s++) {
        spells[s].flags = (unsigned)rnd() & 0x1f;
        spells[s].target_radius = rndi(3) == 0 ? 0.0f : (float)rndi(1000) / 10.0f;
    }
    for (int i = 0; i < NITEMS; i++)
        items[i].type = &item_types[needs_charges(f) ? rndi(NCHARGED) : rndi(NTYPES)];

    // Characters, their infos and instances; the living list through them.
    for (int c = 0; c < NCHARS; c++) {
        Character *ch = chr(c);
        memset(chars_mem[c], 0, sizeof chars_mem[c]);
        ch->type = rndi(3) ? 7 : rndi(10);
        ch->flags = (unsigned)rnd() & 0x1ff;
        ch->handle = 100 + c;
        ch->info = (char_info *)infos_mem[c];
        ch->instance = (character_instance *)inst_mem[c];
        ch->prop_tag = rndi(3) ? rndi(5) : 0;
        ch->default_prop_tag = rndi(10);
        ch->pos.x = (float)rndi(100); ch->pos.y = (float)rndi(100); ch->pos.z = (float)rndi(100);
        for (int e = 0; e < 9; e++)
            ch->equipment[e] = rndi(3) ? &items[rndi(NITEMS)] : NULL;
        char_info *in = (char_info *)infos_mem[c];
        snprintf(info_names[c], sizeof info_names[c], "Char%d", rndi(10));
        in->name = info_names[c];
        in->species = rndi(6) - 1;
        in->flags = (unsigned)rnd() & 0x30000;
        for (int k = 0; k < 16; k++)
            in->_unk168[k] = (short)(rndi(40) - 5);
    }
    Character *head = &living_list;
    Character *prev = head;
    int nlive = rndi(NCHARS + 1);
    for (int c = 0; c < nlive; c++) { prev->live_next = chr(c); prev = chr(c); }
    prev->live_next = head;
    status_character = rndi(8) == 0 ? NULL : chr(rndi(NCHARS));
    cur_character = chr(rndi(NCHARS));
    summon_player = rndi(3) == 0 ? (Player *)players_mem[0] : NULL;

    // The party list.
    Player *ph = &party_list;
    Player *pp = ph;
    int np = rndi(NPLAYERS + 1);
    for (int i = 0; i < np; i++) { ply(i)->handle = 100 + rndi(6); pp->next = ply(i); pp = ply(i); }
    pp->next = ph;

    // The party inventory.
    party_inventory_count = rndi(40);
    for (int i = 0; i < 64; i++) {
        party_inventory[i].count = rndi(4);
        party_inventory[i].item = &items[rndi(NITEMS)];
    }
    for (int i = 0; i < 9; i++)
        ((int *)equip_page_slots)[i] = rndi(20) - 1;

    // The units' state.
    inventory_open_mode = rndi(4) == 0;
    inventory_row_count = inventory_open_mode ? rndi(party_inventory_count + 1) : party_inventory_count;
    if (rndi(10) == 0)
        inventory_row_count = rndi(60) - 5;    // inconsistent counts for the functions that only compute with it
    int page = 17;
    int rows = inventory_row_count < page ? inventory_row_count : page;
    if (rows < 0) rows = 0;
    int maxscroll = inventory_row_count - rows;
    inventory_scroll_pos = maxscroll > 0 ? rndi(maxscroll + 1) : 0;
    if (rndi(10) == 0)
        inventory_scroll_pos = rndi(60) - 5;
    inventory_selected_row = rows > 0 && rndi(4) ? rndi(rows) : -1;
    // -1..43: update_buttons reads record pressed + 1, and 44 (ClosePress, never pressable in the game) would read past the
    // array into memory the world does not restore.
    inventory_pressed_button = rndi(45) - 1;
    inventory_mouse_mode = rndi(7) - (rndi(10) == 0);
    inventory_paused_game = rndi(8);
    inventory_selection_is_list_row = rndi(2);
    inventory_item_action_count = rndi(6);
    for (int k = 0; k < 5; k++) {
        inventory_item_actions[k] = rndi(5);
        inventory_item_action_enabled[k] = rndi(2);
        inventory_action_menu_strings[k] = strings[rndi(1000)];
    }
    inventory_scrollbar_visible = rndi(2);
    inventory_scrollbar_bm = rndi(2801) - 1;
    inventory_scrollbar_bm_w = rndi(40);
    inventory_scrollbar_bm_h = rndi(40) + 1;   // the tile loop divides by it (0: a divide fault in both)
    inventory_scrollbar_x = rndi(1100); inventory_scrollbar_y = rndi(800);
    inventory_scrollbar_w = rndi(40); inventory_scrollbar_h = rndi(300);
    inventory_drag_start_mouse_y = rndi(800); inventory_drag_start_thumb_y = rndi(800);
    inventory_saved_view_x = rndi(100); inventory_saved_view_y = rndi(100);
    for (int i = 0; i < 45; i++) {
        ui_button_def *d = &inventory_button_defs[i];
        if (rndi(8) == 0) { memset(d->name, 0, sizeof d->name); strncpy(d->name, bnames[rndi(5)], sizeof d->name - 1); }
        if (rndi(10) == 0) d->flags = rndi(32);
        if (rndi(8) == 0) for (int r = 0; r < 3; r++) { d->pos[r][0] = rndi(1200) - 100; d->pos[r][1] = rndi(900) - 100; }
        ui_button_state *b = &inventory_buttons[i];
        b->flags = rndi(8);
        b->bitmap = rndi(2801) - 1;
        b->x = rndi(1100) - 50; b->y = rndi(800) - 50; b->w = rndi(300); b->h = rndi(200);
    }
    // Hot spots of empty slots are disabled (inventory_update_equip_slots keeps that true in the game).
    if (status_character)
        for (int i = 18; i <= 27; i++) {
            static const int slot_of[10] = { 7, 8, 4, 1, 2, 0, 5, 6, 3, 7 };
            if (!status_character->equipment[slot_of[i - 18]])
                inventory_buttons[i].flags |= 4;
        }
    for (int i = 0; i < 7; i++) {
        ui_button_def *d = &item_info_popup_button_defs[i];
        if (rndi(8) == 0) { memset(d->name, 0, sizeof d->name); strncpy(d->name, bnames[rndi(5)], sizeof d->name - 1); }
        if (rndi(10) == 0) d->flags = rndi(8);
        ui_button_state *b = &item_info_popup_buttons[i];
        b->flags = rndi(8);
        b->bitmap = rndi(2801) - 1;
        b->x = rndi(1100) - 50; b->y = rndi(800) - 50; b->w = rndi(300); b->h = rndi(200);
    }
    item_info_popup_visible = rndi(3) != 0;
    item_info_popup_line_count = rndi(40) - (rndi(10) == 0 ? 5 : 0);
    item_info_popup_scroll_pos = rndi(40) - (rndi(10) == 0 ? 3 : 0);
    item_info_popup_mouse_mode = rndi(4);
    item_info_popup_pressed_button = rndi(9) - 1;
    item_info_popup_item = &items[rndi(NITEMS)];
    item_info_popup_source = rndi(4);
    item_info_popup_text = ring_texts[rndi(6)];
    item_info_popup_scrollbar_visible = rndi(2);
    item_info_popup_scrollbar_bm = rndi(2801) - 1;
    item_info_popup_scrollbar_bm_w = rndi(40);
    item_info_popup_scrollbar_bm_h = rndi(40) + 1;
    item_info_popup_scrollbar_x = rndi(1100); item_info_popup_scrollbar_y = rndi(800);
    item_info_popup_scrollbar_w = rndi(40); item_info_popup_scrollbar_h = rndi(300);
    item_info_popup_drag_start_thumb = rndi(800); item_info_popup_drag_start_y = rndi(800);
    item_info_popup_saved_view_x = rndi(100); item_info_popup_saved_view_y = rndi(100);

    // The mouse: over a button, the thumb, a list row, or anywhere.
    int where = rndi(5);
    if (where == 0) {
        ui_button_state *b = &inventory_buttons[rndi(45)];
        game_mouse_x = b->x + rndi(b->w + 1); game_mouse_y = b->y + rndi(b->h + 1);
    } else if (where == 1) {
        ui_button_state *b = &item_info_popup_buttons[rndi(7)];
        game_mouse_x = b->x + rndi(b->w + 1); game_mouse_y = b->y + rndi(b->h + 1);
    } else if (where == 2) {
        static const int lp[3][2] = { { 342, 85 }, { 428, 103 }, { 547, 136 } };
        game_mouse_x = lp[resolution_index][0] + rndi(300); game_mouse_y = lp[resolution_index][1] + rndi(400);
    } else {
        game_mouse_x = rndi(1100) - 50; game_mouse_y = rndi(800) - 50;
    }
    for (int i = 0; i < 3; i++) test_pos[i] = (float)(rndi(200) - 100) / 7.0f;
    for (int i = 0; i < 9; i++) test_orient[i] = (float)(rndi(200) - 100) / 9.0f;
    // The action strings (692-696) may be NULL: localize_string_or_invalid answers "INVALID". The others stay set
    // (hover_tooltips strcpy's 640-644; the message boxes only pass theirs on).
    for (int k = 692; k <= 696; k++)
        localize_strings[k] = rndi(10) ? strings[k] : NULL;
}

// One side of a call: returns the function's result (0 for void; a pointer as a number).
static long long run(int f, bool rust, int a, int b)
{
    party_inventory_entry *e = &party_inventory[b & 63];
    item_info *it = &items[b % NITEMS];
#define V(id, name, rsname, ...) case id: rust ? rs_inventory_##rsname(__VA_ARGS__) : cpp_##name(__VA_ARGS__); return 0;
#define R(id, name, rsname, ...) case id: return (long long)(rust ? rs_inventory_##rsname(__VA_ARGS__) : cpp_##name(__VA_ARGS__));
#define I(N, n) V(RS_INV_INVENTORY_##N, inventory_##n, n)
    switch (f) {
    V(RS_INV_INV_CAMERAS_PARSE_TABLE, inv_cameras_parse_table, inv_cameras_parse_table)
    V(RS_INV_INVENTORY_LOAD_BITMAPS, inventory_load_bitmaps, load_bitmaps)
    V(RS_INV_INVENTORY_INIT, inventory_init, init, a != 0)
    V(RS_INV_INVENTORY_PAGE_IN_EQUIPPED, inventory_page_in_equipped, page_in_equipped)
    V(RS_INV_INVENTORY_UPDATE_SPECIES_TAB, inventory_update_species_tab, update_species_tab)
    V(RS_INV_INVENTORY_UPDATE_CATEGORY_BUTTONS, inventory_update_category_buttons, update_category_buttons)
    R(RS_INV_INVENTORY_CATEGORY_FIRST_INDEX, inventory_category_first_index, category_first_index, a)
    V(RS_INV_INVENTORY_UPDATE_SCROLLBAR, inventory_update_scrollbar, update_scrollbar)
    V(RS_INV_INVENTORY_UPDATE_TRADE_BUTTONS, inventory_update_trade_buttons, update_trade_buttons)
    V(RS_INV_INVENTORY_UPDATE_EQUIP_SLOTS, inventory_update_equip_slots, update_equip_slots)
    V(RS_INV_INVENTORY_COUNT_ROWS, inventory_count_rows, count_rows)
    V(RS_INV_INVENTORY_LEAVE, inventory_leave, leave)
    R(RS_INV_INVENTORY_MOUSE_IN_PANEL, inventory_mouse_in_panel, mouse_in_panel, a, b)
    R(RS_INV_INVENTORY_FRAME, inventory_frame, frame, a)
    R(RS_INV_INVENTORY_HANDLE_CLICK, inventory_handle_click, handle_click, a)
    R(RS_INV_INVENTORY_GET_LIST_ITEM, inventory_get_list_item, get_list_item, a)
    R(RS_INV_INVENTORY_EQUIP_INDEX_FOR_BUTTON, inventory_equip_index_for_button, equip_index_for_button, a)
    V(RS_INV_INVENTORY_UPDATE_ITEM_BUTTONS, inventory_update_item_buttons, update_item_buttons, it, (a & 1) != 0)
    R(RS_INV_INVENTORY_CAN_IDENTIFY, inventory_can_identify, can_identify)
    V(RS_INV_INVENTORY_HOVER_TOOLTIPS, inventory_hover_tooltips, hover_tooltips, a)
    I(SHOW_ITEM_INFO, show_item_info) I(PAGE_UP, page_up) I(PAGE_DOWN, page_down)
    V(RS_INV_INVENTORY_BUTTON_ACTION, inventory_button_action, button_action, a)
    I(GOTO_OTHER_SCREEN, goto_other_screen) I(GOTO_STATUS, goto_status) I(PREV_MEMBER, prev_member) I(NEXT_MEMBER, next_member) I(SCROLL_UP, scroll_up) I(SCROLL_DOWN, scroll_down)
    I(GOTO_CATEGORY0, goto_category0) I(GOTO_CATEGORY1, goto_category1) I(GOTO_CATEGORY2, goto_category2) I(GOTO_CATEGORY3, goto_category3) I(GOTO_CATEGORY4, goto_category4)
    V(RS_INV_INTERFACE_CLOSE_SCREEN, interface_close_screen, interface_close_screen)
    I(UPDATE_BUTTONS, update_buttons) I(DRAG_SCROLLBAR, drag_scrollbar)
    R(RS_INV_INVENTORY_POPUP_RESULT, inventory_popup_result, popup_result, a)
    I(USE_SELECTED_ITEM, use_selected_item)
    V(RS_INV_INVENTORY_USE_LIST_ITEM_BEGIN, inventory_use_list_item_begin, use_list_item_begin, e)
    V(RS_INV_INVENTORY_USE_EQUIPPED_ITEM_BEGIN, inventory_use_equipped_item_begin, use_equipped_item_begin, a)
    I(IDENTIFY_ITEM, identify_item) I(CONFIRM_DESTROY, confirm_destroy)
    V(RS_INV_INVENTORY_CONFIRM_DESTROY_CB, inventory_confirm_destroy_cb, confirm_destroy_cb, a)
    I(DESTROY_SELECTED_ITEM, destroy_selected_item) I(DRAG_TO_EQUIP, drag_to_equip)
    V(RS_INV_INVENTORY_EQUIP_ITEM, inventory_equip_item, equip_item, a, e)
    I(DRAG_FROM_EQUIP, drag_from_equip)
    V(RS_INV_INVENTORY_UNEQUIP_ITEM, inventory_unequip_item, unequip_item, a)
    I(SWAP_RINGS, swap_rings) I(DRAW, draw) I(DRAW_LIST_ROWS, draw_list_rows)
    V(RS_INV_INVENTORY_SET_ROW_COLOR, inventory_set_row_color, set_row_color, a)
    I(DRAW_SCROLLBAR, draw_scrollbar) I(DRAW_ITEM_MODEL, draw_item_model)
    V(RS_INV_UI_RENDER_ITEM_MESH, ui_render_item_mesh, ui_render_item_mesh, (void *)(uintptr_t)(0x9000 + a), (vector3 *)test_pos, (matrix3 *)test_orient)
    V(RS_INV_INVENTORY_ITEM_VIEW_OFFSET, inventory_item_view_offset, item_view_offset, it->type)
    V(RS_INV_INVENTORY_MODEL_VIEW_BEGIN, inventory_model_view_begin, model_view_begin, a)
    I(MODEL_VIEW_END, model_view_end) I(DRAW_CHARACTER, draw_character)
    V(RS_INV_INVENTORY_RENDER_CHARACTER, inventory_render_character, render_character, chr(b % NCHARS), (vector3 *)test_pos, (matrix3 *)test_orient)
    I(DRAW_DRAG_ITEM, draw_drag_item)
    V(RS_INV_INVENTORY_DRAW_ITEM_PREVIEW, inventory_draw_item_preview, draw_item_preview, it)
    V(RS_INV_INVENTORY_PREVIEW_VIEW_BEGIN, inventory_preview_view_begin, preview_view_begin, a)
    I(DRAW_EQUIPPED_HOVER, draw_equipped_hover) I(REFRESH_FOR_CHARACTER, refresh_for_character)
    V(RS_INV_WORLD_USE_ITEM_ON_OBJECT, world_use_item_on_object, world_use_item_on_object, e, chr(b % NCHARS))
    V(RS_INV_WORLD_USE_EQUIPPED_ITEM_ON_OBJECT, world_use_equipped_item_on_object, world_use_equipped_item_on_object, a, chr(b % NCHARS))
    V(RS_INV_WORLD_USE_ITEM_AT_POINT, world_use_item_at_point, world_use_item_at_point, e, (void *)test_pos, a)
    V(RS_INV_ITEM_INFO_POPUP_LOAD_BITMAPS, item_info_popup_load_bitmaps, item_info_popup_load_bitmaps)
    V(RS_INV_ITEM_INFO_POPUP_OPEN_ITEM, item_info_popup_open_item, item_info_popup_open_item, (a & 7) ? it : (item_info *)NULL)
    V(RS_INV_ITEM_INFO_POPUP_SETUP, item_info_popup_setup, item_info_popup_setup)
    V(RS_INV_ITEM_INFO_POPUP_UPDATE_SCROLLBAR, item_info_popup_update_scrollbar, item_info_popup_update_scrollbar)
    V(RS_INV_ITEM_INFO_POPUP_OPEN_TYPE, item_info_popup_open_type, item_info_popup_open_type, a)
    R(RS_INV_ITEM_INFO_POPUP_FRAME, item_info_popup_frame, item_info_popup_frame, a)
    R(RS_INV_ITEM_INFO_POPUP_HANDLE_CLICK, item_info_popup_handle_click, item_info_popup_handle_click, a)
    V(RS_INV_ITEM_INFO_POPUP_PAGE_UP, item_info_popup_page_up, item_info_popup_page_up)
    V(RS_INV_ITEM_INFO_POPUP_PAGE_DOWN, item_info_popup_page_down, item_info_popup_page_down)
    V(RS_INV_ITEM_INFO_POPUP_CLOSE, item_info_popup_close, item_info_popup_close)
    V(RS_INV_ITEM_INFO_POPUP_BUTTON_ACTION, item_info_popup_button_action, item_info_popup_button_action, a)
    V(RS_INV_ITEM_INFO_POPUP_SCROLL_UP, item_info_popup_scroll_up, item_info_popup_scroll_up)
    V(RS_INV_ITEM_INFO_POPUP_SCROLL_DOWN, item_info_popup_scroll_down, item_info_popup_scroll_down)
    V(RS_INV_ITEM_INFO_POPUP_UPDATE_BUTTONS, item_info_popup_update_buttons, item_info_popup_update_buttons)
    V(RS_INV_ITEM_INFO_POPUP_DRAG_SCROLLBAR, item_info_popup_drag_scrollbar, item_info_popup_drag_scrollbar)
    V(RS_INV_ITEM_INFO_POPUP_RENDER, item_info_popup_render, item_info_popup_render)
    V(RS_INV_ITEM_INFO_POPUP_DRAW_TITLE, item_info_popup_draw_title, item_info_popup_draw_title)
    V(RS_INV_ITEM_INFO_POPUP_DRAW_TEXT, item_info_popup_draw_text, item_info_popup_draw_text)
    V(RS_INV_ITEM_INFO_POPUP_DRAW_SCROLLBAR, item_info_popup_draw_scrollbar, item_info_popup_draw_scrollbar)
    V(RS_INV_ITEM_INFO_POPUP_DRAW_MODEL, item_info_popup_draw_model, item_info_popup_draw_model)
    V(RS_INV_ITEM_INFO_POPUP_VIEW_BEGIN, item_info_popup_view_begin, item_info_popup_view_begin)
    V(RS_INV_ITEM_INFO_POPUP_VIEW_END, item_info_popup_view_end, item_info_popup_view_end)
    R(RS_INV_ITEM_INFO_POPUP_IS_ACTIVE, item_info_popup_is_active, item_info_popup_is_active)
    }
#undef V
#undef R
#undef I
    return 0;
}

// The case's arguments and the world constraints a function needs to run (both sides) without a NULL dereference the
// game cannot reach: a valid selected row, a set character, a pressed button in range.
static int pick_a(int f)
{
    switch (f) {
    case RS_INV_INVENTORY_FRAME: case RS_INV_INVENTORY_HANDLE_CLICK: case RS_INV_INVENTORY_POPUP_RESULT:
    case RS_INV_ITEM_INFO_POPUP_FRAME: case RS_INV_ITEM_INFO_POPUP_HANDLE_CLICK:
        return keys[rndi((int)(sizeof keys / sizeof keys[0]))];
    case RS_INV_INVENTORY_BUTTON_ACTION: return rndi(48) - 1;
    case RS_INV_ITEM_INFO_POPUP_BUTTON_ACTION: return rndi(9) - 1;
    case RS_INV_INVENTORY_HOVER_TOOLTIPS: return rndi(45);
    case RS_INV_INVENTORY_CATEGORY_FIRST_INDEX: return rndi(8) - 1;
    case RS_INV_INVENTORY_GET_LIST_ITEM: return rndi(50) - 4;
    case RS_INV_INVENTORY_EQUIP_INDEX_FOR_BUTTON: return rndi(32);
    case RS_INV_INVENTORY_USE_EQUIPPED_ITEM_BEGIN: case RS_INV_INVENTORY_UNEQUIP_ITEM:
    case RS_INV_INVENTORY_MODEL_VIEW_BEGIN: case RS_INV_WORLD_USE_EQUIPPED_ITEM_ON_OBJECT:
        return rndi(9);
    case RS_INV_INVENTORY_EQUIP_ITEM: return rndi(10) - 1;
    case RS_INV_INVENTORY_PREVIEW_VIEW_BEGIN: return rndi(12) - 1;
    case RS_INV_INVENTORY_CONFIRM_DESTROY_CB: return rndi(4) - 1;
    case RS_INV_ITEM_INFO_POPUP_OPEN_TYPE: return rndi(NTYPES + 4) - 2;
    case RS_INV_INVENTORY_INIT: return rndi(2);
    }
    return rndi(1000);
}
static bool fix_world(int f, int a)
{
    bool needs_char = !(f == RS_INV_INVENTORY_INIT || f == RS_INV_INVENTORY_PAGE_IN_EQUIPPED || f == RS_INV_INVENTORY_UPDATE_SPECIES_TAB
                        || f == RS_INV_INVENTORY_UPDATE_EQUIP_SLOTS || f == RS_INV_INVENTORY_CAN_IDENTIFY);
    // (show_item_info reads the hot spot's slot of status_character without a test: it needs one too.)
    if (needs_char && !status_character)
        status_character = chr(rndi(NCHARS));
    if (status_character)
        for (int i = 18; i <= 27; i++) {
            static const int slot_of[10] = { 7, 8, 4, 1, 2, 0, 5, 6, 3, 7 };
            if (!status_character->equipment[slot_of[i - 18]])
                inventory_buttons[i].flags |= 4;
        }
    // A valid list row where the function reads it without a test.
    int rows = inventory_row_count < 17 ? inventory_row_count : 17;
    bool row_needed = f == RS_INV_INVENTORY_DRAG_TO_EQUIP || f == RS_INV_INVENTORY_SET_ROW_COLOR
                      || (f == RS_INV_INVENTORY_FRAME && inventory_mouse_mode == 4);
    bool lists = f == RS_INV_INVENTORY_DRAW || f == RS_INV_INVENTORY_DRAW_LIST_ROWS || f == RS_INV_INVENTORY_HANDLE_CLICK
                 || f == RS_INV_INVENTORY_FRAME || row_needed || f == RS_INV_INVENTORY_SET_ROW_COLOR;
    if (lists) {
        // The visible rows must exist: a consistent count and scroll position.
        inventory_open_mode = false;
        inventory_row_count = party_inventory_count;
        rows = inventory_row_count < 17 ? inventory_row_count : 17;
        int maxscroll = inventory_row_count - rows;
        if (inventory_scroll_pos < 0 || inventory_scroll_pos > maxscroll)
            inventory_scroll_pos = maxscroll > 0 ? rndi(maxscroll + 1) : 0;
    }
    if (row_needed) {
        if (rows <= 0)
            return false;
        if (inventory_selected_row < 0 || inventory_selected_row >= rows)
            inventory_selected_row = rndi(rows);
    }
    if (f == RS_INV_INVENTORY_SET_ROW_COLOR && (a < 0 || a >= rows))
        return false;
    // drag_from_equip writes the pressed record without a range test (the game sets it to a hot spot first).
    if (f == RS_INV_INVENTORY_DRAG_FROM_EQUIP || (f == RS_INV_INVENTORY_FRAME && inventory_mouse_mode == 5))
        inventory_pressed_button = 18 + rndi(10);
    // use_selected_item reads the pressed slot's item (the popup offers Use only for an item with a charge effect).
    if (f == RS_INV_INVENTORY_USE_SELECTED_ITEM || f == RS_INV_INVENTORY_POPUP_RESULT || f == RS_INV_INVENTORY_FRAME) {
        static const int slot_of[10] = { 7, 8, 4, 1, 2, 0, 5, 6, 3, 7 };
        if (inventory_pressed_button >= 18 && inventory_pressed_button <= 27
            && !status_character->equipment[slot_of[inventory_pressed_button - 18]])
            status_character->equipment[slot_of[inventory_pressed_button - 18]] = &items[rndi(NITEMS)];
    }
    if (f == RS_INV_INVENTORY_USE_EQUIPPED_ITEM_BEGIN && !status_character->equipment[a])
        status_character->equipment[a] = &items[rndi(NITEMS)];
    return true;
}

static const char *const fn_names[RS_INV_COUNT] = {
#include "names.inc"
};

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    bool trace = getenv("INVENTORY_DIFFTEST_TRACE") != NULL;   // each case on stderr before it runs (finds a crash)
    memcpy(original_defs, inventory_button_defs, sizeof original_defs);
    memcpy(original_pdefs, item_info_popup_button_defs, sizeof original_pdefs);
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "str%d", i);
        localize_strings[i] = strings[i];
    }
    for (int i = 0; i < 6; i++) {
        int n = i * 7;
        char *p = ring_texts[i];
        for (int k = 0; k < n && p < ring_texts[i] + 190; k++) { *p++ = 'a' + (k % 26); if (k % 3 == 2) *p++ = '\n'; }
        *p = 0;
    }
    static const char *const sfx[2] = { "640.tga", "1024.tga" };
    memcpy((void *)ui_bitmap_suffix_tga, sfx, sizeof sfx);
    world_ranges();
    unsigned char *w0 = (unsigned char *)malloc(world_size), *wc = (unsigned char *)malloc(world_size),
                  *wr = (unsigned char *)malloc(world_size);

    static log_t log_c, log_r;
    long calls[RS_INV_COUNT] = { 0 }, diffs[RS_INV_COUNT] = { 0 };
    long total = 0;
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    for (long c = 0; c < cases; c++) {
        int f = (int)(c % RS_INV_COUNT);
        random_world(f);
        int a = pick_a(f), b = rndi(1000);
        if (f == RS_INV_INVENTORY_SET_ROW_COLOR)
            a = rndi(18) - (rndi(8) == 0);
        if (!fix_world(f, a))
            continue;
        world_get(w0);
        case_seed = rnd();
        if (trace)
            fprintf(stderr, "case %ld %s\n", c, fn_names[f]);

        cur_log = &log_c; log_c.n = 0; call_no = 0;
        long long vc = run(f, false, a, b);
        world_get(wc);

        world_set(w0);
        cur_log = &log_r; log_r.n = 0; call_no = 0;
        long long vr = run(f, true, a, b);
        world_get(wr);

        calls[f]++;
        bool wsame = !memcmp(wc, wr, world_size);
        bool same = vc == vr && log_c.n == log_r.n && !memcmp(log_c.v, log_r.v, sizeof(uint64_t) * log_c.n) && wsame;
        if (!same) {
            if (diffs[f] < 3) {
                int at = 0;
                while (at < log_c.n && at < log_r.n && log_c.v[at] == log_r.v[at]) at++;
                size_t wo = 0;
                while (wo < world_size && wc[wo] == wr[wo]) wo++;
                printf("  differs: %s case %ld (a %d b %d): result %lld / %lld, log %d / %d (first at %d: %llx / %llx), world %s",
                       fn_names[f], c, a, b, vc, vr, log_c.n, log_r.n, at,
                       at < log_c.n ? (unsigned long long)log_c.v[at] : 0ull, at < log_r.n ? (unsigned long long)log_r.v[at] : 0ull,
                       wsame ? "same\n" : "differs");
                if (!wsame) {
                    size_t o = 0;
                    int r = 0;
                    while (r < nranges && o + ranges[r].n <= wo) { o += ranges[r].n; r++; }
                    printf(" (range %d +%zu)\n", r, wo - o);
                }
            }
            diffs[f]++;
            total++;
        }
        world_set(w0);
    }
    printf("inventory difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < RS_INV_COUNT; f++)
        printf("  %-36s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("inventory difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
