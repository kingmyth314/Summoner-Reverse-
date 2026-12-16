// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module ls_temples (the palace and temple interior level scripts) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LS_TEMPLES. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_LS_TEMPLES

#include "experimental/experimental.h"

void rust_ls_temples_frame() {}
void rust_ls_temples_level_loaded() {}

#endif // RUST_LS_TEMPLES
