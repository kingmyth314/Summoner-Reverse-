# Round 12's two pilots: the data and the glue (2026-12-20)

**Summary.** Two small tests of how much of the work after round 12 a tool can do.
- **Data** (for round 13): `tools/data-to-rust.mjs` writes Rust definitions for a unit's data objects from its clang object.
  For `game/new_journal.cpp` it wrote 36 of 37 alone; the 37th, a timer whose constructor ran at start-up, took one hand-written
  definition. Of the census's **2,460 live game and engine data objects it raises no flag on 2,037 (82.8%)**; 345 of the rest are dynamic
  initialisers (Observed). The Rust it writes for all 211 units compiles, size asserts included; only the journal's has been linked and run.
- **Glue** (for round 15): `tools/glue-collapse.mjs` follows each callback of a module through the machine code. For `ls_common`
  **108 of its 167 callbacks** are chains of single jumps into another module's Rust. With `ls_common` retired, Rust calls that Rust
  directly and the 108 C++ callbacks are compiled out; 11 forwarders in other modules' glue lost their last caller (no longer live, still
  linked) (Observed).
- **Both exes play 4 of 4 scenarios identically to the settled build** (state, screen, drawing, OpenGL and picture traces, captures; game
  agent, 16:25). Not run: helper_b's globals image (not on base.txt yet).

## How it is built

| | Data pilot | Glue pilot |
|---|---|---|
| switch | `--rust --define RUST_DATA_PILOT` | `--retire <list with ls_common>` (the rehearsal exe) |
| Rust | cargo feature `data_pilot`: `src/rust/pathfinding/src/data_pilot.rs`, generated `data_pilot/journal_gen.rs` | cargo feature `retired_ls_common`: `#[cfg_attr(feature = "retired_ls_common", link_name = "rs_<target>")]` on each collapsed declaration's own line (`ls_common/defs.rs`, `common.rs`) |
| C++ | `game/new_journal.cpp`: the definitions under `#ifndef RUST_DATA_PILOT`, `extern` declarations in the `#else` | `modern/rust_ls_common.cpp`: the 108 definitions under `#ifndef RUST_LS_COMMON_RETIRED` |
| exe | `Sum-exp-clang-x64-rust-datapilot.exe` (folder `build/link-exp-clang-x64-rust-datapilot`) | `Sum-exp-clang-x64-rust-retire-56modules.exe` |

`tools/link-build.mjs` (approved by the lead, 2026-12-20): `DATA_PILOT` is no longer in `RUST_MODULES`, so `--rust` and `--rust-check`
do not define `RUST_DATA_PILOT`; `--define RUST_DATA_PILOT` passes the cargo feature `data_pilot` and adds `-datapilot` to the folder
and exe name; `--retire` with `ls_common` passes `retired_ls_common`. Cargo builds each feature set in its own target folder
(`build/rust-pathfinding-<features>`), so the library of a normal `--rust` build is never replaced.

**Do the normal builds change? Code and data no; debug information yes (Observed unless marked).**
- **Rust library without features** (what `--rust`, `--rust-check` and every normal build link), built twice in the same folder: from this
  branch and with the prep commit's four Rust files put back (16:04). The disassembly is identical and, with the debug information
  stripped, the main object is byte for byte the same. The first try (16:01) differed in one data byte, a panic location: an attribute
  line above a declaration in `ls_common/common.rs` moved the lines after it, so `glue-collapse.mjs` now writes the attribute on the
  declaration's own line. Still different: 24 bytes of the archive, 8 of them in the main object, of which 4 are in its CodeView
  (`.debug$S`); the other 4 are outside its sections (Inferred: the section checksums in the symbol table) and the remaining 16 in
  other archive members or the archive's own tables (not located).
- **C++**: `game/new_journal.cpp` and `modern/rust_ls_common.cpp` compiled at the prep commit and at this branch from the same path,
  under the settled, `--rust` and `--rust-check` define sets: with the debug information stripped (and the COFF time stamp zeroed) all six
  pairs are identical. With debug information, five of the six differ: the guards move later lines, so the DWARF line tables differ, and
  the 64-bit exe keeps DWARF. (`#line` directives after each guard would keep the lines; not done: the lead decides.)
- **The empty slot hooks**: from the approved change, `--rust` no longer defines `RUST_DATA_PILOT`, so the lead's two empty slot
  functions (`modern/rust_data_pilot.cpp`, called from `experimental/exp_hooks.cpp`) are no longer compiled into a normal `--rust`
  exe: two calls less. Settled and plain builds never defined it.
- `node tools/check.mjs` (`VC6_STRICT=1`): 5,618 matched, 0 lost; docs, paths and setting names clean (16:01).

## Pilot 1: the data of `game/new_journal.cpp`

**The unit (Observed).** The quest journal (round 9's `side_screens`, no porter's this round; `lanes12.md` lists only its static
initialiser, under "not this round"). 37 objects: 10 constant tables (numbers, arrays, one array of structures), the button table (19
structures with a `char[36]` name), an array of two pointers to string literals, 24 variables in `.bss` (numbers, pointers, arrays,
an array of 19 structures), and `journal_repeat_timer`, a `RealtimeTimer` whose constructor (`value = -1`) was the unit's only
dynamic initialiser. No structure in it holds a pointer to another global or a function, and no name is mangled: an easy unit
(the survey below covers the harder ones).

