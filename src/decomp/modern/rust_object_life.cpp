// The Rust port, round 12 (docs/future/rust-port.md, src/rust/notes/object_life.md, 2026-12-20): the glue of the module
// object_life (the spell cast, the objects' deinits, constructors and destructors, the quaternion constructors and the
// small rest) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_OBJECT_LIFE. Not original code.
//
// --rust (RUST_OBJECT_LIFE): each ported public name forwards to the Rust export rs_object_life_<name>
// (src/rust/pathfinding/src/object_life.rs); the C++ bodies, renamed cpp_<name> (members of the reference classes
// <Class>_ol_cpp, engine/rust/object_life_rust.h) in their units, are linked but not called.
//
// --rust-check (RUST_OBJECT_LIFE_CHECK as well):
//   - trace-only (the C++ alone): spell_cast_execute (hits, effects, summons, sounds), the four deinits (they free
//     items, instances, avoidance areas and handle slots), Character::process_anim (the animation instance advances),
//     summon_stash_for_cutscene, summon_restore_after_cutscene, charinfo_create_character_instance (loads, allocates).
//     Their test is the state trace of the --rust build against the settled build, and the difftest.
//   - compared (both sides, the Rust first, only the outermost call; the depth guard sends nested calls to the C++):
//     spell_spawn_creature (the living list's order, out[0..3] and the rand state are saved, and the list is rebuilt
//     from the saved order before the C++ runs: the snapshot device's 64 ranges cannot hold every character),
//     the two quaternion constructors, Character::anim_lod_skip (flags, counter) and fill_locomotion_anims (the 18
//     ids; charinfo_find_anim only reads), cutscene_camera_sequence::get_pos / get_orient, operator*(float,
//     vector3), Color::Color, empty_function and fx_summon_hook.
#ifdef RUST_OBJECT_LIFE

#define OL_PART_CHARACTER
#include "engine/rust/object_life_rust.h"
#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include <new>
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/effects/fx.h"
#include "engine/spells/spells.h"
#include "engine/ai/ai.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "engine/camera/camera_sequence.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/bmpman/bmpman.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "summoner/multi/multispell.h"
#include "levelscripts/level_scripts.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

void empty_function();
void fx_summon_hook(effect_object *fx, int arg);

enum {
    F_CAST_EXECUTE, F_SPAWN_CREATURE, F_QUAT_REF, F_QUAT_PTR, F_PROCESS_ANIM, F_FILL_LOCO, F_ANIM_LOD_SKIP, F_OBJ_DEINIT,
    F_ITEM_OBJ_DEINIT, F_CONTAINER_DEINIT, F_FX_DEINIT, F_SUMMON_STASH, F_SUMMON_RESTORE, F_CREATE_INSTANCE,
    F_CAMSEQ_POS, F_CAMSEQ_ORIENT, F_OP_MUL, F_COLOR, F_EMPTY, F_FX_SUMMON_HOOK, F_COUNT
};
static_assert(F_COUNT == RS_OBJECT_LIFE_COUNT, "rust_object_life: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "spell_cast_execute", "spell_spawn_creature", "quaternion(matrix&)", "quaternion(matrix*)", "Character::process_anim",
    "Character::fill_locomotion_anims", "Character::anim_lod_skip", "obj::deinit", "item_obj::deinit",
    "container::deinit", "effect_object::deinit", "summon_stash_for_cutscene", "summon_restore_after_cutscene",
    "charinfo_create_character_instance", "cutscene_camera_sequence::get_pos", "cutscene_camera_sequence::get_orient",
    "operator*(float,vector3)", "Color::Color", "empty_function", "fx_summon_hook",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 1, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1,
};

// ---- The shims (the Rust's calls out of the module) ----------------------------------------------------------------

