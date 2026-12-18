// screen_trace.cpp - the interface's screen-state trace (round 5 pilot "mainmenu", 2026-12-15; src/rust/notes/mainmenu.md;
// hardened in round 6 by ui_screens, 2026-12-16, src/rust/notes/ui_screens.md). Not original source. The 64-bit host only
// (FIXED_BUILD and MODERN_BUILD); called once per frame from exp_frame_end (experimental/exp_hooks.cpp), after the
// state's frame ran and before FrameEnd.
//
// [Debug] ScreenTrace=1 (off by default; with it off this file does nothing, not even open a file): one line per game
// frame from the first epoch on (a save load, experimental/repro.cpp; the same frame numbers as the StateTrace of
// modern/repro.cpp), in agent\screentrace.txt (or [Debug] ScreenTraceFile, relative to the game folder):
//     S <frame> st <game state> scr <screen> m <mouse x>,<mouse y> h <hash>
// The hash (FNV-1a, 64 bits) covers the interface's state, read by member, never a pointer or a clock:
//   - the game state and its pending flag, the screen (interface_cur_screen), the mouse (game_mouse_x / _y / _z);
//   - the focused VSDK gadget (ui_current_gadget: none, or its kind, rectangle, hidden and disabled bytes);
//   - the popups: the message box (flags, mouse mode, title, text, position, button labels, hovered button), the
//     choice popup (flags, mouse mode), the tooltip flag, ui_input_locked;
//   - the current screen's own state: the main menu (screen 14: mouse mode, pressed button, the 13 button records with
//     flags, bitmap by file name, position, size), the play menu (screen 9: mouse mode, pressed button, flags, the 9
//     records) and the help pages (screen 22: page, pause flags, background bitmap by file name). A later screen port
//     adds its own part here (st_screen_hash / st_screen_dump).
// Whenever the hash differs from the previous frame's (and every ScreenTraceEvery frames, default 0 = never, and every
// frame from ScreenTraceDumpFrom to ScreenTraceDumpTo), the readable fields follow as "D <frame> ..." lines, so that
// tools/screen-trace-diff.mjs can name the field that differs: a frame's state is that of the last D lines at or
// before it. ScreenTraceLast=N: no lines after frame N. ScreenTraceBeforeEpoch=1: also the frames before the first
// epoch (epoch 0; their frame numbers depend on load times, so two runs only line up after an epoch).
//
// [Debug] ScreenTraceDraws=1 (off by default; needs ScreenTrace=1) adds the 2D draws of the interface: every call of
// the widescreen wrappers (experimental/widescreen.cpp: ui_gr_string, ui_gr_bitmap, ui_gr_bitmap_ex,
// ui_gr_bitmap_stretched, ui_gr_bitmap_float, ui_gr_rect, ui_gr_line, gr::ui_set_clip) in the frame, reported through
// the hook pointer exp_ui_draw_hook that this file defines and sets (round 6; the round-5 pilot patched the wrappers'
// code instead): kind, the integer and float arguments, the shift the wrapper applies, the mode, the current colour
// (gr_color) and the string or the bitmap's file name. As a second hash on the S line ("d <hash> n <count>") and as
// "D <frame> W <i> ..." lines when either hash changed. ScreenTraceDrawsSkip=N (default 2): the draws of the first N
// frames of each epoch are not hashed ("d - n -"): the load's last loading-screen draw falls into one of them and
// depends on how long the load took (mainmenu.md, "Frame 1 of the check build"). Text drawn by gr_string directly,
// outside the interface's wrappers, is not seen (Inferred from the code, 2026-12-15).
//
// Format 2 (2026-12-16): the header "# screentrace 2"; the W lines carry "rgba", the shift "sh" and "f" floats; the
// kinds float, rect, line and clip are new; screens 9 and 22. tools/screen-trace-diff.mjs refuses to compare two
// different formats.
//
// Format 3 (2026-12-17, round 8: the porters' requests, applied by the lead's trace helper): screens 1 (inventory, and
// the item info popup "IP" / "B101" whenever it is shown, also over the shop), 2 (status, "S2" / "R2"), 4 (pickup),
// 5 and 6 (spells, skills), 7 (shop), 13 (conversation: "S13", "X13 <box>", "E13 <topic>"); and in every frame the
// VSDK window list ("WN <i>"), the HUD ("H0", "P0 <slot>", "B0 <i>") and the interface core ("U0", "C0 head",
// "C0 <k>"). Strings are hashed by content, pointers by validity or handle, timers by validity, floats by bits,
// bitmaps by file name.
//
// Format 4 (2026-12-17, round 9, helper_trace; src/rust/notes/screen_trace_r9.md): screens 3 (the level automap: "S3",
// its labels "L3 <i>", "B3"), 8 (save and load: "S8", the rows "R8 <i>", "B8"), 10 (journal: "S10", "B10"), 12
// (options: "S12", the edited values "O12", "B12"), 20 (assess: "S20", "B20"), 21 (credits: "S21"); and whenever shown
// the tutorial hint ("T0"), and every frame on the world map (cur_level_index 4: "WM", the markers "WL <i>"). Left out
// of the hash: the blink phases (RealtimeTimers) and the save rows' times (printed in R8 as "t", not hashed).
#ifdef FIXED_BUILD

#include <windows.h>
#include <stdio.h>
#include <string.h>
#include "modern/modern.h"
#include "experimental/experimental.h"
#include "vsdk/gr/gr.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/ui/ui.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/unnamed_item_info_popup_0x418580.h"
#include "summoner/interface/new_pickup.h"
#include "vsdk/ui/window.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/conversation.h"
#include "vsdk/os/timestamp.h"
#include "summoner/automap.h"
#include "summoner/unnamed_worldmap_automap_0x42f1e0.h"
#include "summoner/interface/new_automap.h"
#include "summoner/interface/new_tutorial.h"
#include "summoner/multi/multisave.h"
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

static int st_on = -1;          // -1: the keys not read yet
static int st_save_times;       // [Debug] ScreenTraceSaveTimes: also hash the save rows' file times
static FILE *st_file;
static char st_path[MAX_PATH];
static int st_every, st_from, st_to, st_last, st_before_epoch, st_draws_skip;
static int st_epoch_seen = -1, st_epoch_frames;
static unsigned long long st_prev_hash, st_prev_draw_hash;
static bool st_have_prev;

struct st_hasher {
    unsigned long long h;
    void bytes(const void *p, size_t n)
    {
        const unsigned char *b = (const unsigned char *)p;
        for (size_t i = 0; i < n; i++)
            h = (h ^ b[i]) * 1099511628211ull;
    }
    void i(int v) { bytes(&v, sizeof v); }
    void s(const char *t, size_t max)
    {
        // memchr, not strnlen: the 32-bit clang build uses VC6's headers, which have no strnlen (as modern/agent.cpp).
        const char *z = t ? (const char *)memchr(t, 0, max) : 0;
        size_t n = t ? (z ? (size_t)(z - t) : max) : 0;
        i((int)n);
        bytes(t, n);
    }
};

static const char *bm_name(int bm)
{
    if (bm < 0 || bm >= MAX_BITMAPS)
        return "-";
    const char *n = bm_get_filename(bm);
    return n ? n : "?";
}

// A string for the D lines: printable, no spaces (so the line splits on white space), at most max characters.
static void st_word(char *out, size_t cap, const char *t, size_t max)
{
    size_t k = 0;
    if (t)
        for (size_t j = 0; t[j] && j < max && k + 1 < cap; j++) {
            unsigned char c = (unsigned char)t[j];
            out[k++] = (c <= ' ' || c >= 0x7f) ? '_' : (char)c;
        }
    if (k == 0 && k + 1 < cap)
        out[k++] = '~';
    out[k] = 0;
}

// ---- The screens' own state -------------------------------------------------------------------------------------------

