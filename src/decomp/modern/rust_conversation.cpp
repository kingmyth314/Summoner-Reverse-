// The Rust port, round 5 (docs/future/rust-port.md, src/rust/notes/conversation.md, 2026-12-15): the glue of the module
// conversation (game/conversation.cpp and game/conversationctl.cpp) for tools/link-build.mjs --rust / --rust-check.
// Empty without RUST_CONVERSATION. Not original code.
//
// --rust (RUST_CONVERSATION): each of the units' 51 ported public names (26 conversation members, 20
// conversation_controller members, conversation_slot::reset, 4 free functions) forwards to the Rust export
// rs_conversation_<name> (src/rust/pathfinding/src/conversation.rs); the C++ bodies, renamed cpp_<name> in the units
// (the members to the window classes of engine/rust/conversation_rust.h), are linked but not called. The Rust's call
// counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1), with one event counter (side.y reads).
//
// --rust-check (RUST_CONVERSATION_CHECK as well):
//   - the 28 compared functions run both sides, the Rust first, and compare the result and every byte the function
//     can write: conversation_db (with its pool's record block), conversation_active, the topic box and
//     dialogue_selected_topic, plus the object called (a slot, a camera pose). Their callees outside the units only
//     read (the savegame's bit reads, the speaker and topic records' finders, the pool, the vector and matrix
//     helpers, the timers, the AI goal search) or write only into the snapshot (the pool, the topic box). Only the
//     outermost entry compares (the depth guard); the C++ bodies' calls of the public names then run the C++ alone.
//   - the 23 trace-only functions run the C++ only. Each changes the world through code a snapshot cannot hold: the
//     quest journal (apply_topic_effects and its callers set_topic, select_greeting, choose_topic), the level's
//     dialogue table parser and the savegame (load, save_state, save_topics, load_for_level), the pool's blocks
//     (alloc_storage, free), the interface screens and the text box (open_dialogue, select_topic, end, end_cleanup,
//     request_end), the conversation actions (select_topic), the camera's state stack and the view
//     (camera_update), the characters' moves, goals, positions and status effects (update_talk_anims, frame,
//     camera_begin, conversation_begin), script objects, the shop, the console. Their test is the frame-by-frame
//     state trace of the --rust build against the plain build (docs/future/repeatable-runs.md) and the module's
//     difftest (tools/rust-conversation-difftest.mjs).
#if defined(RUST_CONVERSATION) && !defined(RUST_CONVERSATION_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/conversation.rs has the callbacks

#include <windows.h>
#include <stdio.h>
#include <string.h>
#include <math.h>
#include "vsdk/os/debug.h"
#include "vsdk/os/console.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/localize/localize.h"
#include "vsdk/gr/gr.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "engine/objects/living_entity.h"
#include "engine/camera/camera.h"
#include "engine/ai/pathfinding.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_buysell.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "engine/rust/conversation_rust.h"
// The compared functions snapshot the conversation pool's record block (128 KB) with the two objects.
#define RG_SNAP_BYTES 0x24000
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"