extern "C" {
// spell_spawn_creature / spell_cast_execute
int object_life_cb_rand() { return rand(); }
void object_life_cb_character_ctor(Character *c) { new (c) Character; }
void object_life_cb_character_dtor(Character *c) { c->Character::~Character(); }
int object_life_cb_get_team(Character *c) { return c->get_team(); }
bool object_life_cb_has_line_of_sight_to(Character *c, Character *t) { return c->has_line_of_sight_to(t); }
void object_life_cb_prepare_cast(spell_cast_params *out, Character *caster, int spell, int target, ItemType *item,
                                 int source_type, float power)
{
    *out = spell_prepare_cast(caster, spell, target, item, source_type, power);
}
void object_life_cb_launch_effects(spell_cast_request *req) { spell_cast_launch_effects(req); }
void object_life_cb_mp_cast_sync(spell_cast_request *req) { mp_spell_cast_sync(req); }
Character *object_life_cb_living_from_handle(int h) { return living_from_handle(h); }
bool object_life_cb_skill_is_summon(int skill) { return skill_is_summon(skill); }
void object_life_cb_summon_create(Character *caster, vector3 *pos, int layer, int spell, int existing)
{
    summon_create(caster, pos, layer, spell, existing);
}
void object_life_cb_summon_dismiss(int handle) { summon_dismiss(handle); }
void object_life_cb_get_hit_by_spell(Character *c, int spell, int source, vector3 *pos, matrix *orient, int source_type,
                                     ItemType *item, float power, int preloaded)
{
    c->get_hit_by_spell(spell, source, pos, orient, source_type, item, power, preloaded);
}
const char *object_life_cb_spell_get_cast_effect(int spell) { return spell_get_cast_effect(spell); }
int object_life_cb_fx_attach(const char *eff, int h) { return fx_attach_to_character(eff, h, -1, -1, false, false); }
void object_life_cb_fx_set_target(int fx, int target) { fx_set_target(fx, target); }
int object_life_cb_fx_spell_area(int spell, int caster, const vector3 *pos, spell_cast_params *p)
{
    return fx_create_spell_area(spell, caster, pos, p);
}
int object_life_cb_root_bone(Character *c) { return c->instance->character->mesh->skin->root_bone; }
void object_life_cb_get_bone_transform(Character *c, vector3 *pos, matrix *orient, int bone)
{
    c->instance->get_bone_transform(pos, orient, bone);
}
void object_life_cb_normalize_safe(vector3 *v) { v->normalize_safe(); }
void object_life_cb_normalize(vector3 *v) { v->normalize(); }
int object_life_cb_fire_missile(int spell, int missile, Character *caster, Character *target, const vector3 *start,
                                const matrix *orient)
{
    return spell_fire_missile(spell, missile, caster, target, start, orient);
}
void object_life_cb_set_from_forward_up(matrix *m, const vector3 *f, const vector3 *u) { m->set_from_forward_up(*f, *u); }
int object_life_cb_place_ground_effect(int spell, int caster, const vector3 *pos, int owner, const matrix *orient)
{
    return spell_place_ground_effect(spell, caster, pos, owner, orient);
}
int object_life_cb_spawn_hit_fx(int caster, const vector3 *pos, int owner, const matrix *orient)
{
    return spell_spawn_hit_fx(caster, pos, owner, orient);
}
int object_life_cb_fx_effect_near(int spell, int caster, int owner, int ms)
{
    return fx_create_spell_effect_near(spell, caster, owner, ms);
}
int object_life_cb_fx_effect_facing(int spell, int caster, int target) { return fx_create_spell_effect_facing(spell, caster, target); }
void object_life_cb_fx_find_spawn_point(matrix *out, Character *c, float d) { fx_find_spawn_point(out, c, d); }
int object_life_cb_fx_effect_at(int spell, int caster, int owner, int ms, const vector3 *pos, const matrix *m)
{
    return fx_create_spell_effect_at(spell, caster, owner, ms, pos, m);
}
float object_life_cb_distance_squared(const vector3 *a, const vector3 *b) { return distance_squared(a, b); }
void object_life_cb_play_hit_sound(int spell, const vector3 *pos) { spell_play_hit_sound(spell, pos); }

// the deinits and Character
void object_life_cb_item_free(item_info *item) { item_free(item); }
void object_life_cb_container_remove_item(container *c, item_obj *it) { c->remove_item(it); }
void object_life_cb_container_clear(container *c) { c->clear(); }
void object_life_cb_printf_container(int handle) { printf("deinit for container with handle %d\n", handle); }
void object_life_cb_printf_destroying_aa() { printf("Destroying AA\n"); }
void object_life_cb_spell_effect_free(spell_effect *e) { spell_effect_free(e); }
void object_life_cb_vfx_instance_free(vfx_instance *i) { vfx_instance_free(i); }
void object_life_cb_avoid_area_remove(int slot) { avoid_area_remove(slot); }
bool object_life_cb_is_in_view(Character *c, float r) { return c->is_in_view(r); }
void object_life_cb_instance_process(character_instance *ci, float t, bool visible, int lod) { ci->process(t, visible, lod); }
int object_life_cb_charinfo_find_anim(char_info *info, const char *name) { return charinfo_find_anim(info, name); }

// the summon around a cutscene, the instance
Mempool *object_life_cb_level_mempool() { return &level_mempool; }
Mempool *object_life_cb_summon_mempool() { return &summon_mempool; }
bool object_life_cb_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }
void object_life_cb_ai_begin_emerge(Character *c) { c->ai.begin_emerge(); }
float object_life_cb_get_anim_length(character_instance *ci, int anim) { return ci->get_anim_length(anim); }
void object_life_cb_instance_process3(character_instance *ci, float t, bool visible, int lod) { ci->process(t, visible, lod); }
float object_life_cb_move_trigger_time_left(Character *c, int id) { return c->move_trigger_time_left(id); }
void object_life_cb_ai_summon_emerge_update(Character *c) { c->ai.summon_emerge_update(); }
void object_life_cb_fx_destroy(int h) { fx_destroy(h); }
void object_life_cb_charinfo_unload_anims(char_info *info) { charinfo_unload_anims(info); }
void object_life_cb_character_release(ca_character *ca) { character_release(ca); }
void object_life_cb_party_remove_member(Character *c) { party_remove_member(c->get_name()); }
void object_life_cb_party_add_member(Character *c) { party_add_member(c->get_name()); }
void object_life_cb_clear_action_anims(character_instance *ci) { ci->clear_action_anims(); }
void object_life_cb_clear_state_anims(character_instance *ci) { ci->clear_state_anims(); }
void object_life_cb_fx_end_owned(int h, bool b) { fx_end_owned(h, b); }
void object_life_cb_deinit(obj *o) { o->deinit(); }
void object_life_cb_charinfo_free_moves(char_info *info) { charinfo_free_moves(info); }
void object_life_cb_script_anim_pool_reset() { charinfo_script_anim_pool.Reset(); }
void object_life_cb_set_current_mempool(Mempool *p) { set_current_mempool(p); }
void object_life_cb_load_party_anims(char_info *info, int weapon_class) { characterinfo_load_party_anims(info, weapon_class, true, true); }
void object_life_cb_fx_attach_vfx(const char *vfx, int h) { fx_attach_to_character(vfx, h, -1, -1, 1, 0); }
Mempool *object_life_cb_select_mempool(int species, int summon) { return charinfo_select_mempool(species, summon); }
ca_character *object_life_cb_character_load(char **name, int alt_textures)
{
    return character_load(name, 1, false, alt_textures, NULL, NULL);
}
character_instance *object_life_cb_new_character_instance(ca_character *ca) { return new character_instance(ca); }
bool object_life_cb_species_is_hero(int species) { return species_is_hero(species) != 0; }
// The multiplayer slot's textures (game_flags & 2 only): the C++ loop of charinfo_create_character_instance.
void object_life_cb_reload_slot_textures(char_info *info, ca_character *ca)
{
    multi_charinfo_slot_t *slot = multi_charinfo_slot(info);
    if (slot != NULL) {
        for (int i = 0; i < ca->mesh->vim->num_textures; i++) {
            vim *mesh = ca->mesh->vim;
            slot->textures[i] = bm_reload(mesh->textures[i]);
        }
    }
}

