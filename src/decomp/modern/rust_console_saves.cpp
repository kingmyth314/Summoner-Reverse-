// The Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the glue of the module console_saves (the console and the saves: process_command, execute_command_line, the console commands, savegame read and write, the save slots, the automap labels) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_CONSOLE_SAVES. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_CONSOLE_SAVES

#include "experimental/experimental.h"

void rust_console_saves_frame() {}
void rust_console_saves_level_loaded() {}

#endif // RUST_CONSOLE_SAVES
