// engine/rust/side_screens_rust.h - the Rust port, round 9, module side_screens (docs/future/rust-port.md,
// src/rust/notes/side_screens.md, 2026-12-17): the journal (screen 10, game/new_journal.cpp), the assess window (screen
// 20, game/new_assess.cpp), the tutorial hint boxes (game/new_tutorial.cpp) and the credits (screen 21,
// game/new_credits.cpp) also written in Rust (src/rust/pathfinding/src/side_screens.rs), for the 64-bit player build
// only. Not original source. Used only with RUST_SIDE_SCREENS (tools/link-build.mjs --rust / --rust-check, clang x64).
// With RUST_SIDE_SCREENS each of the 70 ported functions sits in a window that renames its definition to cpp_<name>;
// the calls inside the bodies keep the public names, which modern/rust_side_screens.cpp defines (forwarding to the Rust
// export rs_side_screens_<name>, or with RUST_SIDE_SCREENS_CHECK running both sides for the compared calls).
// credits_parse_table stays C++ (a TextFile local with a destructor). The units' data stays C++'s; the Rust reads it
// by its plain names. Everything the Rust calls in other C++ goes through the glue's extern "C" shims
// side_screens_cb_*.
#ifndef ENGINE_RUST_SIDE_SCREENS_RUST_H
#define ENGINE_RUST_SIDE_SCREENS_RUST_H

#include <stddef.h>
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"

class Character;

#ifdef _WIN64
// The layouts the Rust mirrors (side_screens.rs asserts the same numbers; tutorial_entry is asserted in the unit).
static_assert(sizeof(ui_button_def) == 0x40 && offsetof(ui_button_def, pos) == 0x24 && offsetof(ui_button_def, flags) == 0x3c,
              "side_screens_rust: ui_button_def");
static_assert(sizeof(screen_button_def) == 0x40 && offsetof(screen_button_def, pos) == 0x24
              && offsetof(screen_button_def, flags) == 0x3c, "side_screens_rust: screen_button_def");
static_assert(sizeof(ui_button_state) == 0x18 && offsetof(ui_button_state, bitmap) == 4 && offsetof(ui_button_state, x) == 8
              && offsetof(ui_button_state, w) == 0x10, "side_screens_rust: ui_button_state");
static_assert(sizeof(Color) == 4, "side_screens_rust: Color");
#endif

// The C++ reference bodies (the units compiled with RUST_SIDE_SCREENS).
void cpp_journal_load_bitmaps();
void cpp_journal_init();
void cpp_journal_update_list_scrollbar(int list);
void cpp_journal_select_quest(quest_info *quest);
void cpp_journal_update_desc_scrollbar();
void cpp_journal_leave();
bool cpp_journal_mouse_in_panel(int x, int y);
int cpp_journal_frame(int key);
int cpp_journal_handle_click(int key);
quest_info *cpp_journal_get_quest(int list, int n);
void cpp_journal_list_page_up(int list);
void cpp_journal_list_page_down(int list);
void cpp_journal_desc_page_up();
void cpp_journal_desc_page_down();
void cpp_journal_button_action(int button);
void cpp_journal_goto_shop_or_status();
void cpp_journal_goto_inventory();
void cpp_journal_list_scroll_up(int list);
void cpp_journal_list_scroll_down(int list);
void cpp_journal_desc_scroll_up();
void cpp_journal_desc_scroll_down();
void cpp_journal_update_buttons();
void cpp_journal_drag_scrollbar();
void cpp_journal_draw();
void cpp_journal_draw_quest_list();
void cpp_journal_draw_description();
void cpp_journal_draw_list_scrollbar(int list);
void cpp_journal_draw_desc_scrollbar();
void cpp_assess_load_bitmaps();
void cpp_assess_init(Character *target);
void cpp_assess_format_info(Character *target);
void cpp_assess_update_scrollbar();
void cpp_assess_leave();
int cpp_assess_frame(int key);
int cpp_assess_handle_click(int key);
void cpp_assess_page_up();
void cpp_assess_page_down();
void cpp_assess_button_action(int id);
void cpp_assess_scroll_up();
void cpp_assess_scroll_down();
void cpp_assess_update_buttons();
void cpp_assess_drag_scrollbar();
void cpp_assess_draw();
void cpp_assess_draw_text();
void cpp_assess_draw_scrollbar();
bool cpp_assess_mouse_in_panel(int x, int y);
void cpp_cmd_Ignore_tutorial();
bool cpp_tutorial_cond_basic_controls();
bool cpp_tutorial_cond_combat_part1();
bool cpp_tutorial_cond_combat_part2();
bool cpp_tutorial_cond_sewer_flece();
bool cpp_tutorial_cond_ring();
void cpp_tutorial_reset();
void cpp_tutorial_show(int entry);
void cpp_tutorial_close();
void cpp_tutorial_layout(int *x, int *y, int *w, int *h, int *offsets, int *lengths);
bool cpp_tutorial_ok_hit_test();
bool cpp_tutorial_frame(int key);
void cpp_tutorial_draw();
bool cpp_tutorial_is_active();
bool cpp_tutorial_mouse_in_panel(int x, int y);
void cpp_credits_init();
void cpp_credits_exit();
void cpp_credits_get_line_size(int *w, int *h, char *s);
void cpp_credits_leave();
bool cpp_credits_mouse_in_panel(int x, int y);
int cpp_credits_frame(int key);
void cpp_credits_finish();
void cpp_credits_draw();
int cpp_credits_draw_lines(int w, int y, char *s);

