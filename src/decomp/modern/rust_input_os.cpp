// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module input_os (input, key, mouse and the two os units) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_INPUT_OS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_INPUT_OS

#include "experimental/experimental.h"

void rust_input_os_frame() {}
void rust_input_os_level_loaded() {}

#endif // RUST_INPUT_OS
