// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module dialogue (the dialogue box, the
// dialogue table and new_dialogue) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_DIALOGUE. Not
// original code. Notes: src/rust/notes/dialogue.md.
//
// The public names of the units' 57 ported functions are defined here (the units' own bodies are cpp_<name> under
// RUST_DIALOGUE, include/engine/rust/dialogue_rust.h); the virtual ones (the boxes' reset / draw / layout, the records'
// draw) are what clang's vtables point at. --rust: each forwards to the Rust export rs_dialogue_<name>. Check build
// (--rust-check), the outermost call only (the depth guard):
// - compared (snapshot of the units' memory: both boxes, dialogue_selected_topic, the panel's title, buttons, built flag
//   and mode, plus the records a member writes through `this`, its argument and the list tail; Rust first, the snapshot
//   written back, the C++, the results and the bytes compared; the game keeps the C++'s): every function that only
//   changes state. Their callees outside the units only read (the font, gr_split_str, the mouse, the TextFile reads
//   within its object) or write inside the snapshot; localize_topic_name rewrites its buffer with the same text.
// - compared with a dry run (dialogue_frame, dialogue_leave, parse_cflags): the Rust runs first in dry mode, in which
//   the shims that act on the world (the conversation's end_cleanup / request_end / choose_topic, the HUD message,
//   TextFile::Close, the interface screen) do nothing and record that they were asked; sounds are swallowed without
//   a record (they change nothing the comparison reads; the C++ side plays them). If the Rust asked for
//   none, the call is compared as above; if it asked for one, the snapshot is written back and the C++ runs alone (the
//   call is counted as a C++ call, not as compared): the Rust is its own predictor of whether the call acts.
// - trace-only (they draw, load bitmaps or change the screen): the two record drawers, the two box drawers (they also
//   step the scroll animation and its timer), dialogue_draw (it also adds the "more" / "end" entry and sets the
//   entries' states), dialogue_load_bitmaps, dialogue_screen_open / _close. The screen trace's draw hash, GrTrace and
//   the screen 13 state hash check them across builds.
// No function of the units draws a random number. Differences go to experimental.log ("rust dialogue: <name> differs
// ..."), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// Planted faults (acceptance; never in a normal build): --define DIALOGUE_PLANT_STATE (the Rust's set_rect stores one
// line more: the screen 13 state hash), --define DIALOGUE_PLANT_DRAW (the Rust draws spoken text 1 px right: the draw
// hash only).
#if defined(RUST_DIALOGUE) && !defined(RUST_DIALOGUE_RETIRED)   // round 15 stage 2: nothing of this file is left in the retired build

#include <stdio.h>
#include <string.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/parse/parse.h"
#include "vsdk/localize/localize.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_dialogue.h"
#include "levelscripts/conversation.h"
#include "engine/rust/dialogue_rust.h"
#define RG_SNAP_RANGES 256
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

#ifdef FIXED_BUILD
// The widescreen wrappers the units' calls become (experimental/ui_shift.h, included last by the units).
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode);
void ui_gr_get_clip(int *x, int *y, int *w, int *h);
namespace gr {
void ui_set_clip(int x, int y, int w, int h);
}
int ui_mouse_get_pos(int *x, int *y, int *z);
#endif

// The units' data no header declares.
extern char dialogue_title[64];
extern ui_button_state dialogue_buttons[2];
extern bool dialogue_topic_box_built;
extern int dialogue_mode;
extern int game_mouse_z;
void empty_function();

static const char *const fn_names[RS_DIALOGUE_COUNT] = {
    "dialogue_line::split_quotes", "dialogue_box::layout", "dialogue_box::alloc_label", "dialogue_box::free_label",
    "dialogue_topic_list::layout", "dialogue_line::init", "dialogue_line::draw", "dialogue_topic_entry::init",
    "dialogue_topic_entry::draw", "dialogue_box_base::reset", "dialogue_box_base::set_rect", "dialogue_box::add_text",
    "dialogue_box::first_visible_line", "dialogue_box::last_visible_line", "dialogue_box::scroll_next_page",
    "dialogue_box::line_fits", "dialogue_box::reset", "dialogue_box::draw", "dialogue_topic_list::add",
    "dialogue_topic_list::item_visible", "dialogue_topic_list::item_y", "dialogue_topic_list::reset",
    "dialogue_topic_list::draw", "dialogue_topic_box_reset", "dialogue_topic_box_add_kind3", "dialogue_screen_open",
    "dialogue_screen_close", "dialogue_show_line",
    "dialogue_load_bitmaps", "dialogue_init", "dialogue_leave", "dialogue_frame", "dialogue_draw", "dialogue_mouse_in_panel",
    "conversation_speaker::init", "conversation_speaker::find_topic", "conversation_speaker::refresh_topic_flags",
    "conversation_topic::init", "conversation_speaker::add_topic", "conversation_topic::add_line",
    "conversation_topic::push_add_topic", "conversation_topic::push_remove_topic", "conversation_topic::push_add_initial_topic",
    "conversation_topic::push_remove_initial_topic", "conversation_topic::push_hide_topic", "conversation_topic::push_unhide_topic",
    "conversation_topic::push_hide_quest", "conversation_topic::push_unhide_quest", "conversation_topic::push_set_important",
    "conversation_topic::push_clear_important", "conversation_topic::push_set_hail_topic", "conversation::parse_cflags",
    "dialogue_accept_line_kind", "dialogue_accept_ref_kind", "dialogue_action::init", "conversation_line::init",
    "conversation_line::append_action",
};
// 1 = compared (frame, leave and parse_cflags only when the Rust's dry run did not act: above).
static const unsigned char fn_checked[RS_DIALOGUE_COUNT] = {
    1, 1, 1, 1, 1, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 0, 1, 1, 0, 0, 1,
    0, 1, 1, 1, 0, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
};
RG_COUNTERS(RS_DIALOGUE_COUNT);
RG_MODULE(M, "dialogue", RS_DIALOGUE_COUNT, fn_names, rs_dialogue_counters, fn_checked);
#ifdef RUST_DIALOGUE_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit()
{
    char extra[128];
    snprintf(extra, sizeof extra, "events: row overflow %llu, segment overflow %llu", rs_dialogue_counters[RS_DIALOGUE_E_ROW_OVERFLOW],
             rs_dialogue_counters[RS_DIALOGUE_E_SEG_OVERFLOW]);
    rg_report(&M, &fmt, check, "at exit", extra);
}
#endif