**The tool** (`tools/data-to-rust.mjs`, docs/tools.md). llvm-mingw ships no `llvm-dwarfdump`, so the tool reads the object itself: the
COFF symbols, section bytes and relocations, and a DWARF 4 reader for the types. Per object it writes:
- a `#[repr(C)]` structure per C++ structure, members at the DWARF offsets (explicit padding where needed), with a compile-time size
  assert; a union, a bitfield or a packed layout becomes its bytes with the C++ size and alignment;
- the start value from the section bytes: integers, floats as `from_bits` (exact), `char` arrays as byte strings, pointers from the
  relocations (a string literal becomes `c"..."`, a global `&raw const`, a function `Some(f)` or `f as *mut c_void`), `.bss` as `zeroed()`;
- constants as immutable statics (`.rdata`), variables as `static mut`, under `#[export_name]` (the C++ name);
- **the alignment clang gives**, which the debug information does not hold: an array of 16 bytes or more gets `align(16)` (clang reads
  such arrays with `movdqa` / `movaps`). In the linked exe all 12 such journal objects sit on 16-byte addresses (Observed, map);
- a type the object only declares (clang describes a class with an out-of-line constructor only where that constructor is) is looked up
  in the other objects of the folder (`RealtimeTimer`).
It marks `BY HAND`, with a zeroed placeholder: a dynamic initialiser, a vtable, internal linkage (a file `static`: the C++ must make it
`extern` first), no debug information, a non-zero pointer without a relocation, a relocation outside a pointer field, a pointer into
`.rdata` that is not a string literal, a type larger than the symbol's room. (The last three were added after a review, so that nothing
is emitted wrong without a flag; they changed nothing in the journal.)

**Times (Observed, `date`; agent times, not a person's).** Unit chosen about 15:27. The by-hand sample (`R12\pilots\hand8.rs`: 8 objects,
the button table among them) was written from the source I had read from 15:24; only its writing was timed (15:29:08 to 15:29:25), so
**the by-hand rate is not measured**. It compiled at once, and its 8 values are identical to the tool's (compiled and compared byte for
byte, 16:17). The tool's first version: 15:29 to 15:33 (about 1 s per unit). The C++ guards (a 20-line script), the hand definition,
Cargo and link-build: to about 15:38. First link 15:43: one fault, the hand-written timer needed its own `RealtimeTimer` type (the
generated one is emitted only with an object that uses it). The exe linked at 15:55 (two builds of about 6 to 11 minutes, shared machine).
So 37 objects took about 15 minutes of work plus the builds; the definitions themselves were seconds.

**Checked (Observed).** The exe links (unresolved 0, multiply defined 0). The map shows every journal name defined by the Rust library
and no `_GLOBAL__sub_I_new_journal.cpp`. `cpp-census.mjs --rest`: game constants 153 to 143, variables 2,307 to 2,280 (37 fewer),
static initialisers 146 to 145, objects Rust reads through C++ definitions 1,282 to 1,265.
**Scenarios** (game agent, 16:25, against its settled build of 7f28d2f8, `--pixtrace 60 --gltrace`, both runs in one folder):
`screens-journal` (1,800 frames), `side_screens-journal-scroll-v2` (2,380), `writer-journal-shop` (3,375), `writer-r9-journal-automap`
(2,400): state trace, screen trace, `GrTrace`, `GlTrace`, `PixTrace` identical, 25 captures byte-identical. All four open the journal with
the player's keys and clicks. **Not run:** helper_b's globals image (at `WinMain` and after `GameInit`): not on base.txt at 16:25.

