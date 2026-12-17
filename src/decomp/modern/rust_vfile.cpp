// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module vfile (the virtual files: vfile, vfile_rw, vfile_array) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_VFILE. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_VFILE

#include "experimental/experimental.h"

void rust_vfile_frame() {}
void rust_vfile_level_loaded() {}

#endif // RUST_VFILE
