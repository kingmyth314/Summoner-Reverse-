// engine/rust/boss_ai_rust.h - the Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/boss_ai.md,
// 2026-12-14): the shared boss unit (game/boss_ai.cpp) also written in Rust (src/rust/pathfinding/src/boss_ai.rs), for
// the 64-bit player build only. Not original source. Used only with RUST_BOSS_AI (tools/link-build.mjs --rust /
// --rust-check, clang x64) and by tools/rust-boss_ai-difftest.mjs.
//
// With RUST_BOSS_AI each of the unit's 57 ported functions (all but boss_ai_parse_table, which keeps a File and a
// TextFile with destructors, and the static initialiser) sits in a window that renames its definition to
// cpp_<name>; the calls inside the bodies keep the public names, which modern/rust_boss_ai.cpp defines. The nine
// ai_state members become members of ai_state_ba_cpp below (the window device of src/rust/notes/README.md).
//
// The data stays C++'s. The Rust reaches it through one table of addresses, rs_ba_refs (defined in the glue): most of
// the bosses' variables are macros onto fields of their state objects (tiger_stage is tiger.stage), which Rust cannot
// name. Every call out of the unit goes through the extern "C" shims rs_cb_ba_* of the glue. The Rust reads Character,
// ai_state, living_combat, char_info, pf_graph, ai_group and Player through byte offsets; the asserts below hold them.
#ifndef ENGINE_RUST_BOSS_AI_RUST_H
#define ENGINE_RUST_BOSS_AI_RUST_H

#include <stddef.h>
#include "engine/ai/boss_ai.h"
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "summoner/player/player.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Character) == 0x828 && offsetof(Character, type) == 0x18 && offsetof(Character, pos) == 0x1c
              && offsetof(Character, orient) == 0x48 && offsetof(Character, handle) == 0x90
              && offsetof(Character, obj_flags) == 0x94 && offsetof(Character, instance) == 0x328
              && offsetof(Character, live_next) == 0x330 && offsetof(Character, flags) == 0x340
              && offsetof(Character, ai) == 0x348 && offsetof(Character, frametime) == 0x674
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, mount_link) == 0x74c
              && offsetof(Character, mount_flags) == 0x750 && offsetof(Character, info) == 0x788,
              "boss_ai_rust: Character");
static_assert(offsetof(ai_state, attack_range) == 0x34 && offsetof(ai_state, owner) == 0x50
              && offsetof(ai_state, target) == 0x68 && offsetof(ai_state, _unk7c) == 0x84
              && offsetof(ai_state, group) == 0x1c8, "boss_ai_rust: ai_state");
static_assert(offsetof(living_combat, owner) == 0, "boss_ai_rust: living_combat");
static_assert(sizeof(char_info) == 0x488 && offsetof(char_info, species) == 0x20 && offsetof(char_info, attack_radius) == 0x44
              && offsetof(char_info, size) == 0xe4 && offsetof(char_info, num_target_points) == 0x220
              && offsetof(char_info, fov_range) == 0x2c0 && offsetof(char_info, alt_textures) == 0x310
              && offsetof(char_info, alt_parent) == 0x320, "boss_ai_rust: char_info");
static_assert(offsetof(alt_texture_set, bitmaps) == 0x2c && offsetof(alt_texture_set, count) == 0x68, "boss_ai_rust: alt_texture_set");
static_assert(sizeof(pf_graph) == 0x80 && offsetof(pf_graph, count) == 0 && offsetof(pf_graph, points) == 0x10
              && sizeof(pf_vis_node) == 0x40 && offsetof(pf_vis_node, pos) == 0, "boss_ai_rust: pf_graph");
static_assert(sizeof(ai_group) == 0x54 && offsetof(ai_group, count) == 0 && offsetof(ai_group, members) == 4, "boss_ai_rust: ai_group");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, handle) == 0x14, "boss_ai_rust: Player");
static_assert(sizeof(ai_target_query) == 0x28 && offsetof(ai_target_query, self) == 0 && offsetof(ai_target_query, candidate) == 8
              && offsetof(ai_target_query, _unk08) == 0x10 && offsetof(ai_target_query, result) == 0x18
              && offsetof(ai_target_query, best) == 0x20, "boss_ai_rust: ai_target_query");
static_assert(sizeof(boss_attack) == 0x20 && sizeof(boss_threat) == 0x18 && sizeof(boss_target) == 0x18
              && offsetof(boss_target, dist) == 8 && offsetof(boss_target, score) == 0xc && offsetof(boss_target, flags) == 0x10
              && sizeof(GameTimer) == 4 && sizeof(vector2) == 8, "boss_ai_rust: small records");
