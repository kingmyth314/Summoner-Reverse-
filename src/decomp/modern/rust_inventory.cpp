// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module inventory (the inventory
// screen, screen 1, game/new_inventory.cpp; the item info popup, game/unnamed_item_info_popup_0x418580.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_INVENTORY. Not original code. Notes:
// src/rust/notes/inventory.md.
//
// The public names of the units' 93 functions are defined here (the units' own bodies are cpp_<name> under
// RUST_INVENTORY, include/engine/rust/inventory_rust.h). --rust: each forwards to the Rust export rs_inventory_<name>.
// Check build (--rust-check), the outermost call only (the depth guard):
// - compared (Rust first on a snapshot of the two units' .bss without the two repeat timers, plus gr_screen.offset_x /
//   offset_y; the snapshot written back, the C++, the results and the bytes compared; the game keeps the C++'s): the
//   state functions (species tab, category buttons and first index, scroll bars, member arrows, equipment slots, row
//   count, list item, hot spot index, item action buttons, can_identify, page / scroll / category scrolling, the
//   thumb drags, the view offsets, the popup's scroll functions and is_active), and these when the call cannot act
//   on the world (predicted from the pure queries the functions call themselves: point_in_rect, mouse_was_pressed,
//   mouse_was_double_clicked, mouse_is_down, mouse_get_delta, ui_message_box_is_active, RealtimeTimer::valid; none
//   writes anything): inventory_leave with no pause / anim / shop bit; inventory_frame and item_info_popup_frame;
//   inventory_handle_click without a screen key, a press, a double click, wheel movement or the cursor over a
//   tooltip button; item_info_popup_handle_click without Esc, a press or wheel movement; the two update_buttons
//   without a predicted release action and with the button up; drag_to_equip and drag_from_equip while the button
//   is held; inventory_confirm_destroy_cb with a button other than 0.
// - trace-only (they load bitmaps or tables, pause the game, page items in or out, open popups, message boxes or
//   screens, equip or use items, play sounds, show tooltips or draw): every other call.
// No function of the units draws a random number. Differences go to experimental.log ("rust inventory: <name>
// differs ..."), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
#ifdef RUST_INVENTORY
#ifndef RUST_INVENTORY_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/inventory.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <new>
#include <stdio.h>
#include <string.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/localize/localize.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "engine/gamesound/gamesound.h"
#include "engine/ai/ai.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/item_paging.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/spells/spells.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "levelscripts/level_scripts.h"
#include "summoner/interface/new_buysell.h"
#include "summoner/interface/new_skill.h"
#include "summoner/interface/new_inventory.h"
#include "summoner/interface/unnamed_item_info_popup_0x418580.h"
#include "engine/rust/inventory_rust.h"
#define RG_SNAP_RANGES 96
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "experimental/ui_shift.h"   // FIXED_BUILD only (widescreen): the shims' 2D calls are the units' wrappers; last

// new_inventory.cpp's .bss (no header declares it).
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

static const char *const fn_names[RS_INV_COUNT] = {
    "inv_cameras_parse_table",
    "inventory_load_bitmaps",
    "inventory_init",
    "inventory_page_in_equipped",
    "inventory_update_species_tab",
    "inventory_update_category_buttons",
    "inventory_category_first_index",
    "inventory_update_scrollbar",
    "inventory_update_trade_buttons",
    "inventory_update_equip_slots",
    "inventory_count_rows",
    "inventory_leave",
    "inventory_mouse_in_panel",
    "inventory_frame",
    "inventory_handle_click",
    "inventory_get_list_item",
    "inventory_equip_index_for_button",
    "inventory_update_item_buttons",
    "inventory_can_identify",
    "inventory_hover_tooltips",
    "inventory_show_item_info",
    "inventory_page_up",
    "inventory_page_down",
    "inventory_button_action",
    "inventory_goto_other_screen",
    "inventory_goto_status",
    "inventory_prev_member",
    "inventory_next_member",
    "inventory_scroll_up",
    "inventory_scroll_down",
    "inventory_goto_category0",
    "inventory_goto_category1",
    "inventory_goto_category2",
    "inventory_goto_category3",
    "inventory_goto_category4",
    "interface_close_screen",
    "inventory_update_buttons",
    "inventory_drag_scrollbar",
    "inventory_popup_result",
    "inventory_use_selected_item",
    "inventory_use_list_item_begin",
    "inventory_use_equipped_item_begin",
    "inventory_identify_item",
    "inventory_confirm_destroy",
    "inventory_confirm_destroy_cb",
    "inventory_destroy_selected_item",
    "inventory_drag_to_equip",
    "inventory_equip_item",
    "inventory_drag_from_equip",
    "inventory_unequip_item",
    "inventory_swap_rings",
    "inventory_draw",
    "inventory_draw_list_rows",
    "inventory_set_row_color",
    "inventory_draw_scrollbar",
    "inventory_draw_item_model",
    "ui_render_item_mesh",
    "inventory_item_view_offset",
    "inventory_model_view_begin",
    "inventory_model_view_end",
    "inventory_draw_character",
    "inventory_render_character",
    "inventory_draw_drag_item",
    "inventory_draw_item_preview",
    "inventory_preview_view_begin",
    "inventory_draw_equipped_hover",
    "inventory_refresh_for_character",
    "world_use_item_on_object",
    "world_use_equipped_item_on_object",
    "world_use_item_at_point",
    "item_info_popup_load_bitmaps",
    "item_info_popup_open_item",
    "item_info_popup_setup",
    "item_info_popup_update_scrollbar",
    "item_info_popup_open_type",
    "item_info_popup_frame",
    "item_info_popup_handle_click",
    "item_info_popup_page_up",
    "item_info_popup_page_down",
    "item_info_popup_close",
    "item_info_popup_button_action",
    "item_info_popup_scroll_up",
    "item_info_popup_scroll_down",
    "item_info_popup_update_buttons",
    "item_info_popup_drag_scrollbar",
    "item_info_popup_render",
    "item_info_popup_draw_title",
    "item_info_popup_draw_text",
    "item_info_popup_draw_scrollbar",
    "item_info_popup_draw_model",
    "item_info_popup_view_begin",
    "item_info_popup_view_end",
    "item_info_popup_is_active",
};
// 1 = compared (some calls only: the header comment).
static const unsigned char fn_checked[RS_INV_COUNT] = {
    0, 0, 0, 0, 1, 1, 1, 1, 1, 1,   // 0-9
    1, 1, 1, 1, 1, 1, 1, 1, 1, 0,   // 10-19
    0, 1, 1, 0, 0, 0, 0, 0, 1, 1,   // 20-29
    1, 1, 1, 1, 1, 0, 1, 1, 0, 0,   // 30-39
    0, 0, 0, 0, 1, 0, 1, 0, 1, 0,   // 40-49
    0, 0, 0, 0, 0, 0, 0, 1, 1, 1,   // 50-59
    0, 0, 0, 0, 1, 0, 0, 0, 0, 0,   // 60-69
    0, 0, 0, 1, 0, 1, 1, 1, 1, 0,   // 70-79
    0, 1, 1, 1, 1, 0, 0, 0, 0, 0,   // 80-89
    1, 1, 1,                        // 90-92
};
RG_COUNTERS(RS_INV_COUNT);
RG_MODULE(M, "inventory", RS_INV_COUNT, fn_names, rs_inventory_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_INVENTORY_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }

