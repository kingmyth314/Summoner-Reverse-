// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module vecquat (vsdk/unnamed_vector_0x523f30.cpp, vsdk/unnamed_quaternion_0x5225b0.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_VECQUAT. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_VECQUAT

#include "experimental/experimental.h"

void rust_vecquat_frame() {}
void rust_vecquat_level_loaded() {}

#endif // RUST_VECQUAT
