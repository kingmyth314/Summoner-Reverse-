// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module ls_common (game/level_scripts_common.cpp and game/script_internal.cpp (the machinery, part 2)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LS_COMMON. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_LS_COMMON

#include "experimental/experimental.h"

void rust_ls_common_frame() {}
void rust_ls_common_level_loaded() {}

#endif // RUST_LS_COMMON
