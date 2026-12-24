// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module ls_lenele (the Masad, Lenele,
// Eleh and town level scripts: 13 units, include/engine/rust/ls_lenele_rust.h) for tools/link-build.mjs --rust /
// --rust-check. Empty without RUST_LS_LENELE. Not original code. Notes: src/rust/notes/ls_lenele.md.
//
// The public names defined here (the units' own are cpp_<name> under RUST_LS_LENELE): the level_script_table hooks
// of the 13 records, plus ls_test_use and ls_ionaext02_leave (folded copies that other records' table rows share).
// --rust: each forwards to the Rust export rs_ls_lenele_<name>. --rust-check:
// - trace-only (the hooks start dialogue and cutscenes, set save flags, open doors, move the party: they must not run
//   twice): the C++ alone, counted as a C++ entry call. Their test is the frame-by-frame comparison of the --rust
//   build against plain with [Debug] StateTraceScripts=1, and out of the game tools/rust-ls_lenele-difftest.mjs (the
//   C++ against the Rust on logging mocks of every game function);
// - compared (the three functions that write only the units' globals or nothing): ls_eleh_action (the four lift and
//   join bytes), ls_test_leave (Max_skills, All_summons) and ls_test_use (nothing; its result). Rust first from a
//   snapshot, then the C++, outermost call only (rg_* of engine/rust/rust_glue.h). They call no rand.
// Differences go to experimental.log ("rust ls_lenele: <name> differs ..."), with counters every 5 s and at exit
// ([Debug] ExperimentalLog=1).
//
// The shims ls_lenele_* below are the Rust's only way out: every game function the 13 units call, and every field of a
// game structure they touch (no structure is mirrored in Rust: the 64-bit layouts have PTR32 / POOL64 fields).
#if defined(RUST_LS_LENELE) && !defined(RUST_LS_LENELE_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/ls_lenele.rs has the callbacks

#include <stdio.h>
#include <string.h>
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/localize/localize.h"
#include "vsdk/gr/gr.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/player/player.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "levelscripts/script_internal.h"
#include "engine/rust/ls_lenele_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// The units' globals the glue touches (no header, D1400).
extern bool ls_eleh_go_top, ls_eleh_go_ground, ls_eleh_go_bottom, ls_eleh_join_joseph;
extern bool ls_test_saved_max_skills, ls_test_saved_all_summons;

// The counters' order (LS_LENELE_FUNCS).
#define LSL_NAME(k, n, p, c) #n,
static const char *const fn_names[RS_LSL_FUNCTIONS] = { LS_LENELE_FUNCS(LSL_NAME) };
#undef LSL_NAME
#define LSL_CHECKED(k, n, p, c) c,
static const unsigned char fn_checked[RS_LSL_FUNCTIONS] = { LS_LENELE_FUNCS(LSL_CHECKED) };
#undef LSL_CHECKED
#define LSL_INDEX(k, n, p, c) K_##n,
enum { LS_LENELE_FUNCS(LSL_INDEX) K_COUNT };
#undef LSL_INDEX
static_assert(K_COUNT == RS_LSL_FUNCTIONS, "ls_lenele: the function list");
RG_COUNTERS(RS_LSL_FUNCTIONS);
RG_MODULE(M, "ls_lenele", RS_LSL_FUNCTIONS, fn_names, rs_ls_lenele_counters, fn_checked);

// ---- The shims (the Rust's calls out of the units) ------------------------------------------------------------------

