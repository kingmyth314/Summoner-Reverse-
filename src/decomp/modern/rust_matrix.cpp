// The Rust port, round 1 (docs/future/rust-port.md, 2026-12-13): the glue of the module matrix (vsdk/matrix.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_MATRIX. Not original code.
// Slot created by the lead; the module's agent fills it in.
#ifdef RUST_MATRIX

#include "experimental/experimental.h"

void rust_matrix_frame() {}
void rust_matrix_level_loaded() {}

#endif // RUST_MATRIX