void rust_dialogue_frame()
{
#ifdef FIXED_BUILD
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
#if defined(DIALOGUE_PLANT_STATE)
        rs_dialogue_plant = 1;
#elif defined(DIALOGUE_PLANT_DRAW)
        rs_dialogue_plant = 2;
#endif
        exp_log("rust dialogue: %s%s", check ? "check mode (--rust-check)" : "--rust",
                rs_dialogue_plant ? (rs_dialogue_plant == 1 ? " (planted fault: state)" : " (planted fault: draw)") : "");
    }
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
#endif
}
void rust_dialogue_level_loaded() {}

// ---- The shims (the Rust's calls out of the units) -------------------------------------------------------------------

// Dry mode (check build): the shims that act on the world record the request instead.
static bool dry, dry_acted;
#define DRY_RETURN(v)                                                                                                  \
    do {                                                                                                               \
        if (dry) {                                                                                                     \
            dry_acted = true;                                                                                          \
            return v;                                                                                                  \
        }                                                                                                              \
    } while (0)

static_assert(sizeof(gr::Mode) == 4, "rust_dialogue: gr::Mode is one dword");
static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m = gr_bitmap_wrap_mode;
    memcpy(&m, &bits, sizeof bits);
    return m;
}

extern "C" {
#ifndef RUST_DIALOGUE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int dialogue_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
int dialogue_cb_gr_split_str(int *len, int *off, const char *s, int max_w, int max_lines, char ignore, int font)
{
    return gr_split_str(len, off, s, max_w, max_lines, ignore, font);
}
void dialogue_cb_gr_set_color_ptr(Color *c) { gr_set_color_ptr(c); }
void dialogue_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void dialogue_cb_gr_string(int x, int y, const char *s, int font, unsigned mode)
{
#ifdef FIXED_BUILD
    ui_gr_string(x, y, s, font, mode_of(mode));
#else
    gr_string(x, y, s, font, mode_of(mode));
#endif
}
void dialogue_cb_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
void dialogue_cb_gr_get_clip(int *x, int *y, int *w, int *h)
{
#ifdef FIXED_BUILD
    ui_gr_get_clip(x, y, w, h);
#else
    gr_get_clip(x, y, w, h);
#endif
}
void dialogue_cb_gr_set_clip(int x, int y, int w, int h)
{
#ifdef FIXED_BUILD
    gr::ui_set_clip(x, y, w, h);
#else
    gr::set_clip(x, y, w, h);
#endif
}
int dialogue_cb_mouse_get_pos(int *x, int *y, int *z)
{
#ifdef FIXED_BUILD
    return ui_mouse_get_pos(x, y, z);
#else
    return mouse_get_pos(x, y, z);
#endif
}
char *dialogue_cb_localize_topic_name(const char *name) { return localize_topic_name(name); }
char *dialogue_cb_localize_string_or_invalid(char **p) { return localize_string_or_invalid(p); }
bool dialogue_cb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
int dialogue_cb_timer_get_elapsed(GameTimer *t) { return t->GetElapsedTime(); }
void dialogue_cb_timer_set_timeout(GameTimer *t, int ms) { t->SetTimeout(ms); }
void dialogue_cb_timer_invalidate(GameTimer *t) { t->invalidate(); }
void dialogue_cb_interface_set_screen(int id, void *arg)
{
    DRY_RETURN();
    interface_set_screen(id, arg);
}
float dialogue_cb_ui_get_scale() { return ui_get_scale(); }
bool dialogue_cb_progress_update(int flags) { return progress_update(flags); }
int dialogue_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void dialogue_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
void dialogue_cb_ui_bitmap_scaled(int bm, int x, int y, unsigned mode) { ui_bitmap_scaled(bm, x, y, mode_of(mode)); }
void dialogue_cb_hud_show_message(const char *text)
{
    DRY_RETURN();
    hud_show_message(text);
}
bool dialogue_cb_point_in_rect(int px, int py, int x, int y, int w, int h) { return point_in_rect(px, py, x, y, w, h); }
bool dialogue_cb_mouse_was_pressed(int button) { return mouse_was_pressed(button); }
void dialogue_cb_end_cleanup(bool open_shop)
{
    DRY_RETURN();
    conversation_active.end_cleanup(open_shop);
}
void dialogue_cb_empty_function() { empty_function(); }
int dialogue_cb_sound_play_2d(int sound, float volume)
{
    // A sound changes nothing the comparison reads: the dry run swallows it and the call is still compared (the C++
    // side plays it once).
    if (dry)
        return 0;
    return sound_play_2d(sound, volume);
}
void dialogue_cb_request_end()
{
    DRY_RETURN();
    conversation_active.request_end();
}
void dialogue_cb_choose_topic(conversation_topic *t)
{
    DRY_RETURN();
    conversation_active.choose_topic(t);
}
bool dialogue_cb_tf_peek(TextFile *tf, const char *s) { return tf->Peek(s); }
bool dialogue_cb_tf_accept(TextFile *tf, const char *s) { return tf->Accept(s); }
int dialogue_cb_tf_parse_string(TextFile *tf, char *dest, int size, char open, char close) { return tf->ParseString(dest, size, open, close); }
void dialogue_cb_tf_close(TextFile *tf)
{
    DRY_RETURN();
    tf->Close();
}
#endif
int dialogue_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }
}

