// The Rust port, round 5 (docs/future/rust-port.md, 2026-12-15): the glue of the module mainmenu (game/new_mainmenu.cpp,
// the main menu, screen 14; the pilot of the first interface screen) for tools/link-build.mjs --rust / --rust-check.
// Empty without RUST_MAINMENU. Not original code. Notes: src/rust/notes/mainmenu.md.
//
// The public names of the unit's 15 functions are defined here (the unit's own bodies are cpp_<name> under
// RUST_MAINMENU, include/engine/rust/mainmenu_rust.h). --rust: each forwards to the Rust export rs_mainmenu_<name>.
// Check build (--rust-check), the outermost call only (the depth guard):
// - compared (snapshot of the unit's .bss: the 13 button records, the mouse mode, the pressed button; Rust first, the
//   snapshot written back, the C++, the results and the bytes compared; the game keeps the C++'s): mainmenu_leave,
//   mainmenu_mouse_in_panel, mainmenu_check_network_cb, and these when the call cannot act on the world:
//     mainmenu_frame and mainmenu_handle_click with key 0 (the switch then calls nothing) and, in mouse mode 1, no
//     release of a lit button predicted (below); mainmenu_update_buttons likewise; mainmenu_check_network_cb2 with
//     button 1 (Cancel: only the mouse mode).
//   The prediction uses only the pure queries the functions call themselves (mouse_is_down, point_in_rect; neither
//   writes anything): a release acts iff the pressed index is in range, the button is up and the Press record is lit
//   or under the cursor. Every other call of these is trace-only (counted as a C++ call).
// - trace-only (they load bitmaps, play movies, music and sounds, open message boxes, change the state or the screen,
//   or draw): mainmenu_load_bitmaps, mainmenu_init, mainmenu_start_new_game, mainmenu_check_network,
//   ui_open_options, mainmenu_quit, mainmenu_button_action, mainmenu_draw.
// No function of the unit draws a random number. Differences go to experimental.log ("rust mainmenu: <name>
// differs ..."), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
#ifdef RUST_MAINMENU
#ifndef RUST_MAINMENU_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/mainmenu.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <string.h>
#include "vsdk/gr/gr.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/movie.h"
#include "vsdk/snd/snd.h"
#include "vsdk/localize/localize.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_mainmenu.h"
#include "summoner/interface/new_playmenu.h"
#include "summoner/interface/new_hud.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/conversation.h"
#include "engine/rust/mainmenu_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// The unit's .bss (game/new_mainmenu.cpp; no header declares them).
extern ui_button_state mainmenu_buttons[13];
extern int mainmenu_mouse_mode;
extern int mainmenu_pressed_button;
// The folded pair (no header declares them; the interface manager declares them locally).
void mainmenu_leave();
bool mainmenu_mouse_in_panel(int x, int y);

static const char *const fn_names[RS_MAINMENU_COUNT] = {
    "load_bitmaps", "init", "leave", "mouse_in_panel", "frame", "handle_click", "start_new_game", "check_network",
    "check_network_cb", "check_network_cb2", "ui_open_options", "quit", "update_buttons", "button_action", "draw",
};
// 1 = compared (some calls only, for frame, handle_click, update_buttons and check_network_cb2: see the header).
static const unsigned char fn_checked[RS_MAINMENU_COUNT] = { 0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 1, 0, 0 };
RG_COUNTERS(RS_MAINMENU_COUNT);
RG_MODULE(M, "mainmenu", RS_MAINMENU_COUNT, fn_names, rs_mainmenu_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_MAINMENU_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }

