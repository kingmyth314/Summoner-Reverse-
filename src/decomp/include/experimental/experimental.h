// The features of the fixed and experimental builds (docs/experimental-build.md). Since 2026-11-01 most exist with
// FIXED_BUILD (the fixed and experimental configurations): the controller, the widescreen interface, the game options,
// the frame-rate cap and vsync, the upscaled interface, the level reverb and the dgVoodoo 2 renderers. Autosave and
// the Tentacle Beast grab change how the game plays and stay EXPERIMENTAL_BUILD only. The shipped build never sees
// any of it. The code lives in src/decomp/experimental/ (the folder keeps its name), one file per feature, which
// link-build compiles for both configurations; the byte matching (vc6-compare, vc6-sweep) never reads that folder.
//
// Switches: every feature has an ini key in summonerfix.ini next to the exe (the file SummonerFixConfig.exe edits),
// off by default, so a problem can be ruled out by turning it off. A feature that SummonerFix also provides marks its
// code with `// FIXED_BUILD: <feature> <Key>` (`EXPERIMENTAL_BUILD:` for the experimental-only ones); link-build
// writes those keys into the exe's .fixes, and SummonerFix
// (RebuiltFixInSource) then leaves its own version out, so the two never drive the same thing twice.
#ifndef EXPERIMENTAL_EXPERIMENTAL_H
#define EXPERIMENTAL_EXPERIMENTAL_H

#ifdef FIXED_BUILD

// Round 14 stage 2, the features lane (2026-12-22, src/rust/notes/features_host.md): under RUST_HOST_FEATURES (the 64-bit --rust
// builds) the Rust (src/rust/pathfinding/src/features/) defines the public names of the files of this folder except controller.cpp
// and repro.cpp, and their shared data (exp_ws_clip_shifted, exp_mouse_raw_x / y, exp_interact_range, exp_container_range_sq,
// exp_display_exact_ms); the C++ definitions become cpp_<name>, the reference [Debug] RustHost=0 runs (modern/rust_features.cpp hands
// them to the Rust). RUST_HOST_FEATURES_RETIRED (--retire host_features) compiles those C++ bodies out. Other builds: unchanged.
#ifdef RUST_HOST_FEATURES
#define EXP_CPP(name) cpp_##name
#else
#define EXP_CPP(name) name
#endif

// ---- exp_config.cpp: switches and log ---------------------------------------------------------------------------
// summonerfix.ini next to the exe; def when the file or the key is missing.
int  exp_ini_int(const char *section, const char *key, int def);
// The value as text into out (size n); def when missing. Returns the length.
int  exp_ini_string(const char *section, const char *key, const char *def, char *out, int n);
// An opt-in [Fixes] key, a bug fix that is off unless the player turns it on (2026-11-10: G15 DamageDice and
// K272 ShadowSizes): 1 when [Fixes] Enabled (default 1) and the key (default 0) are both set. Reads the ini on
// every call: callers keep the result.
int  exp_fix_opt_in(const char *key);
// One line into experimental.log next to the exe (printf format; a newline is added). Cheap when [Debug]
// ExperimentalLog=0 (the default): nothing is written.
void exp_log(const char *fmt, ...);

