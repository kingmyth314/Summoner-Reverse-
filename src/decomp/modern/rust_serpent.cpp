// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module serpent (game/unnamed_serpent_0x495290.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_SERPENT. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_SERPENT

#include "experimental/experimental.h"

void rust_serpent_frame() {}
void rust_serpent_level_loaded() {}

#endif // RUST_SERPENT