static void st_hash_buttons(st_hasher &x, const ui_button_state *b, int n)
{
    for (int k = 0; k < n; k++, b++) {
        x.i(b->flags);
        x.s(bm_name(b->bitmap), 64);
        x.i(b->x); x.i(b->y); x.i(b->w); x.i(b->h);
    }
}

static void st_dump_buttons(FILE *f, int frame, int screen, const ui_button_state *b, int n)
{
    for (int k = 0; k < n; k++, b++) {
        char nm[80];
        st_word(nm, sizeof nm, bm_name(b->bitmap), 64);
        fprintf(f, "D %d B%d %d flags %x bm %s rect %d,%d,%d,%d\n", frame, screen, k, b->flags, nm, b->x, b->y, b->w, b->h);
    }
}

// A float's bits, for the D lines (never through a printf conversion that could round).
static unsigned st_fbits(float v)
{
    unsigned u;
    memcpy(&u, &v, sizeof u);
    return u;
}

// Comma-separated ints for the D lines (one word).
static const char *st_ints(char *out, size_t cap, const int *v, int n)
{
    size_t k = 0;
    out[0] = 0;
    for (int j = 0; j < n && k + 16 < cap; j++)
        k += (size_t)_snprintf(out + k, cap - k, "%s%d", j ? "," : "", v[j]);
    return out;
}

// Screen 13: one of the two conversation boxes (the scroll as its bits; the timer, a clock reading, left out).
static void st_hash_box(st_hasher &x, const dialogue_box_base &b)
{
    x.i(b.x); x.i(b.y); x.i(b.w); x.i(b.lines);
    x.bytes(&b.scroll, 4);
    x.i(b.scroll_target); x.i(b.text_height); x.i(b.first); x.i(b.count);
}

// The pickup window's container, by its item count (never the pointer).
static int st_pickup_items()
{
    return pickup_container ? pickup_container->num_items : -1;
}

static const char *st_shop_name()
{
    return buysell_shop && buysell_shop->name ? buysell_shop->name : "-";
}

static const char *st_popup_item_name()
{
    return item_info_popup_item && item_info_popup_item->type && item_info_popup_item->type->name
               ? item_info_popup_item->type->name : "-";
}

// ---- Round 9 (format 4): the menu and side screens ---------------------------------------------------------------------
static int st_quest_index(const quest_info *q)
{
    return q ? (int)(q - quest_table) : -1;   // by index into quest_table, never the pointer
}

static int st_tutorial_index()
{
    return tutorial_current ? (int)(tutorial_current - tutorial_entries) : -1;
}

static int st_saveload_rows()
{
    return saveload_num_saves < 0 ? 0 : saveload_num_saves > 32 ? 32 : saveload_num_saves;
}

static int st_automap_labels()
{
    return automap_num_labels < 0 ? 0 : automap_num_labels > AUTOMAP_MAX_LABELS ? AUTOMAP_MAX_LABELS : automap_num_labels;
}

// The credits text: the first credits_line_count strings of credits_lines (each counted line wrote at least one
// string, so the walk stays inside what credits_parse_table wrote). As one 32-bit fold of its own FNV hash.
static int st_credits_text_hash()
{
    st_hasher x = { 1469598103934665603ull };
    const char *p = credits_lines;
    for (int k = 0; p && k < credits_line_count && p < credits_lines + 0x2000; k++) {
        const char *z = (const char *)memchr(p, 0, (size_t)(credits_lines + 0x2000 - p));
        size_t n = z ? (size_t)(z - p) : (size_t)(credits_lines + 0x2000 - p);
        x.i((int)n);
        x.bytes(p, n);
        p += n + 1;
    }
    return (int)(x.h ^ (x.h >> 32));
}

static void st_hash_options(st_hasher &x, const SummonerOptions &o)
{
    x.bytes(&o.sfx_volume, 4); x.bytes(&o.music_volume, 4);
    x.i(o.eax); x.i(o.invert_camera); x.i(o.unk_0a); x.i(o.unk_0b); x.i(o.combat_flag); x.i(o.solo_confirm);
    x.i(o.dialogue_camera); x.i(o.detail_14); x.i(o.detail_18); x.i(o.texture_quality); x.i(o.lightmaps_off);
    x.i(o.cfg_21); x.i(o.detail_24); x.i(o.fog_quality); x.i(o.antialias); x.bytes(&o.gamma_correction, 4);
    x.i(o.cfg_34); x.bytes(&o.camera_speed, 4); x.i(o.cfg_3c);
}

// Every frame on the world map (cur_level_index 4: worldmap_frame runs from interface_frame on the HUD).
static void st_hash_worldmap(st_hasher &x)
{
    x.i(0x4d0);
    x.bytes(&worldmap_center_x, 4); x.bytes(&worldmap_center_y, 4);
    x.i(worldmap_show_locations ? 1 : 0);
    x.s(bm_name(worldmap_overlay_bm), 64);
    for (int k = 0; k < WORLDMAP_NUM_LOCATIONS; k++) {
        const worldmap_location &l = worldmap_locations[k];
        x.i((int)l.flags); x.i(l.nav != 0);
        x.bytes(&l.scale, 4); x.bytes(&l.angle, 4); x.bytes(&l.x, 4); x.bytes(&l.y, 4);
        x.bytes(&l.label_x, 4); x.bytes(&l.label_y, 4); x.i(l.label_w); x.i(l.label_h);
        x.s(l.name ? l.name : "", 64);
    }
}

static void st_dump_worldmap(FILE *f, int frame)
{
    fprintf(f, "D %d WM center %08x,%08x show %d\n", frame, st_fbits(worldmap_center_x), st_fbits(worldmap_center_y),
            worldmap_show_locations ? 1 : 0);
    for (int k = 0; k < WORLDMAP_NUM_LOCATIONS; k++) {
        const worldmap_location &l = worldmap_locations[k];
        char nm[80];
        st_word(nm, sizeof nm, l.name, 64);
        fprintf(f, "D %d WL %d flags %x nav %d scale %08x angle %08x at %08x,%08x label %08x,%08x,%d,%d name %s\n", frame,
                k, l.flags, l.nav != 0, st_fbits(l.scale), st_fbits(l.angle), st_fbits(l.x), st_fbits(l.y),
                st_fbits(l.label_x), st_fbits(l.label_y), l.label_w, l.label_h, nm);
    }
}

