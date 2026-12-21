// engine/rust/object_life_rust.h - the Rust port, round 12, module object_life (src/rust/notes/object_life.md,
// 2026-12-20): the spell cast, the objects' deinits, constructors and destructors, the quaternion constructors and the
// small rest, from several units, also written in Rust (src/rust/pathfinding/src/object_life.rs and object_life/), for
// the 64-bit player build only. Not original source. Used only with RUST_OBJECT_LIFE (tools/link-build.mjs --rust /
// --rust-check, clang x64).
//
// The windows. Free functions: `#define <name> cpp_<name>`. Members: the definition becomes a member of a class
// derived from the public one with no data (`#define <Class> <Class>_ol_cpp` and `#define <name> cpp_<name>`); a
// constructor becomes the derived class's constructor (its base call is the public class's empty inline default
// constructor). operator*(float, vector3) sits in `namespace ol_ref`. The glue (modern/rust_object_life.cpp) defines the
// public names: forwarding to the Rust export rs_object_life_<name>, or in check mode running both sides.
//
// Three parts, so each unit includes only what it needs:
// - OL_PART_VSDK: quaternion and Color (vsdk/unnamed_quaternion_0x5225b0.cpp, vsdk/gr.cpp);
// - OL_PART_CHARACTER: Character's members of game/objects.cpp. Character is MODERN_FINAL, so this part empties it
//   before living_entity.h is first read: include this header FIRST in objects.cpp and in the glue (as
//   char_harm_rust.h does; the layout and the vtable are the same);
// - otherwise (the game part): everything else.
#ifndef ENGINE_RUST_OBJECT_LIFE_RUST_H
#define ENGINE_RUST_OBJECT_LIFE_RUST_H

#if defined(OL_PART_CHARACTER)
#include "vsdk/vsdk.h"
#undef MODERN_FINAL
#define MODERN_FINAL
#endif

#include <stddef.h>
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/gr/gr.h"

// ---- vsdk part ----------------------------------------------------------------------------------------------------
struct quaternion_ol_cpp : quaternion {
    quaternion_ol_cpp(const matrix &m);
    quaternion_ol_cpp(const matrix *m);
};
static_assert(sizeof(quaternion_ol_cpp) == 16 && sizeof(matrix) == 0x24, "object_life_rust: quaternion / matrix");
struct Color_ol_cpp : Color {
    Color_ol_cpp(int r, int g, int b, int a);
};
static_assert(sizeof(Color) == 4 && offsetof(Color, r) == 0 && offsetof(Color, a) == 3, "object_life_rust: Color");

#if !defined(OL_PART_VSDK)
// ---- game part ----------------------------------------------------------------------------------------------------
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/effects/fx.h"
#include "engine/spells/spells.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/camera/camera_sequence.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/character.h"
#include "vsdk/os/memory.h"
#include "summoner/player/player.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
// The byte offsets object_life.rs uses (64-bit).
static_assert(sizeof(obj) == 0xa8 && offsetof(obj, next) == 0x8 && offsetof(obj, prev) == 0x10 && offsetof(obj, type) == 0x18
              && offsetof(obj, pos) == 0x1c && offsetof(obj, centre_offset) == 0x34 && offsetof(obj, orient) == 0x48
              && offsetof(obj, handle) == 0x90 && offsetof(obj, obj_flags) == 0x94, "object_life_rust: obj");
static_assert(sizeof(Character) == 0x828 && offsetof(Character, instance) == 0x328 && offsetof(Character, live_next) == 0x330
              && offsetof(Character, live_prev) == 0x338 && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, loco_anims) == 0x610 && offsetof(Character, layer) == 0x6f0
              && offsetof(Character, loco_blend) == 0x70c && offsetof(Character, cur_anim) == 0x730
              && offsetof(Character, cur_move) == 0x738 && offsetof(Character, info) == 0x788
              && offsetof(Character, equipment) == 0x7c8 && offsetof(Character, anim_lod_counter) == 0x818,
              "object_life_rust: Character");
