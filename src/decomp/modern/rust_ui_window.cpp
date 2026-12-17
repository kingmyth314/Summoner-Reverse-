// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module ui_window (the VSDK window and the pickup screen: vsdk/window, new_pickup) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_UI_WINDOW. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_UI_WINDOW

#include "experimental/experimental.h"

void rust_ui_window_frame() {}
void rust_ui_window_level_loaded() {}

#endif // RUST_UI_WINDOW
