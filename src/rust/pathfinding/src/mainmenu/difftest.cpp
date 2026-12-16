// The differential test of the Rust port's mainmenu module (2026-12-15, round 5 pilot; src/rust/notes/mainmenu.md):
// all 15 functions of game/new_mainmenu.cpp on random menu states, the C++ reference body (cpp_<name>, the unit
// compiled with RUST_MAINMENU) against the Rust export (rs_mainmenu_<name>), with stand-ins for every game function
// the unit and the glue's shims call. Each stand-in logs its call (an id and its arguments: numbers, float bits, the
// contents of the strings and string arrays it was given, an id for the message box callback) and answers from a hash
// of the case seed and the call's position in the log, so two sides that make the same calls in the same order get
// the same answers and any other order shows. After each side the log, the return value and the menu's state (the
// button table, the button records, the mouse mode, the pressed button, play_intro_movies) are kept; the state is
// written back before the other side runs. Built and run by tools/rust-mainmenu-difftest.mjs. Not original code; no
// game files.
//
//   mainmenu-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "engine/rust/mainmenu_rust.h"
#include "vsdk/gr/gr.h"
#include "vsdk/os/key.h"
#include "vsdk/localize/localize.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_mainmenu.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/conversation.h"

// ---- The unit's data (defined by the unit) and the other units' data it reads (defined here) ------------------------

extern ui_button_def mainmenu_button_table[13];
extern ui_button_state mainmenu_buttons[13];
extern int mainmenu_mouse_mode;
extern int mainmenu_pressed_button;

bool play_intro_movies;
int game_mouse_x, game_mouse_y;
int resolution_index;
int ui_hires;
const char *ui_bitmap_suffix_tga[2] = { "640.tga", "1024.tga" };
int path_interface;
char *localize_strings[1000];
int nw_network_status, nw_networking_ok, nw_winsock_started;
void *conversation_save_table[357 * 4];
level_script_info level_script_table[NUM_LEVEL_SCRIPTS];
gr::Mode gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3);

extern "C" {
extern void (*const rs_mainmenu_cb_network_cb)(int);
extern void (*const rs_mainmenu_cb_network_cb2)(int);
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

#define LOG_MAX 1024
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
static void call(int id) { lg(0x1000 + id); call_no++; }

// ---- The stand-ins ---------------------------------------------------------------------------------------------------

static const float scales[] = { 1.0f, 2.5f, 1.3333334f, 0.625f, 1.40625f, 0.7f, 1.6f, 2.0833333f, 0.0f, 3.1f };

float ui_get_scale() { call(1); return scales[ans_int(1, 10)]; }
int bm_load(const char *name, int path_id, int unk)
{
    call(2); lg(sh(name)); lg(path_id); lg(unk);
    return ans_bool(2, 10) ? -1 : ans_int(3, 2800);
}
void bm_get_dimensions(int bm, int *w, int *h)
{
    call(3); lg(bm);
    *w = ans_int(4, 2049) - 1;
    *h = ans_int(5, 2049) - 1;
}
void movie_play(const char *name) { call(4); lg(sh(name)); }
bool snd_is_eax_enabled() { call(5); return ans_bool(6, 50); }
int music_find_by_name(const char *name) { call(6); lg(sh(name)); return ans_int(7, 40) - 1; }
void music_play(int index, bool loop) { call(7); lg(index); lg(loop); }
void empty_frame_hook_40acc0() { call(8); }
bool point_in_rect(int px, int py, int x, int y, int w, int h)
{
    call(9); lg(px); lg(py); lg(x); lg(y); lg(w); lg(h);
    return px >= x && px < x + w && py >= y && py < y + h;
}
bool mouse_was_pressed(int button) { call(10); lg(button); return ans_bool(8, 40); }
bool mouse_is_down(int button) { call(11); lg(button); return ans_bool(9, 50); }
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    call(12); lg(handle); lg(fb(volume)); lg(fb(pan)); lg(unused); lg(group);
    return ans_int(10, 100);
}
void open_saveload_screen() { call(13); }
void hud_key_help() { call(14); }
void goto_credits() { call(15); }
void game_change_level(const char *filename, void *arg) { call(16); lg(sh(filename)); lg((uint64_t)(uintptr_t)arg); }
void ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                         void (*callback)(int), int flags)
{
    call(17); lg(sh(title)); lg(sh(text)); lg(x); lg(y); lg(num_buttons);
    for (int i = 0; i < num_buttons && i < 4; i++)
        lg(sh(buttons[i]));
    // The C++ passes the public name, the Rust the glue's pointer to it (renamed in this test): the same function.
    if (callback == mainmenu_check_network_cb || callback == rs_mainmenu_cb_network_cb)
        lg(1);
    else if (callback == mainmenu_check_network_cb2 || callback == rs_mainmenu_cb_network_cb2)
        lg(2);
    else
        lg(0xbad);
    lg(flags);
}
void gameseq_set_state(int state) { call(18); lg(state); }
void interface_set_screen(int id, void *arg) { call(19); lg(id); lg((uint64_t)(uintptr_t)arg); }
void gr_set_color(int r, int g, int b, int a) { call(20); lg(r); lg(g); lg(b); lg(a); }
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode)
{
    uint32_t m;
    memcpy(&m, &mode, 4);
    call(21); lg(bm); lg(x); lg(y); lg(m);
}

