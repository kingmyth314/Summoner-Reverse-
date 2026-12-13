// The Rust port, round 1 (docs/future/rust-port.md, 2026-12-13): the glue of the module combat (game/combat.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_COMBAT. Not original code.
//
// game/combat.cpp's 58 ported functions open with a hook (engine/rust/combat_rust.h) that calls rc_<name> here.
//
// --rust (RUST_COMBAT): rc_<name> calls the Rust export rs_combat_<name> (src/rust/pathfinding/src/combat.rs). The
// C++ bodies are linked but not run. The Rust's call counters are logged every 5 s and at exit ([Debug]
// ExperimentalLog=1).
//
// --rust-check (RUST_COMBAT_CHECK as well): two kinds of function.
//   - Compared ("check mode"): the 27 functions that write only living_combat records (and string_buffer, and the
//     CRT's rand state): the getters and setters, the defence roll, the speed share, the chain window, the protection,
//     the position modifier, the weapon tag and bone matrices, and melee_damage for the skills whose damage has no
//     effect on the world (rs_combat_melee_damage_has_effects says which). One outermost call:
//       1. the records it can write are saved (S0): this, this->opponent, the record argument and its opponent;
//       2. the C++ body runs (rc_depth > 0, so the hook lets it through, and its own calls into the unit run their
//          C++ bodies too); its rand() values are recorded (rc_rand); its records (Scpp) and result are kept;
//       3. S0 is written back and the Rust runs, its rand() calls replaying the recorded values (rsc_rand);
//       4. Scpp is written back (the game continues with the C++ state; the CRT's rand state advanced once);
//       5. result, out-parameters, records and the number of rand draws are compared (floats by bits, two NaNs equal).
//   - Trace-only: the other 31 change the world (moves played, damage dealt, effects, sounds, spells, decals, net
//     messages) and run the C++ only (rc_body_once lets one call through the hook without raising rc_depth, so the
//     compared functions they call are still compared). Their test is the frame-by-frame comparison of the --rust
//     build with the plain build (docs/future/repeatable-runs.md).
// Differences go to experimental.log ("rust combat: <name> differs ..."; the first 10 per function, then every 1000th),
// with the counters every 5 s and at exit.
//
// The shims rsc_* are the C++ the Rust calls: Character and AI members, spells, effects, sounds, the boss hooks, the
// matrix and vector units, rand.
#ifdef RUST_COMBAT

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "engine/rust/combat_rust.h"
#include "engine/effects/fx.h"
#include "engine/ai/boss_ai.h"
#include "engine/gamesound/gamesound.h"
#include "engine/objects/objects.h"
#include "engine/rendering/levelrender.h"
#include "engine/rendering/unnamed_decals_0x4bbe80.h"
#include "vsdk/os/console.h"
#include "vsdk/localize/localize.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/gr/gr.h"
#include "vsdk/bmpman/bmpman.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "experimental/experimental.h"

static const char *const fn_names[RC_COUNT] = {
    "send_net", "reset", "play_attack", "play_special", "play_flinch_secondary", "play_flinch", "pick_parry",
    "pick_dodge", "queue_counter_attack", "play_defense", "fire_weapon_missile", "attack_rating", "weapon_skill",
    "has_weapon_skill", "speed_share", "ai_choose_special", "pick_attack_move", "begin_attack", "begin_attack_thunk",
    "ranged_attack", "living_combat_test_defense", "living_combat_resolve_hit_vs", "roll_defense", "play_skill_attack",
    "resolve_exchange", "defense_in_time", "combat_position_modifier", "get_protection", "melee_damage",
    "apply_melee_hit", "combat_get_weapon_tag_position", "character_get_bone_world_matrix", "combat_spawn_hit_vfx",
    "combat_play_weapon_hit_sound", "chain_check_window", "update_exchange", "combat_spawn_spark_vfx", "update_attack",
    "update_ranged", "trigger_special_ability", "trigger_reflex_ability", "update_special",
    "character_break_paralysis_on_hit", "resolve_hit", "flinch_if_idle", "set_owner", "get_target", "set_target",
    "update", "update_boss_attack", "apply_net_exchange", "is_busy", "set_38", "blood_splot_place", "spawn_blood",
    "set_special_skill_species89", "get_special_skill", "set_40",
};
// 1: compared in check mode (melee_damage: unless its skill has effects); 0: trace-only.
static const unsigned char fn_checked[RC_COUNT] = {
    0, 1, 0, 0, 0, 0, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 0, 1, 0, 0, 1, 1, 1, 1, 0,
    1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 1, 1, 0, 0, 1, 1, 1,
};

static unsigned long long cpp_calls[RC_COUNT], fn_checks[RC_COUNT], fn_diffs[RC_COUNT];

// ---- The hook and rand ---------------------------------------------------------------------------------------------

#ifdef RUST_COMBAT_CHECK
static int rc_depth;          // > 0 while a comparison runs
static bool rc_body_once;     // the next hooked call runs its C++ body (a trace-only call)
enum { RM_PASS, RM_RECORD, RM_REPLAY };
static int rm_mode;
static int rm_buf[256], rm_n, rm_i;
static bool rm_overflow, rm_overrun;

bool rc_divert(int f)
{
    if (rc_body_once) {
        rc_body_once = false;
        cpp_calls[f]++;
        return false;
    }
    if (rc_depth > 0) {
        cpp_calls[f]++;
        return false;
    }
    return true;
}

int rc_rand()
{
    int v = rand();
    if (rm_mode == RM_RECORD) {
        if (rm_n < (int)(sizeof rm_buf / sizeof rm_buf[0]))
            rm_buf[rm_n++] = v;
        else
            rm_overflow = true;
    }
    return v;
}

