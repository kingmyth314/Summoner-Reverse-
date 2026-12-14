// The Rust port, round 2 (docs/future/rust-port.md, 2026-12-13): the glue of the module localize (vsdk/unnamed_localize_0x503f60.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LOCALIZE. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_LOCALIZE

#include "experimental/experimental.h"

void rust_localize_frame() {}
void rust_localize_level_loaded() {}

#endif // RUST_LOCALIZE
