// The Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/spells.md, 2026-12-15): the glue of the module spells
// (game/spells.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_SPELLS. Not original code.
//
// --rust (RUST_SPELLS): each of the 36 ported public names forwards to the Rust export rs_spells_<name>
// (src/rust/pathfinding/src/spells.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not called.
// spells_parse_table, spell_spawn_creature and spell_cast_execute stay C++ (destructor locals). The Rust's call
// counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_SPELLS_CHECK as well):
//   - the 16 trace-only functions run the C++ only: the parsing helpers (spells_parse_sound advances the TextFile,
//     spells_free_strings releases the string pool), the sounds (sound_ref_load loads and keeps a handle, the sound
//     plays), every function that creates or changes effect objects, avoidance areas, vfx instance nodes, missiles or
//     characters (spell_cast_launch_effects, the ground effects and their floor probes, spell_effect_obj_set_timer,
//     spell_spawn_hit_fx, spell_launch_missile, spell_fire_missile, summon_create, summon_dismiss, cmd_summon). Their
//     test is the frame-by-frame state trace of the --rust build against the plain build and the difftest.
//   - the 20 check-mode functions run both sides, the Rust first; only the outermost entry compares (the depth guard
//     sends nested calls straight to the C++ body, counted as C++ calls). The snapshot: the rand state (frand in
//     spell_prepare_cast, spell_roll_amount); spells, spell_missiles and spell_effects for spells_reset_runtime;
//     spell_missiles for spell_missile_remove; spell_effects (and a freed record outside it) for the effect record
//     functions; the two out floats of spell_compute_resist. The others only read. Callees inside a snapshot, other
//     modules' included: living_from_handle, distance, Character::is_enemy / get_skill / get_max_stat /
//     get_resistance / has_status, party_count_active, exp_fix_opt_in (each side has its own first-call flag): reads.
//     spell_prepare_cast of the creature spells 0x1c, 0x4f and 0x64 calls spell_spawn_creature, which moves living
//     entities between lists: those calls run the C++ alone (counted as C++ calls).
//   - spell_prepare_cast's result: the C++ never writes bit 0 of the bit-field word, nor the slots a case leaves; both
//     sides start from a zeroed buffer. Its 0x65 case recurses into a temporary of its frame and copies it whole (stack
//     contents in bit 0, in slots 10-11 for mode 10, in every slot when the inner call returns early), so slots 10-11
//     are not compared for mode 10, no slot for spell 0x65 with mode -1, and bit 0 never.
#if defined(RUST_SPELLS) && !defined(RUST_SPELLS_RETIRED)   // --retire: the whole file is empty (round 15; src/rust/pathfinding/src/rewire/spells.rs)

