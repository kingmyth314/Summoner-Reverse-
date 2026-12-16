// engine/rust/conversation_rust.h - the Rust port, round 5 (docs/future/rust-port.md, src/rust/notes/conversation.md,
// 2026-12-15): the conversation units (game/conversation.cpp, game/conversationctl.cpp) also written in Rust
// (src/rust/pathfinding/src/conversation.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_CONVERSATION (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_CONVERSATION each of the 51 ported functions sits in a window that renames its definition to cpp_<name>;
// the members become members of the three window classes below (the shared window device, src/rust/notes/README.md):
// structs derived from the public classes with no data of their own, called by the glue as RG_CPP_REF(..., this).
// The calls inside the bodies keep the public names, which modern/rust_conversation.cpp defines. The constructors
// (conversation, conversation_controller, conversation_slot), the slot's empty destructor and the empty
// conversation_speaker::release are not renamed.
//
// The data stays C++'s; the Rust reaches it by its plain names. The records are #[repr(C)] mirrors in
// conversation.rs; Character, char_info and the dialogue boxes are read through byte offsets. The asserts below hold
// those numbers (64-bit), and conversation.rs carries the same ones.
#ifndef ENGINE_RUST_CONVERSATION_RUST_H
#define ENGINE_RUST_CONVERSATION_RUST_H

#include <stddef.h>
#include "vsdk/math/matrix.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "summoner/summoner.h"
#include "levelscripts/conversation.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(conversation) == 0x610 && offsetof(conversation, name_count) == 0x400
              && offsetof(conversation, speaker) == 0x408 && offsetof(conversation, topic) == 0x410
              && offsetof(conversation, speakers) == 0x418 && offsetof(conversation, pool) == 0x420
              && offsetof(conversation, level) == 0x450 && offsetof(conversation, slot) == 0x454
              && offsetof(conversation, journal_updated) == 0x458 && offsetof(conversation, topic_list) == 0x460
              && offsetof(conversation, free_entries) == 0x478 && offsetof(conversation, entries) == 0x490
              && sizeof(NoRlsAllocPool) == 0x30 && offsetof(NoRlsAllocPool, start) == 8
              && offsetof(NoRlsAllocPool, block_size) == 0x18,
              "conversation_rust: conversation");
static_assert(sizeof(conversation_speaker) == 0x30 && offsetof(conversation_speaker, flags) == 8
              && offsetof(conversation_speaker, move_in_time) == 0xa && offsetof(conversation_speaker, move_out_time) == 0xc
              && offsetof(conversation_speaker, name) == 0x10 && offsetof(conversation_speaker, topics) == 0x18
              && offsetof(conversation_speaker, greeting) == 0x28
              && sizeof(conversation_topic) == 0x88 && offsetof(conversation_topic, flags) == 8
              && offsetof(conversation_topic, name) == 0x10 && offsetof(conversation_topic, text) == 0x18
              && offsetof(conversation_topic, lines) == 0x20 && offsetof(conversation_topic, add_topics) == 0x30
              && offsetof(conversation_topic, hide_quests) == 0x60 && offsetof(conversation_topic, set_hail_topics) == 0x80
              && sizeof(conversation_topic_ref) == 0x18 && offsetof(conversation_topic_ref, next) == 0x10
              && sizeof(conversation_quest_ref) == 0x10 && offsetof(conversation_quest_ref, next) == 8
              && sizeof(conversation_speaker_ref) == 0x10 && offsetof(conversation_speaker_ref, next) == 8
              && sizeof(conversation_line) == 0x28 && offsetof(conversation_line, text) == 8
              && offsetof(conversation_line, kind) == 0x10 && offsetof(conversation_line, actions) == 0x20
              && sizeof(dialogue_action) == 0x20 && offsetof(dialogue_action, next) == 0x18
              && sizeof(conversation_topic_entry) == 0x18 && offsetof(conversation_topic_entry, topic) == 0x10,
              "conversation_rust: records");
static_assert(sizeof(conversation_slot) == 0x28 && offsetof(conversation_slot, character) == 0x10
              && offsetof(conversation_slot, move) == 0x18 && offsetof(conversation_slot, talking) == 0x1c
              && offsetof(conversation_slot, kind) == 0x20
              && sizeof(conversation_controller) == 0x3a8 && offsetof(conversation_controller, timer) == 8
              && offsetof(conversation_controller, state) == 0xc && offsetof(conversation_controller, cam_timer) == 0x24
              && offsetof(conversation_controller, name) == 0x30 && offsetof(conversation_controller, speaker_flags) == 0x3c
              && offsetof(conversation_controller, player_pos) == 0x44 && offsetof(conversation_controller, game) == 0x50
              && offsetof(conversation_controller, out) == 0xb0 && offsetof(conversation_controller, speaker_dir) == 0xc8
              && offsetof(conversation_controller, active) == 0xd8 && offsetof(conversation_controller, slots) == 0x128
              && sizeof(GameTimer) == 4 && sizeof(dialog_camera_pose) == 0x18,
              "conversation_rust: controller");