static_assert(offsetof(ai_state, cast_point) == 0x70 && offsetof(ai_state, group) == 0x1c8, "object_life_rust: ai_state");
static_assert(sizeof(char_info) == 0x488 && offsetof(char_info, name) == 0 && offsetof(char_info, vfx) == 0x18
              && offsetof(char_info, species) == 0x20 && offsetof(char_info, alt_textures) == 0x310
              && offsetof(char_info, alt_parent) == 0x320, "object_life_rust: char_info");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, handle) == 0x14, "object_life_rust: Player");
static_assert(offsetof(ai_group, num_enemies) == 0x1c && offsetof(ai_group, enemies) == 0x20, "object_life_rust: ai_group");
static_assert(sizeof(skill_info) == 0x48 && offsetof(skill_info, spell) == 0x1c && MAX_SKILLS == 84, "object_life_rust: skill_info");
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, distance) == 0x98, "object_life_rust: spell_info");
static_assert(sizeof(effect_object) == 0x130 && offsetof(effect_object, handle) == 0x90 && offsetof(effect_object, fx_next) == 0xa8
              && offsetof(effect_object, fx_prev) == 0xb0 && offsetof(effect_object, instance) == 0xb8
              && offsetof(effect_object, kind) == 0xc0 && offsetof(effect_object, source) == 0xc8
              && offsetof(effect_object, owner) == 0xd0 && offsetof(effect_object, bits) == 0xd8
              && offsetof(effect_object, avoid_area) == 0x11c && offsetof(effect_object, spell_effect) == 0x128,
              "object_life_rust: effect_object");
static_assert(sizeof(fx_char_link) == 0x28 && offsetof(fx_char_link, next) == 0 && offsetof(fx_char_link, prev) == 8
              && offsetof(fx_char_link, fx) == 0x10 && offsetof(fx_char_link, character) == 0x20, "object_life_rust: fx_char_link");
static_assert(sizeof(obj_slot) == 0x18 && offsetof(obj_slot, next) == 0 && offsetof(obj_slot, prev) == 8
              && offsetof(obj_slot, object) == 0x10, "object_life_rust: obj_slot");
static_assert(sizeof(item_obj) == 0xc8 && offsetof(item_obj, item) == 0xa8 && offsetof(item_obj, count) == 0xb0
              && offsetof(item_obj, in_container) == 0xb8, "object_life_rust: item_obj");
static_assert(offsetof(move_info, anim) == 0x10 && offsetof(move_info, triggers) == 0x24, "object_life_rust: move_info");
static_assert(offsetof(character_instance, character) == 0x40 && offsetof(character_instance, action_anim) == 0x70,
              "object_life_rust: character_instance");
static_assert(offsetof(Mempool, offset) == 0xc, "object_life_rust: Mempool");
static_assert(offsetof(item_info, type) == 8 && offsetof(ItemType, weapon_class) == 0xc8, "object_life_rust: item_info / ItemType");
static_assert(sizeof(spell_cast_request) == 0x68 && offsetof(spell_cast_request, spell) == 8
              && offsetof(spell_cast_request, target) == 0xc && offsetof(spell_cast_request, target_pos) == 0x10
              && offsetof(spell_cast_request, layer) == 0x18 && offsetof(spell_cast_request, _unk14) == 0x1c
              && offsetof(spell_cast_request, source_type) == 0x20 && offsetof(spell_cast_request, _unk1c) == 0x24
              && offsetof(spell_cast_request, params) == 0x30 && sizeof(spell_cast_params) == 0x34,
              "object_life_rust: spell_cast_request");
static_assert(offsetof(cutscene_camera_sequence, pos) == 0x44 && offsetof(cutscene_camera_sequence, orient) == 0x50,
              "object_life_rust: cutscene_camera_sequence");
#pragma clang diagnostic pop
#endif

