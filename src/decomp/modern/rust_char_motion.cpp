// The Rust port, round 11 (docs/future/rust-port.md, src/rust/notes/char_motion.md, 2026-12-19): the glue of the module
// char_motion (the movement, ground, head, move and per-frame functions of game/living_entity.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_CHAR_MOTION. Not original code.
//
// --rust (RUST_CHAR_MOTION): each of the 60 public names forwards to the Rust export rs_char_motion_<name>
// (src/rust/pathfinding/src/char_motion.rs); the C++ bodies, renamed cpp_<name> in the unit
// (engine/rust/char_motion_rust.h), are linked but not called. Counters every 5 s and at exit.
//
// --rust-check (RUST_CHAR_MOTION_CHECK as well):
//   - 12 functions are trace-only (the C++ alone, counted): they change the world outside what a snapshot can hold.
//     place_at_party_start, place_at_marker, update_head_look, move_frame, ai_move_frame (they advance the animation's
//     clock and triggers, and update_regen_and_status can kill or cast); ai_travel_offset, walk_to_point,
//     ai_add_goal9, set_ai_active (AI goals and paths on the heap); play_footstep, update_footsteps, play_move
//     (sounds, effects). The functions they call are still compared, as outermost calls.
//   - 48 functions run both sides, the Rust first, over a snapshot of what they can write: the character's whole record
//     (2,088 bytes), its animation instance (the object, times, weights; the bone caches where a bone is asked for), the
//     out-parameters, move_fades, the rand state. The callees that write anything else are the boss remaps (the boss
//     module's own scratch arrays, filled again from the same input by the second side) and the navigation mesh
//     (pf_search_id and the marks made with it: not put back, because a second search must have a new id).
//   - The small functions called a million times a run are sampled: the first 2,000 outermost calls, then 1 in 64
//     (fn_hot).
#if defined(RUST_CHAR_MOTION) && !defined(RUST_CHAR_MOTION_RETIRED)   // --retire: the whole file is empty (round 15; src/rust/pathfinding/src/rewire/char_motion.rs)

#include "engine/rust/char_motion_rust.h"   // first: it makes Character derivable
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/combat/combat.h"
#include "engine/effects/fx.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/ai/pathfinding.h"
#include "engine/ai/boss_ai.h"
#include "engine/gamesound/gamesound.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/frametime.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/gr/gr.h"
#include "vsdk/snd/snd.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/conversation.h"
#include "experimental/experimental.h"
#define RG_SNAP_BYTES 65536
#include "engine/rust/rust_glue.h"

// The offsets char_motion.rs uses for records that layout.rs does not mirror.
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(offsetof(level_info_block, session_time) == 96 && offsetof(level_info_block, player_starts) == 104, "level_info");
static_assert(offsetof(camera, view_pos) == 648, "camera");
static_assert(offsetof(s3d_level, num_meshes) == 56 && offsetof(s3d_level, meshes) == 64, "s3d_level");
static_assert(sizeof(lobj) == 144 && offsetof(lobj, mesh) == 8 && offsetof(lobj, flags) == 16 && offsetof(lobj, layers) == 136, "lobj");
static_assert(offsetof(s3d_geometry, faces) == 56 && sizeof(s3d_face) == 20, "s3d_geometry");
static_assert(sizeof(s3d_vis_set) == 24 && offsetof(s3d_vis_set, count) == 8 && offsetof(s3d_vis_set, indices) == 16, "s3d_vis_set");
static_assert(sizeof(navpoint) == 48 && offsetof(navpoint, heading) == 16 && offsetof(navpoint, pos) == 20
              && offsetof(navpoint, layer) == 32, "navpoint");
static_assert(sizeof(lobj_ray) == 76 && offsetof(lobj_ray, _unk18) == 24 && offsetof(lobj_ray, face) == 44
              && offsetof(lobj_ray, min_radius) == 48, "lobj_ray");
static_assert(sizeof(lobj_hit) == 44 && offsetof(lobj_hit, t) == 4 && offsetof(lobj_hit, face) == 36
              && offsetof(lobj_hit, face_ptr) == 40, "lobj_hit");
static_assert(offsetof(character_instance, character) == 64 && offsetof(character_instance, _unkb4) == 204, "character_instance");
static_assert(sizeof(move_info::triggers[0]) == 8 && offsetof(move_info, triggers) == 36, "move_info::triggers");
static_assert(sizeof(loco_blend_set) == 20 && sizeof(move_fade) == 12 && sizeof(bool) == 1, "small records");
#pragma clang diagnostic pop

