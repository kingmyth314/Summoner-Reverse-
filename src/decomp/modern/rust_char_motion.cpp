// The Rust port, round 11 (docs/future/rust-port.md, 2026-12-19): the glue of the module char_motion (characters, motion: living_entity (movement, ground, head, moves, the frame)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_CHAR_MOTION. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_CHAR_MOTION

#include "experimental/experimental.h"

void rust_char_motion_frame() {}
void rust_char_motion_level_loaded() {}

#endif // RUST_CHAR_MOTION
