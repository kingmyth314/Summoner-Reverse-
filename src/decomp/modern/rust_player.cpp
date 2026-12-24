// The Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/player.md, 2026-12-14): the glue of the module
// player (game/player.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_PLAYER. Not original code.
//
// --rust (RUST_PLAYER): each of the unit's public names (13 free functions, 9 Player members) forwards to the Rust
// export rs_<name> (src/rust/pathfinding/src/player.rs); the C++ bodies, renamed cpp_<name> in the unit (the members
// to Player_pl_cpp, engine/rust/player_rust.h), are linked but not called. The Rust party_lists_init registers the
// Rust party_lists_atexit_cleanup with atexit, as the C++ one registers the C++ one. The Rust's call counters are
// logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_PLAYER_CHECK as well):
//   - the 9 trace-only functions run the C++ only: cmd_max_skills (process_command consumes the console arguments),
//     party_remove_player and party_remove_all (the object's virtual deinit, the AI group, party_set_leader),
//     Player::create (living_entity_create, the AI reset and group), Player::init_from_character (the AI reset frees
//     the path and may load the boss AI; set_team; the AI group), party_lists_atexit_cleanup (at exit: in this build
//     the C++ party_lists_init registers the C++ one, so the Rust one never runs), party_set_leader (the interface,
//     the pick filters, the camera, the draw lists, a sound, the AI goals), party_remove_member and party_add_member
//     (the object and living lists, the AI group, resurrection, effects, a HUD message). Their test is the
//     frame-by-frame state trace of the --rust build against the plain build (docs/future/repeatable-runs.md) and the
//     module's difftest (tools/rust-player-difftest.mjs).
//   - the 14 check-mode functions run both sides, the Rust first. Only the outermost entry compares (the depth guard
//     sends nested calls, such as the C++ make_leader's call of Player::set_ai_control, straight to the C++ body,
//     counted as C++ calls). The snapshot: the eight party records (party_list, player_free_list, player_list_other,
//     Players: every Player that exists) for the list functions (player_alloc_slot, player_clear_handle_of,
//     party_lists_init, party_sort_by_species) and for the members that write a record (make_leader, drop_leader),
//     plus the record itself when it is not one of them; player_input (alloc_slot, input_reset); the character's AI
//     flags word (set_ai_control, make_leader, drop_leader: the only byte of the character they write); the one timer
//     player_start_skill_cooldown sets (wherever the unbounded skill index puts it); party_lists_initialized,
//     party_leader and cur_character for party_lists_init, whose atexit registration the Rust side only requests (the
//     glue counts the request instead of registering it, and the C++ side registers the C++ cleanup as in the plain
//     build). The other six only read. The external calls of the compared functions are lookups (living_from_handle,
//     obj_from_handle, savegame::get_flag, skill_is_summon) and GameTimer::SetTimeout, which writes only its timer: no
//     other module's code that writes runs inside this snapshot.
#if defined(RUST_PLAYER) && !defined(RUST_PLAYER_RETIRED)   // --retire: the whole file is empty (round 15; src/rust/pathfinding/src/rewire/player.rs)

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/player_rust.h"
#include "summoner/player/player.h"
#include "summoner/summoner.h"
#include "summoner/multi/multi.h"
#include "summoner/interface/interface.h"
#include "summoner/gametarget.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "engine/gamesound/gamesound.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "vsdk/os/console.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/localize/localize.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_CMD_MAX_SKILLS, F_ALLOC_SLOT, F_CLEAR_HANDLE_OF, F_REMOVE_PLAYER, F_REMOVE_ALL, F_INPUT_RESET, F_SET_AI_CONTROL,
    F_CREATE, F_MAKE_LEADER, F_DROP_LEADER, F_IS_LEADER, F_SKILL_UNLOCKED, F_SKILL_UNLOCKED_AT_LEVEL,
    F_INIT_FROM_CHARACTER, F_LISTS_INIT, F_LISTS_ATEXIT_CLEANUP, F_SET_LEADER, F_FROM_HANDLE, F_START_SKILL_COOLDOWN,
    F_REMOVE_MEMBER, F_ADD_MEMBER, F_SORT_BY_SPECIES, F_COUNT_ACTIVE, F_COUNT
};
static_assert(F_COUNT == RS_PL_COUNT, "rust_player: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "cmd_max_skills", "player_alloc_slot", "player_clear_handle_of", "party_remove_player", "party_remove_all",
    "Player::input_reset", "Player::set_ai_control", "Player::create", "Player::make_leader", "Player::drop_leader",
    "Player::is_leader", "Player::skill_unlocked", "Player::skill_unlocked_at_level", "Player::init_from_character",
    "party_lists_init", "party_lists_atexit_cleanup", "party_set_leader", "player_from_handle",
    "player_start_skill_cooldown", "party_remove_member", "party_add_member", "party_sort_by_species",
    "party_count_active",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 1, 1, 0, 0, 1, 1, 0, 1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 1,
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

#ifdef RUST_PLAYER_CHECK
// party_lists_init's Rust side in a comparison: the atexit request is counted, not made (the C++ side registers).
static bool atexit_capture;
static int atexit_requests;
#endif

extern "C" {
#ifndef RUST_PLAYER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_pl_process_command(int types) { process_command(types); }
void rs_cb_pl_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
void rs_cb_pl_debug_error(const char *file, int line, const char *msg) { DebugError(file, line, msg); }
Character *rs_cb_pl_living_from_handle(int handle) { return living_from_handle(handle); }
obj *rs_cb_pl_obj_from_handle(int handle) { return obj_from_handle(handle); }
void rs_cb_pl_ai_group_remove_member(Character *c) { ai_group_remove_member(c); }
void rs_cb_pl_ai_group_add_member(ai_group *group, Character *c) { ai_group_add_member(group, c); }
ai_group *rs_cb_pl_ai_group_create(Character *c) { return ai_group_create(c); }
#endif
void rs_cb_pl_deinit(obj *o) { o->deinit(); }
#ifndef RUST_PLAYER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *rs_cb_pl_living_entity_create(int type, int char_info, const vector3 *pos, const matrix *orient, bool a,
                                         int layer, int level, int unused, bool placed)
{
    return living_entity_create(type, char_info, pos, orient, a, layer, level, unused, placed);
}
void rs_cb_pl_set_timeout(GameTimer *timer, int ms) { timer->SetTimeout(ms); }
void rs_cb_pl_set_name(Character *c, const char *name) { c->set_name(name); }
char *rs_cb_pl_get_name(Character *c) { return c->get_name(); }
void rs_cb_pl_set_team(Character *c, int team) { c->set_team(team); }
void rs_cb_pl_resurrect(Character *c) { c->resurrect(); }
int rs_cb_pl_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
void rs_cb_pl_clear_all_effects(Character *c) { c->clear_all_effects(); }
void rs_cb_pl_ai_reset(ai_state *ai) { ai->reset(); }
void rs_cb_pl_ai_goals_remove_type1(ai_state *ai) { ai->goals_remove_type1(); }
bool rs_cb_pl_ai_is_disabled_any(ai_state *ai) { return ai->is_disabled_any(); }
bool rs_cb_pl_ai_is_casting(ai_state *ai) { return ai->is_casting(); }
void rs_cb_pl_ai_go_idle(ai_state *ai) { ai->go_idle(); }
bool rs_cb_pl_skill_is_summon(int skill) { return skill_is_summon(skill); }
int rs_cb_pl_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
float rs_cb_pl_xp_level_skill_cap(int level) { return xp_level_skill_cap(level); }
#endif
int rs_cb_pl_atexit(void (*f)())
{
#ifdef RUST_PLAYER_CHECK
    if (atexit_capture) {
        atexit_requests++;
        return 0;
    }
#endif
    return atexit(f);
}
#ifndef RUST_PLAYER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_pl_interface_refresh_cur_screen() { interface_refresh_cur_screen(); }
void rs_cb_pl_ui_clear_pick_overrides() { ui_clear_pick_overrides(); }
void rs_cb_pl_world_pick_clear_filter() { world_pick_clear_filter(); }
void rs_cb_pl_camera_set_target(Character *c) { game_camera.set_target(c); }
void rs_cb_pl_levelrender_clear_draw_lists() { levelrender_clear_draw_lists(); }
int rs_cb_pl_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    return game_play_sound(handle, volume, pan, unused, group);
}
void rs_cb_pl_hud_show_message(const char *text) { hud_show_message(text); }
#endif
const char *rs_cb_pl_xstr(int id) { return localize_strings[id]; }
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "player", F_COUNT, fn_names, rs_player_counters, fn_checked);