static void st_screen_hash(st_hasher &x)
{
    switch (interface_cur_screen) {
    case 3: {
        x.i(automap_mouse_mode); x.i(automap_pressed_button); x.i(automap_scroll_x); x.i(automap_scroll_y);
        x.i(automap_saved_scroll_x); x.i(automap_saved_scroll_y); x.i(automap_layer); x.i(automap_layer_w);
        x.i(automap_layer_h); x.i(automap_centered ? 1 : 0); x.i(automap_on_player_layer ? 1 : 0);
        x.bytes(&automap_scale_x, 4); x.bytes(&automap_scale_y, 4);
        x.i(automap_selected_label); x.i(automap_hover_label); x.i(automap_label_edit_mode);
        x.i(automap_label_editing ? 1 : 0); x.s(automap_label_text, sizeof automap_label_text);
        x.i(automap_label_cursor_on ? 1 : 0);
        x.i(automap_drag_start_mouse_x); x.i(automap_drag_start_mouse_y);
        x.i(automap_drag_start_scroll_x); x.i(automap_drag_start_scroll_y);
        x.i(Map_mask ? 1 : 0); x.i(Map_grid ? 1 : 0); x.i(Show_coordinates ? 1 : 0);
        x.i(automap_label_w); x.i(automap_label_h); x.i(automap_label_box_x); x.i(automap_label_box_y);
        int n = st_automap_labels();
        x.i(n);
        for (int k = 0; k < n; k++) {
            const automap_label &l = automap_labels[k];
            x.i(l.type); x.bytes(&l.x, 4); x.bytes(&l.z, 4); x.i(l.layer); x.s(l.text, sizeof l.text);
            x.i(automap_label_screen_pos[k][0]); x.i(automap_label_screen_pos[k][1]);
        }
        st_hash_buttons(x, automap_buttons, 9);
        break;
    }
    case 8: {
        x.i(saveload_save_mode ? 1 : 0); x.i((int)saveload_flags); x.i(saveload_mouse_mode);
        x.i(saveload_pressed_button); x.i(saveload_scroll_pos); x.i(saveload_selected_row); x.i(saveload_hover_row);
        x.i(saveload_num_saves); x.i(saveload_editing_name ? 1 : 0); x.i(saveload_list_pressed ? 1 : 0);
        x.i(saveload_scrollbar_visible ? 1 : 0); x.i(saveload_cursor_visible ? 1 : 0);
        x.i(saveload_thumb_x); x.i(saveload_thumb_y); x.i(saveload_thumb_w); x.i(saveload_thumb_h);
        x.i(saveload_thumbnail_bm >= 0);
        x.s(saveload_name_input, sizeof saveload_name_input);
        int n = st_saveload_rows();
        for (int k = 0; k < n; k++) {
            const saveload_entry &e = saveload_entries[k];
            x.s(e.filename, sizeof e.filename); x.i(e.level); x.i(e.script); x.bytes(&e.level_time, 4);
            x.s(e.name, sizeof e.name);
            if (e.level == -1 || st_save_times)   // the file times only with ScreenTraceSaveTimes (the declarations)
                x.bytes(&e.time, sizeof e.time);
        }
        st_hash_buttons(x, saveload_buttons, 23);
        break;
    }
    case 10:
        x.i(journal_mouse_mode); x.i(journal_pressed_button); x.i(journal_drag_scrollbar_index);
        x.i(st_quest_index(journal_selected_quest)); x.i(st_quest_index(journal_hover_quest));
        x.i(journal_desc_first_line); x.i(journal_desc_line_count);
        x.i(journal_desc_scrollbar_x); x.i(journal_desc_scrollbar_y); x.i(journal_desc_scrollbar_w);
        x.i(journal_desc_scrollbar_h); x.i(journal_desc_scrollbar_visible ? 1 : 0); x.i(journal_leave_flags);
        for (int k = 0; k < 2; k++) {
            x.i(journal_list_count[k]); x.i(journal_list_scroll_pos[k]); x.i(journal_list_scrollbar_visible[k] ? 1 : 0);
            x.i(journal_thumb_pos[k][0]); x.i(journal_thumb_pos[k][1]);
            x.i(journal_list_scrollbar_size[k][0]); x.i(journal_list_scrollbar_size[k][1]);
        }
        st_hash_buttons(x, journal_buttons, 19);
        break;
    case 12:
        x.i((int)options_flags); x.i(options_mouse_mode); x.i(options_pressed_button);
        st_hash_options(x, options_edit);
        st_hash_options(x, Summoner_options);
        x.i((int)pxo_cfg_flags); x.bytes(&gr_gamma, 4);
        st_hash_buttons(x, options_buttons, 75);
        break;
    case 20:
        x.i(assess_paused_game); x.i(assess_mouse_mode); x.i(assess_pressed_button); x.i(assess_scroll_pos);
        x.i(assess_line_count); x.i(assess_scrollbar_visible ? 1 : 0);
        x.i(assess_scrollbar_x); x.i(assess_scrollbar_y); x.i(assess_scrollbar_w); x.i(assess_scrollbar_h);
        x.s(assess_text, sizeof assess_text);   // the target's formatted info
        st_hash_buttons(x, assess_buttons, 7);
        break;
    case 21:
        x.bytes(&credits_scroll_y, 4); x.i(credits_line_count); x.i(credits_left_align);
        x.i(credits_timer.valid() ? 1 : 0);   // validity only, never the clock value
        x.s(bm_name(credits_bkgrnd_bm), 64);
        x.i(st_credits_text_hash());
        break;
    case 1:
        x.i(inventory_mouse_mode); x.i(inventory_pressed_button); x.i(inventory_selected_row);
        x.i(inventory_scroll_pos); x.i(inventory_row_count); x.i(inventory_open_mode ? 1 : 0);
        x.i(inventory_paused_game); x.i(inventory_selection_is_list_row ? 1 : 0);
        x.i(inventory_scrollbar_visible ? 1 : 0);
        x.i(inventory_scrollbar_x); x.i(inventory_scrollbar_y); x.i(inventory_scrollbar_w); x.i(inventory_scrollbar_h);
        x.i(inventory_item_action_count);
        for (int k = 0; k < 5; k++) { x.i(inventory_item_actions[k]); x.i(inventory_item_action_enabled[k] ? 1 : 0); }
        st_hash_buttons(x, inventory_buttons, 45);
        break;
    case 2: {
        x.i(status_mouse_mode); x.i(status_pressed_button); x.i((int)status_flags); x.i(status_scroll_pos);
        x.i(status_num_skills); x.i(status_hover_row); x.i(status_skills_dirty); x.i(status_pending_screen);
        x.i(status_skill_buttons_shown ? 1 : 0); x.i(status_skill_button_side ? 1 : 0);
        x.i(status_skill_button_pressed ? 1 : 0); x.i(status_scrollbar_visible ? 1 : 0);
        x.i(status_thumb_x); x.i(status_thumb_y); x.i(status_thumb_w); x.i(status_thumb_h);
        st_hash_buttons(x, status_buttons, 21);
        int n = status_num_skills < 0 ? 0 : status_num_skills > 35 ? 35 : status_num_skills;
        for (int k = 0; k < n; k++) {
            const status_skill_entry &r = status_skill_entries[k];
            x.i(r.is_chain ? 1 : 0); x.i(r.skill); x.i(r.base_level); x.i(r.level); x.i(r.pending);
        }
        break;
    }
    case 4:
        x.i(pickup_mouse_mode); x.i(pickup_pressed_button); x.i((int)pickup_flags); x.i(pickup_scroll_pos);
        x.i(pickup_hover_item); x.i(pickup_list_pressed ? 1 : 0); x.i(pickup_scrollbar_visible ? 1 : 0);
        x.i(pickup_thumb_x); x.i(pickup_thumb_y); x.i(pickup_thumb_w); x.i(pickup_thumb_h);
        x.i(st_pickup_items());
        for (int k = 0; k < 16; k++)
            x.i(pickup_item_selected[k] ? 1 : 0);
        st_hash_buttons(x, pickup_buttons, 9);
        break;
    case 5:
        x.i(spells_page); x.i(spells_mouse_mode); x.i(spells_pressed_button); x.i(spells_hover_row);
        x.i(spells_popup_pending ? 1 : 0); x.i(spells_list_count);
        for (int k = 0; k < 7; k++) x.i(spells_list[k]);
        st_hash_buttons(x, spells_buttons, 49);
        break;
    case 6:
        x.i(skills_page); x.i(skills_mouse_mode); x.i(skills_pressed_button); x.i(skills_hover_row);
        x.i(skills_popup_pending ? 1 : 0); x.i(skills_list_count);
        for (int k = 0; k < 7; k++) x.i(skills_list[k]);
        x.i(skills_group_count);
        for (int k = 0; k < 7; k++) x.i(skills_groups[k]);
        x.i(skills_popup_count);
        for (int k = 0; k < 16; k++) {
            x.i(skills_popup_flags[k]); x.i(skills_popup_enabled[k] ? 1 : 0);
            x.s(skills_popup_skills[k] ? skills_popup_skills[k] : "", 64);
        }
        st_hash_buttons(x, skills_buttons, 49);
        break;
    case 7:
        x.i(buysell_mode); x.i(buysell_scroll_pos); x.i(buysell_selected_item); x.i(buysell_hover_row);
        x.i(buysell_row_count); x.i(buysell_list_count); x.i(buysell_mouse_mode); x.i(buysell_pressed_button);
        x.i(buysell_paused_game); x.i(buysell_scrollbar_visible ? 1 : 0);
        x.i(buysell_scrollbar_x); x.i(buysell_scrollbar_y); x.i(buysell_scrollbar_w); x.i(buysell_scrollbar_h);
        x.s(st_shop_name(), 64);
        st_hash_buttons(x, buysell_buttons, 40);
        break;
    case 13:
        x.i(dialogue_mode); x.i(dialogue_topic_box_built ? 1 : 0); x.i(dialogue_selected_topic);
        x.s(dialogue_title, 64);
        st_hash_buttons(x, dialogue_buttons, 2);
        st_hash_box(x, dialogue_text_box);
        for (int k = 0; k < dialogue_text_box.count && k < 64; k++) {
            const dialogue_line &l = dialogue_text_box.line[(dialogue_text_box.first + k) % 64];
            x.i(l.top); x.i(l.height); x.i(l.kind);
            x.s(l.text, 0x400);   // by content (kind 1 lines point into the box's labels)
        }
        st_hash_box(x, dialogue_topic_box);
        for (int k = 0; k < dialogue_topic_box.count && k < 64; k++) {
            const dialogue_topic_entry &e = dialogue_topic_box.entry[(dialogue_topic_box.first + k) % 64];
            x.i(e.top); x.i(e.height); x.i(e.state);
            x.s(e.topic ? e.topic->text : 0, 0x400);
        }
        break;
    case 14:
        x.i(mainmenu_mouse_mode);
        x.i(mainmenu_pressed_button);
        st_hash_buttons(x, mainmenu_buttons, 13);
        break;
    case 9:
        x.i(playmenu_mouse_mode);
        x.i(playmenu_pressed_button);
        x.i((int)playmenu_flags);
        st_hash_buttons(x, playmenu_buttons, 9);
        break;
    case 22:
        x.i(help_page);
        x.i(help_paused_game);
        x.s(bm_name(help_bkgrnd_bm), 64);
        break;
    }
    // The item info popup whenever it is shown (it also opens over the shop, screen 7).
    if (item_info_popup_visible) {
        x.i(0x1f0);
        x.i(item_info_popup_mouse_mode); x.i(item_info_popup_pressed_button); x.i(item_info_popup_scroll_pos);
        x.i(item_info_popup_line_count); x.i(item_info_popup_source); x.i(item_info_popup_scrollbar_visible ? 1 : 0);
        x.i(item_info_popup_scrollbar_x); x.i(item_info_popup_scrollbar_y); x.i(item_info_popup_scrollbar_w);
        x.i(item_info_popup_scrollbar_h);
        x.s(st_popup_item_name(), 64);
        st_hash_buttons(x, item_info_popup_buttons, 7);
    }
    // Round 9: the tutorial hint whenever it is shown, the world map's markers on the world map.
    if (tutorial_current) {
        x.i(0x7c0);
        x.i(st_tutorial_index()); x.i(tutorial_page); x.i(tutorial_was_paused ? 1 : 0); x.i(Ignore_tutorial ? 1 : 0);
        x.i(tutorial_current->x); x.i(tutorial_current->y); x.i(tutorial_current->w);
    }
    if (cur_level_index == 4)
        st_hash_worldmap(x);
}

