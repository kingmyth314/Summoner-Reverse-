// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module files (file_packfile, linefile, crc32, stringpool, cmdline, registry, summoner_cd, build_stamp, time_format) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_FILES. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_FILES

#include "experimental/experimental.h"

void rust_files_frame() {}
void rust_files_level_loaded() {}

#endif // RUST_FILES
