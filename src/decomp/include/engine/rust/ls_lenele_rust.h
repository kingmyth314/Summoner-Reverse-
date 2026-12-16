// engine/rust/ls_lenele_rust.h - Rust port round 6 (docs/future/rust-port.md, 2026-12-16): the level scripts of Masad,
// Lenele (lenele1aa, 1ab, 1b, 1c, 1d, 1e, 2aa, 2ab, 2d, 3a, 3d, Tancred's house), Eleh and the developer "test" map
// (13 units, game/level_script_{masad,lenele1aa,lenele1ab,lenele2aa,lenele2ab,lenele2d,lenele3a,lenele3d,
// tancredhouse,slums,courtyard,eleh,test}.cpp) also written in Rust (src/rust/pathfinding, module ls_lenele), for the
// 64-bit player build only. Not original source. Used only with RUST_LS_LENELE (tools/link-build.mjs --rust /
// --rust-check, clang x64). Notes: src/rust/notes/ls_lenele.md.
//
// The rename windows (in each unit, under RUST_LS_LENELE): every ported function of the unit is defined as
// cpp_<name>, and the C++ bodies call each other so (the cutscene ends they pass to script_play_cutscene too).
// modern/rust_ls_lenele.cpp defines the public names: the level_script_table hooks, plus ls_test_use and
// ls_ionaext02_leave, the folded copies other records share. empty_function (0x4f13e0, in lenele2aa) is not renamed:
// it is the whole game's folded empty body and stays C++ (the Rust calls it through a shim).
//
// The globals stay C++'s; the Rust reaches the units' own globals by their plain names and everything else through
// the extern "C" shims ls_lenele_* of modern/rust_ls_lenele.cpp.
#ifndef ENGINE_RUST_LS_LENELE_RUST_H
#define ENGINE_RUST_LS_LENELE_RUST_H

struct dialogue_action;
class GameTimer;

