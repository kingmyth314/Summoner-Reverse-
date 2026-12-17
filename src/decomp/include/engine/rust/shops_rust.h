// engine/rust/shops_rust.h - the Rust port, round 8, module shops (docs/future/rust-port.md, src/rust/notes/shops.md,
// 2026-12-17): the shop screen and item mesh paging also written in Rust (src/rust/pathfinding/src/shops.rs), for the
// 64-bit player build only. Not original source. Used only with RUST_SHOPS (tools/link-build.mjs --rust /
// --rust-check, clang x64).
//   - the shop, screen 7 (game/new_buysell.cpp, 0x4048d0-0x4063a2): 42 functions;
//   - item mesh paging (game/item_paging.cpp, 0x46c7c0-0x46cc5f): 8 functions. The static initialiser of
//     ip_general_mempool (19 Mempool constructors) and the RealtimeTimer initialiser of new_buysell.cpp stay C++.
// With RUST_SHOPS each function sits in a window that renames its definition to cpp_<name>; the calls inside the bodies
// keep the public names, which modern/rust_shops.cpp defines (forwarding to the Rust export rs_shops_<name>, or with
// RUST_SHOPS_CHECK running both sides for the compared calls). The units' data stays C++'s; the Rust reads it by its
// plain names. Everything the Rust calls in other C++ goes through the extern "C" shims shops_cb_* of the glue.
#ifndef ENGINE_RUST_SHOPS_RUST_H
#define ENGINE_RUST_SHOPS_RUST_H

#include <stddef.h>
#include "vsdk/gr/gr.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/matrix.h"
#include "summoner/interface/interface.h"
#include "engine/objects/items.h"
#include "engine/objects/objects.h"
#include "engine/objects/item_paging.h"
#include "levelscripts/level_scripts.h"

#ifdef _WIN64
// The layouts the Rust mirrors (shops.rs asserts the same numbers, or reads these offsets).
static_assert(sizeof(ui_button_def) == 0x40 && offsetof(ui_button_def, pos) == 0x24 && offsetof(ui_button_def, flags) == 0x3c,
              "shops_rust: ui_button_def");
static_assert(sizeof(ui_button_state) == 0x18 && offsetof(ui_button_state, bitmap) == 4 && offsetof(ui_button_state, x) == 8
              && offsetof(ui_button_state, w) == 0x10, "shops_rust: ui_button_state");
static_assert(sizeof(shop_item) == 8 && offsetof(shop_item, price) == 4, "shops_rust: shop_item");
static_assert(sizeof(shopkeeper) == 0x28 && offsetof(shopkeeper, num_sell) == 8 && offsetof(shopkeeper, sell) == 0x10
              && offsetof(shopkeeper, num_buy) == 0x18 && offsetof(shopkeeper, buy) == 0x20, "shops_rust: shopkeeper");
static_assert(sizeof(item_info) == 0x18 && offsetof(item_info, type) == 8 && offsetof(item_info, charges) == 0x10,
              "shops_rust: item_info");
static_assert(sizeof(party_inventory_entry) == 0x10 && offsetof(party_inventory_entry, count) == 0
              && offsetof(party_inventory_entry, item) == 8, "shops_rust: party_inventory_entry");
static_assert(offsetof(item_charge_effect, max_charges) == 4, "shops_rust: item_charge_effect");
static_assert(sizeof(Mempool) == 0x20 && offsetof(Mempool, offset) == 0xc, "shops_rust: Mempool");
static_assert(sizeof(item_page_slot) == 0x18 && offsetof(item_page_slot, vim_arg) == 4 && offsetof(item_page_slot, pool) == 8
              && offsetof(item_page_slot, paged) == 0x10, "shops_rust: item_page_slot");
static_assert(sizeof(ItemType) == 0x148 && offsetof(ItemType, name) == 0 && offsetof(ItemType, kind) == 0x8
              && offsetof(ItemType, model) == 0x10 && offsetof(ItemType, mesh) == 0x18
              && offsetof(ItemType, charge_effect) == 0x90 && offsetof(ItemType, drop_tag1) == 0xbc
              && offsetof(ItemType, drop_tag2) == 0xc0, "shops_rust: ItemType");