static void st_dump_options(FILE *f, int frame, const char *kind, const SummonerOptions &o)
{
    fprintf(f, "D %d %s sfx %08x music %08x eax %d invert %d u0a %d u0b %d combat %d solo %d dcam %d d14 %d d18 %d "
            "tex %d lmoff %d c21 %d d24 %d fog %d aa %d gamma %08x c34 %d camspeed %08x c3c %d\n", frame, kind,
            st_fbits(o.sfx_volume), st_fbits(o.music_volume), o.eax, o.invert_camera, o.unk_0a, o.unk_0b,
            o.combat_flag, o.solo_confirm, o.dialogue_camera, o.detail_14, o.detail_18, o.texture_quality,
            o.lightmaps_off, o.cfg_21, o.detail_24, o.fog_quality, o.antialias, st_fbits(o.gamma_correction),
            o.cfg_34, st_fbits(o.camera_speed), o.cfg_3c);
}

static void st_screen_dump(FILE *f, int frame)
{
    char r1[160], r2[160];
    switch (interface_cur_screen) {
    case 3: {
        char t[0x140];
        st_word(t, sizeof t, automap_label_text, sizeof automap_label_text);
        fprintf(f, "D %d S3 mode %d pressed %d scroll %d,%d saved %d,%d layer %d size %d,%d centered %d onlayer %d "
                "scale %08x,%08x sel %d hover %d editmode %d editing %d cursor %d drag %d,%d,%d,%d flags %d%d%d labelbox %d,%d,%d,%d "
                "labels %d text %s\n", frame,
                automap_mouse_mode, automap_pressed_button, automap_scroll_x, automap_scroll_y, automap_saved_scroll_x,
                automap_saved_scroll_y, automap_layer, automap_layer_w, automap_layer_h, automap_centered ? 1 : 0,
                automap_on_player_layer ? 1 : 0, st_fbits(automap_scale_x), st_fbits(automap_scale_y),
                automap_selected_label, automap_hover_label, automap_label_edit_mode, automap_label_editing ? 1 : 0,
                automap_label_cursor_on ? 1 : 0, automap_drag_start_mouse_x, automap_drag_start_mouse_y,
                automap_drag_start_scroll_x, automap_drag_start_scroll_y, Map_mask ? 1 : 0, Map_grid ? 1 : 0,
                Show_coordinates ? 1 : 0, automap_label_box_x, automap_label_box_y, automap_label_w, automap_label_h, automap_num_labels, t);
        int n = st_automap_labels();
        for (int k = 0; k < n; k++) {
            const automap_label &l = automap_labels[k];
            st_word(t, sizeof t, l.text, sizeof l.text);
            fprintf(f, "D %d L3 %d type %d at %08x,%08x layer %d screen %d,%d text %s\n", frame, k, l.type, st_fbits(l.x),
                    st_fbits(l.z), l.layer, automap_label_screen_pos[k][0], automap_label_screen_pos[k][1], t);
        }
        st_dump_buttons(f, frame, 3, automap_buttons, 9);
        break;
    }
    case 8: {
        char t[0x110];
        st_word(t, sizeof t, saveload_name_input, sizeof saveload_name_input);
        fprintf(f, "D %d S8 save %d flags %x mode %d pressed %d scroll %d sel %d hover %d n %d editing %d listp %d sb %d "
                "cursor %d thumb %d,%d,%d,%d pic %d input %s\n", frame, saveload_save_mode ? 1 : 0, saveload_flags,
                saveload_mouse_mode, saveload_pressed_button, saveload_scroll_pos, saveload_selected_row,
                saveload_hover_row, saveload_num_saves, saveload_editing_name ? 1 : 0, saveload_list_pressed ? 1 : 0,
                saveload_scrollbar_visible ? 1 : 0, saveload_cursor_visible ? 1 : 0, saveload_thumb_x, saveload_thumb_y, saveload_thumb_w,
                saveload_thumb_h, saveload_thumbnail_bm >= 0, t);
        int n = st_saveload_rows();
        for (int k = 0; k < n; k++) {
            const saveload_entry &e = saveload_entries[k];
            char fn[0x30];
            st_word(fn, sizeof fn, e.filename, sizeof e.filename);
            st_word(t, sizeof t, e.name, sizeof e.name);
            // "t": the row's time (hashed for the new row, the file rows only with ScreenTraceSaveTimes)
            fprintf(f, "D %d R8 %d file %s level %d script %d ltime %08x t %lld name %s\n", frame, k, fn, e.level,
                    e.script, st_fbits(e.level_time), (long long)e.time, t);
        }
        st_dump_buttons(f, frame, 8, saveload_buttons, 23);
        break;
    }
    case 10:
        fprintf(f, "D %d S10 mode %d pressed %d drag %d quest %d hover %d desc %d/%d dthumb %d,%d,%d,%d dsb %d leave %x", frame,
                journal_mouse_mode, journal_pressed_button, journal_drag_scrollbar_index,
                st_quest_index(journal_selected_quest), st_quest_index(journal_hover_quest), journal_desc_first_line,
                journal_desc_line_count, journal_desc_scrollbar_x, journal_desc_scrollbar_y, journal_desc_scrollbar_w,
                journal_desc_scrollbar_h, journal_desc_scrollbar_visible ? 1 : 0, journal_leave_flags);
        for (int k = 0; k < 2; k++)
            fprintf(f, " list%d %d/%d/%d/%d,%d,%d,%d", k, journal_list_count[k], journal_list_scroll_pos[k],
                    journal_list_scrollbar_visible[k] ? 1 : 0, journal_thumb_pos[k][0], journal_thumb_pos[k][1],
                    journal_list_scrollbar_size[k][0], journal_list_scrollbar_size[k][1]);
        fputc('\n', f);
        st_dump_buttons(f, frame, 10, journal_buttons, 19);
        break;
    case 12: {
        fprintf(f, "D %d S12 flags %x mode %d pressed %d pxo %x gamma %08x\n", frame, options_flags, options_mouse_mode,
                options_pressed_button, (unsigned)pxo_cfg_flags, st_fbits(gr_gamma));
        st_dump_options(f, frame, "O12", options_edit);
        st_dump_options(f, frame, "C12", Summoner_options);   // the applied options (Accept writes them)
        st_dump_buttons(f, frame, 12, options_buttons, 75);
        break;
    }
    case 20: {
        char t[0x110];
        st_word(t, sizeof t, assess_text, sizeof assess_text);
        fprintf(f, "D %d S20 paused %x mode %d pressed %d scroll %d lines %d sb %d thumb %d,%d,%d,%d text %s\n", frame,
                assess_paused_game, assess_mouse_mode, assess_pressed_button, assess_scroll_pos, assess_line_count,
                assess_scrollbar_visible ? 1 : 0, assess_scrollbar_x, assess_scrollbar_y, assess_scrollbar_w,
                assess_scrollbar_h, t);
        st_dump_buttons(f, frame, 20, assess_buttons, 7);
        break;
    }
    case 21: {
        char nm[80];
        st_word(nm, sizeof nm, bm_name(credits_bkgrnd_bm), 64);
        fprintf(f, "D %d S21 y %08x lines %d left %d timer %d bm %s text %08x\n", frame, st_fbits(credits_scroll_y),
                credits_line_count, credits_left_align, credits_timer.valid() ? 1 : 0, nm, (unsigned)st_credits_text_hash());
        break;
    }
    case 1:
        fprintf(f, "D %d S1 mode %d pressed %d row %d scroll %d rows %d open %d paused %x list %d sb %d rect %d,%d,%d,%d "
                "actions %d", frame, inventory_mouse_mode, inventory_pressed_button, inventory_selected_row,
                inventory_scroll_pos, inventory_row_count, inventory_open_mode ? 1 : 0, inventory_paused_game,
                inventory_selection_is_list_row ? 1 : 0, inventory_scrollbar_visible ? 1 : 0, inventory_scrollbar_x,
                inventory_scrollbar_y, inventory_scrollbar_w, inventory_scrollbar_h, inventory_item_action_count);
        for (int k = 0; k < 5; k++)
            fprintf(f, " a%d %d/%d", k, inventory_item_actions[k], inventory_item_action_enabled[k] ? 1 : 0);
        fputc('\n', f);
        st_dump_buttons(f, frame, 1, inventory_buttons, 45);
        break;
    case 2: {
        fprintf(f, "D %d S2 mode %d pressed %d flags %x scroll %d n %d hover %d dirty %d pending %d shown %d side %d bpress %d "
                "sb %d thumb %d,%d,%d,%d\n", frame, status_mouse_mode, status_pressed_button, status_flags, status_scroll_pos,
                status_num_skills, status_hover_row, status_skills_dirty, status_pending_screen,
                status_skill_buttons_shown ? 1 : 0, status_skill_button_side ? 1 : 0, status_skill_button_pressed ? 1 : 0,
                status_scrollbar_visible ? 1 : 0, status_thumb_x, status_thumb_y, status_thumb_w, status_thumb_h);
        st_dump_buttons(f, frame, 2, status_buttons, 21);
        int n = status_num_skills < 0 ? 0 : status_num_skills > 35 ? 35 : status_num_skills;
        fprintf(f, "D %d R2", frame);   // one line of name / value pairs (r<k> chain,skill,base,level,pending)
        for (int k = 0; k < n; k++) {
            const status_skill_entry &r = status_skill_entries[k];
            fprintf(f, " r%d %d,%d,%d,%d,%d", k, r.is_chain ? 1 : 0, r.skill, r.base_level, r.level, r.pending);
        }
        fputc('\n', f);
        break;
    }
    case 4: {
        char sel[17];
        for (int k = 0; k < 16; k++)
            sel[k] = pickup_item_selected[k] ? '1' : '0';
        sel[16] = 0;
        fprintf(f, "D %d S4 mode %d pressed %d flags %x scroll %d hover %d listp %d sb %d thumb %d,%d,%d,%d items %d sel %s\n",
                frame, pickup_mouse_mode, pickup_pressed_button, pickup_flags, pickup_scroll_pos, pickup_hover_item,
                pickup_list_pressed ? 1 : 0, pickup_scrollbar_visible ? 1 : 0, pickup_thumb_x, pickup_thumb_y,
                pickup_thumb_w, pickup_thumb_h, st_pickup_items(), sel);
        st_dump_buttons(f, frame, 4, pickup_buttons, 9);
        break;
    }
    case 5:
        fprintf(f, "D %d S5 page %d mode %d pressed %d hover %d pending %d list %d rows %s\n", frame, spells_page,
                spells_mouse_mode, spells_pressed_button, spells_hover_row, spells_popup_pending ? 1 : 0,
                spells_list_count, st_ints(r1, sizeof r1, spells_list, 7));
        st_dump_buttons(f, frame, 5, spells_buttons, 49);
        break;
    case 6:
        fprintf(f, "D %d S6 page %d mode %d pressed %d hover %d pending %d list %d rows %s groups %d grows %s popup %d",
                frame, skills_page, skills_mouse_mode, skills_pressed_button, skills_hover_row,
                skills_popup_pending ? 1 : 0, skills_list_count, st_ints(r1, sizeof r1, skills_list, 7),
                skills_group_count, st_ints(r2, sizeof r2, skills_groups, 7), skills_popup_count);
        for (int k = 0; k < 16; k++) {
            char nm[80];
            st_word(nm, sizeof nm, skills_popup_skills[k], 64);
            fprintf(f, " p%d %x/%d/%s", k, skills_popup_flags[k], skills_popup_enabled[k] ? 1 : 0, nm);
        }
        fputc('\n', f);
        st_dump_buttons(f, frame, 6, skills_buttons, 49);
        break;
    case 7: {
        char nm[80];
        st_word(nm, sizeof nm, st_shop_name(), 64);
        fprintf(f, "D %d S7 mode %d scroll %d sel %d hover %d rows %d list %d mmode %d pressed %d paused %x sb %d "
                "rect %d,%d,%d,%d shop %s\n", frame, buysell_mode, buysell_scroll_pos, buysell_selected_item,
                buysell_hover_row, buysell_row_count, buysell_list_count, buysell_mouse_mode, buysell_pressed_button,
                buysell_paused_game, buysell_scrollbar_visible ? 1 : 0, buysell_scrollbar_x, buysell_scrollbar_y,
                buysell_scrollbar_w, buysell_scrollbar_h, nm);
        st_dump_buttons(f, frame, 7, buysell_buttons, 40);
        break;
    }
    case 13: {
        char t[80];
        st_word(t, sizeof t, dialogue_title, 64);
        fprintf(f, "D %d S13 mode %d built %d sel %d title %s\n", frame, dialogue_mode, dialogue_topic_box_built ? 1 : 0,
                dialogue_selected_topic, t);
        st_dump_buttons(f, frame, 13, dialogue_buttons, 2);
        const dialogue_box_base *bx[2] = { &dialogue_text_box, &dialogue_topic_box };
        for (int k = 0; k < 2; k++)
            fprintf(f, "D %d X13 %d rect %d,%d,%d,%d scroll %08x target %d height %d first %d count %d\n", frame, k,
                    bx[k]->x, bx[k]->y, bx[k]->w, bx[k]->lines, st_fbits(bx[k]->scroll), bx[k]->scroll_target,
                    bx[k]->text_height, bx[k]->first, bx[k]->count);
        for (int k = 0; k < dialogue_topic_box.count && k < 64; k++) {
            const dialogue_topic_entry &e = dialogue_topic_box.entry[(dialogue_topic_box.first + k) % 64];
            fprintf(f, "D %d E13 %d top %d h %d state %d\n", frame, k, e.top, e.height, e.state);
        }
        break;
    }
    case 14:
        fprintf(f, "D %d S14 mode %d pressed %d\n", frame, mainmenu_mouse_mode, mainmenu_pressed_button);
        st_dump_buttons(f, frame, 14, mainmenu_buttons, 13);
        break;
    case 9:
        fprintf(f, "D %d S9 mode %d pressed %d flags %x\n", frame, playmenu_mouse_mode, playmenu_pressed_button,
                playmenu_flags);
        st_dump_buttons(f, frame, 9, playmenu_buttons, 9);
        break;
    case 22: {
        char nm[80];
        st_word(nm, sizeof nm, bm_name(help_bkgrnd_bm), 64);
        fprintf(f, "D %d S22 page %d paused %x bm %s\n", frame, help_page, help_paused_game, nm);
        break;
    }
    }
    if (item_info_popup_visible) {
        char nm[80];
        st_word(nm, sizeof nm, st_popup_item_name(), 64);
        fprintf(f, "D %d IP mode %d pressed %d scroll %d lines %d source %d sb %d rect %d,%d,%d,%d item %s\n", frame,
                item_info_popup_mouse_mode, item_info_popup_pressed_button, item_info_popup_scroll_pos,
                item_info_popup_line_count, item_info_popup_source, item_info_popup_scrollbar_visible ? 1 : 0,
                item_info_popup_scrollbar_x, item_info_popup_scrollbar_y, item_info_popup_scrollbar_w,
                item_info_popup_scrollbar_h, nm);
        st_dump_buttons(f, frame, 101, item_info_popup_buttons, 7);   // "B101": the popup's records
    }
    if (tutorial_current)
        fprintf(f, "D %d T0 entry %d page %d paused %d ignore %d box %d,%d,%d\n", frame, st_tutorial_index(), tutorial_page,
                tutorial_was_paused ? 1 : 0, Ignore_tutorial ? 1 : 0, tutorial_current->x, tutorial_current->y, tutorial_current->w);
    if (cur_level_index == 4)
        st_dump_worldmap(f, frame);
}

