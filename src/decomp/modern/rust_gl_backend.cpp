// The Rust port, round 11 (docs/future/rust-port.md, 2026-12-19): the glue of the module gl_backend (the OpenGL back end: gr_opengl) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_GL_BACKEND. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_GL_BACKEND

#include "experimental/experimental.h"

void rust_gl_backend_frame() {}
void rust_gl_backend_level_loaded() {}

#endif // RUST_GL_BACKEND
