// The Rust port, round 11 (docs/future/rust-port.md, 2026-12-19): the glue of the module bitmaps (the bitmap table, the picture files and the JPEG writer: bmpman, targautils, unnamed_jpeg_write_0x5565e0) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_BITMAPS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_BITMAPS

#include "experimental/experimental.h"

void rust_bitmaps_frame() {}
void rust_bitmaps_level_loaded() {}

#endif // RUST_BITMAPS
