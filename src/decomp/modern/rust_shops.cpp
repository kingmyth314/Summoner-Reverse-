// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module shops (the shop, screen 7,
// game/new_buysell.cpp; item mesh paging, game/item_paging.cpp) for tools/link-build.mjs --rust / --rust-check. Empty
// without RUST_SHOPS. Not original code. Notes: src/rust/notes/shops.md.
//
// The public names of the units' 50 functions are defined here (the units' own bodies are cpp_<name> under RUST_SHOPS,
// include/engine/rust/shops_rust.h). --rust: each forwards to the Rust export rs_shops_<name>. Check build
// (--rust-check), the outermost call only (the depth guard):
// - compared (snapshot of the shop's .bss without its camera table, party_gold, item_page_slots, ip_general_mempool
//   and the item_types mesh fields the call can write; Rust first, the snapshot written back, the C++, results, out
//   parameters and bytes compared; the game keeps the C++'s): buysell_update_button_states, buysell_get_list_item,
//   shop_find_item_type, buysell_set_category, buysell_update_category_buttons, buysell_category_first_index,
//   buysell_update_scrollbar, buysell_count_party_items, buysell_page_up / _down, buysell_scroll_up / _down, the five
//   buysell_goto_<category>, buysell_drag_scrollbar, shop_set_shopkeeper_from_char, ui_has_owner_character,
//   ui_return_true, item_page_in_stub, item_page_out_all, item_type_is_paged_in, item_paging_find_player_slot,
//   items_reset_paging (its own save of every item type's mesh pointer), and these when the call cannot act on the
//   world (load a file, play a sound, change the screen, open a popup, read the clock):
//     buysell_handle_click with no key it handles, no press or double click and no tooltip hover;
//     buysell_update_buttons when no release action is predicted and the repeat timer is not running with the button
//     held; buysell_frame when its branch is one of those (or the drag) and no item popup is open;
//     item_type_page_in and item_page_in when the type is already paged in (or the arguments are out of range).
//   The predictions use only the pure queries the functions call themselves (point_in_rect, mouse_was_pressed,
//   mouse_was_double_clicked, mouse_is_down, RealtimeTimer::valid, interface_input_ready, item_info_popup_is_active,
//   item_type_is_paged_in: none writes anything). Every other call of these is trace-only.
// - trace-only (they load files or bitmaps, pause the game, change screens, open popups or message boxes, play sounds,
//   buy or sell, or draw): bs_cameras_parse_table, buysell_load_bitmaps, buysell_init, buysell_leave,
//   buysell_category_tooltip, buysell_buy_item, buysell_sell_item, buysell_button_action, buysell_goto_status,
//   buysell_goto_inventory, buysell_show_item_info, buysell_draw, buysell_draw_item_list, buysell_draw_scrollbar,
//   buysell_draw_item_model, buysell_model_view_begin / _end, buysell_render_item_mesh, item_page_in_mesh.
// No function of the units draws a random number. item_page_out_all's "FULL PAGEOUT!" printf goes to stdout twice in
// a compared call. Differences go to experimental.log ("rust shops: <name> differs ..."), with counters every 5 s and
// at exit ([Debug] ExperimentalLog=1).
#ifdef RUST_SHOPS
#ifndef RUST_SHOPS_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/shops.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <stdio.h>
#include <string.h>
#include <new>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/localize/localize.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/skeleton.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_buysell.h"
#include "summoner/player/player.h"
#include "engine/gamesound/gamesound.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/item_paging.h"
#include "engine/characterinfo/characterinfo.h"
#include "levelscripts/level_scripts.h"
#include "engine/rust/shops_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "experimental/ui_shift.h"   // as new_buysell.cpp: gr_string is the widescreen wrapper ui_gr_string; keep it last

// The planted faults of the acceptance runs (shops.md): --define SHOPS_PLANT_STATE / SHOPS_PLANT_DRAW.
extern "C" {
#ifdef SHOPS_PLANT_STATE
const int shops_plant_state = 1;
#else
const int shops_plant_state = 0;
#endif
#ifdef SHOPS_PLANT_DRAW
const int shops_plant_draw = 1;
#else
const int shops_plant_draw = 0;
#endif
}

// The units' .bss (no header declares them).
extern ui_button_def buysell_button_defs[40];
extern ui_button_state buysell_buttons[40];
extern int buysell_scroll_pos, buysell_scrollbar_x, buysell_scrollbar_y, buysell_scrollbar_w, buysell_scrollbar_h;
extern int buysell_hover_row, buysell_row_count, buysell_list_count, buysell_mouse_mode, buysell_drag_start_thumb;
extern RealtimeTimer buysell_repeat_timer;
extern int buysell_mode, buysell_saved_view_x, buysell_saved_view_y, buysell_scrollbar_bm_w, buysell_scrollbar_bm_h;
extern int buysell_selected_item, buysell_paused_game, buysell_drag_start_y, buysell_scrollbar_bm, buysell_pressed_button;
extern shop_item *buysell_list_entries;
extern shopkeeper *buysell_shop;
extern bool buysell_scrollbar_visible;
extern Mempool ip_general_mempool[MAX_ITEM_PAGE_SLOTS];

