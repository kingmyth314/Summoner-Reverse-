// The Rust port, round 2 (docs/future/rust-port.md, src/rust/notes/gametarget.md, 2026-12-13): the glue of the module
// gametarget (game/gametarget.cpp, the world mouse) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_GAMETARGET. Not original code.
//
// --rust (RUST_GAMETARGET): each of the unit's 23 public names forwards to the Rust export rs_<name>
// (src/rust/pathfinding/src/gametarget.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not called.
// The Rust's call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_GAMETARGET_CHECK as well):
//   - the 10 trace-only functions run the C++ only: they order attacks, play sounds, open screens, move the party,
//     unlock doors, give items, start conversations, show messages (party_order_attack, object_open_pickup,
//     world_mouse_frame, world_pick_under_mouse, world_click_move, object_try_unlock_or_open, container_examine,
//     player_talk_to, chain_attack_select, object_use_container). world_mouse_frame also keeps three function-local
//     statics the Rust cannot share (its own copies in Rust): only one side may ever run it. Their test is the
//     frame-by-frame state trace of the --rust build against the plain build.
//   - the 13 compared functions run both sides (the shared device of engine/rust/rust_glue.h: Rust first, the state
//     the function can write saved and written back, the C++ second, its result kept, both compared). Only the
//     outermost call of this module compares; nested ones run the C++ body (counted as C++ calls).
//   What the compared functions write, through every callee (read 2026-12-13): the unit's globals; the hover tints
//   (hover_tint_set_object / _character) and ui_using_equipped_item (ui_apply_pulse_rgb clears it); the decal pool
//   (place_ground_decal -> decal_place: decal_nodes, decal_records, decal_free / _active / _age; the record's timer
//   reads the frame ticker, so both sides store the same value); the two .bss words of the lobj ray tests
//   (lobj_last_hit_face / _index); the pathfinding geometry unit's globals (pf_point_is_navigable, as
//   modern/rust_ghost_rider.cpp lists them); hud_target_mode; the out-parameters. They draw no random number. Calls
//   that only read: is_enemy, has_status, get_team, get_name, size_radius, shown_height (a lazy ini static, the same
//   value both times), ai_state::is_mode / can_backstab_target, conversation is_idle / has_speaker,
//   level_shopkeeper_find, obj_from_handle, player_from_handle, the GameTimer tests, ix_point_linesegment, distance,
//   gr_get_eye / gr_get_view_fov, the pick overrides, lobj_face_get_surface, has_line_of_sight_to_point (a ray),
//   interface_mouse_over_panel, door_in_use_range, lobj_is_door, fog_get_far_current, lobj_from_index, pick_layer.
//   No compared function calls into the other round-2 modules (ai_think, phoenix, party_inventory, localize): the
//   localized texts are read only by trace-only functions.
#ifdef RUST_GAMETARGET
#ifndef RUST_GAMETARGET_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/gametarget.rs, the public names tools/retire-aliases/gametarget.txt

#include <math.h>
#include <stdio.h>
#include <string.h>
#include "engine/rust/gametarget_rust.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/key.h"
#include "vsdk/os/mouse.h"
#include "vsdk/gr/gr.h"
#include "vsdk/localize/localize.h"
#include "engine/ai/pathfinding.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/unnamed_decals_0x4bbe80.h"
#include "engine/rendering/unnamed_render_scene_0x481680.h"
#include "levelscripts/conversation.h"
#include "levelscripts/savegame.h"
#include "summoner/summoner.h"
#include "summoner/gametarget.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_buysell.h"
#include "summoner/interface/new_inventory.h"
#include "summoner/interface/new_skill.h"
#include "summoner/interface/new_spell.h"
#include "experimental/experimental.h"
#include "engine/rust/rust_glue.h"

enum {
    F_SET_SKILL_FILTER, F_CLEAR_FILTER, F_PARTY_ORDER_ATTACK, F_CAN_TALK_TO, F_TINT_GOLD, F_TINT_OBJECT, F_OPEN_PICKUP,
    F_PICK_LOBJ, F_PICK_RESET, F_DEBUG_HOOK, F_MOUSE_FRAME, F_TINT_CHARACTER, F_UNDER_MOUSE, F_HOVER_TARGET,
    F_GROUND_POINT, F_CLICK_MOVE, F_UNLOCK_OR_OPEN, F_EXAMINE, F_TALK_TO, F_PICK_TEST, F_CHAIN_SELECT, F_USE_CONTAINER,
    F_TIMED_HIGHLIGHT, F_COUNT
};
static_assert(F_COUNT == RS_GAMETARGET_COUNT, "rust_gametarget: function count");

