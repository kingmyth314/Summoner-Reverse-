# What is still C++ in the Rust game (the ledger of round 11, 2026-12-19)

**Summary (Observed, e0fe820c).** Outside this round's units, multiplayer, the script editor, Direct3D and Glide, the `--rust` exe still
holds 829 C++ functions that are not `cpp_*` references. **430 of them are to port** (25,476 instructions): 146 bodies with 18,857 and
284 small ones. 72 are already ported and only kept their name, 327 are dead, none is unknown. Of those to port, 65 (4,147 instructions) are reachable but ran in no scenario:
whether a player can reach them is Unknown (the list says "never reached"). 52 of the 430 are the listbox's. The largest parts to port are the table
parsers, the listbox (in the game only the debug states screen uses it), the main loop, the path graph loader and the spell cast.
A whole block had never been named by any plan: the path graph loader (below).

**How it was counted (Observed).** `tools/cpp-census.mjs` on the `--rust` build and the plain build of e0fe820c: the program's call
graph from the objects, from `WinMain` and the static initialisers (docs/tools.md). "Ported" is a proof, not a name match: the body is
live in the plain build and nothing live refers to it in the `--rust` build. "Dead" is unreachable in both builds, or reachable only
through multiplayer, the script editor, Direct3D or Glide, or the test harness. The controls: docs/tools.md.

