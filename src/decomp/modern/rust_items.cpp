// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module items (game/items.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_ITEMS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_ITEMS

#include "experimental/experimental.h"

void rust_items_frame() {}
void rust_items_level_loaded() {}

#endif // RUST_ITEMS