// ---- The public names -----------------------------------------------------------------------------------------------

#define LINE_REF(p) RG_CPP_REF(dialogue_line_dl_cpp, p)
#define ENTRY_REF(p) RG_CPP_REF(dialogue_topic_entry_dl_cpp, p)
#define BASE_REF(p) RG_CPP_REF(dialogue_box_base_dl_cpp, p)
#define BOX_REF(p) RG_CPP_REF(dialogue_box_dl_cpp, p)
#define LIST_REF(p) RG_CPP_REF(dialogue_topic_list_dl_cpp, p)
#define SPEAKER_REF(p) RG_CPP_REF(conversation_speaker_dl_cpp, p)
#define TOPIC_REF(p) RG_CPP_REF(conversation_topic_dl_cpp, p)
#define DB_REF(p) RG_CPP_REF(conversation_dl_cpp, p)
#define ACTION_REF(p) RG_CPP_REF(dialogue_action_dl_cpp, p)
#define CLINE_REF(p) RG_CPP_REF(conversation_line_dl_cpp, p)

#ifndef RUST_DIALOGUE_CHECK

bool dialogue_line::split_quotes(int *c, int *l, int *s, const char *t, int max, bool q) { return rs_dialogue_split_quotes(this, c, l, s, t, max, q); }
void dialogue_box::layout() { rs_dialogue_box_layout(this); }
dialogue_label *dialogue_box::alloc_label() { return rs_dialogue_alloc_label(this); }
void dialogue_box::free_label(char *text) { rs_dialogue_free_label(this, text); }
void dialogue_topic_list::layout() { rs_dialogue_topic_layout(this); }
void dialogue_line::init(const char *text, int width, int kind, conversation_slot *talker) { rs_dialogue_line_init(this, text, width, kind, talker); }
void dialogue_line::draw(int scroll) { rs_dialogue_line_draw(this, scroll); }
void dialogue_topic_entry::init(conversation_topic *topic, int width, int state) { rs_dialogue_entry_init(this, topic, width, state); }
void dialogue_topic_entry::draw(int scroll) { rs_dialogue_entry_draw(this, scroll); }
void dialogue_box_base::reset() { rs_dialogue_base_reset(this); }
void dialogue_box_base::set_rect(int x, int y, int w, int lines) { rs_dialogue_set_rect(this, x, y, w, lines); }
dialogue_line *dialogue_box::add_text(const char *text, int kind, bool spacer, conversation_slot *talker) { return rs_dialogue_add_text(this, text, kind, spacer, talker); }
int dialogue_box::first_visible_line() { return rs_dialogue_first_visible_line(this); }
int dialogue_box::last_visible_line() { return rs_dialogue_last_visible_line(this); }
void dialogue_box::scroll_next_page() { rs_dialogue_scroll_next_page(this); }
bool dialogue_box::line_fits(int line) { return rs_dialogue_line_fits(this, line); }
void dialogue_box::reset() { rs_dialogue_box_reset(this); }
void dialogue_box::draw() { rs_dialogue_box_draw(this); }
dialogue_topic_entry *dialogue_topic_list::add(conversation_topic *topic, int kind) { return rs_dialogue_topic_add(this, topic, kind); }
bool dialogue_topic_list::item_visible(int item) { return rs_dialogue_item_visible(this, item); }
int dialogue_topic_list::item_y(int item) { return rs_dialogue_item_y(this, item); }
void dialogue_topic_list::reset() { rs_dialogue_topic_reset(this); }
void dialogue_topic_list::draw() { rs_dialogue_topic_draw(this); }
void dialogue_topic_box_reset() { rs_dialogue_topic_box_reset(); }
int dialogue_topic_box_add_kind3(conversation_topic *topic) { return rs_dialogue_topic_box_add_kind3(topic); }
void dialogue_screen_open(const char *name) { rs_dialogue_screen_open(name); }
void dialogue_screen_close() { rs_dialogue_screen_close(); }
void dialogue_show_line(const char *text, int kind, conversation_slot *talker) { rs_dialogue_show_line(text, kind, talker); }
void dialogue_load_bitmaps() { rs_dialogue_load_bitmaps(); }
void dialogue_init(const char *name) { rs_dialogue_init(name); }
void dialogue_leave() { rs_dialogue_leave(); }
int dialogue_frame(int key) { return rs_dialogue_frame(key); }
void dialogue_draw() { rs_dialogue_draw(); }
bool dialogue_mouse_in_panel(int x, int y) { return rs_dialogue_mouse_in_panel(x, y); }
void conversation_speaker::init(const char *name) { rs_dialogue_speaker_init(this, name); }
conversation_topic *conversation_speaker::find_topic(const char *name) { return rs_dialogue_find_topic(this, name); }
void conversation_speaker::refresh_topic_flags() { rs_dialogue_refresh_topic_flags(this); }
void conversation_topic::init(const char *name, const char *text) { rs_dialogue_topic_init(this, name, text); }
void conversation_speaker::add_topic(conversation_topic *topic) { rs_dialogue_add_topic(this, topic); }
void conversation_topic::add_line(conversation_line *line) { rs_dialogue_add_line(this, line); }
void conversation_topic::push_add_topic(conversation_topic_ref *r) { rs_dialogue_push_add_topic(this, r); }
void conversation_topic::push_remove_topic(conversation_topic_ref *r) { rs_dialogue_push_remove_topic(this, r); }
void conversation_topic::push_add_initial_topic(conversation_topic_ref *r) { rs_dialogue_push_add_initial_topic(this, r); }
void conversation_topic::push_remove_initial_topic(conversation_topic_ref *r) { rs_dialogue_push_remove_initial_topic(this, r); }
void conversation_topic::push_hide_topic(conversation_topic_ref *r) { rs_dialogue_push_hide_topic(this, r); }
void conversation_topic::push_unhide_topic(conversation_topic_ref *r) { rs_dialogue_push_unhide_topic(this, r); }
void conversation_topic::push_hide_quest(conversation_quest_ref *r) { rs_dialogue_push_hide_quest(this, r); }
void conversation_topic::push_unhide_quest(conversation_quest_ref *r) { rs_dialogue_push_unhide_quest(this, r); }
void conversation_topic::push_set_important(conversation_speaker_ref *r) { rs_dialogue_push_set_important(this, r); }
void conversation_topic::push_clear_important(conversation_speaker_ref *r) { rs_dialogue_push_clear_important(this, r); }
void conversation_topic::push_set_hail_topic(conversation_topic_ref *r) { rs_dialogue_push_set_hail_topic(this, r); }
int conversation::parse_cflags(TextFile *tf) { return rs_dialogue_parse_cflags(this, tf); }
bool dialogue_accept_line_kind(TextFile *tf, int *kind) { return rs_dialogue_accept_line_kind(tf, kind); }
bool dialogue_accept_ref_kind(TextFile *tf, int *kind, bool *no_arg) { return rs_dialogue_accept_ref_kind(tf, kind, no_arg); }
void dialogue_action::init(const char *name, int kind, int value, int species) { rs_dialogue_action_init(this, name, kind, value, species); }
void conversation_line::init(const char *text, int kind, const char *who) { rs_dialogue_line_rec_init(this, text, kind, who); }
void conversation_line::append_action(dialogue_action *a) { rs_dialogue_append_action(this, a); }