struct obj_ol_cpp : obj { obj_ol_cpp(); obj_ol_cpp(int type); void cpp_deinit(); };
struct item_obj_ol_cpp : item_obj { item_obj_ol_cpp(); ~item_obj_ol_cpp(); void cpp_deinit(); };
struct container_ol_cpp : container { container_ol_cpp(); ~container_ol_cpp(); void cpp_deinit(); };
struct effect_object_ol_cpp : effect_object { effect_object_ol_cpp(); ~effect_object_ol_cpp(); void cpp_deinit(); };
struct cutscene_camera_sequence_ol_cpp : cutscene_camera_sequence {
    cutscene_camera_sequence_ol_cpp();
    ~cutscene_camera_sequence_ol_cpp();
    vector3 *cpp_get_pos();
    matrix3 *cpp_get_orient();
};
#if defined(OL_PART_CHARACTER)
struct Character_ol_cpp : Character {
    bool cpp_anim_lod_skip();
    void cpp_process_anim(float frametime);
    void cpp_fill_locomotion_anims();
};
static_assert(sizeof(Character_ol_cpp) == sizeof(Character), "object_life_rust: Character_ol_cpp adds nothing");
#endif

// The free functions' C++ bodies.
void cpp_gr_screenshot(const char *name, int format, int path_id);
bool cpp_snd_file_exists(const char *name);
void cpp_spell_spawn_creature(Character **out, Character *caster, int spell);
void cpp_spell_cast_execute(Character *caster, int spell, int target, vector3 *pos, int layer, int a, int source_type,
                            int b);
void cpp_summon_stash_for_cutscene();
void cpp_summon_restore_after_cutscene();
character_instance *cpp_charinfo_create_character_instance(char_info *info, int summon);
void cpp_empty_function();
void cpp_fx_summon_hook(effect_object *fx, int arg);
namespace ol_ref { vector3 operator*(float s, const vector3 &v); }
#endif // !OL_PART_VSDK

// The function order of the counters (object_life.rs C_*).
#define RS_OBJECT_LIFE_COUNT 84

