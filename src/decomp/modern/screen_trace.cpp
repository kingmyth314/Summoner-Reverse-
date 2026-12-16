// screen_trace.cpp - the interface's screen-state trace (round 5 pilot "mainmenu", 2026-12-15; src/rust/notes/mainmenu.md).
// Not original source. The 64-bit host only (FIXED_BUILD and MODERN_BUILD); called once per frame from exp_frame_end
// (experimental/exp_hooks.cpp), after the state's frame ran and before FrameEnd.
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
//   - the current screen's own state. Only the main menu (screen 14) so far: its mouse mode, pressed button and the
//     13 button records (flags, bitmap by file name, position, size). A later screen port adds its own part here.
// Whenever the hash differs from the previous frame's (and every ScreenTraceEvery frames, default 0 = never, and every
// frame from ScreenTraceDumpFrom to ScreenTraceDumpTo), the readable fields follow as "D <frame> ..." lines, so that
// tools/screen-trace-diff.mjs can name the field that differs: a frame's state is that of the last D lines at or
// before it. ScreenTraceLast=N: no lines after frame N. ScreenTraceBeforeEpoch=1: also the frames before the first
// epoch (epoch 0; their frame numbers depend on load times, so two runs only line up after an epoch).
//
// [Debug] ScreenTraceDraws=1 (off by default; needs ScreenTrace=1) adds the 2D draws of the interface: every call of
// the widescreen wrappers ui_gr_string / ui_gr_bitmap / ui_gr_bitmap_ex / ui_gr_bitmap_stretched in the frame (kind,
// position, sizes, mode, the string or the bitmap's file name), as a second hash on the S line ("d <hash> n <count>")
// and as "D <frame> W <i> ..." lines when either hash changed. Without a hook in those files (not the pilot's to
// change) it patches the wrappers at start (below); text drawn by gr_string directly, outside the interface's
// wrappers, is not seen (Inferred from the code, 2026-12-15).
#ifdef FIXED_BUILD

#include <windows.h>
#include <stdio.h>
#include <string.h>
#include "modern/modern.h"
#include "experimental/experimental.h"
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
// The main menu's records (game/new_mainmenu.cpp; no header declares them).
extern ui_button_state mainmenu_buttons[13];
extern int mainmenu_mouse_mode;
extern int mainmenu_pressed_button;
extern int game_mouse_z;                // game/unnamed_dialogue_table_0x4feb50.cpp (no header declares it)

static int st_on = -1;          // -1: the keys not read yet
static FILE *st_file;
static char st_path[MAX_PATH];
static int st_every, st_from, st_to, st_last, st_before_epoch;
static int st_epoch_seen = -1;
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
    if (interface_cur_screen == 14) {
        x.i(mainmenu_mouse_mode);
        x.i(mainmenu_pressed_button);
        for (int k = 0; k < 13; k++) {
            const ui_button_state *b = &mainmenu_buttons[k];
            x.i(b->flags);
            x.s(bm_name(b->bitmap), 64);
            x.i(b->x); x.i(b->y); x.i(b->w); x.i(b->h);
        }
    }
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
    if (interface_cur_screen == 14) {
        fprintf(f, "D %d S14 mode %d pressed %d\n", frame, mainmenu_mouse_mode, mainmenu_pressed_button);
        for (int k = 0; k < 13; k++) {
            const ui_button_state *b = &mainmenu_buttons[k];
            char n[80];
            st_word(n, sizeof n, bm_name(b->bitmap), 64);
            fprintf(f, "D %d B14 %d flags %x bm %s rect %d,%d,%d,%d\n", frame, k, b->flags, n, b->x, b->y, b->w, b->h);
        }
    }
}

