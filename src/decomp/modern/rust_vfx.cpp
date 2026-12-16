// The Rust port, round 5 (docs/future/rust-port.md, 2026-12-15): the glue of the module vfx (vsdk/unnamed_vfx_0x536950.cpp, unnamed_vfx_emitter_0x55ff00.cpp and unnamed_vfx_mesh_0x562a30.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_VFX. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_VFX

#include "experimental/experimental.h"

void rust_vfx_frame() {}
void rust_vfx_level_loaded() {}

#endif // RUST_VFX
