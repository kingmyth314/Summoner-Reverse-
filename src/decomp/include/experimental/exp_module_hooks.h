// The calls of exp_frame_end and exp_level_loaded (experimental/exp_hooks.cpp) into the Rust modules' glue and the harness's
// instruments, as four inline functions, so that the C++ hooks and the Rust ones (round 14 stage 2, features lane:
// src/rust/pathfinding/src/features/hooks.rs, through modern/rust_features.cpp) make the same calls in the same order from one
// list. Moved here from exp_hooks.cpp unchanged (2026-12-22). Included by those two files only.
#ifndef EXPERIMENTAL_EXP_MODULE_HOOKS_H
#define EXPERIMENTAL_EXP_MODULE_HOOKS_H

#ifdef FIXED_BUILD

// exp_frame_end, after exp_display_frame: each Rust module's counters.
static inline void exp_module_frames()
{
#ifdef RUST_PFGEOM_CHECK
    rust_pfgeom_frame();
#endif
#if defined(RUST_PATHFINDING) && !defined(RUST_PATHFINDING_RETIRED)
    rust_pathfinding_frame();
#endif
#if defined(RUST_COMBAT) && !defined(RUST_COMBAT_RETIRED)
    rust_combat_frame();
#endif
#if defined(RUST_GHOST_RIDER) && !defined(RUST_GHOST_RIDER_RETIRED)
    rust_ghost_rider_frame();
#endif
#if defined(RUST_CAMERA) && !defined(RUST_CAMERA_RETIRED)
    rust_camera_frame();
#endif
#if defined(RUST_MATRIX) && !defined(RUST_MATRIX_RETIRED)
    rust_matrix_frame();
#endif
#if defined(RUST_KHOSANI_LAB) && !defined(RUST_KHOSANI_LAB_RETIRED)
    rust_khosani_lab_frame();
#endif
#if defined(RUST_LOCALIZE) && !defined(RUST_LOCALIZE_RETIRED)
    rust_localize_frame();
#endif
#if defined(RUST_PARTY_INVENTORY) && !defined(RUST_PARTY_INVENTORY_RETIRED)
    rust_party_inventory_frame();
#endif
#if defined(RUST_AI_THINK) && !defined(RUST_AI_THINK_RETIRED)
    rust_ai_think_frame();
#endif
#if defined(RUST_GAMETARGET) && !defined(RUST_GAMETARGET_RETIRED)
    rust_gametarget_frame();
#endif
#if defined(RUST_PHOENIX) && !defined(RUST_PHOENIX_RETIRED)
    rust_phoenix_frame();
#endif
#if defined(RUST_AI) && !defined(RUST_AI_RETIRED)
    rust_ai_frame();
#endif
#if defined(RUST_AI_COMBAT) && !defined(RUST_AI_COMBAT_RETIRED)
    rust_ai_combat_frame();
#endif
#if defined(RUST_AI_MOVE) && !defined(RUST_AI_MOVE_RETIRED)
    rust_ai_move_frame();
#endif
#if defined(RUST_BOSS_AI) && !defined(RUST_BOSS_AI_RETIRED)
    rust_boss_ai_frame();
#endif
#if defined(RUST_SERPENT) && !defined(RUST_SERPENT_RETIRED)
    rust_serpent_frame();
#endif
#if defined(RUST_TIGER) && !defined(RUST_TIGER_RETIRED)
    rust_tiger_frame();
#endif
#if defined(RUST_SMALL_BOSSES) && !defined(RUST_SMALL_BOSSES_RETIRED)
    rust_small_bosses_frame();
#endif
#if defined(RUST_PLAYER) && !defined(RUST_PLAYER_RETIRED)
    rust_player_frame();
#endif
#if defined(RUST_ITEMS) && !defined(RUST_ITEMS_RETIRED)
    rust_items_frame();
#endif
#if defined(RUST_VECQUAT) && !defined(RUST_VECQUAT_RETIRED)
    rust_vecquat_frame();
#endif
#if defined(RUST_CHARACTER_INSTANCE) && !defined(RUST_CHARACTER_INSTANCE_RETIRED)
    rust_character_instance_frame();
#endif
#if defined(RUST_OBJECTS) && !defined(RUST_OBJECTS_RETIRED)
    rust_objects_frame();
#endif
#if defined(RUST_AI_GROUPS) && !defined(RUST_AI_GROUPS_RETIRED)
    rust_ai_groups_frame();
#endif
#if defined(RUST_CHARACTERS) && !defined(RUST_CHARACTERS_RETIRED)
    rust_characters_frame();
#endif
#if defined(RUST_AVOIDANCE) && !defined(RUST_AVOIDANCE_RETIRED)
    rust_avoidance_frame();
#endif
#if defined(RUST_GOALS_DOORS) && !defined(RUST_GOALS_DOORS_RETIRED)
    rust_goals_doors_frame();
#endif
#if defined(RUST_SPELLS) && !defined(RUST_SPELLS_RETIRED)
    rust_spells_frame();
#endif
#if defined(RUST_GAMEPLAY) && !defined(RUST_GAMEPLAY_RETIRED)
    rust_gameplay_frame();
#endif
#if defined(RUST_PYRUL_MACHIVAL) && !defined(RUST_PYRUL_MACHIVAL_RETIRED)
    rust_pyrul_machival_frame();
#endif
#if defined(RUST_LATE_BOSSES) && !defined(RUST_LATE_BOSSES_RETIRED)
    rust_late_bosses_frame();
#endif
#if defined(RUST_TENTACLE) && !defined(RUST_TENTACLE_RETIRED)
    rust_tentacle_frame();
#endif
#if defined(RUST_EVIL_JOSEPH) && !defined(RUST_EVIL_JOSEPH_RETIRED)
    rust_evil_joseph_frame();
#endif
#if defined(RUST_SKELETON) && !defined(RUST_SKELETON_RETIRED)
    rust_skeleton_frame();
#endif
#if defined(RUST_CUTSCENE) && !defined(RUST_CUTSCENE_RETIRED)
    rust_cutscene_frame();
#endif
#if defined(RUST_CHARACTERINFO) && !defined(RUST_CHARACTERINFO_RETIRED)
    rust_characterinfo_frame();
#endif
#if defined(RUST_VISIBILITY_STATES) && !defined(RUST_VISIBILITY_STATES_RETIRED)
    rust_visibility_states_frame();
#endif
#if defined(RUST_CONVERSATION) && !defined(RUST_CONVERSATION_RETIRED)
    rust_conversation_frame();
#endif
#if defined(RUST_FX) && !defined(RUST_FX_RETIRED)
    rust_fx_frame();
#endif
#if defined(RUST_EFFECT_MEM) && !defined(RUST_EFFECT_MEM_RETIRED)
    rust_effect_mem_frame();
#endif
#if defined(RUST_VFX) && !defined(RUST_VFX_RETIRED)
    rust_vfx_frame();
#endif
#if defined(RUST_PARSE_STRINGS) && !defined(RUST_PARSE_STRINGS_RETIRED)
    rust_parse_strings_frame();
#endif
#if defined(RUST_CA_MESH) && !defined(RUST_CA_MESH_RETIRED)
    rust_ca_mesh_frame();
#endif
#if defined(RUST_MAINMENU) && !defined(RUST_MAINMENU_RETIRED)
    rust_mainmenu_frame();
#endif
#if defined(RUST_REGISTRY) && !defined(RUST_REGISTRY_RETIRED)
    rust_registry_frame();
#endif
#if defined(RUST_LS_CORE) && !defined(RUST_LS_CORE_RETIRED)
    rust_ls_core_frame();
#endif
#if defined(RUST_LS_COMMON) && !defined(RUST_LS_COMMON_RETIRED)
    rust_ls_common_frame();
#endif
#if defined(RUST_LS_LENELE) && !defined(RUST_LS_LENELE_RETIRED)
    rust_ls_lenele_frame();
#endif
#if defined(RUST_LS_WORLD) && !defined(RUST_LS_WORLD_RETIRED)
    rust_ls_world_frame();
#endif
#if defined(RUST_LS_IONA) && !defined(RUST_LS_IONA_RETIRED)
    rust_ls_iona_frame();
#endif
#if defined(RUST_LS_WOLONG) && !defined(RUST_LS_WOLONG_RETIRED)
    rust_ls_wolong_frame();
#endif
#if defined(RUST_LS_TEMPLES) && !defined(RUST_LS_TEMPLES_RETIRED)
    rust_ls_temples_frame();
#endif
#if defined(RUST_HARNESS) && !defined(RUST_HARNESS_RETIRED)
    rust_harness_frame();
#endif
#if defined(RUST_UI_SCREENS) && !defined(RUST_UI_SCREENS_RETIRED)
    rust_ui_screens_frame();
#endif
#if defined(RUST_GAME_MISC) && !defined(RUST_GAME_MISC_RETIRED)
    rust_game_misc_frame();
#endif
#if defined(RUST_ENGINE_MISC) && !defined(RUST_ENGINE_MISC_RETIRED)
    rust_engine_misc_frame();
#endif
#if defined(RUST_VFILE) && !defined(RUST_VFILE_RETIRED)
    rust_vfile_frame();
#endif
#if defined(RUST_FILES) && !defined(RUST_FILES_RETIRED)
    rust_files_frame();
#endif
#if defined(RUST_MEM_TIME) && !defined(RUST_MEM_TIME_RETIRED)
    rust_mem_time_frame();
#endif
#if defined(RUST_INPUT_OS) && !defined(RUST_INPUT_OS_RETIRED)
    rust_input_os_frame();
#endif
#if defined(RUST_UI_GADGET) && !defined(RUST_UI_GADGET_RETIRED)
    rust_ui_gadget_frame();
#endif
#if defined(RUST_UI_WIDGETS) && !defined(RUST_UI_WIDGETS_RETIRED)
    rust_ui_widgets_frame();
#endif
#if defined(RUST_UI_WINDOW) && !defined(RUST_UI_WINDOW_RETIRED)
    rust_ui_window_frame();
#endif
#if defined(RUST_UI_CORE) && !defined(RUST_UI_CORE_RETIRED)
    rust_ui_core_frame();
#endif
#if defined(RUST_HUD) && !defined(RUST_HUD_RETIRED)
    rust_hud_frame();
#endif
#if defined(RUST_DIALOGUE) && !defined(RUST_DIALOGUE_RETIRED)
    rust_dialogue_frame();
#endif
#if defined(RUST_INVENTORY) && !defined(RUST_INVENTORY_RETIRED)
    rust_inventory_frame();
#endif
#if defined(RUST_SHOPS) && !defined(RUST_SHOPS_RETIRED)
    rust_shops_frame();
#endif
#if defined(RUST_STATUS) && !defined(RUST_STATUS_RETIRED)
    rust_status_frame();
#endif
#if defined(RUST_SKILL_SPELL) && !defined(RUST_SKILL_SPELL_RETIRED)
    rust_skill_spell_frame();
#endif
#if defined(RUST_SAVELOAD) && !defined(RUST_SAVELOAD_RETIRED)
    rust_saveload_frame();
#endif
#if defined(RUST_OPTIONS) && !defined(RUST_OPTIONS_RETIRED)
    rust_options_frame();
#endif
#if defined(RUST_AUTOMAP) && !defined(RUST_AUTOMAP_RETIRED)
    rust_automap_frame();
#endif
#if defined(RUST_SIDE_SCREENS) && !defined(RUST_SIDE_SCREENS_RETIRED)
    rust_side_screens_frame();
#endif
#if defined(RUST_SOUND_LIB) && !defined(RUST_SOUND_LIB_RETIRED)
    rust_sound_lib_frame();
#endif
#if defined(RUST_DS_LAYER) && !defined(RUST_DS_LAYER_RETIRED)
    rust_ds_layer_frame();
#endif
#if defined(RUST_SNDSTREAM) && !defined(RUST_SNDSTREAM_RETIRED)
    rust_sndstream_frame();
#endif
#if defined(RUST_GAME_SOUND) && !defined(RUST_GAME_SOUND_RETIRED)
    rust_game_sound_frame();
#endif
#if defined(RUST_RENDER_SCENE) && !defined(RUST_RENDER_SCENE_RETIRED)
    rust_render_scene_frame();
#endif
#if defined(RUST_SCENE_EFFECTS) && !defined(RUST_SCENE_EFFECTS_RETIRED)
    rust_scene_effects_frame();
#endif
#if defined(RUST_LEVEL_LOAD) && !defined(RUST_LEVEL_LOAD_RETIRED)
    rust_level_load_frame();
#endif
#if defined(RUST_LIGHTS) && !defined(RUST_LIGHTS_RETIRED)
    rust_lights_frame();
#endif
#if defined(RUST_GR3D) && !defined(RUST_GR3D_RETIRED)
    rust_gr3d_frame();
#endif
#if defined(RUST_GR2D) && !defined(RUST_GR2D_RETIRED)
    rust_gr2d_frame();
#endif
#if defined(RUST_VFX_LINES) && !defined(RUST_VFX_LINES_RETIRED)
    rust_vfx_lines_frame();
#endif
#if defined(RUST_GL_BACKEND) && !defined(RUST_GL_BACKEND_RETIRED)
    rust_gl_backend_frame();
#endif
#if defined(RUST_BITMAPS) && !defined(RUST_BITMAPS_RETIRED)
    rust_bitmaps_frame();
#endif
#if defined(RUST_LEVELRENDER) && !defined(RUST_LEVELRENDER_RETIRED)
    rust_levelrender_frame();
#endif
#if defined(RUST_CHAR_HARM) && !defined(RUST_CHAR_HARM_RETIRED)
    rust_char_harm_frame();
#endif
#if defined(RUST_CHAR_MOTION) && !defined(RUST_CHAR_MOTION_RETIRED)
    rust_char_motion_frame();
#endif
#if defined(RUST_CHAR_RECORDS) && !defined(RUST_CHAR_RECORDS_RETIRED)
    rust_char_records_frame();
#endif
#if defined(RUST_ALLOCATORS) && !defined(RUST_ALLOCATORS_RETIRED)
    rust_allocators_frame();
#endif
#if defined(RUST_FILE_OBJECTS) && !defined(RUST_FILE_OBJECTS_RETIRED)
    rust_file_objects_frame();
#endif
#if defined(RUST_TABLES_GAME) && !defined(RUST_TABLES_GAME_RETIRED)
    rust_tables_game_frame();
#endif
#if defined(RUST_TABLES_LEVELS) && !defined(RUST_TABLES_LEVELS_RETIRED)
    rust_tables_levels_frame();
#endif
#if defined(RUST_PATH_ASSETS) && !defined(RUST_PATH_ASSETS_RETIRED)
    rust_path_assets_frame();
#endif
#if defined(RUST_OBJECT_LIFE) && !defined(RUST_OBJECT_LIFE_RETIRED)
    rust_object_life_frame();
#endif
#if defined(RUST_MAIN_LOOP) && !defined(RUST_MAIN_LOOP_RETIRED)
    rust_main_loop_frame();
#endif
#if defined(RUST_CONSOLE_SAVES) && !defined(RUST_CONSOLE_SAVES_RETIRED)
    rust_console_saves_frame();
#endif
#ifdef RUST_DATA_PILOT
    rust_data_pilot_frame();
#endif
#if defined(RUST_MP_SHARED) && !defined(RUST_MP_STUB_RETIRED)
    rust_mp_shared_frame();
#endif
#if defined(RUST_LISTBOX) && !defined(RUST_LISTBOX_RETIRED)
    rust_listbox_frame();
#endif
#if defined(RUST_EDITOR_FILES) && !defined(RUST_EDITOR_FILES_RETIRED)
    rust_editor_files_frame();
#endif
#if defined(RUST_EDITOR_WINDOWS) && !defined(RUST_EDITOR_WINDOWS_RETIRED)
    rust_editor_windows_frame();
#endif
#if defined(RUST_EDITOR_WORLD) && !defined(RUST_EDITOR_WORLD_RETIRED)
    rust_editor_world_frame();
#endif
}

