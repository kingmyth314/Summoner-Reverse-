// harness_rust.h - the Rust port, round 6 (2026-12-16): the test harness (modern/agent.cpp, modern/repro.cpp) in Rust
// (src/rust/pathfinding/src/harness.rs), RUST_HARNESS. Not original code. Notes: src/rust/notes/harness.md.
//
// The data stays C++'s. The Rust reads it through one table of field descriptors, rs_harness_fields[], that the glue
// (modern/rust_harness.cpp) fills from this list at compile time: for each entry the compiler's offsetof (or the
// global's address), the field's size and its kind (signed, unsigned, float, pointer, bool, other), so the Rust reads
// every field with the C++'s own conversion and no offset is written by hand. The Rust holds the same names in the
// same order (harness/fields.rs) and checks them against this table's names at start; a mismatch turns the Rust
// harness off with a log line.
//
//   F(NAME, Type, member)   offset of member in Type (nested members and [0] allowed)
//   G(NAME, global)         address of a global
//   S(NAME, Type)           sizeof(Type) (array strides)
//   K(NAME, value)          an integer constant
#pragma once

// clang-format off
#define HARNESS_FIELDS(F, G, S, K) \
    /* the frame, clocks, state */ \
    G(G_EXP_FRAME, exp_repro_frame) G(G_EXP_EPOCHS, exp_repro_epochs) G(G_EXP_VIRTUAL, exp_repro_virtual) \
    G(G_EXP_DT, exp_repro_dt) G(G_EXP_TICKER_BASE, exp_repro_ticker_base) \
    G(G_EXP_REALTIME_BASE, exp_repro_realtime_base) G(G_EXP_UNPAUSED_BASE, exp_repro_unpaused_base) \
    G(G_EXP_TICK_HOOK, exp_repro_tick_hook) G(G_EXP_EPOCH_HOOK, exp_repro_epoch_hook) \
    G(G_TICKER, Timestamp_ticker) G(G_REALTIME_TICKER, Timestamp_realtime_ticker) \
    G(G_UNPAUSED, milliseconds_unpaused) G(G_STATE, gameseq_state_cur) G(G_SCREEN, interface_cur_screen) \
    G(G_GAME_FLAGS, game_flags) K(K_GF_CUTSCENE, GF_CUTSCENE) G(G_LEVEL_TIME, level_time) G(G_FPS, fps) \
    G(G_MAIN_WND_ACTIVE, is_main_wnd_active) \
    /* the characters */ \
    G(G_LIVING_LIST, living_list) G(G_CUR_CHARACTER, cur_character) G(G_CUR_SUMMON, cur_summon) \
    F(CH_LIVE_NEXT, Character, live_next) F(CH_HANDLE, Character, handle) F(CH_TYPE, Character, type) \
    F(CH_NAME, Character, name) F(CH_POS, Character, pos.x) F(CH_ORIENT, Character, orient) F(CH_HP, Character, hp) \
    F(CH_AP, Character, ap) F(CH_FLAGS, Character, flags) F(CH_LAYER, Character, layer) \
    F(CH_CUR_ANIM, Character, cur_anim) F(CH_VELOCITY, Character, velocity.x) \
    F(CH_FORWARD_SPEED, Character, forward_speed) F(CH_OBJ_FLAGS, Character, obj_flags) \
    F(CH_LAST_POS, Character, last_pos.x) F(CH_LEVEL, Character, level) F(CH_XP, Character, xp) \
    F(CH_TEAM, Character, team) F(CH_BASE_MAX_HP, Character, base_max_hp) F(CH_BASE_MAX_AP, Character, base_max_ap) \
    F(CH_HIT_BY_PARTY, Character, hit_by_party) F(CH_TIMER2EC, Character, timer2ec.value) \
    F(CH_EQUIPMENT, Character, equipment[0]) K(K_CF_HIDDEN, CF_HIDDEN) K(K_CF_DEAD, CF_DEAD) \
    K(K_CF_SUMMONLIKE, CF_SUMMONLIKE) \
    /* the AI record (Character::ai) */ \
    F(AI_MODE, Character, ai.mode) F(AI_SUBMODE, Character, ai.submode) F(AI_PREV_MODE, Character, ai.prev_mode) \
    F(AI_PREV_SUBMODE, Character, ai.prev_submode) F(AI_PENDING_MODE, Character, ai.pending_mode) \
    F(AI_PENDING_SUBMODE, Character, ai.pending_submode) F(AI_COMBAT_STYLE, Character, ai.combat_style) \
    F(AI_PRIORITY, Character, ai.priority) F(AI_FLAGS, Character, ai.flags) F(AI_TARGET, Character, ai.target) \
    F(AI_PREV_TARGET, Character, ai.prev_target) F(AI_APPROACH_POS, Character, ai.approach_pos.x) \
    F(AI_APPROACH_LAYER, Character, ai.approach_layer) F(AI_ATTACK_RANGE, Character, ai.attack_range) \
    F(AI_UNK48, Character, ai._unk48) F(AI_CAST_POINT, Character, ai.cast_point.x) \
    F(AI_CAST_ARG, Character, ai.cast_arg) F(AI_WANDER_RADIUS, Character, ai.wander_radius) \
    F(AI_UNK7C, Character, ai._unk7c) F(AI_MODE_TARGET, Character, ai.mode_target) \
    F(AI_CUR_GOAL, Character, ai.cur_goal) F(AI_EMERGE_MOVE, Character, ai.emerge_move) \
    F(AI_DISABLE_MS, Character, ai.disable_ms) F(AI_PATH_STARTED, Character, ai.path_started) \
    F(AI_PATH_STEP, Character, ai.path_step) F(AI_PATH_FLAGS, Character, ai.path_flags) \
    F(AI_PATH_START, Character, ai.path_start.x) F(AI_TIMER, Character, ai.timer.value) \
    F(AI_TIMER30, Character, ai.timer30.value) F(AI_TIMER3C, Character, ai.timer3c.value) \
    F(AI_TIMER40, Character, ai.timer40.value) F(AI_TIMER44, Character, ai.timer44.value) \
    F(AI_TIMER19C, Character, ai.timer19c.value) F(AI_DISABLE_TIMER, Character, ai.disable_timer.value) \
    F(AI_PERCEPTION_TIMER, Character, ai.perception_timer.value) F(AI_TIMER224, Character, ai.timer224.value) \
    F(AI_PATH_TIMER_A, Character, ai.path_timer_a.value) F(AI_PATH_TIMER_B, Character, ai.path_timer_b.value) \
    F(AI_GOALS, Character, ai.goals[0]) S(S_AI_GOAL, ai_goal) F(GOAL_TYPE, ai_goal, type) \
    F(GOAL_FLAGS, ai_goal, flags) F(GOAL_ID, ai_goal, id) F(GOAL_TIME, ai_goal, time) \
    F(GOAL_PRIORITY, ai_goal, priority) F(GOAL_POS, ai_goal, pos.x) F(GOAL_LAYER, ai_goal, layer) \
    F(GOAL_SPELL, ai_goal, spell) F(GOAL_TARGET, ai_goal, target) F(GOAL_ARG, ai_goal, arg) \
    F(AI_ATTACK_POINT_USERS, Character, ai.attack_point_users[0]) F(AI_TRAVEL_DEST, Character, ai.travel_dest.x) \
    /* the combat record (Character::combat) */ \
    F(CB_TARGET, Character, combat.target) F(CB_TIMER, Character, combat.timer) F(CB_STATE, Character, combat.state) \
    F(CB_MOVE_VARIANT, Character, combat.move_variant) F(CB_CHAIN_LEARN, Character, combat.chain_learn) \
    F(CB_CHAIN_COUNT, Character, combat.chain_count) F(CB_CHAIN_INDEX, Character, combat.chain_index) \
    F(CB_LAST_CHAIN_SKILL, Character, combat.last_chain_skill) F(CB_ATTACK_TURN, Character, combat.attack_turn) \
    F(CB_ANIM, Character, combat.anim) F(CB_CHAIN_SKILL, Character, combat.chain_skill) \
    F(CB_SKILL, Character, combat.skill) F(CB_HITS, Character, combat.hits) \
    F(CB_FLINCH_ANIM, Character, combat.flinch_anim) F(CB_POS_MOD, Character, combat.pos_mod) \
    F(CB_COOLDOWN, Character, combat.cooldown) F(CB_BACKSTAB_FULL, Character, combat.backstab_full) \
    /* the status slots */ \
    F(CH_STATUS, Character, status[0]) S(S_STATUS, status_effect) K(K_NUM_STATUS, NUM_STATUS_EFFECTS) \
    F(ST_KIND, status_effect, kind) F(ST_TIMER, status_effect, timer.value) F(ST_FX, status_effect, fx) \
    F(ST_SOURCE, status_effect, source) F(ST_ITEM, status_effect, item) F(ST_SPELL, status_effect, spell) \
    F(ST_TICK_TIMER, status_effect, tick_timer.value) F(ST_TICK_MS, status_effect, tick_ms) \
    F(ST_VALUE, status_effect, value) \
    /* items */ \
    G(G_ITEM_TYPES, item_types) S(S_ITEM_TYPE, ItemType) F(IT_NAME, ItemType, name) F(IT_FLAGS, ItemType, flags) \
    F(II_TYPE, item_info, type) F(II_CHARGES, item_info, charges) G(G_PARTY_GOLD, party_gold) \
    G(G_PARTY_INV_COUNT, party_inventory_count) G(G_PARTY_INV, party_inventory) \
    S(S_PARTY_INV, party_inventory_entry) F(PI_COUNT, party_inventory_entry, count) \
    F(PI_ITEM, party_inventory_entry, item) \
    /* the other objects */ \
    G(G_OBJ_ACTIVE_LIST, obj_active_list) F(OB_NEXT, obj, next) F(OB_HANDLE, obj, handle) F(OB_TYPE, obj, type) \
    F(OB_POS, obj, pos.x) F(OB_ORIENT, obj, orient) F(OB_OBJ_FLAGS, obj, obj_flags) \
    F(CT_NUM_ITEMS, container, num_items) F(CT_ITEMS, container, items[0]) K(K_MAX_CONTAINER_ITEMS, MAX_CONTAINER_ITEMS) \
    F(IO_ITEM, item_obj, item) F(IO_COUNT, item_obj, count) \
    /* spells */ \
    G(G_SPELL_MISSILES, spell_missiles) S(S_SPELL_MISSILE, spell_missile) K(K_MAX_SPELL_MISSILES, MAX_SPELL_MISSILES) \
    F(SM_HANDLE, spell_missile, handle) F(SM_POS, spell_missile, pos.x) F(SM_ORIENT, spell_missile, orient) \
    G(G_SPELL_EFFECTS, spell_effects) S(S_SPELL_EFFECT, spell_effect) K(K_MAX_SPELL_EFFECTS, MAX_SPELL_EFFECTS) \
    F(SE_DATA, spell_effect, data[0]) \
    G(G_CAST_TRACKS, cast_effect_tracks) S(S_CAST_TRACK, cast_effect_track) \
    K(K_MAX_CAST_TRACKS, MAX_CAST_EFFECT_TRACKS) F(CTR_SPELL, cast_effect_track, spell) \
    F(CTR_HANDLE, cast_effect_track, handle) F(CTR_TIME, cast_effect_track, time) \
    G(G_SPELL_COOLDOWNS, spell_cooldowns) S(S_SPELL_COOLDOWN, spell_cooldown) \
    K(K_MAX_SPELL_COOLDOWNS, MAX_SPELL_COOLDOWNS) F(SC_HANDLE, spell_cooldown, handle) \
    F(SC_SPELL, spell_cooldown, spell) F(SC_TIMER, spell_cooldown, timer.value) \
    G(G_SPELL_GLOBAL_TIMERS, spell_global_timers) S(S_GAMETIMER, GameTimer) F(GT_VALUE, GameTimer, value) \
    /* the save's story state */ \
    G(G_SAVEGAME, savegame_state) F(SG_VISIT_COUNTS, savegame, visit_counts) F(SG_LEVELS, savegame, levels[0]) \
    S(S_SG_LEVEL, savegame_level_data) F(SG_CONVERSATIONS, savegame, conversations[0][0]) \
    S(S_SG_SECTION, savegame_section) F(SG_QUEST_FLAGS, savegame, quest_flags) F(SG_TWO_STAGE, savegame, two_stage) \
    F(SG_LEVEL_ITEM_HASHES, savegame, level_item_hashes) F(SG_MAP_LABELS, savegame, map_labels) \
    K(K_SG_NUM_LEVELS, SAVEGAME_NUM_LEVELS) K(K_SG_NUM_SLOTS, SAVEGAME_NUM_SLOTS) \
    F(LD_DATA, savegame_level_data, data) F(LD_NUM_FLAGS, savegame_level_data, num_flags) \
    F(LD_NUM_BITS, savegame_level_data, num_bits) F(LD_NUM_INTS, savegame_level_data, num_ints) \
    F(LD_NUM_FLOATS, savegame_level_data, num_floats) F(LD_SIZE, savegame_level_data, size) \
    F(SS_DATA, savegame_section, data) F(SS_SIZE, savegame_section, size) \
    G(G_CUR_LEVEL_INDEX, cur_level_index) G(G_FLECE_JOINED, flece_joined) G(G_JEKHAR_JOINED, jekhar_joined) \
    G(G_ROSALIND_JOINED, rosalind_joined) G(G_LS_EVENT_ACTIVE, level_script_event_active) \
    G(G_EXIT_BLOCK_FLAGS, level_exit_block_flags) G(G_GAME_FROZEN, game_frozen) \
    /* the level: script objects, triggers, doors, level objects */ \
    G(G_SO_COUNT, script_object_count) G(G_SCRIPT_OBJECTS, script_objects) S(S_SCRIPT_OBJECT, script_object) \
    K(K_MAX_SCRIPT_OBJECTS, MAX_SCRIPT_OBJECTS) F(SO_END_MODE, script_object, end_mode) \
    F(SO_NUM_ACTIONS, script_object, num_actions) F(SO_CUR_ACTION, script_object, cur_action) \
    F(SO_HANDLE, script_object, handle) F(SO_SUSPENDED, script_object, suspended) F(SO_HIDDEN, script_object, hidden) \
    F(SO_TRIGGER_LEVEL, script_object, trigger_level) F(SO_TIMER, script_object, timer.value) \
    F(SO_ACTIONS, script_object, actions[0]) S(S_SO_ACTION, script_action) F(SA_TYPE, script_action, type) \
    F(SA_ARG0C, script_action, arg0c) F(SA_ARG10, script_action, arg10) F(SA_FLAG14, script_action, flag14) \
    F(SO_PATH, script_object, path) F(SO_TRIGGER, script_object, trigger) \
    G(G_TRIGGER_COUNT, level_trigger_count) G(G_TRIGGERS, level_triggers) S(S_TRIGGER, level_trigger) \
    K(K_MAX_TRIGGERS, MAX_LEVEL_TRIGGERS) K(K_TRIGGER_TRIPPED, LEVEL_TRIGGER_TRIPPED) \
    F(TR_FLAGS, level_trigger, flags) F(TR_TYPE, level_trigger, type) F(TR_NAV, level_trigger, nav) \
    F(TR_RADIUS, level_trigger, radius) F(TR_PATH, level_trigger, path) F(TR_NAME, level_trigger, name) \
    F(NAV_POS, navpoint, pos.x) F(NAV_LAYER, navpoint, layer) F(NP_POINTS, s3d_named_path, points) \
    F(NP_COUNT, s3d_named_path, count) \
    G(G_NUM_DOORS, num_doors) G(G_DOORS, doors) S(S_DOOR, door_info) F(DR_STATE, door_info, state) \
    F(DR_TIMER, door_info, timer.value) F(DR_LOCK, door_info, lock) F(DR_LOBJ_INDEX, door_info, lobj_index) \
    F(DR_NAMED_PATH, door_info, named_path) \
    F(DR_FLOOR_POINT, door_info, _unk48) \
    G(G_NUM_LOBJS, num_lobjs) G(G_LOBJS, lobjs) S(S_LOBJ, lobj) F(LO_CENTRE, lobj, centre.x) \
    F(LO_ORIENT, lobj, orient) F(LO_FLAGS, lobj, flags) F(LO_POS, lobj, pos.x) F(LO_NAME, lobj, name) \
    F(LO_LAYERS, lobj, layers[0]) \
    G(G_PF_EDGES, pf_edges) G(G_PF_EDGE_COUNT, pf_edge_count) S(S_PF_EDGE, pf_edge) F(PE_FLAGS, pf_edge, flags) \
    F(PE_DOOR, pf_edge, door) F(PE_A, pf_edge, a) F(PE_B, pf_edge, b) K(K_PF_EDGE_DOOR, PF_EDGE_DOOR) \
    G(G_LEVEL_S3D, level_s3d) F(S3D_DOOR_NAMES, s3d_level, door_names) S(S_DOOR_NAME, s3d_door_name) \
    F(DN_DOOR, s3d_door_name, door) F(DN_NAME, s3d_door_name, name) \
    /* the camera */ \
    G(G_CAMERA, game_camera) F(CA_MODE, camera, mode) F(CA_PREV_MODE, camera, prev_mode) F(CA_FLAGS, camera, flags) \
    F(CA_NUM_SAVED_STATES, camera, num_saved_states) F(CA_SEQUENCE, camera, sequence) \
    F(CA_LOOK_AT, camera, look_at.x) F(CA_ORIENT_MODE, camera, orient_mode) F(CA_YAW, camera, yaw) \
    F(CA_ZOOM, camera, zoom) F(CA_ELEVATION, camera, elevation) F(CA_FOV, camera, fov) \
    F(CA_DISTANCE, camera, distance) F(CA_LOOK_HEIGHT, camera, look_height) F(CA_EYE_OFFSET, camera, eye_offset) \
    F(CA_EYE_OFFSET_WANTED, camera, eye_offset_wanted) F(CA_SAVED_ZOOM, camera, saved_zoom) \
    F(CA_ZOOM_HIGH, camera, zoom_high) F(CA_ZOOM_LOW, camera, zoom_low) F(CA_EYE_POS, camera, eye_pos.x) \
    F(CA_EYE_ORIENT, camera, eye_orient) F(CA_VIEW_POS, camera, view_pos.x) F(CA_VIEW_ORIENT, camera, view_orient) \
    F(CA_HEIGHT, camera, height[0]) F(CA_EYE_VELOCITY, camera, eye_velocity.x) \
    F(CA_HISTORY_INDEX, camera, history_index) F(CA_HISTORY_COUNT, camera, history_count) \
    F(CA_AUTO_VIEW_TIMER, camera, auto_view_timer.value) F(CA_ENEMY_NEAR, camera, enemy_near) \
    F(CA_INPUT_YAW, camera, input_yaw) F(CA_INPUT_ZOOM, camera, input_zoom) \
    /* the level scripts (StateTraceScripts) */ \
    G(G_LS_USE_FN, level_script_use_fn) G(G_LS_ACTION_FN, level_script_action_fn) \
    G(G_LS_FRAME_FN, level_script_frame_fn) G(G_LS_TABLE, level_script_table) S(S_LS_INFO, level_script_info) \
    K(K_NUM_LEVEL_SCRIPTS, NUM_LEVEL_SCRIPTS) F(LS_NAME, level_script_info, name) \
    F(LS_FRAME, level_script_info, frame) F(LS_NUM_FLAGS, level_script_info, num_flags) \
    F(LS_NUM_INTS, level_script_info, num_ints) F(LS_NUM_FLOATS, level_script_info, num_floats) \
    F(LS_FLAG_HASHES, level_script_info, flag_hashes) F(LS_INT_HASHES, level_script_info, int_hashes) \
    F(LS_FLOAT_HASHES, level_script_info, float_hashes) F(DA_NAME, dialogue_action, name) \
    G(G_CUTSCENE, the_cutscene) F(CS_DATA, cutscene, data) F(CS_NUM_SEQUENCES, cutscene, num_sequences) \
    F(CS_CUR_SEQUENCE, cutscene, cur_sequence) F(CS_CUR_FADE_EVENT, cutscene, cur_fade_event) \
    F(CS_SEQUENCE_STARTED, cutscene, sequence_started) F(CS_TIME_OFFSET, cutscene, time_offset) \
    F(CS_END_TIME, cutscene, end_time) F(CS_VIS_INDEX, cutscene, vis_index) F(CS_FX_HANDLES, cutscene, fx_handles[0]) \
    K(K_MAX_CS_SHOT_EFFECTS, MAX_CUTSCENE_SHOT_EFFECTS) G(G_CS_LAST_TIME, cutscene_last_time) \
    G(G_CS_ENTRIES, cutscene_entries) S(S_CS_ENTRY, cutscene_entry) F(CE_NAME, cutscene_entry, name) \
    K(K_MAX_CUTSCENES, MAX_CUTSCENES) G(G_CS_NUM_ENTRIES, cutscene_num_entries) \
    G(G_CS_PENDING_NAME, cutscene_pending_name) G(G_CS_NUM_SAVED_ACTORS, cutscene_num_saved_actors) \
    G(G_CS_SAVED_ACTORS, cutscene_saved_actors) S(S_CS_SAVED_ACTOR, cutscene_saved_actor) \
    K(K_MAX_CS_SAVED_ACTORS, MAX_CUTSCENE_SAVED_ACTORS) F(CSA_NAME_HASH, cutscene_saved_actor, name_hash) \
    \
    G(G_CS_SCRIPT_NAME, cutscene_script_name) G(G_CS_TIME, cutscene_time) \
    G(G_CS_SO_COUNT, cutscene_script_object_count) G(G_CS_NAV_COUNT, cutscene_navpoint_count) \
    G(G_CS_SCRIPT_OBJECTS, cutscene_script_objects) K(K_MAX_CS_SCRIPT_OBJECTS, MAX_CUTSCENE_SCRIPT_OBJECTS) \
    G(G_CS_DONE_CALLBACK, cutscene_done_callback) G(G_CS_SAVED_FRAME_FN, cutscene_saved_frame_fn) \
    G(G_EXIT_TRIGGER, level_exit_trigger) G(G_EXIT_TRIGGER_INDEX, level_exit_trigger_index) \
    G(G_PENDING_EXIT_NAME, level_pending_exit_name) G(G_EXIT_RETURN_POS, level_exit_return_pos) \
    G(G_LS_RESTARTING, level_script_restarting) G(G_NO_CUTSCENES, No_cutscenes) \
    G(G_DO_FRAME_CALLBACK, Do_frame_callback) G(G_LEVEL_MUSIC, level_music) \
    G(G_MUSIC_STOP_TIMER, level_music_stop_timer) G(G_LC_COUNT, lc_entry_count) G(G_LC_ENTRIES, lc_entries) \
    S(S_LC_ENTRY, lc_entry) F(LC_FLAGS, lc_entry, flags) G(G_AVOID_SPLINES, script_avoid_splines) \
    S(S_AVOID_SPLINE, script_avoid_spline) K(K_MAX_AVOID_SPLINES, MAX_SCRIPT_AVOID_SPLINES) \
    F(AS_KEY, script_avoid_spline, key) F(AS_SPLINE, script_avoid_spline, spline) \
    G(G_CONVERSATION_ACTIVE, conversation_active) F(CV_STATE, conversation_controller, state) \
    F(CV_SPEAKER, conversation_controller, speaker) F(CV_NAME, conversation_controller, name) \
    /* the agent's commands */ \
    G(G_DIALOGUE_MODE, dialogue_mode) G(G_PICKUP_CONTAINER, pickup_container) G(G_LEVEL_INFO, level_info) \
    F(LI_FILENAME, level_info_block, filename) F(LI_PREV_FILENAME, level_info_block, prev_filename) \
    F(LI_SCRIPT_NAME, level_info_block, script_name) F(LI_ENTRY_POINT, level_info_block, entry_point) \
    G(G_PLAYER_FREE_LIST, player_free_list) F(PFL_NEXT, Player, next) \
    G(G_DLG_TEXT_BOX, dialogue_text_box) F(DB_COUNT, dialogue_box, count) F(DB_FIRST, dialogue_box, first) \
    F(DB_LINE, dialogue_box, line[0]) S(S_DLG_LINE, dialogue_line) F(DL_KIND, dialogue_line, kind) \
    F(DL_TEXT, dialogue_line, text) G(G_DLG_TOPIC_BOX, dialogue_topic_box) F(DT_X, dialogue_topic_list, x) \
    F(DT_Y, dialogue_topic_list, y) F(DT_COUNT, dialogue_topic_list, count) F(DT_SCROLL, dialogue_topic_list, scroll) \
    F(DT_ENTRY, dialogue_topic_list, entry[0]) S(S_DLG_TOPIC_ENTRY, dialogue_topic_entry) \
    F(DTE_TOP, dialogue_topic_entry, top) F(DTE_HEIGHT, dialogue_topic_entry, height) \
    F(DTE_TOPIC, dialogue_topic_entry, topic) F(TOPIC_TEXT, conversation_topic, text) \
    G(G_CONVERSATION_SAVE_TABLE, conversation_save_table)
