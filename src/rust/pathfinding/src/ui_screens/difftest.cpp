// The differential test of the Rust port's ui_screens module (2026-12-16, round 6; src/rust/notes/ui_screens.md): all
// 28 functions of game/new_playmenu.cpp (the play menu, screen 9) and game/new_help.cpp (the help pages, screen 22) on
// random states, the C++ reference body (cpp_<name>, the units compiled with RUST_UI_SCREENS) against the Rust export
// (rs_ui_screens_<name>), with stand-ins for every game function the units and the glue's shims call. Each stand-in
// logs its call (an id and its arguments: numbers, float bits, the contents of the strings it was given, the byte a
// screen argument points to, an id for a colour or a message box callback) and answers from a hash of the case seed
// and the call's position in the log, so two sides that make the same calls in the same order get the same answers and
// any other order shows. After each side the log, the return value and the screens' state (the play menu's table,
// records, mouse mode, pressed button and flags; the help page, pause flags and bitmap; game_flags) are kept; the state
// is written back before the other side runs. Built and run by tools/rust-ui_screens-difftest.mjs. Not original code;
// no game files.
//
//   ui_screens-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "engine/rust/ui_screens_rust.h"
#include "vsdk/gr/gr.h"
#include "vsdk/os/key.h"
#include "vsdk/localize/localize.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_playmenu.h"
#include "summoner/interface/new_mainmenu.h"
#include "summoner/interface/new_help.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/unnamed_netsession_0x440b40.h"
#include "engine/objects/living_entity.h"
#include "levelscripts/level_scripts.h"

// ---- The units' data (defined by the units) and the other units' data they read (defined here) ----------------------

extern ui_button_def playmenu_button_table[9];
extern ui_button_state playmenu_buttons[9];
extern int playmenu_mouse_mode;
extern int playmenu_pressed_button;
extern unsigned int playmenu_flags;
extern int help_paused_game;
extern int help_page;
extern int help_bkgrnd_bm;

int game_flags;
int game_mouse_x, game_mouse_y;
unsigned int player_input[3];
int resolution_index;
int ui_hires;
const char *ui_bitmap_suffix_tga[2] = { "640.tga", "1024.tga" };
int path_interface;
char *localize_strings[1000];
int cur_level_index;
gr::Mode gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3);
gr::Mode gr_string_mode(3, 2, 3, 3, 0, 3);
Color ui_color_green, ui_color_white, ui_color_text;
Character *cur_character;
mp_player *mp_local_player;

extern "C" {
extern void (*const ui_screens_cb_ptr_confirm_new_game_cb)(int);
extern void (*const ui_screens_cb_ptr_confirm_quit_cb)(int);
}

// ---- The call log and the answers ----------------------------------------------------------------------------------

static uint64_t case_seed;
static int call_no;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t ans(int id) { return mix(case_seed * 0x9e3779b97f4a7c15ull + (uint64_t)call_no * 1000003u + (uint64_t)id); }
static int ans_int(int id, int n) { return (int)(ans(id) % (uint64_t)n); }
static bool ans_bool(int id, int pct) { return (int)(ans(id) % 100) < pct; }