#ifdef RUST_PLAYER_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", NULL); }

void rust_player_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1: {
        int k = 0;
        for (int f = 0; f < F_COUNT; f++)
            k += fn_checked[f];
        if (check_build)
            exp_log("rust player: check mode (--rust-check): the party unit's %d check-mode functions run the Rust and "
                    "the C++ (the C++ result is used); its %d trace-only functions run the C++ alone",
                    k, F_COUNT - k);
        else
            exp_log("rust player: --rust: the party unit's %d functions run in Rust", F_COUNT);
        break;
    }
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", NULL);
        break;
    }
}
#else
void rust_player_frame() {}
#endif // FIXED_BUILD

void rust_player_level_loaded() {}

#ifndef RUST_PLAYER_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void cmd_max_skills() { rs_cmd_max_skills(); }
Player *player_alloc_slot() { return rs_player_alloc_slot(); }
void player_clear_handle_of(int handle) { rs_player_clear_handle_of(handle); }
void party_remove_player(Player *p, bool delete_obj) { rs_party_remove_player(p, delete_obj); }
void party_remove_all() { rs_party_remove_all(); }
void Player::input_reset() { rs_player_input_reset(this); }
void Player::set_ai_control(bool on) { rs_player_set_ai_control(this, on); }
Character *Player::create(const vector3 *pos, const matrix *orient, const char *name, bool leader)
{
    return rs_player_create(this, pos, orient, name, leader);
}
bool Player::make_leader() { return rs_player_make_leader(this); }
bool Player::drop_leader() { return rs_player_drop_leader(this); }
bool Player::is_leader() { return rs_player_is_leader(this); }
bool Player::skill_unlocked(int skill) { return rs_player_skill_unlocked(this, skill); }
int Player::skill_unlocked_at_level(int skill) { return rs_player_skill_unlocked_at_level(this, skill); }
void Player::init_from_character(Character *c) { rs_player_init_from_character(this, c); }
void party_lists_init() { rs_party_lists_init(); }
void party_set_leader(Player *p) { rs_party_set_leader(p); }
Player *player_from_handle(int handle) { return rs_player_from_handle(handle); }
void player_start_skill_cooldown(Character *c, int skill) { rs_player_start_skill_cooldown(c, skill); }
bool party_remove_member(const char *name) { return rs_party_remove_member(name); }
Player *party_add_member(const char *name) { return rs_party_add_member(name); }
void party_sort_by_species() { rs_party_sort_by_species(); }
int party_count_active() { return rs_party_count_active(); }

