// The Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the glue of the module lights (the lights: unnamed_lights_0x51e070, unnamed_attached_lights_0x51fb10, unnamed_ca_render_0x520420) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LIGHTS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_LIGHTS

#include "experimental/experimental.h"

void rust_lights_frame() {}
void rust_lights_level_loaded() {}

#endif // RUST_LIGHTS
