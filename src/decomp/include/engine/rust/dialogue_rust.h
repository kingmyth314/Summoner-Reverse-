// engine/rust/dialogue_rust.h - the Rust port, round 8, module dialogue (docs/future/rust-port.md,
// src/rust/notes/dialogue.md, 2026-12-17): the conversation screen also written in Rust
// (src/rust/pathfinding/src/dialogue.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_DIALOGUE (tools/link-build.mjs --rust / --rust-check, clang x64).
//   - game/unnamed_dialogue_box_0x4d6660.cpp (the text box, the topic list, their records, the free helpers): 28;
//   - game/new_dialogue.cpp (the panel, screen 13): 6;
//   - game/unnamed_dialogue_table_0x4feb50.cpp (the conversation records' small members, parse_cflags and the parser's
//     two inline helpers): 23. conversation::parse_table stays C++ (destructor locals, an EH frame).
// With RUST_DIALOGUE each function sits in a window that renames its definition to cpp_<name> (members: to a class
// derived from the public one, the README's window device); the calls inside the bodies keep the public names, which
// modern/rust_dialogue.cpp defines (forwarding to the Rust export rs_dialogue_<name>, or with RUST_DIALOGUE_CHECK
// running both sides for the compared calls). clang builds the vtables from the unchanged class declarations, so the
// virtual slots (reset, draw, layout, the records' draw) point at the glue's definitions. The units' data stays C++'s.
#ifndef ENGINE_RUST_DIALOGUE_RUST_H
#define ENGINE_RUST_DIALOGUE_RUST_H

#include <stddef.h>
#include "levelscripts/conversation.h"
#include "summoner/interface/interface.h"

class TextFile;

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
// The layouts the Rust mirrors (dialogue.rs asserts the same numbers).
static_assert(sizeof(dialogue_box_base) == 0x30 && offsetof(dialogue_box_base, x) == 8 && offsetof(dialogue_box_base, scroll) == 0x10
              && offsetof(dialogue_box_base, scroll_target) == 0x14 && offsetof(dialogue_box_base, w) == 0x18
              && offsetof(dialogue_box_base, lines) == 0x20 && offsetof(dialogue_box_base, count) == 0x28
              && offsetof(dialogue_box_base, timer) == 0x2c && sizeof(GameTimer) == 4, "dialogue_rust: dialogue_box_base");
static_assert(sizeof(dialogue_line) == 0x28 && offsetof(dialogue_line, top) == 8 && offsetof(dialogue_line, width) == 0xc
              && offsetof(dialogue_line, kind) == 0x14 && offsetof(dialogue_line, text) == 0x18 && sizeof(((dialogue_line *)0)->text) == 4
              && offsetof(dialogue_line, talker) == 0x20, "dialogue_rust: dialogue_line (text is PTR32)");
static_assert(sizeof(dialogue_label) == 0x81 && sizeof(dialogue_box) == 0x1a58 && offsetof(dialogue_box, line) == 0x30
              && offsetof(dialogue_box, label) == 0xa30, "dialogue_rust: dialogue_box");
static_assert(sizeof(dialogue_topic_entry) == 0x20 && offsetof(dialogue_topic_entry, state) == 0x14
              && offsetof(dialogue_topic_entry, topic) == 0x18 && sizeof(dialogue_topic_list) == 0x830
              && offsetof(dialogue_topic_list, entry) == 0x30, "dialogue_rust: dialogue_topic_list");
static_assert(sizeof(conversation_speaker) == 0x30 && offsetof(conversation_speaker, flags) == 8
              && offsetof(conversation_speaker, move_in_time) == 0xa && offsetof(conversation_speaker, move_out_time) == 0xc
              && offsetof(conversation_speaker, name) == 0x10 && offsetof(conversation_speaker, greeting) == 0x28
              && sizeof(conversation_topic) == 0x88 && offsetof(conversation_topic, flags) == 8
              && offsetof(conversation_topic, add_topics) == 0x30 && offsetof(conversation_topic, set_hail_topics) == 0x80
              && sizeof(conversation_topic_ref) == 0x18 && offsetof(conversation_topic_ref, next) == 0x10
              && sizeof(conversation_quest_ref) == 0x10 && offsetof(conversation_quest_ref, next) == 8
              && sizeof(conversation_speaker_ref) == 0x10 && offsetof(conversation_speaker_ref, next) == 8
              && sizeof(conversation_line) == 0x28 && offsetof(conversation_line, actions) == 0x20
              && sizeof(dialogue_action) == 0x20 && offsetof(dialogue_action, kind) == 8 && offsetof(dialogue_action, next) == 0x18
              && sizeof(((dialogue_action *)0)->name) == 4, "dialogue_rust: conversation records");