extern "C" {
int ls_lenele_cur_level() { return cur_level_index; }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ls_lenele_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
void ls_lenele_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }
#endif
int ls_lenele_game_flags() { return game_flags; }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ls_lenele_music_find(const char *name) { return music_find_by_name(name); }
void ls_lenele_music_play(int index, bool loop) { music_play(index, loop); }
#endif
int ls_lenele_level_music() { return level_music; }
void ls_lenele_set_level_music(int index) { level_music = index; }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_lenele_stage_set(int stage) { game_stage_set(stage); }
int ls_lenele_stage_get() { return game_stage_get(); }
void ls_lenele_fx_disable(const char *name) { fx_disable_by_effect_name(name); }
void ls_lenele_door_apply(const char *name, bool open) { door_apply_saved_state(name, open); }
int ls_lenele_lobj_find(const char *name) { return lobj_find_by_name(name); }
#endif
// &lobjs[index], unchecked as in the C++ (masad init's lobjs[-1] when a door name is missing).
lobj *ls_lenele_lobj_ptr(int index) { return &lobjs[index]; }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
door_info *ls_lenele_door_from_lobj(lobj *l) { return door_from_lobj(l); }
void ls_lenele_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }
void ls_lenele_two_stage_set(bool open, bool locked, lobj *l) { savegame_state.two_stage_set(open, locked, l); }
#endif
void ls_lenele_lobj_pos_from_door(lobj *l, door_info *door) { l->pos = door->open_pos; }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_lenele_door_orient_to_lobj(door_info *door, lobj *l) { door->open_orient.to_matrix_b(&l->orient); }
void ls_lenele_trig_use(const char *name, const char *script) { level_trigger_set_script_use(name, script); }
void ls_lenele_trig_exit(const char *name, const char *script) { level_trigger_set_exit(name, script); }
void ls_lenele_trig_use_ref(const char *name) { level_trigger_set_script_use_by_refname(name); }
void ls_lenele_trig_exit_ref(const char *name) { level_trigger_set_exit_by_refname(name); }
#endif
char *ls_lenele_level_name(int which)
{
    return which == 0 ? level_filename : which == 1 ? level_script_name : level_prev_filename;
}
void ls_lenele_set_entry_point(int entry) { level_entry_point = entry; }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_lenele_gameseq_set_state(int state) { gameseq_set_state(state); }
bool ls_lenele_npc_near_player(const char *name, float dist) { return script_npc_near_player(name, dist); }
void ls_lenele_npc_goto_label(const char *name, int label) { script_npc_goto_label(name, label); }
void ls_lenele_npc_talk(const char *name) { script_npc_talk(name); }
bool ls_lenele_npc_is_dead(const char *name) { return script_npc_is_dead(name); }
void ls_lenele_npc_send_go(const char *name) { script_npc_send_go(name); }
void ls_lenele_npc_set_disabled(const char *name, bool disabled) { script_npc_set_disabled(name, disabled); }
bool ls_lenele_conversation_idle() { return conversation_active.is_idle(); }
bool ls_lenele_player_near_navpoint(const char *name, float dist) { return script_player_near_navpoint(name, dist); }
#endif
Character *ls_lenele_cur_character() { return cur_character; }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
item_info *ls_lenele_item_create(const char *name) { return item_create_by_name(name); }
void ls_lenele_equip_item(item_info **old1, item_info **old2, Character *c, int slot, item_info *item)
{
    character_equip_item(old1, old2, c, slot, item);
}
void ls_lenele_inventory_add_item(item_info *item, int count, int sort) { party_inventory_add_item(item, count, sort); }
void ls_lenele_play_cutscene(const char *name, void (*done)()) { script_play_cutscene(name, done); }
#endif
Character *ls_lenele_living_sentinel() { return &living_list; }
Character *ls_lenele_living_next(Character *c) { return c->live_next; }
const char *ls_lenele_char_name(Character *c) { return c->name; }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_lenele_set_ai_active(Character *c, int on) { c->set_ai_active(on); }
void ls_lenele_member_say(const char *name, const char *text, float time) { script_party_member_say(name, text, time); }
#endif
const char *ls_lenele_xstr(int id) { return localize_strings[id]; }
const char *ls_lenele_action_name(dialogue_action *action) { return action->name; }
// lenele1aa's camera: the Rust passes 64 bytes each for the vector3 and the matrix (never read: the stub is empty).
static_assert(sizeof(vector3) <= 64 && sizeof(matrix) <= 64, "ls_lenele: the navpoint buffers");
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool ls_lenele_navpoint_get_position(const char *name, vector3 *pos, matrix *orient) { return navpoint_get_position(name, pos, orient); }
#endif
void ls_lenele_cut_to_view_stub(vector3 *pos, matrix *orient, float distance, float a, float b)
{
    game_camera.cut_to_view_stub(pos, orient, distance, a, b);
}
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ls_lenele_party_count_item(const char *name) { return party_count_item_by_name(name); }
void ls_lenele_set_topic(const char *speaker, const char *topic, bool available) { conversation_db.set_topic_available(speaker, topic, available); }
#endif
void ls_lenele_party_remove_member(const char *name) { party_remove_member(name); }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Player *ls_lenele_party_add_member(const char *name) { return party_add_member(name); }
#endif
int ls_lenele_player_handle(Player *p) { return p->handle; }   // unchecked as in the C++ (Eleh's join)
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *ls_lenele_living_from_handle(int handle) { return living_from_handle(handle); }
int ls_lenele_object_find(const char *name) { return script_object_find(name); }
bool ls_lenele_check_navpoint(int index, const char *name, float dist) { return script_check_navpoint(index, name, dist); }
void ls_lenele_snow_start() { snow_start(); }
void ls_lenele_snow_stop() { snow_stop(); }
#endif
static GameTimer *lsl_timer(int id) { return id == 0 ? &ls_lenele3d_timer : &ls_eleh_cutscene_timer; }
void ls_lenele_timer_set_timeout(int id, int ms) { lsl_timer(id)->SetTimeout(ms); }
void ls_lenele_timer_invalidate(int id) { lsl_timer(id)->invalidate(); }
bool ls_lenele_timer_valid(int id) { return lsl_timer(id)->valid(); }
bool ls_lenele_timer_elapsed(int id) { return lsl_timer(id)->elapsed(); }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ls_lenele_quest_find(const char *name) { return quest_find_by_name(name); }
void ls_lenele_quest_set_entry(int quest, int value) { quest_journal_set_entry(quest, value); }
void ls_lenele_acquire_item(const char *name, int count) { script_party_acquire_item(name, count); }
Character *ls_lenele_member_join(const char *name, int level, bool leader, bool place_at_start, int slot)
{
    return party_member_join(name, level, leader, place_at_start, slot);
}
#endif
void ls_lenele_set_flece_joined(bool value) { flece_joined = value; }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_lenele_topic_toggle_by_item(const char *item, const char *speaker, const char *topic) { script_topic_toggle_by_item(item, speaker, topic); }
void ls_lenele_topic_toggle_by_item_inv(const char *item, const char *speaker, const char *topic) { script_topic_toggle_by_item_inv(item, speaker, topic); }
#endif
int ls_lenele_party_gold() { return party_gold; }
void ls_lenele_set_party_gold(int gold) { party_gold = gold; }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ls_lenele_item_type_find(const char *name) { return item_type_find(name); }
#endif
int ls_lenele_inventory_find_type(int type) { return party_inventory_find_type(&item_types[type]); }
int ls_lenele_inventory_count(int slot) { return party_inventory[slot].count; }
void ls_lenele_set_inventory_count(int slot, int count) { party_inventory[slot].count = count; }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_lenele_inventory_remove(int slot, bool free_item, int sort) { party_inventory_remove(slot, free_item, sort); }
#endif
// The slums' TradeBacite lines into the Rust's 0x50-byte buffer, as the C++'s sprintf calls (MODERN_BUILD's "%s" copy
// of the translated text, then the translated "%d" format).
void ls_lenele_format_s(char *buf, const char *s) { sprintf(buf, "%s", s); }
void ls_lenele_format_d(char *buf, const char *fmt, int value) { sprintf(buf, fmt, value); }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_lenele_show_line(const char *text, int kind) { dialogue_show_line(text, kind, NULL); }
#endif
bool ls_lenele_us_open_demo() { return US_open_demo; }
bool ls_lenele_entered_by_load() { return level_entered_by_load; }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_lenele_party_set_level(int level) { party_set_level(level); }
void ls_lenele_strip_party_gear(bool strip) { script_eleh_strip_party_gear(strip); }
#endif
void ls_lenele_set_skill(Character *c, int skill, int value) { c->skill[skill] = value; }
#ifndef RUST_LS_LENELE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
navpoint *ls_lenele_navpoint_find(const char *name) { return navpoint_find(name); }
void ls_lenele_place_at_marker(Character *c, navpoint *nav) { c->place_at_marker(nav); }
void ls_lenele_disable_input() { script_disable_player_input(); }
void ls_lenele_enable_input() { script_enable_player_input(); }
void ls_lenele_fade_out(int ms) { gr_fade_out(ms); }
void ls_lenele_fade_in(int ms) { gr_fade_in(ms); }
float ls_lenele_fade_level() { return gr_get_fade_level(); }
void ls_lenele_place_party_at_starts() { script_place_party_at_starts(); }
void ls_lenele_camera_set_target(Character *c) { game_camera.set_target(c); }
void ls_lenele_camera_snap(bool update_target, bool full) { game_camera.snap_to_target(update_target, full); }
bool ls_lenele_player_has_equipped(const char *name) { return script_player_has_equipped(name); }
void ls_lenele_empty_function() { empty_function(); }
#endif
// 0 Max_skills, 1 All_summons, 2 Give_all_items (ls_lenele.rs, CHEAT_*).
bool ls_lenele_cheat_get(int which) { return which == 0 ? Max_skills : which == 1 ? All_summons : Give_all_items; }
void ls_lenele_cheat_set(int which, bool value)
{
    if (which == 0)
        Max_skills = value;
    else if (which == 1)
        All_summons = value;
    else
        Give_all_items = value;
}
} // extern "C"

