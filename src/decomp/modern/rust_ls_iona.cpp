// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module ls_iona (the Iona, Ikaemosu,
// catacombs and sewers level scripts: game/level_script_ionaext.cpp, _iona_ext2, _ikaemosu, _ikaemosl2, _ikaemosext,
// _ikaemosext2, _ikaemosbottomint, _catacombs, _sewers) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_LS_IONA. Not original code. Notes: src/rust/notes/ls_iona.md.
//
// The public names defined here (the units' own are cpp_<name> under RUST_LS_IONA, include/engine/rust/ls_iona_rust.h):
// - the 25 level_script_table hooks of the ten records. --rust: the Rust export. Check build: the C++ only. They set
//   save flags, open doors, start cutscenes and remarks, move the party and the camera, so they must not run twice
//   (trace-only; their test is the trace test of tools/rust-ls_iona-difftest.mjs and the frame-by-frame comparison of
//   the --rust build against the plain build with [Debug] StateTraceScripts=1);
// - the two pure readers ls_catacombs_lobj_state and ls_sewerboss_golems_dead, called by the C++ and the Rust hooks
//   alike through these names. --rust: the Rust. Check build: compared, the outermost call only (the depth guard):
//   the Rust first, then the C++, the results compared. They write nothing (two_stage_get writes only the two
//   locals; script_npc_is_dead only looks up the script objects), so no snapshot is needed; neither draws rand.
// Every call of the Rust out of the units goes through a shim ls_iona_cb_* below: one statement each.
// Differences go to experimental.log ("rust ls_iona: <name> differs ..."), with counters every 5 s and at exit
// ([Debug] ExperimentalLog=1).
#if defined(RUST_LS_IONA) && !defined(RUST_LS_IONA_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/ls_iona.rs has the callbacks

#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "vsdk/os/timestamp.h"
#include "vsdk/gr/gr.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/localize/localize.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/item_paging.h"
#include "engine/objects/living_entity.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/camera/camera.h"
#include "engine/effects/fx.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "levelscripts/script_internal.h"
#include "engine/rust/ls_iona_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// The layouts and constants the Rust assumes (src/rust/pathfinding/src/ls_iona.rs).
static_assert(sizeof(matrix) == 36, "ls_iona_rust: matrix");
static_assert(sizeof(GameTimer) == 4, "ls_iona_rust: GameTimer");
static_assert(CF_COMBAT_READY == 0x1 && NUM_TENTACLES == 4, "ls_iona_rust: constants");
static_assert(GF_CUTSCENE == 0x20 && GF_CONVERSATION == 0x100, "ls_iona_rust: game_flags bits");

// The units' globals the Rust reads by name (no header, D1400).
extern GameTimer ls_ionaext_elevator_timer;

// ---- The shims (the Rust's calls out of the units) ------------------------------------------------------------------