// vsdk's frand(), on rc_rand.
float rc_frand() { return rc_rand() * (1.0f / 32768.0f); }

extern "C" int rsc_rand()
{
    if (rm_mode == RM_REPLAY) {
        if (rm_i < rm_n)
            return rm_buf[rm_i++];
        rm_overrun = true;
        return 0;
    }
    return rand();
}
#else
bool rc_divert(int) { return true; }
extern "C" int rsc_rand() { return rand(); }
#endif

// ---- The shims -------------------------------------------------------------------------------------------------------

extern "C" {
bool rsc_config_combat_flag() { return config_combat_flag; }
float rsc_get_skill(Character *c, int skill) { return c->get_skill(skill); }
bool rsc_skill_allowed(Character *c, int skill) { return c->skill_allowed(skill); }
bool rsc_has_status(Character *c, int status) { return c->has_status(status); }
float rsc_status_value(Character *c, int status) { return c->status_value(status); }
// The move record goes to play_move as an int, as game/combat.cpp passes it (the 64-bit build truncates the same way).
int rsc_play_move(Character *c, move_info *m, float speed, bool keep, bool clear, bool held)
{
    return c->play_move((int)(intptr_t)m, speed, keep, clear, held);
}
move_info *rsc_find_move(Character *c, int category, int id) { return c->find_move(category, id); }
move_info *rsc_find_move_alt(Character *c, int category, int id) { return c->find_move_alt(category, id); }
float rsc_move_trigger_time_left(Character *c, int trigger) { return c->move_trigger_time_left(trigger); }
int rsc_move_trigger_fired(Character *c, int trigger, bool latch) { return c->move_trigger_fired(trigger, latch); }
bool rsc_move_finished(Character *c, int anim) { return c->move_finished(anim); }
bool rsc_move_playing(Character *c, int anim) { return c->move_playing(anim, NULL); }
bool rsc_add_hp(Character *c, float delta, int source, int a, bool from_net) { return c->add_hp(delta, source, a, from_net); }
void rsc_add_ap(Character *c, float delta) { c->add_ap(delta); }
int rsc_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
float rsc_get_resistance(Character *c, int type) { return c->get_resistance(type); }
int rsc_is_moving(Character *c) { return c->is_moving(); }
float rsc_distance_between_edges(Character *c, Character *other, bool a, int b) { return c->distance_between_edges(other, a, b); }
void rsc_status_effect_add(Character *c, int status, int ms, int spell, float value, int source, bool permanent)
{
    c->status_effect_add(status, ms, spell, value, source, permanent);
}
void rsc_status_effect_cure(Character *c, int status, bool force, bool restore_fx) { c->status_effect_cure(status, force, restore_fx); }
float rsc_size_radius(Character *c) { return c->size_radius(); }
move_info *rsc_get_current_move(Character *c) { return (move_info *)c->get_current_move(); }
void rsc_get_hit_by_spell(Character *c, int spell, int source, vector3 *pos, matrix *orient, int source_type, ItemType *item,
                          float power, int preloaded)
{
    c->get_hit_by_spell(spell, source, pos, orient, source_type, item, power, preloaded);
}
int rsc_num_bones(Character *c) { return c->instance->character->mesh->skin->num_bones; }
void rsc_get_bone_transform(Character *c, vector3 *out_pos, matrix *out_orient, int bone) { c->instance->get_bone_transform(out_pos, out_orient, bone); }

bool rsc_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }
bool rsc_ai_is_attacking(Character *c) { return c->ai.is_attacking(); }
bool rsc_ai_is_combat_sub10(Character *c) { return c->ai.is_combat_sub10(); }
bool rsc_ai_is_combat_sub11(Character *c) { return c->ai.is_combat_sub11(); }
bool rsc_ai_is_disabled_any(Character *c) { return c->ai.is_disabled_any(); }
bool rsc_ai_is_combat_e_or_sneak_attack(Character *c) { return c->ai.is_combat_e_or_sneak_attack(); }
int rsc_ai_get_mode(Character *c) { return c->ai.get_mode(); }
void rsc_ai_retaliate_on_hit(Character *c, int attacker) { c->ai.retaliate_on_hit(attacker); }
void rsc_ai_knock_down(Character *c, int ms) { c->ai.knock_down(ms); }
void rsc_ai_disable_2f(Character *c) { c->ai.disable_2f(); }

