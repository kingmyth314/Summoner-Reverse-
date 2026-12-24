// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module ui_screens (the play menu,
// screen 9, game/new_playmenu.cpp; the help pages, screen 22, game/new_help.cpp) for tools/link-build.mjs --rust /
// --rust-check. Empty without RUST_UI_SCREENS. Not original code. Notes: src/rust/notes/ui_screens.md.
//
// The public names of the units' 28 functions are defined here (the units' own bodies are cpp_<name> under
// RUST_UI_SCREENS, include/engine/rust/ui_screens_rust.h). --rust: each forwards to the Rust export
// rs_ui_screens_<name>. Check build (--rust-check), the outermost call only (the depth guard):
// - compared (snapshot of the two units' .bss: the 9 play menu records, its mouse mode, pressed button and flags; the
//   help page, pause flags and background bitmap; Rust first, the snapshot written back, the C++, the results and the
//   bytes compared; the game keeps the C++'s): playmenu_mouse_in_panel, help_reset_page, help_prev_page,
//   help_next_page, help_mouse_in_panel, and these when the call cannot act on the world:
//     playmenu_leave and help_leave when they would not unpause; mainmenu_confirm_new_game_cb and
//     mainmenu_confirm_quit_cb with a button other than 0; playmenu_handle_click with a key other than Esc;
//     playmenu_update_buttons when no release of a lit button is predicted; playmenu_frame when neither applies;
//     help_frame with a key that is not Esc and not a page key, and no wheel movement (mouse_get_delta).
//   The predictions use only the pure queries the functions call themselves (point_in_rect, mouse_is_down,
//   mouse_get_delta, ui_message_box_is_active: none writes anything). Every other call of these is trace-only.
// - trace-only (they load bitmaps, pause the game, open message boxes or screens, change the state, play sounds or
//   draw): playmenu_load_bitmaps, playmenu_init, playmenu_button_action, playmenu_confirm_new_game, playmenu_open_save,
//   open_saveload_screen, playmenu_confirm_quit, playmenu_draw, game_abandon_to_menu, the four help page drawers,
//   help_init, help_draw.
// No function of the units draws a random number. Differences go to experimental.log ("rust ui_screens: <name>
// differs ..."), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
#ifdef RUST_UI_SCREENS
#ifndef RUST_UI_SCREENS_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/ui_screens.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <stdio.h>
#include <string.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/localize/localize.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_mainmenu.h"
#include "summoner/interface/new_playmenu.h"
#include "summoner/interface/new_help.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/multiendgame.h"
#include "summoner/multi/unnamed_netsession_0x440b40.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "engine/rust/ui_screens_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

#ifdef FIXED_BUILD
// The widescreen wrapper new_help.cpp's gr_string becomes (experimental/ui_shift.h, included last by the unit).
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode);
#endif

// The units' .bss (no header declares them).
extern ui_button_state playmenu_buttons[9];
extern ui_button_def playmenu_button_table[9];
extern int playmenu_mouse_mode;
extern int playmenu_pressed_button;
extern unsigned int playmenu_flags;
extern int help_paused_game;
extern int help_page;
extern int help_bkgrnd_bm;

static const char *const fn_names[RS_UI_SCREENS_COUNT] = {
    "playmenu_load_bitmaps", "playmenu_init", "playmenu_leave", "playmenu_frame", "playmenu_handle_click",
    "playmenu_update_buttons", "playmenu_button_action", "playmenu_confirm_new_game", "mainmenu_confirm_new_game_cb",
    "playmenu_open_save", "open_saveload_screen", "playmenu_confirm_quit", "mainmenu_confirm_quit_cb", "playmenu_draw",
    "playmenu_mouse_in_panel", "game_abandon_to_menu", "help_draw_page_mouse", "help_draw_page_keyboard1",
    "help_draw_page_keyboard2", "help_draw_page_automap", "help_reset_page", "help_init", "help_leave",
    "help_mouse_in_panel", "help_frame", "help_prev_page", "help_next_page", "help_draw",
};
// 1 = compared (some calls only for leave, the callbacks, frame, handle_click, update_buttons, help_frame: above).
static const unsigned char fn_checked[RS_UI_SCREENS_COUNT] = {
    0, 0, 1, 1, 1, 1, 0, 0, 1, 0, 0, 0, 1, 0, 1, 0,
    0, 0, 0, 0, 1, 0, 1, 1, 1, 1, 1, 0,
};
RG_COUNTERS(RS_UI_SCREENS_COUNT);
RG_MODULE(M, "ui_screens", RS_UI_SCREENS_COUNT, fn_names, rs_ui_screens_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_UI_SCREENS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }

