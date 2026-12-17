// The differential test of the Rust port's dialogue module (2026-12-17, round 8; src/rust/notes/dialogue.md): the 57
// ported functions of game/unnamed_dialogue_box_0x4d6660.cpp, game/new_dialogue.cpp and
// game/unnamed_dialogue_table_0x4feb50.cpp on random states, the C++ reference body (cpp_<name>, the units compiled with
// RUST_DIALOGUE) against the Rust export (rs_dialogue_<name>), with stand-ins for every game function the units and the
// glue's shims call. Each stand-in logs its call (an id and its arguments: numbers, float bits, the contents of the
// strings it was given, an id for a colour, a record or the conversation object) and answers from a hash of the case seed
// and the call's position in the log, so two sides that make the same calls in the same order get the same answers and
// any other order shows. After each side the log, the return value and the world (both boxes, the panel's data, the
// record pool, the fake text files) are kept; the world is written back before the other side runs. The virtual calls
// (the boxes' reset / layout, the records' draw) reach this file's public names, i.e. the C++ bodies, from both sides.
// Built and run by tools/rust-dialogue-difftest.mjs. Not original code; no game files.
//
//   dialogue-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "engine/rust/dialogue_rust.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/parse/parse.h"
#include "vsdk/localize/localize.h"
#include "summoner/interface/interface.h"
#include "levelscripts/conversation.h"

// ---- The units' data (defined by the units) and the other units' data they read (defined here or by the stubs) -------

extern char dialogue_title[64];
extern ui_button_state dialogue_buttons[2];
extern ui_button_def dialogue_button_table[2];
extern bool dialogue_topic_box_built;
extern int dialogue_mode;
extern int game_mouse_z;
extern "C" int rs_dialogue_plant;
extern const int dialogue_up_arrow_pos[3][2];     // extern under RUST_DIALOGUE (DLG_RDATA)
extern const int dialogue_down_arrow_pos[3][2];

int game_mouse_x, game_mouse_y;
int resolution_index;
int ui_hires;
const char *ui_bitmap_suffix_tga[2] = { "640.tga", "1024.tga" };
int path_interface;
char *localize_strings[1000];
gr::Mode gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3);
gr::Mode gr_string_mode(3, 2, 3, 3, 0, 3);
Color ui_color_highlight, ui_color_text;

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