#else // RUST_PLAYER_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

#define CPP(p) RG_CPP_REF(Player_pl_cpp, p)
#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
}
// Every Player record there is: the three list heads and the five records.
static void add_records()
{
    RG_SNAP_VAR(&snap, party_list);
    RG_SNAP_VAR(&snap, player_free_list);
    RG_SNAP_VAR(&snap, player_list_other);
    RG_SNAP_VAR(&snap, Players);
}
// A member's own record (one of the above in the game; added in case it is not) and its character's AI flags word.
static void add_member_state(Player *p)
{
    add_records();
    rg_snap_add(&snap, "this", p, sizeof *p);
    if (p->handle != -1) {
        Character *c = living_from_handle(p->handle);
        if (c)
            rg_snap_add(&snap, "ai.flags", &c->ai.flags, sizeof c->ai.flags);
    }
}
static void ck_save() { rg_snap_save(&snap); }
static void ck_mid(rg_check *c)
{
    rg_snap_mid(&snap);
    M.cpp[c->f]++;
}
static void ck_end(rg_check *c)
{
    rg_snap_compare(&snap, c, true);
    if (rg_end(c))
        rg_log_diff(c, "compared calls):%s", c->why);
}
unsigned long long rust_player_differences() { return rg_total_diffs(&M); }

