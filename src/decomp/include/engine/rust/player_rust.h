// engine/rust/player_rust.h - the Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/player.md, 2026-12-14):
// the party unit (game/player.cpp) also written in Rust (src/rust/pathfinding/src/player.rs), for the 64-bit player
// build only. Not original source. Used only with RUST_PLAYER (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_PLAYER each of the unit's 23 functions (all but the static initialisers: the GameTimer constructors of
// the party records and the ccmd_max_skills constructor) sits in a window that renames its definition to
// cpp_<name>; the Player members become members of Player_pl_cpp below (the shared window device,
// src/rust/notes/README.md): a struct derived from Player with no data of its own, called by the glue as
// RG_CPP_REF(Player_pl_cpp, this). The calls inside the bodies keep the public names, which
// modern/rust_player.cpp defines (forwarding to the Rust export rs_<name>, or with RUST_PLAYER_CHECK running both
// sides for the check-mode functions). party_lists_atexit_cleanup is static in the unit and is not renamed: the C++
// party_lists_init registers the C++ one, the Rust party_lists_init the Rust one.
//
// The data stays C++'s (party_list, player_free_list, player_list_other, Players, party_leader, summon_player,
// cur_character, cur_summon, party_lists_initialized, Max_skills, player_input, the four skill progression tables
// and their counts); the Rust reaches it by its plain names, and also reads game_flags, char_infos, skill_table,
// All_summons, mp_local_player, mp_player_list, obj_active_list, living_list, cur_level_index, hud_target_mode and the
// console globals. Every call out of the unit goes through the extern "C" shims rs_cb_pl_* of the glue, except
// sprintf and _stricmp, which the Rust calls in the C runtime directly. Player is a #[repr(C)] mirror in player.rs;
// Character, char_info, skill_info, ai_group and mp_player are read through byte offsets. The asserts below hold
// those numbers (64-bit), and player.rs carries the same ones.
#ifndef ENGINE_RUST_PLAYER_RUST_H
#define ENGINE_RUST_PLAYER_RUST_H

#include <stddef.h>
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Player) == 0x1a0 && offsetof(Player, next) == 0 && offsetof(Player, prev) == 8
              && offsetof(Player, char_info) == 0x10 && offsetof(Player, handle) == 0x14 && offsetof(Player, flags) == 0x18
              && offsetof(Player, mp_owner) == 0x20 && offsetof(Player, num_progression) == 0x30
              && offsetof(Player, progression) == 0x38 && offsetof(Player, skill_cooldown) == 0x40
              && offsetof(Player, lent_max_hp) == 0x190 && offsetof(Player, skill_points) == 0x194
              && offsetof(Player, skill_cap) == 0x198 && offsetof(Player, default_chain) == 0x19c
              && sizeof(GameTimer) == 4 && sizeof(skill_progression) == 12,
              "player_rust: Player");
static_assert(offsetof(Character, next) == 0x8 && offsetof(Character, prev) == 0x10 && offsetof(Character, handle) == 0x90
              && offsetof(Character, live_next) == 0x330 && offsetof(Character, live_prev) == 0x338
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, ai.flags) == 0x3a0 && offsetof(Character, ai.group) == 0x510
              && offsetof(Character, hp) == 0x65c && offsetof(Character, ap) == 0x662 && offsetof(Character, level) == 0x664
              && offsetof(Character, skill) == 0x678 && offsetof(Character, info) == 0x788,
              "player_rust: Character");
static_assert(sizeof(char_info) == 0x488 && offsetof(char_info, species) == 0x20, "player_rust: char_info");
static_assert(sizeof(skill_info) == 0x48 && offsetof(skill_info, recovery) == 0xc, "player_rust: skill_info");
static_assert(offsetof(ai_group, leader) == 0x48, "player_rust: ai_group");
static_assert(offsetof(mp_player, next) == 0 && offsetof(mp_player, object) == 0x30, "player_rust: mp_player");
static_assert(offsetof(obj, next) == 0x8 && offsetof(obj, prev) == 0x10, "player_rust: obj");
#pragma clang diagnostic pop
#endif

// The function order of the counters (address order); the Rust's C_* constants follow it.
#define RS_PL_COUNT 23

// The C++ bodies of the members (the window device).
struct Player_pl_cpp : Player {
    void cpp_input_reset();
    void cpp_set_ai_control(bool on);
    Character *cpp_create(const vector3 *pos, const matrix *orient, const char *name, bool leader);
    bool cpp_make_leader();
    bool cpp_drop_leader();
    bool cpp_is_leader();
    bool cpp_skill_unlocked(int skill);
    int cpp_skill_unlocked_at_level(int skill);
    void cpp_init_from_character(Character *c);
};

// The C++ bodies of the free functions (the unit under RUST_PLAYER).
void cpp_cmd_max_skills();
Player *cpp_player_alloc_slot();
void cpp_player_clear_handle_of(int handle);
void cpp_party_remove_player(Player *p, bool delete_obj);
void cpp_party_remove_all();
void cpp_party_lists_init();
void cpp_party_set_leader(Player *p);
Player *cpp_player_from_handle(int handle);
void cpp_player_start_skill_cooldown(Character *c, int skill);
bool cpp_party_remove_member(const char *name);
Player *cpp_party_add_member(const char *name);
void cpp_party_sort_by_species();
int cpp_party_count_active();

// The Rust exports (src/rust/pathfinding/src/player.rs).
extern "C" {
extern unsigned long long rs_player_counters[RS_PL_COUNT];
void rs_cmd_max_skills();
Player *rs_player_alloc_slot();
void rs_player_clear_handle_of(int handle);
void rs_party_remove_player(Player *p, bool delete_obj);
void rs_party_remove_all();
void rs_player_input_reset(Player *self);
void rs_player_set_ai_control(Player *self, bool on);
Character *rs_player_create(Player *self, const vector3 *pos, const matrix *orient, const char *name, bool leader);
bool rs_player_make_leader(Player *self);
bool rs_player_drop_leader(Player *self);
bool rs_player_is_leader(Player *self);
bool rs_player_skill_unlocked(Player *self, int skill);
int rs_player_skill_unlocked_at_level(Player *self, int skill);
void rs_player_init_from_character(Player *self, Character *c);
void rs_party_lists_init();
void rs_party_lists_atexit_cleanup();
void rs_party_set_leader(Player *p);
Player *rs_player_from_handle(int handle);
void rs_player_start_skill_cooldown(Character *c, int skill);
bool rs_party_remove_member(const char *name);
Player *rs_party_add_member(const char *name);
void rs_party_sort_by_species();
int rs_party_count_active();
}

#endif