enum {
    F_ALLOC_STORAGE, F_CLEAR, F_FREE, F_ADD_SPEAKER, F_ALLOC_SPEAKER, F_ALLOC_TOPIC, F_SET_SPEAKER, F_CLEAR_SPEAKER,
    F_SET_TOPIC, F_SELECT_GREETING, F_APPLY_TOPIC_EFFECTS, F_HAS_SPEAKER, F_HAS_SPEAKER_HASH, F_FIRST_TOPIC,
    F_NEXT_TOPIC, F_ADD_NAME, F_FIND_NAME, F_SET_TOPIC_AVAILABLE, F_FIND_SPEAKER, F_LOAD, F_SAVE_STATE, F_SAVE_TOPICS,
    F_RESTORE_STATE, F_BUILD_TOPIC_LIST, F_REMOVE_TOPIC_ENTRY, F_FAREWELL,
    F_ADD_TALKER, F_TOPIC_TALKER, F_LINE_TALKER, F_UPDATE_TALK_ANIMS, F_SLOT_RESET, F_OPEN_DIALOGUE, F_CAMERA_CAPTURE,
    F_CAMERA_COMPUTE_SHOT, F_CAMERA_BLEND, F_CAMERA_UPDATE, F_FRAME, F_HAS_AI_GOAL_10, F_CAMERA_BEGIN, F_END_CLEANUP,
    F_CHOOSE_TOPIC, F_REQUEST_END, F_RESET_STATE, F_IS_IDLE, F_END, F_SELECT_TOPIC, F_LOAD_FOR_LEVEL, F_BEGIN,
    F_CMD_AVAILABLE, F_CMD_UNAVAILABLE, F_CMD_DCAMERA, F_COUNT
};
static_assert(F_COUNT == RS_CV_COUNT, "rust_conversation: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "conversation::alloc_storage", "conversation::clear", "conversation::free", "conversation::add_speaker",
    "conversation::alloc_speaker", "conversation::alloc_topic", "conversation::set_speaker",
    "conversation::clear_speaker", "conversation::set_topic", "conversation::select_greeting",
    "conversation::apply_topic_effects", "conversation::has_speaker", "conversation::has_speaker_hash",
    "conversation::first_topic", "conversation::next_topic", "conversation::add_name", "conversation::find_name",
    "conversation::set_topic_available", "conversation::find_speaker", "conversation::load", "conversation::save_state",
    "conversation::save_topics", "conversation::restore_state", "conversation::build_topic_list",
    "conversation::remove_topic_entry", "conversation::farewell",
    "conversation_controller::add_talker", "conversation_controller::topic_talker", "conversation_controller::line_talker",
    "conversation_controller::update_talk_anims", "conversation_slot::reset", "conversation_controller::open_dialogue",
    "conversation_controller::camera_capture", "conversation_controller::camera_compute_shot",
    "conversation_controller::camera_blend", "conversation_controller::camera_update", "conversation_controller::frame",
    "character_has_ai_goal_10", "conversation_controller::camera_begin", "conversation_controller::end_cleanup",
    "conversation_controller::choose_topic", "conversation_controller::request_end", "conversation_controller::reset_state",
    "conversation_controller::is_idle", "conversation_controller::end", "conversation_controller::select_topic",
    "conversation_controller::load_for_level", "conversation_begin", "cmd_dialogue_make_topic_available",
    "cmd_dialogue_make_topic_unavailable", "cmd_dcamera",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 1, 0, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 1,
    1, 1, 1, 0, 1, 0, 1, 1, 1, 0, 0, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0,
};