void rust_mainmenu_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust mainmenu: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_mainmenu_level_loaded() {}

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
// The message box callbacks the Rust passes: the public names (the same pointers the C++ passes). `extern`: a const
// at namespace scope would otherwise have internal linkage (the difftest found it, 2026-12-15).
extern void (*const rs_mainmenu_cb_network_cb)(int);
extern void (*const rs_mainmenu_cb_network_cb2)(int);
void (*const rs_mainmenu_cb_network_cb)(int) = mainmenu_check_network_cb;
void (*const rs_mainmenu_cb_network_cb2)(int) = mainmenu_check_network_cb2;
#ifndef RUST_MAINMENU_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float rs_mainmenu_cb_ui_get_scale() { return ui_get_scale(); }
int rs_mainmenu_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void rs_mainmenu_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
#endif
void rs_mainmenu_cb_movie_play(const char *name) { movie_play(name); }
#ifndef RUST_MAINMENU_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_mainmenu_cb_snd_is_eax_enabled() { return snd_is_eax_enabled(); }
int rs_mainmenu_cb_music_find_by_name(const char *name) { return music_find_by_name(name); }
void rs_mainmenu_cb_music_play(int index, bool loop) { music_play(index, loop); }
#endif
void rs_mainmenu_cb_empty_frame_hook() { empty_frame_hook_40acc0(); }
#ifndef RUST_MAINMENU_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_mainmenu_cb_point_in_rect(int px, int py, int x, int y, int w, int h) { return point_in_rect(px, py, x, y, w, h); }
bool rs_mainmenu_cb_mouse_was_pressed(int button) { return mouse_was_pressed(button); }
bool rs_mainmenu_cb_mouse_is_down(int button) { return mouse_is_down(button); }
int rs_mainmenu_cb_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    return game_play_sound(handle, volume, pan, unused, group);
}
void rs_mainmenu_cb_open_saveload_screen() { open_saveload_screen(); }
void rs_mainmenu_cb_hud_key_help() { hud_key_help(); }
void rs_mainmenu_cb_goto_credits() { goto_credits(); }
#endif
#ifndef RUST_MAINMENU_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *rs_mainmenu_cb_level_name(int index) { return level_script_table[index].name; }
#endif
#ifndef RUST_MAINMENU_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_mainmenu_cb_game_change_level(const char *name, void *arg) { game_change_level(name, arg); }
void rs_mainmenu_cb_ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                                        void (*callback)(int), int flags)
{
    ui_message_box_show(title, text, x, y, num_buttons, buttons, callback, flags);
}
void rs_mainmenu_cb_gameseq_set_state(int state) { gameseq_set_state(state); }
void rs_mainmenu_cb_interface_set_screen(int id, void *arg) { interface_set_screen(id, arg); }
void rs_mainmenu_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void rs_mainmenu_cb_ui_bitmap_scaled(int bm, int x, int y, unsigned mode)
{
    gr::Mode m = gr_bitmap_wrap_mode;
    memcpy(&m, &mode, sizeof mode);
    ui_bitmap_scaled(bm, x, y, m);
}
#endif
}
static_assert(sizeof(gr::Mode) == 4, "rust_mainmenu: gr::Mode is one dword");

// ---- The public names -----------------------------------------------------------------------------------------------

#ifndef RUST_MAINMENU_CHECK

void mainmenu_load_bitmaps() { rs_mainmenu_load_bitmaps(); }
void mainmenu_init() { rs_mainmenu_init(); }
void mainmenu_leave() { rs_mainmenu_leave(); }
bool mainmenu_mouse_in_panel(int x, int y) { return rs_mainmenu_mouse_in_panel(x, y); }
int mainmenu_frame(int key) { return rs_mainmenu_frame(key); }
int mainmenu_handle_click(int key) { return rs_mainmenu_handle_click(key); }
void mainmenu_start_new_game() { rs_mainmenu_start_new_game(); }
void mainmenu_check_network() { rs_mainmenu_check_network(); }
void mainmenu_check_network_cb(int button) { rs_mainmenu_check_network_cb(button); }
void mainmenu_check_network_cb2(int button) { rs_mainmenu_check_network_cb2(button); }
void ui_open_options() { rs_mainmenu_ui_open_options(); }
void mainmenu_quit() { rs_mainmenu_quit(); }
void mainmenu_update_buttons() { rs_mainmenu_update_buttons(); }
void mainmenu_button_action(int button) { rs_mainmenu_button_action(button); }
void mainmenu_draw() { rs_mainmenu_draw(); }

#else

static rg_snapshot snap;

static void snap_unit()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, mainmenu_buttons);
    RG_SNAP_VAR(&snap, mainmenu_mouse_mode);
    RG_SNAP_VAR(&snap, mainmenu_pressed_button);
    rg_snap_save(&snap);
}

