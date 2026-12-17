# Round 6: reach of the queue scenarios (game agent, 2026-12-16 09:19)

Each scenario of `R6\scen-queue` ran twice on plain and once on the coverage build of `reach.md` (196 units, plain C++). Its reach below = the level-script functions its coverage run calls more often than the load-and-exit baselines (saves 04 and pt-03, and its own save). "New" = level-script functions it calls (any count) that no survey run (`reach.md`: the tools/repro scenarios and levels48) calls. Observed, 2026-12-16.

**Coverage against plain:** identical in 60 of the 65 scenarios that ran; in writer-ls-ionaext, writer-ls-ionaext-lift, writer-ls-khosanistrng-act1, writer-ls-lenele2aa-2ab and writer-ls-templeint-myth the coverage run departs from plain (camera and level_time first, frames 471-8,167; Unknown why), so their reach after that frame is from a slightly different run. writer-ls-lpalaceint-sneak crashed and has no coverage. Five survey profiles were empty (ai_think-stealth, avoidance-console, writer-gameplay-character: crashed; spells-console-v3: empty at exit twice) and are not counted.

**Level-script functions:** 531; reached by the survey 398 (a load-and-exit run counts); by the survey or a queue scenario 478; **still reached by nothing 53**.

| Scenario | Result | Level-script functions beyond load | New (not reached by the survey) |
|---|---|---|---|
| ls_core-save-load | RAN | 130 | cmd_Preparse_scripts, savegame_location_allowed, cmd_gamestage, cmd_savegame, cmd_loadgame |
| ls_iona-levels | RAN | 167 | ls_catacombs_lobj_state, ls_catacombs_use, ls_ikaemostopint_use, ls_sewer_use, script_party_member_say |
| ls_lenele-test-level | RAN | 86 | ls_masad_use, ls_test_init, ls_test_frame, ls_test_leave, script_party_member_say |
| ls_temples-palace-sneak | RAN | 26 | ls_lpalaceint_use, script_party_member_say |
| ls_temples-palace02 | RAN | 86 | ls_lpalaceint02_use, script_party_member_say |
| ls_temples-temple-tiger | RAN | 30 | ls_templeint_use, script_party_member_say |
| ls_temples-templeint2-ending1 | RAN | 54 | ls_templeint2_enter_forge_cs_end, ls_templeint2_use, script_party_member_say |
| ls_temples-templeint2-ending2 | RAN | 32 | ls_templeint2_use, ls_templeint2_leave_temple_cs_end |
| ls_wolong-liangshan-after | RAN | 40 | ls_liangshan_use, script_party_member_say |
| ls_world-khosanistrng-act4 | RAN | 17 | none |
| ls_world-worldmap-early-v2 | RAN | 46 | ls_worldmap1_pick_encounter_early, ls_worldmap1_nearest_hills_nav, ls_worldmap1_nearest_forest_nav, ls_worldmap1_nearest_grass_nav, savegame::set_float |
| ls_world-worldmap-early | RAN | 24 | cmd_iw, cmd_random_encounters |
| ls_world-worldmap-stage15-v2 | RAN | 65 | ls_worldmap1_nearest_hills_nav, ls_worldmap1_nearest_forest_nav, ls_worldmap1_nearest_grass_nav, ls_worldmap1_pick_encounter_stage15, savegame::set_float |
| ls_world-worldmap-stage15 | RAN | 54 | none |
| ls_world-worldmap-stage4 | RAN | 45 | ls_worldmap1_nearest_hills_nav, ls_worldmap1_nearest_forest_nav, ls_worldmap1_nearest_grass_nav, ls_worldmap1_pick_encounter_stage4, savegame::set_float |
| ls_world-worldmap-stage9-v2 | RAN | 86 | ls_worldmap1_pick_encounter_stage9, ls_worldmap1_nearest_desert_nav, ls_worldmap1_nearest_orenian_nav, savegame::set_float |
| ls_world-worldmap-stage9 | RAN | 76 | none |
| ui_screens-menus | RAN | 4 | none |
| writer-ls-catacombs | RAN | 89 | lsf_catacombs_flag_iona_comment, ls_carados_intro_cs_end, ls_catacombs_lobj_state, ls_catacombs_use, script_party_member_say |
| writer-ls-console | RAN | 60 | cmd_Preparse_scripts, savegame_location_allowed, cmd_gamestage, cmd_savegame, cmd_dont_load_fx, cmd_do_frame_callback, cmd_No_cutscenes |
| writer-ls-eleh-lift | RAN | 28 | none |
| writer-ls-eleh | RAN | 30 | ls_eleh_use, script_party_member_say |
| writer-ls-forest-tome | RAN | 45 | none |
| writer-ls-grassland-korel | RAN | 9 | none |
| writer-ls-grassland-zane | RAN | 18 | none |
| writer-ls-ikaemos | RAN | 87 | ls_ikaemos_pking_intro_cs_end, ls_ikaemostopint_use, script_party_member_say |
| writer-ls-ikaemosext2 | RAN | 51 | none |
| writer-ls-ionaext-lift | RAN | 33 | none |
| writer-ls-ionaext | RAN | 83 | none |
| writer-ls-ionaext02 | RAN | 74 | none |
| writer-ls-jadetemple-qifeng | RAN | 23 | none |
| writer-ls-jadetemple-v2 | RAN | 71 | lsf_tiger2_dead |
| writer-ls-jadetemple | RAN | 65 | ls_jadetemple_tiger_ghost_intro_cs_end, ls_jadetemple_murod_death_cs_end, ls_jadetemple_action |
| writer-ls-khosanilab-salamanka | RAN | 81 | none |
| writer-ls-khosanistrng-act1 | RAN | 64 | ls_khosanistrng_action |
| writer-ls-lenele-act2 | RAN | 94 | ls_lenele1e_use, ls_lenele1d_use, ls_lenele1aa_use, script_party_member_say |
| writer-ls-lenele1aa | RAN | 84 | ls_lenele1aa_use, script_party_member_say |
| writer-ls-lenele1b-1c | RAN | 107 | ls_lenele1c_flece_intro_cs_end, ls_lenele1c_flece_intro_p2_cs_end, ls_lenele1c_use, ls_lenele1b_use, script_party_member_say |
| writer-ls-lenele2aa-2ab | RAN | 84 | ls_lenele2aa_use, ls_lenele2ab_action, script_party_member_say |
| writer-ls-lenele2aa-kothudin | RAN | 31 | ls_lenele2aa_action |
| writer-ls-lenele2d | RAN | 36 | ls_lenele2d_action, ls_lenele2d_use, script_party_member_say |
| writer-ls-lenele3 | RAN | 80 | ls_lenele3a_use, ls_lenele3d_use, script_party_member_say |
| writer-ls-liangshan | RAN | 68 | ls_liangshan_serp_phnx_intro_cs_end, ls_liangshan_action, ls_liangshan_start_wave1, ls_liangshan_use, script_party_member_say |
| writer-ls-lpalaceint-sneak | CRASHED (all four plain and coverage runs die after frame 7,920, see its .result) | no coverage (empty profile) | |
| writer-ls-lpalaceint-v2 | RAN | 80 | ls_lpalaceint_talk_to_king, ls_lpalaceint_action |
| writer-ls-masad-newgame | RAN | 106 | ls_masad_use |
| writer-ls-masad-v2 | RAN | 56 | ls_masad_reset_fire, ls_masad_use |
| writer-ls-sewer | RAN | 43 | ls_sewer_use, script_party_member_say |
| writer-ls-sewerboss | RAN | 84 | ls_sewer_use, script_party_member_say |
| writer-ls-slums-beggar | RAN | 33 | none |
| writer-ls-slums-gorbus | RAN | 37 | ls_lenele1b_action, script_topic_toggle_by_item, script_topic_toggle_by_item_inv |
| writer-ls-slums-ken | RAN | 31 | none |
| writer-ls-slums-prost | RAN | 31 | none |
| writer-ls-tancredhouse | RAN | 62 | ls_tancredhouse_action |
| writer-ls-templeint-myth | RAN | 70 | ls_templeint_urathmyth_cs_end, ls_templeint_action, ls_templeint_use, script_party_member_say |
| writer-ls-wolong-sizhe | RAN | 21 | ls_wolong_action |
| writer-ls-wolong | RAN | 63 | ls_wolong_use, script_party_member_say |
| writer-ls-wolong2 | RAN | 50 | ls_wolong2_force_alert_action, ls_wolong2_action, ls_wolong2_use, script_party_member_say |
| writer-ls-wolongcaverns-balis | RAN | 74 | none |
| writer-ls-wolongcaverns | RAN | 89 | ls_wolongcaverns_trap1_fire, ls_wolongcaverns_ptrap_fire, ls_wolongcaverns_use, ls_wolongcaverns_trap2_fire, script_party_member_say |
| writer-ls-worldmap-console | RAN | 24 | cmd_iw, cmd_random_encounters |
| writer-ls-worldmap-ghost | RAN | 94 | ls_worldmap1_pick_encounter_stage4, savegame::set_float |
| writer-ls-worldmap-khosani | RAN | 50 | ls_worldmap1_nearest_hills_nav, ls_worldmap1_nearest_forest_nav, ls_worldmap1_nearest_grass_nav, ls_worldmap1_pick_encounter_stage4, savegame::set_float |
| writer-ls-worldmap-phoenix | RAN | 84 | ls_worldmap1_pick_encounter_stage4, savegame::set_float |
| writer-ls-worldmap-serpent-v2 | RAN | 85 | ls_worldmap1_pick_encounter_stage4, savegame::set_float |
| writer-ls-worldmap-serpent | RAN | 59 | none |

## Level-script functions still reached by nothing (53)

Neither a survey run nor a queue scenario's coverage run calls these. The reasons per function are in `reach.md`, "Never reached, with a reason".

| Unit | Function |
|---|---|
| game/level_script_eleh.cpp | `ls_eleh_action` |
| game/level_script_ikaemosl2.cpp | `ls_ikaemosbottomint2_jekhar_remark` |
| game/level_script_iona_ext2.cpp | `ls_ionaext02_rosalind_remark` |
| game/level_script_ionaext.cpp | `ls_ionaext_action` |
| game/level_script_ionaext.cpp | `ls_ionaext_rosl_intro_cs_end` |
| game/level_script_jadetemple.cpp | `jt_lose_item` |
| game/level_script_jadetemple.cpp | `ls_jadetemple_finish` |
| game/level_script_lenele1aa.cpp | `ls_lenele1aa_action` |
| game/level_script_lpalaceint.cpp | `ls_lpalaceint_king_audience_b_cs_end` |
| game/level_script_lpalaceint.cpp | `ls_lpalaceint_king_meeting_aoqi_cs_end` |
| game/level_script_lpalaceint.cpp | `ls_lpalaceint_meeting_with_yago_cs_end` |
| game/level_script_lpalaceint02.cpp | `ls_lpalaceint02_sg_intro_cs_end` |
| game/level_script_masad.cpp | `ls_masad_leaving_cs_end` |
| game/level_script_rand_forest01.cpp | `ls_rand_forest01_action` |
| game/level_script_rand_hills01.cpp | `ls_rand_hills01_action` |
| game/level_script_rand_hills01.cpp | `ls_rand_hills01_goto_khosanistrng` |
| game/level_script_sewers.cpp | `ls_sewer_action` |
| game/level_script_tancredhouse.cpp | `ls_test_use` |
| game/level_script_temple_inside.cpp | `ls_templeint_act2_outro_cs_end` |
| game/level_script_temple_inside.cpp | `ls_templeint_eavesdropping_cs_end` |
| game/level_script_temple_inside.cpp | `ls_templeint_tiger_dismount_cs_end` |
| game/level_script_temple_inside.cpp | `ls_templeint_tiger_escape_cs_end` |
| game/level_script_templeint2.cpp | `goto_credits` |
| game/level_script_wolong_caverns.cpp | `ls_wolongcaverns_action` |
| game/level_script_wolong2.cpp | `ls_wolong2_pijian_death_cs_end` |
| game/level_scripts_common.cpp | `cmd_eax_save_props` |
| game/level_scripts_common.cpp | `lc_entry_add` |
| game/level_scripts_common.cpp | `lc_entry_clear` |
| game/level_scripts_common.cpp | `lc_entry_exists` |
| game/level_scripts_common.cpp | `lc_entry_mark_used` |
| game/level_scripts_common.cpp | `lc_find_by_name` |
| game/level_scripts_common.cpp | `level_ambient_find_at` |
| game/level_scripts_common.cpp | `level_script_reload` |
| game/level_scripts_common.cpp | `level_script_restart` |
| game/level_scripts_common.cpp | `script_alloc_avoid_spline` |
| game/level_scripts_common.cpp | `script_avoid_spline_find_free` |
| game/level_scripts_common.cpp | `script_avoid_spline_in_use` |
| game/level_scripts.cpp | `level_table_display_name` |
| game/level_scripts.cpp | `level_table_find_id` |
| game/level_scripts.cpp | `savegame::automap_label_add` |
| game/level_scripts.cpp | `savegame::automap_label_count` |
| game/level_scripts.cpp | `savegame::automap_label_remove` |
| game/level_scripts.cpp | `savegame::automap_labels_reset_level` |
| game/level_scripts.cpp | `savegame::get_bit` |
| game/level_scripts.cpp | `savegame::get_float` |
| game/level_scripts.cpp | `savegame::hot_button_clear` |
| game/level_scripts.cpp | `savegame::hot_button_set` |
| game/level_scripts.cpp | `savegame::level_item_remove` |
| game/level_scripts.cpp | `savegame::read_thumbnail_file` |
| game/script_internal.cpp | `filename_has_cscript_suffix` |
| game/script_internal.cpp | `script_action_do_state` |
| game/script_internal.cpp | `script_build_avoid_spline` |
| game/script_internal.cpp | `script_check_visit_count` |

