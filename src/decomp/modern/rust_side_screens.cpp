// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module side_screens (the journal, assessment, tutorial and credits screens: new_journal, new_assess, new_tutorial, new_credits) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_SIDE_SCREENS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_SIDE_SCREENS

#include "experimental/experimental.h"

void rust_side_screens_frame() {}
void rust_side_screens_level_loaded() {}

#endif // RUST_SIDE_SCREENS
