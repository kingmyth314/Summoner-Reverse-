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
#if defined(RUST_OBJECT_LIFE) && !defined(RUST_OBJECT_LIFE_RETIRED)   // round 15 stage 2: nothing of this file is left in the retired build

#define OL_PART_CHARACTER
#include "engine/rust/object_life_rust.h"
#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include <new>
#include <type_traits>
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
#include "summoner/unnamed_cutscene_0x434900.h"
#include "engine/rendering/unnamed_decals_0x4bbe80.h"
#include "engine/rendering/unnamed_projectors_0x4c0250.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/ai/boss_ai.h"
#include "engine/combat/combat.h"
#include "levelscripts/conversation.h"
#include "vsdk/math/bezier.h"
#include "vsdk/gr/gr.h"
#include "vsdk/ui/ui.h"
#include "vsdk/ui/ui_gadgets.h"
#include "vsdk/ui/window.h"
#include "vsdk/ui/ui_container.h"
#include "vsdk/os/debug.h"
#include "vsdk/vfile/file.h"
#include "vsdk/snd/snd.h"
#include "vsdk/bmpman/targautils.h"
#include "engine/rust/file_objects_rust.h"
#include "engine/rust/object_life_ref.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

void empty_function();
void fx_summon_hook(effect_object *fx, int arg);
extern int skeleton_count;

// The reference classes of the constructors and destructors (engine/rust/object_life_ref.h; the units declare the same).
OL_REF_CD(ai_state)
OL_REF_C(living_combat)
OL_REF_C(conversation)
OL_REF_C(conversation_controller)
OL_REF_CD(conversation_slot)
OL_REF_C(cutscene_entry)
OL_REF_CD(cutscene)
OL_REF_CAMERA_SEQUENCE
OL_REF_C(decal_record)
OL_REF_C(s3d_geom_block)
OL_REF_C(dialogue_box)
OL_REF_C(dialogue_topic_list)
OL_REF_CD(dialogue_box_base)
OL_REF_C(lobj)
OL_REF_C(projector_record)
OL_REF_C(shadow_record)
OL_REF_C(tentacle_slot)
OL_REF_CD(ca_character)
OL_REF_CHARACTER_INSTANCE
OL_REF_MATRIX
OL_REF_MATRIX43
OL_REF_SKELETON
OL_REF_C(vim)
OL_REF_SPLINE
OL_REF_C(ui_container)
OL_REF_C(ui_checkbox)
OL_REF_CD(ui_gadget)
OL_REF_CD(ui_state_bitmap)
OL_REF_C(gr_light_desc)
OL_REF_C(ui_inputbox)
OL_REF_C(ui_button)
OL_REF_CD(ui_element)
OL_REF_C(ui_slider_base)
OL_REF_D(ui_tooltip)
OL_REF_C(ui_static)
OL_REF_CD(ui_window)


