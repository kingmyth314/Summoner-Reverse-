// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module sound_lib (the sound library and EAX: unnamed_snd_0x5204c0, unnamed_eax_0x521e40) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_SOUND_LIB. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_SOUND_LIB

#include "experimental/experimental.h"

void rust_sound_lib_frame() {}
void rust_sound_lib_level_loaded() {}

#endif // RUST_SOUND_LIB