static_assert(offsetof(conversation, speaker) == 0x408 && offsetof(conversation, topic) == 0x410
              && offsetof(conversation, journal_updated) == 0x458, "dialogue_rust: conversation (dialogue.rs DB_*)");
static_assert(sizeof(ui_button_def) == 0x40 && offsetof(ui_button_def, pos) == 0x24 && sizeof(ui_button_state) == 0x18,
              "dialogue_rust: buttons");
#pragma clang diagnostic pop
#endif

// The C++ reference bodies (the window device: classes derived from the public ones, no data of their own).
struct dialogue_line_dl_cpp : dialogue_line {
    bool cpp_split_quotes(int *count, int *lengths, int *starts, const char *text, int max, bool in_quote);
    void cpp_init(const char *text, int width, int kind, conversation_slot *talker);
    void cpp_draw(int scroll);
};
struct dialogue_topic_entry_dl_cpp : dialogue_topic_entry {
    void cpp_init(conversation_topic *topic, int width, int state);
    void cpp_draw(int scroll);
};
struct dialogue_box_base_dl_cpp : dialogue_box_base {
    void cpp_reset();
    void cpp_set_rect(int x, int y, int w, int lines);
};
struct dialogue_box_dl_cpp : dialogue_box {
    void cpp_layout();
    dialogue_label *cpp_alloc_label();
    void cpp_free_label(char *text);
    dialogue_line *cpp_add_text(const char *text, int kind, bool spacer, conversation_slot *talker);
    int cpp_first_visible_line();
    int cpp_last_visible_line();
    void cpp_scroll_next_page();
    bool cpp_line_fits(int line);
    void cpp_reset();
    void cpp_draw();
};
struct dialogue_topic_list_dl_cpp : dialogue_topic_list {
    void cpp_layout();
    dialogue_topic_entry *cpp_add(conversation_topic *topic, int kind);
    bool cpp_item_visible(int item);
    int cpp_item_y(int item);
    void cpp_reset();
    void cpp_draw();
};
struct conversation_speaker_dl_cpp : conversation_speaker {
    void cpp_init(const char *name);
    conversation_topic *cpp_find_topic(const char *name);
    void cpp_refresh_topic_flags();
    void cpp_add_topic(conversation_topic *topic);
};
struct conversation_topic_dl_cpp : conversation_topic {
    void cpp_init(const char *name, const char *text);
    void cpp_add_line(conversation_line *line);
    void cpp_push_add_topic(conversation_topic_ref *r);
    void cpp_push_remove_topic(conversation_topic_ref *r);
    void cpp_push_add_initial_topic(conversation_topic_ref *r);
    void cpp_push_remove_initial_topic(conversation_topic_ref *r);
    void cpp_push_hide_topic(conversation_topic_ref *r);
    void cpp_push_unhide_topic(conversation_topic_ref *r);
    void cpp_push_hide_quest(conversation_quest_ref *r);
    void cpp_push_unhide_quest(conversation_quest_ref *r);
    void cpp_push_set_important(conversation_speaker_ref *r);
    void cpp_push_clear_important(conversation_speaker_ref *r);
    void cpp_push_set_hail_topic(conversation_topic_ref *r);
};
struct conversation_dl_cpp : conversation {
    int cpp_parse_cflags(TextFile *tf);
};
struct dialogue_action_dl_cpp : dialogue_action {
    void cpp_init(const char *name, int kind, int value, int species);
};
struct conversation_line_dl_cpp : conversation_line {
    void cpp_init(const char *text, int kind, const char *who);
    void cpp_append_action(dialogue_action *a);
};
void cpp_dialogue_topic_box_reset();
int  cpp_dialogue_topic_box_add_kind3(conversation_topic *topic);
void cpp_dialogue_screen_open(const char *name);
void cpp_dialogue_screen_close();
void cpp_dialogue_show_line(const char *text, int kind, conversation_slot *talker);
void cpp_dialogue_load_bitmaps();
void cpp_dialogue_init(const char *name);
void cpp_dialogue_leave();
int  cpp_dialogue_frame(int key);
void cpp_dialogue_draw();
bool cpp_dialogue_mouse_in_panel(int x, int y);
bool cpp_dialogue_accept_line_kind(TextFile *tf, int *kind);
bool cpp_dialogue_accept_ref_kind(TextFile *tf, int *kind, bool *no_arg);
// The parser's two helpers: static inline in the unit without RUST_DIALOGUE; with it, public names the glue defines.
bool dialogue_accept_line_kind(TextFile *tf, int *kind);
bool dialogue_accept_ref_kind(TextFile *tf, int *kind, bool *no_arg);

