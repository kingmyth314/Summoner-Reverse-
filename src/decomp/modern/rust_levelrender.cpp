// The Rust port, round 11 (docs/future/rust-port.md, 2026-12-19): the glue of the module levelrender (the level drawing: levelrender) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LEVELRENDER. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_LEVELRENDER

#include "experimental/experimental.h"

void rust_levelrender_frame() {}
void rust_levelrender_level_loaded() {}

#endif // RUST_LEVELRENDER