// X(function's log name, check mode (1) or trace-only (0), sampled): the order of the unit, as char_motion.rs's C_*.
#define CM_FUNCTIONS(X)                                                                                                  \
    X(IS_IN_VIEW, "is_in_view", 1, 1)                                                                                    \
    X(PLACE_AT_PARTY_START, "place_at_party_start", 0, 0)                                                                \
    X(PLACE_AT_MARKER, "place_at_marker", 0, 0)                                                                          \
    X(LOS_TO_POINT, "has_line_of_sight_to_point", 1, 0)                                                                  \
    X(LOS_TO, "has_line_of_sight_to", 1, 0)                                                                              \
    X(UPDATE_HEAD_LOOK, "update_head_look", 0, 0)                                                                        \
    X(SIZE_RADIUS, "size_radius", 1, 1)                                                                                  \
    X(SIZE_HEIGHT, "size_height", 1, 1)                                                                                  \
    X(SHOWN_HEIGHT, "shown_height", 1, 1)                                                                                \
    X(DISTANCE_BETWEEN_EDGES, "distance_between_edges", 1, 0)                                                            \
    X(AI_TRAVEL_OFFSET, "ai_travel_offset", 0, 0)                                                                        \
    X(WALK_TO_POINT, "walk_to_point", 0, 0)                                                                              \
    X(AI_ADD_GOAL9, "ai_add_goal9", 0, 0)                                                                                \
    X(FIND_GROUND, "find_ground", 1, 0)                                                                                  \
    X(PROBE_LOBJ_GROUND, "character_probe_lobj_ground", 1, 0)                                                            \
    X(UPDATE_LAYER, "update_layer", 1, 0)                                                                                \
    X(FIND_OVERLAP, "find_overlap", 1, 0)                                                                                \
    X(ANIM_SPEED_AT_BLEND, "anim_speed_at_blend", 1, 0)                                                                  \
    X(GET_698, "get_698", 1, 1)                                                                                          \
    X(GET_FORWARD_VELOCITY, "get_forward_velocity", 1, 0)                                                                \
    X(GET_SPEED, "get_speed", 1, 0)                                                                                      \
    X(SET_6AC, "set_6ac", 1, 1)                                                                                          \
    X(REMAP_IN, "boss_anim_remap_in", 1, 0)                                                                              \
    X(REMAP_OUT, "boss_anim_remap_out", 1, 1)                                                                            \
    X(UPDATE_LOCOMOTION_ANIM, "update_locomotion_anim", 1, 0)                                                            \
    X(SET_LOCOMOTION_SPEED, "set_locomotion_speed", 1, 0)                                                                \
    X(STOPPING_DISTANCE, "stopping_distance", 1, 0)                                                                      \
    X(DISTANCE_TO_REACH_BLEND, "distance_to_reach_blend", 1, 0)                                                          \
    X(DISTANCE_TO_REACH_SPEED, "distance_to_reach_speed", 1, 0)                                                          \
    X(CLIP_MOVE, "clip_move_to_navmesh", 1, 0)                                                                           \
    X(AI_MOVE_FRAME, "ai_move_frame", 0, 0)                                                                              \
    X(UPDATE_RENDER_FLAG, "character_update_render_flag", 1, 0)                                                          \
    X(MOVE_FRAME, "move_frame", 0, 0)                                                                                    \
    X(FIND_FOOT_BONES, "find_foot_bones", 1, 0)                                                                          \
    X(PLAY_FOOTSTEP, "play_footstep", 0, 0)                                                                              \
    X(UPDATE_FOOTSTEPS, "update_footsteps", 0, 0)                                                                        \
    X(GET_ATTACK_RANGE, "get_attack_range", 1, 0)                                                                        \
    X(START_MOVE_FADE, "character_start_move_fade", 1, 0)                                                                \
    X(PLAY_MOVE, "play_move", 0, 0)                                                                                      \
    X(FIND_MOVE, "find_move", 1, 0)                                                                                      \
    X(FIND_MOVE_ALT, "find_move_alt", 1, 0)                                                                              \
    X(MOVE_PROGRESS, "move_progress", 1, 0)                                                                              \
    X(MOVE_PLAYING, "move_playing", 1, 0)                                                                                \
    X(MOVE_FINISHED, "move_finished", 1, 0)                                                                              \
    X(GET_CURRENT_MOVE, "get_current_move", 1, 0)                                                                        \
    X(PICK_TALK_MOVE, "pick_talk_move", 1, 0)                                                                            \
    X(MOVE_HAS_TRIGGER, "move_has_trigger", 1, 0)                                                                        \
    X(MOVE_TRIGGER_TIME_LEFT, "move_trigger_time_left", 1, 0)                                                            \
    X(MOVE_TRIGGER_MARK, "move_trigger_mark", 1, 0)                                                                      \
    X(MOVE_TRIGGER_FIRED, "move_trigger_fired", 1, 0)                                                                    \
    X(GET_MOVE_EFFECT, "get_move_effect", 1, 0)                                                                          \
    X(SET_AI_ACTIVE, "set_ai_active", 0, 0)                                                                              \
    X(SET_SPEED_SCALE, "set_speed_scale", 1, 0)                                                                          \
    X(GET_MOVE_FADE_ALPHA, "get_move_fade_alpha", 1, 0)                                                                  \
    X(GET_MOUNT, "get_mount", 1, 1)                                                                                      \
    X(GET_RIDER, "get_rider", 1, 1)                                                                                      \
    X(IS_MOUNT, "is_mount", 1, 1)                                                                                        \
    X(IS_RIDER, "is_rider", 1, 1)                                                                                        \
    X(AI_SUSPENDED, "ai_suspended", 1, 1)                                                                                \
    X(IS_MOVING, "is_moving", 1, 0)