#include <string.h>
#include <stdio.h>
#include <new>
#include "engine/rust/spells_rust.h"
#include "engine/spells/spells.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/item_paging.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/effects/fx.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/levelrender.h"
#include "engine/rendering/unnamed_render_scene_0x481680.h"
#include "engine/camera/camera.h"
#include "vsdk/os/console.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/parse/parse.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/geom/vfx.h"
#include "summoner/player/player.h"
#include "summoner/interface/new_hud.h"
#include "summoner/multi/multispell.h"
#include "summoner/multi/unnamed_netsession_0x440b40.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "levelscripts/savegame.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_PARSE_SOUND, F_FREE_STRINGS, F_RESET_RUNTIME, F_FIND_BY_NAME, F_FIND_BY_CAST_ID, F_GET_GROUP, F_GET_CAST_EFFECT,
    F_GET_EFFECT_1C, F_GET_HIT_EFFECT, F_DAMAGE_TYPE_TO_STATUS, F_STATUS_MODIFIER, F_DURATION_MS, F_STATUS_DURATION,
    F_PREPARE_CAST, F_COMPUTE_RESIST, F_LAUNCH_EFFECTS, F_POOL_FULL, F_CAST_SOUND, F_HIT_SOUND, F_SOUND_34,
    F_PLACE_GROUND, F_FIND_GROUND, F_PROBE_GROUND, F_SET_TIMER, F_SPAWN_HIT_FX, F_MISSILE_REMOVE, F_LAUNCH_MISSILE,
    F_FIRE_MISSILE, F_SUMMON_CREATE, F_SUMMON_DISMISS, F_TARGET_VALUE, F_ROLL_AMOUNT, F_EFFECT_ADD, F_EFFECT_ALLOC,
    F_EFFECT_FREE, F_CMD_SUMMON, F_COUNT
};
static_assert(F_COUNT == RS_SPELLS_COUNT, "rust_spells: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "spells_parse_sound", "spells_free_strings", "spells_reset_runtime", "spell_find_by_name", "spell_find_by_cast_id",
    "spell_get_group", "spell_get_cast_effect", "spell_get_effect_1c", "spell_get_hit_effect", "damage_type_to_status",
    "status_effect_modifier", "spell_get_duration_ms", "status_effect_duration", "spell_prepare_cast",
    "spell_compute_resist", "spell_cast_launch_effects", "spell_effect_pool_full", "spell_play_cast_sound",
    "spell_play_hit_sound", "spell_play_sound_34", "spell_place_ground_effect", "spell_find_ground_points",
    "spell_probe_ground_point", "spell_effect_obj_set_timer", "spell_spawn_hit_fx", "spell_missile_remove",
    "spell_launch_missile", "spell_fire_missile", "summon_create", "summon_dismiss", "spell_target_value",
    "spell_roll_amount", "spell_effect_add", "spell_effect_alloc", "spell_effect_free", "cmd_summon",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0,
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_SPELLS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_spells_cb_is_enemy(Character *c, Character *other) { return c->is_enemy(other); }
float rs_spells_cb_get_skill(Character *c, int skill) { return c->get_skill(skill); }
int rs_spells_cb_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
float rs_spells_cb_get_resistance(Character *c, int kind) { return c->get_resistance(kind); }
bool rs_spells_cb_has_status(Character *c, int status) { return c->has_status(status); }
int rs_spells_cb_get_team(Character *c) { return c->get_team(); }
void rs_spells_cb_set_team(Character *c, int team) { c->set_team(team); }
void rs_spells_cb_set_ai_active(Character *c, int on) { c->set_ai_active(on); }
void rs_spells_cb_ai_class_die(Character *c) { c->ai.class_die(); }
void rs_spells_cb_apply_hit_effects(Character *c, spell_hit *h) { c->spell_apply_hit_effects(h); }
void rs_spells_cb_timer_invalidate(GameTimer *t) { t->invalidate(); }
void rs_spells_cb_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
#endif
int rs_spells_cb_root_bone(Character *c) { return c->instance->character->mesh->skin->root_bone; }
#ifndef RUST_SPELLS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_spells_cb_get_bone_transform(Character *c, vector3 *pos, matrix *orient, int bone)
{
    c->instance->get_bone_transform(pos, orient, bone);
}
#endif
void rs_spells_cb_vfx_process(effect_object *fx) { fx->instance->process(0, &fx->pos, &fx->orient); }
#ifndef RUST_SPELLS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_spells_cb_vfx_find_tag(effect_object *fx, const char *name) { return fx->instance->find_tag(name); }
void rs_spells_cb_vfx_get_tag_transform(effect_object *fx, int tag) { fx->instance->get_tag_transform(tag, 1, 1); }
void rs_spells_cb_vfx_get_node_transform(effect_object *fx, vector3 *pos, matrix *orient, int node)
{
    fx->instance->get_node_transform(pos, orient, node);
}
#endif
void rs_spells_cb_vfx_set_node_world(effect_object *fx, int node, const vector3 *pos, const matrix *orient)
{
    fx->instance->get_node_world_transform(node, *pos, *orient, 0, 0, 1);
}
#ifndef RUST_SPELLS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_spells_cb_tf_accept(TextFile *tf, const char *s) { return tf->Accept(s); }
#endif
void rs_spells_cb_tf_parse_string(TextFile *tf, char *buf, int size) { tf->ParseString(buf, size, '"', '"'); }
#ifndef RUST_SPELLS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float rs_spells_cb_tf_parse_float(TextFile *tf) { return tf->ParseFloat(); }
const char *rs_spells_cb_pool_add(const char *s) { return spell_string_pool.Add(s); }
void rs_spells_cb_pool_release() { spell_string_pool.Release(); }
int rs_spells_cb_savegame_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }
void rs_spells_cb_camera_sequence(vector3 *pos, matrix *m) { game_camera.set_sequence_transform(pos, m); }
#endif
int rs_spells_cb_ghost_stage() { return ghost_stage; }
long long rs_spells_cb_mp_local_flags() { return mp_local_player ? (long long)mp_local_player->flags : -1; }
#ifndef RUST_SPELLS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float rs_spells_cb_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
void rs_spells_cb_normalize_safe(vector3 *v) { v->normalize_safe(); }
#endif
void rs_spells_cb_unrotated(vector3 *out, const vector3 *v, const matrix *m) { *out = v->unrotated(*m); }
void rs_spells_cb_rotated(vector3 *out, const vector3 *v, const matrix *m) { *out = v->rotated(*m); }
#ifndef RUST_SPELLS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float rs_spells_cb_v2_normalize(vector2 *v) { return v->normalize(); }
#endif
void rs_spells_cb_matrix_ruf(matrix *m, const vector3 *r, const vector3 *u, const vector3 *f) { new (m) matrix(*r, *u, *f); }
#ifndef RUST_SPELLS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_spells_cb_set_from_forward_up(matrix *m, const vector3 *f, const vector3 *u) { m->set_from_forward_up(*f, *u); }
void rs_spells_cb_set_from_forward(matrix *m, const vector3 *f) { m->set_from_forward(*f); }
void rs_spells_cb_set_from_axis_angle(matrix *m, const vector3 *axis, float angle) { m->set_from_axis_angle(*axis, angle); }
void rs_spells_cb_matrix43_compose(const matrix *oa, const vector3 *pa, matrix *ob, vector3 *pb)
{
    matrix43_compose(oa, pa, ob, pb);
}
float rs_spells_cb_angle_and_axis(const vector3 *a, const vector3 *b, const vector3 *axis)
{
    return vector3_angle_and_axis(a, b, axis);
}
Character *rs_spells_cb_living_from_handle(int h) { return living_from_handle(h); }
obj *rs_spells_cb_obj_from_handle(int h) { return obj_from_handle(h); }
obj *rs_spells_cb_obj_from_handle_b(int h) { return obj_from_handle_b(h); }
float rs_spells_cb_frand() { return frand(); }
void rs_spells_cb_spawn_creature(Character **out, Character *caster, int spell) { spell_spawn_creature(out, caster, spell); }
#endif
int rs_spells_cb_fx_attach(const char *eff, int h) { return fx_attach_to_character(eff, h, -1, -1, false, false); }
#ifndef RUST_SPELLS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_spells_cb_fx_set_target(int fx, int target) { fx_set_target(fx, target); }
int rs_spells_cb_fx_spell_area(int spell, int caster, const vector3 *pos, spell_cast_params *p)
{
    return fx_create_spell_area(spell, caster, pos, p);
}
int rs_spells_cb_fx_effect_near(int spell, int caster, int owner, int ms)
{
    return fx_create_spell_effect_near(spell, caster, owner, ms);
}
int rs_spells_cb_fx_effect_at(int spell, int caster, int owner, int ms, const vector3 *pos, const matrix *m)
{
    return fx_create_spell_effect_at(spell, caster, owner, ms, pos, m);
}
void rs_spells_cb_fx_find_spawn_point(matrix *out, Character *c, float d) { fx_find_spawn_point(out, c, d); }
int rs_spells_cb_fx_ground_effect(int spell, int caster, const vector3 *pos, const matrix *m)
{
    return fx_create_ground_effect(spell, caster, pos, m);
}
#endif
int rs_spells_cb_fx_add_effect(const char *name, const vector3 *pos, const matrix *m, int flag)
{
    return fx_add_effect(name, pos, m, flag);
}
#ifndef RUST_SPELLS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_spells_cb_fx_missile(int spell, const vector3 *start, const matrix *m, int caster, int target)
{
    return fx_create_missile(spell, start, m, caster, target);
}
void rs_spells_cb_fx_destroy(int h) { fx_destroy(h); }
void rs_spells_cb_fx_summon_hook(int fx, int arg) { fx_summon_hook_stub(fx, arg); }
int rs_spells_cb_summon_spawn_effect(const char *eff, const vector3 *pos, const matrix *m, Character *c, int ms,
                                     float radius, int layer)
{
    return summon_spawn_effect(eff, pos, m, c, ms, radius, layer);
}
int rs_spells_cb_avoid_area_add(avoid_area_desc *d) { return avoid_area_add(d); }
void rs_spells_cb_lobj_raycast_all(lobj_ray *ray, lobj_hit *hit) { lobj_raycast_all(ray, hit); }
void rs_spells_cb_sound_ref_load(sound_ref *r) { sound_ref_load(r, false); }
int rs_spells_cb_sound_play_3d_at(int h, const vector3 *pos) { return sound_play_3d_at(h, pos); }
#endif
int rs_spells_cb_game_play_sound(int h) { return game_play_sound(h, 1.0f, 0.0f, 0, 0); }
#ifndef RUST_SPELLS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_spells_cb_hud_dead_clear_popups() { hud_dead_clear_popups(); }
int rs_spells_cb_party_count_active() { return party_count_active(); }
int rs_spells_cb_exp_fix_opt_in(const char *key) { return exp_fix_opt_in(key); }
int rs_spells_cb_summon_find_charinfo(int spell) { return summon_find_charinfo(spell); }
int rs_spells_cb_xp_for_level(int level) { return xp_for_level(level); }
#endif
Character *rs_spells_cb_living_entity_create(int ty, int ci, const vector3 *p, const matrix *m, int layer, int level,
                                             bool placed)
{
    return living_entity_create(ty, ci, p, m, true, layer, level, 1, placed);
}
#ifndef RUST_SPELLS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_spells_cb_charinfo_find_by_species(int sp) { return charinfo_find_by_species(sp); }
item_info *rs_spells_cb_unequip_slot(Character *c, int slot) { return character_unequip_slot(c, slot, true); }
void rs_spells_cb_item_free(item_info *item) { item_free(item); }
int rs_spells_cb_item_page_in(int ty, int slot, int unused) { return item_page_in(ty, slot, unused); }
Player *rs_spells_cb_player_alloc_slot() { return player_alloc_slot(); }
Player *rs_spells_cb_player_from_handle(int h) { return player_from_handle(h); }
void rs_spells_cb_ai_group_add_member(ai_group *g, Character *c) { ai_group_add_member(g, c); }
void rs_spells_cb_cutscene_play(const char *name) { cutscene_play(name); }
void rs_spells_cb_fade_out_start() { levelrender_fade_out_start(); }
#endif
void rs_spells_cb_mp_broadcast_summon_handle(int h) { mp_broadcast_summon_handle(h); }
void rs_spells_cb_mp_summon_map_handle(int h) { mp_summon_map_handle(h); }
void rs_spells_cb_mp_summon_claim_release() { mp_summon_claim_release(); }
#ifndef RUST_SPELLS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_spells_cb_process_command(int types) { process_command(types); }
#endif
void rs_spells_cb_console_unknown_summon(const char *arg) { console_printf("Unknown summon type : \"%s\"", arg); }
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "spells", F_COUNT, fn_names, rs_spells_counters, fn_checked);