// ---- The shims the Rust calls (extern "C" rs_cb_gt_*) ------------------------------------------------------------------

extern "C" {
#ifndef RUST_GAMETARGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_gt_is_enemy(Character *c, Character *t) { return c->is_enemy(t); }
Character *rs_cb_gt_living_from_handle(int h) { return living_from_handle(h); }
obj *rs_cb_gt_obj_from_handle(int h) { return obj_from_handle(h); }
Player *rs_cb_gt_player_from_handle(int h) { return player_from_handle(h); }
bool rs_cb_gt_player_is_leader(Player *p) { return p->is_leader() == true; }
int rs_cb_gt_ai_add_attack(Character *c, Character *t, int prio) { return c->ai.add_attack(t, prio); }
void rs_cb_gt_combat_mode_set(bool on) { combat_mode_set(on); }
int rs_cb_gt_game_play_sound(int h, float vol, float pan, int unused, int group) { return game_play_sound(h, vol, pan, unused, group); }
int rs_cb_gt_sound_play_2d(int s, float vol) { return sound_play_2d(s, vol); }
bool rs_cb_gt_conversation_is_idle() { return conversation_active.is_idle(); }
bool rs_cb_gt_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }
float rs_cb_gt_size_radius(Character *c) { return c->size_radius(); }
float rs_cb_gt_shown_height(Character *c) { return c->shown_height(); }
bool rs_cb_gt_has_speaker(const char *name) { return conversation_db.has_speaker(name); }
void *rs_cb_gt_level_shopkeeper_find(const char *name) { return level_shopkeeper_find(name); }
bool rs_cb_gt_timer_valid(GameTimer *t) { return t->valid(); }
bool rs_cb_gt_timer_elapsed(GameTimer *t) { return t->elapsed(); }
void rs_cb_gt_timer_set_timeout(GameTimer *t, int ms) { t->SetTimeout(ms); }
void rs_cb_gt_ui_apply_pulse_rgb(float *r, float *g, float *b, float off) { ui_apply_pulse_rgb(r, g, b, off); }
void rs_cb_gt_hover_tint_set_object(obj *o, float r, float g, float b) { hover_tint_set_object(o, r, g, b); }
void rs_cb_gt_hover_tint_set_character(lobj *l, float r, float g, float b) { hover_tint_set_character(l, r, g, b); }
#endif
bool rs_cb_gt_mp_is_client() { return MP_IS_CLIENT(); }
bool rs_cb_gt_mp_is_host() { return MP_IS_HOST(); }
#ifndef RUST_GAMETARGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_gt_ai_service_request(ai_service_req *req) { ai_service_request(req); }
#endif
void rs_cb_gt_mp_send_container_open(int id, int handle) { mp_send_container_open(id, handle); }
#ifndef RUST_GAMETARGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_gt_interface_set_screen(int id, void *arg) { interface_set_screen(id, arg); }
float rs_cb_gt_fog_get_far_current() { return fog_get_far_current(); }
int rs_cb_gt_lobj_raycast_draw_lists(lobj_ray *ray, lobj_hit *hit, int *index, bool *blocked, bool attach_only)
{
    return lobj_raycast_draw_lists(ray, hit, index, blocked, attach_only);
}
#endif
lobj *rs_cb_gt_lobjs() { return lobjs; }
#ifndef RUST_GAMETARGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
lobj *rs_cb_gt_lobj_from_index(int i) { return lobj_from_index(i); }
bool rs_cb_gt_ai_is_traveling_sub1(Character *c) { return c->ai.is_traveling_sub1(); }
void rs_cb_gt_ai_go_idle(Character *c) { c->ai.go_idle(); }
void rs_cb_gt_gr_get_clip(int *x, int *y, int *w, int *h) { gr_get_clip(x, y, w, h); }
void rs_cb_gt_gr_screen_to_world_ray(ix_ray *out, float sx, float sy) { gr_screen_to_world_ray(out, sx, sy); }
bool rs_cb_gt_interface_mouse_over_panel() { return interface_mouse_over_panel(); }
bool rs_cb_gt_is_living(obj *o) { return o->is_living(); }
bool rs_cb_gt_is_dead_type(obj *o) { return o->is_dead_type(); }
bool rs_cb_gt_is_mount(Character *c) { return c->is_mount(); }
bool rs_cb_gt_door_in_use_range(Character *c, lobj *l) { return door_in_use_range(c, l); }
void rs_cb_gt_party_teleport_to(vector3 *pos, int layer) { party_teleport_to(pos, layer); }
int rs_cb_gt_lobj_pick_layer(lobj *l, const vector3 *pos, int r) { return l->pick_layer(pos, r); }
void rs_cb_gt_ui_input_lock() { ui_input_lock(); }
void rs_cb_gt_world_use_item_at_point(party_inventory_entry *e, vector3 *pos, int layer) { world_use_item_at_point(e, pos, layer); }
void rs_cb_gt_world_use_item_on_object(party_inventory_entry *e, Character *t) { world_use_item_on_object(e, t); }
void rs_cb_gt_world_use_equipped_item_on_object(int slot, Character *t) { world_use_equipped_item_on_object(slot, t); }
void rs_cb_gt_character_cast_at_point(int spell, vector3 *pos, int layer, int prio, Character *c)
{
    character_cast_at_point(spell, pos, layer, prio, c);
}
void rs_cb_gt_character_use_skill_on(int spell, Character *t, int prio, Character *u) { character_use_skill_on(spell, t, prio, u); }
bool rs_cb_gt_character_use_skill(int skill, void *t, Character *u) { return character_use_skill(skill, t, u); }
void rs_cb_gt_party_select_member(Player *p) { party_select_member(p); }
#endif
void rs_cb_gt_mp_broadcast_container_gold(int id, int handle) { mp_broadcast_container_gold(id, handle); }
#ifndef RUST_GAMETARGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_gt_hud_show_message(const char *text) { hud_show_message(text); }
void rs_cb_gt_hud_show_chain_message(const char *text) { hud_show_chain_message(text); }
void rs_cb_gt_item_obj_pickup(item_obj *it, int flag) { item_obj_pickup(it, flag); }
void rs_cb_gt_feedback_play(int species, int event, const vector3 *pos) { feedback_play(species, event, pos); }
#endif
void rs_cb_gt_mp_send_it_rqst(Player *p) { mp_send_it_rqst(p); }
#ifndef RUST_GAMETARGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_gt_shop_set_shopkeeper_from_char(void *c) { shop_set_shopkeeper_from_char(c); }
bool rs_cb_gt_ix_ray_plane(ix_ray *ray, plane *pl, vector3 *out) { return ix_ray_plane(ray, pl, out); }
void rs_cb_gt_vector3_normalize(vector3 *v) { v->normalize(); }
void rs_cb_gt_vector3_normalize_safe(vector3 *v) { v->normalize_safe(); }
int rs_cb_gt_mouse_time_since_press(int button) { return mouse_time_since_press(button); }
#endif
void rs_cb_gt_ai_travel_offset(Character *c, const vector3 *offset) { c->ai_travel_offset(*offset); }
#ifndef RUST_GAMETARGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_gt_gr_get_eye(vector3 *pos, matrix *orient) { gr_get_eye(pos, orient); }
void rs_cb_gt_gr_get_view_fov(float *h, float *v) { gr_get_view_fov(h, v); }
#endif
double rs_cb_gt_tan(double x) { return tan(x); }
// The unit's (float)acos(toward.x) is compiled by clang as acosf (Observed in the object, 2026-12-13).
float rs_cb_gt_acosf(float x) { return acosf(x); }
#ifndef RUST_GAMETARGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_gt_pf_point_is_navigable(const vector3 *pos, int size, int layer) { return pf_point_is_navigable(pos, size, layer); }
bool rs_cb_gt_pf_find_nearest_navigable_point(vector3 *pos, int size, int layer) { return pf_find_nearest_navigable_point(pos, size, layer); }
bool rs_cb_gt_avoid_point_blocked(const vector3 *pos, int layer, int size) { return avoid_point_blocked(pos, layer, size); }
bool rs_cb_gt_ui_get_pick_world_override(vector3 *pos) { return ui_get_pick_world_override(pos); }
bool rs_cb_gt_ui_get_pick_screen_override(float *x, float *y) { return ui_get_pick_screen_override(x, y); }
int rs_cb_gt_lobj_face_get_surface(int lobj_index, int face) { return lobj_face_get_surface(lobj_index, face); }
bool rs_cb_gt_has_line_of_sight_to_point(Character *c, vector3 *p) { return c->has_line_of_sight_to_point(p); }
void rs_cb_gt_place_ground_decal(int bm, vector3 *pos, float yaw, float w, float h) { place_ground_decal(bm, pos, yaw, w, h); }
bool rs_cb_gt_has_status(Character *c, int id) { return c->has_status(id); }
int rs_cb_gt_get_team(Character *c) { return c->get_team(); }
char *rs_cb_gt_get_name(Character *c) { return c->get_name(); }
bool rs_cb_gt_ai_can_backstab_target(Character *c, Character *t) { return c->ai.can_backstab_target(t); }
float rs_cb_gt_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
bool rs_cb_gt_find_overlap(Character *c, vector3 *mv, int unused, bool relative) { return c->find_overlap(mv, unused, relative); }
bool rs_cb_gt_ai_is_combat_e_or_sneak_attack(Character *c) { return c->ai.is_combat_e_or_sneak_attack(); }
void rs_cb_gt_ai_add_goal9(Character *c, vector3 *pos, int layer, int prio, bool a) { c->ai_add_goal9(pos, layer, prio, a); }
bool rs_cb_gt_lobj_is_door(lobj *l) { return lobj_is_door(l); }
void rs_cb_gt_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }
void rs_cb_gt_two_stage_set(bool open, bool locked, lobj *l) { savegame_state.two_stage_set(open, locked, l); }
door_info *rs_cb_gt_door_from_lobj(lobj *l) { return door_from_lobj(l); }
int rs_cb_gt_party_inventory_find_type(ItemType *t) { return party_inventory_find_type(t); }
int rs_cb_gt_character_find_equipped_type(Character *c, ItemType *t) { return character_find_equipped_type(c, t); }
bool rs_cb_gt_door_toggle_state(lobj *l, bool force) { return door_toggle_state(l, force); }
bool rs_cb_gt_lobj_door_is_open(lobj *l, float fraction) { return lobj_door_is_open(l, fraction); }
#endif
void rs_cb_gt_door_find_by_mesh(int id, int lobj_index, int open) { door_find_by_mesh(id, lobj_index, open); }
#ifndef RUST_GAMETARGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_gt_lc_find_by_name(const char *name) { return lc_find_by_name(name); }
char rs_cb_gt_level_script_use(const char *name) { return level_script_use(name); }
void rs_cb_gt_lc_entry_mark_used(int i) { lc_entry_mark_used(i); }
#endif
int rs_cb_gt_stricmp(const char *a, const char *b) { return stricmp(a, b); }
#ifndef RUST_GAMETARGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_gt_party_inventory_add_by_name(const char *name, int count, int charges, int sort)
{
    party_inventory_add_by_name(name, count, charges, sort);
}
char *rs_cb_gt_localize_item_name(const char *name) { return localize_item_name(name); }
char *rs_cb_gt_localize_string_or_invalid(char **p) { return localize_string_or_invalid(p); }
void rs_cb_gt_ui_message_box_show(const char *title, const char *text, int x, int y, int n, char **buttons,
                                  void (*cb)(int), int flags)
{
    ui_message_box_show(title, text, x, y, n, buttons, cb, flags);
}
bool rs_cb_gt_game_is_paused() { return game_is_paused(); }
int rs_cb_gt_conversation_begin(const char *name, Character *c) { return conversation_begin(name, c); }
bool rs_cb_gt_key_is_down(int key) { return key_is_down(key); }
int rs_cb_gt_character_get_chain_skill(Player *p, int slot) { return character_get_chain_skill(p, slot); }
#endif
float rs_cb_gt_chain_check_window(Character *c, int skill) { return c->combat.chain_check_window(skill); }
#ifndef RUST_GAMETARGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_gt_character_cycle_default_chain(Player *p) { character_cycle_default_chain(p); }
float rs_cb_gt_ix_point_linesegment(const vector3 *p, const vector3 *a, const vector3 *b, vector3 *closest)
{
    return ix_point_linesegment(p, a, b, closest);
}
#endif
// pick_test_character's function-local static click_radius_fix (FIXED_BUILD K63), the Rust's copy: read once.
int rs_cb_gt_click_radius_fix()
{
    static int click_radius_fix = -1;
    if (click_radius_fix < 0)
        click_radius_fix = exp_ini_int("Fixes", "ClickRadius", 0) != 0;
    return click_radius_fix;
}
// XSTR(text, id) is localize_strings[id] (vsdk/localize/localize.h); read here so the Rust never touches the localize
// unit's data (its owner changes in this round).
char *rs_cb_gt_xstr(int id) { return XSTR("", id); }
int rs_cb_gt_sprintf_d(char *buf, const char *fmt, int a) { return sprintf(buf, fmt, a); }
int rs_cb_gt_sprintf_s(char *buf, const char *fmt, const char *s) { return sprintf(buf, fmt, s); }
int rs_cb_gt_sprintf_ds(char *buf, const char *fmt, int a, const char *s) { return sprintf(buf, fmt, a, s); }
}