#else // RUST_DIALOGUE_CHECK

static rg_snapshot snap;

// The units' memory every compared call snapshots; the caller adds the records it writes outside it, then compares.
static void snap_begin()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, dialogue_text_box);
    RG_SNAP_VAR(&snap, dialogue_topic_box);
    RG_SNAP_VAR(&snap, dialogue_selected_topic);
    RG_SNAP_VAR(&snap, dialogue_title);
    RG_SNAP_VAR(&snap, dialogue_buttons);
    RG_SNAP_VAR(&snap, dialogue_topic_box_built);
    RG_SNAP_VAR(&snap, dialogue_mode);
}
static void snap_add(const char *name, const void *p, size_t n) { rg_snap_add(&snap, name, (void *)p, n); }

static long long as_ll(long long v) { return v; }
static long long as_ll(const void *p) { return (long long)(intptr_t)p; }

// One comparison of a function with a result. use_dry: the Rust runs in dry mode; if it asked to act, the C++ runs
// alone (see the file comment).
template <class T, class R, class C>
static T cmp_ret(int id, bool use_dry, R rs, C cpp)
{
    rg_check k;
    rg_begin(&k, &M, id);
    rg_snap_save(&snap);
    dry = use_dry;
    dry_acted = false;
    T r = rs();
    dry = false;
    if (use_dry && dry_acted) {
        rg_snap_copy_in(&snap, snap.s0);
        M.depth--;
        M.checks[id]--;
        M.cpp[id]++;
        return cpp();
    }
    rg_snap_mid(&snap);
    M.cpp[id]++;
    T v = cpp();
    rg_ck_i(&k, "result", as_ll(r), as_ll(v));
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}
template <class R, class C>
static void cmp_void(int id, bool use_dry, R rs, C cpp)
{
    cmp_ret<int>(id, use_dry, [&] { rs(); return 0; }, [&] { cpp(); return 0; });
}

#define NESTED(id, expr) RG_NESTED(&M, id, expr)
#define TRACE_ONLY(id, expr) RG_TRACE_ONLY(&M, id, expr)

