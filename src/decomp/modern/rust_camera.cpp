// The Rust port, round 1 (docs/future/rust-port.md, 2026-12-13): the glue of the module camera (game/unnamed_camera_0x4778b0.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_CAMERA. Not original code.
// Slot created by the lead; the module's agent fills it in.
#ifdef RUST_CAMERA

#include "experimental/experimental.h"

void rust_camera_frame() {}
void rust_camera_level_loaded() {}

#endif // RUST_CAMERA
