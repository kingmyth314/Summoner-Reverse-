// The Rust port, round 4 (docs/future/rust-port.md, 2026-12-15): the glue of the module late_bosses (the bosses Evil Urath, Luminar and Titus, game/unnamed_evil_urath_0x4c4170.cpp, unnamed_luminar_0x4c8d10.cpp, unnamed_titus_0x4c20e0.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LATE_BOSSES. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_LATE_BOSSES

#include "experimental/experimental.h"

void rust_late_bosses_frame() {}
void rust_late_bosses_level_loaded() {}

#endif // RUST_LATE_BOSSES
