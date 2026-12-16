# retire: the first module whose C++ leaves the Rust exe (round 6 pilot, 2026-12-16)

Pilot `retire` of round 6 (`round6-plan.md`, "Retirement pilot"; phase 3 of
[the full port](../../../docs/future/rust-full-port.md#the-phases), item 1 of its "Revised plan"). Goal: show that one
module's C++ can leave the `--rust` exe while the module stays checked, now across two exes instead of by check mode.

**Summary (2026-12-16):** `link-build --retire khosani_lab` builds the `--rust` exe with none of the Khosani lab's 45 C++ functions, no forwarders and no check code (`llvm-nm`: 0 `cpp_*` of the module, against 45 in `--rust`; the unit's code went from 14,732 bytes to the timer's 12-byte initialiser). The retired exe is **identical in every frame** to the settled reference build on three lab scenarios (22,200 frames, twice, with `StateTraceScripts`), all 45 functions ran in Rust, and a one-constant fault in the Rust was caught at frame 2102. All Observed; the soak, the 48-level run and the test saves were not run on it.

## The module: khosani_lab, and why

`game/level_script_khosani_lab.cpp` (the Khosani laboratory's level script, round 1): 47 compiled functions, 45
ported, **45 of 45 class (a)** (coverage.md, round 1), two dedicated repeatable scenarios (`khosani-lab`,
`khosani-rooms`) that were identical on plain and `--rust` in rounds 1 to 5, and in check mode 0 differences
(Observed in coverage.md and scripts-check.md). The other two candidates were weaker (Inferred from their notes):
- **camera** (41 of 41 class (a)): 14 functions stay in C++, the largest glue of the three (629 lines, 39
  forwarders), callers in many units and in other Rust modules, and `camera-modes` has the unexplained
  `pf_find_nearest_navigable_point` replay mismatch after its level change (coverage.md).
- **cutscene** (19 of 19 class (a) by round 4's count): seven functions stay in C++ and call into the ported ones
  (`load_files`, the parser, the two console commands), and several of its effects are "not hashed" in the state
  trace (fog, visibility sets, `Snow_enabled`; cutscene.md), so a cross-exe trace sees less of it.

khosani_lab has one outside caller (the `level_script_table` row in `game/level_scripts.cpp`), its only C++ left is
the timer's static initialiser (two Sum.exe functions, one `_GLOBAL__sub_I_` in clang), and its effects (doors, XP,
flags, spawns, the puzzle grid, the script variables with `StateTraceScripts`) are all in the trace.

## What was built

1. **`link-build --retire khosani_lab`** (`tools/link-build.mjs`, a table `RETIRE` of one entry): implies `--rust`,
   refused with `--rust-check`; defines `RUST_KHOSANI_LAB_RETIRED`; own folder and exe name
   (`build/link-exp-clang-x64-rust-retire-khosani_lab`, `Sum-exp-clang-x64-rust-retire-khosani_lab.exe`). The normal
   builds are unchanged: no new define, folder or argument without the option. Observed 07:50 and 08:03: the normal
   `--rust` and the `--define SETTLE_UNINIT` builds rerun with the committed script printed no "defines changed",
   recompiled one unit (the lab unit, edited while the first builds ran), linked with unresolved 0 and multiply
   defined 0, and wrote the same `.addr` byte for byte as before the change.
2. **The unit** compiles none of its 45 functions under the retire define (one `#ifndef` around everything after the
   data). The data stays C++'s: the Rust, the glue's shims and the state trace (`modern/repro.cpp`) use it.
3. **The glue** (`modern/rust_khosani_lab.cpp`) compiles no forwarder and no check code under the retire define. The
   seven public names are instead linked straight to the Rust exports by lld's `/alternatename:<mangled>=rs_<name>`
   (passed as `-Wl,-Xlink=...`), so no C++ stands between the caller and the Rust. Kept: the 36 `rs_cb_kl_*` shims
   (the Rust's calls into the C++ game: doors, flags, NPCs, music, the timer object ...) and the counters' report
   (`rust_khosani_lab_frame`, `_level_loaded`, which `experimental/exp_hooks.cpp` calls).
4. **The header** (`engine/rust/khosani_lab_rust.h`) declares no `cpp_*` and no `kl_cpp_*` under the retire define.
5. **The address table**: a name that exists only as an `/alternatename` alias is not in lld's map, so the `.addr`
   row of `ls_khosanilab_use` (Sum.exe 0x4f95a0, which both scenarios call with `callstr`) would have gone, and each
   such command would time out. The retire branch gives the alias rows the Rust export's address (Observed:
   `4f95a0 150 67a2a0`, the address of `rs_ls_khosanilab_use`).
6. **The settled reference build** gained the module's two never-written reads (`flipper = -1` when `sscanf`
   converts nothing, `$badplace`'s position zeroed when the navpoint is missing): they were under
   `RUST_KHOSANI_LAB` only, so `SETTLE_UNINIT` did not settle them (now `#if defined(RUST_KHOSANI_LAB) ||
   defined(SETTLE_UNINIT)`; docs/tools.md lists them). Neither is reached by the scenarios (Inferred: every flipper
   name they use has a number, and the lab has `$badplace`), so they change no trace here.

## Proof that no C++ of the module is linked (Observed, 2026-12-16)

`llvm-nm` on the two exes of this branch (`nmcheck.sh` in the scratch folder): the text symbols whose name holds
`ls_khosanilab_`, `lsf_room1_killed`, `lsf_room8` or `kl_cpp_` (not `rs_`, not the other Khosani level `khosanilab2`):

| | `--rust` (control) | `--rust --retire khosani_lab` |
|---|---|---|
| `cpp_*` copies of the module | 45 | 0 |
| C++ forwarders of the public names | 7 | 0 (4 names remain as aliases, each at the address of its `rs_` export: `_Z18ls_khosanilab_initv` = `rs_ls_khosanilab_init` = 0x679b50, and so on; the three puzzle entries had only C++ callers, so no alias is materialised) |
| `kl_cpp_*` (check mode) | 0 (only in `--rust-check`) | 0 |
| `.text` of `game_level_script_khosani_lab.obj` in the map | 14,732 bytes | 12 bytes (`_GLOBAL__sub_I_level_script_khosani_lab.cpp`, the timer's constructor call) |
| `.text` of `modern_rust_khosani_lab.obj` | 2,500 bytes | 2,388 bytes (shims and report) |
| Rust exports `rs_ls_khosanilab_*` / shims `rs_cb_kl_*` | 12 / 36 | 12 / 36 |
| link | unresolved 0, multiply defined 0 | unresolved 0, multiply defined 0 |

Strict sweep of the unit after the change: `VC6_STRICT=1 node tools/vc6-sweep.mjs --only level_script_khosani_lab
--check src/decomp/vc6-matches.txt`: 44 matched there, 44 now, **0 lost** (the shipped configuration defines none of
the new names).

## Acceptance (Observed, 2026-12-16, 07:02 to 07:34)

Exes of this branch (commit 8fd18e6), copied into the test folders as `Sum-retire-ref.exe` (settled reference,
`--config experimental --compiler clang --arch x64 --define SETTLE_UNINIT`), `Sum-retire-rust.exe` (normal `--rust`),
`Sum-retire-ret.exe` (`--retire khosani_lab`) and `Sum-retire-mut.exe` (retired, planted fault), each with its
`.addr`. Scenarios: `tools/repro/khosani-lab.txt` (13,800 frames, `08-giant-salamanka.sav`), `khosani-rooms.txt`
(4,200 frames, `pt-11-khosani-lab-arrival.sav`) and `khosani-hook` = khosani-rooms with its 46 `callstr 4f95a0` (the
use hook directly) changed to `callstr 4d5e20` (`level_script_use`, through the table row, so through the
`/alternatename` alias); each with `#ini Debug StateTraceScripts=1` and `ExperimentalLog=1` prepended (copies in the
scratch folder, not committed). Compared with `tools/trace-diff.mjs` and, apart from the `# cost` lines, by md5 of
the whole trace.

| Comparison | khosani-rooms | khosani-hook | khosani-lab |
|---|---|---|---|
| `--rust` against the reference (the baseline, before retirement counts) | identical, 4,200 frames, 73 event lines | identical, 4,200, 81 | identical, 13,800, 37 |
| retired run 1 against the reference | identical | identical | identical |
| retired run 2 against the reference | identical | identical | identical |
| retired run 1 against run 2 | identical | identical | identical |
| retired against `--rust` | identical | identical | identical |
| traces without `# cost` lines (md5): reference = retired 1 = retired 2 | 7d6edaad | 6d0d45e6 | 38e43a32 |
| **planted fault** (retired, Rust `room4_check_done` grants 1001 XP instead of 1000) against the reference | **caught at frame 2102**: combat records and story flags; events `dark_ring_xp 2015>3140` / `>3141`; dump: four characters' XP 10900 / 10901 | **caught at frame 2102**, the same | not run (the lab scenario does not reach room 4) |

The fault was planted in `src/rust/pathfinding/src/khosani_lab.rs` in the working tree only, built into a scratch
folder (`--out build/retire-mutant`), and reverted with `git checkout`; the retired exe was then relinked from the
reverted library and is byte for byte the tested one apart from 4 bytes (the PE time stamp).

**The Rust ran:** the at-exit counters of the retired exe (`rust khosani_lab: at exit`) list 4 functions not called
in khosani-rooms (the four `salamanka_*_cs_end`) and 17 in khosani-lab (the beam geometry and the room 1-7 handlers),
none in both: **45 of 45** ported functions ran in Rust across the two scenarios, as in round 1.

**Not done:** the soak, the 48-level run and the test saves on the retired exe (phase 3's bar asks for them before
a real retirement); the module's own difftest was not rerun (it compiles the unit without the retire define, so it is
unaffected, Inferred). The second game folder (`rebuilt-test2`) could not be used: a game exe not started by this
agent (`Sum-revert-b.exe`) held its `agent\repro-statetrace.txt`, so repro-run failed there with EBUSY on every try;
the session script now skips a folder whose trace file is held, and all runs above are from `rebuilt-test`. Each of
those failed tries (about 15, 07:02 to 07:04) had already backed up and rewritten the ini and copied its save to
`savetest\repro.sav` before the EBUSY; repro-run's `finally` put the ini back each time (no `StateTraceScripts` or
`ExperimentalLog` key of this agent is left in either ini, Observed 07:40), but the other run's `repro.sav` was
overwritten while it ran. *Corrected 2026-12-16:* a first version of this paragraph dated a `before-repro` file by its
modification time (06:25); `copyFileSync` keeps the source's time, so that date says nothing about who made it.

## What retirement needed, and what it would take for every module (Inferred unless marked)

For khosani_lab (Observed): one `#ifndef` in the unit, one `#if` branch in the glue, two lines in the header, a
seven-row alias table and the address-table fix in link-build, two settle guards widened. No caller changed: the
`level_script_table` row in `game/level_scripts.cpp` still names `ls_khosanilab_init` and so on, and the linker
resolves those names to the Rust. `experimental/exp_hooks.cpp` and `modern/repro.cpp` unchanged.

For each other module the same steps, with these differences:
1. **The unit.** Easy when the ported functions sit together after the data (as here); a unit whose functions left
   in C++ (constructors, destructors, EH-frame functions, header inlines: camera 14, combat 11, ghost_rider 10,
   cutscene 7, matrix 18) are interleaved with the ported ones needs one `#ifndef` per run of ported functions.
2. **The forwarders.** `/alternatename` needs each public name's Itanium-mangled symbol and an ABI-identical Rust
   export. That holds for free functions and non-virtual member functions (`this` is the first argument in the
   Win64 ABI; cutscene's and camera's forwarders all have that shape), not for a forwarder that converts arguments,
   returns a class by value, or counts or checks something itself; those stay as C++ (or the Rust export takes the
   C++ signature). The table was written by hand here; for fifty modules it should be generated: `llvm-nm` of the
   normal `--rust` glue object lists the forwarders' mangled names, and each forwarder is a lone tail call
   (`jmp rs_...`), which `llvm-objdump` of the same object pairs with its export.
3. **The shims stay** (the Rust's calls into C++ code that is still C++) until their callees are Rust too, and so do
   the report functions `exp_hooks.cpp` calls. Of the glue's 378 lines here, the forwarders and check code were most
   of the logic, but most of the bytes left are shims (2,388 of 2,500 bytes of `.text`).
4. **Modules where Rust owns the data** (objects, ai_groups, characters, characterinfo, localize: their glue says "Rust
   owns") have glue that is the C++ side's access to that data; it cannot be retired until its C++ users are gone.
5. **The address table** must know every alias (done generically by the `RETIRE` table), or agent commands with a
   Sum.exe address of a retired function time out.
6. **The check.** Each module needs scenarios that make all its functions class (a) on the retired exe and a
   trace-visible planted fault. Modules whose effects the state trace does not see (cutscene's fog and visibility
   sets, rendering, sound, the interface) need the round-6 checks (screen, `gr_*`, sound, save bytes) before they can
   retire. Class (b)-only functions (matrix 25, goals_doors 18, late_bosses 21 ...) keep only their difftest, which
   still works because the C++ stays in `src/decomp`.
7. **One build flag per module does not scale** to a fifty-module retirement; the later rounds should turn `RETIRE`
   into the list of retired modules of the Rust player build (each with the owner's yes), so `--rust` itself drops
   them, and keep `--rust-check` as the build that still links every C++ copy.

## Times (Observed, from `date`)

| Step | Time |
|---|---|
| Start, briefs read | 06:44 |
| Module chosen, advisor consulted | 06:47 |
| Settle guards, reference and `--rust` builds started | 06:48 |
| Retire option, unit, glue, header written; retired build started | 06:50 |
| Reference and `--rust` linked (unresolved 0, multiply defined 0 each) | 06:50 / 06:51 |
| Strict sweep of the unit: 0 lost | 06:51 |
| Retired exe linked; `llvm-nm` check | 06:53 |
| Mutant built, source reverted, retired relinked | 06:58 / 06:59 |
| Waiting for the game lock (0 slots until about 07:02) and for `rebuilt-test2` | 06:51-07:05 |
| Reference, `--rust`, retired x2 and mutant sessions | 07:02-07:34 |
| Notes | 07:35 |
| Normal builds rerun with the committed script (the build lock queue took most of it) | 07:37-08:03 |
