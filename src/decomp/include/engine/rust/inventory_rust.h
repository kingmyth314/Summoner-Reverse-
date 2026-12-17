// engine/rust/inventory_rust.h - the Rust port, round 8, module inventory (docs/future/rust-port.md,
// src/rust/notes/inventory.md, 2026-12-17): the inventory screen (screen 1, game/new_inventory.cpp, 70 functions) and
// the item info popup (game/unnamed_item_info_popup_0x418580.cpp, 23 functions), also written in Rust
// (src/rust/pathfinding/src/inventory.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_INVENTORY (tools/link-build.mjs --rust / --rust-check, clang x64).
// With RUST_INVENTORY each function sits in a window that renames its definition to cpp_<name>; the calls inside the
// bodies keep the public names, which modern/rust_inventory.cpp defines (forwarding to the Rust export
// rs_inventory_<name>, or with RUST_INVENTORY_CHECK running both sides for the compared calls). The units' data stays
// C++'s; the Rust reads it by its plain names and the game's records at the offsets asserted here. Everything the Rust
// calls in other C++ goes through the extern "C" shims inventory_cb_* of the glue.
#ifndef ENGINE_RUST_INVENTORY_RUST_H
#define ENGINE_RUST_INVENTORY_RUST_H

#include <stddef.h>
#include "vsdk/gr/gr.h"
#include "vsdk/math/matrix.h"
#include "vsdk/os/timestamp.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/spells/spells.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"

#ifdef _WIN64
// The layouts inventory.rs mirrors (its constants CH_*, CI_*, PL_*, SP_*, GR_*, LD_* and its struct asserts).
static_assert(sizeof(ui_button_def) == 0x40 && offsetof(ui_button_def, pos) == 0x24 && offsetof(ui_button_def, flags) == 0x3c,
              "inventory_rust: ui_button_def");
static_assert(sizeof(ui_button_state) == 0x18 && offsetof(ui_button_state, w) == 0x10, "inventory_rust: ui_button_state");
static_assert(offsetof(Character, type) == 0x18 && offsetof(Character, pos) == 0x1c && offsetof(Character, handle) == 0x90
              && offsetof(Character, instance) == 0x328 && offsetof(Character, live_next) == 0x330
              && offsetof(Character, flags) == 0x340 && offsetof(Character, info) == 0x788
              && offsetof(Character, prop_tag) == 0x790 && offsetof(Character, default_prop_tag) == 0x794
              && offsetof(Character, equipment) == 0x7c8, "inventory_rust: Character");
static_assert(offsetof(char_info, name) == 0 && offsetof(char_info, species) == 0x20 && offsetof(char_info, _unk168) == 0x200
              && offsetof(char_info, flags) == 0x300 && sizeof(((char_info *)0)->_unk168[0]) == 2, "inventory_rust: char_info");
static_assert(sizeof(ItemType) == 0x148 && offsetof(ItemType, name) == 0 && offsetof(ItemType, kind) == 8
              && offsetof(ItemType, mesh) == 0x18 && offsetof(ItemType, slot) == 0x2c
              && offsetof(ItemType, charge_effect) == 0x90, "inventory_rust: ItemType");
static_assert(sizeof(item_info) == 0x18 && offsetof(item_info, type) == 8, "inventory_rust: item_info");
static_assert(sizeof(party_inventory_entry) == 0x10 && offsetof(party_inventory_entry, count) == 0
              && offsetof(party_inventory_entry, item) == 8, "inventory_rust: party_inventory_entry");
static_assert(sizeof(item_charge_effect) == 0x18 && offsetof(item_charge_effect, spell) == 0
              && offsetof(item_charge_effect, self_only) == 0x10, "inventory_rust: item_charge_effect");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, handle) == 0x14 && offsetof(Player, skill_cooldown) == 0x40
              && sizeof(GameTimer) == 4, "inventory_rust: Player");
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, flags) == 0x9c && offsetof(spell_info, target_radius) == 0xa4,
              "inventory_rust: spell_info");