// ---- Every screen: the VSDK window list (round 8, ui_window; non-empty only in the debug states, screen 8) -------------
// A gadget as its index in the window's gadget list (-1 none, -2 not in the list), never as a pointer.
static int st_gadget_index(ui_window *w, ui_gadget *g)
{
    if (!g)
        return -1;
    int i = 0;
    for (ui_gadget *p = w->gadgets.window_next; p && p != &w->gadgets && i < 512; p = p->window_next, i++)
        if (p == g)
            return i;
    return -2;
}

// The window's bitmaps by file name (as the button records), not by handle.
static void st_hash_windows(st_hasher &x)
{
    int n = 0;
    for (ui_window *w = ui_window_sentinel.next; w && w != &ui_window_sentinel && n < 16; w = w->next, n++) {
        x.i(w->flags); x.i(w->group); x.i(w->x); x.i(w->y); x.i(w->w); x.i(w->h);
        x.i(w->hidden ? 1 : 0); x.i(w->disabled ? 1 : 0); x.i(w->refresh ? 1 : 0);
        x.s(bm_name(w->mask_bm), 64); x.s(bm_name(w->background_bm), 64);
        x.i(st_gadget_index(w, w->selected)); x.i(st_gadget_index(w, w->mouse_over));
    }
    x.i(n);
}

