// The Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/boss_ai.md, 2026-12-14): the glue of the module
// boss_ai (game/boss_ai.cpp, the shared boss code) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_BOSS_AI. Not original code.
//
// --rust (RUST_BOSS_AI): each of the unit's 57 public names forwards to the Rust export rs_<name>
// (src/rust/pathfinding/src/boss_ai.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not called.
// The Rust's call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_BOSS_AI_CHECK as well), with the shared helpers of engine/rust/rust_glue.h:
//   - the 20 trace-only functions run the C++ only: the per-boss load / unload / stage / idle / frame dispatchers
//     (AI modes, paths, spawns, sounds of every boss unit), the attack hooks that cast spells or deal damage
//     (cast_special, attack_trigger, counter_hit, attack_test, attack_resolve, serpent_part_on_hit), the anim-set
//     switches (set_ride_anims, set_foot_anims), the grab hooks (do_frame_hook), the tiger's move trigger
//     (move_trigger_mark), the mount creation and release (living_entity_create, add_move_to_timed), the rider
//     sound and the level page-in. Their test is the frame-by-frame state trace of the --rust build against the
//     plain build (docs/future/repeatable-runs.md) and tools/rust-boss_ai-difftest.mjs.
//   - the 37 check-mode functions run both sides, Rust first. Only the outermost entry compares (the depth guard
//     sends nested calls of this module straight to the C++ body, counted as C++ calls). The snapshot holds what the
//     function and its callees can write: the threat table, the boss state objects of the riders (tiger, serpent,
//     phoenix, ghost) or of every boss, the characters involved (rider and mount), the out-parameters, the target
//     list, the rand state; then return values and state are compared bytewise. Differences go to experimental.log
//     ("rust boss_ai: <name> differs ..."; the first 10 per function, then every 1000th).
//   Calls into other modules made by the check-mode functions (run twice, once per side): the four riders' anim
//   remaps and dismounts, their evaluate / filter functions, the Giant Salamanka's, Murod Oni's, Titus's and Pyrul's
//   read-only tests, ai_score_target (the ai_think module: writes only its query, on this side's stack),
//   living_from_handle, get_rider / get_mount, distance_between_edges, get_698, has_status / status_time_left
//   (read only), GameTimer::SetTimeout (the timer only) and frand (the rand state). A nested module that runs its
//   own check mode inside one side restores what it changed before returning, and its writes fall inside this
//   module's snapshot (the boss state objects, the characters), so both sides see the same world.
#ifdef RUST_BOSS_AI
#ifndef RUST_BOSS_AI_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/boss_ai.rs, the public names tools/retire-aliases/boss_ai.txt

// The snapshot of the widest check (every boss state object) is about 14 KB in the 64-bit build, three copies.
#define RG_SNAP_BYTES 65536
#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/boss_ai_rust.h"
#include "engine/objects/objects.h"
#include "engine/spells/spells.h"
#include "engine/effects/fx.h"
#include "engine/gamesound/gamesound.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/gr/gr.h"
#include "vsdk/snd/snd.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// The three folded rider dismounts (boss_ai.cpp declares them the same way).
void serpent_dismount(Character *c);
void tiger_dismount(Character *c);
void phoenix_dismount(Character *c);

enum {
    F_UNLOAD, F_LOAD, F_CHECK_STAGE, F_IDLE, F_FRAME, F_CAST_SPECIAL, F_ATTACK_TRIGGER, F_TARGET_IN_RANGE,
    F_IN_RANGE_DISPATCH, F_STUNS, F_KNOCKS_DOWN, F_THREAT_TABLE, F_THREAT_DECAY, F_THREAT_ADD, F_IS_BOSS, F_HEIGHT,
    F_RADIUS, F_STAGE_ATTACK, F_REMAP_IN, F_REMAP_OUT, F_TURN_RATE, F_INDEX_FROM_SPECIES, F_ENSURE_MOUNT, F_FLEE_POINT,
    F_RELEASE_MOUNT, F_MOVE_ID, F_TARGET_POINTS, F_COUNTER_HIT, F_RIDE_ANIMS, F_SCRIPT_HOOK, F_FOOT_ANIMS, F_DISMOUNT,
    F_MOUNTED_STAGE, F_IS_BOSS_B, F_DO_FRAME_HOOK, F_CLEAR_MOVE, F_MOVE_RANGE, F_ATTACK_RANGE, F_PART_ON_HIT,
    F_IS_SERPENT_PART, F_ATTACK_TEST, F_ATTACK_RESOLVE, F_IS_NOT_BOSS, F_MOVE_TRIGGER, F_USES_PATHFINDING, F_HOOK_51_C1,
    F_THREAT_FIND, F_TARGET_FILTER, F_LIST_BUILD, F_LIST_PICK, F_UNLINK_MOUNT, F_RAND_INT_RANGE, F_RAND_WEIGHTED,
    F_SOUND_TIMER_RESET, F_RANDOM_SOUND, F_PRELOAD_EFFECTS, F_PAGE_IN, F_COUNT
};
static_assert(F_COUNT == RS_BA_FUNCTIONS, "rust_boss_ai: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "boss_ai_unload", "boss_ai_load", "boss_ai_check_stage", "boss_ai_idle_dispatch", "boss_ai_frame",
    "boss_cast_special_dispatch", "boss_attack_trigger_dispatch", "boss_move_target_in_range",
    "boss_move_in_range_dispatch", "boss_attack_stuns_dispatch", "boss_attack_knocks_down_dispatch",
    "boss_get_threat_table", "boss_threat_decay", "boss_threat_add", "species_is_boss", "charinfo_boss_height",
    "charinfo_boss_radius", "boss_stage_attack_enabled_dispatch", "boss_anim_remap_in", "boss_anim_remap_out",
    "boss_turn_rate_override", "charinfo_index_from_species", "boss_ensure_mount", "boss_mount_pick_flee_point",
    "boss_release_mount", "boss_get_attack_move_id", "character_target_point_count", "boss_counter_hit_dispatch",
    "boss_set_ride_anims", "boss_script_hook_stub", "boss_set_foot_anims", "boss_dismount_dispatch",
    "boss_species_mounted_stage", "species_is_boss_b", "boss_ai_do_frame_hook", "boss_clear_current_move",
    "boss_get_move_range", "boss_get_attack_range", "serpent_part_on_hit", "character_is_serpent_part",
    "boss_attack_test_dispatch", "boss_attack_resolve_dispatch", "character_is_not_boss", "boss_move_trigger_dispatch",
    "character_uses_pathfinding", "boss_hook_dispatch_51_c1", "boss_threat_find", "boss_target_filter_dispatch",
    "boss_target_list_build", "boss_target_list_pick", "rider_unlink_mount", "rand_int_range", "rand_weighted_index",
    "boss_rider_sound_timer_reset", "boss_rider_random_sound", "level_preload_effects", "level_page_in_characters",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 0-19
    1, 1, 0, 1, 0, 1, 1, 0, 0, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0, 1, // 20-39
    0, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0,          // 40-56
};

// ---- The data the Rust reaches (boss_ai_rust.h, rs_ba_refs_t) ----------------------------------------------------

