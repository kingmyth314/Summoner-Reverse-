// The Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the glue of the module vfx_lines (effect channels and materials, lines: unnamed_vfx_channel_0x55b440, unnamed_vfx_dummy_0x55fc70, unnamed_vfx_material_0x564d70, unnamed_gr_line_0x53e520) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_VFX_LINES. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_VFX_LINES

#include "experimental/experimental.h"

void rust_vfx_lines_frame() {}
void rust_vfx_lines_level_loaded() {}

#endif // RUST_VFX_LINES