#define LOG_MAX 2048
struct log_t {
    int n;
    uint64_t v[LOG_MAX];
};
static log_t *cur_log;
static void lg(uint64_t x)
{
    if (cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n++] = x;
}
static uint64_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static uint64_t sh(const char *s)
{
    if (!s)
        return 0x5a5a;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
static uint64_t mb(gr::Mode m) { uint32_t u; memcpy(&u, &m, 4); return u; }
static void call(int id) { lg(0x1000 + id); call_no++; }

// ---- The stand-ins ---------------------------------------------------------------------------------------------------

static const float scales[] = { 1.0f, 2.5f, 1.3333334f, 0.625f, 1.40625f, 0.7f, 1.6f, 2.0833333f, 0.0f, 3.1f };

float ui_get_scale() { call(1); return scales[ans_int(1, 10)]; }
bool progress_update(int flags) { call(2); lg(flags); return ans_bool(2, 50); }
int bm_load(const char *name, int path_id, int unk)
{
    call(3); lg(sh(name)); lg(path_id); lg(unk);
    return ans_bool(3, 10) ? -1 : ans_int(4, 2800);
}
void bm_get_dimensions(int bm, int *w, int *h)
{
    call(4); lg(bm);
    *w = ans_int(5, 2049) - 1;
    *h = ans_int(6, 2049) - 1;
}
bool game_is_paused() { call(5); return ans_bool(7, 50); }
void game_pause(int a, int b) { call(6); lg(a); lg(b); }
void game_unpause() { call(7); }
void ui_screen_stop_player() { call(8); }
bool ui_message_box_is_active() { call(9); return ans_bool(8, 20); }
bool point_in_rect(int px, int py, int x, int y, int w, int h)
{
    call(10); lg(px); lg(py); lg(x); lg(y); lg(w); lg(h);
    return px >= x && px < x + w && py >= y && py < y + h;
}
bool mouse_was_pressed(int button) { call(11); lg(button); return ans_bool(9, 40); }
bool mouse_is_down(int button) { call(12); lg(button); return ans_bool(10, 50); }
void mouse_get_delta(int *dx, int *dy, int *dz)
{
    call(13);
    *dx = ans_int(11, 7) - 3;
    *dy = ans_int(12, 7) - 3;
    *dz = ans_bool(13, 50) ? 0 : ans_int(14, 5) - 2;
}
void interface_close_screen() { call(14); }
void interface_set_screen(int id, void *arg) { call(15); lg(id); lg(arg ? *(unsigned char *)arg : 0x100); }
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    call(16); lg(handle); lg(fb(volume)); lg(fb(pan)); lg(unused); lg(group);
    return ans_int(15, 100);
}
void ui_open_options() { call(17); }
void mainmenu_start_new_game() { call(18); }
void ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                         void (*callback)(int), int flags)
{
    call(19); lg(sh(title)); lg(sh(text)); lg(x); lg(y); lg(num_buttons);
    for (int i = 0; i < num_buttons && i < 4; i++)
        lg(sh(buttons[i]));
    // The C++ passes the public name, the Rust the glue's pointer to it (renamed in this test): the same function.
    if (!callback)
        lg(0);
    else if (callback == mainmenu_confirm_new_game_cb || callback == ui_screens_cb_ptr_confirm_new_game_cb)
        lg(1);
    else if (callback == mainmenu_confirm_quit_cb || callback == ui_screens_cb_ptr_confirm_quit_cb)
        lg(2);
    else
        lg(0xbad);
    lg(flags);
}
int savegame_location_allowed() { call(20); return ans_int(16, 6); }
void level_format_display_name(char *out, int level)
{
    static const char *const names[] = { "unknown", "UNKNOWN", "Wolong", "Lenele %d", "", "Iona" };
    call(21); lg(level);
    strcpy(out, names[ans_int(17, 6)]);
}
Character *living_from_handle(int handle) { call(22); lg(handle); return (Character *)(uintptr_t)(0x1000 + ans_int(18, 1000)); }
void character_xp_death_penalty(Character *c) { call(23); lg((uint64_t)(uintptr_t)c); }
void mp_player_disconnected(int reason, bool quit) { call(24); lg(reason); lg(quit); }
void gameseq_set_state(int state) { call(25); lg(state); }
void gr_set_color(int r, int g, int b, int a) { call(26); lg(r); lg(g); lg(b); lg(a); }
void gr_set_color_ptr(Color *c)
{
    call(27);
    lg(c == &ui_color_green ? 1 : c == &ui_color_white ? 2 : c == &ui_color_text ? 3 : 0xbad);
}
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { call(28); lg(bm); lg(x); lg(y); lg(mb(mode)); }
int gr_get_font_height(int font) { call(29); lg(font); return ans_int(19, 40); }
void gr_get_string_size(int *out_w, int *out_h, const char *s, int len, int font)
{
    call(30); lg(sh(s)); lg(len); lg(font);
    *out_w = ans_int(20, 600);
    *out_h = ans_int(21, 40);
}
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode)
{
    call(31); lg(x); lg(y); lg(sh(s)); lg(font); lg(mb(mode));
}
char *localize_string_or_invalid(char **p)
{
    call(32); lg(sh(*p));
    return *p ? *p : (char *)"INVALID";
}