extern "C" {
extern const rs_ba_refs_t rs_ba_refs;
const rs_ba_refs_t rs_ba_refs = {
    &living_list, &party_list, &cur_character, &game_flags, level_filename, &num_char_infos, char_infos,
    character_size_heights, character_size_radii, &boss_rider_sound_timer, &lamp_glow_bitmap, &pf_graphs[0][0],
    &serpent_part_busy[0], &serpent_part_move[0], &serpent_handle, &serpent_timer_attack, &serpent_stage, &tiger_stage,
    &phoenix_stage, &ghost_stage,
    { giant_salamanka_threat_table, tiger_threat_table, serpent_threat_table, phoenix_threat_table,
      ghost_rider_threat_table, titus_threat_table, pyrul_threat_table, murod_oni_threat_table, murod_threat_table,
      evil_urath_threat_table, evil_joseph_threat_table },
    { &tiger_cur_move, &phoenix_cur_attack, &ghost_cur_move, &titus_current_move, &pyrul_cur_move,
      &murod_oni_current_move, &evil_urath_current_move, &evil_joseph_current_move, &machival_current_move },
};
}

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_BOSS_AI_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *rs_cb_ba_living_from_handle(int h) { return living_from_handle(h); }
Character *rs_cb_ba_get_rider(Character *c) { return c->get_rider(); }
Character *rs_cb_ba_get_mount(Character *c) { return c->get_mount(); }
float rs_cb_ba_distance_between_edges(Character *c, Character *o, bool a, int b) { return c->distance_between_edges(o, a, b); }
float rs_cb_ba_get_698(Character *c) { return c->get_698(); }
#endif
void rs_cb_ba_get_hit_by_spell(Character *c, int spell, int source) { c->get_hit_by_spell(spell, source, 0, 0, 0, 0, 0, 0); }
int rs_cb_ba_fx_create_spell_effect_at(int spell, int caster, int owner, int ms)
{
    return fx_create_spell_effect_at(spell, caster, owner, ms, NULL, NULL);
}
#ifndef RUST_BOSS_AI_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ba_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
void rs_cb_ba_timer_set_random(GameTimer *t, int lo, int hi) { t->SetRandomTimeout(lo, hi); }
bool rs_cb_ba_timer_elapsed(GameTimer *t) { return t->elapsed(); }
#endif
int rs_cb_ba_stricmp(const char *a, const char *b) { return _stricmp(a, b); }
Character *rs_cb_ba_living_entity_create(int type, int info, const vector3 *pos, const matrix *orient, bool a, int layer)
{
    return living_entity_create(type, info, pos, orient, a, layer, 0, 0, 0);
}
#ifndef RUST_BOSS_AI_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_ba_add_move_to_timed(ai_state *s, vector3 *pos, int layer, float f, bool walk, int ms)
{
    return s->add_move_to_timed(pos, layer, f, walk, ms);
}
float rs_cb_ba_vector2_len_sq(const vector2 *v) { return v->len_sq(); }
#endif
int rs_cb_ba_get_special_skill(living_combat *lc) { return lc->get_special_skill(); }
void rs_cb_ba_set_40(living_combat *lc, int n) { lc->set_40(n); }
bool rs_cb_ba_mp_is_client() { return MP_IS_CLIENT() ? true : false; }
#ifndef RUST_BOSS_AI_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ba_ai_score_target(ai_target_query *q, bool boss_list) { ai_score_target(q, boss_list); }
float rs_cb_ba_frand() { return frand(); }
int rs_cb_ba_sound_play_3d_at(int sound, const vector3 *pos) { return sound_play_3d_at(sound, pos); }
int rs_cb_ba_effects_load_preload_rfx() { return effects_load_preload_rfx(); }
void rs_cb_ba_page_in_textures(Character *c) { c->instance->page_in_textures(); }
void rs_cb_ba_gr_page_in(int bm, int flags) { gr_page_in(bm, flags); }
void rs_cb_ba_charinfo_page_in_sounds(char_info *info) { charinfo_page_in_sounds(info); }
int rs_cb_ba_snd_load(int handle, bool streamed) { return snd_load(handle, streamed); }
#endif