// the small rest
void object_life_cb_quat_normalize(quaternion *q) { q->normalize(); }
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "object_life", F_COUNT, fn_names, rs_object_life_counters, fn_checked);

#ifdef RUST_OBJECT_LIFE_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", NULL); }

void rust_object_life_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1: {
        int k = 0;
        for (int f = 0; f < F_COUNT; f++)
            k += fn_checked[f];
        if (check_build)
            exp_log("rust object_life: check mode (--rust-check): %d check-mode functions run the Rust and the C++ (the "
                    "C++ result is used); %d trace-only functions run the C++ alone", k, F_COUNT - k);
        else
            exp_log("rust object_life: --rust: the module's %d functions run in Rust", F_COUNT);
        break;
    }
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", NULL);
        break;
    }
}
#else
void rust_object_life_frame() {}
#endif // FIXED_BUILD

void rust_object_life_level_loaded() {}

// ---- The public names ---------------------------------------------------------------------------------------------

#ifndef RUST_OBJECT_LIFE_CHECK

void spell_cast_execute(Character *caster, int spell, int target, vector3 *pos, int layer, int a, int source_type, int b)
{
    rs_object_life_spell_cast_execute(caster, spell, target, pos, layer, a, source_type, b);
}
void spell_spawn_creature(Character **out, Character *caster, int spell) { rs_object_life_spell_spawn_creature(out, caster, spell); }
quaternion::quaternion(const matrix &m) { rs_object_life_quat_from_matrix_ref(&x, &m.rvec.x); }
quaternion::quaternion(const matrix *m) { rs_object_life_quat_from_matrix_ptr(&x, &m->rvec.x); }
void Character::process_anim(float frametime) { rs_object_life_process_anim(this, frametime); }
void Character::fill_locomotion_anims() { rs_object_life_fill_locomotion_anims(this); }
bool Character::anim_lod_skip() { return rs_object_life_anim_lod_skip(this); }
void obj::deinit() { rs_object_life_obj_deinit(this); }
void item_obj::deinit() { rs_object_life_item_obj_deinit(this); }
void container::deinit() { rs_object_life_container_deinit(this); }
void effect_object::deinit() { rs_object_life_effect_object_deinit(this); }
void summon_stash_for_cutscene() { rs_object_life_summon_stash_for_cutscene(); }
void summon_restore_after_cutscene() { rs_object_life_summon_restore_after_cutscene(); }
character_instance *charinfo_create_character_instance(char_info *info, int summon)
{
    return (character_instance *)rs_object_life_charinfo_create_character_instance(info, summon);
}
vector3 *cutscene_camera_sequence::get_pos() { return rs_object_life_camseq_get_pos(this); }
matrix3 *cutscene_camera_sequence::get_orient() { return rs_object_life_camseq_get_orient(this); }
vector3 operator*(float s, const vector3 &v)
{
    vector3 r;
    rs_object_life_op_mul_fv(&r, s, &v);
    return r;
}
Color::Color(int r, int g, int b, int a) { rs_object_life_color_ctor(this, r, g, b, a); }
void empty_function() { rs_object_life_empty_function(); }
void fx_summon_hook(effect_object *fx, int arg) { rs_object_life_fx_summon_hook(fx, arg); }