extern "C" int ls_iona_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }
extern "C" const char *ls_iona_cb_xstr(int id) { return localize_strings[id]; }
extern "C" const char *ls_iona_cb_level_script_name() { return level_script_name; }
extern "C" const char *ls_iona_cb_level_prev_filename() { return level_prev_filename; }
#ifndef RUST_LS_IONA_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" int ls_iona_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
extern "C" void ls_iona_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }
extern "C" int ls_iona_cb_music_find_by_name(const char *name) { return music_find_by_name(name); }
extern "C" void ls_iona_cb_music_play(int index, bool loop) { music_play(index, loop); }
extern "C" void ls_iona_cb_music_stop(int fade_ms) { music_stop(fade_ms); }
extern "C" void ls_iona_cb_game_stage_set(int stage) { game_stage_set(stage); }
extern "C" int ls_iona_cb_game_stage_get() { return game_stage_get(); }
extern "C" void ls_iona_cb_snow_start() { snow_start(); }
extern "C" void ls_iona_cb_npc_set_disabled(const char *name, bool disabled) { script_npc_set_disabled(name, disabled); }
extern "C" void ls_iona_cb_npc_goto_label(const char *name, int label) { script_npc_goto_label(name, label); }
extern "C" bool ls_iona_cb_npc_near_player(const char *name, float dist) { return script_npc_near_player(name, dist); }
extern "C" bool ls_iona_cb_npc_is_dead(const char *name) { return script_npc_is_dead(name); }
extern "C" void ls_iona_cb_npc_drop_loot(const char *name) { script_npc_drop_loot(name); }
extern "C" void ls_iona_cb_npc_send_go(const char *name) { script_npc_send_go(name); }
extern "C" void ls_iona_cb_npc_talk(const char *name) { script_npc_talk(name); }
extern "C" bool ls_iona_cb_player_near_navpoint(const char *name, float dist) { return script_player_near_navpoint(name, dist); }
extern "C" bool ls_iona_cb_navpoint_get_position(const char *name, vector3 *pos, matrix *orient) { return navpoint_get_position(name, pos, orient); }
#endif
extern "C" void ls_iona_cb_camera_cut_to_view_stub(vector3 *pos, matrix *orient, float distance, float a, float b) { game_camera.cut_to_view_stub(pos, orient, distance, a, b); }
#ifndef RUST_LS_IONA_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void ls_iona_cb_camera_set_target_cur_character() { game_camera.set_target(cur_character); }
extern "C" void ls_iona_cb_camera_snap_to_target(bool update_target, bool full) { game_camera.snap_to_target(update_target, full); }
extern "C" void ls_iona_cb_camera_set_mode(int mode) { game_camera.set_mode(mode); }
extern "C" void ls_iona_cb_play_cutscene(const char *name, void (*done)()) { script_play_cutscene(name, done); }
extern "C" Character *ls_iona_cb_party_member_join(const char *name, int level, bool leader, bool place, int index) { return party_member_join(name, level, leader, place, index); }
#endif
extern "C" item_info *ls_iona_cb_character_equipment(Character *c, int slot) { return c->equipment[slot]; }
extern "C" int ls_iona_cb_item_type_index(item_info *item) { return item->type - item_types; }
#ifndef RUST_LS_IONA_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" int ls_iona_cb_item_page_in(int type, int slot, int unused) { return item_page_in(type, slot, unused); }
extern "C" int ls_iona_cb_set_topic_available(const char *speaker, const char *topic, bool available) { return conversation_db.set_topic_available(speaker, topic, available); }
extern "C" void ls_iona_cb_disable_player_input() { script_disable_player_input(); }
extern "C" void ls_iona_cb_enable_player_input() { script_enable_player_input(); }
extern "C" void ls_iona_cb_timer_invalidate(GameTimer *t) { t->invalidate(); }
extern "C" bool ls_iona_cb_timer_valid(GameTimer *t) { return t->valid(); }
extern "C" bool ls_iona_cb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
extern "C" void ls_iona_cb_timer_set_timeout(GameTimer *t, int ms) { t->SetTimeout(ms); }
extern "C" void ls_iona_cb_gr_fade_out(int ms) { gr_fade_out(ms); }
extern "C" void ls_iona_cb_gr_fade_in(int ms) { gr_fade_in(ms); }
extern "C" float ls_iona_cb_gr_get_fade_level() { return gr_get_fade_level(); }
#endif
extern "C" void ls_iona_cb_set_level_entry_point(int entry) { level_entry_point = entry; }
#ifndef RUST_LS_IONA_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void ls_iona_cb_place_party_at_starts() { script_place_party_at_starts(); }
extern "C" int ls_iona_cb_party_count_item_by_name(const char *name) { return party_count_item_by_name(name); }
extern "C" void ls_iona_cb_party_member_say(const char *name, const char *text, float time) { script_party_member_say(name, text, time); }
extern "C" void ls_iona_cb_party_gain_xp(int xp) { script_party_gain_xp(xp); }
extern "C" void ls_iona_cb_door_apply_saved_state(const char *name, bool open) { door_apply_saved_state(name, open); }
extern "C" void ls_iona_cb_trigger_set_script_use(const char *name, const char *script) { level_trigger_set_script_use(name, script); }
extern "C" void ls_iona_cb_trigger_set_exit(const char *name, const char *script) { level_trigger_set_exit(name, script); }
extern "C" void ls_iona_cb_trigger_set_script_use_by_refname(const char *ref_name) { level_trigger_set_script_use_by_refname(ref_name); }
extern "C" void ls_iona_cb_trigger_set_exit_by_refname(const char *ref_name) { level_trigger_set_exit_by_refname(ref_name); }
extern "C" void ls_iona_cb_trigger_trip_cur_character(int *out_id, int *out_index) { level_trigger_trip(cur_character, out_id, out_index); }
extern "C" void ls_iona_cb_hud_show_message(const char *text) { hud_show_message(text); }
#endif
extern "C" void ls_iona_cb_set_titus_combat_enabled(bool on) { titus_combat_enabled = on; }
#ifndef RUST_LS_IONA_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" int ls_iona_cb_lobj_find_by_name(const char *name) { return lobj_find_by_name(name); }
#endif
extern "C" lobj *ls_iona_cb_lobj_at(int index) { return &lobjs[index]; }
#ifndef RUST_LS_IONA_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" lobj *ls_iona_cb_lobj_from_index(int index) { return lobj_from_index(index); }
#endif
extern "C" vector3 *ls_iona_cb_lobj_pos(lobj *l) { return &l->pos; }
#ifndef RUST_LS_IONA_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void ls_iona_cb_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }
extern "C" int ls_iona_cb_fx_create_world(const char *effect, bool flag) { return fx_create_world(effect, flag); }
#endif
extern "C" vector3 *ls_iona_cb_obj_pos_from_handle(int handle) { return &obj_from_handle(handle)->pos; }
#ifndef RUST_LS_IONA_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" int ls_iona_cb_avoid_spline_create(avoid_spline_def *def) { return avoid_spline_create(def); }
extern "C" void ls_iona_cb_avoid_spline_free(int index) { avoid_spline_free(index); }
#endif
extern "C" void ls_iona_cb_empty_frame_hook_40acc0() { empty_frame_hook_40acc0(); }
#ifndef RUST_LS_IONA_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void ls_iona_cb_tentacle_beast_battle_update() { tentacle_beast_battle_update(); }
#endif
extern "C" void ls_iona_cb_tentacle_begin_sink(int i, int ms) { tentacle_begin_sink(&tentacle_beast_tentacles[i], ms); }
extern "C" Character *ls_iona_cb_tentacle_character(int i) { return tentacle_beast_tentacles[i].character; }
extern "C" void ls_iona_cb_character_or_flags(Character *c, unsigned flags) { c->flags |= flags; }
#ifndef RUST_LS_IONA_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void ls_iona_cb_character_go_idle(Character *c) { c->ai.go_idle(); }
#endif
extern "C" void ls_iona_cb_character_clear_prop_tag(Character *c) { c->prop_tag = 0; }
extern "C" Player *ls_iona_cb_party_first() { return party_list.next; }
extern "C" Player *ls_iona_cb_party_next(Player *p) { return p->next; }
extern "C" Player *ls_iona_cb_party_sentinel() { return &party_list; }
#ifndef RUST_LS_IONA_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" Character *ls_iona_cb_player_character(Player *p) { return living_from_handle(p->handle); }
#endif
extern "C" int ls_iona_cb_action_kind(dialogue_action *a) { return a->kind; }
extern "C" const char *ls_iona_cb_action_name(dialogue_action *a) { return a->name; }
#ifndef RUST_LS_IONA_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" bool ls_iona_cb_catacombs_lobj_state(const char *name) { return ls_catacombs_lobj_state(name); }
extern "C" bool ls_iona_cb_sewerboss_golems_dead() { return ls_sewerboss_golems_dead(); }
#endif

