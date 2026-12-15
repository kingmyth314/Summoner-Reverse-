// The Rust port, round 4 (docs/future/rust-port.md, 2026-12-15): the glue of the module cutscene (game/unnamed_cutscene_0x434900.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_CUTSCENE. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_CUTSCENE

#include "experimental/experimental.h"

void rust_cutscene_frame() {}
void rust_cutscene_level_loaded() {}

#endif // RUST_CUTSCENE
