// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module ls_wolong (the Wolong, Liangshan and Jade Temple level scripts) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LS_WOLONG. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_LS_WOLONG

#include "experimental/experimental.h"

void rust_ls_wolong_frame() {}
void rust_ls_wolong_level_loaded() {}

#endif // RUST_LS_WOLONG