**The survey (Observed, `data-to-rust.mjs --survey` on main's `--rust` build of 7f28d2f8, 16:28).** All 3,396 data symbols of 211 game
and engine objects; the 2,460 the census calls live (its `--rest` set, joined by unit and name):

| Answer | Live (2,460) | All (3,396) |
|---|---|---|
| the tool alone (no flag) | **2,037 (82.8%)** | 2,692 (79.3%) |
| dynamic initialiser | 345 | 387 (130 of them the script editor's) |
| dynamic initialiser and vtable (C++ objects with virtual functions) | 17 | 145 |
| internal linkage (with or without debug information, or a dynamic initialiser) | 53 | 164 |
| pointer into another section, vtable alone, a type larger than its room | 8 | 8 |

With `--rsdir` it wrote all 211 units' Rust; **all 211 compile** (`rustc --emit=metadata`, which evaluates every start value and size
assert). Getting there took three fixes, each caught by the asserts or the compiler: unions, bitfields and packed layouts as bytes; an
alignment larger than the size (a `PTR32` field in a union); a function address in a `void *` field. "No flag" means the tool raised none
and the result compiles; it has been linked and run for the journal only.

## Pilot 2: the glue of `ls_common`

**The module (Observed, `cpp-census.mjs --rest` on main's rehearsal exe).** `ls_common` (the level scripts' machinery, retired in the
rehearsal exe) has the second most "callbacks whose target is Rust" (140, 257 instructions: almost all one jump); `boss_ai` has more but
no retire row. Its glue `modern/rust_ls_common.cpp`; its Rust `src/rust/pathfinding/src/ls_common/`.

**The tool** (`tools/glue-collapse.mjs`, docs/tools.md). It does not trust the census's rule of thumb. For each function of the module's
glue object that its Rust declares and calls, it disassembles the hops: a hop counts only if the function is exactly one `jmp` (padding
aside), so arguments and result pass untouched; a chain that ends in a Rust export collapses. A callback that other C++ also calls is left.
`--write` adds the `cfg_attr(..., link_name)` on the Rust declaration's line (the same declaration, so the call sites need no change) and
puts the C++ definitions, one line or several, under `#ifndef RUST_<M>_RETIRED`. The list here came from main's rehearsal build of the
same sources; the new build confirmed it (the census, below).

| ls_common's callbacks (167 its Rust calls) | |
|---|---|
| collapse: chains of single jumps into Rust | **108** |
| own work (an error text, a conversion, a loop) | 30 |
| adjust the arguments, then jump (`c->ai.reset()`: `add rcx, 0x348; jmp`) | 20 |
| a forwarder on the way is not one jump (its target is still C++, or does work) | 9 |

**Times (Observed).** Tool written about 15:30 to 15:35; a run takes 4 seconds. Its first `--write` (15:36) left 7 definitions over several
lines; teaching it those took 1 minute (15:37). The rehearsal exe linked at 15:47 with unresolved 0. So 108 callbacks in about 20 minutes,
of which the edit itself was seconds. (16:03: the attribute moved onto the declaration's line, for the byte check above; relinked 16:05.)

**Checked (Observed).** The census of the new rehearsal exe against main's: `ls_common`'s callbacks whose target is Rust 140 to 32, all its
other classes unchanged; 11 forwarders of other modules (`segments_intersect_xz`, `level_trigger_record_find`, `TextFile::ParseVector`,
...) are no longer live, their only caller was an ls_common callback; they are still compiled and linked. (The other differences between
the two census runs, 16 new report functions, are round 12's empty slots in the newer base, not the pilot.)
**Scenarios** (game agent, 16:25, against the settled build): `ls_iona-levels` (6,300 frames, 92 script events), `ls_temples-palace-sneak`
(7,200, 38 events), `ls_world-khosanistrng-act4` (3,600, 11 events), `characters-levels` (7,800): state trace, `GrTrace`, `GlTrace`,
`PixTrace` identical; the exe's `rust ls_common:` lines show no difference (`ls_iona-levels`: 447,604 Rust calls, 47 functions not called).
The game agent's summary names commit e61b7ed4; the glue exe in the folder from 16:06 was relinked from 1c34063e (same C++, the Rust
differs only in line numbers).

**What needed a human, or would.** The 20 "adjust" callbacks: a tool could write them too, as a small Rust function that adds the offset
and calls the export (not done). The 30 with work and the 9 behind C++ forwarders are round 15's real porting. The forwarders C++ to
Rust (68 in ls_common) stay as long as C++, the harness or the address table calls them.

## Estimates (Inferred)

- **Data, round 13.** 2,037 of the 2,460 live objects by the tool, in seconds. Per unit (171 units with live data) the rest of the work
  is the C++ guards and `extern` declarations (scriptable, as done here), a link and the runs. The journal took about 15 minutes of
  work without the builds: 171 x 15 min = **about 43 agent-hours** if every unit is done alone like the pilot; less if the guard script
  becomes part of the tool and units are batched per build (one build per agent, as the rounds do). The 423 others: 345 dynamic
  initialisers (most simple constructors like the timer: a few minutes each, so about 15 to 30 hours; but each changes the start-up
  order, which helper_b's device must check), 17 with vtables (helper_a's device), 53 file statics (the C++ must make each `extern`),
  8 odd. Together **roughly 60 to 75 agent-hours: a round of about 10 agents** at round 12's pace, with the scenarios as the limit
  (every unit's data is read by many).
- **Glue, round 15.** If `ls_common`'s mix holds (108 of 140 "target is Rust"), the tool collapses about **3,100 of the 4,061** such
  callbacks, and with the "adjust" kind added about 3,500, in seconds per module; the work is the builds and runs. The rest (about
  600 with work, plus the 1,600 functions of their own the plan counts) is porting. The forwarders C++ to Rust (2,430) only fall away
  once no C++ caller is left, so round 15 needs rounds 13 and 14 first.

## Open

- helper_b's globals image for the data exe (at `WinMain` and after `GameInit`): to run once the device is on base.txt.
- The debug-information difference of the normal builds (above): `#line` directives, or accepted. The lead decides.
- `data-to-rust.mjs` does not write the C++ guards; for round 13 it should (the 20-line script of this pilot is the start).
