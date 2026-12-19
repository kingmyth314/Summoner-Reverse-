// The Rust port, round 11 (docs/future/rust-port.md, 2026-12-19): the glue of the module char_harm (characters, harm: living_entity (damage, spells, status effects, stats, death)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_CHAR_HARM. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_CHAR_HARM

#include "experimental/experimental.h"

void rust_char_harm_frame() {}
void rust_char_harm_level_loaded() {}

#endif // RUST_CHAR_HARM
