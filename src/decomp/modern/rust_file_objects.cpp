// The Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the glue of the module file_objects (the objects that live in a frame: TextFile, File, FileReader, LineFile, StringPool, TextBuffer, the timers (step 0, helper_a)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_FILE_OBJECTS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_FILE_OBJECTS

#include "experimental/experimental.h"

void rust_file_objects_frame() {}
void rust_file_objects_level_loaded() {}

#endif // RUST_FILE_OBJECTS
