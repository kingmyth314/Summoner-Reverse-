// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module ls_wolong (the Wolong,
// Liangshan and Jade Temple level scripts: game/level_script_wolong.cpp, level_script_wolong2.cpp,
// level_script_wolong_caverns.cpp, level_script_liangshan.cpp, level_script_jadetemple.cpp) for tools/link-build.mjs
// --rust / --rust-check. Empty without RUST_LS_WOLONG. Not original code. Notes: src/rust/notes/ls_wolong.md.
//
// The public names defined here (the units' own are cpp_<name> under RUST_LS_WOLONG, include/engine/rust/
// ls_wolong_rust.h): the level_script_table hooks of the five levels (Wolong: init, frame, use, action; Wolong2,
// WolongCaverns, Liangshan: init, frame, action, use; jadetemple: init, frame, action). --rust: the Rust export. Check
// build: the C++ alone. Every function of the module is trace-only: the scripts set save flags, move NPCs, start
// conversations and cutscenes, change triggers, play sounds and effects, damage characters and change the party; none
// can run twice. Their test is the frame-by-frame comparison (StateTraceScripts) of the --rust build against the plain
// and settled builds, and out of the game the trace test (tools/rust-ls_wolong-difftest.mjs).
//
// The shims rs_ls_wolong_cb_* below are the Rust's calls out of the units, one per game function or member (the
// arguments the C++ passes are kept; constant arguments the units always pass are written here, as noted).
#if defined(RUST_LS_WOLONG) && !defined(RUST_LS_WOLONG_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/ls_wolong.rs has the callbacks

#include <stdio.h>
#include <string.h>
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/localize/localize.h"
#include "vsdk/snd/snd.h"
#include "vsdk/gr/gr.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/ai/boss_ai.h"
#include "engine/camera/camera.h"
#include "engine/effects/fx.h"
#include "engine/rendering/levelrender.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "levelscripts/script_internal.h"
#include "engine/rust/ls_wolong_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// The function-local static timer of ls_wolongcaverns_demilich_sequence, for the Rust builds (constructed to -1 at
// start; the original constructs it at its first pass, and nothing reads it before).
GameTimer rs_ls_wolong_wc_demilich_timer;

// The Rust counters' order (src/rust/pathfinding/src/ls_wolong/ffi.rs, C_*).
static const char *const fn_names[RS_LSW_FUNCTIONS] = {
    "wolong_init", "wolong_frame", "wolong_use", "wolong_action",
    "w2_fight1_won", "w2_fight2_won", "w2_fight3_won", "w2_fight4_won", "w2_reinforcements", "w2_force_recruit",
    "w2_pijian_intro", "w2_pijian_death_cs_end", "w2_pijian_intro_cs_end", "w2_force_alert", "w2_force_alert_action",
    "w2_init", "w2_frame", "w2_action", "w2_use",
    "wc_init", "wc_update_triggers", "wc_frame", "wc_trap1_frame", "wc_trap1_fire", "wc_ptrap_frame", "wc_ptrap_fire",
    "wc_demilich_sequence", "wc_nali_used", "wc_plants_remark", "wc_action", "wc_use", "wc_trap2_fire",
    "li_init", "li_frame", "li_pit_comment", "li_stone_comment", "li_village_comment", "li_lair_comment",
    "li_shrine_comment", "li_grave_comment", "li_noise_comment", "li_bones_comment", "li_wave2", "li_wave3", "li_wave4",
    "li_finished_quest", "li_poison_check", "li_serp_phnx_intro_cs_end", "li_intro", "li_action", "li_start_wave1",
    "li_use",
    "jt_init", "jt_frame", "jt_tg_intro", "jt_tiger_ghost_intro_cs_end", "jt_tiger2_dead", "jt_murod_intro",
    "jt_murod_intro_cs_end", "jt_murod_trans_cs_end", "jt_murod_death_cs_end", "jt_finish", "jt_action",
};
enum {
    K_WOLONG_INIT = 0, K_WOLONG_FRAME = 1, K_WOLONG_USE = 2, K_WOLONG_ACTION = 3,
    K_W2_INIT = 15, K_W2_FRAME = 16, K_W2_ACTION = 17, K_W2_USE = 18,
    K_WC_INIT = 19, K_WC_FRAME = 21, K_WC_ACTION = 29, K_WC_USE = 30,
    K_LI_INIT = 32, K_LI_FRAME = 33, K_LI_ACTION = 49, K_LI_USE = 51,
    K_JT_INIT = 52, K_JT_FRAME = 53, K_JT_ACTION = 62,
};
static const unsigned char fn_checked[RS_LSW_FUNCTIONS] = { 0 };   // all trace-only
RG_COUNTERS(RS_LSW_FUNCTIONS);
RG_MODULE(M, "ls_wolong", RS_LSW_FUNCTIONS, fn_names, rs_ls_wolong_counters, fn_checked);