// exp_frame_end, after exp_autosave_frame: the instruments' frame hooks.
static inline void exp_instrument_frames()
{
#ifdef MODERN_BUILD
    { void modern_screen_trace_frame(); modern_screen_trace_frame(); }   // modern/screen_trace.cpp: [Debug] ScreenTrace
    { void modern_file_trace_frame(); modern_file_trace_frame(); }       // modern/file_trace.cpp: [Debug] FileTrace
    { void modern_globals_image_frame(); modern_globals_image_frame(); } // modern/globals_image.cpp: [Debug] GlobalsImage
    { void modern_table_image_frame(); modern_table_image_frame(); }     // modern/table_image.cpp: [Debug] TableImage
#endif
#if defined(MODERN_BUILD) && defined(_WIN64)
    { void modern_gr_trace_frame(); modern_gr_trace_frame(); }   // modern/gr_trace.cpp: [Debug] GrTrace
#endif
#if defined(MODERN_BUILD) && defined(_WIN64)
    { void modern_sound_trace_frame(); modern_sound_trace_frame(); }     // modern/sound_trace.cpp: [Debug] SoundTrace
#endif
}

// exp_level_loaded, after its log line: each Rust module's level hook.
static inline void exp_module_level_loaded(bool ok)
{
    (void)ok;
#if defined(RUST_PATHFINDING) && !defined(RUST_PATHFINDING_RETIRED)
    if (ok)
        rust_pathfinding_level_loaded();
#endif
#if defined(RUST_COMBAT) && !defined(RUST_COMBAT_RETIRED)
    rust_combat_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_GHOST_RIDER) && !defined(RUST_GHOST_RIDER_RETIRED)
    rust_ghost_rider_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_CAMERA) && !defined(RUST_CAMERA_RETIRED)
    rust_camera_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_MATRIX) && !defined(RUST_MATRIX_RETIRED)
    rust_matrix_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_KHOSANI_LAB) && !defined(RUST_KHOSANI_LAB_RETIRED)
    rust_khosani_lab_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_LOCALIZE) && !defined(RUST_LOCALIZE_RETIRED)
    rust_localize_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_PARTY_INVENTORY) && !defined(RUST_PARTY_INVENTORY_RETIRED)
    rust_party_inventory_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_AI_THINK) && !defined(RUST_AI_THINK_RETIRED)
    rust_ai_think_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_GAMETARGET) && !defined(RUST_GAMETARGET_RETIRED)
    rust_gametarget_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_PHOENIX) && !defined(RUST_PHOENIX_RETIRED)
    rust_phoenix_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_AI) && !defined(RUST_AI_RETIRED)
    rust_ai_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_AI_COMBAT) && !defined(RUST_AI_COMBAT_RETIRED)
    rust_ai_combat_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_AI_MOVE) && !defined(RUST_AI_MOVE_RETIRED)
    rust_ai_move_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_BOSS_AI) && !defined(RUST_BOSS_AI_RETIRED)
    rust_boss_ai_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_SERPENT) && !defined(RUST_SERPENT_RETIRED)
    rust_serpent_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_TIGER) && !defined(RUST_TIGER_RETIRED)
    rust_tiger_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_SMALL_BOSSES) && !defined(RUST_SMALL_BOSSES_RETIRED)
    rust_small_bosses_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_PLAYER) && !defined(RUST_PLAYER_RETIRED)
    rust_player_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_ITEMS) && !defined(RUST_ITEMS_RETIRED)
    rust_items_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_VECQUAT) && !defined(RUST_VECQUAT_RETIRED)
    rust_vecquat_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_CHARACTER_INSTANCE) && !defined(RUST_CHARACTER_INSTANCE_RETIRED)
    rust_character_instance_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_OBJECTS) && !defined(RUST_OBJECTS_RETIRED)
    rust_objects_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_AI_GROUPS) && !defined(RUST_AI_GROUPS_RETIRED)
    rust_ai_groups_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_CHARACTERS) && !defined(RUST_CHARACTERS_RETIRED)
    rust_characters_level_loaded(); // called with the result: ok or not, the module decides