bool rsc_character_is_not_boss(Character *c) { return character_is_not_boss(c); }
void rsc_counter_message(Character *c) { sprintf(string_buffer, "Queueing counter attack for %s\n", c->info->name); }
bool rsc_skill_is_combat_special(int skill) { return skill_is_combat_special(skill); }
int rsc_charinfo_collect_moves(move_info **out, int max, char_info *info, int category, int exclude, int anim_class)
{
    return charinfo_collect_moves(out, max, info, category, exclude, anim_class);
}
move_info *rsc_charinfo_find_move(char_info *info, int category, int id, bool loaded_only) { return charinfo_find_move(info, category, id, loaded_only); }
move_info *rsc_phoenix_select_ranged_move(Character *c) { return phoenix_select_ranged_move(c); }
void rsc_send_living_combat(int a, int b, int variant, move_info *defence, bool state_arg, int skill, bool special)
{
    int net_a = mp_handle_to_net(a);
    int net_b = mp_handle_to_net(b);
    mp_send_living_combat(net_a, net_b, variant, defence, state_arg, skill, special);
}
bool rsc_is_locally_controlled(Character *c) { return character_is_locally_controlled(c); }
void rsc_print_local_combat(Character *a, Character *b) { printf("Local combat sith %s and %s\n", a->get_name(), b->get_name()); }
int rsc_get_chain_skill(int slot) { return character_get_chain_skill(party_leader, slot); }
void rsc_learn_chain_skill(int skill, int count) { character_learn_chain_skill(party_leader, skill, count); }
// COMBAT_PICK_CHAIN's announcement.
void rsc_chain_message(int s)
{
    char buf_[0x50];
    strcpy(buf_, XSTR("Chain ", 215));
    strcat(buf_, localize_string_or_invalid(skill_table[s].name));
    strcat(buf_, "!");
    hud_show_message(buf_);
}
void rsc_hud_counterattack() { hud_show_message(XSTR("Counterattack!", 216)); }
void rsc_combat_mode_set(bool on) { combat_mode_set(on); }
float rsc_move_get_trigger_time(move_info *m, int trigger) { return move_get_trigger_time(m, trigger); }
int rsc_species_is_hero(int species) { return species_is_hero(species); }
void rsc_feedback_play(int species, int event, const vector3 *pos) { feedback_play(species, event, pos); }
int rsc_party_count_active() { return party_count_active(); }
void rsc_mug_message(int gold, bool show)
{
    char buf[0x80];
    sprintf(buf, XSTR("Stole %d gold!", 217), gold);
    if (show)
        hud_show_message(buf);
}
// COMBAT_SELF_CAST's multiplayer-host request.
void rsc_self_cast_mp(Character *owner, int sp)
{
    spell_cast_request req_;
    req_.caster = owner;
    req_.spell = sp;
    req_.target = owner->handle;
    req_.target_pos = &owner->pos;
    req_.layer = owner->layer;
    req_._unk14 = 0;
    req_.source_type = 6;
    req_.params = spell_prepare_cast(owner, sp, owner->handle, 0, 6, 0);
    mp_spell_cast_sync(&req_);
    spell_cast_launch_effects(&req_);
}
// The earthshaker's trip request in multiplayer (melee_damage).
void rsc_trip_mp(Character *owner, Character *c)
{
    spell_cast_request req;
    req.caster = owner;
    req.spell = SPELL_TRIP;
    req.target = c->handle;
    req.target_pos = &c->pos;
    req.layer = c->layer;
    req._unk14 = 0;
    req.source_type = 6;
    req.params = spell_prepare_cast(owner, SPELL_TRIP, c->handle, 0, 6, 0);
    mp_spell_cast_sync(&req);
    spell_cast_launch_effects(&req);
}
// COMBAT_TRIGGER_CAST's multiplayer request.
void rsc_trigger_cast_mp(Character *c, int sp, int tgt, vector3 *tpos, int tlayer, ItemType *itype, int src, float damage)
{
    spell_cast_request req_(-1);
    req_.caster = c;
    req_.spell = sp;
    req_.target = tgt;
    req_.target_pos = tpos;
    req_.layer = tlayer;
    req_.item = itype;
    req_.source_type = src;
    req_.params = spell_prepare_cast(c, sp, tgt, itype, src, damage);
    mp_spell_cast_sync(&req_);
    spell_cast_launch_effects(&req_);
}
void rsc_spell_play_hit_sound(int spell, const vector3 *pos) { spell_play_hit_sound(spell, pos); }
void rsc_spell_cast_execute(Character *c, int spell, int target, vector3 *pos, int layer, int a, int source_type, int b)
{
    spell_cast_execute(c, spell, target, pos, layer, a, source_type, b);
}
bool rsc_serpent_part_on_hit(Character *c) { return serpent_part_on_hit(c); }
int rsc_fx_attach(const char *effect, int handle, int tag, int source, bool a, bool b) { return fx_attach_to_character(effect, handle, tag, source, a, b); }
int rsc_surface_play_sound(int surface, int kind, const vector3 *pos) { return surface_play_sound(surface, kind, pos); }
int rsc_game_play_sound(int h, float volume, float pan, int unused, int group) { return game_play_sound(h, volume, pan, unused, group); }
int rsc_rand_int_range(int lo, int hi) { return rand_int_range(lo, hi); }
void rsc_tiger_restore_ride_anims(Character *c) { tiger_restore_ride_anims(c); }
Character *rsc_living_from_handle(int handle) { return living_from_handle(handle); }
int rsc_spell_fire_missile(int spell, int missile, Character *caster, Character *target, const vector3 *start, const matrix *orient)
{
    return spell_fire_missile(spell, missile, caster, target, start, orient);
}
int rsc_vim_find_tag(vim *mesh, const char *name) { return vim_find_tag(mesh, name); }
void rsc_vim_get_tag_transform(vim *mesh, int index, vector3 *pos, matrix *orient) { vim_get_tag_transform(mesh, index, pos, orient); }
void rsc_m43_pos_rot(matrix43 *out, const vector3 *pos, const matrix *rot) { *out = matrix43(*pos, *rot); }
void rsc_m43_mul(matrix43 *out, const matrix43 *a, const matrix43 *b) { *out = *a * *b; }
void rsc_m43_get_rotation(const matrix43 *m, matrix *out) { m->get_rotation(out); }
void rsc_m3_mul(matrix *out, const matrix *a, const matrix *b) { *out = *a * *b; }
void rsc_v3_normalize(vector3 *v) { v->normalize(); }
void rsc_v3_unrotate(vector3 *v, const matrix *m) { v->unrotate(*m); }
void rsc_v3_normalize_safe(vector3 *v) { v->normalize_safe(); }
void rsc_v3_random_unit_vector(vector3 *v) { v->random_unit_vector(); }
int rsc_decal_place(int bitmap, const vector3 *pos, const vector3 *u, const vector3 *v, int ms, bool lit, int colour, float depth)
{
    return decal_place(bitmap, pos, u, v, ms, lit, colour, depth);
}
int rsc_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void rsc_lighting_sample(int lobj, int face, const float *point, ubyte *r, ubyte *g, ubyte *b) { lighting_sample_stub(lobj, face, point, r, g, b); }
float rsc_rgb_to_lightened_grey(ubyte r, ubyte g, ubyte b) { return rgb_to_lightened_grey(r, g, b); }