// The function slots of the counters (the order of dialogue.rs's C_* constants); then two events.
enum {
    RS_DIALOGUE_SPLIT_QUOTES, RS_DIALOGUE_BOX_LAYOUT, RS_DIALOGUE_ALLOC_LABEL, RS_DIALOGUE_FREE_LABEL,
    RS_DIALOGUE_TOPIC_LAYOUT, RS_DIALOGUE_LINE_INIT, RS_DIALOGUE_LINE_DRAW, RS_DIALOGUE_ENTRY_INIT, RS_DIALOGUE_ENTRY_DRAW,
    RS_DIALOGUE_BASE_RESET, RS_DIALOGUE_SET_RECT, RS_DIALOGUE_ADD_TEXT, RS_DIALOGUE_FIRST_VISIBLE_LINE,
    RS_DIALOGUE_LAST_VISIBLE_LINE, RS_DIALOGUE_SCROLL_NEXT_PAGE, RS_DIALOGUE_LINE_FITS, RS_DIALOGUE_BOX_RESET,
    RS_DIALOGUE_BOX_DRAW, RS_DIALOGUE_TOPIC_ADD, RS_DIALOGUE_ITEM_VISIBLE, RS_DIALOGUE_ITEM_Y, RS_DIALOGUE_TOPIC_RESET,
    RS_DIALOGUE_TOPIC_DRAW, RS_DIALOGUE_TOPIC_BOX_RESET, RS_DIALOGUE_TOPIC_BOX_ADD_KIND3, RS_DIALOGUE_SCREEN_OPEN,
    RS_DIALOGUE_SCREEN_CLOSE, RS_DIALOGUE_SHOW_LINE,
    RS_DIALOGUE_LOAD_BITMAPS, RS_DIALOGUE_INIT, RS_DIALOGUE_LEAVE, RS_DIALOGUE_FRAME, RS_DIALOGUE_DRAW,
    RS_DIALOGUE_MOUSE_IN_PANEL,
    RS_DIALOGUE_SPEAKER_INIT, RS_DIALOGUE_FIND_TOPIC, RS_DIALOGUE_REFRESH_TOPIC_FLAGS, RS_DIALOGUE_TOPIC_INIT,
    RS_DIALOGUE_ADD_TOPIC, RS_DIALOGUE_ADD_LINE, RS_DIALOGUE_PUSH_ADD_TOPIC, RS_DIALOGUE_PUSH_REMOVE_TOPIC,
    RS_DIALOGUE_PUSH_ADD_INITIAL_TOPIC, RS_DIALOGUE_PUSH_REMOVE_INITIAL_TOPIC, RS_DIALOGUE_PUSH_HIDE_TOPIC,
    RS_DIALOGUE_PUSH_UNHIDE_TOPIC, RS_DIALOGUE_PUSH_HIDE_QUEST, RS_DIALOGUE_PUSH_UNHIDE_QUEST,
    RS_DIALOGUE_PUSH_SET_IMPORTANT, RS_DIALOGUE_PUSH_CLEAR_IMPORTANT, RS_DIALOGUE_PUSH_SET_HAIL_TOPIC,
    RS_DIALOGUE_PARSE_CFLAGS, RS_DIALOGUE_ACCEPT_LINE_KIND, RS_DIALOGUE_ACCEPT_REF_KIND, RS_DIALOGUE_ACTION_INIT,
    RS_DIALOGUE_LINE_REC_INIT, RS_DIALOGUE_APPEND_ACTION,
    RS_DIALOGUE_COUNT,
    RS_DIALOGUE_E_ROW_OVERFLOW = RS_DIALOGUE_COUNT, RS_DIALOGUE_E_SEG_OVERFLOW,
    RS_DIALOGUE_SLOTS
};