#else // RUST_OBJECT_LIFE_CHECK

// ---- trace-only: the C++ alone -------------------------------------------------------------------------------------

void spell_cast_execute(Character *caster, int spell, int target, vector3 *pos, int layer, int a, int source_type, int b)
{
    RG_TRACE_ONLY(&M, F_CAST_EXECUTE, cpp_spell_cast_execute(caster, spell, target, pos, layer, a, source_type, b));
}
void Character::process_anim(float frametime)
{
    RG_TRACE_ONLY(&M, F_PROCESS_ANIM, RG_CPP_REF(Character_ol_cpp, this)->cpp_process_anim(frametime));
}
void obj::deinit() { RG_TRACE_ONLY(&M, F_OBJ_DEINIT, RG_CPP_REF(obj_ol_cpp, this)->cpp_deinit()); }
void item_obj::deinit() { RG_TRACE_ONLY(&M, F_ITEM_OBJ_DEINIT, RG_CPP_REF(item_obj_ol_cpp, this)->cpp_deinit()); }
void container::deinit() { RG_TRACE_ONLY(&M, F_CONTAINER_DEINIT, RG_CPP_REF(container_ol_cpp, this)->cpp_deinit()); }
void effect_object::deinit() { RG_TRACE_ONLY(&M, F_FX_DEINIT, RG_CPP_REF(effect_object_ol_cpp, this)->cpp_deinit()); }
void summon_stash_for_cutscene() { RG_TRACE_ONLY(&M, F_SUMMON_STASH, cpp_summon_stash_for_cutscene()); }
void summon_restore_after_cutscene() { RG_TRACE_ONLY(&M, F_SUMMON_RESTORE, cpp_summon_restore_after_cutscene()); }
character_instance *charinfo_create_character_instance(char_info *info, int summon)
{
    RG_TRACE_ONLY(&M, F_CREATE_INSTANCE, cpp_charinfo_create_character_instance(info, summon));
}

// ---- compared ------------------------------------------------------------------------------------------------------

