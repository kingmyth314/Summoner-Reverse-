// The Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the glue of the module path_assets (the path graph loader and the asset files: pathfinding_load_graph and its readers, fonts, cameras, effect bases, skeletons, cutscene files) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_PATH_ASSETS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_PATH_ASSETS

#include "experimental/experimental.h"

void rust_path_assets_frame() {}
void rust_path_assets_level_loaded() {}

#endif // RUST_PATH_ASSETS
