// The Rust port, round 5 (docs/future/rust-port.md, 2026-12-15): the glue of the module registry (modern/registry.cpp (pilot: the first host unit)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_REGISTRY. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_REGISTRY

#include "experimental/experimental.h"

void rust_registry_frame() {}
void rust_registry_level_loaded() {}

#endif // RUST_REGISTRY