// The per-boss units, by their C names (one line each; the same list as boss_ai.rs's extern block).
#ifndef RUST_BOSS_AI_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ba_luminar_boss_load(ai_state *s) { s->luminar_boss_load(); }
void rs_cb_ba_tiger_boss_load(ai_state *s) { s->tiger_boss_load(); }
void rs_cb_ba_giant_salamanka_boss_load(ai_state *s) { s->giant_salamanka_boss_load(); }
void rs_cb_ba_serpent_boss_load(ai_state *s) { s->serpent_boss_load(); }
void rs_cb_ba_phoenix_boss_load(ai_state *s) { s->phoenix_boss_load(); }
void rs_cb_ba_ghost_rider_boss_load(ai_state *s) { s->ghost_rider_boss_load(); }
void rs_cb_ba_tentacle_beast_boss_load(ai_state *s) { s->tentacle_beast_boss_load(); }
void rs_cb_ba_titus_boss_load(ai_state *s) { s->titus_boss_load(); }
void rs_cb_ba_pyrul_boss_load(ai_state *s) { s->pyrul_boss_load(); }
void rs_cb_ba_murod_oni_boss_load(ai_state *s) { s->murod_oni_boss_load(); }
void rs_cb_ba_murod_boss_load(ai_state *s) { s->murod_boss_load(); }
void rs_cb_ba_evil_urath_boss_load(ai_state *s) { s->evil_urath_boss_load(); }
void rs_cb_ba_evil_joseph_boss_load(ai_state *s) { s->evil_joseph_boss_load(); }
void rs_cb_ba_machival_boss_load(ai_state *s) { s->machival_boss_load(); }
void rs_cb_ba_tiger_check_stage(ai_state *s) { s->tiger_check_stage(); }
void rs_cb_ba_giant_salamanka_check_stage(ai_state *s) { s->giant_salamanka_check_stage(); }
void rs_cb_ba_serpent_check_stage(ai_state *s) { s->serpent_check_stage(); }
void rs_cb_ba_serpent_part_check_timeout(ai_state *s) { s->serpent_part_check_timeout(); }
void rs_cb_ba_phoenix_check_stage(ai_state *s) { s->phoenix_check_stage(); }
void rs_cb_ba_ghost_update_stage(ai_state *s) { s->ghost_update_stage(); }
void rs_cb_ba_tentacle_beast_check_stage(ai_state *s) { s->tentacle_beast_check_stage(); }
void rs_cb_ba_titus_check_stage(ai_state *s) { s->titus_check_stage(); }
void rs_cb_ba_pyrul_check_stage(ai_state *s) { s->pyrul_check_stage(); }
void rs_cb_ba_murod_oni_check_stage(ai_state *s) { s->murod_oni_check_stage(); }
void rs_cb_ba_murod_check_stage(ai_state *s) { s->murod_check_stage(); }
void rs_cb_ba_evil_urath_check_stage(ai_state *s) { s->evil_urath_check_stage(); }
void rs_cb_ba_evil_urath_hold_height(ai_state *s) { s->evil_urath_hold_height(); }
void rs_cb_ba_evil_joseph_check_stage(ai_state *s) { s->evil_joseph_check_stage(); }
void rs_cb_ba_evil_joseph_check_stage_b(ai_state *s) { s->evil_joseph_check_stage_b(); }
void rs_cb_ba_machival_check_stage(ai_state *s) { s->machival_check_stage(); }
void rs_cb_ba_luminar_ai_idle(ai_state *s) { s->luminar_ai_idle(); }
void rs_cb_ba_tiger_ai_idle(ai_state *s) { s->tiger_ai_idle(); }
void rs_cb_ba_giant_salamanka_ai_idle(ai_state *s) { s->giant_salamanka_ai_idle(); }
void rs_cb_ba_serpent_ai_idle(ai_state *s) { s->serpent_ai_idle(); }
void rs_cb_ba_phoenix_ai_idle(ai_state *s) { s->phoenix_ai_idle(); }
void rs_cb_ba_ghost_ai_idle(ai_state *s) { s->ghost_ai_idle(); }
void rs_cb_ba_tentacle_beast_ai_idle(ai_state *s) { s->tentacle_beast_ai_idle(); }
void rs_cb_ba_titus_ai_idle(ai_state *s) { s->titus_ai_idle(); }
void rs_cb_ba_pyrul_ai_idle(ai_state *s) { s->pyrul_ai_idle(); }
void rs_cb_ba_murod_oni_ai_idle(ai_state *s) { s->murod_oni_ai_idle(); }
void rs_cb_ba_murod_ai_idle(ai_state *s) { s->murod_ai_idle(); }
void rs_cb_ba_evil_urath_ai_idle(ai_state *s) { s->evil_urath_ai_idle(); }
void rs_cb_ba_evil_joseph_ai_idle(ai_state *s) { s->evil_joseph_ai_idle(); }
void rs_cb_ba_machival_ai_idle(ai_state *s) { s->machival_ai_idle(); }
void rs_cb_ba_luminar_ai_frame(ai_state *s) { s->luminar_ai_frame(); }
void rs_cb_ba_tiger_ai_frame(ai_state *s) { s->tiger_ai_frame(); }
void rs_cb_ba_giant_salamanka_ai_frame(ai_state *s) { s->giant_salamanka_ai_frame(); }
void rs_cb_ba_serpent_ai_frame(ai_state *s) { s->serpent_ai_frame(); }
void rs_cb_ba_phoenix_ai_frame(ai_state *s) { s->phoenix_ai_frame(); }
void rs_cb_ba_ghost_ai_frame(ai_state *s) { s->ghost_ai_frame(); }
void rs_cb_ba_tentacle_beast_ai_frame(ai_state *s) { s->tentacle_beast_ai_frame(); }
void rs_cb_ba_titus_ai_frame(ai_state *s) { s->titus_ai_frame(); }
void rs_cb_ba_pyrul_ai_frame(ai_state *s) { s->pyrul_ai_frame(); }
void rs_cb_ba_murod_oni_ai_frame(ai_state *s) { s->murod_oni_ai_frame(); }
void rs_cb_ba_murod_ai_frame(ai_state *s) { s->murod_ai_frame(); }
void rs_cb_ba_evil_urath_ai_frame(ai_state *s) { s->evil_urath_ai_frame(); }
void rs_cb_ba_evil_joseph_ai_frame(ai_state *s) { s->evil_joseph_ai_frame(); }
void rs_cb_ba_machival_ai_frame(ai_state *s) { s->machival_ai_frame(); }
bool rs_cb_ba_tiger_seat_rider(ai_state *s) { return s->tiger_seat_rider(); }
bool rs_cb_ba_serpent_seat_rider(ai_state *s) { return s->serpent_seat_rider(); }
bool rs_cb_ba_phoenix_seat_rider(ai_state *s) { return s->phoenix_seat_rider(); }
bool rs_cb_ba_ghost_seat_rider(ai_state *s) { return s->ghost_seat_rider(); }
void rs_cb_ba_luminar_free_bitmap() { luminar_free_bitmap(); }
void rs_cb_ba_tiger_unload() { tiger_unload(); }
void rs_cb_ba_giant_salamanka_free_bitmap() { giant_salamanka_free_bitmap(); }
void rs_cb_ba_serpent_unload() { serpent_unload(); }
void rs_cb_ba_ghost_unload() { ghost_unload(); }
void rs_cb_ba_phoenix_unload() { phoenix_unload(); }
void rs_cb_ba_tentacle_beast_unload() { tentacle_beast_unload(); }
void rs_cb_ba_titus_unload() { titus_unload(); }
void rs_cb_ba_pyrul_unload() { pyrul_unload(); }
void rs_cb_ba_murod_oni_unload() { murod_oni_unload(); }
void rs_cb_ba_murod_unload() { murod_unload(); }
void rs_cb_ba_evil_urath_unload() { evil_urath_unload(); }
void rs_cb_ba_evil_joseph_unload() { evil_joseph_unload(); }
void rs_cb_ba_machival_unload() { machival_unload(); }
void rs_cb_ba_ghost_revive_minions() { ghost_revive_minions(); }
void rs_cb_ba_level_page_in_textures() { level_page_in_textures(); }
bool rs_cb_ba_titus_cast_special(Character *c, int i) { return titus_cast_special(c, i); }
bool rs_cb_ba_pyrul_cast_special(Character *c, int i) { return pyrul_cast_special(c, i); }
bool rs_cb_ba_phoenix_cast_special(Character *c, int i) { return phoenix_cast_special(c, i); }
bool rs_cb_ba_ghost_cast_special(Character *c, int i) { return ghost_cast_special(c, i); }
bool rs_cb_ba_evil_joseph_cast_special(Character *c, int i) { return evil_joseph_cast_special(c, i); }
bool rs_cb_ba_murod_oni_cast_special(Character *c, int i) { return murod_oni_cast_special(c, i); }
bool rs_cb_ba_giant_salamanka_move_has_spell(int a, int b) { return giant_salamanka_move_has_spell(a, b); }
void rs_cb_ba_titus_knock_down_party(Character *a, Character *b) { titus_knock_down_party(a, b); }
void rs_cb_ba_pyrul_fire_attack(Character *a, Character *b) { pyrul_fire_attack(a, b); }
void rs_cb_ba_phoenix_special_strike(Character *a, Character *b) { phoenix_special_strike(a, b); }
void rs_cb_ba_ghost_fire_attack(Character *a, Character *b) { ghost_fire_attack(a, b); }
void rs_cb_ba_evil_joseph_fire_attack(Character *a, Character *b) { evil_joseph_fire_attack(a, b); }
void rs_cb_ba_giant_salamanka_fire_attack(Character *a, Character *b) { giant_salamanka_fire_attack(a, b); }
void rs_cb_ba_murod_oni_fire_attack(Character *a, Character *b) { murod_oni_fire_attack(a, b); }
void rs_cb_ba_machival_knock_down_party(Character *a, Character *b) { machival_knock_down_party(a, b); }
int rs_cb_ba_tiger_move_in_range(Character *a, Character *b) { return tiger_move_in_range(a, b); }
int rs_cb_ba_giant_salamanka_target_in_reach(Character *a, Character *b) { return giant_salamanka_target_in_reach(a, b); }
bool rs_cb_ba_serpent_move_in_range(Character *a, Character *b) { return serpent_move_in_range(a, b); }
bool rs_cb_ba_tentacle_target_in_reach(Character *a, Character *b) { return tentacle_target_in_reach(a, b); }
bool rs_cb_ba_titus_hold_attack(Character *a, Character *b) { return titus_hold_attack(a, b); }
bool rs_cb_ba_luminar_hold_attack(Character *a, Character *b) { return luminar_hold_attack(a, b); }
bool rs_cb_ba_murod_oni_move_is_kick() { return murod_oni_move_is_kick(); }
bool rs_cb_ba_giant_salamanka_move_pushes() { return giant_salamanka_move_pushes(); }
bool rs_cb_ba_giant_salamanka_move_knocks_down() { return giant_salamanka_move_knocks_down(); }
bool rs_cb_ba_giant_salamanka_stage_attack_enabled(int i) { return giant_salamanka_stage_attack_enabled(i); }
void rs_cb_ba_tiger_anim_remap_in(Character *c, int *a) { tiger_anim_remap_in(c, a); }
void rs_cb_ba_tiger_anim_remap_out(Character *c, int *a) { tiger_anim_remap_out(c, a); }
void rs_cb_ba_serpent_anim_remap_in(Character *c, int *a) { serpent_anim_remap_in(c, a); }
void rs_cb_ba_serpent_anim_remap_out(Character *c, int *a) { serpent_anim_remap_out(c, a); }
void rs_cb_ba_phoenix_anim_remap_in(Character *c, int *a) { phoenix_anim_remap_in(c, a); }
void rs_cb_ba_phoenix_anim_remap_out(Character *c, int *a) { phoenix_anim_remap_out(c, a); }
void rs_cb_ba_ghost_anim_remap_in(Character *c, int *a) { ghost_anim_remap_in(c, a); }
void rs_cb_ba_ghost_anim_remap_out(Character *c, int *a) { ghost_anim_remap_out(c, a); }
int rs_cb_ba_evil_joseph_get_attack_move_id() { return evil_joseph_get_attack_move_id(); }
int rs_cb_ba_machival_get_attack_kind() { return machival_get_attack_kind(); }
int rs_cb_ba_serpent_part_index(Character *c) { return serpent_part_index(c); }
int rs_cb_ba_tentacle_get_attack_kind(Character *c) { return tentacle_get_attack_kind(c); }
int rs_cb_ba_titus_get_attack_kind(Character *c) { return titus_get_attack_kind(c); }
int rs_cb_ba_ghost_is_own_move(Character *c) { return ghost_is_own_move(c); }
int rs_cb_ba_pyrul_is_own_move(Character *c) { return pyrul_is_own_move(c); }
int rs_cb_ba_murod_oni_get_attack_kind(Character *c) { return murod_oni_get_attack_kind(c); }
void rs_cb_ba_serpent_set_ride_anims(Character *c) { serpent_set_ride_anims(c); }
void rs_cb_ba_serpent_script_hook(Character *c) { serpent_script_hook(c); }
void rs_cb_ba_serpent_set_foot_anims(Character *c) { serpent_set_foot_anims(c); }
void rs_cb_ba_serpent_dismount(Character *c) { serpent_dismount(c); }
void rs_cb_ba_tiger_set_ride_anims(Character *c) { tiger_set_ride_anims(c); }
void rs_cb_ba_tiger_script_hook(Character *c) { tiger_script_hook(c); }
void rs_cb_ba_tiger_set_foot_anims(Character *c) { tiger_set_foot_anims(c); }
void rs_cb_ba_tiger_dismount(Character *c) { tiger_dismount(c); }
void rs_cb_ba_phoenix_set_ride_anims(Character *c) { phoenix_set_ride_anims(c); }
void rs_cb_ba_phoenix_script_hook(Character *c) { phoenix_script_hook(c); }
void rs_cb_ba_phoenix_set_foot_anims(Character *c) { phoenix_set_foot_anims(c); }
void rs_cb_ba_phoenix_dismount(Character *c) { phoenix_dismount(c); }
void rs_cb_ba_ghost_set_ride_anims(Character *c) { ghost_set_ride_anims(c); }
void rs_cb_ba_ghost_script_hook(Character *c) { ghost_script_hook(c); }
void rs_cb_ba_ghost_set_foot_anims(Character *c) { ghost_set_foot_anims(c); }
void rs_cb_ba_ghost_dismount(Character *c) { ghost_dismount(c); }
void rs_cb_ba_luminar_frame_hook(Character *c) { luminar_frame_hook(c); }
void rs_cb_ba_tentacle_beast_frame_hook(Character *c) { tentacle_beast_frame_hook(c); }
void rs_cb_ba_luminar_delay_next_attack(Character *c) { luminar_delay_next_attack(c); }
void rs_cb_ba_tiger_move_done_hook(Character *c) { tiger_move_done_hook(c); }
void rs_cb_ba_boss_part_deactivate(Character *c) { boss_part_deactivate(c); }
void rs_cb_ba_serpent_whip_resolve_hit(Character *c) { serpent_whip_resolve_hit(c); }
void rs_cb_ba_ghost_resolve_hit(Character *c) { ghost_resolve_hit(c); }
void rs_cb_ba_tentacle_apply_area_hits(Character *c) { tentacle_apply_area_hits(c); }
void rs_cb_ba_titus_apply_area_hits(Character *c) { titus_apply_area_hits(c); }
void rs_cb_ba_pyrul_resolve_hit(Character *c) { pyrul_resolve_hit(c); }
void rs_cb_ba_murod_oni_apply_area_hits(Character *c) { murod_oni_apply_area_hits(c); }
void rs_cb_ba_machival_apply_area_hits(Character *c) { machival_apply_area_hits(c); }
float rs_cb_ba_titus_get_attack_reach(Character *c) { return titus_get_attack_reach(c); }
float rs_cb_ba_pyrul_move_range(Character *c) { return pyrul_move_range(c); }
bool rs_cb_ba_tiger_get_attack_range(Character *c, float *f) { return tiger_get_attack_range(c, f); }
bool rs_cb_ba_phoenix_get_attack_range(Character *c, float *f) { return phoenix_get_attack_range(c, f); }
bool rs_cb_ba_serpent_whip_test(Character *c) { return serpent_whip_test(c); }
bool rs_cb_ba_tentacle_collect_area_hits(Character *c) { return tentacle_collect_area_hits(c); }
bool rs_cb_ba_titus_collect_area_hits(Character *c) { return titus_collect_area_hits(c); }
bool rs_cb_ba_ghost_attack_test(Character *c) { return ghost_attack_test(c); }
bool rs_cb_ba_pyrul_attack_test_class0(Character *c) { return pyrul_attack_test_class0(c); }
bool rs_cb_ba_pyrul_attack_test_class2(Character *c) { return pyrul_attack_test_class2(c); }
bool rs_cb_ba_murod_oni_collect_area_hits(Character *c) { return murod_oni_collect_area_hits(c); }
bool rs_cb_ba_machival_attack_test(Character *c) { return machival_attack_test(c); }
bool rs_cb_ba_machival_collect_area_hits(Character *c) { return machival_collect_area_hits(c); }
bool rs_cb_ba_tiger_move_trigger(Character *c) { return tiger_move_trigger(c); }
void rs_cb_ba_titus_filter_target(boss_target *t) { titus_filter_target(t); }
void rs_cb_ba_pyrul_target_filter(Character *b, boss_target *t) { pyrul_target_filter(b, t); }
void rs_cb_ba_murod_oni_evaluate_target(Character *b, boss_target *t) { murod_oni_evaluate_target(b, t); }
void rs_cb_ba_murod_filter_target(Character *b, boss_target *t) { murod_filter_target(b, t); }
void rs_cb_ba_evil_urath_filter_target(Character *b, boss_target *t) { evil_urath_filter_target(b, t); }
void rs_cb_ba_ghost_target_flags(Character *b, boss_target *t) { ghost_target_flags(b, t); }
void rs_cb_ba_evil_joseph_filter_target(Character *b, boss_target *t) { evil_joseph_filter_target(b, t); }
void rs_cb_ba_machival_filter_target(Character *b, boss_target *t) { machival_filter_target(b, t); }
void rs_cb_ba_serpent_evaluate_target(Character *b, boss_target *t) { serpent_evaluate_target(b, t); }
void rs_cb_ba_phoenix_evaluate_target(Character *b, boss_target *t) { phoenix_evaluate_target(b, t); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "boss_ai", F_COUNT, fn_names, rs_boss_ai_counters, fn_checked);