enum {
    F_CAST_EXECUTE, F_SPAWN_CREATURE, F_QUAT_REF, F_QUAT_PTR, F_PROCESS_ANIM, F_FILL_LOCO, F_ANIM_LOD_SKIP, F_OBJ_DEINIT,
    F_ITEM_OBJ_DEINIT, F_CONTAINER_DEINIT, F_FX_DEINIT, F_SUMMON_STASH, F_SUMMON_RESTORE, F_CREATE_INSTANCE,
    F_CAMSEQ_POS, F_CAMSEQ_ORIENT, F_OP_MUL, F_COLOR, F_EMPTY, F_FX_SUMMON_HOOK,
    F_AI_STATE_CTOR, F_AI_STATE_DTOR, F_LIVING_COMBAT_CTOR, F_CONVERSATION_CTOR, F_CONVERSATION_CONTROLLER_CTOR, F_CONVERSATION_SLOT_CTOR, F_CONVERSATION_SLOT_DTOR, F_CUTSCENE_ENTRY_CTOR, F_CUTSCENE_CTOR, F_CUTSCENE_DTOR, F_CAMSEQ_DTOR, F_CAMERA_SEQUENCE_DTOR, F_DECAL_RECORD_CTOR, F_S3D_GEOM_BLOCK_CTOR, F_DIALOGUE_BOX_CTOR, F_DIALOGUE_TOPIC_LIST_CTOR, F_DIALOGUE_BOX_BASE_CTOR, F_DIALOGUE_BOX_BASE_DTOR, F_EFFECT_OBJECT_CTOR, F_EFFECT_OBJECT_DTOR, F_LOBJ_CTOR, F_PROJECTOR_RECORD_CTOR, F_SHADOW_RECORD_CTOR, F_TENTACLE_SLOT_CTOR, F_CA_CHARACTER_CTOR, F_CA_CHARACTER_DTOR, F_CHI_CTOR_CA, F_CHI_CTOR, F_CHI_DTOR, F_MATRIX43_RUFP, F_MATRIX43_POS_ROT, F_MATRIX_RUF, F_MATRIX_COPY, F_MATRIX_ANGLES, F_SKELETON_CTOR, F_SKELETON_DTOR, F_VIM_CTOR, F_SPLINE_CTOR, F_UI_CONTAINER_CTOR, F_UI_CHECKBOX_CTOR, F_UI_GADGET_CTOR, F_UI_GADGET_DTOR, F_UI_STATE_BITMAP_CTOR, F_UI_STATE_BITMAP_DTOR, F_GR_LIGHT_DESC_CTOR, F_UI_INPUTBOX_CTOR, F_UI_BUTTON_CTOR, F_UI_ELEMENT_DTOR, F_UI_ELEMENT_CTOR, F_UI_SLIDER_BASE_CTOR, F_UI_TOOLTIP_DTOR, F_UI_STATIC_CTOR, F_UI_WINDOW_CTOR, F_UI_WINDOW_DTOR, F_ITEM_OBJ_CTOR, F_ITEM_OBJ_DTOR, F_CONTAINER_CTOR, F_CONTAINER_DTOR, F_OBJ_CTOR, F_OBJ_CTOR_INT,
    F_GR_SCREENSHOT, F_CAMERA_SEQUENCE_CTOR, F_CAMSEQ_CTOR, F_SND_FILE_EXISTS, F_COUNT
};
static_assert(F_COUNT == RS_OBJECT_LIFE_COUNT, "rust_object_life: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "spell_cast_execute", "spell_spawn_creature", "quaternion(matrix&)", "quaternion(matrix*)", "Character::process_anim",
    "Character::fill_locomotion_anims", "Character::anim_lod_skip", "obj::deinit", "item_obj::deinit",
    "container::deinit", "effect_object::deinit", "summon_stash_for_cutscene", "summon_restore_after_cutscene",
    "charinfo_create_character_instance", "cutscene_camera_sequence::get_pos", "cutscene_camera_sequence::get_orient",
    "operator*(float,vector3)", "Color::Color", "empty_function", "fx_summon_hook",
    "ai_state::ai_state", "ai_state::~ai_state", "living_combat::living_combat", "conversation::conversation", "conversation_controller::conversation_controller", "conversation_slot::conversation_slot", "conversation_slot::~conversation_slot", "cutscene_entry::cutscene_entry", "cutscene::cutscene", "cutscene::~cutscene", "cutscene_camera_sequence::~cutscene_camera_sequence", "camera_sequence::~camera_sequence", "decal_record::decal_record", "s3d_geom_block::s3d_geom_block", "dialogue_box::dialogue_box", "dialogue_topic_list::dialogue_topic_list", "dialogue_box_base::dialogue_box_base", "dialogue_box_base::~dialogue_box_base", "effect_object::effect_object", "effect_object::~effect_object", "lobj::lobj", "projector_record::projector_record", "shadow_record::shadow_record", "tentacle_slot::tentacle_slot", "ca_character::ca_character", "ca_character::~ca_character", "character_instance(ca_character*)", "character_instance()", "character_instance::~character_instance", "matrix43(r,u,f,p)", "matrix43(pos,rot)", "matrix(r,u,f)", "matrix(const matrix&)", "matrix(p,b,h)", "skeleton::skeleton", "skeleton::~skeleton", "vim::vim", "spline::spline", "ui_container::ui_container", "ui_checkbox::ui_checkbox", "ui_gadget::ui_gadget", "ui_gadget::~ui_gadget", "ui_state_bitmap::ui_state_bitmap", "ui_state_bitmap::~ui_state_bitmap", "gr_light_desc::gr_light_desc", "ui_inputbox::ui_inputbox", "ui_button::ui_button", "ui_element::~ui_element", "ui_element::ui_element", "ui_slider_base::ui_slider_base", "ui_tooltip::~ui_tooltip", "ui_static::ui_static", "ui_window::ui_window", "ui_window::~ui_window", "item_obj::item_obj", "item_obj::~item_obj", "container::container", "container::~container", "obj::obj()", "obj::obj(int)",
    "gr_screenshot", "camera_sequence(int)", "cutscene_camera_sequence()", "snd_file_exists",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 1, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1,
    // the constructors and destructors: 1 compared (they only write their object); 0 the Rust in both builds (they
    // allocate, free or reach the world; a destructor cannot run twice), covered by the difftest
    1, 0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 0, 1, 0, 1, 1, 0, 0, 1, 0, 1, 1, 1, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 1, 1, 0, 1, 0, 1, 1, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 1, 0, 1, 0,
    0,   // gr_screenshot: trace-only (it reads the back buffer and writes a file)
    0,   // camera_sequence(int): abstract, the Rust in both builds
    1,   // cutscene_camera_sequence(): compared
    0,   // snd_file_exists: trace-only (the file layer's search)
};

