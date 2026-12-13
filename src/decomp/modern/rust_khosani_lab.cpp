// The Rust port, round 1 (docs/future/rust-port.md, 2026-12-13): the glue of the module khosani_lab (game/level_script_khosani_lab.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_KHOSANI_LAB. Not original code.
// Slot created by the lead; the module's agent fills it in.
#ifdef RUST_KHOSANI_LAB

#include "experimental/experimental.h"

void rust_khosani_lab_frame() {}
void rust_khosani_lab_level_loaded() {}

#endif // RUST_KHOSANI_LAB
