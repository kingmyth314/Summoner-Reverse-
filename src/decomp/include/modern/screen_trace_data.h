// screen_trace_data.h - the interface's .bss that the screen trace reads (moved here from modern/screen_trace.cpp on
// 2026-12-22, round 14 stage 1, so that the Rust writer's glue modern/rust_traces_a.cpp declares the same objects; the
// lines are unchanged). Not original source. FIXED_BUILD only.
#pragma once
#include <time.h>

// The interface manager's message box object (game/unnamed_interface_0x411270.cpp, D8603; its struct is the unit's
// own). In the 64-bit (MinGW) build a variable's name carries no type; the 32-bit clang build uses MSVC names, which
// do (?ui_message_box@@3Uui_message_box_state@@A), so the mirror of its layout has the unit's struct name.
struct ui_message_box_state {
    char title[0x21];
    char text[0x100];
    int x, y;
    int button_count;
    char button_labels[3][32];
    int hover_button;
};
extern ui_message_box_state ui_message_box;
// The screens' records (no header declares them): the main menu (game/new_mainmenu.cpp), the play menu
// (game/new_playmenu.cpp), the help pages (game/new_help.cpp).
extern ui_button_state mainmenu_buttons[13];
extern int mainmenu_mouse_mode;
extern int mainmenu_pressed_button;
extern ui_button_state playmenu_buttons[9];
extern int playmenu_mouse_mode;
extern int playmenu_pressed_button;
extern unsigned int playmenu_flags;
extern int help_page;
extern int help_paused_game;
extern int help_bkgrnd_bm;
extern int game_mouse_z;                // game/unnamed_dialogue_table_0x4feb50.cpp (no header declares it)

// ---- Round 8 (2026-12-17): the in-game screens' .bss, as the round's porters requested (src/rust/notes/<module>.md).
// A unit's own record types are mirrored here under the unit's own struct name (as ui_message_box_state above), so
// the declarations link in the 64-bit build (names without types) and in the 32-bit clang build (MSVC names with
// types) alike; no asm labels.
// Screen 1, the inventory (game/new_inventory.cpp); the item info popup is declared by its header.
extern int inventory_mouse_mode, inventory_pressed_button, inventory_selected_row, inventory_scroll_pos,
    inventory_row_count, inventory_scrollbar_x, inventory_scrollbar_y, inventory_scrollbar_w, inventory_scrollbar_h,
    inventory_item_action_count, inventory_item_actions[5], inventory_paused_game;
extern bool inventory_open_mode, inventory_scrollbar_visible, inventory_selection_is_list_row,
    inventory_item_action_enabled[5];
extern ui_button_state inventory_buttons[45];
// Screen 2, the status screen (game/new_status.cpp; its 0x14-byte row).
struct status_skill_entry {
    bool is_chain;
    int skill, base_level, level, pending;
};
extern status_skill_entry status_skill_entries[35];
extern ui_button_state status_buttons[21];
extern int status_mouse_mode, status_pressed_button, status_scroll_pos, status_num_skills, status_hover_row;
extern int status_skills_dirty, status_pending_screen;
extern unsigned int status_flags;
extern bool status_skill_buttons_shown, status_skill_button_side, status_skill_button_pressed, status_scrollbar_visible;
extern int status_thumb_x, status_thumb_y, status_thumb_w, status_thumb_h;
// Screen 4, the pickup window (game/new_pickup.cpp).
extern bool pickup_item_selected[16];
extern int pickup_mouse_mode, pickup_pressed_button, pickup_hover_item, pickup_scroll_pos;
extern int pickup_thumb_x, pickup_thumb_y, pickup_thumb_w, pickup_thumb_h;
extern unsigned int pickup_flags;
extern bool pickup_list_pressed, pickup_scrollbar_visible;
extern ui_button_state pickup_buttons[9];
extern container *pickup_container;
// Screens 6 and 5, the skills and the spells (game/new_skill.cpp, game/new_spell.cpp).
extern ui_button_state skills_buttons[49];
extern int skills_page, skills_mouse_mode, skills_pressed_button, skills_hover_row, skills_list_count, skills_list[7],
    skills_group_count, skills_groups[7], skills_popup_count, skills_popup_flags[16];