void rsc_boss_clear_current_move(Character *c) { boss_clear_current_move(c); }
void rsc_boss_counter_hit_dispatch(Character *a, Character *d) { boss_counter_hit_dispatch(a, d); }
bool rsc_boss_move_in_range_dispatch(Character *b, Character *t) { return boss_move_in_range_dispatch(b, t); }
bool rsc_boss_attack_knocks_down_dispatch(int species) { return boss_attack_knocks_down_dispatch(species); }
bool rsc_boss_attack_stuns_dispatch(int species) { return boss_attack_stuns_dispatch(species); }
bool rsc_boss_hook_dispatch_51_c1(Character *b, Character *t) { return boss_hook_dispatch_51_c1(b, t); }
bool rsc_boss_attack_test_dispatch(living_combat *lc) { return boss_attack_test_dispatch(lc); }
bool rsc_boss_cast_special_dispatch(Character *c, int anim) { return boss_cast_special_dispatch(c, anim); }
bool rsc_boss_move_trigger_dispatch(Character *c) { return boss_move_trigger_dispatch(c); }
void rsc_boss_attack_trigger_dispatch(Character *b, Character *t) { boss_attack_trigger_dispatch(b, t); }
bool rsc_boss_attack_resolve_dispatch(living_combat *lc) { return boss_attack_resolve_dispatch(lc); }
bool rsc_character_is_serpent_part(Character *c) { return character_is_serpent_part(c); }
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

#ifdef FIXED_BUILD
#include <windows.h>
static void rust_combat_report(const char *when)
{
#ifdef RUST_COMBAT_CHECK
    const bool check = true;
#else
    const bool check = false;
#endif
    unsigned long long checks = 0, diffs = 0, rs = 0, cpp = 0;
    for (int f = 0; f < RC_COUNT; f++) {
        checks += fn_checks[f];
        diffs += fn_diffs[f];
        rs += rs_combat_counters[f];
        cpp += cpp_calls[f];
    }
    if (check)
        exp_log("rust combat: %s: %llu differences in %llu compared calls; %llu Rust calls, %llu C++ calls", when, diffs,
                checks, rs, cpp);
    else
        exp_log("rust combat: %s: %llu Rust calls", when, rs);
    for (int f0 = 0; f0 < RC_COUNT; f0 += 6) {
        char line[1024];
        int n = 0;
        for (int f = f0; f < RC_COUNT && f < f0 + 6; f++)
            n += check ? snprintf(line + n, sizeof line - n, " %s %llu/%llu/%llu/%llu", fn_names[f], rs_combat_counters[f],
                                  cpp_calls[f], fn_checks[f], fn_diffs[f])
                       : snprintf(line + n, sizeof line - n, " %s %llu", fn_names[f], rs_combat_counters[f]);
        exp_log("rust combat: %s: per function (%s):%s", when,
                check ? "Rust calls/C++ calls/compared/differences" : "Rust calls", line);
    }
    // The functions nobody called, by side. In check mode the trace-only functions run no Rust by design, so the Rust
    // side lists only the compared ones.
    for (int side = 0; side < (check ? 2 : 1); side++) {
        char line[1536];
        int n = 0, k = 0;
        for (int f = 0; f < RC_COUNT; f++) {
            if (check && side == 0 && !fn_checked[f])
                continue;
            if ((side ? cpp_calls[f] : rs_combat_counters[f]) == 0) {
                n += snprintf(line + n, sizeof line - n, "%s%s", k ? ", " : " ", fn_names[f]);
                k++;
            }
        }
        if (k)
            exp_log("rust combat: %s: NOT CALLED (%s side%s, %d functions):%s", when, side ? "C++" : "Rust",
                    check && !side ? ", compared functions" : "", k, line);
    }
}
static void rust_combat_atexit() { rust_combat_report("at exit"); }

void rust_combat_frame()
{
    static DWORD last;
    static bool started;
    DWORD now = GetTickCount();
    if (!started) {
        started = true;
        last = now;
        atexit(rust_combat_atexit);
#ifdef RUST_COMBAT_CHECK
        exp_log("rust combat: check mode (--rust-check): the combat unit's 27 compared functions run the C++ and the Rust "
                "on every outermost call (the C++ result is used), its 31 trace-only functions run the C++ only");
#else
        exp_log("rust combat: --rust: the combat unit's 58 ported functions run in Rust");
#endif
        return;
    }
    if (now - last >= 5000) {
        last = now;
        rust_combat_report("5 s");
    }
}
#else
void rust_combat_frame() {}
#endif // FIXED_BUILD

void rust_combat_level_loaded() {}

// ---- --rust: the forwarders ----------------------------------------------------------------------------------------

#ifndef RUST_COMBAT_CHECK

