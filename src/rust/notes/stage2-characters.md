# Round 15 stage 2: characters, combat, spells, effects, camera, inventory (2026-12-23)

The lane `s2_characters`. Fourteen modules: combat, skeleton, char_records, char_motion, char_harm, characterinfo, character_instance, spells, gameplay,
fx, camera, party_inventory, player, items. Rules and tool: [round15-rewire.md](round15-rewire.md).

- **The glue files are empty in a `--retire` build:** each `modern/rust_<m>.cpp` opens with `#if defined(RUST_<M>) && !defined(RUST_<M>_RETIRED)`. The one
  exception is `Character::deinit()` at the end of `rust_char_records.cpp`: clang emits Character's virtual table where it is defined, so it stays until
  `object_life` is retired too, whose Rust then holds the table.
- **The Rust's callbacks** have Rust bodies in `src/rewire/<m>.rs`, each under its C++ line.
- **The public C++ names** are aliases of the Rust exports, `tools/retire-aliases-characters.mjs`, imported by `link-build.mjs`. They serve the C++ of other
  modules, Rust data that names C++ functions, and the `.addr` table. Nine functions that return a vector, matrix or quaternion or have no caller left
  have no alias and no `.addr` row (0x4452f0, 0x477ea0, 0x477f10, 0x519ac0, 0x51aab0, 0x51abb0, 0x51acb0, 0x543fc0, 0x544010): an agent command cannot call them.

**How the bodies were checked (Observed 2026-12-23).** The C++ callbacks from a retired build's object files were linked beside the Rust bodies, with every
function outside both replaced by one that records its arguments. 221 callbacks, 60 calls each: the only difference left is the address of a function that is passed on
(`rs_gameplay_loading_screen_draw` for the C++ `LoadingScreenDraw`, which only calls it). This found two faults that reading had missed: a pointer
too few followed to a character's name (a counter attack's message), and two calls in the wrong order. Limits: the recorder sees what crosses a call and
what is written to memory; the other callbacks were already Rust in stage 1 and had no C++ to compare with.

**A trap for planted faults:** 306 of the 323 bodies are inlined into their callers, so a fault patched into the function's own bytes in the exe is never
executed. Two such plants "passed" before that was seen. Plant in the source, or in a body that is still called (`rsc_move_playing`: caught by `combat-golems`).

**Not carried over** from the C++ callbacks: the planted-fault keys `RustCharRecordsFault` and `RustCharHarmFault` and the check mode's counters. The text buffers of the
messages are 0x400 bytes (the C++ had 80 to 256).