#define LOG_MAX 8192
struct log_t {
    int n;
    uint64_t v[LOG_MAX];
};
static log_t *cur_log;
static void lg(uint64_t x)
{
    if (cur_log && cur_log->n < LOG_MAX)   // NULL during the static initialisers (the boxes' constructors)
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

// ---- The record pool and the strings (static data: below 4 GB, as the PTR32 fields need) ----------------------------

#define NSPK 4
#define NTOP 24
#define NLIN 16
#define NACT 16
#define NREF 8
struct pool_t {
    conversation_speaker spk[NSPK];
    conversation_topic top[NTOP];
    conversation_line lin[NLIN];
    dialogue_action act[NACT];
    conversation_topic_ref tref[NREF];
    conversation_quest_ref qref[NREF];
    conversation_speaker_ref sref[NREF];
    alignas(8) unsigned char tf[2][sizeof(TextFile)];
    char stream[2][512];
    int outs[4];
    bool outb;
    int seg_count, seg_len[40], seg_start[40];
    char seg_text[128];
};
static pool_t pool;
static char localize_buf[2][0x400];
static int localize_flip;

static const char *const texts[] = {
    "Hello there.", "\"Welcome,\" he said, \"to Lenele.\"", "", "\"", "a\"b\"c\"d", "No quotes at all in this one, a longer line of text to wrap.",
    "\"Quoted from the start and never closed", "x", "Two \"\"empty\"\" quotes", "Farewell.", "\"Farewell.\"", "Topic#label",
};
#define NTEXT ((int)(sizeof texts / sizeof texts[0]))
static char text_store[NTEXT][96];
static const char *const topic_names[] = { "Name", "Job", "\"Farewell.\"", "Rumours", "name", "Quest#a", "Shop" };

static int trec(const void *p)    // a record's id for the log
{
    if (!p)
        return -1;
    uintptr_t a = (uintptr_t)p, b = (uintptr_t)&pool;
    if (a >= b && a < b + sizeof pool)
        return (int)(a - b);
    return 0x7ffff;
}

// ---- The stand-ins ---------------------------------------------------------------------------------------------------

static const float scales[] = { 1.0f, 2.5f, 1.3333334f, 0.625f, 1.40625f, 0.7f, 1.6f, 2.0833333f, 0.0f, 3.1f };

// Half the answers are 16, so the tests can put a line exactly at the page bottom (the boundaries of line_fits,
// item_visible, last_visible_line).
int gr_get_font_height(int font) { call(1); lg(font); return ans_bool(30, 50) ? 16 : 8 + ans_int(1, 20); }
int gr_split_str(int *len, int *off, const char *s, int max_w, int max_lines, char ignore, int font)
{
    call(2); lg(sh(s)); lg(max_w); lg(max_lines); lg(ignore); lg(font);
    int cpl = 3 + ans_int(2, 55);
    int n = 0, at = 0, l = s ? (int)strlen(s) : 0;
    while (at < l && n < max_lines) {
        int k = l - at < cpl ? l - at : cpl;
        off[n] = at;
        len[n] = k;
        at += k;
        n++;
    }
    return n;
}
static int colour_id(Color *c)
{
    return c == &dialogue_color_blue ? 1 : c == &dialogue_color_green ? 2 : c == &dialogue_color_red ? 3
         : c == &dialogue_color_gray ? 4 : c == &dialogue_color_yellow ? 5 : c == &dialogue_color_highlight ? 6
         : c == &ui_color_highlight ? 7 : c == &ui_color_text ? 8 : 0xbad;
}
void gr_set_color_ptr(Color *c) { call(3); lg(colour_id(c)); }
void gr_set_color(int r, int g, int b, int a) { call(4); lg(r); lg(g); lg(b); lg(a); }
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode) { call(5); lg(x); lg(y); lg(sh(s)); lg(font); lg(mb(mode)); }
void gr_get_string_size(int *w, int *h, const char *s, int len, int font)
{
    call(6); lg(sh(s)); lg(len); lg(font);
    *w = ans_int(3, 120);
    *h = ans_int(4, 30);
}
void ui_gr_get_clip(int *x, int *y, int *w, int *h)
{
    call(7);
    *x = ans_int(5, 100); *y = ans_int(6, 100); *w = ans_int(7, 900); *h = ans_int(8, 700);
}
namespace gr {
void ui_set_clip(int x, int y, int w, int h) { call(8); lg(x); lg(y); lg(w); lg(h); }
}
int ui_mouse_get_pos(int *x, int *y, int *z)
{
    call(9); lg(trec(z) == 0x7ffff && z == &game_mouse_z ? 1 : 0);
    *x = game_mouse_x + ans_int(9, 5) - 2;
    *y = game_mouse_y + ans_int(10, 5) - 2;
    *z = ans_int(11, 3);
    return 0;
}
char *localize_topic_name(const char *name)
{
    call(10); lg(sh(name));
    char *b = localize_buf[localize_flip ^= 1];
    snprintf(b, 0x400, "%s%s", ans_bool(12, 30) ? "L:" : "", name ? name : "(null)");
    return b;
}
char *localize_string_or_invalid(char **p) { call(11); lg(sh(*p)); return *p ? *p : (char *)"INVALID"; }
bool GameTimer::elapsed() { call(12); lg(value); return ans_bool(13, 60); }
int GameTimer::GetElapsedTime() { call(13); lg(value); return ans_int(14, 400) - (ans_bool(15, 5) ? 50 : 0); }
void GameTimer::SetTimeout(int ms) { call(14); lg(ms); value = 1000 + ms; }
void GameTimer::invalidate() { call(15); value = -1; }
void interface_set_screen(int id, void *arg)
{
    call(16); lg(id);
    lg(id == 13 && arg ? sh(*(const char **)arg) : (uint64_t)(uintptr_t)arg);
}
float ui_get_scale() { call(17); return scales[ans_int(16, 10)]; }
bool progress_update(int flags) { call(18); lg(flags); return ans_bool(17, 50); }
int bm_load(const char *name, int path_id, int unk) { call(19); lg(sh(name)); lg(path_id); lg(unk); return ans_bool(18, 10) ? -1 : ans_int(19, 2800); }
void bm_get_dimensions(int bm, int *w, int *h) { call(20); lg(bm); *w = ans_int(20, 2049) - 1; *h = ans_int(21, 2049) - 1; }
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { call(21); lg(bm); lg(x); lg(y); lg(mb(mode)); }
void hud_show_message(const char *text) { call(22); lg(sh(text)); }
bool point_in_rect(int px, int py, int x, int y, int w, int h)
{
    call(23); lg(px); lg(py); lg(x); lg(y); lg(w); lg(h);
    return px >= x && px < x + w && py >= y && py < y + h;
}
bool mouse_was_pressed(int button) { call(24); lg(button); return ans_bool(22, 40); }
void conversation_controller::end_cleanup(bool open_shop) { call(25); lg(this == &conversation_active); lg(open_shop); }
void conversation_controller::request_end() { call(26); lg(this == &conversation_active); }
void conversation_controller::choose_topic(conversation_topic *t) { call(27); lg(this == &conversation_active); lg(trec(t)); }
void empty_function() { call(28); }
int sound_play_2d(int sound, float volume) { call(29); lg(sound); lg(fb(volume)); return ans_int(23, 9); }
// The fake text file: buffer = the stream, cursor = the position (both inside the TextFile object, so the world
// saves them).
static void tf_skip(TextFile *t)
{
    while (*t->cursor == ' ' || *t->cursor == '\n')
        t->cursor++;
}
bool TextFile::Peek(const char *s)
{
    call(30); lg(trec(this)); lg(sh(s));
    tf_skip(this);
    return !strncmp(cursor, s, strlen(s));
}
bool TextFile::Accept(const char *s)
{
    call(31); lg(trec(this)); lg(sh(s));
    tf_skip(this);
    if (strncmp(cursor, s, strlen(s)))
        return false;
    cursor += strlen(s);
    return true;
}
int TextFile::ParseString(char *dest, int size, char open, char close)
{
    call(32); lg(trec(this)); lg(size); lg(open); lg(close);
    tf_skip(this);
    int n = 0;
    if (*cursor == open) {
        cursor++;
        while (*cursor && *cursor != close && n < size - 1)
            dest[n++] = *cursor++;
        if (*cursor == close)
            cursor++;
    }
    dest[n] = 0;
    return n;
}
void TextFile::Close() { call(33); lg(trec(this)); cursor = buffer + strlen(buffer); }

// ---- The public names: the C++ bodies (the glue's own are renamed by the tool) -----------------------------------------

#define LINE_REF(p) static_cast<dialogue_line_dl_cpp *>(p)
#define ENTRY_REF(p) static_cast<dialogue_topic_entry_dl_cpp *>(p)
#define BASE_REF(p) static_cast<dialogue_box_base_dl_cpp *>(p)
#define BOX_REF(p) static_cast<dialogue_box_dl_cpp *>(p)
#define LIST_REF(p) static_cast<dialogue_topic_list_dl_cpp *>(p)
#define SPEAKER_REF(p) static_cast<conversation_speaker_dl_cpp *>(p)
#define TOPIC_REF(p) static_cast<conversation_topic_dl_cpp *>(p)
#define DB_REF(p) static_cast<conversation_dl_cpp *>(p)
#define ACTION_REF(p) static_cast<dialogue_action_dl_cpp *>(p)
#define CLINE_REF(p) static_cast<conversation_line_dl_cpp *>(p)

