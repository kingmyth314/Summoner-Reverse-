// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module ls_core (game/level_scripts.cpp (the level-script machinery, part 1)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LS_CORE. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_LS_CORE

#include "experimental/experimental.h"

void rust_ls_core_frame() {}
void rust_ls_core_level_loaded() {}

#endif // RUST_LS_CORE
