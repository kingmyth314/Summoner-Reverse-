// The Rust port, round 11 (docs/future/rust-port.md, 2026-12-19): the glue of the module char_records (characters, records: living_entity (creation, names, experience, loot, models, save and load)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_CHAR_RECORDS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_CHAR_RECORDS

#include "experimental/experimental.h"

void rust_char_records_frame() {}
void rust_char_records_level_loaded() {}

#endif // RUST_CHAR_RECORDS
