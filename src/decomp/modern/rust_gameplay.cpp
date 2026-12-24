// The Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/gameplay.md, 2026-12-15): the glue of the module
// gameplay (game/gameplay.cpp and game/unnamed_experience_0x489930.cpp) for tools/link-build.mjs --rust / --rust-check.
// Empty without RUST_GAMEPLAY. Not original code.
//
// --rust (RUST_GAMEPLAY): each of the 42 ported public names forwards to the Rust export rs_gameplay_<name>
// (src/rust/pathfinding/src/gameplay.rs); the C++ bodies, renamed cpp_<name> in the units (engine/rust/gameplay_rust.h),
// are linked but not called. The callbacks the units hand to other code (LoadingScreenDraw to progress_set_callback,
// state_help_key_handler to ui_poll_and_process, help_controls_window_draw in help_page_draw_funcs, the cmd_* functions
// in the console_command constructors) stay the public names, so they reach the Rust through these wrappers too. The
// Rust's call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_GAMEPLAY_CHECK as well):
//   - 6 check-mode functions run both sides, the Rust first, outermost call only (the depth guard): the four pure xp
//     queries (xp_for_level, xp_level_reached, xp_level_skill_cap, xp_max_level) by result; xp_level_up_gains with a
//     snapshot of its five out-values and the rand state (two frand draws); gameplay_update_cursor with a snapshot of
//     cursor_type, the only thing it writes (its callees interface_mouse_over_panel, interface_get_screen and
//     hover_tint_active are hit tests and reads: Inferred from their source, 2026-12-15).
//   - the other 36 are trace-only (the C++ alone): they change the world through callees no snapshot can cover (the
//     level load and unload, the object and party lists, the AI, the camera, the interface, sound, the console's
//     argument parser, the TextFile parser position, the screen). Their test is the frame-by-frame state trace of the
//     --rust build against the plain build (docs/future/repeatable-runs.md) and the module's difftest
//     (tools/rust-gameplay-difftest.mjs), whose ordered call log checks that the Rust makes the same calls in the
//     same order with the same arguments.
#if defined(RUST_GAMEPLAY) && !defined(RUST_GAMEPLAY_RETIRED)   // --retire: the whole file is empty (round 15; src/rust/pathfinding/src/rewire/gameplay.rs)

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "vsdk/os/console.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/key.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/vfile/file.h"
#include "vsdk/parse/parse.h"
#include "vsdk/localize/localize.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/snd/snd.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ui/window.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/camera/camera.h"
#include "engine/effects/fx.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/spells/spells.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/conversation.h"
#include "levelscripts/savegame.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/gametarget.h"
#include "summoner/automap.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/multisave.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_hud.h"
#include "engine/rust/gameplay_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_CMD_FULL_PARTY, F_CMD_DUMP_SOUND_USAGE, F_CMD_ADD_XP, F_LOADING_SCREEN_LOAD_BITMAP, F_LOADING_SCREEN_DRAW,
    F_LEVEL_LOAD_REPORT, F_LEVEL_UNLOAD, F_PARTY_LEVEL_RESET, F_CMD_GIVE_ALL_ITEMS, F_STATE_GAME_ENTER,
    F_LEVEL_LOAD_FILES, F_LEVEL_LOAD_LAYERS, F_LEVEL_RESTORE_DOORS, F_LEVEL_SPAWN_PARTY, F_STATE_GAME_LEAVE,
    F_UPDATE_CURSOR, F_PARTY_CHECK_ALL_DEAD, F_CAMERA_RESET_TO_PLAYER, F_COMBAT_MODE_SET, F_PARTY_TOGGLE_HOLD,
    F_PARTY_SELECT_MEMBER, F_PARTY_TELEPORT_TO, F_ITEMS_RESET_FOR_NEW_GAME, F_CMD_RENDER_3D_OBSTACLES, F_CMD_CHARACTER,
    F_PARTY_MEMBER_JOIN, F_CMD_FLECE, F_CMD_JEKHAR, F_CMD_ROSALIND, F_HELP_CONTROLS_WINDOW_DRAW, F_HELP_DRAW_PAGE,
    F_STATE_HELP_KEY_HANDLER, F_STATE_HELP_ENTER, F_STATE_HELP_FRAME, F_STATE_HELP_LEAVE, F_EXPERIENCE_PARSE_LEVEL,
    F_EXPERIENCE_PARSE_STAT_GAIN, F_XP_FOR_LEVEL, F_XP_LEVEL_REACHED, F_XP_LEVEL_UP_GAINS, F_XP_LEVEL_SKILL_CAP,
    F_XP_MAX_LEVEL, F_COUNT
};
static_assert(F_COUNT == RS_GAMEPLAY_COUNT, "rust_gameplay: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "cmd_full_party", "cmd_dump_sound_usage", "cmd_add_xp", "loading_screen_load_bitmap", "LoadingScreenDraw",
    "level_load_report", "level_unload", "party_level_reset", "cmd_Give_all_items", "state_game_enter",
    "level_load_files", "level_load_layers", "level_restore_doors", "level_spawn_party", "state_game_leave",
    "gameplay_update_cursor", "party_check_all_dead", "camera_reset_to_player", "combat_mode_set", "party_toggle_hold",
    "party_select_member", "party_teleport_to", "items_reset_for_new_game", "cmd_render_3d_obstacles", "cmd_character",
    "party_member_join", "cmd_flece", "cmd_jekhar", "cmd_rosalind", "help_controls_window_draw", "help_draw_page",
    "state_help_key_handler", "state_help_enter", "state_help_frame", "state_help_leave", "experience_parse_level",
    "experience_parse_stat_gain", "xp_for_level", "xp_level_reached", "xp_level_up_gains", "xp_level_skill_cap",
    "xp_max_level",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 1, 1, 1, 1, 1,
};

