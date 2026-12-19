// engine/rust/char_motion_rust.h - the Rust port, round 11 (src/rust/notes/char_motion.md, 2026-12-19): the movement,
// ground, head, move and per-frame functions of game/living_entity.cpp, also written in Rust
// (src/rust/pathfinding/src/char_motion.rs), for the 64-bit build only. Not original source. Used only with
// RUST_CHAR_MOTION (tools/link-build.mjs --rust / --rust-check).
//
// Include this header FIRST in living_entity.cpp and in the glue: Character is MODERN_FINAL and the reference class
// must derive from it, so MODERN_FINAL is emptied before the class is declared (as ui_gadget_rust.h does).
//
// The window of a ported member is `#define x cpp_x` and `#define Character cm_cls`. At namespace scope cm_cls is
// the reference class (so the definition's qualifier names it); inside the class it is a typedef of the real
// Character, so `Character *` in the parameters and the body keeps its meaning. get_mount and get_rider return a
// `Character *` (looked up before the qualifier): their windows use Character_cm_cpp itself and cast
// living_from_handle's result. The calls inside the bodies keep the public names, which modern/rust_char_motion.cpp
// defines.
#ifndef ENGINE_RUST_CHAR_MOTION_RUST_H
#define ENGINE_RUST_CHAR_MOTION_RUST_H

#include "vsdk/vsdk.h"
#undef MODERN_FINAL
#define MODERN_FINAL
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/ai/boss_ai.h"
#include "engine/rust/char_layout_rust.h"

// The C++ bodies of the members (the window device, src/rust/notes/README.md).
struct Character_cm_cpp : Character {
    typedef ::Character cm_cls;
    bool cpp_is_in_view(float radius_scale);
    void cpp_place_at_party_start(int slot);
    void cpp_place_at_marker(navpoint *marker);
    bool cpp_has_line_of_sight_to_point(vector3 *point);
    bool cpp_has_line_of_sight_to(::Character *target);
    void cpp_update_head_look();
    float cpp_size_radius();
    float cpp_size_height();
    float cpp_shown_height();
    float cpp_distance_between_edges(::Character *other, bool flat, int point);
    void cpp_ai_travel_offset(vector3 offset);
    void cpp_walk_to_point(vector3 p, int priority);
    void cpp_ai_add_goal9(vector3 *pos, int layer, int priority, bool a);
    void cpp_find_ground();
    void cpp_update_layer();
    bool cpp_find_overlap(vector3 *move, int unused, bool relative);
    float cpp_anim_speed_at_blend(float blend);
    float cpp_get_698();
    void cpp_get_forward_velocity(vector3 *out);
    float cpp_get_speed();
    void cpp_set_6ac(float v);
    void cpp_boss_anim_remap_in(int *anims);
    void cpp_boss_anim_remap_out(int *anims);
    void cpp_update_locomotion_anim();
    void cpp_set_locomotion_speed(float speed);
    float cpp_stopping_distance(vector3 *out_vel);
    float cpp_distance_to_reach_blend(float blend);
    float cpp_distance_to_reach_speed(float speed);
    bool cpp_clip_move_to_navmesh(vector3 *move);
    int cpp_ai_move_frame(int unused, vector3 *plane_normal);
    void cpp_move_frame();
    void cpp_find_foot_bones();
    void cpp_play_footstep(vector3 *at, bool left_foot);
    void cpp_update_footsteps();
    bool cpp_get_attack_range(float *out);
    int cpp_play_move(int m, float speed, bool keep, bool clear_actions, bool held);
    move_info *cpp_find_move(int category, int id);
    move_info *cpp_find_move_alt(int category, int id);
    float cpp_move_progress(int anim);
    bool cpp_move_playing(int anim, float *t);
    bool cpp_move_finished(int anim);
    move_info *cpp_get_current_move();
    int cpp_pick_talk_move();
    bool cpp_move_has_trigger(int trigger);
    float cpp_move_trigger_time_left(int trigger);
    void cpp_move_trigger_mark(int trigger);
    int cpp_move_trigger_fired(int trigger, bool latch);
    int cpp_get_move_effect();
    void cpp_set_ai_active(int on);
    void cpp_set_speed_scale(float speed, bool walk);
    ubyte cpp_get_move_fade_alpha();
    Character_cm_cpp *cpp_get_mount();
    Character_cm_cpp *cpp_get_rider();
    bool cpp_is_mount();
    bool cpp_is_rider();
    bool cpp_ai_suspended();
    int cpp_is_moving();
};
typedef Character_cm_cpp cm_cls;

// The two remap members call boss_ai's free function of the same name (`::boss_anim_remap_in`), which their windows
// rename too: these send it on.
static inline void cpp_boss_anim_remap_in(Character *c, int *anims) { boss_anim_remap_in(c, anims); }
static inline void cpp_boss_anim_remap_out(Character *c, int *anims) { boss_anim_remap_out(c, anims); }