void rc_send_net(living_combat *self, bool state_arg, bool special) { rs_combat_send_net(self, state_arg, special); }
void rc_reset(living_combat *self) { rs_combat_reset(self); }
void rc_play_attack(living_combat *self, move_info *m) { rs_combat_play_attack(self, m); }
void rc_play_special(living_combat *self, move_info *m) { rs_combat_play_special(self, m); }
void rc_play_flinch_secondary(living_combat *self, int variant) { rs_combat_play_flinch_secondary(self, variant); }
void rc_play_flinch(living_combat *self, int variant) { rs_combat_play_flinch(self, variant); }
void rc_pick_parry(living_combat *self) { rs_combat_pick_parry(self); }
void rc_pick_dodge(living_combat *self) { rs_combat_pick_dodge(self); }
void rc_queue_counter_attack(living_combat *self) { rs_combat_queue_counter_attack(self); }
void rc_play_defense(living_combat *self) { rs_combat_play_defense(self); }
bool rc_fire_weapon_missile(living_combat *self) { return rs_combat_fire_weapon_missile(self); }
float rc_attack_rating(living_combat *self) { return rs_combat_attack_rating(self); }
float rc_weapon_skill(living_combat *self) { return rs_combat_weapon_skill(self); }
bool rc_has_weapon_skill(living_combat *self) { return rs_combat_has_weapon_skill(self); }
float rc_speed_share(living_combat *self, living_combat *other) { return rs_combat_speed_share(self, other); }
void rc_ai_choose_special(living_combat *self) { rs_combat_ai_choose_special(self); }
move_info *rc_pick_attack_move(living_combat *self, int allow_any) { return rs_combat_pick_attack_move(self, allow_any); }
void rc_begin_attack(living_combat *self) { rs_combat_begin_attack(self); }
void rc_begin_attack_thunk(living_combat *self) { rs_combat_begin_attack_thunk(self); }
void rc_ranged_attack(living_combat *self) { rs_combat_ranged_attack(self); }
bool rc_test_defense(living_combat *c, living_combat *opp) { return rs_combat_test_defense(c, opp); }
bool rc_resolve_hit_vs(living_combat *c, living_combat *opp) { return rs_combat_resolve_hit_vs(c, opp); }
void rc_roll_defense(living_combat *self, living_combat *att, bool simulate) { rs_combat_roll_defense(self, att, simulate); }
void rc_play_skill_attack(living_combat *self) { rs_combat_play_skill_attack(self); }
void rc_resolve_exchange(living_combat *self, bool one_sided) { rs_combat_resolve_exchange(self, one_sided); }
bool rc_defense_in_time(living_combat *self) { return rs_combat_defense_in_time(self); }
float rc_position_modifier(Character *attacker, Character *defender) { return rs_combat_position_modifier(attacker, defender); }
float rc_get_protection(living_combat *self) { return rs_combat_get_protection(self); }
float rc_melee_damage(living_combat *self, int unused) { return rs_combat_melee_damage(self, unused); }
void rc_apply_melee_hit(living_combat *self, bool flinch) { rs_combat_apply_melee_hit(self, flinch); }
int rc_weapon_tag_position(Character *attacker, Character *defender) { return rs_combat_weapon_tag_position(attacker, defender); }
void rc_bone_world_matrix(Character *c, int bone, vector3 *out_pos, matrix *out_orient) { rs_combat_bone_world_matrix(c, bone, out_pos, out_orient); }
void rc_spawn_hit_vfx(Character *attacker, Character *defender) { rs_combat_spawn_hit_vfx(attacker, defender); }
void rc_play_weapon_hit_sound(Character *attacker, Character *defender) { rs_combat_play_weapon_hit_sound(attacker, defender); }
float rc_chain_check_window(living_combat *self, int skill) { return rs_combat_chain_check_window(self, skill); }
void rc_update_exchange(living_combat *self) { rs_combat_update_exchange(self); }
void rc_spawn_spark_vfx(Character *attacker, Character *defender) { rs_combat_spawn_spark_vfx(attacker, defender); }
void rc_update_attack(living_combat *self) { rs_combat_update_attack(self); }
void rc_update_ranged(living_combat *self) { rs_combat_update_ranged(self); }
void rc_trigger_special_ability(living_combat *self, float damage) { rs_combat_trigger_special_ability(self, damage); }
void rc_trigger_reflex_ability(living_combat *self, float damage) { rs_combat_trigger_reflex_ability(self, damage); }
void rc_update_special(living_combat *self) { rs_combat_update_special(self); }
void rc_break_paralysis(Character *c) { rs_combat_break_paralysis(c); }
bool rc_resolve_hit(living_combat *self) { return rs_combat_resolve_hit(self); }
void rc_flinch_if_idle(living_combat *self, int variant) { rs_combat_flinch_if_idle(self, variant); }
void rc_set_owner(living_combat *self, Character *c) { rs_combat_set_owner(self, c); }
Character *rc_get_target(living_combat *self) { return rs_combat_get_target(self); }
void rc_set_target(living_combat *self, int unused, Character *c) { rs_combat_set_target(self, unused, c); }
bool rc_update(living_combat *self, int move_id) { return rs_combat_update(self, move_id); }
void rc_update_boss_attack(living_combat *self, int move_id) { rs_combat_update_boss_attack(self, move_id); }
void rc_apply_net_exchange(living_combat *self, int hit, int move, int defence, int skill, bool special) { rs_combat_apply_net_exchange(self, hit, move, defence, skill, special); }
bool rc_is_busy(living_combat *self) { return rs_combat_is_busy(self); }
void rc_set_38(living_combat *self, int s) { rs_combat_set_38(self, s); }
void rc_blood_splot_place(living_combat *self, int size, float grey) { rs_combat_blood_splot_place(self, size, grey); }
void rc_spawn_blood(living_combat *self, float damage) { rs_combat_spawn_blood(self, damage); }
void rc_set_special_skill(living_combat *self, int s) { rs_combat_set_special_skill(self, s); }
int rc_get_special_skill(living_combat *self) { return rs_combat_get_special_skill(self); }
void rc_set_40(living_combat *self, int n) { rs_combat_set_40(self, n); }

#else // RUST_COMBAT_CHECK

// ---- --rust-check: the comparison --------------------------------------------------------------------------------------

static unsigned long fn_logged[RC_COUNT];