## Per scenario

### ls_core-save-load

ls_core-save-load: RAN (game agent, 2026-12-16 07:47); save `testsaves/playthrough/pt-03-lenele-arrival.sav`. Level-script functions called more often than in the load-and-exit baselines: 130.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_slums.cpp (5): ls_lenele1b_init, ls_lenele1b_frame, lsf_lenele_slums_flag_prost1_speaks, lsf_lenele_slums_flag_prost2_speaks, lsf_lenele_slums_flag_ken_speaks
- game/level_scripts.cpp (83): cmd_Preparse_scripts, savegame::report_sizes, savegame::report_read_sizes, savegame::write_party_state, savegame::read_party_state, savegame::write_character, savegame::read_character, savegame::write_groups, savegame::read_groups, savegame::data_offset, savegame::get_visit_count, savegame::get_flag, savegame::set_bit, savegame::set_int, savegame::has_conversation_data, savegame::get_speaker_bit, savegame::set_speaker_bit, savegame::get_topic_bit, savegame::set_topic_bit, savegame::set_quest_bit, savegame::level_item_add, savegame::two_stage_set, savegame::two_stage_get, savegame::hot_button_get, savegame::clear_buffer, savegame::layout_header, savegame::layout_thumbnail, savegame::layout_level_data, savegame::layout_conversation, savegame::layout_items, savegame::layout_inventory, savegame::layout_living, savegame::layout_camera, savegame::layout_item_objects, savegame::layout_quest_flags, savegame::layout_level_items, savegame::layout_two_stage, savegame::layout_automap_labels, savegame::layout_hot_buttons, savegame::write, savegame::write_header, savegame::write_thumbnail, savegame::write_items, savegame::write_inventory, savegame::write_living, savegame::write_camera, savegame::write_item_objects, savegame::chunk_stub, savegame::read, savegame::read_info, savegame::read_header, savegame::read_items, savegame::read_inventory, savegame::read_living, savegame::read_camera, savegame::read_item_objects, savegame::read_level_items, savegame::read_two_stage, savegame::read_automap_labels, savegame::set_pending_load, savegame::pending_load_length, savegame::load_pending, level_script_event_flag_clear, savegame_build_layout, game_stage_set, game_stage_get, savegame_location_allowed, cmd_gamestage, cmd_savegame, cmd_loadgame, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, name_hash_nocase, quest_find_by_name, quest_journal_set_entry, level_script_find, level_script_find_index, savegame_find_hash, conversation_slot_is_mp, savegame_remap_item_hash
- game/level_scripts_common.cpp (25): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, level_trigger_set_exit_by_refname, level_trigger_set_script_use_by_refname, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find, script_npc_near_player, party_count_item_by_name, script_avoid_splines_reset
- game/script_internal.cpp (16): str_copy_append_32, script_object_spawn_at_navpoint, script_parse_navpoints, script_parse_objects, navpoint_find, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_goto, script_action_wander, script_entry_start, script_entry_advance, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist

### ls_iona-levels

ls_iona-levels: RAN (game agent, 2026-12-16 07:10); save `testsaves/playthrough/pt-03-lenele-arrival.sav`. Level-script functions called more often than in the load-and-exit baselines: 167.

- game/level_script_catacombs.cpp (13): ls_catacombs_init, lsf_ball1_used, lsf_ball2_used, lsf_catacombs_boss_dead, ls_catacombs_frame, lsf_catacombs_flag_statues_comment, lsf_catacombs_flag_bones_comment, lsf_catacombs_flag_way_comment, lsf_maindoor_open, ls_catacombs_sync_object_positions, lsf_carados_cutscene, ls_catacombs_lobj_state, ls_catacombs_use
- game/level_script_ikaemosbottomint.cpp (1): ls_ikaemosbottomint_init
- game/level_script_ikaemosext.cpp (2): ls_ikaemosext_init, ls_ikaemosext_frame
- game/level_script_ikaemosext2.cpp (2): ls_ikaemosext2_init, ls_ikaemosext2_frame
- game/level_script_ikaemosl2.cpp (3): ls_ikaemosbottomint2_init, ls_ikaemosbottomint2_frame, ls_ikaemosbottomint2_titus_intro_cs_end
- game/level_script_ikaemosu.cpp (6): ls_ikaemostopint_init, ls_ikaemostopint_frame, ls_ikaemostopint_main_door, lsf_ikaemos_found_boss, lsf_ikaemos_boss_killed, ls_ikaemostopint_use
- game/level_script_iona_ext2.cpp (2): ls_ionaext02_init, ls_ionaext02_frame
- game/level_script_ionaext.cpp (9): ls_ionaext_init, ls_ionaext_frame, lsf_iona_ext_flag_chick_cam, lsf_iona_ext_played_intro, ls_ionaext_nar_iona_cs_end, lsf_iona_ext_flag_sweep, lsf_iona_ext_flag_wood_cam, lsf_iona_ext_found_rosalind, ls_ionaext_fade_place_party_frame
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_lenele3d.cpp (1): ls_ionaext02_leave
- game/level_script_sewers.cpp (16): ls_sewer_init, ls_sewerboss_init, ls_sewerboss_leave, ls_sewer_frame, lsf_sewer_flag_scene_a, lsf_sewer_flag_found_crate, lsf_sewers_flag_crate_comment, lsf_sewers_flag_different_comment, lsf_sewers_flag_passage_comment, lsf_sewers_flag_doll_comment, lsf_sewers_flag_where_comment, lsf_sewers_flag_smell_comment, ls_sewerboss_frame, ls_sewerboss_golems_dead, lsf_sewer_found_tb, ls_sewer_use
- game/level_scripts.cpp (55): savegame::data_offset, savegame::get_visit_count, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::get_int, savegame::set_int, savegame::init_conversation_slot, savegame::has_conversation_data, savegame::set_speaker_bit, savegame::set_topic_bit, savegame::set_quest_bit, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_set, savegame::two_stage_get, savegame::hot_button_get, savegame::clear_buffer, savegame::layout_header, savegame::layout_thumbnail, savegame::layout_level_data, savegame::layout_conversation, savegame::layout_items, savegame::layout_inventory, savegame::layout_living, savegame::layout_camera, savegame::layout_item_objects, savegame::layout_quest_flags, savegame::layout_level_items, savegame::layout_two_stage, savegame::layout_automap_labels, savegame::layout_hot_buttons, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, savegame_build_layout, game_stage_set, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_use, name_hash_nocase, quest_find_by_name, quest_journal_set_entry, level_script_find, level_script_find_index, savegame_find_hash
- game/level_scripts_common.cpp (40): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_play_cutscene, level_trigger_set_exit, level_trigger_set_script_use, level_trigger_set_exit_by_refname, level_trigger_set_script_use_by_refname, level_trigger_trip, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find, script_party_member_say, script_object_set_disabled, script_npc_set_disabled, script_object_receive_go, script_npc_send_go, script_object_near_player, script_player_near_navpoint, script_npc_near_player, script_object_is_dead, script_npc_is_dead, party_count_item_by_name, script_party_acquire_item, party_set_level, script_avoid_splines_reset
- game/script_internal.cpp (16): str_copy_append_32, script_object_spawn_at_navpoint, script_parse_navpoints, script_parse_objects, navpoint_find, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_die, script_action_wander, script_action_follow, script_action_combat_mode, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist

### ls_lenele-test-level

ls_lenele-test-level: RAN (game agent, 2026-12-16 07:35); save `testsaves/playthrough/pt-01-masad-after-barbarian.sav`. Level-script functions called more often than in the load-and-exit baselines: 86.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_masad.cpp (5): ls_masad_init, ls_masad_game_pre_intro_cs_end, ls_masad_game_intro_cs_end, ls_masad_leave, ls_masad_use
- game/level_script_test.cpp (3): ls_test_init, ls_test_frame, ls_test_leave
- game/level_scripts.cpp (44): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::get_int, savegame::set_int, savegame::init_conversation_slot, savegame::set_quest_bit, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_set, savegame::hot_button_get, savegame::clear_buffer, savegame::layout_header, savegame::layout_thumbnail, savegame::layout_level_data, savegame::layout_conversation, savegame::layout_items, savegame::layout_inventory, savegame::layout_living, savegame::layout_camera, savegame::layout_item_objects, savegame::layout_quest_flags, savegame::layout_level_items, savegame::layout_two_stage, savegame::layout_automap_labels, savegame::layout_hot_buttons, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, savegame_build_layout, level_create_world_effects, level_script_select, level_script_load_steps, navpoints_reset, level_script_use, quest_journal_set_entry, level_script_find_index, savegame_find_hash
- game/level_scripts_common.cpp (30): level_check_triggers, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_script_leave, level_apply_pending_change, script_play_cutscene, level_trigger_set_script_use, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find, script_party_member_say, script_object_is_type5, script_object_near_player, script_player_near_navpoint, script_object_is_dead, script_npc_is_dead, script_player_has_equipped, script_party_acquire_item, party_set_level, script_avoid_splines_reset
- game/script_internal.cpp (3): str_copy_append_32, navpoint_get_position, script_action_wander

### ls_temples-palace-sneak

ls_temples-palace-sneak: RAN (game agent, 2026-12-16 07:17); save `testsaves/playthrough/pt-05-palace-ring-of-darkness.sav`. Level-script functions called more often than in the load-and-exit baselines: 26.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_lpalaceint.cpp (2): ls_lpalaceint_frame, ls_lpalaceint_use
- game/level_scripts.cpp (9): savegame::data_offset, savegame::get_flag, savegame::set_bit, savegame::two_stage_get, savegame::hot_button_get, game_stage_get, name_hash_nocase, level_script_find_index, savegame_find_hash
- game/level_scripts_common.cpp (10): level_check_triggers, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_find_character, script_party_member_say, script_object_receive_go, script_npc_send_go
- game/script_internal.cpp (4): script_action_walk_to, script_action_wait_at, script_action_goto, script_entry_check_done

### ls_temples-palace02

ls_temples-palace02: RAN (game agent, 2026-12-16 07:21); save `testsaves/playthrough/pt-35-lenele-palace-khosani-scrolls.sav`. Level-script functions called more often than in the load-and-exit baselines: 86.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_lpalaceint.cpp (2): ls_lpalaceint_init, ls_lpalaceint_frame
- game/level_script_lpalaceint02.cpp (2): ls_lpalaceint02_frame, ls_lpalaceint02_use
- game/level_scripts.cpp (46): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::get_int, savegame::set_int, savegame::init_conversation_slot, savegame::set_quest_bit, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_get, savegame::hot_button_get, savegame::clear_buffer, savegame::layout_header, savegame::layout_thumbnail, savegame::layout_level_data, savegame::layout_conversation, savegame::layout_items, savegame::layout_inventory, savegame::layout_living, savegame::layout_camera, savegame::layout_item_objects, savegame::layout_quest_flags, savegame::layout_level_items, savegame::layout_two_stage, savegame::layout_automap_labels, savegame::layout_hot_buttons, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, savegame_build_layout, game_stage_set, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, navpoints_reset, name_hash_nocase, quest_journal_set_entry, level_script_find, savegame_find_hash
- game/level_scripts_common.cpp (29): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, level_script_parse_table, script_object_find, script_object_find_character, script_party_member_say, script_object_set_disabled, script_npc_set_disabled, script_object_near_player, script_npc_near_player, script_object_is_dead, script_npc_is_dead, script_party_acquire_item, party_set_level, script_avoid_splines_reset
- game/script_internal.cpp (6): str_copy_append_32, script_action_walk_to, script_action_wait_at, script_entry_start, script_entry_advance, script_entry_check_done

### ls_temples-temple-tiger

ls_temples-temple-tiger: RAN (game agent, 2026-12-16 07:23); save `testsaves/playthrough/pt-18-temple-before-tiger-rider.sav`. Level-script functions called more often than in the load-and-exit baselines: 30.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_temple_inside.cpp (3): ls_templeint_frame, ls_templeint_tiger_intro_cs_end, ls_templeint_use
- game/level_scripts.cpp (12): savegame::data_offset, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::quest_evaluate, savegame::two_stage_get, savegame::hot_button_get, name_hash_nocase, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (11): level_check_triggers, level_trigger_point_left_of_line, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_cutscene_done, script_object_find_character, script_party_member_say, script_player_near_navpoint
- game/script_internal.cpp (3): navpoint_get_position, script_entry_check_done, script_entry_jump_to_sequence

