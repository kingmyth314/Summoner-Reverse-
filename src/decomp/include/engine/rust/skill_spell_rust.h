// engine/rust/skill_spell_rust.h - the Rust port, round 8, module skill_spell (docs/future/rust-port.md,
// src/rust/notes/skill_spell.md, 2026-12-17): the skill and spell screens also written in Rust
// (src/rust/pathfinding/src/skill_spell.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_SKILL_SPELL (tools/link-build.mjs --rust / --rust-check, clang x64).
//   - the Skills roll-out, screen 6 (game/new_skill.cpp, 0x427240-0x42984f): 39 functions;
//   - the Spells roll-out, screen 5 (game/new_spell.cpp, 0x429850-0x42b1b7): 39 functions (spells_leave folded).
// With RUST_SKILL_SPELL each function sits in a window that renames its definition to cpp_<name>; the calls inside the
// bodies keep the public names, which modern/rust_skill_spell.cpp defines (forwarding to the Rust export
// rs_skill_spell_<name>, or with RUST_SKILL_SPELL_CHECK running both sides for the compared calls). The units' data
// stays C++'s; the Rust reads it by its plain names. Everything the Rust calls in other C++ goes through the extern "C"
// shims skill_spell_cb_* of the glue.
#ifndef ENGINE_RUST_SKILL_SPELL_RUST_H
#define ENGINE_RUST_SKILL_SPELL_RUST_H

#include <stddef.h>
#include "summoner/interface/interface.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/spells/spells.h"
#include "vsdk/math/vector.h"

class Character;

#ifdef _WIN64
// The layouts the Rust mirrors (skill_spell.rs asserts or uses the same numbers).
static_assert(sizeof(ui_button_def) == 0x40 && offsetof(ui_button_def, pos) == 0x24 && offsetof(ui_button_def, flags) == 0x3c,
              "skill_spell_rust: ui_button_def");
static_assert(sizeof(ui_button_state) == 0x18 && offsetof(ui_button_state, bitmap) == 4 && offsetof(ui_button_state, x) == 8
              && offsetof(ui_button_state, w) == 0x10, "skill_spell_rust: ui_button_state");
static_assert(sizeof(skill_info) == 0x48 && offsetof(skill_info, name) == 0 && offsetof(skill_info, ap_cost) == 8
              && offsetof(skill_info, group) == 0x18 && offsetof(skill_info, spell) == 0x1c
              && offsetof(skill_info, display_name) == 0x20 && offsetof(skill_info, flags) == 0x28
              && offsetof(skill_info, description) == 0x38 && offsetof(skill_info, use_description) == 0x40,
              "skill_spell_rust: skill_info");
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, spell_class) == 0 && offsetof(spell_info, variation) == 0x78
              && offsetof(spell_info, cost) == 0x7c && offsetof(spell_info, skill) == 0x80 && offsetof(spell_info, flags) == 0x9c
              && offsetof(spell_info, target_radius) == 0xa4, "skill_spell_rust: spell_info");
static_assert(sizeof(vector3) == 12, "skill_spell_rust: vector3 (three floats, copied by the Rust)");
#endif