static const char *const fn_names[RS_SHOPS_COUNT] = {
    "buysell_update_button_states", "buysell_get_list_item", "shop_find_item_type", "bs_cameras_parse_table",
    "buysell_load_bitmaps", "buysell_init", "buysell_set_category", "buysell_update_category_buttons",
    "buysell_category_first_index", "buysell_update_scrollbar", "buysell_count_party_items", "buysell_leave",
    "buysell_frame", "buysell_handle_click", "buysell_category_tooltip", "buysell_page_up", "buysell_page_down",
    "buysell_buy_item", "buysell_sell_item", "buysell_button_action", "buysell_goto_status", "buysell_goto_inventory",
    "buysell_scroll_up", "buysell_scroll_down", "buysell_goto_weapons", "buysell_goto_armor", "buysell_goto_magic_items",
    "buysell_goto_jewelry", "buysell_goto_misc", "buysell_show_item_info", "buysell_update_buttons",
    "buysell_drag_scrollbar", "buysell_draw", "buysell_draw_item_list", "buysell_draw_scrollbar",
    "buysell_draw_item_model", "buysell_model_view_begin", "buysell_model_view_end", "buysell_render_item_mesh",
    "shop_set_shopkeeper_from_char", "ui_has_owner_character", "ui_return_true", "item_page_in_stub",
    "item_page_in_mesh", "item_type_page_in", "items_reset_paging", "item_page_in", "item_page_out_all",
    "item_type_is_paged_in", "item_paging_find_player_slot",
};
// 1 = compared (some calls only for handle_click, update_buttons, frame, item_type_page_in, item_page_in: above).
static const unsigned char fn_checked[RS_SHOPS_COUNT] = {
    1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 1, 0, 1, 1, 0, 1, 1, 0, 0, 0,
    0, 0, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1,
    1, 1, 1, 0, 1, 1, 1, 1, 1, 1,
};
RG_COUNTERS(RS_SHOPS_COUNT);
RG_MODULE(M, "shops", RS_SHOPS_COUNT, fn_names, rs_shops_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_SHOPS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }

void rust_shops_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust shops: %s%s%s", check ? "check mode (--rust-check)" : "--rust", shops_plant_state ? ", planted state fault" : "",
                shops_plant_draw ? ", planted draw fault" : "");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_shops_level_loaded() {}

// ---- The shims (the Rust's calls out of the units) -------------------------------------------------------------------

static_assert(sizeof(gr::Mode) == 4, "rust_shops: gr::Mode is one dword");
static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m = gr_bitmap_wrap_mode;
    memcpy(&m, &bits, sizeof bits);
    return m;
}