#endif
#if defined(RUST_AVOIDANCE) && !defined(RUST_AVOIDANCE_RETIRED)
    rust_avoidance_level_loaded();
#endif
#if defined(RUST_GOALS_DOORS) && !defined(RUST_GOALS_DOORS_RETIRED)
    rust_goals_doors_level_loaded();
#endif
#if defined(RUST_SPELLS) && !defined(RUST_SPELLS_RETIRED)
    rust_spells_level_loaded();
#endif
#if defined(RUST_GAMEPLAY) && !defined(RUST_GAMEPLAY_RETIRED)
    rust_gameplay_level_loaded();
#endif
#if defined(RUST_PYRUL_MACHIVAL) && !defined(RUST_PYRUL_MACHIVAL_RETIRED)
    rust_pyrul_machival_level_loaded();
#endif
#if defined(RUST_LATE_BOSSES) && !defined(RUST_LATE_BOSSES_RETIRED)
    rust_late_bosses_level_loaded();
#endif
#if defined(RUST_TENTACLE) && !defined(RUST_TENTACLE_RETIRED)
    rust_tentacle_level_loaded();
#endif
#if defined(RUST_EVIL_JOSEPH) && !defined(RUST_EVIL_JOSEPH_RETIRED)
    rust_evil_joseph_level_loaded();