#ifdef RUST_SPELLS_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", NULL); }

void rust_spells_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1: {
        int k = 0;
        for (int f = 0; f < F_COUNT; f++)
            k += fn_checked[f];
        if (check_build)
            exp_log("rust spells: check mode (--rust-check): the spells unit's %d check-mode functions run the Rust and "
                    "the C++ (the C++ result is used); its %d trace-only functions run the C++ alone", k, F_COUNT - k);
        else
            exp_log("rust spells: --rust: the spells unit's %d functions run in Rust", F_COUNT);
        break;
    }
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", NULL);
        break;
    }
}
#else
void rust_spells_frame() {}
#endif // FIXED_BUILD

void rust_spells_level_loaded() {}

#ifndef RUST_SPELLS_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void spells_parse_sound(TextFile *tf, spell_info *spell, sound_ref *ref) { rs_spells_spells_parse_sound(tf, spell, ref); }
void spells_free_strings() { rs_spells_spells_free_strings(); }
void spells_reset_runtime() { rs_spells_spells_reset_runtime(); }
int spell_find_by_name(const char *name) { return rs_spells_spell_find_by_name(name); }
int spell_find_by_cast_id(int id) { return rs_spells_spell_find_by_cast_id(id); }
int spell_get_group(int spell) { return rs_spells_spell_get_group(spell); }
const char *spell_get_cast_effect(int spell) { return rs_spells_spell_get_cast_effect(spell); }
const char *spell_get_effect_1c(int spell) { return rs_spells_spell_get_effect_1c(spell); }
const char *spell_get_hit_effect(int spell) { return rs_spells_spell_get_hit_effect(spell); }
int damage_type_to_status(int spell) { return rs_spells_damage_type_to_status(spell); }
float status_effect_modifier(int status, int level) { return rs_spells_status_effect_modifier(status, level); }
int spell_get_duration_ms(int spell, int level) { return rs_spells_spell_get_duration_ms(spell, level); }
int status_effect_duration(int status) { return rs_spells_status_effect_duration(status); }
spell_cast_params spell_prepare_cast(Character *caster, int spell, int target, ItemType *item, int source_type,
                                     float power)
{
    spell_cast_params p;   // the caller's return slot (NRVO), updated as the C++ updates it
    rs_spells_spell_prepare_cast(&p, caster, spell, target, item, source_type, power);
    return p;
}
void spell_compute_resist(float *out_magic_resist, float *out_resist, int spell, Character *caster, Character *target,
                          int power, int source_type)
{
    rs_spells_spell_compute_resist(out_magic_resist, out_resist, spell, caster, target, power, source_type);
}
void spell_cast_launch_effects(spell_cast_request *req) { rs_spells_spell_cast_launch_effects(req); }
bool spell_effect_pool_full() { return rs_spells_spell_effect_pool_full(); }
void spell_play_cast_sound(int spell, Character *c) { rs_spells_spell_play_cast_sound(spell, c); }
void spell_play_hit_sound(int spell, const vector3 *pos) { rs_spells_spell_play_hit_sound(spell, pos); }
void spell_play_sound_34(int spell, const vector3 *pos) { rs_spells_spell_play_sound_34(spell, pos); }
int spell_place_ground_effect(int spell, int caster, const vector3 *pos, int owner, const matrix *orient)
{
    return rs_spells_spell_place_ground_effect(spell, caster, pos, owner, orient);
}
void spell_find_ground_points(vector3 *out, int first, int last, effect_object *fx)
{
    rs_spells_spell_find_ground_points(out, first, last, fx);
}
bool spell_probe_ground_point(effect_object *fx, int node, vector3 *point)
{
    return rs_spells_spell_probe_ground_point(fx, node, point);
}
void spell_effect_obj_set_timer(int caster, int handle, const vector3 *pos, int owner, const matrix *orient)
{
    rs_spells_spell_effect_obj_set_timer(caster, handle, pos, owner, orient);
}
int spell_spawn_hit_fx(int caster, const vector3 *pos, int owner, const matrix *orient)
{
    return rs_spells_spell_spawn_hit_fx(caster, pos, owner, orient);
}
int spell_missile_remove(int handle) { return rs_spells_spell_missile_remove(handle); }
void spell_launch_missile(Character *caster, int handle) { rs_spells_spell_launch_missile(caster, handle); }
int spell_fire_missile(int spell, int missile, Character *caster, Character *target, const vector3 *start,
                       const matrix *orient)
{
    return rs_spells_spell_fire_missile(spell, missile, caster, target, start, orient);
}
void summon_create(Character *caster, vector3 *pos, int layer, int spell, int existing)
{
    rs_spells_summon_create(caster, pos, layer, spell, existing);
}
void summon_dismiss(int handle) { rs_spells_summon_dismiss(handle); }
float spell_target_value(Character *target, int spell) { return rs_spells_spell_target_value(target, spell); }
float spell_roll_amount(Character *target, int spell, int count, int die, float resist)
{
    return rs_spells_spell_roll_amount(target, spell, count, die, resist);
}
spell_effect *spell_effect_add(const spell_effect *rec) { return rs_spells_spell_effect_add(rec); }
spell_effect *spell_effect_alloc() { return rs_spells_spell_effect_alloc(); }
void spell_effect_free(spell_effect *e) { rs_spells_spell_effect_free(e); }
void cmd_summon() { rs_spells_cmd_summon(); }

