// The Rust port, round 2 (docs/future/rust-port.md, 2026-12-13): the glue of the module party_inventory (game/unnamed_party_inventory_0x46b460.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_PARTY_INVENTORY. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_PARTY_INVENTORY

#include "experimental/experimental.h"

void rust_party_inventory_frame() {}
void rust_party_inventory_level_loaded() {}

#endif // RUST_PARTY_INVENTORY