// The public names no header declares (the interface manager and the tutorial table declare them locally).
bool journal_mouse_in_panel(int x, int y);
bool credits_mouse_in_panel(int x, int y);
void cmd_Ignore_tutorial();
bool tutorial_cond_basic_controls();
bool tutorial_cond_combat_part1();
bool tutorial_cond_combat_part2();
bool tutorial_cond_sewer_flece();
bool tutorial_cond_ring();
void tutorial_layout(int *x, int *y, int *w, int *h, int *offsets, int *lengths);
bool tutorial_ok_hit_test();

// The function slots of the counters (the order of side_screens.rs's C_* constants), then two event slots.
enum {
    RS_SS_JOURNAL_LOAD_BITMAPS,
    RS_SS_JOURNAL_INIT,
    RS_SS_JOURNAL_UPDATE_LIST_SCROLLBAR,
    RS_SS_JOURNAL_SELECT_QUEST,
    RS_SS_JOURNAL_UPDATE_DESC_SCROLLBAR,
    RS_SS_JOURNAL_LEAVE,
    RS_SS_JOURNAL_MOUSE_IN_PANEL,
    RS_SS_JOURNAL_FRAME,
    RS_SS_JOURNAL_HANDLE_CLICK,
    RS_SS_JOURNAL_GET_QUEST,
    RS_SS_JOURNAL_LIST_PAGE_UP,
    RS_SS_JOURNAL_LIST_PAGE_DOWN,
    RS_SS_JOURNAL_DESC_PAGE_UP,
    RS_SS_JOURNAL_DESC_PAGE_DOWN,
    RS_SS_JOURNAL_BUTTON_ACTION,
    RS_SS_JOURNAL_GOTO_SHOP_OR_STATUS,
    RS_SS_JOURNAL_GOTO_INVENTORY,
    RS_SS_JOURNAL_LIST_SCROLL_UP,
    RS_SS_JOURNAL_LIST_SCROLL_DOWN,
    RS_SS_JOURNAL_DESC_SCROLL_UP,
    RS_SS_JOURNAL_DESC_SCROLL_DOWN,
    RS_SS_JOURNAL_UPDATE_BUTTONS,
    RS_SS_JOURNAL_DRAG_SCROLLBAR,
    RS_SS_JOURNAL_DRAW,
    RS_SS_JOURNAL_DRAW_QUEST_LIST,
    RS_SS_JOURNAL_DRAW_DESCRIPTION,
    RS_SS_JOURNAL_DRAW_LIST_SCROLLBAR,
    RS_SS_JOURNAL_DRAW_DESC_SCROLLBAR,
    RS_SS_ASSESS_LOAD_BITMAPS,
    RS_SS_ASSESS_INIT,
    RS_SS_ASSESS_FORMAT_INFO,
    RS_SS_ASSESS_UPDATE_SCROLLBAR,
    RS_SS_ASSESS_LEAVE,
    RS_SS_ASSESS_FRAME,
    RS_SS_ASSESS_HANDLE_CLICK,
    RS_SS_ASSESS_PAGE_UP,
    RS_SS_ASSESS_PAGE_DOWN,
    RS_SS_ASSESS_BUTTON_ACTION,
    RS_SS_ASSESS_SCROLL_UP,
    RS_SS_ASSESS_SCROLL_DOWN,
    RS_SS_ASSESS_UPDATE_BUTTONS,
    RS_SS_ASSESS_DRAG_SCROLLBAR,
    RS_SS_ASSESS_DRAW,
    RS_SS_ASSESS_DRAW_TEXT,
    RS_SS_ASSESS_DRAW_SCROLLBAR,
    RS_SS_ASSESS_MOUSE_IN_PANEL,
    RS_SS_CMD_IGNORE_TUTORIAL,
    RS_SS_TUTORIAL_COND_BASIC_CONTROLS,
    RS_SS_TUTORIAL_COND_COMBAT_PART1,
    RS_SS_TUTORIAL_COND_COMBAT_PART2,
    RS_SS_TUTORIAL_COND_SEWER_FLECE,
    RS_SS_TUTORIAL_COND_RING,
    RS_SS_TUTORIAL_RESET,
    RS_SS_TUTORIAL_SHOW,
    RS_SS_TUTORIAL_CLOSE,
    RS_SS_TUTORIAL_LAYOUT,
    RS_SS_TUTORIAL_OK_HIT_TEST,
    RS_SS_TUTORIAL_FRAME,
    RS_SS_TUTORIAL_DRAW,
    RS_SS_TUTORIAL_IS_ACTIVE,
    RS_SS_TUTORIAL_MOUSE_IN_PANEL,
    RS_SS_CREDITS_INIT,
    RS_SS_CREDITS_EXIT,
    RS_SS_CREDITS_GET_LINE_SIZE,
    RS_SS_CREDITS_LEAVE,
    RS_SS_CREDITS_MOUSE_IN_PANEL,
    RS_SS_CREDITS_FRAME,
    RS_SS_CREDITS_FINISH,
    RS_SS_CREDITS_DRAW,
    RS_SS_CREDITS_DRAW_LINES,
    RS_SS_COUNT,
    RS_SS_EV_SCROLL_DIV0 = RS_SS_COUNT,   // a scrollbar draw with a zero tile height (the C++ would crash)
    RS_SS_EV_DESC_LINE_RANGE,             // journal_draw_description past the 16 split lines (the C++ reads its stack)
    RS_SS_SLOTS
};