enum {
#define X(id, name, checked, hot) F_##id,
    CM_FUNCTIONS(X)
#undef X
    F_COUNT
};
static_assert(F_COUNT == RS_CM_FUNCTIONS, "rust_char_motion: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
#define X(id, name, checked, hot) name,
    CM_FUNCTIONS(X)
#undef X
};
static const unsigned char fn_checked[F_COUNT] = {
#define X(id, name, checked, hot) checked,
    CM_FUNCTIONS(X)
#undef X
};

#ifdef RUST_CHAR_MOTION_CHECK
static bool rust_side;   // the Rust half of a comparison runs: the console line of the blend is left to the C++ half
#endif

// ---- The shims (the Rust's calls out of the module) ------------------------------------------------------------------

extern "C" {
// the animation instance
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_motion_cb_bounding_sphere(character_instance *i, vector3 *centre, float *r) { i->get_bounding_sphere(centre, r); }
void char_motion_cb_start_anim(character_instance *i, int anim, float weight, bool held, float speed)
{
    i->start_anim(anim, weight, held, speed);
}
void char_motion_cb_process(character_instance *i, float dt) { i->process(dt, false, 0); }
float char_motion_cb_anim_time_left(character_instance *i, int anim) { return i->get_anim_time_left(anim); }
float char_motion_cb_anim_length(character_instance *i, int anim) { return i->get_anim_length(anim); }
void char_motion_cb_bone_world(character_instance *i, int bone, matrix *orient, vector3 *pos, matrix *out_m, vector3 *out)
{
    i->get_bone_world_transform(bone, orient, pos, out_m, out);
}
void char_motion_cb_clear_state_anims(character_instance *i) { i->clear_state_anims(); }
void char_motion_cb_clear_action_anims(character_instance *i) { i->clear_action_anims(); }
void char_motion_cb_set_state_weight(character_instance *i, int anim, float weight) { i->set_state_weight(anim, weight); }
float char_motion_cb_anim_root_speed(character_instance *i, int anim) { return i->get_anim_root_speed(anim); }
#endif
void char_motion_cb_root_velocity(character_instance *i, vector3 *out) { *out = i->get_root_velocity(); }
void char_motion_cb_sum_root_velocity(character_instance *i, vector3 *out) { *out = i->sum_root_velocity(); }
void char_motion_cb_motion_delta(character_instance *i, float dt, vector3 *out) { *out = i->get_motion_delta(dt); }
void char_motion_cb_turn_delta(character_instance *i, float dt, quaternion *out) { *out = i->take_turn_delta(dt); }
void char_motion_cb_root_offset(character_instance *i, float dt, vector3 *out) { *out = i->get_root_offset(dt); }
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_motion_cb_tag_pos(character_instance *i, vector3 *out, int *value, int tag) { i->get_tag_pos(out, value, tag); }
bool char_motion_cb_trigger_hit(character_instance *i, const char *name) { return i->anim_trigger_hit(name); }
int char_motion_cb_find_mesh_tag(ca_character *ch, const char *name) { return ch->find_mesh_tag(name); }
#endif
// vectors and matrices
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_motion_cb_unrotate(vector3 *v, const matrix *m) { v->unrotate(*m); }
int char_motion_cb_is_zero(const vector3 *v) { return v->is_zero(); }
void char_motion_cb_normalize(vector3 *v) { v->normalize(); }
void char_motion_cb_normalize_safe(vector3 *v) { v->normalize_safe(); }
float char_motion_cb_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
float char_motion_cb_atan2(float y, float x) { return atan2_fast(y, x); }
void char_motion_cb_set_from_angles(matrix *m, float p, float b, float h) { m->set_from_angles(p, b, h); }
void char_motion_cb_extract_angles(const matrix *m, float *p, float *b, float *h) { m->extract_angles(p, b, h); }
void char_motion_cb_set_from_axis_angle(matrix *m, const vector3 *axis, float angle) { m->set_from_axis_angle(*axis, angle); }
#endif
void char_motion_cb_mul(matrix *out, const matrix *a, const matrix *b) { *out = *a * *b; }
// the AI
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_motion_cb_formation_slot_position(ai_state *ai, vector3 *out, const vector3 *base, const vector3 *dir, int slot)
{
    ai->formation_slot_position(out, base, dir, slot);
}
#endif
void char_motion_cb_travel_to_xyz(ai_state *ai, const vector3 *p) { ai->travel_to_xyz(*p); }
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_motion_cb_travel_to_point(ai_state *ai, vector3 *p, int priority) { ai->travel_to_point(p, priority); }
#endif
void char_motion_cb_add_travel(ai_state *ai, vector3 *p, int layer, int priority, bool walk)
{
    ai->add_travel(p, layer, priority, walk);
}
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool char_motion_cb_is_traveling_sub0(ai_state *ai) { return ai->is_traveling_sub0(); }
bool char_motion_cb_is_traveling_sub1(ai_state *ai) { return ai->is_traveling_sub1(); }
void char_motion_cb_go_idle(ai_state *ai) { ai->go_idle(); }
void char_motion_cb_go_inactive(ai_state *ai) { ai->go_inactive(); }
bool char_motion_cb_is_mode(ai_state *ai, int mode, int sub) { return ai->is_mode(mode, sub); }
bool char_motion_cb_is_combat_e_or_sneak_attack(ai_state *ai) { return ai->is_combat_e_or_sneak_attack(); }
int char_motion_cb_get_combat_style(ai_state *ai) { return ai->get_combat_style(); }
#endif
int char_motion_cb_goal_find(ai_state *ai, int mask, int type, int f) { return ai->goal_find(mask, type, 0, 0, -1, 0, 0, f); }
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool char_motion_cb_conversation_is_idle() { return conversation_active.is_idle(); }
bool char_motion_cb_locally_controlled(Character *c) { return character_is_locally_controlled(c); }
#endif
// bosses
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float char_motion_cb_boss_radius(char_info *info) { return charinfo_boss_radius(info); }
float char_motion_cb_boss_height(char_info *info) { return charinfo_boss_height(info); }
void char_motion_cb_boss_remap_in(Character *c, int *anims) { boss_anim_remap_in(c, anims); }
void char_motion_cb_boss_remap_out(Character *c, int *anims) { boss_anim_remap_out(c, anims); }
bool char_motion_cb_boss_attack_range(Character *c, float *out) { return boss_get_attack_range(c, out); }
#endif
// the level and the navigation mesh
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float char_motion_cb_fog_far() { return char_fog_get_far(); }
bool char_motion_cb_cull_sphere(const vector3 *pos, float radius) { return gr_cull_sphere(pos, radius, 0); }
#endif
void char_motion_cb_raycast_draw_lists(lobj_ray *ray, lobj_hit *hit, int *index, bool *blocked)
{
    lobj_raycast_draw_lists(ray, hit, index, blocked, 0);
}
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_motion_cb_raycast_all(lobj_ray *ray, lobj_hit *hit) { lobj_raycast_all(ray, hit); }
void char_motion_cb_raycast(int index, lobj_ray *ray, lobj_hit *hit) { lobj_raycast(index, ray, hit, true); }
int char_motion_cb_lobj_get_layer(int index) { return lobj_get_layer(index); }
#endif
// update_layer's error (living_entity.cpp, "line 3850" of the original): the endless DebugError loop.
void char_motion_cb_layer_error(int lobj_index)
{
    char text[256];

    sprintf(text, "Invalid layer for mesh %s.  It is probably not in a $layer selection set.\n"
                  "This problem should be fixed immediately.  Problem could also be a hole in "
                  "the world.", lobjs[lobj_index].name);
    VSDK_ERROR("D:\\projects\\Summoner\\pccode\\Engine\\Objects\\living_entity.cpp", 3850, text);
}
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int char_motion_cb_face_surface(int index, int face) { return lobj_face_get_surface(index, face); }
bool char_motion_cb_pf_navigable(const vector3 *p, int size, int layer) { return pf_point_is_navigable(p, size, layer); }
bool char_motion_cb_pf_slide(const vector3 *from, const vector3 *to, vector3 *out, int size, int layer)
{
    return pf_slide_move(from, to, out, size, layer);
}
bool char_motion_cb_pf_nearest(vector3 *p, int size, int layer) { return pf_find_nearest_navigable_point(p, size, layer); }
#endif
int char_motion_cb_pf_trace(const vector3 *p, int layer, const vector3 *dest) { return pf_trace_edge_crossings(p, layer, *dest); }
// objects, effects, sounds
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *char_motion_cb_living_from_handle(int handle) { return living_from_handle(handle); }
obj *char_motion_cb_obj_from_handle(int handle) { return obj_from_handle(handle); }
float char_motion_cb_effect_time_left(obj *fx) { return ((effect_object *)fx)->instance->get_time_left(); }
#endif
void char_motion_cb_fx_remove_missiles_from(int anim) { fx_remove_missiles_from(anim); }
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int char_motion_cb_fx_add(const char *effect, const vector3 *pos, const matrix *orient)
{
    return fx_add_effect(effect, pos, orient, 1);
}
#endif
int char_motion_cb_fx_attach(const char *effect, int handle) { return fx_attach_to_character(effect, handle, -1, -1, 0, 0); }
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool char_motion_cb_fx_is_finished(int fx) { return fx_is_finished(fx, 0); }
bool char_motion_cb_snd_is_playing(int sig) { return snd_is_playing(sig); }
void char_motion_cb_snd_stop_fade(int sig, int ms) { snd_stop_fade(sig, ms); }
int char_motion_cb_sound_play_3d_at(int sound, const vector3 *pos) { return sound_play_3d_at(sound, pos); }
#endif
void char_motion_cb_snd_get_frequency(int sig, unsigned int *out) { snd_get_frequency(sig, out); }
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_motion_cb_snd_set_frequency(int sig, int freq) { snd_set_frequency(sig, freq); }
int char_motion_cb_rand() { return rand(); }
float char_motion_cb_frand_range(float lo, float hi) { return frand_range(lo, hi); }
#endif
// the character functions of the other lanes, and the rest
#ifndef RUST_CHAR_MOTION_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool char_motion_cb_is_badly_hurt(Character *c) { return c->is_badly_hurt(); }
bool char_motion_cb_has_status(Character *c, int status) { return c->has_status(status); }
int char_motion_cb_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
void char_motion_cb_update_regen_and_status(Character *c) { c->update_regen_and_status(); }
void char_motion_cb_process_anim(Character *c, float dt) { c->process_anim(dt); }
move_info *char_motion_cb_find_move(char_info *info, int category, int id) { return charinfo_find_move(info, category, id, 1); }
move_info *char_motion_cb_find_move_alt(char_info *info, int category, int id)
{
    return charinfo_find_move_alt(info, category, id, 1);
}
bool char_motion_cb_weapon_is_ranged(weapon_info *w) { return weapon_is_ranged(w); }
#endif
int char_motion_cb_ini_boss_height() { return exp_ini_int("Fixes", "BossHeight", 0); }
void char_motion_cb_print_blend(const char *name, float blend)
{
#ifdef RUST_CHAR_MOTION_CHECK
    if (rust_side)
        return;
#endif
    printf("%s %f\n", name, blend);
}
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "char_motion", F_COUNT, fn_names, rs_char_motion_counters, fn_checked);