// The records one compared call can write, saved and restored by value.
struct rc_snap {
    int n;
    living_combat *p[4];
    unsigned char v[4][sizeof(living_combat)];
};
static void snap_add(rc_snap *s, living_combat *r)
{
    if (!r)
        return;
    for (int i = 0; i < s->n; i++)
        if (s->p[i] == r)
            return;
    s->p[s->n++] = r;
}
static void snap_save(rc_snap *s) { for (int i = 0; i < s->n; i++) memcpy(s->v[i], (void *)s->p[i], sizeof(living_combat)); }
static void snap_load(const rc_snap *s) { for (int i = 0; i < s->n; i++) memcpy((void *)s->p[i], s->v[i], sizeof(living_combat)); }

// The record fields, for the difference report.
static const struct { const char *name; size_t off, size; } rec_fields[] = {
    { "owner", offsetof(living_combat, owner), 8 }, { "target", offsetof(living_combat, target), 4 },
    { "opponent", offsetof(living_combat, opponent), 8 }, { "timer", offsetof(living_combat, timer), 4 },
    { "_unk10", offsetof(living_combat, _unk10), 4 }, { "state", offsetof(living_combat, state), 4 },
    { "move_variant", offsetof(living_combat, move_variant), 4 }, { "chain_learn", offsetof(living_combat, chain_learn), 1 },
    { "chain_count", offsetof(living_combat, chain_count), 4 }, { "chain_index", offsetof(living_combat, chain_index), 4 },
    { "last_chain_skill", offsetof(living_combat, last_chain_skill), 4 }, { "attack_turn", offsetof(living_combat, attack_turn), 1 },
    { "defense_move", offsetof(living_combat, defense_move), 8 }, { "anim", offsetof(living_combat, anim), 4 },
    { "chain_skill", offsetof(living_combat, chain_skill), 4 }, { "skill", offsetof(living_combat, skill), 4 },
    { "hits", offsetof(living_combat, hits), 4 }, { "flinch_anim", offsetof(living_combat, flinch_anim), 4 },
    { "pos_mod", offsetof(living_combat, pos_mod), 4 }, { "cooldown", offsetof(living_combat, cooldown), 4 },
    { "backstab_full", offsetof(living_combat, backstab_full), 1 },
};

// One compared call: begin (S0, record rand), mid (after the C++: keep its state, restore S0, replay rand), end (after
// the Rust: keep its state, restore the C++'s), then report.
struct rc_check {
    int f;
    rc_snap s0, scpp, srs;
    int draws_cpp;
    // self_only: only `a` (reset: the constructor calls it before `opponent` is written, so it must not be read).
    rc_check(int fn, living_combat *a, living_combat *b, bool self_only = false)
    {
        f = fn;
        s0.n = 0;
        snap_add(&s0, a);
        if (a && !self_only)
            snap_add(&s0, a->opponent);
        snap_add(&s0, b);
        if (b)
            snap_add(&s0, b->opponent);
        snap_save(&s0);
        scpp = s0;
        srs = s0;
        rc_depth++;
        rm_mode = RM_RECORD;
        rm_n = 0;
        rm_overflow = false;
    }
    void mid()
    {
        rm_mode = RM_PASS;
        draws_cpp = rm_n;
        snap_save(&scpp);
        snap_load(&s0);
        rm_mode = RM_REPLAY;
        rm_i = 0;
        rm_overrun = false;
    }
    // Returns true when the call differs; `ret` is the caller's result comparison and text.
    bool end(bool ret_differs, const char *ret_text)
    {
        rm_mode = RM_PASS;
        int draws_rs = rm_i;
        bool overrun = rm_overrun;
        snap_save(&srs);
        snap_load(&scpp);
        rc_depth--;
        fn_checks[f]++;
        char what[768];
        int n = 0;
        what[0] = 0;
        if (ret_differs)
            n += snprintf(what + n, sizeof what - n, " %s", ret_text);
        for (int i = 0; i < scpp.n; i++)
            if (memcmp(scpp.v[i], srs.v[i], sizeof(living_combat)))
                for (const auto &fd : rec_fields)
                    if (memcmp(scpp.v[i] + fd.off, srs.v[i] + fd.off, fd.size))
                        n += snprintf(what + n, sizeof what - n, " rec%d.%s", i, fd.name);
        if (draws_rs != draws_cpp || overrun || rm_overflow)
            n += snprintf(what + n, sizeof what - n, " rand draws C++ %d Rust %d%s%s", draws_cpp, draws_rs,
                          overrun ? " (Rust drew more)" : "", rm_overflow ? " (record full)" : "");
        if (!n)
            return false;
        fn_diffs[f]++;
        if (fn_logged[f] < 10 || fn_diffs[f] % 1000 == 0) {
            fn_logged[f]++;
            exp_log("rust combat: %s differs (#%llu of %llu calls):%s", fn_names[f], fn_diffs[f], fn_checks[f], what);
        }
        return true;
    }
};

static bool feq(float a, float b) { return memcmp(&a, &b, 4) == 0 || (a != a && b != b); }

// A trace-only call: the C++ body, once, without a comparison.
#define TRACE(call) do { rc_body_once = true; call; } while (0)

// Comparisons by result type. The C++ runs first (the hook sees rc_depth > 0), then the Rust.
#define CHECK_VOID(F, A, B, CPP, RS) do { rc_check k_(F, A, B); CPP; k_.mid(); RS; k_.end(false, ""); } while (0)
#define CHECK_VOID_SELF(F, A, CPP, RS) do { rc_check k_(F, A, NULL, true); CPP; k_.mid(); RS; k_.end(false, ""); } while (0)
#define CHECK_RET(T, F, A, B, CPP, RS, EQ, FMT, CAST) do { \
        rc_check k_(F, A, B); T rc_ = CPP; k_.mid(); T rr_ = RS; char t_[160]; \
        bool d_ = !(EQ(rc_, rr_)); if (d_) snprintf(t_, sizeof t_, "result C++ " FMT " Rust " FMT, CAST(rc_), CAST(rr_)); \
        k_.end(d_, d_ ? t_ : ""); return rc_; } while (0)