void rust_ui_screens_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust ui_screens: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_ui_screens_level_loaded() {}

// ---- The shims (the Rust's calls out of the units) -------------------------------------------------------------------

static_assert(sizeof(gr::Mode) == 4, "rust_ui_screens: gr::Mode is one dword");
static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m = gr_bitmap_wrap_mode;
    memcpy(&m, &bits, sizeof bits);
    return m;
}

extern "C" {
// The message box callbacks the Rust passes: the public names (the same pointers the C++ passes). `extern`: a const at
// namespace scope would otherwise have internal linkage (mainmenu.md, "Traps").
extern void (*const ui_screens_cb_ptr_confirm_new_game_cb)(int);
extern void (*const ui_screens_cb_ptr_confirm_quit_cb)(int);
void (*const ui_screens_cb_ptr_confirm_new_game_cb)(int) = mainmenu_confirm_new_game_cb;
void (*const ui_screens_cb_ptr_confirm_quit_cb)(int) = mainmenu_confirm_quit_cb;

#ifndef RUST_UI_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float ui_screens_cb_ui_get_scale() { return ui_get_scale(); }
bool ui_screens_cb_progress_update(int flags) { return progress_update(flags); }
int ui_screens_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void ui_screens_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
bool ui_screens_cb_game_is_paused() { return game_is_paused(); }
void ui_screens_cb_game_pause(int a, int b) { game_pause(a, b); }
void ui_screens_cb_game_unpause() { game_unpause(); }
#endif
void ui_screens_cb_ui_screen_stop_player() { ui_screen_stop_player(); }
#ifndef RUST_UI_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool ui_screens_cb_ui_message_box_is_active() { return ui_message_box_is_active(); }
bool ui_screens_cb_point_in_rect(int px, int py, int x, int y, int w, int h) { return point_in_rect(px, py, x, y, w, h); }
bool ui_screens_cb_mouse_was_pressed(int button) { return mouse_was_pressed(button); }
bool ui_screens_cb_mouse_is_down(int button) { return mouse_is_down(button); }
void ui_screens_cb_mouse_get_delta(int *dx, int *dy, int *dz) { mouse_get_delta(dx, dy, dz); }
void ui_screens_cb_interface_close_screen() { interface_close_screen(); }
void ui_screens_cb_interface_set_screen(int id, void *arg) { interface_set_screen(id, arg); }
int ui_screens_cb_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    return game_play_sound(handle, volume, pan, unused, group);
}
void ui_screens_cb_ui_open_options() { ui_open_options(); }
void ui_screens_cb_mainmenu_start_new_game() { mainmenu_start_new_game(); }
void ui_screens_cb_ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                                       void (*callback)(int), int flags)
{
    ui_message_box_show(title, text, x, y, num_buttons, buttons, callback, flags);
}
int ui_screens_cb_savegame_location_allowed() { return savegame_location_allowed(); }
void ui_screens_cb_level_format_display_name(char *out, int level) { level_format_display_name(out, level); }
#endif
int ui_screens_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }
int ui_screens_cb_sprintf_str(char *out, const char *fmt, const char *s) { return sprintf(out, fmt, s); }
int ui_screens_cb_sprintf_2i(char *out, const char *fmt, int a, int b) { return sprintf(out, fmt, a, b); }
#ifndef RUST_UI_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
unsigned ui_screens_cb_cur_character_flags() { return cur_character->flags; }
int ui_screens_cb_local_player_handle() { return mp_local_player->object->handle; }
unsigned ui_screens_cb_mp_player_flags(void *p) { return ((mp_player *)p)->flags; }
#endif
#ifndef RUST_UI_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *ui_screens_cb_living_from_handle(int handle) { return living_from_handle(handle); }
#endif
void ui_screens_cb_character_xp_death_penalty(void *c) { character_xp_death_penalty((Character *)c); }
void ui_screens_cb_mp_player_disconnected(int reason, bool quit) { mp_player_disconnected(reason, quit); }
#ifndef RUST_UI_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_screens_cb_gameseq_set_state(int state) { gameseq_set_state(state); }
void ui_screens_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void ui_screens_cb_gr_set_color_ptr(void *c) { gr_set_color_ptr((Color *)c); }
void ui_screens_cb_ui_bitmap_scaled(int bm, int x, int y, unsigned mode) { ui_bitmap_scaled(bm, x, y, mode_of(mode)); }
int ui_screens_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
void ui_screens_cb_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
void ui_screens_cb_gr_string(int x, int y, const char *s, int font, unsigned mode)
{
#ifdef FIXED_BUILD
    ui_gr_string(x, y, s, font, mode_of(mode));
#else
    gr_string(x, y, s, font, mode_of(mode));
#endif
}
char *ui_screens_cb_localize_string_or_invalid(char **p) { return localize_string_or_invalid(p); }
#endif
}

