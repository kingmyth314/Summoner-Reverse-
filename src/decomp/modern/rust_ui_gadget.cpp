// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module ui_gadget (the widgets, part 1: gadget, ui_button, ui_static, progress) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_UI_GADGET. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_UI_GADGET

#include "experimental/experimental.h"

void rust_ui_gadget_frame() {}
void rust_ui_gadget_level_loaded() {}

#endif // RUST_UI_GADGET