### ls_temples-templeint2-ending1

ls_temples-templeint2-ending1: RAN (game agent, 2026-12-16 07:54); save `testsaves/playthrough/pt-42b-temple-machival-nearly-dead.sav`. Level-script functions called more often than in the load-and-exit baselines: 54.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_templeint2.cpp (10): ls_templeint2_frame, ls_templeint2_act4_cs_end, lsf_urath_killed, lsf_joseph_killed, lsf_mach_killed, ls_templeint2_machival_death_cs_end, ls_templeint2_enter_forge, ls_templeint2_enter_forge_cs_end, ls_templeint2_black_knight_revive, ls_templeint2_use
- game/level_scripts.cpp (13): savegame::data_offset, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::quest_evaluate, savegame::two_stage_get, savegame::hot_buttons_clear_member, savegame::hot_button_get, level_ambient_pause_all, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (19): level_check_triggers, level_find_player_starts, script_place_party_at_starts, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_cutscene_done, script_play_cutscene, script_object_find_character, script_party_member_say, script_object_set_disabled, script_npc_set_disabled, script_object_goto_label, script_npc_goto_label, script_player_near_navpoint, script_object_is_dead, script_npc_is_dead
- game/script_internal.cpp (11): script_parse_navpoint, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_goto, script_action_combat_mode, script_action_replace_weapon, script_action_replace_armor, script_entry_check_done, script_entry_jump_to_sequence

### ls_temples-templeint2-ending2

ls_temples-templeint2-ending2: RAN (game agent, 2026-12-16 07:56); save `testsaves/playthrough/pt-43-temple-before-the-endings.sav`. Level-script functions called more often than in the load-and-exit baselines: 32.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_templeint2.cpp (9): ls_templeint2_frame, ls_templeint2_act4_cs_end, lsf_urath_killed, lsf_joseph_killed, lsf_mach_killed, ls_templeint2_enter_forge, ls_templeint2_black_knight_revive, ls_templeint2_use, ls_templeint2_leave_temple_cs_end
- game/level_scripts.cpp (3): savegame::two_stage_get, level_ambient_pause_all, level_ambient_unpause_all
- game/level_scripts_common.cpp (9): level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_cutscene_done, script_play_cutscene, script_object_goto_label, script_npc_goto_label
- game/script_internal.cpp (10): script_parse_navpoint, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_goto, script_action_combat_mode, script_action_replace_weapon, script_action_replace_armor, script_entry_check_done, script_entry_jump_to_sequence

### ls_wolong-liangshan-after

ls_wolong-liangshan-after: RAN (game agent, 2026-12-16 07:57); save `testsaves/playthrough/pt-27-liangshan-ring-of-forest.sav`. Level-script functions called more often than in the load-and-exit baselines: 40.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_liangshan.cpp (16): ls_liangshan_frame, lsf_liangshan_flag_pit_comment, lsf_liangshan_flag_stone_comment, lsf_liangshan_flag_village_comment, lsf_liangshan_flag_lair_comment, lsf_liangshan_flag_shrine_comment, lsf_liangshan_flag_grave_comment, lsf_liangshan_flag_noise_comment, lsf_liangshan_flag_bones_comment, lsf_liangshan_flag_wave2, lsf_liangshan_flag_wave3, lsf_liangshan_flag_wave4, lsf_liangshan_flag_finished_quest, ls_liangshan_poison_check, lsf_li_intro, ls_liangshan_use
- game/level_scripts.cpp (11): savegame::data_offset, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::quest_evaluate, savegame::hot_button_get, level_script_use, name_hash_nocase, savegame_find_hash
- game/level_scripts_common.cpp (10): level_check_triggers, level_trigger_point_left_of_line, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_find, script_party_member_say, script_player_near_navpoint
- game/script_internal.cpp (2): navpoint_get_position, script_entry_check_done

### ls_world-khosanistrng-act4

ls_world-khosanistrng-act4: RAN (game agent, 2026-12-16 07:59); save `testsaves/playthrough/pt-31-act4-khosani-stronghold.sav`. Level-script functions called more often than in the load-and-exit baselines: 17.

- game/level_script_khosanistrng.cpp (2): ls_khosanistrng_frame, lsf_khosani_strng_talked_to_portal
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_scripts.cpp (6): savegame::data_offset, savegame::get_flag, savegame::set_bit, savegame::two_stage_get, savegame::hot_button_get, savegame_find_hash
- game/level_scripts_common.cpp (6): level_check_triggers, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_apply_pending_change, script_player_near_navpoint
- game/script_internal.cpp (2): navpoint_get_position, script_action_wait_at

### ls_world-worldmap-early-v2

ls_world-worldmap-early-v2: RAN (game agent, 2026-12-16 08:22); save `testsaves/playthrough/pt-02-worldmap-after-masad.sav`. Level-script functions called more often than in the load-and-exit baselines: 46.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_worldmap.cpp (6): ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_pick_encounter_early, ls_worldmap1_nearest_hills_nav, ls_worldmap1_nearest_forest_nav, ls_worldmap1_nearest_grass_nav
- game/level_scripts.cpp (17): savegame::set_visit_count, savegame::inc_visit_count, savegame::set_bit, savegame::set_int, savegame::set_float, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_find, level_script_find_index
- game/level_scripts_common.cpp (18): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, level_script_parse_table, script_avoid_splines_reset
- game/script_internal.cpp (4): str_copy_append_32, script_action_wait_at, script_action_follow, script_action_combat_mode

### ls_world-worldmap-early

ls_world-worldmap-early: RAN (game agent, 2026-12-16 08:00); save `testsaves/playthrough/pt-02-worldmap-after-masad.sav`. Level-script functions called more often than in the load-and-exit baselines: 24.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_worldmap.cpp (13): ls_worldmap1_init, ls_worldmap1_setup_lenele, ls_worldmap1_setup_masad, ls_worldmap1_setup_iona, ls_worldmap1_setup_ikaemos, ls_worldmap1_setup_khosani, ls_worldmap1_setup_jadetemple, ls_worldmap1_setup_wolong, ls_worldmap1_setup_liangshan, ls_worldmap1_frame, ls_worldmap1_roll_encounter, cmd_iw, cmd_random_encounters
- game/level_scripts.cpp (3): savegame::data_offset, savegame::set_bit, game_stage_get
- game/level_scripts_common.cpp (7): level_check_triggers, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_apply_pending_change, level_trigger_set_exit, level_trigger_set_script_use

### ls_world-worldmap-stage15-v2

ls_world-worldmap-stage15-v2: RAN (game agent, 2026-12-16 08:23); save `testsaves/playthrough/pt-38-khosani-rings-of-light-and-stone.sav`. Level-script functions called more often than in the load-and-exit baselines: 65.

- game/level_script_khosanistrng.cpp (2): ls_khosanistrng_frame, lsf_khosani_strng_talked_to_portal
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_rand_forestnite1.cpp (1): ls_rand_forestnite1_frame
- game/level_script_worldmap.cpp (16): ls_worldmap1_init, ls_worldmap1_setup_lenele, ls_worldmap1_setup_masad, ls_worldmap1_setup_iona, ls_worldmap1_setup_ikaemos, ls_worldmap1_setup_khosani, ls_worldmap1_setup_jadetemple, ls_worldmap1_setup_wolong, ls_worldmap1_setup_liangshan, ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_nearest_hills_nav, ls_worldmap1_nearest_forest_nav, ls_worldmap1_nearest_grass_nav, ls_worldmap1_pick_encounter_stage15, ls_worldmap1_leave
- game/level_scripts.cpp (20): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_bit, savegame::set_int, savegame::set_float, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_find, level_script_find_index, savegame_find_hash
- game/level_scripts_common.cpp (21): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, level_trigger_set_exit, level_trigger_set_script_use, level_script_parse_table, party_count_item_by_name, script_avoid_splines_reset
- game/script_internal.cpp (4): str_copy_append_32, navpoint_get_position, script_action_wait_at, script_action_wander

### ls_world-worldmap-stage15

ls_world-worldmap-stage15: RAN (game agent, 2026-12-16 08:01); save `testsaves/playthrough/pt-38-khosani-rings-of-light-and-stone.sav`. Level-script functions called more often than in the load-and-exit baselines: 54.

- game/level_script_khosanistrng.cpp (2): ls_khosanistrng_frame, lsf_khosani_strng_talked_to_portal
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_worldmap.cpp (12): ls_worldmap1_init, ls_worldmap1_setup_lenele, ls_worldmap1_setup_masad, ls_worldmap1_setup_iona, ls_worldmap1_setup_ikaemos, ls_worldmap1_setup_khosani, ls_worldmap1_setup_jadetemple, ls_worldmap1_setup_wolong, ls_worldmap1_setup_liangshan, ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_leave
- game/level_scripts.cpp (20): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_bit, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_use, level_script_find, level_script_find_index, level_format_display_name, savegame_find_hash
- game/level_scripts_common.cpp (18): level_check_triggers, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_script_leave, level_apply_pending_change, level_trigger_set_exit, level_trigger_set_script_use, level_script_parse_table, script_avoid_splines_reset
- game/script_internal.cpp (1): str_copy_append_32

### ls_world-worldmap-stage4

ls_world-worldmap-stage4: RAN (game agent, 2026-12-16 08:03); save `testsaves/playthrough/pt-15-worldmap-after-serpent-rider.sav`. Level-script functions called more often than in the load-and-exit baselines: 45.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_rand_hills01.cpp (2): ls_rand_hills01_init, ls_rand_hills01_frame
- game/level_script_worldmap.cpp (6): ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_nearest_hills_nav, ls_worldmap1_nearest_forest_nav, ls_worldmap1_nearest_grass_nav, ls_worldmap1_pick_encounter_stage4
- game/level_scripts.cpp (18): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::set_bit, savegame::set_int, savegame::set_float, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_find, level_script_find_index
- game/level_scripts_common.cpp (17): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_script_leave, level_apply_pending_change, level_script_parse_table, script_avoid_splines_reset
- game/script_internal.cpp (1): str_copy_append_32

### ls_world-worldmap-stage9-v2

ls_world-worldmap-stage9-v2: RAN (game agent, 2026-12-16 08:24); save `testsaves/playthrough/pt-26-liangshan-arrival.sav`. Level-script functions called more often than in the load-and-exit baselines: 86.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_liangshan.cpp (15): ls_liangshan_frame, lsf_liangshan_flag_pit_comment, lsf_liangshan_flag_stone_comment, lsf_liangshan_flag_village_comment, lsf_liangshan_flag_lair_comment, lsf_liangshan_flag_shrine_comment, lsf_liangshan_flag_grave_comment, lsf_liangshan_flag_noise_comment, lsf_liangshan_flag_bones_comment, lsf_liangshan_flag_wave2, lsf_liangshan_flag_wave3, lsf_liangshan_flag_wave4, lsf_liangshan_flag_finished_quest, ls_liangshan_poison_check, lsf_li_intro
- game/level_script_worldmap.cpp (15): ls_worldmap1_init, ls_worldmap1_setup_lenele, ls_worldmap1_setup_masad, ls_worldmap1_setup_iona, ls_worldmap1_setup_ikaemos, ls_worldmap1_setup_khosani, ls_worldmap1_setup_jadetemple, ls_worldmap1_setup_wolong, ls_worldmap1_setup_liangshan, ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_pick_encounter_stage9, ls_worldmap1_nearest_desert_nav, ls_worldmap1_nearest_orenian_nav, ls_worldmap1_leave
- game/level_scripts.cpp (23): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_bit, savegame::get_int, savegame::set_int, savegame::set_float, savegame::level_item_add, savegame::level_item_has, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_find, level_script_find_index, savegame_find_hash
- game/level_scripts_common.cpp (27): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, level_trigger_set_exit, level_trigger_set_script_use, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find, script_object_near_player, script_player_near_navpoint, script_object_is_dead, script_npc_is_dead, script_avoid_splines_reset
- game/script_internal.cpp (5): str_copy_append_32, navpoint_get_position, script_action_wait_at, script_action_wander, script_entry_check_done

### ls_world-worldmap-stage9