// A read-only function returning a value: both sides, the results compared (no snapshot: nothing is written).
#define CK_PURE(F, T, ck, rs_call, cpp_call)                                                                             \
    do {                                                                                                                 \
        NESTED(F, cpp_call);                                                                                             \
        rg_check ck_;                                                                                                    \
        rg_begin(&ck_, &M, F);                                                                                           \
        T r = rs_call;                                                                                                   \
        M.cpp[F]++;                                                                                                      \
        T k = cpp_call;                                                                                                  \
        ck(&ck_, "result", r, k);                                                                                        \
        if (rg_end(&ck_))                                                                                                \
            rg_log_diff(&ck_, "compared calls):%s", ck_.why);                                                            \
        return k;                                                                                                        \
    } while (0)

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

void cmd_max_skills() { TRACE_ONLY(F_CMD_MAX_SKILLS, cpp_cmd_max_skills()); }
void party_remove_player(Player *p, bool delete_obj) { TRACE_ONLY(F_REMOVE_PLAYER, cpp_party_remove_player(p, delete_obj)); }
void party_remove_all() { TRACE_ONLY(F_REMOVE_ALL, cpp_party_remove_all()); }
Character *Player::create(const vector3 *pos, const matrix *orient, const char *name, bool leader)
{
    TRACE_ONLY(F_CREATE, CPP(this)->cpp_create(pos, orient, name, leader));
}
void Player::init_from_character(Character *c) { TRACE_ONLY(F_INIT_FROM_CHARACTER, CPP(this)->cpp_init_from_character(c)); }
void party_set_leader(Player *p) { TRACE_ONLY(F_SET_LEADER, cpp_party_set_leader(p)); }
bool party_remove_member(const char *name) { TRACE_ONLY(F_REMOVE_MEMBER, cpp_party_remove_member(name)); }
Player *party_add_member(const char *name) { TRACE_ONLY(F_ADD_MEMBER, cpp_party_add_member(name)); }
// party_lists_atexit_cleanup: static in the unit; in this build the C++ party_lists_init registers the C++ one.

// ---- The check-mode functions: read only ----------------------------------------------------------------------------

bool Player::is_leader() { CK_PURE(F_IS_LEADER, bool, rg_ck_i, rs_player_is_leader(this), CPP(this)->cpp_is_leader()); }
bool Player::skill_unlocked(int skill)
{
    CK_PURE(F_SKILL_UNLOCKED, bool, rg_ck_i, rs_player_skill_unlocked(this, skill), CPP(this)->cpp_skill_unlocked(skill));
}
int Player::skill_unlocked_at_level(int skill)
{
    CK_PURE(F_SKILL_UNLOCKED_AT_LEVEL, int, rg_ck_i, rs_player_skill_unlocked_at_level(this, skill),
            CPP(this)->cpp_skill_unlocked_at_level(skill));
}
Player *player_from_handle(int handle)
{
    CK_PURE(F_FROM_HANDLE, Player *, rg_ck_p, rs_player_from_handle(handle), cpp_player_from_handle(handle));
}
int party_count_active() { CK_PURE(F_COUNT_ACTIVE, int, rg_ck_i, rs_party_count_active(), cpp_party_count_active()); }

// ---- The check-mode functions that write ----------------------------------------------------------------------------

