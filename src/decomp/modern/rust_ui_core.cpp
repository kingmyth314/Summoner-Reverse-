// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module ui_core (the interface core: unnamed_interface_0x411270, unnamed_icam_0x410760) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_UI_CORE. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_UI_CORE

#include "experimental/experimental.h"

void rust_ui_core_frame() {}
void rust_ui_core_level_loaded() {}

#endif // RUST_UI_CORE