ls_world-worldmap-stage9: RAN (game agent, 2026-12-16 08:04); save `testsaves/playthrough/pt-26-liangshan-arrival.sav`. Level-script functions called more often than in the load-and-exit baselines: 76.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_liangshan.cpp (15): ls_liangshan_frame, lsf_liangshan_flag_pit_comment, lsf_liangshan_flag_stone_comment, lsf_liangshan_flag_village_comment, lsf_liangshan_flag_lair_comment, lsf_liangshan_flag_shrine_comment, lsf_liangshan_flag_grave_comment, lsf_liangshan_flag_noise_comment, lsf_liangshan_flag_bones_comment, lsf_liangshan_flag_wave2, lsf_liangshan_flag_wave3, lsf_liangshan_flag_wave4, lsf_liangshan_flag_finished_quest, ls_liangshan_poison_check, lsf_li_intro
- game/level_script_worldmap.cpp (12): ls_worldmap1_init, ls_worldmap1_setup_lenele, ls_worldmap1_setup_masad, ls_worldmap1_setup_iona, ls_worldmap1_setup_ikaemos, ls_worldmap1_setup_khosani, ls_worldmap1_setup_jadetemple, ls_worldmap1_setup_wolong, ls_worldmap1_setup_liangshan, ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_leave
- game/level_scripts.cpp (20): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_bit, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_use, level_script_find, level_script_find_index, level_format_display_name, savegame_find_hash
- game/level_scripts_common.cpp (25): level_check_triggers, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_script_leave, level_apply_pending_change, level_trigger_set_exit, level_trigger_set_script_use, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find, script_object_near_player, script_player_near_navpoint, script_object_is_dead, script_npc_is_dead, script_avoid_splines_reset
- game/script_internal.cpp (3): str_copy_append_32, navpoint_get_position, script_entry_check_done

### ui_screens-menus

ui_screens-menus: RAN (game agent, 2026-12-16 08:48); save `testsaves/01-barbarian-fighter.sav`. Level-script functions called more often than in the load-and-exit baselines: 4.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_scripts.cpp (2): savegame::set_bit, savegame::hot_button_get
- game/level_scripts_common.cpp (1): level_apply_pending_change

### writer-ls-catacombs

writer-ls-catacombs: RAN (game agent, 2026-12-16 08:27); save `testsaves/playthrough/pt-06-iona-rosalind-joined.sav`. Level-script functions called more often than in the load-and-exit baselines: 89.

- game/level_script_catacombs.cpp (15): ls_catacombs_init, lsf_ball1_used, lsf_ball2_used, lsf_catacombs_boss_dead, ls_catacombs_frame, lsf_catacombs_flag_statues_comment, lsf_catacombs_flag_bones_comment, lsf_catacombs_flag_way_comment, lsf_maindoor_open, lsf_catacombs_flag_iona_comment, ls_catacombs_sync_object_positions, lsf_carados_cutscene, ls_carados_intro_cs_end, ls_catacombs_lobj_state, ls_catacombs_use
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_scripts.cpp (29): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::get_int, savegame::set_int, savegame::init_conversation_slot, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_set, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, level_create_world_effects, level_script_select, level_script_load_steps, navpoints_reset, level_script_use, name_hash_nocase, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (31): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_cutscene_done, level_trigger_trip, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find, script_object_find_character, script_party_member_say, script_object_goto_label, script_npc_goto_label, script_player_near_navpoint, script_object_is_dead, script_npc_is_dead, party_count_item_by_name, script_avoid_splines_reset
- game/script_internal.cpp (13): str_copy_append_32, script_object_spawn_at_navpoint, script_parse_navpoint, script_parse_objects, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_goto, script_action_wander, script_action_replace_armor, script_entry_check_done, script_entry_jump_to_sequence

### writer-ls-console

writer-ls-console: RAN (game agent, 2026-12-16 08:28); save `testsaves/playthrough/pt-03-lenele-arrival.sav`. Level-script functions called more often than in the load-and-exit baselines: 60.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_slums.cpp (4): ls_lenele1b_frame, lsf_lenele_slums_flag_prost1_speaks, lsf_lenele_slums_flag_prost2_speaks, lsf_lenele_slums_flag_ken_speaks
- game/level_scripts.cpp (33): cmd_Preparse_scripts, savegame::report_sizes, savegame::write_party_state, savegame::write_character, savegame::write_groups, savegame::data_offset, savegame::get_visit_count, savegame::get_flag, savegame::set_bit, savegame::has_conversation_data, savegame::set_speaker_bit, savegame::set_topic_bit, savegame::two_stage_get, savegame::hot_button_get, savegame::write, savegame::write_header, savegame::write_thumbnail, savegame::write_items, savegame::write_inventory, savegame::write_living, savegame::write_camera, savegame::write_item_objects, savegame::chunk_stub, game_stage_set, savegame_location_allowed, cmd_gamestage, cmd_savegame, cmd_door_open, name_hash_nocase, cmd_door_close, cmd_door_toggle, savegame_find_hash, conversation_slot_is_mp
- game/level_scripts_common.cpp (12): cmd_dont_load_fx, cmd_do_frame_callback, level_check_triggers, level_trigger_point_left_of_line, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, cmd_No_cutscenes, script_object_find, script_npc_near_player
- game/script_internal.cpp (10): navpoint_get_position, script_action_wait_at, script_action_play_action, script_action_goto, script_action_wander, script_entry_start, script_entry_advance, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist

### writer-ls-eleh-lift

writer-ls-eleh-lift: RAN (game agent, 2026-12-16 08:29); save `testsaves/playthrough/pt-20-eleh-joseph-found.sav`. Level-script functions called more often than in the load-and-exit baselines: 28.

- game/level_script_eleh.cpp (2): ls_eleh_frame, ls_eleh_fade_place_party_frame
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_scripts.cpp (9): savegame::data_offset, savegame::get_flag, savegame::set_bit, savegame::two_stage_get, savegame::hot_button_get, script_object_suspend, script_object_resume_index, name_hash_nocase, savegame_find_hash
- game/level_scripts_common.cpp (9): level_check_triggers, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_resume, script_object_find_character, script_player_near_navpoint
- game/script_internal.cpp (7): navpoint_get_position, script_action_wait_at, script_action_goto, script_action_wander, script_action_combat_mode, script_entry_check_done, script_object_near_player_dist

### writer-ls-eleh

writer-ls-eleh: RAN (game agent, 2026-12-16 08:32); save `testsaves/playthrough/pt-19-act3-eleh.sav`. Level-script functions called more often than in the load-and-exit baselines: 30.

- game/level_script_eleh.cpp (3): ls_eleh_frame, ls_eleh_fade_place_party_frame, ls_eleh_use
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_scripts.cpp (12): savegame::data_offset, savegame::get_flag, savegame::set_bit, savegame::set_quest_bit, savegame::two_stage_get, savegame::hot_button_get, script_object_suspend, script_object_resume_index, level_script_use, name_hash_nocase, quest_journal_set_entry, savegame_find_hash
- game/level_scripts_common.cpp (10): level_check_triggers, level_trigger_point_left_of_line, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_resume, script_object_find_character, script_party_member_say
- game/script_internal.cpp (4): script_action_wait_at, script_action_wander, script_entry_check_done, script_object_near_player_dist

### writer-ls-forest-tome

writer-ls-forest-tome: RAN (game agent, 2026-12-16 08:34); save `testsaves/playthrough/pt-33-iona-yago-found.sav`. Level-script functions called more often than in the load-and-exit baselines: 45.

- game/level_script_iona_ext2.cpp (1): ls_ionaext02_frame
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_rand_forest01.cpp (2): ls_rand_forest01_init, ls_rand_forest01_frame
- game/level_scripts.cpp (17): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_bit, savegame::init_conversation_slot, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_find_index, savegame_find_hash
- game/level_scripts_common.cpp (21): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, level_script_parse_table, script_object_set_disabled, script_npc_set_disabled, party_count_item_by_name, script_avoid_splines_reset
- game/script_internal.cpp (3): str_copy_append_32, script_action_walk_to, script_entry_check_done

### writer-ls-grassland-korel

writer-ls-grassland-korel: RAN (game agent, 2026-12-16 08:36); save `testsaves/05-lord-korel.sav`. Level-script functions called more often than in the load-and-exit baselines: 9.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_scripts.cpp (1): savegame::hot_button_get
- game/level_scripts_common.cpp (6): level_check_triggers, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change
- game/script_internal.cpp (1): script_entry_check_done

### writer-ls-grassland-zane

writer-ls-grassland-zane: RAN (game agent, 2026-12-16 08:44); save `testsaves/06-zane.sav`. Level-script functions called more often than in the load-and-exit baselines: 18.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_scripts.cpp (6): savegame::get_int, savegame::set_int, savegame::hot_button_get, script_object_suspend, script_object_resume_index, conversation_execute_action
- game/level_scripts_common.cpp (10): level_check_triggers, level_trigger_point_left_of_line, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_resume, script_object_goto_label, script_npc_goto_label
- game/script_internal.cpp (1): script_action_goto

### writer-ls-ikaemos

writer-ls-ikaemos: RAN (game agent, 2026-12-16 08:47); save `testsaves/playthrough/pt-13-worldmap-after-phoenix-rider.sav`. Level-script functions called more often than in the load-and-exit baselines: 87.

- game/level_script_ikaemosbottomint.cpp (1): ls_ikaemosbottomint_init
- game/level_script_ikaemosext.cpp (2): ls_ikaemosext_init, ls_ikaemosext_frame
- game/level_script_ikaemosu.cpp (7): ls_ikaemostopint_init, ls_ikaemostopint_frame, ls_ikaemostopint_main_door, lsf_ikaemos_found_boss, ls_ikaemos_pking_intro_cs_end, lsf_ikaemos_boss_killed, ls_ikaemostopint_use
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_worldmap.cpp (2): ls_worldmap1_frame, ls_worldmap1_roll_encounter
- game/level_scripts.cpp (31): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::init_conversation_slot, savegame::set_quest_bit, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_set, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_use, level_script_find, level_script_find_index, level_ambient_pause_all, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (31): level_check_triggers, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_cutscene_done, script_play_cutscene, level_trigger_set_script_use, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find, script_object_find_character, script_party_member_say, script_object_receive_go, script_npc_send_go, script_player_near_navpoint, script_object_is_dead, script_npc_is_dead, party_count_item_by_name, script_avoid_splines_reset
- game/script_internal.cpp (12): str_copy_append_32, script_object_spawn_at_navpoint, script_parse_navpoint, script_parse_objects, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_wander, script_action_combat_mode, script_entry_check_done, script_navpoint_near_player_dist, script_entry_jump_to_sequence

### writer-ls-ikaemosext2

writer-ls-ikaemosext2: RAN (game agent, 2026-12-16 08:49); save `testsaves/playthrough/pt-39-iona-luminar-trapped.sav`. Level-script functions called more often than in the load-and-exit baselines: 51.

- game/level_script_ikaemosext2.cpp (2): ls_ikaemosext2_init, ls_ikaemosext2_frame
- game/level_script_iona_ext2.cpp (1): ls_ionaext02_frame
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_scripts.cpp (23): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::set_quest_bit, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, level_create_world_effects, level_script_select, level_script_load_steps, navpoints_reset, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (21): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_cutscene_done, level_script_parse_table, script_object_find, script_object_near_player, script_avoid_splines_reset
- game/script_internal.cpp (3): str_copy_append_32, script_action_walk_to, script_entry_check_done

### writer-ls-ionaext-lift

writer-ls-ionaext-lift: RAN (game agent, 2026-12-16 08:51); save `testsaves/playthrough/pt-06-iona-rosalind-joined.sav`. Level-script functions called more often than in the load-and-exit baselines: 33.

- game/level_script_ionaext.cpp (7): ls_ionaext_frame, lsf_iona_ext_flag_chick_cam, lsf_iona_ext_played_intro, lsf_iona_ext_flag_sweep, lsf_iona_ext_flag_wood_cam, lsf_iona_ext_found_rosalind, ls_ionaext_fade_place_party_frame
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_scripts.cpp (8): savegame::data_offset, savegame::get_flag, savegame::set_bit, savegame::two_stage_get, savegame::hot_button_get, script_object_suspend, script_object_resume_index, savegame_find_hash
- game/level_scripts_common.cpp (9): level_check_triggers, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_resume, script_object_find_character, script_player_near_navpoint
- game/script_internal.cpp (8): navpoint_get_position, script_action_wait_at, script_action_goto, script_action_wander, script_action_combat_mode, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist

### writer-ls-ionaext

writer-ls-ionaext: RAN (game agent, 2026-12-16 08:54); save `testsaves/playthrough/pt-05-palace-ring-of-darkness.sav`. Level-script functions called more often than in the load-and-exit baselines: 83.

- game/level_script_ionaext.cpp (9): ls_ionaext_init, ls_ionaext_frame, lsf_iona_ext_flag_chick_cam, lsf_iona_ext_played_intro, ls_ionaext_nar_iona_cs_end, lsf_iona_ext_flag_sweep, lsf_iona_ext_flag_wood_cam, lsf_iona_ext_found_rosalind, ls_ionaext_fade_place_party_frame
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_lpalaceint.cpp (1): ls_lpalaceint_frame
- game/level_scripts.cpp (33): savegame::data_offset, savegame::get_visit_count, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::init_conversation_slot, savegame::set_speaker_bit, savegame::set_topic_bit, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, navpoints_reset, script_object_suspend, name_hash_nocase, quest_find_by_name, level_script_find_index, level_ambient_pause_all, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (27): level_check_triggers, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_cutscene_done, script_play_cutscene, level_script_parse_table, script_object_find, script_object_find_character, script_object_receive_go, script_npc_send_go, script_object_goto_label, script_npc_goto_label, script_object_near_player, script_player_near_navpoint, script_avoid_splines_reset
- game/script_internal.cpp (12): str_copy_append_32, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_goto, script_action_wander, script_action_replace_armor, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist, script_entry_jump_to_sequence