// ---- The public names: the C++ bodies (the glue's own are renamed by the tool) -----------------------------------------

void mainmenu_load_bitmaps() { cpp_mainmenu_load_bitmaps(); }
void mainmenu_init() { cpp_mainmenu_init(); }
void mainmenu_leave() { cpp_mainmenu_leave(); }
bool mainmenu_mouse_in_panel(int x, int y) { return cpp_mainmenu_mouse_in_panel(x, y); }
int mainmenu_frame(int key) { return cpp_mainmenu_frame(key); }
int mainmenu_handle_click(int key) { return cpp_mainmenu_handle_click(key); }
void mainmenu_start_new_game() { cpp_mainmenu_start_new_game(); }
void mainmenu_check_network() { cpp_mainmenu_check_network(); }
void mainmenu_check_network_cb(int button) { cpp_mainmenu_check_network_cb(button); }
void mainmenu_check_network_cb2(int button) { cpp_mainmenu_check_network_cb2(button); }
void ui_open_options() { cpp_ui_open_options(); }
void mainmenu_quit() { cpp_mainmenu_quit(); }
void mainmenu_update_buttons() { cpp_mainmenu_update_buttons(); }
void mainmenu_button_action(int button) { cpp_mainmenu_button_action(button); }
void mainmenu_draw() { cpp_mainmenu_draw(); }

// ---- The world ------------------------------------------------------------------------------------------------------

struct world_t {
    ui_button_def table[13];
    ui_button_state buttons[13];
    int mode, pressed;
    bool intro;
};
static void world_get(world_t *w)
{
    memset(w, 0, sizeof *w);   // the padding after `intro`, for the byte compare
    memcpy(w->table, mainmenu_button_table, sizeof w->table);
    memcpy(w->buttons, mainmenu_buttons, sizeof w->buttons);
    w->mode = mainmenu_mouse_mode;
    w->pressed = mainmenu_pressed_button;
    w->intro = play_intro_movies;
}
static void world_set(const world_t *w)
{
    memcpy(mainmenu_button_table, w->table, sizeof w->table);
    memcpy(mainmenu_buttons, w->buttons, sizeof w->buttons);
    mainmenu_mouse_mode = w->mode;
    mainmenu_pressed_button = w->pressed;
    play_intro_movies = w->intro;
}

static ui_button_def original_table[13];
static char strings[1000][24];

static uint64_t rng;
static uint64_t rnd() { rng = mix(rng + 0x9e3779b97f4a7c15ull); return rng; }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }

static const char *const names[] = { "", "MainStartNewHiLite", "MainQuitPress", "x.tga", "a.b", "Z", "MainMenu-bkgrnd",
                                     "LongNameWithoutAnyDot_0123456789ab" };
static const int keys[] = { 0, 0, 0, KEY_ESC, KEY_Q, KEY_S, KEY_N, KEY_L, KEY_M, KEY_F1, KEY_F2, 0x02, 0x1c, 0x39, 0x3d };

static void random_world()
{
    memcpy(mainmenu_button_table, original_table, sizeof original_table);
    for (int i = 0; i < 13; i++) {
        ui_button_def *d = &mainmenu_button_table[i];
        if (rndi(4) == 0) {
            memset(d->name, 0, sizeof d->name);
            strncpy(d->name, names[rndi(8)], sizeof d->name - 1);
        }
        if (rndi(4) == 0)
            d->flags = rndi(8);
        if (rndi(4) == 0)
            for (int r = 0; r < 3; r++) {
                d->pos[r][0] = rndi(1200) - 100;
                d->pos[r][1] = rndi(900) - 100;
            }
        ui_button_state *b = &mainmenu_buttons[i];
        b->flags = rndi(8);
        b->bitmap = rndi(2801) - 1;
        b->x = rndi(1100) - 50;
        b->y = rndi(800) - 50;
        b->w = rndi(300);
        b->h = rndi(200);
    }
    mainmenu_mouse_mode = rndi(5) - (rndi(8) == 0 ? 1 : 0);
    mainmenu_pressed_button = rndi(13) - 1;   // -1..11 (12 would read one past the array: see the notes)
    play_intro_movies = rndi(2);
    // the cursor: often on a button
    int on = rndi(13);
    if (rndi(3)) {
        game_mouse_x = mainmenu_buttons[on].x + rndi(mainmenu_buttons[on].w + 1);
        game_mouse_y = mainmenu_buttons[on].y + rndi(mainmenu_buttons[on].h + 1);
    } else {
        game_mouse_x = rndi(1100) - 50;
        game_mouse_y = rndi(800) - 50;
    }
    resolution_index = rndi(3);
    ui_hires = rndi(2);
    path_interface = rndi(40);
    nw_network_status = rndi(5) - 1;
    nw_networking_ok = rndi(3) == 0 ? 0 : rndi(3);
    nw_winsock_started = rndi(2);
    conversation_save_table[84] = (void *)(uintptr_t)rnd();
    uint32_t m = (uint32_t)rnd();
    memcpy(&gr_bitmap_wrap_mode, &m, 4);
}

