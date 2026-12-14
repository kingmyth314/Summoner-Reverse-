// engine/rust/ai_rust.h - the Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/ai.md, 2026-12-14): the
// AI unit (game/ai.cpp) also written in Rust (src/rust/pathfinding/src/ai.rs), for the 64-bit player build only. Not
// original source. Used only with RUST_AI (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_AI each of the unit's 80 ported functions sits in a window that renames its definition to cpp_<name>; the
// calls inside the bodies keep the public names, which modern/rust_ai.cpp defines (forwarding to the Rust export
// rs_ai_<name>, or with RUST_AI_CHECK running both sides for the check-mode functions). The 73 ai_state members become
// members of ai_state_ai_cpp below (the shared window device, src/rust/notes/README.md): a struct derived from
// ai_state with no data of its own; the glue calls them as RG_CPP_REF(ai_state_ai_cpp, this). Two windows (go_idle,
// path_find_new) close before the body's brace, because the body names the function on another object or the class
// in a local's type (src/rust/notes/ai.md, "The windows").
//
// The globals stay C++'s; the Rust reaches them by their plain names. Everything the Rust calls in other C++ goes
// through the extern "C" shims rs_cb_ai_* in modern/rust_ai.cpp. The Rust reads Character, ai_state, ai_goal,
// char_info, ai_path, obj, Player, mp_player, effect_object, vfx_instance, vfx_base and ai_profile through byte
// offsets; the asserts below hold those numbers (64-bit), and ai.rs carries the same ones.
#ifndef ENGINE_RUST_AI_RUST_H
#define ENGINE_RUST_AI_RUST_H

#include <stddef.h>
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "engine/effects/fx.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/math/matrix.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Character) == 0x828 && offsetof(Character, next) == 0x8 && offsetof(Character, type) == 0x18
              && offsetof(Character, pos) == 0x1c && offsetof(Character, last_pos) == 0x28
              && offsetof(Character, centre_offset) == 0x34 && offsetof(Character, start_navpoint) == 0x40
              && offsetof(Character, orient) == 0x48 && offsetof(Character, last_orient) == 0x6c
              && offsetof(Character, handle) == 0x90 && offsetof(Character, obj_flags) == 0x94
              && offsetof(Character, live_next) == 0x330 && offsetof(Character, flags) == 0x340
              && offsetof(Character, ai) == 0x348 && offsetof(Character, frametime) == 0x674
              && offsetof(Character, ground_lobj) == 0x6ec && offsetof(Character, ground_face) == 0x6ee
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, stance_blend) == 0x6f8
              && offsetof(Character, forward_speed) == 0x6fc && offsetof(Character, velocity) == 0x700
              && offsetof(Character, loco_blend) == 0x70c && offsetof(Character, target_speed) == 0x710
              && offsetof(Character, slowdown_rate) == 0x714 && offsetof(Character, run_speed) == 0x718
              && offsetof(Character, walk_speed) == 0x71c && offsetof(Character, cur_anim) == 0x730
              && offsetof(Character, cur_move) == 0x738 && offsetof(Character, cutscene_object) == 0x744
              && offsetof(Character, mount_link) == 0x74c && offsetof(Character, info) == 0x788
              && offsetof(Character, prop_tag) == 0x790 && offsetof(Character, default_prop_tag) == 0x794,
              "ai_rust: Character");
static_assert(sizeof(matrix) == 0x24 && offsetof(matrix, fvec) == 0x18, "ai_rust: matrix");
static_assert(offsetof(char_info, species) == 0x20 && offsetof(char_info, size) == 0xe4
              && offsetof(char_info, alert_sound) + offsetof(sound_ref, handle) == 0x148
              && offsetof(char_info, num_target_points) == 0x220 && sizeof(((char_info *)0)->num_target_points) == 2
              && offsetof(char_info, detection_range) == 0x2c4 && offsetof(char_info, flags) == 0x300
              && offsetof(char_info, head_height) == 0x308, "ai_rust: char_info");
