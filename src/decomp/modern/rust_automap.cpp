// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module automap (the automaps: new_automap, unnamed_worldmap_automap_0x42f1e0) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_AUTOMAP. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_AUTOMAP

#include "experimental/experimental.h"

void rust_automap_frame() {}
void rust_automap_level_loaded() {}

#endif // RUST_AUTOMAP