// ---- exp_hooks.cpp: the calls from the game's code (each under #ifdef FIXED_BUILD at its call site) ------------
// GameTick (0x401070), after mouse_get_pos and before the multiplayer frame and the state's frame handler: the
// place to feed input for this frame.
void exp_frame_begin();
// GameTick, just before FrameEnd: per-frame work after the game state ran (autosave timing, overlays).
void exp_frame_end();
// level_load (0x438570), after level_load_files; ok is its result.
void exp_level_loaded(bool ok);
#ifdef RUST_PFGEOM_CHECK
// modern/rust_pfgeom.cpp (the Rust pilot's check mode, link-build --rust-check): its counters every 5 s, from
// exp_frame_end.
void rust_pfgeom_frame();
#endif
#ifdef RUST_PATHFINDING
// modern/rust_pathfinding.cpp (the Rust port's second module, link-build --rust / --rust-check): the call counters
// every 5 s, from exp_frame_end; with RUST_PATHFINDING_CHECK also the recorder's level hook ([Debug] RustRecord), from
// exp_level_loaded.
void rust_pathfinding_frame();
void rust_pathfinding_level_loaded();
#endif
#ifdef RUST_COMBAT
// modern/rust_combat.cpp (Rust port round 1, game/combat.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_combat_frame();
void rust_combat_level_loaded();
#endif
#ifdef RUST_GHOST_RIDER
// modern/rust_ghost_rider.cpp (Rust port round 1, game/unnamed_ghost_rider_0x4b9e70.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_ghost_rider_frame();
void rust_ghost_rider_level_loaded();
#endif
#ifdef RUST_CAMERA
// modern/rust_camera.cpp (Rust port round 1, game/unnamed_camera_0x4778b0.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_camera_frame();
void rust_camera_level_loaded();
#endif
#ifdef RUST_MATRIX
// modern/rust_matrix.cpp (Rust port round 1, vsdk/matrix.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_matrix_frame();
void rust_matrix_level_loaded();
#endif
#ifdef RUST_KHOSANI_LAB
// modern/rust_khosani_lab.cpp (Rust port round 1, game/level_script_khosani_lab.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_khosani_lab_frame();
void rust_khosani_lab_level_loaded();
#endif
#ifdef RUST_LOCALIZE
// modern/rust_localize.cpp (Rust port round 2, vsdk/unnamed_localize_0x503f60.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_localize_frame();
void rust_localize_level_loaded();
#endif
#ifdef RUST_PARTY_INVENTORY
// modern/rust_party_inventory.cpp (Rust port round 2, game/unnamed_party_inventory_0x46b460.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_party_inventory_frame();
void rust_party_inventory_level_loaded();
#endif
#ifdef RUST_AI_THINK
// modern/rust_ai_think.cpp (Rust port round 2, game/unnamed_ai_think_0x4b5140.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_ai_think_frame();
void rust_ai_think_level_loaded();
#endif
#ifdef RUST_GAMETARGET
// modern/rust_gametarget.cpp (Rust port round 2, game/gametarget.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_gametarget_frame();
void rust_gametarget_level_loaded();
#endif
#ifdef RUST_PHOENIX
// modern/rust_phoenix.cpp (Rust port round 2, game/unnamed_phoenix_0x497ac0.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_phoenix_frame();
void rust_phoenix_level_loaded();
#endif
#ifdef RUST_AI
// modern/rust_ai.cpp (Rust port round 3, game/ai.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_ai_frame();
void rust_ai_level_loaded();
#endif
#ifdef RUST_AI_COMBAT
// modern/rust_ai_combat.cpp (Rust port round 3, game/unnamed_ai_combat_0x4bce60.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_ai_combat_frame();
void rust_ai_combat_level_loaded();
#endif
#ifdef RUST_AI_MOVE
// modern/rust_ai_move.cpp (Rust port round 3, game/unnamed_ai_move_0x4b1410.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_ai_move_frame();
void rust_ai_move_level_loaded();
#endif
#ifdef RUST_BOSS_AI
// modern/rust_boss_ai.cpp (Rust port round 3, game/boss_ai.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_boss_ai_frame();
void rust_boss_ai_level_loaded();
#endif
#ifdef RUST_SERPENT
// modern/rust_serpent.cpp (Rust port round 3, game/unnamed_serpent_0x495290.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_serpent_frame();
void rust_serpent_level_loaded();
#endif
#ifdef RUST_TIGER
// modern/rust_tiger.cpp (Rust port round 3, game/unnamed_tiger_0x499e50.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_tiger_frame();
void rust_tiger_level_loaded();
#endif
#ifdef RUST_SMALL_BOSSES
// modern/rust_small_bosses.cpp (Rust port round 3, game/unnamed_giant_salamanka_0x4c8030.cpp, unnamed_murod_0x4c5140.cpp, unnamed_murod_oni_0x4c5c20.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_small_bosses_frame();
void rust_small_bosses_level_loaded();
#endif
#ifdef RUST_PLAYER
// modern/rust_player.cpp (Rust port round 3, game/player.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_player_frame();
void rust_player_level_loaded();
#endif
#ifdef RUST_ITEMS
// modern/rust_items.cpp (Rust port round 3, game/items.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_items_frame();
void rust_items_level_loaded();
#endif
#ifdef RUST_VECQUAT
// modern/rust_vecquat.cpp (Rust port round 3, vsdk/unnamed_vector_0x523f30.cpp, vsdk/unnamed_quaternion_0x5225b0.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_vecquat_frame();
void rust_vecquat_level_loaded();
#endif
#ifdef RUST_CHARACTER_INSTANCE
// modern/rust_character_instance.cpp (Rust port round 3, vsdk/character_instance.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_character_instance_frame();
void rust_character_instance_level_loaded();
#endif
#ifdef RUST_OBJECTS
// modern/rust_objects.cpp (Rust port round 3, game/objects.cpp (Rust owns the object slots)): counters every 5 s from exp_frame_end, level hook.
void rust_objects_frame();
void rust_objects_level_loaded();
#endif
#ifdef RUST_AI_GROUPS
// modern/rust_ai_groups.cpp (Rust port round 3, game/unnamed_ai_groups_0x492b00.cpp (Rust owns ai_groups)): counters every 5 s from exp_frame_end, level hook.
void rust_ai_groups_frame();
void rust_ai_groups_level_loaded();
#endif
#ifdef RUST_CHARACTERS
// modern/rust_characters.cpp (Rust port round 3, the character pool living_entity_pool of game/living_entity.cpp (Rust owns the data)): counters every 5 s from exp_frame_end, level hook.
void rust_characters_frame();
void rust_characters_level_loaded();
#endif
#ifdef RUST_AVOIDANCE
// modern/rust_avoidance.cpp (Rust port round 4, game/unnamed_avoidance_0x4a6710.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_avoidance_frame();
void rust_avoidance_level_loaded();
#endif
#ifdef RUST_GOALS_DOORS
// modern/rust_goals_doors.cpp (Rust port round 4, game/unnamed_goals_doors_0x475180.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_goals_doors_frame();
void rust_goals_doors_level_loaded();
#endif
#ifdef RUST_SPELLS
// modern/rust_spells.cpp (Rust port round 4, game/spells.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_spells_frame();
void rust_spells_level_loaded();
#endif
#ifdef RUST_GAMEPLAY
// modern/rust_gameplay.cpp (Rust port round 4, game/gameplay.cpp and game/unnamed_experience_0x489930.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_gameplay_frame();
void rust_gameplay_level_loaded();
#endif
#ifdef RUST_PYRUL_MACHIVAL
// modern/rust_pyrul_machival.cpp (Rust port round 4, the bosses Pyrul and Machival, game/unnamed_pyrul_0x4b87c0.cpp and game/unnamed_machival_0x4c0c40.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_pyrul_machival_frame();
void rust_pyrul_machival_level_loaded();
#endif
#ifdef RUST_LATE_BOSSES
// modern/rust_late_bosses.cpp (Rust port round 4, the bosses Evil Urath, Luminar and Titus, game/unnamed_evil_urath_0x4c4170.cpp, unnamed_luminar_0x4c8d10.cpp, unnamed_titus_0x4c20e0.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_late_bosses_frame();
void rust_late_bosses_level_loaded();
#endif
#ifdef RUST_TENTACLE
// modern/rust_tentacle.cpp (Rust port round 4, the Tentacle Beast, game/unnamed_tentacle_beast_0x4c6480.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_tentacle_frame();
void rust_tentacle_level_loaded();
#endif
#ifdef RUST_EVIL_JOSEPH
// modern/rust_evil_joseph.cpp (Rust port round 4, game/unnamed_evil_joseph_0x4c3470.cpp and game/unnamed_cutscene_camera_0x493e50.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_evil_joseph_frame();
void rust_evil_joseph_level_loaded();
#endif
#ifdef RUST_SKELETON
// modern/rust_skeleton.cpp (Rust port round 4, vsdk/skeleton.cpp and vsdk/character.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_skeleton_frame();
void rust_skeleton_level_loaded();
#endif
#ifdef RUST_CUTSCENE
// modern/rust_cutscene.cpp (Rust port round 4, game/unnamed_cutscene_0x434900.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_cutscene_frame();
void rust_cutscene_level_loaded();
#endif
#ifdef RUST_CHARACTERINFO
// modern/rust_characterinfo.cpp (Rust port round 5, game/characterinfo.cpp (shared data)): counters every 5 s from exp_frame_end, level hook.
void rust_characterinfo_frame();
void rust_characterinfo_level_loaded();
#endif
#ifdef RUST_VISIBILITY_STATES
// modern/rust_visibility_states.cpp (Rust port round 5, game/pathfinding_visibility.cpp and game/unnamed_states_0x431870.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_visibility_states_frame();
void rust_visibility_states_level_loaded();
#endif
#ifdef RUST_CONVERSATION
// modern/rust_conversation.cpp (Rust port round 5, game/conversation.cpp and game/conversationctl.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_conversation_frame();
void rust_conversation_level_loaded();
#endif
#ifdef RUST_FX
// modern/rust_fx.cpp (Rust port round 5, game/unnamed_fx_0x489c40.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_fx_frame();
void rust_fx_level_loaded();
#endif
#ifdef RUST_EFFECT_MEM
// modern/rust_effect_mem.cpp (Rust port round 5, vsdk/effect_mem.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_effect_mem_frame();
void rust_effect_mem_level_loaded();
#endif
#ifdef RUST_VFX
// modern/rust_vfx.cpp (Rust port round 5, vsdk/unnamed_vfx_0x536950.cpp, unnamed_vfx_emitter_0x55ff00.cpp and unnamed_vfx_mesh_0x562a30.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_vfx_frame();
void rust_vfx_level_loaded();
#endif
#ifdef RUST_PARSE_STRINGS
// modern/rust_parse_strings.cpp (Rust port round 5, vsdk/parse.cpp, vsdk/unnamed_string_0x5566e0.cpp and vsdk/plainstring.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_parse_strings_frame();
void rust_parse_strings_level_loaded();
#endif
#ifdef RUST_CA_MESH
// modern/rust_ca_mesh.cpp (Rust port round 5, vsdk/unnamed_ca_mesh_0x50af80.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_ca_mesh_frame();
void rust_ca_mesh_level_loaded();
#endif
#ifdef RUST_MAINMENU
// modern/rust_mainmenu.cpp (Rust port round 5, game/new_mainmenu.cpp (pilot: the first interface screen)): counters every 5 s from exp_frame_end, level hook.
void rust_mainmenu_frame();
void rust_mainmenu_level_loaded();
#endif
#ifdef RUST_REGISTRY
// modern/rust_registry.cpp (Rust port round 5, modern/registry.cpp (pilot: the first host unit)): counters every 5 s from exp_frame_end, level hook.
void rust_registry_frame();
void rust_registry_level_loaded();
#endif
#ifdef RUST_LS_CORE
// modern/rust_ls_core.cpp (Rust port round 6, game/level_scripts.cpp (the level-script machinery, part 1)): counters every 5 s from exp_frame_end, level hook.
void rust_ls_core_frame();
void rust_ls_core_level_loaded();
#endif
#ifdef RUST_LS_COMMON
// modern/rust_ls_common.cpp (Rust port round 6, game/level_scripts_common.cpp and game/script_internal.cpp (the machinery, part 2)): counters every 5 s from exp_frame_end, level hook.
void rust_ls_common_frame();
void rust_ls_common_level_loaded();
#endif
#ifdef RUST_LS_LENELE
// modern/rust_ls_lenele.cpp (Rust port round 6, the Masad, Lenele, Eleh and town level scripts): counters every 5 s from exp_frame_end, level hook.
void rust_ls_lenele_frame();
void rust_ls_lenele_level_loaded();
#endif
#ifdef RUST_LS_WORLD
// modern/rust_ls_world.cpp (Rust port round 6, the worldmap, random-level and Khosani level scripts): counters every 5 s from exp_frame_end, level hook.
void rust_ls_world_frame();
void rust_ls_world_level_loaded();
#endif
#ifdef RUST_LS_IONA
// modern/rust_ls_iona.cpp (Rust port round 6, the Iona, Ikaemosu, catacombs and sewers level scripts): counters every 5 s from exp_frame_end, level hook.
void rust_ls_iona_frame();
void rust_ls_iona_level_loaded();
#endif
#ifdef RUST_LS_WOLONG
// modern/rust_ls_wolong.cpp (Rust port round 6, the Wolong, Liangshan and Jade Temple level scripts): counters every 5 s from exp_frame_end, level hook.
void rust_ls_wolong_frame();
void rust_ls_wolong_level_loaded();
#endif
#ifdef RUST_LS_TEMPLES
// modern/rust_ls_temples.cpp (Rust port round 6, the palace and temple interior level scripts): counters every 5 s from exp_frame_end, level hook.
void rust_ls_temples_frame();
void rust_ls_temples_level_loaded();
#endif
#ifdef RUST_HARNESS
// modern/rust_harness.cpp (Rust port round 6, modern/agent.cpp and modern/repro.cpp (the test harness)): counters every 5 s from exp_frame_end, level hook.
void rust_harness_frame();
void rust_harness_level_loaded();
#endif
#ifdef RUST_UI_SCREENS
// modern/rust_ui_screens.cpp (Rust port round 6, 2 to 4 interface screens (the porter picks)): counters every 5 s from exp_frame_end, level hook.
void rust_ui_screens_frame();
void rust_ui_screens_level_loaded();
#endif
#ifdef RUST_GAME_MISC
// modern/rust_game_misc.cpp (Rust port round 7, gameseq, level_complete, rand_levels, containers, handleslots, cutscene_script, effectstream, lobj_raycast): counters every 5 s from exp_frame_end, level hook.
void rust_game_misc_frame();
void rust_game_misc_level_loaded();
#endif
#ifdef RUST_ENGINE_MISC
// modern/rust_engine_misc.cpp (Rust port round 7, console, anim_track, bezier, bitarray, floatmath, ix, lfsr, movement, perlin, vif): counters every 5 s from exp_frame_end, level hook.
void rust_engine_misc_frame();
void rust_engine_misc_level_loaded();
#endif
#ifdef RUST_VFILE
// modern/rust_vfile.cpp (Rust port round 7, the virtual files: vfile, vfile_rw, vfile_array): counters every 5 s from exp_frame_end, level hook.
void rust_vfile_frame();
void rust_vfile_level_loaded();
#endif
#ifdef RUST_FILES
// modern/rust_files.cpp (Rust port round 7, file_packfile, linefile, crc32, stringpool, cmdline, registry, summoner_cd, build_stamp, time_format): counters every 5 s from exp_frame_end, level hook.
void rust_files_frame();
void rust_files_level_loaded();
#endif
#ifdef RUST_MEM_TIME
// modern/rust_mem_time.cpp (Rust port round 7, timer, timestamp, frametime, debug, debug_stubs (memory and norlsallocpool only if measured clean)): counters every 5 s from exp_frame_end, level hook.
void rust_mem_time_frame();
void rust_mem_time_level_loaded();
#endif
#ifdef RUST_INPUT_OS
// modern/rust_input_os.cpp (Rust port round 7, input, key, mouse and the two os units): counters every 5 s from exp_frame_end, level hook.
void rust_input_os_frame();
void rust_input_os_level_loaded();
#endif
#ifdef RUST_UI_GADGET
// modern/rust_ui_gadget.cpp (Rust port round 7, the widgets, part 1: gadget, ui_button, ui_static, progress): counters every 5 s from exp_frame_end, level hook.
void rust_ui_gadget_frame();
void rust_ui_gadget_level_loaded();
#endif
#ifdef RUST_UI_WIDGETS
// modern/rust_ui_widgets.cpp (Rust port round 7, the widgets, part 2: ui_element, ui_manager, ui_slider, checkbox, inputbox, ui_container): counters every 5 s from exp_frame_end, level hook.
void rust_ui_widgets_frame();
void rust_ui_widgets_level_loaded();
#endif
#ifdef RUST_UI_WINDOW
// modern/rust_ui_window.cpp (Rust port round 8, the VSDK window and the pickup screen: vsdk/window, new_pickup): counters every 5 s from exp_frame_end, level hook.
void rust_ui_window_frame();
void rust_ui_window_level_loaded();
#endif
#ifdef RUST_UI_CORE
// modern/rust_ui_core.cpp (Rust port round 8, the interface core: unnamed_interface_0x411270, unnamed_icam_0x410760): counters every 5 s from exp_frame_end, level hook.
void rust_ui_core_frame();
void rust_ui_core_level_loaded();
#endif
#ifdef RUST_HUD
// modern/rust_hud.cpp (Rust port round 8, the HUD: new_hud): counters every 5 s from exp_frame_end, level hook.
void rust_hud_frame();
void rust_hud_level_loaded();
#endif
#ifdef RUST_DIALOGUE
// modern/rust_dialogue.cpp (Rust port round 8, the dialogue box, the dialogue table and new_dialogue): counters every 5 s from exp_frame_end, level hook.
void rust_dialogue_frame();
void rust_dialogue_level_loaded();
#endif
#ifdef RUST_INVENTORY
// modern/rust_inventory.cpp (Rust port round 8, the inventory screen and the item info popup: new_inventory, unnamed_item_info_popup_0x418580): counters every 5 s from exp_frame_end, level hook.
void rust_inventory_frame();
void rust_inventory_level_loaded();
#endif
#ifdef RUST_SHOPS
// modern/rust_shops.cpp (Rust port round 8, the shop screen and item paging: new_buysell, item_paging): counters every 5 s from exp_frame_end, level hook.
void rust_shops_frame();
void rust_shops_level_loaded();
#endif
#ifdef RUST_STATUS
// modern/rust_status.cpp (Rust port round 8, the status screen: new_status): counters every 5 s from exp_frame_end, level hook.
void rust_status_frame();
void rust_status_level_loaded();
#endif
#ifdef RUST_SKILL_SPELL
// modern/rust_skill_spell.cpp (Rust port round 8, the skill and spell screens: new_skill, new_spell): counters every 5 s from exp_frame_end, level hook.
void rust_skill_spell_frame();
void rust_skill_spell_level_loaded();
#endif
#ifdef RUST_SAVELOAD
// modern/rust_saveload.cpp (Rust port round 9, the save and load screen: new_saveload): counters every 5 s from exp_frame_end, level hook.
void rust_saveload_frame();
void rust_saveload_level_loaded();
#endif
#ifdef RUST_OPTIONS
// modern/rust_options.cpp (Rust port round 9, the options screen: new_options): counters every 5 s from exp_frame_end, level hook.
void rust_options_frame();
void rust_options_level_loaded();
#endif
#ifdef RUST_AUTOMAP
// modern/rust_automap.cpp (Rust port round 9, the automaps: new_automap, unnamed_worldmap_automap_0x42f1e0): counters every 5 s from exp_frame_end, level hook.
void rust_automap_frame();
void rust_automap_level_loaded();
#endif
#ifdef RUST_SIDE_SCREENS
// modern/rust_side_screens.cpp (Rust port round 9, the journal, assessment, tutorial and credits screens: new_journal, new_assess, new_tutorial, new_credits): counters every 5 s from exp_frame_end, level hook.
void rust_side_screens_frame();
void rust_side_screens_level_loaded();
#endif
#ifdef RUST_SOUND_LIB
// modern/rust_sound_lib.cpp (Rust port round 9, the sound library and EAX: unnamed_snd_0x5204c0, unnamed_eax_0x521e40): counters every 5 s from exp_frame_end, level hook.
void rust_sound_lib_frame();
void rust_sound_lib_level_loaded();
#endif
#ifdef RUST_DS_LAYER
// modern/rust_ds_layer.cpp (Rust port round 9, the DirectSound layer: unnamed_ds_0x55bf90, unnamed_ds3d_0x55ddb0): counters every 5 s from exp_frame_end, level hook.
void rust_ds_layer_frame();
void rust_ds_layer_level_loaded();
#endif
#ifdef RUST_SNDSTREAM
// modern/rust_sndstream.cpp (Rust port round 9, the sound streams: unnamed_sndstream_0x566560): counters every 5 s from exp_frame_end, level hook.
void rust_sndstream_frame();
void rust_sndstream_level_loaded();
#endif
#ifdef RUST_GAME_SOUND
// modern/rust_game_sound.cpp (Rust port round 9, the game's sounds and emitters: gamesound, unnamed_sound_emitter_0x546150): counters every 5 s from exp_frame_end, level hook.
void rust_game_sound_frame();
void rust_game_sound_level_loaded();
#endif
#ifdef RUST_RENDER_SCENE
// modern/rust_render_scene.cpp (Rust port round 10, the scene: unnamed_render_scene_0x481680): counters every 5 s from exp_frame_end, level hook.
void rust_render_scene_frame();
void rust_render_scene_level_loaded();
#endif
#ifdef RUST_SCENE_EFFECTS
// modern/rust_scene_effects.cpp (Rust port round 10, shadows, decals, projectors, lamp glow, snow: unnamed_shadows_0x4a37d0, unnamed_shadow_table_0x487440, unnamed_decals_0x4bbe80, unnamed_projectors_0x4c0250, unnamed_lamp_glow_0x4c0a40, unnamed_snow_0x4946a0): counters every 5 s from exp_frame_end, level hook.
void rust_scene_effects_frame();
void rust_scene_effects_level_loaded();
#endif
#ifdef RUST_LEVEL_LOAD
// modern/rust_level_load.cpp (Rust port round 10, level loading and the frame: s3d, unnamed_alt_textures_0x4aac10, unnamed_frame_0x4323e0): counters every 5 s from exp_frame_end, level hook.
void rust_level_load_frame();
void rust_level_load_level_loaded();
#endif
#ifdef RUST_LIGHTS
// modern/rust_lights.cpp (Rust port round 10, the lights: unnamed_lights_0x51e070, unnamed_attached_lights_0x51fb10, unnamed_ca_render_0x520420): counters every 5 s from exp_frame_end, level hook.
void rust_lights_frame();
void rust_lights_level_loaded();
#endif
#ifdef RUST_GR3D
// modern/rust_gr3d.cpp (Rust port round 10, 3D projection, clipping and polygons: unnamed_gr_3d_0x50d9b0, unnamed_clip_0x5590b0, unnamed_poly_clip_0x5519c0, unnamed_poly_split_0x55f110, unnamed_gr_poly_0x5450c0): counters every 5 s from exp_frame_end, level hook.
void rust_gr3d_frame();
void rust_gr3d_level_loaded();
#endif
#ifdef RUST_GR2D
// modern/rust_gr2d.cpp (Rust port round 10, the 2D drawing layer and fonts: gr, gr_font): counters every 5 s from exp_frame_end, level hook.
void rust_gr2d_frame();
void rust_gr2d_level_loaded();
#endif
#ifdef RUST_VFX_LINES
// modern/rust_vfx_lines.cpp (Rust port round 10, effect channels and materials, lines: unnamed_vfx_channel_0x55b440, unnamed_vfx_dummy_0x55fc70, unnamed_vfx_material_0x564d70, unnamed_gr_line_0x53e520): counters every 5 s from exp_frame_end, level hook.
void rust_vfx_lines_frame();
void rust_vfx_lines_level_loaded();
#endif
#ifdef RUST_GL_BACKEND
// modern/rust_gl_backend.cpp (Rust port round 11, the OpenGL back end: gr_opengl): counters every 5 s from exp_frame_end, level hook.
void rust_gl_backend_frame();
void rust_gl_backend_level_loaded();
#endif
#ifdef RUST_BITMAPS
// modern/rust_bitmaps.cpp (Rust port round 11, the bitmap table, the picture files and the JPEG writer: bmpman, targautils, unnamed_jpeg_write_0x5565e0): counters every 5 s from exp_frame_end, level hook.
void rust_bitmaps_frame();
void rust_bitmaps_level_loaded();
#endif
#ifdef RUST_LEVELRENDER
// modern/rust_levelrender.cpp (Rust port round 11, the level drawing: levelrender): counters every 5 s from exp_frame_end, level hook.
void rust_levelrender_frame();
void rust_levelrender_level_loaded();
#endif
#ifdef RUST_CHAR_HARM
// modern/rust_char_harm.cpp (Rust port round 11, characters, harm: living_entity (damage, spells, status effects, stats, death)): counters every 5 s from exp_frame_end, level hook.
void rust_char_harm_frame();
void rust_char_harm_level_loaded();
#endif
#ifdef RUST_CHAR_MOTION
// modern/rust_char_motion.cpp (Rust port round 11, characters, motion: living_entity (movement, ground, head, moves, the frame)): counters every 5 s from exp_frame_end, level hook.
void rust_char_motion_frame();
void rust_char_motion_level_loaded();
#endif
#ifdef RUST_CHAR_RECORDS
// modern/rust_char_records.cpp (Rust port round 11, characters, records: living_entity (creation, names, experience, loot, models, save and load)): counters every 5 s from exp_frame_end, level hook.
void rust_char_records_frame();
void rust_char_records_level_loaded();
#endif
#ifdef RUST_ALLOCATORS
// modern/rust_allocators.cpp (Rust port round 12, the allocators: vsdk/memory.cpp and vsdk/norlsallocpool.cpp (step 0, helper_a)): counters every 5 s from exp_frame_end, level hook.
void rust_allocators_frame();
void rust_allocators_level_loaded();
#endif
#ifdef RUST_FILE_OBJECTS
// modern/rust_file_objects.cpp (Rust port round 12, the objects that live in a frame: TextFile, File, FileReader, LineFile, StringPool, TextBuffer, the timers (step 0, helper_a)): counters every 5 s from exp_frame_end, level hook.
void rust_file_objects_frame();
void rust_file_objects_level_loaded();
#endif
#ifdef RUST_TABLES_GAME
// modern/rust_tables_game.cpp (Rust port round 12, the table parsers of the game's records: conversations, items, materials, spells, experience, credits, surfaces, music, sounds, boss attacks): counters every 5 s from exp_frame_end, level hook.
void rust_tables_game_frame();
void rust_tables_game_level_loaded();
#endif
#ifdef RUST_TABLES_LEVELS
// modern/rust_tables_levels.cpp (Rust port round 12, the table parsers of the levels: levels, level scripts, level items, events, cutscenes, script files, automaps, town characters): counters every 5 s from exp_frame_end, level hook.
void rust_tables_levels_frame();
void rust_tables_levels_level_loaded();
#endif
#ifdef RUST_PATH_ASSETS
// modern/rust_path_assets.cpp (Rust port round 12, the path graph loader and the asset files: pathfinding_load_graph and its readers, fonts, cameras, effect bases, skeletons, cutscene files): counters every 5 s from exp_frame_end, level hook.
void rust_path_assets_frame();
void rust_path_assets_level_loaded();
#endif
#ifdef RUST_OBJECT_LIFE
// modern/rust_object_life.cpp (Rust port round 12, the spell cast, the objects' constructors, destructors and deinit, the small rest: spell_cast_execute, spell_spawn_creature, quaternion and matrix constructors, the screenshot): counters every 5 s from exp_frame_end, level hook.
void rust_object_life_frame();
void rust_object_life_level_loaded();
#endif
#ifdef RUST_MAIN_LOOP
// modern/rust_main_loop.cpp (Rust port round 12, the main loop and the crash handler: WinMain, GameInit, LoadSettings, state_game_frame, level_load, RecordExceptionInfo): counters every 5 s from exp_frame_end, level hook.
void rust_main_loop_frame();
void rust_main_loop_level_loaded();
#endif
#ifdef RUST_CONSOLE_SAVES
// modern/rust_console_saves.cpp (Rust port round 12, the console and the saves: process_command, execute_command_line, the console commands, savegame read and write, the save slots, the automap labels): counters every 5 s from exp_frame_end, level hook.
void rust_console_saves_frame();
void rust_console_saves_level_loaded();
#endif
#ifdef RUST_DATA_PILOT
// modern/rust_data_pilot.cpp (Rust port round 12, the data pilot: one unit's variables defined in Rust (round 12's pilot for round 13)): counters every 5 s from exp_frame_end, level hook.
void rust_data_pilot_frame();
void rust_data_pilot_level_loaded();
#endif
#ifdef RUST_MP_SHARED
// modern/rust_mp_shared.cpp (Rust port round 15, what the multiplayer units do in a single-player game: the screens' start-up bitmaps, multi.cfg, four console commands): counters every 5 s from exp_frame_end, level hook.
void rust_mp_shared_frame();
void rust_mp_shared_level_loaded();
#endif
#ifdef RUST_LISTBOX
// modern/rust_listbox.cpp (Rust port round 13, the list box: vsdk/unnamed_listbox_0x52ca60.cpp): counters every 5 s from exp_frame_end, level hook.
void rust_listbox_frame();
void rust_listbox_level_loaded();
#endif
#ifdef RUST_EDITOR_FILES
// modern/rust_editor_files.cpp (Rust port round 13, the script editor, part 1: what reads or writes files, the dialogs that change scripts, the message boxes): counters every 5 s from exp_frame_end, level hook.
void rust_editor_files_frame();
void rust_editor_files_level_loaded();
#endif
#ifdef RUST_EDITOR_WINDOWS
// modern/rust_editor_windows.cpp (Rust port round 13, the script editor, part 2: script_editor_create_ui, the other windows and their callbacks, the action lists): counters every 5 s from exp_frame_end, level hook.
void rust_editor_windows_frame();
void rust_editor_windows_level_loaded();
#endif
#ifdef RUST_EDITOR_WORLD
// modern/rust_editor_world.cpp (Rust port round 13, the script editor, part 3: the frame, input, picking, drawing, placing and deleting, the ray, sphere and small widget helpers only the editor uses): counters every 5 s from exp_frame_end, level hook.
void rust_editor_world_frame();
void rust_editor_world_level_loaded();
#endif

