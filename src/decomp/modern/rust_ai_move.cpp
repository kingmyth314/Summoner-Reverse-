// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module ai_move (game/unnamed_ai_move_0x4b1410.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_AI_MOVE. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_AI_MOVE

#include "experimental/experimental.h"

void rust_ai_move_frame() {}
void rust_ai_move_level_loaded() {}

#endif // RUST_AI_MOVE
