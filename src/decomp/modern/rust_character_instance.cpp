// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module character_instance (vsdk/character_instance.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_CHARACTER_INSTANCE. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_CHARACTER_INSTANCE

#include "experimental/experimental.h"

void rust_character_instance_frame() {}
void rust_character_instance_level_loaded() {}

#endif // RUST_CHARACTER_INSTANCE