enum { F_COUNT = RS_MAINMENU_COUNT };
static const char *const fn_names[F_COUNT] = {
    "mainmenu_load_bitmaps", "mainmenu_init", "mainmenu_leave", "mainmenu_mouse_in_panel", "mainmenu_frame",
    "mainmenu_handle_click", "mainmenu_start_new_game", "mainmenu_check_network", "mainmenu_check_network_cb",
    "mainmenu_check_network_cb2", "ui_open_options", "mainmenu_quit", "mainmenu_update_buttons", "mainmenu_button_action",
    "mainmenu_draw",
};

// One side of a call: returns the function's int result (0 for void).
static long long run(int f, bool rust, int a, int b)
{
    switch (f) {
    case RS_MAINMENU_LOAD_BITMAPS: rust ? rs_mainmenu_load_bitmaps() : cpp_mainmenu_load_bitmaps(); return 0;
    case RS_MAINMENU_INIT: rust ? rs_mainmenu_init() : cpp_mainmenu_init(); return 0;
    case RS_MAINMENU_LEAVE: rust ? rs_mainmenu_leave() : cpp_mainmenu_leave(); return 0;
    case RS_MAINMENU_MOUSE_IN_PANEL: return rust ? rs_mainmenu_mouse_in_panel(a, b) : cpp_mainmenu_mouse_in_panel(a, b);
    case RS_MAINMENU_FRAME: return rust ? rs_mainmenu_frame(a) : cpp_mainmenu_frame(a);
    case RS_MAINMENU_HANDLE_CLICK: return rust ? rs_mainmenu_handle_click(a) : cpp_mainmenu_handle_click(a);
    case RS_MAINMENU_START_NEW_GAME: rust ? rs_mainmenu_start_new_game() : cpp_mainmenu_start_new_game(); return 0;
    case RS_MAINMENU_CHECK_NETWORK: rust ? rs_mainmenu_check_network() : cpp_mainmenu_check_network(); return 0;
    case RS_MAINMENU_CHECK_NETWORK_CB: rust ? rs_mainmenu_check_network_cb(a) : cpp_mainmenu_check_network_cb(a); return 0;
    case RS_MAINMENU_CHECK_NETWORK_CB2: rust ? rs_mainmenu_check_network_cb2(a) : cpp_mainmenu_check_network_cb2(a); return 0;
    case RS_MAINMENU_UI_OPEN_OPTIONS: rust ? rs_mainmenu_ui_open_options() : cpp_ui_open_options(); return 0;
    case RS_MAINMENU_QUIT: rust ? rs_mainmenu_quit() : cpp_mainmenu_quit(); return 0;
    case RS_MAINMENU_UPDATE_BUTTONS: rust ? rs_mainmenu_update_buttons() : cpp_mainmenu_update_buttons(); return 0;
    case RS_MAINMENU_BUTTON_ACTION: rust ? rs_mainmenu_button_action(a) : cpp_mainmenu_button_action(a); return 0;
    case RS_MAINMENU_DRAW: rust ? rs_mainmenu_draw() : cpp_mainmenu_draw(); return 0;
    }
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    memcpy(original_table, mainmenu_button_table, sizeof original_table);
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "str%d", i);
        localize_strings[i] = strings[i];
    }
    static const char *const lnames[] = { "Wolong", "lenele1b", "test", "masad", "sewer" };
    for (int i = 0; i < NUM_LEVEL_SCRIPTS; i++)
        level_script_table[i].name = lnames[i % 5];

    static log_t log_c, log_r;
    long calls[F_COUNT] = { 0 }, diffs[F_COUNT] = { 0 };
    long total = 0;
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    for (long c = 0; c < cases; c++) {
        int f = (int)(c % F_COUNT);
        random_world();
        int a, b = rndi(1000);
        if (f == RS_MAINMENU_FRAME || f == RS_MAINMENU_HANDLE_CLICK)
            a = keys[rndi(15)];
        else if (f == RS_MAINMENU_BUTTON_ACTION)
            a = rndi(16) - 2;
        else if (f == RS_MAINMENU_CHECK_NETWORK_CB || f == RS_MAINMENU_CHECK_NETWORK_CB2)
            a = rndi(4) - 1;
        else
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
    printf("mainmenu difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < F_COUNT; f++)
        printf("  %-26s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("mainmenu difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