#define EQ_PLAIN(a, b) ((a) == (b))
#define AS_DOUBLE(x) ((double)(x))
#define AS_INT(x) ((int)(x))
#define AS_PTR(x) ((void *)(x))
#define CHECK_FLOAT(F, A, B, CPP, RS) CHECK_RET(float, F, A, B, CPP, RS, feq, "%.9g", AS_DOUBLE)
#define CHECK_BOOL(F, A, B, CPP, RS) CHECK_RET(bool, F, A, B, CPP, RS, EQ_PLAIN, "%d", AS_INT)
#define CHECK_INT(F, A, B, CPP, RS) CHECK_RET(int, F, A, B, CPP, RS, EQ_PLAIN, "%d", AS_INT)
#define CHECK_PTR(T, F, A, B, CPP, RS) CHECK_RET(T, F, A, B, CPP, RS, EQ_PLAIN, "%p", AS_PTR)

// Compared.
void rc_reset(living_combat *self) { CHECK_VOID_SELF(RC_RESET, self, self->reset(), rs_combat_reset(self)); }
void rc_pick_parry(living_combat *self) { CHECK_VOID(RC_PICK_PARRY, self, NULL, self->pick_parry(), rs_combat_pick_parry(self)); }
void rc_pick_dodge(living_combat *self) { CHECK_VOID(RC_PICK_DODGE, self, NULL, self->pick_dodge(), rs_combat_pick_dodge(self)); }
// string_buffer is written by both sides (the same text) and not compared.
void rc_queue_counter_attack(living_combat *self) { CHECK_VOID(RC_QUEUE_COUNTER_ATTACK, self, NULL, self->queue_counter_attack(), rs_combat_queue_counter_attack(self)); }
float rc_attack_rating(living_combat *self) { CHECK_FLOAT(RC_ATTACK_RATING, self, NULL, self->attack_rating(), rs_combat_attack_rating(self)); }
float rc_weapon_skill(living_combat *self) { CHECK_FLOAT(RC_WEAPON_SKILL, self, NULL, self->weapon_skill(), rs_combat_weapon_skill(self)); }
bool rc_has_weapon_skill(living_combat *self) { CHECK_BOOL(RC_HAS_WEAPON_SKILL, self, NULL, self->has_weapon_skill(), rs_combat_has_weapon_skill(self)); }
float rc_speed_share(living_combat *self, living_combat *other) { CHECK_FLOAT(RC_SPEED_SHARE, self, other, self->speed_share(other), rs_combat_speed_share(self, other)); }
void rc_ai_choose_special(living_combat *self) { CHECK_VOID(RC_AI_CHOOSE_SPECIAL, self, NULL, self->ai_choose_special(), rs_combat_ai_choose_special(self)); }
move_info *rc_pick_attack_move(living_combat *self, int allow_any) { CHECK_PTR(move_info *, RC_PICK_ATTACK_MOVE, self, NULL, self->pick_attack_move(allow_any), rs_combat_pick_attack_move(self, allow_any)); }
bool rc_test_defense(living_combat *c, living_combat *opp) { CHECK_BOOL(RC_TEST_DEFENSE, c, opp, living_combat_test_defense(c, opp), rs_combat_test_defense(c, opp)); }
void rc_roll_defense(living_combat *self, living_combat *att, bool simulate) { CHECK_VOID(RC_ROLL_DEFENSE, self, att, self->roll_defense(att, simulate), rs_combat_roll_defense(self, att, simulate)); }
bool rc_defense_in_time(living_combat *self) { CHECK_BOOL(RC_DEFENSE_IN_TIME, self, NULL, self->defense_in_time(), rs_combat_defense_in_time(self)); }
float rc_position_modifier(Character *attacker, Character *defender) { CHECK_FLOAT(RC_POSITION_MODIFIER, NULL, NULL, combat_position_modifier(attacker, defender), rs_combat_position_modifier(attacker, defender)); }
float rc_get_protection(living_combat *self) { CHECK_FLOAT(RC_GET_PROTECTION, self, NULL, self->get_protection(), rs_combat_get_protection(self)); }
float rc_melee_damage(living_combat *self, int unused)
{
    if (rs_combat_melee_damage_has_effects(self->skill)) {
        float r;
        TRACE(r = self->melee_damage(unused));
        return r;
    }
    CHECK_FLOAT(RC_MELEE_DAMAGE, self, NULL, self->melee_damage(unused), rs_combat_melee_damage(self, unused));
}
int rc_weapon_tag_position(Character *attacker, Character *defender) { CHECK_INT(RC_WEAPON_TAG_POSITION, NULL, NULL, combat_get_weapon_tag_position(attacker, defender), rs_combat_weapon_tag_position(attacker, defender)); }
// The out-parameters: the C++ writes the caller's, the Rust copies of their values before the call.
void rc_bone_world_matrix(Character *c, int bone, vector3 *out_pos, matrix *out_orient)
{
    vector3 p0 = *out_pos, prs = p0;
    matrix o0 = *out_orient, ors = o0;
    rc_check k_(RC_BONE_WORLD_MATRIX, NULL, NULL);
    character_get_bone_world_matrix(c, bone, out_pos, out_orient);
    k_.mid();
    rs_combat_bone_world_matrix(c, bone, &prs, &ors);
    bool d = memcmp(&prs, out_pos, sizeof prs) || memcmp(&ors, out_orient, sizeof ors);
    char t[200] = "";
    if (d)
        snprintf(t, sizeof t, "out pos C++ %.9g %.9g %.9g Rust %.9g %.9g %.9g (or the orientation)", out_pos->x, out_pos->y,
                 out_pos->z, prs.x, prs.y, prs.z);
    k_.end(d, t);
}
float rc_chain_check_window(living_combat *self, int skill) { CHECK_FLOAT(RC_CHAIN_CHECK_WINDOW, self, NULL, self->chain_check_window(skill), rs_combat_chain_check_window(self, skill)); }
void rc_set_owner(living_combat *self, Character *c) { CHECK_VOID(RC_SET_OWNER, self, NULL, self->set_owner(c), rs_combat_set_owner(self, c)); }
Character *rc_get_target(living_combat *self) { CHECK_PTR(Character *, RC_GET_TARGET, self, NULL, self->get_target(), rs_combat_get_target(self)); }
void rc_set_target(living_combat *self, int unused, Character *c) { CHECK_VOID(RC_SET_TARGET, self, NULL, self->set_target(unused, c), rs_combat_set_target(self, unused, c)); }
bool rc_is_busy(living_combat *self) { CHECK_BOOL(RC_IS_BUSY, self, NULL, self->is_busy(), rs_combat_is_busy(self)); }
void rc_set_38(living_combat *self, int s) { CHECK_VOID(RC_SET_38, self, NULL, self->set_38(s), rs_combat_set_38(self, s)); }
void rc_set_special_skill(living_combat *self, int s) { CHECK_VOID(RC_SET_SPECIAL_SKILL, self, NULL, self->set_special_skill_species89(s), rs_combat_set_special_skill(self, s)); }
int rc_get_special_skill(living_combat *self) { CHECK_INT(RC_GET_SPECIAL_SKILL, self, NULL, self->get_special_skill(), rs_combat_get_special_skill(self)); }
void rc_set_40(living_combat *self, int n) { CHECK_VOID(RC_SET_40, self, NULL, self->set_40(n), rs_combat_set_40(self, n)); }

