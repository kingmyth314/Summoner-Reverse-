// The Rust port, round 5 (docs/future/rust-port.md, 2026-12-15): the glue of the module effect_mem (vsdk/effect_mem.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_EFFECT_MEM. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_EFFECT_MEM

#include "experimental/experimental.h"

void rust_effect_mem_frame() {}
void rust_effect_mem_level_loaded() {}

#endif // RUST_EFFECT_MEM