extern "C" {
#ifndef RUST_SHOPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float shops_cb_ui_get_scale() { return ui_get_scale(); }
bool shops_cb_progress_update(int flags) { return progress_update(flags); }
int shops_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void shops_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
#endif
void shops_cb_new_icam_load(void *table, const char *name) { new_icam_load(table, name); }
#ifndef RUST_SHOPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void shops_cb_new_icam_get(void *table, const char *name, float *orient, float *pos)
{
    new_icam_get(table, name, (matrix *)orient, (vector3 *)pos);
}
bool shops_cb_game_is_paused() { return game_is_paused(); }
void shops_cb_game_pause(int a, int b) { game_pause(a, b); }
void shops_cb_game_unpause() { game_unpause(); }
#endif
void shops_cb_ui_screen_stop_player() { ui_screen_stop_player(); }
#ifndef RUST_SHOPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void shops_cb_interface_set_screen(int id, void *arg) { interface_set_screen(id, arg); }
void shops_cb_interface_close_screen() { interface_close_screen(); }
void shops_cb_statscreen_refresh_anim(void *c) { statscreen_refresh_anim((Character *)c); }
#endif
#ifndef RUST_SHOPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int shops_cb_char_type(void *c) { return ((Character *)c)->type; }
unsigned shops_cb_char_flags(void *c) { return ((Character *)c)->flags; }
void *shops_cb_char_live_next(void *c) { return ((Character *)c)->live_next; }
const char *shops_cb_char_name(void *c) { return ((Character *)c)->name; }
int shops_cb_char_species(void *c) { return ((Character *)c)->info->species; }
int shops_cb_char_handle(void *c) { return ((Character *)c)->handle; }
void *shops_cb_player_next(void *p) { return ((Player *)p)->next; }
int shops_cb_player_handle(void *p) { return ((Player *)p)->handle; }
#endif
#ifndef RUST_SHOPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
shopkeeper *shops_cb_level_shopkeeper_find(const char *name) { return level_shopkeeper_find(name); }
bool shops_cb_item_type_is_identified(ItemType *t) { return item_type_is_identified(t); }
bool shops_cb_item_type_is_stackable(ItemType *t) { return item_type_is_stackable(t); }
int shops_cb_item_type_shop_category(int t) { return item_type_shop_category(t); }
int shops_cb_shop_inventory_find_first_in_category(int cat, shop_item *list, int count)
{
    return shop_inventory_find_first_in_category(cat, list, count);
}
int shops_cb_party_inventory_find_type(ItemType *t) { return party_inventory_find_type(t); }
void shops_cb_party_inventory_add_type(int t, int count, int charges, int sort) { party_inventory_add_type(t, count, charges, sort); }
void shops_cb_party_inventory_remove(int slot, bool free_item, int sort) { party_inventory_remove(slot, free_item, sort); }
bool shops_cb_ui_message_box_is_active() { return ui_message_box_is_active(); }
void shops_cb_ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                                  void (*callback)(int), int flags)
{
    ui_message_box_show(title, text, x, y, num_buttons, buttons, callback, flags);
}
bool shops_cb_item_info_popup_is_active() { return item_info_popup_is_active(); }
int shops_cb_item_info_popup_frame(int key) { return item_info_popup_frame(key); }
void shops_cb_item_info_popup_render() { item_info_popup_render(); }
void shops_cb_item_info_popup_open_type(int t) { item_info_popup_open_type(t); }
bool shops_cb_point_in_rect(int px, int py, int x, int y, int w, int h) { return point_in_rect(px, py, x, y, w, h); }
bool shops_cb_interface_input_ready() { return interface_input_ready(); }
bool shops_cb_mouse_was_pressed(int button) { return mouse_was_pressed(button); }
bool shops_cb_mouse_was_double_clicked(int button) { return mouse_was_double_clicked(button); }
bool shops_cb_mouse_is_down(int button) { return mouse_is_down(button); }
void shops_cb_mouse_get_delta(int *dx, int *dy, int *dz) { mouse_get_delta(dx, dy, dz); }
int shops_cb_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    return game_play_sound(handle, volume, pan, unused, group);
}
int shops_cb_sound_play_2d(int sound, float volume) { return sound_play_2d(sound, volume); }
void shops_cb_ui_tooltip_set(int x, int y, int w, int h, const char *text) { ui_tooltip_set(x, y, w, h, text); }
void shops_cb_timer_invalidate(RealtimeTimer *t) { t->invalidate(); }
void shops_cb_timer_set_timeout(RealtimeTimer *t, int ms) { t->SetTimeout(ms); }
bool shops_cb_timer_valid(RealtimeTimer *t) { return t->valid(); }
bool shops_cb_timer_elapsed(RealtimeTimer *t) { return t->elapsed(); }
void shops_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void shops_cb_gr_set_color_ptr(void *c) { gr_set_color_ptr((Color *)c); }
void shops_cb_ui_bitmap_scaled(int bm, int x, int y, unsigned mode) { ui_bitmap_scaled(bm, x, y, mode_of(mode)); }
int shops_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
void shops_cb_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
#endif
// gr_string is ui_gr_string here (experimental/ui_shift.h, included last, as by new_buysell.cpp).
#ifndef RUST_SHOPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void shops_cb_gr_string(int x, int y, const char *s, int font, unsigned mode) { gr_string(x, y, s, font, mode_of(mode)); }
#endif
int shops_cb_sprintf_d(char *out, int v) { return sprintf(out, "%d", v); }
#ifndef RUST_SHOPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void shops_cb_item_get_display_name(char *buf, ItemType *t) { item_get_display_name(buf, t); }
bool shops_cb_character_meets_item_requirements(void *c, ItemType *t)
{
    return character_meets_item_requirements((Character *)c, t);
}
void shops_cb_ui_3d_begin(float *pos) { ui_3d_begin((vector3 *)pos); }
void shops_cb_ui_3d_end() { ui_3d_end(); }
#endif
void shops_cb_gr_offset_get(int *x, int *y)
{
    *x = gr_screen.offset_x;
    *y = gr_screen.offset_y;
}
void shops_cb_gr_offset_set(int x, int y)
{
    gr_screen.offset_x = x;
    gr_screen.offset_y = y;
}
#ifndef RUST_SHOPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void shops_cb_matrix_make_identity(float *m) { ((matrix *)m)->make_identity(); }
void shops_cb_gr_setup_3d(float *orient, float *pos, float fov, bool zbuffer, int a5)
{
    gr_setup_3d((matrix *)orient, (vector3 *)pos, fov, zbuffer, a5);
}
void shops_cb_ca_render_set_mesh(void *mesh) { ca_render_set_mesh(mesh); }
void shops_cb_ca_render_mesh(float *pos, float *orient, gr_light_desc *light) { ca_render_mesh((vector3 *)pos, (matrix *)orient, light); }
#endif
void shops_cb_light_desc_construct(void *light) { new (light) gr_light_desc(); }
#ifndef RUST_SHOPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *shops_cb_vim_load(const char *name, int arg) { return vim_load(name, arg); }
#endif
#ifndef RUST_SHOPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int shops_cb_vim_num_textures(vim *v) { return v->num_textures; }
int shops_cb_vim_texture(vim *v, int i) { return v->textures[i]; }
#endif
#ifndef RUST_SHOPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int shops_cb_vim_find_tag(vim *v, const char *name) { return vim_find_tag(v, name); }
void shops_cb_gr_page_in(int bm, int flags) { gr_page_in(bm, flags); }
void shops_cb_set_current_mempool(Mempool *pool) { set_current_mempool(pool); }
#endif
void shops_cb_printf(const char *s) { printf("%s", s); }
#ifndef RUST_SHOPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void shops_cb_debug_error(const char *file, int line, const char *msg) { DebugError(file, line, msg); }
#endif
}

