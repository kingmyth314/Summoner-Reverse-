// The Rust port, round 5 (docs/future/rust-port.md, src/rust/notes/fx.md, 2026-12-15): the glue of the module fx
// (game/unnamed_fx_0x489c40.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_FX. Not original
// code.
//
// --rust (RUST_FX): each of the 54 ported public names forwards to the Rust export rs_fx_<name>
// (src/rust/pathfinding/src/fx.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not called. The
// effect_object constructor, destructor and virtual deinit, the static initialisers and the two empty hooks stay C++.
// The Rust's call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_FX_CHECK as well):
//   - the 39 trace-only functions run the C++ only: every function that takes an object from the pool (fx_alloc's
//     obj::link_new writes the objects module's Rust-owned slots), loads or frees a vfx instance, processes, stops or
//     binds one, creates or deletes a sound emitter, a bitmap, a lamp glow or an avoidance area, hits or cures a
//     character, or destroys an object (the virtual deinit). Their test is the frame-by-frame state trace of the
//     --rust build against the plain build (it sees the effect objects' handles, types, positions, orientations and
//     flags; not what is drawn) and the difftest.
//   - the 15 check-mode functions run both sides, the Rust first; only the outermost entry compares (the depth guard
//     sends nested calls straight to the C++ body, counted as C++ calls). The snapshot: the link records and heads and
//     the character's flags word (fx_lists_init, fx_link_character(_obj)); fx_sky_list and fx_num_sky; the target
//     word of the object (fx_set_target); *progress (fx_is_finished); the pool and the list head (the cutscene pause /
//     resume and fx_disable_by_effect_name: obj_flags); the out matrix, pf_grid_cell_results, pf_grid_cell_count and
//     the rand state (fx_find_spawn_point). The callees inside a snapshot only read: obj_from_handle,
//     living_from_handle, effect_get_base, effect_is_cutscene_base, vfx_instance::get_time_left, _stricmp, the empty
//     hooks, pf_cells_along_segment (which writes the two pf_grid_cell globals, in the snapshot), seg2d_intersect.
#if defined(RUST_FX) && !defined(RUST_FX_RETIRED)   // --retire: the whole file is empty (round 15; src/rust/pathfinding/src/rewire/fx.rs)

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/fx_rust.h"
#include "engine/effects/fx.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/items.h"
#include "engine/spells/spells.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "engine/combat/combat.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "engine/rendering/unnamed_lamp_glow_0x4c0a40.h"
#include "engine/rendering/unnamed_snow_0x4946a0.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/ix.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/snd/snd.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/skeleton.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_ALLOC, F_OBJ_FROM_HANDLE_B, F_BLOB_BITMAP, F_SHADOWS_INIT, F_LISTS_INIT, F_SHUTDOWN, F_DESTROY_ALL,
    F_LEVEL_ENTER, F_SKY_CLEAR, F_LEVEL_LEAVE, F_SKY_CLEAR_THUNK, F_LEVEL_RESTART, F_FRAME, F_BIND_TAGS,
    F_UPDATE_INSTANCE, F_UPDATE_MISSILE, F_MISSILE_HIT, F_COUNT_SPELLS, F_ADD_EFFECT, F_CREATE_INSTANCE, F_ATTACH,
    F_AT_CAMERA, F_MISSILE, F_NEW, F_STATUS_UPDATE_FX, F_GROUND_EFFECT, F_STATUS_EFFECT, F_SPELL_AREA, F_EFFECT_NEAR,
    F_EFFECT_FACING, F_TITUS, F_EQUIP_ITEM, F_EFFECT_AT, F_SUMMON_SPAWN, F_STATUS_HOLDER, F_STONE, F_STOP_STATUS,
    F_STOP_AURA, F_WORLD, F_SET_TARGET, F_STOP, F_DESTROY, F_IS_FINISHED, F_REMOVE_MISSILES, F_END_OWNED,
    F_LEVEL_LIGHT, F_SUMMON_HOOK_STUB, F_LINK_OBJ, F_LINK, F_SPAWN_POINT, F_DISABLE_BY_NAME, F_PAUSE, F_DESTROY_SPELL,
    F_RESUME, F_FUNCS, F_EV_AREAS = F_FUNCS, F_EV_SKY, F_COUNT
};
static_assert(F_FUNCS == RS_FX_FUNCS && F_COUNT == RS_FX_COUNT, "rust_fx: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "fx_alloc", "obj_from_handle_b", "shadow_create_blob_bitmap", "shadows_init", "fx_lists_init", "fx_shutdown",
    "fx_destroy_all", "fx_level_enter", "fx_sky_list_clear", "fx_level_leave", "fx_sky_list_clear_thunk",
    "fx_level_restart", "fx_frame", "fx_bind_character_tags", "fx_update_instance", "fx_update_missile",
    "fx_missile_hit", "fx_count_spells_1a_1d_4e", "fx_add_effect", "fx_create_instance", "fx_attach_to_character",
    "fx_create_at_camera", "fx_create_missile", "fx_new", "status_effect_update_fx", "fx_create_ground_effect",
    "fx_create_status_effect", "fx_create_spell_area", "fx_create_spell_effect_near", "fx_create_spell_effect_facing",
    "titus_rock_erupt_fx", "character_equip_item_fx", "fx_create_spell_effect_at", "summon_spawn_effect",
    "fx_get_status_holder", "status_stone_fx", "fx_stop_status_effects", "fx_stop_status_aura", "fx_create_world",
    "fx_set_target", "fx_stop", "fx_destroy", "fx_is_finished", "fx_remove_missiles_from", "fx_end_owned",
    "level_light_get", "fx_summon_hook_stub", "fx_link_character_obj", "fx_link_character", "fx_find_spawn_point",
    "fx_disable_by_effect_name", "fx_pause_for_cutscene", "fx_destroy_spell_effects", "fx_resume_after_cutscene",
    "(event) areas past 10", "(event) sky list past 5",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check). The two event slots are 0.
