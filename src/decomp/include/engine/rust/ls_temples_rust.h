// engine/rust/ls_temples_rust.h - Rust port round 6 (docs/future/rust-port.md, 2026-12-16): the palace and temple
// interior level scripts (game/level_script_lpalaceint.cpp, _lpalaceint02.cpp, _templeint2.cpp, _temple_inside.cpp)
// also written in Rust (src/rust/pathfinding, module ls_temples), for the 64-bit player build only. Not original
// source. Used only with RUST_LS_TEMPLES (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// The rename window (in each unit, under RUST_LS_TEMPLES): every function of the four units is defined as
// cpp_<name>, and the C++ bodies call each other as cpp_<name>, except that ls_lpalaceint_sneak_frame calls
// ls_lpalaceint_guard_in_group by its public name (the check build compares it there). modern/rust_ls_temples.cpp
// defines the public names: the level_script_table hooks of the four rows (init, frame, leave, use, action as each row
// has them), goto_credits (new_mainmenu.cpp calls it) and ls_lpalaceint_guard_in_group. Each forwards to the Rust
// export rs_ls_temples_<name>, or with RUST_LS_TEMPLES_CHECK runs the C++ (trace-only) or both sides (compared:
// guard_in_group and ls_templeint_action).
//
// The function-local static timer of ls_lpalaceint_sneak_frame (0x257ea08 in the original) is a file-scope global
// ls_lpalaceint_sneak_frame_timer under RUST_LS_TEMPLES, so the Rust and the C++ share it (GameTimer's constructor
// only stores -1, so constructing it at start-up instead of at the first call changes nothing).
//
// The globals stay C++'s; the Rust reaches the units' own by their plain names. Everything else (the game's functions,
// members and the fields of other units' objects) goes through the extern "C" shims ls_temples_cb_* of the glue.
#ifndef ENGINE_RUST_LS_TEMPLES_RUST_H
#define ENGINE_RUST_LS_TEMPLES_RUST_H

struct Character;
struct dialogue_action;

// The public name sneak_frame calls (defined in modern/rust_ls_temples.cpp).
bool ls_lpalaceint_guard_in_group(Character *c, bool upper);

// The C++ reference bodies the glue calls (the units under RUST_LS_TEMPLES).
void cpp_ls_lpalaceint_init();
void cpp_ls_lpalaceint_frame();
bool cpp_ls_lpalaceint_guard_in_group(Character *c, bool upper);
void cpp_ls_lpalaceint_action(dialogue_action *action);
char cpp_ls_lpalaceint_use(const char *name);
void cpp_ls_lpalaceint02_init();
void cpp_ls_lpalaceint02_frame();
void cpp_ls_lpalaceint02_leave();
char cpp_ls_lpalaceint02_use(const char *name);
void cpp_ls_templeint2_init();
void cpp_ls_templeint2_frame();
char cpp_ls_templeint2_use(const char *name);
void cpp_goto_credits();
void cpp_ls_templeint_init();
void cpp_ls_templeint_frame();
void cpp_ls_templeint_action(dialogue_action *action);
char cpp_ls_templeint_use(const char *name);

// The Rust exports (src/rust/pathfinding/src/ls_temples.rs).
#define RS_LT_FUNCTIONS 43
#define RS_LT_COUNTERS 44
extern "C" {
void rs_ls_temples_lpalaceint_init();
void rs_ls_temples_lpalaceint_frame();
bool rs_ls_temples_lpalaceint_guard_in_group(Character *c, bool upper);
void rs_ls_temples_lpalaceint_action(dialogue_action *action);
char rs_ls_temples_lpalaceint_use(const char *name);
void rs_ls_temples_lpalaceint02_init();
void rs_ls_temples_lpalaceint02_frame();
void rs_ls_temples_lpalaceint02_leave();
char rs_ls_temples_lpalaceint02_use(const char *name);
void rs_ls_temples_templeint2_init();
void rs_ls_temples_templeint2_frame();
char rs_ls_temples_templeint2_use(const char *name);
void rs_ls_temples_goto_credits();
void rs_ls_temples_templeint_init();
void rs_ls_temples_templeint_frame();
void rs_ls_temples_templeint_action(dialogue_action *action);
char rs_ls_temples_templeint_use(const char *name);
extern unsigned long long rs_ls_temples_counters[RS_LT_COUNTERS];
}

#endif // ENGINE_RUST_LS_TEMPLES_RUST_H