// ---- The public names -----------------------------------------------------------------------------------------------

#ifndef RUST_SHOPS_CHECK

void buysell_update_button_states() { rs_shops_update_button_states(); }
shop_item *buysell_get_list_item(int row) { return rs_shops_get_list_item(row); }
int shop_find_item_type(ItemType *type) { return rs_shops_shop_find_item_type(type); }
void bs_cameras_parse_table() { rs_shops_bs_cameras_parse_table(); }
void buysell_load_bitmaps() { rs_shops_load_bitmaps(); }
void buysell_init() { rs_shops_init(); }
void buysell_set_category(int mode) { rs_shops_set_category(mode); }
void buysell_update_category_buttons() { rs_shops_update_category_buttons(); }
int buysell_category_first_index(int category) { return rs_shops_category_first_index(category); }
void buysell_update_scrollbar() { rs_shops_update_scrollbar(); }
void buysell_count_party_items() { rs_shops_count_party_items(); }
void buysell_leave() { rs_shops_leave(); }
int buysell_frame(int key) { return rs_shops_frame(key); }
int buysell_handle_click(int key) { return rs_shops_handle_click(key); }
void buysell_category_tooltip(int button) { rs_shops_category_tooltip(button); }
void buysell_page_up() { rs_shops_page_up(); }
void buysell_page_down() { rs_shops_page_down(); }
void buysell_buy_item(int row) { rs_shops_buy_item(row); }
void buysell_sell_item(int row) { rs_shops_sell_item(row); }
void buysell_button_action(int id) { rs_shops_button_action(id); }
void buysell_goto_status() { rs_shops_goto_status(); }
void buysell_goto_inventory() { rs_shops_goto_inventory(); }
void buysell_scroll_up() { rs_shops_scroll_up(); }
void buysell_scroll_down() { rs_shops_scroll_down(); }
void buysell_goto_weapons() { rs_shops_goto_weapons(); }
void buysell_goto_armor() { rs_shops_goto_armor(); }
void buysell_goto_magic_items() { rs_shops_goto_magic_items(); }
void buysell_goto_jewelry() { rs_shops_goto_jewelry(); }
void buysell_goto_misc() { rs_shops_goto_misc(); }
void buysell_show_item_info() { rs_shops_show_item_info(); }
void buysell_update_buttons() { rs_shops_update_buttons(); }
void buysell_drag_scrollbar() { rs_shops_drag_scrollbar(); }
void buysell_draw() { rs_shops_draw(); }
void buysell_draw_item_list() { rs_shops_draw_item_list(); }
void buysell_draw_scrollbar() { rs_shops_draw_scrollbar(); }
void buysell_draw_item_model() { rs_shops_draw_item_model(); }
void buysell_model_view_begin() { rs_shops_model_view_begin(); }
void buysell_model_view_end() { rs_shops_model_view_end(); }
void buysell_render_item_mesh(void *mesh, vector3 *pos, matrix3 *orient) { rs_shops_render_item_mesh(mesh, pos, orient); }
void shop_set_shopkeeper_from_char(void *character) { rs_shops_set_shopkeeper_from_char(character); }
bool ui_has_owner_character() { return rs_shops_has_owner_character(); }
bool ui_return_true(int x, int y) { return rs_shops_return_true(x, y); }
int item_page_in_stub(ItemType *type, item_page_slot *slot) { return rs_shops_item_page_in_stub(type, slot); }
int item_page_in_mesh(ItemType *type, item_page_slot *slot) { return rs_shops_item_page_in_mesh(type, slot); }
int item_type_page_in(int type) { return rs_shops_item_type_page_in(type); }
void items_reset_paging() { rs_shops_items_reset_paging(); }
int item_page_in(int type, int slot, int unused) { return rs_shops_item_page_in(type, slot, unused); }
void item_page_out_all(int slot) { rs_shops_item_page_out_all(slot); }
int item_type_is_paged_in(int type) { return rs_shops_item_type_is_paged_in(type); }
void item_paging_find_player_slot(Character *character, int *slot1, int *slot2) { rs_shops_find_player_slot(character, slot1, slot2); }

#else

static rg_snapshot snap;