#ifdef RUST_BOSS_AI_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

#ifdef FIXED_BUILD
static int count_checked()
{
    int k = 0;
    for (int f = 0; f < F_COUNT; f++)
        k += fn_checked[f];
    return k;
}
// Six functions per line, "(c)" / "(t)" tags, the trace-only functions left out of the check build's Rust NOT CALLED
// line (README "Shared helpers"). The event counters follow the total line.
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report(const char *when)
{
    char extra[200];
    snprintf(extra, sizeof extra, "; events: rand_weighted_index n > 10: %llu, flee point graph index out of range: %llu, "
             "serpent part index >= 3: %llu", rs_boss_ai_counters[F_COUNT], rs_boss_ai_counters[F_COUNT + 1],
             rs_boss_ai_counters[F_COUNT + 2]);
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_boss_ai_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        if (check_build)
            exp_log("rust boss_ai: check mode (--rust-check): the shared boss unit's %d check-mode functions run the Rust "
                    "and the C++ (the C++ result is used); its %d trace-only functions run the C++ alone", count_checked(),
                    F_COUNT - count_checked());
        else
            exp_log("rust boss_ai: --rust: the shared boss unit's %d functions run in Rust", F_COUNT);
        break;
    case 2:
        report("5 s");
        break;
    }
}
#else
void rust_boss_ai_frame() {}
#endif // FIXED_BUILD

