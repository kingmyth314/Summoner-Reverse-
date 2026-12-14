// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module small_bosses (game/unnamed_giant_salamanka_0x4c8030.cpp, unnamed_murod_0x4c5140.cpp, unnamed_murod_oni_0x4c5c20.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_SMALL_BOSSES. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_SMALL_BOSSES

#include "experimental/experimental.h"

void rust_small_bosses_frame() {}
void rust_small_bosses_level_loaded() {}

#endif // RUST_SMALL_BOSSES