extern "C" {
extern unsigned long long rs_object_life_counters[RS_OBJECT_LIFE_COUNT];
void rs_object_life_spell_cast_execute(void *caster, int spell, int target, vector3 *pos, int layer, int a,
                                       int source_type, int b);
void rs_object_life_spell_spawn_creature(void *out, void *caster, int spell);
void rs_object_life_quat_from_matrix_ref(float *q, const float *m);
void rs_object_life_quat_from_matrix_ptr(float *q, const float *m);
void rs_object_life_process_anim(void *c, float frametime);
void rs_object_life_fill_locomotion_anims(void *c);
bool rs_object_life_anim_lod_skip(void *c);
void rs_object_life_obj_deinit(void *o);
void rs_object_life_item_obj_deinit(void *o);
void rs_object_life_container_deinit(void *o);
void rs_object_life_effect_object_deinit(void *o);
void rs_object_life_summon_stash_for_cutscene();
void rs_object_life_summon_restore_after_cutscene();
void *rs_object_life_charinfo_create_character_instance(void *info, int summon);
vector3 *rs_object_life_camseq_get_pos(void *s);
matrix3 *rs_object_life_camseq_get_orient(void *s);
void rs_object_life_op_mul_fv(vector3 *out, float s, const vector3 *v);
void rs_object_life_color_ctor(void *c, int r, int g, int b, int a);
void rs_object_life_empty_function();
void rs_object_life_fx_summon_hook(void *fx, int arg);
// the constructors' and destructors' bodies (object_life/ctors.rs)
void rs_object_life_ai_state_ctor(void *p);
void rs_object_life_ai_state_dtor(void *p);
void rs_object_life_living_combat_ctor(void *p);
void rs_object_life_conversation_ctor(void *p);
void rs_object_life_conversation_controller_ctor(void *p);
void rs_object_life_conversation_slot_ctor(void *p);
void rs_object_life_conversation_slot_dtor(void *p);
void rs_object_life_cutscene_entry_ctor(void *p);
void rs_object_life_cutscene_ctor(void *p);
void rs_object_life_cutscene_dtor(void *p);
void rs_object_life_cutscene_camera_sequence_dtor(void *p);
void rs_object_life_camera_sequence_dtor(void *p);
void rs_object_life_decal_record_ctor(void *p);
void rs_object_life_s3d_geom_block_ctor(void *p);
void rs_object_life_dialogue_box_ctor(void *p);
void rs_object_life_dialogue_topic_list_ctor(void *p);
void rs_object_life_dialogue_box_base_ctor(void *p);
void rs_object_life_dialogue_box_base_dtor(void *p);
void rs_object_life_effect_object_ctor(void *p);
void rs_object_life_effect_object_dtor(void *p);
void rs_object_life_lobj_ctor(void *p);
void rs_object_life_projector_record_ctor(void *p);
void rs_object_life_shadow_record_ctor(void *p);
void rs_object_life_tentacle_slot_ctor(void *p);
void rs_object_life_ca_character_ctor(void *p);
void rs_object_life_ca_character_dtor(void *p);
void rs_object_life_character_instance_ctor_ca(void *p, void *ch);
void rs_object_life_character_instance_ctor(void *p);
void rs_object_life_character_instance_dtor(void *p);
void rs_object_life_matrix43_ctor_rufp(void *m, const vector3 *r, const vector3 *u, const vector3 *f, const vector3 *p);
void rs_object_life_matrix43_ctor_pos_rot(void *m, const vector3 *pos, const matrix *rot);
void rs_object_life_matrix_ctor_ruf(void *m, const vector3 *r, const vector3 *u, const vector3 *f);
void rs_object_life_matrix_ctor_copy(void *m, const void *src);
void rs_object_life_matrix_ctor_angles(void *m, float p, float b, float h);
void rs_object_life_skeleton_ctor(void *p, const char *filename, const char *name, bool is_state, int unused, bool root_rotation);
void rs_object_life_skeleton_dtor(void *p);
void rs_object_life_vim_ctor(void *p);
void rs_object_life_spline_ctor(void *p, int n, const vector3 *pts);
void rs_object_life_ui_container_ctor(void *p);
void rs_object_life_ui_checkbox_ctor(void *p);
void rs_object_life_ui_gadget_ctor(void *p);
void rs_object_life_ui_gadget_dtor(void *p);
void rs_object_life_ui_state_bitmap_ctor(void *p);
void rs_object_life_ui_state_bitmap_dtor(void *p);
void rs_object_life_gr_light_desc_ctor(void *p);
void rs_object_life_ui_inputbox_ctor(void *p);
void rs_object_life_ui_button_ctor(void *p);
void rs_object_life_ui_element_dtor(void *p);
void rs_object_life_ui_element_ctor(void *p);
void rs_object_life_ui_slider_base_ctor(void *p);
void rs_object_life_ui_tooltip_dtor(void *p);
void rs_object_life_ui_static_ctor(void *p);
void rs_object_life_ui_window_ctor(void *p);
void rs_object_life_ui_window_dtor(void *p);
void rs_object_life_item_obj_ctor(void *p);
void rs_object_life_item_obj_dtor(void *p);
void rs_object_life_container_ctor(void *p);
void rs_object_life_container_dtor(void *p);
void rs_object_life_obj_ctor(void *p);
void rs_object_life_obj_ctor_int(void *p, int type);
void rs_object_life_gr_screenshot(const char *name, int format, int path_id);
void rs_object_life_camera_sequence_ctor(void *p, int state);
void rs_object_life_cutscene_camera_sequence_ctor(void *p);
bool rs_object_life_snd_file_exists(const char *name);
}

#endif // ENGINE_RUST_OBJECT_LIFE_RUST_H