### writer-ls-ionaext02

writer-ls-ionaext02: RAN (game agent, 2026-12-16 08:56); save `testsaves/playthrough/pt-32-act4-after-ulsadana.sav`. Level-script functions called more often than in the load-and-exit baselines: 74.

- game/level_script_iona_ext2.cpp (2): ls_ionaext02_init, ls_ionaext02_frame
- game/level_script_khosanistrng.cpp (2): ls_khosanistrng_frame, lsf_khosani_strng_talked_to_portal
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_lenele3d.cpp (1): ls_ionaext02_leave
- game/level_script_worldmap.cpp (12): ls_worldmap1_init, ls_worldmap1_setup_lenele, ls_worldmap1_setup_masad, ls_worldmap1_setup_iona, ls_worldmap1_setup_ikaemos, ls_worldmap1_setup_khosani, ls_worldmap1_setup_jadetemple, ls_worldmap1_setup_wolong, ls_worldmap1_setup_liangshan, ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_leave
- game/level_scripts.cpp (29): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::init_conversation_slot, savegame::set_quest_bit, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, script_object_suspend, script_object_resume_index, level_script_find, level_script_find_index, savegame_find_hash
- game/level_scripts_common.cpp (25): level_check_triggers, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_script_leave, level_apply_pending_change, level_trigger_set_exit, level_trigger_set_script_use, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_resume, script_object_find, script_object_find_character, script_player_near_navpoint, script_npc_near_player, script_avoid_splines_reset
- game/script_internal.cpp (2): str_copy_append_32, navpoint_get_position

### writer-ls-jadetemple-qifeng

writer-ls-jadetemple-qifeng: RAN (game agent, 2026-12-16 09:04); save `testsaves/playthrough/pt-30-jade-temple-ring-of-jade.sav`. Level-script functions called more often than in the load-and-exit baselines: 23.

- game/level_script_jadetemple.cpp (3): ls_jadetemple_frame, lsf_tg_intro, lsf_murod_intro
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_scripts.cpp (10): savegame::data_offset, savegame::get_flag, savegame::set_bit, savegame::set_quest_bit, savegame::two_stage_get, savegame::hot_button_get, script_object_suspend, script_object_resume_index, quest_journal_set_entry, savegame_find_hash
- game/level_scripts_common.cpp (8): level_check_triggers, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_resume, script_object_find_character
- game/script_internal.cpp (1): script_entry_check_done

### writer-ls-jadetemple-v2

writer-ls-jadetemple-v2: RAN (game agent, 2026-12-16 09:06); save `testsaves/playthrough/pt-33-iona-yago-found.sav`. Level-script functions called more often than in the load-and-exit baselines: 71.

- game/level_script_iona_ext2.cpp (1): ls_ionaext02_frame
- game/level_script_jadetemple.cpp (3): ls_jadetemple_init, ls_jadetemple_frame, lsf_tiger2_dead
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_worldmap.cpp (12): ls_worldmap1_init, ls_worldmap1_setup_lenele, ls_worldmap1_setup_masad, ls_worldmap1_setup_iona, ls_worldmap1_setup_ikaemos, ls_worldmap1_setup_khosani, ls_worldmap1_setup_jadetemple, ls_worldmap1_setup_wolong, ls_worldmap1_setup_liangshan, ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_leave
- game/level_scripts.cpp (25): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::get_int, savegame::set_int, savegame::quest_evaluate, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_find, level_script_find_index, savegame_find_hash
- game/level_scripts_common.cpp (26): level_check_triggers, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_script_leave, level_apply_pending_change, level_trigger_set_exit, level_trigger_set_script_use, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find, script_object_find_character, script_object_goto_label, script_npc_goto_label, script_object_is_dead, script_npc_is_dead, script_avoid_splines_reset
- game/script_internal.cpp (3): str_copy_append_32, script_action_die, script_action_goto

### writer-ls-jadetemple

writer-ls-jadetemple: RAN (game agent, 2026-12-16 09:10); save `testsaves/playthrough/pt-28-jade-temple-arrival.sav`. Level-script functions called more often than in the load-and-exit baselines: 65.

- game/level_script_jadetemple.cpp (8): ls_jadetemple_frame, lsf_tg_intro, ls_jadetemple_tiger_ghost_intro_cs_end, lsf_murod_intro, ls_jadetemple_murod_intro_cs_end, ls_jadetemple_murod_trans_cs_end, ls_jadetemple_murod_death_cs_end, ls_jadetemple_action
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_scripts.cpp (20): savegame::data_offset, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::get_int, savegame::set_int, savegame::set_quest_bit, savegame::quest_evaluate, savegame::two_stage_set, savegame::two_stage_get, savegame::hot_button_get, script_object_suspend, script_object_resume_index, conversation_execute_action, quest_journal_set_entry, level_ambient_pause_all, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (24): level_check_triggers, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_cutscene_done, script_play_cutscene, script_object_resume, script_object_find, script_object_find_character, script_object_set_disabled, script_npc_set_disabled, script_object_receive_go, script_npc_send_go, script_object_goto_label, script_npc_goto_label, script_player_near_navpoint, script_object_is_dead, script_object_drop_loot, script_npc_is_dead, script_npc_drop_loot, party_count_item_by_name, script_party_acquire_item
- game/script_internal.cpp (12): script_parse_navpoint, navpoint_get_position, script_action_wait_at, script_action_play_action, script_action_die, script_action_goto, script_action_combat_mode, script_action_replace_armor, script_entry_start, script_entry_advance, script_entry_check_done, script_entry_jump_to_sequence

### writer-ls-khosanilab-salamanka

writer-ls-khosanilab-salamanka: RAN (game agent, 2026-12-16 09:13); save `testsaves/08-giant-salamanka.sav`. Level-script functions called more often than in the load-and-exit baselines: 81.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_worldmap.cpp (12): ls_worldmap1_init, ls_worldmap1_setup_lenele, ls_worldmap1_setup_masad, ls_worldmap1_setup_iona, ls_worldmap1_setup_ikaemos, ls_worldmap1_setup_khosani, ls_worldmap1_setup_jadetemple, ls_worldmap1_setup_wolong, ls_worldmap1_setup_liangshan, ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_leave
- game/level_scripts.cpp (28): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::set_quest_bit, savegame::quest_evaluate, savegame::two_stage_set, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, name_hash_nocase, level_script_find, level_script_find_index, level_ambient_pause_all, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (32): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_cutscene_done, script_play_cutscene, level_trigger_set_exit, level_trigger_set_script_use, level_script_parse_table, script_object_find, script_object_find_character, script_object_say, script_object_set_disabled, script_npc_set_disabled, script_player_near_navpoint, script_object_is_dead, script_npc_is_dead, party_count_item_by_name, script_party_acquire_item, script_avoid_splines_reset
- game/script_internal.cpp (8): str_copy_append_32, script_parse_navpoint, navpoint_get_position, script_action_play_action, script_action_combat_mode, script_action_replace_armor, script_entry_check_done, script_entry_jump_to_sequence

### writer-ls-khosanistrng-act1

writer-ls-khosanistrng-act1: RAN (game agent, 2026-12-16 09:16); save `testsaves/playthrough/pt-10-worldmap-after-undead-rider.sav`. Level-script functions called more often than in the load-and-exit baselines: 64.

- game/level_script_khosanistrng.cpp (3): ls_khosanistrng_init, ls_khosanistrng_frame, ls_khosanistrng_action
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_worldmap.cpp (2): ls_worldmap1_frame, ls_worldmap1_roll_encounter
- game/level_scripts.cpp (27): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::init_conversation_slot, savegame::quest_evaluate, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, script_object_suspend, script_object_resume_index, conversation_execute_action, level_script_find, level_script_find_index, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (27): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_script_leave, level_apply_pending_change, script_cutscene_done, level_trigger_set_exit, level_trigger_set_script_use, level_script_parse_table, script_object_resume, script_object_find, script_npc_set_disabled, script_check_navpoint, script_player_near_navpoint, script_object_talk, script_npc_talk, script_avoid_splines_reset
- game/script_internal.cpp (4): str_copy_append_32, navpoint_get_position, script_action_walk_to, script_action_wait_at

### writer-ls-lenele-act2

writer-ls-lenele-act2: RAN (game agent, 2026-12-16 09:19); save `testsaves/playthrough/pt-07-catacombs-ring-of-light.sav`. Level-script functions called more often than in the load-and-exit baselines: 94.

- game/level_script_catacombs.cpp (8): lsf_catacombs_boss_dead, ls_catacombs_frame, lsf_catacombs_flag_statues_comment, lsf_catacombs_flag_bones_comment, lsf_catacombs_flag_way_comment, lsf_maindoor_open, ls_catacombs_sync_object_positions, lsf_carados_cutscene
- game/level_script_courtyard.cpp (5): ls_lenele1e_init, ls_lenele1e_use, ls_lenele1d_init, ls_lenele1d_frame, ls_lenele1d_use
- game/level_script_lenele1aa.cpp (3): ls_lenele1aa_init, ls_lenele1aa_frame, ls_lenele1aa_use
- game/level_script_lenele1ab.cpp (1): ls_lenele1ab_init
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_scripts.cpp (34): savegame::data_offset, savegame::get_visit_count, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::init_conversation_slot, savegame::has_conversation_data, savegame::set_speaker_bit, savegame::set_topic_bit, savegame::set_quest_bit, savegame::quest_evaluate, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_use, quest_find_by_name, level_script_find, level_script_find_index, level_ambient_unpause_all, savegame_find_hash, conversation_slot_is_mp
- game/level_scripts_common.cpp (30): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_cutscene_done, level_trigger_set_exit, level_trigger_set_exit_by_refname, level_trigger_set_script_use_by_refname, level_trigger_trip, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find, script_party_member_say, script_object_set_disabled, script_npc_set_disabled, script_player_near_navpoint, script_avoid_splines_reset
- game/script_internal.cpp (12): str_copy_append_32, script_object_spawn_at_navpoint, script_parse_navpoints, script_parse_objects, navpoint_find, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_wander, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist

### writer-ls-lenele1aa

writer-ls-lenele1aa: RAN (game agent, 2026-12-16 09:18); save `testsaves/playthrough/pt-03-lenele-arrival.sav`. Level-script functions called more often than in the load-and-exit baselines: 84.

- game/level_script_lenele1aa.cpp (5): ls_lenele1aa_init, ls_lenele1aa_frame, lsf_lenele_flag_cart_played, lsf_lenele1aa_jekhar_talk, ls_lenele1aa_use
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_slums.cpp (4): ls_lenele1b_frame, lsf_lenele_slums_flag_prost1_speaks, lsf_lenele_slums_flag_prost2_speaks, lsf_lenele_slums_flag_ken_speaks
- game/level_scripts.cpp (30): savegame::data_offset, savegame::get_visit_count, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_bit, savegame::init_conversation_slot, savegame::has_conversation_data, savegame::set_speaker_bit, savegame::set_topic_bit, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, script_object_suspend, level_script_use, name_hash_nocase, quest_find_by_name, level_script_find, level_script_find_index, savegame_find_hash, conversation_slot_is_mp
- game/level_scripts_common.cpp (30): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, level_trigger_set_exit_by_refname, level_trigger_set_script_use_by_refname, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find, script_party_member_say, script_object_receive_go, script_npc_send_go, script_player_near_navpoint, script_npc_near_player, script_object_talk, script_npc_talk, script_avoid_splines_reset
- game/script_internal.cpp (14): str_copy_append_32, script_object_spawn_at_navpoint, script_parse_navpoints, script_parse_objects, navpoint_find, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_wander, script_entry_start, script_entry_advance, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist

### writer-ls-lenele1b-1c

writer-ls-lenele1b-1c: RAN (game agent, 2026-12-16 09:17); save `testsaves/playthrough/pt-03-lenele-arrival.sav`. Level-script functions called more often than in the load-and-exit baselines: 107.

