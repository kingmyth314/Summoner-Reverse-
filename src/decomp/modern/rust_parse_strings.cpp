// The Rust port, round 5 (docs/future/rust-port.md, 2026-12-15): the glue of the module parse_strings (vsdk/parse.cpp, vsdk/unnamed_string_0x5566e0.cpp and vsdk/plainstring.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_PARSE_STRINGS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_PARSE_STRINGS

#include "experimental/experimental.h"

void rust_parse_strings_frame() {}
void rust_parse_strings_level_loaded() {}

#endif // RUST_PARSE_STRINGS