// ---- [Debug] ScreenTraceDraws=1: the 2D draws of the interface (a pilot's workaround) ---------------------------------
// The interface's 2D drawing goes through the widescreen wrappers ui_gr_string / ui_gr_bitmap / ui_gr_bitmap_ex /
// ui_gr_bitmap_stretched (experimental/widescreen.cpp; every interface unit calls them through experimental/ui_shift.h's
// defines). Neither that file nor gr_font.cpp was the pilot's to change, so with this key the trace patches the four
// wrappers' first 12 bytes at start with a jump here (mov rax, imm64; jmp rax); each hook records the call, puts the
// original bytes back, calls the wrapper, and writes the jump again. Single-threaded: only the game thread draws. The
// proper form is one hook pointer per wrapper (the request in src/rust/notes/mainmenu.md). Off by default: without the
// key nothing is patched. Each frame's draws go into a second hash ("d <hash> n <count>" on the S line) and, when either
// hash changed, "D <frame> W <i> ..." lines (at most 400 per frame).
void ui_gr_bitmap(int bm, int x, int y, gr::Mode mode);
void ui_gr_bitmap_ex(int bm, int x, int y, int w, int h, int sx, int sy, gr::Mode mode);
void ui_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode);
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode);

struct st_patch {
    unsigned char *fn;
    unsigned char orig[12], jmp[12];
    bool ok;
};
static st_patch st_p_string, st_p_bitmap, st_p_bitmap_ex, st_p_bitmap_st;
static int st_draws_on;

static void st_patch_install(st_patch *p, void *fn, void *hook)
{
    p->fn = (unsigned char *)fn;
    memcpy(p->orig, p->fn, 12);
    p->jmp[0] = 0x48;                 // mov rax, imm64
    p->jmp[1] = 0xb8;
    memcpy(p->jmp + 2, &hook, 8);
    p->jmp[10] = 0xff;                // jmp rax
    p->jmp[11] = 0xe0;
    DWORD old;
    p->ok = VirtualProtect(p->fn, 12, PAGE_EXECUTE_READWRITE, &old) != 0;
    if (p->ok) {
        memcpy(p->fn, p->jmp, 12);
        FlushInstructionCache(GetCurrentProcess(), p->fn, 12);
    }
}
#define ST_CALL_ORIGINAL(p, call)                                                                                    \
    do {                                                                                                               \
        memcpy((p)->fn, (p)->orig, 12);                                                                                \
        call;                                                                                                          \
        memcpy((p)->fn, (p)->jmp, 12);                                                                                 \
    } while (0)

#define ST_DRAWS_MAX 400
struct st_draw {
    char kind;                        // 's' string, 'b' bitmap, 'e' bitmap_ex, 't' bitmap_stretched
    int v[9];                         // x, y and the rest of the integer arguments
    int nv;
    unsigned mode;
    char text[72];                    // the string, or the bitmap's file name
};
static st_draw st_draws[ST_DRAWS_MAX];
static int st_draw_count;
static st_hasher st_draw_hash = { 1469598103934665603ull };

static void st_record(char kind, const int *v, int nv, gr::Mode mode, const char *text)
{
    unsigned m;
    memcpy(&m, &mode, sizeof m);
    st_hasher &x = st_draw_hash;
    x.i(kind);
    for (int k = 0; k < nv; k++)
        x.i(v[k]);
    x.i((int)m);
    x.s(text, 1024);
    if (st_draw_count < ST_DRAWS_MAX) {
        st_draw *d = &st_draws[st_draw_count];
        d->kind = kind;
        d->nv = nv;
        memcpy(d->v, v, sizeof(int) * nv);
        d->mode = m;
        st_word(d->text, sizeof d->text, text, 64);
    }
    st_draw_count++;
}