#else // RUST_SPELLS_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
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
unsigned long long rust_spells_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// A function returning a value, with `setup` adding the snapshot ranges it writes (nothing for the read-only ones).
#define CK_RET(F, T, ck, setup, rs_call, cpp_call)                                                                     \
    do {                                                                                                               \
        NESTED(F, cpp_call);                                                                                           \
        rg_check ck_;                                                                                                  \
        ck_begin(&ck_, F);                                                                                             \
        setup;                                                                                                         \
        ck_save();                                                                                                     \
        T r = rs_call;                                                                                                 \
        ck_mid(&ck_);                                                                                                  \
        T k = cpp_call;                                                                                                \
        ck(&ck_, "result", r, k);                                                                                      \
        ck_end(&ck_);                                                                                                  \
        return k;                                                                                                      \
    } while (0)
#define CK_PURE(F, T, ck, rs_call, cpp_call) CK_RET(F, T, ck, (void)0, rs_call, cpp_call)
#define CK_RAND(F, T, ck, rs_call, cpp_call) CK_RET(F, T, ck, rg_snap_rand(&snap), rs_call, cpp_call)
static void ck_float(rg_check *c, const char *what, float r, float k) { rg_ck_f(c, what, r, k); }
static void ck_ptr(rg_check *c, const char *what, const void *r, const void *k) { rg_ck_p(c, what, r, k); }
static void add_effects() { RG_SNAP_VAR(&snap, spell_effects); }

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