bool dialogue_line::split_quotes(int *c, int *l, int *s, const char *t, int max, bool q) { return LINE_REF(this)->cpp_split_quotes(c, l, s, t, max, q); }
void dialogue_box::layout() { BOX_REF(this)->cpp_layout(); }
dialogue_label *dialogue_box::alloc_label() { return BOX_REF(this)->cpp_alloc_label(); }
void dialogue_box::free_label(char *text) { BOX_REF(this)->cpp_free_label(text); }
void dialogue_topic_list::layout() { LIST_REF(this)->cpp_layout(); }
void dialogue_line::init(const char *text, int width, int kind, conversation_slot *talker) { LINE_REF(this)->cpp_init(text, width, kind, talker); }
void dialogue_line::draw(int scroll) { LINE_REF(this)->cpp_draw(scroll); }
void dialogue_topic_entry::init(conversation_topic *topic, int width, int state) { ENTRY_REF(this)->cpp_init(topic, width, state); }
void dialogue_topic_entry::draw(int scroll) { ENTRY_REF(this)->cpp_draw(scroll); }
void dialogue_box_base::reset() { BASE_REF(this)->cpp_reset(); }
void dialogue_box_base::set_rect(int x, int y, int w, int lines) { BASE_REF(this)->cpp_set_rect(x, y, w, lines); }
dialogue_line *dialogue_box::add_text(const char *text, int kind, bool spacer, conversation_slot *talker) { return BOX_REF(this)->cpp_add_text(text, kind, spacer, talker); }
int dialogue_box::first_visible_line() { return BOX_REF(this)->cpp_first_visible_line(); }
int dialogue_box::last_visible_line() { return BOX_REF(this)->cpp_last_visible_line(); }
void dialogue_box::scroll_next_page() { BOX_REF(this)->cpp_scroll_next_page(); }
bool dialogue_box::line_fits(int line) { return BOX_REF(this)->cpp_line_fits(line); }
void dialogue_box::reset() { BOX_REF(this)->cpp_reset(); }
void dialogue_box::draw() { BOX_REF(this)->cpp_draw(); }
dialogue_topic_entry *dialogue_topic_list::add(conversation_topic *topic, int kind) { return LIST_REF(this)->cpp_add(topic, kind); }
bool dialogue_topic_list::item_visible(int item) { return LIST_REF(this)->cpp_item_visible(item); }
int dialogue_topic_list::item_y(int item) { return LIST_REF(this)->cpp_item_y(item); }
void dialogue_topic_list::reset() { LIST_REF(this)->cpp_reset(); }
void dialogue_topic_list::draw() { LIST_REF(this)->cpp_draw(); }
void dialogue_topic_box_reset() { cpp_dialogue_topic_box_reset(); }
int dialogue_topic_box_add_kind3(conversation_topic *topic) { return cpp_dialogue_topic_box_add_kind3(topic); }
void dialogue_screen_open(const char *name) { cpp_dialogue_screen_open(name); }
void dialogue_screen_close() { cpp_dialogue_screen_close(); }
void dialogue_show_line(const char *text, int kind, conversation_slot *talker) { cpp_dialogue_show_line(text, kind, talker); }
void dialogue_load_bitmaps() { cpp_dialogue_load_bitmaps(); }
void dialogue_init(const char *name) { cpp_dialogue_init(name); }
void dialogue_leave() { cpp_dialogue_leave(); }
int dialogue_frame(int key) { return cpp_dialogue_frame(key); }
void dialogue_draw() { cpp_dialogue_draw(); }
bool dialogue_mouse_in_panel(int x, int y) { return cpp_dialogue_mouse_in_panel(x, y); }
void conversation_speaker::init(const char *name) { SPEAKER_REF(this)->cpp_init(name); }
conversation_topic *conversation_speaker::find_topic(const char *name) { return SPEAKER_REF(this)->cpp_find_topic(name); }
void conversation_speaker::refresh_topic_flags() { SPEAKER_REF(this)->cpp_refresh_topic_flags(); }
void conversation_topic::init(const char *name, const char *text) { TOPIC_REF(this)->cpp_init(name, text); }
void conversation_speaker::add_topic(conversation_topic *topic) { SPEAKER_REF(this)->cpp_add_topic(topic); }
void conversation_topic::add_line(conversation_line *line) { TOPIC_REF(this)->cpp_add_line(line); }
void conversation_topic::push_add_topic(conversation_topic_ref *r) { TOPIC_REF(this)->cpp_push_add_topic(r); }
void conversation_topic::push_remove_topic(conversation_topic_ref *r) { TOPIC_REF(this)->cpp_push_remove_topic(r); }
void conversation_topic::push_add_initial_topic(conversation_topic_ref *r) { TOPIC_REF(this)->cpp_push_add_initial_topic(r); }
void conversation_topic::push_remove_initial_topic(conversation_topic_ref *r) { TOPIC_REF(this)->cpp_push_remove_initial_topic(r); }
void conversation_topic::push_hide_topic(conversation_topic_ref *r) { TOPIC_REF(this)->cpp_push_hide_topic(r); }
void conversation_topic::push_unhide_topic(conversation_topic_ref *r) { TOPIC_REF(this)->cpp_push_unhide_topic(r); }
void conversation_topic::push_hide_quest(conversation_quest_ref *r) { TOPIC_REF(this)->cpp_push_hide_quest(r); }
void conversation_topic::push_unhide_quest(conversation_quest_ref *r) { TOPIC_REF(this)->cpp_push_unhide_quest(r); }
void conversation_topic::push_set_important(conversation_speaker_ref *r) { TOPIC_REF(this)->cpp_push_set_important(r); }
void conversation_topic::push_clear_important(conversation_speaker_ref *r) { TOPIC_REF(this)->cpp_push_clear_important(r); }
void conversation_topic::push_set_hail_topic(conversation_topic_ref *r) { TOPIC_REF(this)->cpp_push_set_hail_topic(r); }
int conversation::parse_cflags(TextFile *tf) { return DB_REF(this)->cpp_parse_cflags(tf); }
bool dialogue_accept_line_kind(TextFile *tf, int *kind) { return cpp_dialogue_accept_line_kind(tf, kind); }
bool dialogue_accept_ref_kind(TextFile *tf, int *kind, bool *no_arg) { return cpp_dialogue_accept_ref_kind(tf, kind, no_arg); }
void dialogue_action::init(const char *name, int kind, int value, int species) { ACTION_REF(this)->cpp_init(name, kind, value, species); }
void conversation_line::init(const char *text, int kind, const char *who) { CLINE_REF(this)->cpp_init(text, kind, who); }
void conversation_line::append_action(dialogue_action *a) { CLINE_REF(this)->cpp_append_action(a); }

// ---- The world ------------------------------------------------------------------------------------------------------