static_assert(offsetof(gr__Screen, offset_x) == 0x2c && offsetof(gr__Screen, offset_y) == 0x30, "inventory_rust: gr__Screen");
static_assert(sizeof(gr_light_desc) == 0x28 && alignof(gr_light_desc) <= 8 && offsetof(gr_light_desc, appearance) == 0x10
              && offsetof(gr_light_desc, f14) == 0x18 && offsetof(gr_light_desc, model_prefix) == 0x20,
              "inventory_rust: gr_light_desc");
static_assert(sizeof(RealtimeTimer) == 4 && sizeof(vector3) == 12 && sizeof(matrix3) == 36, "inventory_rust: timer, vector, matrix");
#endif

// The C++ reference bodies (the units compiled with RUST_INVENTORY).
void cpp_inv_cameras_parse_table();
void cpp_inventory_load_bitmaps();
void cpp_inventory_init(bool open_mode);
void cpp_inventory_page_in_equipped();
void cpp_inventory_update_species_tab();
void cpp_inventory_update_category_buttons();
int cpp_inventory_category_first_index(int category);
void cpp_inventory_update_scrollbar();
void cpp_inventory_update_trade_buttons();
void cpp_inventory_update_equip_slots();
void cpp_inventory_count_rows();
void cpp_inventory_leave();
bool cpp_inventory_mouse_in_panel(int x, int y);
int cpp_inventory_frame(int key);
int cpp_inventory_handle_click(int key);
party_inventory_entry *cpp_inventory_get_list_item(int row);
int cpp_inventory_equip_index_for_button(int button);
void cpp_inventory_update_item_buttons(item_info *item, bool from_list);
bool cpp_inventory_can_identify();
void cpp_inventory_hover_tooltips(int button);
void cpp_inventory_show_item_info();
void cpp_inventory_page_up();
void cpp_inventory_page_down();
void cpp_inventory_button_action(int id);
void cpp_inventory_goto_other_screen();
void cpp_inventory_goto_status();
void cpp_inventory_prev_member();
void cpp_inventory_next_member();
void cpp_inventory_scroll_up();
void cpp_inventory_scroll_down();
void cpp_inventory_goto_category0();
void cpp_inventory_goto_category1();
void cpp_inventory_goto_category2();
void cpp_inventory_goto_category3();
void cpp_inventory_goto_category4();
void cpp_interface_close_screen();
void cpp_inventory_update_buttons();
void cpp_inventory_drag_scrollbar();
int cpp_inventory_popup_result(int key);
void cpp_inventory_use_selected_item();
void cpp_inventory_use_list_item_begin(party_inventory_entry *entry);
void cpp_inventory_use_equipped_item_begin(int slot);
void cpp_inventory_identify_item();
void cpp_inventory_confirm_destroy();
void cpp_inventory_confirm_destroy_cb(int button);
void cpp_inventory_destroy_selected_item();
void cpp_inventory_drag_to_equip();
void cpp_inventory_equip_item(int slot, party_inventory_entry *entry);
void cpp_inventory_drag_from_equip();
void cpp_inventory_unequip_item(int slot);
void cpp_inventory_swap_rings();
void cpp_inventory_draw();
void cpp_inventory_draw_list_rows();
void cpp_inventory_set_row_color(int row);
void cpp_inventory_draw_scrollbar();
void cpp_inventory_draw_item_model();
void cpp_ui_render_item_mesh(void *mesh, vector3 *pos, matrix3 *orient);
void cpp_inventory_item_view_offset(ItemType *type);
void cpp_inventory_model_view_begin(int slot);
void cpp_inventory_model_view_end();
void cpp_inventory_draw_character();
void cpp_inventory_render_character(Character *c, vector3 *pos, matrix3 *orient);
void cpp_inventory_draw_drag_item();
void cpp_inventory_draw_item_preview(item_info *item);
void cpp_inventory_preview_view_begin(int item_slot);
void cpp_inventory_draw_equipped_hover();
void cpp_inventory_refresh_for_character();
void cpp_world_use_item_on_object(party_inventory_entry *entry, Character *obj);
void cpp_world_use_equipped_item_on_object(int slot, Character *obj);
void cpp_world_use_item_at_point(party_inventory_entry *entry, void *point, int arg);
void cpp_item_info_popup_load_bitmaps();
void cpp_item_info_popup_open_item(item_info *item);
void cpp_item_info_popup_setup();
void cpp_item_info_popup_update_scrollbar();
void cpp_item_info_popup_open_type(int type);
int cpp_item_info_popup_frame(int key);
int cpp_item_info_popup_handle_click(int key);
void cpp_item_info_popup_page_up();
void cpp_item_info_popup_page_down();
void cpp_item_info_popup_close();
void cpp_item_info_popup_button_action(int id);
void cpp_item_info_popup_scroll_up();
void cpp_item_info_popup_scroll_down();
void cpp_item_info_popup_update_buttons();
void cpp_item_info_popup_drag_scrollbar();
void cpp_item_info_popup_render();
void cpp_item_info_popup_draw_title();
void cpp_item_info_popup_draw_text();
void cpp_item_info_popup_draw_scrollbar();
void cpp_item_info_popup_draw_model();
void cpp_item_info_popup_view_begin();
void cpp_item_info_popup_view_end();
bool cpp_item_info_popup_is_active();