// spell_spawn_creature: the living list's order is saved and rebuilt (it holds at most the pool's characters, the
// sentinel aside; MAX_LIVING_SAVE is far above the 300-character pool).
#define MAX_LIVING_SAVE 4096
static Character *living_saved[MAX_LIVING_SAVE];
static Character *living_rust[MAX_LIVING_SAVE];

static int living_save(Character **buf)
{
    int n = 0;
    for (Character *c = living_list.live_next; c != &living_list && n < MAX_LIVING_SAVE; c = c->live_next)
        buf[n++] = c;
    return n;
}
static void living_rebuild(Character *const *buf, int n)
{
    Character *prev = &living_list;
    for (int i = 0; i < n; i++) {
        prev->live_next = buf[i];
        buf[i]->live_prev = prev;
        prev = buf[i];
    }
    prev->live_next = &living_list;
    living_list.live_prev = prev;
}

void spell_spawn_creature(Character **out, Character *caster, int spell)
{
    RG_NESTED(&M, F_SPAWN_CREATURE, cpp_spell_spawn_creature(out, caster, spell));
    rg_check k;
    rg_begin(&k, &M, F_SPAWN_CREATURE);
    rg_rand r;
    int n = living_save(living_saved);
    if (n >= MAX_LIVING_SAVE) {
        rg_note(&k, " (the living list is longer than the save: C++ alone)");
        M.cpp[F_SPAWN_CREATURE]++;
        cpp_spell_spawn_creature(out, caster, spell);
        rg_end(&k);
        return;
    }
    Character *out_saved[4] = { out[0], out[1], out[2], out[3] };
    rg_rand_save(&r);
    rs_object_life_spell_spawn_creature(out, caster, spell);
    Character *out_rust[4] = { out[0], out[1], out[2], out[3] };
    int nr = living_save(living_rust);
    rg_rand_mid(&r);
    living_rebuild(living_saved, n);
    for (int i = 0; i < 4; i++)
        out[i] = out_saved[i];
    M.cpp[F_SPAWN_CREATURE]++;
    cpp_spell_spawn_creature(out, caster, spell);
    for (int i = 0; i < 4; i++)
        rg_ck_p(&k, "out", out_rust[i], out[i]);
    int nc = living_save(living_saved);
    rg_ck_i(&k, "living count", nr, nc);
    for (int i = 0; i < nr && i < nc; i++)
        rg_ck_p(&k, "living order", living_rust[i], living_saved[i]);
    rg_rand_compare(&r, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

quaternion::quaternion(const matrix &m)
{
    if (rg_nested(&M, F_QUAT_REF)) {
        new (this) quaternion_ol_cpp(m);
        return;
    }
    rg_check k;
    rg_begin(&k, &M, F_QUAT_REF);
    quaternion r = *this;
    rs_object_life_quat_from_matrix_ref(&r.x, &m.rvec.x);
    M.cpp[F_QUAT_REF]++;
    new (this) quaternion_ol_cpp(m);
    rg_ck_floats(&k, "q", &r.x, &x, 4);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}
quaternion::quaternion(const matrix *m)
{
    if (rg_nested(&M, F_QUAT_PTR)) {
        new (this) quaternion_ol_cpp(m);
        return;
    }
    rg_check k;
    rg_begin(&k, &M, F_QUAT_PTR);
    quaternion r = *this;
    rs_object_life_quat_from_matrix_ptr(&r.x, &m->rvec.x);
    M.cpp[F_QUAT_PTR]++;
    new (this) quaternion_ol_cpp(m);
    rg_ck_floats(&k, "q", &r.x, &x, 4);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

bool Character::anim_lod_skip()
{
    RG_NESTED(&M, F_ANIM_LOD_SKIP, RG_CPP_REF(Character_ol_cpp, this)->cpp_anim_lod_skip());
    rg_check k;
    rg_begin(&k, &M, F_ANIM_LOD_SKIP);
    unsigned int flags0 = flags;
    int counter0 = anim_lod_counter;
    bool rr = rs_object_life_anim_lod_skip(this);
    unsigned int flags_r = flags;
    int counter_r = anim_lod_counter;
    flags = flags0;
    anim_lod_counter = counter0;
    M.cpp[F_ANIM_LOD_SKIP]++;
    bool v = RG_CPP_REF(Character_ol_cpp, this)->cpp_anim_lod_skip();
    rg_ck_i(&k, "result", rr, v);
    rg_ck_i(&k, "flags", flags_r, flags);
    rg_ck_i(&k, "counter", counter_r, anim_lod_counter);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void Character::fill_locomotion_anims()
{
    RG_NESTED(&M, F_FILL_LOCO, RG_CPP_REF(Character_ol_cpp, this)->cpp_fill_locomotion_anims());
    rg_check k;
    rg_begin(&k, &M, F_FILL_LOCO);
    int saved[NUM_LOCO_ANIMS], rust[NUM_LOCO_ANIMS];
    memcpy(saved, loco_anims, sizeof(saved));
    rs_object_life_fill_locomotion_anims(this);
    memcpy(rust, loco_anims, sizeof(rust));
    memcpy(loco_anims, saved, sizeof(saved));
    M.cpp[F_FILL_LOCO]++;
    RG_CPP_REF(Character_ol_cpp, this)->cpp_fill_locomotion_anims();
    for (int i = 0; i < NUM_LOCO_ANIMS; i++)
        rg_ck_i(&k, "loco_anims", rust[i], loco_anims[i]);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

vector3 *cutscene_camera_sequence::get_pos()
{
    RG_NESTED(&M, F_CAMSEQ_POS, RG_CPP_REF(cutscene_camera_sequence_ol_cpp, this)->cpp_get_pos());
    rg_check k;
    rg_begin(&k, &M, F_CAMSEQ_POS);
    vector3 *r = rs_object_life_camseq_get_pos(this);
    M.cpp[F_CAMSEQ_POS]++;
    vector3 *v = RG_CPP_REF(cutscene_camera_sequence_ol_cpp, this)->cpp_get_pos();
    rg_ck_p(&k, "result", r, v);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}
matrix3 *cutscene_camera_sequence::get_orient()
{
    RG_NESTED(&M, F_CAMSEQ_ORIENT, RG_CPP_REF(cutscene_camera_sequence_ol_cpp, this)->cpp_get_orient());
    rg_check k;
    rg_begin(&k, &M, F_CAMSEQ_ORIENT);
    matrix3 *r = rs_object_life_camseq_get_orient(this);
    M.cpp[F_CAMSEQ_ORIENT]++;
    matrix3 *v = RG_CPP_REF(cutscene_camera_sequence_ol_cpp, this)->cpp_get_orient();
    rg_ck_p(&k, "result", r, v);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

vector3 operator*(float s, const vector3 &v)
{
    RG_NESTED(&M, F_OP_MUL, ol_ref::operator*(s, v));
    rg_check k;
    rg_begin(&k, &M, F_OP_MUL);
    vector3 r;
    rs_object_life_op_mul_fv(&r, s, &v);
    M.cpp[F_OP_MUL]++;
    vector3 c = ol_ref::operator*(s, v);
    rg_ck_floats(&k, "result", &r.x, &c.x, 3);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return c;
}

Color::Color(int r, int g, int b, int a)
{
    if (rg_nested(&M, F_COLOR)) {
        new (this) Color_ol_cpp(r, g, b, a);
        return;
    }
    rg_check k;
    rg_begin(&k, &M, F_COLOR);
    Color rr = *this;
    rs_object_life_color_ctor(&rr, r, g, b, a);
    M.cpp[F_COLOR]++;
    new (this) Color_ol_cpp(r, g, b, a);
    unsigned ur, uc;
    memcpy(&ur, &rr, 4);
    memcpy(&uc, this, 4);
    rg_ck_i(&k, "color", ur, uc);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void empty_function()
{
    RG_NESTED(&M, F_EMPTY, cpp_empty_function());
    rg_check k;
    rg_begin(&k, &M, F_EMPTY);
    rs_object_life_empty_function();
    M.cpp[F_EMPTY]++;
    cpp_empty_function();
    rg_end(&k);
}
void fx_summon_hook(effect_object *fx, int arg)
{
    RG_NESTED(&M, F_FX_SUMMON_HOOK, cpp_fx_summon_hook(fx, arg));
    rg_check k;
    rg_begin(&k, &M, F_FX_SUMMON_HOOK);
    rs_object_life_fx_summon_hook(fx, arg);
    M.cpp[F_FX_SUMMON_HOOK]++;
    cpp_fx_summon_hook(fx, arg);
    rg_end(&k);
}

#endif // RUST_OBJECT_LIFE_CHECK

#endif // RUST_OBJECT_LIFE