struct world_t {
    unsigned char text_box[sizeof(dialogue_box)];
    unsigned char topic_box[sizeof(dialogue_topic_list)];
    int selected;
    char title[64];
    ui_button_state buttons[2];
    ui_button_def table[2];
    bool built;
    int mode, mouse_z;
    pool_t pool;
    char loc[2][0x400];
};
static void world_get(world_t *w)
{
    memcpy(w->text_box, (void *)&dialogue_text_box, sizeof w->text_box);
    memcpy(w->topic_box, (void *)&dialogue_topic_box, sizeof w->topic_box);
    w->selected = dialogue_selected_topic;
    memcpy(w->title, dialogue_title, sizeof w->title);
    memcpy(w->buttons, dialogue_buttons, sizeof w->buttons);
    memcpy(w->table, dialogue_button_table, sizeof w->table);
    w->built = dialogue_topic_box_built;
    w->mode = dialogue_mode;
    w->mouse_z = game_mouse_z;
    memcpy(&w->pool, &pool, sizeof pool);
    memcpy(w->loc, localize_buf, sizeof w->loc);
}
static void world_set(const world_t *w)
{
    memcpy((void *)&dialogue_text_box, w->text_box, sizeof w->text_box);
    memcpy((void *)&dialogue_topic_box, w->topic_box, sizeof w->topic_box);
    dialogue_selected_topic = w->selected;
    memcpy(dialogue_title, w->title, sizeof w->title);
    memcpy(dialogue_buttons, w->buttons, sizeof w->buttons);
    memcpy(dialogue_button_table, w->table, sizeof w->table);
    dialogue_topic_box_built = w->built;
    dialogue_mode = w->mode;
    game_mouse_z = w->mouse_z;
    memcpy(&pool, &w->pool, sizeof pool);
    memcpy(localize_buf, w->loc, sizeof w->loc);
}

static uint64_t rng;
static uint64_t rnd() { rng = mix(rng + 0x9e3779b97f4a7c15ull); return rng; }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static const char *rtext() { return rndi(8) == 0 ? NULL : text_store[rndi(NTEXT)]; }

static ui_button_def original_table[2];
static void *vptr_line, *vptr_entry;

static void random_base(dialogue_box_base *b, bool text)
{
    b->x = rndi(900);
    b->y = rndi(700);
    b->w = rndi(500) + 1;
    b->lines = rndi(7);
    int r = rndi(10);
    b->count = r == 0 ? 0 : r == 1 ? 64 : r == 2 ? 63 : r == 3 ? 1 : rndi(65);
    b->first = rndi(64);
    b->text_height = rndi(600);
    static const float scrolls[] = { 0.0f, -10.5f, -100.0f, 3.25f, -37.142857f, -1e9f, 12.0f };
    b->scroll = rndi(3) ? (float)-rndi(300) : scrolls[rndi(7)];
    b->scroll_target = rndi(3) ? (int)b->scroll : -rndi(300);
    b->timer.value = rndi(5000) - 1;
    (void)text;
}

