// The Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the glue of the module tables_game (the table parsers of the game's records: conversations, items, materials, spells, experience, credits, surfaces, music, sounds, boss attacks) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_TABLES_GAME. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_TABLES_GAME

#include "experimental/experimental.h"

void rust_tables_game_frame() {}
void rust_tables_game_level_loaded() {}

#endif // RUST_TABLES_GAME