void rust_boss_ai_level_loaded() {}

static ai_state_ba_cpp *cpp_ai(ai_state *s) { return RG_CPP_REF(ai_state_ba_cpp, s); }

#ifndef RUST_BOSS_AI_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void ai_state::boss_ai_unload() { rs_boss_ai_unload(this); }
void ai_state::boss_ai_load() { rs_boss_ai_load(this); }
void ai_state::boss_ai_check_stage() { rs_boss_ai_check_stage(this); }
void ai_state::boss_ai_idle_dispatch() { rs_boss_ai_idle_dispatch(this); }
void ai_state::boss_ai_frame() { rs_boss_ai_frame(this); }
bool boss_cast_special_dispatch(Character *c, int anim) { return rs_boss_cast_special_dispatch(c, anim); }
void boss_attack_trigger_dispatch(Character *boss, Character *target) { rs_boss_attack_trigger_dispatch(boss, target); }
bool boss_move_target_in_range(Character *boss, Character *target, boss_attack *move) { return rs_boss_move_target_in_range(boss, target, move); }
bool boss_move_in_range_dispatch(Character *boss, Character *target) { return rs_boss_move_in_range_dispatch(boss, target); }
bool boss_attack_stuns_dispatch(int species) { return rs_boss_attack_stuns_dispatch(species); }
bool boss_attack_knocks_down_dispatch(int species) { return rs_boss_attack_knocks_down_dispatch(species); }
boss_threat *boss_get_threat_table(Character *boss) { return rs_boss_get_threat_table(boss); }
void ai_state::boss_threat_decay() { rs_boss_threat_decay(this); }
void boss_threat_add(Character *boss, float amount, int attacker, int flag) { rs_boss_threat_add(boss, amount, attacker, flag); }
bool species_is_boss(int species) { return rs_species_is_boss(species); }
float charinfo_boss_height(char_info *info) { return rs_charinfo_boss_height(info); }
float charinfo_boss_radius(char_info *info) { return rs_charinfo_boss_radius(info); }
bool boss_stage_attack_enabled_dispatch(int species, int index) { return rs_boss_stage_attack_enabled_dispatch(species, index); }
void boss_anim_remap_in(Character *c, int *anims) { rs_boss_anim_remap_in(c, anims); }
void boss_anim_remap_out(Character *c, int *anims) { rs_boss_anim_remap_out(c, anims); }
float ai_state::boss_turn_rate_override() { return rs_boss_turn_rate_override(this); }
int charinfo_index_from_species(int species) { return rs_charinfo_index_from_species(species); }
bool boss_ensure_mount(Character *boss) { return rs_boss_ensure_mount(boss); }
void boss_mount_pick_flee_point(Character *mount, vector3 *out) { rs_boss_mount_pick_flee_point(mount, out); }
void boss_release_mount(Character *rider) { rs_boss_release_mount(rider); }
int ai_state::boss_get_attack_move_id() { return rs_boss_get_attack_move_id(this); }
int character_target_point_count(Character *c) { return rs_character_target_point_count(c); }
void boss_counter_hit_dispatch(Character *attacker, Character *defender) { rs_boss_counter_hit_dispatch(attacker, defender); }
void boss_set_ride_anims(Character *c) { rs_boss_set_ride_anims(c); }
void boss_script_hook_stub(Character *c) { rs_boss_script_hook_stub(c); }
void boss_set_foot_anims(Character *c) { rs_boss_set_foot_anims(c); }
void boss_dismount_dispatch(Character *c) { rs_boss_dismount_dispatch(c); }
bool boss_species_mounted_stage(int species) { return rs_boss_species_mounted_stage(species); }
bool species_is_boss_b(int species) { return rs_species_is_boss_b(species); }
void boss_ai_do_frame_hook(Character *c) { rs_boss_ai_do_frame_hook(c); }
void boss_clear_current_move(Character *c) { rs_boss_clear_current_move(c); }
void ai_state::boss_get_move_range(float *min, float *max) { rs_boss_get_move_range(this, min, max); }
bool boss_get_attack_range(Character *c, float *out) { return rs_boss_get_attack_range(c, out); }
bool serpent_part_on_hit(Character *c) { return rs_serpent_part_on_hit(c); }
bool character_is_serpent_part(Character *c) { return rs_character_is_serpent_part(c); }
bool boss_attack_test_dispatch(living_combat *lc) { return rs_boss_attack_test_dispatch(lc); }
bool boss_attack_resolve_dispatch(living_combat *lc) { return rs_boss_attack_resolve_dispatch(lc); }
bool character_is_not_boss(Character *c) { return rs_character_is_not_boss(c); }
bool boss_move_trigger_dispatch(Character *c) { return rs_boss_move_trigger_dispatch(c); }
bool character_uses_pathfinding(Character *c) { return rs_character_uses_pathfinding(c); }
bool boss_hook_dispatch_51_c1(Character *boss, Character *target) { return rs_boss_hook_dispatch_51_c1(boss, target); }
int boss_threat_find(int handle, boss_threat *table) { return rs_boss_threat_find(handle, table); }
void boss_target_filter_dispatch(Character *boss, boss_target *t) { rs_boss_target_filter_dispatch(boss, t); }
int boss_target_list_build(Character *boss, boss_target *list, boss_threat *table) { return rs_boss_target_list_build(boss, list, table); }
int boss_target_list_pick(boss_target *list, int count, boss_threat *table, int cur_target, bool exclude_cur, unsigned int mask)
{
    return rs_boss_target_list_pick(list, count, table, cur_target, exclude_cur, mask);
}
void rider_unlink_mount(Character *rider) { rs_rider_unlink_mount(rider); }
int rand_int_range(int lo, int hi) { return rs_rand_int_range(lo, hi); }
int rand_weighted_index(float *weights, int n) { return rs_rand_weighted_index(weights, n); }
void boss_rider_sound_timer_reset() { rs_boss_rider_sound_timer_reset(); }
void boss_rider_random_sound(vector3 *pos) { rs_boss_rider_random_sound(pos); }
void level_preload_effects() { rs_level_preload_effects(); }
void level_page_in_characters() { rs_level_page_in_characters(); }