static_assert(offsetof(dialogue_box_base, scroll_target) == 0x14 && offsetof(dialogue_box_base, text_height) == 0x1c
              && offsetof(dialogue_box_base, lines) == 0x20 && offsetof(dialogue_box_base, first) == 0x24
              && offsetof(dialogue_box_base, count) == 0x28 && sizeof(dialogue_line) == 0x28
              && offsetof(dialogue_line, top) == 8 && offsetof(dialogue_line, height) == 0x10
              && offsetof(dialogue_line, kind) == 0x14 && offsetof(dialogue_line, _unk14) == 0x18
              && offsetof(dialogue_line, talker) == 0x20 && offsetof(dialogue_box, line) == 0x30,
              "conversation_rust: dialogue boxes");
static_assert(offsetof(Character, pos) == 0x1c && offsetof(Character, centre_offset) == 0x34
              && offsetof(Character, orient) == 0x48 && offsetof(Character, live_next) == 0x330
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai.target) == 0x3b0
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, script_object) == 0x748
              && offsetof(Character, info) == 0x788 && offsetof(Character, handle) == 0x90
              && offsetof(char_info, species) == 0x20 && offsetof(char_info, flags) == 0x300
              && offsetof(char_info, size) == 0xe4 && offsetof(SummonerOptions, dialogue_camera) == 0x10,
              "conversation_rust: Character, char_info, options");
#pragma clang diagnostic pop
#endif

// The function order of the counters (address order); the Rust's C_* constants follow it. The Rust's counter array
// has RS_CV_SLOTS slots: the functions, then one event (conversation.rs).
#define RS_CV_COUNT 51
#define RS_CV_SLOTS 52

// The C++ bodies of the members (the window device).
struct conversation_cv_cpp : conversation {
    int cpp_alloc_storage();
    void cpp_clear();
    void cpp_free();
    void cpp_add_speaker(conversation_speaker *s);
    conversation_speaker *cpp_alloc_speaker(const char *name);
    conversation_topic *cpp_alloc_topic(const char *name, const char *text, bool listed);
    int cpp_set_speaker(const char *name);
    void cpp_clear_speaker();
    void cpp_set_topic(conversation_topic *t);
    conversation_topic *cpp_select_greeting();
    void cpp_apply_topic_effects();
    bool cpp_has_speaker(const char *name);
    bool cpp_has_speaker_hash(unsigned int hash);
    conversation_topic *cpp_first_topic();
    conversation_topic *cpp_next_topic(conversation_topic *t);
    int cpp_add_name(char *name);
    int cpp_find_name(const char *name);
    int cpp_set_topic_available(const char *speaker_name, const char *topic_name, bool available);
    conversation_speaker *cpp_find_speaker(const char *name);
    int cpp_load(const char *level_name, const char *script_name);
    void cpp_save_state();
    void cpp_save_topics();
    void cpp_restore_state();
    void cpp_build_topic_list();
    void cpp_remove_topic_entry(conversation_topic *t);
    void cpp_farewell();
};
struct conversation_slot_cv_cpp : conversation_slot {
    void cpp_reset();
};
struct conversation_controller_cv_cpp : conversation_controller {
    conversation_slot *cpp_add_talker(Character *c, int kind);
    conversation_slot *cpp_topic_talker(conversation_topic *topic);
    conversation_slot *cpp_line_talker(conversation_line *line);
    void cpp_update_talk_anims();
    void cpp_open_dialogue();
    void cpp_camera_capture();
    void cpp_camera_compute_shot();
    void cpp_camera_blend(dialog_camera_pose *out, dialog_camera_pose *a, dialog_camera_pose *b, float t);
    int cpp_camera_update();
    int cpp_frame();
    int cpp_camera_begin(const char *name, Character *speaker);
    void cpp_end_cleanup(bool open_shop);
    void cpp_choose_topic(conversation_topic *topic);
    void cpp_request_end();
    void cpp_reset_state();
    bool cpp_is_idle();
    void cpp_end();
    void cpp_select_topic(conversation_topic *topic);
    int cpp_load_for_level(const char *level_name, const char *script_name);
};