// ---- The counters' names (the Rust's C_* order) ----------------------------------------------------------------------

static const char *const fn_names[RS_LS_IONA_FUNCTIONS] = {
    // ionaext
    "ionaext_init", "ionaext_frame", "iona_ext_flag_chick_cam", "iona_ext_played_intro", "ionaext_nar_iona_cs_end",
    "iona_ext_flag_sweep", "iona_ext_flag_wood_cam", "iona_ext_found_rosalind", "ionaext_rosl_intro_cs_end",
    "ionaext_fade_place_party_frame", "ionaext_action",
    // iona_ext2
    "ionaext02_init", "ionaext02_frame", "ionaext02_luminar_intro_cs_end", "ionaext02_luminar_death_cs_end",
    "ionaext02_rosalind_remark",
    // ikaemosu
    "ikaemostopint_init", "ikaemostopint_frame", "ikaemostopint_main_door", "ikaemos_found_boss",
    "ikaemos_pking_intro_cs_end", "ikaemos_boss_killed", "ikaemostopint_use",
    // ikaemosl2
    "ikaemosbottomint2_init", "ikaemosbottomint2_frame", "ikaemosbottomint2_titus_intro_cs_end",
    "ikaemosbottomint2_titus_death_cs_end", "ikaemosbottomint2_jekhar_remark",
    // ikaemosext, ikaemosext2, ikaemosbottomint
    "ikaemosext_init", "ikaemosext_frame", "ikaemosext2_init", "ikaemosext2_frame", "ikaemosbottomint_init",
    // catacombs
    "catacombs_init", "ball1_used", "ball2_used", "catacombs_boss_dead", "catacombs_frame", "catacombs_statues_comment",
    "catacombs_bones_comment", "catacombs_way_comment", "maindoor_open", "catacombs_iona_comment",
    "catacombs_sync_object_positions", "carados_cutscene", "carados_intro_cs_end", "catacombs_lobj_state",
    "catacombs_use",
    // sewers
    "sewer_init", "sewerboss_init", "sewerboss_leave", "sewer_frame", "sewer_flag_scene_a", "sewer_flag_found_crate",
    "sewers_crate_comment", "sewers_different_comment", "sewers_passage_comment", "sewers_doll_comment",
    "sewers_where_comment", "sewers_smell_comment", "sewerboss_frame", "sewerboss_golems_dead", "sewer_found_tb",
    "sewer_tb_intro_cs_end", "sewer_create_avoid_spline", "sewer_use", "sewer_action",
};
enum {
    K_IONAEXT_INIT = 0, K_IONAEXT_FRAME = 1, K_IONAEXT_ACTION = 10, K_IONAEXT02_INIT = 11, K_IONAEXT02_FRAME = 12,
    K_IKTOP_INIT = 16, K_IKTOP_FRAME = 17, K_IKTOP_USE = 22, K_IKBOT2_INIT = 23, K_IKBOT2_FRAME = 24,
    K_IKEXT_INIT = 28, K_IKEXT_FRAME = 29, K_IKEXT2_INIT = 30, K_IKEXT2_FRAME = 31, K_IKBOT_INIT = 32,
    K_CAT_INIT = 33, K_CAT_FRAME = 37, K_CAT_LOBJ_STATE = 46, K_CAT_USE = 47,
    K_SEWER_INIT = 48, K_SEWERBOSS_INIT = 49, K_SEWERBOSS_LEAVE = 50, K_SEWER_FRAME = 51, K_SEWERBOSS_FRAME = 60,
    K_SEWERBOSS_GOLEMS_DEAD = 61, K_SEWER_USE = 65, K_SEWER_ACTION = 66,
};
static unsigned char fn_checked[RS_LS_IONA_FUNCTIONS];   // 1 for the two compared readers (set below)
static struct fn_checked_init {
    fn_checked_init() { fn_checked[K_CAT_LOBJ_STATE] = fn_checked[K_SEWERBOSS_GOLEMS_DEAD] = 1; }
} fn_checked_init_;
RG_COUNTERS(RS_LS_IONA_FUNCTIONS);
RG_MODULE(M, "ls_iona", RS_LS_IONA_FUNCTIONS, fn_names, rs_ls_iona_counters, fn_checked);

