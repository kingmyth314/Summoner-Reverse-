// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module dialogue (the dialogue box, the dialogue table and new_dialogue) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_DIALOGUE. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_DIALOGUE

#include "experimental/experimental.h"

void rust_dialogue_frame() {}
void rust_dialogue_level_loaded() {}

#endif // RUST_DIALOGUE