// ---- one entry point set per feature, each in its own file (the stubs do nothing) ------------------------------
// controller.cpp: [Controller] (tier 1, the SummonerFix controller in the source)
void exp_controller_init();
void exp_controller_frame();
#ifdef EXPERIMENTAL_BUILD
// autosave.cpp: [Experimental] Autosave (experimental build only)
void exp_autosave_init();
void exp_autosave_frame();
void exp_autosave_level_loaded(bool ok);
bool exp_autosave_enabled();      // [Experimental] Autosave is on (read at the first frame, before any screen opens)
#endif
// cheats.cpp: [Cheats] (off by default): XpMultiplier, GoldKey, SkillPointKey
void exp_cheats_init();
void exp_cheats_load_keys();      // the in-source host's key reload
int  exp_cheat_scale_xp(int xp);  // Character::add_xp
void exp_cheat_key(int scan);     // the in-source host's key handler (game thread)
// display.cpp: [Experimental] display options (frame-rate cap, vsync, field of view)
void exp_display_init();
void exp_display_frame();
// hires.cpp: [Experimental] HiResInterface (upscaled interface images and fonts on OpenGL)
void exp_bm_entries_allocated(int index, int count);     // bm_alloc_entry / bm_alloc_entries: forget the old entry
// bm_load_internal: count entries from index (an animation's header and frames) loaded from filename at w x h.
void exp_bm_loaded(int index, int count, const char *filename, int w, int h, bool reduced);
bool exp_bm_nominal_size(int index, int *w, int *h);     // bm_get_dimensions: the size the game was made for
// A pixel reader of bitmap bm that indexes its data with the nominal width: scales (x, y) to the real image and
// returns the real width (the row stride); unchanged without an override.
int  exp_bm_real_point(int bm, int *x, int *y, int nominal_w);
// gr_font_create, after the game built a font's atlas: with <font>-hires.tga (tools/texture-upscale.mjs; 2x or 4x
// the atlas, the same layout) the font draws from it at the atlas's size. f is a Font * (vsdk/gr/gr_font.h).
void exp_font_hires(struct Font *f);
// gameopts.cpp: SummonerFix's [Game] CameraZoomMax, SkipIntroMovies, InteractRange, ContainerRange
void exp_game_options_init();                            // GameInit, before the main menu
extern float exp_interact_range;                         // hud_interact_nearest (5.0)
extern float exp_container_range_sq;                     // world_mouse_frame (25.0)
// widescreen.cpp: the interface centred on a wide screen ([Display] CenterHud); the wrappers are in ui_shift.h
extern int exp_ws_clip_shifted;                          // gr::set_clip clears it (gr.cpp)
extern int exp_mouse_raw_x, exp_mouse_raw_y;             // the unshifted cursor, for world code
int  exp_ws_mouse_tick(int *x, int *y, int *z);          // GameTick's mouse_get_pos
int  exp_ws_side_panel_begin(bool frame);                // around interface_draw / interface_frame's switch
void exp_ws_side_panel_end(int undo);
bool exp_ws_full_panel();                                // a full-screen panel in play, centred like a menu
int  exp_ws_view_width();                                // interface_set_view_clip's gr_screen_width
int  exp_ws_view_height();                               // its gr_screen_height (InterfaceScale, a taller screen)
int  exp_ws_real_screen_height();                        // gr_screen_height past ui_shift.h's 768 (the fov measure)
int  exp_ws_panel_width(int width);                      // interface_set_view_clip's side-panel widths
// repro.cpp: [Debug] FixedSeed, FixedFrameTime, FixedFramePace (repeatable runs, docs/future/repeatable-runs.md)
extern int exp_repro_frame;                              // frames since the epoch (a save load)
extern int exp_repro_epochs;                             // epochs so far (0: none yet)
extern int exp_repro_virtual;                            // FixedFrameTime set: the virtual clock is on
extern float exp_repro_dt;                               // FixedFrameTime in seconds (0 off)
extern int exp_repro_ticker_base, exp_repro_realtime_base, exp_repro_unpaused_base;   // the tickers at the epoch
extern void (*exp_repro_tick_hook)(int frame);           // set by the 64-bit host (modern/repro.cpp)
extern void (*exp_repro_epoch_hook)();
int  exp_repro_game_seed();                              // GameInit's seed: FixedSeed, or -1 (the clock)
int  exp_repro_clock_on();                               // timer_get: nonzero = read exp_repro_timer_get
int  exp_repro_timer_get(int scale);                     // the virtual clock in 1/scale seconds
unsigned int exp_repro_time_ms();                        // the cutscene clock: virtual ms, or timeGetTime()
bool exp_repro_frame_done(float reported, int *ms);      // FrameDone with FixedFrameTime (false: a loading screen frame)
void exp_repro_tick();                                   // GameTick, before the state switches
void exp_repro_epoch();                                  // a save load starts: frame 0, the seed again
// levelreverb.cpp: [Experimental] LevelReverb, the level's <level>.eax read from the packfiles (game-bugs K261)
void exp_level_reverb(const char *name);                 // level_parse_table, when no loose file was found
// The Tentacle Beast grab is written inside game/unnamed_tentacle_beast_0x4c6480.cpp under EXPERIMENTAL_BUILD
// ([Experimental] TentacleGrab); it needs no hook here.

#endif // FIXED_BUILD
#endif