static void st_dump_windows(FILE *f, int frame)
{
    int n = 0;
    for (ui_window *w = ui_window_sentinel.next; w && w != &ui_window_sentinel && n < 16; w = w->next, n++) {
        char mk[80], bg[80];
        st_word(mk, sizeof mk, bm_name(w->mask_bm), 64);
        st_word(bg, sizeof bg, bm_name(w->background_bm), 64);
        fprintf(f, "D %d WN %d flags %x group %d rect %d,%d,%d,%d hid %d dis %d refresh %d mask %s bg %s sel %d over %d\n",
                frame, n, w->flags, w->group, w->x, w->y, w->w, w->h, w->hidden ? 1 : 0, w->disabled ? 1 : 0,
                w->refresh ? 1 : 0, mk, bg, st_gadget_index(w, w->selected), st_gadget_index(w, w->mouse_over));
    }
}

// ---- Every frame: the HUD (round 8, hud; game/new_hud.cpp) -------------------------------------------------------------
// The timers by validity only (never the clock value), the portraits' characters by presence, the floats by bits.
static unsigned st_hud_drag()
{
    unsigned u;
    memcpy(&u, &hud_drag_flags, sizeof u);
    return u;
}

static void st_hash_hud(st_hasher &x)
{
    x.i(hud_mouse_mode); x.i(hud_hover_button); x.i(hud_hot_button_hover); x.i(hud_hot_button_used);
    x.i(hud_selected_portrait); x.i(hud_portrait_count); x.i(hud_shown_camera_mode); x.i((int)st_hud_drag());
    x.i(hud_drag_icon_x); x.i(hud_drag_icon_y); x.i(hud_drag_icon_w); x.i(hud_drag_icon_h);
    x.i(hud_target_mode);
    x.bytes(&hud_pause_anim_time, 4);
    x.bytes(&hud_flash_paused_anim_time, 4);
    x.i(hud_hot_button_timer.value != -1); x.i(hud_death_timer.value != -1);
    x.i(hud_camera_forced_timer.value != -1); x.i(hud_camera_mode_timer.value != -1);
    for (int k = 0; k < 5; k++) {
        x.i(hud_portrait_slots[k].state); x.i(hud_portrait_slots[k].species);
        x.i(hud_portrait_slots[k].character != 0);
    }
    st_hash_buttons(x, hud_buttons, 62);
}

static void st_dump_hud(FILE *f, int frame)
{
    fprintf(f, "D %d H0 mode %d hover %d hot %d used %d sel %d count %d cam %d drag %x icon %d,%d,%d,%d target %d "
            "anim %08x flash %08x timers %d%d%d%d\n", frame, hud_mouse_mode, hud_hover_button, hud_hot_button_hover,
            hud_hot_button_used, hud_selected_portrait, hud_portrait_count, hud_shown_camera_mode, st_hud_drag(),
            hud_drag_icon_x, hud_drag_icon_y, hud_drag_icon_w, hud_drag_icon_h, hud_target_mode,
            st_fbits(hud_pause_anim_time), st_fbits(hud_flash_paused_anim_time), hud_hot_button_timer.value != -1,
            hud_death_timer.value != -1, hud_camera_forced_timer.value != -1, hud_camera_mode_timer.value != -1);
    for (int k = 0; k < 5; k++)
        fprintf(f, "D %d P0 %d state %d species %d char %d\n", frame, k, hud_portrait_slots[k].state,
                hud_portrait_slots[k].species, hud_portrait_slots[k].character != 0);
    st_dump_buttons(f, frame, 0, hud_buttons, 62);
}