static const unsigned char fn_checked[F_COUNT] = {
    0, 1, 0, 0, 1, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 1, 0, 0, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 0, 1, 0, 0,
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
vector3 *rs_fx_cb_camera_view_pos() { return &camera_view_pos; }
matrix *rs_fx_cb_camera_view_orient() { return (matrix *)&camera_view_orient; }
#ifndef RUST_FX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
obj *rs_fx_cb_obj_from_handle(int h) { return obj_from_handle(h); }
Character *rs_fx_cb_living_from_handle(int h) { return living_from_handle(h); }
void rs_fx_cb_link_new(obj *o, int type) { o->link_new(type); }
#endif
void rs_fx_cb_deinit(obj *o) { o->deinit(); }
void rs_fx_cb_link_hook(effect_object *fx, Character *c) { fx_link_hook(fx, c); }
#ifndef RUST_FX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_fx_cb_summon_hook(effect_object *fx, int arg) { fx_summon_hook(fx, arg); }
vfx_instance *rs_fx_cb_vfx_load(const char *name, int a) { return vfx_load(name, a); }
void rs_fx_cb_vfx_instance_free(vfx_instance *vi) { vfx_instance_free(vi); }
bool rs_fx_cb_vfx_process(vfx_instance *vi, float frametime, const vector3 *pos, const matrix *orient)
{
    return vi->process(frametime, pos, orient);
}
float rs_fx_cb_vfx_time_left(vfx_instance *vi) { return vi->get_time_left(); }
void rs_fx_cb_vfx_stop(vfx_instance *vi) { vi->stop(); }
bool rs_fx_cb_vfx_is_stopped(vfx_instance *vi) { return vi->is_stopped(); }
void rs_fx_cb_vfx_reset_flags(vfx_instance *vi, bool a, bool b) { vi->reset_flags(a, b); }
const char *rs_fx_cb_vfx_node_name(vfx_instance *vi, int node) { return vi->get_node_name(node); }
bool rs_fx_cb_vfx_node_can_bind(vfx_instance *vi, int node) { return vi->node_can_bind(node); }
void rs_fx_cb_vfx_bind_node(vfx_instance *vi, int node, character_instance *ci, int tag) { vi->bind_node(node, ci, tag); }
vfx_base *rs_fx_cb_effect_get_base(int id) { return effect_get_base(id); }
int rs_fx_cb_base_num_tags(vfx_base *b) { return b->get_num_tags(); }
bool rs_fx_cb_effect_is_cutscene_base(int id) { return effect_is_cutscene_base(id); }
int rs_fx_cb_find_mesh_tag(ca_character *ch, const char *name) { return ch->find_mesh_tag(name); }
int rs_fx_cb_lamp_glow_add(const vector3 *pos, float radius) { return lamp_glow_add(pos, radius); }
void rs_fx_cb_lamp_glow_load() { lamp_glow_load(); }
void rs_fx_cb_lamp_glow_forget() { lamp_glow_forget(); }
void rs_fx_cb_attached_lights_init_slots() { attached_lights_init_slots(); }
void rs_fx_cb_attached_lights_clear_slots() { attached_lights_clear_slots(); }
void rs_fx_cb_effects_release_level_memory() { effects_release_level_memory(); }
int rs_fx_cb_bm_create(int format, int w, int h, void *data, void *palette, int a6)
{
    return bm_create(format, w, h, data, palette, a6);
}
int rs_fx_cb_bm_load(const char *name, int a, int b) { return bm_load(name, a, b); }
void rs_fx_cb_sound_update_position(int e, const vector3 *pos, const vector3 *vel, float f)
{
    sound_emitter_update_position(e, pos, vel, f);
}
#endif
void rs_fx_cb_sound_delete(int e, int ms) { sound_emitter_delete(e, ms); }
#ifndef RUST_FX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_fx_cb_sound_create_emitter(int sound, int update_ms, int delay_ms)
{
    return sound_create_emitter(sound, update_ms, delay_ms);
}
bool rs_fx_cb_has_status(Character *c, int status) { return c->has_status(status); }
void rs_fx_cb_status_set_8(Character *c, int status, int fx) { c->status_set_8(status, fx); }
void rs_fx_cb_apply_hit_effects(Character *c, spell_hit *h) { c->spell_apply_hit_effects(h); }
void rs_fx_cb_get_hit_by_spell(Character *c, int spell, int source, vector3 *pos, matrix *orient, int source_type,
                               ItemType *item, float power, int preloaded)
{
    c->get_hit_by_spell(spell, source, pos, orient, source_type, item, power, preloaded);
}
void rs_fx_cb_status_effect_add(Character *c, int status, int ms, int spell, float value, int source, bool permanent)
{
    c->status_effect_add(status, ms, spell, value, source, permanent);
}
void rs_fx_cb_status_effect_cure(Character *c, int status, bool force, bool restore_fx)
{
    c->status_effect_cure(status, force, restore_fx);
}
bool rs_fx_cb_is_enemy(Character *c, Character *other) { return c->is_enemy(other); }
void rs_fx_cb_begin_emerge(Character *c) { c->ai.begin_emerge(); }
#endif
void rs_fx_cb_resolve_hit(Character *c) { c->combat.resolve_hit(); }
#ifndef RUST_FX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_fx_cb_root_bone_transform(Character *c, vector3 *pos, matrix *orient)
{
    c->instance->get_bone_transform(pos, orient, c->instance->character->mesh->skin->root_bone);
}
int rs_fx_cb_timer_elapsed_ms(GameTimer *t) { return t->GetElapsedTime(); }
bool rs_fx_cb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
bool rs_fx_cb_timer_valid(GameTimer *t) { return t->valid(); }
void rs_fx_cb_timer_invalidate(GameTimer *t) { t->invalidate(); }
void rs_fx_cb_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
int rs_fx_cb_find_equipped_type(Character *c, ItemType *type) { return character_find_equipped_type(c, type); }
void rs_fx_cb_titus_rock_erupt_damage(const vector3 *pos, int source) { titus_rock_erupt_damage(pos, source); }
void rs_fx_cb_snow_update(float frametime) { snow_update(frametime); }
bool rs_fx_cb_avoid_area_contains_point(const vector3 *pos, int layer, int size, int area)
{
    return avoid_area_contains_point(pos, layer, size, area);
}
int rs_fx_cb_avoid_area_add(avoid_area_desc *d) { return avoid_area_add(d); }
float rs_fx_cb_status_effect_modifier(int status, int level) { return status_effect_modifier(status, level); }
int rs_fx_cb_spell_missile_remove(int h) { return spell_missile_remove(h); }
float rs_fx_cb_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
void rs_fx_cb_normalize(vector3 *v) { v->normalize(); }
void rs_fx_cb_normalize_safe(vector3 *v) { v->normalize_safe(); }
void rs_fx_cb_set_from_forward(matrix *m, const vector3 *f) { m->set_from_forward(*f); }
#endif
void rs_fx_cb_matrix_angles(matrix *m, float p, float b, float h) { *m = matrix(p, b, h); }
void rs_fx_cb_matrix_multiply(matrix *out, const matrix *a, const matrix *b) { *out = *a * *b; }
#ifndef RUST_FX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float rs_fx_cb_frand() { return frand(); }
int rs_fx_cb_rand() { return rand(); }
const char *rs_fx_cb_stristr(const char *s, const char *sub) { return stristr(s, sub); }
int rs_fx_cb_pf_cells_along_segment(int layer, int size, const vector2 *a, const vector2 *b)
{
    return pf_cells_along_segment(layer, size, a, b);
}
#endif
bool rs_fx_cb_seg2d_intersect(const vector2 *a, const vector2 *b, const vector2 *c, const vector2 *d)
{
    return seg2d_intersect(a, b, *c, *d);
}
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_FUNCS);
RG_MODULE(M, "fx", F_FUNCS, fn_names, rs_fx_counters, fn_checked);
// The two event slots after the functions (fx.rs: C_EV_*), appended to the total line.
static const char *events()
{
    static char buf[128];
    snprintf(buf, sizeof buf, "; events: areas past 10 %llu, sky list past 5 %llu", rs_fx_counters[F_EV_AREAS],
             rs_fx_counters[F_EV_SKY]);
    return buf;
}