// The state the compared calls can write: the shop's .bss (the camera table is left out: only bs_cameras_parse_table,
// trace-only, writes it), party_gold, the paging slots and pools; extra item_types mesh fields per call.
static void snap_begin()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, buysell_buttons);
    RG_SNAP_VAR(&snap, buysell_scroll_pos);
    RG_SNAP_VAR(&snap, buysell_scrollbar_x);
    RG_SNAP_VAR(&snap, buysell_scrollbar_y);
    RG_SNAP_VAR(&snap, buysell_scrollbar_w);
    RG_SNAP_VAR(&snap, buysell_scrollbar_h);
    RG_SNAP_VAR(&snap, buysell_hover_row);
    RG_SNAP_VAR(&snap, buysell_row_count);
    RG_SNAP_VAR(&snap, buysell_list_count);
    RG_SNAP_VAR(&snap, buysell_mouse_mode);
    RG_SNAP_VAR(&snap, buysell_drag_start_thumb);
    RG_SNAP_VAR(&snap, buysell_repeat_timer);
    RG_SNAP_VAR(&snap, buysell_mode);
    RG_SNAP_VAR(&snap, buysell_saved_view_x);
    RG_SNAP_VAR(&snap, buysell_saved_view_y);
    RG_SNAP_VAR(&snap, buysell_scrollbar_bm_w);
    RG_SNAP_VAR(&snap, buysell_scrollbar_bm_h);
    RG_SNAP_VAR(&snap, buysell_selected_item);
    RG_SNAP_VAR(&snap, buysell_paused_game);
    RG_SNAP_VAR(&snap, buysell_list_entries);
    RG_SNAP_VAR(&snap, buysell_drag_start_y);
    RG_SNAP_VAR(&snap, buysell_shop);
    RG_SNAP_VAR(&snap, buysell_scrollbar_bm);
    RG_SNAP_VAR(&snap, buysell_scrollbar_visible);
    RG_SNAP_VAR(&snap, buysell_pressed_button);
    RG_SNAP_VAR(&snap, party_gold);
    RG_SNAP_VAR(&snap, item_page_slots);
    RG_SNAP_VAR(&snap, ip_general_mempool);
}
static void snap_mesh(int type)
{
    if (type >= 0 && type < MAX_ITEM_TYPES)
        rg_snap_add(&snap, "item_types.mesh", &item_types[type].mesh, sizeof item_types[type].mesh);
}

