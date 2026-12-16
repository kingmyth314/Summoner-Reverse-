// engine/rust/khosani_lab_rust.h - Rust port round 1 (docs/future/rust-port.md, 2026-12-13): the level script of the
// Khosani laboratory (game/level_script_khosani_lab.cpp) also written in Rust (src/rust/pathfinding, module
// khosani_lab), for the 64-bit player build only. Not original source. Used only with RUST_KHOSANI_LAB
// (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// The rename window (in the unit, under RUST_KHOSANI_LAB): every function of the unit is defined as cpp_<name>, and the
// C++ bodies call each other as cpp_<name>, except that the hooks call the puzzle's three entries
// (ls_khosanilab_puzzle_idle_path, _clear_paths, _build_grid) by their public names. modern/rust_khosani_lab.cpp
// defines the public names: the four level_script_table hooks (init, frame, leave, use) and those three entries. Each
// forwards to the Rust export rs_<name>, or with RUST_KHOSANI_LAB_CHECK runs the C++ (the hooks: trace-only) or both
// sides (the three entries: compared). In the check build the unit's calls of avoid_spline_create / avoid_spline_free
// go through kl_cpp_avoid_spline_create / _free, which record them for the comparison.
//
// The globals stay C++'s; the Rust reaches them by their plain names. The C++ functions the Rust calls go through the
// extern "C" shims rs_cb_kl_* of modern/rust_khosani_lab.cpp.
#ifndef ENGINE_RUST_KHOSANI_LAB_RUST_H
#define ENGINE_RUST_KHOSANI_LAB_RUST_H

#include <stddef.h>
#include "engine/ai/unnamed_avoidance_0x4a6710.h"

// The 64-bit layouts the Rust mirrors assume (src/rust/pathfinding/src/khosani_lab.rs has the same numbers).
#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(avoid_spline_def) == 0xc4 && offsetof(avoid_spline_def, cell_x) == 0x04
              && offsetof(avoid_spline_def, cell_y) == 0x24 && offsetof(avoid_spline_def, p0) == 0x44
              && offsetof(avoid_spline_def, p1) == 0x84, "khosani_lab_rust: avoid_spline_def");
#pragma clang diagnostic pop
#endif

// The public names the hooks call (defined in modern/rust_khosani_lab.cpp).
void ls_khosanilab_puzzle_idle_path();
void ls_khosanilab_puzzle_clear_paths();
void ls_khosanilab_puzzle_build_grid();

#ifndef RUST_KHOSANI_LAB_RETIRED   // round 6: link-build --retire khosani_lab defines none of these (retire.md)
// The C++ reference bodies (the unit under RUST_KHOSANI_LAB).
void cpp_ls_khosanilab_init();
void cpp_ls_khosanilab_frame();
void cpp_ls_khosanilab_leave();
char cpp_ls_khosanilab_use(const char *name);
void cpp_ls_khosanilab_puzzle_idle_path();
void cpp_ls_khosanilab_puzzle_clear_paths();
void cpp_ls_khosanilab_puzzle_build_grid();

// The check build's recording wrappers (the unit's calls, renamed in its window).
int kl_cpp_avoid_spline_create(avoid_spline_def *def);
void kl_cpp_avoid_spline_free(int index);
#endif // RUST_KHOSANI_LAB_RETIRED

// The Rust exports (src/rust/pathfinding/src/khosani_lab.rs).
#define RS_KL_FUNCTIONS 45
#define RS_KL_COUNTERS 50
extern "C" {
void rs_ls_khosanilab_init();
void rs_ls_khosanilab_frame();
void rs_ls_khosanilab_leave();
char rs_ls_khosanilab_use(const char *name);
void rs_ls_khosanilab_puzzle_idle_path();
void rs_ls_khosanilab_puzzle_clear_paths();
void rs_ls_khosanilab_puzzle_build_grid();
extern unsigned long long rs_khosani_lab_counters[RS_KL_COUNTERS];
}

#endif // ENGINE_RUST_KHOSANI_LAB_RUST_H
