---
title: Tools of the Rust port (removed)
parent: Projects
nav_order: 6.2
---

# Tools of the Rust port, removed 2026-12-24

From 2026-12-12 to 2026-12-24 each Rust module ran beside the C++ it replaced, and the tools on this page built and compared the two. The
64-bit game has been Rust alone since round 16, so they were removed. Their code is at the tag `rust-beside-cpp-2026-12-24`; the descriptions
below are kept as they were written, as the record of how the port was checked. What is still in use: [Analysis tools](../tools.md).

## `tools/pfgeom-difftest.mjs` and `tools/rust-build.mjs` (the Rust pilot)

Added 2026-12-12 ([Rust pilot](rust-port.md#pilot-2026-12-12)). The same day the crate became
`src/rust/pathfinding` (the pilot's unit is its module `pfgeom`) and `tools/rust-pfgeom.mjs` became `tools/rust-build.mjs`
([second module](rust-port.md#second-module-pathfindingcpp-2026-12-12)); the paths below are the new ones. The
difftest builds the crate with `--no-default-features` (the geometry module alone), because the search module needs
the game's globals.

`node tools/pfgeom-difftest.mjs [--cases N] [--seed S] [--no-run] [--features naive_f32|naive_int]` is the
differential test of the Rust port of the pathfinding geometry unit. It needs no game files. It builds:
- the Rust library;
- the C++ unit with `RUST_PFGEOM` (so its functions are `cpp_*`);
- the vector unit (for `vector2::normalize`);
- `src/rust/pathfinding/difftest/difftest.cpp`.

It compiles them with the 64-bit build's float flags (`-ffp-eval-method=double -O2`) into
`build/pfgeom-difftest/pfgeom-difftest.exe` and runs it.

The test builds a new synthetic navigation mesh every 2,000 cases: nodes, edges, transition walls, cells, BSP trees,
hashed grids and obstacles. It then compares the C++ and the Rust on N random queries per function (default 100,000)
for all 24 functions:
- return values, out-parameters and every global the unit writes;
- floats by bits, two NaNs as equal (counted and listed per function).

It prints a table per function, the first 5 differences with their inputs in hex, and some coverage counts (the
result codes of `seg2d_segment_intersect`, for example). Exit code 0 means no difference.

`--features` builds the crate with an experiment feature, to measure what the test catches. Never use them for the
game: run a plain build before linking the exe.
- `naive_f32`: f32 arithmetic everywhere.
- `naive_int`: Rust's saturating float-to-int conversions.

`--check-wrapper` builds and runs the game's check mode instead: `src/decomp/modern/rust_pfgeom.cpp` with
`RUST_PFGEOM_CHECK`, driven by `src/rust/pathfinding/difftest/checktest.cpp`, with an `exp_log` that prints. With the
plain library it must log no difference. With `--features naive_f32` it must log differences and still return the
C++ results.

**Observed** 2026-12-12: seeds 1-5, 0 differences, 2.9 s each; `naive_f32` 509,195 differences, `naive_int` 6,994.
`--check-wrapper`: 0 differences in 149 calls (plain); 111 in 149, 31 logged lines and every call returning the C++
result (`naive_f32`).
`cargo test` in `src/rust/pathfinding` runs the hand-made unit tests (13 for the geometry module; 17 with the second
module's 4).

`tools/rust-build.mjs` (`cargoBuildRust`) is the shared cargo step that link-build (`--rust`), the difftest and the
replay use. It finds `cargo` on PATH or in `%USERPROFILE%\.cargo\bin`, builds into `build/rust-pathfinding` (the
geometry module alone: `build/rust-pfgeom-only`; with an experiment feature, a folder with its name), and returns the
library's path.

## `tools/spike-build.mjs` and `tools/addr-table.mjs` (the inversion spike)

Added on the spike branch, 2026-12-15 (round 5; notes: `src/rust/notes/spike.md`). **On `main` since 2026-12-16**
(round 7: rebased onto the prep commit 20682d9 and merged; `link-build` now writes its `.addr` through
`tools/addr-table.mjs` too, with the `--retire` alias rows). Observed after the rebase: the spike exe and the `--rust`
exe play `walk-masad` identically over 4,800 frames, and both `.addr` files have 8,719 rows; the `--std` variant was
not rerun.
**`--no-cpp`** (2026-12-24, round 15), with `--from` a `link-build --retire all` folder: the linker is given none of the C++ objects (`game/`, `vsdk/`, `modern/`, `experimental/`,
`clang_support`), so the link itself proves that the exe needs no C++ of ours; a missing name is a link error (**Observed**: links and plays).

`node tools/spike-build.mjs [--from DIR] [--name NAME] [--std]` builds the 64-bit player exe with cargo. The Rust
entry is the bin crate `src/rust/game`. It calls the C++ `WinMain`, which comes in as `build/spike/libsumgame.a`: the
objects of link-build's last `--config experimental --compiler clang --arch x64 --rust` build (DIR, default
`build/link-exp-clang-x64-rust`), without the Rust library. The ported modules come from the pathfinding crate as an
rlib. The tool runs `cargo build --release --offline` and writes `build/spike/<NAME>.exe` (default
`Sum-exp-clang-x64-spike`) and its `.addr`. `--std` links Rust's std (the crate's feature `std`). Observed 2026-12-15:
the walk-masad trace is identical to link-build's `--rust` exe.
`tools/addr-table.mjs` (`writeX64AddrTable`) is the x64 `.addr` writer, moved out of link-build and shared by both tools.
*Added 2026-12-23 (round 15 step 0; `src/rust/notes/spike.md`, last section):* DIR may be a `link-build --retire` folder. Every 64-bit
Rust link of link-build now writes `DIR/retire.json` (the retired modules, their cargo features `retired_*`, the `/alternatename` alias
rows and the linker arguments made from them; empty lists without `--retire`), and spike-build passes the same to cargo: the features to
the crate (own target folder `build/rust-game-r<6 hex>`), the aliases to the link as a response file (`build/spike/<NAME>.link.rsp`,
`SUMMONER_LINK_RSP` in `src/rust/game/build.rs`) and the alias rows to the `.addr`. A `--retire` folder without `retire.json` (linked
before) is refused. **Observed 2026-12-23:** the retire-80 cargo exe links and plays 10 scenarios as link-build's retire-80 exe in every
trace; a normal spike gives the same `.addr` byte for byte as before the change.

## `tools/data-to-rust.mjs` and `tools/glue-collapse.mjs` (round 12's pilots)

Added 2026-12-20 (round 12; results in `src/rust/notes/pilots-r12.md`). Both read a finished 64-bit clang build; neither runs the game.

**`data-to-rust.mjs`** writes Rust definitions for the data objects of one C++ unit from its object file: the types from the DWARF
debug information (its own reader: llvm-mingw has no `llvm-dwarfdump`), the start values from the section bytes and relocations (string
pointers become `c"..."`), the alignment clang gives (arrays of 16 bytes or more: 16). Each structure gets a compile-time size assert;
a union, a bitfield or a packed layout becomes its bytes. What it cannot do (a dynamic initialiser, a vtable, internal linkage, no debug
information, a relocation it cannot place, a pointer into `.rdata` that is not a literal) it marks `BY HAND`, with a zeroed placeholder.
About 1 s per unit; the survey of all units about 10 s (`--rsdir` also writes each unit's Rust, to compile them all).

```
node tools/data-to-rust.mjs build/link-exp-clang-x64-rust/obj/game_new_journal.obj --except '^journal_repeat_timer$' --out FILE.rs
node tools/data-to-rust.mjs --survey build/link-exp-clang-x64-rust [--units RE] [--tsv FILE] [--rsdir DIR]
```

*Updated 2026-12-21:* the `--survey BUILDDIR` form above is round 12's. Since round 13 the survey takes no folder argument: it reads
`--ref DIR` (default: the `link-build ... --rust --data-ref` folder) and `--plain DIR` (default `build/link-exp-clang-x64`), as the
script's usage and the round 13 entry below say (`node tools/data-to-rust.mjs --survey [--ref DIR] [--plain DIR] [--units RE] [--tsv
FILE] [--rsdir DIR]`; Observed in its usage text).

Checked (Observed, 2026-12-20): `game/new_journal.cpp`, 36 of 37 objects generated, linked and run in the data pilot exe (4 scenarios
identical to the settled build); of the census's 2,460 live data objects it flags none on 2,037; the Rust of all 211 units compiles.

**`glue-collapse.mjs`** finds a module's callbacks (`rs_<m>_cb_*` that its Rust calls) that only pass the call on: it follows each through
the disassembly, and a hop counts only if the function is one `jmp`; a chain ending in a Rust export collapses. `--write` adds
`#[cfg_attr(feature = "retired_<m>", link_name = "rs_<target>")]` on the Rust declaration's own line (no line moves) and puts the C++ definition under
`#ifndef RUST_<M>_RETIRED` (link-build passes the cargo feature only for `--retire` with that module; it exists for `ls_common` so far).
About 4 s.

```
node tools/glue-collapse.mjs build/link-exp-clang-x64-rust-retire-56modules ls_common [--tsv FILE] [--write]
```

Checked (Observed, 2026-12-20): `ls_common`, 108 of 167 callbacks collapsed; the rehearsal exe links with unresolved 0, the census
shows them gone, and 4 level-script scenarios play identically to the settled build.

## `tools/retire-aliases.tsv` (round 15)

Added 2026-12-23 (`src/rust/notes/round15-s2-scripts.md`). When a module's whole glue file leaves the `--retire` build, its public C++ names
stay linkable as linker aliases onto the Rust exports. The rows stand in this table, one a line, tab separated: module, name as lld's map prints it
(`-` for an overloaded name), mangled symbol, Rust export. `link-build.mjs` adds them to the module's row of its `RETIRE` table, so `retire.json`
(for `spike-build.mjs`) and the `.addr` file have them too. A function that returns a structure through a hidden pointer cannot stand here: its
Rust export takes the arguments in another order. The linker gets all aliases in a response file, `retire-args.rsp` in the output folder: a
Windows command line holds 32,767 characters.

## `tools/retire-aliases-characters.mjs` (round 15)

Added 2026-12-23. No program: a table `link-build.mjs` imports. In a `--retire` build it makes the public C++ names of 14 modules aliases of
their Rust exports (`src/rust/notes/stage2-characters.md`).

## `tools/retired-tables.mjs` (round 15)

Added 2026-12-23 (round 15 stage 2). `node tools/retired-tables.mjs OBJDIR [--check]` reads the tables the C++ compiler computed for the Rust
(field offsets, sizes, addresses of globals) out of the objects of a finished 64-bit `--rust` build (`<out>/obj`) and writes them as Rust statics,
`src/rust/pathfinding/src/rewire/tables_<module>.rs`, which the retired build links instead. `--check` writes nothing and says which files differ:
run it after a structure of the game changed. The alias rows of the same modules are data, `tools/retire-aliases-system.mjs`, read by
`link-build.mjs --retire`. Both are explained in `src/rust/notes/s2_system.md`.

## `tools/glue-rewire.mjs` (round 15)

Added 2026-12-23 (design `src/rust/notes/round15-rewire-design.md`, results `src/rust/notes/round15-rewire.md`). `glue-collapse.mjs`
grown up: for every module at once, it says how each C++ callback the Rust calls can be replaced by a direct call of the other module's
Rust, writes the mechanical ones, and checks what is written. Nothing it writes is compiled without `--retire` of the module.

```
node tools/glue-rewire.mjs --make-ir build/rewire.ll                                            # the crate's LLVM IR (cargo; the build lock)
node tools/cpp-census.mjs RETIREDIR --rest --glue glue.tsv                                      # which glue is live, and its class
node tools/glue-rewire.mjs RUSTDIR --plan OUT --ir build/rewire.ll --glue glue.tsv --against RETIREDIR [--modules a,b]
node tools/glue-rewire.mjs --apply OUT/hud.tsv [--kinds jmp,name,adjust]
node tools/glue-rewire.mjs RUSTDIR --verify --ir build/rewire.ll                                # every rewire in the sources, again
node tools/glue-rewire.mjs --make-ir r.ll --features retired_hud,retired_options; node tools/glue-rewire.mjs --abi-check r.ll
```

**Correction, 2026-12-24:** `--abi-check` needs an IR made with the retired features (`--make-ir FILE --retired`). Without them it saw nothing of `src/rewire/` and answered 0 (Observed: 0 of 7,397 calls; with them 27,519 calls on the merged stage 2). It refuses such an IR now, compares only the named arguments of variadic functions, and counts calls into the multiplayer placeholders apart.

| Kind | What the machine code shows | Written by `--apply` |
|---|---|---|
| `jmp` | a chain of functions that are one `jmp` each, into a Rust export | `link_name` under `retired_<m>` on the declaration's own line; the C++ definition under `#ifndef RUST_<M>_RETIRED` |
| `name` | the same, for a public C++ name another module's glue defines | the `link_name` only |
| `adjust` | sets, shifts or loads arguments, then such a chain | the C++ definition as `jmp`; the same symbol as a Rust function in `src/rust/pathfinding/src/rewire/<m>.rs` |
| `cpp-also` | as `jmp`, but other C++ calls it too | only when named in `--kinds`: the `link_name`, the C++ stays |
| `abi` | as `jmp`, but declaration and target disagree in the ABI | never bound; a converting Rust function, where the tool can write one, only when named in `--kinds` |
| `field` | only reads memory (a field, a table entry) | only when named: the proposed Rust body |
| `table` | the Rust only takes its address, for a function table | only when named: the `link_name` |
| `hook` | passes a run-time switch or an instrument | never |
| `work` | does something itself, or its address is taken | never |
| `done` | bound already, or defined in `src/rewire/` | |

`--verify` derives every bound declaration and every function in `src/rewire/` again and exits 1 when one is not what the machine code says (bodies
it could not have written are listed as by hand). **Observed 2026-12-23:** it reported both planted faults, a declaration bound to the wrong function
of the same signature and a wrong member offset.

RUSTDIR is a finished `--rust` build (a `--rust-check` build is refused). The ABI is compared in the crate's unoptimised IR, the callback's
`declare` against the target's `define`: argument count, types (a bool is `i1`, an `i8` is not), sign and zero extension, struct results.
`--verify` names a rewire bound to another function than the C++ reaches; `--abi-check` compares every direct call in the crate, hand-written
bodies included. Both exit with 1 when something is wrong.

## `tools/vtable-diff.mjs` (round 15)

Added 2026-12-23 (round 15 stage 2; `src/rust/notes/objects_r15.md`). Compares the virtual tables of a `--rust` exe, which clang wrote, with those of a
`--retire` exe, which are Rust statics: `node tools/vtable-diff.mjs OLD.exe NEW.exe [--list] [--fault CLASS:SLOT]`. From every slot of both tables it follows
the jumps to the Rust export and compares the names; it checks the offset to the top, the number of slots and that the Rust table's type information is 0. The
pure virtual slots and the destructors that clang wrote have no Rust name in OLD; they are matched by rule and counted. `--list` prints every slot,
`--fault` compares as if one slot of NEW were wrong. Needs `CLANG_DIR` (`llvm-nm`). Exit 1 on a difference.

## The data move: `data-to-rust.mjs --write`, `data-check.mjs`, `data-guards-check.mjs` (round 13)

Added 2026-12-21 (round 13, stage 1; `src/rust/notes/data-move.md`). The C++ data objects of the game and engine units move to Rust
by unit group (`tools/data-groups.mjs`: eleven groups by subsystem, plus `first`, wave 1's ten units, and since 2026-12-21 `editor`, the script editor's two units), each group with two switches,
AUTO (what the tool does alone) and HAND (the rest), all off by default. Shared object reader: `tools/data-obj.mjs`; the C++
statement finder and guard writer: `tools/data-source.mjs`.

```
node tools/link-build.mjs --config experimental --compiler clang --arch x64 --rust --data-ref     # the reference objects, ~5 min
node tools/data-to-rust.mjs --survey [--units RE] [--tsv FILE] [--rsdir DIR]                      # the counts, ~3 s
node tools/data-to-rust.mjs --write [--units RE]                                                  # C++ guards and Rust files
node tools/data-to-rust.mjs --unguard [--units RE]                                                # the guards taken out again
node tools/data-guards-check.mjs [REV] [--units RE] [--jobs N]                                     # the guards change nothing, ~4 min
node tools/link-build.mjs ... --rust --data first_auto                                            # a build with a group on
node tools/data-check.mjs --build build/link-exp-clang-x64-rust-data-first_auto                    # the object-file check, ~5 s
```

**`data-to-rust.mjs --write`** reads the reference objects and the plain build's (an object only the Rust builds have is the glue's
when it is a constant inside a `#ifdef RUST_` block, and is left alone; one the plain build folded away is data). For every object of a
chosen unit it writes, in the C++ source, `#ifdef RUST_DATA_<GROUP>_AUTO|_HAND   // data-to-rust`, the extern declarations, `#else`, the
original lines unchanged, `#endif   // data-to-rust`; in `src/rust/pathfinding/src/data/` the unit's generated Rust (`<group>/<unit>.rs`),
a first `hand_<unit>.rs` it never overwrites, `mod.rs` and `manifest.tsv` (every object: unit, group, kind, symbol, exported name,
section, size, alignment, remarks). An object with internal linkage is exported as `<unit>$<symbol>` (`__asm__` label in the C++); a
function's static becomes a reference to an extern of its own name (`data_<symbol>`). HAND: start-up (its own start value or
constructor runs at start-up), a vtable, a static function's address, a pointer to an object by hand, an object clang split or shrank,
a statement it cannot read. "Address used at start-up" alone is not a reason. A reference build older than a source stops it (`--stale`
overrides, for a source whose only change is its guards).

**`data-check.mjs`** compares, per object of the groups a build has on, the reference C++ object (size from the debug information and its
own section) with the Rust one in the library the build linked: size, alignment, constant or variable, every byte that is not a pointer,
and each pointer's target by name and offset or, for a string literal, by its whole text. It also checks the build's own C++ objects:
none still defines the object, and each that used it refers to the Rust name. What it cannot compare is `NOT COMPARED` and fails the run
(`--allow-uncompared` lets it pass); objects whose value start-up code computes are checked for size, alignment and kind only and counted;
a Rust object padded to its alignment (Rust cannot give a 24-byte array 16-byte alignment without making it 32) passes when the tail is
zero, and is counted. `--groups LIST --lib X` checks a library or one Rust object without a build; `--cpp OBJ --rust LIB` one C++ object
by matching names (the journal pilot).

Changed 2026-12-21 (round 13, stage 2; Observed on the wave 2 and the data lanes' builds): "used by the reference code" no longer counts a
reference from inside another moved object's own section (`levelrender_fan_tables` pointing at `levelrender_fan3`: that pointer is compared
as the table's) nor one inside the reference's static initialisers and exit destructors (`_GLOBAL__sub_I_*`, `__cxx_global_var_init*`,
`__dtor_*`: a start-up object's start value or `rs_startup_<unit>` replaces them; data_a's rule). A Rust alignment that is a multiple of
the C++ one passes and is counted ("with a larger alignment in Rust": LLVM aligns a 16-byte global, a 12-byte `vector3` padded by `Al8`, to 16).

**What data-check does not see (2026-12-21, the data lanes, Observed):** the bytes of a start-up object. Its C++ reference holds zeros
(the constructor fills it at start-up), so a wrong start value or constant written into its Rust start function, or into its Rust
definition, passes data-check. Only the globals image (`repro-run --globalsimage`, `tools/globals-image-diff.mjs`, at `winmain` and `init`)
and the start-up lists (`tools/startup-lists-diff.mjs`) see them: keep both in every acceptance of a build with a HAND group on.

Options (added 2026-12-21, from the script's usage text): `node tools/data-check.mjs --build DIR [--ref DIR] [--units RE]
[--allow-uncompared] [--verbose]`. `--ref DIR` is the reference objects' folder (default `build/link-exp-clang-x64-rust-dataref`, the
`--data-ref` build); `--units RE` checks only the units whose name matches; `--cpp OBJ --rust LIB` takes `--only RE`. `--verbose` is
listed in the usage, but the script does not read it on 2026-12-21 (Observed: no other mention in `tools/data-check.mjs`).

**`data-guards-check.mjs`** preprocesses every unit that differs from REV, old and new, under nine define sets (the clang builds plain,
settled, `--rust`, `--rust-check`, `--retire` of every module and fixed; VC6 shipped, fixed and experimental) and compares the tokens.
Equal tokens give the same object; only the debug line numbers move (`__LINE__` would show, it is expanded).

## `tools/cpp-census.mjs` (what is still C++ in the Rust game)

Added 2026-12-19 (round 11). Reads the objects of a finished 64-bit `--rust` link build and the Rust library it linked, builds the
program's call graph and starts at `WinMain` and the static initialisers. Code comes from `llvm-objdump -d -r`, inlined copies
from the debug information (`llvm-symbolizer`), data (tables, vtables) and the Rust from the COFF relocations. Every C++ function of a
`game/` or `vsdk/` unit gets one answer: **reference** (a `cpp_*` copy, or a body whose hook always goes to the Rust), **ported**
(live in the plain build, no live referrer here: the Rust replaced its callers), **unreachable** (dead in both) or **live**, with
"only via" multiplayer, the script editor, Direct3D and Glide or the test harness. It also lists the references that live code still
calls (a module with one cannot be retired) and the size of everything outside `game/` and `vsdk/`. About 25 s.

```
node tools/cpp-census.mjs build/link-exp-clang-x64 --list plain.tsv            # once: a build without Rust (plain or settled)
node tools/cpp-census.mjs --plain plain.tsv --answers src/rust/notes/cpp-left.md [--profile X.profdata] [--skip UNITS]   # after every merge
```

| Option | Meaning |
|---|---|
| `BUILDDIR` | the build folder (default `build/link-exp-clang-x64-rust`; needs `obj/*.obj` and `objs.rsp`) |
| `--plain FILE` | the `--list` of a build without Rust. Without it "ported" is only a name match |
| `--list FILE` | every function, tab separated: unit, name, instructions, kind, answer, via, count, callers, symbol, class |
| `--rest` | (2026-12-20) also the data objects and virtual tables C++ still defines, with their bytes and how many Rust reads, and the modules' glue sorted by what it does (a rule of thumb: names and callees). Since 2026-12-21 (round 13) it also lists every live game and engine data object still defined in C++ by name (unit, name, section, bytes, whether Rust reads it) |
| `--answers NOTES` | compares with the ledger's rows: functions without a row, rows whose answer changed, rows whose function is gone or now a reference |
| `--skip UNITS` | a regular expression of units to leave out of the ledger's totals and of `--answers` (a round's own units) |
| `--profile X.profdata` | adds the calls of a merged coverage profile (`link-build --rust --profile-units` with every unit). A function that ran counts as to port, whatever the graph says |
| `--unit NAME` | prints that unit's functions with their callers |
| `--glue FILE` | (with `--rest`; round 15 step 0, 2026-12-23) one line per live glue function, tab separated: unit, class letter (A to K as in `--rest`), instructions, symbol, name, its Rust callers (up to 8), what it refers to (up to 12, each `symbol@unit`, Rust as `@rust`). The input of the glue rewiring ([round15-rewire-design.md](../../src/rust/notes/round15-rewire-design.md)); on the `--retire` 80 exe 9,848 lines, the same counts as `--rest` |

Checked on 2026-12-19 (Observed): of 1,861 functions that ran in round 6's survey, 10 are called unreachable in the plain build, all of
them 7 instructions or fewer (the inlined copy left no instruction of its own); of 148 `living_entity.cpp` functions that ran in the
round-11 survey, none. The graph cannot see a call the compiler folded away: in the
`--rust` exe's own coverage (60 scenarios) 12 functions ran that it calls ported, dead or reachable only through a dead unit, all constructors,
destructors and one- or two-line functions (the largest, 26 instructions, builds a global the compiler turns into data). `--profile` corrects
them. "Live" means reachable, not that it runs: a function behind a multiplayer test inside a game unit is live.

## `tools/pathfinding-replay.mjs` and `[Debug] RustRecord` (the Rust port's second module)

Added 2026-12-12 ([second module](rust-port.md#second-module-pathfindingcpp-2026-12-12)). The differential
test of the Rust port of `game/pathfinding.cpp`, outside the game, through the game's own check wrapper
(`src/decomp/modern/rust_pathfinding.cpp` with `RUST_PATHFINDING_CHECK`). It builds
`src/rust/pathfinding/difftest/replay.cpp` with the real C++ units the ported code calls (`pathfinding.cpp` with
`RUST_PATHFINDING`, the geometry unit as plain C++, the vector, shadows, avoidance and visibility units) and the Rust
library, with the 64-bit build's float flags, into `build/pathfinding-replay/pathfinding-replay.exe`, and runs it.
What the units reference and the harness never calls (the loaders' `File` calls, console commands, rendering) is
resolved by generated stubs that return 0, listed in `build/pathfinding-replay/stubs.txt` (77 on 2026-12-12).

| Command | What it does |
|---|---|
| `node tools/pathfinding-replay.mjs synth [N] [SEED] [walls]` | N (20,000) random calls of all 24 functions on random, structurally valid worlds (a new one every 200 calls: rooms, cells, BSP, wall grid, visibility nodes linked across layers, doors, avoidance obstacles, polygons, segment lists with corner nodes and link blocks, splines); `walls` adds layer-transition walls, which can make both sides loop for ever on a random world (the watchdog then stops the run) |
| `node tools/pathfinding-replay.mjs replay FILE` | a recording of the game (below): the graphs and avoidance tables rebuilt with their pointers relocated, every recorded call run again with the doors answering as in the game; also counts the C++ results that differ from the game's (informational: each call starts from a fresh node pool shortened to the recorded free count; the C++ against the Rust is the test) |
| `node tools/pathfinding-replay.mjs roundtrip [N] [SEED]` | a synthetic world recorded by the game's recorder, N recorded calls, the world wiped (the old block filled with `0xcd`), then the file replayed: must give 0 differences and 0 mismatches |

Add `--no-run` to only build, `--features naive_f32` for the f32 experiment (it must find differences; rebuild without
it afterwards). The exit code is 0 when the check wrapper logged no difference. A watchdog stops a call that runs over
20 s and prints its index and seed. With `PF_POOL_KEEP=1` in the environment, `synth` never re-initialises the node
pool between calls and prints its free count every 1,000 calls: a falling count is a leak (none on 2026-12-12).

**`[Debug] RustRecord=1`** (the `--rust-check` build only) writes `rust_pathfinding.rec` beside the exe: at each level
load the navigation graph (its block in `level_mempool` and the globals of `PF_REC_GLOBALS` in
`include/engine/ai/pathfinding_rust.h`), the avoidance tables each time they changed (ignoring the fields every call
rewrites first), and every outermost call of `ai_path_find`, `pf_check_direct_walk`, `pf_slide_move` and
`pf_find_nearest_navigable_point`: the inputs, the search id, the node pool's free count, the doors asked and their
answers, and the C++ result. The file grows by the graph's size per level plus about 100 to 1,000 bytes per call
(Inferred from the record layout), and about 150 KB more each time the avoidance tables change. Then
`node tools/pathfinding-replay.mjs replay <path>`.

**Observed** 2026-12-12: `synth 200000 7`: 0 differences in 404,754 compared calls (1,953,012 calls on each side);
`synth 50000 3 walls`: 0 in 101,289; `roundtrip 3000 5`: 2,545 calls replayed, 39,252 pointers relocated, 0
differences, 0 mismatches; `synth 20000 1 --features naive_f32`: 2,327 differences in 40,727 compared calls (plain: 0).
Each run takes seconds.

## The round-1 differential tests (Rust port, 2026-12-13)

Added by the parallel round ([Rust port](rust-port.md#parallel-round-1-2026-12-13)). Each builds the Rust
crate and the module's C++ unit and glue with the 64-bit build's float flags, outside the game (no game files), runs
the C++ and the Rust on the same random inputs and reports the differences; `--no-run` only builds. Details in each
tool's header and in `src/rust/notes/<module>.md`.

| Command | What it compares |
|---|---|
| `node tools/rust-combat-difftest.mjs [--cases N] [--seed S] [--no-run] [--features naive_f32]` | `game/combat.cpp` against `combat.rs` on random fake worlds: the result, every world byte, and the log of world-changing calls, so the trace-only functions are covered too |
| `node tools/rust-camera-difftest.mjs [--cases N] [--seed S] [--features F] [--no-run] [--check-wrapper]` | the 41 ported camera functions on random camera states, word by word; `--check-wrapper` runs the in-game check mode outside the game |
| `node tools/rust-matrix-difftest.mjs [--cases N] [--seed S] [--no-run] [--naive]` | `vsdk/matrix.cpp` against `matrix.rs`, aliased arguments and the thresholds of `get_axis_angle` included |
| `node tools/rust-khosani_lab-difftest.mjs [--cases N] [--seed S] [--mode board\|all] [--naive] [--no-run] [--trace]` | the Khosani laboratory's flipper puzzle through the real check wrapper; `--trace` runs the trace-only functions against logging stand-ins |

| `node tools/rust-ghost_rider-difftest.mjs [--cases N] [--seed S] [--no-run] [--mutate NAME\|all]` | (added 2026-12-13, later) 21 of the Undead Rider unit's 39 functions (the console commands, the animation-set and mount functions, the move pointers, the remap, the target flags, the minions, `ghost_set_solo`) on six fake characters: return value, every character byte, `ghost`, the move pointers and the log of calls into other C++ (logging mocks). The unit's own public names are bound to its C++ bodies (the glue's other functions are renamed with `llvm-objcopy`), so the C++ side is the C++ alone |
| `node tools/rust-mutants.mjs matrix\|combat [--only NAME] [--cases N] [--seed S]` | (added 2026-12-13, later) negative controls per function: one deliberate one-line change in one function, in a copy of the C++ unit under `build/rust-mutants/` (never the source tree), passed to the module's difftest with `--cpp-unit FILE`; that function's row must show differences. Tables: the 25 matrix functions and the 3 combat functions no scenario reaches |

`--naive` / `--features naive_f32` are negative controls (plain f32 arithmetic): the test must report differences.
`--mutate` (ghost_rider) and `tools/rust-mutants.mjs` are per-function negative controls; every mutant was caught on
2026-12-13 (`src/rust/notes/coverage.md`). `tools/rust-matrix-difftest.mjs` and `tools/rust-combat-difftest.mjs` take
`--cpp-unit FILE` (compile FILE instead of the unit) for them.
*Corrected 2026-12-13:* this paragraph said the ghost_rider module has no such test (its functions draw random
numbers or change the world; its test is the repeatable runs). The 18 of its functions the difftest leaves out (random
numbers, navigation mesh, level geometry, live AI state) are still tested by the repeatable runs only.

### Round 2 (added 2026-12-13, night)

The same pattern for the five modules of round 2 (`src/rust/notes/<module>.md`). Each takes `--cases N`, `--seed S`,
`--no-run`, and `--mutate NAME|all` (a one-line change of one function in a copy of the C++ unit under `build/`; every
mutant must be caught).

| Command | Tests |
|---|---|
| `node tools/rust-localize-difftest.mjs [--cpp-unit FILE]` | the text tables (the module where Rust owns its data): synthetic string and name tables, loads, lookups, the charset remap, the French punctuation and the escapes; two live instances compared by content (result class and bytes) and whole state after loads. The game's own dump: environment variable `SUMMONER_LOCALIZE_DUMP=<file>` (the check build also writes `<file>.rust`) |
| `node tools/rust-phoenix-difftest.mjs` | the Phoenix Rider's AI (all 38 ported functions) on fake characters with logging mocks |
| `node tools/rust-ai_think-difftest.mjs` | the AI's think and goal functions (all 32) with logging mocks |
| `node tools/rust-party_inventory-difftest.mjs [--check-glue]` | the party inventory (all 30); `--check-glue` runs the real check wrappers against the C++ |
| `node tools/rust-gametarget-difftest.mjs` | the world mouse (all 23) with stand-ins |

### Round 3 (added 2026-12-14)

The same pattern for the fourteen modules of round 3 (`src/rust/notes/<module>.md`); the same options. On the merged
tree of 2026-12-14 every one gave 0 differences and caught every mutant (614 in all; Observed).

| Command | Tests |
|---|---|
| `node tools/rust-ai-difftest.mjs` | the AI frame and the `ai_state` members (80 functions) with logging mocks |
| `node tools/rust-ai_combat-difftest.mjs` | the AI's combat decisions (28) |
| `node tools/rust-ai_move-difftest.mjs` | the AI's movement (17), including D27202 |
| `node tools/rust-boss_ai-difftest.mjs` | the shared boss code (57) on a fake world |
| `node tools/rust-serpent-difftest.mjs` | the Serpent Rider (45) |
| `node tools/rust-tiger-difftest.mjs` | the Tiger Rider (50) |
| `node tools/rust-small_bosses-difftest.mjs` | the Giant Salamanka, Murod and Murod Oni (51) |
| `node tools/rust-player-difftest.mjs [--check-glue]` | the party and player code (23); `--check-glue` runs the real check wrappers |
| `node tools/rust-items-difftest.mjs [--check-glue]` | item types and item use (29) |
| `node tools/rust-vecquat-difftest.mjs` | the vector and quaternion math (81) on random and edge inputs, five seeds |
| `node tools/rust-character_instance-difftest.mjs` | the animation instances (49), bone poses and times included |
| `node tools/rust-objects-difftest.mjs` | the object slots and item objects, owned by Rust (27) |
| `node tools/rust-ai_groups-difftest.mjs` | the AI groups, owned by Rust (18) |
| `node tools/rust-characters-difftest.mjs` | the character pool owned by Rust: `living_entity_create`, its slot and name choice, the layout |

`tools/rust-camera-difftest.mjs` (round 1): its missing-symbol test matched any name containing "camera" and failed
on the player module's shim `rs_cb_pl_camera_set_target`; since 2026-12-14 it matches only the camera module's own
names.

### Round 4 (added 2026-12-15)

The ten modules of round 4 (`src/rust/notes/<module>.md`), the same options (`--cases N`, `--seed S`, `--mutate
all|NAME`). Each porter's `--mutate all` caught every mutant (577 in all; avoidance first caught 65 of 67 and replaced
its two weak mutants; Observed in each module's notes). On the merged tree of 2026-12-15 every difftest exited 0 with
0 differences (Observed; the mutants were not rerun there).

| Command | Tests |
|---|---|
| `node tools/rust-avoidance-difftest.mjs [--check-glue]` | the obstacle avoidance (67 functions; 67 mutants); `--check-glue` runs the real check wrappers |
| `node tools/rust-goals_doors-difftest.mjs` | the AI goals and the doors (65; 65 mutants) |
| `node tools/rust-spells-difftest.mjs [--check-glue]` | the spell casting of spells.cpp (36; 36 mutants) |
| `node tools/rust-gameplay-difftest.mjs` | gameplay.cpp and the experience unit (42; 42 mutants) |
| `node tools/rust-pyrul_machival-difftest.mjs` | the Pyrul and Machival bosses (52; 66 mutants) |
| `node tools/rust-late_bosses-difftest.mjs` | Evil Urath, Luminar and Titus (72; 136 mutants) |
| `node tools/rust-tentacle-difftest.mjs` | the Tentacle Beast (24) and the experimental grab's 27 helpers (61 mutants) |
| `node tools/rust-evil_joseph-difftest.mjs` | Evil Joseph and the cutscene camera unit (26; 37 mutants) |
| `node tools/rust-skeleton-difftest.mjs [--rounds N]` | vsdk/skeleton.cpp and vsdk/character.cpp (48; 48 mutants); built on its own with rustc |
| `node tools/rust-cutscene-difftest.mjs` | the cutscene player (19; 19 mutants) |

### Round 5 (added 2026-12-15)

The eight porting modules and two pilots of round 5 (`src/rust/notes/<module>.md`), the same options as above where
the notes do not say otherwise. Each porter's `--mutate all` caught every mutant (434 in all; Observed in each
module's notes). On the merged tree of 2026-12-15 every difftest exited 0 with 0 differences (Observed, 23:16-23:21;
the mutants were not rerun there).

| Command | Tests |
|---|---|
| `node tools/rust-characterinfo-difftest.mjs` | the character, skill and chain-skill tables (65 functions; 68 mutants); runs the real TextFile over generated `.tbl` text |
| `node tools/rust-visibility_states-difftest.mjs` | the pathfinding visibility and the boot, title and load-game states (25; 25 mutants and 3 float controls that undo D27213-D27215) |
| `node tools/rust-conversation-difftest.mjs` | conversation.cpp and conversationctl.cpp (51; 51 mutants) |
| `node tools/rust-fx-difftest.mjs [--check-glue]` | the game's effects (54; 54 mutants) |
| `node tools/rust-effect_mem-difftest.mjs` | the engine's effect memory (37; 37 mutants) |
| `node tools/rust-vfx-difftest.mjs` | the particle systems: vfx, emitter and mesh units (45; 45 mutants) |
| `node tools/rust-parse_strings-difftest.mjs` | the table parser, the String unit and plainstring (103; 103 mutants), with or without game tables |
| `node tools/rust-ca_mesh-difftest.mjs` | the character mesh renderer (12; 12 mutants) |
| `node tools/rust-mainmenu-difftest.mjs` | the main menu screen, the round's interface pilot (15; 15 mutants) |
| `node tools/rust-registry-difftest.mjs` | the host's registry layer, `modern/registry.cpp` (17 and the CRT pieces it uses; 24 mutants), 40 ini variants |

New checks of round 5 (Observed in their notes):
- `[Debug] ScreenTrace=1` (64-bit build, off by default; `modern/screen_trace.cpp`): a per-frame hash of the
  interface state (screen, game state, mouse, focused gadget, popups, message box text) into its own file beside the
  trace; `ScreenTraceDraws=1` adds a hash of the interface's 2D draws (strings, bitmaps, positions). `node
  tools/screen-trace-diff.mjs A B` names the first field that differs. The main menu pilot found that the state hash
  alone missed a draw-only fault, which the draw hash caught (src/rust/notes/mainmenu.md).
- `[Debug] FileTrace=1` (64-bit build, off by default; `modern/file_trace.cpp`; round 6 pilot save_check,
  2026-12-16): the bytes of every file the game writes through `File` (the saves: `savenow` Observed; the quicksave,
  the Save screen and the experimental build's autosave take the same `savegame::write`, Inferred), with the save's
  section map, and the parsed records of eight table families (items, materials, spells, experience, the character
  records with their move lists, the music tracks, the localized strings, the level script table with events.tbl's
  hashes; pointer fields printed as their strings; the other table files only by name and text hash), in
  `agent\filetrace.txt`. A save's thumbnail differs between two runs of one exe (cause Unknown), so the diff leaves
  it out unless `--thumbnail` is given. `tools/repro-run.mjs --filetrace`
  copies it to `TRACE.files.txt`; `node tools/file-trace-diff.mjs A B [--all]` names the first save (offset and
  section) or table (record and field) that differs, and `node tools/file-trace-diff.mjs A --extract N OUT` writes the
  N-th written file of a trace (a save to load in another build). Results: src/rust/notes/save_check.md.
- `[Debug] RegistryDump=1` (64-bit build): a probe of every value the registry layer returns, and every call the game
  makes to it, into `registry-dump.txt` beside the exe (src/rust/notes/registry.md).
- `[Debug] StateTraceScripts=1`: the level scripts' state in the trace (the section on `tools/repro-run.mjs` below;
  src/rust/notes/scripts-check.md).
- `link-build` (2026-12-15): the 64-bit link passes `-Xlink=-largeaddressaware:no` and `-Xlink=-highentropyva:no`,
  and the PE-header step retries a held exe and ends the build if either flag is still set. Before, a failed header
  write (EBUSY) left the exe large-address aware, and it crashed once the heap went above 4 GB.

### The OpenGL recorder (round 11, 2026-12-19)

- `modern/gl_shims.cpp` also records the C++ side's OpenGL calls and answers the Rust side's from the record, for the check mode
  of the drawing modules (`gl_shim_rec_begin`, `gl_shim_replay_begin` and the others in `include/modern/gl_shims.h`).
  `node tools/gl-recorder-test.mjs` tests it out of the game. Rules and limits: `src/rust/notes/gl_trace.md`, "The recorder".

### Round 11 (added 2026-12-19)

The comparison tests of the round's six modules. Like the earlier ones they run outside the game and need only the
compilers; `--mutate` / `--mutants` is the negative control (a deliberate fault in a copy, which the test must report).

| Command | Compares |
|---|---|
| `node tools/rust-gl_backend-difftest.mjs [--cases N] [--seed S] [--check] [--mutate NAME\|all]` | the OpenGL back end (44 functions; 44 mutants); `--check` runs the check-mode glue with the real recorder |
| `node tools/rust-bitmaps-difftest.mjs [--game DIR] [--cases N] [--seed S] [--check] [--mutate NAME\|all]` | textures and picture files (60; 60 mutants); with `--game` every picture of the game's archives (8,461), without it made-up files only |
| `node tools/rust-levelrender-difftest.mjs [--cases N] [--seed S] [--check-wrapper] [--mutate NAME\|all]` | the level's drawing (11; 33 mutants); `--check-wrapper` runs the check-mode glue |
| `node tools/rust-char_harm-difftest.mjs [--cases N] [--seed S] [--only F] [--mutate NAME\|all]` | characters: damage, statuses, spells, death (41; 56 mutants) |
| `node tools/rust-char_motion-difftest.mjs [--cases N] [--seed S] [--only F] [--mutants] [--check-glue]` | characters: movement and animation (60; 88 mutants, and 63 of the glue) |
| `node tools/rust-char_records-difftest.mjs [--cases N] [--seed S] [--mutate NAME\|all]` | characters: experience, loot, speech, loading (29; 45 mutants) |

Planted faults, in the Rust side only, off unless the key is set. They show that a check in the game can see a fault at all:

| Key | Fault | Seen by |
|---|---|---|
| `[Debug] RustGlBackendFault=1\|2` | a blend mode drawn as additive; one bit of the last texel of a texture's last level | `src/rust/notes/gl_backend.md` |
| `[Debug] RustBitmapsFault=1\|2` | `src/rust/notes/bitmaps.md` | 1: `GlTrace`, `PixTrace` and captures, not the state trace or `GrTrace`; 2: check mode only (**Observed**) |
| `LEVELRENDER_FAULT_DRAW`, `LEVELRENDER_FAULT_WAVE` (build defines) | a lightmapped draw in 64 loses its last triangle; the waving objects' noise 2% too large | `src/rust/notes/levelrender.md` |
| `[Debug] RustCharHarmFault=1\|2` | a status lasts twice as long; an elemental resistance is wrong | `src/rust/notes/char_harm.md` |
| `[Debug] RustCharMotionFault=1..3`, `RustCharRecordsFault=1..3` | tables in `src/rust/notes/char_motion.md` and `char_records.md` | the same tables |

### Round 12 (added 2026-12-20)

The comparison tests of the round's six porters' modules (helper_a's `rust-file_objects-difftest.mjs` is below, with its devices). Like the
earlier ones they run outside the game and need only the compilers; `--mutate` is the negative control.

| Command | Compares |
|---|---|
| `node tools/rust-tables_game-difftest.mjs [--cases N] [--seed S] [--game DIR] [--no-run] [--mutate NAME\|all]` | the parsers of the game's records (10; 12 mutants), on the 126 real tables of `tables.vpp` (read-only, from `--game`) and made-up broken ones |
| `node tools/rust-tables_levels-difftest.mjs [--vpp PATH] [--no-run] [--mutate NAME\|all [--show]]` | the parsers of the levels (9; 12 mutants), on all 589 tables of `tables.vpp` and 51 made-up broken ones |
| `node tools/rust-path_assets-difftest.mjs [--game DIR] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | the path graph loader and the asset readers (23; 22 mutants), on the 2,077 files of the game's 11 archives and made-up broken files |
| `node tools/rust-object_life-difftest.mjs [--cases N] [--seed S] [--only NAME] [--no-run] [--mutate NAME\|all]` | the spell cast, constructors, destructors and the small rest (78 rows; 60 mutants) |
| `node tools/rust-main_loop-difftest.mjs [--cases N] [--seed S] [--no-run] [--mutate NAME\|all]` | the main loop and the crash handler (23; 23 mutants): frames, timer waits, made-up crash records |
| `node tools/rust-console_saves-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | the console and the saves (45; 44 mutants) |
| `node tools/rust-mp_shared-difftest.mjs [--cases N] [--seed S] [--no-run] [--mutate NAME\|all]` | round 15 (2026-12-23): what the multiplayer units do in a single-player game (14; 14 mutants), and the data of the multiplayer placeholder (`mp_stub`) against the C++ tables |
| `node tools/rust-editor_world-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | round 13 (2026-12-21): the script editor's frame, input, picking, drawing, placing and deleting, the ray tests, spheres and boxes, the small widget helpers (43; 43 mutants), each function alone against stand-ins (its own lane's callees included), a crash in one side counted as a difference (src/rust/notes/editor_world.md) |

Planted faults, in the Rust side only, off unless the key is set:

| Key | Fault | Seen by (**Observed**, 2026-12-20) |
|---|---|---|
| `[Debug] RustPathAssetsFault=1\|2` | 1: the path graph's reverse layer links dropped; 2: each item camera entry's bank set to its heading | `src/rust/notes/path_assets.md` |
| `[Debug] RustConsoleSavesFault=1\|2` | 1: 0.5 added to the console's float arguments; 2: a new save named one number higher | 1: `GlTrace`, `PixTrace`, captures; 2: `FileTrace` in `writer-saveload-newslot` only |
| `[Debug] RustEditorWorldFault=1\|2\|3` | 1: the level navpoints' markers drawn in (0, 0xa0, 0xa1); 2: the first new camera navpoint named `$camera002`; 3: Del removes no navpoint | Inferred, not yet run (2026-12-21): 1 `GlTrace`, `PixTrace`; 2 and 3 the saved script (editor scenarios with New in camera mode or Del) |
| `[Debug] PlantCrash=<frame>` (repeatable runs only; `modern/repro.cpp`) | a write through a null pointer at that frame, in every 64-bit build | the crash handler's `errorlog.txt`, compared between builds (`src/rust/notes/main_loop.md`) |

The other lanes' faults are loose commits named in their notes (`tables_game.md`, `tables_levels.md`, `object_life.md`, `main_loop.md`).
A never-written value settled in round 12 under `RUST_<MODULE> || SETTLE_UNINIT`: `vim_reload_bitmaps`' header (path_assets),
`level_load`'s `num_models` (main_loop), `cutscene_parse_table`'s line buffer (tables_levels), `items_parse_table`'s stack record (tables_game),
three in `spell_cast_execute` (object_life).

### Round 13, editor_windows (added 2026-12-21)

| Command | Compares |
|---|---|
| `node tools/rust-editor_windows-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME[,NAME..]\|A-B\|all]` | the script editor's windows (42: `script_editor_create_ui`, the ambient, door, door lock, creature, level item and mode windows, their callbacks, the show / list functions, the action lists; 42 mutants). The world is the unit's whole `.bss` and `.data` (read from its object with llvm-objdump) and the other units' data the lane reads; linked at image base 0x400000 for the 32-bit pointer fields |

| Key | Fault | Seen by |
|---|---|---|
| `[Debug] RustEditorWindowsFault=1\|2` | 1: the ambient window's OK button reads "Ok"; 2: the door window's roll-off boxes keep at least 0.2 (not 0.1) | to be run by the editor agent (`src/rust/notes/editor_windows.md`) |

`tools/repro-run.mjs`: since 2026-12-20 a trace the exe does not write (`--tableimage` on an exe without the table image) no longer stops the
copying of the others; the run still ends with an error naming it. Before, the file trace was lost silently.

### Round 6 (added 2026-12-16)

The level-script porters' and the interface porter's difftests (`src/rust/notes/<module>.md`). Each porter's
`--mutate all` caught every mutant (Observed in each module's notes); on the merged tree of 2026-12-16 each exited 0
with 0 differences (Observed, 09:23; the mutants were not rerun there).

| Command | Tests |
|---|---|
| `node tools/rust-ls_core-difftest.mjs` | `game/level_scripts.cpp`, the level-script machinery part 1 (113 functions; 76 mutants) |
| `node tools/rust-ls_common-difftest.mjs` | `level_scripts_common.cpp` and `script_internal.cpp` (103; 103 mutants; a mutant run over 60 s counts as caught) |
| `node tools/rust-ls_lenele-difftest.mjs` | the Masad, Lenele, Eleh and test level scripts (72; 72 mutants) |
| `node tools/rust-ls_world-difftest.mjs` | the worldmap, random-level and Khosani level scripts (51; 51 mutants) |
| `node tools/rust-ls_iona-difftest.mjs` | the Iona, Ikaemosu, catacombs and sewers level scripts (67; 67 mutants) |
| `node tools/rust-ls_wolong-difftest.mjs [--naive]` | the Wolong, Liangshan and Jade Temple level scripts (63; 64 mutants; `--naive` is the unrounded-float negative control) |
| `node tools/rust-ls_temples-difftest.mjs` | the palace and temple interior level scripts (43; 43 mutants) |
| `node tools/rust-ui_screens-difftest.mjs` | the play menu (screen 9) and the help pages (screen 22) (28; 28 mutants) |
| `node tools/rust-harness-difftest.mjs --out DIR --exe NAME SCENARIO...` | the harness in Rust (`modern/agent.cpp`, `modern/repro.cpp`): runs each scenario with `[Debug] RustHarness=0` and `=1` on one `--rust` exe and compares traces and agent results (runs the game; src/rust/notes/harness.md) |

New keys and options of round 6 (Observed in their notes):
- `[Debug] RustHarness=0|1|2` (`--rust` builds): 0 the C++ harness (the default under `--rust` until 2026-12-16), 1 the Rust harness (the default under `--rust` since 2026-12-17: round 7's 185 scenarios were trace-identical under 0 and 1), 2
  the C++ harness plus the Rust trace of the same frames in `<trace>.rs` (default under `--rust-check`).
- `[Debug] ScreenTraceDrawsSkip=N` (default 2): the first N frames after a load are not draw-hashed (screen trace
  format 2, which also records each draw's colour and shift; src/rust/notes/ui_screens.md).
- `link-build --retire <module>`: the `--rust` exe without that module's C++ (src/rust/notes/retire.md; above).

### Round 7 (added 2026-12-16)

The round-7 porters' difftests (`src/rust/notes/<module>.md`). Each porter's `--mutate all` caught every mutant
(Observed in each module's notes). Each builds the module's C++ and Rust into one test exe and compares them on
generated cases.

| Command | Tests |
|---|---|
| `node tools/rust-game_misc-difftest.mjs [--cases N] [--seed S] [--mutate NAME\|all]` | eight small game units (55 functions; 55 mutants) |
| `node tools/rust-engine_misc-difftest.mjs [--cases N] [--seed S] [--mutate ROW\|all]` | ten small engine units (70; 70 mutants; NaN-equal snapshot compare) |
| `node tools/rust-vfile-difftest.mjs [--rounds N] [--mutate NAME\|all] [--fault]` | the virtual file layer (113; 113 mutants); `--fault` turns the planted read fault on, and the test must report differences |
| `node tools/rust-files-difftest.mjs [--cases N] [--runs R] [--mutate NAME\|all]` | packfiles, command line, CRC, string pool, line files (71; 76 mutants): the record and replay check over generated packfiles and a fake registry |
| `node tools/rust-mem_time-difftest.mjs [--cases N] [--runs R] [--debug-runs D] [--mutate NAME\|all]` | timer, timestamp, frame time, debug (36; 55 mutants), with clock replay |
| `node tools/rust-input_os-difftest.mjs [--cases N] [--seeds K] [--mutate NAME\|all]` | input, keyboard, mouse, OS (65; 68 mutants) |
| `node tools/rust-ui_gadget-difftest.mjs [--cases N] [--mutate NAME\|all]` | gadget, button, static, state bitmap (66; 66 mutants) |
| `node tools/rust-ui_widgets-difftest.mjs [--cases N] [--mutate NAME\|all]` | element, manager, slider, progress, checkbox, input box, container (75; 78 mutants) |

Planted faults (negative controls for the game checks; Observed in the game agent's runs, 2026-12-16):
- `--define RUST_VFILE_FAULT`: the Rust changes one table byte; `FileTrace` catches it (`items.tbl`), the state trace does not.
- `--define FILES_PLANT_FAULT`: the Rust's `packfile_fread` flips one byte of every `.tbl` read. Under `--rust` the
  exe stops before the main menu, so `FileTrace` never sees it. Under `--rust-check` the check catches it (Observed 2026-12-17:
  429 differences at byte 0x40 in `writer-files-save-reload`, the game identical to the settled build).
- `[Debug] RustUiWidgetsFault=1|2` (`--rust` builds): a state fault or a draw fault in the widgets; the screen trace and
  `GrTrace` catch both on `writer-ui-state8-widgets-v2`.
- ui_gadget's two faults are patches (`src/rust/notes/ui_gadget.md`), not switches.

Gotcha (2026-12-16): `[Debug] MultiInstance` exists only in the 64-bit build. `Sum-orig.exe`, and every 32-bit exe,
stays single-instance, so two of them in two test folders fail: the second exits with code 1.

### Round 8 (added 2026-12-17)

The round-8 porters' difftests, the in-game interface screens (`src/rust/notes/<module>.md`). Each takes
`[--cases N] [--seed S] [--no-run] [--mutate NAME|all]` (ui_core and status also `--stubs`). Every porter's
`--mutate all` caught every mutant (Observed in each module's notes).

| Command | Tests |
|---|---|
| `node tools/rust-ui_window-difftest.mjs` | the VSDK window and the pickup screen (38 functions; 38 mutants) |
| `node tools/rust-ui_core-difftest.mjs` | the interface core: colours, shared drawing, the choice popup, message box, tooltip (71; 71) |
| `node tools/rust-hud-difftest.mjs` | the HUD (61; 61) |
| `node tools/rust-dialogue-difftest.mjs` | the conversation boxes and screen (57; 59) |
| `node tools/rust-inventory-difftest.mjs` | the inventory screen and the item info popup (93; 93) |
| `node tools/rust-shops-difftest.mjs` | the shop screen and item paging (50; 50) |
| `node tools/rust-status-difftest.mjs` | the status screen (52; 52) |
| `node tools/rust-skill_spell-difftest.mjs` | the skill and spell screens (78; 78) |

**The screen trace, format 3** (`# screentrace 3`, 2026-12-17): the state hash now also covers the inventory (screen
1, and the item popup wherever it shows), status (2), pickup (4), spells (5), skills (6), the shop (7) and the
conversation panel (13), and in every frame the HUD (`H0`, `P0 <k>`, `B0 <i>`), the interface core (`U0`, `C0 <k>`:
tooltip, choice popup, message lines) and the VSDK window list (`WN`). Strings are hashed by content, pointers by
validity or handle, timers by validity, never a clock value; the interface pulse and the leader marker phase are left
out because they count from process start (frame 0 differed between two runs of one exe, Observed 2026-12-17).
`tools/screen-trace-diff.mjs` keys the new lines and refuses to compare a format-3 trace with a format-2 one.

Planted faults (negative controls; each caught by the screen trace on the merged exes, Observed 2026-12-17):
- `--define <MODULE>_PLANT_STATE` and `<MODULE>_PLANT_DRAW` for `HUD`, `UI_CORE`, `DIALOGUE`, `INVENTORY`, `SHOPS` and
  `SKILL_SPELL` (with `--rust --out build/<name>`): the state fault is seen by the screen state hash (H0, U0, S13, S1,
  S7, S6), the draw fault by the draw hash only.
- `[Debug] RustStatusFault=1|2` and `RustUiWindowFault=1..4` (`--rust` builds): status's state fault is seen by R2,
  the window's by S4 and WN.

`GrTrace` does not repeat even on plain in three scenarios (Observed 2026-12-17), so compare it only before these
frames: `writer-hud-buttons` 1429, `writer-hud-keys` 840 (the automap), `writer-ls-lpalaceint-v2` 644.

### Round 9 (added 2026-12-17)

**The screen trace, format 4** (`# screentrace 4`, 2026-12-17, round 9's trace helper; fields in
`src/rust/notes/screen_trace_r9.md`): the state hash now also covers the level automap (screen 3: `S3`, the labels
`L3 <i>`), save and load (8: `S8`, the rows `R8 <i>`), the journal (10: `S10`), the options (12: `S12`, the edited
values `O12`), assess (20: `S20`), the credits (21: `S21`), the tutorial hint whenever it is shown (`T0`) and, on the
world map, its markers (`WM`, `WL <i>`), with each screen's button records (`B<screen> <i>`); in the options also the
applied copy (`C12`). The save rows' file times (printed in `R8` as `t`) are hashed only with `[Debug]
ScreenTraceSaveTimes=1`: they are the file system's, different per test folder and per run (repro-run.mjs dated
`repro.sav` "now" until 2026-12-18, and a fixed 2027-01-01 since: the next entry); the new row's `time()` is hashed, fixed under repeatable runs by `modern_repro_time`
(`include/modern/repro_time.h`, the next entry). `tools/screen-trace-diff.mjs` keys the new lines and refuses to compare format 4
with format 3.

**A fixed clock for the save screen** (2026-12-17, round 9; owner's answer the same day; notes
`src/rust/notes/screen_trace_r9.md`, "Job 2"): under repeatable runs only (`[Debug] FixedFrameTime`, the clang builds'
`FIXED_BUILD`), `modern_repro_time` (`include/modern/repro_time.h`, defined in `modern/repro.cpp`) gives the save
list's new row the date 2026-01-01 12:00:00 UTC plus the virtual clock's seconds; without the key it is `time()`, the
real clock. `game/new_saveload.cpp` routes `time()` to it under `MODERN_BUILD` (a macro after its includes; the VC6
bytes are unchanged); the Rust saveload port calls the same function. Each call is logged in summonerfix.log ("repro
time: fixed N" / "repro time: real N"). It is undone with the harness at the project's end
([Before the switch](rust-full-port.md#before-the-switch-items-to-circle-back-to)). The save files' own dates
stay the file system's (repro-run.mjs dates `repro.sav` "now"). *Changed later the same day (lead):* repro-run.mjs dates
`repro.sav` 2027-01-01 00:00 UTC, a fixed date later than any real file, so it still sorts first and two runs draw
the same date. Observed 2026-12-17: the same fixed value in two
repeatable runs of `writer-files-saveload-screens-v2`, the real time in a plain agent session; and four round-9
scenarios gave identical format-4 traces in two runs each, a planted `options_edit` change showing as `O12` (notes).

### The difftests of rounds 9 and 10 (entries added 2026-12-21)

These fifteen scripts were on `main` since rounds 9 (2026-12-17) and 10 (2026-12-18) but had no entry here until 2026-12-21. The
lines below are from each script's header (Observed). Like the earlier ones they run outside the game with no game files, need
`CLANG_DIR` and rustc with the `x86_64-pc-windows-gnullvm` target, build the module's Rust alone with rustc, and take `--mutate
NAME|all` as the negative control (a deliberate change in a copy under `build/`, never in the source tree; exit code 0 only if every
mutant was caught). Results: `src/rust/notes/<module>.md`.

| Command | Compares |
|---|---|
| `node tools/rust-saveload-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | round 9: the save and load screen (screen 8, `game/new_saveload.cpp`, 36 functions) with logging stand-ins |
| `node tools/rust-options-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | round 9: the options screen (screen 12, `game/new_options.cpp`, all 36) |
| `node tools/rust-automap-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | round 9: the map screen and the world map markers, labels, reveal grid, console commands, states 7 and 9 (64) |
| `node tools/rust-side_screens-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | round 9: the journal, assess, tutorial and credits screens (70) |
| `node tools/rust-sound_lib-difftest.mjs [--cases N] [--seed S] [--no-run] [--mutate NAME\|all] [--check]` | round 9: the sound library and EAX (53 public functions); `--check` runs the check-mode glue with its recorder |
| `node tools/rust-ds_layer-difftest.mjs [--cases N] [--seed S] [--runs R] [--no-run] [--mutate NAME\|all]` | round 9: the DirectSound and DirectSound3D layer, through the check mode itself over a fake device with failures (mutants in the Rust) |
| `node tools/rust-sndstream-difftest.mjs [--check] [--cases N] [--seed S] [--no-run] [--mutate NAME\|all]` | round 9: the sound streams with real mmio and ACM over generated wave files, a fake buffer and timer; `--check` the check mode with real multimedia timers (mutants in the Rust) |
| `node tools/rust-game_sound-difftest.mjs [--cases N] [--seed S] [--no-run] [--mutate NAME\|all] [--force-3d]` | round 9: `game/gamesound.cpp` and the sound emitters through the real check over a fake sound library; `--force-3d` runs the dead DirectSound3D branches |
| `node tools/rust-render_scene-difftest.mjs [--cases N] [--seed S] [--only F] [--no-run] [--stubs] [--check-glue] [--mutate NAME\|all]` | round 10: the scene (all 77 functions) on fake worlds; `--check-glue` tests the check build's glue |
| `node tools/rust-scene_effects-difftest.mjs [--rounds N] [--seed S] [--no-run] [--mutate NAME\|all] [--jobs J]` | round 10: shadows, shadow table, decals, projectors, lamp glows, snow (six units); odd seeds with `[Fixes] ShadowSizes`, even without |
| `node tools/rust-level_load-difftest.mjs [--rounds N] [--seed S] [--no-run] [--mutate NAME\|all] [--syntax] [--all]` | round 10: level loading (`game/s3d.cpp`, the alternative textures, the frame unit) over made-up level files; `--all` three seeds, then the mutants |
| `node tools/rust-lights-difftest.mjs [--rounds N] [--seed S] [--no-run] [--check] [--mutate NAME\|all]` | round 10: the units `vsdk/unnamed_lights_0x51e070.cpp`, `vsdk/unnamed_attached_lights_0x51fb10.cpp` and `vsdk/unnamed_ca_render_0x520420.cpp`; `--check` the `--rust-check` glue |
| `node tools/rust-gr3d-difftest.mjs [--cases N] [--seed S] [--only NAME] [--check-wrapper] [--mutate NAME\|all]` | round 10: 3D and polygons (five units); `--check-wrapper` the check-mode glue |
| `node tools/rust-gr2d-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all] [--check]` | round 10: 2D drawing and fonts (`vsdk/gr.cpp`, `vsdk/gr_font.cpp`, 63); `--check` the check glue, and each planted `[Debug] RustGr2dFault` 1 to 3 must be reported |
| `node tools/rust-vfx_lines-difftest.mjs [--rounds N] [--seed S] [--no-run] [--mutate NAME\|all]` | round 10: effect materials and lines (four units), the glue in check mode |

### Round 14, vk_a: the Vulkan device in Rust (added 2026-12-22)

Notes: [src/rust/notes/vk_host.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/vk_host.md). Under `--rust`,
`--rust-check` and `--retire` (with the Vulkan SDK) `modern/vk_device.cpp` and `modern/vk_post.cpp` run in Rust (`RUST_HOST_VK_DEVICE`, cargo
feature `host_vk_device`); `[Debug] RustHost=0` runs their C++ in the same exe.

| Key | What |
|---|---|
| `[Debug] RustVkFault=1\|2\|3` (test only; read at `vk_init`, Rust host only) | a planted fault in the Rust device: 1 the frame's first colour clear dark red instead of black (the forwarding only: the bars around the picture); 2 the read-back's red and blue swapped (captures and `PixTrace`); 3 the depth image's layout barrier at the frame's start left out (validation errors under `repro-run --vkvalidate`). 0 or absent in every normal run |

### Round 14, traces_b (added 2026-12-22)

Notes: [src/rust/notes/traces_b.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/traces_b.md). The sound
trace, the file trace, the globals image, the start-up lists and `experimental/repro.cpp` have Rust writers (`RUST_TRACES_B`, the
`--rust` builds); `[Debug] RustTraces` picks the side as for every instrument.

| Key or tool | What |
|---|---|
| `[Debug] RustTraces=2` with `SoundTrace`, `FileTrace`, `GlobalsImage`, `StartupLists` | the Rust files beside the C++ ones: `soundtrace.rs.txt`, `repro-filetrace.rs.txt` (or `filetrace.rs.txt`), `globalsimage.rs.bin`, `startuplists.rs.txt`. Each must equal its C++ twin byte for byte (`cmp`). Under 1 only the Rust file is written, under the C++'s name |
| `[Debug] RustTraces` and the repeatable runs | 1: the Rust drives `FixedSeed`, `FixedFrameTime`, `FixedFramePace` and the epoch (compare a run under 0 with one under 1: the state trace and the other traces). 2: the C++ drives and the Rust runs beside it on every call and compares; the counts and the first 20 differences in `agent\reprocheck.rs.txt` (`[Debug] ReproCheckFile`), rewritten at every epoch and every 600 frames, the last line `T epochs E frame F differences N` |
| `[Debug] RustTracesBFault=1..3` (test only) | a planted fault in this lane's Rust writers (a wrong seed, a skipped field, an off-by-one; the table in the notes); each must make the Rust file differ from the C++'s (or `reprocheck` report differences). Logged when set |
| `node tools/rust-traces_b-difftest.mjs [--cases N] [--seed S] [--mutate NAME\|all]` | the Rust number printing (`traces_b/fmt.rs`: `%.9g`, `%.6f`, `%d`, `%u`, `%lld`, `%x`, `%016llx`, FNV-1a, the two word sanitisers) against the C runtime's `printf` with the game build's flags, out of the game; `--mutate` runs the negative controls. Output `build/traces_b-difftest` |

### Round 15, the rest of the harness in Rust (harness, added 2026-12-23)

Notes: [src/rust/notes/harness_r15.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/harness_r15.md). The call
hooks of the sound trace, `rand` / `srand`, the save screen's clock, the alloc note, the planted crash, the host trace, and the entry
points of the device log and the OpenGL log are Rust in the `--rust` builds; the C++ stays behind the switches below.

| Key or tool | What |
|---|---|
| `[Debug] RustTraces=0\|1\|2` | now also picks the side of `HostTrace` (2: `agent\hosttrace.rs.txt` beside the C++'s) and `AllocTrace` (2: `agent\alloctrace.rs.txt`; the key is read from the ini by the first allocation, before WinMain), of the sound trace's hooks (2: the Rust hook around the C++ hook, each with its own arguments and depth) and of the device log's handle table and entry points. Each pair must be byte-identical (`cmp`) |
| `[Debug] RustHarness=0\|1\|2` | now also picks the side of `rand` / `srand`, of the save screen's clock, the written files' dates and `PlantCrash`. 2 runs both generators on every call and logs what it compared: `rust harness: at exit: rand compared N, differences D; clock compared ...` in `summonerfix.log` |
| `[Debug] RustHarnessFault=1..6` (test only, the Rust side only) | a planted fault: 1 `srand` seeds with one more (the state trace under `RustHarness=1`, the counts under 2); 2 `HostTrace`'s frame one too high; 3 `AllocTrace`'s sizes one too high; 4 the fixed clock one second late; 5 the sound trace's `snd_set_volume` without its volume; 6 `glBindTexture` not given to the Rust GlTrace |
| `[Debug] RustDsTraceFault=4` (test only) | the Rust handle table counts its ids by two (the `blk` / `wrt` lines and the id comparison, logged as `ds trace: handle ids differ`) |
| `node tools/rust-harness_r15-difftest.mjs [--seeds N (4)] [--count N (4000)] [--no-run]` | the real `repro.cpp` (without the trace), `host_trace.cpp`, `ds_shims.cpp` and `sound_trace.cpp` against the Rust, out of the game: the generator on five threads with its accessor and its log of callers, the clock and the file dates, the alloc note, the host trace, the handle table past its 512 slots, all 51 sound hooks. Sides 0, 1, 2 and an exe of the `--retire` form write the same files; the planted faults are caught. Links two exes: run it through the build lock. Output `build/h15-difftest` |
| `link-build --retire harness,traces_b,host_ds,ds_trace,host_gl,gl_trace` | the rehearsal without any C++ instrument and without the two check-mode recorders. `ds_trace` needs `host_ds` in the list, `gl_trace` needs `host_gl` (an `#error` says so) |

### Round 14, the table image in Rust (added 2026-12-22, table_image)

Notes: [src/rust/notes/table_image.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/table_image.md), section "The table image in Rust".

| Key or tool | What |
|---|---|
| `[Debug] TableImage=1` with `RustTraces=1` or `2` (builds with `RUST_TABLE_IMAGE`: `--rust`, `--rust-check`, `--retire`) | the Rust writer of the table image (`src/rust/pathfinding/src/table_image.rs`) writes it: under 1 instead of the C++ (same file), under 2 beside it (`agent\tableimage.rs.txt`; under repro-run `agent\repro-tableimage.rs.txt`); `cmp` the pair or `table-image-diff` it. The other `TableImage*` keys work the same; log lines start `table image (rust):` |
| `[Debug] RustTableImageFault=1\|2\|3` (test only) | a planted fault in the Rust writer: 1 the record hash seed, 2 `materials`' field `weight_mult` skipped, 3 the point number one higher. Each makes the `.rs` file differ from the C++ one from the first point |
| `node src/rust/pathfinding/src/table_image/schema-gen.mjs [--defines FILE]` | regenerates `table_image/schema.rs`: clang's `__builtin_dump_struct` calls for the 76 record types the table image dumps, with every value's place found by bit-index probes, and the members, constants and globals the walkers read. Run it after a header change of such a type (the Rust stays off with an error line when a global's size differs) |
| `cargo test --features table_image` (in `src/rust/pathfinding`) | the writer's number formatting against `_snprintf`, its comma lists against the C++'s `strstr` loop, the `.addr` parsing against `sscanf`, the schema's consistency |

### Round 14, step 0 (added 2026-12-22, helper_b): the host's interfaces, the Vulkan validation count

Notes: [src/rust/notes/host-crates.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/host-crates.md).

**`node tools/host-ffi-check.mjs [--gen] [--gen-dir DIR] [--fault 1|2|3] [--keep]`:** Rust against C for what the host shares with
other code. Run it under the build lock: it builds a C++ program and runs `cargo test`.
- **FFmpeg:** the offsets and sizes of the 55 structure fields `modern/bink.cpp` reads and its 16 constants, from a C++ program built
  against `FFMPEG_DIR`'s headers, against `src/rust/pathfinding/src/host_ffi/ffmpeg.rs`.
- **Vulkan:** size, alignment and every field of the 99 structures the renderer uses (`modern/vk_*.cpp` and those nested in them),
  `vulkan_core.h` against the `ash` crate's types (`host_ffi/vk_layout_gen.rs`, which the tool generates; `--gen` rewrites it, and a stale
  one is an error).
- **Shaders:** every SPIR-V word the C++ exe embeds (`obj/gen/vk_shaders.h` of the newest 64-bit clang link build, or `--gen-dir`)
  against the Rust's (`host_ffi/vk_shaders.rs`, compiled by the crate's `build.rs` with `glslc` and link-build's options).
- The Rust side is the test `host_ffi_dump` with the cargo feature `host_vulkan` (target folder `build/rust-host-ffi`). Exit code 1 on any
  difference. `--fault N` plants a fault in the Rust side's output (1 a wrong offset, 2 a missing field, 3 a changed shader word), which
  must be reported. **Observed (2026-12-22):** all 966 lines agree; the three faults are caught.

**`repro-run.mjs --vkvalidate`:** the run under the Vulkan renderer with the Khronos validation layer (`[Display] Renderer=Vulkan`,
`[Debug] VulkanValidation=1`; `Mode=Exclusive` becomes `Window`, any other mode is kept). Afterwards it counts the validation errors and
warnings in `summonerfix.log` (the host deletes the log at each start, so it is the run's), prints `vkvalidate: N errors, M warnings` and
writes `TRACE.vkval.txt` (the counts per message id, then the messages). The exe logs only its first 200 messages, so 200 means "at
least". A log without `vulkan: validation layer on` fails the run. `--vkcount LOG --out TRACE` counts a kept log without a run.

### Round 14, the Rust GlTrace writer (gl, added 2026-12-22)

Notes: [src/rust/notes/gl_trace.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/gl_trace.md), "The Rust writer".

| Command or key | What |
|---|---|
| `[Debug] RustTraces=1\|2` with `GlTrace=1` (`--rust` builds, `RUST_GL_TRACE`) | `src/rust/pathfinding/src/gl_trace.rs` writes the OpenGL call hash: under 1 alone into `GlTraceFile`, under 2 beside the C++ writer into the same name with `.rs` before the extension (`agent\gltrace.rs.txt`), from the same calls; the pair must be byte-identical (`cmp`, or `tools/gl-trace-diff.mjs`) |
| `node tools/rust-gl_trace-difftest.mjs [--seeds N (8)] [--frames F (3000)] [--fmt N (400000)] [--no-run] [--keep]` | the real `modern/gl_shims.cpp` and the Rust writer on random calls of all 48 entry points (with check-mode replays among them), out of the game: the Rust `%g` / `%.9g` against `_snprintf`; per seed the `RustTraces=2` pair identical and `RustTraces=0` against `1` identical; each planted fault caught. Links an exe: run it through the build lock |
| `[Debug] RustGlTraceFault=1\|2\|3` (test only) | the Rust writer only: 1 a wrong seed of an upload's pixel hash; 2 the fog colour's alpha left out of `Fogfv`; 3 the F lines' frame number one too high. Caught by comparing the `RustTraces=2` pair |

### Round 14 stage 2, the OpenGL shims in Rust (gl2, added 2026-12-22)

Notes: [src/rust/notes/gl_host.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/gl_host.md). Builds with
`RUST_HOST_GL` (`--rust`, `--rust-check`, `--retire`): the 48 `gl_shim_*` entry points and `gr_opengl_set_pixel_format` are Rust
(`src/rust/pathfinding/src/host_gl.rs`); `[Debug] RustHost=0` runs the C++ shims (`cpp_gl_shim_*`) in the same exe. GlTrace and the
check-mode recorder record before the call in both hosts, so they compare the two; PixTrace and captures compare the pixels.

| Command or key | What |
|---|---|
| `[Debug] RustGlFault=1\|2\|3` (test only; `RustHost=1` only) | a fault in the Rust forwarding, after the record: 1 the blend function's `GL_ONE_MINUS_SRC_ALPHA` destination factor passed as `GL_ONE`; 2 `GL_TEXTURE_ENV_MODE` `GL_MODULATE` passed as `GL_REPLACE`; 3 `GL_TEXTURE_MAG_FILTER` `GL_LINEAR` passed as `GL_NEAREST`. PixTrace and the captures must differ, GlTrace stays identical |
| `node tools/rust-host_gl-difftest.mjs [--seeds N (6)] [--frames F (300)] [--no-run] [--keep]` | the real `modern/gl_shims.cpp` (with `RUST_HOST_GL`) and the Rust shims (rustc alone, windows-sys from a cargo build in `build/`) drawing random frames through every entry point into a real OpenGL context of a hidden window, each frame read back through `gl_shim_glReadPixels` and hashed, with check-mode records and replays: per seed `RustHost=0` twice (repeatable) and `1`, frames and the C++ GlTrace identical, no pixel changed by a replay; each `RustGlFault` caught by the pixels and not by GlTrace; under `RustHost=0` the key changes nothing. Needs a `--rust` build first; links an exe: run it through the build lock |

### Round 14, traces_a (added 2026-12-22): the screen trace, GrTrace and PixTrace writers in Rust

Notes: [src/rust/notes/traces_a.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/traces_a.md).
Builds with `RUST_TRACES_A` (`--rust`, `--rust-check`, `--retire`) have both writers of each of the three traces; `[Debug]
RustTraces` (above) picks them. Under `RustTraces=2` the Rust files are `agent\screentrace.rs.txt`, the GrTrace and PixTrace
file names with `.rs` before the extension (repro-run's `repro-grtrace.rs.txt`, `repro-pixtrace.rs.txt`), and a saved odd
picture `pixodd-E-F.rs.bmp`; each must be byte-identical to its C++ twin (`cmp`).

| Key or tool | What |
|---|---|
| `[Debug] RustTracesAFault=1..3` (test-only; 0 the default) | plants a fault in the three Rust writers, logged at start: 1 a wrong hash seed (every screen S line, every Gr F line, every Pix P line), 2 a skipped field (`game_mouse_z` in the screen hash; the tmapper's vertex count in GrTrace; the last cell of a P line), 3 off by one (the epoch of the screen and Gr E lines, the frame of the P lines). A dual run with it must give files that differ |
| `node tools/rust-traces_a-difftest.mjs [--cases N] [--seed S] [--mutate NAME\|all]` | the hashes and the number printing of the Rust writers (`traces_a/out.rs`) against the C++ writers' own hashers (extracted from the three `.cpp` files into `build/traces_a-difftest/extracted.h`) and the C runtime's `%g`, `%.9g`, `%d`, `%u`, `%x`, `%08x`, `%016llx`, `%lld` (built with the 64-bit player build's flags). `--mutate` runs the negative controls. Needs `CLANG_DIR` and rustc |
| `node src/rust/pathfinding/src/traces_a/genfields.mjs HEADER OUT [--check]` | regenerates (or checks) `traces_a/fields_list.rs` from `include/engine/rust/traces_a_rust.h`'s descriptor list |

### Round 15, number formatting (format, added 2026-12-23)

Notes: `src/rust/notes/format.md`, `src/rust/notes/crt_inventory.md`.

| Tool | What |
|---|---|
| `node tools/rust-format-difftest.mjs [--rounds N] [--seed S] [--tables DIR] [--mutate NAME\|all]` | the crate's own formatter and number readers (`glue::cfmt`) against the C runtime the game links: every format of up to four characters after the `%`, random conversions and values, every format literal of the crate and (with `--tables`, a folder of extracted tables) of the game's texts, `_snprintf`'s cut, `sscanf`, `atof`, `strtol`, a FILE in text mode. `--mutate` runs the negative controls. Needs `CLANG_DIR` and rustc |
| `node tools/crt-inventory.mjs [--lib FILE.a] [--exe GAME.exe] [--md]` | the C runtime functions the crate declares, with files and call counts; `--lib`: which a built library still refers to; `--exe`: the DLL each comes from. Needs `CLANG_DIR` |

### Round 14 stage 2, the display host in Rust (display, added 2026-12-22)

`modern/display.cpp`, `gamma.cpp` and `host.cpp` in Rust (`src/rust/pathfinding/src/host_display/`; notes
`src/rust/notes/display_host.md`): define `RUST_HOST_DISPLAY`, cargo feature `host_display`, both set by `--rust`, `--rust-check` and
`--retire`; the C++ stays behind `[Debug] RustHost=0`.

| Key or tool | What |
|---|---|
| `[Debug] RustHost=0\|1` (builds with `RUST_HOST_DISPLAY`) | also picks the display, brightness and settings host: the Rust reads the key itself as the first thing of `modern_host_init` (WinMain's first call) and keeps the choice for the run. 1 (the default) logs `modern host: RustHost=1 (round 14 stage 2: the Rust host)` |
| `[Debug] RustDisplayFault=1\|2\|3` (test only, read under RustHost=1) | a planted fault in what the Rust gives OpenGL or Win32: 1 every mapped `glViewport` one pixel to the right; 2 the window one pixel narrower at set-up (HostTrace's `SetWindowPos` line shows it); 3 the bars beside the picture cleared dark blue. Each makes the picture (PixTrace) differ from a run without it. Logged when set |
| `node tools/rust-host_display-difftest.mjs [--cases N] [--seed S] [--mutate NAME\|all]` | the Rust's arithmetic (`host_display/pure.rs`: the output map, the window's fit, the viewport edges, the thumbnail's box filter, the captures' down-sampling and BMP headers, the address table's parsing and look-up, the log line, the gamma ramp, the FNV hash) and its printf conversions (`cfmt.rs`) against the C++ units' own code, extracted from their source into `build/host_display-difftest/extracted.h`, and the C runtime's `printf` / `fscanf` (the 64-bit player build's flags), out of the game. `--mutate` runs the negative controls. Links an exe: run it through the build lock |
| `tools/repro/display-badge.txt` | the fast-mode badge over the paused play menu (agent mode's `speedkey`, `[Game] SpeedMode=Hold`), for comparing the badge between hosts |
| `tools/repro/display-window-options.txt` | the first visit of `writer-options-playmenu` with its positions moved to a 1600x1200 `Mode=Window` window (the original's positions are the borderless window's). For the desk block (it moves the gamma) |

### Round 14, stage 2: the host parts' build rows (helper, added 2026-12-22)

Notes: [src/rust/notes/host-cnames.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/host-cnames.md) (the C names and the table of parts).

| Key or flag | What |
|---|---|
| `link-build --rust` (also `--rust-check`, `--retire`) | since 2026-12-22 (stage 2) also defines `RUST_HOST_DS`, `RUST_HOST_GL`, `RUST_HOST_DISPLAY`, `RUST_HOST_KEYS`, `RUST_HOST_MOVIES`, `RUST_HOST_FEATURES`, `RUST_HOST_JPEG`, and with the Vulkan SDK `RUST_HOST_VK_DEVICE`, `RUST_HOST_VK_DRAW`, with the cargo features `host_<part>` (`tools/rust-build.mjs` `HOST_PARTS`; the two Vulkan features turn on `host_vulkan`, so every `--rust` build with the SDK compiles `ash`). Each lane renames its C++ `cpp_*` under its define; `[Debug] RustHost` picks the side |
| `link-build --retire host_ds,host_gl,host_display,host_keys,host_movies,host_vk_device,host_vk_draw,host_features,host_jpeg` | the rehearsal without a host part's C++: defines `RUST_HOST_<PART>_RETIRED` and (all but `host_features`) the cargo feature `retired_host_<part>`, under which the Rust calls no `cpp_*`. `host_jpeg` also links neither libjpeg's 24 objects nor `jpeg_stub.c`. **Observed 2026-12-22:** with no lane's code in yet, the eight rows other than `host_jpeg` link with `unresolved 0`; `host_jpeg` leaves the eight `jpeg_*` entry points unresolved until the jpeg lane's Rust defines them |
| libjpeg under `RUST_HOST_JPEG` | once `src/rust/pathfinding/src/host_jpeg.rs` exists, the 24 objects are compiled with the eight public names as `cpp_*` (`-Djpeg_std_error=cpp_jpeg_std_error` ...) into `jpeg-cpp/` of the build folder, so a build without the define never links them |
| `node tools/traces-b-layout.mjs [--obj PATH] [--check]` | the traces_b layout table (`tb_layout`, 153 rows, `modern/rust_traces_b.cpp`) as Rust constants: reads the glue's object of a `--rust` build (default `build/link-exp-clang-x64-rust/obj/modern_rust_traces_b.obj`, with `llvm-readobj`: the bytes give the values, the `ADDR64` relocations mark the rows that are addresses) and writes `src/rust/pathfinding/src/traces_b/layout_values.rs`; `--check` only compares (exit 1 on a difference). The Rust reads the constants and the address rows from the table, and compares every constant with the table at start (a difference turns its writers off, logged). **Observed 2026-12-22:** 129 constants, 24 addresses. Run it after a change to a structure the table names |
| `tools/cpp-census.mjs --host-names FILE` | one line per live C++ function outside `game/` and `vsdk/`: group, unit, name, instructions, `to port` or `behind a switch` (tab separated) |

### Round 14, stage 2: the Vulkan back end's drawing half in Rust (vk_b, added 2026-12-22)

Notes: [src/rust/notes/vk_host.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/vk_host.md) (section vk_b).

| Key or flag | What |
|---|---|
| `node tools/rust-host_vk_draw-difftest.mjs [--seeds N (6)] [--n N (2000)] [--no-mutants] [--no-run]` | the real `modern/vk_draw.cpp`, `vk_tcache.cpp` and `vk_scene_level.cpp` (compiled into `host_vk_draw/difftest.cpp` with stand-ins for the device and the game, and recorders behind the Vulkan function pointers) against the Rust pure parts (`host_vk_draw/pure.rs`, rustc alone) on random inputs: the pipelines' blend factors, `gr_opengl_set_mode`'s state, the viewport mapping, the scissor and push constants of a draw, the tmapper's and bitmap's vertices, the read-back box filter, the texture sizes and levels, the image memory's free lists, the draw list's index renumbering. Each seed must agree; each of the 12 mutants (`--cfg vkb_mutants`) and planted fault 1 must be caught. No game files, no Vulkan device. Links an exe: run it through the build lock. Output `build/host_vk_draw-difftest` |
| `[Debug] RustVkDrawFault=1\|2\|3` (test only, read at `vk_draw_init`, the Rust host only) | 1 blend pair 3 (`SRC_ALPHA`, `ONE_MINUS_SRC_ALPHA`) gets the destination factor `ONE` (the forwarding only: the pipelines); 2 a level vertex's red and blue swapped where the draw list's client arrays become vertices; 3 every viewport one pixel lower (`gr_opengl_set_viewport`'s mapping). Each is meant to show in PixTrace and the captures, not in GrTrace (which is taken before the back end) |

### Round 14, the movie host in Rust (movies, added 2026-12-22)

Notes: [src/rust/notes/movies_host.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/movies_host.md).
Builds with `RUST_HOST_MOVIES` (`--rust`, `--rust-check`, `--retire`) have both movie hosts: the Rust one
(`src/rust/pathfinding/src/movies.rs`: the eight Bink calls through FFmpeg, `movie_play`, `movie_blit_frame`) and the C++ one
(`modern/bink.cpp`, `vsdk/unnamed_movie_0x5172f0.cpp`, as `cpp_*`); `[Debug] RustHost` picks one at start-up.
`--retire host_movies` leaves only the Rust. The two keys below are read by both hosts (and by every 64-bit build), so a
trace compares the hosts and the builds.

| Key or tool | What |
|---|---|
| `[Debug] MovieTrace=1` (`[Debug] MovieTraceFile`, default `agent\movietrace.txt`; test only) | one line per Bink event, opened at the first `BinkOpen`: `O <file> <w> <h> <frames> <fps num> <fps den> <audio rate or 0> on\|off\|silent` at each open, `E <file> 1\|2\|3` for an open that failed (no FFmpeg, not opened, no video decoder), `F <frame> <surface> <w> <h> <pitch> <x> <y> <hash>` for each frame `BinkCopyToBuffer` writes (FNV-1a 64 of the rows written), `S` / `K <frame> <surface>` for a copy skipped (no new frame / no scaler), `A <block> <samples> <hash>` for each audio block given to `waveOut` (FNV-1a 64 of its 16-bit stereo bytes), `X <block>` for a chunk dropped with every buffer busy, `C <frame> <frames> <blocks> <dropped>` at the close. `<file>` is the name after the last separator. No times: the pacing follows the wall clock, so the trace of a movie played to its end is the same in every run (Inferred; drops can differ with sound on). The only witness of movie sound: no other trace sees `waveOut` |
| `[Debug] MovieSilent=1` (test only) | no `waveOut`: the audio is decoded and converted as with sound, and each block traced as it would be given (no buffer is ever busy, so nothing is dropped); the movie plays without sound. For the runs that must not use the sound card |
| `[Debug] RustMovieFault=1\|2\|3` (test only) | the Rust host only: 1 the stereo channels swapped in each block given to `waveOut` (the forwarding only), 2 the last row of each frame not written, 3 `BinkNextFrame` skips a frame once (10 to 12). Each must make the MovieTrace differ from the C++ host's |
| `node tools/rust-movies-difftest.mjs [--game DIR] [--frames N] [--fault 1\|2\|3\|all] [--mutate NAME\|all]` | out of the game: the C++ and the Rust Bink calls on every `data\movies\*.bik` of DIR (default the main checkout's `Summoner\`, read only), each frame copied by both in both surface types (RGB565 and 24-bit BGR, a wider pitch and an offset, the whole buffers compared), the handles' four fields after every call, the results, then the two MovieTrace files and the two logs byte for byte; `MovieSilent=1`, so nothing is played. `--fault` and `--mutate` are the negative controls. Copies FFmpeg's five DLLs from `FFMPEG_DIR\bin` into `build/movies-difftest`. Links an exe: run it through the build lock |

### Round 15, the Bink decoder in Rust (bink, added 2026-12-23)

Notes: [src/rust/notes/bink_decoder.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/bink_decoder.md). In builds
with `RUST_HOST_MOVIES` the Rust movie host can decode the movies itself (`src/rust/pathfinding/src/movies/bink_dec.rs`, `bink_audio.rs`,
`bink_rgb.rs`; written from public descriptions and black-box measurements of FFmpeg, not from FFmpeg's source). The default stays FFmpeg.

| Key or tool | What |
|---|---|
| `[Debug] MovieDecoder=ffmpeg\|rust` | the Rust host only (`RustHost=1`): `rust` decodes the Bink files with the Rust decoder (video, audio, the two colour conversions) and loads no FFmpeg DLL; the default `ffmpeg` keeps round 14's FFmpeg path. Read at the first `BinkOpen`; the log says `movies: the Rust Bink decoder (MovieDecoder=rust)`. MovieTrace lines are the same as FFmpeg's, except the audio blocks' hashes (the samples differ by at most 1 in 0.05 % of the values, notes) |
| `[Debug] RustBinkFault=1\|2\|3` (test only) | with `MovieDecoder=rust`: 1 the inverse DCT's rounding constant 128 instead of 127, 2 the run blocks' scan number one higher, 3 the residue blocks' vertical motion negated. A log line names the fault; each must make the picture differ |
| `node tools/rust-movies-difftest.mjs --planes [--frames N] [--bink-fault 1\|2\|3\|all]` | the decoder alone (`movies/bink_planes_root.rs`, rustc) against FFmpeg's `binkvideo` and `binkaudio_rdft` through its API (`movies/bink_planes_difftest.c`, with the host's swscale and swresample calls): every Y, U and V plane of every frame, both surface types into a buffer with a wider pitch and an offset, the audio blocks' sizes and every 16-bit sample; samples off by exactly 1 are counted apart, anything more is a difference. Links an exe: through the build lock |
| `node tools/rust-movies-difftest.mjs --decoder rust [--bink-fault 1\|2\|3\|all]` | the host difftest (above) with the Rust side on `MovieDecoder=rust`: pixels, handles, results, logs and the MovieTrace against the C++ host on FFmpeg; the audio lines are compared by number and size only. `--bink-fault`: each planted fault must be reported |
| `tools/repro-run.mjs`: a scenario's `#ini Game SkipIntroMovies=0` | (2026-12-23) keeps the intro movies; every other scenario still runs with `SkipIntroMovies=1`. For the intro's MovieTrace |
| `AGENT_NO_MOVIE_ESC=1` (environment, `tools/agent.mjs start`) | (2026-12-23) no Esc while a movie is open: the intro plays to its end. Without it an Esc sent as a movie ends can reach the main menu and quit the game |

### Round 14 stage 2, the keys host (keys, added 2026-12-22)

`modern/keys.cpp` and `experimental/controller.cpp` in Rust (`src/rust/pathfinding/src/host_keys.rs`, define `RUST_HOST_KEYS`; notes
[keys_host.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/keys_host.md)). `[Debug] RustHost=0` runs the C++ in the same exe.

| Tool or key | What |
|---|---|
| `node tools/rust-host_keys-difftest.mjs [--seeds N] [--seed S] [--max-tries T] [--no-run]` | the C++ (both units `#include`d by the driver `src/rust/pathfinding/src/host_keys/difftest.cpp`) against the Rust (rustc alone, `--cfg host_keys_difftest`), out of the game: per seed a fake ini (odd entries: hex codes, long names, comments, mouse buttons, out-of-range numbers), a fake clock, a fake XInput (which DLLs exist, a state table per frame) and fake game globals; init, window messages, the entry points, reloads, the speed key, the controller's 300 frames with synthetic states; every call out and a state dump must be equal, and the parsers (`KeyParse`, `pad_key_parse`, `KeyNameOf`, `KeyParseSection`) too. Then the 13 mutants and the 3 planted faults must each make a seed differ. **Observed 2026-12-22:** 300 seeds equal (457,654 events), all 16 caught |
| `[Debug] RustKeysFault=1..3` | test only, the Rust host only: 1 every bound game key of `[KeyBindings]` one higher; 2 each `[ConsoleKeys]` command stored for the key one scan code higher; 3 `[Game] SpeedFactor` one higher (the badge, the `hotkeys:` log line). A log line names the fault |
| `tools/repro/keys-*.txt` | four scenarios for the lane: `keys-bindings-mouse` (keys as mouse buttons, mouse and side buttons as keys, a hex code), `keys-editor-console` (`ScriptEditorKey`, console keys), `keys-speed-badge` (the badge in the picture), `keys-controller-ini` (`[Controller] Enabled=1`; the agent's `pad` is refused in frame mode) |

### Round 14 stage 2, libjpeg's compression path in Rust (jpeg, added 2026-12-22)

`src/rust/notes/jpeg.md`; the IJG notice: [Credits](../credits.md). In builds with `RUST_HOST_JPEG` (`--rust`, `--rust-check`, `--retire`)
the Rust defines libjpeg's eight entry points that `jpeg_write_file` calls, and `[Debug] RustHost=0` forwards them to the C library
(compiled with those names renamed `cpp_*`).

| Tool or key | What |
|---|---|
| `node tools/rust-jpeg-difftest.mjs [--cases N] [--seed S] [--objs DIR]` | the C library against the Rust on random pictures and settings (sizes 1x1 to 1280x960, qualities, the three DCTs, optimised tables, smoothing, restarts, sampling factors, colour spaces, multi-scan scripts, markers, row chunks; a third of the cases exactly the game's calls, half of those through the public names under each `RustHost`); every file byte-identical, and the computed parameters and warning counts equal. A layout check of the five public structures first. `--objs DIR`: link a link build's own libjpeg objects (its `jpeg-cpp` folder). Links an exe: through the build lock |
| `... --mutate all` / `--mutate N` | the negative control: 29 one-line changes of the Rust (a copy in `build/jpeg-difftest`), each must be caught |
| `... --faults` | the three planted faults, each must be caught |
| `[Debug] RustJpegFault=1..3` | test only, the Rust side: 1 the luminance table's DC step one larger, 2 the 0x00 after a 0xFF data byte left out, 3 the file's last byte not written (the stdio destination, the forwarding to the C runtime alone). 0 (the default) none |

### Round 14 stage 2, the features in Rust (features, added 2026-12-22)

`src/decomp/experimental/` except the controller and repro.cpp in Rust (`src/rust/pathfinding/src/features/`, define `RUST_HOST_FEATURES`,
cargo feature `host_features`; notes `src/rust/notes/features_host.md`). `[Debug] RustHost` picks the side at run time; the C++ is kept as
`cpp_*`. Every feature keeps its ini key.

| Tool or key | What |
|---|---|
| `node tools/rust-features-difftest.mjs [--cases N] [--seed S] [--mutate NAME\|all]` | the features' pure part (`features/pure.rs`: the widescreen placement and shifts, the cheats' clamp and experience rounding, the game options' thresholds, autosave's clamps, name match, slot choice and clock, the level reverb's flags and parse, the frame cap and field of view, the hi-res headers and scaling) against the C++'s formulas (`features/difftest.cpp`, the game build's clang flags), out of the game; `--mutate` runs the negative controls (29 mutants of `pure.rs`), each must be caught. Output `build/features-difftest` |
| `[Debug] RustFeaturesFault=1..3` (test only) | a planted fault in the Rust features: 1 the widescreen clip one pixel right of the shift (`gr::ui_set_clip`'s call only), 2 the autosave description's slot number one higher, 3 the experience multiplier truncates instead of rounding. Not logged (experimental.log is one of the witnesses) |
| `tools/repro/features-*.txt` | four scenarios with the features' keys on (widescreen in a 1600x900 window, autosave over three level changes and a timer, cheats in a fight, the other keys at once) |

### Round 13, the list box (added 2026-12-21, the listbox porter)

Notes: [src/rust/notes/listbox.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/listbox.md).

| Command or key | What |
|---|---|
| `node tools/rust-listbox-difftest.mjs [--cases N (112000)] [--seed S] [--no-run] [--mutate NAME\|all]` | the list box unit's 56 functions, C++ against Rust on random list box worlds (layout stand-ins answer from the content); `--mutate all` runs 61 one-line mutants, each must be caught |
| `[Debug] RustListboxFault=1\|2` (`--rust` builds) | 1: one more pixel between the entries (`recalc_content_size`: state trace, draws); 2: the text shadow at x + 2 (`draw`: draw hash, GrTrace, GlTrace, PixTrace only). 0 or absent in every normal run; set it only through a scenario's `#ini` line |
| `link-build --retire listbox` | the `--rust` exe without the unit's 56 C++ reference bodies (`RUST_LISTBOX_RETIRED`, bodies only) |

### Round 13, editor_files (added 2026-12-21)

**`node tools/rust-editor_files-difftest.mjs [--cases N (54000)] [--seed S] [--no-run] [--stubs] [--mutate NAME|all]`**: the difftest of the
script editor's files lane (54 functions: the script, level table and level item writers, Save, Load, the action and parameter dialogs, the
message boxes; `src/rust/notes/editor_files.md`). The editor's unit is compiled with all three editor lanes' defines, so every public name the
lane calls is a logging stand-in of the test (`src/rust/pathfinding/src/editor_files/difftest.cpp`); `File::write_line` logs every line, so the
files are compared line by line. A case that makes either side crash is caught (a vectored handler); both sides crashing is counted apart (an
input the original crashes on too), one side crashing is a difference. `--mutate all`: 54 mutants, one per function. It links an exe: run it
through the build lock in a round.

Planted fault, Rust side only, off unless the key is set: `[Debug] RustEditorFilesFault=1` writes `+Actionx:` for `+Action:` in a saved
script's `#Objects`, `=2` drops its `#Doors` line (both seen by comparing the saved script with the settled build's).

### Round 12, step 0 (helper_a, added 2026-12-20)

**`[Debug] FillAlloc=<byte>` and `[Debug] AllocTrace=1`** (`modern/repro.cpp`, `include/modern/repro_alloc.h`; notes
`src/rust/notes/allocators.md`): repeatable runs only (`FixedSeed` or `FixedFrameTime` set). The game's allocator (the C++ of
`vsdk/memory.cpp` in the clang fixed builds, or the Rust of the module allocators) reports every block it hands out: `operator new`'s
`malloc` block and `Mempool::allocate_in_mempool`'s block. FillAlloc fills it with the byte (decimal or `0x..`); AllocTrace writes
`agent\alloctrace.txt` (or `[Debug] AllocTraceFile`): `<ordinal> h <size>` or `<ordinal> m <size> <pool> <offset>` per block of the main
thread, `E <n>` at each epoch, `#` comments; never a heap address. Not covered by the fill: direct `malloc` callers, the stack,
`NoRlsAllocPool` reuse. Observed 2026-12-20: built and linked in `--rust`; in-game runs are the game agent's (round 12).

**`tools/alloc-trace-diff.mjs A B [--from-epoch N] [--context K]`**: compares two AllocTrace logs (the ordinal is not compared, the
rest of each line is); prints `identical (...)` or the first differing line with context and the blocks per epoch; exit 1 on a
difference, also when one log is shorter.

**`tools/rust-file_objects-difftest.mjs [--cases N] [--seed S] [--runs R] [--no-run] [--mutate NAME|all]`**: the difftest of the modules
file_objects and allocators and of devices 2 and 3 (`src/rust/notes/devices.md`): each function's Rust export against its C++
reference (the units' bodies, the derived reference classes, `allocators_cpp`'s operators) from one saved world (the object, a bump
heap of the driver, a test Mempool, the common block), rows per function; links with `-force:unresolved` (the units' other callees
are never reached; a name the test does reach and nobody defines jumps to nowhere, so a crash there means a missing stand-in).

## Options and keys of the kept tools, removed with them

Of `tools/link-build.mjs`:

| Option | What |
|---|---|
| `--rust` / `--rust-check` | 64-bit clang build only (2026-12-12, the [Rust pilot](rust-port.md#pilot-2026-12-12)): the pathfinding geometry unit also comes from Rust, and since the [second module](rust-port.md#second-module-pathfindingcpp-2026-12-12) (same day) the runtime part of `game/pathfinding.cpp` (24 functions) too. The tool runs `cargo build --release --target x86_64-pc-windows-gnullvm` in `src/rust/pathfinding` (until the second module `src/rust/pfgeom`; target folder `build/rust-pathfinding`, through `tools/rust-build.mjs`; a clear error when cargo is missing) and links `libpathfinding.a`. It defines `RUST_PFGEOM` and `RUST_PATHFINDING`: the ported functions become `cpp_*`, and `src/decomp/modern/rust_pfgeom.cpp` / `rust_pathfinding.cpp` forward the public names to the Rust (with `rust pathfinding:` call counters in `experimental.log`). `--rust-check` also defines `RUST_PFGEOM_CHECK` and `RUST_PATHFINDING_CHECK`: every call runs both, returns the C++ result, and logs differences and per-function counters to `experimental.log` (`[Debug] ExperimentalLog=1`; for the second module `[Debug] RustRecord=1` also records calls for `tools/pathfinding-replay.mjs`). Output: `build/<folder>-clang-x64-rust` / `-rustcheck`, `<exe>-clang-x64-rust.exe` / `-rustcheck.exe`; the normal player build is untouched |
| `--retire M1,M2` | 64-bit clang build only (2026-12-16, the round-6 retirement pilot; round 7 made it a table of modules, `src/rust/notes/retire.md`): a `--rust` build without the listed modules' C++. Each defines `RUST_<MODULE>_RETIRED`, under which the module's unit compiles none of its ported functions (no `cpp_*` copies) and its glue no forwarders and no check code; the public names the rest of the game calls are linked straight to the Rust exports by lld's `/alternatename` (the table `RETIRE` in the tool: per module the define, unit(s), glue, header and aliases), and the address table gives their Sum.exe rows the Rust addresses. The link prints the `.text` each retired unit and glue keep. Implies `--rust`; refused with `--rust-check`. Modules: 56 since 2026-12-19 (round 11; the list is the table `RETIRE`, and an unknown name prints it). Only `khosani_lab`, `phoenix` and `ghost_rider` have aliases; the 53 `bodiesOnly` rows compile out the reference bodies and keep the glue's forwarders. The names go into the exe's file name, so a long list makes too long a name (Inferred, not tried) (none is retired from the normal `--rust` build: that is the owner's decision, module by module). The retired modules are checked across two exes: this exe against the settled reference build (below). Output: `build/<folder>-clang-x64-rust-retire-<m1>-<m2>`, `<exe>-clang-x64-rust-retire-<m1>-<m2>.exe`; other builds are untouched. *Since 2026-12-23 (round 15):* `--retire all` retires every module that has a row (without the Vulkan SDK the two Vulkan rows are left out) and `-NAME` takes one out again (`--retire all,-hud`); more than four modules are named by their number, `all` by `all`. Every retired module also sets the cargo feature `retired_<m>` (declared for all modules in `src/rust/pathfinding/Cargo.toml`), under which its Rust may call the other modules' Rust directly (`tools/glue-rewire.mjs`, below); `retire.json` carries the features to `spike-build.mjs`. Each set of features has its own cargo folder, `build/rust-pathfinding-retired<N>-<hash>`, whatever the order of the names *Round 15 stage 2 (2026-12-23):* a module whose whole glue file leaves the retired build has its public names as alias rows too; long lists are files, `tools/retire-aliases/<module>.txt` (qualified name, C++ symbol, Rust export, between tabs). |
| `--data LIST` | with `--rust`, `--rust-check` or `--retire` (2026-12-21, round 13, `src/rust/notes/data-move.md`): the C++ data objects of the listed unit groups come from Rust. LIST: switches `<group>_auto` / `<group>_hand` (groups in `tools/data-groups.mjs`), `auto` (every group's AUTO) or `all`. Each switch defines `RUST_DATA_<GROUP>_AUTO` / `_HAND` for the C++ guards and passes the cargo feature `data_<group>_auto` / `_hand`, built in a target folder of its own (`build/rust-pathfinding-data-<switches>`, and with `--out DIR` also `-<DIR's name>`, so a test build never replaces another build's library). `--define RUST_DATA_*` is refused (the Rust side would be missing). Since 2026-12-21 (stage 2) a group's `_hand` brings its `_auto` with it, and the build says so (hand objects point at file statics that only the AUTO half exports). Output: `build/<folder>-clang-x64-rust-data-<switches>` (`-data-auto`, `-data-all`; more than three: `-data-<n>groups-<6 hex digits>`); other builds are untouched. **Since round 13's all-data step (2026-12-21, helper_a's branch; on main when the lead merges it):** with no `--data`, `--rust`, `--rust-check` and `--retire` turn **every group on** (same output names as before, cargo's `build/rust-pathfinding`); `--data none` turns them all off (the data of rounds 1 to 12: output `-data-none`, target `build/rust-pathfinding-data-none`). `--data-ref` and `--define RUST_DATA_PILOT` keep every group off. `tools/spike-build.mjs` passes the same groups to cargo, read from the build's `defines.txt` |
| `--data-ref` | with `--rust` alone (2026-12-21): compiles the game's units with every data group off, `-fdata-sections` (each object in its own section, so its size and alignment are exact) and `-fstandalone-debug` (every type in every object's debug information), into `build/link-exp-clang-x64-rust-dataref`, and links nothing. The objects `tools/data-to-rust.mjs` and `tools/data-check.mjs` read. About 5 minutes |

`tools/retire-aliases-screens.mjs` (round 15 stage 2, 2026-12-23) is data, not a command: `screenAliases`, the linker alias rows (public C++ name = Rust export)
of 16 screen, console and editor modules whose glue file is empty in the `--retire` build. link-build imports it into its RETIRE table.

Of the traces (round 14):

| Key or flag | What |
|---|---|
| `[Debug] RustTraces=0\|1\|2` (64-bit builds) | who writes the trace and image files: 0 the C++ writer (the default in every build during stage 1), 1 the Rust writer only, 2 both. Under 2 the Rust writer writes the same file name with `.rs` before the extension (`trace.txt` -> `trace.rs.txt`; no extension: `.rs` appended), so the existing diff tools compare the pair unchanged. Any other value counts as 0. Accessors: `modern_rust_traces()` and `modern_rust_trace_path()` in C++ (`include/modern/modern.h`), `glue::rust_traces()`, `rust_writes_traces()`, `cpp_writes_traces()`, `trace_path_for()` and `trace_path_rs()` in Rust (`src/rust/pathfinding/src/glue.rs`). A writer that does not exist in Rust yet keeps writing from the C++ |
| `[Debug] RustHost=0\|1` | the host's side for stage 2: 1 the Rust host (the default in builds with `RUST_HOST`, set by `--rust`, `--rust-check` and `--retire`), 0 the C++ host; always 0 in the other builds. Accessors `modern_rust_host()`, `glue::rust_host()`. **Observed 2026-12-22:** nothing reads it yet |
| `link-build --rust` (also `--rust-check`, `--retire`) | also defines `RUST_TRACES_A`, `RUST_TRACES_B`, `RUST_TABLE_IMAGE`, `RUST_DS_TRACE`, `RUST_GL_TRACE` and `RUST_HOST`, and builds the crate with the instruments' cargo features `traces_a`, `traces_b`, `table_image`, `ds_trace`, `gl_trace` (`tools/rust-build.mjs` `INSTRUMENTS`; `spike-build.mjs` maps the defines back to the features) |
| `link-build --retire traces_a,traces_b,table_image,ds_trace,gl_trace` | the rehearsal exe without an instrument's C++ writer: defines `RUST_<NAME>_RETIRED`, which each lane puts around its C++ writer once its Rust writer is proven (**Observed 2026-12-22:** no lane uses it yet, so the rows change nothing) |
| `tools/cpp-census.mjs --rest` | since 2026-12-22 splits the live C++ outside `game/` and `vsdk/` into "to port" and "behind a switch": a function that only `cpp_*` entry points outside `game/` and `vsdk/` reach (the C++ side of `RustHost`, `RustHarness`, `RustTraces`) is reference. The table image, globals image and start-up lists count as harness (before, as host) |

Of `DsTrace`:

*Round 14, stage 1 (ds, 2026-12-22; `src/rust/notes/ds_trace.md`, "Round 14"):* in `--rust` builds the log has a Rust
writer (`src/rust/pathfinding/src/ds_trace.rs`, `RUST_DS_TRACE`). `[Debug] RustTraces=1` has it write `DsTraceFile` alone,
`RustTraces=2` both (the Rust's file is `agent\dstrace.rs.txt`; it must be byte-identical to the C++'s: `cmp`).
`[Debug] RustDsTraceFault=1..3` (test only) plants a fault in the Rust writer: 1 a wrong block-hash seed, 2 the `blk` /
`wrt` lines without their block number, 3 every call line's frame + 1. `node tools/rust-ds_trace-difftest.mjs [--runs N
(12)] [--frames F (400)] [--seed S] [--keep]` runs the real shims out of the game (mmio, ACM, DirectSound without
playing, a timer thread refilling a buffer) in both modes and checks the files are identical, each fault is caught, and
`RustTraces=0` / `1` write one file. **Observed** 2026-12-22: 12 runs identical, the three faults caught; in the game, 13 sound scenarios (`--rust`, `RustTraces=2`) byte-identical and each fault caught on two.
*Round 14, stage 2 (ds2, 2026-12-22; `src/rust/notes/ds_host.md`):* in `--rust` builds the shims themselves are Rust
(`src/rust/pathfinding/src/host_ds.rs`, `RUST_HOST_DS`): the proxies and their method tables, ACM, mmio, the timer and every
argument word of the log's lines. `[Debug] RustHost=0` (and check mode) runs the C++ shims (`cpp_ds_shim_*`) in the same exe,
so `DsTrace` of `RustHost=0` and `1` compares the two hosts. `[Debug] DsReadBack=1` (test only, both hosts, needs `DsTrace`)
asks the device back after each Set call (volume, pan, frequency, format, the 3D buffer's and the listener's values, an EAX
property) and writes the answer on the Set's line after its result: ` rb 0x<hr> <values>`. `[Debug] RustDsFault=1..3` (test
only, the Rust host) plants a fault: 1 the device gets a volume 100 off (seen only with `DsReadBack`), 2 the value word of
`dsb.set_pan` left out, 3 a seek from the start lands 2 bytes further. `node tools/rust-host_ds-difftest.mjs [--runs N
(8)] [--frames F (300)] [--seed S] [--fmt N (200000)] [--no-run] [--keep]` checks the method tables against `vsdk/snd/ds.h` by
method name, the number words against the C runtime, and out of the game (real devices, nothing played) that the log of
`RustHost=0` and `1` is byte-identical in deterministic runs, each fault is caught, the timer-thread runs' `RustTraces=2`
pairs are identical, and the `--retire host_ds` form equals `RustHost=1`. **Observed** 2026-12-22: all of these passed (4 + 2 + 4 + 2 runs, 200,000 numbers, 44 slots).

## The defines, round by round

The rows of the build table in `AGENTS.md` until 2026-12-24. None of these defines is in the source any more.

| Define | Set by | Meaning |
|---|---|---|
| `RUST_PFGEOM` (`_CHECK`) | `--rust` / `--rust-check` (x64 clang only) | the Rust pilot: the pathfinding geometry unit from `src/rust/pathfinding` (cargo; module `pfgeom`), the C++ kept as `cpp_*`; `--rust-check` runs both and logs differences ([Rust port](rust-port.md#pilot-2026-12-12)) |
| `RUST_PATHFINDING` (`_CHECK`) | the same flags (they mean all ported modules) | the second Rust module: 24 functions of `game/pathfinding.cpp` (module `search` of the same crate), glue in `modern/rust_pathfinding.cpp`; `[Debug] RustRecord=1` records calls for `tools/pathfinding-replay.mjs` ([Rust port](rust-port.md#second-module-pathfindingcpp-2026-12-12)) |
| `RUST_COMBAT`, `RUST_GHOST_RIDER`, `RUST_CAMERA`, `RUST_MATRIX`, `RUST_KHOSANI_LAB` (`_CHECK`) | the same flags | round 1 of the parallel port (2026-12-13): `combat.cpp`, the Undead Rider AI, the camera, `vsdk/matrix.cpp`, the Khosani laboratory script; one Rust file and one glue file `modern/rust_<module>.cpp` each, notes in `src/rust/notes/` ([Rust port](rust-port.md#parallel-round-1-2026-12-13)). Rust statics read from C++ as arrays must be `#[repr(C, align(16))]` (clang sums them with `movdqa`) |
| `RUST_LOCALIZE`, `RUST_PARTY_INVENTORY`, `RUST_AI_THINK`, `RUST_GAMETARGET`, `RUST_PHOENIX` (`_CHECK`) | the same flags | round 2 (2026-12-13, night): the text tables (Rust owns their data; `SUMMONER_LOCALIZE_DUMP=<file>` dumps them), the party inventory, the AI's think/goal functions, the world mouse, the Phoenix Rider. New glue uses the shared helpers (`include/engine/rust/rust_glue.h`, `src/rust/pathfinding/src/glue.rs`, rand accessor `include/modern/repro_rand.h`); `link-build --profile-units a,b` builds a source-coverage exe ([Rust port](rust-port.md#parallel-round-2-2026-12-13-night)) |
| `RUST_AI`, `RUST_AI_COMBAT`, `RUST_AI_MOVE`, `RUST_BOSS_AI`, `RUST_SERPENT`, `RUST_TIGER`, `RUST_SMALL_BOSSES`, `RUST_PLAYER`, `RUST_ITEMS`, `RUST_VECQUAT`, `RUST_CHARACTER_INSTANCE`, `RUST_OBJECTS`, `RUST_AI_GROUPS`, `RUST_CHARACTERS` (`_CHECK`) | the same flags | round 3 (2026-12-14, 15 agents): the AI, the bosses, player, items, vector/quaternion math, animation instances; Rust owns the object slots, the AI groups and the character pool `living_entity_pool`. Under `RUST_AI_COMBAT` and `RUST_CHARACTER_INSTANCE` the C++ also zeroes two never-initialised values of the original (notes), so their C++ differs from plain there ([Rust port](rust-port.md#parallel-round-3-2026-12-14)) |
| `RUST_AVOIDANCE`, `RUST_GOALS_DOORS`, `RUST_SPELLS`, `RUST_GAMEPLAY`, `RUST_PYRUL_MACHIVAL`, `RUST_LATE_BOSSES`, `RUST_TENTACLE`, `RUST_EVIL_JOSEPH`, `RUST_SKELETON`, `RUST_CUTSCENE` (`_CHECK`) | the same flags | round 4 (2026-12-15, 12 agents): obstacle avoidance, AI goals and doors, spell casting, gameplay and experience, the late bosses (Pyrul, Machival, Evil Urath, Luminar, Titus, Evil Joseph, the Tentacle Beast), skeleton loading, the cutscene player. Exports are named `rs_<module>_*`. Under `RUST_SKELETON` the C++ also defines four uninitialised reads of the original (notes), so its C++ differs from plain there ([Rust port](rust-port.md#parallel-round-4-2026-12-15)) |
| `RUST_CHARACTERINFO`, `RUST_VISIBILITY_STATES`, `RUST_CONVERSATION`, `RUST_FX`, `RUST_EFFECT_MEM`, `RUST_VFX`, `RUST_PARSE_STRINGS`, `RUST_CA_MESH`, `RUST_MAINMENU`, `RUST_REGISTRY` (`_CHECK`) | the same flags | round 5 (2026-12-15, the first round of the full rewrite, 15 agents): the character tables (Rust owns their mutable records), pathfinding visibility and the game states, conversations, effects, effect memory, the particle systems, the parser and strings, the character mesh renderer; and two pilots: the main menu (the first interface screen) and `modern/registry.cpp` (the first host unit, through the crate's first dependency, `windows-sys`). Under `RUST_CONVERSATION` the C++ also reads an unwritten `side.y` as 0.0 (notes), so its C++ differs from plain there ([Rust port](rust-port.md#parallel-round-5-2026-12-15)) |
| `RUST_LS_CORE`, `RUST_LS_COMMON`, `RUST_LS_LENELE`, `RUST_LS_WORLD`, `RUST_LS_IONA`, `RUST_LS_WOLONG`, `RUST_LS_TEMPLES`, `RUST_HARNESS`, `RUST_UI_SCREENS` (`_CHECK`) | the same flags | round 6 (2026-12-16, 15 agents): the level scripts (the machinery and all 38 level files), the test harness (`modern/agent.cpp`, `modern/repro.cpp`; `[Debug] RustHarness` picks the side), two interface screens. Also new: `SETTLE_UNINIT` (`--define`, no configuration: the settled reference build, which sets the original's never-written reads as the Rust builds do), `link-build --retire khosani_lab` (the first module whose C++ leaves the Rust exe), and three checks: `FileTrace`, `GrTrace`, `SoundTrace` ([Rust port](rust-port.md#parallel-round-6-2026-12-16); [tools](#round-6-added-2026-12-16)) |
| `RUST_GAME_MISC`, `RUST_ENGINE_MISC`, `RUST_VFILE`, `RUST_FILES`, `RUST_MEM_TIME`, `RUST_INPUT_OS`, `RUST_UI_GADGET`, `RUST_UI_WIDGETS` (`_CHECK`) | the same flags | round 7 (2026-12-16, 12 agents): the small game and engine units, the virtual file layer, files and line files, the timers and frame time, input and the OS, the widget layer. The stateful lanes' check mode runs the C++ first and the Rust replays its world calls. The allocators (`memory.cpp`, `norlsallocpool.cpp`) stay C++. `--retire` takes a list (`khosani_lab`, `phoenix`, `ghost_rider`); `tools/spike-build.mjs` (the cargo-built exe) is on `main` ([Rust port](rust-port.md#parallel-round-7-2026-12-16)) |
| `RUST_UI_WINDOW`, `RUST_UI_CORE`, `RUST_HUD`, `RUST_DIALOGUE`, `RUST_INVENTORY`, `RUST_SHOPS`, `RUST_STATUS`, `RUST_SKILL_SPELL` (`_CHECK`) | the same flags | round 8 (2026-12-17, 10 agents): the in-game interface screens (the VSDK window and pickup, the interface core, the HUD, conversations, inventory and item popup, shops, status, skills and spells). The screen trace is format 3 (each screen's state, the HUD and the interface core every frame; docs/tools.md). Owner, 2026-12-17: no module's C++ leaves the Rust build until the whole port is done (backup tag `cpp-reference-2026-12-17`) ([Rust port](rust-port.md#parallel-round-8-2026-12-17)) |
| `RUST_SAVELOAD`, `RUST_OPTIONS`, `RUST_AUTOMAP`, `RUST_SIDE_SCREENS`, `RUST_SOUND_LIB`, `RUST_DS_LAYER`, `RUST_SNDSTREAM`, `RUST_GAME_SOUND` (`_CHECK`) | the same flags | round 9 (2026-12-17/18, 12 agents): the menu and side screens (save and load, options, the automaps, journal, assess, tutorial, credits) and sound. DirectSound, ACM, mmio and the timer go through C++ shims (`modern/ds_shims.cpp`; owner: they move into Rust at the host round); `[Debug] DsTrace=1` logs every call; the check glue is safe across threads; the screen trace is format 4; repeatable runs give the save screen a fixed clock (`modern_repro_time`). The multiplayer screens are not ported (owner) ([Rust port](rust-port.md#parallel-round-9-2026-12-17-to-18)) |
| `RUST_RENDER_SCENE`, `RUST_SCENE_EFFECTS`, `RUST_LEVEL_LOAD`, `RUST_LIGHTS`, `RUST_GR3D`, `RUST_GR2D`, `RUST_VFX_LINES` (`_CHECK`) | the same flags | round 10 (2026-12-18, 10 agents): rendering above the back end (the scene, shadows, decals, snow and glows, level loading, lights, 3D and polygons, 2D and fonts, effect materials and lines). Captures of repeatable runs are byte-identical between the settled build and `--rust`; `[Debug] GlTrace=1` logs what reaches OpenGL (C++ shims, `modern/gl_shims.cpp`; they move into Rust at the host round); `GrTrace` alone does not show a wrong pixel ([Rust port](rust-port.md#parallel-round-10-2026-12-18)) |
| `RUST_GL_BACKEND`, `RUST_BITMAPS`, `RUST_LEVELRENDER`, `RUST_CHAR_HARM`, `RUST_CHAR_MOTION`, `RUST_CHAR_RECORDS` (`_CHECK`) | the same flags | round 11 (2026-12-19, 10 agents): the rest of rendering (the OpenGL back end, textures and picture files, the level's drawing) and the characters (`game/living_entity.cpp`, three modules in one file). `repro-run --pixtrace 60 --gltrace` compares the picture and the OpenGL calls in any scenario: use both. `--retire` takes 56 modules. What is still C++: `src/rust/notes/cpp-left.md` ([Rust port](rust-port.md#parallel-round-11-2026-12-19)) |
| `RUST_ALLOCATORS`, `RUST_FILE_OBJECTS`, `RUST_TABLES_GAME`, `RUST_TABLES_LEVELS`, `RUST_PATH_ASSETS`, `RUST_OBJECT_LIFE`, `RUST_MAIN_LOOP`, `RUST_CONSOLE_SAVES` (`_CHECK`); `RUST_DATA_PILOT` (`--define` with `--rust`) | the same flags | round 12 (2026-12-20/21, 12 agents): the rest of the game and engine except the script editor and the listbox: the allocators, file objects, table parsers, the path graph loader, spell cast and object lives, the main loop, the console and save files. Step 0's devices for frame objects, virtual tables, variadics and allocators (`[Debug] FillAlloc`, `AllocTrace`); `repro-run --tableimage` hashes the game's tables (`tools/table-image-diff.mjs`). `--retire` takes 64 modules. The script editor's windows never got input in v1.40; since round 17 (2026-12-25) every version passes it when `[Editor] Enabled=1` or the old `ScriptEditorKey` opened it, and in agent mode (`src/rust/notes/editor-trial.md`) ([Rust port](rust-port.md#parallel-round-12-2026-12-20-to-21)) |
| `RUST_LISTBOX`, `RUST_EDITOR_FILES`, `RUST_EDITOR_WINDOWS`, `RUST_EDITOR_WORLD` (`_CHECK`); `RUST_DATA_<GROUP>_AUTO`/`_HAND` (`--data LIST`); `RUST_INIT_<UNIT>` (`--define`) | the same flags | round 13 (2026-12-21/22, 16 agents in two stages): the script editor and the list box (four slots, ported in stage 2), the data guards of 177 units and the editor's two (since stage 2, 2026-12-21: every group on by default with `--rust`, `--rust-check`, `--retire`; `--data none` turns them off, `--data LIST` picks groups), the start-up device (each unit's C++ initialiser slot calls its Rust function). 108 live data objects stay C++, none the game's own (`src/rust/notes/data-move.md`). Tools: `data-to-rust.mjs`, `data-check.mjs`, `init-order.mjs`, `init-trace.mjs`, `startup-lists-diff.mjs`, `globals-image-diff.mjs` (second form), `editor-run.mjs` (docs/tools.md) ([Rust port](rust-port.md#parallel-round-13-2026-12-21-to-22); [plan](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/round13-plan.md)) |
| `RUST_HOST_DS`, `RUST_HOST_GL`, `RUST_HOST_DISPLAY`, `RUST_HOST_KEYS`, `RUST_HOST_MOVIES`, `RUST_HOST_VK_DEVICE`, `RUST_HOST_VK_DRAW`, `RUST_HOST_FEATURES`, `RUST_HOST_JPEG` (`_RETIRED` with `--retire host_<part>`); `RUST_DS_TRACE`, `RUST_GL_TRACE`, `RUST_TRACES_A`, `RUST_TRACES_B`, `RUST_TABLE_IMAGE` | the same flags (the two Vulkan parts only with `VULKAN_SDK`) | round 14 (2026-12-22/23, 19 agents in two stages): stage 1 the instruments in Rust (`[Debug] RustTraces=0\|1\|2`; 2 writes the C++ file and a `.rs` twin, which must be byte-identical), stage 2 the host: each part's C++ is renamed `cpp_*` and kept whole, `[Debug] RustHost=0\|1` (default 1) picks the side in one exe. New checks: `HostTrace`, `MovieTrace`, `MovieSilent`, `DsReadBack`, `repro-run --vkvalidate`, `tools/host-ffi-check.mjs`, `tools/gamma-ramp.ps1`. The Vulkan parts use `ash` (cargo feature `host_vulkan`); glslc cannot write a path over 260 characters, so keep build folders short. `--retire` takes 80 modules. What is still C++: `src/rust/notes/host-census-r14.md` ([Rust port](rust-port.md#parallel-round-14-2026-12-22-to-23); [plan](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/round14-plan.md)) |
| `RUST_MP_SHARED` (`_CHECK`); cargo features `retired_<module>` | the same flags; `--retire all` | round 15 (2026-12-23/24): **the first exe without the game's C++**: `link-build --retire all`, then `spike-build --from DIR --name N --no-cpp`. The Rust modules call each other directly in it (`src/rust/pathfinding/src/rewire/`); multiplayer, Direct3D and Glide are stubs (`mp_stub.rs`, `gr_stub.rs`), and all 64-bit builds start OpenGL for `Renderer=Direct3D` or `Glide`. Judge an exe with `tools/golden-diff.mjs` against the golden traces (outside the repository). `[Debug] MovieDecoder=rust` picks the Rust Bink decoder (default FFmpeg). Tools: `glue-rewire.mjs`, `align-check.mjs`. Plant a fault in the source, not in the exe: inlined bodies never run a patched copy ([Rust port](rust-port.md#parallel-round-15-2026-12-23-to-24); [plan](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/round15-plan.md)) |