#ifdef RUST_CHAR_MOTION_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", NULL); }

void rust_char_motion_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        exp_log("rust char_motion: %s", check_build
                    ? "check mode (--rust-check): 48 functions run the Rust and the C++ (the C++ result is used), 12 the C++ alone"
                    : "--rust: the 60 movement functions of living_entity.cpp run in Rust");
        rs_char_motion_fault = exp_ini_int("Debug", "RustCharMotionFault", 0);
        if (rs_char_motion_fault)
            exp_log("rust char_motion: PLANTED FAULT %d ([Debug] RustCharMotionFault): a test run, not a game", rs_char_motion_fault);
        break;
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", NULL);
        break;
    }
}
void rust_char_motion_level_loaded() {}

#ifndef RUST_CHAR_MOTION_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

#define BOTH(id, rs, cpp) return rs
#define WORLD(id, rs, cpp) return rs

#else

// ---- --rust-check -------------------------------------------------------------------------------------------------------

static const unsigned char fn_hot[F_COUNT] = {
#define X(id, name, checked, hot) hot,
    CM_FUNCTIONS(X)
#undef X
};
static unsigned long long seen[F_COUNT];
static rg_snapshot snap;

unsigned long long rust_char_motion_differences() { return rg_total_diffs(&M); }   // for the difftest

