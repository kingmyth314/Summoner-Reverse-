// engine/rust/ls_wolong_rust.h - Rust port round 6 (docs/future/rust-port.md, 2026-12-16): the Wolong, Liangshan and
// Jade Temple level scripts (game/level_script_wolong.cpp, level_script_wolong2.cpp, level_script_wolong_caverns.cpp,
// level_script_liangshan.cpp, level_script_jadetemple.cpp) also written in Rust (src/rust/pathfinding, module
// ls_wolong), for the 64-bit player build only. Not original source. Used only with RUST_LS_WOLONG
// (tools/link-build.mjs --rust / --rust-check, clang x64). Notes: src/rust/notes/ls_wolong.md.
//
// The rename window (in each unit, under RUST_LS_WOLONG): every ported function of the unit is defined as
// cpp_<name>, and the C++ bodies call each other (and pass their cutscene ends) as cpp_<name>. modern/rust_ls_wolong.cpp
// defines the public names: the level_script_table hooks (init, frame, use, action of each level). Each forwards to
// the Rust export rs_ls_wolong_<name>, or with RUST_LS_WOLONG_CHECK runs the C++ alone (every function is trace-only:
// they change the world).
//
// The globals stay C++'s; the Rust reaches them by their plain names. The C++ functions the Rust calls go through the
// extern "C" shims rs_ls_wolong_cb_* of modern/rust_ls_wolong.cpp.
#ifndef ENGINE_RUST_LS_WOLONG_RUST_H
#define ENGINE_RUST_LS_WOLONG_RUST_H

struct dialogue_action;

// The C++ reference bodies (the units under RUST_LS_WOLONG): the hooks and the cutscene ends (the trace test calls
// them; the other functions are reached through them).
void cpp_ls_wolong_init();
void cpp_ls_wolong_frame();
char cpp_ls_wolong_use(const char *name);
void cpp_ls_wolong_action(dialogue_action *action);
void cpp_ls_wolong2_init();
void cpp_ls_wolong2_frame();
void cpp_ls_wolong2_action(dialogue_action *action);
char cpp_ls_wolong2_use(const char *name);
void cpp_ls_wolong2_pijian_death_cs_end();
void cpp_ls_wolong2_pijian_intro_cs_end();
void cpp_ls_wolongcaverns_init();
void cpp_ls_wolongcaverns_frame();
void cpp_ls_wolongcaverns_action(dialogue_action *action);
char cpp_ls_wolongcaverns_use(const char *name);
void cpp_ls_liangshan_init();
void cpp_ls_liangshan_frame();
void cpp_ls_liangshan_action(dialogue_action *action);
char cpp_ls_liangshan_use(const char *name);
void cpp_ls_liangshan_serp_phnx_intro_cs_end();
void cpp_ls_jadetemple_init();
void cpp_ls_jadetemple_frame();
void cpp_ls_jadetemple_action(dialogue_action *action);
void cpp_ls_jadetemple_tiger_ghost_intro_cs_end();
void cpp_ls_jadetemple_murod_intro_cs_end();
void cpp_ls_jadetemple_murod_trans_cs_end();
void cpp_ls_jadetemple_murod_death_cs_end();

// The Rust exports (src/rust/pathfinding/src/ls_wolong.rs and ls_wolong/*.rs).
#define RS_LSW_FUNCTIONS 63
#define RS_LSW_COUNTERS 65
extern "C" {
void rs_ls_wolong_ls_wolong_init();
void rs_ls_wolong_ls_wolong_frame();
char rs_ls_wolong_ls_wolong_use(const char *name);
void rs_ls_wolong_ls_wolong_action(dialogue_action *action);
void rs_ls_wolong_ls_wolong2_init();
void rs_ls_wolong_ls_wolong2_frame();
void rs_ls_wolong_ls_wolong2_action(dialogue_action *action);
char rs_ls_wolong_ls_wolong2_use(const char *name);
void rs_ls_wolong_ls_wolong2_pijian_death_cs_end();
void rs_ls_wolong_ls_wolong2_pijian_intro_cs_end();
void rs_ls_wolong_ls_wolongcaverns_init();
void rs_ls_wolong_ls_wolongcaverns_frame();
void rs_ls_wolong_ls_wolongcaverns_action(dialogue_action *action);
char rs_ls_wolong_ls_wolongcaverns_use(const char *name);
void rs_ls_wolong_ls_liangshan_init();
void rs_ls_wolong_ls_liangshan_frame();
void rs_ls_wolong_ls_liangshan_action(dialogue_action *action);
char rs_ls_wolong_ls_liangshan_use(const char *name);
void rs_ls_wolong_ls_liangshan_serp_phnx_intro_cs_end();
void rs_ls_wolong_ls_jadetemple_init();
void rs_ls_wolong_ls_jadetemple_frame();
void rs_ls_wolong_ls_jadetemple_action(dialogue_action *action);
void rs_ls_wolong_ls_jadetemple_tiger_ghost_intro_cs_end();
void rs_ls_wolong_ls_jadetemple_murod_intro_cs_end();
void rs_ls_wolong_ls_jadetemple_murod_trans_cs_end();
void rs_ls_wolong_ls_jadetemple_murod_death_cs_end();
extern unsigned long long rs_ls_wolong_counters[RS_LSW_COUNTERS];
}

#endif // ENGINE_RUST_LS_WOLONG_RUST_H