#endif
#if defined(RUST_SKELETON) && !defined(RUST_SKELETON_RETIRED)
    rust_skeleton_level_loaded();
#endif
#if defined(RUST_CUTSCENE) && !defined(RUST_CUTSCENE_RETIRED)
    rust_cutscene_level_loaded();
#endif
#if defined(RUST_CHARACTERINFO) && !defined(RUST_CHARACTERINFO_RETIRED)
    rust_characterinfo_level_loaded();
#endif
#if defined(RUST_VISIBILITY_STATES) && !defined(RUST_VISIBILITY_STATES_RETIRED)
    rust_visibility_states_level_loaded();
#endif
#if defined(RUST_CONVERSATION) && !defined(RUST_CONVERSATION_RETIRED)
    rust_conversation_level_loaded();
#endif
#if defined(RUST_FX) && !defined(RUST_FX_RETIRED)
    rust_fx_level_loaded();
#endif
#if defined(RUST_EFFECT_MEM) && !defined(RUST_EFFECT_MEM_RETIRED)
    rust_effect_mem_level_loaded();
#endif
#if defined(RUST_VFX) && !defined(RUST_VFX_RETIRED)
    rust_vfx_level_loaded();
#endif
#if defined(RUST_PARSE_STRINGS) && !defined(RUST_PARSE_STRINGS_RETIRED)
    rust_parse_strings_level_loaded();