- game/level_script_courtyard.cpp (6): ls_lenele1c_init, ls_lenele1c_frame, lsf_lenele1c_flag_found_flece, ls_lenele1c_flece_intro_cs_end, ls_lenele1c_flece_intro_p2_cs_end, ls_lenele1c_use
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_sewers.cpp (10): ls_sewer_init, ls_sewer_frame, lsf_sewer_flag_scene_a, lsf_sewer_flag_found_crate, lsf_sewers_flag_crate_comment, lsf_sewers_flag_different_comment, lsf_sewers_flag_passage_comment, lsf_sewers_flag_doll_comment, lsf_sewers_flag_where_comment, lsf_sewers_flag_smell_comment
- game/level_script_slums.cpp (5): ls_lenele1b_frame, lsf_lenele_slums_flag_prost1_speaks, lsf_lenele_slums_flag_prost2_speaks, lsf_lenele_slums_flag_ken_speaks, ls_lenele1b_use
- game/level_scripts.cpp (32): savegame::data_offset, savegame::get_visit_count, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_bit, savegame::init_conversation_slot, savegame::has_conversation_data, savegame::set_speaker_bit, savegame::set_topic_bit, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_set, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_use, name_hash_nocase, level_script_find, level_script_find_index, level_ambient_pause_all, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (32): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_cutscene_done, script_play_cutscene, level_trigger_set_script_use, level_trigger_set_exit_by_refname, level_trigger_set_script_use_by_refname, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find, script_party_member_say, script_object_set_disabled, script_npc_set_disabled, script_player_near_navpoint, script_npc_near_player, script_npc_is_dead, script_avoid_splines_reset
- game/script_internal.cpp (21): str_copy_append_32, script_object_spawn_at_navpoint, script_parse_navpoint, script_parse_navpoints, script_parse_objects, navpoint_find, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_goto, script_action_wander, script_action_combat_mode, script_action_replace_weapon, script_action_replace_armor, script_entry_start, script_entry_advance, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist, script_entry_jump_to_sequence

### writer-ls-lenele2aa-2ab

writer-ls-lenele2aa-2ab: RAN (game agent, 2026-12-16 09:14); save `testsaves/playthrough/pt-17-occupied-lenele.sav`. Level-script functions called more often than in the load-and-exit baselines: 84.

- game/level_script_lenele2aa.cpp (5): ls_lenele2aa_frame, lsf_lenele2aa_flag_victim_dead, lsf_lenele2aa_flag_vengence_done, empty_function, ls_lenele2aa_use
- game/level_script_lenele2ab.cpp (6): ls_lenele2ab_init, ls_lenele2ab_frame, lsf_lenele2ab_flag_escort_1, lsf_lenele2ab_flag_ask_help, lsf_lenele2ab_flag_escort_complete, ls_lenele2ab_action
- game/level_scripts.cpp (34): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::get_int, savegame::set_int, savegame::init_conversation_slot, savegame::set_quest_bit, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, script_object_suspend, script_object_resume_index, conversation_execute_action, level_script_use, quest_journal_set_entry, level_script_find, level_script_find_index, savegame_find_hash
- game/level_scripts_common.cpp (31): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_resume, script_object_find, script_object_find_character, script_party_member_say, script_object_receive_go, script_npc_send_go, script_object_goto_label, script_npc_goto_label, script_check_navpoint, script_object_is_dead, script_npc_is_dead, script_avoid_splines_reset
- game/script_internal.cpp (8): str_copy_append_32, navpoint_get_position, script_action_walk_to, script_action_goto, script_action_follow, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist

### writer-ls-lenele2aa-kothudin

writer-ls-lenele2aa-kothudin: RAN (game agent, 2026-12-16 09:12); save `testsaves/playthrough/pt-17-occupied-lenele.sav`. Level-script functions called more often than in the load-and-exit baselines: 31.

- game/level_script_lenele2aa.cpp (5): ls_lenele2aa_frame, lsf_lenele2aa_flag_victim_dead, lsf_lenele2aa_flag_vengence_done, empty_function, ls_lenele2aa_action
- game/level_scripts.cpp (8): savegame::data_offset, savegame::get_flag, savegame::set_bit, savegame::hot_button_get, script_object_suspend, script_object_resume_index, conversation_execute_action, savegame_find_hash
- game/level_scripts_common.cpp (16): level_check_triggers, level_trigger_point_left_of_line, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_resume, script_object_find, script_object_find_character, script_object_receive_go, script_npc_send_go, script_object_goto_label, script_npc_goto_label, script_object_is_dead, script_npc_is_dead
- game/script_internal.cpp (2): script_entry_check_done, script_navpoint_near_player_dist

### writer-ls-lenele2d

writer-ls-lenele2d: RAN (game agent, 2026-12-16 09:10); save `testsaves/playthrough/pt-16-lenele-besieged.sav`. Level-script functions called more often than in the load-and-exit baselines: 36.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_lenele2d.cpp (3): ls_lenele2d_frame, ls_lenele2d_action, ls_lenele2d_use
- game/level_scripts.cpp (14): savegame::data_offset, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::set_quest_bit, savegame::quest_evaluate, savegame::hot_button_get, script_object_suspend, script_object_resume_index, conversation_execute_action, level_script_use, savegame_find_hash
- game/level_scripts_common.cpp (14): level_check_triggers, level_trigger_point_left_of_line, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_apply_pending_change, script_object_resume, script_object_find_character, script_party_member_say, script_object_receive_go, script_npc_send_go, script_object_near_player, script_object_talk, script_npc_talk
- game/script_internal.cpp (4): script_entry_start, script_entry_advance, script_entry_check_done, script_object_near_player_dist

### writer-ls-lenele3

writer-ls-lenele3: RAN (game agent, 2026-12-16 09:09); save `testsaves/playthrough/pt-33-iona-yago-found.sav`. Level-script functions called more often than in the load-and-exit baselines: 80.

- game/level_script_iona_ext2.cpp (1): ls_ionaext02_frame
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_lenele3a.cpp (3): ls_lenele3a_init, ls_lenele3a_leave, ls_lenele3a_use
- game/level_script_lenele3d.cpp (4): ls_lenele3d_init, ls_lenele3d_frame, ls_ionaext02_leave, ls_lenele3d_use
- game/level_script_sewers.cpp (2): ls_sewer_init, ls_sewer_frame
- game/level_scripts.cpp (31): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::init_conversation_slot, savegame::set_quest_bit, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_set, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_use, level_script_find, level_script_find_index, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (26): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_cutscene_done, level_trigger_set_exit, level_trigger_set_script_use, level_trigger_set_script_use_by_refname, level_script_parse_table, script_object_find, script_party_member_say, script_object_receive_go, script_npc_send_go, script_avoid_splines_reset
- game/script_internal.cpp (12): str_copy_append_32, script_object_spawn_at_navpoint, script_parse_objects, script_object_copy_from_template, navpoint_get_position, script_action_walk_to, script_action_wander, script_action_follow, script_action_combat_mode, script_entry_start, script_entry_advance, script_entry_check_done

### writer-ls-liangshan

writer-ls-liangshan: RAN (game agent, 2026-12-16 09:01); save `testsaves/playthrough/pt-26-liangshan-arrival.sav`. Level-script functions called more often than in the load-and-exit baselines: 68.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_liangshan.cpp (19): ls_liangshan_frame, lsf_liangshan_flag_pit_comment, lsf_liangshan_flag_stone_comment, lsf_liangshan_flag_village_comment, lsf_liangshan_flag_lair_comment, lsf_liangshan_flag_shrine_comment, lsf_liangshan_flag_grave_comment, lsf_liangshan_flag_noise_comment, lsf_liangshan_flag_bones_comment, lsf_liangshan_flag_wave2, lsf_liangshan_flag_wave3, lsf_liangshan_flag_wave4, lsf_liangshan_flag_finished_quest, ls_liangshan_poison_check, ls_liangshan_serp_phnx_intro_cs_end, lsf_li_intro, ls_liangshan_action, ls_liangshan_start_wave1, ls_liangshan_use
- game/level_scripts.cpp (17): savegame::data_offset, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::get_int, savegame::set_int, savegame::quest_evaluate, savegame::hot_button_get, script_object_suspend, script_object_resume_index, conversation_execute_action, level_script_use, name_hash_nocase, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (23): level_check_triggers, level_trigger_point_left_of_line, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_cutscene_done, script_object_resume, script_object_find, script_object_find_character, script_party_member_say, script_object_receive_go, script_npc_send_go, script_object_goto_label, script_npc_goto_label, script_object_near_player, script_player_near_navpoint, script_npc_near_player, script_object_is_dead, script_npc_is_dead, script_object_talk, script_npc_talk
- game/script_internal.cpp (8): navpoint_get_position, script_action_die, script_action_goto, script_entry_start, script_entry_advance, script_entry_check_done, script_navpoint_near_player_dist, script_entry_jump_to_sequence

### writer-ls-lpalaceint-sneak

writer-ls-lpalaceint-sneak: CRASHED (game agent, 2026-12-16 08:57); save `testsaves/playthrough/pt-04-sewer-flece-joined.sav`. Level-script functions called more often than in the load-and-exit baselines: 0.

- none

### writer-ls-lpalaceint-v2

writer-ls-lpalaceint-v2: RAN (game agent, 2026-12-16 08:55); save `testsaves/playthrough/pt-08-act2-lenele-dock.sav`. Level-script functions called more often than in the load-and-exit baselines: 80.

- game/level_script_courtyard.cpp (1): ls_lenele1d_frame
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_lpalaceint.cpp (4): ls_lpalaceint_init, ls_lpalaceint_frame, ls_lpalaceint_talk_to_king, ls_lpalaceint_action
- game/level_scripts.cpp (34): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::init_conversation_slot, savegame::set_speaker_bit, savegame::set_topic_bit, savegame::set_quest_bit, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, navpoints_reset, script_object_suspend, script_object_resume_index, conversation_execute_action, name_hash_nocase, quest_journal_set_entry, level_script_find, level_script_find_index, savegame_find_hash
- game/level_scripts_common.cpp (28): level_check_triggers, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, level_script_parse_table, script_object_resume, script_object_find, script_object_find_character, script_object_set_disabled, script_npc_set_disabled, script_object_receive_go, script_npc_send_go, script_object_near_player, script_npc_near_player, script_object_talk, script_npc_talk, script_avoid_splines_reset
- game/script_internal.cpp (12): str_copy_append_32, script_parse_navpoint, navpoint_find, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_replace_weapon, script_action_replace_armor, script_entry_start, script_entry_advance, script_entry_check_done, script_entry_jump_to_sequence

### writer-ls-masad-newgame

writer-ls-masad-newgame: RAN (game agent, 2026-12-16 08:53); save `testsaves/playthrough/pt-01-masad-after-barbarian.sav`. Level-script functions called more often than in the load-and-exit baselines: 106.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_masad.cpp (11): ls_masad_init, ls_masad_frame, lsf_masad_flag_gathering, lsf_masad_talked_to_nath, lsf_masad_intro, ls_masad_game_pre_intro_cs_end, ls_masad_game_intro_cs_end, lsf_masad_barb, ls_masad_leave, ls_masad_use, ls_masad_action
- game/level_scripts.cpp (45): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_bit, savegame::set_int, savegame::init_conversation_slot, savegame::set_quest_bit, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_set, savegame::two_stage_get, savegame::hot_button_get, savegame::clear_buffer, savegame::layout_header, savegame::layout_thumbnail, savegame::layout_level_data, savegame::layout_conversation, savegame::layout_items, savegame::layout_inventory, savegame::layout_living, savegame::layout_camera, savegame::layout_item_objects, savegame::layout_quest_flags, savegame::layout_level_items, savegame::layout_two_stage, savegame::layout_automap_labels, savegame::layout_hot_buttons, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, savegame_build_layout, level_create_world_effects, level_script_select, level_script_load_steps, navpoints_reset, script_object_suspend, conversation_execute_action, level_script_use, name_hash_nocase, quest_journal_set_entry, level_script_find_index, level_ambient_pause_all, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (33): level_check_triggers, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_cutscene_done, script_play_cutscene, level_trigger_set_script_use, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find, script_object_find_character, script_object_is_type5, script_object_goto_label, script_npc_goto_label, script_object_near_player, script_player_near_navpoint, script_object_is_dead, script_npc_is_dead, script_object_talk, script_npc_talk, script_avoid_splines_reset
- game/script_internal.cpp (16): str_copy_append_32, script_parse_navpoint, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_goto, script_action_wander, script_action_follow, script_action_combat_mode, script_action_replace_armor, script_entry_start, script_entry_advance, script_entry_check_done, script_object_near_player_dist, script_entry_jump_to_sequence

### writer-ls-masad-v2

writer-ls-masad-v2: RAN (game agent, 2026-12-16 08:48); save `testsaves/playthrough/pt-20-eleh-joseph-found.sav`. Level-script functions called more often than in the load-and-exit baselines: 56.

- game/level_script_eleh.cpp (2): ls_eleh_frame, ls_eleh_fade_place_party_frame
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_masad.cpp (5): ls_masad_reset_fire, ls_masad_init, ls_masad_frame, ls_masad_leave, ls_masad_use
- game/level_scripts.cpp (19): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_bit, savegame::two_stage_set, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, level_create_world_effects, level_script_select, level_script_load_steps, navpoints_reset, level_script_use, level_script_find_index, savegame_find_hash
- game/level_scripts_common.cpp (20): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, level_script_parse_table, script_player_near_navpoint, script_npc_is_dead, script_avoid_splines_reset
- game/script_internal.cpp (9): str_copy_append_32, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_wander, script_action_follow, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist

### writer-ls-sewer