static void finish(rg_check *k)
{
    rg_snap_compare(&snap, k, true);
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

// ---- The predictions (pure queries only) ----

// handle_click would act: a key it handles, a press or a double click (buttons, the thumb, rows: sounds, screens,
// paging, the timer), or a tooltip hover (interface_input_ready reads the clock).
static bool hc_would_act(int key)
{
    if (key == KEY_ESC || key == KEY_B || key == KEY_I || key == KEY_R || (key == KEY_Q && (game_flags & 1)))
        return true;
    if (mouse_was_pressed(0) || mouse_was_double_clicked(0))
        return true;
    for (int i = 0; i < 40; i++) {
        ui_button_state *b = &buysell_buttons[i];
        if ((buysell_button_defs[i].flags & 4) && point_in_rect(game_mouse_x, game_mouse_y, b->x, b->y, b->w, b->h))
            return true;
    }
    return false;
}
// update_buttons would act: a release over the (pressed + 1) record with the timer not running, or the button held
// with the timer running (elapsed() reads the clock: any held call with a valid timer counts).
static bool ub_would_act()
{
    int p = buysell_pressed_button;
    if (p < 0 || p >= 40)
        return false;
    ui_button_state *b = &buysell_buttons[p + 1];
    bool lit = (b->flags & 2) || point_in_rect(game_mouse_x, game_mouse_y, b->x, b->y, b->w, b->h);
    if (!mouse_is_down(0))
        return lit && !buysell_repeat_timer.valid();
    return buysell_repeat_timer.valid();
}
static bool frame_would_act(int key)
{
    if (ui_message_box_is_active())
        return false;
    if (item_info_popup_is_active())
        return true;
    if (buysell_mouse_mode == 0)
        return hc_would_act(key);
    if (buysell_mouse_mode == 1)
        return ub_would_act();
    return false;
}
// item_type_page_in / item_page_in would load a mesh (vim_load: a file read and a pool allocation).
static bool tpi_would_load(int type)
{
    return type >= 0 && type < num_item_types && !item_type_is_paged_in(type);
}
static bool pi_would_load(int type, int slot)
{
    if (slot == ITEM_PAGE_SLOT_TYPE)
        return tpi_would_load(type);
    if (slot < 0 || slot >= MAX_ITEM_PAGE_SLOTS || type < 0 || type >= num_item_types)
        return false;
    if (item_page_slots[slot].type == type)
        return false;
    return !item_type_is_paged_in(type);
}

#define TRACE_ONLY(id, call) RG_TRACE_ONLY(&M, id, call)

void bs_cameras_parse_table() { TRACE_ONLY(RS_SHOPS_BS_CAMERAS_PARSE_TABLE, cpp_bs_cameras_parse_table()); }
void buysell_load_bitmaps() { TRACE_ONLY(RS_SHOPS_LOAD_BITMAPS, cpp_buysell_load_bitmaps()); }
void buysell_init() { TRACE_ONLY(RS_SHOPS_INIT, cpp_buysell_init()); }
void buysell_leave() { TRACE_ONLY(RS_SHOPS_LEAVE, cpp_buysell_leave()); }
void buysell_category_tooltip(int button) { TRACE_ONLY(RS_SHOPS_CATEGORY_TOOLTIP, cpp_buysell_category_tooltip(button)); }
void buysell_buy_item(int row) { TRACE_ONLY(RS_SHOPS_BUY_ITEM, cpp_buysell_buy_item(row)); }
void buysell_sell_item(int row) { TRACE_ONLY(RS_SHOPS_SELL_ITEM, cpp_buysell_sell_item(row)); }
void buysell_button_action(int id) { TRACE_ONLY(RS_SHOPS_BUTTON_ACTION, cpp_buysell_button_action(id)); }
void buysell_goto_status() { TRACE_ONLY(RS_SHOPS_GOTO_STATUS, cpp_buysell_goto_status()); }
void buysell_goto_inventory() { TRACE_ONLY(RS_SHOPS_GOTO_INVENTORY, cpp_buysell_goto_inventory()); }
void buysell_show_item_info() { TRACE_ONLY(RS_SHOPS_SHOW_ITEM_INFO, cpp_buysell_show_item_info()); }
void buysell_draw() { TRACE_ONLY(RS_SHOPS_DRAW, cpp_buysell_draw()); }
void buysell_draw_item_list() { TRACE_ONLY(RS_SHOPS_DRAW_ITEM_LIST, cpp_buysell_draw_item_list()); }
void buysell_draw_scrollbar() { TRACE_ONLY(RS_SHOPS_DRAW_SCROLLBAR, cpp_buysell_draw_scrollbar()); }
void buysell_draw_item_model() { TRACE_ONLY(RS_SHOPS_DRAW_ITEM_MODEL, cpp_buysell_draw_item_model()); }
void buysell_model_view_begin() { TRACE_ONLY(RS_SHOPS_MODEL_VIEW_BEGIN, cpp_buysell_model_view_begin()); }
void buysell_model_view_end() { TRACE_ONLY(RS_SHOPS_MODEL_VIEW_END, cpp_buysell_model_view_end()); }
void buysell_render_item_mesh(void *mesh, vector3 *pos, matrix3 *orient)
{
    TRACE_ONLY(RS_SHOPS_RENDER_ITEM_MESH, cpp_buysell_render_item_mesh(mesh, pos, orient));
}
int item_page_in_mesh(ItemType *type, item_page_slot *slot) { TRACE_ONLY(RS_SHOPS_ITEM_PAGE_IN_MESH, cpp_item_page_in_mesh(type, slot)); }

// The compared forms: Rust on the snapshot, the snapshot written back, the C++.
#define COMPARE_VOID(id, extra, rs_call, cpp_call)                                                                     \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snap_begin();                                                                                                  \
        extra;                                                                                                         \
        rg_snap_save(&snap);                                                                                           \
        rs_call;                                                                                                       \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        cpp_call;                                                                                                      \
        finish(&k);                                                                                                    \
    } while (0)
#define COMPARE_RET(T, CK, id, extra, rs_call, cpp_call)                                                               \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snap_begin();                                                                                                  \
        extra;                                                                                                         \
        rg_snap_save(&snap);                                                                                           \
        T r = rs_call;                                                                                                 \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        T v = cpp_call;                                                                                                \
        CK(&k, "result", r, v);                                                                                        \
        finish(&k);                                                                                                    \
        return v;                                                                                                      \
    } while (0)
static void ck_int(rg_check *k, const char *w, long long a, long long b) { rg_ck_i(k, w, a, b); }
static void ck_ptr(rg_check *k, const char *w, const void *a, const void *b) { rg_ck_p(k, w, a, b); }