// ---- The counters' report ----------------------------------------------------------------------------------------------

static const char *const fn_names[F_COUNT] = {
    "world_pick_set_skill_filter", "world_pick_clear_filter", "party_order_attack", "character_can_talk_to",
    "world_tint_gold_object", "world_hover_tint_object", "object_open_pickup", "world_pick_lobj", "world_pick_reset",
    "world_pick_debug_hook", "world_mouse_frame", "world_hover_tint_character", "world_pick_under_mouse",
    "world_mouse_hover_target", "world_pick_ground_point", "world_click_move", "object_try_unlock_or_open",
    "container_examine", "player_talk_to", "pick_test_character", "chain_attack_select", "object_use_container",
    "hud_set_timed_highlight",
};
// 1 = compared in --rust-check, 0 = trace-only.
static const unsigned char fn_checked[F_COUNT] = {
    1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0, 1, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 1,
};
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "gametarget", F_COUNT, fn_names, rs_gametarget_counters, fn_checked);
#ifdef RUST_GAMETARGET_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }
void rust_gametarget_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust gametarget: %s", check ? "check mode (--rust-check): the world mouse unit's 13 compared functions run "
                                               "the Rust and the C++ (the C++ result is used), its 10 trace-only functions "
                                               "the C++ alone"
                                             : "--rust: the world mouse unit's 23 functions run in Rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
