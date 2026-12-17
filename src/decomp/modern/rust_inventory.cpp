// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module inventory (the inventory screen and the item info popup: new_inventory, unnamed_item_info_popup_0x418580) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_INVENTORY. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_INVENTORY

#include "experimental/experimental.h"

void rust_inventory_frame() {}
void rust_inventory_level_loaded() {}

#endif // RUST_INVENTORY