// ---- Every frame: the interface core (round 8, ui_core; game/unnamed_interface_0x411270.cpp) ---------------------------
// The choice popup's contents, the tooltip, the HUD message lines by validity and text, the cutscene loading bar, the
// UI model light count, status_character by handle. Not the pulse and the leader marker phase (round 8 merge,
// 2026-12-17, as ui_core.md asked): they accumulate from process start, so frame 0 differed between two runs of one
// exe (Observed by the game agent on three scenarios); their effect on colours is in the draw hash.
static void st_hash_core(st_hasher &x)
{
    if (ui_choice_popup_flags & 0x80000000u) {
        const ui_choice_popup_state &p = ui_choice_popup;
        x.s(p.title, sizeof p.title);
        x.i(p.x); x.i(p.y); x.i(p.w); x.i(p.h); x.i(p.hover);
        int n = p.count;
        x.i(n);
        for (int k = 0; k < n && k < 16; k++) {
            x.s(p.choices[k], 64);
            x.i(p.enabled ? (p.enabled[k] ? 1 : 0) : -1);
            x.i(p.values && (ui_choice_popup_flags & 4) ? p.values[k] : 0);
        }
    }
    if (ui_tooltip_visible) {
        x.i(ui_tooltip_x); x.i(ui_tooltip_y); x.i(ui_tooltip_text_w); x.i(ui_tooltip_text_h);
        x.i(ui_tooltip_rect_x); x.i(ui_tooltip_rect_y); x.i(ui_tooltip_rect_w); x.i(ui_tooltip_rect_h);
        x.s(ui_tooltip_text, 64);
    }
    x.i(hud_message_timer.value >= 0 ? 1 : 0);   // validity only, never the clock value
    if (hud_message_timer.value >= 0)
        x.s(hud_message_text, 68);
    x.i(hud_chain_message_timer.value >= 0 ? 1 : 0);
    if (hud_chain_message_timer.value >= 0)
        x.s(hud_chain_message_text, 16);
    x.i(cutscene_loading_progress); x.i(cutscene_loading_total);
    x.i(ui_3d_light_count);
    x.i(status_character ? status_character->handle : -1);   // by handle, never as a pointer
}

static void st_dump_core(FILE *f, int frame)
{
    char t[0x110];
    st_word(t, sizeof t, ui_tooltip_visible ? ui_tooltip_text : "", 64);
    fprintf(f, "D %d U0 tip %d at %d,%d size %d,%d rect %d,%d,%d,%d text %s msg %d chain %d load %d/%d lights %d status %d\n", frame, ui_tooltip_visible ? 1 : 0, ui_tooltip_x,
            ui_tooltip_y, ui_tooltip_text_w, ui_tooltip_text_h, ui_tooltip_rect_x, ui_tooltip_rect_y, ui_tooltip_rect_w,
            ui_tooltip_rect_h, t, hud_message_timer.value >= 0 ? 1 : 0, hud_chain_message_timer.value >= 0 ? 1 : 0,
            cutscene_loading_progress, cutscene_loading_total, ui_3d_light_count,
            status_character ? status_character->handle : -1);
    if (ui_choice_popup_flags & 0x80000000u) {
        const ui_choice_popup_state &p = ui_choice_popup;
        st_word(t, sizeof t, p.title, sizeof p.title);
        fprintf(f, "D %d C0 head title %s at %d,%d,%d,%d hover %d count %d\n", frame, t, p.x, p.y, p.w, p.h, p.hover,
                p.count);
        for (int k = 0; k < p.count && k < 16; k++) {
            st_word(t, sizeof t, p.choices[k], 64);
            fprintf(f, "D %d C0 %d text %s en %d val %d\n", frame, k, t, p.enabled ? (p.enabled[k] ? 1 : 0) : -1,
                    p.values && (ui_choice_popup_flags & 4) ? p.values[k] : 0);
        }
    }
}

// ---- The interface's state ------------------------------------------------------------------------------------------

static unsigned long long st_hash()
{
    st_hasher x = { 1469598103934665603ull };
    x.i(gameseq_state_cur);
    x.i(gameseq_state_pending ? 1 : 0);
    x.i(interface_cur_screen);
    x.i(game_mouse_x);
    x.i(game_mouse_y);
    x.i(game_mouse_z);
    ui_gadget *g = ui_current_gadget;
    if (g) {
        x.i(1);
        x.i(g->kind);
        x.i(g->x); x.i(g->y); x.i(g->w); x.i(g->h);
        x.i(g->hidden ? 1 : 0);
        x.i(g->disabled ? 1 : 0);
    } else
        x.i(0);
    x.i((int)ui_message_box_flags);
    x.i(ui_message_box_mouse_mode);
    if (ui_message_box_flags & 0x80000000u) {
        x.s(ui_message_box.title, sizeof ui_message_box.title);
        x.s(ui_message_box.text, sizeof ui_message_box.text);
        x.i(ui_message_box.x); x.i(ui_message_box.y);
        int n = ui_message_box.button_count;
        x.i(n);
        for (int k = 0; k < n && k < 3; k++)
            x.s(ui_message_box.button_labels[k], 32);
        x.i(ui_message_box.hover_button);
    }
    x.i((int)ui_choice_popup_flags);
    x.i(ui_choice_popup_mouse_mode);
    x.i(ui_tooltip_visible ? 1 : 0);
    x.i(ui_input_locked ? 1 : 0);
    st_screen_hash(x);
    st_hash_windows(x);   // round 8: the parts of every frame
    st_hash_hud(x);
    st_hash_core(x);
    return x.h;
}

static void st_dump(int frame)
{
    FILE *f = st_file;
    ui_gadget *g = ui_current_gadget;
    fprintf(f, "D %d G state %d pending %d screen %d mouse %d,%d,%d", frame, gameseq_state_cur,
            gameseq_state_pending ? 1 : 0, interface_cur_screen, game_mouse_x, game_mouse_y, game_mouse_z);
    if (g)
        fprintf(f, " gadget %d,%d,%d,%d,%d,%d,%d\n", g->kind, g->x, g->y, g->w, g->h, g->hidden ? 1 : 0, g->disabled ? 1 : 0);
    else
        fprintf(f, " gadget none\n");
    fprintf(f, "D %d P msgbox %x mbmode %d choice %x cpmode %d tooltip %d locked %d\n", frame, ui_message_box_flags,
            ui_message_box_mouse_mode, ui_choice_popup_flags, ui_choice_popup_mouse_mode, ui_tooltip_visible ? 1 : 0,
            ui_input_locked ? 1 : 0);
    if (ui_message_box_flags & 0x80000000u) {
        char t[0x40], s[0x110];
        st_word(t, sizeof t, ui_message_box.title, sizeof ui_message_box.title);
        st_word(s, sizeof s, ui_message_box.text, sizeof ui_message_box.text);
        fprintf(f, "D %d M title %s text %s at %d,%d hover %d buttons %d labels ", frame, t, s, ui_message_box.x,
                ui_message_box.y, ui_message_box.hover_button, ui_message_box.button_count);
        for (int k = 0; k < ui_message_box.button_count && k < 3; k++) {
            st_word(t, sizeof t, ui_message_box.button_labels[k], 32);
            fprintf(f, "%s%s", k ? "|" : "", t);
        }
        fputc('\n', f);
    }
    st_screen_dump(f, frame);
    st_dump_windows(f, frame);   // round 8: the parts of every frame
    st_dump_hud(f, frame);
    st_dump_core(f, frame);
}

