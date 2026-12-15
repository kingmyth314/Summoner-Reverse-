// The Rust port, round 4 (docs/future/rust-port.md, 2026-12-15): the glue of the module spells (game/spells.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_SPELLS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_SPELLS

#include "experimental/experimental.h"

void rust_spells_frame() {}
void rust_spells_level_loaded() {}

#endif // RUST_SPELLS
