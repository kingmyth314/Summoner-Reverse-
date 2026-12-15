// The Rust port, round 4 (docs/future/rust-port.md, 2026-12-15): the glue of the module evil_joseph (game/unnamed_evil_joseph_0x4c3470.cpp and game/unnamed_cutscene_camera_0x493e50.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_EVIL_JOSEPH. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_EVIL_JOSEPH

#include "experimental/experimental.h"

void rust_evil_joseph_frame() {}
void rust_evil_joseph_level_loaded() {}

#endif // RUST_EVIL_JOSEPH