#else
void rust_gametarget_frame() {}
#endif
void rust_gametarget_level_loaded() {}

#ifndef RUST_GAMETARGET_CHECK

// ---- --rust: every name forwards to the Rust ----------------------------------------------------------------------------

void world_pick_set_skill_filter(int skill) { rs_world_pick_set_skill_filter(skill); }
void world_pick_clear_filter() { rs_world_pick_clear_filter(); }
void party_order_attack(Character *target) { rs_party_order_attack(target); }
int character_can_talk_to(Character *npc) { return rs_character_can_talk_to(npc); }
void world_tint_gold_object() { rs_world_tint_gold_object(); }
void world_hover_tint_object(obj *o, float r, float g, float b) { rs_world_hover_tint_object(o, r, g, b); }
void object_open_pickup(obj *o) { rs_object_open_pickup(o); }
int world_pick_lobj(vector3 *origin, vector3 *dir, vector3 *hit, int *face) { return rs_world_pick_lobj(origin, dir, hit, face); }
void world_pick_reset() { rs_world_pick_reset(); }
void world_pick_debug_hook(lobj *l, int face) { rs_world_pick_debug_hook(l, face); }
void world_mouse_frame(unsigned int *input, vector3 *eye) { rs_world_mouse_frame(input, eye); }
void world_hover_tint_character(lobj *l, float r, float g, float b) { rs_world_hover_tint_character(l, r, g, b); }
void world_pick_under_mouse(vector3 *eye, vector3 *dir, vector3 *out, unsigned int *input)
{
    rs_world_pick_under_mouse(eye, dir, out, input);
}
int world_mouse_hover_target(unsigned int *input, lobj *l, lobj *door, int face, vector3 *hit, obj *picked,
                             Character *target, bool *valid)
{
    return rs_world_mouse_hover_target(input, l, door, face, hit, picked, target, valid);
}
bool world_pick_ground_point(int ok_cursor, int bad_cursor, lobj *l, int face, vector3 *pos, bool check_)
{
    return rs_world_pick_ground_point(ok_cursor, bad_cursor, l, face, pos, check_);
}
void world_click_move(unsigned int *input, vector3 *pos, lobj *l) { rs_world_click_move(input, pos, l); }
void object_try_unlock_or_open(lobj *l) { rs_object_try_unlock_or_open(l); }
void container_examine(lobj *l) { rs_container_examine(l); }
void player_talk_to(Character *npc) { rs_player_talk_to(npc); }
obj *pick_test_character(vector3 *hit) { return (obj *)rs_pick_test_character(hit); }
void chain_attack_select(unsigned int *input) { rs_chain_attack_select(input); }
void object_use_container() { rs_object_use_container(); }
void hud_set_timed_highlight(int handle) { rs_hud_set_timed_highlight(handle); }

