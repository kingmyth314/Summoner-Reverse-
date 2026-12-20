// The Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the glue of the module tables_levels (the table parsers of the levels: levels, level scripts, level items, events, cutscenes, script files, automaps, town characters) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_TABLES_LEVELS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_TABLES_LEVELS

#include "experimental/experimental.h"

void rust_tables_levels_frame() {}
void rust_tables_levels_level_loaded() {}

#endif // RUST_TABLES_LEVELS