void spells_parse_sound(TextFile *tf, spell_info *spell, sound_ref *ref)
{
    TRACE_ONLY(F_PARSE_SOUND, cpp_spells_parse_sound(tf, spell, ref));
}
void spells_free_strings() { TRACE_ONLY(F_FREE_STRINGS, cpp_spells_free_strings()); }
void spell_cast_launch_effects(spell_cast_request *req) { TRACE_ONLY(F_LAUNCH_EFFECTS, cpp_spell_cast_launch_effects(req)); }
void spell_play_cast_sound(int spell, Character *c) { TRACE_ONLY(F_CAST_SOUND, cpp_spell_play_cast_sound(spell, c)); }
void spell_play_hit_sound(int spell, const vector3 *pos) { TRACE_ONLY(F_HIT_SOUND, cpp_spell_play_hit_sound(spell, pos)); }
void spell_play_sound_34(int spell, const vector3 *pos) { TRACE_ONLY(F_SOUND_34, cpp_spell_play_sound_34(spell, pos)); }
int spell_place_ground_effect(int spell, int caster, const vector3 *pos, int owner, const matrix *orient)
{
    TRACE_ONLY(F_PLACE_GROUND, cpp_spell_place_ground_effect(spell, caster, pos, owner, orient));
}
void spell_find_ground_points(vector3 *out, int first, int last, effect_object *fx)
{
    TRACE_ONLY(F_FIND_GROUND, cpp_spell_find_ground_points(out, first, last, fx));
}
bool spell_probe_ground_point(effect_object *fx, int node, vector3 *point)
{
    TRACE_ONLY(F_PROBE_GROUND, cpp_spell_probe_ground_point(fx, node, point));
}
void spell_effect_obj_set_timer(int caster, int handle, const vector3 *pos, int owner, const matrix *orient)
{
    TRACE_ONLY(F_SET_TIMER, cpp_spell_effect_obj_set_timer(caster, handle, pos, owner, orient));
}
int spell_spawn_hit_fx(int caster, const vector3 *pos, int owner, const matrix *orient)
{
    TRACE_ONLY(F_SPAWN_HIT_FX, cpp_spell_spawn_hit_fx(caster, pos, owner, orient));
}
void spell_launch_missile(Character *caster, int handle) { TRACE_ONLY(F_LAUNCH_MISSILE, cpp_spell_launch_missile(caster, handle)); }
int spell_fire_missile(int spell, int missile, Character *caster, Character *target, const vector3 *start,
                       const matrix *orient)
{
    TRACE_ONLY(F_FIRE_MISSILE, cpp_spell_fire_missile(spell, missile, caster, target, start, orient));
}
void summon_create(Character *caster, vector3 *pos, int layer, int spell, int existing)
{
    TRACE_ONLY(F_SUMMON_CREATE, cpp_summon_create(caster, pos, layer, spell, existing));
}
void summon_dismiss(int handle) { TRACE_ONLY(F_SUMMON_DISMISS, cpp_summon_dismiss(handle)); }
void cmd_summon() { TRACE_ONLY(F_CMD_SUMMON, cpp_cmd_summon()); }