#else // RUST_GAMETARGET_CHECK

// ---- --rust-check -------------------------------------------------------------------------------------------------------

static rg_snapshot snap;

static void log_diff(rg_check *k)
{
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}
// The hover tints and the flag ui_apply_pulse_rgb clears.
static void add_tint_state()
{
    RG_SNAP_VAR(&snap, hover_tint_obj); RG_SNAP_VAR(&snap, hover_tint_obj_r); RG_SNAP_VAR(&snap, hover_tint_obj_g);
    RG_SNAP_VAR(&snap, hover_tint_obj_b); RG_SNAP_VAR(&snap, hover_tint_char); RG_SNAP_VAR(&snap, hover_tint_char_r);
    RG_SNAP_VAR(&snap, hover_tint_char_g); RG_SNAP_VAR(&snap, hover_tint_char_b);
    RG_SNAP_VAR(&snap, ui_using_equipped_item);
}
// The pathfinding geometry unit's globals, which pf_point_is_navigable writes (as modern/rust_ghost_rider.cpp).
static void add_pfgeom_state()
{
    RG_SNAP_VAR(&snap, seg2d_denom); RG_SNAP_VAR(&snap, seg2d_cross); RG_SNAP_VAR(&snap, seg2d_param);
    RG_SNAP_VAR(&snap, pf_cur_layer); RG_SNAP_VAR(&snap, pf_cur_size); RG_SNAP_VAR(&snap, pf_cur_graph);
    RG_SNAP_VAR(&snap, pf_grid_cell_results); RG_SNAP_VAR(&snap, pf_grid_cell_count);
}
// What world_pick_ground_point can write: the filter pointer, the decal pool, the ray tests' words, the pfgeom state.
static void add_ground_point_state()
{
    RG_SNAP_VAR(&snap, world_pick_filter);
    RG_SNAP_VAR(&snap, decal_nodes); RG_SNAP_VAR(&snap, decal_records);
    RG_SNAP_VAR(&snap, decal_free); RG_SNAP_VAR(&snap, decal_active); RG_SNAP_VAR(&snap, decal_age);
    RG_SNAP_VAR(&snap, lobj_last_hit_face); RG_SNAP_VAR(&snap, lobj_last_hit_index);
    add_pfgeom_state();
}