// X(kind, name, public, compared): every ported function, in the order of the Rust counters (ls_lenele.rs, C_*).
// kind V: void name(); U: char name(const char *name) (a use hook); A: void name(dialogue_action *action).
// public 1: defined under its plain name by the glue (a level_script_table hook or a shared folded copy).
// compared 1: the check build runs both sides and compares (writes only snapshot-able globals); else trace-only.
#define LS_LENELE_FUNCS(X)                                                                                             \
    X(V, ls_masad_reset_fire, 0, 0)                                                                                    \
    X(V, ls_masad_init, 1, 0)                                                                                          \
    X(V, ls_masad_frame, 1, 0)                                                                                         \
    X(V, lsf_masad_flag_gathering, 0, 0)                                                                               \
    X(V, lsf_masad_talked_to_nath, 0, 0)                                                                               \
    X(V, lsf_masad_intro, 0, 0)                                                                                        \
    X(V, ls_masad_game_pre_intro_cs_end, 0, 0)                                                                         \
    X(V, ls_masad_game_intro_cs_end, 0, 0)                                                                             \
    X(V, lsf_masad_barb, 0, 0)                                                                                         \
    X(V, ls_masad_leave, 1, 0)                                                                                         \
    X(U, ls_masad_use, 1, 0)                                                                                           \
    X(V, ls_masad_leaving_cs_end, 0, 0)                                                                                \
    X(A, ls_masad_action, 1, 0)                                                                                        \
    X(V, ls_lenele1aa_init, 1, 0)                                                                                      \
    X(V, ls_lenele1aa_frame, 1, 0)                                                                                     \
    X(V, lsf_lenele_flag_cart_played, 0, 0)                                                                            \
    X(V, lsf_lenele1aa_jekhar_talk, 0, 0)                                                                              \
    X(U, ls_lenele1aa_use, 1, 0)                                                                                       \
    X(A, ls_lenele1aa_action, 1, 0)                                                                                    \
    X(V, ls_lenele1ab_init, 1, 0)                                                                                      \
    X(V, ls_lenele2aa_init, 1, 0)                                                                                      \
    X(V, ls_lenele2aa_frame, 1, 0)                                                                                     \
    X(V, lsf_lenele2aa_flag_victim_dead, 0, 0)                                                                         \
    X(V, lsf_lenele2aa_flag_vengence_done, 0, 0)                                                                       \
    X(A, ls_lenele2aa_action, 1, 0)                                                                                    \
    X(U, ls_lenele2aa_use, 1, 0)                                                                                       \
    X(V, ls_lenele2ab_init, 1, 0)                                                                                      \
    X(V, ls_lenele2ab_frame, 1, 0)                                                                                     \
    X(V, lsf_lenele2ab_flag_escort_1, 0, 0)                                                                            \
    X(V, lsf_lenele2ab_flag_ask_help, 0, 0)                                                                            \
    X(V, lsf_lenele2ab_flag_escort_complete, 0, 0)                                                                     \
    X(A, ls_lenele2ab_action, 1, 0)                                                                                    \
    X(V, ls_lenele2d_init, 1, 0)                                                                                       \
    X(V, ls_lenele2d_frame, 1, 0)                                                                                      \
    X(A, ls_lenele2d_action, 1, 0)                                                                                     \
    X(U, ls_lenele2d_use, 1, 0)                                                                                        \
    X(V, ls_lenele3a_init, 1, 0)                                                                                       \
    X(V, ls_lenele3a_leave, 1, 0)                                                                                      \
    X(U, ls_lenele3a_use, 1, 0)                                                                                        \
    X(V, ls_lenele3d_init, 1, 0)                                                                                       \
    X(V, ls_lenele3d_frame, 1, 0)                                                                                      \
    X(V, ls_ionaext02_leave, 1, 0)                                                                                     \
    X(U, ls_lenele3d_use, 1, 0)                                                                                        \
    X(V, ls_tancredhouse_init, 1, 0)                                                                                   \
    X(A, ls_tancredhouse_action, 1, 0)                                                                                 \
    X(U, ls_test_use, 1, 1)                                                                                            \
    X(V, ls_lenele1b_init, 1, 0)                                                                                       \
    X(V, ls_lenele1b_frame, 1, 0)                                                                                      \
    X(V, lsf_lenele_slums_flag_prost1_speaks, 0, 0)                                                                    \
    X(V, lsf_lenele_slums_flag_prost2_speaks, 0, 0)                                                                    \
    X(V, lsf_lenele_slums_flag_ken_speaks, 0, 0)                                                                       \
    X(U, ls_lenele1b_use, 1, 0)                                                                                        \
    X(A, ls_lenele1b_action, 1, 0)                                                                                     \
    X(V, ls_lenele1e_init, 1, 0)                                                                                       \
    X(U, ls_lenele1e_use, 1, 0)                                                                                        \
    X(V, ls_lenele1d_init, 1, 0)                                                                                       \
    X(V, ls_lenele1d_frame, 1, 0)                                                                                      \
    X(U, ls_lenele1d_use, 1, 0)                                                                                        \
    X(V, ls_lenele1c_init, 1, 0)                                                                                       \
    X(V, ls_lenele1c_frame, 1, 0)                                                                                      \
    X(V, lsf_lenele1c_flag_found_flece, 0, 0)                                                                          \
    X(V, ls_lenele1c_flece_intro_cs_end, 0, 0)                                                                         \
    X(V, ls_lenele1c_flece_intro_p2_cs_end, 0, 0)                                                                      \
    X(U, ls_lenele1c_use, 1, 0)                                                                                        \
    X(V, ls_eleh_init, 1, 0)                                                                                           \
    X(V, ls_eleh_frame, 1, 0)                                                                                          \
    X(V, ls_eleh_fade_place_party_frame, 0, 0)                                                                         \
    X(A, ls_eleh_action, 1, 1)                                                                                         \
    X(U, ls_eleh_use, 1, 0)                                                                                            \
    X(V, ls_test_init, 1, 0)                                                                                           \
    X(V, ls_test_frame, 1, 0)                                                                                          \
    X(V, ls_test_leave, 1, 1)

#define RS_LSL_FUNCTIONS 72
#define RS_LSL_COUNTERS 76   // the functions, then the events (ls_lenele.rs, E_*)

#define LSL_PARAMS_V ()
#define LSL_PARAMS_U (const char *name)
#define LSL_PARAMS_A (dialogue_action *action)
#define LSL_RET_V void
#define LSL_RET_U char
#define LSL_RET_A void

// The C++ reference bodies (the units under RUST_LS_LENELE) and the Rust exports (rs_ls_lenele_<name>).
#define LSL_DECL_CPP(k, n, p, c) LSL_RET_##k cpp_##n LSL_PARAMS_##k;
LS_LENELE_FUNCS(LSL_DECL_CPP)
#undef LSL_DECL_CPP
extern "C" {
#define LSL_DECL_RS(k, n, p, c) LSL_RET_##k rs_ls_lenele_##n LSL_PARAMS_##k;
LS_LENELE_FUNCS(LSL_DECL_RS)
#undef LSL_DECL_RS
extern unsigned long long rs_ls_lenele_counters[RS_LSL_COUNTERS];
}

// The two timers the Rust reaches through ls_lenele_timer_* (id 0: lenele3d's, id 1: Eleh's lift timer, a
// function-local static in the original, at file scope in the Rust builds so both sides use the one object).
#ifdef RUST_LS_LENELE
extern GameTimer ls_lenele3d_timer;
extern GameTimer ls_eleh_cutscene_timer;
#endif

#endif
