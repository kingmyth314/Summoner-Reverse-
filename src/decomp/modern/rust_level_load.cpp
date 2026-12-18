// The Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the glue of the module level_load (level loading and the frame: s3d, unnamed_alt_textures_0x4aac10, unnamed_frame_0x4323e0) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LEVEL_LOAD. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_LEVEL_LOAD

#include "experimental/experimental.h"

void rust_level_load_frame() {}
void rust_level_load_level_loaded() {}

#endif // RUST_LEVEL_LOAD