// ---- The check-mode functions that write ----------------------------------------------------------------------------

void spells_reset_runtime()
{
    NESTED(F_RESET_RUNTIME, cpp_spells_reset_runtime());
    rg_check c;
    ck_begin(&c, F_RESET_RUNTIME);
    RG_SNAP_VAR(&snap, spell_missiles);
    RG_SNAP_VAR(&snap, spells);
    add_effects();
    ck_save();
    rs_spells_spells_reset_runtime();
    ck_mid(&c);
    cpp_spells_reset_runtime();
    ck_end(&c);
}
int spell_missile_remove(int handle)
{
    CK_RET(F_MISSILE_REMOVE, int, rg_ck_i, RG_SNAP_VAR(&snap, spell_missiles), rs_spells_spell_missile_remove(handle),
           cpp_spell_missile_remove(handle));
}
spell_effect *spell_effect_add(const spell_effect *rec)
{
    CK_RET(F_EFFECT_ADD, spell_effect *, ck_ptr, add_effects(), rs_spells_spell_effect_add(rec), cpp_spell_effect_add(rec));
}
spell_effect *spell_effect_alloc()
{
    CK_RET(F_EFFECT_ALLOC, spell_effect *, ck_ptr, add_effects(), rs_spells_spell_effect_alloc(), cpp_spell_effect_alloc());
}
void spell_effect_free(spell_effect *e)
{
    NESTED(F_EFFECT_FREE, cpp_spell_effect_free(e));
    rg_check c;
    ck_begin(&c, F_EFFECT_FREE);
    add_effects();
    if (e && (e < spell_effects || e >= spell_effects + MAX_SPELL_EFFECTS))
        rg_snap_add(&snap, "e", e, sizeof(unsigned int));   // a record outside the array (no lower bound check)
    ck_save();
    rs_spells_spell_effect_free(e);
    ck_mid(&c);
    cpp_spell_effect_free(e);
    ck_end(&c);
}
void spell_compute_resist(float *out_magic_resist, float *out_resist, int spell, Character *caster, Character *target,
                          int power, int source_type)
{
    NESTED(F_COMPUTE_RESIST, cpp_spell_compute_resist(out_magic_resist, out_resist, spell, caster, target, power,
                                                      source_type));
    rg_check c;
    ck_begin(&c, F_COMPUTE_RESIST);
    rg_snap_add(&snap, "out_magic_resist", out_magic_resist, sizeof(float));
    rg_snap_add(&snap, "out_resist", out_resist, sizeof(float));
    ck_save();
    rs_spells_spell_compute_resist(out_magic_resist, out_resist, spell, caster, target, power, source_type);
    ck_mid(&c);
    cpp_spell_compute_resist(out_magic_resist, out_resist, spell, caster, target, power, source_type);
    ck_end(&c);
}

