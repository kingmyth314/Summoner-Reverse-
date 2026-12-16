// engine/rust/ls_world_rust.h - Rust port round 6 (docs/future/rust-port.md, 2026-12-16): the world map, random-level
// and Khosani level scripts (game/level_script_worldmap.cpp, _rand_forest01, _rand_hills01, _rand_forestnite1,
// _rand_desert, _khosanistrng, _khosanilab2) also written in Rust (src/rust/pathfinding, module ls_world), for the
// 64-bit player build only. Not original source. Used only with RUST_LS_WORLD (tools/link-build.mjs --rust /
// --rust-check, clang x64). Notes: src/rust/notes/ls_world.md.
//
// The rename windows (in the seven units, under RUST_LS_WORLD): every function is defined as cpp_<name>. The C++ bodies
// call each other as cpp_<name>, except the nine compared entries of the world map (the five navpoint searches, the
// encounter roll, the early, stage 4 and stage 9 pickers), which they call by their public names, so those calls go
// through modern/rust_ls_world.cpp. The glue defines the public names: the 16 level_script_table hooks, the two console
// commands and the nine entries. --rust: the Rust export rs_ls_world_<name>. Check build: the hooks and the console
// commands run the C++ only (trace-only); the nine entries run both sides and compare (outermost call only).
//
// The globals stay C++'s; the Rust reaches the units' own by their plain names, everything else through the extern "C"
// shims ls_world_cb_* of modern/rust_ls_world.cpp.
#ifndef ENGINE_RUST_LS_WORLD_RUST_H
#define ENGINE_RUST_LS_WORLD_RUST_H

struct navpoint;
struct dialogue_action;

// The compared entries' public names (also declared at the top of game/level_script_worldmap.cpp).
bool ls_worldmap1_roll_encounter();
void ls_worldmap1_pick_encounter_early();
void ls_worldmap1_pick_encounter_stage4();
void ls_worldmap1_pick_encounter_stage9();
navpoint *ls_worldmap1_nearest_hills_nav(float *out_dist);
navpoint *ls_worldmap1_nearest_forest_nav(float *out_dist);
navpoint *ls_worldmap1_nearest_grass_nav(float *out_dist);
navpoint *ls_worldmap1_nearest_desert_nav(float *out_dist);
navpoint *ls_worldmap1_nearest_orenian_nav(float *out_dist);
void cmd_iw();
void cmd_random_encounters();

// The C++ reference bodies (the units under RUST_LS_WORLD), in the Rust counters' order.
void cpp_ls_worldmap1_init();
void cpp_ls_worldmap1_setup_lenele();
void cpp_ls_worldmap1_setup_masad();
void cpp_ls_worldmap1_setup_iona();
void cpp_ls_worldmap1_setup_ikaemos();
void cpp_ls_worldmap1_setup_khosani();
void cpp_ls_worldmap1_setup_jadetemple();
void cpp_ls_worldmap1_setup_wolong();
void cpp_ls_worldmap1_setup_liangshan();
void cpp_ls_worldmap1_frame();
bool cpp_ls_worldmap1_roll_encounter();
void cpp_ls_worldmap1_pick_encounter_early();
navpoint *cpp_ls_worldmap1_nearest_hills_nav(float *out_dist);
navpoint *cpp_ls_worldmap1_nearest_forest_nav(float *out_dist);
navpoint *cpp_ls_worldmap1_nearest_grass_nav(float *out_dist);
void cpp_ls_worldmap1_pick_encounter_stage4();
void cpp_ls_worldmap1_pick_encounter_stage9();
navpoint *cpp_ls_worldmap1_nearest_desert_nav(float *out_dist);
navpoint *cpp_ls_worldmap1_nearest_orenian_nav(float *out_dist);
void cpp_ls_worldmap1_pick_encounter_stage15();
void cpp_ls_worldmap1_leave();
void cpp_cmd_iw();
void cpp_cmd_random_encounters();
void cpp_ls_rand_forest01_init();
void cpp_ls_rand_forest01_frame();
void cpp_ls_rand_forest01_serpent_intro_cs_end();
void cpp_ls_rand_forest01_serpent_dismount_cs_end();
void cpp_ls_rand_forest01_serpent_escape_cs_end();
void cpp_ls_rand_forest01_action(dialogue_action *action);
void cpp_ls_rand_hills01_init();
void cpp_ls_rand_hills01_frame();
void cpp_ls_rand_hills01_phoenix_intro_cs_end();
void cpp_ls_rand_hills01_phoenix_dismount_cs_end();
void cpp_ls_rand_hills01_phoenix_escape_cs_end();
void cpp_ls_rand_hills01_goto_khosanistrng();
void cpp_ls_rand_hills01_action(dialogue_action *action);
void cpp_ls_rand_forestnite1_init();
void cpp_ls_rand_forestnite1_frame();
void cpp_ls_rand_forestnite1_ghost_intro_cs_end();
void cpp_ls_rand_forestnite1_ghost_dismount_cs_end();
void cpp_ls_rand_forestnite1_ghost_escape_cs_end();
void cpp_ls_rand_desert_init();
void cpp_ls_khosanistrng_init();
void cpp_ls_khosanistrng_frame();
void cpp_lsf_khosani_strng_talked_to_portal();
void cpp_ls_khosanistrng_action(dialogue_action *action);
void cpp_ls_khosanilab2_init();
void cpp_ls_khosanilab2_frame();
void cpp_lsf_khosanilab2_flag_pyrulstart();
void cpp_ls_khosanilab2_pyrul_intro_cs_end();
void cpp_ls_khosanilab2_pyrul_death_cs_end();