#ifdef RUST_FX_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", events()); }

void rust_fx_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1: {
        int k = 0;
        for (int f = 0; f < F_FUNCS; f++)
            k += fn_checked[f];
        if (check_build)
            exp_log("rust fx: check mode (--rust-check): the effects unit's %d check-mode functions run the Rust and the "
                    "C++ (the C++ result is used); its %d trace-only functions run the C++ alone", k, F_FUNCS - k);
        else
            exp_log("rust fx: --rust: the effects unit's %d functions run in Rust", F_FUNCS);
        break;
    }
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", events());
        break;
    }
}
#else
void rust_fx_frame() {}
#endif // FIXED_BUILD

void rust_fx_level_loaded() {}
unsigned long long rust_fx_differences() { return rg_total_diffs(&M); }

#ifndef RUST_FX_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

effect_object *fx_alloc() { return rs_fx_fx_alloc(); }
obj *obj_from_handle_b(int handle) { return rs_fx_obj_from_handle_b(handle); }
int shadow_create_blob_bitmap() { return rs_fx_shadow_create_blob_bitmap(); }
void shadows_init() { rs_fx_shadows_init(); }
void fx_lists_init() { rs_fx_fx_lists_init(); }
void fx_shutdown() { rs_fx_fx_shutdown(); }
void fx_destroy_all() { rs_fx_fx_destroy_all(); }
void fx_level_enter() { rs_fx_fx_level_enter(); }
void fx_sky_list_clear() { rs_fx_fx_sky_list_clear(); }
void fx_level_leave() { rs_fx_fx_level_leave(); }
void fx_sky_list_clear_thunk() { rs_fx_fx_sky_list_clear_thunk(); }
void fx_level_restart() { rs_fx_fx_level_restart(); }
void fx_frame(float frametime, bool paused) { rs_fx_fx_frame(frametime, paused); }
void fx_bind_character_tags(vfx_instance *vi, character_instance *ci, int tag) { rs_fx_fx_bind_character_tags(vi, ci, tag); }
bool fx_update_instance(effect_object *fx, float frametime) { return rs_fx_fx_update_instance(fx, frametime); }
bool fx_update_missile(effect_object *fx, float frametime) { return rs_fx_fx_update_missile(fx, frametime); }
bool fx_missile_hit(effect_object *fx, float frametime) { return rs_fx_fx_missile_hit(fx, frametime); }
int fx_count_spells_1a_1d_4e() { return rs_fx_fx_count_spells_1a_1d_4e(); }
int fx_add_effect(const char *effect, const vector3 *pos, const matrix *orient, bool flag)
{
    return rs_fx_fx_add_effect(effect, pos, orient, flag);
}
effect_object *fx_create_instance(const char *effect, int kind, const vector3 *pos, const matrix *orient, bool flag)
{
    return rs_fx_fx_create_instance(effect, kind, pos, orient, flag);
}
int fx_attach_to_character(const char *effect, int handle, int tag, int source, bool a, bool b)
{
    return rs_fx_fx_attach_to_character(effect, handle, tag, source, a, b);
}
int fx_create_at_camera(const char *effect, bool flag) { return rs_fx_fx_create_at_camera(effect, flag); }
int fx_create_missile(int spell, const vector3 *start, const matrix *orient, int caster, int target)
{
    return rs_fx_fx_create_missile(spell, start, orient, caster, target);
}
effect_object *fx_new(int kind) { return rs_fx_fx_new(kind); }
int status_effect_update_fx(int handle, int status) { return rs_fx_status_effect_update_fx(handle, status); }
int fx_create_ground_effect(int spell, int caster, const vector3 *pos, const matrix *orient)
{
    return rs_fx_fx_create_ground_effect(spell, caster, pos, orient);
}
int fx_create_status_effect(int handle) { return rs_fx_fx_create_status_effect(handle); }
int fx_create_spell_area(int spell, int caster, const vector3 *pos, spell_cast_params *params)
{
    return rs_fx_fx_create_spell_area(spell, caster, pos, params);
}
int fx_create_spell_effect_near(int spell, int caster, int owner, int ms)
{
    return rs_fx_fx_create_spell_effect_near(spell, caster, owner, ms);
}
int fx_create_spell_effect_facing(int spell, int caster, int target)
{
    return rs_fx_fx_create_spell_effect_facing(spell, caster, target);
}
int titus_rock_erupt_fx(int handle) { return rs_fx_titus_rock_erupt_fx(handle); }
int character_equip_item_fx(int handle, ItemType *type) { return rs_fx_character_equip_item_fx(handle, type); }
int fx_create_spell_effect_at(int spell, int caster, int owner, int ms, const vector3 *pos, const matrix *orient)
{
    return rs_fx_fx_create_spell_effect_at(spell, caster, owner, ms, pos, orient);
}
int summon_spawn_effect(const char *effect, const vector3 *pos, const matrix *orient, Character *c, int ms,
                        float radius, int layer)
{
    return rs_fx_summon_spawn_effect(effect, pos, orient, c, ms, radius, layer);
}
int fx_get_status_holder(int handle) { return rs_fx_fx_get_status_holder(handle); }
int status_stone_fx(int handle) { return rs_fx_status_stone_fx(handle); }
void fx_stop_status_effects(int handle) { rs_fx_fx_stop_status_effects(handle); }
void fx_stop_status_aura(int handle) { rs_fx_fx_stop_status_aura(handle); }
int fx_create_world(const char *effect, bool flag) { return rs_fx_fx_create_world(effect, flag); }
void fx_set_target(int fx, int target) { rs_fx_fx_set_target(fx, target); }
void fx_stop(int fx) { rs_fx_fx_stop(fx); }
void fx_destroy(int handle) { rs_fx_fx_destroy(handle); }
bool fx_is_finished(int fx, float *progress) { return rs_fx_fx_is_finished(fx, progress); }
bool fx_remove_missiles_from(int handle) { return rs_fx_fx_remove_missiles_from(handle); }
void fx_end_owned(int handle, int destroy) { rs_fx_fx_end_owned(handle, destroy); }
attached_light *level_light_get(int i) { return rs_fx_level_light_get(i); }
void fx_summon_hook_stub(int fx, int arg) { rs_fx_fx_summon_hook_stub(fx, arg); }
void fx_link_character_obj(effect_object *fx, Character *c, bool hook) { rs_fx_fx_link_character_obj(fx, c, hook); }
void fx_link_character(int fx, Character *c, bool hook) { rs_fx_fx_link_character(fx, c, hook); }
void fx_find_spawn_point(matrix *out, Character *c, float distance) { rs_fx_fx_find_spawn_point(out, c, distance); }
void fx_disable_by_effect_name(const char *name) { rs_fx_fx_disable_by_effect_name(name); }
void fx_pause_for_cutscene() { rs_fx_fx_pause_for_cutscene(); }
void fx_destroy_spell_effects() { rs_fx_fx_destroy_spell_effects(); }
void fx_resume_after_cutscene() { rs_fx_fx_resume_after_cutscene(); }