// ---- The shims (the Rust's calls out of the units) ------------------------------------------------------------------

extern "C" {
const char *rs_ls_wolong_cb_xstr(int id) { return localize_strings[id]; }
#ifndef RUST_LS_WOLONG_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_wolong_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
void rs_ls_wolong_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }
int rs_ls_wolong_cb_music_find_by_name(const char *name) { return music_find_by_name(name); }
void rs_ls_wolong_cb_music_play(int index, bool loop) { music_play(index, loop); }
void rs_ls_wolong_cb_game_stage_set(int stage) { game_stage_set(stage); }
int rs_ls_wolong_cb_game_stage_get() { return game_stage_get(); }
bool rs_ls_wolong_cb_party_remove_member(const char *name) { return party_remove_member(name); }
Player *rs_ls_wolong_cb_party_add_member(const char *name) { return party_add_member(name); }
#endif
int rs_ls_wolong_cb_player_handle(Player *p) { return p->handle; }   // unchecked, as the C++ (NULL crashes here)
Player *rs_ls_wolong_cb_party_first() { return party_list.next; }
Player *rs_ls_wolong_cb_party_sentinel() { return &party_list; }
Player *rs_ls_wolong_cb_player_next(Player *p) { return p->next; }
#ifndef RUST_LS_WOLONG_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *rs_ls_wolong_cb_living_from_handle(int handle) { return living_from_handle(handle); }
void rs_ls_wolong_cb_npc_set_disabled(const char *name, bool disabled) { script_npc_set_disabled(name, disabled); }
void rs_ls_wolong_cb_npc_goto_label(const char *name, int label) { script_npc_goto_label(name, label); }
void rs_ls_wolong_cb_npc_talk(const char *name) { script_npc_talk(name); }
bool rs_ls_wolong_cb_npc_is_dead(const char *name) { return script_npc_is_dead(name); }
bool rs_ls_wolong_cb_npc_near_player(const char *name, float dist) { return script_npc_near_player(name, dist); }
void rs_ls_wolong_cb_npc_send_go(const char *name) { script_npc_send_go(name); }
void rs_ls_wolong_cb_npc_drop_loot(const char *name) { script_npc_drop_loot(name); }
bool rs_ls_wolong_cb_player_near_navpoint(const char *name, float dist) { return script_player_near_navpoint(name, dist); }
bool rs_ls_wolong_cb_check_navpoint(int index, const char *name, float dist) { return script_check_navpoint(index, name, dist); }
int rs_ls_wolong_cb_object_find(const char *name) { return script_object_find(name); }
Character *rs_ls_wolong_cb_object_find_character(const char *name) { return script_object_find_character(name); }
void rs_ls_wolong_cb_party_member_say(const char *name, const char *text, float time) { script_party_member_say(name, text, time); }
void rs_ls_wolong_cb_play_cutscene(const char *name, void (*done)()) { script_play_cutscene(name, done); }
void rs_ls_wolong_cb_trigger_set_exit(const char *name, const char *script) { level_trigger_set_exit(name, script); }
void rs_ls_wolong_cb_trigger_set_script_use(const char *name, const char *script) { level_trigger_set_script_use(name, script); }
#endif
void rs_ls_wolong_cb_set_level_entry_point(int entry) { level_entry_point = entry; }
#ifndef RUST_LS_WOLONG_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
navpoint *rs_ls_wolong_cb_navpoint_find(const char *name) { return navpoint_find(name); }
void rs_ls_wolong_cb_place_at_marker(Character *c, navpoint *nav) { c->place_at_marker(nav); }
int rs_ls_wolong_cb_party_count_item_by_name(const char *name) { return party_count_item_by_name(name); }
void rs_ls_wolong_cb_set_topic_available(const char *speaker, const char *topic, bool available)
{
    conversation_db.set_topic_available(speaker, topic, available);
}
bool rs_ls_wolong_cb_conversation_is_idle() { return conversation_active.is_idle(); }
void rs_ls_wolong_cb_hud_show_message(const char *text) { hud_show_message(text); }
void rs_ls_wolong_cb_resurrect(Character *c) { c->resurrect(); }   // unchecked, as the C++
#endif
Character *rs_ls_wolong_cb_living_sentinel() { return &living_list; }
Character *rs_ls_wolong_cb_living_next(Character *c) { return c->live_next; }
int rs_ls_wolong_cb_character_type(Character *c) { return c->type; }
unsigned rs_ls_wolong_cb_character_flags(Character *c) { return c->flags; }
void rs_ls_wolong_cb_character_pos(Character *c, vector3 *out) { *out = c->pos; }
int rs_ls_wolong_cb_character_handle(Character *c) { return c->handle; }
#ifndef RUST_LS_WOLONG_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_ls_wolong_cb_add_hp(Character *c, float delta, int source, int a, bool from_net) { return c->add_hp(delta, source, a, from_net); }
void rs_ls_wolong_cb_play_flinch(Character *c, int variant) { c->play_flinch(variant); }
void rs_ls_wolong_cb_status_effect_add(Character *c, int status, int ms, int spell, float value, int source, bool permanent)
{
    c->status_effect_add(status, ms, spell, value, source, permanent);
}
bool rs_ls_wolong_cb_has_status(Character *c, int status) { return c->has_status(status); }
#endif
// The cure both units cast: spell 1, source type 7, no position, item or power (Plant01-, CurePoison).
void rs_ls_wolong_cb_get_hit_by_spell_cure(Character *c, int source) { c->get_hit_by_spell(1, source, NULL, NULL, 7, NULL, 0, false); }
Character *rs_ls_wolong_cb_cur_character() { return cur_character; }
#ifndef RUST_LS_WOLONG_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_wolong_cb_timer_invalidate(GameTimer *t) { t->invalidate(); }
bool rs_ls_wolong_cb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
bool rs_ls_wolong_cb_timer_valid(GameTimer *t) { return t->valid(); }
void rs_ls_wolong_cb_timer_set_timeout(GameTimer *t, int ms) { t->SetTimeout(ms); }
#endif
bool rs_ls_wolong_cb_navpoint_get_position(const char *name, vector3 *pos)
{
    matrix orient;   // the C++'s local, written and not read
    return navpoint_get_position(name, pos, &orient);
}
#ifndef RUST_LS_WOLONG_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_wolong_cb_fx_disable_by_effect_name(const char *name) { fx_disable_by_effect_name(name); }
int rs_ls_wolong_cb_fx_create_world(const char *name, bool flag) { return fx_create_world(name, flag); }
#endif
// The caverns' two trap sounds: snd_get_handle(name, 1, 1, 1, 0, false), snd_load(h, 0), snd_play(h, 1, 0, 0, 0).
int rs_ls_wolong_cb_snd_get_handle(const char *name) { return snd_get_handle(name, 1.0f, 1.0f, 1.0f, 0, false); }
#ifndef RUST_LS_WOLONG_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_wolong_cb_snd_load(int handle) { snd_load(handle, 0); }
#endif
void rs_ls_wolong_cb_snd_play(int handle) { snd_play(handle, 1.0f, 0, 0, 0); }
void rs_ls_wolong_cb_empty_frame_hook() { empty_frame_hook_40acc0(); }
#ifndef RUST_LS_WOLONG_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_wolong_cb_disable_player_input() { script_disable_player_input(); }
void rs_ls_wolong_cb_enable_player_input() { script_enable_player_input(); }
void rs_ls_wolong_cb_gr_fade_out(int ms) { gr_fade_out(ms); }
void rs_ls_wolong_cb_gr_fade_in(int ms) { gr_fade_in(ms); }
float rs_ls_wolong_cb_gr_get_fade_level() { return gr_get_fade_level(); }
void rs_ls_wolong_cb_place_party_at_starts() { script_place_party_at_starts(); }
void rs_ls_wolong_cb_camera_set_target(Character *c) { game_camera.set_target(c); }
void rs_ls_wolong_cb_camera_snap_to_target(bool update_target, bool full) { game_camera.snap_to_target(update_target, full); }
void rs_ls_wolong_cb_eleh_strip_party_gear(bool strip) { script_eleh_strip_party_gear(strip); }
void rs_ls_wolong_cb_lobjs_hide_by_prefix(const char *prefix) { lobjs_hide_by_prefix(prefix); }
void rs_ls_wolong_cb_door_apply_saved_state(const char *name, bool open) { door_apply_saved_state(name, open); }
void rs_ls_wolong_cb_serpent_set_solo(Character *c) { serpent_set_solo(c); }
void rs_ls_wolong_cb_phoenix_set_solo(Character *c) { phoenix_set_solo(c); }
void rs_ls_wolong_cb_tiger_set_solo(Character *c) { tiger_set_solo(c); }
void rs_ls_wolong_cb_ghost_set_solo(Character *c) { ghost_set_solo(c); }
void rs_ls_wolong_cb_ghost_minions_deactivate() { ghost_minions_deactivate(); }
int rs_ls_wolong_cb_interface_get_screen() { return interface_get_screen(); }
void rs_ls_wolong_cb_interface_set_screen_0() { interface_set_screen(0, 0); }
#endif
char *rs_ls_wolong_cb_level_filename() { return level_filename; }
char *rs_ls_wolong_cb_level_script_name() { return level_script_name; }
char *rs_ls_wolong_cb_level_prev_filename() { return level_prev_filename; }
#ifndef RUST_LS_WOLONG_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_wolong_cb_gameseq_set_state(int state) { gameseq_set_state(state); }
void rs_ls_wolong_cb_party_acquire_item(const char *name, int count) { script_party_acquire_item(name, count); }
#endif
const char *rs_ls_wolong_cb_action_name(dialogue_action *action) { return action->name; }
#ifndef RUST_LS_WOLONG_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_wolong_cb_item_type_find(const char *name) { return item_type_find(name); }
#endif
// &item_types[index], formed before the index is checked (jt_lose_item, D13203): no read, the address only.
ItemType *rs_ls_wolong_cb_item_type_ptr(int index) { return &item_types[index]; }
#ifndef RUST_LS_WOLONG_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_wolong_cb_party_inventory_find_type(ItemType *t) { return party_inventory_find_type(t); }
#endif
int rs_ls_wolong_cb_inventory_count(int slot) { return party_inventory[slot].count; }
void rs_ls_wolong_cb_inventory_set_count(int slot, int count) { party_inventory[slot].count = count; }
#ifndef RUST_LS_WOLONG_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_wolong_cb_party_inventory_remove(int slot, bool free_item, int sort) { party_inventory_remove(slot, free_item, sort); }
void rs_ls_wolong_cb_item_get_display_name(char *buf, ItemType *t) { item_get_display_name(buf, t); }
#endif
void rs_ls_wolong_cb_sprintf_s(char *buf, const char *fmt, const char *arg) { sprintf(buf, fmt, arg); }
#ifndef RUST_LS_WOLONG_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_wolong_cb_dialogue_show_line(const char *text, int kind) { dialogue_show_line(text, kind, NULL); }
#endif
}