// ---- The public names ------------------------------------------------------------------------------------------------

#ifndef RUST_LS_IONA_CHECK

void ls_ionaext_init() { rs_ls_iona_ls_ionaext_init(); }
void ls_ionaext_frame() { rs_ls_iona_ls_ionaext_frame(); }
void ls_ionaext_action(dialogue_action *action) { rs_ls_iona_ls_ionaext_action(action); }
void ls_ionaext02_init() { rs_ls_iona_ls_ionaext02_init(); }
void ls_ionaext02_frame() { rs_ls_iona_ls_ionaext02_frame(); }
void ls_ikaemostopint_init() { rs_ls_iona_ls_ikaemostopint_init(); }
void ls_ikaemostopint_frame() { rs_ls_iona_ls_ikaemostopint_frame(); }
char ls_ikaemostopint_use(const char *name) { return rs_ls_iona_ls_ikaemostopint_use(name); }
void ls_ikaemosbottomint2_init() { rs_ls_iona_ls_ikaemosbottomint2_init(); }
void ls_ikaemosbottomint2_frame() { rs_ls_iona_ls_ikaemosbottomint2_frame(); }
void ls_ikaemosext_init() { rs_ls_iona_ls_ikaemosext_init(); }
void ls_ikaemosext_frame() { rs_ls_iona_ls_ikaemosext_frame(); }
void ls_ikaemosext2_init() { rs_ls_iona_ls_ikaemosext2_init(); }
void ls_ikaemosext2_frame() { rs_ls_iona_ls_ikaemosext2_frame(); }
void ls_ikaemosbottomint_init() { rs_ls_iona_ls_ikaemosbottomint_init(); }
void ls_catacombs_init() { rs_ls_iona_ls_catacombs_init(); }
void ls_catacombs_frame() { rs_ls_iona_ls_catacombs_frame(); }
char ls_catacombs_use(const char *name) { return rs_ls_iona_ls_catacombs_use(name); }
bool ls_catacombs_lobj_state(const char *name) { return rs_ls_iona_ls_catacombs_lobj_state(name); }
void ls_sewer_init() { rs_ls_iona_ls_sewer_init(); }
void ls_sewerboss_init() { rs_ls_iona_ls_sewerboss_init(); }
void ls_sewerboss_leave() { rs_ls_iona_ls_sewerboss_leave(); }
void ls_sewer_frame() { rs_ls_iona_ls_sewer_frame(); }
void ls_sewerboss_frame() { rs_ls_iona_ls_sewerboss_frame(); }
bool ls_sewerboss_golems_dead() { return rs_ls_iona_ls_sewerboss_golems_dead(); }
char ls_sewer_use(const char *name) { return rs_ls_iona_ls_sewer_use(name); }
void ls_sewer_action(dialogue_action *action) { rs_ls_iona_ls_sewer_action(action); }