// ---- The shims (the Rust's calls out of the units) ----------------------------------------------------------------
extern "C" {
// conversation.cpp
#ifndef RUST_CONVERSATION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_conversation_cb_pool_init_blocks(NoRlsAllocPool *p, int size, bool grow) { return p->InitBlocks(size, grow); }
#endif
void rs_conversation_cb_storage_error()
{
    DebugError("D:\\projects\\Summoner\\pccode\\levelscripts\\conversation.cpp", 305,
               "Unable to allocate space for conversation storage");
}
#ifndef RUST_CONVERSATION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_conversation_cb_empty_function() { empty_function(); }
void rs_conversation_cb_pool_reset(NoRlsAllocPool *p) { p->Reset(); }
void rs_conversation_cb_pool_release(NoRlsAllocPool *p) { p->Release(); }
void *rs_conversation_cb_pool_alloc(NoRlsAllocPool *p, int size) { return p->Alloc(size); }
void rs_conversation_cb_speaker_init(conversation_speaker *s, const char *name) { s->init(name); }
void rs_conversation_cb_topic_init(conversation_topic *t, const char *name, const char *text) { t->init(name, text); }
void rs_conversation_cb_refresh_topic_flags(conversation_speaker *s) { s->refresh_topic_flags(); }
conversation_topic *rs_conversation_cb_find_topic(conversation_speaker *s, const char *name) { return s->find_topic(name); }
void rs_conversation_cb_quest_journal_set_entry(int quest, int value) { quest_journal_set_entry(quest, value); }
unsigned int rs_conversation_cb_name_hash_nocase(const char *s) { return name_hash_nocase(s); }
int rs_conversation_cb_parse_table(conversation *db, const char *script) { return db->parse_table(script); }
int rs_conversation_cb_level_script_find(const char *name) { return level_script_find(name); }
int rs_conversation_cb_level_script_find_index(int level, const char *name) { return level_script_find_index(level, name); }
bool rs_conversation_cb_sg_has_data(int level, int slot) { return savegame_state.has_conversation_data(level, slot); }
void rs_conversation_cb_sg_init_slot(int level, int slot, conversation_speaker *s) { savegame_state.init_conversation_slot(level, slot, s); }
#endif
void rs_conversation_cb_sg_set_speaker_bit(int level, int slot, const char *s, int kind, bool v, bool p)
{
    savegame_state.set_speaker_bit(level, slot, s, kind, v, p);
}
void rs_conversation_cb_sg_set_topic_bit(int level, int slot, const char *s, const char *t, int kind, bool v, bool p)
{
    savegame_state.set_topic_bit(level, slot, s, t, kind, v, p);
}
int rs_conversation_cb_sg_get_speaker_bit(int level, int slot, const char *s, int kind)
{
    return savegame_state.get_speaker_bit(level, slot, s, kind);
}
int rs_conversation_cb_sg_get_topic_bit(int level, int slot, const char *s, const char *t, int kind)
{
    return savegame_state.get_topic_bit(level, slot, s, t, kind);
}
const char *rs_conversation_cb_xstr(int id) { return localize_strings[id]; }
#ifndef RUST_CONVERSATION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *rs_conversation_cb_stristr(const char *s, const char *word) { return stristr(s, word); }
int rs_conversation_cb_topic_box_add_kind3(conversation_topic *t) { return dialogue_topic_box_add_kind3(t); }
#endif
// conversationctl.cpp
#ifndef RUST_CONVERSATION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_conversation_cb_move_finished(Character *c, int move) { return c->move_finished(move); }
int rs_conversation_cb_pick_talk_move(Character *c) { return c->pick_talk_move(); }
int rs_conversation_cb_play_move(Character *c, int move, float speed, bool keep, bool clear, bool held)
{
    return c->play_move(move, speed, keep, clear, held);
}
int rs_conversation_cb_last_visible_line() { return dialogue_text_box.last_visible_line(); }
int rs_conversation_cb_first_visible_line() { return dialogue_text_box.first_visible_line(); }
void rs_conversation_cb_get_display_name(Character *c, char *buf) { c->get_display_name(buf); }
void rs_conversation_cb_dialogue_screen_open(const char *name) { dialogue_screen_open(name); }
void rs_conversation_cb_dialogue_screen_close() { dialogue_screen_close(); }
#endif
const vector3 *rs_conversation_cb_camera_eye_pos() { return &game_camera.get_pos(); }
const matrix *rs_conversation_cb_camera_eye_orient() { return &game_camera.get_orient(); }
#ifndef RUST_CONVERSATION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_conversation_cb_camera_push_state() { game_camera.push_state(); }
void rs_conversation_cb_camera_pop_state() { game_camera.pop_state(); }
void rs_conversation_cb_camera_resume_follow() { game_camera.resume_follow(); }
void rs_conversation_cb_camera_set_follow_flags(bool a, bool b) { game_camera.set_follow_flags(a, b); }
#endif
vector3 *rs_conversation_cb_view_pos() { return &camera_view_pos; }
void rs_conversation_cb_view_orient_set_from_forward(const vector3 *dir) { camera_view_orient.set_from_forward(*dir); }
#ifndef RUST_CONVERSATION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_conversation_cb_timer_set_timeout(GameTimer *t, int ms) { t->SetTimeout(ms); }
bool rs_conversation_cb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
int rs_conversation_cb_timer_remaining(GameTimer *t) { return t->GetRemainingTime(); }
float rs_conversation_cb_size_height(Character *c) { return c->size_height(); }
float rs_conversation_cb_size_radius(Character *c) { return c->size_radius(); }
void rs_conversation_cb_normalize_safe(vector3 *v) { v->normalize_safe(); }
float rs_conversation_cb_vector2_len(const vector2 *v) { return v->len(); }
float rs_conversation_cb_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
void rs_conversation_cb_matrix_set_from_forward(matrix *m, const vector3 *dir) { m->set_from_forward(*dir); }
void rs_conversation_cb_matrix_get_axis_angle(matrix *m, vector3 *axis, float *angle) { m->get_axis_angle(axis, angle); }
void rs_conversation_cb_matrix_set_from_axis_angle(matrix *m, const vector3 *axis, float angle) { m->set_from_axis_angle(*axis, angle); }
float rs_conversation_cb_distance_between_edges(Character *c, Character *other) { return c->distance_between_edges(other, false, -1); }
int rs_conversation_cb_is_moving(Character *c) { return c->is_moving(); }
float rs_conversation_cb_stopping_distance(Character *c) { return c->stopping_distance(NULL); }
bool rs_conversation_cb_clip_move_to_navmesh(Character *c, vector3 *move) { return c->clip_move_to_navmesh(move); }
#endif
void rs_conversation_cb_walk_to_point(Character *c, const vector3 *p, int priority) { c->walk_to_point(*p, priority); }
#ifndef RUST_CONVERSATION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_conversation_cb_ai_is_combat_e_or_sneak_attack(Character *c) { return c->ai.is_combat_e_or_sneak_attack(); }
void rs_conversation_cb_ai_goals_clear(Character *c) { c->ai.goals_clear(); }
void rs_conversation_cb_ai_go_idle(Character *c) { c->ai.go_idle(); }
bool rs_conversation_cb_ai_is_traveling_sub0(Character *c) { return c->ai.is_traveling_sub0(); }
#endif
int rs_conversation_cb_ai_goal_find(Character *c, int mask, int type) { return c->ai.goal_find(mask, type, 0, 0, -1, 0, 0, 0x6c); }
#ifndef RUST_CONVERSATION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_conversation_cb_ai_add_goal9(Character *c, vector3 *p, int layer, int priority, bool a) { c->ai_add_goal9(p, layer, priority, a); }
void rs_conversation_cb_combat_mode_set(bool on) { combat_mode_set(on); }
bool rs_conversation_cb_pf_find_nearest_navigable_point(vector3 *p, int size, int layer) { return pf_find_nearest_navigable_point(p, size, layer); }
#endif
ai_path *rs_conversation_cb_ai_path_find(vector3 *from, int from_layer, vector3 *to, int to_layer, int size)
{
    return ai_path_find(from, from_layer, to, to_layer, size, 0);
}
#ifndef RUST_CONVERSATION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_conversation_cb_ai_path_free(ai_path *p) { ai_path_free(p); }
#endif
int rs_conversation_cb_pf_trace_edge_crossings(const vector3 *p, int layer, const vector3 *dest) { return pf_trace_edge_crossings(p, layer, *dest); }
#ifndef RUST_CONVERSATION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_conversation_cb_has_status(Character *c, int status) { return c->has_status(status); }
#endif
void rs_conversation_cb_status_effect_update_fx(int handle, int status) { status_effect_update_fx(handle, status); }
#ifndef RUST_CONVERSATION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_conversation_cb_status_effect_cure(Character *c, int status, bool force, bool restore) { c->status_effect_cure(status, force, restore); }
void rs_conversation_cb_script_object_suspend(int i) { script_object_suspend(i); }
void rs_conversation_cb_script_object_resume_index(int i) { script_object_resume_index(i); }
char *rs_conversation_cb_get_name(Character *c) { return c->get_name(); }
#endif
bool rs_conversation_cb_level_shopkeeper_find(const char *name) { return level_shopkeeper_find(name) != NULL; }
#ifndef RUST_CONVERSATION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_conversation_cb_shop_set_shopkeeper_from_char(Character *c) { shop_set_shopkeeper_from_char(c); }
void rs_conversation_cb_interface_set_screen(int screen) { interface_set_screen(screen, NULL); }
void rs_conversation_cb_topic_box_reset() { dialogue_topic_box_reset(); }
void rs_conversation_cb_show_line(const char *text, int kind, conversation_slot *talker) { dialogue_show_line(text, kind, talker); }
void rs_conversation_cb_execute_action(dialogue_action *a) { conversation_execute_action(a); }
int rs_conversation_cb_font_height() { return gr_get_font_height(-1); }
#endif
const char *rs_conversation_cb_level_script_name() { return level_script_name; }
#ifndef RUST_CONVERSATION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_conversation_cb_process_command(int type) { process_command(type); }
void rs_conversation_cb_print_to_console(const char *msg) { print_to_console(msg, 0); }
#endif
}