// ---- [Debug] ScreenTraceDraws=1: the 2D draws of the interface ---------------------------------------------------------
// The hook the widescreen wrappers call first (experimental/widescreen.cpp, under MODERN_BUILD); NULL unless the key is
// set. Single-threaded: only the game thread draws. Each frame's draws go into a second hash ("d <hash> n <count>" on
// the S line) and, when either hash changed, "D <frame> W <i> ..." lines (at most 400 per frame).
void (*exp_ui_draw_hook)(char kind, int bm, const char *text, const int *iv, int ni, const float *fv, int nf,
                         const gr::Mode *mode);
static int st_draws_on;

#define ST_DRAWS_MAX 400
struct st_draw {
    char kind;                        // 's' string, 'b' bitmap, 'e' bitmap_ex, 't' stretched, 'f' float, 'r' rect, 'l' line, 'c' clip
    int v[10];                        // the integer arguments, then the shift (the last two)
    int nv;
    float f[4];
    int nf;
    unsigned mode;                    // the mode's dword, or 0xffffffff without one (clip)
    unsigned rgba;                    // gr_color, r in the low byte
    char text[72];                    // the string, or the bitmap's file name
};
static st_draw st_draws[ST_DRAWS_MAX];
static int st_draw_count;
static st_hasher st_draw_hash = { 1469598103934665603ull };

static void st_draw_record(char kind, int bm, const char *text, const int *iv, int ni, const float *fv, int nf,
                           const gr::Mode *mode)
{
    if (ni > 10)
        ni = 10;
    if (nf > 4)
        nf = 4;
    unsigned m = 0xffffffffu;
    if (mode)
        memcpy(&m, mode, sizeof m);
    unsigned rgba;
    memcpy(&rgba, &gr_color, sizeof rgba);
    const char *t = kind == 's' ? (text ? text : "(null)") : (kind == 'b' || kind == 'e' || kind == 't' || kind == 'f')
                                                                 ? bm_name(bm) : "";
    st_hasher &x = st_draw_hash;
    x.i(kind);
    x.i(ni);
    for (int k = 0; k < ni; k++)
        x.i(iv[k]);
    x.i(nf);
    x.bytes(fv, sizeof(float) * nf);
    x.i((int)m);
    x.i((int)rgba);
    x.s(t, 1024);
    if (st_draw_count < ST_DRAWS_MAX) {
        st_draw *d = &st_draws[st_draw_count];
        d->kind = kind;
        d->nv = ni;
        memcpy(d->v, iv, sizeof(int) * ni);
        d->nf = nf;
        if (nf)
            memcpy(d->f, fv, sizeof(float) * nf);
        d->mode = m;
        d->rgba = rgba;
        st_word(d->text, sizeof d->text, t, 64);
    }
    st_draw_count++;
}

static void st_dump_draws(int frame)
{
    static const char *const kinds = "sbetfrlc";
    static const char *const names[] = { "string", "bitmap", "bitmap_ex", "stretched", "float", "rect", "line", "clip" };
    int n = st_draw_count < ST_DRAWS_MAX ? st_draw_count : ST_DRAWS_MAX;
    for (int k = 0; k < n; k++) {
        const st_draw *d = &st_draws[k];
        const char *kp = strchr(kinds, d->kind);
        fprintf(st_file, "D %d W %d kind %s", frame, k, kp ? names[kp - kinds] : "?");
        // The integers without the shift (the last two), then the shift.
        int ni = d->nv >= 2 ? d->nv - 2 : 0;
        fprintf(st_file, " args ");
        for (int j = 0; j < ni; j++)
            fprintf(st_file, "%s%d", j ? "," : "", d->v[j]);
        if (!ni)
            fputc('~', st_file);
        if (d->nf) {
            fprintf(st_file, " f ");
            for (int j = 0; j < d->nf; j++)
                fprintf(st_file, "%s%.9g", j ? "," : "", d->f[j]);
        }
        if (d->nv >= 2)
            fprintf(st_file, " sh %d,%d", d->v[d->nv - 2], d->v[d->nv - 1]);
        fprintf(st_file, " mode %x rgba %08x %s %s\n", d->mode, d->rgba, d->kind == 's' ? "text" : "bm", d->text);
    }
    if (st_draw_count > n)
        fprintf(st_file, "D %d W more %d\n", frame, st_draw_count - n);
}

static void st_init()
{
    st_on = 0;
    if (!modern_host() || modern_ini_int("Debug", "ScreenTrace", 0) == 0)
        return;
    st_every = modern_ini_int("Debug", "ScreenTraceEvery", 0);
    st_from = modern_ini_int("Debug", "ScreenTraceDumpFrom", -1);
    st_to = modern_ini_int("Debug", "ScreenTraceDumpTo", -1);
    st_last = modern_ini_int("Debug", "ScreenTraceLast", 0);
    st_before_epoch = modern_ini_int("Debug", "ScreenTraceBeforeEpoch", 0);
    st_draws_on = modern_ini_int("Debug", "ScreenTraceDraws", 0) != 0;
    st_draws_skip = modern_ini_int("Debug", "ScreenTraceDrawsSkip", 2);
    st_save_times = modern_ini_int("Debug", "ScreenTraceSaveTimes", 0);
    char name[MAX_PATH];
    modern_ini_str("Debug", "ScreenTraceFile", "agent\\screentrace.txt", name, sizeof name);
    _snprintf(st_path, MAX_PATH, "%s\\%s", modern_dir(), name);
    st_path[MAX_PATH - 1] = 0;
    char dir[MAX_PATH];
    _snprintf(dir, MAX_PATH, "%s\\agent", modern_dir());
    dir[MAX_PATH - 1] = 0;
    CreateDirectoryA(dir, NULL);
    st_file = fopen(st_path, "w");
    if (!st_file) {
        modern_log("screen trace: cannot write %s", st_path);
        return;
    }
    setvbuf(st_file, NULL, _IOFBF, 1 << 18);
    fprintf(st_file, "# screentrace 4\n");
    modern_log("screen trace: %s%s", st_path, st_draws_on ? " (draws recorded through the widescreen hook)" : "");
    st_on = 1;
    if (st_draws_on)
        exp_ui_draw_hook = st_draw_record;
}

// The per-frame draws are reset at every call, also on frames that write no line (before the epoch, after the last).
static void st_draws_reset()
{
    st_draw_count = 0;
    st_draw_hash.h = 1469598103934665603ull;
}

void modern_screen_trace_frame()
{
    if (st_on < 0)
        st_init();
    if (!st_on)
        return;
    int epoch = exp_repro_epochs, frame = exp_repro_frame;
    if ((epoch == 0 && !st_before_epoch) || (st_last > 0 && frame > st_last)) {
        st_draws_reset();
        return;
    }
    if (epoch != st_epoch_seen) {
        st_epoch_seen = epoch;
        st_epoch_frames = 0;
        st_have_prev = false;
        fprintf(st_file, "E %d\n", epoch);
    }
    bool draws_hashed = st_draws_on && st_epoch_frames >= st_draws_skip;
    st_epoch_frames++;
    unsigned long long h = st_hash(), dh = draws_hashed ? st_draw_hash.h : 0;
    fprintf(st_file, "S %d st %d scr %d m %d,%d h %016llx", frame, gameseq_state_cur, interface_cur_screen,
            game_mouse_x, game_mouse_y, h);
    if (draws_hashed)
        fprintf(st_file, " d %016llx n %d", dh, st_draw_count);
    else if (st_draws_on)
        fprintf(st_file, " d - n -");
    fputc('\n', st_file);
    if (!st_have_prev || h != st_prev_hash || (draws_hashed && dh != st_prev_draw_hash) ||
        (st_every > 0 && frame % st_every == 0) || (frame >= st_from && frame <= st_to)) {
        st_dump(frame);
        if (draws_hashed)
            st_dump_draws(frame);
    }
    st_prev_hash = h;
    st_prev_draw_hash = dh;
    st_have_prev = true;
    st_draws_reset();
    fflush(st_file);   // every frame: the run may end by the process being stopped
}

#endif // FIXED_BUILD