void world_pick_set_skill_filter(int skill)
{
    RG_NESTED(&M, F_SET_SKILL_FILTER, cpp_world_pick_set_skill_filter(skill));
    rg_check k;
    rg_begin(&k, &M, F_SET_SKILL_FILTER);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, world_pick_filter);
    rg_snap_save(&snap);
    rs_world_pick_set_skill_filter(skill);
    rg_snap_mid(&snap);
    M.cpp[F_SET_SKILL_FILTER]++;
    cpp_world_pick_set_skill_filter(skill);
    rg_snap_compare(&snap, &k, true);
    log_diff(&k);
}

void world_pick_clear_filter()
{
    RG_NESTED(&M, F_CLEAR_FILTER, cpp_world_pick_clear_filter());
    rg_check k;
    rg_begin(&k, &M, F_CLEAR_FILTER);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, world_pick_filter);
    rg_snap_save(&snap);
    rs_world_pick_clear_filter();
    rg_snap_mid(&snap);
    M.cpp[F_CLEAR_FILTER]++;
    cpp_world_pick_clear_filter();
    rg_snap_compare(&snap, &k, true);
    log_diff(&k);
}

void party_order_attack(Character *target) { RG_TRACE_ONLY(&M, F_PARTY_ORDER_ATTACK, cpp_party_order_attack(target)); }

int character_can_talk_to(Character *npc)
{
    RG_NESTED(&M, F_CAN_TALK_TO, cpp_character_can_talk_to(npc));
    rg_check k;
    rg_begin(&k, &M, F_CAN_TALK_TO);
    int r = rs_character_can_talk_to(npc);
    M.cpp[F_CAN_TALK_TO]++;
    int v = cpp_character_can_talk_to(npc);
    rg_ck_i(&k, "result", r, v);
    log_diff(&k);
    return v;
}