static_assert(sizeof(ai_state) == 0x260 && offsetof(ai_state, mode) == 0 && offsetof(ai_state, submode) == 4
              && offsetof(ai_state, prev_mode) == 8 && offsetof(ai_state, prev_submode) == 0xc
              && offsetof(ai_state, pending_mode) == 0x10 && offsetof(ai_state, pending_submode) == 0x14
              && offsetof(ai_state, combat_style) == 0x18 && offsetof(ai_state, timer) == 0x1c
              && offsetof(ai_state, priority) == 0x38 && offsetof(ai_state, timer3c) == 0x3c
              && offsetof(ai_state, timer44) == 0x44 && offsetof(ai_state, owner) == 0x50
              && offsetof(ai_state, flags) == 0x58 && offsetof(ai_state, travel_dest) == 0x5c
              && offsetof(ai_state, target) == 0x68 && offsetof(ai_state, prev_target) == 0x6c
              && offsetof(ai_state, _unk7c) == 0x84 && offsetof(ai_state, handle_slot) == 0x88
              && offsetof(ai_state, mode_target) == 0x8c && offsetof(ai_state, _unk88) == 0x90
              && offsetof(ai_state, goals) == 0x98 && offsetof(ai_state, cur_goal) == 0x1b0
              && offsetof(ai_state, emerge_move) == 0x1b4 && offsetof(ai_state, _unk198) == 0x1b8
              && offsetof(ai_state, timer19c) == 0x1bc && offsetof(ai_state, disable_timer) == 0x1c0
              && offsetof(ai_state, disable_ms) == 0x1c4 && offsetof(ai_state, group) == 0x1c8
              && offsetof(ai_state, _unk1ac) == 0x1d0 && offsetof(ai_state, attackers) == 0x1d4
              && offsetof(ai_state, attack_point_users) == 0x1fc && offsetof(ai_state, path_started) == 0x21c
              && offsetof(ai_state, path_step) == 0x224 && offsetof(ai_state, _unk204) == 0x228
              && offsetof(ai_state, perception_timer) == 0x22c && offsetof(ai_state, path) == 0x238
              && offsetof(ai_state, path_start) == 0x240 && offsetof(ai_state, _unk220) == 0x24c
              && offsetof(ai_state, timer224) == 0x250 && offsetof(ai_state, path_timer_a) == 0x254
              && offsetof(ai_state, path_timer_b) == 0x258 && offsetof(ai_state, path_flags) == 0x25c,
              "ai_rust: ai_state");
static_assert(sizeof(ai_state::ai_attacker) == 8 && offsetof(ai_state::ai_attacker, timer) == 4 && sizeof(GameTimer) == 4
              && sizeof(ai_goal) == 0x38 && offsetof(ai_goal, flags) == 4 && offsetof(ai_goal, id) == 8
              && offsetof(ai_goal, time) == 0xc && offsetof(ai_goal, priority) == 0x10 && offsetof(ai_goal, pos) == 0x14
              && offsetof(ai_goal, layer) == 0x20 && offsetof(ai_goal, spell) == 0x24 && offsetof(ai_goal, target) == 0x28
              && offsetof(ai_goal, arg) == 0x2c && offsetof(ai_goal, path) == 0x30, "ai_rust: ai_attacker / ai_goal");
static_assert(offsetof(ai_path, pos) == 0 && offsetof(ai_path, layer) == 0xc && offsetof(ai_path, next) == 0x28
              && offsetof(obj, type) == 0x18 && offsetof(obj, next) == 0x8 && sizeof(vector3) == 12,
              "ai_rust: ai_path / obj");
static_assert(offsetof(Player, mp_owner) == 0x20 && offsetof(mp_player, flags) == 0x18
              && offsetof(mp_player, move_update_timer) == 0x70, "ai_rust: Player / mp_player");
static_assert(offsetof(effect_object, instance) == 0xb8 && offsetof(vfx_instance, id_bits) == 0
              && offsetof(vfx_base, num_frames) == 0x12 && sizeof(((vfx_base *)0)->num_frames) == 2,
              "ai_rust: effect_object / vfx");
static_assert(sizeof(ai_profile) == 0x50 && offsetof(ai_profile, avg) == 4 && offsetof(ai_profile, timer) == 0x28
              && offsetof(ai_profile, acc) == 0x2c && offsetof(ai_prof_counters, path_us) == 0
              && offsetof(ai_prof_counters, do_frame_us) == 4 && offsetof(ai_prof_counters, frame_us) == 8
              && offsetof(ai_prof_counters, frame_b_us) == 0xc && offsetof(ai_prof_counters, frame_c_us) == 0x10
              && offsetof(ai_prof_counters, think_a_us) == 0x14 && offsetof(ai_prof_counters, think_b_us) == 0x18
              && offsetof(ai_prof_counters, think_c_us) == 0x1c && offsetof(ai_prof_counters, think_d_us) == 0x20,
              "ai_rust: ai_profile");
static_assert(sizeof(cast_effect_track) == 0xc && sizeof(ai_species_style) == 8, "ai_rust: tracks / styles");
#pragma clang diagnostic pop
#endif