// The C++ reference bodies (the units compiled with RUST_SKILL_SPELL).
void cpp_skills_load_bitmaps();
void cpp_skills_init();
int  cpp_skills_count_in_group(int group);
void cpp_skills_update_species_tab();
void cpp_skills_count_page();
void cpp_skills_set_page(int page);
void cpp_skills_select_first_page();
void cpp_skills_leave();
int  cpp_skills_frame(int key);
void cpp_skills_update_member_buttons();
int  cpp_skills_handle_click(int key);
bool cpp_skills_row_hit_icon(int row);
bool cpp_skills_row_hit_text(int row);
void cpp_skills_category_tooltip(int button);
void cpp_skills_show_tooltip(int row, bool icon);
void cpp_skills_update_buttons();
void cpp_skills_button_action(int button);
void cpp_skills_goto_spells();
void cpp_skills_page0();
void cpp_skills_page1();
void cpp_skills_page2();
void cpp_skills_page3();
void cpp_skills_page4();
void cpp_skills_page5();
void cpp_skills_handle_mouse();
void cpp_skills_build_summon_menu();
void cpp_skills_build_aimed_attack_menu();
bool cpp_skills_row_hit(int row);
void cpp_skills_release_drag();
int  cpp_skills_summon_popup_frame(int key);
int  cpp_skills_aimed_attack_popup_frame(int key);
void cpp_skills_draw();
void cpp_skills_draw_list();
void cpp_skills_refresh_for_character();
int  cpp_skills_get_panel_width();
bool cpp_skills_mouse_in_panel(int x, int y);
bool cpp_skill_is_usable(int skill, Character *c);
bool cpp_skill_is_available(int skill, Character *c);
bool cpp_character_use_skill(int skill, void *target, Character *user);
void cpp_spells_load_bitmaps();
void cpp_spells_init();
void cpp_spells_leave();
void cpp_spells_update_species_tab();
void cpp_spells_count_page();
void cpp_spells_set_page(int page);
void cpp_spells_select_first_page();
int  cpp_spells_frame(int key);
void cpp_spells_update_member_buttons();
int  cpp_spells_handle_click(int key);
bool cpp_spells_row_hit_icon(int row);
bool cpp_spells_row_hit_text(int row);
void cpp_spells_category_tooltip(int button);
void cpp_spells_show_tooltip(int row, bool icon);
void cpp_spells_update_buttons();
void cpp_spells_button_action(int button);
void cpp_spells_goto_skills();
void cpp_ui_party_prev();
void cpp_ui_party_next();
void cpp_spells_page0();
void cpp_spells_page1();
void cpp_spells_page2();
void cpp_spells_page3();
void cpp_spells_page4();
void cpp_spells_page5();
void cpp_spells_handle_mouse();
bool cpp_spells_row_hit(int row);
void cpp_spells_release_drag();
void cpp_spells_draw();
void cpp_spells_draw_list();
void cpp_spells_refresh_for_character();
int  cpp_spells_get_panel_width();
bool cpp_spells_mouse_in_panel(int x, int y);
bool cpp_character_can_cast_now(Character *c);
bool cpp_spell_is_usable(int spell, Character *c, bool ignore_cost);
int  cpp_spells_count_in_group(int group);
void cpp_character_cast_spell(int spell, Character *c);
void cpp_character_use_skill_on(int spell, Character *target, int priority, Character *user);
void cpp_character_cast_at_point(int spell, vector3 *pos, int layer, int priority, Character *c);

// spells_leave has no header declaration (interface_set_screen declares it locally).
void spells_leave();