// The C++ result into a zeroed buffer (copy elision: the body writes it in place, as into a caller's slot).
static void cpp_prepare_into(spell_cast_params *dst, Character *caster, int spell, int target, ItemType *item,
                             int source_type, float power)
{
    memset(dst, 0, sizeof *dst);
    new (dst) spell_cast_params(cpp_spell_prepare_cast(caster, spell, target, item, source_type, power));
}
spell_cast_params spell_prepare_cast(Character *caster, int spell, int target, ItemType *item, int source_type,
                                     float power)
{
    spell_cast_params k;
    if (rg_nested(&M, F_PREPARE_CAST) || spell == 0x1c || spell == 0x4f || spell == 0x64) {
        // nested, or a creature spell (spell_spawn_creature moves living entities between lists): the C++ alone
        if (!M.depth)
            M.cpp[F_PREPARE_CAST]++;
        cpp_prepare_into(&k, caster, spell, target, item, source_type, power);
        return k;
    }
    rg_check c;
    ck_begin(&c, F_PREPARE_CAST);
    rg_snap_rand(&snap);
    ck_save();
    spell_cast_params r;
    memset(&r, 0, sizeof r);
    rs_spells_spell_prepare_cast(&r, caster, spell, target, item, source_type, power);
    ck_mid(&c);
    cpp_prepare_into(&k, caster, spell, target, item, source_type, power);
    unsigned rw[13], kw[13];
    memcpy(rw, &r, sizeof rw);
    memcpy(kw, &k, sizeof kw);
    // 0x65's recursion: mode 10 leaves slots 10-11, an early return of the inner call (mode -1) every slot, as the C++'s
    // frame held them
    int words = k.mode == 10 ? 11 : spell == 0x65 && k.mode == -1 ? 1 : 13;
    rg_ck_i(&c, "params word", rw[0] & ~1u, kw[0] & ~1u);
    for (int i = 1; i < words; i++)
        if (rw[i] != kw[i]) {
            rg_note(&c, " params slot %d rs %08x cpp %08x;", i - 1, rw[i], kw[i]);
            break;
        }
    ck_end(&c);
    return k;
}

