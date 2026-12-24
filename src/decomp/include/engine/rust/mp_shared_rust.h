// engine/rust/mp_shared_rust.h - the Rust port, round 15 (2026-12-23): the module mp_shared, the functions of the multiplayer
// units that do something in a single-player game: the start-up bitmap loaders of the six multiplayer screens, chat_reset, the
// PXO settings (pxo_read_config) and the four console commands whose code lies in those units (load_mlayout, save_mlayout,
// all_multi_levels, Multi_path_type). Rust: src/rust/pathfinding/src/mp_shared.rs. Not original source. Used only with
// RUST_MP_SHARED (tools/link-build.mjs --rust / --rust-check, clang x64). Notes: src/rust/notes/mp_shared.md.
//
// The window device: each unit #defines the function name to its cpp_ name around the ported definition; the public names are
// defined by modern/rust_mp_shared.cpp. With --retire mp_stub the multiplayer units compile to nothing: the Rust module mp_stub
// then defines the data below under the same names, and the public names that only a multiplayer game reaches.
#ifndef ENGINE_RUST_MP_SHARED_RUST_H
#define ENGINE_RUST_MP_SHARED_RUST_H

#include <stddef.h>

// The functions, in the order of the counters (rs_mp_shared_counters).
enum {
    MS_CHARSELECT_BITMAPS, MS_GAMECREATE_BITMAPS, MS_GAMELIST_BITMAPS, MS_LEVELSELECT_BITMAPS, MS_PXOCHAT_BITMAPS,
    MS_ITEMTRADE_BITMAPS, MS_CHAT_RESET, MS_PXO_READ_CONFIG, MS_LAYOUT_SAVE, MS_LAYOUT_LOAD, MS_CMD_LOAD_MLAYOUT,
    MS_CMD_SAVE_MLAYOUT, MS_CMD_ALL_MULTI_LEVELS, MS_CMD_MULTI_PATH_TYPE,
    RS_MP_SHARED_COUNT
};

// ---- The C++ reference bodies (the units under RUST_MP_SHARED) ---------------------------------------------------------
void cpp_mp_charcreate_load_bitmaps();
void cpp_gamecreate_load_bitmaps();
void cpp_gamelist_load_bitmaps();
void cpp_mp_levelselect_load_bitmaps();
void cpp_pxochat_load_bitmaps();
void cpp_itemtrade_load_bitmaps();
void cpp_chat_reset();
void cpp_pxo_read_config();
int cpp_monster_layout_save(const char *filename);
int cpp_monster_layout_load(const char *filename);
void cpp_cmd_load_mlayout();
void cpp_cmd_save_mlayout();
void cpp_cmd_all_multi_levels();
void cpp_cmd_Multi_path_type();

// ---- The Rust exports --------------------------------------------------------------------------------------------------
extern "C" {
extern unsigned long long rs_mp_shared_counters[RS_MP_SHARED_COUNT];
extern int rs_mp_shared_fault;   // the planted faults of the acceptance ([Debug] RustMpSharedFault)
void rs_mp_shared_mp_charcreate_load_bitmaps();
void rs_mp_shared_gamecreate_load_bitmaps();
void rs_mp_shared_gamelist_load_bitmaps();
void rs_mp_shared_mp_levelselect_load_bitmaps();
void rs_mp_shared_pxochat_load_bitmaps();
void rs_mp_shared_itemtrade_load_bitmaps();
void rs_mp_shared_chat_reset();
void rs_mp_shared_pxo_read_config();
int rs_mp_shared_monster_layout_save(const char *filename);
int rs_mp_shared_monster_layout_load(const char *filename);
void rs_mp_shared_cmd_load_mlayout();
void rs_mp_shared_cmd_save_mlayout();
void rs_mp_shared_cmd_all_multi_levels();
void rs_mp_shared_cmd_Multi_path_type();
}

#endif // ENGINE_RUST_MP_SHARED_RUST_H