// --- the dialogue box unit
bool dialogue_line::split_quotes(int *c, int *l, int *s, const char *t, int max, bool q)
{
    NESTED(RS_DIALOGUE_SPLIT_QUOTES, LINE_REF(this)->cpp_split_quotes(c, l, s, t, max, q));
    snap_begin();
    snap_add("count", c, sizeof *c);
    snap_add("lengths", l, 32 * sizeof *l);
    snap_add("starts", s, 32 * sizeof *s);
    return cmp_ret<bool>(RS_DIALOGUE_SPLIT_QUOTES, false, [&] { return rs_dialogue_split_quotes(this, c, l, s, t, max, q); },
                         [&] { return LINE_REF(this)->cpp_split_quotes(c, l, s, t, max, q); });
}
void dialogue_box::layout()
{
    NESTED(RS_DIALOGUE_BOX_LAYOUT, BOX_REF(this)->cpp_layout());
    snap_begin();
    snap_add("box", this, sizeof *this);
    cmp_void(RS_DIALOGUE_BOX_LAYOUT, false, [&] { rs_dialogue_box_layout(this); }, [&] { BOX_REF(this)->cpp_layout(); });
}
dialogue_label *dialogue_box::alloc_label()
{
    NESTED(RS_DIALOGUE_ALLOC_LABEL, BOX_REF(this)->cpp_alloc_label());
    snap_begin();
    snap_add("box", this, sizeof *this);
    return cmp_ret<dialogue_label *>(RS_DIALOGUE_ALLOC_LABEL, false, [&] { return rs_dialogue_alloc_label(this); },
                                     [&] { return BOX_REF(this)->cpp_alloc_label(); });
}
void dialogue_box::free_label(char *text)
{
    NESTED(RS_DIALOGUE_FREE_LABEL, BOX_REF(this)->cpp_free_label(text));
    snap_begin();
    snap_add("box", this, sizeof *this);
    cmp_void(RS_DIALOGUE_FREE_LABEL, false, [&] { rs_dialogue_free_label(this, text); }, [&] { BOX_REF(this)->cpp_free_label(text); });
}
void dialogue_topic_list::layout()
{
    NESTED(RS_DIALOGUE_TOPIC_LAYOUT, LIST_REF(this)->cpp_layout());
    snap_begin();
    snap_add("list", this, sizeof *this);
    cmp_void(RS_DIALOGUE_TOPIC_LAYOUT, false, [&] { rs_dialogue_topic_layout(this); }, [&] { LIST_REF(this)->cpp_layout(); });
}
void dialogue_line::init(const char *text, int width, int kind, conversation_slot *talker)
{
    NESTED(RS_DIALOGUE_LINE_INIT, LINE_REF(this)->cpp_init(text, width, kind, talker));
    snap_begin();
    snap_add("line", this, sizeof *this);
    cmp_void(RS_DIALOGUE_LINE_INIT, false, [&] { rs_dialogue_line_init(this, text, width, kind, talker); },
             [&] { LINE_REF(this)->cpp_init(text, width, kind, talker); });
}
void dialogue_line::draw(int scroll) { TRACE_ONLY(RS_DIALOGUE_LINE_DRAW, LINE_REF(this)->cpp_draw(scroll)); }
void dialogue_topic_entry::init(conversation_topic *topic, int width, int state)
{
    NESTED(RS_DIALOGUE_ENTRY_INIT, ENTRY_REF(this)->cpp_init(topic, width, state));
    snap_begin();
    snap_add("entry", this, sizeof *this);
    cmp_void(RS_DIALOGUE_ENTRY_INIT, false, [&] { rs_dialogue_entry_init(this, topic, width, state); },
             [&] { ENTRY_REF(this)->cpp_init(topic, width, state); });
}
void dialogue_topic_entry::draw(int scroll) { TRACE_ONLY(RS_DIALOGUE_ENTRY_DRAW, ENTRY_REF(this)->cpp_draw(scroll)); }
void dialogue_box_base::reset()
{
    NESTED(RS_DIALOGUE_BASE_RESET, BASE_REF(this)->cpp_reset());
    snap_begin();
    snap_add("box", this, sizeof *this);
    cmp_void(RS_DIALOGUE_BASE_RESET, false, [&] { rs_dialogue_base_reset(this); }, [&] { BASE_REF(this)->cpp_reset(); });
}
void dialogue_box_base::set_rect(int x, int y, int w, int lines)
{
    NESTED(RS_DIALOGUE_SET_RECT, BASE_REF(this)->cpp_set_rect(x, y, w, lines));
    snap_begin();
    snap_add("box", this, sizeof *this);
    cmp_void(RS_DIALOGUE_SET_RECT, false, [&] { rs_dialogue_set_rect(this, x, y, w, lines); },
             [&] { BASE_REF(this)->cpp_set_rect(x, y, w, lines); });
}
dialogue_line *dialogue_box::add_text(const char *text, int kind, bool spacer, conversation_slot *talker)
{
    NESTED(RS_DIALOGUE_ADD_TEXT, BOX_REF(this)->cpp_add_text(text, kind, spacer, talker));
    snap_begin();
    snap_add("box", this, sizeof *this);
    return cmp_ret<dialogue_line *>(RS_DIALOGUE_ADD_TEXT, false, [&] { return rs_dialogue_add_text(this, text, kind, spacer, talker); },
                                    [&] { return BOX_REF(this)->cpp_add_text(text, kind, spacer, talker); });
}
int dialogue_box::first_visible_line()
{
    NESTED(RS_DIALOGUE_FIRST_VISIBLE_LINE, BOX_REF(this)->cpp_first_visible_line());
    snap_begin();
    snap_add("box", this, sizeof *this);
    return cmp_ret<int>(RS_DIALOGUE_FIRST_VISIBLE_LINE, false, [&] { return rs_dialogue_first_visible_line(this); },
                        [&] { return BOX_REF(this)->cpp_first_visible_line(); });
}
int dialogue_box::last_visible_line()
{
    NESTED(RS_DIALOGUE_LAST_VISIBLE_LINE, BOX_REF(this)->cpp_last_visible_line());
    snap_begin();
    snap_add("box", this, sizeof *this);
    return cmp_ret<int>(RS_DIALOGUE_LAST_VISIBLE_LINE, false, [&] { return rs_dialogue_last_visible_line(this); },
                        [&] { return BOX_REF(this)->cpp_last_visible_line(); });
}
void dialogue_box::scroll_next_page()
{
    NESTED(RS_DIALOGUE_SCROLL_NEXT_PAGE, BOX_REF(this)->cpp_scroll_next_page());
    snap_begin();
    snap_add("box", this, sizeof *this);
    cmp_void(RS_DIALOGUE_SCROLL_NEXT_PAGE, false, [&] { rs_dialogue_scroll_next_page(this); }, [&] { BOX_REF(this)->cpp_scroll_next_page(); });
}
bool dialogue_box::line_fits(int line)
{
    NESTED(RS_DIALOGUE_LINE_FITS, BOX_REF(this)->cpp_line_fits(line));
    snap_begin();
    snap_add("box", this, sizeof *this);
    return cmp_ret<bool>(RS_DIALOGUE_LINE_FITS, false, [&] { return rs_dialogue_line_fits(this, line); },
                         [&] { return BOX_REF(this)->cpp_line_fits(line); });
}
void dialogue_box::reset()
{
    NESTED(RS_DIALOGUE_BOX_RESET, BOX_REF(this)->cpp_reset());
    snap_begin();
    snap_add("box", this, sizeof *this);
    cmp_void(RS_DIALOGUE_BOX_RESET, false, [&] { rs_dialogue_box_reset(this); }, [&] { BOX_REF(this)->cpp_reset(); });
}
void dialogue_box::draw() { TRACE_ONLY(RS_DIALOGUE_BOX_DRAW, BOX_REF(this)->cpp_draw()); }
dialogue_topic_entry *dialogue_topic_list::add(conversation_topic *topic, int kind)
{
    NESTED(RS_DIALOGUE_TOPIC_ADD, LIST_REF(this)->cpp_add(topic, kind));
    snap_begin();
    snap_add("list", this, sizeof *this);
    return cmp_ret<dialogue_topic_entry *>(RS_DIALOGUE_TOPIC_ADD, false, [&] { return rs_dialogue_topic_add(this, topic, kind); },
                                           [&] { return LIST_REF(this)->cpp_add(topic, kind); });
}
bool dialogue_topic_list::item_visible(int item)
{
    NESTED(RS_DIALOGUE_ITEM_VISIBLE, LIST_REF(this)->cpp_item_visible(item));
    snap_begin();
    snap_add("list", this, sizeof *this);
    return cmp_ret<bool>(RS_DIALOGUE_ITEM_VISIBLE, false, [&] { return rs_dialogue_item_visible(this, item); },
                         [&] { return LIST_REF(this)->cpp_item_visible(item); });
}
int dialogue_topic_list::item_y(int item)
{
    NESTED(RS_DIALOGUE_ITEM_Y, LIST_REF(this)->cpp_item_y(item));
    snap_begin();
    snap_add("list", this, sizeof *this);
    return cmp_ret<int>(RS_DIALOGUE_ITEM_Y, false, [&] { return rs_dialogue_item_y(this, item); },
                        [&] { return LIST_REF(this)->cpp_item_y(item); });
}
void dialogue_topic_list::reset()
{
    NESTED(RS_DIALOGUE_TOPIC_RESET, LIST_REF(this)->cpp_reset());
    snap_begin();
    snap_add("list", this, sizeof *this);
    cmp_void(RS_DIALOGUE_TOPIC_RESET, false, [&] { rs_dialogue_topic_reset(this); }, [&] { LIST_REF(this)->cpp_reset(); });
}
void dialogue_topic_list::draw() { TRACE_ONLY(RS_DIALOGUE_TOPIC_DRAW, LIST_REF(this)->cpp_draw()); }
void dialogue_topic_box_reset()
{
    NESTED(RS_DIALOGUE_TOPIC_BOX_RESET, cpp_dialogue_topic_box_reset());
    snap_begin();
    cmp_void(RS_DIALOGUE_TOPIC_BOX_RESET, false, [&] { rs_dialogue_topic_box_reset(); }, [&] { cpp_dialogue_topic_box_reset(); });
}
int dialogue_topic_box_add_kind3(conversation_topic *topic)
{
    NESTED(RS_DIALOGUE_TOPIC_BOX_ADD_KIND3, cpp_dialogue_topic_box_add_kind3(topic));
    snap_begin();
    return cmp_ret<int>(RS_DIALOGUE_TOPIC_BOX_ADD_KIND3, false, [&] { return rs_dialogue_topic_box_add_kind3(topic); },
                        [&] { return cpp_dialogue_topic_box_add_kind3(topic); });
}
void dialogue_screen_open(const char *name) { TRACE_ONLY(RS_DIALOGUE_SCREEN_OPEN, cpp_dialogue_screen_open(name)); }
void dialogue_screen_close() { TRACE_ONLY(RS_DIALOGUE_SCREEN_CLOSE, cpp_dialogue_screen_close()); }
void dialogue_show_line(const char *text, int kind, conversation_slot *talker)
{
    NESTED(RS_DIALOGUE_SHOW_LINE, cpp_dialogue_show_line(text, kind, talker));
    snap_begin();
    cmp_void(RS_DIALOGUE_SHOW_LINE, false, [&] { rs_dialogue_show_line(text, kind, talker); },
             [&] { cpp_dialogue_show_line(text, kind, talker); });
}

