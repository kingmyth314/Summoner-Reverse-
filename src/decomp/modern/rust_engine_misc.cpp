// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module engine_misc (console, anim_track, bezier, bitarray, floatmath, ix, lfsr, movement, perlin, vif) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_ENGINE_MISC. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_ENGINE_MISC

#include "experimental/experimental.h"

void rust_engine_misc_frame() {}
void rust_engine_misc_level_loaded() {}

#endif // RUST_ENGINE_MISC