**Does it run? (Observed.)** A coverage build of the `--rust` exe with every unit instrumented played 60 scenarios. It also checks the
graph from the other side: the only references that ran are the ones live code calls (camera's constructor, destructor and
`free_sequence`, `cpp_snd_load`) and `combat`'s bodies, which are entered and divert at their first line. Some tiny constructors,
destructors and getters that the graph calls ported or dead did run (the compiler folds their calls away): they are under "to port". No other
constructor or destructor answered dead ran in any scenario.
So are four that the graph reaches only through a dead unit or the harness and that ran all the same: three widget constructors and
`snd_file_exists` (the game calls it through the sound trace's wrappers).

**Checked again (Observed, 2026-12-20, c418525a):** 827 of the 828 rows have the same answer on fresh builds (`--plain`, `--answers`, without
a coverage run). The other, `operator*(float, vector3 const&)`, only the coverage had seen. This list counts functions only: the data objects, virtual tables
and glue that are also still C++ are in `round12-plan.md` (`tools/cpp-census.mjs --rest`).


**Updated 2026-12-21 (round 12, Observed, `cpp-census.mjs` on the merged `--rust` build):** of the 430 to port, the game's functions live from
the game are now 225 (9,903 instructions): the listbox (52, round 13), the Direct3D and Glide draw lists, the two movie functions and
`gr_opengl_set_pixel_format` (round 14), `vector3::cross` (a header inline), the start-up initialisers (round 13) and four small
constructors and destructors. The list below is the round 11 ledger, not updated row by row.

*Updated 2026-12-21 (round 13 stage 1):* no function left C++; wave 1 moved the data of 10 units (150 objects) to Rust behind `--data first_auto`,
which no normal build sets yet ([round13-plan.md](round13-plan.md)).

*Updated 2026-12-22 (round 13 stage 2, Observed):* the list box and the script editor are in Rust (195 functions); every data group is on by
default with `--rust`. 108 live game and engine data objects stay C++, none of them the game's own data (`data-move.md`, the census).
Of the game's own functions, the Character constructor and destructor, `obj::~obj` and the conversation controller's destructor
stay C++ (the lanes' census); the Direct3D and Glide draw lists, the movie functions and `gr_opengl_set_pixel_format` go with the host
(round 14).

*Updated 2026-12-23 (round 14, Observed):* the host is in Rust behind `[Debug] RustHost` (the shims' forwarding, display, keys, movies,
Vulkan, features, libjpeg). What is still C++ outside `game/` and `vsdk/` and not behind a switch: [host-census-r14.md](host-census-r14.md)
(the OpenGL recorder, the trace writers' entries, the sound shims' handle table, the harness hooks, `operator new[]`), plus the glue (round 15).

## Totals by answer

| Answer | Bodies | Instructions | Small ones | Instructions |
|---|---|---|---|---|
| to port | 146 | 18,857 | 284 | 6,619 |
| ported | 68 | 3,759 | 4 | 33 |
| dead | 221 | 15,897 | 106 | 634 |
| unknown | 0 | 0 | 0 | 0 |

"Small ones" are static initialisers, constructors, destructors, operators, console commands and functions of six instructions or fewer.

## What is to port, by module

"Runs" = called in a scenario (round 6's survey or this round's coverage of the `--rust` exe); static initialisers run at start-up.

| Module | Functions | Instructions | Runs | Never reached in a scenario | Not measured | Largest |
|---|---|---|---|---|---|---|
| tables | 23 | 6,387 | 23 | 0 | 0 | `conversation::parse_table` 1250, `items_parse_table` 1172, `level_parse_table` 515 |
| listbox | 52 | 3,316 | 33 | 19 | 0 | `ui_listbox::draw` 324, `ui_listbox::process` 254, `ui_listbox::scroll_page_down` 231 |
| static data | 118 | 2,785 | 118 | 0 | 0 | `_GLOBAL__sub_I_unnamed_cutscene_0x434900.cpp` 140, `_GLOBAL__sub_I_gameplay.cpp` 138, `_GLOBAL__sub_I_unnamed_interface_0x411270.cpp` 131 |
| object life | 90 | 2,272 | 82 | 8 | 0 | `quaternion::quaternion` 207, `quaternion::quaternion` 204, `summon_stash_for_cutscene` 164 |
| main loop | 33 | 2,229 | 23 | 10 | 0 | `RecordExceptionInfo` 626, `LoadSettings` 299, `state_game_frame` 198 |
| console | 38 | 2,190 | 17 | 21 | 0 | `process_command` 252, `execute_command_line` 197, `cmd_ai_state` 195 |
| path graph | 11 | 1,567 | 11 | 0 | 0 | `pathfinding_load_graph` 920, `pf_read_region` 164, `pf_read_typed_refs` 88 |
| asset files | 20 | 1,518 | 19 | 1 | 0 | `gr_font_read_file` 222, `new_icam_load` 206, `effects_load_bases` 196 |
| spell cast | 2 | 1,258 | 2 | 0 | 0 | `spell_cast_execute` 849, `spell_spawn_creature` 409 |
| saves | 11 | 829 | 7 | 4 | 0 | `automap_labels_save` 215, `savegame::read` 154, `savegame::write` 99 |
| small rest | 8 | 418 | 6 | 2 | 0 | `gr_screenshot` 338, `snd_file_exists` 26, `vector3::cross` 22 |
| allocators | 22 | 409 | 22 | 0 | 0 | `NoRlsAllocPool::Alloc` 56, `allocate_in_commonblock` 54, `operator new` 35 |
| host (movies) | 2 | 298 | 2 | 0 | 0 | `movie_blit_frame` 225, `movie_play` 73 |

## The lead's count, answered

`census2.mjs` gave 462 real bodies and 353 small functions. The census finds all 815 and answers them so (Observed):

| | To port | Ported or a reference | Dead |
|---|---|---|---|
| 354 real bodies outside `living_entity` | 86 (12,728) | 81 (7,378) | 187 (14,447) |
| 326 small ones outside `living_entity` | 236 (6,170) | 5 (87) | 85 (464) |
| 135 of `living_entity` | 135 (14,608) | | |

So 462 was an upper limit, as the lead wrote, but it also **missed 18 live bodies** (3,153 instructions), whose size differs between the
two builds by more than its 10%: `conversation::parse_table` (1,250), `events_parse_table` (418), `process_command` (252),
`state_game_frame`, `execute_command_line`, `savegame::read` and `write` and others.

**Why `combat` and `s3d` had many entries (Observed).** Neither is left to port:
- `combat`: its functions are not renamed. Each starts with `RC_HOOK`, which asks `rc_divert`; without check mode that returns true, so
  the Rust is called and the C++ body behind the hook never runs. The name and the size stay.
- `s3d`: static helpers that no rename window covers (`s3d_read_box`, `s3d_read_meshes` and so on). Only `cpp_*` references call them.

## Code that no plan or survey had named

Every linked object was checked against the notes and plans, then every live function.
- **No whole unit is missing any more:** each of the 410 linked objects belongs to a plan (Observed, by name).
- **The path graph loader of `game/pathfinding.cpp` was never named:** `pathfinding_load_graph` (920 instructions), `pf_read_region`,
  `pf_read_typed_refs`, `pathfinding_free_graph`, `pf_compute_graph_bounds`, `pf_read_edges`, `pf_read_edge_list`,
  `pf_skip_node_floats`: 8 functions, 1,499 instructions. The unit has had a Rust module since 2026-12-12, so it counted as done, as
  `living_entity` did. It reads every level's path graph.
- Never named one by one, but in units a plan schedules: the listbox (36), `summoner.cpp` (6), the crash handler (2), the movie
  player (2), the allocators (4).

**Outside `game/` and `vsdk/`** (live functions, Observed):

| Part | Units | Functions | Instructions |
|---|---|---|---|
| glue of the Rust modules (`modern/rust_*`) | 92 | 8,263 | 47,051 |
| test harness and traces (`modern/`) | 6 | 149 | 42,551 |
| shim layers (`gl_shims`, `ds_shims`) | 2 | 136 | 16,676 |
| Vulkan renderer (`modern/vk_*`) | 7 | 109 | 12,961 |
| libjpeg 6b (C) | 23 | 125 | 12,862 |
| features (`experimental/`) | 11 | 59 | 5,110 |
| host (`modern/`) | 4 | 50 | 4,649 |

## The list

One row per function, outside this round's units (`living_entity`, `gr_opengl`, `bmpman`, `targautils`, `levelrender`, the JPEG writer),
multiplayer's, the script editor's and Direct3D's and Glide's. `tools/cpp-census.mjs --answers` checks it.

### To port (430)

| Unit | Function | Instructions | Answer | Module or reason |
|---|---|---|---|---|
| game_ai | `cmd_ai_state()` | 195 | to port | console; never reached in a scenario |
| game_ai | `cmd_pause_ai()` | 53 | to port | console; never reached in a scenario |
| game_ai | `cmd_ai_wander()` | 53 | to port | console; never reached in a scenario |
| game_ai | `_GLOBAL__sub_I_ai.cpp` | 41 | to port | static data; runs |
| game_ai | `cmd_ai_frame_update_rate()` | 39 | to port | console; never reached in a scenario |
| game_ai | `ai_state::ai_state()` | 38 | to port | object life; runs |
| game_ai | `cmd_slowdown_scaler()` | 34 | to port | console; runs |
| game_ai | `cmd_attack_point()` | 33 | to port | console; never reached in a scenario |
| game_ai | `cmd_offense_point()` | 11 | to port | console; never reached in a scenario |
| game_ai | `ai_state::~ai_state()` | 1 | to port | object life; runs |
| game_boss_ai | `boss_ai_parse_table(char const*, int, boss_attack (*) [10], int)` | 209 | to port | tables; runs |
| game_boss_ai | `_GLOBAL__sub_I_boss_ai.cpp` | 2 | to port | static data; runs |
| game_characterinfo | `summon_stash_for_cutscene()` | 164 | to port | object life; runs |
| game_characterinfo | `charinfo_load_script_anim(char_info*, char const*, int)` | 114 | to port | asset files; runs |
| game_characterinfo | `cmd_levelchars()` | 105 | to port | console; runs |
| game_characterinfo | `summon_restore_after_cutscene()` | 91 | to port | object life; runs |
| game_characterinfo | `charinfo_create_character_instance(char_info*, int)` | 80 | to port | object life; runs |
| game_characterinfo | `_GLOBAL__sub_I_characterinfo.cpp` | 36 | to port | static data; runs |
| game_characterinfo | `__dtor_charinfo_string_pool` | 2 | to port | static data; runs |
| game_characterinfo | `__dtor_charinfo_script_anim_pool` | 2 | to port | static data; runs |
| game_combat | `cmd_bloodspots()` | 53 | to port | console; never reached in a scenario |
| game_combat | `cmd_death()` | 53 | to port | console; never reached in a scenario |
| game_combat | `cmd_Super_power()` | 53 | to port | console; never reached in a scenario |
| game_combat | `living_combat::living_combat()` | 28 | to port | object life; runs |
| game_combat | `_GLOBAL__sub_I_combat.cpp` | 17 | to port | static data; runs |
| game_combat | `operator*(float, vector3 const&)` | 9 | to port | small rest; runs |
| game_conversation | `conversation::conversation()` | 65 | to port | object life; runs |
| game_conversation | `_GLOBAL__sub_I_conversation.cpp` | 63 | to port | static data; runs |
| game_conversation | `__dtor_conversation_db` | 2 | to port | static data; runs |
| game_conversationctl | `conversation_controller::conversation_controller()` | 136 | to port | object life; runs |
| game_conversationctl | `_GLOBAL__sub_I_conversationctl.cpp` | 19 | to port | static data; runs |
| game_conversationctl | `conversation_slot::conversation_slot()` | 3 | to port | object life; runs |
| game_conversationctl | `conversation_slot::~conversation_slot()` | 1 | to port | object life (only inlined copies, seen in the coverage); runs |
| game_gameplay | `state_game_frame()` | 198 | to port | main loop; runs |
| game_gameplay | `_GLOBAL__sub_I_gameplay.cpp` | 138 | to port | static data; runs |
| game_gameplay | `level_script_read_town_characters(char const*, bool*, int*, int*)` | 120 | to port | tables; runs |
| game_gameplay | `game_render_frame()` | 92 | to port | main loop; runs |
| game_gameplay | `level_load()` | 71 | to port | main loop; runs |
| game_gameplay | `__dtor_game_camera` | 2 | to port | static data; runs |
| game_gameplay | `__dtor_gameplay_help_window` | 2 | to port | static data; runs |
| game_gamesound | `music_feedback_parse_tables()` | 287 | to port | tables; runs |
| game_gamesound | `surfaces_parse_table(char const*)` | 99 | to port | tables; runs |
| game_gamesound | `_GLOBAL__sub_I_gamesound.cpp` | 9 | to port | static data; runs |
| game_gamesound | `__dtor_feedback_string_pool` | 2 | to port | static data; runs |
| game_gametarget | `_GLOBAL__sub_I_gametarget.cpp` | 6 | to port | static data; runs |
| game_item_paging | `_GLOBAL__sub_I_item_paging.cpp` | 100 | to port | static data; runs |
| game_items | `items_parse_table()` | 1172 | to port | tables; runs |
| game_items | `materials_parse_table()` | 79 | to port | tables; runs |
| game_items | `_GLOBAL__sub_I_items.cpp` | 6 | to port | static data; runs |
| game_items | `__dtor_items_alloc_pool` | 2 | to port | static data; runs |
| game_level_script_eleh | `_GLOBAL__sub_I_level_script_eleh.cpp` | 2 | to port | static data; runs |
| game_level_script_ikaemosl2 | `_GLOBAL__sub_I_level_script_ikaemosl2.cpp` | 2 | to port | static data; runs |
| game_level_script_iona_ext2 | `_GLOBAL__sub_I_level_script_iona_ext2.cpp` | 2 | to port | static data; runs |
| game_level_script_ionaext | `_GLOBAL__sub_I_level_script_ionaext.cpp` | 2 | to port | static data; runs |
| game_level_script_jadetemple | `_GLOBAL__sub_I_level_script_jadetemple.cpp` | 6 | to port | static data; runs |
| game_level_script_khosani_lab | `_GLOBAL__sub_I_level_script_khosani_lab.cpp` | 2 | to port | static data; runs |
| game_level_script_lenele2aa | `empty_function()` | 1 | to port | small rest; runs |
| game_level_script_lenele3d | `_GLOBAL__sub_I_level_script_lenele3d.cpp` | 2 | to port | static data; runs |
| game_level_script_lpalaceint | `_GLOBAL__sub_I_level_script_lpalaceint.cpp` | 6 | to port | static data; runs |
| game_level_script_sewers | `_GLOBAL__sub_I_level_script_sewers.cpp` | 2 | to port | static data; runs |
| game_level_script_wolong_caverns | `_GLOBAL__sub_I_level_script_wolong_caverns.cpp` | 8 | to port | static data; runs |
| game_level_script_worldmap | `_GLOBAL__sub_I_level_script_worldmap.cpp` | 14 | to port | static data; runs |
| game_level_scripts | `events_parse_table()` | 418 | to port | tables; runs |
| game_level_scripts | `savegame::read(char const*, int)` | 154 | to port | saves; runs |
| game_level_scripts | `script_filenames_parse_table()` | 134 | to port | tables; runs |
| game_level_scripts | `savegame::write(char const*, int, char const*)` | 99 | to port | saves; runs |
| game_level_scripts | `savegame_build_layout()` | 90 | to port | saves; runs |
| game_level_scripts | `level_parse_automap_table()` | 87 | to port | tables; runs |
| game_level_scripts | `_GLOBAL__sub_I_level_scripts.cpp` | 83 | to port | static data; runs |
| game_level_scripts | `savegame::read_info(char const*, char*, char*, int*, float*, char*, int*)` | 57 | to port | saves; runs |
| game_level_scripts | `savegame::read_thumbnail_file(char const*, int)` | 41 | to port | saves; never reached in a scenario |
| game_level_scripts | `savegame_alloc()` | 28 | to port | saves; runs |
| game_level_scripts | `level_create_world_effects()` | 27 | to port | saves; runs |
| game_level_scripts | `savegame::savegame()` | 15 | to port | saves; runs |
| game_level_scripts | `__dtor_level_script_stringpool` | 2 | to port | static data; runs |
| game_level_scripts | `__dtor_events_string_pool` | 2 | to port | static data; runs |
| game_level_scripts | `__dtor_script_filenames_string_pool` | 2 | to port | static data; runs |
| game_level_scripts_common | `level_parse_table()` | 515 | to port | tables; runs |
| game_level_scripts_common | `level_script_parse_table()` | 446 | to port | tables; runs |
| game_level_scripts_common | `level_items_parse_table()` | 216 | to port | tables; runs |
| game_level_scripts_common | `_GLOBAL__sub_I_level_scripts_common.cpp` | 24 | to port | static data; runs |
| game_new_assess | `_GLOBAL__sub_I_new_assess.cpp` | 2 | to port | static data; runs |
| game_new_automap | `_GLOBAL__sub_I_new_automap.cpp` | 36 | to port | static data; runs |
| game_new_buysell | `_GLOBAL__sub_I_new_buysell.cpp` | 2 | to port | static data; runs |
| game_new_credits | `credits_parse_table()` | 224 | to port | tables; runs |
| game_new_credits | `_GLOBAL__sub_I_new_credits.cpp` | 2 | to port | static data; runs |
| game_new_hud | `_GLOBAL__sub_I_new_hud.cpp` | 20 | to port | static data; runs |
| game_new_inventory | `_GLOBAL__sub_I_new_inventory.cpp` | 2 | to port | static data; runs |
| game_new_journal | `_GLOBAL__sub_I_new_journal.cpp` | 2 | to port | static data; runs |
| game_new_pickup | `_GLOBAL__sub_I_new_pickup.cpp` | 2 | to port | static data; runs |
| game_new_saveload | `saveload_save_to_slot()` | 61 | to port | saves; never reached in a scenario |
| game_new_saveload | `saveload_delete_save(int)` | 42 | to port | saves; never reached in a scenario |
| game_new_saveload | `_GLOBAL__sub_I_new_saveload.cpp` | 6 | to port | asset files; runs |
| game_new_status | `_GLOBAL__sub_I_new_status.cpp` | 2 | to port | static data; runs |
| game_new_tutorial | `_GLOBAL__sub_I_new_tutorial.cpp` | 58 | to port | static data; runs |
| game_objects | `Character::fill_locomotion_anims()` | 88 | to port | object life; runs |
| game_objects | `Character::process_anim(float)` | 81 | to port | object life; runs |
| game_objects | `obj::deinit()` | 64 | to port | object life; runs |
| game_objects | `Character::anim_lod_skip()` | 26 | to port | object life; runs |
| game_objects | `item_obj::deinit()` | 20 | to port | object life; runs |
| game_objects | `container::deinit()` | 14 | to port | object life; runs |
| game_objects | `item_obj::item_obj()` | 12 | to port | object life; runs |
| game_objects | `container::container()` | 10 | to port | object life; runs |
| game_objects | `obj::obj()` | 8 | to port | object life; runs |
| game_objects | `obj::obj(int)` | 5 | to port | object life (only inlined copies, seen in the coverage); runs |
| game_objects | `item_obj::~item_obj()` | 1 | to port | object life; never reached in a scenario |
| game_objects | `container::~container()` | 1 | to port | object life; runs |
| game_pathfinding | `pathfinding_load_graph(char const*)` | 920 | to port | path graph; runs |
| game_pathfinding | `pf_read_region(File*, pf_grid*)` | 164 | to port | path graph; runs |
| game_pathfinding | `pf_read_typed_refs(File*, int, pf_bsp*)` | 88 | to port | path graph; runs |
| game_pathfinding | `pathfinding_free_graph()` | 87 | to port | path graph; runs |
| game_pathfinding | `pf_compute_graph_bounds()` | 87 | to port | path graph; runs |
| game_pathfinding | `pf_read_edges(int*, File*, int)` | 77 | to port | path graph; runs |
| game_pathfinding | `cmd_precalc_vis_method()` | 53 | to port | console; never reached in a scenario |
| game_pathfinding | `pf_read_edge_list(File*, pf_grid_cell*)` | 51 | to port | path graph; runs |
| game_pathfinding | `pathfinding_init()` | 32 | to port | path graph; runs |
| game_pathfinding | `ai_path_pool_init()` | 30 | to port | path graph; runs |
| game_pathfinding | `pf_skip_node_floats(File*)` | 25 | to port | path graph; runs |
| game_pathfinding | `pathfinding_atexit_free()` | 6 | to port | path graph; runs |
| game_pathfinding | `_GLOBAL__sub_I_pathfinding.cpp` | 5 | to port | static data; runs |
| game_player | `_GLOBAL__sub_I_player.cpp` | 67 | to port | static data; runs |
| game_s3d | `_GLOBAL__sub_I_s3d.cpp` | 39 | to port | static data; runs |
| game_s3d | `__dtor_level_s3d` | 2 | to port | static data; runs |
| game_spells | `spell_cast_execute(Character*, int, int, vector3*, int, int, int, int)` | 849 | to port | spell cast; runs |
| game_spells | `spell_spawn_creature(Character**, Character*, int)` | 409 | to port | spell cast; runs |
| game_spells | `spells_parse_table()` | 357 | to port | tables; runs |
| game_spells | `vector3::cross(vector3 const&) const` | 22 | to port | small rest; runs |
| game_spells | `_GLOBAL__sub_I_spells.cpp` | 12 | to port | static data; runs |
| game_spells | `__dtor_spell_string_pool` | 2 | to port | static data; runs |
| game_summoner | `LoadSettings()` | 299 | to port | main loop; runs |
| game_summoner | `GameInit()` | 163 | to port | main loop; runs |
| game_summoner | `setup_data_paths()` | 144 | to port | main loop; runs |
| game_summoner | `_GLOBAL__sub_I_summoner.cpp` | 97 | to port | main loop; runs |
| game_summoner | `game_cleanup()` | 75 | to port | main loop; runs |
| game_summoner | `cmd_play_sound()` | 70 | to port | main loop; never reached in a scenario |
| game_summoner | `summoner_cfg_load()` | 61 | to port | main loop; runs |
| game_summoner | `launch_updater()` | 57 | to port | main loop; never reached in a scenario |
| game_summoner | `cmd_gamma()` | 41 | to port | main loop; never reached in a scenario |
| game_summoner | `cmdline_read_params()` | 26 | to port | main loop; runs |
| game_summoner | `summoner_cfg_save()` | 24 | to port | main loop; runs |
| game_summoner | `cmd_stop_sound()` | 22 | to port | main loop; never reached in a scenario |
| game_summoner | `MainLoop()` | 18 | to port | main loop; runs |
| game_summoner | `console_sound_stop()` | 12 | to port | main loop; never reached in a scenario |
| game_summoner | `WinMain` | 12 | to port | main loop; runs |
| game_summoner | `game_shutdown_systems()` | 7 | to port | main loop; runs |
| game_summoner | `modern_crash_filter(_EXCEPTION_POINTERS*)` | 6 | to port | main loop; never reached in a scenario |
| game_summoner | `__dtor_cmdline_param_port` | 2 | to port | main loop; runs |
| game_summoner | `__dtor_cmdline_param_directsound3d` | 2 | to port | main loop; runs |
| game_summoner | `__dtor_cmdline_param_eax` | 2 | to port | main loop; runs |
| game_summoner | `__dtor_cmdline_param_pack` | 2 | to port | main loop; runs |
| game_summoner | `__dtor_cmdline_param_glide` | 2 | to port | main loop; runs |
| game_summoner | `__dtor_cmdline_param_direct3d` | 2 | to port | main loop; runs |
| game_summoner | `__dtor_cmdline_param_800` | 2 | to port | main loop; runs |
| game_summoner | `__dtor_cmdline_param_1024` | 2 | to port | main loop; runs |
| game_summoner | `__dtor_cmdline_param_dsinit` | 2 | to port | main loop; runs |
| game_unnamed_ai_groups_0x492b00 | `_GLOBAL__sub_I_unnamed_ai_groups_0x492b00.cpp` | 5 | to port | static data; runs |
| game_unnamed_ai_move_0x4b1410 | `cmd_Turn_anims()` | 53 | to port | console; never reached in a scenario |
| game_unnamed_ai_move_0x4b1410 | `cmd_turn_scaler()` | 34 | to port | console; never reached in a scenario |
| game_unnamed_ai_move_0x4b1410 | `_GLOBAL__sub_I_unnamed_ai_move_0x4b1410.cpp` | 12 | to port | static data; runs |
| game_unnamed_avoidance_0x4a6710 | `_GLOBAL__sub_I_unnamed_avoidance_0x4a6710.cpp` | 5 | to port | static data; runs |
| game_unnamed_camera_0x4778b0 | `cmd_geom_avoid()` | 53 | to port | console; never reached in a scenario |
| game_unnamed_camera_0x4778b0 | `cmd_mlook_sensitivity()` | 34 | to port | console; never reached in a scenario |
| game_unnamed_camera_0x4778b0 | `cmd_zoom_limit()` | 33 | to port | console; never reached in a scenario |
| game_unnamed_camera_0x4778b0 | `_GLOBAL__sub_I_unnamed_camera_0x4778b0.cpp` | 17 | to port | static data; runs |
| game_unnamed_containers_0x489730 | `__dtor_containers` | 85 | to port | static data; runs |
| game_unnamed_containers_0x489730 | `_GLOBAL__sub_I_unnamed_containers_0x489730.cpp` | 84 | to port | static data; runs |
| game_unnamed_cutscene_0x434900 | `cutscene_parse_table()` | 393 | to port | tables; runs |
| game_unnamed_cutscene_0x434900 | `_GLOBAL__sub_I_unnamed_cutscene_0x434900.cpp` | 140 | to port | static data; runs |
| game_unnamed_cutscene_0x434900 | `cutscene::load_files(cutscene_entry*)` | 119 | to port | asset files; runs |
| game_unnamed_cutscene_0x434900 | `cutscene_entry::cutscene_entry()` | 45 | to port | object life; runs |
| game_unnamed_cutscene_0x434900 | `cutscene::cutscene()` | 27 | to port | object life; runs |
| game_unnamed_cutscene_0x434900 | `cmd_play_cutscene()` | 23 | to port | console; runs |
| game_unnamed_cutscene_0x434900 | `cmd_play_and_load_cutscene()` | 23 | to port | console; runs |
| game_unnamed_cutscene_0x434900 | `__dtor_the_cutscene` | 14 | to port | static data; runs |
| game_unnamed_cutscene_0x434900 | `cutscene::~cutscene()` | 14 | to port | object life; runs |
| game_unnamed_cutscene_0x434900 | `__dtor_cutscene_alloc_pool` | 2 | to port | static data; runs |
| game_unnamed_cutscene_camera_0x493e50 | `_GLOBAL__sub_I_unnamed_cutscene_camera_0x493e50.cpp` | 34 | to port | static data; runs |
| game_unnamed_cutscene_camera_0x493e50 | `camera_sequence::camera_sequence(int)` | 4 | to port | object life; runs |
| game_unnamed_cutscene_camera_0x493e50 | `cutscene_camera_sequence::cutscene_camera_sequence()` | 4 | to port | object life; runs |
| game_unnamed_cutscene_camera_0x493e50 | `cutscene_camera_sequence::get_pos()` | 2 | to port | small rest; runs |
| game_unnamed_cutscene_camera_0x493e50 | `cutscene_camera_sequence::get_orient()` | 2 | to port | small rest; runs |
| game_unnamed_cutscene_camera_0x493e50 | `cutscene_camera_sequence::~cutscene_camera_sequence()` | 1 | to port | object life; never reached in a scenario |
| game_unnamed_cutscene_camera_0x493e50 | `camera_sequence::~camera_sequence()` | 1 | to port | object life; never reached in a scenario |
| game_unnamed_cutscene_camera_0x493e50 | `cutscene_camera_sequence::~cutscene_camera_sequence()` | 1 | to port | object life; never reached in a scenario |
| game_unnamed_cutscene_script_0x4ed050 | `cutscene_script_load(char const*)` | 130 | to port | asset files; runs |
| game_unnamed_cutscene_script_0x4ed050 | `_GLOBAL__sub_I_unnamed_cutscene_script_0x4ed050.cpp` | 73 | to port | static data; runs |
| game_unnamed_cutscene_script_0x4ed050 | `__dtor_cutscene_script_stringpool` | 2 | to port | static data; runs |
| game_unnamed_decals_0x4bbe80 | `_GLOBAL__sub_I_unnamed_decals_0x4bbe80.cpp` | 24 | to port | static data; runs |
| game_unnamed_decals_0x4bbe80 | `decal_record::decal_record()` | 15 | to port | object life; runs |
| game_unnamed_decals_0x4bbe80 | `s3d_geom_block::s3d_geom_block()` | 1 | to port | object life; runs |
| game_unnamed_dialogue_box_0x4d6660 | `_GLOBAL__sub_I_unnamed_dialogue_box_0x4d6660.cpp` | 73 | to port | static data; runs |
| game_unnamed_dialogue_box_0x4d6660 | `dialogue_box::dialogue_box()` | 69 | to port | object life; runs |
| game_unnamed_dialogue_box_0x4d6660 | `dialogue_topic_list::dialogue_topic_list()` | 37 | to port | object life; runs |
| game_unnamed_dialogue_box_0x4d6660 | `dialogue_box_base::dialogue_box_base()` | 19 | to port | object life; runs |
| game_unnamed_dialogue_box_0x4d6660 | `dialogue_box_base::~dialogue_box_base()` | 1 | to port | object life (only inlined copies, seen in the coverage); runs |
| game_unnamed_dialogue_table_0x4feb50 | `conversation::parse_table(char const*)` | 1250 | to port | tables; runs |
| game_unnamed_effectstream_0x440400 | `_GLOBAL__sub_I_unnamed_effectstream_0x440400.cpp` | 6 | to port | static data; runs |
| game_unnamed_effectstream_0x440400 | `__dtor_effect_stream_file` | 2 | to port | static data; runs |
| game_unnamed_evil_joseph_0x4c3470 | `_GLOBAL__sub_I_unnamed_evil_joseph_0x4c3470.cpp` | 19 | to port | static data; runs |
| game_unnamed_evil_urath_0x4c4170 | `_GLOBAL__sub_I_unnamed_evil_urath_0x4c4170.cpp` | 19 | to port | static data; runs |
| game_unnamed_experience_0x489930 | `experience_parse_table()` | 122 | to port | tables; runs |
| game_unnamed_frame_0x4323e0 | `_GLOBAL__sub_I_unnamed_frame_0x4323e0.cpp` | 29 | to port | static data; runs |
| game_unnamed_fx_0x489c40 | `__dtor_fx_pool` | 101 | to port | static data; runs |
| game_unnamed_fx_0x489c40 | `effect_object::deinit()` | 74 | to port | object life; runs |
| game_unnamed_fx_0x489c40 | `_GLOBAL__sub_I_unnamed_fx_0x489c40.cpp` | 47 | to port | static data; runs |
| game_unnamed_fx_0x489c40 | `effect_object::effect_object()` | 19 | to port | object life; runs |
| game_unnamed_fx_0x489c40 | `__dtor_fx_active_list` | 2 | to port | static data; runs |
| game_unnamed_fx_0x489c40 | `effect_object::~effect_object()` | 1 | to port | object life; runs |
| game_unnamed_fx_0x489c40 | `fx_summon_hook(effect_object*, int)` | 1 | to port | object life; never reached in a scenario |
| game_unnamed_ghost_rider_0x4b9e70 | `_GLOBAL__sub_I_unnamed_ghost_rider_0x4b9e70.cpp` | 42 | to port | static data; runs |
| game_unnamed_giant_salamanka_0x4c8030 | `_GLOBAL__sub_I_unnamed_giant_salamanka_0x4c8030.cpp` | 24 | to port | static data; runs |
| game_unnamed_goals_doors_0x475180 | `lobj::lobj()` | 2 | to port | object life; runs |
| game_unnamed_handleslots_0x4a3640 | `_GLOBAL__sub_I_unnamed_handleslots_0x4a3640.cpp` | 79 | to port | static data; runs |
| game_unnamed_icam_0x410760 | `new_icam_load(void*, char const*)` | 206 | to port | asset files; runs |
| game_unnamed_input_0x4343a0 | `_GLOBAL__sub_I_unnamed_input_0x4343a0.cpp` | 5 | to port | static data; runs |
| game_unnamed_interface_0x411270 | `_GLOBAL__sub_I_unnamed_interface_0x411270.cpp` | 131 | to port | static data; runs |
| game_unnamed_interface_0x411270 | `__dtor_ui_character_instance` | 2 | to port | static data; runs |
| game_unnamed_item_info_popup_0x418580 | `_GLOBAL__sub_I_unnamed_item_info_popup_0x418580.cpp` | 2 | to port | static data; runs |
| game_unnamed_luminar_0x4c8d10 | `_GLOBAL__sub_I_unnamed_luminar_0x4c8d10.cpp` | 17 | to port | static data; runs |
| game_unnamed_machival_0x4c0c40 | `_GLOBAL__sub_I_unnamed_machival_0x4c0c40.cpp` | 31 | to port | static data; runs |
| game_unnamed_murod_0x4c5140 | `_GLOBAL__sub_I_unnamed_murod_0x4c5140.cpp` | 20 | to port | static data; runs |
| game_unnamed_murod_oni_0x4c5c20 | `_GLOBAL__sub_I_unnamed_murod_oni_0x4c5c20.cpp` | 20 | to port | static data; runs |
| game_unnamed_party_inventory_0x46b460 | `_GLOBAL__sub_I_unnamed_party_inventory_0x46b460.cpp` | 5 | to port | static data; runs |
| game_unnamed_phoenix_0x497ac0 | `_GLOBAL__sub_I_unnamed_phoenix_0x497ac0.cpp` | 44 | to port | static data; runs |
| game_unnamed_projectors_0x4c0250 | `projector_record::projector_record()` | 8 | to port | object life; runs |
| game_unnamed_projectors_0x4c0250 | `shadow_record::shadow_record()` | 8 | to port | object life; runs |
| game_unnamed_pyrul_0x4b87c0 | `_GLOBAL__sub_I_unnamed_pyrul_0x4b87c0.cpp` | 30 | to port | static data; runs |
| game_unnamed_render_scene_0x481680 | `_GLOBAL__sub_I_unnamed_render_scene_0x481680.cpp` | 42 | to port | static data; runs |
| game_unnamed_serpent_0x495290 | `_GLOBAL__sub_I_unnamed_serpent_0x495290.cpp` | 48 | to port | static data; runs |
| game_unnamed_shadows_0x4a37d0 | `_GLOBAL__sub_I_unnamed_shadows_0x4a37d0.cpp` | 43 | to port | static data; runs |
| game_unnamed_snow_0x4946a0 | `_GLOBAL__sub_I_unnamed_snow_0x4946a0.cpp` | 12 | to port | static data; runs |
| game_unnamed_states_0x431870 | `_GLOBAL__sub_I_unnamed_states_0x431870.cpp` | 35 | to port | static data; runs |
| game_unnamed_states_0x431870 | `__dtor_loadgame_load_button` | 17 | to port | asset files; runs |
| game_unnamed_states_0x431870 | `__dtor_loadgame_cancel_button` | 17 | to port | asset files; runs |
| game_unnamed_states_0x431870 | `__dtor_loadgame_level_listbox` | 12 | to port | asset files; runs |
| game_unnamed_states_0x431870 | `__dtor_loadgame_save_listbox` | 12 | to port | asset files; runs |
| game_unnamed_states_0x431870 | `__dtor_loadgame_title_static` | 11 | to port | asset files; runs |
| game_unnamed_states_0x431870 | `__dtor_loadgame_window` | 2 | to port | asset files; runs |
| game_unnamed_states_0x431870 | `__dtor_loadgame_window_unused` | 2 | to port | asset files; runs |
| game_unnamed_tentacle_beast_0x4c6480 | `_GLOBAL__sub_I_unnamed_tentacle_beast_0x4c6480.cpp` | 94 | to port | static data; runs |
| game_unnamed_tentacle_beast_0x4c6480 | `tentacle_slot::tentacle_slot()` | 2 | to port | object life; runs |
| game_unnamed_tiger_0x499e50 | `_GLOBAL__sub_I_unnamed_tiger_0x499e50.cpp` | 36 | to port | static data; runs |
| game_unnamed_titus_0x4c20e0 | `_GLOBAL__sub_I_unnamed_titus_0x4c20e0.cpp` | 34 | to port | static data; runs |
| game_unnamed_worldmap_automap_0x42f1e0 | `automap_labels_save()` | 215 | to port | saves; never reached in a scenario |
| game_unnamed_worldmap_automap_0x42f1e0 | `automap_labels_parse_table()` | 118 | to port | tables; runs |
| game_unnamed_worldmap_automap_0x42f1e0 | `_GLOBAL__sub_I_unnamed_worldmap_automap_0x42f1e0.cpp` | 5 | to port | static data; runs |
| vsdk_character | `ca_character::add_skeleton(char const*, char const*, bool, int, bool, bool)` | 134 | to port | asset files; runs |
| vsdk_character | `ca_load_preload_index(char const*)` | 88 | to port | asset files; runs |
| vsdk_character | `_GLOBAL__sub_I_character.cpp` | 6 | to port | static data; runs |
| vsdk_character | `__dtor_ca_string_pool` | 2 | to port | static data; runs |
| vsdk_character | `ca_character::ca_character()` | 1 | to port | object life (only inlined copies, seen in the coverage); runs |
| vsdk_character | `ca_character::~ca_character()` | 1 | to port | object life (only inlined copies, seen in the coverage); runs |
| vsdk_character_instance | `cmd_high_lod()` | 53 | to port | console; never reached in a scenario |
| vsdk_character_instance | `character_instance::character_instance(ca_character*)` | 47 | to port | object life; runs |
| vsdk_character_instance | `character_instance::character_instance()` | 17 | to port | object life; runs |
| vsdk_character_instance | `character_instance::~character_instance()` | 5 | to port | object life; runs |
| vsdk_character_instance | `_GLOBAL__sub_I_character_instance.cpp` | 5 | to port | static data; runs |
| vsdk_cmdline | `CmdLineParam::CmdLineParam(char const*, char const*, bool)` | 20 | to port | console; runs |
| vsdk_cmdline | `CmdLineParam::~CmdLineParam()` | 13 | to port | console; runs |
| vsdk_cmdline | `_GLOBAL__sub_I_cmdline.cpp` | 12 | to port | console; runs |
| vsdk_cmdline | `__dtor__ZL14cmdline_params` | 11 | to port | console; runs |
| vsdk_console | `process_command(int)` | 252 | to port | console; runs |
| vsdk_console | `execute_command_line(char const*)` | 197 | to port | console; runs |
| vsdk_console | `_GLOBAL__sub_I_console.cpp` | 168 | to port | console; runs |
| vsdk_console | `console_command::console_command(char const*, char const*, void (*)())` | 99 | to port | console; runs |
| vsdk_console | `cmd_print_to_file()` | 71 | to port | console; runs |
| vsdk_console | `console_printf(char const*, ...)` | 24 | to port | console; runs |
| vsdk_console | `engine_misc_console_statics` | 19 | to port | console; runs |
| vsdk_console | `cmd_script()` | 18 | to port | console; runs |
| vsdk_effect_mem | `effects_load_bases()` | 196 | to port | asset files; runs |
| vsdk_effect_mem | `effect_base_read(unsigned int, int*, int*, int*, int*)` | 61 | to port | asset files; runs |
| vsdk_effect_mem | `_GLOBAL__sub_I_effect_mem.cpp` | 16 | to port | static data; runs |
| vsdk_effect_mem | `__dtor_effects_string_pool` | 2 | to port | static data; runs |
| vsdk_file_packfile | `_GLOBAL__sub_I_file_packfile.cpp` | 6 | to port | static data; runs |
| vsdk_file_packfile | `__dtor_packfile_string_pool` | 2 | to port | static data; runs |
| vsdk_frametime | `frametime_wait_us(int)` | 66 | to port | main loop; never reached in a scenario |
| vsdk_frametime | `mem_time_frametime_wait_us(int)` | 1 | to port | main loop; never reached in a scenario |
| vsdk_gr | `gr_screenshot(char const*, int, int)` | 338 | to port | small rest; never reached in a scenario |
| vsdk_gr | `_GLOBAL__sub_I_gr.cpp` | 52 | to port | static data; runs |
| vsdk_gr | `Color::Color(int, int, int, int)` | 6 | to port | object life; runs |
| vsdk_gr_font | `gr_font_read_file(char const*, Font*)` | 222 | to port | asset files; runs |
| vsdk_matrix | `matrix43::matrix43(vector3 const&, vector3 const&, vector3 const&, vector3 const&)` | 26 | to port | object life (only inlined copies, seen in the coverage); runs |
| vsdk_matrix | `matrix43::matrix43(vector3 const&, matrix const&)` | 25 | to port | object life; runs |
| vsdk_matrix | `matrix::matrix(vector3 const&, vector3 const&, vector3 const&)` | 19 | to port | object life; runs |
| vsdk_matrix | `matrix::matrix(matrix const&)` | 7 | to port | object life; runs |
| vsdk_matrix | `matrix::matrix(float, float, float)` | 1 | to port | object life; runs |
| vsdk_memory | `allocate_in_commonblock(int)` | 54 | to port | allocators; runs |
| vsdk_memory | `operator new(unsigned long long, char const*, int)` | 35 | to port | allocators; runs |
| vsdk_memory | `operator new[](unsigned long long, char const*, int)` | 35 | to port | allocators; runs |
| vsdk_memory | `operator new(unsigned long long)` | 32 | to port | allocators; runs |
| vsdk_memory | `Mempool::Copy(char*, int, char const*)` | 18 | to port | allocators; runs |
| vsdk_memory | `Mempool::allocate_in_mempool(unsigned int)` | 11 | to port | allocators; runs |
| vsdk_memory | `deallocate_from_commonblock(void*)` | 8 | to port | allocators; runs |
| vsdk_memory | `is_mempool_active()` | 3 | to port | allocators; runs |
| vsdk_memory | `set_current_mempool(Mempool*)` | 2 | to port | allocators; runs |
| vsdk_memory | `get_current_mempool()` | 2 | to port | allocators; runs |
| vsdk_memory | `operator delete(void*)` | 1 | to port | allocators; runs |
| vsdk_memory | `operator delete[](void*)` | 1 | to port | allocators; runs |
| vsdk_memory | `atexit_nop_512590()` | 1 | to port | allocators; runs |
| vsdk_norlsallocpool | `NoRlsAllocPool::Alloc(int)` | 56 | to port | allocators; runs |
| vsdk_norlsallocpool | `NoRlsAllocPool::InitBlocks(int, bool)` | 27 | to port | allocators; runs |
| vsdk_norlsallocpool | `NoRlsAllocPool::Release()` | 26 | to port | allocators; runs |
| vsdk_norlsallocpool | `NoRlsAllocPool::AddBlock()` | 24 | to port | allocators; runs |
| vsdk_norlsallocpool | `NoRlsAllocPool::Init(void*, int)` | 20 | to port | allocators; runs |
| vsdk_norlsallocpool | `NoRlsAllocPool::Reset()` | 18 | to port | allocators; runs |
| vsdk_norlsallocpool | `NoRlsAllocPool::~NoRlsAllocPool()` | 15 | to port | allocators; runs |
| vsdk_norlsallocpool | `NoRlsAllocPool::Align()` | 15 | to port | allocators; runs |
| vsdk_norlsallocpool | `NoRlsAllocPool::NoRlsAllocPool()` | 5 | to port | allocators; runs |
| vsdk_parse | `TextFile::Open(char const*, int)` | 76 | to port | tables; runs |
| vsdk_parse | `TextFile::Checksum()` | 16 | to port | tables; runs |
| vsdk_parse | `TextFile::TextFile()` | 4 | to port | tables; runs |
| vsdk_parse | `TextFile::~TextFile()` | 1 | to port | tables; runs |
| vsdk_skeleton | `skeleton::~skeleton()` | 98 | to port | object life; never reached in a scenario |
| vsdk_skeleton | `vim_load(char const*, int)` | 66 | to port | asset files; runs |
| vsdk_skeleton | `vim_reload_bitmaps(char const*, vim*)` | 60 | to port | asset files; never reached in a scenario |
| vsdk_skeleton | `skeleton::skeleton(char const*, char const*, bool, int, bool)` | 43 | to port | object life; runs |
| vsdk_skeleton | `vim::vim()` | 1 | to port | object life; runs |
| vsdk_stringpool | `StringPool::StringPool()` | 5 | to port | object life; runs |
| vsdk_stringpool | `StringPool::StringPool(char*, int, bool)` | 1 | to port | object life; runs |
| vsdk_stringpool | `StringPool::StringPool(int)` | 1 | to port | object life; runs |
| vsdk_stringpool | `StringPool::~StringPool()` | 1 | to port | object life; runs |
| vsdk_timestamp | `GameTimer::GameTimer()` | 2 | to port | object life; runs |
| vsdk_timestamp | `RealtimeTimer::RealtimeTimer()` | 2 | to port | object life; runs |
| vsdk_ui_container | `ui_container::ui_container()` | 13 | to port | object life (the graph sees only script editor callers, but it ran in the coverage); runs |
| vsdk_unnamed_attached_lights_0x51fb10 | `_GLOBAL__sub_I_unnamed_attached_lights_0x51fb10.cpp` | 50 | to port | static data; runs |
| vsdk_unnamed_bezier_0x558a30 | `spline::spline(int, vector3 const*)` | 1 | to port | object life; runs |
| vsdk_unnamed_checkbox_0x553ba0 | `ui_checkbox::ui_checkbox()` | 12 | to port | object life (the graph sees only script editor callers, but it ran in the coverage); runs |
| vsdk_unnamed_ds_0x55bf90 | `_GLOBAL__sub_I_unnamed_ds_0x55bf90.cpp` | 66 | to port | static data; runs |
| vsdk_unnamed_exceptionhandler_0x5419a0 | `RecordExceptionInfo(_EXCEPTION_POINTERS*, char const*)` | 626 | to port | main loop; never reached in a scenario |
| vsdk_unnamed_exceptionhandler_0x5419a0 | `hprintf(void*, char const*, ...)` | 23 | to port | main loop; never reached in a scenario |
| vsdk_unnamed_gadget_0x52bfe0 | `ui_gadget::ui_gadget()` | 10 | to port | object life; runs |
| vsdk_unnamed_gadget_0x52bfe0 | `ui_state_bitmap::ui_state_bitmap()` | 4 | to port | object life; runs |
| vsdk_unnamed_gadget_0x52bfe0 | `ui_gadget::~ui_gadget()` | 1 | to port | object life; runs |
| vsdk_unnamed_gadget_0x52bfe0 | `ui_state_bitmap::~ui_state_bitmap()` | 1 | to port | object life; runs |
| vsdk_unnamed_gr_3d_0x50d9b0 | `cmd_far_min()` | 41 | to port | console; never reached in a scenario |
| vsdk_unnamed_gr_3d_0x50d9b0 | `cmd_far_max()` | 41 | to port | console; never reached in a scenario |
| vsdk_unnamed_gr_3d_0x50d9b0 | `cmd_zmult()` | 41 | to port | console; never reached in a scenario |
| vsdk_unnamed_gr_3d_0x50d9b0 | `cmd_zmax()` | 41 | to port | console; never reached in a scenario |
| vsdk_unnamed_gr_3d_0x50d9b0 | `_GLOBAL__sub_I_unnamed_gr_3d_0x50d9b0.cpp` | 22 | to port | static data; runs |
| vsdk_unnamed_gr_3d_0x50d9b0 | `gr_light_desc::gr_light_desc()` | 1 | to port | object life; runs |
| vsdk_unnamed_gr_line_0x53e520 | `_GLOBAL__sub_I_unnamed_gr_line_0x53e520.cpp` | 5 | to port | static data; runs |
| vsdk_unnamed_inputbox_0x5521a0 | `ui_inputbox::ui_inputbox()` | 16 | to port | object life (the graph sees only script editor callers, but it ran in the coverage); runs |
| vsdk_unnamed_linefile_0x558340 | `LineFile::~LineFile()` | 16 | to port | object life; runs |
| vsdk_unnamed_linefile_0x558340 | `LineFile::LineFile()` | 4 | to port | object life; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::draw()` | 324 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::process(int)` | 254 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::scroll_page_down()` | 231 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::set_vscroll(int, bool)` | 217 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::snap_scroll_bottom(int)` | 204 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::scroll_page_up()` | 167 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::add_entry(char const*, int, int, int, int)` | 161 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::snap_scroll_top(int)` | 158 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::scroll_line_up()` | 143 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::sync_scrollbars()` | 111 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::scroll_line_down()` | 97 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::select_next()` | 95 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::remove_entry(ui_listbox_entry*)` | 92 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::select_prev()` | 88 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::relayout_dirty()` | 87 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_entry::wrap_text(int, int, int (*)(int, int))` | 83 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::create(ui_element*, int, int, int, int, int, int, int, int, bool)` | 83 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::select_page_down()` | 76 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::select_page_up()` | 67 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::select_by_text(char const*, bool)` | 61 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::clear()` | 50 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::entry_at(int, int, bool)` | 32 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::select_entry(ui_listbox_entry*, bool)` | 28 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::find_by_text(char const*)` | 28 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_entry::line_at_y_with_spacing(int)` | 27 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::recalc_content_size()` | 27 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_entry::line_at_y(int)` | 26 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::ui_listbox()` | 25 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_text_entry::set_text(char const*)` | 24 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_entry::line_at_y_or_none(int)` | 24 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::dtor()` | 23 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::entry_at_y(int)` | 18 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::entry_above(int)` | 17 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_entry::line_bottom(int)` | 16 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::scroll_right()` | 16 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::scroll_left()` | 16 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::is_entry_visible(ui_listbox_entry*)` | 15 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_entry::line_top(int)` | 14 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::layout_entry(ui_listbox_entry*, int)` | 14 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::is_entry_fully_visible(ui_listbox_entry*)` | 14 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::set_hscroll(int)` | 14 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_text_entry::ui_listbox_text_entry()` | 9 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::update_vscrollbar()` | 7 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::update_hscrollbar()` | 7 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_entry::ui_listbox_entry()` | 7 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::get_view_width()` | 5 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::get_view_height()` | 5 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::get_content_height()` | 2 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::get_content_width()` | 2 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_entry::set_text(char const*)` | 2 | to port | listbox; never reached in a scenario |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::get_selected()` | 2 | to port | listbox; runs |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_entry::~ui_listbox_entry()` | 1 | to port | listbox; runs |
| vsdk_unnamed_mouse_0x500a30 | `_GLOBAL__sub_I_unnamed_mouse_0x500a30.cpp` | 14 | to port | static data; runs |
| vsdk_unnamed_movement_0x531d20 | `cmd_movement_vel_change()` | 53 | to port | console; runs |
| vsdk_unnamed_movement_0x531d20 | `_GLOBAL__sub_I_unnamed_movement_0x531d20.cpp` | 5 | to port | static data; runs |
| vsdk_unnamed_movie_0x5172f0 | `movie_blit_frame(BINK*)` | 225 | to port | host (movies); runs |
| vsdk_unnamed_movie_0x5172f0 | `movie_play(char const*)` | 73 | to port | host (movies); runs |
| vsdk_unnamed_os_0x530b90 | `cmd_sysinfo()` | 28 | to port | console; never reached in a scenario |
| vsdk_unnamed_os_0x530b90 | `_GLOBAL__sub_I_unnamed_os_0x530b90.cpp` | 5 | to port | static data; runs |
| vsdk_unnamed_quaternion_0x5225b0 | `quaternion::quaternion(matrix const*)` | 207 | to port | object life; runs |
| vsdk_unnamed_quaternion_0x5225b0 | `quaternion::quaternion(matrix const&)` | 204 | to port | object life; runs |
| vsdk_unnamed_snd_0x5204c0 | `sounds_parse_table()` | 44 | to port | tables; runs |
| vsdk_unnamed_snd_0x5204c0 | `snd_file_exists(char const*)` | 26 | to port | small rest (the graph sees only harness callers, but it ran in the coverage); runs |
| vsdk_unnamed_snd_0x5204c0 | `_GLOBAL__sub_I_unnamed_snd_0x5204c0.cpp` | 9 | to port | static data; runs |
| vsdk_unnamed_snd_0x5204c0 | `__dtor_cmdline_param_nosound` | 2 | to port | static data; runs |
| vsdk_unnamed_sound_emitter_0x546150 | `_GLOBAL__sub_I_unnamed_sound_emitter_0x546150.cpp` | 19 | to port | static data; runs |
| vsdk_unnamed_string_0x5566e0 | `TextBuffer::TextBuffer(char*, int, int)` | 35 | to port | object life; never reached in a scenario |
| vsdk_unnamed_string_0x5566e0 | `TextBuffer_printf(TextBuffer*, char const*, ...)` | 18 | to port | small rest; never reached in a scenario |
| vsdk_unnamed_string_0x5566e0 | `TextBuffer::~TextBuffer()` | 7 | to port | object life; never reached in a scenario |
| vsdk_unnamed_ui_button_0x526940 | `ui_button::ui_button()` | 45 | to port | object life; runs |
| vsdk_unnamed_ui_element_0x542cd0 | `ui_element::~ui_element()` | 12 | to port | object life; runs |
| vsdk_unnamed_ui_element_0x542cd0 | `ui_element::ui_element()` | 8 | to port | object life; runs |
| vsdk_unnamed_ui_manager_0x52f570 | `_GLOBAL__sub_I_unnamed_ui_manager_0x52f570.cpp` | 8 | to port | static data; runs |
| vsdk_unnamed_ui_manager_0x52f570 | `__dtor_ui_window_sentinel` | 2 | to port | static data; runs |
| vsdk_unnamed_ui_slider_0x55e040 | `ui_slider_base::ui_slider_base()` | 15 | to port | object life; runs |
| vsdk_unnamed_ui_slider_0x55e040 | `ui_tooltip::~ui_tooltip()` | 1 | to port | object life; runs |
| vsdk_unnamed_ui_static_0x527e20 | `ui_static::ui_static()` | 15 | to port | object life; runs |
| vsdk_unnamed_vfile_0x5128b0 | `_GLOBAL__sub_I_unnamed_vfile_0x5128b0.cpp` | 17 | to port | static data; runs |
| vsdk_unnamed_vfile_0x5128b0 | `File::File()` | 4 | to port | object life; runs |
| vsdk_unnamed_vfile_0x5128b0 | `FileReader::FileReader()` | 3 | to port | object life; runs |
| vsdk_unnamed_vfile_0x5128b0 | `File::~File()` | 3 | to port | object life; runs |
| vsdk_unnamed_vfile_0x5128b0 | `__dtor_file_string_pool` | 2 | to port | static data; runs |
| vsdk_unnamed_vfx_mesh_0x562a30 | `vfx_face_uv_anim::relocate(char*)` | 43 | to port | asset files; runs |
| vsdk_unnamed_vfx_mesh_0x562a30 | `_GLOBAL__sub_I_unnamed_vfx_mesh_0x562a30.cpp` | 5 | to port | static data; runs |
| vsdk_window | `ui_window::ui_window()` | 21 | to port | object life; runs |
| vsdk_window | `ui_window::~ui_window()` | 13 | to port | object life; runs |

### Ported (72)

| Unit | Function | Instructions | Answer | Module or reason |
|---|---|---|---|---|
| game_level_script_catacombs | `lsf_catacombs_boss_dead()` | 73 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_catacombs | `lsf_maindoor_open()` | 55 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_catacombs | `lsf_carados_cutscene()` | 51 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_catacombs | `lsf_ball1_used()` | 31 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_catacombs | `lsf_ball2_used()` | 31 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_catacombs | `lsf_catacombs_flag_statues_comment()` | 29 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_catacombs | `lsf_catacombs_flag_bones_comment()` | 29 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_catacombs | `ls_catacombs_sync_object_positions()` | 25 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_catacombs | `lsf_catacombs_flag_way_comment()` | 24 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_catacombs | `lsf_catacombs_flag_iona_comment()` | 24 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_catacombs | `ls_carados_intro_cs_end()` | 14 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ikaemosl2 | `ls_ikaemosbottomint2_jekhar_remark()` | 16 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ikaemosl2 | `ls_ikaemosbottomint2_titus_intro_cs_end()` | 12 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ikaemosl2 | `ls_ikaemosbottomint2_titus_death_cs_end()` | 8 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ikaemosu | `lsf_ikaemos_boss_killed()` | 67 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ikaemosu | `lsf_ikaemos_found_boss()` | 51 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ikaemosu | `ls_ikaemostopint_main_door()` | 46 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ikaemosu | `ls_ikaemos_pking_intro_cs_end()` | 9 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_iona_ext2 | `ls_ionaext02_rosalind_remark()` | 16 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_iona_ext2 | `ls_ionaext02_luminar_death_cs_end()` | 14 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_iona_ext2 | `ls_ionaext02_luminar_intro_cs_end()` | 10 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ionaext | `ls_ionaext_fade_place_party_frame()` | 77 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ionaext | `lsf_iona_ext_found_rosalind()` | 47 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ionaext | `lsf_iona_ext_flag_chick_cam()` | 43 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ionaext | `lsf_iona_ext_flag_wood_cam()` | 43 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ionaext | `lsf_iona_ext_flag_sweep()` | 30 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ionaext | `lsf_iona_ext_played_intro()` | 25 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ionaext | `ls_ionaext_rosl_intro_cs_end()` | 9 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_ionaext | `ls_ionaext_nar_iona_cs_end()` | 3 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_sewers | `ls_sewer_tb_intro_cs_end()` | 77 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_sewers | `lsf_sewer_flag_found_crate()` | 31 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_sewers | `lsf_sewers_flag_where_comment()` | 29 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_sewers | `lsf_sewers_flag_passage_comment()` | 29 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_sewers | `lsf_sewers_flag_smell_comment()` | 29 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_sewers | `lsf_sewers_flag_crate_comment()` | 29 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_sewers | `lsf_sewers_flag_different_comment()` | 29 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_sewers | `lsf_sewer_found_tb()` | 29 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_sewers | `lsf_sewers_flag_doll_comment()` | 28 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_sewers | `lsf_sewer_flag_scene_a()` | 24 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_level_script_sewers | `ls_sewer_create_avoid_spline()` | 17 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_player | `party_lists_atexit_cleanup()` | 27 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_meshes(s3d_level*, lobj*, File*)` | 409 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_alloc_level_arrays(s3d_level*)` | 218 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_geometry(s3d_level*, s3d_geometry*, File*)` | 212 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_header(s3d_level*, File*)` | 132 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_mesh_ref(File*, lobj*, lobj_face*)` | 118 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_textured_record(File*, s3d_textured_record*)` | 104 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_load_lightmap(s3d_level*, File*)` | 90 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_vis_set(s3d_level*, s3d_vis_set*, File*)` | 85 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_light(s3d_light*, File*)` | 84 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_door(s3d_level*, File*, door_info*)` | 75 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_mark_alpha_meshes(s3d_level*)` | 71 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_navpoint(s3d_level*, s3d_navpoint*, File*)` | 68 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_named_path(s3d_level*, s3d_named_path*, File*)` | 68 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_vertex_set(s3d_level*, s3d_vertex_set*, File*)` | 62 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_boxes(File*, s3d_box*, unsigned int)` | 52 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_faces(File*, s3d_face*, int)` | 50 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_box(File*, s3d_box*)` | 39 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_texture_names(s3d_level*, File*)` | 35 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_color_record(File*, s3d_color_record*)` | 35 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_face(File*, s3d_face*)` | 34 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_load_textures(s3d_level*)` | 33 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_mesh_refs(File*, lobj*, lobj_face*, unsigned int)` | 32 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_read_textured_records(File*, s3d_textured_record*, unsigned int)` | 30 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_s3d | `s3d_level_clear(s3d_level*)` | 3 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_unnamed_ai_think_0x4b5140 | `qsort_cmp_float_field4(void const*, void const*)` | 6 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_unnamed_tentacle_beast_0x4c6480 | `exp_tentacle_drop(tentacle_info*, char const*)` | 118 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_unnamed_tentacle_beast_0x4c6480 | `exp_tentacle_put_down(Character*, float)` | 102 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_unnamed_tentacle_beast_0x4c6480 | `exp_tentacle_on()` | 53 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_unnamed_tentacle_beast_0x4c6480 | `exp_tentacle_hold_tick(Character*, int)` | 41 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| game_unnamed_tentacle_beast_0x4c6480 | `exp_tentacle_trace(char const*, ...)` | 22 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |
| vsdk_matrix | `matrix43::matrix43(matrix const&)` | 21 | ported | its callers are in Rust now (live in the plain build, no live referrer here) |

### Dead (327)

| Unit | Function | Instructions | Answer | Module or reason |
|---|---|---|---|---|
| game_conversation | `conversation_speaker::release()` | 1 | dead | no live caller in either build |
| game_unnamed_cutscene_script_0x4ed050 | `cutscene_script_rewind_actors()` | 92 | dead | only the script editor leads to it |
| game_unnamed_decals_0x4bbe80 | `s3d_geom_block::~s3d_geom_block()` | 17 | dead | no live caller in either build |
| game_unnamed_fx_0x489c40 | `fx_link_hook(effect_object*, Character*)` | 1 | dead | no live caller in either build |
| game_unnamed_goals_doors_0x475180 | `mp_handle_new_mon(unsigned char*, void*)` | 33 | dead | only multiplayer leads to it |
| game_unnamed_level_complete_0x4b0960 | `mp_level_find_boss()` | 294 | dead | only multiplayer leads to it |
| game_unnamed_level_complete_0x4b0960 | `mp_level_complete_check()` | 19 | dead | only multiplayer leads to it |
| game_unnamed_states_0x431870 | `loadgame_debug_hook(char const*)` | 1 | dead | no live caller in either build |
| game_unnamed_worldmap_automap_0x42f1e0 | `pxo_login_step()` | 64 | dead | only multiplayer leads to it |
| game_unnamed_worldmap_automap_0x42f1e0 | `pxo_read_login()` | 33 | dead | only multiplayer leads to it |
| vsdk_character | `ca_vertex_weights::ca_vertex_weights()` | 2 | dead | no live caller in either build |
| vsdk_character | `ca_vertex_weights::~ca_vertex_weights()` | 1 | dead | no live caller in either build |
| vsdk_cmdline | `cmdline_get_unclaimed_arg(int)` | 21 | dead | no live caller in either build |
| vsdk_cmdline | `cmdline_reparse(char*, bool)` | 13 | dead | no live caller in either build |
| vsdk_cmdline | `CmdLineParam::get_arg_float()` | 6 | dead | no live caller in either build |
| vsdk_cmdline | `CmdLineParam::get_arg()` | 2 | dead | no live caller in either build |
| vsdk_frametime | `frametime_get_limits(float*, float*)` | 9 | dead | no live caller in either build |
| vsdk_frametime | `frametime_unlimit()` | 7 | dead | no live caller in either build |
| vsdk_frametime | `decrease_frametime_pause_counter()` | 7 | dead | no live caller in either build |
| vsdk_frametime | `frametime_set_divisor(float)` | 2 | dead | no live caller in either build |
| vsdk_frametime | `frametime_get_divisor()` | 2 | dead | no live caller in either build |
| vsdk_frametime | `increase_frametime_pause_counter()` | 2 | dead | no live caller in either build |
| vsdk_gr | `gr_circle(int, int, int, gr::Mode)` | 129 | dead | no live caller in either build |
| vsdk_gr | `gr_init_context(HWND__*)` | 17 | dead | no live caller in either build |
| vsdk_gr | `gr_finish()` | 6 | dead | no live caller in either build |
| vsdk_gr | `gr_flush_pipeline()` | 6 | dead | no live caller in either build |
| vsdk_gr | `gr::Mode::Mode(unsigned int)` | 2 | dead | no live caller in either build |
| vsdk_gr | `gr_set_aspect(float)` | 2 | dead | no live caller in either build |
| vsdk_gr | `gr_stub_ret_false_508060()` | 2 | dead | no live caller in either build |
| vsdk_gr | `gr_stub_ret0_508070()` | 2 | dead | no live caller in either build |
| vsdk_gr | `gr_stub_ret_507fa0()` | 1 | dead | no live caller in either build |
| vsdk_gr | `gr_stub_ret_508080()` | 1 | dead | no live caller in either build |
| vsdk_gr_font | `gr_fit_string_String(String&, int, int)` | 164 | dead | no live caller in either build |
| vsdk_gr_font | `gr_string_at_text_pos(char const*, int, gr::Mode)` | 10 | dead | no live caller in either build |
| vsdk_matrix | `matrix::matrix(float, float, float, float, float, float)` | 1 | dead | no live caller in either build |
| vsdk_matrix | `matrix::matrix(vector3 const&, float)` | 1 | dead | no live caller in either build |
| vsdk_memory | `mem_report_line(char const*, char const*, ...)` | 69 | dead | no live caller in either build |
| vsdk_memory | `mem_report_open(char const*)` | 12 | dead | no live caller in either build |
| vsdk_memory | `mem_report_close()` | 8 | dead | no live caller in either build |
| vsdk_memory | `mem_report_unindent()` | 7 | dead | no live caller in either build |
| vsdk_memory | `mem_report_indent()` | 2 | dead | no live caller in either build |
| vsdk_memory | `mem_report_is_verbose()` | 2 | dead | no live caller in either build |
| vsdk_norlsallocpool | `NoRlsAllocPool::Grow(void*, int)` | 81 | dead | no live caller in either build |
| vsdk_norlsallocpool | `NoRlsAllocPool::AllocZeroed(int)` | 62 | dead | no live caller in either build |
| vsdk_norlsallocpool | `NoRlsAllocPool::GetUsed()` | 14 | dead | no live caller in either build |
| vsdk_norlsallocpool | `NoRlsAllocPool::GetUsed_thunk()` | 14 | dead | no live caller in either build |
| vsdk_norlsallocpool | `NoRlsAllocPool::SetOffset(int)` | 10 | dead | no live caller in either build |
| vsdk_parse | `vector3_to_string(vector3 const*, int)` | 90 | dead | no live caller in either build |
| vsdk_parse | `matrix3_to_string(matrix const*, int)` | 83 | dead | no live caller in either build |
| vsdk_parse | `TextFile::TextFile(char const*, int)` | 22 | dead | no live caller in either build |
| vsdk_parse | `bool_to_String(bool)` | 14 | dead | no live caller in either build |
| vsdk_plainstring | `format_indented_column(char*, int, int, char const*, char const*, ...)` | 60 | dead | no live caller in either build |
| vsdk_plainstring | `format_indented_column_b(char*, int, int, char const*, char const*, ...)` | 59 | dead | no live caller in either build |
| vsdk_registry | `os_registry_delete(char const*, char const*)` | 59 | dead | no live caller in either build |
| vsdk_registry | `os_registry_read_String(char const*, char const*, String*)` | 17 | dead | no live caller in either build |
| vsdk_registry | `os_registry_read_int(char const*, char const*, int*, int)` | 17 | dead | no live caller in either build |
| vsdk_registry | `os_registry_write_binary_int(char const*, char const*, int)` | 8 | dead | no live caller in either build |
| vsdk_skeleton | `vim_write_cache(vim*, char const*, int)` | 51 | dead | no live caller in either build |
| vsdk_skeleton | `skeleton::skeleton()` | 15 | dead | no live caller in either build |
| vsdk_skeleton | `vim_header::vim_header()` | 1 | dead | no live caller in either build |
| vsdk_stringpool | `StringPool::GetRemaining()` | 3 | dead | no live caller in either build |
| vsdk_stringpool | `StringPool::GetBuffer()` | 2 | dead | no live caller in either build |
| vsdk_timer | `timer_tsc_to_seconds(int)` | 7 | dead | no live caller in either build |
| vsdk_unnamed_attached_lights_0x51fb10 | `attached_light_create_b(vector3 const*, float, float, float, float, float, float, float, float, bool)` | 134 | dead | no live caller in either build |
| vsdk_unnamed_bezier_0x558a30 | `bezier4::eval(vector3*, float)` | 154 | dead | no live caller in either build |
| vsdk_unnamed_bezier_0x558a30 | `bezier::bezier()` | 56 | dead | no live caller in either build |
| vsdk_unnamed_bezier_0x558a30 | `bezier::set_points_array(int, vector3 const*)` | 39 | dead | no live caller in either build |
| vsdk_unnamed_bezier_0x558a30 | `bezier_bernstein3(int, float)` | 36 | dead | no live caller in either build |
| vsdk_unnamed_bezier_0x558a30 | `bezier4::bezier4(vector3 const*, vector3 const*, vector3 const*, vector3 const*)` | 35 | dead | no live caller in either build |
| vsdk_unnamed_bezier_0x558a30 | `bezier4::bezier4()` | 8 | dead | no live caller in either build |
| vsdk_unnamed_bezier_0x558a30 | `bezier::bezier(int, vector3**)` | 1 | dead | no live caller in either build |
| vsdk_unnamed_bezier_0x558a30 | `spline::spline()` | 1 | dead | no live caller in either build |
| vsdk_unnamed_bitarray_0x55bd80 | `BitArray::all_equal(unsigned int, bool)` | 47 | dead | no live caller in either build |
| vsdk_unnamed_bitarray_0x55bd80 | `BitArray::alloc(int, bool)` | 24 | dead | no live caller in either build |
| vsdk_unnamed_bitarray_0x55bd80 | `BitArray::alloc_from_pool(NoRlsAllocPool*, int)` | 22 | dead | no live caller in either build |
| vsdk_unnamed_bitarray_0x55bd80 | `BitArray::set(int, int)` | 18 | dead | no live caller in either build |
| vsdk_unnamed_bitarray_0x55bd80 | `BitArray::attach(void*, int)` | 6 | dead | no live caller in either build |
| vsdk_unnamed_bitarray_0x55bd80 | `BitArray::fill(bool)` | 5 | dead | no live caller in either build |
| vsdk_unnamed_bitarray_0x55bd80 | `BitArray::BitArray()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_bitarray_0x55bd80 | `BitArray::~BitArray()` | 1 | dead | no live caller in either build |
| vsdk_unnamed_clip_0x5590b0 | `bbox_transform(matrix*, vector3 const*, vector3*, vector3*, vector3*, vector3*)` | 114 | dead | no live caller in either build |
| vsdk_unnamed_clip_0x5590b0 | `bbox_silhouette_corners(vector3*, vector3 const*, vector3 const*, vector3 const*)` | 99 | dead | no live caller in either build |
| vsdk_unnamed_clip_0x5590b0 | `bbox_straddles_plane(vector3 const*, vector3 const*, plane*)` | 79 | dead | no live caller in either build |
| vsdk_unnamed_clip_0x5590b0 | `gr_classify_sphere_view(vector3 const*, float)` | 40 | dead | no live caller in either build |
| vsdk_unnamed_clip_0x5590b0 | `bbox_add_point(vector3*, vector3*, vector3 const*)` | 28 | dead | no live caller in either build |
| vsdk_unnamed_clip_0x5590b0 | `bbox_overlap(vector3 const*, vector3 const*, vector3 const*, vector3 const*)` | 21 | dead | no live caller in either build |
| vsdk_unnamed_clip_0x5590b0 | `bbox_union(vector3*, vector3*, vector3 const*, vector3 const*)` | 19 | dead | no live caller in either build |
| vsdk_unnamed_clip_0x5590b0 | `bbox_from_segment(vector3*, vector3*, ix_ray const*, float)` | 15 | dead | no live caller in either build |
| vsdk_unnamed_debug_stubs_0x531c10 | `debug_return_zero(int, char const*, int, unsigned char)` | 2 | dead | only multiplayer leads to it |
| vsdk_unnamed_debug_stubs_0x531c10 | `stricmp_wrapper(char const*, char const*)` | 1 | dead | no live caller in either build |
| vsdk_unnamed_debug_stubs_0x531c10 | `os_stub_ret_531c30()` | 1 | dead | no live caller in either build |
| vsdk_unnamed_debug_stubs_0x531c10 | `os_stub_ret_531c40()` | 1 | dead | no live caller in either build |
| vsdk_unnamed_debug_stubs_0x531c10 | `debug_noop_mp_frame()` | 1 | dead | only multiplayer leads to it |
| vsdk_unnamed_ds_0x55bf90 | `ds_pause(int)` | 40 | dead | no live caller in either build |
| vsdk_unnamed_ds_0x55bf90 | `ds_unpause(int)` | 38 | dead | no live caller in either build |
| vsdk_unnamed_ds_0x55bf90 | `ds_disable_3d_eax()` | 3 | dead | no live caller in either build |
| vsdk_unnamed_ds_0x55bf90 | `ds_get_direct_sound()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_eax_0x521e40 | `eax_set_decay_time(float)` | 25 | dead | no live caller in either build |
| vsdk_unnamed_eax_0x521e40 | `eax_is_reverb_muted()` | 3 | dead | no live caller in either build |
| vsdk_unnamed_eax_0x521e40 | `eax_stub_ret_m1()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `float_format_buf(char*, float, int)` | 247 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `fast_sqrt_tables_init()` | 54 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `frand_chance_in_n_tries(float, float)` | 33 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `float_to_int_round(float)` | 25 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `sqrt_abs(float)` | 24 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `fast_sqrt_refined(float)` | 22 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `fast_inv_sqrt(float)` | 13 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `fast_sqrt(float)` | 12 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `float_ptr_near_value(float const*, float)` | 8 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `float_ptrs_near_equal(float const*, float const*)` | 8 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `float_near_ptr_value(float, float const*)` | 7 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `float_ptr_not_near_equal_val(float const*, float)` | 7 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `float_ptrs_not_near_equal(float const*, float const*)` | 7 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `float_val_not_near_equal_ptr(float, float const*)` | 6 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `float_wrapper::set(float)` | 3 | dead | no live caller in either build |
| vsdk_unnamed_floatmath_0x542500 | `float_wrapper::get()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_gadget_0x52bfe0 | `ui_gadget::get_parent()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_gadget_0x52bfe0 | `ui_gadget::clear_hotspot()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_gadget_0x52bfe0 | `ui_gadget::get_hotspot()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_gadget_0x52bfe0 | `ui_state_bitmap::get_bitmap()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_gr_3d_0x50d9b0 | `gr_get_frustum_planes(plane*, unsigned char*)` | 177 | dead | no live caller in either build |
| vsdk_unnamed_gr_3d_0x50d9b0 | `gr_restore_3d_state()` | 174 | dead | no live caller in either build |
| vsdk_unnamed_gr_3d_0x50d9b0 | `gr_save_3d_state()` | 173 | dead | no live caller in either build |
| vsdk_unnamed_gr_3d_0x50d9b0 | `gr_cull_bounding_box_transformed(vector3 const*, matrix const*, vector3 const*, vector3 const*)` | 107 | dead | no live caller in either build |
| vsdk_unnamed_gr_3d_0x50d9b0 | `gr_light_record::read(File*)` | 90 | dead | no live caller in either build |
| vsdk_unnamed_gr_3d_0x50d9b0 | `gr_code_point(vector3 const*)` | 35 | dead | no live caller in either build |
| vsdk_unnamed_gr_3d_0x50d9b0 | `gr_get_normal_facing_dot(vector3 const*, vector3 const*)` | 35 | dead | no live caller in either build |
| vsdk_unnamed_gr_3d_0x50d9b0 | `gr_plane_faces_viewer(plane*)` | 24 | dead | no live caller in either build |
| vsdk_unnamed_gr_3d_0x50d9b0 | `gr_rotate_delta_vec(vector3*, vector3 const*)` | 13 | dead | no live caller in either build |
| vsdk_unnamed_gr_3d_0x50d9b0 | `gr_light_record::reset()` | 13 | dead | no live caller in either build |
| vsdk_unnamed_gr_line_0x53e520 | `gr_draw_sphere(vector3 const*, float, gr::Mode)` | 232 | dead | only the script editor leads to it |
| vsdk_unnamed_gr_line_0x53e520 | `gr_draw_arrow_3d(vector3 const*, matrix const*, vector3 const*, gr::Mode)` | 212 | dead | only the script editor leads to it |
| vsdk_unnamed_gr_line_0x53e520 | `gr_draw_arrow_3d_points(float, float, float, float, float, float, int, int, int)` | 180 | dead | no live caller in either build |
| vsdk_unnamed_gr_line_0x53e520 | `gr_draw_arrow_3d_between(float, float, float, float, float, float, int, int, int)` | 179 | dead | no live caller in either build |
| vsdk_unnamed_gr_line_0x53e520 | `gr_bitmap_3d_oriented_quad_facing(vector3 const*, matrix const*, float, gr::Mode)` | 176 | dead | no live caller in either build |
| vsdk_unnamed_gr_line_0x53e520 | `gr_draw_axes_3d(vector3 const*, matrix const*, float)` | 123 | dead | no live caller in either build |
| vsdk_unnamed_gr_line_0x53e520 | `gr_poly_project_to_screen(int, gr_vertex**, vector2*)` | 94 | dead | no live caller in either build |
| vsdk_unnamed_gr_line_0x53e520 | `gr_line_3d_points(float, float, float, float, float, float, int, int, int)` | 42 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_box_oriented_box_oriented(float const (*) [4], vector3 const*, vector3 const*, vector3 const*)` | 455 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_ray_quad(ix_ray*, vector3*, vector3*, vector3*, vector3*, vector3*, float*)` | 307 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_linesegment_sphere(vector3*, vector3 const*, vector3 const*, vector3 const*, float)` | 257 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_ray_parallelogram(ix_ray*, ix_ray*, vector3 const*, vector3*, float*)` | 256 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_ray_boundingbox(vector3 const*, vector3 const*, vector3 const*, vector3 const*, vector3*)` | 181 | dead | only the script editor leads to it |
| vsdk_unnamed_ix_0x53ac20 | `ix_line_line(plane const*, plane const*, ix_ray*)` | 173 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_linesegment_box_oriented(vector3 const*, matrix const*, vector3 const*, vector3 const*, vector3 const*, vector3*)` | 116 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_linesegment_sphere_chord_length(vector3 const*, vector3 const*, vector3 const*, float)` | 100 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_sphere_box_oriented(vector3 const*, float, vector3 const*, matrix const*, vector3 const*)` | 99 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_ray_sphere(vector3*, float*, ix_ray*, float, vector3 const*, float)` | 96 | dead | only the script editor leads to it |
| vsdk_unnamed_ix_0x53ac20 | `ix_point_sphere_tangent(vector3 const*, vector3 const*, float, float*, float*, float*)` | 95 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_ray_box_oriented(ix_ray*, vector3 const*, matrix const*, vector3 const*, vector3*)` | 92 | dead | only the script editor leads to it |
| vsdk_unnamed_ix_0x53ac20 | `ix_point_box_oriented(vector3 const*, vector3 const*, matrix const*, vector3 const*)` | 90 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_ray_plane_point_b(ix_ray*, plane*, vector3*)` | 77 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_sphere_plane_front(vector3 const*, vector3 const*, float, plane*, float*, vector3*)` | 70 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_ray_closest_point_t(vector3 const*, ix_ray*, vector3*)` | 67 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_linesegment_plane_t(ix_hit*, vector3 const*, vector3 const*, plane*)` | 63 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_ray_plane_point(ix_ray*, vector3**, plane*, vector3*, float*)` | 61 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_linesegment_triangle_front(ix_ray*, vector3**, plane*, vector3*, float*)` | 61 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_ray_plane_t(ix_ray*, plane*, float*)` | 54 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_linesegment_plane_front_t(vector3 const*, vector3 const*, plane*, float*)` | 43 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_sphere_boundingbox(vector3 const*, float, vector3 const*, vector3 const*)` | 30 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_boundingbox_boundingbox(vector3 const*, vector3 const*, vector3 const*, vector3 const*)` | 21 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_point_boundingbox(vector3 const*, vector3 const*, vector3 const*)` | 21 | dead | no live caller in either build |
| vsdk_unnamed_ix_0x53ac20 | `ix_sphere_sphere(vector3 const*, vector3 const*, float, float)` | 13 | dead | no live caller in either build |
| vsdk_unnamed_key_0x5093a0 | `key_get_shift_status()` | 35 | dead | no live caller in either build |
| vsdk_unnamed_key_0x5093a0 | `key_clear(int)` | 29 | dead | no live caller in either build |
| vsdk_unnamed_key_0x5093a0 | `key_putkey(int)` | 26 | dead | no live caller in either build |
| vsdk_unnamed_key_0x5093a0 | `key_get_release_count(int)` | 25 | dead | no live caller in either build |
| vsdk_unnamed_key_0x5093a0 | `key_is_modifier(int)` | 14 | dead | no live caller in either build |
| vsdk_unnamed_key_0x5093a0 | `key_getch()` | 11 | dead | no live caller in either build |
| vsdk_unnamed_key_0x5093a0 | `key_enable_debug_modifier()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_key_0x5093a0 | `key_disable_debug_modifier()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `lights_calc_point_specular_color(vector3 const*, vector3 const*, unsigned char*, unsigned char*, unsigned char*, float, float, bool)` | 367 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `lights_get_selected_info(int, vector3*, float*, float*, float*, float*, float*, bool*)` | 55 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `lights_debug_draw()` | 29 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_get_color(int, float*, float*, float*, float*)` | 23 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_set_color(int, float, float, float, float)` | 22 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_set_spot_dir(int, vector3 const*)` | 21 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_get_spot_dir(int, vector3*)` | 21 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_get_spot_angles(int, float*, float*)` | 21 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_set_radius(int, float, float)` | 19 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_set_enabled(int, bool)` | 17 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_set_pos(int, vector3 const*)` | 16 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_get_radius(int, float*, float*)` | 14 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_get_pos(int, vector3*)` | 13 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_set_dynamic(int, bool)` | 13 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_get_ambient(float*, float*, float*)` | 7 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_is_enabled(int)` | 7 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `lights_get_selected(int)` | 7 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `light_is_dynamic(int)` | 6 | dead | no live caller in either build |
| vsdk_unnamed_lights_0x51e070 | `lights_get_selection_count()` | 4 | dead | no live caller in either build |
| vsdk_unnamed_linefile_0x558340 | `LineFile_create(char const*, bool, int)` | 39 | dead | no live caller in either build |
| vsdk_unnamed_linefile_0x558340 | `LineFile::putc(char)` | 27 | dead | no live caller in either build |
| vsdk_unnamed_linefile_0x558340 | `LineFile_printf(LineFile*, char const*, ...)` | 18 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::set_vscroll_fraction(float, bool)` | 366 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::get_vscroll_fraction()` | 65 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::set_tooltip(char const*, int, int, int)` | 50 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::select_by_data(int, bool)` | 43 | dead | only dead units lead to it |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::remove_by_text(char const*)` | 38 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::set_hscroll_fraction(float, bool)` | 21 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::scroll_page_right()` | 12 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::is_entry_bottom_visible(ui_listbox_entry*)` | 10 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::get_hscroll_fraction()` | 10 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::scroll_page_left()` | 9 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::set_sorted(bool)` | 7 | dead | only the script editor leads to it |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::is_empty()` | 4 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_entry::set_indent(int)` | 3 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_entry::set_wrap_indent(int)` | 3 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_entry::set_line_spacing(int)` | 3 | dead | no live caller in either build |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox_entry::set_font(int)` | 3 | dead | only the script editor leads to it |
| vsdk_unnamed_listbox_0x52ca60 | `ui_listbox::clear_selection()` | 2 | dead | only the script editor leads to it |
| vsdk_unnamed_mouse_0x500a30 | `mouse_set_pos_xyz(int, int, int)` | 23 | dead | no live caller in either build |
| vsdk_unnamed_mouse_0x500a30 | `mouse_get_press_count(int)` | 8 | dead | no live caller in either build |
| vsdk_unnamed_mouse_0x500a30 | `mouse_get_release_count(int)` | 8 | dead | no live caller in either build |
| vsdk_unnamed_mouse_0x500a30 | `mouse_set_visible(bool)` | 3 | dead | no live caller in either build |
| vsdk_unnamed_mouse_0x500a30 | `mouse_is_hidden()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_mouse_0x500a30 | `mouse_set_hidden(bool)` | 2 | dead | no live caller in either build |
| vsdk_unnamed_mouse_0x500a30 | `mouse_keep_centered_enable()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_mouse_0x500a30 | `mouse_keep_centered_disable()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_os_0x530b90 | `os_clipboard_get_text(char*, int)` | 52 | dead | no live caller in either build |
| vsdk_unnamed_os_0x530b90 | `os_set_window_title(char const*)` | 11 | dead | no live caller in either build |
| vsdk_unnamed_os_0x530b90 | `os_stub_ret_530c40()` | 1 | dead | no live caller in either build |
| vsdk_unnamed_os_0x530b90 | `os_stub_ret_530c50()` | 1 | dead | no live caller in either build |
| vsdk_unnamed_os_0x531bf0 | `os_stub_ret_m1_531bf0()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_os_0x531bf0 | `os_stub_ret_m1_531c00()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_perlin_0x546d00 | `perlin_noise2(vector2)` | 111 | dead | no live caller in either build |
| vsdk_unnamed_perlin_0x546d00 | `perlin_noise1(float)` | 45 | dead | no live caller in either build |
| vsdk_unnamed_poly_clip_0x5519c0 | `polygon_clip_2d(int, vector2 const*, int, vector2*, vector2*, vector2**)` | 292 | dead | no live caller in either build |
| vsdk_unnamed_poly_clip_0x5519c0 | `sphere_intersects_plane_volume(vector3 const*, float, plane*, int, float)` | 41 | dead | no live caller in either build |
| vsdk_unnamed_poly_clip_0x5519c0 | `sphere_inside_plane_volume(vector3 const*, float, plane*, int, float)` | 40 | dead | no live caller in either build |
| vsdk_unnamed_poly_clip_0x5519c0 | `polygon_any_point_in_front(int, vector3 const*, plane const*)` | 29 | dead | no live caller in either build |
| vsdk_unnamed_poly_split_0x55f110 | `gr_poly_get_section(int, gr_multipass_vertex**, int, int, float*, float*, float*, float*)` | 182 | dead | only Direct3D or Glide leads to it |
| vsdk_unnamed_snd_0x5204c0 | `snd_estimate_file_duration(int)` | 71 | dead | no live caller in either build |
| vsdk_unnamed_snd_0x5204c0 | `snd_calc_duration(int)` | 63 | dead | no live caller in either build |
| vsdk_unnamed_snd_0x5204c0 | `snd_unload_all()` | 30 | dead | no live caller in either build |
| vsdk_unnamed_snd_0x5204c0 | `snd_get_duration(int)` | 11 | dead | no live caller in either build |
| vsdk_unnamed_snd_0x5204c0 | `snd_get_rolloff(int)` | 8 | dead | no live caller in either build |
| vsdk_unnamed_snd_0x5204c0 | `snd_get_group_volume(int)` | 4 | dead | no live caller in either build |
| vsdk_unnamed_snd_0x5204c0 | `snd_is_reverb_muted()` | 1 | dead | no live caller in either build |
| vsdk_unnamed_sound_emitter_0x546150 | `sound_emitters_close()` | 25 | dead | no live caller in either build |
| vsdk_unnamed_sound_emitter_0x546150 | `sound_emitters_delete_all()` | 22 | dead | no live caller in either build |
| vsdk_unnamed_sound_emitter_0x546150 | `sound_emitter_get_frequency(int)` | 8 | dead | no live caller in either build |
| vsdk_unnamed_sound_emitter_0x546150 | `sound_emitter_get_sound(int)` | 8 | dead | only the script editor leads to it |
| vsdk_unnamed_sound_emitter_0x546150 | `sound_emitter_get_repeat_delay(int)` | 8 | dead | only the script editor leads to it |
| vsdk_unnamed_string_0x5566e0 | `String_from_vector3(vector3 const*, int)` | 240 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::format_bytes(int)` | 89 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::left(int) const` | 45 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::append_char(char)` | 45 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `operator+(String const&, char)` | 42 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::right(int) const` | 40 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `operator+(String const&, char const*)` | 40 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `operator+(char const*, String const&)` | 40 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::operator+=(String const&)` | 39 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::mid(int, int) const` | 37 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::substr(int, int) const` | 36 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `operator+(String const&, String const&)` | 35 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `operator+(char, String const&)` | 34 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::from_float(float, int)` | 20 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::operator+=(char const*)` | 19 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::from_int(int)` | 19 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::from_hex(int)` | 19 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::from_hex_b(int)` | 19 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::String(int)` | 5 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::String()` | 4 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::String(String const&)` | 4 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::String(char const*)` | 3 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::String(char)` | 2 | dead | no live caller in either build |
| vsdk_unnamed_string_0x5566e0 | `String::~String()` | 1 | dead | no live caller in either build |
| vsdk_unnamed_time_format_0x532660 | `time_format_hms(int, char*)` | 88 | dead | no live caller in either build |
| vsdk_unnamed_ui_button_0x526940 | `ui_button::was_left_clicked()` | 18 | dead | no live caller in either build |
| vsdk_unnamed_ui_button_0x526940 | `ui_button::set_repeats(bool)` | 11 | dead | no live caller in either build |
| vsdk_unnamed_ui_button_0x526940 | `ui_button::set_latched(bool)` | 7 | dead | only the script editor leads to it |
| vsdk_unnamed_ui_button_0x526940 | `ui_button::is_latched()` | 7 | dead | only the script editor leads to it |
| vsdk_unnamed_ui_button_0x526940 | `ui_button::was_double_clicked()` | 3 | dead | no live caller in either build |
| vsdk_unnamed_ui_button_0x526940 | `ui_button::toggle_latched()` | 2 | dead | only the script editor leads to it |
| vsdk_unnamed_ui_manager_0x52f570 | `ui_find_gadget_by_name(char const*)` | 30 | dead | no live caller in either build |
| vsdk_unnamed_ui_manager_0x52f570 | `ui_get_top_modal_window()` | 29 | dead | only the script editor leads to it |
| vsdk_unnamed_ui_manager_0x52f570 | `ui_destroy_all_windows()` | 14 | dead | no live caller in either build |
| vsdk_unnamed_ui_slider_0x55e040 | `ui_draw_sunken(int, int, int, int, Color*, int)` | 45 | dead | no live caller in either build |
| vsdk_unnamed_ui_slider_0x55e040 | `ui_slider::set_visible_count(int)` | 12 | dead | no live caller in either build |
| vsdk_unnamed_ui_slider_0x55e040 | `ui_slider::get_range()` | 7 | dead | no live caller in either build |
| vsdk_unnamed_ui_slider_0x55e040 | `ui_slider_base::get_count()` | 2 | dead | no live caller in either build |
| vsdk_unnamed_ui_slider_0x55e040 | `ui_slider_base::set_count(int)` | 2 | dead | no live caller in either build |
| vsdk_unnamed_ui_static_0x527e20 | `ui_static::set_text_offset(int, int)` | 6 | dead | no live caller in either build |
| vsdk_unnamed_ui_static_0x527e20 | `ui_static::set_justification(int, int)` | 3 | dead | no live caller in either build |
| vsdk_unnamed_vfile_0x5128b0 | `file_list_files(file_find_list*, char const*)` | 106 | dead | no live caller in either build |
| vsdk_unnamed_vfile_0x5128b0 | `file_delete_small_files(char const*, int)` | 73 | dead | only multiplayer leads to it |
| vsdk_unnamed_vfile_0x5128b0 | `file_delete_all(int)` | 63 | dead | no live caller in either build |
| vsdk_unnamed_vfile_0x5128b0 | `file_get_path_string(int)` | 33 | dead | no live caller in either build |
| vsdk_unnamed_vfile_0x5128b0 | `file_get_dir_string(int)` | 20 | dead | no live caller in either build |
| vsdk_unnamed_vfile_0x5128b0 | `file_dir_exists(char const*)` | 18 | dead | no live caller in either build |
| vsdk_unnamed_vfile_0x5128b0 | `file_get_dir(int, char*)` | 12 | dead | no live caller in either build |
| vsdk_unnamed_vfile_0x5128b0 | `file_getcwd(char*, int)` | 1 | dead | no live caller in either build |
| vsdk_unnamed_vfile_array_0x544e50 | `file_read_int_array(File*, int*, int)` | 30 | dead | no live caller in either build |
| vsdk_unnamed_vfile_array_0x544e50 | `file_write_int_array(File*, int const*, int)` | 28 | dead | no live caller in either build |
| vsdk_unnamed_vfx_0x536950 | `vfx_base::vfx_base()` | 1 | dead | no live caller in either build |
| vsdk_unnamed_vfx_channel_0x55b440 | `vfx_channel::clear()` | 3 | dead | no live caller in either build |
| vsdk_unnamed_vfx_channel_0x55b440 | `vfx_channel::vfx_channel()` | 3 | dead | no live caller in either build |
| vsdk_unnamed_vfx_emitter_0x55ff00 | `fx_recb0::render_d3d(vfx_emitter_desc*, float)` | 576 | dead | no live caller in either build |
| vsdk_unnamed_vfx_material_0x564d70 | `vfx_material::vfx_material()` | 13 | dead | no live caller in either build |
| vsdk_unnamed_vfx_material_0x564d70 | `vfx_material::reset()` | 13 | dead | no live caller in either build |
| vsdk_unnamed_vfx_material_0x564d70 | `vfx_zero_record18::vfx_zero_record18()` | 4 | dead | no live caller in either build |
| vsdk_unnamed_vfx_material_0x564d70 | `vfx_ptr_pair::vfx_ptr_pair()` | 3 | dead | no live caller in either build |
| vsdk_unnamed_vfx_material_0x564d70 | `vfx_stub_564f10()` | 1 | dead | no live caller in either build |
| vsdk_unnamed_vfx_material_0x564d70 | `vfx_stub_5653f0()` | 1 | dead | no live caller in either build |
| vsdk_unnamed_vif_0x5329f0 | `vif_min_nonzero_float(vif_curve const*)` | 56 | dead | no live caller in either build |
| vsdk_unnamed_vif_0x5329f0 | `vif_stub_ret_533c60()` | 1 | dead | no live caller in either build |
| vsdk_window | `ui_window::parse_inputbox(TextFile*, ui_element*)` | 401 | dead | no live caller in either build |
| vsdk_window | `ui_window::parse_button(TextFile*, ui_element*)` | 364 | dead | no live caller in either build |
| vsdk_window | `ui_window::parse_slider(TextFile*, ui_element*)` | 347 | dead | no live caller in either build |
| vsdk_window | `ui_window::parse_static(TextFile*, ui_element*)` | 326 | dead | no live caller in either build |
| vsdk_window | `ui_window::load_table(char const*, int)` | 326 | dead | no live caller in either build |
| vsdk_window | `ui_window::parse_listbox(TextFile*, ui_element*)` | 324 | dead | no live caller in either build |
| vsdk_window | `ui_window::parse_checkbox(TextFile*, ui_element*)` | 307 | dead | no live caller in either build |
| vsdk_window | `ui_window::parse_container(TextFile*, ui_element*)` | 307 | dead | no live caller in either build |
| vsdk_window | `ui_window::parse_radio_button(TextFile*, ui_element*)` | 274 | dead | no live caller in either build |
| vsdk_window | `ui_window::parse_hotkey(TextFile*)` | 79 | dead | no live caller in either build |
| vsdk_window | `ui_window::set_tooltip(char const*, int, int, int, int)` | 42 | dead | no live caller in either build |
| vsdk_window | `ui_window::load_mask_bitmap(char const*)` | 39 | dead | no live caller in either build |
| vsdk_window | `ui_window::load_background_bitmap(char const*)` | 33 | dead | no live caller in either build |
| vsdk_window | `ui_window::is_shown()` | 32 | dead | only the script editor leads to it |
| vsdk_window | `ui_window::find_gadget_by_name(char const*)` | 28 | dead | no live caller in either build |
| vsdk_window | `ui_window::set_mask_bitmap(int, char const*)` | 24 | dead | no live caller in either build |
| vsdk_window | `ui_window::find_gadget_by_id(int)` | 15 | dead | only the script editor leads to it |
| vsdk_window | `ui_window::set_background_bitmap(int, char const*)` | 11 | dead | no live caller in either build |
| vsdk_window | `ui_window::get_selected_gadget()` | 2 | dead | no live caller in either build |
| vsdk_window | `ui_window::get_mouse_over_gadget()` | 2 | dead | no live caller in either build |
| vsdk_window | `ui_stub_ret_52afe0()` | 1 | dead | no live caller in either build |