// ---- The shims (the Rust's calls out of the module) ----------------------------------------------------------------

extern "C" {
// spell_spawn_creature / spell_cast_execute
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int object_life_cb_rand() { return rand(); }
#endif
void object_life_cb_character_ctor(Character *c) { new (c) Character; }
void object_life_cb_character_dtor(Character *c) { c->Character::~Character(); }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int object_life_cb_get_team(Character *c) { return c->get_team(); }
bool object_life_cb_has_line_of_sight_to(Character *c, Character *t) { return c->has_line_of_sight_to(t); }
#endif
void object_life_cb_prepare_cast(spell_cast_params *out, Character *caster, int spell, int target, ItemType *item,
                                 int source_type, float power)
{
    *out = spell_prepare_cast(caster, spell, target, item, source_type, power);
}
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void object_life_cb_launch_effects(spell_cast_request *req) { spell_cast_launch_effects(req); }
#endif
void object_life_cb_mp_cast_sync(spell_cast_request *req) { mp_spell_cast_sync(req); }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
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
#endif
int object_life_cb_fx_attach(const char *eff, int h) { return fx_attach_to_character(eff, h, -1, -1, false, false); }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void object_life_cb_fx_set_target(int fx, int target) { fx_set_target(fx, target); }
int object_life_cb_fx_spell_area(int spell, int caster, const vector3 *pos, spell_cast_params *p)
{
    return fx_create_spell_area(spell, caster, pos, p);
}
#endif
int object_life_cb_root_bone(Character *c) { return c->instance->character->mesh->skin->root_bone; }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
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
#endif

// the deinits and Character
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void object_life_cb_item_free(item_info *item) { item_free(item); }
void object_life_cb_container_remove_item(container *c, item_obj *it) { c->remove_item(it); }
void object_life_cb_container_clear(container *c) { c->clear(); }
#endif
void object_life_cb_printf_container(int handle) { printf("deinit for container with handle %d\n", handle); }
void object_life_cb_printf_destroying_aa() { printf("Destroying AA\n"); }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void object_life_cb_spell_effect_free(spell_effect *e) { spell_effect_free(e); }
void object_life_cb_vfx_instance_free(vfx_instance *i) { vfx_instance_free(i); }
void object_life_cb_avoid_area_remove(int slot) { avoid_area_remove(slot); }
bool object_life_cb_is_in_view(Character *c, float r) { return c->is_in_view(r); }
void object_life_cb_instance_process(character_instance *ci, float t, bool visible, int lod) { ci->process(t, visible, lod); }
int object_life_cb_charinfo_find_anim(char_info *info, const char *name) { return charinfo_find_anim(info, name); }
#endif

// the summon around a cutscene, the instance
Mempool *object_life_cb_level_mempool() { return &level_mempool; }
Mempool *object_life_cb_summon_mempool() { return &summon_mempool; }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool object_life_cb_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }
void object_life_cb_ai_begin_emerge(Character *c) { c->ai.begin_emerge(); }
float object_life_cb_get_anim_length(character_instance *ci, int anim) { return ci->get_anim_length(anim); }
void object_life_cb_instance_process3(character_instance *ci, float t, bool visible, int lod) { ci->process(t, visible, lod); }
float object_life_cb_move_trigger_time_left(Character *c, int id) { return c->move_trigger_time_left(id); }
void object_life_cb_ai_summon_emerge_update(Character *c) { c->ai.summon_emerge_update(); }
void object_life_cb_fx_destroy(int h) { fx_destroy(h); }
void object_life_cb_charinfo_unload_anims(char_info *info) { charinfo_unload_anims(info); }
void object_life_cb_character_release(ca_character *ca) { character_release(ca); }
#endif
void object_life_cb_party_remove_member(Character *c) { party_remove_member(c->get_name()); }
void object_life_cb_party_add_member(Character *c) { party_add_member(c->get_name()); }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void object_life_cb_clear_action_anims(character_instance *ci) { ci->clear_action_anims(); }
void object_life_cb_clear_state_anims(character_instance *ci) { ci->clear_state_anims(); }
#endif
void object_life_cb_fx_end_owned(int h, bool b) { fx_end_owned(h, b); }
void object_life_cb_deinit(obj *o) { o->deinit(); }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void object_life_cb_charinfo_free_moves(char_info *info) { charinfo_free_moves(info); }
void object_life_cb_script_anim_pool_reset() { charinfo_script_anim_pool.Reset(); }
void object_life_cb_set_current_mempool(Mempool *p) { set_current_mempool(p); }
void object_life_cb_load_party_anims(char_info *info, int weapon_class) { characterinfo_load_party_anims(info, weapon_class, true, true); }
#endif
void object_life_cb_fx_attach_vfx(const char *vfx, int h) { fx_attach_to_character(vfx, h, -1, -1, 1, 0); }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Mempool *object_life_cb_select_mempool(int species, int summon) { return charinfo_select_mempool(species, summon); }
#endif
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
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void object_life_cb_quat_normalize(quaternion *q) { q->normalize(); }
#endif