static void random_world()
{
    dialogue_box *tb = &dialogue_text_box;
    dialogue_topic_list *tl = &dialogue_topic_box;
    random_base(tb, true);
    random_base(tl, false);
    int top = 0;
    for (int i = 0; i < 64; i++) {
        dialogue_line *l = &tb->line[i];
        l->top = rndi(4) ? top : rndi(500) - 100;
        l->width = rndi(500);
        l->height = rndi(4) ? 10 * rndi(4) : rndi(80);
        top += l->height;
        l->kind = rndi(5) - (rndi(10) == 0 ? 1 : 0);
        int k = rndi(10);
        l->text = k < 2 ? NULL : k < 4 ? tb->label[rndi(32)].text : rtext();
        l->talker = (conversation_slot *)(uintptr_t)(rndi(3) ? 0 : 0x1000 + rndi(100));
    }
    for (int i = 0; i < 32; i++) {
        tb->label[i].used = rndi(3) ? 1 : 0;
        snprintf(tb->label[i].text, sizeof tb->label[i].text, "%s", texts[rndi(NTEXT)]);
        if (rndi(4) == 0)
            tb->label[i].text[0] = 0;
    }
    top = 0;
    for (int i = 0; i < 64; i++) {
        dialogue_topic_entry *e = &tl->entry[i];
        e->top = rndi(4) ? top : rndi(500) - 100;
        e->width = rndi(500);
        e->height = rndi(4) ? 10 * rndi(3) : rndi(60);
        top += e->height;
        e->state = 2 + rndi(6);
        e->topic = rndi(6) ? &pool.top[rndi(NTOP)] : NULL;
    }
    dialogue_selected_topic = rndi(10) - 1;
    snprintf(dialogue_title, sizeof dialogue_title, "%s", texts[rndi(NTEXT)]);
    memcpy(dialogue_button_table, original_table, sizeof original_table);
    for (int i = 0; i < 2; i++) {
        ui_button_def *d = &dialogue_button_table[i];
        if (rndi(4) == 0) {
            static const char *const names[] = { "", "hud-dialoguebox", "x.tga", "a.b", "LongNameWithoutAnyDot" };
            memset(d->name, 0, sizeof d->name);
            strncpy(d->name, names[rndi(5)], sizeof d->name - 1);
        }
        ui_button_state *b = &dialogue_buttons[i];
        b->flags = rndi(8);
        b->bitmap = rndi(2801) - 1;
        b->x = rndi(900);
        b->y = rndi(700);
        b->w = rndi(300);
        b->h = rndi(200);
    }
    dialogue_topic_box_built = rndi(2);
    dialogue_mode = rndi(6) - (rndi(10) == 0 ? 1 : 0);
    game_mouse_z = rndi(5);
    // The mouse: on a button, on the topic box's origin, on an entry, or anywhere.
    switch (rndi(5)) {
    case 0: { ui_button_state *b = &dialogue_buttons[rndi(2)]; game_mouse_x = b->x + rndi(b->w + 1); game_mouse_y = b->y + rndi(b->h + 1); break; }
    case 1: game_mouse_x = tl->x + rndi(60); game_mouse_y = tl->y + rndi(20); break;
    case 2: { int i = rndi(8); game_mouse_x = tl->x + rndi(tl->w + 1); game_mouse_y = tl->y + (int)tl->scroll + tl->entry[i].top + rndi(tl->entry[i].height + 1); break; }
    case 3: game_mouse_x = dialogue_buttons[0].x + rndi(20); game_mouse_y = dialogue_buttons[0].y + 120 + rndi(200); break;
    default: game_mouse_x = rndi(1100) - 50; game_mouse_y = rndi(800) - 50; break;
    }
    resolution_index = rndi(3);
    ui_hires = rndi(2);
    path_interface = rndi(40);
    uint32_t m = (uint32_t)rnd();
    memcpy(&gr_bitmap_wrap_mode, &m, 4);
    m = (uint32_t)rnd();
    memcpy(&gr_string_mode, &m, 4);
    // The records.
    memset(&pool, 0, sizeof pool);
    for (int i = 0; i < NTOP; i++) {
        conversation_topic *t = &pool.top[i];
        t->name = rndi(8) ? topic_names[rndi(7)] : NULL;
        t->text = rndi(8) ? texts[rndi(NTEXT)] : "plain";
        t->flags = (unsigned)rnd() & 0x7f;
        t->next = rndi(3) ? &pool.top[(i + 1 + rndi(3)) % NTOP] : NULL;
        if (i >= NTOP - 3)
            t->next = NULL;
        t->lines = rndi(2) ? &pool.lin[rndi(NLIN)] : NULL;
        t->lines_tail = t->lines ? &pool.lin[rndi(NLIN)] : NULL;
        for (int k = 0; k < 11; k++)
            (&t->add_topics)[k] = rndi(3) ? NULL : &pool.tref[rndi(NREF)];
    }
    // Acyclic topic lists: next only to a higher index.
    for (int i = 0; i < NTOP; i++)
        if (pool.top[i].next && pool.top[i].next <= &pool.top[i])
            pool.top[i].next = NULL;
    for (int i = 0; i < NSPK; i++) {
        conversation_speaker *s = &pool.spk[i];
        s->flags = (ushort)rnd();
        s->move_in_time = (ushort)rnd();
        s->move_out_time = (ushort)rnd();
        s->name = topic_names[rndi(7)];
        s->topics = rndi(5) ? &pool.top[rndi(NTOP)] : NULL;
        s->topics_tail = s->topics ? &pool.top[rndi(NTOP)] : NULL;
        s->greeting = rndi(2) ? &pool.top[rndi(NTOP)] : NULL;
        s->next = rndi(2) ? &pool.spk[rndi(NSPK)] : NULL;
    }
    for (int i = 0; i < NLIN; i++) {
        conversation_line *l = &pool.lin[i];
        l->text = texts[rndi(NTEXT)];
        l->kind = rndi(6);
        l->who = topic_names[rndi(7)];
        l->actions = rndi(2) ? &pool.act[rndi(NACT)] : NULL;
        l->next = NULL;
    }
    for (int i = 0; i < NACT; i++) {
        dialogue_action *a = &pool.act[i];
        a->name = rndi(2) ? texts[rndi(NTEXT)] : NULL;
        a->flag = rndi(2) ? texts[rndi(NTEXT)] : NULL;
        a->kind = rndi(13);
        a->value = rndi(1000);
        a->species = rndi(5) - 1;
        a->next = rndi(2) && i + 1 < NACT ? &pool.act[i + 1 + rndi(NACT - i - 1)] : NULL;
    }
    for (int i = 0; i < NREF; i++) {
        pool.tref[i].next = rndi(2) ? &pool.tref[rndi(NREF)] : NULL;
        pool.qref[i].quest = rndi(50);
        pool.sref[i].speaker = rndi(2) ? &pool.spk[rndi(NSPK)] : NULL;
    }
    // The fake text files: a stream of tokens the parser helpers look for.
    static const char *const tokens[] = { "\"Cflag_None\" ", "\"Cflag_DontFacePlayer\" ", "\"cflag_noabort\" ", "\"Cflag_NoCameraMovement\" ",
        "\"Cflag_Important\" ", "\"Cflag_Persistent\" ", "\"Bogus\" ", "+PCText: ", "+NPCText: ", "+JosephText: ", "+RosalindText: ",
        "+FleceText: ", "+JekharText: ", "+Add topic: ", "+Remove topic: ", "+Add initial topic: ", "+Remove initial topic: ",
        "+Hide topic: ", "+Unhide topic: ", "+Hide quest: ", "+Unhide quest: ", "+Set important ", "+Clear important ",
        "+Set hail topic: ", "+Topic: ", "{x} ", "$End " };
    for (int k = 0; k < 2; k++) {
        char *s = pool.stream[k];
        s[0] = 0;
        int n = rndi(6);
        for (int j = 0; j < n; j++)
            strcat(s, tokens[rndi(27)]);
        TextFile *t = (TextFile *)pool.tf[k];
        t->buffer = s;
        t->cursor = s;
    }
    pool.outs[0] = rndi(100);
    pool.outs[1] = rndi(100);
    pool.outb = rndi(2);
    snprintf(pool.seg_text, sizeof pool.seg_text, "%s", texts[rndi(NTEXT)]);
    // The conversation's records the panel tests.
    conversation_db.speaker = &pool.spk[rndi(NSPK)];
    conversation_db.topic = &pool.top[rndi(NTOP)];
    conversation_db.journal_updated = rndi(2);
    // Localized slots: "more" / "end" may be NULL ("INVALID").
    localize_strings[949] = rndi(10) ? (char *)"more" : NULL;
    localize_strings[950] = rndi(10) ? (char *)"end" : NULL;
    localize_strings[476] = rndi(10) ? (char *)"Quest Journal Updated" : NULL;
    // The vtables of the records are never random.
    for (int i = 0; i < 64; i++) {
        memcpy((void *)&tb->line[i], &vptr_line, sizeof vptr_line);
        memcpy((void *)&tl->entry[i], &vptr_entry, sizeof vptr_entry);
    }
}

enum { F_COUNT = RS_DIALOGUE_COUNT };
static const char *const fn_names[F_COUNT] = {
    "split_quotes", "box_layout", "alloc_label", "free_label", "topic_layout", "line_init", "line_draw", "entry_init",
    "entry_draw", "base_reset", "set_rect", "add_text", "first_visible_line", "last_visible_line", "scroll_next_page",
    "line_fits", "box_reset", "box_draw", "topic_add", "item_visible", "item_y", "topic_reset", "topic_draw",
    "topic_box_reset", "topic_box_add_kind3", "screen_open", "screen_close", "show_line",
    "load_bitmaps", "init", "leave", "frame", "draw", "mouse_in_panel",
    "speaker_init", "find_topic", "refresh_topic_flags", "topic_init", "add_topic", "add_line", "push_add_topic",
    "push_remove_topic", "push_add_initial_topic", "push_remove_initial_topic", "push_hide_topic", "push_unhide_topic",
    "push_hide_quest", "push_unhide_quest", "push_set_important", "push_clear_important", "push_set_hail_topic",
    "parse_cflags", "accept_line_kind", "accept_ref_kind", "action_init", "line_rec_init", "append_action",
};

struct args_t {
    int a, b, c, d;
    const char *s;
    void *p;
};
static long long ll(const void *p) { return (long long)(intptr_t)p; }