// ---- The module, the report -------------------------------------------------------------------------------------------
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "conversation", F_COUNT, fn_names, rs_conversation_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_CONVERSATION_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report(const char *when)
{
    char extra[128];
    snprintf(extra, sizeof extra, "; events: side.y reads (0 under the define) %llu", rs_conversation_counters[RS_CV_COUNT]);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_conversation_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust conversation: %s", check ? "check mode (--rust-check): 28 compared, 23 trace-only" : "--rust");
    if (r == 2)
        report("5 s");
}
void rust_conversation_level_loaded() {}

#define DB_THIS RG_CPP_REF(conversation_cv_cpp, this)
#define CTL_THIS RG_CPP_REF(conversation_controller_cv_cpp, this)

#ifndef RUST_CONVERSATION_CHECK
// ---- --rust: the public names forward to the Rust ----------------------------------------------------------------------
int conversation::alloc_storage() { return rs_conversation_alloc_storage(this); }
void conversation::clear() { rs_conversation_clear(this); }
void conversation::free() { rs_conversation_free(this); }
void conversation::add_speaker(conversation_speaker *s) { rs_conversation_add_speaker(this, s); }
conversation_speaker *conversation::alloc_speaker(const char *name) { return rs_conversation_alloc_speaker(this, name); }
conversation_topic *conversation::alloc_topic(const char *name, const char *text, bool listed)
{
    return rs_conversation_alloc_topic(this, name, text, listed);
}
int conversation::set_speaker(const char *name) { return rs_conversation_set_speaker(this, name); }
void conversation::clear_speaker() { rs_conversation_clear_speaker(this); }
void conversation::set_topic(conversation_topic *t) { rs_conversation_set_topic(this, t); }
conversation_topic *conversation::select_greeting() { return rs_conversation_select_greeting(this); }
void conversation::apply_topic_effects() { rs_conversation_apply_topic_effects(this); }
bool conversation::has_speaker(const char *name) { return rs_conversation_has_speaker(this, name); }
bool conversation::has_speaker_hash(unsigned int hash) { return rs_conversation_has_speaker_hash(this, hash); }
conversation_topic *conversation::first_topic() { return rs_conversation_first_topic(this); }
conversation_topic *conversation::next_topic(conversation_topic *t) { return rs_conversation_next_topic(this, t); }
int conversation::add_name(char *name) { return rs_conversation_add_name(this, name); }
int conversation::find_name(const char *name) { return rs_conversation_find_name(this, name); }
int conversation::set_topic_available(const char *speaker_name, const char *topic_name, bool available)
{
    return rs_conversation_set_topic_available(this, speaker_name, topic_name, available);
}
conversation_speaker *conversation::find_speaker(const char *name) { return rs_conversation_find_speaker(this, name); }
int conversation::load(const char *level_name, const char *script_name) { return rs_conversation_load(this, level_name, script_name); }
void conversation::save_state() { rs_conversation_save_state(this); }
void conversation::save_topics() { rs_conversation_save_topics(this); }
void conversation::restore_state() { rs_conversation_restore_state(this); }
void conversation::build_topic_list() { rs_conversation_build_topic_list(this); }
void conversation::remove_topic_entry(conversation_topic *t) { rs_conversation_remove_topic_entry(this, t); }
void conversation::farewell() { rs_conversation_farewell(this); }
conversation_slot *conversation_controller::add_talker(Character *c, int kind) { return rs_conversation_add_talker(this, c, kind); }
conversation_slot *conversation_controller::topic_talker(conversation_topic *t) { return rs_conversation_topic_talker(this, t); }
conversation_slot *conversation_controller::line_talker(conversation_line *l) { return rs_conversation_line_talker(this, l); }
void conversation_controller::update_talk_anims() { rs_conversation_update_talk_anims(this); }
void conversation_slot::reset() { rs_conversation_slot_reset(this); }
void conversation_controller::open_dialogue() { rs_conversation_open_dialogue(this); }
void conversation_controller::camera_capture() { rs_conversation_camera_capture(this); }
void conversation_controller::camera_compute_shot() { rs_conversation_camera_compute_shot(this); }
void conversation_controller::camera_blend(dialog_camera_pose *out, dialog_camera_pose *a, dialog_camera_pose *b, float t)
{
    rs_conversation_camera_blend(this, out, a, b, t);
}
int conversation_controller::camera_update() { return rs_conversation_camera_update(this); }
int conversation_controller::frame() { return rs_conversation_frame(this); }
bool character_has_ai_goal_10(Character *c) { return rs_conversation_character_has_ai_goal_10(c); }
int conversation_controller::camera_begin(const char *name, Character *c) { return rs_conversation_camera_begin(this, name, c); }
void conversation_controller::end_cleanup(bool open_shop) { rs_conversation_end_cleanup(this, open_shop); }
void conversation_controller::choose_topic(conversation_topic *t) { rs_conversation_choose_topic(this, t); }
void conversation_controller::request_end() { rs_conversation_request_end(this); }
void conversation_controller::reset_state() { rs_conversation_reset_state(this); }
bool conversation_controller::is_idle() { return rs_conversation_is_idle(this); }
void conversation_controller::end() { rs_conversation_end(this); }
void conversation_controller::select_topic(conversation_topic *t) { rs_conversation_select_topic(this, t); }
int conversation_controller::load_for_level(const char *level_name, const char *script_name)
{
    return rs_conversation_load_for_level(this, level_name, script_name);
}
int conversation_begin(const char *name, Character *speaker) { return rs_conversation_begin(name, speaker); }
void cmd_dialogue_make_topic_available() { rs_conversation_cmd_dialogue_make_topic_available(); }
void cmd_dialogue_make_topic_unavailable() { rs_conversation_cmd_dialogue_make_topic_unavailable(); }
void cmd_dcamera() { rs_conversation_cmd_dcamera(); }