// The function slots of the counters (the order of inventory.rs's C_* constants).
enum {
    RS_INV_INV_CAMERAS_PARSE_TABLE,
    RS_INV_INVENTORY_LOAD_BITMAPS,
    RS_INV_INVENTORY_INIT,
    RS_INV_INVENTORY_PAGE_IN_EQUIPPED,
    RS_INV_INVENTORY_UPDATE_SPECIES_TAB,
    RS_INV_INVENTORY_UPDATE_CATEGORY_BUTTONS,
    RS_INV_INVENTORY_CATEGORY_FIRST_INDEX,
    RS_INV_INVENTORY_UPDATE_SCROLLBAR,
    RS_INV_INVENTORY_UPDATE_TRADE_BUTTONS,
    RS_INV_INVENTORY_UPDATE_EQUIP_SLOTS,
    RS_INV_INVENTORY_COUNT_ROWS,
    RS_INV_INVENTORY_LEAVE,
    RS_INV_INVENTORY_MOUSE_IN_PANEL,
    RS_INV_INVENTORY_FRAME,
    RS_INV_INVENTORY_HANDLE_CLICK,
    RS_INV_INVENTORY_GET_LIST_ITEM,
    RS_INV_INVENTORY_EQUIP_INDEX_FOR_BUTTON,
    RS_INV_INVENTORY_UPDATE_ITEM_BUTTONS,
    RS_INV_INVENTORY_CAN_IDENTIFY,
    RS_INV_INVENTORY_HOVER_TOOLTIPS,
    RS_INV_INVENTORY_SHOW_ITEM_INFO,
    RS_INV_INVENTORY_PAGE_UP,
    RS_INV_INVENTORY_PAGE_DOWN,
    RS_INV_INVENTORY_BUTTON_ACTION,
    RS_INV_INVENTORY_GOTO_OTHER_SCREEN,
    RS_INV_INVENTORY_GOTO_STATUS,
    RS_INV_INVENTORY_PREV_MEMBER,
    RS_INV_INVENTORY_NEXT_MEMBER,
    RS_INV_INVENTORY_SCROLL_UP,
    RS_INV_INVENTORY_SCROLL_DOWN,
    RS_INV_INVENTORY_GOTO_CATEGORY0,
    RS_INV_INVENTORY_GOTO_CATEGORY1,
    RS_INV_INVENTORY_GOTO_CATEGORY2,
    RS_INV_INVENTORY_GOTO_CATEGORY3,
    RS_INV_INVENTORY_GOTO_CATEGORY4,
    RS_INV_INTERFACE_CLOSE_SCREEN,
    RS_INV_INVENTORY_UPDATE_BUTTONS,
    RS_INV_INVENTORY_DRAG_SCROLLBAR,
    RS_INV_INVENTORY_POPUP_RESULT,
    RS_INV_INVENTORY_USE_SELECTED_ITEM,
    RS_INV_INVENTORY_USE_LIST_ITEM_BEGIN,
    RS_INV_INVENTORY_USE_EQUIPPED_ITEM_BEGIN,
    RS_INV_INVENTORY_IDENTIFY_ITEM,
    RS_INV_INVENTORY_CONFIRM_DESTROY,
    RS_INV_INVENTORY_CONFIRM_DESTROY_CB,
    RS_INV_INVENTORY_DESTROY_SELECTED_ITEM,
    RS_INV_INVENTORY_DRAG_TO_EQUIP,
    RS_INV_INVENTORY_EQUIP_ITEM,
    RS_INV_INVENTORY_DRAG_FROM_EQUIP,
    RS_INV_INVENTORY_UNEQUIP_ITEM,
    RS_INV_INVENTORY_SWAP_RINGS,
    RS_INV_INVENTORY_DRAW,
    RS_INV_INVENTORY_DRAW_LIST_ROWS,
    RS_INV_INVENTORY_SET_ROW_COLOR,
    RS_INV_INVENTORY_DRAW_SCROLLBAR,
    RS_INV_INVENTORY_DRAW_ITEM_MODEL,
    RS_INV_UI_RENDER_ITEM_MESH,
    RS_INV_INVENTORY_ITEM_VIEW_OFFSET,
    RS_INV_INVENTORY_MODEL_VIEW_BEGIN,
    RS_INV_INVENTORY_MODEL_VIEW_END,
    RS_INV_INVENTORY_DRAW_CHARACTER,
    RS_INV_INVENTORY_RENDER_CHARACTER,
    RS_INV_INVENTORY_DRAW_DRAG_ITEM,
    RS_INV_INVENTORY_DRAW_ITEM_PREVIEW,
    RS_INV_INVENTORY_PREVIEW_VIEW_BEGIN,
    RS_INV_INVENTORY_DRAW_EQUIPPED_HOVER,
    RS_INV_INVENTORY_REFRESH_FOR_CHARACTER,
    RS_INV_WORLD_USE_ITEM_ON_OBJECT,
    RS_INV_WORLD_USE_EQUIPPED_ITEM_ON_OBJECT,
    RS_INV_WORLD_USE_ITEM_AT_POINT,
    RS_INV_ITEM_INFO_POPUP_LOAD_BITMAPS,
    RS_INV_ITEM_INFO_POPUP_OPEN_ITEM,
    RS_INV_ITEM_INFO_POPUP_SETUP,
    RS_INV_ITEM_INFO_POPUP_UPDATE_SCROLLBAR,
    RS_INV_ITEM_INFO_POPUP_OPEN_TYPE,
    RS_INV_ITEM_INFO_POPUP_FRAME,
    RS_INV_ITEM_INFO_POPUP_HANDLE_CLICK,
    RS_INV_ITEM_INFO_POPUP_PAGE_UP,
    RS_INV_ITEM_INFO_POPUP_PAGE_DOWN,
    RS_INV_ITEM_INFO_POPUP_CLOSE,
    RS_INV_ITEM_INFO_POPUP_BUTTON_ACTION,
    RS_INV_ITEM_INFO_POPUP_SCROLL_UP,
    RS_INV_ITEM_INFO_POPUP_SCROLL_DOWN,
    RS_INV_ITEM_INFO_POPUP_UPDATE_BUTTONS,
    RS_INV_ITEM_INFO_POPUP_DRAG_SCROLLBAR,
    RS_INV_ITEM_INFO_POPUP_RENDER,
    RS_INV_ITEM_INFO_POPUP_DRAW_TITLE,
    RS_INV_ITEM_INFO_POPUP_DRAW_TEXT,
    RS_INV_ITEM_INFO_POPUP_DRAW_SCROLLBAR,
    RS_INV_ITEM_INFO_POPUP_DRAW_MODEL,
    RS_INV_ITEM_INFO_POPUP_VIEW_BEGIN,
    RS_INV_ITEM_INFO_POPUP_VIEW_END,
    RS_INV_ITEM_INFO_POPUP_IS_ACTIVE,
    RS_INV_COUNT
};

