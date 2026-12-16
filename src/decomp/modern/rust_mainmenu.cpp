// The Rust port, round 5 (docs/future/rust-port.md, 2026-12-15): the glue of the module mainmenu (game/new_mainmenu.cpp (pilot: the first interface screen)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_MAINMENU. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_MAINMENU

#include "experimental/experimental.h"

void rust_mainmenu_frame() {}
void rust_mainmenu_level_loaded() {}

#endif // RUST_MAINMENU