// ---- The public names: the C++ bodies (the glue's own are renamed by the tool) -----------------------------------------

void playmenu_load_bitmaps() { cpp_playmenu_load_bitmaps(); }
void playmenu_init() { cpp_playmenu_init(); }
void playmenu_leave() { cpp_playmenu_leave(); }
int playmenu_frame(int key) { return cpp_playmenu_frame(key); }
int playmenu_handle_click(int key) { return cpp_playmenu_handle_click(key); }
void playmenu_update_buttons() { cpp_playmenu_update_buttons(); }
void playmenu_button_action(int button) { cpp_playmenu_button_action(button); }
void playmenu_confirm_new_game() { cpp_playmenu_confirm_new_game(); }
void mainmenu_confirm_new_game_cb(int button) { cpp_mainmenu_confirm_new_game_cb(button); }
void playmenu_open_save() { cpp_playmenu_open_save(); }
void open_saveload_screen() { cpp_open_saveload_screen(); }
void playmenu_confirm_quit() { cpp_playmenu_confirm_quit(); }
void mainmenu_confirm_quit_cb(int button) { cpp_mainmenu_confirm_quit_cb(button); }
void playmenu_draw() { cpp_playmenu_draw(); }
bool playmenu_mouse_in_panel(int x, int y) { return cpp_playmenu_mouse_in_panel(x, y); }
void game_abandon_to_menu() { cpp_game_abandon_to_menu(); }
void help_draw_page_mouse() { cpp_help_draw_page_mouse(); }
void help_draw_page_keyboard1() { cpp_help_draw_page_keyboard1(); }
void help_draw_page_keyboard2() { cpp_help_draw_page_keyboard2(); }
void help_draw_page_automap() { cpp_help_draw_page_automap(); }
void help_reset_page() { cpp_help_reset_page(); }
void help_init(bool in_game) { cpp_help_init(in_game); }
void help_leave() { cpp_help_leave(); }
bool help_mouse_in_panel(int x, int y) { return cpp_help_mouse_in_panel(x, y); }
int help_frame(int key) { return cpp_help_frame(key); }
void help_prev_page() { cpp_help_prev_page(); }
void help_next_page() { cpp_help_next_page(); }
void help_draw() { cpp_help_draw(); }

// ---- The world ------------------------------------------------------------------------------------------------------

struct world_t {
    ui_button_def table[9];
    ui_button_state buttons[9];
    int mode, pressed;
    unsigned flags;
    int paused, page, bm;
    int game_flags;
};
static void world_get(world_t *w)
{
    memset(w, 0, sizeof *w);
    memcpy(w->table, playmenu_button_table, sizeof w->table);
    memcpy(w->buttons, playmenu_buttons, sizeof w->buttons);
    w->mode = playmenu_mouse_mode;
    w->pressed = playmenu_pressed_button;
    w->flags = playmenu_flags;
    w->paused = help_paused_game;
    w->page = help_page;
    w->bm = help_bkgrnd_bm;
    w->game_flags = game_flags;
}
static void world_set(const world_t *w)
{
    memcpy(playmenu_button_table, w->table, sizeof w->table);
    memcpy(playmenu_buttons, w->buttons, sizeof w->buttons);
    playmenu_mouse_mode = w->mode;
    playmenu_pressed_button = w->pressed;
    playmenu_flags = w->flags;
    help_paused_game = w->paused;
    help_page = w->page;
    help_bkgrnd_bm = w->bm;
    game_flags = w->game_flags;
}