#else
// ---- --rust-check -----------------------------------------------------------------------------------------------------
static rg_snapshot snap;

// The state a compared function can write, by parts (S_*): conversation_db, its pool's record block,
// conversation_active, the topic box with the selected topic; and one more range (the object called, when it is not
// inside one of the two objects). is_idle (about 575,000 calls in a 4,800-frame walk, the round-5 survey) takes only
// the controller's state.
enum { S_DB = 1, S_POOL = 2, S_ACTIVE = 4, S_BOX = 8 };
static void snap_world(int parts, void *p, size_t n)
{
    rg_snap_clear(&snap);
    if (parts & S_DB)
        RG_SNAP_VAR(&snap, conversation_db);
    if (parts & S_ACTIVE)
        RG_SNAP_VAR(&snap, conversation_active);
    if (parts & S_BOX) {
        RG_SNAP_VAR(&snap, dialogue_topic_box);
        RG_SNAP_VAR(&snap, dialogue_selected_topic);
    }
    if ((parts & S_POOL) && conversation_db.pool.start)
        rg_snap_add(&snap, "conversation pool", conversation_db.pool.start, conversation_db.pool.block_size);
    if (p && (!(parts & S_DB) || p < (void *)&conversation_db || p >= (void *)(&conversation_db + 1))
        && (!(parts & S_ACTIVE) || p < (void *)&conversation_active || p >= (void *)(&conversation_active + 1)))
        rg_snap_add(&snap, "object", p, n);
    rg_snap_save(&snap);
}
static void snap_end(rg_check *k)
{
    rg_snap_compare(&snap, k, true);
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

// A compared call: the Rust first (expression RS, result into r), then the C++ (CPP, into v), the results and the
// snapshot compared, the C++'s result returned.
#define CMP_RET(F, T, PARTS, P, N, RS, CPP, CK)                                                                          \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP);                                                                                         \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        snap_world(PARTS, P, N);                                                                                        \
        T r = RS;                                                                                                      \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        T v = CPP;                                                                                                     \
        CK(&k, "result", r, v);                                                                                        \
        snap_end(&k);                                                                                                  \
        return v;                                                                                                      \
    } while (0)