extern "C" {
extern unsigned long long rs_inventory_counters[RS_INV_COUNT];
void rs_inventory_inv_cameras_parse_table();
void rs_inventory_load_bitmaps();
void rs_inventory_init(bool open_mode);
void rs_inventory_page_in_equipped();
void rs_inventory_update_species_tab();
void rs_inventory_update_category_buttons();
int rs_inventory_category_first_index(int category);
void rs_inventory_update_scrollbar();
void rs_inventory_update_trade_buttons();
void rs_inventory_update_equip_slots();
void rs_inventory_count_rows();
void rs_inventory_leave();
bool rs_inventory_mouse_in_panel(int x, int y);
int rs_inventory_frame(int key);
int rs_inventory_handle_click(int key);
party_inventory_entry *rs_inventory_get_list_item(int row);
int rs_inventory_equip_index_for_button(int button);
void rs_inventory_update_item_buttons(item_info *item, bool from_list);
bool rs_inventory_can_identify();
void rs_inventory_hover_tooltips(int button);
void rs_inventory_show_item_info();
void rs_inventory_page_up();
void rs_inventory_page_down();
void rs_inventory_button_action(int id);
void rs_inventory_goto_other_screen();
void rs_inventory_goto_status();
void rs_inventory_prev_member();
void rs_inventory_next_member();
void rs_inventory_scroll_up();
void rs_inventory_scroll_down();
void rs_inventory_goto_category0();
void rs_inventory_goto_category1();
void rs_inventory_goto_category2();
void rs_inventory_goto_category3();
void rs_inventory_goto_category4();
void rs_inventory_interface_close_screen();
void rs_inventory_update_buttons();
void rs_inventory_drag_scrollbar();
int rs_inventory_popup_result(int key);
void rs_inventory_use_selected_item();
void rs_inventory_use_list_item_begin(party_inventory_entry *entry);
void rs_inventory_use_equipped_item_begin(int slot);
void rs_inventory_identify_item();
void rs_inventory_confirm_destroy();
void rs_inventory_confirm_destroy_cb(int button);
void rs_inventory_destroy_selected_item();
void rs_inventory_drag_to_equip();
void rs_inventory_equip_item(int slot, party_inventory_entry *entry);
void rs_inventory_drag_from_equip();
void rs_inventory_unequip_item(int slot);
void rs_inventory_swap_rings();
void rs_inventory_draw();
void rs_inventory_draw_list_rows();
void rs_inventory_set_row_color(int row);
void rs_inventory_draw_scrollbar();
void rs_inventory_draw_item_model();
void rs_inventory_ui_render_item_mesh(void *mesh, vector3 *pos, matrix3 *orient);
void rs_inventory_item_view_offset(ItemType *type);
void rs_inventory_model_view_begin(int slot);
void rs_inventory_model_view_end();
void rs_inventory_draw_character();
void rs_inventory_render_character(Character *c, vector3 *pos, matrix3 *orient);
void rs_inventory_draw_drag_item();
void rs_inventory_draw_item_preview(item_info *item);
void rs_inventory_preview_view_begin(int item_slot);
void rs_inventory_draw_equipped_hover();
void rs_inventory_refresh_for_character();
void rs_inventory_world_use_item_on_object(party_inventory_entry *entry, Character *obj);
void rs_inventory_world_use_equipped_item_on_object(int slot, Character *obj);
void rs_inventory_world_use_item_at_point(party_inventory_entry *entry, void *point, int arg);
void rs_inventory_item_info_popup_load_bitmaps();
void rs_inventory_item_info_popup_open_item(item_info *item);
void rs_inventory_item_info_popup_setup();
void rs_inventory_item_info_popup_update_scrollbar();
void rs_inventory_item_info_popup_open_type(int type);
int rs_inventory_item_info_popup_frame(int key);
int rs_inventory_item_info_popup_handle_click(int key);
void rs_inventory_item_info_popup_page_up();
void rs_inventory_item_info_popup_page_down();
void rs_inventory_item_info_popup_close();
void rs_inventory_item_info_popup_button_action(int id);
void rs_inventory_item_info_popup_scroll_up();
void rs_inventory_item_info_popup_scroll_down();
void rs_inventory_item_info_popup_update_buttons();
void rs_inventory_item_info_popup_drag_scrollbar();
void rs_inventory_item_info_popup_render();
void rs_inventory_item_info_popup_draw_title();
void rs_inventory_item_info_popup_draw_text();
void rs_inventory_item_info_popup_draw_scrollbar();
void rs_inventory_item_info_popup_draw_model();
void rs_inventory_item_info_popup_view_begin();
void rs_inventory_item_info_popup_view_end();
bool rs_inventory_item_info_popup_is_active();
}

#endif