// The 73 ai_state members' C++ bodies (game/ai.cpp under RUST_AI).
struct ai_state_ai_cpp : ai_state {
    void cpp_call_for_help();
    void cpp_init();
    void cpp_shutdown();
    void cpp_reset();
    void cpp_reset_party_member();
    int  cpp_count_attack_slots_used();
    void cpp_attack_slot_direction(vector3 *out, int slot);
    int  cpp_pick_attack_slot(Character *attacker);
    void cpp_claim_attack_slot(Character *self, Character *attacker, int ms, int slot);
    void cpp_offset_point_sideways(const vector3 *pos, const vector3 *offset);
    bool cpp_is_traveling_sub0();
    bool cpp_is_traveling_sub1();
    bool cpp_is_following_leader();
    bool cpp_is_combat_e_or_sneak_attack();
    bool cpp_is_attacking();
    bool cpp_is_combat_sub10();
    bool cpp_is_combat_sub16_17();
    bool cpp_is_combat_sub16();
    bool cpp_is_casting();
    bool cpp_is_combat_sub11();
    bool cpp_is_mode(int m, int sub);
    int  cpp_set_mode(int new_mode, int new_sub);
    int  cpp_get_mode();
    void cpp_set_18(int style);
    int  cpp_get_combat_style();
    bool cpp_path_get_destination(vector3 *out);
    int  cpp_count_engaged_attackers(bool ignore_goals);
    int  cpp_count_attackers();
    bool cpp_can_backstab_target(Character *t);
    void cpp_go_inactive();
    void cpp_go_idle();
    void cpp_go_mount_idle();
    void cpp_begin_emerge();
    void cpp_class_die();
    void cpp_travel_to_xyz(vector3 dest);
    void cpp_travel_to_point(vector3 *pos, int n);
    void cpp_path_begin();
    ai_path *cpp_set_path(vector3 *start, ai_path *p);
    ai_path *cpp_path_find_new(vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias);
    ai_path *cpp_path_find_append(vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias);
    int  cpp_path_to(vector3 *from, int from_layer, vector3 *to, int to_layer, int unused, int size, bool append,
                     bool keep_flag);
    int  cpp_add_travel(vector3 *pos, int layer, int priority, bool walk);
    int  cpp_add_attack(Character *t, int priority);
    int  cpp_set_combat_mode_goal(bool on, int priority);
    int  cpp_add_cast_spell(int spell, int priority);
    int  cpp_add_cast_at_target(int spell, Character *t, int priority);
    int  cpp_add_cast_at_point(int spell, vector3 *pos, int layer, int priority);
    int  cpp_add_move_to(vector3 *pos, int layer, bool walk, int priority);
    int  cpp_add_move_to_timed(vector3 *pos, int layer, float f, bool walk, int ms);
    int  cpp_add_skill_from_behind(Character *t, int priority);
    int  cpp_knock_down_local(int ms);
    void cpp_knock_down(int ms);
    int  cpp_disable_2f_local();
    void cpp_disable_2f();
    void cpp_disable_31();
    int  cpp_add_hide();
    int  cpp_add_sneak();
    void cpp_attack_target(Character *t);
    void cpp_attack_target_sub10(Character *t);
    void cpp_net_attack_target(Character *t);
    void cpp_start_travel(bool walk);
    void cpp_charge_target(Character *t);
    void cpp_travel_to_current_dest();
    void cpp_enter_sneaking();
    void cpp_enter_hiding(int enter);
    int  cpp_save(ubyte *out);
    int  cpp_load(const ubyte *in);
    void cpp_enter_combat();
    bool cpp_is_disabled_2c();
    bool cpp_is_knocked_down();
    bool cpp_is_disabled_2e();
    bool cpp_is_disabled_any();
    bool cpp_can_be_knocked_down();
};

// The seven free functions' C++ bodies.
void cpp_ai_frame(Character *c);
bool cpp_ai_update_perception(Character *c);
void cpp_ai_global_init();
void cpp_ai_do_frame();
void cpp_cast_effect_tracks_reset();
void cpp_cast_effect_track_add(int spell, int handle);
int  cpp_cast_effect_track_count();

