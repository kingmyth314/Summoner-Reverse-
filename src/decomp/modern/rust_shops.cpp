// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module shops (the shop screen and item paging: new_buysell, item_paging) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_SHOPS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_SHOPS

#include "experimental/experimental.h"

void rust_shops_frame() {}
void rust_shops_level_loaded() {}

#endif // RUST_SHOPS
