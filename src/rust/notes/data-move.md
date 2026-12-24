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
- **The object-file check** (`data-check.mjs`) caught the three planted faults on the journal pilot and again in the linked wave 1 build
  (the gate, below). In the game all three were seen too: the wrong text stops the game at start-up, the other two show in the options
  screen's screen trace, pictures and captures.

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
| editor (the script editor; added 2026-12-21, stage 2) | 2 | 31 | 130 | 165,975 |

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
- The Rust library without features (`mod data` is behind the feature `data`, at the end of `lib.rs`): built from this branch and from
  218c66c7's `src/rust/pathfinding` (`git archive`), its 297 archive members are identical with the debug information stripped.
  (main's own `build/rust-pathfinding` was no reference: rebuilt at 17:32 from a newer main, `rs_input_os_*` differed.)
- With wave 1 on: `--rust --data first_auto`, `--rust-check --data first_auto` and `--retire khosani_lab,phoenix,ls_common --data
  first_auto` link with unresolved 0 and multiply defined 0.

## Wave 1 and the gate (2026-12-21)

**Wave 1** = the group `first`, AUTO on, HAND off (Observed):

| Unit | Kind | AUTO | HAND |
|---|---|---|---|
| game/ai.cpp | string pointer tables; a start-up object (`ai_prof`) | 18 | 8 |
| game/new_options.cpp | constants (`.rdata`), the button table | 15 | 0 |
| game/item_paging.cpp | large `.bss` (950 KB of file-static buffers) | 5 | 1 |
| game/spells.cpp | `spells`: declared `u8` by 11 Rust modules, read by multiplayer | 15 | 2 |
| game/gamesound.cpp | file statics, string tables, the glue tables pointing at them | 18 | 1 |
| game/level_script_eleh.cpp | a level script | 5 | 1 |
| vsdk/frametime.cpp | 14 file statics | 23 | 0 |
| vsdk/unnamed_ix_0x53ac20.cpp | function statics (two split by clang: HAND) | 11 | 2 |
| vsdk/gr.cpp | shared with the graphics back ends (`gr_screen`, gamma, fade) | 19 | 34 |
| vsdk/console.cpp | statics with a pointer to a static (`token_write_ptr`) | 22 | 2 |

`link-build --rust --data first_auto`: unresolved 0, multiply defined 0; `data-check.mjs --build`: 150 of 150 the same (30 padded). The
game agent's acceptance: `R13\game` (requested 17:28).

**The gate:** the three faults planted in the generated Rust of wave 1 (never committed), the exe linked (`--out build/w1-gate`):

| Fault | Planted | data-check (linked build) | In the game |
|---|---|---|---|
| a wrong number (`.data`) | `options_button_defs[1].pos[2]` 145 to 146 | `bytes: 1 differ, first at +120` | options screen (`writer-ui-options`): screen trace `B12 1 rect: 185,145,7,40 / 185,146,7,40`, 11 of 21 pictures, captures, GL and Gr traces from frame 139; state trace identical |
| a wrong constant (`.rdata`) | `options_sfx_slider_size[2]` height 20 to 21 | `bytes: 1 differ, first at +20` | the same run: `W 1 args: 94,155,94,20 / 94,155,94,21` |
| a pointer to the wrong text | `surface_type_names[1]` "stone" to "stome" | `+8: text: C++ "stone", Rust "stome"` | `surfaces_parse_table` raises `DebugError` at start-up and the game ends before the menu (both scenarios); so it was run apart, the other two in a second gate exe (`build/w1-gate2`) |

All Observed, 2026-12-21, slots a and d, the clean wave 1 exe beside each gate exe in one folder.

## What stage 2's hand lanes find

- **357 objects under `_HAND`**, the C++ guard already written: a lane edits only `data/<group>/hand_<unit>.rs`, whose first version holds
  each object with the right type and size and the C++ object's bytes (zero for a start-up object), marked `// BY HAND: <reason>`.
- **Start-up objects (336)** need helper_b's device: with `_HAND` on, the C++ no longer constructs them. 141 are `console_command`s.
- **Not guarded (1):** `resolution_table` (game/summoner.cpp; `FIXED_BUILD` makes it writable, and the tool found a `#define` in the region):
  its guard is a hand edit in C++.
- **Left in C++ (44):** 8 glue tables of the Rust builds, 2 compiler copies of a local's start value, the statics of `cpp_*` reference copies.
- **Not in this round:** the units of multiplayer, Direct3D and Glide, and the script editor (`unitClass` in `data-groups.mjs`).
- After a source change in a guarded unit: build `--data-ref` again, then `data-to-rust.mjs --write --units <unit>` (it reads the clean text
  through the guards and rewrites them; it never overwrites a `hand_` file).

### Corrections and open points (2026-12-21, evening)

- **A test build overwrote wave 1's library (Observed).** `--rust-check --data first_auto` shares the cargo target folder of `--rust --data
  first_auto` (same features) and ran its cargo while the second gate's faults were in the source: from 17:39 that library held the two
  options faults (the wave 1 exe itself was linked at 17:23 and stayed clean; its gate runs above used it). The `--rust-check` exe of that test
  holds the two faults: a link test only. Wave 1 was relinked after the merge of 5ca1bf9d. Lesson: plant faults only with no other build queued.
- **Names across the cpp_ rename (Observed, lead 18:10):** with the editor slots of 5ca1bf9d, `--rust` renames `ix_ray_box_oriented` to
  `cpp_ix_ray_box_oriented`, and its statics' symbols with it; data-check reported 3 of wave 1 NOT COMPARED. Both tools now match names through
  `normalName` (tools/exe-objects.mjs), and a static's exported name is the normalised one, so it does not change with a module's rename.
  The three stay moved (a reference copy's static in Rust is harmless); the generator leaves the statics of a `cpp_*` copy alone, so a new
  `--write` of that unit would drop them. After the merge: `--data first_auto` relinked, data-check 150 of 150 the same (also the `--retire`
  test build); a survey of the new reference (from the guarded sources) agrees with the manifest but for those three.
- **The table image read file statics by Sum.exe address** and the 64-bit address table never had rows for file statics, so every build read
  other bytes there (`feedback`, `surfaces`; lead/requests.md). `tools/addr-table.mjs` now gives a moved static (`<unit>$_ZL...`) its row;
  the device itself is helper_b's.
- **In-game half of the gate with helper_b's fixed table image and globals image v2: not run** (not on main when this was written). The game
  saw all three faults without them (above).

## Stage 2: waves 2 and 3 (2026-12-21, evening; helper_a)

Base 9c0bf91c; no guarded unit's source had changed since stage 1's reference (Observed: `git diff a9166a28 9c0bf91c` touches only glue,
`table_image.cpp` and notes), so the generated Rust of stage 1 was used as it was. Reference rebuilt in this worktree (`--rust --data-ref`).

**Wave 2** (chosen by risk: the large `.bss` and the data shared with the back ends): `first_auto` plus the AUTO of scene (53 MB, among it
`level_mempool_buffer`), anim (7.4 MB), party (4.5 MB), engine (memory, files, sound: 1.5 MB) and gr (the OpenGL back end's, 1.4 MB):
910 objects beyond wave 1's 150, 68.7 MB. Observed:
- `--rust --data first_auto,scene_auto,anim_auto,party_auto,engine_auto,gr_auto`: unresolved 0, multiply defined 0 (folder `-data-6groups-0790a8`).
- `data-check.mjs`: first 1054 of 1060 the same; the 6 were `levelrender_fan3` to `fan8` ("the reference code uses it, the build's C++
  does not refer to the Rust name"). Their only user in the reference object is `levelrender_fan_tables`, itself moved: clang had no
  code reference to them at all (relocations, `llvm-objdump -r`). The check now skips references from inside a moved object's own section
  (338f70a5): 1060 of 1060 the same, 98 padded.
- **Gate** (planted in the generated Rust, never committed, built as `--out build/w2-gate`, nothing else of that feature set building):
  a number (`loading_bar_size[1][1]` 35 to 36, `.data`): `bytes: 1 differ, first at +12`; a constant (`character_size_heights[1]`
  0x3fe66666 to ...67, `.rdata`): `bytes: 1 differ, first at +4`; a pointer to the wrong text (`species_table[1].name` "Jekhar" to "Jekhaq"):
  `+16: text: C++ "Jekhar", Rust "Jekhaq"`. 3 of 3 caught; the files restored by `git checkout`. No in-game fault run (a wrong text can end
  in a modal error box on the owner's desktop; the game agent can run one on request).

**Wave 3** = every group's AUTO (`--data auto`, 12 switches: wave 2's six and bosses, levels, ai, screens, ui and the new `editor`), 2,229
objects, 69.7 MB. Observed: unresolved 0, multiply defined 0; data-check 2229 of 2229 the same (245 padded, 1 over-aligned, below).
9 new clang warnings, all `duplicate 'extern' declaration specifier` in `game/new_dialogue.cpp`: its tables are declared through the macro
`DLG_RDATA`, which is `extern const` under `RUST_DIALOGUE`, so the guard's `extern DLG_RDATA int ...` reads `extern extern const`. Harmless
(one `extern`); left as the generator writes it, so a new `--write` gives the same text.
- **Gate** (as wave 2's, `--out build/w3-gate`): a number (`ls_worldmap1_num_encounter_levels` 12 to 11, `.data`): `bytes: 1 differ, first
  at +0`; a constant (`assess_page_size[1]` 9 to 10, `.rdata`): `bytes: 1 differ, first at +4`; a pointer to the wrong text
  (`ls_worldmap1_encounter_levels[0]` "Rand-Forest01" to "...02"): `+0: text: C++ "Rand-Forest01", Rust "Rand-Forest02"`. 3 of 3 caught.

**data-check changes from the lanes' builds** (Observed on data_a's and data_b's builds, and on wave 2):
- uses inside the reference's static initialisers and exit destructors (`_GLOBAL__sub_I_*`, `__cxx_global_var_init*`, `__dtor_*`) no longer
  count as code use: a start-up object's own initialiser is replaced by its start value or `rs_startup_<unit>` (data_a's rule, 76 of 955
  false DIFFERENTs; c6fe1e15);
- a Rust alignment that is a multiple of the C++ one passes and is counted: `ls_wolongcaverns_ptrap_pos` (a 12-byte `vector3`, C++ 8) is
  padded to 16 by `Al8`, and LLVM gives the 16-byte global alignment 16 (data_b; 40d96ca4). Alignment is a minimum, so nothing reads it wrong
  (Inferred).

**The group `editor`** (added at helper_b's request, 369d1d2b): the script editor's two units, 161 objects (31 AUTO, 130 HAND: 125 windows
and buttons with vtables, the defaults table, the status timer, the pool, two console commands), guards written from 9c0bf91c's text. With
the group off the two units preprocess to the same tokens in 9 define sets; `cargo check` with both features clean. The start-up slot and
the HAND file are helper_b's. Its unit class stays "script editor" for the census.

## All data on (2026-12-21, late evening; helper_a)

Built from this branch with the lanes' and helper_b's work merged in for the build (helper_b 6c6a444c, data_a c1f73e99, data_b 41706ac7,
data_c 0bb46e54; two conflicts, `startup.rs` and `modern/rust_startup.cpp`, resolved as the union of both sides). All Observed:
- `--data all` (24 switches): `--rust`, `--rust-check` and `--retire` of the lead's 64 modules each link with unresolved 0 and multiply
  defined 0 (the `--retire` count from its `link.txt`: no undefined or duplicate symbol); data-check 2,716 of 2,716 the same on each (484
  start-up objects by size, alignment and kind only; 254 padded; 1 over-aligned). On `--retire` it first reported 1,529 DIFFERENT, all "the
  reference code uses it, the build's C++ does not refer to the Rust name": the retired bodies are gone, so the rule is not applied in a
  `--retire` build (41fd81dc).
- **The default (5ef9a51a):** `--rust`, `--rust-check` and `--retire` with no `--data` turn every group on; `--data none` turns them off.
  Default `--rust`: links 0/0, data-check 2,716 of 2,716, its `defines.txt` identical to `--data all`'s. `--rust --data none`: links 0/0.
  `--rust-check` and `--retire` by default: the same defines as their `--data all` builds above (Inferred from the code; not rebuilt).
- **Other builds unchanged:** the change acts only with `--rust`, `--rust-check` or `--retire`. The 61 units whose source differs from
  9c0bf91c preprocess to the same tokens with every group off in 9 define sets (plain, settled, `--rust`, `--rust-check`, `--retire`, fixed
  x64; VC6 shipped, fixed, experimental): 549 of 549. Strict sweep: 5,618 matched, 0 lost (`check.mjs`, 0 errors). The 32-bit clang build
  was not preprocessed separately (Inferred: no `RUST_DATA_*` define can be set there).
- `tools/spike-build.mjs` now passes the build's groups to cargo (read from `defines.txt`); not run.
- **HAND needs AUTO** (the lead, after data_c): `--data <group>_hand` adds `<group>_auto` and says so.

### The census on the all-data `--rust` (2026-12-21, `cpp-census.mjs --rest`, Observed)

108 live game and engine data objects are still defined in C++, none of them the game's own data:

| What | Objects | Reason |
|---|---|---|
| `startup_slot_<unit>` | 61 | the start-up device's slots (one per unit with start-up objects): each keeps the unit's place in the initialiser order and calls `rs_startup_<unit>`. They go at the switch ("Before the switch") |
| type information `_ZTI*` / `_ZTS*` | 38 | of the C++ classes whose virtual tables are still C++ (the widgets, `obj`, `container`, `effect_object`, the dialogue box, the camera sequences): compiler output, they go with the vtables (round 15, the glue's 22) |
| the virtual table `_ZTV9ui_slider` | 1 | the list box lane's (this round: "its three virtual tables and `ui_slider`'s") |
| glue descriptor tables `game_sound_gs_d`, `tables_game_gs_d`, `tables_game_credits_text_width`, `tables_game_dlg_names`, `files_cmdline_head`, `mem_time_ft_d`, `mem_time_timer_d`, `mem_time_ts_d` | 8 | constants inside `#ifdef RUST_<MODULE>` that hand the Rust the addresses of file statics (rounds 7 to 12). With the statics in Rust they are no longer needed; they go with the glue (round 15) |

Also live and C++ but outside this round (census classes): Direct3D and Glide 214, multiplayer 410, glue 476, harness 190, host 470; the
script editor 1 (Observed with `llvm-nm`: `startup_slot_script_editor`, counted in its own class).

## Safety notes

- **An extern in another Rust module with another type** (`static mut spells: u8` in 11 places, `living_list: u8` in 25): with the
  definition now in the same crate, rustc keeps one LLVM global typed as bytes, mutable, and does not fold reads (a test crate, both orders
  of the two modules, `--emit=llvm-ir`: `@X = global [4 x i8]`, the reads stay loads; Observed 2026-12-21).
- **The build configuration.** The values are those of the experimental 64-bit build (`FIXED_BUILD`, `EXPERIMENTAL_BUILD`). A `--config
  fixed` Rust build with a group on would take them too; none was found that differs, but it was not searched (Unknown).
- **Padding:** a padded object is larger in Rust than in C++; nothing reads past a C++ object's end on purpose (Inferred).

## The retired build (round 15 stage 2, 2026-12-23)

The last data objects of the game's units leave C++ under `RUST_DATA_RETIRED` (row `data` of `--retire`, cargo feature `retired_data`);
`src/rust/pathfinding/src/retired_data.rs` defines them under the same symbols:
- the address tables `tables_game_gs_d`, `tables_game_credits_text_width`
  and the names `tables_game_dlg_names`;
- `lamp_glow_bitmap`, `lamp_glows`, `lamp_glow_count`;
- `EAXDirectSoundCreate` of `src/link/x64_stubs.c`, which the retired link leaves out.

The tables of `vsdk/cmdline.cpp`, `frametime.cpp`, `timer.cpp` and `timestamp.cpp` and the build stamp go with their modules' rows (`files`, `mem_time`; [s2_system.md](s2_system.md)).

The tables' entries were generated from the relocations of the C++ objects. The `startup_slot_*` flags go with the slots ([startup.md](startup.md), section 7).
The data tables' function pointers (`gameseq_state_table`, the level script tables, the tutorial's conditions) name the C++ symbols; the owners' alias rows resolve them.