#else // RUST_LS_IONA_CHECK

// Trace-only: the C++ alone.
void ls_ionaext_init() { RG_TRACE_ONLY(&M, K_IONAEXT_INIT, cpp_ls_ionaext_init()); }
void ls_ionaext_frame() { RG_TRACE_ONLY(&M, K_IONAEXT_FRAME, cpp_ls_ionaext_frame()); }
void ls_ionaext_action(dialogue_action *action) { RG_TRACE_ONLY(&M, K_IONAEXT_ACTION, cpp_ls_ionaext_action(action)); }
void ls_ionaext02_init() { RG_TRACE_ONLY(&M, K_IONAEXT02_INIT, cpp_ls_ionaext02_init()); }
void ls_ionaext02_frame() { RG_TRACE_ONLY(&M, K_IONAEXT02_FRAME, cpp_ls_ionaext02_frame()); }
void ls_ikaemostopint_init() { RG_TRACE_ONLY(&M, K_IKTOP_INIT, cpp_ls_ikaemostopint_init()); }
void ls_ikaemostopint_frame() { RG_TRACE_ONLY(&M, K_IKTOP_FRAME, cpp_ls_ikaemostopint_frame()); }
char ls_ikaemostopint_use(const char *name) { RG_TRACE_ONLY(&M, K_IKTOP_USE, cpp_ls_ikaemostopint_use(name)); }
void ls_ikaemosbottomint2_init() { RG_TRACE_ONLY(&M, K_IKBOT2_INIT, cpp_ls_ikaemosbottomint2_init()); }
void ls_ikaemosbottomint2_frame() { RG_TRACE_ONLY(&M, K_IKBOT2_FRAME, cpp_ls_ikaemosbottomint2_frame()); }
void ls_ikaemosext_init() { RG_TRACE_ONLY(&M, K_IKEXT_INIT, cpp_ls_ikaemosext_init()); }
void ls_ikaemosext_frame() { RG_TRACE_ONLY(&M, K_IKEXT_FRAME, cpp_ls_ikaemosext_frame()); }
void ls_ikaemosext2_init() { RG_TRACE_ONLY(&M, K_IKEXT2_INIT, cpp_ls_ikaemosext2_init()); }
void ls_ikaemosext2_frame() { RG_TRACE_ONLY(&M, K_IKEXT2_FRAME, cpp_ls_ikaemosext2_frame()); }
void ls_ikaemosbottomint_init() { RG_TRACE_ONLY(&M, K_IKBOT_INIT, cpp_ls_ikaemosbottomint_init()); }
void ls_catacombs_init() { RG_TRACE_ONLY(&M, K_CAT_INIT, cpp_ls_catacombs_init()); }
void ls_catacombs_frame() { RG_TRACE_ONLY(&M, K_CAT_FRAME, cpp_ls_catacombs_frame()); }
char ls_catacombs_use(const char *name) { RG_TRACE_ONLY(&M, K_CAT_USE, cpp_ls_catacombs_use(name)); }
void ls_sewer_init() { RG_TRACE_ONLY(&M, K_SEWER_INIT, cpp_ls_sewer_init()); }
void ls_sewerboss_init() { RG_TRACE_ONLY(&M, K_SEWERBOSS_INIT, cpp_ls_sewerboss_init()); }
void ls_sewerboss_leave() { RG_TRACE_ONLY(&M, K_SEWERBOSS_LEAVE, cpp_ls_sewerboss_leave()); }
void ls_sewer_frame() { RG_TRACE_ONLY(&M, K_SEWER_FRAME, cpp_ls_sewer_frame()); }
void ls_sewerboss_frame() { RG_TRACE_ONLY(&M, K_SEWERBOSS_FRAME, cpp_ls_sewerboss_frame()); }
char ls_sewer_use(const char *name) { RG_TRACE_ONLY(&M, K_SEWER_USE, cpp_ls_sewer_use(name)); }
void ls_sewer_action(dialogue_action *action) { RG_TRACE_ONLY(&M, K_SEWER_ACTION, cpp_ls_sewer_action(action)); }