#else // RUST_FX_CHECK

// ---- --rust-check ---------------------------------------------------------------------------------------------------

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
#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)
static void ck_ptr(rg_check *c, const char *what, const void *r, const void *k) { rg_ck_p(c, what, r, k); }
static void ck_int(rg_check *c, const char *what, long long r, long long k) { rg_ck_i(c, what, r, k); }

// The link records and heads, and the list head's two links.
static void add_links()
{
    RG_SNAP_VAR(&snap, fx_char_link_free);
    RG_SNAP_VAR(&snap, fx_char_link_used);
    RG_SNAP_VAR(&snap, fx_char_link_nodes);
    rg_snap_add(&snap, "fx_active_list links", &fx_active_list.fx_next, 2 * sizeof(effect_object *));
}
static void add_pool()
{
    RG_SNAP_VAR(&snap, fx_pool);
    rg_snap_add(&snap, "fx_active_list", &fx_active_list, sizeof(effect_object));
}

// The trace-only functions: the C++ alone.
effect_object *fx_alloc() { TRACE_ONLY(F_ALLOC, cpp_fx_alloc()); }
int shadow_create_blob_bitmap() { TRACE_ONLY(F_BLOB_BITMAP, cpp_shadow_create_blob_bitmap()); }
void shadows_init() { TRACE_ONLY(F_SHADOWS_INIT, cpp_shadows_init()); }
void fx_shutdown() { TRACE_ONLY(F_SHUTDOWN, cpp_fx_shutdown()); }
void fx_destroy_all() { TRACE_ONLY(F_DESTROY_ALL, cpp_fx_destroy_all()); }
void fx_level_enter() { TRACE_ONLY(F_LEVEL_ENTER, cpp_fx_level_enter()); }
void fx_level_leave() { TRACE_ONLY(F_LEVEL_LEAVE, cpp_fx_level_leave()); }
void fx_level_restart() { TRACE_ONLY(F_LEVEL_RESTART, cpp_fx_level_restart()); }
void fx_frame(float frametime, bool paused) { TRACE_ONLY(F_FRAME, cpp_fx_frame(frametime, paused)); }
void fx_bind_character_tags(vfx_instance *vi, character_instance *ci, int tag)
{
    TRACE_ONLY(F_BIND_TAGS, cpp_fx_bind_character_tags(vi, ci, tag));
}
bool fx_update_instance(effect_object *fx, float frametime) { TRACE_ONLY(F_UPDATE_INSTANCE, cpp_fx_update_instance(fx, frametime)); }
bool fx_update_missile(effect_object *fx, float frametime) { TRACE_ONLY(F_UPDATE_MISSILE, cpp_fx_update_missile(fx, frametime)); }
bool fx_missile_hit(effect_object *fx, float frametime) { TRACE_ONLY(F_MISSILE_HIT, cpp_fx_missile_hit(fx, frametime)); }
int fx_add_effect(const char *effect, const vector3 *pos, const matrix *orient, bool flag)
{
    TRACE_ONLY(F_ADD_EFFECT, cpp_fx_add_effect(effect, pos, orient, flag));
}
effect_object *fx_create_instance(const char *effect, int kind, const vector3 *pos, const matrix *orient, bool flag)
{
    TRACE_ONLY(F_CREATE_INSTANCE, cpp_fx_create_instance(effect, kind, pos, orient, flag));
}
int fx_attach_to_character(const char *effect, int handle, int tag, int source, bool a, bool b)
{
    TRACE_ONLY(F_ATTACH, cpp_fx_attach_to_character(effect, handle, tag, source, a, b));
}
int fx_create_at_camera(const char *effect, bool flag) { TRACE_ONLY(F_AT_CAMERA, cpp_fx_create_at_camera(effect, flag)); }
int fx_create_missile(int spell, const vector3 *start, const matrix *orient, int caster, int target)
{
    TRACE_ONLY(F_MISSILE, cpp_fx_create_missile(spell, start, orient, caster, target));
}
effect_object *fx_new(int kind) { TRACE_ONLY(F_NEW, cpp_fx_new(kind)); }
int status_effect_update_fx(int handle, int status) { TRACE_ONLY(F_STATUS_UPDATE_FX, cpp_status_effect_update_fx(handle, status)); }
int fx_create_ground_effect(int spell, int caster, const vector3 *pos, const matrix *orient)
{
    TRACE_ONLY(F_GROUND_EFFECT, cpp_fx_create_ground_effect(spell, caster, pos, orient));
}
int fx_create_status_effect(int handle) { TRACE_ONLY(F_STATUS_EFFECT, cpp_fx_create_status_effect(handle)); }
int fx_create_spell_area(int spell, int caster, const vector3 *pos, spell_cast_params *params)
{
    TRACE_ONLY(F_SPELL_AREA, cpp_fx_create_spell_area(spell, caster, pos, params));
}
int fx_create_spell_effect_near(int spell, int caster, int owner, int ms)
{
    TRACE_ONLY(F_EFFECT_NEAR, cpp_fx_create_spell_effect_near(spell, caster, owner, ms));
}
int fx_create_spell_effect_facing(int spell, int caster, int target)
{
    TRACE_ONLY(F_EFFECT_FACING, cpp_fx_create_spell_effect_facing(spell, caster, target));
}
int titus_rock_erupt_fx(int handle) { TRACE_ONLY(F_TITUS, cpp_titus_rock_erupt_fx(handle)); }
int character_equip_item_fx(int handle, ItemType *type) { TRACE_ONLY(F_EQUIP_ITEM, cpp_character_equip_item_fx(handle, type)); }
int fx_create_spell_effect_at(int spell, int caster, int owner, int ms, const vector3 *pos, const matrix *orient)
{
    TRACE_ONLY(F_EFFECT_AT, cpp_fx_create_spell_effect_at(spell, caster, owner, ms, pos, orient));
}
int summon_spawn_effect(const char *effect, const vector3 *pos, const matrix *orient, Character *c, int ms,
                        float radius, int layer)
{
    TRACE_ONLY(F_SUMMON_SPAWN, cpp_summon_spawn_effect(effect, pos, orient, c, ms, radius, layer));
}
int fx_get_status_holder(int handle) { TRACE_ONLY(F_STATUS_HOLDER, cpp_fx_get_status_holder(handle)); }
int status_stone_fx(int handle) { TRACE_ONLY(F_STONE, cpp_status_stone_fx(handle)); }
void fx_stop_status_effects(int handle) { TRACE_ONLY(F_STOP_STATUS, cpp_fx_stop_status_effects(handle)); }
void fx_stop_status_aura(int handle) { TRACE_ONLY(F_STOP_AURA, cpp_fx_stop_status_aura(handle)); }
int fx_create_world(const char *effect, bool flag) { TRACE_ONLY(F_WORLD, cpp_fx_create_world(effect, flag)); }
void fx_stop(int fx) { TRACE_ONLY(F_STOP, cpp_fx_stop(fx)); }
void fx_destroy(int handle) { TRACE_ONLY(F_DESTROY, cpp_fx_destroy(handle)); }
bool fx_remove_missiles_from(int handle) { TRACE_ONLY(F_REMOVE_MISSILES, cpp_fx_remove_missiles_from(handle)); }
void fx_end_owned(int handle, int destroy) { TRACE_ONLY(F_END_OWNED, cpp_fx_end_owned(handle, destroy)); }
void fx_destroy_spell_effects() { TRACE_ONLY(F_DESTROY_SPELL, cpp_fx_destroy_spell_effects()); }

