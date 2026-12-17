// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module skill_spell (the skill and spell screens: new_skill, new_spell) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_SKILL_SPELL. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_SKILL_SPELL

#include "experimental/experimental.h"

void rust_skill_spell_frame() {}
void rust_skill_spell_level_loaded() {}

#endif // RUST_SKILL_SPELL