// ---- The public names ------------------------------------------------------------------------------------------------

#define LSL_SIG_V(n) void n()
#define LSL_SIG_U(n) char n(const char *name)
#define LSL_SIG_A(n) void n(dialogue_action *action)
#define LSL_ARGS_V
#define LSL_ARGS_U name
#define LSL_ARGS_A action
#define LSL_PUB_0(k, n, c)
#define LSL_PUB(k, n, p, c) LSL_PUB_##p(k, n, c)

#ifndef RUST_LS_LENELE_CHECK

#define LSL_PUB_1(k, n, c) LSL_SIG_##k(n) { return rs_ls_lenele_##n(LSL_ARGS_##k); }
LS_LENELE_FUNCS(LSL_PUB)
static const bool check_build = false;

#else // RUST_LS_LENELE_CHECK

// Trace-only: the C++ alone. The three compared functions are defined by hand below.
#define LSL_PUB_1(k, n, c) LSL_PUB_1_##c(k, n)
#define LSL_PUB_1_0(k, n) LSL_SIG_##k(n) { RG_TRACE_ONLY(&M, K_##n, cpp_##n(LSL_ARGS_##k)); }
#define LSL_PUB_1_1(k, n)
LS_LENELE_FUNCS(LSL_PUB)
static const bool check_build = true;