// The function slots of the counters (the order of skill_spell.rs's C_* constants).
enum {
    RS_SKILL_SPELL_SKILLS_LOAD_BITMAPS, RS_SKILL_SPELL_SKILLS_INIT, RS_SKILL_SPELL_SKILLS_COUNT_IN_GROUP,
    RS_SKILL_SPELL_SKILLS_UPDATE_SPECIES_TAB, RS_SKILL_SPELL_SKILLS_COUNT_PAGE, RS_SKILL_SPELL_SKILLS_SET_PAGE,
    RS_SKILL_SPELL_SKILLS_SELECT_FIRST_PAGE, RS_SKILL_SPELL_SKILLS_LEAVE, RS_SKILL_SPELL_SKILLS_FRAME,
    RS_SKILL_SPELL_SKILLS_UPDATE_MEMBER_BUTTONS, RS_SKILL_SPELL_SKILLS_HANDLE_CLICK, RS_SKILL_SPELL_SKILLS_ROW_HIT_ICON,
    RS_SKILL_SPELL_SKILLS_ROW_HIT_TEXT, RS_SKILL_SPELL_SKILLS_CATEGORY_TOOLTIP, RS_SKILL_SPELL_SKILLS_SHOW_TOOLTIP,
    RS_SKILL_SPELL_SKILLS_UPDATE_BUTTONS, RS_SKILL_SPELL_SKILLS_BUTTON_ACTION, RS_SKILL_SPELL_SKILLS_GOTO_SPELLS,
    RS_SKILL_SPELL_SKILLS_PAGE0, RS_SKILL_SPELL_SKILLS_PAGE1, RS_SKILL_SPELL_SKILLS_PAGE2, RS_SKILL_SPELL_SKILLS_PAGE3,
    RS_SKILL_SPELL_SKILLS_PAGE4, RS_SKILL_SPELL_SKILLS_PAGE5, RS_SKILL_SPELL_SKILLS_HANDLE_MOUSE,
    RS_SKILL_SPELL_SKILLS_BUILD_SUMMON_MENU, RS_SKILL_SPELL_SKILLS_BUILD_AIMED_ATTACK_MENU, RS_SKILL_SPELL_SKILLS_ROW_HIT,
    RS_SKILL_SPELL_SKILLS_RELEASE_DRAG, RS_SKILL_SPELL_SKILLS_SUMMON_POPUP_FRAME, RS_SKILL_SPELL_SKILLS_AIMED_ATTACK_POPUP_FRAME,
    RS_SKILL_SPELL_SKILLS_DRAW, RS_SKILL_SPELL_SKILLS_DRAW_LIST, RS_SKILL_SPELL_SKILLS_REFRESH_FOR_CHARACTER,
    RS_SKILL_SPELL_SKILLS_GET_PANEL_WIDTH, RS_SKILL_SPELL_SKILLS_MOUSE_IN_PANEL, RS_SKILL_SPELL_SKILL_IS_USABLE,
    RS_SKILL_SPELL_SKILL_IS_AVAILABLE, RS_SKILL_SPELL_CHARACTER_USE_SKILL,
    RS_SKILL_SPELL_SPELLS_LOAD_BITMAPS, RS_SKILL_SPELL_SPELLS_INIT, RS_SKILL_SPELL_SPELLS_LEAVE,
    RS_SKILL_SPELL_SPELLS_UPDATE_SPECIES_TAB, RS_SKILL_SPELL_SPELLS_COUNT_PAGE, RS_SKILL_SPELL_SPELLS_SET_PAGE,
    RS_SKILL_SPELL_SPELLS_SELECT_FIRST_PAGE, RS_SKILL_SPELL_SPELLS_FRAME, RS_SKILL_SPELL_SPELLS_UPDATE_MEMBER_BUTTONS,
    RS_SKILL_SPELL_SPELLS_HANDLE_CLICK, RS_SKILL_SPELL_SPELLS_ROW_HIT_ICON, RS_SKILL_SPELL_SPELLS_ROW_HIT_TEXT,
    RS_SKILL_SPELL_SPELLS_CATEGORY_TOOLTIP, RS_SKILL_SPELL_SPELLS_SHOW_TOOLTIP, RS_SKILL_SPELL_SPELLS_UPDATE_BUTTONS,
    RS_SKILL_SPELL_SPELLS_BUTTON_ACTION, RS_SKILL_SPELL_SPELLS_GOTO_SKILLS, RS_SKILL_SPELL_UI_PARTY_PREV,
    RS_SKILL_SPELL_UI_PARTY_NEXT, RS_SKILL_SPELL_SPELLS_PAGE0, RS_SKILL_SPELL_SPELLS_PAGE1, RS_SKILL_SPELL_SPELLS_PAGE2,
    RS_SKILL_SPELL_SPELLS_PAGE3, RS_SKILL_SPELL_SPELLS_PAGE4, RS_SKILL_SPELL_SPELLS_PAGE5, RS_SKILL_SPELL_SPELLS_HANDLE_MOUSE,
    RS_SKILL_SPELL_SPELLS_ROW_HIT, RS_SKILL_SPELL_SPELLS_RELEASE_DRAG, RS_SKILL_SPELL_SPELLS_DRAW,
    RS_SKILL_SPELL_SPELLS_DRAW_LIST, RS_SKILL_SPELL_SPELLS_REFRESH_FOR_CHARACTER, RS_SKILL_SPELL_SPELLS_GET_PANEL_WIDTH,
    RS_SKILL_SPELL_SPELLS_MOUSE_IN_PANEL, RS_SKILL_SPELL_CHARACTER_CAN_CAST_NOW, RS_SKILL_SPELL_SPELL_IS_USABLE,
    RS_SKILL_SPELL_SPELLS_COUNT_IN_GROUP, RS_SKILL_SPELL_CHARACTER_CAST_SPELL, RS_SKILL_SPELL_CHARACTER_USE_SKILL_ON,
    RS_SKILL_SPELL_CHARACTER_CAST_AT_POINT,
    RS_SKILL_SPELL_COUNT
};