extern bool skills_popup_pending, skills_popup_enabled[16];
extern char *skills_popup_skills[16];
extern ui_button_state spells_buttons[49];
extern int spells_page, spells_mouse_mode, spells_pressed_button, spells_hover_row, spells_list_count, spells_list[7];
extern bool spells_popup_pending;
// Screen 7, the shop (game/new_buysell.cpp).
extern ui_button_state buysell_buttons[40];
extern int buysell_mode, buysell_scroll_pos, buysell_selected_item, buysell_hover_row, buysell_row_count,
    buysell_list_count, buysell_mouse_mode, buysell_pressed_button, buysell_paused_game, buysell_scrollbar_x,
    buysell_scrollbar_y, buysell_scrollbar_w, buysell_scrollbar_h;
extern bool buysell_scrollbar_visible;
extern shopkeeper *buysell_shop;
// Screen 13, the conversation panel (game/new_dialogue.cpp; the boxes are declared by conversation.h).
extern char dialogue_title[64];
extern ui_button_state dialogue_buttons[2];
extern bool dialogue_topic_box_built;
extern int dialogue_mode;
// The HUD (game/new_hud.cpp; every frame: its records persist under the other screens). Its two record types.
struct hud_portrait_slot {
    Character *character;
    int state;
    GameTimer timer;
    int species;
};
struct hud_drag_state {
    unsigned int active : 1, slot : 3, is_skill : 1, id : 27;
};
extern hud_portrait_slot hud_portrait_slots[5];
extern ui_button_state hud_buttons[62];
extern int hud_mouse_mode, hud_hover_button, hud_hot_button_hover, hud_hot_button_used, hud_selected_portrait,
    hud_portrait_count, hud_shown_camera_mode, hud_drag_icon_x, hud_drag_icon_y, hud_drag_icon_w, hud_drag_icon_h;
extern hud_drag_state hud_drag_flags;
extern float hud_pause_anim_time, hud_flash_paused_anim_time;
extern GameTimer hud_hot_button_timer, hud_death_timer, hud_camera_forced_timer, hud_camera_mode_timer;
// The interface core (game/unnamed_interface_0x411270.cpp, D8603): the choice popup's object (the unit's struct name,
// as the message box's) and the tooltip, the cutscene loading bar, the UI model lights, the leader marker.
struct ui_choice_popup_state {
    char  title[0x201];
    int   x, y, w, h;
    int   count;
    char *choices[16];
    int  *values;
    bool *enabled;
    int   hover;
};
extern ui_choice_popup_state ui_choice_popup;
extern int   ui_tooltip_rect_x, ui_tooltip_rect_y, ui_tooltip_rect_w, ui_tooltip_rect_h;
extern int   ui_tooltip_x, ui_tooltip_y, ui_tooltip_text_w, ui_tooltip_text_h;
extern char  ui_tooltip_text[64];
extern int   cutscene_loading_progress, cutscene_loading_total, ui_3d_light_count;
extern float leader_marker_phase;

// ---- Round 9 (2026-12-17, helper_trace): the menu and side screens' .bss (format 4). As round 8, a unit's own record
// types are mirrored here under the unit's own struct name; the fields are the porters' requests (R9 lead\requests.md).
// The blink phases (saveload_cursor_visible, automap_label_cursor_on) are hashed: they follow a RealtimeTimer, whose
// ticker advances by the frame time (vsdk/timestamp.cpp), so it is the virtual clock under FixedFrameTime. The save
// rows' file times are the file system's and differ between test folders and runs (repro-run.mjs dates repro.sav
// "now"): hashed only with [Debug] ScreenTraceSaveTimes=1; the "new savegame" row's time (time(), fixed under
// repeatable runs: modern_repro_time) always (src/rust/notes/screen_trace_r9.md). All are in the D lines.
// Screen 8, save and load (game/new_saveload.cpp; its 0x130-byte row).
struct saveload_entry {
    char filename[0x20];
    int level;
    int script;
    float level_time;
    time_t time;
    char name[0x100];
};
extern saveload_entry saveload_entries[32];
extern ui_button_state saveload_buttons[23];
extern int saveload_num_saves, saveload_scroll_pos, saveload_pressed_button, saveload_mouse_mode, saveload_hover_row,
    saveload_thumb_x, saveload_thumb_y, saveload_thumb_w, saveload_thumb_h, saveload_selected_row, saveload_thumbnail_bm;
