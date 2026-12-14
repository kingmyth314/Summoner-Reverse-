// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module objects (game/objects.cpp (Rust owns the object slots)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_OBJECTS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_OBJECTS

#include "experimental/experimental.h"

void rust_objects_frame() {}
void rust_objects_level_loaded() {}

#endif // RUST_OBJECTS