// The free functions' C++ bodies.
bool cpp_character_probe_lobj_ground(unsigned int flags, int lobj_index, vector3 *pos, float *best_y, short *face,
                                     short *lobj_out, vector3 *hit_pos, bool use_face);
void cpp_character_update_render_flag(Character *c);
void cpp_character_start_move_fade(Character *c, int move);

// The exports (src/rust/pathfinding/src/char_motion.rs). A vector passed by value arrives as a pointer to a copy; the
// move handed around as an int (D303) stays an int.
enum { RS_CM_FUNCTIONS = 60, RS_CM_COUNT = 64 };
extern "C" {
extern unsigned long long rs_char_motion_counters[RS_CM_COUNT];
extern int rs_char_motion_fault;   // the planted faults of the acceptance runs, 0 in a game
bool rs_char_motion_is_in_view(Character *c, float radius_scale);
void rs_char_motion_place_at_party_start(Character *c, int slot);
void rs_char_motion_place_at_marker(Character *c, navpoint *marker);
bool rs_char_motion_has_line_of_sight_to_point(Character *c, vector3 *point);
bool rs_char_motion_has_line_of_sight_to(Character *c, Character *target);
void rs_char_motion_update_head_look(Character *c);
float rs_char_motion_size_radius(Character *c);
float rs_char_motion_size_height(Character *c);
float rs_char_motion_shown_height(Character *c);
float rs_char_motion_distance_between_edges(Character *c, Character *other, bool flat, int point);
void rs_char_motion_ai_travel_offset(Character *c, const vector3 *offset);
void rs_char_motion_walk_to_point(Character *c, const vector3 *p, int priority);
void rs_char_motion_ai_add_goal9(Character *c, vector3 *pos, int layer, int priority, bool a);
void rs_char_motion_find_ground(Character *c);
bool rs_char_motion_probe_lobj_ground(unsigned int flags, int lobj_index, vector3 *pos, float *best_y, short *face,
                                      short *lobj_out, vector3 *hit_pos, bool use_face);
void rs_char_motion_update_layer(Character *c);
bool rs_char_motion_find_overlap(Character *c, vector3 *move, int unused, bool relative);
float rs_char_motion_anim_speed_at_blend(Character *c, float blend);
float rs_char_motion_get_698(Character *c);
void rs_char_motion_get_forward_velocity(Character *c, vector3 *out);
float rs_char_motion_get_speed(Character *c);
void rs_char_motion_set_6ac(Character *c, float v);
void rs_char_motion_boss_anim_remap_in(Character *c, int *anims);
void rs_char_motion_boss_anim_remap_out(Character *c, int *anims);
void rs_char_motion_update_locomotion_anim(Character *c);
void rs_char_motion_set_locomotion_speed(Character *c, float speed);
float rs_char_motion_stopping_distance(Character *c, vector3 *out_vel);
float rs_char_motion_distance_to_reach_blend(Character *c, float blend);
float rs_char_motion_distance_to_reach_speed(Character *c, float speed);
bool rs_char_motion_clip_move_to_navmesh(Character *c, vector3 *move);
int rs_char_motion_ai_move_frame(Character *c, int unused, vector3 *plane_normal);
void rs_char_motion_update_render_flag(Character *c);
void rs_char_motion_move_frame(Character *c);
void rs_char_motion_find_foot_bones(Character *c);
void rs_char_motion_play_footstep(Character *c, vector3 *at, bool left_foot);
void rs_char_motion_update_footsteps(Character *c);
bool rs_char_motion_get_attack_range(Character *c, float *out);
void rs_char_motion_start_move_fade(Character *c, int move);
int rs_char_motion_play_move(Character *c, int m, float speed, bool keep, bool clear_actions, bool held);
move_info *rs_char_motion_find_move(Character *c, int category, int id);
move_info *rs_char_motion_find_move_alt(Character *c, int category, int id);
float rs_char_motion_move_progress(Character *c, int anim);
bool rs_char_motion_move_playing(Character *c, int anim, float *t);
bool rs_char_motion_move_finished(Character *c, int anim);
move_info *rs_char_motion_get_current_move(Character *c);
int rs_char_motion_pick_talk_move(Character *c);
bool rs_char_motion_move_has_trigger(Character *c, int trigger);
float rs_char_motion_move_trigger_time_left(Character *c, int trigger);
void rs_char_motion_move_trigger_mark(Character *c, int trigger);
int rs_char_motion_move_trigger_fired(Character *c, int trigger, bool latch);
int rs_char_motion_get_move_effect(Character *c);
void rs_char_motion_set_ai_active(Character *c, int on);
void rs_char_motion_set_speed_scale(Character *c, float speed, bool walk);
ubyte rs_char_motion_get_move_fade_alpha(Character *c);
Character *rs_char_motion_get_mount(Character *c);
Character *rs_char_motion_get_rider(Character *c);
bool rs_char_motion_is_mount(Character *c);
bool rs_char_motion_is_rider(Character *c);
bool rs_char_motion_ai_suspended(Character *c);
int rs_char_motion_is_moving(Character *c);
}

#endif