// Trace-only.
void rc_send_net(living_combat *self, bool state_arg, bool special) { TRACE(self->send_net(state_arg, special)); }
void rc_play_attack(living_combat *self, move_info *m) { TRACE(self->play_attack(m)); }
void rc_play_special(living_combat *self, move_info *m) { TRACE(self->play_special(m)); }
void rc_play_flinch_secondary(living_combat *self, int variant) { TRACE(self->play_flinch_secondary(variant)); }
void rc_play_flinch(living_combat *self, int variant) { TRACE(self->play_flinch(variant)); }
void rc_play_defense(living_combat *self) { TRACE(self->play_defense()); }
bool rc_fire_weapon_missile(living_combat *self) { bool r; TRACE(r = self->fire_weapon_missile()); return r; }
void rc_begin_attack(living_combat *self) { TRACE(self->begin_attack()); }
void rc_begin_attack_thunk(living_combat *self) { TRACE(self->begin_attack_thunk()); }
void rc_ranged_attack(living_combat *self) { TRACE(self->ranged_attack()); }
bool rc_resolve_hit_vs(living_combat *c, living_combat *opp) { bool r; TRACE(r = living_combat_resolve_hit_vs(c, opp)); return r; }
void rc_play_skill_attack(living_combat *self) { TRACE(self->play_skill_attack()); }
void rc_resolve_exchange(living_combat *self, bool one_sided) { TRACE(self->resolve_exchange(one_sided)); }
void rc_apply_melee_hit(living_combat *self, bool flinch) { TRACE(self->apply_melee_hit(flinch)); }
void rc_spawn_hit_vfx(Character *attacker, Character *defender) { TRACE(combat_spawn_hit_vfx(attacker, defender)); }
void rc_play_weapon_hit_sound(Character *attacker, Character *defender) { TRACE(combat_play_weapon_hit_sound(attacker, defender)); }
void rc_update_exchange(living_combat *self) { TRACE(self->update_exchange()); }
void rc_spawn_spark_vfx(Character *attacker, Character *defender) { TRACE(combat_spawn_spark_vfx(attacker, defender)); }
void rc_update_attack(living_combat *self) { TRACE(self->update_attack()); }
void rc_update_ranged(living_combat *self) { TRACE(self->update_ranged()); }
void rc_trigger_special_ability(living_combat *self, float damage) { TRACE(self->trigger_special_ability(damage)); }
void rc_trigger_reflex_ability(living_combat *self, float damage) { TRACE(self->trigger_reflex_ability(damage)); }
void rc_update_special(living_combat *self) { TRACE(self->update_special()); }
void rc_break_paralysis(Character *c) { TRACE(character_break_paralysis_on_hit(c)); }
bool rc_resolve_hit(living_combat *self) { bool r; TRACE(r = self->resolve_hit()); return r; }
void rc_flinch_if_idle(living_combat *self, int variant) { TRACE(self->flinch_if_idle(variant)); }
bool rc_update(living_combat *self, int move_id) { bool r; TRACE(r = self->update(move_id)); return r; }
void rc_update_boss_attack(living_combat *self, int move_id) { TRACE(self->update_boss_attack(move_id)); }
void rc_apply_net_exchange(living_combat *self, int hit, int move, int defence, int skill, bool special) { TRACE(self->apply_net_exchange(hit, move, defence, skill, special)); }
void rc_blood_splot_place(living_combat *self, int size, float grey) { TRACE(self->blood_splot_place(size, grey)); }
void rc_spawn_blood(living_combat *self, float damage) { TRACE(self->spawn_blood(damage)); }

#endif // RUST_COMBAT_CHECK

#endif // RUST_COMBAT