// ---- The public names -----------------------------------------------------------------------------------------------

#ifndef RUST_UI_SCREENS_CHECK

void playmenu_load_bitmaps() { rs_ui_screens_playmenu_load_bitmaps(); }
void playmenu_init() { rs_ui_screens_playmenu_init(); }
void playmenu_leave() { rs_ui_screens_playmenu_leave(); }
int playmenu_frame(int key) { return rs_ui_screens_playmenu_frame(key); }
int playmenu_handle_click(int key) { return rs_ui_screens_playmenu_handle_click(key); }
void playmenu_update_buttons() { rs_ui_screens_playmenu_update_buttons(); }
void playmenu_button_action(int button) { rs_ui_screens_playmenu_button_action(button); }
void playmenu_confirm_new_game() { rs_ui_screens_playmenu_confirm_new_game(); }
void mainmenu_confirm_new_game_cb(int button) { rs_ui_screens_mainmenu_confirm_new_game_cb(button); }
void playmenu_open_save() { rs_ui_screens_playmenu_open_save(); }
void open_saveload_screen() { rs_ui_screens_open_saveload_screen(); }
void playmenu_confirm_quit() { rs_ui_screens_playmenu_confirm_quit(); }
void mainmenu_confirm_quit_cb(int button) { rs_ui_screens_mainmenu_confirm_quit_cb(button); }
void playmenu_draw() { rs_ui_screens_playmenu_draw(); }
bool playmenu_mouse_in_panel(int x, int y) { return rs_ui_screens_playmenu_mouse_in_panel(x, y); }
void game_abandon_to_menu() { rs_ui_screens_game_abandon_to_menu(); }
void help_draw_page_mouse() { rs_ui_screens_help_draw_page_mouse(); }
void help_draw_page_keyboard1() { rs_ui_screens_help_draw_page_keyboard1(); }
void help_draw_page_keyboard2() { rs_ui_screens_help_draw_page_keyboard2(); }
void help_draw_page_automap() { rs_ui_screens_help_draw_page_automap(); }
void help_reset_page() { rs_ui_screens_help_reset_page(); }
void help_init(bool in_game) { rs_ui_screens_help_init(in_game); }
void help_leave() { rs_ui_screens_help_leave(); }
bool help_mouse_in_panel(int x, int y) { return rs_ui_screens_help_mouse_in_panel(x, y); }
int help_frame(int key) { return rs_ui_screens_help_frame(key); }
void help_prev_page() { rs_ui_screens_help_prev_page(); }
void help_next_page() { rs_ui_screens_help_next_page(); }
void help_draw() { rs_ui_screens_help_draw(); }