static_assert(sizeof(gr_light_desc) == 0x28 && offsetof(gr_light_desc, f14) == 0x18, "shops_rust: gr_light_desc");
static_assert(sizeof(RealtimeTimer) == 4, "shops_rust: RealtimeTimer");
static_assert(sizeof(matrix) == 36 && sizeof(vector3) == 12, "shops_rust: matrix / vector3");
#endif

// The C++ reference bodies (the units compiled with RUST_SHOPS).
void cpp_buysell_update_button_states();
shop_item *cpp_buysell_get_list_item(int row);
int  cpp_shop_find_item_type(ItemType *type);
void cpp_bs_cameras_parse_table();
void cpp_buysell_load_bitmaps();
void cpp_buysell_init();
void cpp_buysell_set_category(int mode);
void cpp_buysell_update_category_buttons();
int  cpp_buysell_category_first_index(int category);
void cpp_buysell_update_scrollbar();
void cpp_buysell_count_party_items();
void cpp_buysell_leave();
int  cpp_buysell_frame(int key);
int  cpp_buysell_handle_click(int key);
void cpp_buysell_category_tooltip(int button);
void cpp_buysell_page_up();
void cpp_buysell_page_down();
void cpp_buysell_buy_item(int row);
void cpp_buysell_sell_item(int row);
void cpp_buysell_button_action(int id);
void cpp_buysell_goto_status();
void cpp_buysell_goto_inventory();
void cpp_buysell_scroll_up();
void cpp_buysell_scroll_down();
void cpp_buysell_goto_weapons();
void cpp_buysell_goto_armor();
void cpp_buysell_goto_magic_items();
void cpp_buysell_goto_jewelry();
void cpp_buysell_goto_misc();
void cpp_buysell_show_item_info();
void cpp_buysell_update_buttons();
void cpp_buysell_drag_scrollbar();
void cpp_buysell_draw();
void cpp_buysell_draw_item_list();
void cpp_buysell_draw_scrollbar();
void cpp_buysell_draw_item_model();
void cpp_buysell_model_view_begin();
void cpp_buysell_model_view_end();
void cpp_buysell_render_item_mesh(void *mesh, vector3 *pos, matrix3 *orient);
void cpp_shop_set_shopkeeper_from_char(void *character);
bool cpp_ui_has_owner_character();
bool cpp_ui_return_true(int x, int y);
int  cpp_item_page_in_stub(ItemType *type, item_page_slot *slot);
int  cpp_item_page_in_mesh(ItemType *type, item_page_slot *slot);
int  cpp_item_type_page_in(int type);
void cpp_items_reset_paging();
int  cpp_item_page_in(int type, int slot, int unused);
void cpp_item_page_out_all(int slot);
int  cpp_item_type_is_paged_in(int type);
void cpp_item_paging_find_player_slot(Character *character, int *slot1, int *slot2);