// True when this call runs the C++ alone: not a sampled call, or nested in a comparison of this module.
static inline bool cpp_only(int f)
{
    if (fn_hot[f] && M.depth == 0) {
        unsigned long long s = ++seen[f];
        if (s > 2000 && s % 64) {
            M.cpp[f]++;
            return true;
        }
    }
    return rg_nested(&M, f);
}

// What a call can write. `bones`: the bone matrices too.
static void snap_instance(character_instance *i, bool bones)
{
    if (!i)
        return;
    rg_snap_add(&snap, "instance", i, sizeof *i);
    rg_snap_add(&snap, "times", i->times, CI_MAX_ANIMS * sizeof(int));
    rg_snap_add(&snap, "weights", i->weights, CI_MAX_ANIMS * sizeof(float));
    if (bones && i->character && i->character->mesh && i->character->mesh->skin) {
        size_t n = (size_t)i->character->mesh->skin->num_bones;
        rg_snap_add(&snap, "bone_cache", i->bone_cache, n * sizeof(ci_bone_matrix));
        rg_snap_add(&snap, "skin_matrices", i->skin_matrices, n * sizeof(matrix43));
    }
}
static void snap_char(Character *c) { rg_snap_add(&snap, "character", (void *)c, sizeof *c); }
template <class T> static void snap_out(const char *name, T *p) { rg_snap_add(&snap, name, (void *)p, sizeof *p); }

static inline void ck(rg_check *k, float r, float c) { rg_ck_f(k, "result", r, c); }
static inline void ck(rg_check *k, bool r, bool c) { rg_ck_i(k, "result", r, c); }
static inline void ck(rg_check *k, int r, int c) { rg_ck_i(k, "result", r, c); }
static inline void ck(rg_check *k, ubyte r, ubyte c) { rg_ck_i(k, "result", r, c); }
template <class T> static inline void ck(rg_check *k, T *r, T *c) { rg_ck_p(k, "result", r, c); }