#endif
#if defined(RUST_CA_MESH) && !defined(RUST_CA_MESH_RETIRED)
    rust_ca_mesh_level_loaded();
#endif
#if defined(RUST_MAINMENU) && !defined(RUST_MAINMENU_RETIRED)
    rust_mainmenu_level_loaded();
#endif
#if defined(RUST_REGISTRY) && !defined(RUST_REGISTRY_RETIRED)
    rust_registry_level_loaded();
#endif
#if defined(RUST_LS_CORE) && !defined(RUST_LS_CORE_RETIRED)
    rust_ls_core_level_loaded();
#endif
#if defined(RUST_LS_COMMON) && !defined(RUST_LS_COMMON_RETIRED)
    rust_ls_common_level_loaded();
#endif
#if defined(RUST_LS_LENELE) && !defined(RUST_LS_LENELE_RETIRED)
    rust_ls_lenele_level_loaded();
#endif
#if defined(RUST_LS_WORLD) && !defined(RUST_LS_WORLD_RETIRED)
    rust_ls_world_level_loaded();
#endif
#if defined(RUST_LS_IONA) && !defined(RUST_LS_IONA_RETIRED)
    rust_ls_iona_level_loaded();
#endif
#if defined(RUST_LS_WOLONG) && !defined(RUST_LS_WOLONG_RETIRED)
    rust_ls_wolong_level_loaded();
