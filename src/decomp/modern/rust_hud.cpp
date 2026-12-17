// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module hud (the HUD: new_hud) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_HUD. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_HUD

#include "experimental/experimental.h"

void rust_hud_frame() {}
void rust_hud_level_loaded() {}

#endif // RUST_HUD