#pragma clang diagnostic pop
#endif

// The addresses of the C++ data the Rust reads and writes (modern/rust_boss_ai.cpp defines the one instance).
struct rs_ba_refs_t {
    Character *a_living_list;
    Player *a_party_list;
    Character **a_cur_character;
    int *a_game_flags;
    const char *a_level_filename;
    int *a_num_char_infos;
    char_info *a_char_infos;
    const float *a_size_heights;
    float *a_size_radii;
    GameTimer *a_sound_timer;
    int *a_lamp_glow_bitmap;
    pf_graph *a_pf_graphs;               // [PF_NUM_SIZES][PF_MAX_LAYERS]
    boss_attack **a_serpent_part_busy;   // [3]
    int *a_serpent_part_move;            // [3]
    int *a_serpent_handle;
    GameTimer *a_serpent_timer_attack;
    int *a_serpent_stage;
    int *a_tiger_stage;
    int *a_phoenix_stage;
    int *a_ghost_stage;
    // boss_get_threat_table's eleven tables, in its case order: Giant Salamanka, Tiger, Serpent, Phoenix, Ghost,
    // Titus, Pyrul, Murod Oni, Murod, Evil Urath, Evil Joseph.
    boss_threat *a_threat[11];
    // The current-move pointers: Tiger, Phoenix, Ghost, Titus, Pyrul, Murod Oni, Evil Urath, Evil Joseph, Machival.
    boss_attack **a_cur_move[9];
};

// The nine ai_state members' C++ bodies (game/boss_ai.cpp under RUST_BOSS_AI).
struct ai_state_ba_cpp : ai_state {
    void cpp_boss_ai_unload();
    void cpp_boss_ai_load();
    void cpp_boss_ai_check_stage();
    void cpp_boss_ai_idle_dispatch();
    void cpp_boss_ai_frame();
    void cpp_boss_threat_decay();
    float cpp_boss_turn_rate_override();
    int cpp_boss_get_attack_move_id();
    void cpp_boss_get_move_range(float *min, float *max);
};

// The free functions' C++ bodies.
bool cpp_boss_cast_special_dispatch(Character *c, int anim);
void cpp_boss_attack_trigger_dispatch(Character *boss, Character *target);
bool cpp_boss_move_target_in_range(Character *boss, Character *target, boss_attack *move);
bool cpp_boss_move_in_range_dispatch(Character *boss, Character *target);
bool cpp_boss_attack_stuns_dispatch(int species);
bool cpp_boss_attack_knocks_down_dispatch(int species);
boss_threat *cpp_boss_get_threat_table(Character *boss);
void cpp_boss_threat_add(Character *boss, float amount, int attacker, int flag);
bool cpp_species_is_boss(int species);
float cpp_charinfo_boss_height(char_info *info);
float cpp_charinfo_boss_radius(char_info *info);
bool cpp_boss_stage_attack_enabled_dispatch(int species, int index);
void cpp_boss_anim_remap_in(Character *c, int *anims);
void cpp_boss_anim_remap_out(Character *c, int *anims);
int cpp_charinfo_index_from_species(int species);
bool cpp_boss_ensure_mount(Character *boss);
void cpp_boss_mount_pick_flee_point(Character *mount, vector3 *out);
void cpp_boss_release_mount(Character *rider);
int cpp_character_target_point_count(Character *c);
void cpp_boss_counter_hit_dispatch(Character *attacker, Character *defender);
void cpp_boss_set_ride_anims(Character *c);
void cpp_boss_script_hook_stub(Character *c);
void cpp_boss_set_foot_anims(Character *c);
void cpp_boss_dismount_dispatch(Character *c);
bool cpp_boss_species_mounted_stage(int species);
bool cpp_species_is_boss_b(int species);
void cpp_boss_ai_do_frame_hook(Character *c);
void cpp_boss_clear_current_move(Character *c);
bool cpp_boss_get_attack_range(Character *c, float *out);
bool cpp_serpent_part_on_hit(Character *c);
bool cpp_character_is_serpent_part(Character *c);
bool cpp_boss_attack_test_dispatch(living_combat *lc);
bool cpp_boss_attack_resolve_dispatch(living_combat *lc);
bool cpp_character_is_not_boss(Character *c);
bool cpp_boss_move_trigger_dispatch(Character *c);
bool cpp_character_uses_pathfinding(Character *c);
bool cpp_boss_hook_dispatch_51_c1(Character *boss, Character *target);
int cpp_boss_threat_find(int handle, boss_threat *table);
void cpp_boss_target_filter_dispatch(Character *boss, boss_target *t);
int cpp_boss_target_list_build(Character *boss, boss_target *list, boss_threat *table);
int cpp_boss_target_list_pick(boss_target *list, int count, boss_threat *table, int cur_target, bool exclude_cur,
                              unsigned int mask);
