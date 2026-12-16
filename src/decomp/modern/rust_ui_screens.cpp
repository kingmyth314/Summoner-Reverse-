// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module ui_screens (2 to 4 interface screens (the porter picks)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_UI_SCREENS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_UI_SCREENS

#include "experimental/experimental.h"

void rust_ui_screens_frame() {}
void rust_ui_screens_level_loaded() {}

#endif // RUST_UI_SCREENS
