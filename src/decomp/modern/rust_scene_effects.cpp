// The Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the glue of the module scene_effects (shadows, decals, projectors, lamp glow, snow: unnamed_shadows_0x4a37d0, unnamed_shadow_table_0x487440, unnamed_decals_0x4bbe80, unnamed_projectors_0x4c0250, unnamed_lamp_glow_0x4c0a40, unnamed_snow_0x4946a0) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_SCENE_EFFECTS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_SCENE_EFFECTS

#include "experimental/experimental.h"

void rust_scene_effects_frame() {}
void rust_scene_effects_level_loaded() {}

#endif // RUST_SCENE_EFFECTS