void cpp_rider_unlink_mount(Character *rider);
int cpp_rand_int_range(int lo, int hi);
int cpp_rand_weighted_index(float *weights, int n);
void cpp_boss_rider_sound_timer_reset();
void cpp_boss_rider_random_sound(vector3 *pos);
void cpp_level_preload_effects();
void cpp_level_page_in_characters();

// The Rust exports (src/rust/pathfinding/src/boss_ai.rs). The members take the ai_state as `self_`.
extern "C" {
void rs_boss_ai_unload(ai_state *self_);
void rs_boss_ai_load(ai_state *self_);
void rs_boss_ai_check_stage(ai_state *self_);
void rs_boss_ai_idle_dispatch(ai_state *self_);
void rs_boss_ai_frame(ai_state *self_);
bool rs_boss_cast_special_dispatch(Character *c, int anim);
void rs_boss_attack_trigger_dispatch(Character *boss, Character *target);
bool rs_boss_move_target_in_range(Character *boss, Character *target, boss_attack *move);
bool rs_boss_move_in_range_dispatch(Character *boss, Character *target);
bool rs_boss_attack_stuns_dispatch(int species);
bool rs_boss_attack_knocks_down_dispatch(int species);
boss_threat *rs_boss_get_threat_table(Character *boss);
void rs_boss_threat_decay(ai_state *self_);
void rs_boss_threat_add(Character *boss, float amount, int attacker, int flag);
bool rs_species_is_boss(int species);
float rs_charinfo_boss_height(char_info *info);
float rs_charinfo_boss_radius(char_info *info);
bool rs_boss_stage_attack_enabled_dispatch(int species, int index);
void rs_boss_anim_remap_in(Character *c, int *anims);
void rs_boss_anim_remap_out(Character *c, int *anims);
float rs_boss_turn_rate_override(ai_state *self_);
int rs_charinfo_index_from_species(int species);
bool rs_boss_ensure_mount(Character *boss);
void rs_boss_mount_pick_flee_point(Character *mount, vector3 *out);
void rs_boss_release_mount(Character *rider);
int rs_boss_get_attack_move_id(ai_state *self_);
int rs_character_target_point_count(Character *c);
void rs_boss_counter_hit_dispatch(Character *attacker, Character *defender);
void rs_boss_set_ride_anims(Character *c);
void rs_boss_script_hook_stub(Character *c);
void rs_boss_set_foot_anims(Character *c);
void rs_boss_dismount_dispatch(Character *c);
bool rs_boss_species_mounted_stage(int species);
bool rs_species_is_boss_b(int species);
void rs_boss_ai_do_frame_hook(Character *c);
void rs_boss_clear_current_move(Character *c);
void rs_boss_get_move_range(ai_state *self_, float *min, float *max);
bool rs_boss_get_attack_range(Character *c, float *out);
bool rs_serpent_part_on_hit(Character *c);
bool rs_character_is_serpent_part(Character *c);
bool rs_boss_attack_test_dispatch(living_combat *lc);
bool rs_boss_attack_resolve_dispatch(living_combat *lc);
bool rs_character_is_not_boss(Character *c);
bool rs_boss_move_trigger_dispatch(Character *c);
bool rs_character_uses_pathfinding(Character *c);
bool rs_boss_hook_dispatch_51_c1(Character *boss, Character *target);
int rs_boss_threat_find(int handle, boss_threat *table);
void rs_boss_target_filter_dispatch(Character *boss, boss_target *t);
int rs_boss_target_list_build(Character *boss, boss_target *list, boss_threat *table);
int rs_boss_target_list_pick(boss_target *list, int count, boss_threat *table, int cur_target, bool exclude_cur,
                             unsigned int mask);
void rs_rider_unlink_mount(Character *rider);
int rs_rand_int_range(int lo, int hi);
int rs_rand_weighted_index(float *weights, int n);
void rs_boss_rider_sound_timer_reset();
void rs_boss_rider_random_sound(vector3 *pos);
void rs_level_preload_effects();
void rs_level_page_in_characters();

// One Rust call counter per function, in address order (the glue's names follow it), then the event counters.
#define RS_BA_FUNCTIONS 57
#define RS_BA_COUNTERS 60
extern unsigned long long rs_boss_ai_counters[RS_BA_COUNTERS];
extern const rs_ba_refs_t rs_ba_refs;
}

#endif