#endif
#if defined(RUST_LS_TEMPLES) && !defined(RUST_LS_TEMPLES_RETIRED)
    rust_ls_temples_level_loaded();
#endif
#if defined(RUST_HARNESS) && !defined(RUST_HARNESS_RETIRED)
    rust_harness_level_loaded();
#endif
#if defined(RUST_UI_SCREENS) && !defined(RUST_UI_SCREENS_RETIRED)
    rust_ui_screens_level_loaded();
#endif
#if defined(RUST_GAME_MISC) && !defined(RUST_GAME_MISC_RETIRED)
    rust_game_misc_level_loaded();
#endif
#if defined(RUST_ENGINE_MISC) && !defined(RUST_ENGINE_MISC_RETIRED)
    rust_engine_misc_level_loaded();
#endif
#if defined(RUST_VFILE) && !defined(RUST_VFILE_RETIRED)
    rust_vfile_level_loaded();
#endif
#if defined(RUST_FILES) && !defined(RUST_FILES_RETIRED)
    rust_files_level_loaded();
#endif
#if defined(RUST_MEM_TIME) && !defined(RUST_MEM_TIME_RETIRED)
    rust_mem_time_level_loaded();
#endif
#if defined(RUST_INPUT_OS) && !defined(RUST_INPUT_OS_RETIRED)
    rust_input_os_level_loaded();
