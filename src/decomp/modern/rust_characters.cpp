// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module characters (the character pool living_entity_pool of game/living_entity.cpp (Rust owns the data)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_CHARACTERS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_CHARACTERS

#include "experimental/experimental.h"

void rust_characters_frame() {}
void rust_characters_level_loaded() {}

#endif // RUST_CHARACTERS