// The function slots of the counters (the order of shops.rs's C_* constants).
enum {
    RS_SHOPS_UPDATE_BUTTON_STATES, RS_SHOPS_GET_LIST_ITEM, RS_SHOPS_SHOP_FIND_ITEM_TYPE, RS_SHOPS_BS_CAMERAS_PARSE_TABLE,
    RS_SHOPS_LOAD_BITMAPS, RS_SHOPS_INIT, RS_SHOPS_SET_CATEGORY, RS_SHOPS_UPDATE_CATEGORY_BUTTONS,
    RS_SHOPS_CATEGORY_FIRST_INDEX, RS_SHOPS_UPDATE_SCROLLBAR, RS_SHOPS_COUNT_PARTY_ITEMS, RS_SHOPS_LEAVE, RS_SHOPS_FRAME,
    RS_SHOPS_HANDLE_CLICK, RS_SHOPS_CATEGORY_TOOLTIP, RS_SHOPS_PAGE_UP, RS_SHOPS_PAGE_DOWN, RS_SHOPS_BUY_ITEM,
    RS_SHOPS_SELL_ITEM, RS_SHOPS_BUTTON_ACTION, RS_SHOPS_GOTO_STATUS, RS_SHOPS_GOTO_INVENTORY, RS_SHOPS_SCROLL_UP,
    RS_SHOPS_SCROLL_DOWN, RS_SHOPS_GOTO_WEAPONS, RS_SHOPS_GOTO_ARMOR, RS_SHOPS_GOTO_MAGIC_ITEMS, RS_SHOPS_GOTO_JEWELRY,
    RS_SHOPS_GOTO_MISC, RS_SHOPS_SHOW_ITEM_INFO, RS_SHOPS_UPDATE_BUTTONS, RS_SHOPS_DRAG_SCROLLBAR, RS_SHOPS_DRAW,
    RS_SHOPS_DRAW_ITEM_LIST, RS_SHOPS_DRAW_SCROLLBAR, RS_SHOPS_DRAW_ITEM_MODEL, RS_SHOPS_MODEL_VIEW_BEGIN,
    RS_SHOPS_MODEL_VIEW_END, RS_SHOPS_RENDER_ITEM_MESH, RS_SHOPS_SET_SHOPKEEPER_FROM_CHAR, RS_SHOPS_HAS_OWNER_CHARACTER,
    RS_SHOPS_RETURN_TRUE, RS_SHOPS_ITEM_PAGE_IN_STUB, RS_SHOPS_ITEM_PAGE_IN_MESH, RS_SHOPS_ITEM_TYPE_PAGE_IN,
    RS_SHOPS_ITEMS_RESET_PAGING, RS_SHOPS_ITEM_PAGE_IN, RS_SHOPS_ITEM_PAGE_OUT_ALL, RS_SHOPS_ITEM_TYPE_IS_PAGED_IN,
    RS_SHOPS_FIND_PLAYER_SLOT,
    RS_SHOPS_COUNT
};

extern "C" {
extern unsigned long long rs_shops_counters[RS_SHOPS_COUNT];
void rs_shops_update_button_states();
shop_item *rs_shops_get_list_item(int row);
int  rs_shops_shop_find_item_type(ItemType *type);
void rs_shops_bs_cameras_parse_table();
void rs_shops_load_bitmaps();
void rs_shops_init();
void rs_shops_set_category(int mode);
void rs_shops_update_category_buttons();
int  rs_shops_category_first_index(int category);
void rs_shops_update_scrollbar();
void rs_shops_count_party_items();
void rs_shops_leave();
int  rs_shops_frame(int key);
int  rs_shops_handle_click(int key);
void rs_shops_category_tooltip(int button);
void rs_shops_page_up();
void rs_shops_page_down();
void rs_shops_buy_item(int row);
void rs_shops_sell_item(int row);
void rs_shops_button_action(int id);
void rs_shops_goto_status();
void rs_shops_goto_inventory();
void rs_shops_scroll_up();
void rs_shops_scroll_down();
void rs_shops_goto_weapons();
void rs_shops_goto_armor();
void rs_shops_goto_magic_items();
void rs_shops_goto_jewelry();
void rs_shops_goto_misc();
void rs_shops_show_item_info();
void rs_shops_update_buttons();
void rs_shops_drag_scrollbar();
void rs_shops_draw();
void rs_shops_draw_item_list();
void rs_shops_draw_scrollbar();
void rs_shops_draw_item_model();
void rs_shops_model_view_begin();
void rs_shops_model_view_end();
void rs_shops_render_item_mesh(void *mesh, vector3 *pos, matrix3 *orient);
void rs_shops_set_shopkeeper_from_char(void *character);
bool rs_shops_has_owner_character();
bool rs_shops_return_true(int x, int y);
int  rs_shops_item_page_in_stub(ItemType *type, item_page_slot *slot);
int  rs_shops_item_page_in_mesh(ItemType *type, item_page_slot *slot);
int  rs_shops_item_type_page_in(int type);
void rs_shops_items_reset_paging();
int  rs_shops_item_page_in(int type, int slot, int unused);
void rs_shops_item_page_out_all(int slot);
int  rs_shops_item_type_is_paged_in(int type);
void rs_shops_find_player_slot(Character *character, int *slot1, int *slot2);
// The planted faults of the acceptance runs (defined by the glue; 1 with SHOPS_PLANT_STATE / SHOPS_PLANT_DRAW).
extern const int shops_plant_state, shops_plant_draw;
}

#endif