// One comparison, the Rust first; `ranges` adds what the call can write.
template <class Ranges, class Rs, class Cpp>
static auto compare(int f, Ranges ranges, Rs rs_side, Cpp cpp_side) -> decltype(cpp_side())
{
    if (cpp_only(f))
        return cpp_side();
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    ranges();
    rg_snap_save(&snap);
    rust_side = true;
    auto r = rs_side();
    rust_side = false;
    rg_snap_mid(&snap);
    M.cpp[f]++;
    auto v = cpp_side();
    ck(&k, r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

#define BOTH(id, rs, cpp)                                                                                                \
    return compare(F_##id, [&] { RANGES }, [&] { return rs; }, [&] { return cpp; })
// For a function that returns nothing: the sides return 0.
#define BOTH_V(id, rs, cpp) compare(F_##id, [&] { RANGES }, [&] { rs; return 0; }, [&] { cpp; return 0; })
#define WORLD(id, rs, cpp) RG_TRACE_ONLY(&M, F_##id, cpp)

#endif // RUST_CHAR_MOTION_CHECK

#ifndef RUST_CHAR_MOTION_CHECK
#define BOTH_V(id, rs, cpp) rs
#endif

#define CPP RG_CPP_REF(Character_cm_cpp, this)

// ---- The public names (RANGES: what a compared call can write) --------------------------------------------------------

// Nothing but the record itself.
#define RANGES snap_char(this);
bool Character::is_in_view(float s) { BOTH(IS_IN_VIEW, rs_char_motion_is_in_view(this, s), CPP->cpp_is_in_view(s)); }
bool Character::has_line_of_sight_to_point(vector3 *p)
{
    BOTH(LOS_TO_POINT, rs_char_motion_has_line_of_sight_to_point(this, p), CPP->cpp_has_line_of_sight_to_point(p));
}
bool Character::has_line_of_sight_to(Character *t)
{
    BOTH(LOS_TO, rs_char_motion_has_line_of_sight_to(this, t), CPP->cpp_has_line_of_sight_to(t));
}
float Character::size_radius() { BOTH(SIZE_RADIUS, rs_char_motion_size_radius(this), CPP->cpp_size_radius()); }
float Character::size_height() { BOTH(SIZE_HEIGHT, rs_char_motion_size_height(this), CPP->cpp_size_height()); }
float Character::shown_height() { BOTH(SHOWN_HEIGHT, rs_char_motion_shown_height(this), CPP->cpp_shown_height()); }
void Character::find_ground() { BOTH_V(FIND_GROUND, rs_char_motion_find_ground(this), CPP->cpp_find_ground()); }
void Character::update_layer() { BOTH_V(UPDATE_LAYER, rs_char_motion_update_layer(this), CPP->cpp_update_layer()); }
float Character::get_698() { BOTH(GET_698, rs_char_motion_get_698(this), CPP->cpp_get_698()); }
float Character::get_speed() { BOTH(GET_SPEED, rs_char_motion_get_speed(this), CPP->cpp_get_speed()); }
void Character::set_6ac(float v) { BOTH_V(SET_6AC, rs_char_motion_set_6ac(this, v), CPP->cpp_set_6ac(v)); }
void Character::set_locomotion_speed(float speed)
{
    BOTH_V(SET_LOCOMOTION_SPEED, rs_char_motion_set_locomotion_speed(this, speed), CPP->cpp_set_locomotion_speed(speed));
}
float Character::distance_to_reach_speed(float speed)
{
    BOTH(DISTANCE_TO_REACH_SPEED, rs_char_motion_distance_to_reach_speed(this, speed), CPP->cpp_distance_to_reach_speed(speed));
}
void Character::find_foot_bones() { BOTH_V(FIND_FOOT_BONES, rs_char_motion_find_foot_bones(this), CPP->cpp_find_foot_bones()); }
move_info *Character::find_move(int category, int id)
{
    BOTH(FIND_MOVE, rs_char_motion_find_move(this, category, id), CPP->cpp_find_move(category, id));
}
move_info *Character::find_move_alt(int category, int id)
{
    BOTH(FIND_MOVE_ALT, rs_char_motion_find_move_alt(this, category, id), CPP->cpp_find_move_alt(category, id));
}
float Character::move_progress(int anim) { BOTH(MOVE_PROGRESS, rs_char_motion_move_progress(this, anim), CPP->cpp_move_progress(anim)); }
bool Character::move_finished(int anim) { BOTH(MOVE_FINISHED, rs_char_motion_move_finished(this, anim), CPP->cpp_move_finished(anim)); }
move_info *Character::get_current_move() { BOTH(GET_CURRENT_MOVE, rs_char_motion_get_current_move(this), CPP->cpp_get_current_move()); }
bool Character::move_has_trigger(int t) { BOTH(MOVE_HAS_TRIGGER, rs_char_motion_move_has_trigger(this, t), CPP->cpp_move_has_trigger(t)); }
float Character::move_trigger_time_left(int t)
{
    BOTH(MOVE_TRIGGER_TIME_LEFT, rs_char_motion_move_trigger_time_left(this, t), CPP->cpp_move_trigger_time_left(t));
}
void Character::move_trigger_mark(int t) { BOTH_V(MOVE_TRIGGER_MARK, rs_char_motion_move_trigger_mark(this, t), CPP->cpp_move_trigger_mark(t)); }
int Character::move_trigger_fired(int t, bool latch)
{
    BOTH(MOVE_TRIGGER_FIRED, rs_char_motion_move_trigger_fired(this, t, latch), CPP->cpp_move_trigger_fired(t, latch));
}
int Character::get_move_effect() { BOTH(GET_MOVE_EFFECT, rs_char_motion_get_move_effect(this), CPP->cpp_get_move_effect()); }
void Character::set_speed_scale(float speed, bool walk)
{
    BOTH_V(SET_SPEED_SCALE, rs_char_motion_set_speed_scale(this, speed, walk), CPP->cpp_set_speed_scale(speed, walk));
}
Character *Character::get_mount() { BOTH(GET_MOUNT, rs_char_motion_get_mount(this), (Character *)CPP->cpp_get_mount()); }
Character *Character::get_rider() { BOTH(GET_RIDER, rs_char_motion_get_rider(this), (Character *)CPP->cpp_get_rider()); }
bool Character::is_mount() { BOTH(IS_MOUNT, rs_char_motion_is_mount(this), CPP->cpp_is_mount()); }
bool Character::is_rider() { BOTH(IS_RIDER, rs_char_motion_is_rider(this), CPP->cpp_is_rider()); }
bool Character::ai_suspended() { BOTH(AI_SUSPENDED, rs_char_motion_ai_suspended(this), CPP->cpp_ai_suspended()); }
int Character::is_moving() { BOTH(IS_MOVING, rs_char_motion_is_moving(this), CPP->cpp_is_moving()); }
#undef RANGES

// The record and an out-parameter.
#define RANGES snap_char(this); snap_out("out", out);
void Character::get_forward_velocity(vector3 *out)
{
    BOTH_V(GET_FORWARD_VELOCITY, rs_char_motion_get_forward_velocity(this, out), CPP->cpp_get_forward_velocity(out));
}
float Character::stopping_distance(vector3 *out)
{
    BOTH(STOPPING_DISTANCE, rs_char_motion_stopping_distance(this, out), CPP->cpp_stopping_distance(out));
}
bool Character::get_attack_range(float *out) { BOTH(GET_ATTACK_RANGE, rs_char_motion_get_attack_range(this, out), CPP->cpp_get_attack_range(out)); }
bool Character::move_playing(int anim, float *out) { BOTH(MOVE_PLAYING, rs_char_motion_move_playing(this, anim, out), CPP->cpp_move_playing(anim, out)); }
bool Character::find_overlap(vector3 *out, int unused, bool relative)
{
    BOTH(FIND_OVERLAP, rs_char_motion_find_overlap(this, out, unused, relative), CPP->cpp_find_overlap(out, unused, relative));
}
#undef RANGES
#define RANGES snap_char(this); rg_snap_add(&snap, "anims", anims, sizeof(loco_blend_set));
void Character::boss_anim_remap_in(int *anims)
{
    BOTH_V(REMAP_IN, rs_char_motion_boss_anim_remap_in(this, anims), CPP->cpp_boss_anim_remap_in(anims));
}
void Character::boss_anim_remap_out(int *anims)
{
    BOTH_V(REMAP_OUT, rs_char_motion_boss_anim_remap_out(this, anims), CPP->cpp_boss_anim_remap_out(anims));
}
#undef RANGES

// The record and the animation state.
#define RANGES snap_char(this); snap_instance(instance, false);
float Character::anim_speed_at_blend(float blend)
{
    BOTH(ANIM_SPEED_AT_BLEND, rs_char_motion_anim_speed_at_blend(this, blend), CPP->cpp_anim_speed_at_blend(blend));
}
void Character::update_locomotion_anim()
{
    BOTH_V(UPDATE_LOCOMOTION_ANIM, rs_char_motion_update_locomotion_anim(this), CPP->cpp_update_locomotion_anim());
}
float Character::distance_to_reach_blend(float blend)
{
    BOTH(DISTANCE_TO_REACH_BLEND, rs_char_motion_distance_to_reach_blend(this, blend), CPP->cpp_distance_to_reach_blend(blend));
}
#undef RANGES

// A bone is asked for.
#define RANGES snap_char(this); if (other) snap_char(other); if (other && point != -1) snap_instance(other->instance, true);
float Character::distance_between_edges(Character *other, bool flat, int point)
{
    BOTH(DISTANCE_BETWEEN_EDGES, rs_char_motion_distance_between_edges(this, other, flat, point),
         CPP->cpp_distance_between_edges(other, flat, point));
}
#undef RANGES
#define RANGES snap_char(this); snap_out("move", move); if (info->flags & 4) snap_instance(instance, true);
bool Character::clip_move_to_navmesh(vector3 *move)
{
    BOTH(CLIP_MOVE, rs_char_motion_clip_move_to_navmesh(this, move), CPP->cpp_clip_move_to_navmesh(move));
}
#undef RANGES

// Other data.
#define RANGES snap_char(this); RG_SNAP_VAR(&snap, move_fades);
ubyte Character::get_move_fade_alpha() { BOTH(GET_MOVE_FADE_ALPHA, rs_char_motion_get_move_fade_alpha(this), CPP->cpp_get_move_fade_alpha()); }
#undef RANGES
#define RANGES snap_char(c); RG_SNAP_VAR(&snap, move_fades);
void character_start_move_fade(Character *c, int move)
{
    BOTH_V(START_MOVE_FADE, rs_char_motion_start_move_fade(c, move), cpp_character_start_move_fade(c, move));
}
#undef RANGES
#define RANGES snap_char(this); rg_snap_rand(&snap);
int Character::pick_talk_move() { BOTH(PICK_TALK_MOVE, rs_char_motion_pick_talk_move(this), CPP->cpp_pick_talk_move()); }
#undef RANGES
#define RANGES snap_char(c);
void character_update_render_flag(Character *c)
{
    BOTH_V(UPDATE_RENDER_FLAG, rs_char_motion_update_render_flag(c), cpp_character_update_render_flag(c));
}
#undef RANGES
#define RANGES snap_out("best_y", best_y); snap_out("face", face); snap_out("lobj", lobj_out); snap_out("hit_pos", hit_pos);
bool character_probe_lobj_ground(unsigned int flags, int lobj_index, vector3 *pos, float *best_y, short *face,
                                 short *lobj_out, vector3 *hit_pos, bool use_face)
{
    BOTH(PROBE_LOBJ_GROUND, rs_char_motion_probe_lobj_ground(flags, lobj_index, pos, best_y, face, lobj_out, hit_pos, use_face),
         cpp_character_probe_lobj_ground(flags, lobj_index, pos, best_y, face, lobj_out, hit_pos, use_face));
}
#undef RANGES

// The world changes: trace-only in the check build.
void Character::place_at_party_start(int slot)
{
    WORLD(PLACE_AT_PARTY_START, rs_char_motion_place_at_party_start(this, slot), CPP->cpp_place_at_party_start(slot));
}
void Character::place_at_marker(navpoint *m) { WORLD(PLACE_AT_MARKER, rs_char_motion_place_at_marker(this, m), CPP->cpp_place_at_marker(m)); }
void Character::update_head_look() { WORLD(UPDATE_HEAD_LOOK, rs_char_motion_update_head_look(this), CPP->cpp_update_head_look()); }
void Character::ai_travel_offset(vector3 offset)
{
    WORLD(AI_TRAVEL_OFFSET, rs_char_motion_ai_travel_offset(this, &offset), CPP->cpp_ai_travel_offset(offset));
}
void Character::walk_to_point(vector3 p, int priority)
{
    WORLD(WALK_TO_POINT, rs_char_motion_walk_to_point(this, &p, priority), CPP->cpp_walk_to_point(p, priority));
}
void Character::ai_add_goal9(vector3 *p, int l, int priority, bool a)
{
    WORLD(AI_ADD_GOAL9, rs_char_motion_ai_add_goal9(this, p, l, priority, a), CPP->cpp_ai_add_goal9(p, l, priority, a));
}
int Character::ai_move_frame(int unused, vector3 *n)
{
    WORLD(AI_MOVE_FRAME, rs_char_motion_ai_move_frame(this, unused, n), CPP->cpp_ai_move_frame(unused, n));
}
void Character::move_frame() { WORLD(MOVE_FRAME, rs_char_motion_move_frame(this), CPP->cpp_move_frame()); }
void Character::play_footstep(vector3 *at, bool left)
{
    WORLD(PLAY_FOOTSTEP, rs_char_motion_play_footstep(this, at, left), CPP->cpp_play_footstep(at, left));
}
void Character::update_footsteps() { WORLD(UPDATE_FOOTSTEPS, rs_char_motion_update_footsteps(this), CPP->cpp_update_footsteps()); }
int Character::play_move(int m, float speed, bool keep, bool clear_actions, bool held)
{
    WORLD(PLAY_MOVE, rs_char_motion_play_move(this, m, speed, keep, clear_actions, held),
          CPP->cpp_play_move(m, speed, keep, clear_actions, held));
}
void Character::set_ai_active(int on) { WORLD(SET_AI_ACTIVE, rs_char_motion_set_ai_active(this, on), CPP->cpp_set_ai_active(on)); }

#endif // RUST_CHAR_MOTION