// ---- The check-mode functions: read only (or rand only) -------------------------------------------------------------

int spell_find_by_name(const char *name)
{
    CK_PURE(F_FIND_BY_NAME, int, rg_ck_i, rs_spells_spell_find_by_name(name), cpp_spell_find_by_name(name));
}
int spell_find_by_cast_id(int id)
{
    CK_PURE(F_FIND_BY_CAST_ID, int, rg_ck_i, rs_spells_spell_find_by_cast_id(id), cpp_spell_find_by_cast_id(id));
}
int spell_get_group(int spell) { CK_PURE(F_GET_GROUP, int, rg_ck_i, rs_spells_spell_get_group(spell), cpp_spell_get_group(spell)); }
const char *spell_get_cast_effect(int spell)
{
    CK_PURE(F_GET_CAST_EFFECT, const char *, ck_ptr, rs_spells_spell_get_cast_effect(spell), cpp_spell_get_cast_effect(spell));
}
const char *spell_get_effect_1c(int spell)
{
    CK_PURE(F_GET_EFFECT_1C, const char *, ck_ptr, rs_spells_spell_get_effect_1c(spell), cpp_spell_get_effect_1c(spell));
}
const char *spell_get_hit_effect(int spell)
{
    CK_PURE(F_GET_HIT_EFFECT, const char *, ck_ptr, rs_spells_spell_get_hit_effect(spell), cpp_spell_get_hit_effect(spell));
}
int damage_type_to_status(int spell)
{
    CK_PURE(F_DAMAGE_TYPE_TO_STATUS, int, rg_ck_i, rs_spells_damage_type_to_status(spell), cpp_damage_type_to_status(spell));
}
float status_effect_modifier(int status, int level)
{
    CK_PURE(F_STATUS_MODIFIER, float, ck_float, rs_spells_status_effect_modifier(status, level),
            cpp_status_effect_modifier(status, level));
}
int spell_get_duration_ms(int spell, int level)
{
    CK_PURE(F_DURATION_MS, int, rg_ck_i, rs_spells_spell_get_duration_ms(spell, level), cpp_spell_get_duration_ms(spell, level));
}
int status_effect_duration(int status)
{
    CK_PURE(F_STATUS_DURATION, int, rg_ck_i, rs_spells_status_effect_duration(status), cpp_status_effect_duration(status));
}
bool spell_effect_pool_full() { CK_PURE(F_POOL_FULL, bool, rg_ck_i, rs_spells_spell_effect_pool_full(), cpp_spell_effect_pool_full()); }
float spell_target_value(Character *target, int spell)
{
    CK_PURE(F_TARGET_VALUE, float, ck_float, rs_spells_spell_target_value(target, spell), cpp_spell_target_value(target, spell));
}
float spell_roll_amount(Character *target, int spell, int count, int die, float resist)
{
    CK_RAND(F_ROLL_AMOUNT, float, ck_float, rs_spells_spell_roll_amount(target, spell, count, die, resist),
            cpp_spell_roll_amount(target, spell, count, die, resist));
}

#endif // RUST_SPELLS_CHECK

#endif // RUST_SPELLS
