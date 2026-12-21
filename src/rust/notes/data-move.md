# The data move: the game's data objects from C++ to Rust (round 13, 2026-12-21)

Round 13's data half ([round13-plan.md](round13-plan.md), step 0 items 1 to 3, and wave 1). Stage 1, helper_a. Tools:
[docs/tools.md](../../../docs/tools.md#the-data-move-data-to-rustmjs---write-data-checkmjs-data-guards-checkmjs-round-13).

## Summary

- **2,555 data objects** of the 177 game and engine units that are not multiplayer, Direct3D/Glide or script editor: the tool moves
  **2,198 (86.0%) alone**; **357 need a hand** (336 start-up objects, 18 of them with a vtable as well; 2 that clang split; 1 statement it
  cannot read) (Observed, 2026-12-21, `data-to-rust.mjs --survey`).
- **The C++ side is written for all 177 units** (176 files changed): every object sits under `#ifdef RUST_DATA_<GROUP>_AUTO` or `_HAND`,
  all off by default. With every group off the 176 files preprocess to the same tokens in 9 define sets, and their objects are byte-identical
  without debug information in 6 clang builds (below).
- **Wave 1** is the group `first`: ten units of different kinds; `first_auto` on and `first_hand` off is the half-on case.
- **The object-file check** (`data-check.mjs`) caught the three planted faults on the journal pilot (below; the gate on the linked wave 1
  build: below).

## The groups (`tools/data-groups.mjs`)

| Group | Units | AUTO | HAND | Bytes |
|---|---|---|---|---|
| first (wave 1) | 10 | 150 | 51 | 1,000,422 |
| bosses | 14 | 157 | 52 | 15,791 |
| levels (level scripts, script machinery, world map) | 29 | 195 | 34 | 883,750 |
| ai (AI, pathfinding, avoidance) | 12 | 112 | 8 | 228,198 |
| screens (`new_*` screens, interface, conversations) | 25 | 589 | 76 | 301,398 |
| scene (level drawing, shadows, cutscenes, effects) | 15 | 277 | 44 | 53,007,251 |
| party (characters, items, spells, player, main loop) | 15 | 241 | 59 | 4,549,466 |
| ui (VSDK widgets, keys, mouse) | 8 | 85 | 4 | 11,026 |
| gr (VSDK drawing, bitmaps, lights) | 14 | 178 | 9 | 1,447,925 |
| anim (skeletons, effects, maths) | 14 | 100 | 11 | 7,567,912 |
| engine (memory, files, console, timers, sound) | 20 | 114 | 9 | 1,620,906 |

Observed, 2026-12-21. A unit is in exactly one group; the first rule that matches its object name decides.

## How an object moves

- **C++** (`data-to-rust.mjs --write`, `tools/data-source.mjs`): the statement that defines the object is found from the debug
  information's line, and wrapped:
  ```
  #ifdef RUST_DATA_FIRST_AUTO   // data-to-rust
  extern int frametime_history_index __asm__("vsdk_frametime$_ZL23frametime_history_index");
  #else
  static int frametime_history_index = -1;      // 0x5a5754  -1 = history needs a reset
  #endif   // data-to-rust
  ```
  The original lines stay as they were. Neighbouring statements of one kind share a guard. A statement with one object by hand is HAND
  as a whole. A conditional that opens before the statement and closes in it (`#ifndef RUST_INPUT_OS` / `static` / `#endif` /
  `CRITICAL_SECTION os_critical_section;`) is taken into the guard. `--unguard` takes the guards out again.
- **Names.** An object with external linkage keeps its symbol. One with internal linkage (a file `static`, a namespace-scope `const`, a
  function's `static`) is exported as `<unit>$<symbol>` (`vsdk_console$_ZL5token`), so two units' statics of one name never meet. A
  function's static becomes a reference to an extern of its own C++ name, because block-scope extern declarations of one name are one
  entity in C++ (two functions' `local` clashed, Observed):
  ```
  extern vector3 data__ZZ21ix_point_box_oriented...E5local __asm__("vsdk_unnamed_ix_0x53ac20$_ZZ21ix_point_box_oriented...E5local");
  vector3 (&local) = data__ZZ21ix_point_box_oriented...E5local;
  ```
  The address table never had file statics (`tools/addr-table.mjs` skips them), so it needs no change.
- **Rust** (`src/rust/pathfinding/src/data/`): `<group>/<unit>.rs` (generated, AUTO), `<group>/hand_<unit>.rs` (the tool's first version,
  then the lane's: never overwritten), `mod.rs` (one module per group and kind, behind the cargo feature `data_<group>_<kind>`; all of it
  behind the feature `data`, at the end of `lib.rs`), `manifest.tsv`.
- **Values** come from the reference build (`link-build --rust --data-ref`): every group off, `-fdata-sections` (each object in its own
  section, so its size and alignment are exact) and `-fstandalone-debug` (each object describes every type; without it 120 objects had an
  incomplete type, `RealtimeTimer` among them, because no game unit describes it). The alignment is the C++ section's: the Rust type gets
  a wrapper `Al<n>` where that is more than the type's own.

### What needs a hand

| Reason | Objects |
|---|---|
| start-up: its own start value is computed, or its constructor or destructor runs, at start-up | 318 |
| start-up and a vtable | 18 |
| clang split it into parts (`unit.0`, `.1`, `.2`) and its source has a constructor | 2 |
| its statement could not be read (`resolution_table`: a `#define` inside the region) | 1 |

The start-up objects by type: `console_command` 141, `GameTimer` 37, `gr::Mode` 30, `Color` 26, `RealtimeTimer` 14, `StringPool` 13,
`CmdLineParam` 11, `tutorial_str_ref` 5, `ui_window` 4, `Player` 4, the rest 1 to 3 each. They are helper_b's start-up device's.
**"Address used at start-up" is no longer a reason** (step 0 item 3): an object that start-up code only mentions (its address passed to
another object's constructor, as `level_mempool_buffer`'s 51 MB) and that has no start-up code of its own moves alone; the manifest notes
it. Round 12's survey flagged 389 + 146 dynamic initialisers among 3,396 objects (all units, editor and multiplayer included).

## The object-file check (`tools/data-check.mjs`)

Per object, C++ reference against the Rust library the build linked: size (DWARF, and both objects' own sections), alignment, constant or
variable, every byte outside a pointer, and each pointer's target (a name and offset; a static's new name counts as its old one; a
literal by its whole text, a NUL inside it included). The build's own C++ objects must no longer define the object, and must refer to
the Rust name where the reference code used it. Anything it cannot compare is reported and fails the run.

**On the journal pilot** (round 12's `data_pilot` library, `--cpp` mode, Observed 2026-12-21): 33 of 37 the same; 4 differences, all
explained: three objects 24 or 456 bytes in C++ are 32 or 464 in Rust (`A16` pads a type to a multiple of its alignment: Rust cannot
do otherwise), and `journal_repeat_timer` is -1 in Rust and 0 in the C++ object (the C++ constructor writes -1 at start-up). Since then a
padded object passes when its tail is zero and is counted. With the pilot's Rust compiled alone, the three planted faults:

| Fault | Planted in | Caught as |
|---|---|---|
| a wrong number | `journal_button_defs[1].pos[2][1]` 35 to 36 (`.data`) | `bytes: 1 differ, first at +120` |
| a wrong constant | `journal_list_width[1]` 318 to 319 (`.rdata`) | `bytes: 1 differ, first at +4` |
| a pointer to the wrong text | `journal_scrollbar_names[0]` "ScrollBarMid640.tga" to "...64O.tga" | `+0: text: C++ "ScrollBarMid640.tga", Rust "ScrollBarMid64O.tga"` |

The first run also showed that rustc gives an 8-byte `int[2]` alignment 4 where clang gives 8; the generator now takes each object's
alignment from the reference.

**All groups** (every switch on, the generated and first hand files compiled alone with rustc, Observed 2026-12-21): 2,555 of 2,555 the
same; 354 of them start-up objects (size, alignment and kind only: their value is the globals image's), 246 padded.

## With every group off nothing changes

Observed 2026-12-21, the 176 guarded files against 218c66c7:
- `data-guards-check.mjs`: 1,584 of 1,584 preprocessings the same (9 define sets: plain, settled, `--rust`, `--rust-check`, `--retire` of
  every module, `--config fixed` 64-bit; VC6 shipped, fixed, experimental). A planted extra declaration outside a guard was caught in all 9.
- Each unit compiled with the define set and flags of main's builds of 218c66c7's sources (plain, settled, `--rust`, `--rust-check`,
  `--config fixed` x64, `--retire` 64 modules), debug information stripped and the time stamp zeroed: identical to main's objects.
- Every group on: all 176 units compile (`--rust` and `--rust-check` define sets).
- The Rust library without features: `mod data` is behind the feature `data`, at the end of `lib.rs`.

## Safety notes

- **An extern in another Rust module with another type** (`static mut spells: u8` in 11 places, `living_list: u8` in 25): with the
  definition now in the same crate, rustc keeps one LLVM global typed as bytes, mutable, and does not fold reads (a test crate, both orders
  of the two modules, `--emit=llvm-ir`: `@X = global [4 x i8]`, the reads stay loads; Observed 2026-12-21).
- **The build configuration.** The values are those of the experimental 64-bit build (`FIXED_BUILD`, `EXPERIMENTAL_BUILD`). A `--config
  fixed` Rust build with a group on would take them too; none was found that differs, but it was not searched (Unknown).
- **Padding:** a padded object is larger in Rust than in C++; nothing reads past a C++ object's end on purpose (Inferred).