#else // RUST_BOSS_AI_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
}
// The four riders' state objects (the anim remaps and the dismounts write them).
static void snap_riders()
{
    RG_SNAP_VAR(&snap, tiger);
    RG_SNAP_VAR(&snap, serpent);
    RG_SNAP_VAR(&snap, phoenix);
    RG_SNAP_VAR(&snap, ghost);
}
// Every boss's state: the riders', the other state objects, the loose current-move pointer, threat tables and timer.
static void snap_bosses()
{
    snap_riders();
    RG_SNAP_VAR(&snap, gsal);
    RG_SNAP_VAR(&snap, pyrul);
    RG_SNAP_VAR(&snap, titus);
    RG_SNAP_VAR(&snap, machival);
    RG_SNAP_VAR(&snap, evil_joseph);
    RG_SNAP_VAR(&snap, murod_oni);
    RG_SNAP_VAR(&snap, evil_urath_current_move);
    RG_SNAP_VAR(&snap, murod_threat_table);
    RG_SNAP_VAR(&snap, evil_urath_threat_table);
    RG_SNAP_VAR(&snap, luminar_attack_timer);
}
static void snap_char(const char *name, Character *c)
{
    if (c)
        rg_snap_add(&snap, name, c, sizeof(Character));
}
// A rider and its mount (when the mount link resolves now).
static void snap_rider_mount(Character *c)
{
    snap_char("rider", c);
    if (c) {
        Character *m = c->get_mount();
        if (m && m != c)
            snap_char("mount", m);
    }
}
// After the Rust: its state is kept, the saved state written back for the C++.
static void ck_mid(rg_check *c)
{
    rg_snap_mid(&snap);
    M.cpp[c->f]++;
}
// After the C++: the state against the Rust's, byte by byte (first differing dword of each range), and the rand state.
static void ck_end(rg_check *c)
{
    rg_snap_compare(&snap, c, true);
    if (rg_end(c))
        rg_log_diff(c, "compared calls):%s", c->why);
}
unsigned long long rust_boss_ai_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// One comparison with a result: the snapshot `setup` (statements), the two sides, the result compared with `ck`.
#define CHECK_R(F, T, setup, rs_call, cpp_call, ck)                                                                     \
    do {                                                                                                               \
        NESTED(F, cpp_call);                                                                                           \
        rg_check c_;                                                                                                   \
        ck_begin(&c_, F);                                                                                              \
        setup;                                                                                                         \
        rg_snap_save(&snap);                                                                                           \
        T r_ = rs_call;                                                                                                \
        ck_mid(&c_);                                                                                                   \
        T k_ = cpp_call;                                                                                               \
        ck(&c_, "result", r_, k_);                                                                                     \
        ck_end(&c_);                                                                                                   \
        return k_;                                                                                                     \
    } while (0)
#define CHECK_V(F, setup, rs_call, cpp_call)                                                                            \
    do {                                                                                                               \
        NESTED(F, cpp_call);                                                                                           \
        rg_check c_;                                                                                                   \
        ck_begin(&c_, F);                                                                                              \
        setup;                                                                                                         \
        rg_snap_save(&snap);                                                                                           \
        rs_call;                                                                                                       \
        ck_mid(&c_);                                                                                                   \
        cpp_call;                                                                                                      \
        ck_end(&c_);                                                                                                   \
    } while (0)
#define NOSNAP ((void)0)

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

// The per-boss dispatchers: every boss unit's load / unload / stage check / idle / combat frame (AI modes, paths,
// spawns, sounds, the boss tables' parse).
void ai_state::boss_ai_unload() { TRACE_ONLY(F_UNLOAD, cpp_ai(this)->cpp_boss_ai_unload()); }
void ai_state::boss_ai_load() { TRACE_ONLY(F_LOAD, cpp_ai(this)->cpp_boss_ai_load()); }
void ai_state::boss_ai_check_stage() { TRACE_ONLY(F_CHECK_STAGE, cpp_ai(this)->cpp_boss_ai_check_stage()); }
void ai_state::boss_ai_idle_dispatch() { TRACE_ONLY(F_IDLE, cpp_ai(this)->cpp_boss_ai_idle_dispatch()); }
void ai_state::boss_ai_frame() { TRACE_ONLY(F_FRAME, cpp_ai(this)->cpp_boss_ai_frame()); }
// Spells, missiles, damage, effects, knock-downs.
bool boss_cast_special_dispatch(Character *c, int anim) { TRACE_ONLY(F_CAST_SPECIAL, cpp_boss_cast_special_dispatch(c, anim)); }
void boss_attack_trigger_dispatch(Character *boss, Character *target) { TRACE_ONLY(F_ATTACK_TRIGGER, cpp_boss_attack_trigger_dispatch(boss, target)); }
void boss_counter_hit_dispatch(Character *a, Character *d) { TRACE_ONLY(F_COUNTER_HIT, cpp_boss_counter_hit_dispatch(a, d)); }
bool boss_attack_test_dispatch(living_combat *lc) { TRACE_ONLY(F_ATTACK_TEST, cpp_boss_attack_test_dispatch(lc)); }
bool boss_attack_resolve_dispatch(living_combat *lc) { TRACE_ONLY(F_ATTACK_RESOLVE, cpp_boss_attack_resolve_dispatch(lc)); }
bool serpent_part_on_hit(Character *c) { TRACE_ONLY(F_PART_ON_HIT, cpp_serpent_part_on_hit(c)); }
// The mount: a new living entity, a move goal (the goal list, the path pool).
bool boss_ensure_mount(Character *boss) { TRACE_ONLY(F_ENSURE_MOUNT, cpp_boss_ensure_mount(boss)); }
void boss_release_mount(Character *rider) { TRACE_ONLY(F_RELEASE_MOUNT, cpp_boss_release_mount(rider)); }
// The character instance's anim lists, the grab hooks, the tiger's move trigger (move_trigger_mark).
void boss_set_ride_anims(Character *c) { TRACE_ONLY(F_RIDE_ANIMS, cpp_boss_set_ride_anims(c)); }
void boss_set_foot_anims(Character *c) { TRACE_ONLY(F_FOOT_ANIMS, cpp_boss_set_foot_anims(c)); }
void boss_ai_do_frame_hook(Character *c) { TRACE_ONLY(F_DO_FRAME_HOOK, cpp_boss_ai_do_frame_hook(c)); }
bool boss_move_trigger_dispatch(Character *c) { TRACE_ONLY(F_MOVE_TRIGGER, cpp_boss_move_trigger_dispatch(c)); }
// A sound, the effect preload, the texture and sound page-in.
void boss_rider_random_sound(vector3 *pos) { TRACE_ONLY(F_RANDOM_SOUND, cpp_boss_rider_random_sound(pos)); }
void level_preload_effects() { TRACE_ONLY(F_PRELOAD_EFFECTS, cpp_level_preload_effects()); }
void level_page_in_characters() { TRACE_ONLY(F_PAGE_IN, cpp_level_page_in_characters()); }