#endif
#if defined(RUST_UI_GADGET) && !defined(RUST_UI_GADGET_RETIRED)
    rust_ui_gadget_level_loaded();
#endif
#if defined(RUST_UI_WIDGETS) && !defined(RUST_UI_WIDGETS_RETIRED)
    rust_ui_widgets_level_loaded();
#endif
#if defined(RUST_UI_WINDOW) && !defined(RUST_UI_WINDOW_RETIRED)
    rust_ui_window_level_loaded();
#endif
#if defined(RUST_UI_CORE) && !defined(RUST_UI_CORE_RETIRED)
    rust_ui_core_level_loaded();
#endif
#if defined(RUST_HUD) && !defined(RUST_HUD_RETIRED)
    rust_hud_level_loaded();
#endif
#if defined(RUST_DIALOGUE) && !defined(RUST_DIALOGUE_RETIRED)
    rust_dialogue_level_loaded();
#endif
#if defined(RUST_INVENTORY) && !defined(RUST_INVENTORY_RETIRED)
    rust_inventory_level_loaded();
#endif
#if defined(RUST_SHOPS) && !defined(RUST_SHOPS_RETIRED)
    rust_shops_level_loaded();
#endif
#if defined(RUST_STATUS) && !defined(RUST_STATUS_RETIRED)
    rust_status_level_loaded();
#endif
#if defined(RUST_SKILL_SPELL) && !defined(RUST_SKILL_SPELL_RETIRED)
    rust_skill_spell_level_loaded();
#endif
#if defined(RUST_SAVELOAD) && !defined(RUST_SAVELOAD_RETIRED)
    rust_saveload_level_loaded();
#endif
#if defined(RUST_OPTIONS) && !defined(RUST_OPTIONS_RETIRED)
    rust_options_level_loaded();
#endif
#if defined(RUST_AUTOMAP) && !defined(RUST_AUTOMAP_RETIRED)
    rust_automap_level_loaded();
#endif
#if defined(RUST_SIDE_SCREENS) && !defined(RUST_SIDE_SCREENS_RETIRED)
    rust_side_screens_level_loaded();
#endif
#if defined(RUST_SOUND_LIB) && !defined(RUST_SOUND_LIB_RETIRED)
    rust_sound_lib_level_loaded();
#endif
#if defined(RUST_DS_LAYER) && !defined(RUST_DS_LAYER_RETIRED)
    rust_ds_layer_level_loaded();
#endif
#if defined(RUST_SNDSTREAM) && !defined(RUST_SNDSTREAM_RETIRED)
    rust_sndstream_level_loaded();
#endif
#if defined(RUST_GAME_SOUND) && !defined(RUST_GAME_SOUND_RETIRED)
    rust_game_sound_level_loaded();
#endif
#if defined(RUST_RENDER_SCENE) && !defined(RUST_RENDER_SCENE_RETIRED)
    rust_render_scene_level_loaded();
#endif
#if defined(RUST_SCENE_EFFECTS) && !defined(RUST_SCENE_EFFECTS_RETIRED)
    rust_scene_effects_level_loaded();
#endif
#if defined(RUST_LEVEL_LOAD) && !defined(RUST_LEVEL_LOAD_RETIRED)
    rust_level_load_level_loaded();
#endif
#if defined(RUST_LIGHTS) && !defined(RUST_LIGHTS_RETIRED)
    rust_lights_level_loaded();