// ---- The public names (the level_script_table hooks) ----------------------------------------------------------------

#ifndef RUST_LS_WOLONG_CHECK
#define LSW_HOOK(k, cpp, rs) rs
#else
// Trace-only: the C++ alone, counted.
#define LSW_HOOK(k, cpp, rs) (cpp_calls[k]++, cpp)
#endif

void ls_wolong_init() { LSW_HOOK(K_WOLONG_INIT, cpp_ls_wolong_init(), rs_ls_wolong_ls_wolong_init()); }
void ls_wolong_frame() { LSW_HOOK(K_WOLONG_FRAME, cpp_ls_wolong_frame(), rs_ls_wolong_ls_wolong_frame()); }
char ls_wolong_use(const char *name) { return LSW_HOOK(K_WOLONG_USE, cpp_ls_wolong_use(name), rs_ls_wolong_ls_wolong_use(name)); }
void ls_wolong_action(dialogue_action *a) { LSW_HOOK(K_WOLONG_ACTION, cpp_ls_wolong_action(a), rs_ls_wolong_ls_wolong_action(a)); }
void ls_wolong2_init() { LSW_HOOK(K_W2_INIT, cpp_ls_wolong2_init(), rs_ls_wolong_ls_wolong2_init()); }
void ls_wolong2_frame() { LSW_HOOK(K_W2_FRAME, cpp_ls_wolong2_frame(), rs_ls_wolong_ls_wolong2_frame()); }
void ls_wolong2_action(dialogue_action *a) { LSW_HOOK(K_W2_ACTION, cpp_ls_wolong2_action(a), rs_ls_wolong_ls_wolong2_action(a)); }
char ls_wolong2_use(const char *name) { return LSW_HOOK(K_W2_USE, cpp_ls_wolong2_use(name), rs_ls_wolong_ls_wolong2_use(name)); }
void ls_wolongcaverns_init() { LSW_HOOK(K_WC_INIT, cpp_ls_wolongcaverns_init(), rs_ls_wolong_ls_wolongcaverns_init()); }
void ls_wolongcaverns_frame() { LSW_HOOK(K_WC_FRAME, cpp_ls_wolongcaverns_frame(), rs_ls_wolong_ls_wolongcaverns_frame()); }
void ls_wolongcaverns_action(dialogue_action *a)
{
    LSW_HOOK(K_WC_ACTION, cpp_ls_wolongcaverns_action(a), rs_ls_wolong_ls_wolongcaverns_action(a));
}
char ls_wolongcaverns_use(const char *name)
{
    return LSW_HOOK(K_WC_USE, cpp_ls_wolongcaverns_use(name), rs_ls_wolong_ls_wolongcaverns_use(name));
}
void ls_liangshan_init() { LSW_HOOK(K_LI_INIT, cpp_ls_liangshan_init(), rs_ls_wolong_ls_liangshan_init()); }
void ls_liangshan_frame() { LSW_HOOK(K_LI_FRAME, cpp_ls_liangshan_frame(), rs_ls_wolong_ls_liangshan_frame()); }
void ls_liangshan_action(dialogue_action *a) { LSW_HOOK(K_LI_ACTION, cpp_ls_liangshan_action(a), rs_ls_wolong_ls_liangshan_action(a)); }
char ls_liangshan_use(const char *name) { return LSW_HOOK(K_LI_USE, cpp_ls_liangshan_use(name), rs_ls_wolong_ls_liangshan_use(name)); }
void ls_jadetemple_init() { LSW_HOOK(K_JT_INIT, cpp_ls_jadetemple_init(), rs_ls_wolong_ls_jadetemple_init()); }
void ls_jadetemple_frame() { LSW_HOOK(K_JT_FRAME, cpp_ls_jadetemple_frame(), rs_ls_wolong_ls_jadetemple_frame()); }
void ls_jadetemple_action(dialogue_action *a)
{
    LSW_HOOK(K_JT_ACTION, cpp_ls_jadetemple_action(a), rs_ls_wolong_ls_jadetemple_action(a));
}