// The C++ bodies of the free functions (the units under RUST_CONVERSATION).
bool cpp_character_has_ai_goal_10(Character *c);
int cpp_conversation_begin(const char *name, Character *speaker);
void cpp_cmd_dialogue_make_topic_available();
void cpp_cmd_dialogue_make_topic_unavailable();
void cpp_cmd_dcamera();

// conversationctl.cpp's walk-up result (0x254672c): a file static of the unit, given external linkage under
// RUST_CONVERSATION so that the Rust and the difftest share it (the data stays C++'s).
extern bool conversation_dest_found;

// The Rust exports (src/rust/pathfinding/src/conversation.rs).
extern "C" {
extern unsigned long long rs_conversation_counters[RS_CV_SLOTS];
int rs_conversation_alloc_storage(conversation *self);
void rs_conversation_clear(conversation *self);
void rs_conversation_free(conversation *self);
void rs_conversation_add_speaker(conversation *self, conversation_speaker *s);
conversation_speaker *rs_conversation_alloc_speaker(conversation *self, const char *name);
conversation_topic *rs_conversation_alloc_topic(conversation *self, const char *name, const char *text, bool listed);
int rs_conversation_set_speaker(conversation *self, const char *name);
void rs_conversation_clear_speaker(conversation *self);
void rs_conversation_set_topic(conversation *self, conversation_topic *t);
conversation_topic *rs_conversation_select_greeting(conversation *self);
void rs_conversation_apply_topic_effects(conversation *self);
bool rs_conversation_has_speaker(conversation *self, const char *name);
bool rs_conversation_has_speaker_hash(conversation *self, unsigned int hash);
conversation_topic *rs_conversation_first_topic(conversation *self);
conversation_topic *rs_conversation_next_topic(conversation *self, conversation_topic *t);
int rs_conversation_add_name(conversation *self, char *name);
int rs_conversation_find_name(conversation *self, const char *name);
int rs_conversation_set_topic_available(conversation *self, const char *speaker_name, const char *topic_name, bool available);
conversation_speaker *rs_conversation_find_speaker(conversation *self, const char *name);
int rs_conversation_load(conversation *self, const char *level_name, const char *script_name);
void rs_conversation_save_state(conversation *self);
void rs_conversation_save_topics(conversation *self);
void rs_conversation_restore_state(conversation *self);
void rs_conversation_build_topic_list(conversation *self);
void rs_conversation_remove_topic_entry(conversation *self, conversation_topic *t);
void rs_conversation_farewell(conversation *self);
conversation_slot *rs_conversation_add_talker(conversation_controller *self, Character *c, int kind);
conversation_slot *rs_conversation_topic_talker(conversation_controller *self, conversation_topic *topic);
conversation_slot *rs_conversation_line_talker(conversation_controller *self, conversation_line *line);
void rs_conversation_update_talk_anims(conversation_controller *self);
void rs_conversation_slot_reset(conversation_slot *self);
void rs_conversation_open_dialogue(conversation_controller *self);
void rs_conversation_camera_capture(conversation_controller *self);
void rs_conversation_camera_compute_shot(conversation_controller *self);
void rs_conversation_camera_blend(conversation_controller *self, dialog_camera_pose *out, dialog_camera_pose *a,
                                  dialog_camera_pose *b, float t);
int rs_conversation_camera_update(conversation_controller *self);
int rs_conversation_frame(conversation_controller *self);
bool rs_conversation_character_has_ai_goal_10(Character *c);
int rs_conversation_camera_begin(conversation_controller *self, const char *name, Character *speaker);
void rs_conversation_end_cleanup(conversation_controller *self, bool open_shop);
void rs_conversation_choose_topic(conversation_controller *self, conversation_topic *topic);
void rs_conversation_request_end(conversation_controller *self);
void rs_conversation_reset_state(conversation_controller *self);
bool rs_conversation_is_idle(conversation_controller *self);
void rs_conversation_end(conversation_controller *self);
void rs_conversation_select_topic(conversation_controller *self, conversation_topic *topic);
int rs_conversation_load_for_level(conversation_controller *self, const char *level_name, const char *script_name);
int rs_conversation_begin(const char *name, Character *speaker);
void rs_conversation_cmd_dialogue_make_topic_available();
void rs_conversation_cmd_dialogue_make_topic_unavailable();
void rs_conversation_cmd_dcamera();
}

#endif