// One side of a call: returns the function's result (0 for void).
static long long run(int f, bool rs, const args_t &x)
{
    dialogue_box *tb = &dialogue_text_box;
    dialogue_topic_list *tl = &dialogue_topic_box;
    dialogue_line *ln = &tb->line[x.a & 63];
    dialogue_topic_entry *en = &tl->entry[x.a & 63];
    dialogue_box_base *bb = (x.b & 1) ? (dialogue_box_base *)tl : (dialogue_box_base *)tb;
    conversation_speaker *sp = &pool.spk[(unsigned)x.a % NSPK];
    conversation_topic *tp = &pool.top[(unsigned)x.a % NTOP];
    conversation_line *cl = &pool.lin[(unsigned)x.a % NLIN];
    dialogue_action *ac = &pool.act[(unsigned)x.b % NACT];
    TextFile *tf = (TextFile *)pool.tf[x.a & 1];
    switch (f) {
    case RS_DIALOGUE_SPLIT_QUOTES:
        return rs ? rs_dialogue_split_quotes(ln, &pool.seg_count, pool.seg_len, pool.seg_start, pool.seg_text, 32, x.b & 1)
                  : LINE_REF(ln)->cpp_split_quotes(&pool.seg_count, pool.seg_len, pool.seg_start, pool.seg_text, 32, x.b & 1);
    case RS_DIALOGUE_BOX_LAYOUT: rs ? rs_dialogue_box_layout(tb) : BOX_REF(tb)->cpp_layout(); return 0;
    case RS_DIALOGUE_ALLOC_LABEL: return ll(rs ? rs_dialogue_alloc_label(tb) : BOX_REF(tb)->cpp_alloc_label());
    case RS_DIALOGUE_FREE_LABEL: {
        char *t = (x.b % 3) ? tb->label[x.c & 31].text : (char *)x.s;
        rs ? rs_dialogue_free_label(tb, t) : BOX_REF(tb)->cpp_free_label(t);
        return 0;
    }
    case RS_DIALOGUE_TOPIC_LAYOUT: rs ? rs_dialogue_topic_layout(tl) : LIST_REF(tl)->cpp_layout(); return 0;
    case RS_DIALOGUE_LINE_INIT:
        rs ? rs_dialogue_line_init(ln, x.s, x.c, x.d, (conversation_slot *)x.p) : LINE_REF(ln)->cpp_init(x.s, x.c, x.d, (conversation_slot *)x.p);
        return 0;
    case RS_DIALOGUE_LINE_DRAW: rs ? rs_dialogue_line_draw(ln, x.c) : LINE_REF(ln)->cpp_draw(x.c); return 0;
    case RS_DIALOGUE_ENTRY_INIT: {
        conversation_topic *t = (x.b % 5) ? &pool.top[(unsigned)x.c % NTOP] : NULL;
        rs ? rs_dialogue_entry_init(en, t, x.c, x.d) : ENTRY_REF(en)->cpp_init(t, x.c, x.d);
        return 0;
    }
    case RS_DIALOGUE_ENTRY_DRAW: rs ? rs_dialogue_entry_draw(en, x.c) : ENTRY_REF(en)->cpp_draw(x.c); return 0;
    case RS_DIALOGUE_BASE_RESET: rs ? rs_dialogue_base_reset(bb) : BASE_REF(bb)->cpp_reset(); return 0;
    case RS_DIALOGUE_SET_RECT: rs ? rs_dialogue_set_rect(bb, x.a, x.b, x.c, x.d) : BASE_REF(bb)->cpp_set_rect(x.a, x.b, x.c, x.d); return 0;
    case RS_DIALOGUE_ADD_TEXT:
        return ll(rs ? rs_dialogue_add_text(tb, x.s, x.d, x.b & 1, (conversation_slot *)x.p)
                     : BOX_REF(tb)->cpp_add_text(x.s, x.d, x.b & 1, (conversation_slot *)x.p));
    case RS_DIALOGUE_FIRST_VISIBLE_LINE: return rs ? rs_dialogue_first_visible_line(tb) : BOX_REF(tb)->cpp_first_visible_line();
    case RS_DIALOGUE_LAST_VISIBLE_LINE: return rs ? rs_dialogue_last_visible_line(tb) : BOX_REF(tb)->cpp_last_visible_line();
    case RS_DIALOGUE_SCROLL_NEXT_PAGE: rs ? rs_dialogue_scroll_next_page(tb) : BOX_REF(tb)->cpp_scroll_next_page(); return 0;
    case RS_DIALOGUE_LINE_FITS: return rs ? rs_dialogue_line_fits(tb, x.c) : BOX_REF(tb)->cpp_line_fits(x.c);
    case RS_DIALOGUE_BOX_RESET: rs ? rs_dialogue_box_reset(tb) : BOX_REF(tb)->cpp_reset(); return 0;
    case RS_DIALOGUE_BOX_DRAW: rs ? rs_dialogue_box_draw(tb) : BOX_REF(tb)->cpp_draw(); return 0;
    case RS_DIALOGUE_TOPIC_ADD: {
        conversation_topic *t = (x.b % 5) ? &pool.top[(unsigned)x.c % NTOP] : NULL;
        return ll(rs ? rs_dialogue_topic_add(tl, t, x.d) : LIST_REF(tl)->cpp_add(t, x.d));
    }
    case RS_DIALOGUE_ITEM_VISIBLE: return rs ? rs_dialogue_item_visible(tl, x.c) : LIST_REF(tl)->cpp_item_visible(x.c);
    case RS_DIALOGUE_ITEM_Y: return rs ? rs_dialogue_item_y(tl, x.c) : LIST_REF(tl)->cpp_item_y(x.c);
    case RS_DIALOGUE_TOPIC_RESET: rs ? rs_dialogue_topic_reset(tl) : LIST_REF(tl)->cpp_reset(); return 0;
    case RS_DIALOGUE_TOPIC_DRAW: rs ? rs_dialogue_topic_draw(tl) : LIST_REF(tl)->cpp_draw(); return 0;
    case RS_DIALOGUE_TOPIC_BOX_RESET: rs ? rs_dialogue_topic_box_reset() : cpp_dialogue_topic_box_reset(); return 0;
    case RS_DIALOGUE_TOPIC_BOX_ADD_KIND3: {
        conversation_topic *t = (x.b % 5) ? &pool.top[(unsigned)x.c % NTOP] : NULL;
        return rs ? rs_dialogue_topic_box_add_kind3(t) : cpp_dialogue_topic_box_add_kind3(t);
    }
    case RS_DIALOGUE_SCREEN_OPEN: rs ? rs_dialogue_screen_open(x.s) : cpp_dialogue_screen_open(x.s); return 0;
    case RS_DIALOGUE_SCREEN_CLOSE: rs ? rs_dialogue_screen_close() : cpp_dialogue_screen_close(); return 0;
    case RS_DIALOGUE_SHOW_LINE: rs ? rs_dialogue_show_line(x.s, x.d, (conversation_slot *)x.p) : cpp_dialogue_show_line(x.s, x.d, (conversation_slot *)x.p); return 0;
    case RS_DIALOGUE_LOAD_BITMAPS: rs ? rs_dialogue_load_bitmaps() : cpp_dialogue_load_bitmaps(); return 0;
    case RS_DIALOGUE_INIT: rs ? rs_dialogue_init(x.s ? x.s : "") : cpp_dialogue_init(x.s ? x.s : ""); return 0;
    case RS_DIALOGUE_LEAVE: rs ? rs_dialogue_leave() : cpp_dialogue_leave(); return 0;
    case RS_DIALOGUE_FRAME: return rs ? rs_dialogue_frame(x.c) : cpp_dialogue_frame(x.c);
    case RS_DIALOGUE_DRAW: rs ? rs_dialogue_draw() : cpp_dialogue_draw(); return 0;
    case RS_DIALOGUE_MOUSE_IN_PANEL: return rs ? rs_dialogue_mouse_in_panel(x.c, x.d) : cpp_dialogue_mouse_in_panel(x.c, x.d);
    case RS_DIALOGUE_SPEAKER_INIT: rs ? rs_dialogue_speaker_init(sp, x.s) : SPEAKER_REF(sp)->cpp_init(x.s); return 0;
    case RS_DIALOGUE_FIND_TOPIC: {
        const char *n = topic_names[(unsigned)x.c % 7];
        for (conversation_topic *t = sp->topics; t; t = t->next)   // strcmp needs every name
            if (!t->name)
                t->name = "Job";
        return ll(rs ? rs_dialogue_find_topic(sp, n) : SPEAKER_REF(sp)->cpp_find_topic(n));
    }
    case RS_DIALOGUE_REFRESH_TOPIC_FLAGS: rs ? rs_dialogue_refresh_topic_flags(sp) : SPEAKER_REF(sp)->cpp_refresh_topic_flags(); return 0;
    case RS_DIALOGUE_TOPIC_INIT: rs ? rs_dialogue_topic_init(tp, x.s, topic_names[(unsigned)x.c % 7]) : TOPIC_REF(tp)->cpp_init(x.s, topic_names[(unsigned)x.c % 7]); return 0;
    case RS_DIALOGUE_ADD_TOPIC: {
        conversation_topic *t = &pool.top[(unsigned)x.c % NTOP];
        rs ? rs_dialogue_add_topic(sp, t) : SPEAKER_REF(sp)->cpp_add_topic(t);
        return 0;
    }
    case RS_DIALOGUE_ADD_LINE: {
        conversation_line *l = &pool.lin[(unsigned)x.c % NLIN];
        rs ? rs_dialogue_add_line(tp, l) : TOPIC_REF(tp)->cpp_add_line(l);
        return 0;
    }
#define PUSHC(ID, fn, arr)                                                                                             \
    case ID: rs ? rs_dialogue_##fn(tp, &pool.arr[(unsigned)x.c % NREF]) : TOPIC_REF(tp)->cpp_##fn(&pool.arr[(unsigned)x.c % NREF]); return 0;
    PUSHC(RS_DIALOGUE_PUSH_ADD_TOPIC, push_add_topic, tref)
    PUSHC(RS_DIALOGUE_PUSH_REMOVE_TOPIC, push_remove_topic, tref)
    PUSHC(RS_DIALOGUE_PUSH_ADD_INITIAL_TOPIC, push_add_initial_topic, tref)
    PUSHC(RS_DIALOGUE_PUSH_REMOVE_INITIAL_TOPIC, push_remove_initial_topic, tref)
    PUSHC(RS_DIALOGUE_PUSH_HIDE_TOPIC, push_hide_topic, tref)
    PUSHC(RS_DIALOGUE_PUSH_UNHIDE_TOPIC, push_unhide_topic, tref)
    PUSHC(RS_DIALOGUE_PUSH_HIDE_QUEST, push_hide_quest, qref)
    PUSHC(RS_DIALOGUE_PUSH_UNHIDE_QUEST, push_unhide_quest, qref)
    PUSHC(RS_DIALOGUE_PUSH_SET_IMPORTANT, push_set_important, sref)
    PUSHC(RS_DIALOGUE_PUSH_CLEAR_IMPORTANT, push_clear_important, sref)
    PUSHC(RS_DIALOGUE_PUSH_SET_HAIL_TOPIC, push_set_hail_topic, tref)
    case RS_DIALOGUE_PARSE_CFLAGS: return rs ? rs_dialogue_parse_cflags(&conversation_db, tf) : DB_REF(&conversation_db)->cpp_parse_cflags(tf);
    case RS_DIALOGUE_ACCEPT_LINE_KIND: return rs ? rs_dialogue_accept_line_kind(tf, &pool.outs[0]) : cpp_dialogue_accept_line_kind(tf, &pool.outs[0]);
    case RS_DIALOGUE_ACCEPT_REF_KIND:
        return rs ? rs_dialogue_accept_ref_kind(tf, &pool.outs[1], &pool.outb) : cpp_dialogue_accept_ref_kind(tf, &pool.outs[1], &pool.outb);
    case RS_DIALOGUE_ACTION_INIT: rs ? rs_dialogue_action_init(ac, x.s, x.c, x.d, x.b) : ACTION_REF(ac)->cpp_init(x.s, x.c, x.d, x.b); return 0;
    case RS_DIALOGUE_LINE_REC_INIT: rs ? rs_dialogue_line_rec_init(cl, x.s, x.c, topic_names[(unsigned)x.d % 7]) : CLINE_REF(cl)->cpp_init(x.s, x.c, topic_names[(unsigned)x.d % 7]); return 0;
    case RS_DIALOGUE_APPEND_ACTION: {
        dialogue_action *a = &pool.act[(unsigned)x.c % NACT];
        // the C++ walks the list to its end: keep it acyclic and the new action off it
        for (dialogue_action *p = cl->actions; p; p = p->next)
            if (p == a)
                return 0;
        rs ? rs_dialogue_append_action(cl, a) : CLINE_REF(cl)->cpp_append_action(a);
        return 0;
    }
    }
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    memcpy(original_table, dialogue_button_table, sizeof original_table);
    memcpy(&vptr_line, (void *)&dialogue_text_box.line[0], sizeof vptr_line);
    memcpy(&vptr_entry, (void *)&dialogue_topic_box.entry[0], sizeof vptr_entry);
    for (int i = 0; i < NTEXT; i++)
        snprintf(text_store[i], sizeof text_store[i], "%s", texts[i]);
    static char strings[1000][24];
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "str%d", i);
        localize_strings[i] = strings[i];
    }
    if ((uintptr_t)&pool >= 0x80000000u || (uintptr_t)text_store >= 0x80000000u) {
        printf("dialogue difftest: the data lies above 2 GB (the PTR32 fields need it below)\n");
        return 2;
    }

    static log_t log_c, log_r;
    static world_t w0, wc, wr;
    long calls[F_COUNT] = { 0 }, diffs[F_COUNT] = { 0 };
    long total = 0;
    static const int keys[] = { 0, 0x01, 0x01, 0x1c, 0x39, 0x10, 0xc8 };
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    for (long c = 0; c < cases; c++) {
        int f = (int)(c % F_COUNT);
        random_world();
        args_t x;
        x.a = rndi(1000);
        x.b = rndi(1000);
        x.c = rndi(700) - 100;
        x.d = rndi(5) - 1;
        x.s = rtext();
        x.p = (void *)(uintptr_t)(rndi(2) ? 0 : 0x2000 + rndi(100));
        switch (f) {
        case RS_DIALOGUE_LINE_FITS: case RS_DIALOGUE_ITEM_VISIBLE: case RS_DIALOGUE_ITEM_Y: {
            x.c = rndi(66) - 1;
            // the boundaries: the line's bottom at the page bottom, or (item_visible) at the top
            if (x.c >= 0 && rndi(2)) {
                int h, t;
                dialogue_box_base *b;
                if (f == RS_DIALOGUE_LINE_FITS) { b = &dialogue_text_box; h = dialogue_text_box.line[x.c & 63].height; t = dialogue_text_box.line[x.c & 63].top; }
                else { b = &dialogue_topic_box; h = dialogue_topic_box.entry[x.c & 63].height; t = dialogue_topic_box.entry[x.c & 63].top; }
                b->scroll = rndi(2) ? (float)(16 * b->lines - h - t) : (float)-(h + t);
            }
            break;
        }
        case RS_DIALOGUE_LINE_INIT: x.c = rndi(500); x.d = rndi(4); break;
        case RS_DIALOGUE_ENTRY_INIT: case RS_DIALOGUE_TOPIC_ADD: x.d = 2 + rndi(6); break;
        case RS_DIALOGUE_ADD_TEXT: case RS_DIALOGUE_SHOW_LINE:
            x.d = rndi(4);
            if (!x.s && x.d == 1)
                x.s = "";
            break;
        case RS_DIALOGUE_FRAME:
            x.c = keys[rndi(7)];
            if (rndi(2)) {
                // the topic mode with both boxes still, the mouse on an arrow or on an entry
                dialogue_box_base *bx[2] = { &dialogue_text_box, &dialogue_topic_box };
                dialogue_mode = rndi(4) ? 3 : 1 + rndi(4);
                for (int k = 0; k < 2; k++) {
                    bx[k]->scroll = (float)(rndi(3) ? -rndi(200) : 0);
                    bx[k]->scroll_target = (int)bx[k]->scroll;
                }
                if (rndi(2)) {
                    const int (*pos)[2] = rndi(2) ? dialogue_up_arrow_pos : dialogue_down_arrow_pos;
                    game_mouse_x = pos[resolution_index][0] + dialogue_buttons[0].x + rndi(4);
                    game_mouse_y = pos[resolution_index][1] + dialogue_buttons[0].y + rndi(4);
                }
            }
            break;
        case RS_DIALOGUE_MOUSE_IN_PANEL:
            x.c = dialogue_buttons[0].x + rndi(dialogue_buttons[0].w + 3) - 1;
            x.d = dialogue_buttons[0].y + rndi(dialogue_buttons[0].h + 3) - 1;
            break;
        case RS_DIALOGUE_SET_RECT: x.a = rndi(900); x.d = rndi(7); break;
        case RS_DIALOGUE_FIRST_VISIBLE_LINE: case RS_DIALOGUE_LAST_VISIBLE_LINE: {
            // the boundaries: the scroll at a line's bottom (first) or the page's bottom at a line's top (last)
            dialogue_box *tb = &dialogue_text_box;
            const dialogue_line *l = &tb->line[(tb->first + rndi(tb->count + 1)) % 64];
            if (rndi(2) == 0)
                tb->scroll = (float)-(l->top + l->height);
            else if (rndi(2) == 0)
                tb->scroll = (float)(tb->lines * 16 - l->top);
            break;
        }
        }
        world_get(&w0);
        case_seed = rnd();

        cur_log = &log_c; log_c.n = 0; call_no = 0; localize_flip = 0;
        long long vc = run(f, false, x);
        world_get(&wc);

        world_set(&w0);
        cur_log = &log_r; log_r.n = 0; call_no = 0; localize_flip = 0;
        long long vr = run(f, true, x);
        world_get(&wr);

        calls[f]++;
        bool same_world = !memcmp(&wc, &wr, sizeof wc);
        bool same = vc == vr && log_c.n == log_r.n && !memcmp(log_c.v, log_r.v, sizeof(uint64_t) * log_c.n) && same_world;
        if (!same) {
            if (diffs[f] < 3) {
                int at = -1;
                for (int i = 0; i < log_c.n && i < log_r.n; i++)
                    if (log_c.v[i] != log_r.v[i]) { at = i; break; }
                long wo = -1;
                for (size_t i = 0; i < sizeof wc; i++)
                    if (((unsigned char *)&wc)[i] != ((unsigned char *)&wr)[i]) { wo = (long)i; break; }
                printf("  differs: %s case %ld: result %lld / %lld, log %d / %d (first at %d), world %s (byte %ld)\n", fn_names[f], c,
                       vc, vr, log_c.n, log_r.n, at, same_world ? "same" : "differs", wo);
            }
            diffs[f]++;
            total++;
        }
    }
    printf("dialogue difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < F_COUNT; f++)
        printf("  %-30s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("dialogue difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
