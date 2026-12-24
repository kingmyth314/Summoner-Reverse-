// The Rust port, round 14 stage 2 (2026-12-22, src/rust/notes/jpeg.md): the glue of libjpeg 6b's compression path in Rust
// (src/rust/pathfinding/src/host_jpeg.rs). Empty without RUST_HOST_JPEG. Not original code.
//
// The Rust defines libjpeg's eight public names (jpeg_std_error ... jpeg_stdio_dest), which jpeg_write_file (C++ and Rust)
// calls; [Debug] RustHost=0 forwards them to the C library, which link-build compiles with those names renamed cpp_* (the
// jpeg-cpp object folder). This file gives the Rust the one thing of the host it needs: the ini, for the test-only
// [Debug] RustJpegFault=1..3. Empty under --retire host_jpeg (RUST_HOST_JPEG_RETIRED: rewire/host_jpeg.rs), where libjpeg is not linked.
#if defined(RUST_HOST_JPEG) && !defined(RUST_HOST_JPEG_RETIRED)

#include "modern/modern.h"

extern "C" int host_jpeg_ini_int(const char *section, const char *key, int def)
{
    return modern_ini_int(section, key, def);
}

#endif // RUST_HOST_JPEG