// Compared: the Rust first, then the C++; the C++ result is returned.
bool ls_catacombs_lobj_state(const char *name)
{
    RG_NESTED(&M, K_CAT_LOBJ_STATE, cpp_ls_catacombs_lobj_state(name));
    rg_check k;
    rg_begin(&k, &M, K_CAT_LOBJ_STATE);
    bool r = rs_ls_iona_ls_catacombs_lobj_state(name);
    M.cpp[K_CAT_LOBJ_STATE]++;
    bool v = cpp_ls_catacombs_lobj_state(name);
    rg_ck_i(&k, "result", r, v);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s name %s", k.why, name ? name : "(null)");
    return v;
}
bool ls_sewerboss_golems_dead()
{
    RG_NESTED(&M, K_SEWERBOSS_GOLEMS_DEAD, cpp_ls_sewerboss_golems_dead());
    rg_check k;
    rg_begin(&k, &M, K_SEWERBOSS_GOLEMS_DEAD);
    bool r = rs_ls_iona_ls_sewerboss_golems_dead();
    M.cpp[K_SEWERBOSS_GOLEMS_DEAD]++;
    bool v = cpp_ls_sewerboss_golems_dead();
    rg_ck_i(&k, "result", r, v);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

#endif // RUST_LS_IONA_CHECK

// For tools/rust-ls_iona-difftest.mjs: the totals of the comparisons, and the C++ calls of a function.
extern "C" void rs_ls_iona_check_totals(unsigned long long *checks, unsigned long long *diffs)
{
    *checks = *diffs = 0;
    for (int f = 0; f < RS_LS_IONA_FUNCTIONS; f++) {
        *checks += fn_checks[f];
        *diffs += fn_diffs[f];
    }
}

// ---- The counters' report (both modes; engine/rust/rust_glue.h) ------------------------------------------------------

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_LS_IONA_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static void rust_ls_iona_report(const char *when)
{
    char extra[160];
    snprintf(extra, sizeof extra, "; events: Catacombs ball object not found %llu", rs_ls_iona_counters[RS_LS_IONA_FUNCTIONS]);
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void rust_ls_iona_atexit() { rust_ls_iona_report("at exit"); }

void rust_ls_iona_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_ls_iona_atexit)) {
    case 1:
        if (check_build)
            exp_log("rust ls_iona: check mode (--rust-check): the readers ls_catacombs_lobj_state and ls_sewerboss_golems_dead "
                    "run the Rust and the C++ and compare; the 25 hooks run the C++ only");
        else
            exp_log("rust ls_iona: --rust: the Iona, Ikaemosu, catacombs and sewers level scripts (67 functions) run in Rust");
        break;
    case 2:
        rust_ls_iona_report("5 s");
        break;
    }
}
#else
void rust_ls_iona_frame() {}
#endif // FIXED_BUILD

void rust_ls_iona_level_loaded() {}

#endif // RUST_LS_IONA
