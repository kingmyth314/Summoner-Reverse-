// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module ui_widgets (the widgets, part 2: ui_element, ui_manager, ui_slider, checkbox, inputbox, ui_container) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_UI_WIDGETS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_UI_WIDGETS

#include "experimental/experimental.h"

void rust_ui_widgets_frame() {}
void rust_ui_widgets_level_loaded() {}

#endif // RUST_UI_WIDGETS