// the constructors' and destructors' calls
void object_life_cb_gametimer_ctor(void *t) { new (t) GameTimer; }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void object_life_cb_gametimer_invalidate(GameTimer *t) { t->invalidate(); }
#endif
void object_life_cb_combat_reset(living_combat *c) { c->reset(); }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void object_life_cb_conversation_clear(conversation *c) { c->clear(); }
void object_life_cb_conversation_slot_reset(conversation_slot *s) { s->reset(); }
void object_life_cb_s3d_geom_block_clear(s3d_geom_block *b) { b->clear(); }
void object_life_cb_clear_planes(projector_record *p) { p->clear_planes(); }
void object_life_cb_alloc_buffers(character_instance *ci) { ci->alloc_buffers(); }
void object_life_cb_free_buffers(character_instance *ci, int unused) { ci->free_buffers(unused); }
void object_life_cb_set_from_angles(matrix *m, float p, float b, float h) { m->set_from_angles(p, b, h); }
#endif
void object_life_cb_skeleton_error() { DebugError("D:\\projects\\Summoner\\pccode\\vsdk\\ca\\skeleton.cpp", 150, "Too many skeletons"); }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
char *object_life_cb_ca_pool_add_unique(const char *name) { return (char *)ca_string_pool.AddUnique(name); }
#endif
void object_life_cb_delete_array(void *p) { delete[] (unsigned char *)p; }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void object_life_cb_spline_set_points(spline *s, int n, const vector3 *pts) { s->set_points(n, pts); }
void object_life_cb_state_bitmap_link(ui_state_bitmap *s, ui_state_bitmap *other) { s->link(other); }
void object_life_cb_state_bitmap_clear(ui_state_bitmap *s) { s->clear(); }
void object_life_cb_light_desc_reset(gr_light_desc *l) { l->reset(); }
void object_life_cb_ui_element_dtor(ui_element *e) { e->ui_element::dtor(); }
void object_life_cb_ui_window_dtor(ui_window *w) { w->ui_window::dtor(); }
void object_life_cb_obj_link_new(obj *o, int type) { o->link_new(type); }
#endif