// --- the panel
void dialogue_load_bitmaps() { TRACE_ONLY(RS_DIALOGUE_LOAD_BITMAPS, cpp_dialogue_load_bitmaps()); }
void dialogue_init(const char *name)
{
    NESTED(RS_DIALOGUE_INIT, cpp_dialogue_init(name));
    snap_begin();
    cmp_void(RS_DIALOGUE_INIT, false, [&] { rs_dialogue_init(name); }, [&] { cpp_dialogue_init(name); });
}
void dialogue_leave()
{
    NESTED(RS_DIALOGUE_LEAVE, cpp_dialogue_leave());
    snap_begin();
    cmp_void(RS_DIALOGUE_LEAVE, true, [&] { rs_dialogue_leave(); }, [&] { cpp_dialogue_leave(); });
}
int dialogue_frame(int key)
{
    NESTED(RS_DIALOGUE_FRAME, cpp_dialogue_frame(key));
    snap_begin();
    return cmp_ret<int>(RS_DIALOGUE_FRAME, true, [&] { return rs_dialogue_frame(key); }, [&] { return cpp_dialogue_frame(key); });
}
void dialogue_draw() { TRACE_ONLY(RS_DIALOGUE_DRAW, cpp_dialogue_draw()); }
bool dialogue_mouse_in_panel(int x, int y)
{
    NESTED(RS_DIALOGUE_MOUSE_IN_PANEL, cpp_dialogue_mouse_in_panel(x, y));
    snap_begin();
    return cmp_ret<bool>(RS_DIALOGUE_MOUSE_IN_PANEL, false, [&] { return rs_dialogue_mouse_in_panel(x, y); },
                         [&] { return cpp_dialogue_mouse_in_panel(x, y); });
}