static ui_button_def original_table[9];
static char strings[1000][24];
alignas(16) static unsigned char character_mem[0x4000];
alignas(16) static unsigned char player_mem[0x400];
alignas(16) static unsigned char object_mem[0x400];

static uint64_t rng;
static uint64_t rnd() { rng = mix(rng + 0x9e3779b97f4a7c15ull); return rng; }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }

static const char *const names[] = { "", "MenuPopup-New", "crossbox2", "x.tga", "a.b", "Z", "MenuPopup-bkg",
                                     "LongNameWithoutAnyDot_0123456789ab" };
static const int keys[] = { 0, 0, 0, KEY_ESC, KEY_ESC, KEY_PAD8, KEY_PAD4, KEY_UP, KEY_PAGEUP, KEY_LEFT, KEY_ENTER,
                            KEY_SPACE, KEY_PAD6, KEY_PAD2, KEY_RIGHT, KEY_DOWN, KEY_PAGEDOWN, 0x02, 0x10, 0x3b, 0xd2 };

static void random_world()
{
    memcpy(playmenu_button_table, original_table, sizeof original_table);
    for (int i = 0; i < 9; i++) {
        ui_button_def *d = &playmenu_button_table[i];
        if (rndi(4) == 0) {
            memset(d->name, 0, sizeof d->name);
            strncpy(d->name, names[rndi(8)], sizeof d->name - 1);
        }
        if (rndi(5) == 0 && i < 8)        // flag 4 on entry 8 would read a record past the array (see the notes)
            d->flags = rndi(8);
        if (rndi(4) == 0)
            for (int r = 0; r < 3; r++) {
                d->pos[r][0] = rndi(1200) - 100;
                d->pos[r][1] = rndi(900) - 100;
            }
        ui_button_state *b = &playmenu_buttons[i];
        b->flags = rndi(8);
        b->bitmap = rndi(2801) - 1;
        b->x = rndi(1100) - 50;
        b->y = rndi(800) - 50;
        b->w = rndi(300);
        b->h = rndi(200);
    }
    playmenu_mouse_mode = rndi(4) - (rndi(8) == 0 ? 1 : 0);
    playmenu_pressed_button = rndi(11) - 1;   // -1..9: 9 is out of range (the range test)
    playmenu_flags = (unsigned)rndi(4);
    int on = rndi(9);
    if (rndi(3)) {
        game_mouse_x = playmenu_buttons[on].x + rndi(playmenu_buttons[on].w + 1);
        game_mouse_y = playmenu_buttons[on].y + rndi(playmenu_buttons[on].h + 1);
    } else {
        game_mouse_x = rndi(1100) - 50;
        game_mouse_y = rndi(800) - 50;
    }
    player_input[0] = rndi(4) == 0 ? 0x10 : (unsigned)rndi(16) & ~0x10u;
    game_flags = (int)(rnd() & 0x800f);
    resolution_index = rndi(3);
    ui_hires = rndi(2);
    path_interface = rndi(40);
    cur_level_index = rndi(60);
    help_paused_game = rndi(4);
    help_page = rndi(8) - 2;                  // -2..5: the range test of help_draw
    help_bkgrnd_bm = rndi(2801) - 1;
    cur_character->flags = (unsigned)rnd();
    mp_local_player = rndi(4) == 0 ? NULL : (mp_player *)player_mem;
    if (!mp_local_player)
        cur_character->flags &= ~0x80u;   // game_abandon_to_menu reads mp_local_player when the leader is dead
    ((mp_player *)player_mem)->flags = (unsigned)rnd();
    ((mp_player *)player_mem)->object = (Player *)object_mem;
    ((Player *)object_mem)->handle = rndi(100000);
    uint32_t m = (uint32_t)rnd();
    memcpy(&gr_bitmap_wrap_mode, &m, 4);
    m = (uint32_t)rnd();
    memcpy(&gr_string_mode, &m, 4);
    // Some localized strings change per case (the empty string, a format with %s, one without).
    static char s659[32], s912[32], s911[64];
    static const char *const f659[] = { "Cannot save in %s.", "%s", "x", "" };
    static const char *const f912[] = { "Page %d/%d", "%d-%d", "", "Page" };
    strcpy(s659, f659[rndi(4)]);
    strcpy(s912, f912[rndi(4)]);
    snprintf(s911, sizeof s911, "press %d", rndi(100));
    localize_strings[659] = s659;
    localize_strings[912] = s912;
    localize_strings[911] = s911;
    // A slot of the key tables may be NULL (localize_string_or_invalid then answers "INVALID").
    for (int k = 835; k <= 910; k++)
        localize_strings[k] = rndi(30) ? strings[k] : NULL;
}

