// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module ai_groups (game/unnamed_ai_groups_0x492b00.cpp (Rust owns ai_groups)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_AI_GROUPS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_AI_GROUPS

#include "experimental/experimental.h"

void rust_ai_groups_frame() {}
void rust_ai_groups_level_loaded() {}

#endif // RUST_AI_GROUPS
