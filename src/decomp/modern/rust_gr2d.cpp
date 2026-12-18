// The Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the glue of the module gr2d (the 2D drawing layer and fonts: gr, gr_font) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_GR2D. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_GR2D

#include "experimental/experimental.h"

void rust_gr2d_frame() {}
void rust_gr2d_level_loaded() {}

#endif // RUST_GR2D