Player *player_alloc_slot()
{
    NESTED(F_ALLOC_SLOT, cpp_player_alloc_slot());
    rg_check c;
    ck_begin(&c, F_ALLOC_SLOT);
    add_records();
    RG_SNAP_VAR(&snap, player_input);
    ck_save();
    Player *r = rs_player_alloc_slot();
    ck_mid(&c);
    Player *k = cpp_player_alloc_slot();
    rg_ck_p(&c, "result", r, k);
    ck_end(&c);
    return k;
}
void player_clear_handle_of(int handle)
{
    NESTED(F_CLEAR_HANDLE_OF, cpp_player_clear_handle_of(handle));
    rg_check c;
    ck_begin(&c, F_CLEAR_HANDLE_OF);
    add_records();
    ck_save();
    rs_player_clear_handle_of(handle);
    ck_mid(&c);
    cpp_player_clear_handle_of(handle);
    ck_end(&c);
}
void Player::input_reset()
{
    NESTED(F_INPUT_RESET, CPP(this)->cpp_input_reset());
    rg_check c;
    ck_begin(&c, F_INPUT_RESET);
    RG_SNAP_VAR(&snap, player_input);
    ck_save();
    rs_player_input_reset(this);
    ck_mid(&c);
    CPP(this)->cpp_input_reset();
    ck_end(&c);
}
void Player::set_ai_control(bool on)
{
    NESTED(F_SET_AI_CONTROL, CPP(this)->cpp_set_ai_control(on));
    rg_check c;
    ck_begin(&c, F_SET_AI_CONTROL);
    add_member_state(this);
    ck_save();
    rs_player_set_ai_control(this, on);
    ck_mid(&c);
    CPP(this)->cpp_set_ai_control(on);
    ck_end(&c);
}
bool Player::make_leader()
{
    NESTED(F_MAKE_LEADER, CPP(this)->cpp_make_leader());
    rg_check c;
    ck_begin(&c, F_MAKE_LEADER);
    add_member_state(this);
    ck_save();
    bool r = rs_player_make_leader(this);
    ck_mid(&c);
    bool k = CPP(this)->cpp_make_leader();
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}
bool Player::drop_leader()
{
    NESTED(F_DROP_LEADER, CPP(this)->cpp_drop_leader());
    rg_check c;
    ck_begin(&c, F_DROP_LEADER);
    add_member_state(this);
    ck_save();
    bool r = rs_player_drop_leader(this);
    ck_mid(&c);
    bool k = CPP(this)->cpp_drop_leader();
    rg_ck_i(&c, "result", r, k);
    ck_end(&c);
    return k;
}
void party_lists_init()
{
    NESTED(F_LISTS_INIT, cpp_party_lists_init());
    rg_check c;
    ck_begin(&c, F_LISTS_INIT);
    add_records();
    RG_SNAP_VAR(&snap, party_lists_initialized);
    RG_SNAP_VAR(&snap, party_leader);
    RG_SNAP_VAR(&snap, cur_character);
    ck_save();
    atexit_requests = 0;
    atexit_capture = true;
    rs_party_lists_init();
    atexit_capture = false;
    ck_mid(&c);
    cpp_party_lists_init();
    rg_ck_i(&c, "atexit requests", atexit_requests, 1);
    ck_end(&c);
}
void player_start_skill_cooldown(Character *ch, int skill)
{
    NESTED(F_START_SKILL_COOLDOWN, cpp_player_start_skill_cooldown(ch, skill));
    rg_check c;
    ck_begin(&c, F_START_SKILL_COOLDOWN);
    Player *p = cpp_player_from_handle(ch->handle);
    if (p)
        rg_snap_add(&snap, "skill_cooldown[skill]", &p->skill_cooldown[skill], sizeof p->skill_cooldown[0]);
    ck_save();
    rs_player_start_skill_cooldown(ch, skill);
    ck_mid(&c);
    cpp_player_start_skill_cooldown(ch, skill);
    ck_end(&c);
}
void party_sort_by_species()
{
    NESTED(F_SORT_BY_SPECIES, cpp_party_sort_by_species());
    rg_check c;
    ck_begin(&c, F_SORT_BY_SPECIES);
    add_records();
    ck_save();
    rs_party_sort_by_species();
    ck_mid(&c);
    cpp_party_sort_by_species();
    ck_end(&c);
}

#endif // RUST_PLAYER_CHECK

#endif // RUST_PLAYER