// clang-format on

// A field descriptor (24 bytes; harness/fields.rs's FieldDesc).
struct harness_field {
    const char *name;
    long long v;     // offset, address, size or constant
    int size;        // the field's size in bytes (0 for S and K)
    int kind;        // HK_* below
};
enum { HK_INT = 0, HK_UINT = 1, HK_F32 = 2, HK_F64 = 3, HK_PTR = 4, HK_BOOL = 5, HK_OTHER = 6, HK_CONST = 7 };

// The level script units' globals for StateTraceScripts (repro.cpp's script_vars, the same table and order).
struct harness_script_var {
    const char *unit;
    const char *name;
    const void *p;
    int kind;        // SV_B .. SV_RAW (repro.cpp)
    int size;
};

extern "C" {
extern const harness_field rs_harness_fields[];
extern const int rs_harness_field_count;
// repro.cpp exports its table (rs_harness_script_vars_p, rs_harness_script_var_count), the rand log and the script
// call log; the Rust declares them itself.

// The Rust (src/rust/pathfinding/src/harness.rs).
void rs_harness_agent_init();
void rs_harness_agent_frame(int frame);
void rs_harness_repro_init(int dual);
void rs_harness_repro_flush();
void rs_harness_dual_tick(int frame);       // [Debug] RustHarness=2: the Rust trace beside the C++ one
void rs_harness_dual_epoch();
void rs_harness_expand_compare(const char *line, const char *cpp_text, int cpp_result);   // frame_expand, compared
extern unsigned long long rs_harness_counters[];
}

// Bit fields (no offsetof): the glue reads them (rust_harness.cpp, harness_bits).
enum { HB_SE_USED = 0, HB_SE_SLOT = 1, HB_CSA_SUMMONLIKE = 2, HB_CSA_FLAG_20 = 3, HB_CSA_ALT_TEXTURE = 4, HB_CSA_ACTIVE = 5 };
extern "C" int harness_bits(int which, const void *record);
