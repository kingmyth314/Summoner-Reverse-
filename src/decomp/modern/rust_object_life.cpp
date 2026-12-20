// The Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the glue of the module object_life (the spell cast, the objects' constructors, destructors and deinit, the small rest: spell_cast_execute, spell_spawn_creature, quaternion and matrix constructors, the screenshot) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_OBJECT_LIFE. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_OBJECT_LIFE

#include "experimental/experimental.h"

void rust_object_life_frame() {}
void rust_object_life_level_loaded() {}

#endif // RUST_OBJECT_LIFE
