// The Rust port, round 14 stage 1 (2026-12-22): the glue of the Rust GlTrace writer (src/rust/pathfinding/src/gl_trace.rs,
// src/rust/notes/gl_trace.md). Not original code.
//
// The Rust writer's calls into the C++: the host's settings, folder and log (modern/host.cpp, C++ names), and the frame and
// epoch counters of the repeatable runs (experimental/repro.cpp). In every 64-bit build (GL_SHIMS), so the Rust library
// links whether or not RUST_GL_TRACE is defined; the C++ shims call the Rust (rs_gl_trace_*) only under RUST_GL_TRACE
// (modern/gl_shims.cpp).
#include "modern/gl_shims.h"

// Round 15: not under RUST_GL_TRACE_RETIRED (--retire gl_trace), where gl_trace.rs binds to the host and the counters itself.
#if defined(GL_SHIMS) && !defined(RUST_GL_TRACE_RETIRED)

#include "modern/modern.h"
#ifdef FIXED_BUILD
#include "experimental/experimental.h"
#endif

extern "C" {
int gl_trace_rs_host(void) { return modern_host() ? 1 : 0; }
int gl_trace_rs_ini_int(const char *sec, const char *key, int def) { return modern_ini_int(sec, key, def); }
void gl_trace_rs_ini_str(const char *sec, const char *key, const char *def, char *out, int size)
{
    modern_ini_str(sec, key, def, out, size);
}
const char *gl_trace_rs_dir(void) { return modern_dir(); }
void gl_trace_rs_log(const char *s) { modern_log("%s", s); }
#ifdef FIXED_BUILD
int gl_trace_rs_frame(void) { return exp_repro_frame; }
int gl_trace_rs_epochs(void) { return exp_repro_epochs; }
#else
int gl_trace_rs_frame(void) { return 0; }
int gl_trace_rs_epochs(void) { return 0; }
#endif
}

#endif // GL_SHIMS