// gr_screenshot
void *object_life_cb_new_array(size_t n) { return new unsigned char[n]; }
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int object_life_cb_read_backbuffer(int x, int y, int w, int h, void *buf) { return gr_read_backbuffer(x, y, w, h, buf); }
#endif
void object_life_cb_screenshot_error()
{
    DebugError("D:\\projects\\Summoner\\pccode\\vsdk\\gr\\gr.cpp", 0x22f,
               "The current screen mode doesn't support print screen... see your graphics guy.\n");
}
#ifndef RUST_OBJECT_LIFE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int object_life_cb_tga_rle_encode_row(ubyte *dst, ubyte *src, int dst_bpp, int src_bpp, int row_bytes)
{
    return tga_rle_encode_row(dst, src, dst_bpp, src_bpp, row_bytes);
}
void object_life_cb_jpeg_write_file(const char *name, ubyte *rgb, int w, int h) { jpeg_write_file(name, rgb, w, h); }
int object_life_cb_file_open(File *f, const char *name, int mode, int path_id) { return f->open(name, mode, path_id); }
void object_life_cb_file_write_uint8(File *f, ubyte v) { f->write_uint8(v); }
void object_life_cb_file_write_uint16(File *f, ushort v) { f->write_uint16(v); }
void object_life_cb_file_write(File *f, const void *buf, int len) { f->write(buf, len); }
int object_life_cb_file_close(File *f) { return f->close(); }
bool object_life_cb_file_find(File *f, const char *name, int path_id) { return f->find(name, path_id); }
#endif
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