#else

static rg_snapshot snap;

static void snap_unit()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, playmenu_buttons);
    RG_SNAP_VAR(&snap, playmenu_mouse_mode);
    RG_SNAP_VAR(&snap, playmenu_pressed_button);
    RG_SNAP_VAR(&snap, playmenu_flags);
    RG_SNAP_VAR(&snap, help_paused_game);
    RG_SNAP_VAR(&snap, help_page);
    RG_SNAP_VAR(&snap, help_bkgrnd_bm);
    rg_snap_save(&snap);
}

static void finish(rg_check *k)
{
    rg_snap_compare(&snap, k, true);
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

// playmenu_update_buttons' release would act: the pressed index in range, the button up, the tested record (the next
// one for table flag 4) lit or under the cursor. Pure queries only.
static bool pm_release_would_act()
{
    int p = playmenu_pressed_button;
    if (p < 0 || p >= 9)
        return false;
    if (mouse_is_down(0))
        return false;
    ui_button_state *b = (playmenu_button_table[p].flags & 4) ? &playmenu_buttons[p + 1] : &playmenu_buttons[p];
    return (b->flags & 2) || point_in_rect(game_mouse_x, game_mouse_y, b->x, b->y, b->w, b->h);
}

// playmenu_frame would act: neither early return, and mouse mode 1 with a release predicted, or mode 0 with Esc.
static bool pm_frame_would_act(int key)
{
    if ((player_input[0] & 0x10) || ui_message_box_is_active())
        return false;
    if (playmenu_mouse_mode == 1)
        return pm_release_would_act();
    if (playmenu_mouse_mode == 0)
        return key == KEY_ESC;
    return false;
}

// help_frame would act (change the screen or the page, play a sound): Esc, a page key, or wheel movement.
static bool help_frame_would_act(int key)
{
    switch (key) {
    case KEY_ESC:
    case KEY_PAD8: case KEY_PAD4: case KEY_UP: case KEY_PAGEUP: case KEY_LEFT:
    case KEY_ENTER: case KEY_SPACE: case KEY_PAD6: case KEY_PAD2: case KEY_RIGHT: case KEY_DOWN: case KEY_PAGEDOWN:
        return true;
    }
    int dx, dy, dz;
    mouse_get_delta(&dx, &dy, &dz);
    return dz != 0;
}

#define TRACE_ONLY(id, call) RG_TRACE_ONLY(&M, id, call)

void playmenu_load_bitmaps() { TRACE_ONLY(RS_UI_SCREENS_PLAYMENU_LOAD_BITMAPS, cpp_playmenu_load_bitmaps()); }
void playmenu_init() { TRACE_ONLY(RS_UI_SCREENS_PLAYMENU_INIT, cpp_playmenu_init()); }
void playmenu_button_action(int button) { TRACE_ONLY(RS_UI_SCREENS_PLAYMENU_BUTTON_ACTION, cpp_playmenu_button_action(button)); }
void playmenu_confirm_new_game() { TRACE_ONLY(RS_UI_SCREENS_PLAYMENU_CONFIRM_NEW_GAME, cpp_playmenu_confirm_new_game()); }
void playmenu_open_save() { TRACE_ONLY(RS_UI_SCREENS_PLAYMENU_OPEN_SAVE, cpp_playmenu_open_save()); }
void open_saveload_screen() { TRACE_ONLY(RS_UI_SCREENS_OPEN_SAVELOAD_SCREEN, cpp_open_saveload_screen()); }
void playmenu_confirm_quit() { TRACE_ONLY(RS_UI_SCREENS_PLAYMENU_CONFIRM_QUIT, cpp_playmenu_confirm_quit()); }
void playmenu_draw() { TRACE_ONLY(RS_UI_SCREENS_PLAYMENU_DRAW, cpp_playmenu_draw()); }
void game_abandon_to_menu() { TRACE_ONLY(RS_UI_SCREENS_GAME_ABANDON_TO_MENU, cpp_game_abandon_to_menu()); }
void help_draw_page_mouse() { TRACE_ONLY(RS_UI_SCREENS_HELP_DRAW_PAGE_MOUSE, cpp_help_draw_page_mouse()); }
void help_draw_page_keyboard1() { TRACE_ONLY(RS_UI_SCREENS_HELP_DRAW_PAGE_KEYBOARD1, cpp_help_draw_page_keyboard1()); }
void help_draw_page_keyboard2() { TRACE_ONLY(RS_UI_SCREENS_HELP_DRAW_PAGE_KEYBOARD2, cpp_help_draw_page_keyboard2()); }
void help_draw_page_automap() { TRACE_ONLY(RS_UI_SCREENS_HELP_DRAW_PAGE_AUTOMAP, cpp_help_draw_page_automap()); }
void help_init(bool in_game) { TRACE_ONLY(RS_UI_SCREENS_HELP_INIT, cpp_help_init(in_game)); }
void help_draw() { TRACE_ONLY(RS_UI_SCREENS_HELP_DRAW, cpp_help_draw()); }

// The compared form of a void function of no or one argument: Rust on the snapshot, the snapshot written back, C++.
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
        rg_ck_i(&k, "result", (int)r, (int)v);                                                                         \
        finish(&k);                                                                                                    \
        return v;                                                                                                      \
    } while (0)