void rust_inventory_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust inventory: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_inventory_level_loaded() {}

// ---- The shims (the Rust's calls out of the units) -------------------------------------------------------------------

static_assert(sizeof(gr::Mode) == 4, "rust_inventory: gr::Mode is one dword");
static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m = gr_bitmap_wrap_mode;
    memcpy(&m, &bits, sizeof bits);
    return m;
}

extern "C" {
// The message box callback the Rust passes: the public name (the same pointer the C++ passes). `extern`: a const at
// namespace scope would otherwise have internal linkage.
extern void (*const inventory_cb_ptr_confirm_destroy_cb)(int);
void (*const inventory_cb_ptr_confirm_destroy_cb)(int) = inventory_confirm_destroy_cb;
// The planted faults of the acceptance runs (scratch builds only: link-build --define INVENTORY_PLANT_STATE, a thumb one
// pixel low in inventory_update_scrollbar; --define INVENTORY_PLANT_DRAW, the list's counts one pixel right in
// inventory_draw_list_rows). 0 in every normal build.
extern const int inventory_plant_flags;
const int inventory_plant_flags = 0
#ifdef INVENTORY_PLANT_STATE
    | 1
#endif
#ifdef INVENTORY_PLANT_DRAW
    | 2
#endif
    ;

void inventory_cb_new_icam_load(void *table, const char *name) { new_icam_load(table, name); }
#ifndef RUST_INVENTORY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void inventory_cb_new_icam_get(void *table, const char *name, float *orient, float *pos)
{
    new_icam_get(table, name, (matrix *)orient, (vector3 *)pos);
}
float inventory_cb_ui_get_scale() { return ui_get_scale(); }
bool inventory_cb_progress_update(int flags) { return progress_update(flags); }
int inventory_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void inventory_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
bool inventory_cb_game_is_paused() { return game_is_paused(); }
void inventory_cb_game_pause(int a, int b) { game_pause(a, b); }
void inventory_cb_game_unpause() { game_unpause(); }
#endif
void inventory_cb_ui_screen_stop_player() { ui_screen_stop_player(); }
#ifndef RUST_INVENTORY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void inventory_cb_statscreen_refresh_anim(Character *c) { statscreen_refresh_anim(c); }
void inventory_cb_interface_set_screen(int id, void *arg) { interface_set_screen(id, arg); }
void inventory_cb_item_paging_find_player_slot(Character *c, int *s1, int *s2) { item_paging_find_player_slot(c, s1, s2); }
int inventory_cb_item_page_in(int type, int slot, int unused) { return item_page_in(type, slot, unused); }
void inventory_cb_item_page_out_all(int slot) { item_page_out_all(slot); }
int inventory_cb_party_inventory_find_first_in_category(int cat, party_inventory_entry *list, int count)
{
    return party_inventory_find_first_in_category(cat, list, count);
}
bool inventory_cb_item_is_identified(item_info *item) { return item_is_identified(item); }
bool inventory_cb_item_type_is_identified(ItemType *t) { return item_type_is_identified(t); }
int inventory_cb_party_count_active() { return party_count_active(); }
void inventory_cb_shop_set_shopkeeper_from_char(void *c) { shop_set_shopkeeper_from_char(c); }
bool inventory_cb_ui_message_box_is_active() { return ui_message_box_is_active(); }
bool inventory_cb_point_in_rect(int px, int py, int x, int y, int w, int h) { return point_in_rect(px, py, x, y, w, h); }
bool inventory_cb_interface_input_ready() { return interface_input_ready(); }
bool inventory_cb_mouse_was_double_clicked(int b) { return mouse_was_double_clicked(b); }
bool inventory_cb_mouse_was_pressed(int b) { return mouse_was_pressed(b); }
bool inventory_cb_mouse_is_down(int b) { return mouse_is_down(b); }
void inventory_cb_mouse_get_delta(int *dx, int *dy, int *dz) { mouse_get_delta(dx, dy, dz); }
int inventory_cb_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    return game_play_sound(handle, volume, pan, unused, group);
}
char *inventory_cb_localize_string_or_invalid(char **p) { return localize_string_or_invalid(p); }
void inventory_cb_ui_choice_popup_show(const char *title, int x, int y, int num, char **items, int a, int b, int c)
{
    ui_choice_popup_show(title, x, y, num, items, a, b, c);
}
int inventory_cb_ui_choice_popup_frame(int key) { return ui_choice_popup_frame(key); }
void inventory_cb_ui_choice_popup_draw() { ui_choice_popup_draw(); }
void inventory_cb_timer_invalidate(RealtimeTimer *t) { t->invalidate(); }
void inventory_cb_timer_set_timeout(RealtimeTimer *t, int ms) { t->SetTimeout(ms); }
bool inventory_cb_timer_valid(RealtimeTimer *t) { return t->valid(); }
bool inventory_cb_timer_elapsed(RealtimeTimer *t) { return t->elapsed(); }
bool inventory_cb_gametimer_elapsed(GameTimer *t) { return t->elapsed() == true; }
int inventory_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
bool inventory_cb_ui_has_owner_character() { return ui_has_owner_character(); }
bool inventory_cb_item_has_magic_info(item_info *item) { return item_has_magic_info(item); }
bool inventory_cb_item_can_destroy(item_info *item) { return item_can_destroy(item); }
bool inventory_cb_skill_is_available(int skill, Character *c) { return skill_is_available(skill, c); }
Character *inventory_cb_living_from_handle(int handle) { return living_from_handle(handle); }
void inventory_cb_item_get_display_name(char *buf, ItemType *t) { item_get_display_name(buf, t); }
void inventory_cb_ui_tooltip_set(int x, int y, int w, int h, const char *text) { ui_tooltip_set(x, y, w, h, text); }
void inventory_cb_statscreen_show_prev_member(bool skip) { statscreen_show_prev_member(skip); }
void inventory_cb_statscreen_show_next_member(bool skip) { statscreen_show_next_member(skip); }
bool inventory_cb_character_use_inventory_item(Character *c, party_inventory_entry *e, int handle, void *point, int arg)
{
    return character_use_inventory_item(c, e, handle, point, arg);
}
bool inventory_cb_character_use_equipped_item(Character *c, int slot, int handle, void *point, int arg)
{
    return character_use_equipped_item(c, slot, handle, point, arg);
}
void inventory_cb_ui_clear_pick_overrides() { ui_clear_pick_overrides(); }
int inventory_cb_add_cast_spell(Character *c, int spell, int priority) { return AI_GOAL_M(c)->add_cast_spell(spell, priority); }
void inventory_cb_world_pick_set_skill_filter(int skill) { world_pick_set_skill_filter(skill); }
void inventory_cb_world_pick_clear_filter() { world_pick_clear_filter(); }
float inventory_cb_get_skill(Character *c, int skill) { return CHAR_M(c)->get_skill(skill); }
bool inventory_cb_character_use_skill(int skill, void *target, Character *user) { return character_use_skill(skill, target, user); }
void inventory_cb_ui_message_box_show(const char *title, const char *text, int x, int y, int n, char **buttons,
                                      void (*cb)(int), int flags)
{
    ui_message_box_show(title, text, x, y, n, buttons, cb, flags);
}
void inventory_cb_party_inventory_remove(int slot, bool free_item, int sort) { party_inventory_remove(slot, free_item, sort); }
bool inventory_cb_character_meets_item_requirements(Character *c, ItemType *t) { return character_meets_item_requirements(c, t); }
int inventory_cb_items_same_type(item_info *a, item_info *b) { return items_same_type(a, b); }
void inventory_cb_character_equip_item(item_info **o1, item_info **o2, Character *c, int slot, item_info *item)
{
    character_equip_item(o1, o2, c, slot, item);
}
item_info *inventory_cb_item_create_by_name(const char *name) { return item_create_by_name(name); }
#endif
void inventory_cb_mp_send_equip_item(Character *c, int slot, int type) { mp_send_equip_item(c, slot, type); }
#ifndef RUST_INVENTORY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void inventory_cb_party_inventory_add_item(item_info *item, int count, int sort) { party_inventory_add_item(item, count, sort); }
item_info *inventory_cb_character_unequip_slot(Character *c, int slot, bool update_model)
{
    return character_unequip_slot(c, slot, update_model);
}
#endif
void inventory_cb_mp_send_unequip_item(Character *c, int slot) { mp_send_unequip_item(c, slot); }
#ifndef RUST_INVENTORY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void inventory_cb_item_free(item_info *item) { item_free(item); }
void inventory_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void inventory_cb_gr_set_color_ptr(void *c) { gr_set_color_ptr((Color *)c); }
void inventory_cb_ui_bitmap_scaled(int bm, int x, int y, unsigned mode) { ui_bitmap_scaled(bm, x, y, mode_of(mode)); }
#endif
int inventory_cb_sprintf_d(char *out, int v) { return sprintf(out, "%d", v); }
// gr_string, gr_rect, gr_get_clip, gr::set_clip and the screen size are the ui_shift wrappers here (as in the units).
#ifndef RUST_INVENTORY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void inventory_cb_gr_string(int x, int y, const char *s, int font, unsigned mode) { gr_string(x, y, s, font, mode_of(mode)); }
void inventory_cb_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
int inventory_cb_item_type_shop_category(int t) { return item_type_shop_category(t); }
bool inventory_cb_character_can_equip_item(Character *c, item_info *item) { return character_can_equip_item(c, item); }
void inventory_cb_ui_3d_begin(float *pos) { ui_3d_begin((vector3 *)pos); }
void inventory_cb_ui_3d_end() { ui_3d_end(); }
void inventory_cb_matrix_make_identity(float *m) { MATRIX3_M((matrix3 *)m)->make_identity(); }
void inventory_cb_gr_setup_3d(float *orient, float *pos, float fov, bool zbuffer, int a5)
{
    gr_setup_3d((matrix *)orient, (vector3 *)pos, fov, zbuffer, a5);
}
void inventory_cb_ca_render_set_mesh(void *mesh) { ca_render_set_mesh(mesh); }
void inventory_cb_ca_render_mesh(float *pos, float *orient, gr_light_desc *light) { ca_render_mesh((vector3 *)pos, (matrix *)orient, light); }
#endif
void inventory_cb_light_construct(void *light) { new (light) gr_light_desc(); }
#ifndef RUST_INVENTORY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void inventory_cb_instance_process(character_instance *inst, float frametime, bool culled, int lod)
{
    inst->process(frametime, culled, lod);
}
bool inventory_cb_character_wearing_servant_disguise(Character *c) { return character_wearing_servant_disguise(c); }
void inventory_cb_get_bone_world_transform(character_instance *inst, int bone, float *io, float *ip, float *oo, float *op)
{
    inst->get_bone_world_transform(bone, (matrix *)io, (vector3 *)ip, (matrix *)oo, (vector3 *)op);
}
void *inventory_cb_charinfo_get_multi_appearance(char_info *info) { return charinfo_get_multi_appearance(info); }
#endif
const char *inventory_cb_hero_model_prefix(Character *c) { return CHAR_M(c)->hero_model_prefix(); }
#ifndef RUST_INVENTORY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void inventory_cb_instance_render(character_instance *inst, float *pos, float *orient, gr_light_desc *light)
{
    inst->render((vector3 *)pos, (matrix *)orient, light);
}
char *inventory_cb_localize_item_name(const char *name) { return localize_item_name(name); }
char *inventory_cb_ring_format_info(item_info *item) { return ring_format_info(item); }
item_info *inventory_cb_item_create(int type) { return item_create(type); }
void inventory_cb_gr_rect(int x, int y, int w, int h, unsigned mode, float z) { gr_rect(x, y, w, h, mode_of(mode), z); }
int inventory_cb_gr_screen_width() { return gr_screen_width(); }
int inventory_cb_gr_screen_height() { return gr_screen_height(); }
void inventory_cb_gr_get_clip(int *x, int *y, int *w, int *h) { gr_get_clip(x, y, w, h); }
void inventory_cb_gr_set_clip(int x, int y, int w, int h) { gr::set_clip(x, y, w, h); }
#endif
}