writer-ls-sewer: RAN (game agent, 2026-12-16 08:46); save `testsaves/playthrough/pt-04-sewer-flece-joined.sav`. Level-script functions called more often than in the load-and-exit baselines: 43.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_sewers.cpp (10): ls_sewer_frame, lsf_sewer_flag_scene_a, lsf_sewer_flag_found_crate, lsf_sewers_flag_crate_comment, lsf_sewers_flag_different_comment, lsf_sewers_flag_passage_comment, lsf_sewers_flag_doll_comment, lsf_sewers_flag_where_comment, lsf_sewers_flag_smell_comment, ls_sewer_use
- game/level_scripts.cpp (12): savegame::data_offset, savegame::get_flag, savegame::set_bit, savegame::two_stage_set, savegame::two_stage_get, savegame::hot_button_get, script_object_suspend, script_object_resume_index, level_script_use, name_hash_nocase, level_script_find_index, savegame_find_hash
- game/level_scripts_common.cpp (13): level_check_triggers, level_trigger_point_left_of_line, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_resume, script_object_find, script_object_find_character, script_party_member_say, script_player_near_navpoint, script_npc_is_dead
- game/script_internal.cpp (7): navpoint_get_position, script_action_wait_at, script_action_combat_mode, script_entry_start, script_entry_advance, script_entry_check_done, script_object_near_player_dist

### writer-ls-sewerboss

writer-ls-sewerboss: RAN (game agent, 2026-12-16 08:37); save `testsaves/02-iron-golem.sav`. Level-script functions called more often than in the load-and-exit baselines: 84.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_sewers.cpp (16): ls_sewer_init, ls_sewer_frame, lsf_sewer_flag_scene_a, lsf_sewer_flag_found_crate, lsf_sewers_flag_crate_comment, lsf_sewers_flag_different_comment, lsf_sewers_flag_passage_comment, lsf_sewers_flag_doll_comment, lsf_sewers_flag_where_comment, lsf_sewers_flag_smell_comment, ls_sewerboss_frame, ls_sewerboss_golems_dead, lsf_sewer_found_tb, ls_sewer_tb_intro_cs_end, ls_sewer_create_avoid_spline, ls_sewer_use
- game/level_scripts.cpp (23): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_bit, savegame::init_conversation_slot, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, navpoints_reset, level_script_use, level_script_find, level_script_find_index, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (33): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_script_leave, level_apply_pending_change, script_cutscene_done, level_trigger_set_exit, level_trigger_set_script_use, level_trigger_set_script_use_by_refname, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find, script_object_find_character, script_party_member_say, script_object_set_disabled, script_npc_set_disabled, script_object_goto_label, script_npc_goto_label, script_player_near_navpoint, script_object_is_dead, script_npc_is_dead, script_avoid_splines_reset
- game/script_internal.cpp (11): str_copy_append_32, script_parse_navpoint, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_goto, script_action_wander, script_action_combat_mode, script_entry_check_done, script_entry_jump_to_sequence

### writer-ls-slums-beggar

writer-ls-slums-beggar: RAN (game agent, 2026-12-16 08:34); save `testsaves/playthrough/pt-03-lenele-arrival.sav`. Level-script functions called more often than in the load-and-exit baselines: 33.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_slums.cpp (4): ls_lenele1b_frame, lsf_lenele_slums_flag_prost1_speaks, lsf_lenele_slums_flag_prost2_speaks, lsf_lenele_slums_flag_ken_speaks
- game/level_scripts.cpp (8): savegame::data_offset, savegame::get_flag, savegame::set_bit, savegame::two_stage_get, savegame::hot_button_get, name_hash_nocase, quest_journal_set_entry, savegame_find_hash
- game/level_scripts_common.cpp (9): level_check_triggers, level_trigger_point_left_of_line, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_find, script_npc_near_player
- game/script_internal.cpp (11): navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_goto, script_action_wander, script_entry_start, script_entry_advance, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist

### writer-ls-slums-gorbus

writer-ls-slums-gorbus: RAN (game agent, 2026-12-16 08:33); save `testsaves/playthrough/pt-03-lenele-arrival.sav`. Level-script functions called more often than in the load-and-exit baselines: 37.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_slums.cpp (5): ls_lenele1b_frame, lsf_lenele_slums_flag_prost1_speaks, lsf_lenele_slums_flag_prost2_speaks, lsf_lenele_slums_flag_ken_speaks, ls_lenele1b_action
- game/level_scripts.cpp (8): savegame::data_offset, savegame::get_flag, savegame::set_bit, savegame::two_stage_get, savegame::hot_button_get, conversation_execute_action, name_hash_nocase, savegame_find_hash
- game/level_scripts_common.cpp (12): level_check_triggers, level_trigger_point_left_of_line, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_find, script_npc_near_player, party_count_item_by_name, script_topic_toggle_by_item, script_topic_toggle_by_item_inv
- game/script_internal.cpp (11): navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_goto, script_action_wander, script_entry_start, script_entry_advance, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist

### writer-ls-slums-ken

writer-ls-slums-ken: RAN (game agent, 2026-12-16 08:32); save `testsaves/playthrough/pt-03-lenele-arrival.sav`. Level-script functions called more often than in the load-and-exit baselines: 31.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_slums.cpp (4): ls_lenele1b_frame, lsf_lenele_slums_flag_prost1_speaks, lsf_lenele_slums_flag_prost2_speaks, lsf_lenele_slums_flag_ken_speaks
- game/level_scripts.cpp (7): savegame::data_offset, savegame::get_flag, savegame::set_bit, savegame::two_stage_get, savegame::hot_button_get, name_hash_nocase, savegame_find_hash
- game/level_scripts_common.cpp (9): level_check_triggers, level_trigger_point_left_of_line, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_find, script_npc_near_player
- game/script_internal.cpp (10): navpoint_get_position, script_action_wait_at, script_action_play_action, script_action_goto, script_action_wander, script_entry_start, script_entry_advance, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist

### writer-ls-slums-prost

writer-ls-slums-prost: RAN (game agent, 2026-12-16 08:31); save `testsaves/playthrough/pt-03-lenele-arrival.sav`. Level-script functions called more often than in the load-and-exit baselines: 31.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_slums.cpp (4): ls_lenele1b_frame, lsf_lenele_slums_flag_prost1_speaks, lsf_lenele_slums_flag_prost2_speaks, lsf_lenele_slums_flag_ken_speaks
- game/level_scripts.cpp (7): savegame::data_offset, savegame::get_flag, savegame::set_bit, savegame::two_stage_get, savegame::hot_button_get, name_hash_nocase, savegame_find_hash
- game/level_scripts_common.cpp (9): level_check_triggers, level_trigger_point_left_of_line, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_find, script_npc_near_player
- game/script_internal.cpp (10): navpoint_get_position, script_action_wait_at, script_action_play_action, script_action_goto, script_action_wander, script_entry_start, script_entry_advance, script_entry_check_done, script_object_near_player_dist, script_navpoint_near_player_dist

### writer-ls-tancredhouse

writer-ls-tancredhouse: RAN (game agent, 2026-12-16 08:30); save `testsaves/playthrough/pt-17-occupied-lenele.sav`. Level-script functions called more often than in the load-and-exit baselines: 62.

- game/level_script_lenele2aa.cpp (4): ls_lenele2aa_frame, lsf_lenele2aa_flag_victim_dead, lsf_lenele2aa_flag_vengence_done, empty_function
- game/level_script_tancredhouse.cpp (2): ls_tancredhouse_init, ls_tancredhouse_action
- game/level_scripts.cpp (25): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::init_conversation_slot, savegame::set_quest_bit, savegame::quest_evaluate, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, script_object_suspend, script_object_resume_index, conversation_execute_action, level_script_find, level_script_find_index
- game/level_scripts_common.cpp (25): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, level_script_parse_table, script_object_resume, script_object_find, script_object_find_character, script_object_goto_label, script_npc_goto_label, script_object_is_dead, script_npc_is_dead, script_avoid_splines_reset
- game/script_internal.cpp (6): str_copy_append_32, script_object_copy_from_template, script_action_die, script_entry_start, script_entry_advance, script_entry_check_done

### writer-ls-templeint-myth

writer-ls-templeint-myth: RAN (game agent, 2026-12-16 08:28); save `testsaves/playthrough/pt-16-lenele-besieged.sav`. Level-script functions called more often than in the load-and-exit baselines: 70.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_lenele2d.cpp (1): ls_lenele2d_frame
- game/level_script_temple_inside.cpp (5): ls_templeint_init, ls_templeint_frame, ls_templeint_urathmyth_cs_end, ls_templeint_action, ls_templeint_use
- game/level_scripts.cpp (24): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::set_bit, savegame::init_conversation_slot, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_set, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, level_create_world_effects, level_script_select, level_script_load_steps, navpoints_reset, script_object_suspend, script_object_resume_index, conversation_execute_action, level_script_use, level_ambient_pause_all, level_ambient_unpause_all
- game/level_scripts_common.cpp (30): level_check_triggers, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_cutscene_done, script_play_cutscene, level_script_parse_table, script_object_resume, script_object_find_character, script_party_member_say, script_object_receive_go, script_npc_send_go, script_object_goto_label, script_npc_goto_label, script_object_near_player, script_object_talk, script_npc_talk, party_count_item_by_name, script_avoid_splines_reset
- game/script_internal.cpp (9): str_copy_append_32, script_parse_navpoint, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_goto, script_action_wander, script_entry_check_done, script_entry_jump_to_sequence

### writer-ls-wolong-sizhe

writer-ls-wolong-sizhe: RAN (game agent, 2026-12-16 08:24); save `testsaves/playthrough/pt-21-wolong-rosalind-rejoined.sav`. Level-script functions called more often than in the load-and-exit baselines: 21.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_wolong.cpp (2): ls_wolong_frame, ls_wolong_action
- game/level_scripts.cpp (10): savegame::data_offset, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::quest_evaluate, savegame::hot_button_get, conversation_execute_action, savegame_find_hash
- game/level_scripts_common.cpp (6): level_check_triggers, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_apply_pending_change, party_count_item_by_name
- game/script_internal.cpp (2): script_action_walk_to, script_action_wait_at

### writer-ls-wolong

writer-ls-wolong: RAN (game agent, 2026-12-16 08:23); save `testsaves/playthrough/pt-20-eleh-joseph-found.sav`. Level-script functions called more often than in the load-and-exit baselines: 63.

- game/level_script_eleh.cpp (2): ls_eleh_frame, ls_eleh_fade_place_party_frame
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_wolong.cpp (3): ls_wolong_init, ls_wolong_frame, ls_wolong_use
- game/level_scripts.cpp (27): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::init_conversation_slot, savegame::set_quest_bit, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, level_create_world_effects, level_script_select, level_script_load_steps, navpoints_reset, script_object_suspend, level_script_use, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (21): level_check_triggers, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_cutscene_done, level_script_parse_table, script_party_member_say, script_player_near_navpoint, script_avoid_splines_reset, script_free_avoid_spline
- game/script_internal.cpp (9): str_copy_append_32, script_object_copy_from_template, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_follow, script_action_combat_mode, script_entry_check_done, script_object_near_player_dist

### writer-ls-wolong2

writer-ls-wolong2: RAN (game agent, 2026-12-16 08:12); save `testsaves/playthrough/pt-24-wolong-under-siege.sav`. Level-script functions called more often than in the load-and-exit baselines: 50.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_wolong2.cpp (12): lsf_wolong2_fight1_won, lsf_wolong2_fight2_won, lsf_wolong2_fight3_won, lsf_wolong2_fight4_won, ls_wolong2_reinforcements, ls_wolong2_force_recruit, lsf_wolong2_pijian_intro, ls_wolong2_force_alert, ls_wolong2_force_alert_action, ls_wolong2_frame, ls_wolong2_action, ls_wolong2_use
- game/level_scripts.cpp (15): savegame::data_offset, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::set_quest_bit, savegame::quest_evaluate, savegame::hot_button_get, script_object_suspend, script_object_resume_index, conversation_execute_action, level_script_use, quest_journal_set_entry, savegame_find_hash
- game/level_scripts_common.cpp (20): level_check_triggers, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_apply_pending_change, script_object_resume, script_object_find, script_object_find_character, script_party_member_say, script_object_goto_label, script_npc_goto_label, script_check_navpoint, script_object_near_player, script_player_near_navpoint, script_npc_near_player, script_object_is_dead, script_npc_is_dead, script_object_talk, script_npc_talk
- game/script_internal.cpp (2): navpoint_get_position, script_entry_check_done

### writer-ls-wolongcaverns-balis