void playmenu_leave()
{
    RG_NESTED(&M, RS_UI_SCREENS_PLAYMENU_LEAVE, cpp_playmenu_leave());
    if (playmenu_flags & 1)
        TRACE_ONLY(RS_UI_SCREENS_PLAYMENU_LEAVE, cpp_playmenu_leave());
    COMPARE_VOID(RS_UI_SCREENS_PLAYMENU_LEAVE, rs_ui_screens_playmenu_leave(), cpp_playmenu_leave());
}

int playmenu_frame(int key)
{
    RG_NESTED(&M, RS_UI_SCREENS_PLAYMENU_FRAME, cpp_playmenu_frame(key));
    if (pm_frame_would_act(key))
        TRACE_ONLY(RS_UI_SCREENS_PLAYMENU_FRAME, cpp_playmenu_frame(key));
    COMPARE_RET(int, RS_UI_SCREENS_PLAYMENU_FRAME, rs_ui_screens_playmenu_frame(key), cpp_playmenu_frame(key));
}

int playmenu_handle_click(int key)
{
    RG_NESTED(&M, RS_UI_SCREENS_PLAYMENU_HANDLE_CLICK, cpp_playmenu_handle_click(key));
    if (key == KEY_ESC)
        TRACE_ONLY(RS_UI_SCREENS_PLAYMENU_HANDLE_CLICK, cpp_playmenu_handle_click(key));
    COMPARE_RET(int, RS_UI_SCREENS_PLAYMENU_HANDLE_CLICK, rs_ui_screens_playmenu_handle_click(key),
                cpp_playmenu_handle_click(key));
}

void playmenu_update_buttons()
{
    RG_NESTED(&M, RS_UI_SCREENS_PLAYMENU_UPDATE_BUTTONS, cpp_playmenu_update_buttons());
    if (pm_release_would_act())
        TRACE_ONLY(RS_UI_SCREENS_PLAYMENU_UPDATE_BUTTONS, cpp_playmenu_update_buttons());
    COMPARE_VOID(RS_UI_SCREENS_PLAYMENU_UPDATE_BUTTONS, rs_ui_screens_playmenu_update_buttons(), cpp_playmenu_update_buttons());
}

