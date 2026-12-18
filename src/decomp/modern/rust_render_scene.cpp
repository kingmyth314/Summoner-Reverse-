// The Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the glue of the module render_scene (the scene: unnamed_render_scene_0x481680) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_RENDER_SCENE. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_RENDER_SCENE

#include "experimental/experimental.h"

void rust_render_scene_frame() {}
void rust_render_scene_level_loaded() {}

#endif // RUST_RENDER_SCENE