writer-ls-wolongcaverns-balis: RAN (game agent, 2026-12-16 08:08); save `testsaves/playthrough/pt-22-wolong-draught.sav`. Level-script functions called more often than in the load-and-exit baselines: 74.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_wolong.cpp (1): ls_wolong_frame
- game/level_script_wolong_caverns.cpp (8): ls_wolongcaverns_init, ls_wolongcaverns_update_triggers, ls_wolongcaverns_frame, ls_wolongcaverns_trap1_frame, ls_wolongcaverns_ptrap_frame, ls_wolongcaverns_demilich_sequence, lsf_wc_nali_used, ls_wolongcaverns_plants_remark
- game/level_scripts.cpp (27): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::init_conversation_slot, savegame::set_quest_bit, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, level_create_world_effects, level_script_select, level_script_load_steps, navpoints_reset, script_object_suspend, script_object_resume_index, conversation_execute_action, savegame_find_hash
- game/level_scripts_common.cpp (28): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, level_trigger_set_exit, level_trigger_set_script_use, level_script_parse_table, script_object_resume, script_object_find, script_object_find_character, script_object_set_disabled, script_npc_set_disabled, script_player_near_navpoint, party_count_item_by_name, script_avoid_splines_reset, script_free_avoid_spline
- game/script_internal.cpp (9): str_copy_append_32, script_object_spawn_at_navpoint, script_parse_objects, navpoint_get_position, script_action_wait_at, script_action_wander, script_entry_start, script_entry_advance, script_entry_check_done

### writer-ls-wolongcaverns

writer-ls-wolongcaverns: RAN (game agent, 2026-12-16 08:07); save `testsaves/playthrough/pt-22-wolong-draught.sav`. Level-script functions called more often than in the load-and-exit baselines: 89.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_wolong.cpp (1): ls_wolong_frame
- game/level_script_wolong_caverns.cpp (12): ls_wolongcaverns_init, ls_wolongcaverns_update_triggers, ls_wolongcaverns_frame, ls_wolongcaverns_trap1_frame, ls_wolongcaverns_trap1_fire, ls_wolongcaverns_ptrap_frame, ls_wolongcaverns_ptrap_fire, ls_wolongcaverns_demilich_sequence, lsf_wc_nali_used, ls_wolongcaverns_plants_remark, ls_wolongcaverns_use, ls_wolongcaverns_trap2_fire
- game/level_scripts.cpp (29): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::init_conversation_slot, savegame::set_quest_bit, savegame::quest_evaluate, savegame::level_item_add, savegame::level_item_has, savegame::two_stage_set, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, navpoints_reset, script_object_suspend, level_script_use, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (31): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_cutscene_done, level_trigger_set_exit, level_trigger_set_script_use, level_script_parse_table, script_object_find, script_party_member_say, script_eleh_strip_party_gear, script_object_set_disabled, script_npc_set_disabled, script_player_near_navpoint, script_object_talk, script_npc_talk, party_count_item_by_name, script_avoid_splines_reset, script_free_avoid_spline
- game/script_internal.cpp (15): str_copy_append_32, script_object_spawn_at_navpoint, script_parse_navpoint, script_parse_objects, navpoint_get_position, script_action_walk_to, script_action_wait_at, script_action_play_action, script_action_wander, script_action_combat_mode, script_action_replace_armor, script_entry_start, script_entry_advance, script_entry_check_done, script_entry_jump_to_sequence

### writer-ls-worldmap-console

writer-ls-worldmap-console: RAN (game agent, 2026-12-16 08:04); save `testsaves/playthrough/pt-02-worldmap-after-masad.sav`. Level-script functions called more often than in the load-and-exit baselines: 24.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_worldmap.cpp (13): ls_worldmap1_init, ls_worldmap1_setup_lenele, ls_worldmap1_setup_masad, ls_worldmap1_setup_iona, ls_worldmap1_setup_ikaemos, ls_worldmap1_setup_khosani, ls_worldmap1_setup_jadetemple, ls_worldmap1_setup_wolong, ls_worldmap1_setup_liangshan, ls_worldmap1_frame, ls_worldmap1_roll_encounter, cmd_iw, cmd_random_encounters
- game/level_scripts.cpp (3): savegame::data_offset, savegame::set_bit, game_stage_get
- game/level_scripts_common.cpp (7): level_check_triggers, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_apply_pending_change, level_trigger_set_exit, level_trigger_set_script_use

### writer-ls-worldmap-ghost

writer-ls-worldmap-ghost: RAN (game agent, 2026-12-16 08:03); save `testsaves/playthrough/pt-07-catacombs-ring-of-light.sav`. Level-script functions called more often than in the load-and-exit baselines: 94.

- game/level_script_catacombs.cpp (8): lsf_catacombs_boss_dead, ls_catacombs_frame, lsf_catacombs_flag_statues_comment, lsf_catacombs_flag_bones_comment, lsf_catacombs_flag_way_comment, lsf_maindoor_open, ls_catacombs_sync_object_positions, lsf_carados_cutscene
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_rand_forestnite1.cpp (4): ls_rand_forestnite1_frame, ls_rand_forestnite1_ghost_intro_cs_end, ls_rand_forestnite1_ghost_dismount_cs_end, ls_rand_forestnite1_ghost_escape_cs_end
- game/level_script_worldmap.cpp (13): ls_worldmap1_init, ls_worldmap1_setup_lenele, ls_worldmap1_setup_masad, ls_worldmap1_setup_iona, ls_worldmap1_setup_ikaemos, ls_worldmap1_setup_khosani, ls_worldmap1_setup_jadetemple, ls_worldmap1_setup_wolong, ls_worldmap1_setup_liangshan, ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_pick_encounter_stage4, ls_worldmap1_leave
- game/level_scripts.cpp (29): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::get_int, savegame::set_int, savegame::set_float, savegame::quest_evaluate, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_find, level_script_find_index, level_ambient_pause_all, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (31): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, script_character_has_pending_goal, level_script_leave, level_apply_pending_change, script_cutscene_done, script_play_cutscene, level_trigger_set_exit, level_trigger_set_script_use, level_trigger_trip, level_ambient_add, level_ambient_remove, level_script_parse_table, script_object_find_character, script_object_set_disabled, script_npc_set_disabled, script_player_near_navpoint, script_object_is_dead, script_npc_is_dead, script_avoid_splines_reset
- game/script_internal.cpp (8): str_copy_append_32, script_parse_navpoint, navpoint_get_position, script_action_wait_at, script_action_play_action, script_action_combat_mode, script_entry_check_done, script_entry_jump_to_sequence

### writer-ls-worldmap-khosani

writer-ls-worldmap-khosani: RAN (game agent, 2026-12-16 08:00); save `testsaves/playthrough/pt-10-worldmap-after-undead-rider.sav`. Level-script functions called more often than in the load-and-exit baselines: 50.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_rand_hills01.cpp (2): ls_rand_hills01_init, ls_rand_hills01_frame
- game/level_script_worldmap.cpp (6): ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_nearest_hills_nav, ls_worldmap1_nearest_forest_nav, ls_worldmap1_nearest_grass_nav, ls_worldmap1_pick_encounter_stage4
- game/level_scripts.cpp (23): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_bit, savegame::set_int, savegame::set_float, savegame::init_conversation_slot, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_use, level_script_find, level_script_find_index, level_format_display_name, savegame_find_hash
- game/level_scripts_common.cpp (17): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_script_leave, level_apply_pending_change, level_script_parse_table, script_avoid_splines_reset
- game/script_internal.cpp (1): str_copy_append_32

### writer-ls-worldmap-phoenix

writer-ls-worldmap-phoenix: RAN (game agent, 2026-12-16 07:39); save `testsaves/playthrough/pt-12-khosani-lab-ring-of-fire.sav`. Level-script functions called more often than in the load-and-exit baselines: 84.

- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_rand_hills01.cpp (5): ls_rand_hills01_init, ls_rand_hills01_frame, ls_rand_hills01_phoenix_intro_cs_end, ls_rand_hills01_phoenix_dismount_cs_end, ls_rand_hills01_phoenix_escape_cs_end
- game/level_script_worldmap.cpp (13): ls_worldmap1_init, ls_worldmap1_setup_lenele, ls_worldmap1_setup_masad, ls_worldmap1_setup_iona, ls_worldmap1_setup_ikaemos, ls_worldmap1_setup_khosani, ls_worldmap1_setup_jadetemple, ls_worldmap1_setup_wolong, ls_worldmap1_setup_liangshan, ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_pick_encounter_stage4, ls_worldmap1_leave
- game/level_scripts.cpp (30): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::set_int, savegame::set_float, savegame::set_quest_bit, savegame::quest_evaluate, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_use, level_script_find, level_script_find_index, level_ambient_pause_all, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (28): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_script_leave, level_apply_pending_change, script_cutscene_done, script_play_cutscene, level_trigger_set_exit, level_trigger_set_script_use, level_script_parse_table, script_object_find, script_object_find_character, script_object_set_disabled, script_npc_set_disabled, script_player_near_navpoint, script_object_is_dead, script_npc_is_dead, script_avoid_splines_reset
- game/script_internal.cpp (7): str_copy_append_32, script_parse_navpoint, navpoint_get_position, script_action_wait_at, script_action_play_action, script_entry_check_done, script_entry_jump_to_sequence

### writer-ls-worldmap-serpent-v2

writer-ls-worldmap-serpent-v2: RAN (game agent, 2026-12-16 07:50); save `testsaves/playthrough/pt-14-ikaemos-ring-of-stone.sav`. Level-script functions called more often than in the load-and-exit baselines: 85.

- game/level_script_ikaemosu.cpp (4): ls_ikaemostopint_frame, ls_ikaemostopint_main_door, lsf_ikaemos_found_boss, lsf_ikaemos_boss_killed
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_rand_forest01.cpp (5): ls_rand_forest01_init, ls_rand_forest01_frame, ls_rand_forest01_serpent_intro_cs_end, ls_rand_forest01_serpent_dismount_cs_end, ls_rand_forest01_serpent_escape_cs_end
- game/level_script_worldmap.cpp (13): ls_worldmap1_init, ls_worldmap1_setup_lenele, ls_worldmap1_setup_masad, ls_worldmap1_setup_iona, ls_worldmap1_setup_ikaemos, ls_worldmap1_setup_khosani, ls_worldmap1_setup_jadetemple, ls_worldmap1_setup_wolong, ls_worldmap1_setup_liangshan, ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_pick_encounter_stage4, ls_worldmap1_leave
- game/level_scripts.cpp (29): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_flag, savegame_refresh_object_flags, savegame_refresh_character_flags, savegame::set_bit, savegame::set_int, savegame::set_float, savegame::set_quest_bit, savegame::quest_evaluate, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_set, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_find, level_script_find_index, level_ambient_pause_all, level_ambient_unpause_all, savegame_find_hash
- game/level_scripts_common.cpp (27): level_check_triggers, level_trigger_point_left_of_line, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_script_leave, level_apply_pending_change, script_cutscene_done, script_play_cutscene, level_trigger_set_exit, level_trigger_set_script_use, level_script_parse_table, script_object_find_character, script_object_set_disabled, script_npc_set_disabled, script_player_near_navpoint, script_object_is_dead, script_npc_is_dead, script_avoid_splines_reset
- game/script_internal.cpp (6): str_copy_append_32, script_parse_navpoint, navpoint_get_position, script_action_play_action, script_action_combat_mode, script_entry_jump_to_sequence

### writer-ls-worldmap-serpent

writer-ls-worldmap-serpent: RAN (game agent, 2026-12-16 07:26); save `testsaves/playthrough/pt-14-ikaemos-ring-of-stone.sav`. Level-script functions called more often than in the load-and-exit baselines: 59.

- game/level_script_ikaemosu.cpp (4): ls_ikaemostopint_frame, ls_ikaemostopint_main_door, lsf_ikaemos_found_boss, lsf_ikaemos_boss_killed
- game/level_script_lenele2aa.cpp (1): empty_function
- game/level_script_worldmap.cpp (12): ls_worldmap1_init, ls_worldmap1_setup_lenele, ls_worldmap1_setup_masad, ls_worldmap1_setup_iona, ls_worldmap1_setup_ikaemos, ls_worldmap1_setup_khosani, ls_worldmap1_setup_jadetemple, ls_worldmap1_setup_wolong, ls_worldmap1_setup_liangshan, ls_worldmap1_frame, ls_worldmap1_roll_encounter, ls_worldmap1_leave
- game/level_scripts.cpp (19): savegame::data_offset, savegame::set_visit_count, savegame::inc_visit_count, savegame::get_flag, savegame::set_bit, savegame::two_stage_get, savegame::hot_button_get, savegame::read_automap_labels, savegame::pending_load_length, level_script_event_flag_clear, game_stage_get, level_create_world_effects, level_script_select, level_script_load_steps, level_add_navpoint, navpoints_reset, level_script_find, level_script_find_index, savegame_find_hash
- game/level_scripts_common.cpp (21): level_check_triggers, level_find_player_starts, level_script_reparse, level_items_parse_table, level_parse_table, level_parse_ambient, level_parse_trigger, level_parse_shopkeeper, level_script_init, level_script_frame, level_ambient_sounds_frame, level_script_entries_frame, level_script_leave, level_apply_pending_change, level_trigger_set_exit, level_trigger_set_script_use, level_script_parse_table, script_object_find_character, script_player_near_navpoint, script_npc_is_dead, script_avoid_splines_reset
- game/script_internal.cpp (2): str_copy_append_32, navpoint_get_position
