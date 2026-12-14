// The Rust port, round 2 (docs/future/rust-port.md, 2026-12-13): the glue of the module gametarget (game/gametarget.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_GAMETARGET. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_GAMETARGET

#include "experimental/experimental.h"

void rust_gametarget_frame() {}
void rust_gametarget_level_loaded() {}

#endif // RUST_GAMETARGET
