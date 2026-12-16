// The Rust port, round 5 (docs/future/rust-port.md, 2026-12-15): the glue of the module characterinfo (game/characterinfo.cpp (shared data)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_CHARACTERINFO. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_CHARACTERINFO

#include "experimental/experimental.h"

void rust_characterinfo_frame() {}
void rust_characterinfo_level_loaded() {}

#endif // RUST_CHARACTERINFO
