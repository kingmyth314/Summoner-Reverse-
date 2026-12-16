// The Rust port, round 5 (docs/future/rust-port.md, 2026-12-15): the glue of the module fx (game/unnamed_fx_0x489c40.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_FX. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_FX

#include "experimental/experimental.h"

void rust_fx_frame() {}
void rust_fx_level_loaded() {}

#endif // RUST_FX
