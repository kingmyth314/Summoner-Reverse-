// The Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the glue of the module data_pilot (the data pilot: one unit's variables defined in Rust (round 12's pilot for round 13)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_DATA_PILOT. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_DATA_PILOT

#include "experimental/experimental.h"

void rust_data_pilot_frame() {}
void rust_data_pilot_level_loaded() {}

#endif // RUST_DATA_PILOT
