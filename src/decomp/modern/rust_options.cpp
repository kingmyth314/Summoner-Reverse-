// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module options (the options screen: new_options) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_OPTIONS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_OPTIONS

#include "experimental/experimental.h"

void rust_options_frame() {}
void rust_options_level_loaded() {}

#endif // RUST_OPTIONS