enum { F_COUNT = RS_UI_SCREENS_COUNT };
static const char *const fn_names[F_COUNT] = {
    "playmenu_load_bitmaps", "playmenu_init", "playmenu_leave", "playmenu_frame", "playmenu_handle_click",
    "playmenu_update_buttons", "playmenu_button_action", "playmenu_confirm_new_game", "mainmenu_confirm_new_game_cb",
    "playmenu_open_save", "open_saveload_screen", "playmenu_confirm_quit", "mainmenu_confirm_quit_cb", "playmenu_draw",
    "playmenu_mouse_in_panel", "game_abandon_to_menu", "help_draw_page_mouse", "help_draw_page_keyboard1",
    "help_draw_page_keyboard2", "help_draw_page_automap", "help_reset_page", "help_init", "help_leave",
    "help_mouse_in_panel", "help_frame", "help_prev_page", "help_next_page", "help_draw",
};

// One side of a call: returns the function's int result (0 for void).
static long long run(int f, bool rust, int a, int b)
{
#define V(id, name, ...) case id: rust ? rs_ui_screens_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__); return 0;
#define R(id, name, ...) case id: return rust ? rs_ui_screens_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__);
    switch (f) {
    V(RS_UI_SCREENS_PLAYMENU_LOAD_BITMAPS, playmenu_load_bitmaps)
    V(RS_UI_SCREENS_PLAYMENU_INIT, playmenu_init)
    V(RS_UI_SCREENS_PLAYMENU_LEAVE, playmenu_leave)
    R(RS_UI_SCREENS_PLAYMENU_FRAME, playmenu_frame, a)
    R(RS_UI_SCREENS_PLAYMENU_HANDLE_CLICK, playmenu_handle_click, a)
    V(RS_UI_SCREENS_PLAYMENU_UPDATE_BUTTONS, playmenu_update_buttons)
    V(RS_UI_SCREENS_PLAYMENU_BUTTON_ACTION, playmenu_button_action, a)
    V(RS_UI_SCREENS_PLAYMENU_CONFIRM_NEW_GAME, playmenu_confirm_new_game)
    V(RS_UI_SCREENS_MAINMENU_CONFIRM_NEW_GAME_CB, mainmenu_confirm_new_game_cb, a)
    V(RS_UI_SCREENS_PLAYMENU_OPEN_SAVE, playmenu_open_save)
    V(RS_UI_SCREENS_OPEN_SAVELOAD_SCREEN, open_saveload_screen)
    V(RS_UI_SCREENS_PLAYMENU_CONFIRM_QUIT, playmenu_confirm_quit)
    V(RS_UI_SCREENS_MAINMENU_CONFIRM_QUIT_CB, mainmenu_confirm_quit_cb, a)
    V(RS_UI_SCREENS_PLAYMENU_DRAW, playmenu_draw)
    R(RS_UI_SCREENS_PLAYMENU_MOUSE_IN_PANEL, playmenu_mouse_in_panel, a, b)
    V(RS_UI_SCREENS_GAME_ABANDON_TO_MENU, game_abandon_to_menu)
    V(RS_UI_SCREENS_HELP_DRAW_PAGE_MOUSE, help_draw_page_mouse)
    V(RS_UI_SCREENS_HELP_DRAW_PAGE_KEYBOARD1, help_draw_page_keyboard1)
    V(RS_UI_SCREENS_HELP_DRAW_PAGE_KEYBOARD2, help_draw_page_keyboard2)
    V(RS_UI_SCREENS_HELP_DRAW_PAGE_AUTOMAP, help_draw_page_automap)
    V(RS_UI_SCREENS_HELP_RESET_PAGE, help_reset_page)
    V(RS_UI_SCREENS_HELP_INIT, help_init, a != 0)
    V(RS_UI_SCREENS_HELP_LEAVE, help_leave)
    R(RS_UI_SCREENS_HELP_MOUSE_IN_PANEL, help_mouse_in_panel, a, b)
    R(RS_UI_SCREENS_HELP_FRAME, help_frame, a)
    V(RS_UI_SCREENS_HELP_PREV_PAGE, help_prev_page)
    V(RS_UI_SCREENS_HELP_NEXT_PAGE, help_next_page)
    V(RS_UI_SCREENS_HELP_DRAW, help_draw)
    }
#undef V
#undef R
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    memcpy(original_table, playmenu_button_table, sizeof original_table);
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "str%d", i);
        localize_strings[i] = strings[i];
    }
    cur_character = (Character *)character_mem;

    static log_t log_c, log_r;
    long calls[F_COUNT] = { 0 }, diffs[F_COUNT] = { 0 };
    long total = 0;
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    for (long c = 0; c < cases; c++) {
        int f = (int)(c % F_COUNT);
        random_world();
        int a, b = rndi(1000);
        if (f == RS_UI_SCREENS_PLAYMENU_FRAME || f == RS_UI_SCREENS_PLAYMENU_HANDLE_CLICK || f == RS_UI_SCREENS_HELP_FRAME)
            a = keys[rndi((int)(sizeof keys / sizeof keys[0]))];
        else if (f == RS_UI_SCREENS_PLAYMENU_BUTTON_ACTION)
            a = rndi(11) - 1;
        else if (f == RS_UI_SCREENS_MAINMENU_CONFIRM_NEW_GAME_CB || f == RS_UI_SCREENS_MAINMENU_CONFIRM_QUIT_CB)
            a = rndi(4) - 1;
        else if (f == RS_UI_SCREENS_HELP_INIT)
            a = rndi(2);
        else if (f == RS_UI_SCREENS_PLAYMENU_MOUSE_IN_PANEL) {
            a = playmenu_buttons[0].x + rndi(playmenu_buttons[0].w + 3) - 1;
            b = playmenu_buttons[0].y + rndi(playmenu_buttons[0].h + 3) - 1;
        } else
            a = rndi(1000);
        world_t w0, wc, wr;
        world_get(&w0);
        case_seed = rnd();

        cur_log = &log_c; log_c.n = 0; call_no = 0;
        long long vc = run(f, false, a, b);
        world_get(&wc);

        world_set(&w0);
        cur_log = &log_r; log_r.n = 0; call_no = 0;
        long long vr = run(f, true, a, b);
        world_get(&wr);

        calls[f]++;
        bool same = vc == vr && log_c.n == log_r.n && !memcmp(log_c.v, log_r.v, sizeof(uint64_t) * log_c.n) &&
                    !memcmp(&wc, &wr, sizeof wc);
        if (!same) {
            if (diffs[f] < 3)
                printf("  differs: %s case %ld (a %d): result %lld / %lld, log %d / %d, world %s\n", fn_names[f], c, a, vc,
                       vr, log_c.n, log_r.n, memcmp(&wc, &wr, sizeof wc) ? "differs" : "same");
            diffs[f]++;
            total++;
        }
    }
    printf("ui_screens difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < F_COUNT; f++)
        printf("  %-30s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("ui_screens difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