// ---- The constructors and destructors (both modes) ------------------------------------------------------------------
// The public constructor or destructor runs what the compiler adds (the bases, the members, the vtable store), then
// FO_REF_SKIP (helper_a's device 1: it returns at once when this object is being built or destroyed as a C++
// reference), then the body: the Rust. In check mode a constructor marked compared runs the Rust on the object, keeps
// its bytes, puts the object back, builds the C++ reference on it (FO_CPP_CONSTRUCT), restores the vtable pointer of
// a polymorphic class (the reference class stored its own) and compares every byte; the C++ bytes stay. The others,
// and every destructor (it cannot run twice: the reference would destroy the members and bases a second time), run the
// Rust in both builds; the difftest covers them.
#ifdef RUST_OBJECT_LIFE_CHECK
template <class X> static inline void ol_vt_save(void *p, void **vp) { if (std::is_polymorphic<X>::value) *vp = *(void **)p; }
template <class X> static inline void ol_vt_put(void *p, void *vp) { if (std::is_polymorphic<X>::value) *(void **)p = vp; }
#define OL_CTOR(F, X, Xcpp, rs_call, ...)                                                                             \
    do {                                                                                                              \
        if (!fn_checked[F] || rg_nested(&M, F)) { rs_call; break; }                                                   \
        rg_check k;                                                                                                   \
        rg_begin(&k, &M, F);                                                                                          \
        static unsigned char before[sizeof(X)], rs[sizeof(X)];                                                        \
        void *vp = NULL;                                                                                              \
        ol_vt_save<X>(this, &vp);                                                                                     \
        memcpy(before, (void *)this, sizeof(X));                                                                      \
        rs_call;                                                                                                      \
        memcpy(rs, (void *)this, sizeof(X));                                                                          \
        memcpy((void *)this, before, sizeof(X));                                                                      \
        __atomic_fetch_add(&M.cpp[F], 1, __ATOMIC_RELAXED);                                                           \
        FO_CPP_CONSTRUCT(X, Xcpp, this, ##__VA_ARGS__);                                                               \
        ol_vt_put<X>(this, vp);                                                                                       \
        if (memcmp(rs, (void *)this, sizeof(X)) != 0) {                                                               \
            size_t at = 0;                                                                                            \
            while (rs[at] == ((unsigned char *)this)[at]) at++;                                                       \
            rg_note(&k, " byte 0x%x: rust %02x c++ %02x", (unsigned)at, rs[at], ((unsigned char *)this)[at]);       \
        }                                                                                                             \
        if (rg_end(&k))                                                                                               \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                             \
    } while (0)
#else
#define OL_CTOR(F, X, Xcpp, rs_call, ...) rs_call
#endif
#define OL_DEF_C(X, F, rs_fn) X::X() { FO_REF_SKIP(this, X); OL_CTOR(F, X, X##_ol_cpp, rs_fn(this)); }
// An abstract class (dialogue_box_base, ui_element): its reference cannot be built alone, so the Rust in both builds.
#define OL_DEF_C_RS(X, F, rs_fn) X::X() { FO_REF_SKIP(this, X); rs_fn(this); }
#define OL_DEF_D(X, F, rs_fn) X::~X() { FO_REF_SKIP(this, X); rs_fn(this); }

OL_DEF_C(ai_state, F_AI_STATE_CTOR, rs_object_life_ai_state_ctor)
OL_DEF_D(ai_state, F_AI_STATE_DTOR, rs_object_life_ai_state_dtor)
OL_DEF_C(living_combat, F_LIVING_COMBAT_CTOR, rs_object_life_living_combat_ctor)
OL_DEF_C(conversation, F_CONVERSATION_CTOR, rs_object_life_conversation_ctor)
OL_DEF_C(conversation_controller, F_CONVERSATION_CONTROLLER_CTOR, rs_object_life_conversation_controller_ctor)
OL_DEF_C(conversation_slot, F_CONVERSATION_SLOT_CTOR, rs_object_life_conversation_slot_ctor)
OL_DEF_D(conversation_slot, F_CONVERSATION_SLOT_DTOR, rs_object_life_conversation_slot_dtor)
OL_DEF_C(cutscene_entry, F_CUTSCENE_ENTRY_CTOR, rs_object_life_cutscene_entry_ctor)
OL_DEF_C(cutscene, F_CUTSCENE_CTOR, rs_object_life_cutscene_ctor)
OL_DEF_D(cutscene, F_CUTSCENE_DTOR, rs_object_life_cutscene_dtor)
OL_DEF_D(cutscene_camera_sequence, F_CAMSEQ_DTOR, rs_object_life_cutscene_camera_sequence_dtor)
OL_DEF_D(camera_sequence, F_CAMERA_SEQUENCE_DTOR, rs_object_life_camera_sequence_dtor)
OL_DEF_C(decal_record, F_DECAL_RECORD_CTOR, rs_object_life_decal_record_ctor)
OL_DEF_C(s3d_geom_block, F_S3D_GEOM_BLOCK_CTOR, rs_object_life_s3d_geom_block_ctor)
OL_DEF_C(dialogue_box, F_DIALOGUE_BOX_CTOR, rs_object_life_dialogue_box_ctor)
OL_DEF_C(dialogue_topic_list, F_DIALOGUE_TOPIC_LIST_CTOR, rs_object_life_dialogue_topic_list_ctor)
OL_DEF_C_RS(dialogue_box_base, F_DIALOGUE_BOX_BASE_CTOR, rs_object_life_dialogue_box_base_ctor)
OL_DEF_D(dialogue_box_base, F_DIALOGUE_BOX_BASE_DTOR, rs_object_life_dialogue_box_base_dtor)
OL_DEF_C(effect_object, F_EFFECT_OBJECT_CTOR, rs_object_life_effect_object_ctor)
OL_DEF_D(effect_object, F_EFFECT_OBJECT_DTOR, rs_object_life_effect_object_dtor)
OL_DEF_C(lobj, F_LOBJ_CTOR, rs_object_life_lobj_ctor)
OL_DEF_C(projector_record, F_PROJECTOR_RECORD_CTOR, rs_object_life_projector_record_ctor)
OL_DEF_C(shadow_record, F_SHADOW_RECORD_CTOR, rs_object_life_shadow_record_ctor)
OL_DEF_C(tentacle_slot, F_TENTACLE_SLOT_CTOR, rs_object_life_tentacle_slot_ctor)
OL_DEF_C(ca_character, F_CA_CHARACTER_CTOR, rs_object_life_ca_character_ctor)
OL_DEF_D(ca_character, F_CA_CHARACTER_DTOR, rs_object_life_ca_character_dtor)
character_instance::character_instance(ca_character *ch)
{
    FO_REF_SKIP(this, character_instance);
    OL_CTOR(F_CHI_CTOR_CA, character_instance, character_instance_ol_cpp, rs_object_life_character_instance_ctor_ca(this, ch), ch);
}
OL_DEF_C(character_instance, F_CHI_CTOR, rs_object_life_character_instance_ctor)
OL_DEF_D(character_instance, F_CHI_DTOR, rs_object_life_character_instance_dtor)
matrix43::matrix43(const vector3 &r, const vector3 &u, const vector3 &f, const vector3 &p)
{
    rs_object_life_matrix43_ctor_rufp(this, &r, &u, &f, &p);
}
matrix43::matrix43(const vector3 &pos, const matrix &rot) { rs_object_life_matrix43_ctor_pos_rot(this, &pos, &rot); }
matrix::matrix(const vector3 &r, const vector3 &u, const vector3 &f) { rs_object_life_matrix_ctor_ruf(this, &r, &u, &f); }
matrix::matrix(const matrix &m) { rs_object_life_matrix_ctor_copy(this, &m); }
matrix::matrix(float p, float b, float h) { rs_object_life_matrix_ctor_angles(this, p, b, h); }
skeleton::skeleton(const char *filename, const char *name, bool is_state, int unused, bool root_rotation)
{
    rs_object_life_skeleton_ctor(this, filename, name, is_state, unused, root_rotation);
}
OL_DEF_D(skeleton, F_SKELETON_DTOR, rs_object_life_skeleton_dtor)
OL_DEF_C(vim, F_VIM_CTOR, rs_object_life_vim_ctor)
spline::spline(int n, const vector3 *pts) { rs_object_life_spline_ctor(this, n, pts); }
OL_DEF_C(ui_container, F_UI_CONTAINER_CTOR, rs_object_life_ui_container_ctor)
OL_DEF_C(ui_checkbox, F_UI_CHECKBOX_CTOR, rs_object_life_ui_checkbox_ctor)
OL_DEF_C(ui_gadget, F_UI_GADGET_CTOR, rs_object_life_ui_gadget_ctor)
OL_DEF_D(ui_gadget, F_UI_GADGET_DTOR, rs_object_life_ui_gadget_dtor)
OL_DEF_C(ui_state_bitmap, F_UI_STATE_BITMAP_CTOR, rs_object_life_ui_state_bitmap_ctor)
OL_DEF_D(ui_state_bitmap, F_UI_STATE_BITMAP_DTOR, rs_object_life_ui_state_bitmap_dtor)
OL_DEF_C(gr_light_desc, F_GR_LIGHT_DESC_CTOR, rs_object_life_gr_light_desc_ctor)
OL_DEF_C(ui_inputbox, F_UI_INPUTBOX_CTOR, rs_object_life_ui_inputbox_ctor)
OL_DEF_C(ui_button, F_UI_BUTTON_CTOR, rs_object_life_ui_button_ctor)
OL_DEF_D(ui_element, F_UI_ELEMENT_DTOR, rs_object_life_ui_element_dtor)
OL_DEF_C_RS(ui_element, F_UI_ELEMENT_CTOR, rs_object_life_ui_element_ctor)
OL_DEF_C(ui_slider_base, F_UI_SLIDER_BASE_CTOR, rs_object_life_ui_slider_base_ctor)
OL_DEF_D(ui_tooltip, F_UI_TOOLTIP_DTOR, rs_object_life_ui_tooltip_dtor)
OL_DEF_C(ui_static, F_UI_STATIC_CTOR, rs_object_life_ui_static_ctor)
OL_DEF_C(ui_window, F_UI_WINDOW_CTOR, rs_object_life_ui_window_ctor)
OL_DEF_D(ui_window, F_UI_WINDOW_DTOR, rs_object_life_ui_window_dtor)
OL_DEF_C(item_obj, F_ITEM_OBJ_CTOR, rs_object_life_item_obj_ctor)
OL_DEF_D(item_obj, F_ITEM_OBJ_DTOR, rs_object_life_item_obj_dtor)
OL_DEF_C(container, F_CONTAINER_CTOR, rs_object_life_container_ctor)
OL_DEF_D(container, F_CONTAINER_DTOR, rs_object_life_container_dtor)
OL_DEF_C(obj, F_OBJ_CTOR, rs_object_life_obj_ctor)
obj::obj(int type) { FO_REF_SKIP(this, obj); rs_object_life_obj_ctor_int(this, type); }

// camera_sequence(int): its class is abstract (no reference alone); cutscene_camera_sequence(): its base is built by the
// mem-initialiser here, as the compiler did around the C++ body.
camera_sequence::camera_sequence(int state) { rs_object_life_camera_sequence_ctor(this, state); }
cutscene_camera_sequence::cutscene_camera_sequence() : camera_sequence(0)
{
    FO_REF_SKIP(this, cutscene_camera_sequence);
    OL_CTOR(F_CAMSEQ_CTOR, cutscene_camera_sequence, cutscene_camera_sequence_ol_cpp, rs_object_life_cutscene_camera_sequence_ctor(this));
}

bool snd_file_exists(const char *name)
{
#ifdef RUST_OBJECT_LIFE_CHECK
    RG_TRACE_ONLY(&M, F_SND_FILE_EXISTS, cpp_snd_file_exists(name));
#else
    return rs_object_life_snd_file_exists(name);
#endif
}

// gr_screenshot: trace-only in check mode (it reads the back buffer and writes a file).
void gr_screenshot(const char *name, int format, int path_id)
{
#ifdef RUST_OBJECT_LIFE_CHECK
    RG_TRACE_ONLY(&M, F_GR_SCREENSHOT, cpp_gr_screenshot(name, format, path_id));
#else
    rs_object_life_gr_screenshot(name, format, path_id);
#endif
}

#endif // RUST_OBJECT_LIFE