extern "C" {
extern unsigned long long rs_side_screens_counters[RS_SS_SLOTS];
extern int rs_side_screens_fault;
void rs_side_screens_journal_load_bitmaps();
void rs_side_screens_journal_init();
void rs_side_screens_journal_update_list_scrollbar(int list);
void rs_side_screens_journal_select_quest(void *quest);
void rs_side_screens_journal_update_desc_scrollbar();
void rs_side_screens_journal_leave();
bool rs_side_screens_journal_mouse_in_panel(int x, int y);
int rs_side_screens_journal_frame(int key);
int rs_side_screens_journal_handle_click(int key);
void *rs_side_screens_journal_get_quest(int list, int n);
void rs_side_screens_journal_list_page_up(int list);
void rs_side_screens_journal_list_page_down(int list);
void rs_side_screens_journal_desc_page_up();
void rs_side_screens_journal_desc_page_down();
void rs_side_screens_journal_button_action(int button);
void rs_side_screens_journal_goto_shop_or_status();
void rs_side_screens_journal_goto_inventory();
void rs_side_screens_journal_list_scroll_up(int list);
void rs_side_screens_journal_list_scroll_down(int list);
void rs_side_screens_journal_desc_scroll_up();
void rs_side_screens_journal_desc_scroll_down();
void rs_side_screens_journal_update_buttons();
void rs_side_screens_journal_drag_scrollbar();
void rs_side_screens_journal_draw();
void rs_side_screens_journal_draw_quest_list();
void rs_side_screens_journal_draw_description();
void rs_side_screens_journal_draw_list_scrollbar(int list);
void rs_side_screens_journal_draw_desc_scrollbar();
void rs_side_screens_assess_load_bitmaps();
void rs_side_screens_assess_init(void *target);
void rs_side_screens_assess_format_info(void *target);
void rs_side_screens_assess_update_scrollbar();
void rs_side_screens_assess_leave();
int rs_side_screens_assess_frame(int key);
int rs_side_screens_assess_handle_click(int key);
void rs_side_screens_assess_page_up();
void rs_side_screens_assess_page_down();
void rs_side_screens_assess_button_action(int id);
void rs_side_screens_assess_scroll_up();
void rs_side_screens_assess_scroll_down();
void rs_side_screens_assess_update_buttons();
void rs_side_screens_assess_drag_scrollbar();
void rs_side_screens_assess_draw();
void rs_side_screens_assess_draw_text();
void rs_side_screens_assess_draw_scrollbar();
bool rs_side_screens_assess_mouse_in_panel(int x, int y);
void rs_side_screens_cmd_Ignore_tutorial();
bool rs_side_screens_tutorial_cond_basic_controls();
bool rs_side_screens_tutorial_cond_combat_part1();
bool rs_side_screens_tutorial_cond_combat_part2();
bool rs_side_screens_tutorial_cond_sewer_flece();
bool rs_side_screens_tutorial_cond_ring();
void rs_side_screens_tutorial_reset();
void rs_side_screens_tutorial_show(int entry);
void rs_side_screens_tutorial_close();
void rs_side_screens_tutorial_layout(int *x, int *y, int *w, int *h, int *offsets, int *lengths);
bool rs_side_screens_tutorial_ok_hit_test();
bool rs_side_screens_tutorial_frame(int key);
void rs_side_screens_tutorial_draw();
bool rs_side_screens_tutorial_is_active();
bool rs_side_screens_tutorial_mouse_in_panel(int x, int y);
void rs_side_screens_credits_init();
void rs_side_screens_credits_exit();
void rs_side_screens_credits_get_line_size(int *w, int *h, char *s);
void rs_side_screens_credits_leave();
bool rs_side_screens_credits_mouse_in_panel(int x, int y);
int rs_side_screens_credits_frame(int key);
void rs_side_screens_credits_finish();
void rs_side_screens_credits_draw();
int rs_side_screens_credits_draw_lines(int w, int y, char *s);
}

#endif