#endif
#if defined(RUST_GR3D) && !defined(RUST_GR3D_RETIRED)
    rust_gr3d_level_loaded();
#endif
#if defined(RUST_GR2D) && !defined(RUST_GR2D_RETIRED)
    rust_gr2d_level_loaded();
#endif
#if defined(RUST_VFX_LINES) && !defined(RUST_VFX_LINES_RETIRED)
    rust_vfx_lines_level_loaded();
#endif
#if defined(RUST_GL_BACKEND) && !defined(RUST_GL_BACKEND_RETIRED)
    rust_gl_backend_level_loaded();
#endif
#if defined(RUST_BITMAPS) && !defined(RUST_BITMAPS_RETIRED)
    rust_bitmaps_level_loaded();
#endif
#if defined(RUST_LEVELRENDER) && !defined(RUST_LEVELRENDER_RETIRED)
    rust_levelrender_level_loaded();
#endif
#if defined(RUST_CHAR_HARM) && !defined(RUST_CHAR_HARM_RETIRED)
    rust_char_harm_level_loaded();
#endif
#if defined(RUST_CHAR_MOTION) && !defined(RUST_CHAR_MOTION_RETIRED)
    rust_char_motion_level_loaded();
#endif
#if defined(RUST_CHAR_RECORDS) && !defined(RUST_CHAR_RECORDS_RETIRED)
    rust_char_records_level_loaded();
#endif
#if defined(RUST_ALLOCATORS) && !defined(RUST_ALLOCATORS_RETIRED)
    rust_allocators_level_loaded();
#endif
#if defined(RUST_FILE_OBJECTS) && !defined(RUST_FILE_OBJECTS_RETIRED)
    rust_file_objects_level_loaded();
#endif
#if defined(RUST_TABLES_GAME) && !defined(RUST_TABLES_GAME_RETIRED)
    rust_tables_game_level_loaded();
#endif
#if defined(RUST_TABLES_LEVELS) && !defined(RUST_TABLES_LEVELS_RETIRED)
    rust_tables_levels_level_loaded();
#endif
#if defined(RUST_PATH_ASSETS) && !defined(RUST_PATH_ASSETS_RETIRED)
    rust_path_assets_level_loaded();
#endif
#if defined(RUST_OBJECT_LIFE) && !defined(RUST_OBJECT_LIFE_RETIRED)
    rust_object_life_level_loaded();
#endif
#if defined(RUST_MAIN_LOOP) && !defined(RUST_MAIN_LOOP_RETIRED)
    rust_main_loop_level_loaded();
#endif
#if defined(RUST_CONSOLE_SAVES) && !defined(RUST_CONSOLE_SAVES_RETIRED)
    rust_console_saves_level_loaded();
#endif
#ifdef RUST_DATA_PILOT
    rust_data_pilot_level_loaded();
#endif
#if defined(RUST_MP_SHARED) && !defined(RUST_MP_STUB_RETIRED)
    rust_mp_shared_level_loaded();
#endif
#if defined(RUST_LISTBOX) && !defined(RUST_LISTBOX_RETIRED)
    rust_listbox_level_loaded();
#endif
#if defined(RUST_EDITOR_FILES) && !defined(RUST_EDITOR_FILES_RETIRED)
    rust_editor_files_level_loaded();
#endif
#if defined(RUST_EDITOR_WINDOWS) && !defined(RUST_EDITOR_WINDOWS_RETIRED)
    rust_editor_windows_level_loaded();
#endif
#if defined(RUST_EDITOR_WORLD) && !defined(RUST_EDITOR_WORLD_RETIRED)
    rust_editor_world_level_loaded();
#endif
}

// exp_level_loaded, after exp_autosave_level_loaded: the instruments' level hooks.
static inline void exp_instrument_level_loaded(bool ok)
{
    (void)ok;
#ifdef MODERN_BUILD
    { void modern_table_image_level(bool); modern_table_image_level(ok); }   // modern/table_image.cpp: [Debug] TableImage
#endif
}

#endif // FIXED_BUILD
#endif // EXPERIMENTAL_EXP_MODULE_HOOKS_H