// ---- The public names -----------------------------------------------------------------------------------------------

#ifndef RUST_INVENTORY_CHECK

void inv_cameras_parse_table() { rs_inventory_inv_cameras_parse_table(); }
void inventory_load_bitmaps() { rs_inventory_load_bitmaps(); }
void inventory_init(bool open_mode) { rs_inventory_init(open_mode); }
void inventory_page_in_equipped() { rs_inventory_page_in_equipped(); }
void inventory_update_species_tab() { rs_inventory_update_species_tab(); }
void inventory_update_category_buttons() { rs_inventory_update_category_buttons(); }
int inventory_category_first_index(int category) { return rs_inventory_category_first_index(category); }
void inventory_update_scrollbar() { rs_inventory_update_scrollbar(); }
void inventory_update_trade_buttons() { rs_inventory_update_trade_buttons(); }
void inventory_update_equip_slots() { rs_inventory_update_equip_slots(); }
void inventory_count_rows() { rs_inventory_count_rows(); }
void inventory_leave() { rs_inventory_leave(); }
bool inventory_mouse_in_panel(int x, int y) { return rs_inventory_mouse_in_panel(x, y); }
int inventory_frame(int key) { return rs_inventory_frame(key); }
int inventory_handle_click(int key) { return rs_inventory_handle_click(key); }
party_inventory_entry *inventory_get_list_item(int row) { return rs_inventory_get_list_item(row); }
int inventory_equip_index_for_button(int button) { return rs_inventory_equip_index_for_button(button); }
void inventory_update_item_buttons(item_info *item, bool from_list) { rs_inventory_update_item_buttons(item, from_list); }
bool inventory_can_identify() { return rs_inventory_can_identify(); }
void inventory_hover_tooltips(int button) { rs_inventory_hover_tooltips(button); }
void inventory_show_item_info() { rs_inventory_show_item_info(); }
void inventory_page_up() { rs_inventory_page_up(); }
void inventory_page_down() { rs_inventory_page_down(); }
void inventory_button_action(int id) { rs_inventory_button_action(id); }
void inventory_goto_other_screen() { rs_inventory_goto_other_screen(); }
void inventory_goto_status() { rs_inventory_goto_status(); }
void inventory_prev_member() { rs_inventory_prev_member(); }
void inventory_next_member() { rs_inventory_next_member(); }
void inventory_scroll_up() { rs_inventory_scroll_up(); }
void inventory_scroll_down() { rs_inventory_scroll_down(); }
void inventory_goto_category0() { rs_inventory_goto_category0(); }
void inventory_goto_category1() { rs_inventory_goto_category1(); }
void inventory_goto_category2() { rs_inventory_goto_category2(); }
void inventory_goto_category3() { rs_inventory_goto_category3(); }
void inventory_goto_category4() { rs_inventory_goto_category4(); }
void interface_close_screen() { rs_inventory_interface_close_screen(); }
void inventory_update_buttons() { rs_inventory_update_buttons(); }
void inventory_drag_scrollbar() { rs_inventory_drag_scrollbar(); }
int inventory_popup_result(int key) { return rs_inventory_popup_result(key); }
void inventory_use_selected_item() { rs_inventory_use_selected_item(); }
void inventory_use_list_item_begin(party_inventory_entry *entry) { rs_inventory_use_list_item_begin(entry); }
void inventory_use_equipped_item_begin(int slot) { rs_inventory_use_equipped_item_begin(slot); }
void inventory_identify_item() { rs_inventory_identify_item(); }
void inventory_confirm_destroy() { rs_inventory_confirm_destroy(); }
void inventory_confirm_destroy_cb(int button) { rs_inventory_confirm_destroy_cb(button); }
void inventory_destroy_selected_item() { rs_inventory_destroy_selected_item(); }
void inventory_drag_to_equip() { rs_inventory_drag_to_equip(); }
void inventory_equip_item(int slot, party_inventory_entry *entry) { rs_inventory_equip_item(slot, entry); }
void inventory_drag_from_equip() { rs_inventory_drag_from_equip(); }
void inventory_unequip_item(int slot) { rs_inventory_unequip_item(slot); }
void inventory_swap_rings() { rs_inventory_swap_rings(); }
void inventory_draw() { rs_inventory_draw(); }
void inventory_draw_list_rows() { rs_inventory_draw_list_rows(); }
void inventory_set_row_color(int row) { rs_inventory_set_row_color(row); }
void inventory_draw_scrollbar() { rs_inventory_draw_scrollbar(); }
void inventory_draw_item_model() { rs_inventory_draw_item_model(); }
void ui_render_item_mesh(void *mesh, vector3 *pos, matrix3 *orient) { rs_inventory_ui_render_item_mesh(mesh, pos, orient); }
void inventory_item_view_offset(ItemType *type) { rs_inventory_item_view_offset(type); }
void inventory_model_view_begin(int slot) { rs_inventory_model_view_begin(slot); }
void inventory_model_view_end() { rs_inventory_model_view_end(); }
void inventory_draw_character() { rs_inventory_draw_character(); }
void inventory_render_character(Character *c, vector3 *pos, matrix3 *orient) { rs_inventory_render_character(c, pos, orient); }
void inventory_draw_drag_item() { rs_inventory_draw_drag_item(); }
void inventory_draw_item_preview(item_info *item) { rs_inventory_draw_item_preview(item); }
void inventory_preview_view_begin(int item_slot) { rs_inventory_preview_view_begin(item_slot); }
void inventory_draw_equipped_hover() { rs_inventory_draw_equipped_hover(); }
void inventory_refresh_for_character() { rs_inventory_refresh_for_character(); }
void world_use_item_on_object(party_inventory_entry *entry, Character *obj) { rs_inventory_world_use_item_on_object(entry, obj); }
void world_use_equipped_item_on_object(int slot, Character *obj) { rs_inventory_world_use_equipped_item_on_object(slot, obj); }
void world_use_item_at_point(party_inventory_entry *entry, void *point, int arg) { rs_inventory_world_use_item_at_point(entry, point, arg); }
void item_info_popup_load_bitmaps() { rs_inventory_item_info_popup_load_bitmaps(); }
void item_info_popup_open_item(item_info *item) { rs_inventory_item_info_popup_open_item(item); }
void item_info_popup_setup() { rs_inventory_item_info_popup_setup(); }
void item_info_popup_update_scrollbar() { rs_inventory_item_info_popup_update_scrollbar(); }
void item_info_popup_open_type(int type) { rs_inventory_item_info_popup_open_type(type); }
int item_info_popup_frame(int key) { return rs_inventory_item_info_popup_frame(key); }
int item_info_popup_handle_click(int key) { return rs_inventory_item_info_popup_handle_click(key); }
void item_info_popup_page_up() { rs_inventory_item_info_popup_page_up(); }
void item_info_popup_page_down() { rs_inventory_item_info_popup_page_down(); }
void item_info_popup_close() { rs_inventory_item_info_popup_close(); }
void item_info_popup_button_action(int id) { rs_inventory_item_info_popup_button_action(id); }
void item_info_popup_scroll_up() { rs_inventory_item_info_popup_scroll_up(); }
void item_info_popup_scroll_down() { rs_inventory_item_info_popup_scroll_down(); }
void item_info_popup_update_buttons() { rs_inventory_item_info_popup_update_buttons(); }
void item_info_popup_drag_scrollbar() { rs_inventory_item_info_popup_drag_scrollbar(); }
void item_info_popup_render() { rs_inventory_item_info_popup_render(); }
void item_info_popup_draw_title() { rs_inventory_item_info_popup_draw_title(); }
void item_info_popup_draw_text() { rs_inventory_item_info_popup_draw_text(); }
void item_info_popup_draw_scrollbar() { rs_inventory_item_info_popup_draw_scrollbar(); }
void item_info_popup_draw_model() { rs_inventory_item_info_popup_draw_model(); }
void item_info_popup_view_begin() { rs_inventory_item_info_popup_view_begin(); }
void item_info_popup_view_end() { rs_inventory_item_info_popup_view_end(); }
bool item_info_popup_is_active() { return rs_inventory_item_info_popup_is_active(); }