#define CMP_VOID(F, PARTS, P, N, RS, CPP)                                                                               \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP);                                                                                         \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        snap_world(PARTS, P, N);                                                                                        \
        RS;                                                                                                            \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        CPP;                                                                                                           \
        snap_end(&k);                                                                                                  \
    } while (0)
#define CK_I(k, w, a, b) rg_ck_i(k, w, (long long)(a), (long long)(b))
#define CK_P(k, w, a, b) rg_ck_p(k, w, (const void *)(a), (const void *)(b))

// Trace-only: the C++ alone.
int conversation::alloc_storage() { RG_TRACE_ONLY(&M, F_ALLOC_STORAGE, DB_THIS->cpp_alloc_storage()); }
void conversation::free() { RG_TRACE_ONLY(&M, F_FREE, DB_THIS->cpp_free()); }
void conversation::set_topic(conversation_topic *t) { RG_TRACE_ONLY(&M, F_SET_TOPIC, DB_THIS->cpp_set_topic(t)); }
conversation_topic *conversation::select_greeting() { RG_TRACE_ONLY(&M, F_SELECT_GREETING, DB_THIS->cpp_select_greeting()); }
void conversation::apply_topic_effects() { RG_TRACE_ONLY(&M, F_APPLY_TOPIC_EFFECTS, DB_THIS->cpp_apply_topic_effects()); }
int conversation::load(const char *level_name, const char *script_name)
{
    RG_TRACE_ONLY(&M, F_LOAD, DB_THIS->cpp_load(level_name, script_name));
}
void conversation::save_state() { RG_TRACE_ONLY(&M, F_SAVE_STATE, DB_THIS->cpp_save_state()); }
void conversation::save_topics() { RG_TRACE_ONLY(&M, F_SAVE_TOPICS, DB_THIS->cpp_save_topics()); }
void conversation_controller::update_talk_anims() { RG_TRACE_ONLY(&M, F_UPDATE_TALK_ANIMS, CTL_THIS->cpp_update_talk_anims()); }
void conversation_controller::open_dialogue() { RG_TRACE_ONLY(&M, F_OPEN_DIALOGUE, CTL_THIS->cpp_open_dialogue()); }
int conversation_controller::camera_update() { RG_TRACE_ONLY(&M, F_CAMERA_UPDATE, CTL_THIS->cpp_camera_update()); }
int conversation_controller::frame() { RG_TRACE_ONLY(&M, F_FRAME, CTL_THIS->cpp_frame()); }
int conversation_controller::camera_begin(const char *name, Character *c) { RG_TRACE_ONLY(&M, F_CAMERA_BEGIN, CTL_THIS->cpp_camera_begin(name, c)); }
void conversation_controller::end_cleanup(bool open_shop) { RG_TRACE_ONLY(&M, F_END_CLEANUP, CTL_THIS->cpp_end_cleanup(open_shop)); }
void conversation_controller::choose_topic(conversation_topic *t) { RG_TRACE_ONLY(&M, F_CHOOSE_TOPIC, CTL_THIS->cpp_choose_topic(t)); }
void conversation_controller::request_end() { RG_TRACE_ONLY(&M, F_REQUEST_END, CTL_THIS->cpp_request_end()); }
void conversation_controller::end() { RG_TRACE_ONLY(&M, F_END, CTL_THIS->cpp_end()); }
void conversation_controller::select_topic(conversation_topic *t) { RG_TRACE_ONLY(&M, F_SELECT_TOPIC, CTL_THIS->cpp_select_topic(t)); }
int conversation_controller::load_for_level(const char *level_name, const char *script_name)
{
    RG_TRACE_ONLY(&M, F_LOAD_FOR_LEVEL, CTL_THIS->cpp_load_for_level(level_name, script_name));
}
int conversation_begin(const char *name, Character *speaker) { RG_TRACE_ONLY(&M, F_BEGIN, cpp_conversation_begin(name, speaker)); }
void cmd_dialogue_make_topic_available() { RG_TRACE_ONLY(&M, F_CMD_AVAILABLE, cpp_cmd_dialogue_make_topic_available()); }
void cmd_dialogue_make_topic_unavailable() { RG_TRACE_ONLY(&M, F_CMD_UNAVAILABLE, cpp_cmd_dialogue_make_topic_unavailable()); }
void cmd_dcamera() { RG_TRACE_ONLY(&M, F_CMD_DCAMERA, cpp_cmd_dcamera()); }