// ---- The counters' report (both modes; engine/rust/rust_glue.h) ------------------------------------------------------

#ifdef FIXED_BUILD
// NOT CALLED: no call on either side (in the check build the Rust never runs and the C++ counts only the 19 hooks).
static const rg_report_fmt report_fmt = { 8, false, false, "Rust calls/C++ hook calls/differences", NULL, NULL,
                                          "C++ hook calls", RG_NC_BOTH, false, NULL,
                                          "; in the check build the Rust does not run: every function is trace-only",
                                          false };
static void rust_ls_wolong_report(const char *when)
{
    const unsigned long long *ev = rs_ls_wolong_counters + RS_LSW_FUNCTIONS;
    char extra[200];
    snprintf(extra, sizeof extra, "; events: scales lost %llu, traps fired %llu", ev[0], ev[1]);
#ifdef RUST_LS_WOLONG_CHECK
    rg_report(&M, &report_fmt, true, when, extra);
#else
    rg_report(&M, &report_fmt, false, when, extra);
#endif
}
static void rust_ls_wolong_atexit() { rust_ls_wolong_report("at exit"); }

void rust_ls_wolong_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_ls_wolong_atexit)) {
    case 1:
#ifdef RUST_LS_WOLONG_CHECK
        exp_log("rust ls_wolong: check mode (--rust-check): the Wolong, Liangshan and Jade Temple level scripts are "
                "trace-only; the hooks run the C++ only");
#else
        exp_log("rust ls_wolong: --rust: the Wolong, Liangshan and Jade Temple level scripts (63 functions) run in Rust");
#endif
        break;
    case 2:
        rust_ls_wolong_report("5 s");
        break;
    }
}
#else
void rust_ls_wolong_frame() {}
#endif // FIXED_BUILD

void rust_ls_wolong_level_loaded() {}

#endif // RUST_LS_WOLONG