#else

static rg_snapshot snap;

// The two units' .bss (the repeat timers left out: clock readings) and the clip origin the view functions move.
static void snap_unit()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, inventory_scroll_pos);
    RG_SNAP_VAR(&snap, inventory_pressed_button);
    RG_SNAP_VAR(&snap, inventory_scrollbar_w);
    RG_SNAP_VAR(&snap, inventory_scrollbar_h);
    RG_SNAP_VAR(&snap, inventory_item_actions);
    RG_SNAP_VAR(&snap, inventory_drag_start_mouse_y);
    RG_SNAP_VAR(&snap, inventory_row_count);
    RG_SNAP_VAR(&snap, inventory_selection_is_list_row);
    RG_SNAP_VAR(&snap, inventory_saved_view_x);
    RG_SNAP_VAR(&snap, inventory_saved_view_y);
    RG_SNAP_VAR(&snap, inventory_action_menu_strings);
    RG_SNAP_VAR(&snap, inventory_mouse_mode);
    RG_SNAP_VAR(&snap, inventory_item_action_count);
    RG_SNAP_VAR(&snap, inventory_scrollbar_bm);
    RG_SNAP_VAR(&snap, inventory_scrollbar_bm_w);
    RG_SNAP_VAR(&snap, inventory_scrollbar_bm_h);
    RG_SNAP_VAR(&snap, inventory_selected_row);
    RG_SNAP_VAR(&snap, inventory_drag_start_thumb_y);
    RG_SNAP_VAR(&snap, inventory_item_action_enabled);
    RG_SNAP_VAR(&snap, inventory_scrollbar_visible);
    RG_SNAP_VAR(&snap, inventory_paused_game);
    RG_SNAP_VAR(&snap, inventory_scrollbar_x);
    RG_SNAP_VAR(&snap, inventory_scrollbar_y);
    RG_SNAP_VAR(&snap, inventory_open_mode);
    RG_SNAP_VAR(&snap, inventory_buttons);
    RG_SNAP_VAR(&snap, item_info_popup_buttons);
    RG_SNAP_VAR(&snap, item_info_popup_visible);
    RG_SNAP_VAR(&snap, item_info_popup_drag_start_thumb);
    RG_SNAP_VAR(&snap, item_info_popup_line_count);
    RG_SNAP_VAR(&snap, item_info_popup_scrollbar_x);
    RG_SNAP_VAR(&snap, item_info_popup_scrollbar_y);
    RG_SNAP_VAR(&snap, item_info_popup_drag_start_y);
    RG_SNAP_VAR(&snap, item_info_popup_mouse_mode);
    RG_SNAP_VAR(&snap, item_info_popup_item);
    RG_SNAP_VAR(&snap, item_info_popup_source);
    RG_SNAP_VAR(&snap, item_info_popup_text);
    RG_SNAP_VAR(&snap, item_info_popup_pressed_button);
    RG_SNAP_VAR(&snap, item_info_popup_saved_view_x);
    RG_SNAP_VAR(&snap, item_info_popup_saved_view_y);
    RG_SNAP_VAR(&snap, item_info_popup_scrollbar_bm_w);
    RG_SNAP_VAR(&snap, item_info_popup_scrollbar_bm_h);
    RG_SNAP_VAR(&snap, item_info_popup_scrollbar_bm);
    RG_SNAP_VAR(&snap, item_info_popup_scrollbar_w);
    RG_SNAP_VAR(&snap, item_info_popup_scrollbar_h);
    RG_SNAP_VAR(&snap, item_info_popup_scrollbar_visible);
    RG_SNAP_VAR(&snap, item_info_popup_scroll_pos);
    RG_SNAP_VAR(&snap, gr_screen.offset_x);
    RG_SNAP_VAR(&snap, gr_screen.offset_y);
    rg_snap_save(&snap);
}

