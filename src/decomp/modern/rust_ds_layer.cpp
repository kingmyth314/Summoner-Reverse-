// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module ds_layer (the DirectSound layer: unnamed_ds_0x55bf90, unnamed_ds3d_0x55ddb0) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_DS_LAYER. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_DS_LAYER

#include "experimental/experimental.h"

void rust_ds_layer_frame() {}
void rust_ds_layer_level_loaded() {}

#endif // RUST_DS_LAYER