static void finish(rg_check *k)
{
    rg_snap_compare(&snap, k, true);
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

// Mouse mode 1's release would act (mainmenu_update_buttons: the pressed index in range, the button up, the Press
// record lit or under the cursor). Pure queries only.
static bool release_would_act()
{
    int p = mainmenu_pressed_button;
    if (p < 0 || p >= 13)
        return false;
    if (mouse_is_down(0))
        return false;
    ui_button_state *b = &mainmenu_buttons[p + 1];   // p 12 reads one past the array, as the unit (never reached)
    return (b->flags & 2) || point_in_rect(game_mouse_x, game_mouse_y, b->x, b->y, b->w, b->h);
}

void mainmenu_load_bitmaps() { RG_TRACE_ONLY(&M, RS_MAINMENU_LOAD_BITMAPS, cpp_mainmenu_load_bitmaps()); }
void mainmenu_init() { RG_TRACE_ONLY(&M, RS_MAINMENU_INIT, cpp_mainmenu_init()); }
void mainmenu_start_new_game() { RG_TRACE_ONLY(&M, RS_MAINMENU_START_NEW_GAME, cpp_mainmenu_start_new_game()); }
void mainmenu_check_network() { RG_TRACE_ONLY(&M, RS_MAINMENU_CHECK_NETWORK, cpp_mainmenu_check_network()); }
void ui_open_options() { RG_TRACE_ONLY(&M, RS_MAINMENU_UI_OPEN_OPTIONS, cpp_ui_open_options()); }
void mainmenu_quit() { RG_TRACE_ONLY(&M, RS_MAINMENU_QUIT, cpp_mainmenu_quit()); }
void mainmenu_button_action(int button) { RG_TRACE_ONLY(&M, RS_MAINMENU_BUTTON_ACTION, cpp_mainmenu_button_action(button)); }
void mainmenu_draw() { RG_TRACE_ONLY(&M, RS_MAINMENU_DRAW, cpp_mainmenu_draw()); }

void mainmenu_leave()
{
    RG_NESTED(&M, RS_MAINMENU_LEAVE, cpp_mainmenu_leave());
    rg_check k;
    rg_begin(&k, &M, RS_MAINMENU_LEAVE);
    snap_unit();
    rs_mainmenu_leave();
    rg_snap_mid(&snap);
    M.cpp[RS_MAINMENU_LEAVE]++;
    cpp_mainmenu_leave();
    finish(&k);
}

bool mainmenu_mouse_in_panel(int x, int y)
{
    RG_NESTED(&M, RS_MAINMENU_MOUSE_IN_PANEL, cpp_mainmenu_mouse_in_panel(x, y));
    rg_check k;
    rg_begin(&k, &M, RS_MAINMENU_MOUSE_IN_PANEL);
    snap_unit();
    bool r = rs_mainmenu_mouse_in_panel(x, y);
    rg_snap_mid(&snap);
    M.cpp[RS_MAINMENU_MOUSE_IN_PANEL]++;
    bool v = cpp_mainmenu_mouse_in_panel(x, y);
    rg_ck_i(&k, "result", r, v);
    finish(&k);
    return v;
}

void mainmenu_check_network_cb(int button)
{
    RG_NESTED(&M, RS_MAINMENU_CHECK_NETWORK_CB, cpp_mainmenu_check_network_cb(button));
    rg_check k;
    rg_begin(&k, &M, RS_MAINMENU_CHECK_NETWORK_CB);
    snap_unit();
    rs_mainmenu_check_network_cb(button);
    rg_snap_mid(&snap);
    M.cpp[RS_MAINMENU_CHECK_NETWORK_CB]++;
    cpp_mainmenu_check_network_cb(button);
    finish(&k);
}

void mainmenu_check_network_cb2(int button)
{
    RG_NESTED(&M, RS_MAINMENU_CHECK_NETWORK_CB2, cpp_mainmenu_check_network_cb2(button));
    if (button != 1)
        RG_TRACE_ONLY(&M, RS_MAINMENU_CHECK_NETWORK_CB2, cpp_mainmenu_check_network_cb2(button));
    rg_check k;
    rg_begin(&k, &M, RS_MAINMENU_CHECK_NETWORK_CB2);
    snap_unit();
    rs_mainmenu_check_network_cb2(button);
    rg_snap_mid(&snap);
    M.cpp[RS_MAINMENU_CHECK_NETWORK_CB2]++;
    cpp_mainmenu_check_network_cb2(button);
    finish(&k);
}

int mainmenu_handle_click(int key)
{
    RG_NESTED(&M, RS_MAINMENU_HANDLE_CLICK, cpp_mainmenu_handle_click(key));
    if (key != 0)
        RG_TRACE_ONLY(&M, RS_MAINMENU_HANDLE_CLICK, cpp_mainmenu_handle_click(key));
    rg_check k;
    rg_begin(&k, &M, RS_MAINMENU_HANDLE_CLICK);
    snap_unit();
    int r = rs_mainmenu_handle_click(key);
    rg_snap_mid(&snap);
    M.cpp[RS_MAINMENU_HANDLE_CLICK]++;
    int v = cpp_mainmenu_handle_click(key);
    rg_ck_i(&k, "result", r, v);
    finish(&k);
    return v;
}

void mainmenu_update_buttons()
{
    RG_NESTED(&M, RS_MAINMENU_UPDATE_BUTTONS, cpp_mainmenu_update_buttons());
    if (release_would_act())
        RG_TRACE_ONLY(&M, RS_MAINMENU_UPDATE_BUTTONS, cpp_mainmenu_update_buttons());
    rg_check k;
    rg_begin(&k, &M, RS_MAINMENU_UPDATE_BUTTONS);
    snap_unit();
    rs_mainmenu_update_buttons();
    rg_snap_mid(&snap);
    M.cpp[RS_MAINMENU_UPDATE_BUTTONS]++;
    cpp_mainmenu_update_buttons();
    finish(&k);
}

int mainmenu_frame(int key)
{
    RG_NESTED(&M, RS_MAINMENU_FRAME, cpp_mainmenu_frame(key));
    if (key != 0 || (mainmenu_mouse_mode == 1 && release_would_act()))
        RG_TRACE_ONLY(&M, RS_MAINMENU_FRAME, cpp_mainmenu_frame(key));
    rg_check k;
    rg_begin(&k, &M, RS_MAINMENU_FRAME);
    snap_unit();
    int r = rs_mainmenu_frame(key);
    rg_snap_mid(&snap);
    M.cpp[RS_MAINMENU_FRAME]++;
    int v = cpp_mainmenu_frame(key);
    rg_ck_i(&k, "result", r, v);
    finish(&k);
    return v;
}

#endif // RUST_MAINMENU_CHECK

#endif // RUST_MAINMENU_RETIRED
#endif // RUST_MAINMENU