static rg_snapshot snap;

void ls_eleh_action(dialogue_action *action)
{
    RG_NESTED(&M, K_ls_eleh_action, cpp_ls_eleh_action(action));
    rg_check k;
    rg_begin(&k, &M, K_ls_eleh_action);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, ls_eleh_go_top);
    RG_SNAP_VAR(&snap, ls_eleh_go_ground);
    RG_SNAP_VAR(&snap, ls_eleh_go_bottom);
    RG_SNAP_VAR(&snap, ls_eleh_join_joseph);
    rg_snap_save(&snap);
    rs_ls_lenele_ls_eleh_action(action);
    rg_snap_mid(&snap);
    M.cpp[K_ls_eleh_action]++;
    cpp_ls_eleh_action(action);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s; action %s", k.why, action && action->name ? action->name : "(null)");
}

void ls_test_leave()
{
    RG_NESTED(&M, K_ls_test_leave, cpp_ls_test_leave());
    rg_check k;
    rg_begin(&k, &M, K_ls_test_leave);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, Max_skills);
    RG_SNAP_VAR(&snap, All_summons);
    rg_snap_save(&snap);
    rs_ls_lenele_ls_test_leave();
    rg_snap_mid(&snap);
    M.cpp[K_ls_test_leave]++;
    cpp_ls_test_leave();
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s; game_flags %x", k.why, game_flags);
}