extern "C" {
extern unsigned long long rs_skill_spell_counters[RS_SKILL_SPELL_COUNT];
void rs_skill_spell_skills_load_bitmaps();
void rs_skill_spell_skills_init();
int  rs_skill_spell_skills_count_in_group(int group);
void rs_skill_spell_skills_update_species_tab();
void rs_skill_spell_skills_count_page();
void rs_skill_spell_skills_set_page(int page);
void rs_skill_spell_skills_select_first_page();
void rs_skill_spell_skills_leave();
int  rs_skill_spell_skills_frame(int key);
void rs_skill_spell_skills_update_member_buttons();
int  rs_skill_spell_skills_handle_click(int key);
bool rs_skill_spell_skills_row_hit_icon(int row);
bool rs_skill_spell_skills_row_hit_text(int row);
void rs_skill_spell_skills_category_tooltip(int button);
void rs_skill_spell_skills_show_tooltip(int row, bool icon);
void rs_skill_spell_skills_update_buttons();
void rs_skill_spell_skills_button_action(int button);
void rs_skill_spell_skills_goto_spells();
void rs_skill_spell_skills_page0();
void rs_skill_spell_skills_page1();
void rs_skill_spell_skills_page2();
void rs_skill_spell_skills_page3();
void rs_skill_spell_skills_page4();
void rs_skill_spell_skills_page5();
void rs_skill_spell_skills_handle_mouse();
void rs_skill_spell_skills_build_summon_menu();
void rs_skill_spell_skills_build_aimed_attack_menu();
bool rs_skill_spell_skills_row_hit(int row);
void rs_skill_spell_skills_release_drag();
int  rs_skill_spell_skills_summon_popup_frame(int key);
int  rs_skill_spell_skills_aimed_attack_popup_frame(int key);
void rs_skill_spell_skills_draw();
void rs_skill_spell_skills_draw_list();
void rs_skill_spell_skills_refresh_for_character();
int  rs_skill_spell_skills_get_panel_width();
bool rs_skill_spell_skills_mouse_in_panel(int x, int y);
bool rs_skill_spell_skill_is_usable(int skill, Character *c);
bool rs_skill_spell_skill_is_available(int skill, Character *c);
bool rs_skill_spell_character_use_skill(int skill, void *target, Character *user);
void rs_skill_spell_spells_load_bitmaps();
void rs_skill_spell_spells_init();
void rs_skill_spell_spells_leave();
void rs_skill_spell_spells_update_species_tab();
void rs_skill_spell_spells_count_page();
void rs_skill_spell_spells_set_page(int page);
void rs_skill_spell_spells_select_first_page();
int  rs_skill_spell_spells_frame(int key);
void rs_skill_spell_spells_update_member_buttons();
int  rs_skill_spell_spells_handle_click(int key);
bool rs_skill_spell_spells_row_hit_icon(int row);
bool rs_skill_spell_spells_row_hit_text(int row);
void rs_skill_spell_spells_category_tooltip(int button);
void rs_skill_spell_spells_show_tooltip(int row, bool icon);
void rs_skill_spell_spells_update_buttons();
void rs_skill_spell_spells_button_action(int button);
void rs_skill_spell_spells_goto_skills();
void rs_skill_spell_ui_party_prev();
void rs_skill_spell_ui_party_next();
void rs_skill_spell_spells_page0();
void rs_skill_spell_spells_page1();
void rs_skill_spell_spells_page2();
void rs_skill_spell_spells_page3();
void rs_skill_spell_spells_page4();
void rs_skill_spell_spells_page5();
void rs_skill_spell_spells_handle_mouse();
bool rs_skill_spell_spells_row_hit(int row);
void rs_skill_spell_spells_release_drag();
void rs_skill_spell_spells_draw();
void rs_skill_spell_spells_draw_list();
void rs_skill_spell_spells_refresh_for_character();
int  rs_skill_spell_spells_get_panel_width();
bool rs_skill_spell_spells_mouse_in_panel(int x, int y);
bool rs_skill_spell_character_can_cast_now(Character *c);
bool rs_skill_spell_spell_is_usable(int spell, Character *c, bool ignore_cost);
int  rs_skill_spell_spells_count_in_group(int group);
void rs_skill_spell_character_cast_spell(int spell, Character *c);
void rs_skill_spell_character_use_skill_on(int spell, Character *target, int priority, Character *user);
void rs_skill_spell_character_cast_at_point(int spell, vector3 *pos, int layer, int priority, Character *c);
}

#endif
