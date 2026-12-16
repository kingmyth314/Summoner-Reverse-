// engine/rust/ls_iona_rust.h - Rust port round 6 (docs/future/rust-port.md, 2026-12-16): the Iona, Ikaemosu, catacombs
// and sewers level scripts (game/level_script_ionaext.cpp, _iona_ext2, _ikaemosu, _ikaemosl2, _ikaemosext,
// _ikaemosext2, _ikaemosbottomint, _catacombs, _sewers) also written in Rust (src/rust/pathfinding, module ls_iona),
// for the 64-bit player build only. Not original source. Used only with RUST_LS_IONA (tools/link-build.mjs --rust /
// --rust-check, clang x64). Notes: src/rust/notes/ls_iona.md.
//
// The rename windows (in the units, under RUST_LS_IONA only):
// - the 25 level_script_table hooks of the ten records are defined as cpp_<name>; modern/rust_ls_iona.cpp defines the
//   public names (--rust: the Rust export rs_ls_iona_<name>; the check build: the C++ alone, trace-only);
// - ls_catacombs_lobj_state and ls_sewerboss_golems_dead (pure readers) are defined as cpp_<name> in a small window
//   around their definitions only, so the C++ callers call the public names, which the glue compares in the check
//   build;
// - level_script_ionaext.cpp: the lift's function-local static GameTimer becomes the file-scope
//   ls_ionaext_elevator_timer, so the Rust reaches the same object (a layout change in that build only).
// Everything else (the internal functions, the cutscene ends) keeps its name: the Rust's own are rs_ls_iona_*.
#ifndef ENGINE_RUST_LS_IONA_RUST_H
#define ENGINE_RUST_LS_IONA_RUST_H

#include <stddef.h>
#include "engine/ai/unnamed_avoidance_0x4a6710.h"

struct dialogue_action;

// The 64-bit layouts the Rust mirrors assume (src/rust/pathfinding/src/ls_iona.rs has the same numbers).
#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(avoid_spline_def) == 0xc4 && offsetof(avoid_spline_def, cell_x) == 0x04
              && offsetof(avoid_spline_def, cell_y) == 0x24 && offsetof(avoid_spline_def, p0) == 0x44
              && offsetof(avoid_spline_def, p1) == 0x84, "ls_iona_rust: avoid_spline_def");
#pragma clang diagnostic pop
#endif

// The C++ reference bodies (the units under RUST_LS_IONA).
void cpp_ls_ionaext_init();
void cpp_ls_ionaext_frame();
void cpp_ls_ionaext_action(dialogue_action *action);
void cpp_ls_ionaext02_init();
void cpp_ls_ionaext02_frame();
void cpp_ls_ikaemostopint_init();
void cpp_ls_ikaemostopint_frame();
char cpp_ls_ikaemostopint_use(const char *name);
void cpp_ls_ikaemosbottomint2_init();
void cpp_ls_ikaemosbottomint2_frame();
void cpp_ls_ikaemosext_init();
void cpp_ls_ikaemosext_frame();
void cpp_ls_ikaemosext2_init();
void cpp_ls_ikaemosext2_frame();
void cpp_ls_ikaemosbottomint_init();
void cpp_ls_catacombs_init();
void cpp_ls_catacombs_frame();
char cpp_ls_catacombs_use(const char *name);
bool cpp_ls_catacombs_lobj_state(const char *name);
void cpp_ls_sewer_init();
void cpp_ls_sewerboss_init();
void cpp_ls_sewerboss_leave();
void cpp_ls_sewer_frame();
void cpp_ls_sewerboss_frame();
bool cpp_ls_sewerboss_golems_dead();
char cpp_ls_sewer_use(const char *name);
void cpp_ls_sewer_action(dialogue_action *action);

// The public names of the two compared readers (defined in modern/rust_ls_iona.cpp).
bool ls_catacombs_lobj_state(const char *name);
bool ls_sewerboss_golems_dead();

// The Rust exports (src/rust/pathfinding/src/ls_iona.rs).
#define RS_LS_IONA_FUNCTIONS 67
#define RS_LS_IONA_COUNTERS 68
extern "C" {
void rs_ls_iona_ls_ionaext_init();
void rs_ls_iona_ls_ionaext_frame();
void rs_ls_iona_ls_ionaext_action(dialogue_action *action);
void rs_ls_iona_ls_ionaext_nar_iona_cs_end();
void rs_ls_iona_ls_ionaext_rosl_intro_cs_end();
void rs_ls_iona_ls_ionaext02_init();
void rs_ls_iona_ls_ionaext02_frame();
void rs_ls_iona_ls_ionaext02_luminar_intro_cs_end();
void rs_ls_iona_ls_ionaext02_luminar_death_cs_end();
void rs_ls_iona_ls_ikaemostopint_init();
void rs_ls_iona_ls_ikaemostopint_frame();
char rs_ls_iona_ls_ikaemostopint_use(const char *name);
void rs_ls_iona_ls_ikaemos_pking_intro_cs_end();
void rs_ls_iona_ls_ikaemosbottomint2_init();
void rs_ls_iona_ls_ikaemosbottomint2_frame();
void rs_ls_iona_ls_ikaemosbottomint2_titus_intro_cs_end();
void rs_ls_iona_ls_ikaemosbottomint2_titus_death_cs_end();
void rs_ls_iona_ls_ikaemosext_init();
void rs_ls_iona_ls_ikaemosext_frame();
void rs_ls_iona_ls_ikaemosext2_init();
void rs_ls_iona_ls_ikaemosext2_frame();
void rs_ls_iona_ls_ikaemosbottomint_init();
void rs_ls_iona_ls_catacombs_init();
void rs_ls_iona_ls_catacombs_frame();
char rs_ls_iona_ls_catacombs_use(const char *name);
bool rs_ls_iona_ls_catacombs_lobj_state(const char *name);
void rs_ls_iona_ls_carados_intro_cs_end();
void rs_ls_iona_ls_sewer_init();
void rs_ls_iona_ls_sewerboss_init();
void rs_ls_iona_ls_sewerboss_leave();
void rs_ls_iona_ls_sewer_frame();
void rs_ls_iona_ls_sewerboss_frame();
bool rs_ls_iona_ls_sewerboss_golems_dead();
void rs_ls_iona_ls_sewer_tb_intro_cs_end();
char rs_ls_iona_ls_sewer_use(const char *name);
void rs_ls_iona_ls_sewer_action(dialogue_action *action);
extern unsigned long long rs_ls_iona_counters[RS_LS_IONA_COUNTERS];
}

#endif // ENGINE_RUST_LS_IONA_RUST_H