static void st_hook_string(int x, int y, const char *s, int font, gr::Mode mode)
{
    int v[3] = { x, y, font };
    st_record('s', v, 3, mode, s ? s : "(null)");
    ST_CALL_ORIGINAL(&st_p_string, ui_gr_string(x, y, s, font, mode));
}
static void st_hook_bitmap(int bm, int x, int y, gr::Mode mode)
{
    int v[2] = { x, y };
    st_record('b', v, 2, mode, bm_name(bm));
    ST_CALL_ORIGINAL(&st_p_bitmap, ui_gr_bitmap(bm, x, y, mode));
}
static void st_hook_bitmap_ex(int bm, int x, int y, int w, int h, int sx, int sy, gr::Mode mode)
{
    int v[6] = { x, y, w, h, sx, sy };
    st_record('e', v, 6, mode, bm_name(bm));
    ST_CALL_ORIGINAL(&st_p_bitmap_ex, ui_gr_bitmap_ex(bm, x, y, w, h, sx, sy, mode));
}
static void st_hook_bitmap_st(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode)
{
    int v[8] = { x, y, w, h, sx, sy, sw, sh };
    st_record('t', v, 8, mode, bm_name(bm));
    ST_CALL_ORIGINAL(&st_p_bitmap_st, ui_gr_bitmap_stretched(bm, x, y, w, h, sx, sy, sw, sh, mode));
}

static void st_draws_install()
{
    st_patch_install(&st_p_string, (void *)&ui_gr_string, (void *)&st_hook_string);
    st_patch_install(&st_p_bitmap, (void *)&ui_gr_bitmap, (void *)&st_hook_bitmap);
    st_patch_install(&st_p_bitmap_ex, (void *)&ui_gr_bitmap_ex, (void *)&st_hook_bitmap_ex);
    st_patch_install(&st_p_bitmap_st, (void *)&ui_gr_bitmap_stretched, (void *)&st_hook_bitmap_st);
    modern_log("screen trace: draws %s", st_p_string.ok && st_p_bitmap.ok && st_p_bitmap_ex.ok && st_p_bitmap_st.ok
                                             ? "recorded (four wrappers patched)" : "NOT recorded (VirtualProtect failed)");
}

static void st_dump_draws(int frame)
{
    static const char *const kinds = "sbet";
    static const char *const names[] = { "string", "bitmap", "bitmap_ex", "stretched" };
    int n = st_draw_count < ST_DRAWS_MAX ? st_draw_count : ST_DRAWS_MAX;
    for (int k = 0; k < n; k++) {
        const st_draw *d = &st_draws[k];
        const char *name = names[strchr(kinds, d->kind) - kinds];
        fprintf(st_file, "D %d W %d kind %s at %d,%d", frame, k, name, d->v[0], d->v[1]);
        if (d->kind == 's')
            fprintf(st_file, " font %d", d->v[2]);
        else if (d->nv > 2) {
            fprintf(st_file, " args ");
            for (int j = 2; j < d->nv; j++)
                fprintf(st_file, "%s%d", j > 2 ? "," : "", d->v[j]);
        }
        fprintf(st_file, " mode %x %s %s\n", d->mode, d->kind == 's' ? "text" : "bm", d->text);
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
    fprintf(st_file, "# screentrace 1\n");
    modern_log("screen trace: %s", st_path);
    st_on = 1;
    if (st_draws_on)
        st_draws_install();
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
        st_have_prev = false;
        fprintf(st_file, "E %d\n", epoch);
    }
    unsigned long long h = st_hash(), dh = st_draw_hash.h;
    fprintf(st_file, "S %d st %d scr %d m %d,%d h %016llx", frame, gameseq_state_cur, interface_cur_screen,
            game_mouse_x, game_mouse_y, h);
    if (st_draws_on)
        fprintf(st_file, " d %016llx n %d", dh, st_draw_count);
    fputc('\n', st_file);
    if (!st_have_prev || h != st_prev_hash || (st_draws_on && dh != st_prev_draw_hash) ||
        (st_every > 0 && frame % st_every == 0) || (frame >= st_from && frame <= st_to)) {
        st_dump(frame);
        if (st_draws_on)
            st_dump_draws(frame);
    }
    st_prev_hash = h;
    st_prev_draw_hash = dh;
    st_have_prev = true;
    st_draws_reset();
    fflush(st_file);   // every frame: the run may end by the process being stopped
}

#endif // FIXED_BUILD