char ls_test_use(const char *name)
{
    RG_NESTED(&M, K_ls_test_use, cpp_ls_test_use(name));
    rg_check k;
    rg_begin(&k, &M, K_ls_test_use);
    char r = rs_ls_lenele_ls_test_use(name);
    M.cpp[K_ls_test_use]++;
    char v = cpp_ls_test_use(name);
    rg_ck_i(&k, "result", r, v);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

// For tools/rust-ls_lenele-difftest.mjs: the totals of the comparisons.
extern "C" void rs_ls_lenele_check_totals(unsigned long long *checks, unsigned long long *diffs)
{
    *checks = *diffs = 0;
    for (int f = 0; f < RS_LSL_FUNCTIONS; f++) {
        *checks += fn_checks[f];
        *diffs += fn_diffs[f];
    }
}

#endif // RUST_LS_LENELE_CHECK

// ---- The counters' report (both modes; engine/rust/rust_glue.h) ------------------------------------------------------

#ifdef FIXED_BUILD
// NOT CALLED: no call on either side. In the check build the C++ counts only the public names (its entry calls) and
// the Rust runs only under the three compared ones, so the internal functions (lsf_*, the cutscene ends, masad's
// reset_fire, Eleh's lift frame) are listed there by design.
static const rg_report_fmt report_fmt = { 6, false, true, "Rust calls/C++ entry calls/differences",
                                          " (ls_eleh_action, ls_test_leave, ls_test_use)", NULL, "C++ entry calls",
                                          RG_NC_BOTH, false, NULL,
                                          "; in the check build the Rust runs only under the three compared functions",
                                          false };
static void rust_ls_lenele_report(const char *when)
{
    const unsigned long long *ev = rs_ls_lenele_counters + RS_LSL_FUNCTIONS;
    char extra[300];
    snprintf(extra, sizeof extra, "; %sevents: masad door lobj missing %llu, Flece join NULL %llu, Joseph add NULL %llu, "
             "bacite sold %llu", check_build ? "Rust side " : "", ev[0], ev[1], ev[2], ev[3]);
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void rust_ls_lenele_atexit() { rust_ls_lenele_report("at exit"); }

void rust_ls_lenele_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_ls_lenele_atexit)) {
    case 1:
        if (check_build)
            exp_log("rust ls_lenele: check mode (--rust-check): the Masad, Lenele, Eleh and test level scripts' hooks run the "
                    "C++ only (trace-only), except ls_eleh_action, ls_test_leave and ls_test_use (both sides, compared)");
        else
            exp_log("rust ls_lenele: --rust: the Masad, Lenele, Eleh and test level scripts (72 functions, 13 units) run in Rust");
        break;
    case 2:
        rust_ls_lenele_report("5 s");
        break;
    }
}
#else
void rust_ls_lenele_frame() {}
#endif // FIXED_BUILD

void rust_ls_lenele_level_loaded() {}

#endif // RUST_LS_LENELE