void mainmenu_confirm_new_game_cb(int button)
{
    RG_NESTED(&M, RS_UI_SCREENS_MAINMENU_CONFIRM_NEW_GAME_CB, cpp_mainmenu_confirm_new_game_cb(button));
    if (button == 0)
        TRACE_ONLY(RS_UI_SCREENS_MAINMENU_CONFIRM_NEW_GAME_CB, cpp_mainmenu_confirm_new_game_cb(button));
    COMPARE_VOID(RS_UI_SCREENS_MAINMENU_CONFIRM_NEW_GAME_CB, rs_ui_screens_mainmenu_confirm_new_game_cb(button),
                 cpp_mainmenu_confirm_new_game_cb(button));
}

void mainmenu_confirm_quit_cb(int button)
{
    RG_NESTED(&M, RS_UI_SCREENS_MAINMENU_CONFIRM_QUIT_CB, cpp_mainmenu_confirm_quit_cb(button));
    if (button == 0)
        TRACE_ONLY(RS_UI_SCREENS_MAINMENU_CONFIRM_QUIT_CB, cpp_mainmenu_confirm_quit_cb(button));
    COMPARE_VOID(RS_UI_SCREENS_MAINMENU_CONFIRM_QUIT_CB, rs_ui_screens_mainmenu_confirm_quit_cb(button),
                 cpp_mainmenu_confirm_quit_cb(button));
}

bool playmenu_mouse_in_panel(int x, int y)
{
    RG_NESTED(&M, RS_UI_SCREENS_PLAYMENU_MOUSE_IN_PANEL, cpp_playmenu_mouse_in_panel(x, y));
    COMPARE_RET(bool, RS_UI_SCREENS_PLAYMENU_MOUSE_IN_PANEL, rs_ui_screens_playmenu_mouse_in_panel(x, y),
                cpp_playmenu_mouse_in_panel(x, y));
}

void help_reset_page()
{
    RG_NESTED(&M, RS_UI_SCREENS_HELP_RESET_PAGE, cpp_help_reset_page());
    COMPARE_VOID(RS_UI_SCREENS_HELP_RESET_PAGE, rs_ui_screens_help_reset_page(), cpp_help_reset_page());
}

void help_leave()
{
    RG_NESTED(&M, RS_UI_SCREENS_HELP_LEAVE, cpp_help_leave());
    if (help_paused_game & 1)
        TRACE_ONLY(RS_UI_SCREENS_HELP_LEAVE, cpp_help_leave());
    COMPARE_VOID(RS_UI_SCREENS_HELP_LEAVE, rs_ui_screens_help_leave(), cpp_help_leave());
}

bool help_mouse_in_panel(int x, int y)
{
    RG_NESTED(&M, RS_UI_SCREENS_HELP_MOUSE_IN_PANEL, cpp_help_mouse_in_panel(x, y));
    COMPARE_RET(bool, RS_UI_SCREENS_HELP_MOUSE_IN_PANEL, rs_ui_screens_help_mouse_in_panel(x, y),
                cpp_help_mouse_in_panel(x, y));
}

int help_frame(int key)
{
    RG_NESTED(&M, RS_UI_SCREENS_HELP_FRAME, cpp_help_frame(key));
    if (help_frame_would_act(key))
        TRACE_ONLY(RS_UI_SCREENS_HELP_FRAME, cpp_help_frame(key));
    COMPARE_RET(int, RS_UI_SCREENS_HELP_FRAME, rs_ui_screens_help_frame(key), cpp_help_frame(key));
}

void help_prev_page()
{
    RG_NESTED(&M, RS_UI_SCREENS_HELP_PREV_PAGE, cpp_help_prev_page());
    COMPARE_VOID(RS_UI_SCREENS_HELP_PREV_PAGE, rs_ui_screens_help_prev_page(), cpp_help_prev_page());
}

void help_next_page()
{
    RG_NESTED(&M, RS_UI_SCREENS_HELP_NEXT_PAGE, cpp_help_next_page());
    COMPARE_VOID(RS_UI_SCREENS_HELP_NEXT_PAGE, rs_ui_screens_help_next_page(), cpp_help_next_page());
}

#endif // RUST_UI_SCREENS_CHECK

#endif // RUST_UI_SCREENS_RETIRED
#endif // RUST_UI_SCREENS