extern "C" {
extern unsigned long long rs_dialogue_counters[RS_DIALOGUE_SLOTS];
extern int rs_dialogue_plant;
bool rs_dialogue_split_quotes(dialogue_line *t, int *count, int *lengths, int *starts, const char *text, int max, bool in_quote);
void rs_dialogue_box_layout(dialogue_box *t);
dialogue_label *rs_dialogue_alloc_label(dialogue_box *t);
void rs_dialogue_free_label(dialogue_box *t, char *text);
void rs_dialogue_topic_layout(dialogue_topic_list *t);
void rs_dialogue_line_init(dialogue_line *t, const char *text, int width, int kind, conversation_slot *talker);
void rs_dialogue_line_draw(dialogue_line *t, int scroll);
void rs_dialogue_entry_init(dialogue_topic_entry *t, conversation_topic *topic, int width, int state);
void rs_dialogue_entry_draw(dialogue_topic_entry *t, int scroll);
void rs_dialogue_base_reset(dialogue_box_base *t);
void rs_dialogue_set_rect(dialogue_box_base *t, int x, int y, int w, int lines);
dialogue_line *rs_dialogue_add_text(dialogue_box *t, const char *text, int kind, bool spacer, conversation_slot *talker);
int  rs_dialogue_first_visible_line(dialogue_box *t);
int  rs_dialogue_last_visible_line(dialogue_box *t);
void rs_dialogue_scroll_next_page(dialogue_box *t);
bool rs_dialogue_line_fits(dialogue_box *t, int line);
void rs_dialogue_box_reset(dialogue_box *t);
void rs_dialogue_box_draw(dialogue_box *t);
dialogue_topic_entry *rs_dialogue_topic_add(dialogue_topic_list *t, conversation_topic *topic, int kind);
bool rs_dialogue_item_visible(dialogue_topic_list *t, int item);
int  rs_dialogue_item_y(dialogue_topic_list *t, int item);
void rs_dialogue_topic_reset(dialogue_topic_list *t);
void rs_dialogue_topic_draw(dialogue_topic_list *t);
void rs_dialogue_topic_box_reset();
int  rs_dialogue_topic_box_add_kind3(conversation_topic *topic);
void rs_dialogue_screen_open(const char *name);
void rs_dialogue_screen_close();
void rs_dialogue_show_line(const char *text, int kind, conversation_slot *talker);
void rs_dialogue_load_bitmaps();
void rs_dialogue_init(const char *name);
void rs_dialogue_leave();
int  rs_dialogue_frame(int key);
void rs_dialogue_draw();
bool rs_dialogue_mouse_in_panel(int x, int y);
void rs_dialogue_speaker_init(conversation_speaker *t, const char *name);
conversation_topic *rs_dialogue_find_topic(conversation_speaker *t, const char *name);
void rs_dialogue_refresh_topic_flags(conversation_speaker *t);
void rs_dialogue_topic_init(conversation_topic *t, const char *name, const char *text);
void rs_dialogue_add_topic(conversation_speaker *t, conversation_topic *topic);
void rs_dialogue_add_line(conversation_topic *t, conversation_line *line);
void rs_dialogue_push_add_topic(conversation_topic *t, void *r);
void rs_dialogue_push_remove_topic(conversation_topic *t, void *r);
void rs_dialogue_push_add_initial_topic(conversation_topic *t, void *r);
void rs_dialogue_push_remove_initial_topic(conversation_topic *t, void *r);
void rs_dialogue_push_hide_topic(conversation_topic *t, void *r);
void rs_dialogue_push_unhide_topic(conversation_topic *t, void *r);
void rs_dialogue_push_hide_quest(conversation_topic *t, void *r);
void rs_dialogue_push_unhide_quest(conversation_topic *t, void *r);
void rs_dialogue_push_set_important(conversation_topic *t, void *r);
void rs_dialogue_push_clear_important(conversation_topic *t, void *r);
void rs_dialogue_push_set_hail_topic(conversation_topic *t, void *r);
int  rs_dialogue_parse_cflags(conversation *t, TextFile *tf);
bool rs_dialogue_accept_line_kind(TextFile *tf, int *kind);
bool rs_dialogue_accept_ref_kind(TextFile *tf, int *kind, bool *no_arg);
void rs_dialogue_action_init(dialogue_action *t, const char *name, int kind, int value, int species);
void rs_dialogue_line_rec_init(conversation_line *t, const char *text, int kind, const char *who);
void rs_dialogue_append_action(conversation_line *t, dialogue_action *a);
}

#endif
