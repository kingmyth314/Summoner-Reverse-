// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module ls_world (the worldmap, random-level and Khosani level scripts) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LS_WORLD. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_LS_WORLD

#include "experimental/experimental.h"

void rust_ls_world_frame() {}
void rust_ls_world_level_loaded() {}

#endif // RUST_LS_WORLD