// ---- The check-mode functions ---------------------------------------------------------------------------------------

// Read only (distance_between_edges, the per-boss reach tests, read in their units 2026-12-14); the snapshot holds the
// characters and every boss state anyway, so a callee that writes after all shows up as a difference.
bool boss_move_target_in_range(Character *boss, Character *target, boss_attack *move)
{
    CHECK_R(F_TARGET_IN_RANGE, bool, ({ snap_char("boss", boss); snap_char("target", target); (void)0; }), rs_boss_move_target_in_range(boss, target, move),
            cpp_boss_move_target_in_range(boss, target, move), rg_ck_i);
}
bool boss_move_in_range_dispatch(Character *boss, Character *target)
{
    CHECK_R(F_IN_RANGE_DISPATCH, bool, ({ snap_bosses(); snap_char("boss", boss); snap_char("target", target); (void)0; }), rs_boss_move_in_range_dispatch(boss, target),
            cpp_boss_move_in_range_dispatch(boss, target), rg_ck_i);
}
bool boss_attack_stuns_dispatch(int species)
{
    CHECK_R(F_STUNS, bool, snap_bosses(), rs_boss_attack_stuns_dispatch(species), cpp_boss_attack_stuns_dispatch(species), rg_ck_i);
}
bool boss_attack_knocks_down_dispatch(int species)
{
    CHECK_R(F_KNOCKS_DOWN, bool, snap_bosses(), rs_boss_attack_knocks_down_dispatch(species),
            cpp_boss_attack_knocks_down_dispatch(species), rg_ck_i);
}
boss_threat *boss_get_threat_table(Character *boss)
{
    CHECK_R(F_THREAT_TABLE, boss_threat *, NOSNAP, rs_boss_get_threat_table(boss), cpp_boss_get_threat_table(boss), rg_ck_p);
}
// The owner's threat table (its five records).
void ai_state::boss_threat_decay()
{
    CHECK_V(F_THREAT_DECAY, ({ boss_threat *t = cpp_boss_get_threat_table(owner); if (t) rg_snap_add(&snap, "table", t, sizeof(boss_threat) * BOSS_MAX_THREATS); (void)0; }),
            rs_boss_threat_decay(this), cpp_ai(this)->cpp_boss_threat_decay());
}
void boss_threat_add(Character *boss, float amount, int attacker, int flag)
{
    CHECK_V(F_THREAT_ADD, ({ boss_threat *t = cpp_boss_get_threat_table(boss); if (t) rg_snap_add(&snap, "table", t, sizeof(boss_threat) * BOSS_MAX_THREATS); (void)0; }),
            rs_boss_threat_add(boss, amount, attacker, flag), cpp_boss_threat_add(boss, amount, attacker, flag));
}
bool species_is_boss(int species)
{
    CHECK_R(F_IS_BOSS, bool, NOSNAP, rs_species_is_boss(species), cpp_species_is_boss(species), rg_ck_i);
}
float charinfo_boss_height(char_info *info)
{
    CHECK_R(F_HEIGHT, float, NOSNAP, rs_charinfo_boss_height(info), cpp_charinfo_boss_height(info), rg_ck_f);
}
float charinfo_boss_radius(char_info *info)
{
    CHECK_R(F_RADIUS, float, NOSNAP, rs_charinfo_boss_radius(info), cpp_charinfo_boss_radius(info), rg_ck_f);
}
bool boss_stage_attack_enabled_dispatch(int species, int index)
{
    CHECK_R(F_STAGE_ATTACK, bool, snap_bosses(), rs_boss_stage_attack_enabled_dispatch(species, index),
            cpp_boss_stage_attack_enabled_dispatch(species, index), rg_ck_i);
}
// The riders' state objects (slots, weights, counts) and the blend set.
void boss_anim_remap_in(Character *c, int *anims)
{
    CHECK_V(F_REMAP_IN, ({ snap_riders(); rg_snap_add(&snap, "anims", anims, sizeof(loco_blend_set)); (void)0; }),
            rs_boss_anim_remap_in(c, anims), cpp_boss_anim_remap_in(c, anims));
}
void boss_anim_remap_out(Character *c, int *anims)
{
    CHECK_V(F_REMAP_OUT, ({ snap_riders(); rg_snap_add(&snap, "anims", anims, sizeof(loco_blend_set)); (void)0; }),
            rs_boss_anim_remap_out(c, anims), cpp_boss_anim_remap_out(c, anims));
}
float ai_state::boss_turn_rate_override()
{
    CHECK_R(F_TURN_RATE, float, snap_char("owner", owner), rs_boss_turn_rate_override(this), cpp_ai(this)->cpp_boss_turn_rate_override(), rg_ck_f);
}
int charinfo_index_from_species(int species)
{
    CHECK_R(F_INDEX_FROM_SPECIES, int, NOSNAP, rs_charinfo_index_from_species(species), cpp_charinfo_index_from_species(species), rg_ck_i);
}
void boss_mount_pick_flee_point(Character *mount, vector3 *out)
{
    CHECK_V(F_FLEE_POINT, (rg_snap_add(&snap, "*out", out, sizeof *out)), rs_boss_mount_pick_flee_point(mount, out),
            cpp_boss_mount_pick_flee_point(mount, out));
}
int ai_state::boss_get_attack_move_id()
{
    CHECK_R(F_MOVE_ID, int, snap_bosses(), rs_boss_get_attack_move_id(this), cpp_ai(this)->cpp_boss_get_attack_move_id(), rg_ck_i);
}
int character_target_point_count(Character *c)
{
    CHECK_R(F_TARGET_POINTS, int, NOSNAP, rs_character_target_point_count(c), cpp_character_target_point_count(c), rg_ck_i);
}
// The four hooks are empty (folded into empty_function); the character anyway.
void boss_script_hook_stub(Character *c)
{
    CHECK_V(F_SCRIPT_HOOK, (snap_char("c", c)), rs_boss_script_hook_stub(c), cpp_boss_script_hook_stub(c));
}
// The rider and its mount (the dismounts write only those two), and the riders' states.
void boss_dismount_dispatch(Character *c)
{
    CHECK_V(F_DISMOUNT, ({ snap_rider_mount(c); snap_riders(); (void)0; }), rs_boss_dismount_dispatch(c), cpp_boss_dismount_dispatch(c));
}
bool boss_species_mounted_stage(int species)
{
    CHECK_R(F_MOUNTED_STAGE, bool, NOSNAP, rs_boss_species_mounted_stage(species), cpp_boss_species_mounted_stage(species), rg_ck_i);
}
bool species_is_boss_b(int species)
{
    CHECK_R(F_IS_BOSS_B, bool, NOSNAP, rs_species_is_boss_b(species), cpp_species_is_boss_b(species), rg_ck_i);
}
// Every boss's current-move pointer, the serpent's part slots, the tiger's spear count, the Luminar's timer.
void boss_clear_current_move(Character *c)
{
    CHECK_V(F_CLEAR_MOVE, snap_bosses(), rs_boss_clear_current_move(c), cpp_boss_clear_current_move(c));
}
// *min, *max and the AI's attack_range.
void ai_state::boss_get_move_range(float *min, float *max)
{
    CHECK_V(F_MOVE_RANGE,
            ({ rg_snap_add(&snap, "*min", min, sizeof *min); rg_snap_add(&snap, "*max", max, sizeof *max);
              RG_SNAP_VAR(&snap, attack_range); snap_bosses(); snap_char("owner", owner); (void)0; }),
            rs_boss_get_move_range(this, min, max), cpp_ai(this)->cpp_boss_get_move_range(min, max));
}
bool boss_get_attack_range(Character *c, float *out)
{
    CHECK_R(F_ATTACK_RANGE, bool, ({ rg_snap_add(&snap, "*out", out, sizeof *out); snap_bosses(); snap_char("c", c); (void)0; }), rs_boss_get_attack_range(c, out),
            cpp_boss_get_attack_range(c, out), rg_ck_i);
}
bool character_is_serpent_part(Character *c)
{
    CHECK_R(F_IS_SERPENT_PART, bool, NOSNAP, rs_character_is_serpent_part(c), cpp_character_is_serpent_part(c), rg_ck_i);
}
bool character_is_not_boss(Character *c)
{
    CHECK_R(F_IS_NOT_BOSS, bool, NOSNAP, rs_character_is_not_boss(c), cpp_character_is_not_boss(c), rg_ck_i);
}
bool character_uses_pathfinding(Character *c)
{
    CHECK_R(F_USES_PATHFINDING, bool, NOSNAP, rs_character_uses_pathfinding(c), cpp_character_uses_pathfinding(c), rg_ck_i);
}
// luminar_hold_attack / titus_hold_attack read the move, the timer and the target's AI mode.
bool boss_hook_dispatch_51_c1(Character *boss, Character *target)
{
    CHECK_R(F_HOOK_51_C1, bool, ({ snap_bosses(); snap_char("boss", boss); snap_char("target", target); (void)0; }), rs_boss_hook_dispatch_51_c1(boss, target), cpp_boss_hook_dispatch_51_c1(boss, target), rg_ck_i);
}
int boss_threat_find(int handle, boss_threat *table)
{
    CHECK_R(F_THREAT_FIND, int, NOSNAP, rs_boss_threat_find(handle, table), cpp_boss_threat_find(handle, table), rg_ck_i);
}
// The ten per-boss filters write only the record's flags (read in their units, 2026-12-14).
void boss_target_filter_dispatch(Character *boss, boss_target *t)
{
    CHECK_V(F_TARGET_FILTER, ({ rg_snap_add(&snap, "*t", t, sizeof *t); snap_bosses(); snap_char("boss", boss); snap_char("candidate", t->character); (void)0; }), rs_boss_target_filter_dispatch(boss, t),
            cpp_boss_target_filter_dispatch(boss, t));
}
// The list entries the build can write: one per AI-group member (single player) or per party record.
static int list_bound()
{
    int n = 0;
    if (game_flags & GF_SINGLE_PLAYER) {
        ai_group *g = cur_character ? cur_character->ai.group : NULL;
        n = g ? g->count : 0;
    } else {
        for (Player *p = party_list.next; p != &party_list && n < 64; p = p->next)
            n++;
    }
    return n < 0 ? 0 : n > 64 ? 64 : n;
}
int boss_target_list_build(Character *boss, boss_target *list, boss_threat *table)
{
    CHECK_R(F_LIST_BUILD, int,
            ({ int n = list_bound(); if (n) rg_snap_add(&snap, "list", list, sizeof(boss_target) * (size_t)n); snap_bosses(); snap_char("boss", boss); (void)0; }),
            rs_boss_target_list_build(boss, list, table), cpp_boss_target_list_build(boss, list, table), rg_ck_i);
}
// The scores of the list, one frand.
int boss_target_list_pick(boss_target *list, int count, boss_threat *table, int cur_target, bool exclude_cur, unsigned int mask)
{
    CHECK_R(F_LIST_PICK, int,
            ({ if (count > 0) rg_snap_add(&snap, "list", list, sizeof(boss_target) * (size_t)count); rg_snap_rand(&snap); (void)0; }),
            rs_boss_target_list_pick(list, count, table, cur_target, exclude_cur, mask),
            cpp_boss_target_list_pick(list, count, table, cur_target, exclude_cur, mask), rg_ck_i);
}
void rider_unlink_mount(Character *rider)
{
    CHECK_V(F_UNLINK_MOUNT, snap_rider_mount(rider), rs_rider_unlink_mount(rider), cpp_rider_unlink_mount(rider));
}
int rand_int_range(int lo, int hi)
{
    CHECK_R(F_RAND_INT_RANGE, int, rg_snap_rand(&snap), rs_rand_int_range(lo, hi), cpp_rand_int_range(lo, hi), rg_ck_i);
}
// The weights are read only; the C++'s float[10] is its own stack (n > 10 overruns it: counted by the Rust).
int rand_weighted_index(float *weights, int n)
{
    CHECK_R(F_RAND_WEIGHTED, int, rg_snap_rand(&snap), rs_rand_weighted_index(weights, n), cpp_rand_weighted_index(weights, n), rg_ck_i);
}
void boss_rider_sound_timer_reset()
{
    CHECK_V(F_SOUND_TIMER_RESET, (RG_SNAP_VAR(&snap, boss_rider_sound_timer)), rs_boss_rider_sound_timer_reset(),
            cpp_boss_rider_sound_timer_reset());
}

#endif // RUST_BOSS_AI_CHECK

#endif // RUST_BOSS_AI_RETIRED
#endif // RUST_BOSS_AI
