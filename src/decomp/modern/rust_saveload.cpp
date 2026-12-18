// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module saveload (the save and load screen: new_saveload) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_SAVELOAD. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_SAVELOAD

#include "experimental/experimental.h"

void rust_saveload_frame() {}
void rust_saveload_level_loaded() {}

#endif // RUST_SAVELOAD