// --- the conversation records (the record written, its argument and the list's tail)
void conversation_speaker::init(const char *name)
{
    NESTED(RS_DIALOGUE_SPEAKER_INIT, SPEAKER_REF(this)->cpp_init(name));
    snap_begin();
    snap_add("speaker", this, sizeof *this);
    cmp_void(RS_DIALOGUE_SPEAKER_INIT, false, [&] { rs_dialogue_speaker_init(this, name); }, [&] { SPEAKER_REF(this)->cpp_init(name); });
}
conversation_topic *conversation_speaker::find_topic(const char *name)
{
    NESTED(RS_DIALOGUE_FIND_TOPIC, SPEAKER_REF(this)->cpp_find_topic(name));
    snap_begin();
    return cmp_ret<conversation_topic *>(RS_DIALOGUE_FIND_TOPIC, false, [&] { return rs_dialogue_find_topic(this, name); },
                                         [&] { return SPEAKER_REF(this)->cpp_find_topic(name); });
}
void conversation_speaker::refresh_topic_flags()
{
    NESTED(RS_DIALOGUE_REFRESH_TOPIC_FLAGS, SPEAKER_REF(this)->cpp_refresh_topic_flags());
    snap_begin();
    for (conversation_topic *t = topics; t; t = t->next)
        snap_add("topic flags", &t->flags, sizeof t->flags);
    cmp_void(RS_DIALOGUE_REFRESH_TOPIC_FLAGS, false, [&] { rs_dialogue_refresh_topic_flags(this); },
             [&] { SPEAKER_REF(this)->cpp_refresh_topic_flags(); });
}
void conversation_topic::init(const char *name, const char *text)
{
    NESTED(RS_DIALOGUE_TOPIC_INIT, TOPIC_REF(this)->cpp_init(name, text));
    snap_begin();
    snap_add("topic", this, sizeof *this);
    cmp_void(RS_DIALOGUE_TOPIC_INIT, false, [&] { rs_dialogue_topic_init(this, name, text); }, [&] { TOPIC_REF(this)->cpp_init(name, text); });
}
void conversation_speaker::add_topic(conversation_topic *topic)
{
    NESTED(RS_DIALOGUE_ADD_TOPIC, SPEAKER_REF(this)->cpp_add_topic(topic));
    snap_begin();
    snap_add("speaker", this, sizeof *this);
    snap_add("topic", topic, sizeof *topic);
    if (topics)
        snap_add("tail", topics_tail, sizeof *topics_tail);
    cmp_void(RS_DIALOGUE_ADD_TOPIC, false, [&] { rs_dialogue_add_topic(this, topic); }, [&] { SPEAKER_REF(this)->cpp_add_topic(topic); });
}
void conversation_topic::add_line(conversation_line *line)
{
    NESTED(RS_DIALOGUE_ADD_LINE, TOPIC_REF(this)->cpp_add_line(line));
    snap_begin();
    snap_add("topic", this, sizeof *this);
    snap_add("line", line, sizeof *line);
    if (lines)
        snap_add("tail", lines_tail, sizeof *lines_tail);
    cmp_void(RS_DIALOGUE_ADD_LINE, false, [&] { rs_dialogue_add_line(this, line); }, [&] { TOPIC_REF(this)->cpp_add_line(line); });
}
#define PUSH(fn, id, T)                                                                                                \
    void conversation_topic::fn(T *r)                                                                                  \
    {                                                                                                                  \
        NESTED(id, TOPIC_REF(this)->cpp_##fn(r));                                                                      \
        snap_begin();                                                                                                  \
        snap_add("topic", this, sizeof *this);                                                                         \
        snap_add("ref", r, sizeof *r);                                                                                 \
        cmp_void(id, false, [&] { rs_dialogue_##fn(this, r); }, [&] { TOPIC_REF(this)->cpp_##fn(r); });               \
    }
PUSH(push_add_topic, RS_DIALOGUE_PUSH_ADD_TOPIC, conversation_topic_ref)
PUSH(push_remove_topic, RS_DIALOGUE_PUSH_REMOVE_TOPIC, conversation_topic_ref)
PUSH(push_add_initial_topic, RS_DIALOGUE_PUSH_ADD_INITIAL_TOPIC, conversation_topic_ref)
PUSH(push_remove_initial_topic, RS_DIALOGUE_PUSH_REMOVE_INITIAL_TOPIC, conversation_topic_ref)
PUSH(push_hide_topic, RS_DIALOGUE_PUSH_HIDE_TOPIC, conversation_topic_ref)
PUSH(push_unhide_topic, RS_DIALOGUE_PUSH_UNHIDE_TOPIC, conversation_topic_ref)
PUSH(push_hide_quest, RS_DIALOGUE_PUSH_HIDE_QUEST, conversation_quest_ref)
PUSH(push_unhide_quest, RS_DIALOGUE_PUSH_UNHIDE_QUEST, conversation_quest_ref)
PUSH(push_set_important, RS_DIALOGUE_PUSH_SET_IMPORTANT, conversation_speaker_ref)
PUSH(push_clear_important, RS_DIALOGUE_PUSH_CLEAR_IMPORTANT, conversation_speaker_ref)
PUSH(push_set_hail_topic, RS_DIALOGUE_PUSH_SET_HAIL_TOPIC, conversation_topic_ref)
int conversation::parse_cflags(TextFile *tf)
{
    NESTED(RS_DIALOGUE_PARSE_CFLAGS, DB_REF(this)->cpp_parse_cflags(tf));
    snap_begin();
    snap_add("textfile", tf, sizeof *tf);
    return cmp_ret<int>(RS_DIALOGUE_PARSE_CFLAGS, true, [&] { return rs_dialogue_parse_cflags(this, tf); },
                        [&] { return DB_REF(this)->cpp_parse_cflags(tf); });
}
bool dialogue_accept_line_kind(TextFile *tf, int *kind)
{
    NESTED(RS_DIALOGUE_ACCEPT_LINE_KIND, cpp_dialogue_accept_line_kind(tf, kind));
    snap_begin();
    snap_add("textfile", tf, sizeof *tf);
    snap_add("kind", kind, sizeof *kind);
    return cmp_ret<bool>(RS_DIALOGUE_ACCEPT_LINE_KIND, false, [&] { return rs_dialogue_accept_line_kind(tf, kind); },
                         [&] { return cpp_dialogue_accept_line_kind(tf, kind); });
}
bool dialogue_accept_ref_kind(TextFile *tf, int *kind, bool *no_arg)
{
    NESTED(RS_DIALOGUE_ACCEPT_REF_KIND, cpp_dialogue_accept_ref_kind(tf, kind, no_arg));
    snap_begin();
    snap_add("textfile", tf, sizeof *tf);
    snap_add("kind", kind, sizeof *kind);
    snap_add("no_arg", no_arg, sizeof *no_arg);
    return cmp_ret<bool>(RS_DIALOGUE_ACCEPT_REF_KIND, false, [&] { return rs_dialogue_accept_ref_kind(tf, kind, no_arg); },
                         [&] { return cpp_dialogue_accept_ref_kind(tf, kind, no_arg); });
}
void dialogue_action::init(const char *name, int kind, int value, int species)
{
    NESTED(RS_DIALOGUE_ACTION_INIT, ACTION_REF(this)->cpp_init(name, kind, value, species));
    snap_begin();
    snap_add("action", this, sizeof *this);
    cmp_void(RS_DIALOGUE_ACTION_INIT, false, [&] { rs_dialogue_action_init(this, name, kind, value, species); },
             [&] { ACTION_REF(this)->cpp_init(name, kind, value, species); });
}
void conversation_line::init(const char *text, int kind, const char *who)
{
    NESTED(RS_DIALOGUE_LINE_REC_INIT, CLINE_REF(this)->cpp_init(text, kind, who));
    snap_begin();
    snap_add("line", this, sizeof *this);
    cmp_void(RS_DIALOGUE_LINE_REC_INIT, false, [&] { rs_dialogue_line_rec_init(this, text, kind, who); },
             [&] { CLINE_REF(this)->cpp_init(text, kind, who); });
}
void conversation_line::append_action(dialogue_action *a)
{
    NESTED(RS_DIALOGUE_APPEND_ACTION, CLINE_REF(this)->cpp_append_action(a));
    snap_begin();
    snap_add("line", this, sizeof *this);
    snap_add("action", a, sizeof *a);
    dialogue_action *p = actions;
    while (p && p->next)
        p = p->next;
    if (p)
        snap_add("tail", p, sizeof *p);
    cmp_void(RS_DIALOGUE_APPEND_ACTION, false, [&] { rs_dialogue_append_action(this, a); }, [&] { CLINE_REF(this)->cpp_append_action(a); });
}

#endif // RUST_DIALOGUE_CHECK

#endif // RUST_DIALOGUE