void world_tint_gold_object()
{
    RG_NESTED(&M, F_TINT_GOLD, cpp_world_tint_gold_object());
    rg_check k;
    rg_begin(&k, &M, F_TINT_GOLD);
    rg_snap_clear(&snap);
    add_tint_state();
    rg_snap_save(&snap);
    rs_world_tint_gold_object();
    rg_snap_mid(&snap);
    M.cpp[F_TINT_GOLD]++;
    cpp_world_tint_gold_object();
    rg_snap_compare(&snap, &k, true);
    log_diff(&k);
}

void world_hover_tint_object(obj *o, float r, float g, float b)
{
    RG_NESTED(&M, F_TINT_OBJECT, cpp_world_hover_tint_object(o, r, g, b));
    rg_check k;
    rg_begin(&k, &M, F_TINT_OBJECT);
    rg_snap_clear(&snap);
    add_tint_state();
    rg_snap_save(&snap);
    rs_world_hover_tint_object(o, r, g, b);
    rg_snap_mid(&snap);
    M.cpp[F_TINT_OBJECT]++;
    cpp_world_hover_tint_object(o, r, g, b);
    rg_snap_compare(&snap, &k, true);
    log_diff(&k);
}

void object_open_pickup(obj *o) { RG_TRACE_ONLY(&M, F_OPEN_PICKUP, cpp_object_open_pickup(o)); }

int world_pick_lobj(vector3 *origin, vector3 *dir, vector3 *hit, int *face)
{
    RG_NESTED(&M, F_PICK_LOBJ, cpp_world_pick_lobj(origin, dir, hit, face));
    rg_check k;
    rg_begin(&k, &M, F_PICK_LOBJ);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "*hit", hit, sizeof *hit);
    rg_snap_add(&snap, "*face", face, sizeof *face);
    RG_SNAP_VAR(&snap, lobj_last_hit_face);
    RG_SNAP_VAR(&snap, lobj_last_hit_index);
    rg_snap_save(&snap);
    int r = rs_world_pick_lobj(origin, dir, hit, face);
    rg_snap_mid(&snap);
    M.cpp[F_PICK_LOBJ]++;
    int v = cpp_world_pick_lobj(origin, dir, hit, face);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    log_diff(&k);
    return v;
}

void world_pick_reset()
{
    RG_NESTED(&M, F_PICK_RESET, cpp_world_pick_reset());
    rg_check k;
    rg_begin(&k, &M, F_PICK_RESET);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, world_pick_lobj_counter);
    RG_SNAP_VAR(&snap, world_interact_kind);
    RG_SNAP_VAR(&snap, world_hover_portrait_character);
    RG_SNAP_VAR(&snap, world_pick_portrait_clicked);
    rg_snap_save(&snap);
    rs_world_pick_reset();
    rg_snap_mid(&snap);
    M.cpp[F_PICK_RESET]++;
    cpp_world_pick_reset();
    rg_snap_compare(&snap, &k, true);
    log_diff(&k);
}

void world_pick_debug_hook(lobj *l, int face)
{
    RG_NESTED(&M, F_DEBUG_HOOK, cpp_world_pick_debug_hook(l, face));
    rg_check k;
    rg_begin(&k, &M, F_DEBUG_HOOK);
    rs_world_pick_debug_hook(l, face);
    M.cpp[F_DEBUG_HOOK]++;
    cpp_world_pick_debug_hook(l, face);
    log_diff(&k);
}

void world_mouse_frame(unsigned int *input, vector3 *eye) { RG_TRACE_ONLY(&M, F_MOUSE_FRAME, cpp_world_mouse_frame(input, eye)); }

void world_hover_tint_character(lobj *l, float r, float g, float b)
{
    RG_NESTED(&M, F_TINT_CHARACTER, cpp_world_hover_tint_character(l, r, g, b));
    rg_check k;
    rg_begin(&k, &M, F_TINT_CHARACTER);
    rg_snap_clear(&snap);
    add_tint_state();
    rg_snap_save(&snap);
    rs_world_hover_tint_character(l, r, g, b);
    rg_snap_mid(&snap);
    M.cpp[F_TINT_CHARACTER]++;
    cpp_world_hover_tint_character(l, r, g, b);
    rg_snap_compare(&snap, &k, true);
    log_diff(&k);
}

