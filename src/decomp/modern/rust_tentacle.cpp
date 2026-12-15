// The Rust port, round 4 (docs/future/rust-port.md, 2026-12-15): the glue of the module tentacle (the Tentacle Beast, game/unnamed_tentacle_beast_0x4c6480.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_TENTACLE. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_TENTACLE

#include "experimental/experimental.h"

void rust_tentacle_frame() {}
void rust_tentacle_level_loaded() {}

#endif // RUST_TENTACLE