// Compared: the Rust first, then the C++ (its state and result stay).
void conversation::clear() { CMP_VOID(F_CLEAR, S_DB, NULL, 0, rs_conversation_clear(this), DB_THIS->cpp_clear()); }
void conversation::add_speaker(conversation_speaker *s)
{
    CMP_VOID(F_ADD_SPEAKER, S_DB | S_POOL, s, sizeof *s, rs_conversation_add_speaker(this, s), DB_THIS->cpp_add_speaker(s));
}
conversation_speaker *conversation::alloc_speaker(const char *name)
{
    CMP_RET(F_ALLOC_SPEAKER, conversation_speaker *, S_DB | S_POOL, NULL, 0, rs_conversation_alloc_speaker(this, name),
            DB_THIS->cpp_alloc_speaker(name), CK_P);
}
conversation_topic *conversation::alloc_topic(const char *name, const char *text, bool listed)
{
    CMP_RET(F_ALLOC_TOPIC, conversation_topic *, S_DB | S_POOL, NULL, 0, rs_conversation_alloc_topic(this, name, text, listed),
            DB_THIS->cpp_alloc_topic(name, text, listed), CK_P);
}
int conversation::set_speaker(const char *name)
{
    CMP_RET(F_SET_SPEAKER, int, S_DB | S_POOL, NULL, 0, rs_conversation_set_speaker(this, name), DB_THIS->cpp_set_speaker(name), CK_I);
}
void conversation::clear_speaker() { CMP_VOID(F_CLEAR_SPEAKER, S_DB, NULL, 0, rs_conversation_clear_speaker(this), DB_THIS->cpp_clear_speaker()); }
bool conversation::has_speaker(const char *name)
{
    CMP_RET(F_HAS_SPEAKER, bool, S_DB, NULL, 0, rs_conversation_has_speaker(this, name), DB_THIS->cpp_has_speaker(name), CK_I);
}
bool conversation::has_speaker_hash(unsigned int hash)
{
    CMP_RET(F_HAS_SPEAKER_HASH, bool, S_DB, NULL, 0, rs_conversation_has_speaker_hash(this, hash),
            DB_THIS->cpp_has_speaker_hash(hash), CK_I);
}
conversation_topic *conversation::first_topic()
{
    CMP_RET(F_FIRST_TOPIC, conversation_topic *, S_DB, NULL, 0, rs_conversation_first_topic(this), DB_THIS->cpp_first_topic(), CK_P);
}
conversation_topic *conversation::next_topic(conversation_topic *t)
{
    CMP_RET(F_NEXT_TOPIC, conversation_topic *, S_DB, NULL, 0, rs_conversation_next_topic(this, t), DB_THIS->cpp_next_topic(t), CK_P);
}
int conversation::add_name(char *name)
{
    CMP_RET(F_ADD_NAME, int, S_DB, NULL, 0, rs_conversation_add_name(this, name), DB_THIS->cpp_add_name(name), CK_I);
}
int conversation::find_name(const char *name)
{
    CMP_RET(F_FIND_NAME, int, S_DB, NULL, 0, rs_conversation_find_name(this, name), DB_THIS->cpp_find_name(name), CK_I);
}
int conversation::set_topic_available(const char *speaker_name, const char *topic_name, bool available)
{
    CMP_RET(F_SET_TOPIC_AVAILABLE, int, S_DB | S_POOL, NULL, 0, rs_conversation_set_topic_available(this, speaker_name, topic_name, available),
            DB_THIS->cpp_set_topic_available(speaker_name, topic_name, available), CK_I);
}
conversation_speaker *conversation::find_speaker(const char *name)
{
    CMP_RET(F_FIND_SPEAKER, conversation_speaker *, S_DB, NULL, 0, rs_conversation_find_speaker(this, name),
            DB_THIS->cpp_find_speaker(name), CK_P);
}
void conversation::restore_state()
{
    CMP_VOID(F_RESTORE_STATE, S_DB | S_POOL, NULL, 0, rs_conversation_restore_state(this), DB_THIS->cpp_restore_state());
}
void conversation::build_topic_list()
{
    CMP_VOID(F_BUILD_TOPIC_LIST, S_DB | S_POOL, NULL, 0, rs_conversation_build_topic_list(this), DB_THIS->cpp_build_topic_list());
}
void conversation::remove_topic_entry(conversation_topic *t)
{
    CMP_VOID(F_REMOVE_TOPIC_ENTRY, S_DB, NULL, 0, rs_conversation_remove_topic_entry(this, t), DB_THIS->cpp_remove_topic_entry(t));
}
void conversation::farewell() { CMP_VOID(F_FAREWELL, S_DB | S_BOX, NULL, 0, rs_conversation_farewell(this), DB_THIS->cpp_farewell()); }
conversation_slot *conversation_controller::add_talker(Character *c, int kind)
{
    CMP_RET(F_ADD_TALKER, conversation_slot *, S_ACTIVE, this, sizeof *this, rs_conversation_add_talker(this, c, kind),
            CTL_THIS->cpp_add_talker(c, kind), CK_P);
}
conversation_slot *conversation_controller::topic_talker(conversation_topic *t)
{
    CMP_RET(F_TOPIC_TALKER, conversation_slot *, S_ACTIVE, this, sizeof *this, rs_conversation_topic_talker(this, t),
            CTL_THIS->cpp_topic_talker(t), CK_P);
}
conversation_slot *conversation_controller::line_talker(conversation_line *l)
{
    CMP_RET(F_LINE_TALKER, conversation_slot *, S_ACTIVE, this, sizeof *this, rs_conversation_line_talker(this, l),
            CTL_THIS->cpp_line_talker(l), CK_P);
}
void conversation_slot::reset()
{
    CMP_VOID(F_SLOT_RESET, S_ACTIVE, this, sizeof *this, rs_conversation_slot_reset(this),
             RG_CPP_REF(conversation_slot_cv_cpp, this)->cpp_reset());
}
void conversation_controller::camera_capture()
{
    CMP_VOID(F_CAMERA_CAPTURE, S_ACTIVE, this, sizeof *this, rs_conversation_camera_capture(this), CTL_THIS->cpp_camera_capture());
}
void conversation_controller::camera_compute_shot()
{
    CMP_VOID(F_CAMERA_COMPUTE_SHOT, S_ACTIVE, this, sizeof *this, rs_conversation_camera_compute_shot(this),
             CTL_THIS->cpp_camera_compute_shot());
}
void conversation_controller::camera_blend(dialog_camera_pose *out, dialog_camera_pose *a, dialog_camera_pose *b, float t)
{
    CMP_VOID(F_CAMERA_BLEND, S_ACTIVE, out, sizeof *out, rs_conversation_camera_blend(this, out, a, b, t),
             CTL_THIS->cpp_camera_blend(out, a, b, t));
}
bool character_has_ai_goal_10(Character *c)
{
    CMP_RET(F_HAS_AI_GOAL_10, bool, 0, NULL, 0, rs_conversation_character_has_ai_goal_10(c), cpp_character_has_ai_goal_10(c), CK_I);
}
void conversation_controller::reset_state()
{
    CMP_VOID(F_RESET_STATE, S_ACTIVE, this, sizeof *this, rs_conversation_reset_state(this), CTL_THIS->cpp_reset_state());
}
bool conversation_controller::is_idle()
{
    CMP_RET(F_IS_IDLE, bool, 0, &state, sizeof state, rs_conversation_is_idle(this), CTL_THIS->cpp_is_idle(), CK_I);
}
#endif // RUST_CONVERSATION_CHECK

#endif // RUST_CONVERSATION