void world_pick_under_mouse(vector3 *eye, vector3 *dir, vector3 *out, unsigned int *input)
{
    RG_TRACE_ONLY(&M, F_UNDER_MOUSE, cpp_world_pick_under_mouse(eye, dir, out, input));
}

int world_mouse_hover_target(unsigned int *input, lobj *l, lobj *door, int face, vector3 *hit, obj *picked,
                             Character *target, bool *valid)
{
    RG_NESTED(&M, F_HOVER_TARGET, cpp_world_mouse_hover_target(input, l, door, face, hit, picked, target, valid));
    rg_check k;
    rg_begin(&k, &M, F_HOVER_TARGET);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, hud_target_mode);
    RG_SNAP_VAR(&snap, world_hover_object);
    RG_SNAP_VAR(&snap, world_interact_object);
    rg_snap_add(&snap, "*valid", valid, sizeof *valid);
    add_tint_state();
    add_ground_point_state();
    rg_snap_save(&snap);
    int r = rs_world_mouse_hover_target(input, l, door, face, hit, picked, target, valid);
    rg_snap_mid(&snap);
    M.cpp[F_HOVER_TARGET]++;
    int v = cpp_world_mouse_hover_target(input, l, door, face, hit, picked, target, valid);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    log_diff(&k);
    return v;
}

bool world_pick_ground_point(int ok_cursor, int bad_cursor, lobj *l, int face, vector3 *pos, bool check_)
{
    RG_NESTED(&M, F_GROUND_POINT, cpp_world_pick_ground_point(ok_cursor, bad_cursor, l, face, pos, check_));
    rg_check k;
    rg_begin(&k, &M, F_GROUND_POINT);
    rg_snap_clear(&snap);
    add_ground_point_state();
    rg_snap_save(&snap);
    bool r = rs_world_pick_ground_point(ok_cursor, bad_cursor, l, face, pos, check_);
    rg_snap_mid(&snap);
    M.cpp[F_GROUND_POINT]++;
    bool v = cpp_world_pick_ground_point(ok_cursor, bad_cursor, l, face, pos, check_);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    log_diff(&k);
    return v;
}

void world_click_move(unsigned int *input, vector3 *pos, lobj *l) { RG_TRACE_ONLY(&M, F_CLICK_MOVE, cpp_world_click_move(input, pos, l)); }
void object_try_unlock_or_open(lobj *l) { RG_TRACE_ONLY(&M, F_UNLOCK_OR_OPEN, cpp_object_try_unlock_or_open(l)); }
void container_examine(lobj *l) { RG_TRACE_ONLY(&M, F_EXAMINE, cpp_container_examine(l)); }
void player_talk_to(Character *npc) { RG_TRACE_ONLY(&M, F_TALK_TO, cpp_player_talk_to(npc)); }

obj *pick_test_character(vector3 *hit)
{
    RG_NESTED(&M, F_PICK_TEST, cpp_pick_test_character(hit));
    rg_check k;
    rg_begin(&k, &M, F_PICK_TEST);
    obj *r = rs_pick_test_character(hit);
    M.cpp[F_PICK_TEST]++;
    obj *v = cpp_pick_test_character(hit);
    rg_ck_p(&k, "result", r, v);
    log_diff(&k);
    return v;
}

void chain_attack_select(unsigned int *input) { RG_TRACE_ONLY(&M, F_CHAIN_SELECT, cpp_chain_attack_select(input)); }
void object_use_container() { RG_TRACE_ONLY(&M, F_USE_CONTAINER, cpp_object_use_container()); }

void hud_set_timed_highlight(int handle)
{
    RG_NESTED(&M, F_TIMED_HIGHLIGHT, cpp_hud_set_timed_highlight(handle));
    rg_check k;
    rg_begin(&k, &M, F_TIMED_HIGHLIGHT);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, gold_highlight_handle);
    RG_SNAP_VAR(&snap, gold_highlight_timer);
    rg_snap_save(&snap);
    rs_hud_set_timed_highlight(handle);
    rg_snap_mid(&snap);
    M.cpp[F_TIMED_HIGHLIGHT]++;
    cpp_hud_set_timed_highlight(handle);
    rg_snap_compare(&snap, &k, true);
    log_diff(&k);
}

#endif // RUST_GAMETARGET_CHECK

#endif // RUST_GAMETARGET_RETIRED
#endif // RUST_GAMETARGET