extern unsigned int saveload_flags;
extern bool saveload_save_mode, saveload_editing_name, saveload_list_pressed, saveload_scrollbar_visible,
    saveload_cursor_visible;
extern char saveload_name_input[256];
// Screen 12, the options (game/new_options.cpp; SummonerOptions is summoner.h's).
extern SummonerOptions options_edit;
extern ui_button_state options_buttons[75];
extern int options_mouse_mode, options_pressed_button;
extern unsigned int options_flags;
// Screen 3, the level automap (game/new_automap.cpp; the labels are summoner/automap.h's).
extern ui_button_state automap_buttons[9];
extern int automap_label_w, automap_label_h, automap_saved_scroll_x, automap_saved_scroll_y, automap_label_edit_mode,
    automap_layer_w, automap_layer_h, automap_mouse_mode, automap_scroll_x, automap_scroll_y, automap_pressed_button,
    automap_selected_label, automap_hover_label, automap_label_screen_pos[32][2], automap_label_box_x,
    automap_label_box_y, automap_layer;
extern bool automap_centered, automap_on_player_layer, automap_label_editing, automap_label_cursor_on;
extern int automap_drag_start_mouse_x, automap_drag_start_mouse_y, automap_drag_start_scroll_x,
    automap_drag_start_scroll_y;
extern char automap_label_text[0x120];
extern float automap_scale_x, automap_scale_y;
// Screen 10, the journal (game/new_journal.cpp; quest_info is level_scripts.h's).
extern ui_button_state journal_buttons[19];
extern quest_info *journal_selected_quest, *journal_hover_quest;
extern int journal_desc_line_count, journal_desc_scrollbar_x, journal_desc_scrollbar_y, journal_desc_scrollbar_w,
    journal_desc_scrollbar_h, journal_mouse_mode, journal_pressed_button, journal_drag_scrollbar_index,
    journal_list_scroll_pos[2], journal_thumb_pos[2][2], journal_list_count[2], journal_desc_first_line,
    journal_list_scrollbar_size[2][2];
extern bool journal_list_scrollbar_visible[2], journal_desc_scrollbar_visible;
extern int journal_leave_flags;
// Screen 20, assess (game/new_assess.cpp; screen_button is ui_button_state, D99).
extern ui_button_state assess_buttons[7];
extern int assess_scrollbar_w, assess_scrollbar_h, assess_scrollbar_x, assess_scrollbar_y, assess_paused_game,
    assess_pressed_button, assess_scroll_pos, assess_line_count, assess_mouse_mode;
extern bool assess_scrollbar_visible;
extern char assess_text[256];
// Screen 21, the credits (game/new_credits.cpp).
extern int credits_left_align, credits_line_count, credits_bkgrnd_bm;
extern char *credits_lines;
extern float credits_scroll_y;
extern RealtimeTimer credits_timer;
// The tutorial hint (game/new_tutorial.cpp; over the HUD, every frame while shown). Its 0x24-byte entry.
struct tutorial_str_ref;
struct tutorial_entry {
    bool (*cond)();
    tutorial_str_ref *pages;
    int num_pages;
    int level;
    int script;
    int screen;
    int x, y, w;
};
extern tutorial_entry tutorial_entries[5];
extern tutorial_entry *tutorial_current;
extern int tutorial_page;
extern bool tutorial_was_paused;