static void finish(rg_check *k)
{
    rg_snap_compare(&snap, k, true);
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

#define TRACE_ONLY(id, call) RG_TRACE_ONLY(&M, id, call)
#define COMPARE_VOID(id, rs_call, cpp_call)                                                                            \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snap_unit();                                                                                                   \
        rs_call;                                                                                                       \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        cpp_call;                                                                                                      \
        finish(&k);                                                                                                    \
    } while (0)
#define COMPARE_RET(T, id, rs_call, cpp_call)                                                                          \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snap_unit();                                                                                                   \
        T r = rs_call;                                                                                                 \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        T v = cpp_call;                                                                                                \
        rg_ck_i(&k, "result", (long long)r, (long long)v);                                                             \
        finish(&k);                                                                                                    \
        return v;                                                                                                      \
    } while (0)
#define COMPARE_PTR(T, id, rs_call, cpp_call)                                                                          \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snap_unit();                                                                                                   \
        T r = rs_call;                                                                                                 \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        T v = cpp_call;                                                                                                \
        rg_ck_p(&k, "result", r, v);                                                                                   \
        finish(&k);                                                                                                    \
        return v;                                                                                                      \
    } while (0)
// A compared function: the depth guard, then the comparison.
#define CMP_V(id, name, rsname, params, args)                                                                                  \
    void name params                                                                                                   \
    {                                                                                                                  \
        RG_NESTED(&M, id, cpp_##name args);                                                                            \
        COMPARE_VOID(id, rs_inventory_##rsname args, cpp_##name args);                                                   \
    }
#define CMP_R(T, id, name, rsname, params, args)                                                                       \
    T name params                                                                                                      \
    {                                                                                                                  \
        RG_NESTED(&M, id, cpp_##name args);                                                                            \
        COMPARE_RET(T, id, rs_inventory_##rsname args, cpp_##name args);                                               \
    }
#define TRACE(T, id, name, params, args) T name params { TRACE_ONLY(id, cpp_##name args); }

// ---- The "would act" predicates (pure queries only) -------------------------------------------------------------------

static bool any_press()
{
    return mouse_was_pressed(0) || mouse_was_pressed(1) || mouse_was_double_clicked(0);
}
static bool wheel_moved()
{
    int dx, dy, dz;
    mouse_get_delta(&dx, &dy, &dz);
    return dz != 0;
}
// inventory_handle_click could act: a screen key, a press or double click, wheel movement, or the cursor over a button
// that shows a tooltip (flag 8).
static bool inv_click_would_act(int key)
{
    switch (key) {
    case KEY_ESC: case KEY_I: case KEY_Q: case KEY_R: case KEY_B:
        return true;
    }
    if (any_press() || wheel_moved())
        return true;
    for (int i = 0; i < 45; i++) {
        ui_button_state *b = &inventory_buttons[i];
        if ((inventory_button_defs[i].flags & 8) && point_in_rect(game_mouse_x, game_mouse_y, b->x, b->y, b->w, b->h))
            return true;
    }
    return false;
}
// update_buttons could act: the pressed index in range, and with the button held a running repeat timer (its
// elapsed() reads the clock), else the lit / hovered record with no timer.
static bool update_buttons_would_act(int pressed, int n, ui_button_state *buttons, RealtimeTimer *timer)
{
    if (pressed < 0 || pressed >= n)
        return false;
    if (mouse_is_down(0))
        return timer->valid();
    ui_button_state *b = &buttons[pressed + 1];
    return !timer->valid() && ((b->flags & 2) || point_in_rect(game_mouse_x, game_mouse_y, b->x, b->y, b->w, b->h));
}
static bool popup_click_would_act(int key) { return key == KEY_ESC || mouse_was_pressed(0) || wheel_moved(); }
static bool popup_frame_would_act(int key)
{
    if (!item_info_popup_visible)
        return false;
    switch (item_info_popup_mouse_mode) {
    case 0:
        return popup_click_would_act(key);
    case 1:
        return update_buttons_would_act(item_info_popup_pressed_button, 7, item_info_popup_buttons,
                                        &item_info_popup_repeat_timer);
    }
    return false;
}
static bool inv_frame_would_act(int key)
{
    if (ui_message_box_is_active())
        return false;
    if (item_info_popup_visible)
        return popup_frame_would_act(key);
    switch (inventory_mouse_mode) {
    case 0:
        return inv_click_would_act(key);
    case 1:
        return update_buttons_would_act(inventory_pressed_button, 45, inventory_buttons, &inventory_repeat_timer);
    case 3: case 4: case 5:
        return true;
    }
    return false;
}

// ---- screen 1 -----------------------------------------------------------------------------------------------------------

TRACE(void, RS_INV_INV_CAMERAS_PARSE_TABLE, inv_cameras_parse_table, (), ())
TRACE(void, RS_INV_INVENTORY_LOAD_BITMAPS, inventory_load_bitmaps, (), ())
TRACE(void, RS_INV_INVENTORY_INIT, inventory_init, (bool open_mode), (open_mode))
TRACE(void, RS_INV_INVENTORY_PAGE_IN_EQUIPPED, inventory_page_in_equipped, (), ())
CMP_V(RS_INV_INVENTORY_UPDATE_SPECIES_TAB, inventory_update_species_tab, update_species_tab, (), ())
CMP_V(RS_INV_INVENTORY_UPDATE_CATEGORY_BUTTONS, inventory_update_category_buttons, update_category_buttons, (), ())
CMP_R(int, RS_INV_INVENTORY_CATEGORY_FIRST_INDEX, inventory_category_first_index, category_first_index, (int category), (category))
CMP_V(RS_INV_INVENTORY_UPDATE_SCROLLBAR, inventory_update_scrollbar, update_scrollbar, (), ())
CMP_V(RS_INV_INVENTORY_UPDATE_TRADE_BUTTONS, inventory_update_trade_buttons, update_trade_buttons, (), ())
CMP_V(RS_INV_INVENTORY_UPDATE_EQUIP_SLOTS, inventory_update_equip_slots, update_equip_slots, (), ())
CMP_V(RS_INV_INVENTORY_COUNT_ROWS, inventory_count_rows, count_rows, (), ())

void inventory_leave()
{
    RG_NESTED(&M, RS_INV_INVENTORY_LEAVE, cpp_inventory_leave());
    if (inventory_paused_game & 7)
        TRACE_ONLY(RS_INV_INVENTORY_LEAVE, cpp_inventory_leave());
    COMPARE_VOID(RS_INV_INVENTORY_LEAVE, rs_inventory_leave(), cpp_inventory_leave());
}

CMP_R(bool, RS_INV_INVENTORY_MOUSE_IN_PANEL, inventory_mouse_in_panel, mouse_in_panel, (int x, int y), (x, y))

int inventory_frame(int key)
{
    RG_NESTED(&M, RS_INV_INVENTORY_FRAME, cpp_inventory_frame(key));
    if (inv_frame_would_act(key))
        TRACE_ONLY(RS_INV_INVENTORY_FRAME, cpp_inventory_frame(key));
    COMPARE_RET(int, RS_INV_INVENTORY_FRAME, rs_inventory_frame(key), cpp_inventory_frame(key));
}

int inventory_handle_click(int key)
{
    RG_NESTED(&M, RS_INV_INVENTORY_HANDLE_CLICK, cpp_inventory_handle_click(key));
    if (inv_click_would_act(key))
        TRACE_ONLY(RS_INV_INVENTORY_HANDLE_CLICK, cpp_inventory_handle_click(key));
    COMPARE_RET(int, RS_INV_INVENTORY_HANDLE_CLICK, rs_inventory_handle_click(key), cpp_inventory_handle_click(key));
}

party_inventory_entry *inventory_get_list_item(int row)
{
    RG_NESTED(&M, RS_INV_INVENTORY_GET_LIST_ITEM, cpp_inventory_get_list_item(row));
    COMPARE_PTR(party_inventory_entry *, RS_INV_INVENTORY_GET_LIST_ITEM, rs_inventory_get_list_item(row),
                cpp_inventory_get_list_item(row));
}

CMP_R(int, RS_INV_INVENTORY_EQUIP_INDEX_FOR_BUTTON, inventory_equip_index_for_button, equip_index_for_button, (int button), (button))
CMP_V(RS_INV_INVENTORY_UPDATE_ITEM_BUTTONS, inventory_update_item_buttons, update_item_buttons, (item_info *item, bool from_list), (item, from_list))
CMP_R(bool, RS_INV_INVENTORY_CAN_IDENTIFY, inventory_can_identify, can_identify, (), ())
TRACE(void, RS_INV_INVENTORY_HOVER_TOOLTIPS, inventory_hover_tooltips, (int button), (button))
TRACE(void, RS_INV_INVENTORY_SHOW_ITEM_INFO, inventory_show_item_info, (), ())
CMP_V(RS_INV_INVENTORY_PAGE_UP, inventory_page_up, page_up, (), ())
CMP_V(RS_INV_INVENTORY_PAGE_DOWN, inventory_page_down, page_down, (), ())
TRACE(void, RS_INV_INVENTORY_BUTTON_ACTION, inventory_button_action, (int id), (id))
TRACE(void, RS_INV_INVENTORY_GOTO_OTHER_SCREEN, inventory_goto_other_screen, (), ())
TRACE(void, RS_INV_INVENTORY_GOTO_STATUS, inventory_goto_status, (), ())
TRACE(void, RS_INV_INVENTORY_PREV_MEMBER, inventory_prev_member, (), ())
TRACE(void, RS_INV_INVENTORY_NEXT_MEMBER, inventory_next_member, (), ())
CMP_V(RS_INV_INVENTORY_SCROLL_UP, inventory_scroll_up, scroll_up, (), ())
CMP_V(RS_INV_INVENTORY_SCROLL_DOWN, inventory_scroll_down, scroll_down, (), ())
CMP_V(RS_INV_INVENTORY_GOTO_CATEGORY0, inventory_goto_category0, goto_category0, (), ())
CMP_V(RS_INV_INVENTORY_GOTO_CATEGORY1, inventory_goto_category1, goto_category1, (), ())
CMP_V(RS_INV_INVENTORY_GOTO_CATEGORY2, inventory_goto_category2, goto_category2, (), ())
CMP_V(RS_INV_INVENTORY_GOTO_CATEGORY3, inventory_goto_category3, goto_category3, (), ())
CMP_V(RS_INV_INVENTORY_GOTO_CATEGORY4, inventory_goto_category4, goto_category4, (), ())
TRACE(void, RS_INV_INTERFACE_CLOSE_SCREEN, interface_close_screen, (), ())

void inventory_update_buttons()
{
    RG_NESTED(&M, RS_INV_INVENTORY_UPDATE_BUTTONS, cpp_inventory_update_buttons());
    if (update_buttons_would_act(inventory_pressed_button, 45, inventory_buttons, &inventory_repeat_timer))
        TRACE_ONLY(RS_INV_INVENTORY_UPDATE_BUTTONS, cpp_inventory_update_buttons());
    COMPARE_VOID(RS_INV_INVENTORY_UPDATE_BUTTONS, rs_inventory_update_buttons(), cpp_inventory_update_buttons());
}

CMP_V(RS_INV_INVENTORY_DRAG_SCROLLBAR, inventory_drag_scrollbar, drag_scrollbar, (), ())
TRACE(int, RS_INV_INVENTORY_POPUP_RESULT, inventory_popup_result, (int key), (key))
TRACE(void, RS_INV_INVENTORY_USE_SELECTED_ITEM, inventory_use_selected_item, (), ())
TRACE(void, RS_INV_INVENTORY_USE_LIST_ITEM_BEGIN, inventory_use_list_item_begin, (party_inventory_entry *entry), (entry))
TRACE(void, RS_INV_INVENTORY_USE_EQUIPPED_ITEM_BEGIN, inventory_use_equipped_item_begin, (int slot), (slot))
TRACE(void, RS_INV_INVENTORY_IDENTIFY_ITEM, inventory_identify_item, (), ())
TRACE(void, RS_INV_INVENTORY_CONFIRM_DESTROY, inventory_confirm_destroy, (), ())

void inventory_confirm_destroy_cb(int button)
{
    RG_NESTED(&M, RS_INV_INVENTORY_CONFIRM_DESTROY_CB, cpp_inventory_confirm_destroy_cb(button));
    if (button == 0)
        TRACE_ONLY(RS_INV_INVENTORY_CONFIRM_DESTROY_CB, cpp_inventory_confirm_destroy_cb(button));
    COMPARE_VOID(RS_INV_INVENTORY_CONFIRM_DESTROY_CB, rs_inventory_confirm_destroy_cb(button), cpp_inventory_confirm_destroy_cb(button));
}

TRACE(void, RS_INV_INVENTORY_DESTROY_SELECTED_ITEM, inventory_destroy_selected_item, (), ())

void inventory_drag_to_equip()
{
    RG_NESTED(&M, RS_INV_INVENTORY_DRAG_TO_EQUIP, cpp_inventory_drag_to_equip());
    if (!mouse_is_down(0))
        TRACE_ONLY(RS_INV_INVENTORY_DRAG_TO_EQUIP, cpp_inventory_drag_to_equip());
    COMPARE_VOID(RS_INV_INVENTORY_DRAG_TO_EQUIP, rs_inventory_drag_to_equip(), cpp_inventory_drag_to_equip());
}

TRACE(void, RS_INV_INVENTORY_EQUIP_ITEM, inventory_equip_item, (int slot, party_inventory_entry *entry), (slot, entry))

void inventory_drag_from_equip()
{
    RG_NESTED(&M, RS_INV_INVENTORY_DRAG_FROM_EQUIP, cpp_inventory_drag_from_equip());
    if (!mouse_is_down(0))
        TRACE_ONLY(RS_INV_INVENTORY_DRAG_FROM_EQUIP, cpp_inventory_drag_from_equip());
    COMPARE_VOID(RS_INV_INVENTORY_DRAG_FROM_EQUIP, rs_inventory_drag_from_equip(), cpp_inventory_drag_from_equip());
}

TRACE(void, RS_INV_INVENTORY_UNEQUIP_ITEM, inventory_unequip_item, (int slot), (slot))
TRACE(void, RS_INV_INVENTORY_SWAP_RINGS, inventory_swap_rings, (), ())
TRACE(void, RS_INV_INVENTORY_DRAW, inventory_draw, (), ())
TRACE(void, RS_INV_INVENTORY_DRAW_LIST_ROWS, inventory_draw_list_rows, (), ())
TRACE(void, RS_INV_INVENTORY_SET_ROW_COLOR, inventory_set_row_color, (int row), (row))
TRACE(void, RS_INV_INVENTORY_DRAW_SCROLLBAR, inventory_draw_scrollbar, (), ())
TRACE(void, RS_INV_INVENTORY_DRAW_ITEM_MODEL, inventory_draw_item_model, (), ())
TRACE(void, RS_INV_UI_RENDER_ITEM_MESH, ui_render_item_mesh, (void *mesh, vector3 *pos, matrix3 *orient), (mesh, pos, orient))
CMP_V(RS_INV_INVENTORY_ITEM_VIEW_OFFSET, inventory_item_view_offset, item_view_offset, (ItemType *type), (type))
CMP_V(RS_INV_INVENTORY_MODEL_VIEW_BEGIN, inventory_model_view_begin, model_view_begin, (int slot), (slot))
CMP_V(RS_INV_INVENTORY_MODEL_VIEW_END, inventory_model_view_end, model_view_end, (), ())
TRACE(void, RS_INV_INVENTORY_DRAW_CHARACTER, inventory_draw_character, (), ())
TRACE(void, RS_INV_INVENTORY_RENDER_CHARACTER, inventory_render_character, (Character *c, vector3 *pos, matrix3 *orient), (c, pos, orient))
TRACE(void, RS_INV_INVENTORY_DRAW_DRAG_ITEM, inventory_draw_drag_item, (), ())
TRACE(void, RS_INV_INVENTORY_DRAW_ITEM_PREVIEW, inventory_draw_item_preview, (item_info *item), (item))
CMP_V(RS_INV_INVENTORY_PREVIEW_VIEW_BEGIN, inventory_preview_view_begin, preview_view_begin, (int item_slot), (item_slot))
TRACE(void, RS_INV_INVENTORY_DRAW_EQUIPPED_HOVER, inventory_draw_equipped_hover, (), ())
TRACE(void, RS_INV_INVENTORY_REFRESH_FOR_CHARACTER, inventory_refresh_for_character, (), ())
TRACE(void, RS_INV_WORLD_USE_ITEM_ON_OBJECT, world_use_item_on_object, (party_inventory_entry *entry, Character *obj), (entry, obj))
TRACE(void, RS_INV_WORLD_USE_EQUIPPED_ITEM_ON_OBJECT, world_use_equipped_item_on_object, (int slot, Character *obj), (slot, obj))
TRACE(void, RS_INV_WORLD_USE_ITEM_AT_POINT, world_use_item_at_point, (party_inventory_entry *entry, void *point, int arg), (entry, point, arg))

// ---- the item info popup ----------------------------------------------------------------------------------------------

TRACE(void, RS_INV_ITEM_INFO_POPUP_LOAD_BITMAPS, item_info_popup_load_bitmaps, (), ())
TRACE(void, RS_INV_ITEM_INFO_POPUP_OPEN_ITEM, item_info_popup_open_item, (item_info *item), (item))
TRACE(void, RS_INV_ITEM_INFO_POPUP_SETUP, item_info_popup_setup, (), ())
CMP_V(RS_INV_ITEM_INFO_POPUP_UPDATE_SCROLLBAR, item_info_popup_update_scrollbar, item_info_popup_update_scrollbar, (), ())
TRACE(void, RS_INV_ITEM_INFO_POPUP_OPEN_TYPE, item_info_popup_open_type, (int type), (type))

int item_info_popup_frame(int key)
{
    RG_NESTED(&M, RS_INV_ITEM_INFO_POPUP_FRAME, cpp_item_info_popup_frame(key));
    if (popup_frame_would_act(key))
        TRACE_ONLY(RS_INV_ITEM_INFO_POPUP_FRAME, cpp_item_info_popup_frame(key));
    COMPARE_RET(int, RS_INV_ITEM_INFO_POPUP_FRAME, rs_inventory_item_info_popup_frame(key), cpp_item_info_popup_frame(key));
}

int item_info_popup_handle_click(int key)
{
    RG_NESTED(&M, RS_INV_ITEM_INFO_POPUP_HANDLE_CLICK, cpp_item_info_popup_handle_click(key));
    if (popup_click_would_act(key))
        TRACE_ONLY(RS_INV_ITEM_INFO_POPUP_HANDLE_CLICK, cpp_item_info_popup_handle_click(key));
    COMPARE_RET(int, RS_INV_ITEM_INFO_POPUP_HANDLE_CLICK, rs_inventory_item_info_popup_handle_click(key),
                cpp_item_info_popup_handle_click(key));
}

CMP_V(RS_INV_ITEM_INFO_POPUP_PAGE_UP, item_info_popup_page_up, item_info_popup_page_up, (), ())
CMP_V(RS_INV_ITEM_INFO_POPUP_PAGE_DOWN, item_info_popup_page_down, item_info_popup_page_down, (), ())
TRACE(void, RS_INV_ITEM_INFO_POPUP_CLOSE, item_info_popup_close, (), ())
TRACE(void, RS_INV_ITEM_INFO_POPUP_BUTTON_ACTION, item_info_popup_button_action, (int id), (id))
CMP_V(RS_INV_ITEM_INFO_POPUP_SCROLL_UP, item_info_popup_scroll_up, item_info_popup_scroll_up, (), ())
CMP_V(RS_INV_ITEM_INFO_POPUP_SCROLL_DOWN, item_info_popup_scroll_down, item_info_popup_scroll_down, (), ())

void item_info_popup_update_buttons()
{
    RG_NESTED(&M, RS_INV_ITEM_INFO_POPUP_UPDATE_BUTTONS, cpp_item_info_popup_update_buttons());
    if (update_buttons_would_act(item_info_popup_pressed_button, 7, item_info_popup_buttons, &item_info_popup_repeat_timer))
        TRACE_ONLY(RS_INV_ITEM_INFO_POPUP_UPDATE_BUTTONS, cpp_item_info_popup_update_buttons());
    COMPARE_VOID(RS_INV_ITEM_INFO_POPUP_UPDATE_BUTTONS, rs_inventory_item_info_popup_update_buttons(),
                 cpp_item_info_popup_update_buttons());
}

CMP_V(RS_INV_ITEM_INFO_POPUP_DRAG_SCROLLBAR, item_info_popup_drag_scrollbar, item_info_popup_drag_scrollbar, (), ())
TRACE(void, RS_INV_ITEM_INFO_POPUP_RENDER, item_info_popup_render, (), ())
TRACE(void, RS_INV_ITEM_INFO_POPUP_DRAW_TITLE, item_info_popup_draw_title, (), ())
TRACE(void, RS_INV_ITEM_INFO_POPUP_DRAW_TEXT, item_info_popup_draw_text, (), ())
TRACE(void, RS_INV_ITEM_INFO_POPUP_DRAW_SCROLLBAR, item_info_popup_draw_scrollbar, (), ())
TRACE(void, RS_INV_ITEM_INFO_POPUP_DRAW_MODEL, item_info_popup_draw_model, (), ())
CMP_V(RS_INV_ITEM_INFO_POPUP_VIEW_BEGIN, item_info_popup_view_begin, item_info_popup_view_begin, (), ())
CMP_V(RS_INV_ITEM_INFO_POPUP_VIEW_END, item_info_popup_view_end, item_info_popup_view_end, (), ())
CMP_R(bool, RS_INV_ITEM_INFO_POPUP_IS_ACTIVE, item_info_popup_is_active, item_info_popup_is_active, (), ())

#endif // RUST_INVENTORY_CHECK

#endif // RUST_INVENTORY_RETIRED
#endif // RUST_INVENTORY
