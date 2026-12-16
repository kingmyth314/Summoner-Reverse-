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

static int st_on = -1;          // -1: the keys not read yet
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

static void st_screen_hash(st_hasher &x)
{
    switch (interface_cur_screen) {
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
}

static void st_screen_dump(FILE *f, int frame)
{
    switch (interface_cur_screen) {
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
    fprintf(st_file, "# screentrace 2\n");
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