// The Rust exports (src/rust/pathfinding/src/ai.rs). The members take the ai_state first.
extern "C" {
void rs_ai_call_for_help(ai_state *s);
void rs_ai_init(ai_state *s);
void rs_ai_shutdown(ai_state *s);
void rs_ai_reset(ai_state *s);
void rs_ai_reset_party_member(ai_state *s);
int  rs_ai_count_attack_slots_used(ai_state *s);
void rs_ai_attack_slot_direction(ai_state *s, vector3 *out, int slot);
int  rs_ai_pick_attack_slot(ai_state *s, Character *attacker);
void rs_ai_claim_attack_slot(ai_state *s, Character *self, Character *attacker, int ms, int slot);
void rs_ai_offset_point_sideways(ai_state *s, const vector3 *pos, const vector3 *offset);
void rs_ai_frame(Character *c);
bool rs_ai_update_perception(Character *c);
bool rs_ai_is_traveling_sub0(ai_state *s);
bool rs_ai_is_traveling_sub1(ai_state *s);
bool rs_ai_is_following_leader(ai_state *s);
bool rs_ai_is_combat_e_or_sneak_attack(ai_state *s);
bool rs_ai_is_attacking(ai_state *s);
bool rs_ai_is_combat_sub10(ai_state *s);
bool rs_ai_is_combat_sub16_17(ai_state *s);
bool rs_ai_is_combat_sub16(ai_state *s);
bool rs_ai_is_casting(ai_state *s);
bool rs_ai_is_combat_sub11(ai_state *s);
bool rs_ai_is_mode(ai_state *s, int m, int sub);
int  rs_ai_set_mode(ai_state *s, int new_mode, int new_sub);
int  rs_ai_get_mode(ai_state *s);
void rs_ai_set_18(ai_state *s, int style);
int  rs_ai_get_combat_style(ai_state *s);
bool rs_ai_path_get_destination(ai_state *s, vector3 *out);
int  rs_ai_count_engaged_attackers(ai_state *s, bool ignore_goals);
int  rs_ai_count_attackers(ai_state *s);
bool rs_ai_can_backstab_target(ai_state *s, Character *t);
void rs_ai_go_inactive(ai_state *s);
void rs_ai_go_idle(ai_state *s);
void rs_ai_go_mount_idle(ai_state *s);
void rs_ai_begin_emerge(ai_state *s);
void rs_ai_class_die(ai_state *s);
void rs_ai_travel_to_xyz(ai_state *s, const vector3 *dest);
void rs_ai_travel_to_point(ai_state *s, const vector3 *pos, int n);
void rs_ai_path_begin(ai_state *s);
ai_path *rs_ai_set_path(ai_state *s, const vector3 *start, ai_path *p);
ai_path *rs_ai_path_find_new(ai_state *s, vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias);
ai_path *rs_ai_path_find_append(ai_state *s, vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias);
int  rs_ai_path_to(ai_state *s, vector3 *from, int from_layer, vector3 *to, int to_layer, int unused, int size, bool append,
                   bool keep_flag);
int  rs_ai_add_travel(ai_state *s, vector3 *pos, int layer, int priority, bool walk);
int  rs_ai_add_attack(ai_state *s, Character *t, int priority);
int  rs_ai_set_combat_mode_goal(ai_state *s, bool on, int priority);
int  rs_ai_add_cast_spell(ai_state *s, int spell, int priority);
int  rs_ai_add_cast_at_target(ai_state *s, int spell, Character *t, int priority);
int  rs_ai_add_cast_at_point(ai_state *s, int spell, vector3 *pos, int layer, int priority);
int  rs_ai_add_move_to(ai_state *s, vector3 *pos, int layer, bool walk, int priority);
int  rs_ai_add_move_to_timed(ai_state *s, vector3 *pos, int layer, float f, bool walk, int ms);
int  rs_ai_add_skill_from_behind(ai_state *s, Character *t, int priority);
int  rs_ai_knock_down_local(ai_state *s, int ms);
void rs_ai_knock_down(ai_state *s, int ms);
int  rs_ai_disable_2f_local(ai_state *s);
void rs_ai_disable_2f(ai_state *s);
void rs_ai_disable_31(ai_state *s);
int  rs_ai_add_hide(ai_state *s);
int  rs_ai_add_sneak(ai_state *s);
void rs_ai_attack_target(ai_state *s, Character *t);
void rs_ai_attack_target_sub10(ai_state *s, Character *t);
void rs_ai_net_attack_target(ai_state *s, Character *t);
void rs_ai_start_travel(ai_state *s, bool walk);
void rs_ai_charge_target(ai_state *s, Character *t);
void rs_ai_travel_to_current_dest(ai_state *s);
void rs_ai_enter_sneaking(ai_state *s);
void rs_ai_enter_hiding(ai_state *s, int enter);
int  rs_ai_save(ai_state *s, ubyte *out);
int  rs_ai_load(ai_state *s, const ubyte *in);
void rs_ai_global_init();
void rs_ai_do_frame();
void rs_ai_enter_combat(ai_state *s);
bool rs_ai_is_disabled_2c(ai_state *s);
bool rs_ai_is_knocked_down(ai_state *s);
bool rs_ai_is_disabled_2e(ai_state *s);
bool rs_ai_is_disabled_any(ai_state *s);
bool rs_ai_can_be_knocked_down(ai_state *s);
void rs_ai_cast_effect_tracks_reset();
void rs_ai_cast_effect_track_add(int spell, int handle);
int  rs_ai_cast_effect_track_count();

// One Rust call counter per function, in address order (the glue's names follow it), then the event counter.
#define RS_AI_FUNCS 80
#define RS_AI_COUNTERS 81
extern unsigned long long rs_ai_counters[RS_AI_COUNTERS];
}

#endif