// ---- The shims (the Rust's calls out of the units) ------------------------------------------------------------------
// One per call the C++ bodies make into other code, with the same arguments; a gr::Mode argument (a struct passed by
// value) is read from its global inside the shim, at the same point of the call as the C++ reads it.

extern "C" {
// The console.
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_process_command(int types) { process_command(types); }
void rs_gameplay_cb_print_to_console(const char *text, int flags) { print_to_console((char *)text, flags); }
#endif
// The characters, the party records and the AI.
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *rs_gameplay_cb_living_from_handle(int handle) { return living_from_handle(handle); }
Player *rs_gameplay_cb_player_from_handle(int handle) { return player_from_handle(handle); }
void rs_gameplay_cb_add_xp(Character *c, int xp, bool quiet, bool from_net) { c->add_xp(xp, quiet, from_net); }
void rs_gameplay_cb_clear_all_effects(Character *c) { c->clear_all_effects(); }
void rs_gameplay_cb_ai_reset_party_member(Character *c) { c->ai.reset_party_member(); }
void rs_gameplay_cb_summon_return_lent_max_hp(Character *c) { c->summon_return_lent_max_hp(); }
void rs_gameplay_cb_resurrect(Character *c) { c->resurrect(); }
int rs_gameplay_cb_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
void rs_gameplay_cb_place_at_party_start(Character *c, int slot) { c->place_at_party_start(slot); }
void rs_gameplay_cb_ai_set_combat_mode_goal(Character *c, bool on, int priority) { c->ai.set_combat_mode_goal(on, priority); }
void rs_gameplay_cb_ai_process_goals(Character *c) { c->ai.process_goals(); }
bool rs_gameplay_cb_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }
void rs_gameplay_cb_ai_go_idle(Character *c) { c->ai.go_idle(); }
void rs_gameplay_cb_ai_reset(Character *c) { c->ai.reset(); }
void rs_gameplay_cb_char_deinit(Character *c) { c->deinit(); }
void rs_gameplay_cb_find_ground(Character *c) { c->find_ground(); }
void rs_gameplay_cb_update_layer(Character *c) { c->update_layer(); }
const char *rs_gameplay_cb_get_name(Character *c) { return c->get_name(); }
#endif
const char *rs_gameplay_cb_main_character_name() { return cur_character->instance->character->name; }
void rs_gameplay_cb_obj_deinit(obj *o) { o->deinit(); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_party_remove_all() { party_remove_all(); }
void rs_gameplay_cb_party_set_leader(Player *p) { party_set_leader(p); }
bool rs_gameplay_cb_player_make_leader(Player *p) { return p->make_leader(); }
bool rs_gameplay_cb_player_drop_leader(Player *p) { return p->drop_leader(); }
bool rs_gameplay_cb_player_is_leader(Player *p) { return p->is_leader(); }
Character *rs_gameplay_cb_player_create(Player *p, const vector3 *pos, const matrix *orient, const char *name, bool leader)
{
    return p->create(pos, orient, name, leader);
}
Player *rs_gameplay_cb_player_alloc_slot() { return player_alloc_slot(); }
void rs_gameplay_cb_party_sort_by_species() { party_sort_by_species(); }
int rs_gameplay_cb_charinfo_find_by_name(const char *name) { return charinfo_find_by_name(name); }
void rs_gameplay_cb_ai_group_remove_member(Character *c) { ai_group_remove_member(c); }
void rs_gameplay_cb_ai_group_add_member(ai_group *g, Character *c) { ai_group_add_member(g, c); }
void rs_gameplay_cb_level_script_read_town_characters(const char *script, bool *is_town, int *num_characters, int *num_models)
{
    level_script_read_town_characters(script, is_town, num_characters, num_models);
}
#endif
void rs_gameplay_cb_mp_player_file_load(Character *c, const char *name) { mp_player_file_load(c, (char *)name); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_file_change_ext(char *out, const char *name, const char *ext) { file_change_ext(out, name, ext); }
#endif
const char *rs_gameplay_cb_xstr_joined() { return XSTR("%s has joined the party!\n", 622); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_hud_show_message(const char *text) { hud_show_message(text); }
int rs_gameplay_cb_game_play_sound(int handle, float volume, float pan, int a, int b)
{
    return game_play_sound(handle, volume, pan, a, b);
}
#endif
// The loading screen.
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_gr_tcache_flush() { gr_tcache_flush(); }
int rs_gameplay_cb_bm_load(const char *name, int a, int b) { return bm_load((char *)name, a, b); }
void rs_gameplay_cb_gr_page_in(int bm, int flags) { gr_page_in(bm, flags); }
#endif
int rs_gameplay_cb_progress_set_callback(bool loading_screen, int num_steps, bool abortable)
{
    return progress_set_callback(loading_screen ? LoadingScreenDraw : NULL, num_steps, abortable);
}
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_gameplay_cb_timer_get(int scale) { return timer_get(scale); }
void rs_gameplay_cb_gr_clear() { gr_clear(); }
void rs_gameplay_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void rs_gameplay_cb_ui_bitmap_scaled(int bm, int x, int y) { ui_bitmap_scaled(bm, x, y, gr_bitmap_wrap_mode); }
void rs_gameplay_cb_gr_set_color_loading_bar() { gr_set_color_ptr(&ui_color_loading_bar); }
#endif
void rs_gameplay_cb_gr_rect(int x, int y, int w, int h, float z) { gr_rect(x, y, w, h, gr_rect_mode, z); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_gr_flip() { gr_flip(); }
void rs_gameplay_cb_frame_done() { FrameDone(); }
void rs_gameplay_cb_snd_do_frame() { snd_do_frame(); }
#endif
void rs_gameplay_cb_multi_do_frame() { multi_do_frame(); }
// The level load and unload.
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_levelrender_level_unload() { levelrender_level_unload(); }
void rs_gameplay_cb_pathfinding_free_graph() { pathfinding_free_graph(); }
void rs_gameplay_cb_level_free_s3d() { level_free_s3d(&level_s3d); }
void rs_gameplay_cb_effects_release_level_memory() { effects_release_level_memory(); }
#endif
void rs_gameplay_cb_printf_releasing() { printf("Releasing from mark!\n"); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_bm_release_from_mark() { bm_release_from_mark(); }
void rs_gameplay_cb_snd_level_release() { snd_level_release(); }
void rs_gameplay_cb_navpoints_reset() { navpoints_reset(); }
#endif
int rs_gameplay_cb_level_load_s3d(const char *name, int size) { return level_load_s3d((char *)name, &level_s3d, size); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_gameplay_cb_level_vis_load(const char *name) { return level_vis_load(name); }
#endif
void rs_gameplay_cb_levelrender_level_load() { levelrender_level_load(); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_surfaces_parse_table(const char *name) { surfaces_parse_table(name); }
#endif
int rs_gameplay_cb_pathfinding_load_graph(const char *name) { return pathfinding_load_graph(name); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_gameplay_cb_progress_update(int flags) { return progress_update(flags); }
void rs_gameplay_cb_characterinfo_alloc_level_buffers() { characterinfo_alloc_level_buffers(); }
void rs_gameplay_cb_level_preload_effects() { level_preload_effects(); }
void rs_gameplay_cb_level_script_select() { level_script_select(); }
void rs_gameplay_cb_camera_level_reset() { camera_level_reset(); }
void rs_gameplay_cb_level_page_in_characters() { level_page_in_characters(); }
int rs_gameplay_cb_lobj_get_layer_n(lobj *l, int n) { return l->get_layer_n(n); }
void rs_gameplay_cb_lobj_set_layer_n(lobj *l, int n, int layer) { l->set_layer_n(n, layer); }
void rs_gameplay_cb_door_find_floor_point(lobj *l) { door_find_floor_point(l); }
#endif
void rs_gameplay_cb_door_set_open(lobj *l, float t, int a, int b) { door_set_open(l, t, a, b); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }
void rs_gameplay_cb_two_stage_set(bool open, bool locked, lobj *l) { savegame_state.two_stage_set(open, locked, l); }
#endif
// The game state.
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_gameplay_cb_gameseq_get_prev_state() { return gameseq_get_prev_state(); }
int rs_gameplay_cb_gameseq_get_next_state() { return gameseq_get_next_state(); }
void rs_gameplay_cb_gameseq_set_state(int state) { gameseq_set_state(state); }
void rs_gameplay_cb_ai_groups_reset() { ai_groups_reset(); }
void rs_gameplay_cb_party_inventory_clear() { party_inventory_clear(); }
void rs_gameplay_cb_cursor_set_type(int bm) { cursor_set_type(bm); }
void rs_gameplay_cb_move_target_set_bitmap(int bm) { move_target_set_bitmap(bm); }
void rs_gameplay_cb_vfile_raise_access_level() { vfile_raise_access_level(); }
void rs_gameplay_cb_vfile_lower_access_level() { vfile_lower_access_level(); }
void rs_gameplay_cb_living_entity_level_start() { living_entity_level_start(); }
void rs_gameplay_cb_containers_reset() { containers_reset(); }
void rs_gameplay_cb_fx_level_enter() { fx_level_enter(); }
void rs_gameplay_cb_spells_reset_runtime() { spells_reset_runtime(); }
void rs_gameplay_cb_ai_groups_restart_timers() { ai_groups_restart_timers(); }
void rs_gameplay_cb_boss_rider_sound_timer_reset() { boss_rider_sound_timer_reset(); }
bool rs_gameplay_cb_level_load() { return level_load(); }
#endif
void rs_gameplay_cb_mp_player_disconnected(int reason, int quit) { mp_player_disconnected(reason, quit); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_input_flush() { input_flush(); }
void rs_gameplay_cb_automap_find_map_corners() { automap_find_map_corners(); }
int rs_gameplay_cb_pending_load_length() { return savegame_state.pending_load_length(); }
int rs_gameplay_cb_load_pending() { return savegame_state.load_pending(); }
void rs_gameplay_cb_read_automap_labels() { savegame_state.read_automap_labels(); }
void rs_gameplay_cb_level_script_init(bool fresh) { level_script_init(fresh); }
void rs_gameplay_cb_party_inventory_add_by_name(const char *name, int count, int charges, int sort)
{
    party_inventory_add_by_name(name, count, charges, sort);
}
item_info *rs_gameplay_cb_item_create_by_name(const char *name) { return item_create_by_name(name); }
void rs_gameplay_cb_party_inventory_add_item(item_info *item, int count, int sort) { party_inventory_add_item(item, count, sort); }
void rs_gameplay_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }
void rs_gameplay_cb_set_int(int level, const char *name, int value) { savegame_state.set_int(level, name, value); }
void rs_gameplay_cb_inc_visit_count(int level) { savegame_state.inc_visit_count(level); }
void rs_gameplay_cb_conversation_reset_state() { conversation_active.reset_state(); }
void rs_gameplay_cb_conversation_load_for_level(const char *level, const char *script)
{
    conversation_active.load_for_level(level, script);
}
void rs_gameplay_cb_level_script_event_flag_clear() { level_script_event_flag_clear(); }
void rs_gameplay_cb_items_level_load() { items_level_load(); }
void rs_gameplay_cb_game_pause_count_dec() { game_pause_count_dec(); }
void rs_gameplay_cb_game_pause_count_inc() { game_pause_count_inc(); }
#endif
void rs_gameplay_cb_mp_level_start() { mp_level_start(); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_cutscene_play_escape() { cutscene_play_escape(); }
void rs_gameplay_cb_interface_load_all() { interface_load_all(); }
#endif
void rs_gameplay_cb_mp_set_local_status(int status) { mp_set_local_status(status); }
void rs_gameplay_cb_multi_process_client_status(mp_player *p, int status) { multi_process_client_status(p, status); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_handle_slots_reset() { handle_slots_reset(); }
void rs_gameplay_cb_containers_free_all() { containers_free_all(); }
void rs_gameplay_cb_items_level_unload() { items_level_unload(); }
void rs_gameplay_cb_conversation_db_save_state() { conversation_db.save_state(); }
void rs_gameplay_cb_snd_stop_all() { snd_stop_all(); }
void rs_gameplay_cb_level_script_leave() { level_script_leave(); }
void rs_gameplay_cb_party_inventory_zero_count() { party_inventory_zero_count(); }
void rs_gameplay_cb_characterinfo_level_unload(bool leaving_game) { characterinfo_level_unload(leaving_game); }
void rs_gameplay_cb_camera_leave_level() { camera_leave_level(); }
bool rs_gameplay_cb_game_is_paused() { return game_is_paused(); }
void rs_gameplay_cb_game_unpause() { game_unpause(); }
void rs_gameplay_cb_fx_level_leave() { fx_level_leave(); }
#endif
// The cursor, the party's death, the camera.
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_gameplay_cb_interface_mouse_over_panel() { return interface_mouse_over_panel(); }
int rs_gameplay_cb_interface_get_screen() { return interface_get_screen(); }
bool rs_gameplay_cb_hover_tint_active() { return hover_tint_active(); }
void rs_gameplay_cb_gr_fade_in(int ms) { gr_fade_in(ms); }
void rs_gameplay_cb_hud_mode_set_5() { hud_mode_set_5(); }
void rs_gameplay_cb_hud_party_dead() { hud_party_dead(); }
void rs_gameplay_cb_camera_reset_default() { game_camera.reset_default(); }
void rs_gameplay_cb_level_set_current_layer(int layer) { level_set_current_layer(layer); }
void rs_gameplay_cb_camera_set_target(Character *c) { game_camera.set_target(c); }
void rs_gameplay_cb_camera_resume_follow() { game_camera.resume_follow(); }
void rs_gameplay_cb_camera_sync_yaw_to_target() { game_camera.sync_yaw_to_target(); }
#endif
void rs_gameplay_cb_camera_snap_to_target(int a, int b) { game_camera.snap_to_target(a, b); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_savegame_build_layout() { savegame_build_layout(); }
void rs_gameplay_cb_item_types_reset_identified() { item_types_reset_identified(); }
#endif
// The help screen.
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_gameplay_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
#endif
void rs_gameplay_cb_gr_string(int x, int y, const char *text, int font) { gr_string(x, y, (char *)text, font, gr_string_mode); }
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_gameplay_cb_gr_get_string_size(int *w, int *h, const char *text, int len, int font)
{
    gr_get_string_size(w, h, (char *)text, len, font);
}
void rs_gameplay_cb_gr_reset_clip() { gr::reset_clip(); }
void rs_gameplay_cb_ui_poll_and_process_help(bool flag) { ui_poll_and_process(state_help_key_handler, flag); }
#endif
// The experience table.
#ifndef RUST_GAMEPLAY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_gameplay_cb_tf_parse_int(TextFile *tf) { return tf->ParseInt(); }
bool rs_gameplay_cb_tf_accept(TextFile *tf, const char *s) { return tf->Accept(s); }
float rs_gameplay_cb_frand() { return frand(); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "gameplay", F_COUNT, fn_names, rs_gameplay_counters, fn_checked);

#ifdef RUST_GAMEPLAY_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
// The event slot: cmd_character with an empty name, whose name[-1] write the Rust skips (gameplay.md).
static const char *report_extra()
{
    static char buf[96];
    unsigned long long n = rs_gameplay_counters[RS_GAMEPLAY_COUNT];
    if (!n)
        return NULL;
    snprintf(buf, sizeof buf, "; cmd_character name[-1] writes skipped by the Rust: %llu", n);
    return buf;
}
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", report_extra()); }

void rust_gameplay_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1: {
        int k = 0;
        for (int f = 0; f < F_COUNT; f++)
            k += fn_checked[f];
        if (check_build)
            exp_log("rust gameplay: check mode (--rust-check): the game-state and experience units' %d check-mode "
                    "functions run the Rust and the C++ (the C++ result is used); their %d trace-only functions run "
                    "the C++ alone",
                    k, F_COUNT - k);
        else
            exp_log("rust gameplay: --rust: the game-state and experience units' %d functions run in Rust", F_COUNT);
        break;
    }
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", report_extra());
        break;
    }
}
#else
void rust_gameplay_frame() {}
#endif // FIXED_BUILD

void rust_gameplay_level_loaded() {}

#ifndef RUST_GAMEPLAY_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void cmd_full_party() { rs_gameplay_cmd_full_party(); }
void cmd_dump_sound_usage() { rs_gameplay_cmd_dump_sound_usage(); }
void cmd_add_xp() { rs_gameplay_cmd_add_xp(); }
void loading_screen_load_bitmap(int num_models, int unused) { rs_gameplay_loading_screen_load_bitmap(num_models, unused); }
void LoadingScreenDraw(int step, int flags) { rs_gameplay_loading_screen_draw(step, flags); }
void level_load_report() { rs_gameplay_level_load_report(); }
void level_unload(bool leaving_game) { rs_gameplay_level_unload(leaving_game); }
void party_level_reset(bool leaving_game) { rs_gameplay_party_level_reset(leaving_game); }
void cmd_Give_all_items() { rs_gameplay_cmd_give_all_items(); }
void state_game_enter() { rs_gameplay_state_game_enter(); }
bool level_load_files() { return rs_gameplay_level_load_files(); }
void level_load_layers() { rs_gameplay_level_load_layers(); }
void level_restore_doors() { rs_gameplay_level_restore_doors(); }
void level_spawn_party() { rs_gameplay_level_spawn_party(); }
void state_game_leave() { rs_gameplay_state_game_leave(); }
void gameplay_update_cursor() { rs_gameplay_update_cursor(); }
void party_check_all_dead() { rs_gameplay_party_check_all_dead(); }
void camera_reset_to_player(bool snap) { rs_gameplay_camera_reset_to_player(snap); }
void combat_mode_set(bool on) { rs_gameplay_combat_mode_set(on); }
int party_toggle_hold() { return rs_gameplay_party_toggle_hold(); }
void party_select_member(Player *p) { rs_gameplay_party_select_member(p); }
void party_teleport_to(vector3 *pos, int layer) { rs_gameplay_party_teleport_to(pos, layer); }
void items_reset_for_new_game() { rs_gameplay_items_reset_for_new_game(); }
void cmd_render_3d_obstacles() { rs_gameplay_cmd_render_3d_obstacles(); }
void cmd_character() { rs_gameplay_cmd_character(); }
Character *party_member_join(const char *name, int level, bool leader, bool place_at_start, int char_index)
{
    return rs_gameplay_party_member_join(name, level, leader, place_at_start, char_index);
}
void cmd_flece() { rs_gameplay_cmd_flece(); }
void cmd_jekhar() { rs_gameplay_cmd_jekhar(); }
void cmd_rosalind() { rs_gameplay_cmd_rosalind(); }
void help_controls_window_draw(int y) { rs_gameplay_help_controls_window_draw(y); }
void help_draw_page() { rs_gameplay_help_draw_page(); }
void state_help_key_handler(int key) { rs_gameplay_state_help_key_handler(key); }
void state_help_enter() { rs_gameplay_state_help_enter(); }
void state_help_frame() { rs_gameplay_state_help_frame(); }
void state_help_leave() { rs_gameplay_state_help_leave(); }
void experience_parse_level(TextFile *tf, xp_level *level) { rs_gameplay_experience_parse_level(tf, level); }
void experience_parse_stat_gain(TextFile *tf, ubyte *value, ubyte *random)
{
    rs_gameplay_experience_parse_stat_gain(tf, value, random);
}
int xp_for_level(int level) { return rs_gameplay_xp_for_level(level); }
bool xp_level_reached(int level, int xp) { return rs_gameplay_xp_level_reached(level, xp); }
void xp_level_up_gains(int species, short *level, float *max_hp, short *max_ap, int *points, int *cap)
{
    rs_gameplay_xp_level_up_gains(species, level, max_hp, max_ap, points, cap);
}
float xp_level_skill_cap(int level) { return rs_gameplay_xp_level_skill_cap(level); }
int xp_max_level() { return rs_gameplay_xp_max_level(); }

#else // RUST_GAMEPLAY_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

unsigned long long rust_gameplay_differences() { return rg_total_diffs(&M); }

// A read-only function returning a value: both sides, the results compared (no snapshot: nothing is written).
#define CK_PURE(F, T, ck, rs_call, cpp_call)                                                                             \
    do {                                                                                                                 \
        NESTED(F, cpp_call);                                                                                             \
        rg_check ck_;                                                                                                    \
        rg_begin(&ck_, &M, F);                                                                                           \
        T r = rs_call;                                                                                                   \
        M.cpp[F]++;                                                                                                      \
        T k = cpp_call;                                                                                                  \
        ck(&ck_, "result", r, k);                                                                                        \
        if (rg_end(&ck_))                                                                                                \
            rg_log_diff(&ck_, "compared calls):%s", ck_.why);                                                            \
        return k;                                                                                                        \
    } while (0)

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

void cmd_full_party() { TRACE_ONLY(F_CMD_FULL_PARTY, cpp_cmd_full_party()); }
void cmd_dump_sound_usage() { TRACE_ONLY(F_CMD_DUMP_SOUND_USAGE, cpp_cmd_dump_sound_usage()); }
void cmd_add_xp() { TRACE_ONLY(F_CMD_ADD_XP, cpp_cmd_add_xp()); }
void loading_screen_load_bitmap(int num_models, int unused)
{
    TRACE_ONLY(F_LOADING_SCREEN_LOAD_BITMAP, cpp_loading_screen_load_bitmap(num_models, unused));
}
void LoadingScreenDraw(int step, int flags) { TRACE_ONLY(F_LOADING_SCREEN_DRAW, cpp_LoadingScreenDraw(step, flags)); }
void level_load_report() { TRACE_ONLY(F_LEVEL_LOAD_REPORT, cpp_level_load_report()); }
void level_unload(bool leaving_game) { TRACE_ONLY(F_LEVEL_UNLOAD, cpp_level_unload(leaving_game)); }
void party_level_reset(bool leaving_game) { TRACE_ONLY(F_PARTY_LEVEL_RESET, cpp_party_level_reset(leaving_game)); }
void cmd_Give_all_items() { TRACE_ONLY(F_CMD_GIVE_ALL_ITEMS, cpp_cmd_Give_all_items()); }
void state_game_enter() { TRACE_ONLY(F_STATE_GAME_ENTER, cpp_state_game_enter()); }
bool level_load_files() { TRACE_ONLY(F_LEVEL_LOAD_FILES, cpp_level_load_files()); }
void level_load_layers() { TRACE_ONLY(F_LEVEL_LOAD_LAYERS, cpp_level_load_layers()); }
void level_restore_doors() { TRACE_ONLY(F_LEVEL_RESTORE_DOORS, cpp_level_restore_doors()); }
void level_spawn_party() { TRACE_ONLY(F_LEVEL_SPAWN_PARTY, cpp_level_spawn_party()); }
void state_game_leave() { TRACE_ONLY(F_STATE_GAME_LEAVE, cpp_state_game_leave()); }
void party_check_all_dead() { TRACE_ONLY(F_PARTY_CHECK_ALL_DEAD, cpp_party_check_all_dead()); }
void camera_reset_to_player(bool snap) { TRACE_ONLY(F_CAMERA_RESET_TO_PLAYER, cpp_camera_reset_to_player(snap)); }
void combat_mode_set(bool on) { TRACE_ONLY(F_COMBAT_MODE_SET, cpp_combat_mode_set(on)); }
int party_toggle_hold() { TRACE_ONLY(F_PARTY_TOGGLE_HOLD, cpp_party_toggle_hold()); }
void party_select_member(Player *p) { TRACE_ONLY(F_PARTY_SELECT_MEMBER, cpp_party_select_member(p)); }
void party_teleport_to(vector3 *pos, int layer) { TRACE_ONLY(F_PARTY_TELEPORT_TO, cpp_party_teleport_to(pos, layer)); }
void items_reset_for_new_game() { TRACE_ONLY(F_ITEMS_RESET_FOR_NEW_GAME, cpp_items_reset_for_new_game()); }
void cmd_render_3d_obstacles() { TRACE_ONLY(F_CMD_RENDER_3D_OBSTACLES, cpp_cmd_render_3d_obstacles()); }
void cmd_character() { TRACE_ONLY(F_CMD_CHARACTER, cpp_cmd_character()); }
Character *party_member_join(const char *name, int level, bool leader, bool place_at_start, int char_index)
{
    TRACE_ONLY(F_PARTY_MEMBER_JOIN, cpp_party_member_join(name, level, leader, place_at_start, char_index));
}
void cmd_flece() { TRACE_ONLY(F_CMD_FLECE, cpp_cmd_flece()); }
void cmd_jekhar() { TRACE_ONLY(F_CMD_JEKHAR, cpp_cmd_jekhar()); }
void cmd_rosalind() { TRACE_ONLY(F_CMD_ROSALIND, cpp_cmd_rosalind()); }
void help_controls_window_draw(int y) { TRACE_ONLY(F_HELP_CONTROLS_WINDOW_DRAW, cpp_help_controls_window_draw(y)); }
void help_draw_page() { TRACE_ONLY(F_HELP_DRAW_PAGE, cpp_help_draw_page()); }
void state_help_key_handler(int key) { TRACE_ONLY(F_STATE_HELP_KEY_HANDLER, cpp_state_help_key_handler(key)); }
void state_help_enter() { TRACE_ONLY(F_STATE_HELP_ENTER, cpp_state_help_enter()); }
void state_help_frame() { TRACE_ONLY(F_STATE_HELP_FRAME, cpp_state_help_frame()); }
void state_help_leave() { TRACE_ONLY(F_STATE_HELP_LEAVE, cpp_state_help_leave()); }
void experience_parse_level(TextFile *tf, xp_level *level)
{
    TRACE_ONLY(F_EXPERIENCE_PARSE_LEVEL, cpp_experience_parse_level(tf, level));
}
void experience_parse_stat_gain(TextFile *tf, ubyte *value, ubyte *random)
{
    TRACE_ONLY(F_EXPERIENCE_PARSE_STAT_GAIN, cpp_experience_parse_stat_gain(tf, value, random));
}

// ---- The check-mode functions -----------------------------------------------------------------------------------------

void gameplay_update_cursor()
{
    NESTED(F_UPDATE_CURSOR, cpp_gameplay_update_cursor());
    rg_check c;
    rg_begin(&c, &M, F_UPDATE_CURSOR);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, cursor_type);
    rg_snap_save(&snap);
    rs_gameplay_update_cursor();
    rg_snap_mid(&snap);
    M.cpp[F_UPDATE_CURSOR]++;
    cpp_gameplay_update_cursor();
    rg_snap_compare(&snap, &c, true);
    if (rg_end(&c))
        rg_log_diff(&c, "compared calls):%s", c.why);
}

int xp_for_level(int level) { CK_PURE(F_XP_FOR_LEVEL, int, rg_ck_i, rs_gameplay_xp_for_level(level), cpp_xp_for_level(level)); }
bool xp_level_reached(int level, int xp)
{
    CK_PURE(F_XP_LEVEL_REACHED, bool, rg_ck_i, rs_gameplay_xp_level_reached(level, xp), cpp_xp_level_reached(level, xp));
}
float xp_level_skill_cap(int level)
{
    CK_PURE(F_XP_LEVEL_SKILL_CAP, float, rg_ck_f, rs_gameplay_xp_level_skill_cap(level), cpp_xp_level_skill_cap(level));
}
int xp_max_level() { CK_PURE(F_XP_MAX_LEVEL, int, rg_ck_i, rs_gameplay_xp_max_level(), cpp_xp_max_level()); }

void xp_level_up_gains(int species, short *level, float *max_hp, short *max_ap, int *points, int *cap)
{
    NESTED(F_XP_LEVEL_UP_GAINS, cpp_xp_level_up_gains(species, level, max_hp, max_ap, points, cap));
    rg_check c;
    rg_begin(&c, &M, F_XP_LEVEL_UP_GAINS);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "*level", level, sizeof *level);
    rg_snap_add(&snap, "*max_hp", max_hp, sizeof *max_hp);
    rg_snap_add(&snap, "*max_ap", max_ap, sizeof *max_ap);
    rg_snap_add(&snap, "*points", points, sizeof *points);
    rg_snap_add(&snap, "*cap", cap, sizeof *cap);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    rs_gameplay_xp_level_up_gains(species, level, max_hp, max_ap, points, cap);
    rg_snap_mid(&snap);
    M.cpp[F_XP_LEVEL_UP_GAINS]++;
    cpp_xp_level_up_gains(species, level, max_hp, max_ap, points, cap);
    rg_snap_compare(&snap, &c, true);
    if (rg_end(&c))
        rg_log_diff(&c, "compared calls):%s", c.why);
}

#endif // RUST_GAMEPLAY_CHECK

#endif // RUST_GAMEPLAY
