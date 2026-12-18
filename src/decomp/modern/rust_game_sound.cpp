// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module game_sound (the game's sounds and emitters: gamesound, unnamed_sound_emitter_0x546150) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_GAME_SOUND. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_GAME_SOUND

#include "experimental/experimental.h"

void rust_game_sound_frame() {}
void rust_game_sound_level_loaded() {}

#endif // RUST_GAME_SOUND
