// The Rust port, round 5 (docs/future/rust-port.md, 2026-12-15): the glue of the module conversation (game/conversation.cpp and game/conversationctl.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_CONVERSATION. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_CONVERSATION

#include "experimental/experimental.h"

void rust_conversation_frame() {}
void rust_conversation_level_loaded() {}

#endif // RUST_CONVERSATION