// The Rust exports (src/rust/pathfinding/src/ls_world.rs and ls_world/*.rs), in the counters' order (C_* there).
#define RS_LW_FUNCTIONS 51
#define RS_LW_COUNTERS 54
extern "C" {
void rs_ls_world_worldmap1_init();
void rs_ls_world_worldmap1_setup_lenele();
void rs_ls_world_worldmap1_setup_masad();
void rs_ls_world_worldmap1_setup_iona();
void rs_ls_world_worldmap1_setup_ikaemos();
void rs_ls_world_worldmap1_setup_khosani();
void rs_ls_world_worldmap1_setup_jadetemple();
void rs_ls_world_worldmap1_setup_wolong();
void rs_ls_world_worldmap1_setup_liangshan();
void rs_ls_world_worldmap1_frame();
bool rs_ls_world_worldmap1_roll_encounter();
void rs_ls_world_worldmap1_pick_encounter_early();
navpoint *rs_ls_world_worldmap1_nearest_hills_nav(float *out_dist);
navpoint *rs_ls_world_worldmap1_nearest_forest_nav(float *out_dist);
navpoint *rs_ls_world_worldmap1_nearest_grass_nav(float *out_dist);
void rs_ls_world_worldmap1_pick_encounter_stage4();
void rs_ls_world_worldmap1_pick_encounter_stage9();
navpoint *rs_ls_world_worldmap1_nearest_desert_nav(float *out_dist);
navpoint *rs_ls_world_worldmap1_nearest_orenian_nav(float *out_dist);
void rs_ls_world_worldmap1_pick_encounter_stage15();
void rs_ls_world_worldmap1_leave();
void rs_ls_world_cmd_iw();
void rs_ls_world_cmd_random_encounters();
void rs_ls_world_rand_forest01_init();
void rs_ls_world_rand_forest01_frame();
void rs_ls_world_rand_forest01_serpent_intro_cs_end();
void rs_ls_world_rand_forest01_serpent_dismount_cs_end();
void rs_ls_world_rand_forest01_serpent_escape_cs_end();
void rs_ls_world_rand_forest01_action(dialogue_action *action);
void rs_ls_world_rand_hills01_init();
void rs_ls_world_rand_hills01_frame();
void rs_ls_world_rand_hills01_phoenix_intro_cs_end();
void rs_ls_world_rand_hills01_phoenix_dismount_cs_end();
void rs_ls_world_rand_hills01_phoenix_escape_cs_end();
void rs_ls_world_rand_hills01_goto_khosanistrng();
void rs_ls_world_rand_hills01_action(dialogue_action *action);
void rs_ls_world_rand_forestnite1_init();
void rs_ls_world_rand_forestnite1_frame();
void rs_ls_world_rand_forestnite1_ghost_intro_cs_end();
void rs_ls_world_rand_forestnite1_ghost_dismount_cs_end();
void rs_ls_world_rand_forestnite1_ghost_escape_cs_end();
void rs_ls_world_rand_desert_init();
void rs_ls_world_khosanistrng_init();
void rs_ls_world_khosanistrng_frame();
void rs_ls_world_khosanistrng_talked_to_portal();
void rs_ls_world_khosanistrng_action(dialogue_action *action);
void rs_ls_world_khosanilab2_init();
void rs_ls_world_khosanilab2_frame();
void rs_ls_world_khosanilab2_flag_pyrulstart();
void rs_ls_world_khosanilab2_pyrul_intro_cs_end();
void rs_ls_world_khosanilab2_pyrul_death_cs_end();
extern unsigned long long rs_ls_world_counters[RS_LW_COUNTERS];
}

#endif // ENGINE_RUST_LS_WORLD_RUST_H