// The check-mode functions.
obj *obj_from_handle_b(int handle)
{
    NESTED(F_OBJ_FROM_HANDLE_B, cpp_obj_from_handle_b(handle));
    rg_check c;
    ck_begin(&c, F_OBJ_FROM_HANDLE_B);
    ck_save();
    obj *r = rs_fx_obj_from_handle_b(handle);
    ck_mid(&c);
    obj *k = cpp_obj_from_handle_b(handle);
    ck_ptr(&c, "result", r, k);
    ck_end(&c);
    return k;
}
void fx_lists_init()
{
    NESTED(F_LISTS_INIT, cpp_fx_lists_init());
    rg_check c;
    ck_begin(&c, F_LISTS_INIT);
    add_links();
    ck_save();
    rs_fx_fx_lists_init();
    ck_mid(&c);
    cpp_fx_lists_init();
    ck_end(&c);
}
static void sky_check(int f, void (*rs)(), void (*cpp)())
{
    rg_check c;
    ck_begin(&c, f);
    RG_SNAP_VAR(&snap, fx_sky_list);
    RG_SNAP_VAR(&snap, fx_num_sky);
    ck_save();
    rs();
    ck_mid(&c);
    cpp();
    ck_end(&c);
}
void fx_sky_list_clear()
{
    NESTED(F_SKY_CLEAR, cpp_fx_sky_list_clear());
    sky_check(F_SKY_CLEAR, rs_fx_fx_sky_list_clear, cpp_fx_sky_list_clear);
}
void fx_sky_list_clear_thunk()
{
    NESTED(F_SKY_CLEAR_THUNK, cpp_fx_sky_list_clear_thunk());
    sky_check(F_SKY_CLEAR_THUNK, rs_fx_fx_sky_list_clear_thunk, cpp_fx_sky_list_clear_thunk);
}
int fx_count_spells_1a_1d_4e()
{
    NESTED(F_COUNT_SPELLS, cpp_fx_count_spells_1a_1d_4e());
    rg_check c;
    ck_begin(&c, F_COUNT_SPELLS);
    ck_save();
    int r = rs_fx_fx_count_spells_1a_1d_4e();
    ck_mid(&c);
    int k = cpp_fx_count_spells_1a_1d_4e();
    ck_int(&c, "result", r, k);
    ck_end(&c);
    return k;
}
void fx_set_target(int fx, int target)
{
    NESTED(F_SET_TARGET, cpp_fx_set_target(fx, target));
    rg_check c;
    ck_begin(&c, F_SET_TARGET);
    obj *o = obj_from_handle(fx);
    if (o)
        rg_snap_add(&snap, "target", &((effect_object *)o)->target, sizeof(int));
    ck_save();
    rs_fx_fx_set_target(fx, target);
    ck_mid(&c);
    cpp_fx_set_target(fx, target);
    ck_end(&c);
}
bool fx_is_finished(int fx, float *progress)
{
    NESTED(F_IS_FINISHED, cpp_fx_is_finished(fx, progress));
    rg_check c;
    ck_begin(&c, F_IS_FINISHED);
    if (progress)
        rg_snap_add(&snap, "progress", progress, sizeof(float));
    ck_save();
    bool r = rs_fx_fx_is_finished(fx, progress);
    ck_mid(&c);
    bool k = cpp_fx_is_finished(fx, progress);
    ck_int(&c, "result", r, k);
    ck_end(&c);
    return k;
}
attached_light *level_light_get(int i)
{
    NESTED(F_LEVEL_LIGHT, cpp_level_light_get(i));
    rg_check c;
    ck_begin(&c, F_LEVEL_LIGHT);
    ck_save();
    attached_light *r = rs_fx_level_light_get(i);
    ck_mid(&c);
    attached_light *k = cpp_level_light_get(i);
    ck_ptr(&c, "result", r, k);
    ck_end(&c);
    return k;
}
void fx_summon_hook_stub(int fx, int arg)
{
    NESTED(F_SUMMON_HOOK_STUB, cpp_fx_summon_hook_stub(fx, arg));
    rg_check c;
    ck_begin(&c, F_SUMMON_HOOK_STUB);
    ck_save();
    rs_fx_fx_summon_hook_stub(fx, arg);
    ck_mid(&c);
    cpp_fx_summon_hook_stub(fx, arg);
    ck_end(&c);
}
void fx_link_character_obj(effect_object *fx, Character *ch, bool hook)
{
    NESTED(F_LINK_OBJ, cpp_fx_link_character_obj(fx, ch, hook));
    rg_check c;
    ck_begin(&c, F_LINK_OBJ);
    add_links();
    if (ch)
        rg_snap_add(&snap, "character flags", &ch->flags, sizeof(ch->flags));
    ck_save();
    rs_fx_fx_link_character_obj(fx, ch, hook);
    ck_mid(&c);
    cpp_fx_link_character_obj(fx, ch, hook);
    ck_end(&c);
}
void fx_link_character(int fx, Character *ch, bool hook)
{
    NESTED(F_LINK, cpp_fx_link_character(fx, ch, hook));
    rg_check c;
    ck_begin(&c, F_LINK);
    add_links();
    if (ch)
        rg_snap_add(&snap, "character flags", &ch->flags, sizeof(ch->flags));
    ck_save();
    rs_fx_fx_link_character(fx, ch, hook);
    ck_mid(&c);
    cpp_fx_link_character(fx, ch, hook);
    ck_end(&c);
}
void fx_find_spawn_point(matrix *out, Character *ch, float distance)
{
    NESTED(F_SPAWN_POINT, cpp_fx_find_spawn_point(out, ch, distance));
    rg_check c;
    ck_begin(&c, F_SPAWN_POINT);
    rg_snap_add(&snap, "out", out, sizeof(matrix));
    RG_SNAP_VAR(&snap, pf_grid_cell_results);
    RG_SNAP_VAR(&snap, pf_grid_cell_count);
    rg_snap_rand(&snap);
    ck_save();
    rs_fx_fx_find_spawn_point(out, ch, distance);
    ck_mid(&c);
    cpp_fx_find_spawn_point(out, ch, distance);
    ck_end(&c);
}
static void pool_check(int f, void (*rs)(), void (*cpp)())
{
    rg_check c;
    ck_begin(&c, f);
    add_pool();
    ck_save();
    rs();
    ck_mid(&c);
    cpp();
    ck_end(&c);
}
void fx_disable_by_effect_name(const char *name)
{
    NESTED(F_DISABLE_BY_NAME, cpp_fx_disable_by_effect_name(name));
    rg_check c;
    ck_begin(&c, F_DISABLE_BY_NAME);
    add_pool();
    ck_save();
    rs_fx_fx_disable_by_effect_name(name);
    ck_mid(&c);
    cpp_fx_disable_by_effect_name(name);
    ck_end(&c);
}
void fx_pause_for_cutscene()
{
    NESTED(F_PAUSE, cpp_fx_pause_for_cutscene());
    pool_check(F_PAUSE, rs_fx_fx_pause_for_cutscene, cpp_fx_pause_for_cutscene);
}
void fx_resume_after_cutscene()
{
    NESTED(F_RESUME, cpp_fx_resume_after_cutscene());
    pool_check(F_RESUME, rs_fx_fx_resume_after_cutscene, cpp_fx_resume_after_cutscene);
}

#endif // RUST_FX_CHECK
#endif // RUST_FX