#define SIMPLE_VOID(name, ID)                                                                                          \
    void buysell_##name()                                                                                              \
    {                                                                                                                  \
        RG_NESTED(&M, ID, cpp_buysell_##name());                                                                       \
        COMPARE_VOID(ID, (void)0, rs_shops_##name(), cpp_buysell_##name());                                            \
    }
SIMPLE_VOID(update_button_states, RS_SHOPS_UPDATE_BUTTON_STATES)
SIMPLE_VOID(update_category_buttons, RS_SHOPS_UPDATE_CATEGORY_BUTTONS)
SIMPLE_VOID(update_scrollbar, RS_SHOPS_UPDATE_SCROLLBAR)
SIMPLE_VOID(count_party_items, RS_SHOPS_COUNT_PARTY_ITEMS)
SIMPLE_VOID(page_up, RS_SHOPS_PAGE_UP)
SIMPLE_VOID(page_down, RS_SHOPS_PAGE_DOWN)
SIMPLE_VOID(scroll_up, RS_SHOPS_SCROLL_UP)
SIMPLE_VOID(scroll_down, RS_SHOPS_SCROLL_DOWN)
SIMPLE_VOID(goto_weapons, RS_SHOPS_GOTO_WEAPONS)
SIMPLE_VOID(goto_armor, RS_SHOPS_GOTO_ARMOR)
SIMPLE_VOID(goto_magic_items, RS_SHOPS_GOTO_MAGIC_ITEMS)
SIMPLE_VOID(goto_jewelry, RS_SHOPS_GOTO_JEWELRY)
SIMPLE_VOID(goto_misc, RS_SHOPS_GOTO_MISC)
SIMPLE_VOID(drag_scrollbar, RS_SHOPS_DRAG_SCROLLBAR)

shop_item *buysell_get_list_item(int row)
{
    RG_NESTED(&M, RS_SHOPS_GET_LIST_ITEM, cpp_buysell_get_list_item(row));
    COMPARE_RET(shop_item *, ck_ptr, RS_SHOPS_GET_LIST_ITEM, (void)0, rs_shops_get_list_item(row), cpp_buysell_get_list_item(row));
}
int shop_find_item_type(ItemType *type)
{
    RG_NESTED(&M, RS_SHOPS_SHOP_FIND_ITEM_TYPE, cpp_shop_find_item_type(type));
    COMPARE_RET(int, ck_int, RS_SHOPS_SHOP_FIND_ITEM_TYPE, (void)0, rs_shops_shop_find_item_type(type), cpp_shop_find_item_type(type));
}
void buysell_set_category(int mode)
{
    RG_NESTED(&M, RS_SHOPS_SET_CATEGORY, cpp_buysell_set_category(mode));
    COMPARE_VOID(RS_SHOPS_SET_CATEGORY, (void)0, rs_shops_set_category(mode), cpp_buysell_set_category(mode));
}
int buysell_category_first_index(int category)
{
    RG_NESTED(&M, RS_SHOPS_CATEGORY_FIRST_INDEX, cpp_buysell_category_first_index(category));
    COMPARE_RET(int, ck_int, RS_SHOPS_CATEGORY_FIRST_INDEX, (void)0, rs_shops_category_first_index(category),
                cpp_buysell_category_first_index(category));
}
int buysell_frame(int key)
{
    RG_NESTED(&M, RS_SHOPS_FRAME, cpp_buysell_frame(key));
    if (frame_would_act(key))
        TRACE_ONLY(RS_SHOPS_FRAME, cpp_buysell_frame(key));
    COMPARE_RET(int, ck_int, RS_SHOPS_FRAME, (void)0, rs_shops_frame(key), cpp_buysell_frame(key));
}
int buysell_handle_click(int key)
{
    RG_NESTED(&M, RS_SHOPS_HANDLE_CLICK, cpp_buysell_handle_click(key));
    if (hc_would_act(key))
        TRACE_ONLY(RS_SHOPS_HANDLE_CLICK, cpp_buysell_handle_click(key));
    COMPARE_RET(int, ck_int, RS_SHOPS_HANDLE_CLICK, (void)0, rs_shops_handle_click(key), cpp_buysell_handle_click(key));
}
void buysell_update_buttons()
{
    RG_NESTED(&M, RS_SHOPS_UPDATE_BUTTONS, cpp_buysell_update_buttons());
    if (ub_would_act())
        TRACE_ONLY(RS_SHOPS_UPDATE_BUTTONS, cpp_buysell_update_buttons());
    COMPARE_VOID(RS_SHOPS_UPDATE_BUTTONS, (void)0, rs_shops_update_buttons(), cpp_buysell_update_buttons());
}
void shop_set_shopkeeper_from_char(void *character)
{
    RG_NESTED(&M, RS_SHOPS_SET_SHOPKEEPER_FROM_CHAR, cpp_shop_set_shopkeeper_from_char(character));
    COMPARE_VOID(RS_SHOPS_SET_SHOPKEEPER_FROM_CHAR, (void)0, rs_shops_set_shopkeeper_from_char(character),
                 cpp_shop_set_shopkeeper_from_char(character));
}
bool ui_has_owner_character()
{
    RG_NESTED(&M, RS_SHOPS_HAS_OWNER_CHARACTER, cpp_ui_has_owner_character());
    COMPARE_RET(bool, ck_int, RS_SHOPS_HAS_OWNER_CHARACTER, (void)0, rs_shops_has_owner_character(), cpp_ui_has_owner_character());
}
bool ui_return_true(int x, int y)
{
    RG_NESTED(&M, RS_SHOPS_RETURN_TRUE, cpp_ui_return_true(x, y));
    COMPARE_RET(bool, ck_int, RS_SHOPS_RETURN_TRUE, (void)0, rs_shops_return_true(x, y), cpp_ui_return_true(x, y));
}
int item_page_in_stub(ItemType *type, item_page_slot *slot)
{
    RG_NESTED(&M, RS_SHOPS_ITEM_PAGE_IN_STUB, cpp_item_page_in_stub(type, slot));
    COMPARE_RET(int, ck_int, RS_SHOPS_ITEM_PAGE_IN_STUB, (void)0, rs_shops_item_page_in_stub(type, slot), cpp_item_page_in_stub(type, slot));
}
int item_type_page_in(int type)
{
    RG_NESTED(&M, RS_SHOPS_ITEM_TYPE_PAGE_IN, cpp_item_type_page_in(type));
    if (tpi_would_load(type))
        TRACE_ONLY(RS_SHOPS_ITEM_TYPE_PAGE_IN, cpp_item_type_page_in(type));
    COMPARE_RET(int, ck_int, RS_SHOPS_ITEM_TYPE_PAGE_IN, (void)0, rs_shops_item_type_page_in(type), cpp_item_type_page_in(type));
}
int item_page_in(int type, int slot, int unused)
{
    RG_NESTED(&M, RS_SHOPS_ITEM_PAGE_IN, cpp_item_page_in(type, slot, unused));
    if (pi_would_load(type, slot))
        TRACE_ONLY(RS_SHOPS_ITEM_PAGE_IN, cpp_item_page_in(type, slot, unused));
    // A page-out of the slot's old type can clear that type's mesh pointer.
    int old = slot >= 0 && slot < MAX_ITEM_PAGE_SLOTS ? item_page_slots[slot].type : -1;
    COMPARE_RET(int, ck_int, RS_SHOPS_ITEM_PAGE_IN, snap_mesh(old), rs_shops_item_page_in(type, slot, unused),
                cpp_item_page_in(type, slot, unused));
}
void item_page_out_all(int slot)
{
    RG_NESTED(&M, RS_SHOPS_ITEM_PAGE_OUT_ALL, cpp_item_page_out_all(slot));
    int old = slot >= 0 && slot < MAX_ITEM_PAGE_SLOTS ? item_page_slots[slot].type : -1;
    COMPARE_VOID(RS_SHOPS_ITEM_PAGE_OUT_ALL, snap_mesh(old), rs_shops_item_page_out_all(slot), cpp_item_page_out_all(slot));
}
int item_type_is_paged_in(int type)
{
    RG_NESTED(&M, RS_SHOPS_ITEM_TYPE_IS_PAGED_IN, cpp_item_type_is_paged_in(type));
    COMPARE_RET(int, ck_int, RS_SHOPS_ITEM_TYPE_IS_PAGED_IN, (void)0, rs_shops_item_type_is_paged_in(type), cpp_item_type_is_paged_in(type));
}
void item_paging_find_player_slot(Character *character, int *slot1, int *slot2)
{
    RG_NESTED(&M, RS_SHOPS_FIND_PLAYER_SLOT, cpp_item_paging_find_player_slot(character, slot1, slot2));
    int a = 0x5a5a5a5a, b = 0x5a5a5a5a;
    rg_check k;
    rg_begin(&k, &M, RS_SHOPS_FIND_PLAYER_SLOT);
    snap_begin();
    rg_snap_save(&snap);
    rs_shops_find_player_slot(character, &a, &b);
    rg_snap_mid(&snap);
    M.cpp[RS_SHOPS_FIND_PLAYER_SLOT]++;
    cpp_item_paging_find_player_slot(character, slot1, slot2);
    rg_ck_i(&k, "slot1", a, *slot1);
    rg_ck_i(&k, "slot2", b, *slot2);
    finish(&k);
}
// items_reset_paging writes every item type's mesh pointer (num_item_types of up to 0x209): saved here, not in the
// snapshot (171 KB of item_types would not fit).
static void *mesh_save[MAX_ITEM_TYPES], *mesh_first[MAX_ITEM_TYPES];
void items_reset_paging()
{
    RG_NESTED(&M, RS_SHOPS_ITEMS_RESET_PAGING, cpp_items_reset_paging());
    rg_check k;
    rg_begin(&k, &M, RS_SHOPS_ITEMS_RESET_PAGING);
    snap_begin();
    rg_snap_save(&snap);
    for (int i = 0; i < MAX_ITEM_TYPES; i++)
        mesh_save[i] = item_types[i].mesh;
    rs_shops_items_reset_paging();
    rg_snap_mid(&snap);
    for (int i = 0; i < MAX_ITEM_TYPES; i++) {
        mesh_first[i] = item_types[i].mesh;
        item_types[i].mesh = (vim *)mesh_save[i];
    }
    M.cpp[RS_SHOPS_ITEMS_RESET_PAGING]++;
    cpp_items_reset_paging();
    for (int i = 0; i < MAX_ITEM_TYPES; i++)
        if (mesh_first[i] != item_types[i].mesh) {
            rg_note(&k, " item_types[%d].mesh rs %p cpp %p;", i, mesh_first[i], (void *)item_types[i].mesh);
            break;
        }
    finish(&k);
}

#endif // RUST_SHOPS_CHECK

#endif // RUST_SHOPS_RETIRED
#endif // RUST_SHOPS
