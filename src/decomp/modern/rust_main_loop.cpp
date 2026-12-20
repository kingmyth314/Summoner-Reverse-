// The Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the glue of the module main_loop (the main loop and the crash handler: WinMain, GameInit, LoadSettings, state_game_frame, level_load, RecordExceptionInfo) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_MAIN_LOOP. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_MAIN_LOOP

#include "experimental/experimental.h"

void rust_main_loop_frame() {}
void rust_main_loop_level_loaded() {}

#endif // RUST_MAIN_LOOP
