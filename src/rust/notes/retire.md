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

Both tested retired exes were linked (20:09, 20:16) before the first fault was planted (about 20:19); relinked
from the reverted tree at 20:56-21:10 they equal the tested copies apart from 4 bytes (the PE time stamps). After
the changes `node tools/check.mjs` (with the strict sweep): 5,618 matched, 0 lost, 0 errors, 0 warnings.

**Other scenarios that reach the two bosses** (outside the `phoenix`/`rider` names; one retired run each against the
settled build, Observed): `writer-ls-jadetemple-v2` (12,000 frames), `writer-ls-worldmap-ghost` (15,000) and
`writer-ls-liangshan` (22,200) on the retired ghost_rider exe, `writer-ls-worldmap-phoenix` (15,000) on the retired
phoenix exe: all four **identical** (md5 092b50ab, d9de5e03, 0a9b2c4d, df36ed48). The ghost_rider Rust ran in the first
two (10,623 and 44,113 calls), not in liangshan (0); the phoenix Rust in worldmap-phoenix (61,925 calls). Not run:
the many other scenarios on save 04 (they play the rider fight in the background; each is in round 6's 176).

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

## Round 7: `--retire` for several modules, and the bar for phoenix, ghost_rider, combat and camera (2026-12-16)

The retirement agent of round 7 (`round7-plan.md`, "Retirement"). **The normal builds are unchanged:** no module's
C++ leaves the normal `--rust` exe; that is the owner's decision, module by module, after this report.

**Summary (Observed unless marked):** `link-build --retire a,b` now takes several modules from a table (`RETIRE`:
khosani_lab, phoenix, ghost_rider). The retired exes of **phoenix** and **ghost_rider** contain 0 `cpp_*` copies of
their module (38 and 39 in `--rust`) and are **identical in every frame, twice, to the settled reference build** on
each module's own scenarios (phoenix 6 scenarios, 49,800 frames; ghost_rider 4, 18,000 frames); a planted fault was
caught in each. On the bar of phase 3, phoenix and ghost_rider miss only one class (a) function each (both reasons
below) plus the soak, the test saves and full dual calls; combat misses one reachable function (`update_special`) and
needs a different retirement shape (its C++ bodies carry the hooks); camera meets the class (a) item but keeps 14
functions in C++ and two of its forwarders are not plain tail calls.

### What changed in link-build (job 1)

- `--retire M1,M2` (a list; a module named twice counts once; an unknown name, a bare `--retire`, or `--retire`
  with `--rust-check` is refused). Each `RETIRE` row: the define `RUST_<M>_RETIRED`, the unit(s), glue and header
  (paths under `src/decomp`), and the aliases `[qualified name, Itanium-mangled symbol, rs_ export]`. The defines,
  the `/alternatename` options and the address-table rows of all listed modules are joined; the exe and folder get
  the suffix `-rust-retire-<m1>-<m2>` (one module: as before).
- After the link it prints per retired module the `.text` the unit(s) and the glue keep (from the map), e.g.
  `retired phoenix: .text kept game/unnamed_phoenix_0x497ac0.cpp 272, modern/rust_phoenix.cpp 1940 bytes; 38 aliases`.
- **The alias rows are generated, not written by hand.** Every forwarder of the normal `--rust` glue is one tail
  call: its body disassembles (`llvm-objdump -d -r`) to a lone `jmp` with one REL32 relocation to `rs_<name>`, the
  rest is padding. A scratch script (`gen-aliases.mjs`, not committed: the brief allows no new tool) pairs the two
  and demangles the name (`llvm-cxxfilt`). It reproduced round 6's seven khosani_lab rows exactly, and gave 38 rows for
  phoenix and 39 for ghost_rider: every forwarder of both glues is a lone tail call, so `/alternatename` is
  ABI-exact for all of them (bool, int, pointer and float arguments pass through untouched, as through the `jmp`).
  Other functions in the glue objects: the shims (`rs_cb_px_*` 62, `rs_cb_gr_*` 65) and the counters' report.
- **khosani_lab unchanged (Observed):** `--retire khosani_lab` built with the prep commit's script and with the new
  one (relink, the 4 edited units recompiled) wrote the same `.addr` byte for byte and the same `llvm-nm` listing
  (addresses included); round 6's `nmcheck.sh` on the new exe lists the same module symbols as round 6's
  `nm-retired.txt` (4 aliases, 0 `cpp_*`, 12 Rust exports, 36 shims; addresses differ, the tree has grown since).
  The normal `--rust` build before and after the change: same `.addr`, same `llvm-nm` listing.
- `--retire khosani_lab,phoenix,ghost_rider` (all three at once, Observed): unresolved 0, multiply defined 0; 0 `cpp_*`
  copies of any of the three; the same per-module `.text` as the single retirements; every materialised alias at its
  `rs_` export's address. Not run in the game (each module was tested in its own exe).
- Unit, glue and header changes, as round 6 did: phoenix's and ghost_rider's units wrap their ported functions in
  four `#ifndef RUST_<M>_RETIRED` runs each (the console-command objects between them stay: they take the public
  names' addresses, which the aliases supply); the glue compiles no forwarder, no check code and no `cpp_ai` under
  the define; the header declares no `cpp_*` and no `ai_state_*_cpp`. Strict sweep of the two units: 70 matched there,
  70 now, **0 lost**.

### The retired exes (job 3)

Exes of this branch, copied into both test folders as `Sum-retire7-ref.exe` (settled reference, `--define
SETTLE_UNINIT`), `Sum-retire7-px.exe` / `-px2.exe` (`--retire phoenix`), `Sum-retire7-gr.exe` / `-gr2.exe`
(`--retire ghost_rider`), `Sum-retire7-rust.exe` (normal `--rust`, control) and the two mutants, each with `.addr`.
Scenarios: copies of `tools/repro/*.txt` with `#ini Debug StateTraceScripts=1` and `ExperimentalLog=1` prepended.
Compared with `tools/trace-diff.mjs` (lengths checked) and by md5 of the trace without `# cost` lines.

| | `--rust` | retired |
|---|---|---|
| phoenix `cpp_*` copies / C++ forwarders / Rust exports / shims | 38 / 38 / 38 / 62 | **0** / 0 (23 names remain as aliases, each at its `rs_` export's address; 15 have no caller left outside the unit) / 38 / 62 |
| ghost_rider, the same | 39 / 39 / 39 / 65 | **0** / 0 (26 aliases at the `rs_` address) / 39 / 65 |
| `.text` of the unit / the glue | phoenix 9,968 / 2,548; ghost_rider 9,460 / 2,612 bytes | phoenix 272 / 1,940; ghost_rider 260 / 1,988 (the unit keeps the console-command objects' and the timers' static initialisers) |
| link | unresolved 0, multiply defined 0 | unresolved 0, multiply defined 0 |
| `.addr` rows of retired names | | the Rust export's address (e.g. `498a20 800 6e6b60` = `rs_phoenix_choose_attack`) |

| Scenario (frames) | retired run 1 vs settled | retired run 2 vs settled | md5 (settled = both runs) |
|---|---|---|---|
| combat-phoenix (6,000) | identical | identical | 5cae7fd3 |
| phoenix-stages (9,000) | identical | identical | b2ff3e0c |
| phoenix-console (14,400) | identical | identical | 0ba48493 |
| phoenix-dive (6,000) | identical | identical (and a third run) | 62c35cc9 |
| phoenix-porter-stages (9,600) | identical | identical | 4dfe4303 |
| phoenix-porter-console (4,800) | identical | identical | cd1392e3 |
| undead-rider (6,000) | identical | identical (and a third run) | de9656ae |
| camera-rider (3,600) | identical | identical (and a third) | 88e14295 |
| rider-stages (4,800) | identical | identical | 8e7ac1bf |
| rider-console (3,600) | identical | identical (and a third) | c4a6c095 |

**Planted faults** (built into `build/retire-mut-*` from a working-tree change, reverted with `git checkout` before
any other build):
- phoenix: `rs_phoenix_stage_transition_move` restores `max * 0.51` HP after the rebirth instead of `0.5`:
  **caught at frame 4,540** in phoenix-stages and in combat-phoenix (part: living characters).
- ghost_rider: `rs_ghost_seat_rider` puts the rider 0.001 higher on the saddle: **caught at frame 2** in
  undead-rider and in rider-stages (part: living characters).

**The Rust ran:** the retired exes' at-exit counters: **37 of 38** phoenix functions ran in Rust over the six
scenarios (not `phoenix_set_dive_point`, also not in `phoenix-dive`, which was written for it: its last 5 s report
lists it as not called), **38 of 39** ghost_rider functions over the four (not `ghost_script_hook`, an empty body).

**A false alarm, Observed and explained:** the first retired runs of phoenix-console and phoenix-dive (and one
rider-stages) ended with `repro-run: ... is not running (crashed?)` and `Sum.exe already running`, and one wrote an
access violation in `skeleton::character_unload` (from `rs_party_remove_all` <- `party_level_reset` <-
`rs_gameplay_state_game_leave` <- `exp_repro_tick`, a read at +0x44 of a pointer with garbage high bits). Cause: this
agent ran two sessions with the **same exe name** in the two slots at once, and agent.mjs / repro-run find and stop
the game by exe name (AGENTS.md's gotcha), so each run stopped the other. Rerun with distinct names (`-px2`, `-gr2`),
every scenario completed at full length and identical (table). The normal `--rust` exe on the same three phoenix
scenarios was identical too. Inferred: the access violation is the game's exit path being cut while another instance
stops it; the same errorlog has the same signature for `Sum-revert-a.exe`, another agent's exe, earlier in the round.

**Settle sites:** no new never-written read was found (every trace equal to the settled build's); none added.

### The bar, item by item (job 2)

| Item | phoenix | ghost_rider | combat | camera |
|---|---|---|---|---|
| Every function class (a), or (b) with a written reason it cannot run | 37 of 38 (a), Observed again on the retired exe. `phoenix_set_dive_point`: class (b) only, **no reason of the bar's kind**: it has a caller in the game (`phoenix_choose_attack`'s stage-1 dive after a reposition roll), and `phoenix-dive` did not reach it | 38 of 39 (a), Observed again on the retired exe. `ghost_script_hook`: class (b); an empty body (in Sum.exe folded into `empty_function`), so nothing can differ; its caller (the boss script hook after a mount action) did not come in any scenario | 55 of 58 (a) (coverage.md). `send_net`, `apply_net_exchange`: multiplayer only (callers in multiplayer code only: Observed by grep, `apply_net_exchange`'s one caller is `unnamed_level_complete_0x4b0960.cpp`, a network packet handler); **`update_special` (the backstab) has a caller in the game** (`update`, combat.cpp) and no scenario: it misses the bar | 41 of 41 (a) (coverage.md) |
| Check mode 0 differences over the full scenario set | Yes: round 6's 176 scenarios, 0 differences in every module (rust-port.md, round 6) | the same | the same | the same |
| Soak and test saves as the C++ build | Not run on the retired exe. The 48-level run was last run on `--rust` in round 5 (identical to plain); the 66 test saves have not been run as a set on a Rust exe (Unknown: no record found) | the same | the same | the same |
| Dual calls against Sum.exe for its float functions | Round 2 (reach.md): `phoenix_choose_attack` 310 calls same, but only **4** compared the choice itself; `phoenix_anim_remap_in` 10 same; `phoenix_reposition_update` 1 same. Stage 2/3 branches not compared | **None run** (the one non-matching function, `ghost_anim_remap_in`, differs by register order only) | **None run** for its 7 non-matching functions (`melee_damage`, `get_protection`, `combat_position_modifier`, `chain_check_window`, `blood_splot_place`, `ai_choose_special`, `combat_get_weapon_tag_position`; searched in the dual-call tables of rounds 2-5) | **None needed by the usual rule** (all 47 written functions byte-match) and none run |
| What stays C++, and why | 9: four console-command objects (thunk + constructor) and `init_phoenix_timers` (static initialisers) | 10: the same kind (four objects, the timers) | 11: three console commands (sprintf / console glue), their six initialisers, the `living_combat` constructor, the `operator*(float, vector3)` COMDAT with 16 callers in other units | 14: three console commands and their six initialisers, the constructor and destructor, two empty static destructors, `free_sequence` (deletes a C++ object) |

Inferred, about the dual-call item: the dual-call checker compares the **VC6** code of `src/decomp` (a hybrid DLL)
with Sum.exe; it never runs the Rust or the 64-bit C++. For a byte-matched function it can only say "same". What
compares the Rust with the original's behaviour is the chain Rust = 64-bit C++ (trace, check mode, difftest) and VC6
C++ = Sum.exe (byte match, or dual calls for the non-matching). For camera that chain is complete without dual calls;
for ghost_rider one register-order difference; for combat seven functions and for phoenix the stage-2/3 paths of
`phoenix_choose_attack` are open.

### What combat and camera would need for a retired exe (job 4, Inferred from their glue)

- **combat:** a different shape. Its C++ bodies keep the public names and divert through `RC_HOOK` at their first
  line (`combat_rust.h`); the glue's `rc_*` forwarders (58, every one a lone tail call to `rs_combat_*`, Observed with
  the generator) are called from those hooks. Retiring needs each of the 58 member bodies compiled out under
  `RUST_COMBAT_RETIRED` (interleaved with the 11 kept functions, so many `#ifndef` runs) and aliases from the
  members' own mangled names (`_ZN13living_combat...`) to `rs_combat_*`, checked to take the member's exact
  signature (`this` first, float returns in xmm0); `rc_divert` and the `rc_*` forwarders go. And the bar first needs
  a scenario for `update_special` (the backstab: a sneak attack from behind) and dual calls for the seven.
- **camera:** 39 of its forwarders are lone tail calls; two are not: `camera::compute_eye_pos` and
  `camera::get_target_offset` return a `vector3` by value, so the C++ caller passes a hidden result pointer that the
  `rs_` export does not take. They stay as C++ forwarders (or the Rust exports take the C++ signature). The unit
  renames the whole class to `cpp_camera` before its includes, so under a retire define it must still compile the
  14 kept functions (constructor, destructor, `free_sequence`, the console commands) as members of the real
  `camera`, or keep their `cpp_camera_*` entry points; the glue keeps those three forwarders and its shims. The
  `camera-modes` replay mismatch in coverage.md is the **pathfinding** module's (`pf_find_nearest_navigable_point`
  recorded during that scenario, after `exitto lenele1aa`), not the camera's; it blocks the camera only in that it is
  unexplained in the scenario the camera relies on most. Scenarios: camera-rider, camera-modes, and every other
  scenario (the camera runs in all).

### What the owner would be deciding

- **phoenix:** retire now with `phoenix_set_dive_point` tested by its difftest and mutant only (a stage-1 dive the
  game can reach), or wait for a scenario that reaches it; and whether round 2's 4 compared choices count as the
  dual-call item.
- **ghost_rider:** retire now (its one class (b) function is empty; no dual calls run, the one non-matching
  function differs by register order), or first run dual calls and the soak.
- **combat:** not ready: a backstab scenario, dual calls for seven functions, and the retirement work above first.
- **camera:** meets the class (a) item; needs the two by-value forwarders kept and the class-rename handled; the
  replay mismatch explained or accepted.
- For all four: the 48-level soak and the test saves on the retired exe, which the bar asks for and this round did not
  run.

### Times (Observed, from `date`)

| Step | Time |
|---|---|
| Start, fast-forward to 20682d9, briefs read | 19:45 |
| Baseline builds (old script `--retire khosani_lab`, `--rust`) | 19:49-19:58 |
| Alias generator; link-build table written | 19:55-20:00 |
| Unit, glue, header guards; five builds (khosani_lab, `--rust`, settled, phoenix, ghost_rider retired) | 20:01-20:16 |
| Strict sweep of the two units, 0 lost; first commit (9dbbcab) | 20:17-20:20 |
| Game sessions (two slots, queued behind other agents) | 20:17-20:45 |
| Mutant builds | 20:19-20:33 |
| Notes | 20:40 |
| Extra scenarios, ghost mutant, `--retire khosani_lab,phoenix,ghost_rider`, clean relinks | 20:37-20:55 |

## Round 11: 56 modules in one exe (2026-12-19)

**Summary (Observed).** One exe with the C++ bodies of **56 modules** compiled out links with unresolved 0 and multiply defined 0. `llvm-nm`
finds none of their `cpp_*` (2,694 symbols gone; the code of their units goes from 864,503 to 105,168 bytes). It plays **76 of 76
scenarios identically** to the settled build: 385,065 frames, with the level scripts' events, both exes of a scenario in one folder. Every
module's Rust ran in at least four of them (the exe's at-exit counters; table below). The strict sweep: 5,618 matched, 0 lost.
39 of the scenarios, the interface ones among them, were also compared by the screen trace (with the draw hash) and the drawing trace
(`GrTrace`): the same in all, up to the scenario's last frame. After it the game runs on until the quit command arrives, at a moment the wall
clock decides; 17 of the 39 differ only there, and so does the settled exe against itself
(`inventory-shop`, the control). Not compared: pixels. Not run: the soak, the test saves, a planted fault.

**What changed.** Round 7 replaced the glue's forwarders by linker aliases, one table per module. The ledger (cpp-left.md) shows that this
is not needed to get the C++ bodies out: in a `--rust` build nothing live refers to them, except 8 bodies of camera, sound_lib and vfile
(Observed, `tools/cpp-census.mjs`). So a new kind of row, `bodiesOnly`, compiles out only the reference bodies, and the glue keeps its
forwarders (one jump each). 53 modules have such a row; `khosani_lab`, `phoenix` and `ghost_rider` keep their aliases.

- **The blocks** (`#ifndef RUST_<M>_RETIRED` around the rename windows, 103 units) were written by a script and only add lines.
  Each unit was compiled alone before it was changed: the symbols it loses had to be functions the census calls reference, ported or
  dead, and no global data. Windows that close inside the function's head (`dialogue`, `ui_widgets`) end at the function's brace.
- **combat** needs one line in `combat_rust.h`: under the define every hook returns at once, so the compiler drops the body behind it.
  **gr3d** needs one block in its glue: a check-mode helper there called the reference body (the first link found it: 1 unresolved).
- **The normal builds do not change:** nothing but `--retire` sets the defines (owner, 2026-12-17: no module's C++ leaves a normal build).
- **A long list makes too long a file name.** `link-build` puts every module name into the exe's name; 56 names make about 570
  characters, over Windows' limit (Inferred, not tried).
  The exe above came from a scratch copy of the tool whose suffix is `-retire-<count>` above four names. Proposed for the tool itself
  (one line, outside this round's brief): `` (retireNames.length > 4 ? `-retire-${retireNames.length}` : ...) ``.

**What holds the others (Observed in the source unless marked):** (2026-12-23: superseded for parse_strings, vecquat, vfile, mem_time, engine_misc, input_os, pfgeom,
registry, localize, ui_gadget and ui_window, which `--retire` now takes: section "Round 15 stage 1" of retire_b below.)

*Corrected 2026-12-23:* stale for ls_iona, ls_lenele, ls_temples, ls_wolong, ls_world, vfx, sound_lib, ds_layer, sndstream and game_sound, which retire now
("Round 15 stage 1, retire_c" below); the other rows are the retire_a and retire_b lanes'.

| Module | What holds it |
|---|---|
| camera | live code calls three of its C++ bodies: the constructor, the destructor and `free_sequence` (round 7 says why) |
| sound_lib | `cpp_snd_load` is called by the glue and by the sound trace; the whole unit is one renamed block |
| vfile | `file_delete_small_files` calls three `cpp_file_*` bodies, the glue calls `File::get_attributes` (the `File` class stays C++) |
| ai | `reset`, `go_idle`, `path_find_new`: their windows close before the body's brace |
| boss_ai, ai_move, ui_window, ca_mesh, vfx | one function each without a plain window (`boss_turn_rate_override`, `mode_traveling_frame`, `pickup_thumb_height`, `gr_opengl_render_character_mesh`, `vfx_node_desc::relocate`) |
| ui_gadget | 13 members of `ui_gadget` renamed by class |
| ls_iona, ls_lenele, ls_wolong, ls_world, ls_temples | one rename for the whole file: the timers and their initialisers stand between the functions |
| vecquat, parse_strings, mem_time, engine_misc, game_misc, ds_layer, sndstream, input_os, game_sound, pfgeom | renamed by class, namespace or whole unit, with data or constructors that stay between the functions |
| localize, objects, characters | the Rust owns their data; the C++ left is its access |
| the six of round 11 | a porter's this round |

None of these is blocked for good (Inferred): all but the first three need blocks placed by hand.

| Module | Scenarios with its Rust running, all identical | Rust calls in all |
|---|---|---|
| ai_combat | 54 | 1,112,744 |
| ai_groups | 76 | 325,858 |
| ai_think | 76 | 3,978,037 |
| automap | 76 | 17,267,670 |
| avoidance | 76 | 29,037,381 |
| character_instance | 76 | 351,755,271 |
| characterinfo | 76 | 3,060,049 |
| combat | 76 | 1,037,895 |
| conversation | 76 | 26,809,992 |
| cutscene | 76 | 362,035 |
| dialogue | 76 | 178,146 |
| effect_mem | 76 | 14,239,225 |
| evil_joseph | 31 | 298,889 |
| files | 76 | 44,134,358 |
| fx | 76 | 14,848,476 |
| gameplay | 76 | 867,916 |
| gametarget | 76 | 1,528,391 |
| ghost_rider | 14 | 106,714 |
| goals_doors | 76 | 112,083,432 |
| gr2d | 76 | 326,343,630 |
| gr3d | 76 | 183,295,114 |
| hud | 76 | 7,462,094 |
| inventory | 76 | 421,115 |
| items | 76 | 2,122,627 |
| khosani_lab | 4 | 228,930 |
| late_bosses | 54 | 185,103 |
| level_load | 76 | 13,424,264 |
| lights | 76 | 4,219,237,998 |
| ls_common | 76 | 23,450,135 |
| ls_core | 76 | 43,833,276 |
| mainmenu | 76 | 165,431 |
| matrix | 76 | 171,585,218 |
| options | 76 | 76,033 |
| party_inventory | 76 | 623,514 |
| pathfinding | 76 | 44,151,043 |
| phoenix | 12 | 111,977 |
| player | 76 | 16,344,480 |
| pyrul_machival | 6 | 57,947 |
| render_scene | 76 | 357,138,906 |
| saveload | 76 | 81 |
| scene_effects | 76 | 74,481,638 |
| serpent | 4 | 173,230 |
| shops | 76 | 168,246 |
| side_screens | 76 | 1,990,573 |
| skeleton | 76 | 69,917,498 |
| skill_spell | 76 | 178,176 |
| small_bosses | 6 | 72,151 |
| spells | 76 | 518,549 |
| status | 76 | 94,227 |
| tentacle | 5 | 718,850 |
| tiger | 13 | 126,013 |
| ui_core | 76 | 59,515,548 |
| ui_screens | 76 | 15,067 |
| ui_widgets | 76 | 775,405 |
| vfx_lines | 76 | 482,584,097 |
| visibility_states | 76 | 66,489 |

## Round 15 stage 1, retire_c: twelve more modules (2026-12-23)

**Summary.** `--retire` also takes ls_iona, ls_lenele, ls_temples, ls_wolong, ls_world, vfx, bitmaps, gl_backend, ds_layer, sndstream,
sound_lib and game_sound (52 units). The exe with 92 modules retired (the 80 and these) links with unresolved 0 and multiply
defined 0 (with the harness's hooks left out as below), and the census finds no reference body in the 52 units: 1,664 → 1,080 in the whole exe, 107,859 → 69,021
instructions. Three scenarios play identically to the retire-80 exe. The strict sweep: 5,618 matched, 0 lost. All Observed.

**What held them (Observed).** The table of 2026-12-19 above is stale for these twelve: in the retire-80 exe nothing live refers to any of
their reference bodies except `cpp_snd_load` (called by the sound library's glue and by the sound trace's wrapper). The other holds were
only where the blocks have to stand:

| Module | Units | Blocks | What stays in the unit |
|---|---|---|---|
| ls_iona, ls_lenele, ls_temples, ls_wolong, ls_world | 38 | one a unit; two in `lenele2aa` (around object_life's block) and `lpalaceint`, three in `worldmap` (around its console commands) | nothing; `worldmap`: its start-up slot |
| vfx | 3 | one a unit | the start-up slot of `vfx_mesh` |
| bitmaps | 3 | `bmpman` 2, `targautils` 3, the JPEG writer 1 | the start-up slot of `bmpman` |
| gl_backend | 1 | 4, around the data and host_gl's `gr_opengl_set_pixel_format` | nothing |
| ds_layer, sndstream | 3 | one a unit | nothing |
| sound_lib | 2 | `snd` 3 (around object_life's and tables_game's blocks), `eax` 1 | the start-up slot of `snd` |
| game_sound | 2 | `gamesound` 3, the emitters 8 | tables_game's pointer table (`tables_game_gs_d`) |

- **Placing.** A scratch script found the runs of functions with nothing but comments and matched rename windows between them, so a block
  never swallows a `#define` or `#undef` that later code needs. Functions nothing calls (dead in the plain build too) are in the blocks as well.
- **`snd_load` in Rust.** `rs_sound_lib_snd_load` (`sound_lib.rs`, 0x5209c0) exists only under the cargo feature `retired_sound_lib`; the Rust's
  own calls go to it. `cpp_snd_load` keeps its name: in the retired build it is one call to the Rust in `modern/rust_sound_lib.cpp`, for the sound
  trace's hook. Its `File` is a 0x118-byte local built and destroyed by `rs_file_objects_File_ctor` / `_dtor`.
- **`game_sound_gs_d`**, the C++ table of pointers to `gamesound.cpp`'s file statics, is a Rust static under `retired_game_sound` when the data comes
  from Rust (`data_first_auto`, the default); with `--data none` it stays the C++'s.
- **Eight wrappers of the sound trace have no caller** (Observed: grep over `game/`, `vsdk/`, `modern/`, `experimental/` and the crate):
  `snd_set_volume_in_group`, `snd_set_group`, `snd_get_num_playing_channels`, `snd_restore_reverb`, `snd_mute_reverb`,
  `sound_emitter_create_segment`, `sound_emitter_set_pos_vel`, `sound_emitter_set_frequency`. Their bodies are not ported: the harness lane leaves the
  hooks out under `RUST_SOUND_LIB_RETIRED` and `RUST_GAME_SOUND_RETIRED`.

**`--rust` and `--rust-check` do not change (Observed).** Each of the 52 units preprocesses to the same text before and after, under the defines of
`--rust`, `--rust-check`, `--retire` 80, the plain build, the settled build and `--rust --data none`. The Rust and glue changes sit under the retire
features and defines, and `modern/rust_sound_lib.cpp` preprocesses the same too. `--rust` links with unresolved 0 and multiply defined 0 (not played; `--rust-check` not linked).

**Proof (Observed, 2026-12-23).** `--retire <80 + these 12>`, experimental, clang x64, commit ad0fcc2f plus an uncommitted edit of
`modern/sound_trace.cpp` that leaves the eight hooks out (the harness lane's own change replaces it; **until it is merged this link would have 8 unresolved
names**, Inferred: not linked that way):
- `tools/cpp-census.mjs --rest`: in the 52 units only four functions are left, the static initialisers of the start-up slots (`worldmap`, `bmpman`, `snd`,
  `vfx_mesh`, 5 instructions each), which are stage 2's start-up list. Live code calls no reference body of these modules.
- In the game, one run each of the retire-80 exe (built from 075254dd) and the retire-92 exe in one folder (not `--rust`: that is the game agent's acceptance):

| Scenario | Frames | State | Pictures | OpenGL and drawing calls | Sound |
|---|---|---|---|---|---|
| `writer-sound-masad-ds` | 4,800 | identical | 80 identical | identical | call log identical (212,402 calls); device log identical on the game thread (8,901 calls) and in the stream data |
| `ls_iona-levels` | 6,300 | identical, with 92 script events | 87 identical | identical | not logged |
| `game-tex-packed-load` | 1,450 | identical | 25 identical | identical | not logged |

- The device log holds the packfile name, the seek offset, the format and the hash of the data of the sounds loaded (132 `mmioOpen`), so it is
  the check of the Rust `snd_load`'s found path. Not reached: `snd_load`'s failures (a file that is not there; `load_failed` set).
- Not run: a planted fault, the module difftests (they compile the units without the retire defines), the test saves. The 91 scenarios asked of the game agent for
  `--retire` against `--rust` are in the round's `game/requests.md`.

## Round 15, retire_a: twelve more modules (2026-12-23)

**Summary (Observed).** `--retire` takes ai, ai_move, boss_ai, objects, game_misc, ca_mesh, levelrender, camera, char_harm, char_motion,
char_records and characters. With the 80 modules of round 14 and these 12 the rehearsal exe links with unresolved 0 and multiply defined 0;
`tools/cpp-census.mjs` finds no reference body in their 16 units (before: 477 functions, 34,443 instructions). The strict sweep: 5,618 matched,
0 lost. Three scenarios (characters-levels, writer-cutscenes-urathmyth, phoenix-stages) played on that exe are identical to the
settled build's golden traces in every instrument. The other scenarios are asked of the game agent.

**What was in the way** (the table of 2026-12-19 above is replaced by this for these modules):

| Module | What held it | What was done |
|---|---|---|
| ai | three windows (`reset`, `go_idle`, `path_find_new`) close before the body's brace | the blocks end after the brace |
| boss_ai | the same (`boss_turn_rate_override`), with a second `#undef` window behind the brace | the block takes both |
| ai_move, ca_mesh, levelrender | nothing but the blocks | blocks; levelrender's Direct3D and Glide draw lists (2 functions, 2,834 instructions) and their data stay outside them, for stage 2's stubs |
| game_misc | whole-unit renames, with the data between the renames and the functions | blocks around the functions. `mp_level_find_boss` and `mp_level_complete_check` stay (multiplayer only): the window that gives them the public names back stays outside the block |
| camera | the unit renames its class; `free_sequence` was live C++ | one block from the first helper to the `extern "C"` entry points; `rs_camera_free_sequence`. The constructor and the destructor are left out: `game_camera` is a Rust static with its start value and no other camera is made (the link proves it) |
| objects | `obj::~obj` was live; the glue built `item_obj_pool` and checked its layout in C++ | `rs_obj_dtor`; the pool is built by the slot `rs_startup_item_obj_pool`; the layout check is compiled out |
| char_harm, char_motion, char_records | three modules in one file (45 blocks); two windows close inside the function's head, with the class name's `#undef` behind the brace | blocks |
| characters | the pool's construction, the constructor and the destructor were live C++; the glue's audit reads the pool in C++ | `rs_characters_ctor`, `rs_characters_dtor`; the slot `rs_startup_living_entity_pool`; the audit and the run-time layout check are compiled out |

- **The rows are `bodiesOnly`**: no alias, no cargo feature. The Rust functions above are compiled into every Rust build and called only
  under the retire defines.
- **Constructors and destructors** follow object_life's device: the public C++ one stays in the glue (`Character`, `obj`) and calls the
  Rust body; the bases, the members and the virtual table are still the compiler's. They go with the virtual tables in stage 2.
- **Two new start-up slots**, for the startup lane's list: `rs_startup_living_entity_pool` (in living_entity.cpp's initialiser, before
  `rs_startup_living_entity`) and `rs_startup_item_obj_pool` (rust_objects.cpp's). Each stands where the C++ loop stood; `init-order.mjs`:
  the 87 initialisers of the 80-module and the 92-module exe run in the same order. The pool's exit destructor (`type = 0`) is no longer
  registered, as startup.md section 4 decided for all of them.
- **camera's shim `rs_cb_camera_seq_delete`** (`delete` of a sequence through its virtual destructor) is new in the glue of every Rust
  build; only `rs_camera_free_sequence` calls it. No scenario can reach it: nothing in the game makes a blend, state 1 (D3401).
- **The blocks were placed by a script** that pairs each rename window with the `#undef` window after it, follows the braces past it when the
  function is still open, and joins neighbours with only comments between them. Each unit was then compiled both ways and the symbols
  compared: only `cpp_*` functions and their function-local statics were lost, no other data, and no other object of the 80-module exe named one.

**Census of the 92-module exe (Observed):** reference bodies 1,187 functions, 73,416 instructions (from 1,664 and 107,859); live game
functions 94, 3,241 instructions (from 98 and 3,382). Left in the 16 units: seven initialisers (the slots), the two draw lists, the two
multiplayer functions.

**Proof (Observed, 2026-12-23, except where marked)**

| Check | Result |
|---|---|
| `VC6_STRICT=1 vc6-sweep --check` | 5,618 matched, 0 lost |
| `--rust` (on main c82237b8 merged) | unresolved 0, multiply defined 0 |
| `--retire` 80 + 12, before and after that merge | unresolved 0, multiply defined 0; the census lists the same functions |
| Difftests with the edited units and glue (13: the 12 modules and object_life) | 13: 0 differences (camera: 100,000 cases, seed 1). The camera one did not start at first, its exe was missing: the linker now writes 3.1 MB of warnings, over the 1 MB default buffer of `spawnSync` (Inferred); with a larger buffer in the tool it links and runs (Observed) |
| Golden: characters-levels (six level changes, 914 characters made), writer-cutscenes-urathmyth (22 sequences started and ended), phoenix-stages (a boss fight to its last stage) | identical: state, screen, pictures, OpenGL, drawing, files, sound, table image, globals image, start-up lists |

Not run by this lane: `--rust-check` (its sources are changed only under the retire defines, apart from new functions nothing calls there), a
planted fault, the Vulkan renderer. The scenario list is in the round folder (`game/requests.md`).

## Round 15 stage 1, retire_b: eleven more modules (2026-12-23)

parse_strings, vecquat, vfile, mem_time, engine_misc, input_os, pfgeom, registry, localize, ui_gadget, ui_window: `--retire` takes them. Each has a
`bodiesOnly` row (its own block at the end of the RETIRE table); no alias, no cargo feature. What the table of 2026-12-19 above says holds
them is out of date for these eleven.

**What held them (Observed: census of the `--retire` 80 exe, the source, the first link).**

| Module | Reference bodies in the retire-80 exe (functions / instructions) | What held it | Now |
|---|---|---|---|
| pfgeom | 24 / 1,988 | one rename window for the whole unit | one block |
| registry | the unit is in `modern/`, not counted by the census | static helpers without a `cpp_` name | one block; the handle table and the cached size (3 objects) stay C++ data |
| localize | 0 | nothing: its unit is empty in every `--rust` build | the row only |
| vecquat | 81 / 4,435 | classes renamed for the whole unit | one block per unit |
| mem_time | 36 / 844 | data and object_life's constructors between the windows | 8 blocks in 5 units |
| engine_misc | 62 / 5,998 | tokenizer `static`s without a window, editor_world's and object_life's windows between | 17 blocks in 10 units |
| input_os | 64 / 2,594 | window procedure and static helpers, the console command's object between | 5 blocks in 4 units |
| ui_gadget | 66 / 2,639 | members renamed by class, object_life's and editor_world's windows between | 9 blocks in 4 units |
| ui_window | 38 / 2,147 | the same | 5 blocks in 2 units |
| vfile | 129 / 5,180 | `file_delete_small_files` and `File::get_attributes` were C++ and called reference bodies | both ported (below); 6 blocks in 3 units |
| parse_strings | 103 / 8,753 | the same as ui_gadget | 9 blocks in 3 units |

- **Dead functions go too.** The blocks also take out the original's functions nothing calls (census answer "unreachable"): 145 of the 155 in these
  units, so that 23 of the 35 units compile to nothing at all. The link is the test that nothing names them.
  The first link named eight that other dead C++ still names, and ten stay: `String`'s constructors and destructor (6), `String::substr` and `left` (`gr_fit_string_String`,
  gr_font.cpp), `bezier::bezier()` (ca_mesh's unit and glue) and `ui_window::find_gadget_by_name` (`ui_find_gadget_by_name`, the UI manager). They stay
  until those callers go.
- **vfile's two.** `rs_vfile_File_get_attributes` (called by the script editor's save) and `rs_vfile_file_delete_small_files` (by the multiplayer
  chat only) are in vfile.rs; the glue defines the public names over them under `RUST_VFILE_RETIRED` only. Every other build keeps the C++ bodies. They have no
  counter, so the module's list of 113 functions and its reports do not change. In the retired build the glue's other 15 forwarders of not-ported
  members are gone (nothing calls them).
- **What the 35 units still define in the retired build (Observed, `llvm-nm`):** four start-up slots (console, movement, os, game_input: the startup
  lane's), the tokenizer's four `extern "C"` shims in console.cpp, the constant tables `mem_time_ft_d`, `mem_time_timer_d`, `mem_time_ts_d` (addresses of
  data the Rust owns, handed back to it), `file_objects_textbuffer_*` (2), `registry_fake`, `registry_reg_width`, `registry_reg_height`,
  `debug_return_zero` and `debug_noop_mp_frame` (multiplayer callers), and the dead functions above. The tables, the shims and the registry's data can go when the Rust names the data itself, which needs a cargo
  feature per module (the rewire lane's): not done here.

**The normal builds do not change (Observed).** The preprocessed text (`clang -E -P`) of the 36 changed files (35 units and vfile's glue), before and after, is byte for byte the same for
`--rust`, `--rust-check`, the plain and the settled configuration, but for the declarations of vfile's two new exports in `modern/rust_vfile.cpp` under
the two Rust ones. The strict sweep: 5,618 matched, 0 lost.
The `--rust` link (Observed, 19:06): unresolved 0, multiply defined 0.

**The link and the census (Observed, 18:10).** `--retire` <the 80 of round 14> + these 11 (91 modules): unresolved 0, multiply defined 0. `cpp-census`: the reference
bodies go from 1,664 to 1,061 functions (107,859 to 73,281 instructions), the difference being exactly the 603 of the table; none is left in these units,
and no live code calls a vfile body any more. The units' `.text` is 0 bytes but for console 261, String 460, bezier 281, window 89, three slots of 21 and the debug stubs 17.

**vfile's two functions (Observed).** `tools/rust-vfile-difftest.mjs` has two new rows, C++ body against Rust: `File_get_attributes` 180 cases (five attribute
patterns, a packfile entry, a missing file, no name), `file_delete_small_files` 3 (files of 0 to 4,000 bytes, a read-only one, a folder, a pattern without match): 0 differences in all
6,341 compared calls, and a mutant of each caught (46 differences; 1 difference).

**Four scenarios played by the lane (Observed, 18:12 to 18:25)** on the 91-module exe, every instrument on:
- `ls_core-save-load`, `keys-bindings-mouse` and `ai_combat-summons`: identical to the golden traces (`golden-diff`: state, screen, picture, `GlTrace`, `GrTrace`, sound, files, tables, globals, start-up lists).
- `writer-files-saveload-screens-v2` differed from golden from frame 120 of the save screen (the list of saves). Control: the golden's own settled exe and the retired exe one after the
  other in one folder: state, picture, `GlTrace`, `GrTrace` and captures byte-identical, the screen trace the same until one run's quit came earlier (after the last frame), the sound trace different only in
  the sound device's answers (voice numbers, `snd_is_playing`). Golden's settled exe differs from golden in that folder at the same frames too, so the cause is not the exe but the test folder (Inferred: its list of saves; golden was made in another one).
- The Rust of ten of the modules ran in all four (at-exit counters: ui_window 1 to 3 calls only, its bitmaps' load; the others 149 to 32 million). pfgeom's glue has no counters without check mode.

**Not proved here:** the other scenarios; the list below is asked of the game agent (`--retire` against `--rust` or golden, every instrument). `--retire` of these modules without the other 80 was
compiled (all units), not linked.
A scenario "runs the module" when its counters in the at-exit report are not zero.

| Module | Scenarios |
|---|---|
| pfgeom, and the hot paths of the others | `walk-masad`, `levels48`, `khosani-lab` |
| localize | `localize-levels`, `inventory-shop`, `screens-journal` |
| vecquat | `vecquat-worldmap`, `cutscene-console` |
| engine_misc | `writer-console-engine`, `stealth-skills` (perlin), `ai_combat-summons`, `camera-modes` |
| input_os | `input_os-sysinfo`, `gametarget-mouse`, `keys-bindings-mouse`, `writer-3d-slew-walls-v2` |
| mem_time | `writer-files-save-reload` (timers in a save), `undead-rider` |
| vfile | `writer-files-save-reload` with `FileTrace`, `save_check-saves`; `editor-actions-1` in the editor's folder (Ctrl+S and Save: `script_save_files` calls `File::get_attributes`) |
| parse_strings | `writer-statscreen` (`int_to_string_with_commas`), `characters-levels`, `evil_joseph-fight` |
| ui_gadget | `ui_gadget-loadgame`, `writer-states-loadgame`, `writer-ui-state8-widgets-v2` |
| ui_window | `writer-pickup-bag`, `ui_window-pickup-scroll`, `ui_window-state8-nav`, `writer-window-arrows-v2` |

No scenario reaches `file_delete_small_files` (multiplayer chat): difftest only.

## Round 15 stage 2, s2_world: 23 world modules without glue (2026-12-23)

Modules: level_load, scene_effects, game_misc, gametarget, visibility_states, ai, ai_think, ai_combat, ai_groups, ai_move, boss_ai, late_bosses,
tentacle, pyrul_machival, phoenix, tiger, serpent, small_bosses, ghost_rider, goals_doors, avoidance, pathfinding, pfgeom.

- **The whole glue file goes.** `#ifndef RUST_<M>_RETIRED` round everything in `modern/rust_<m>.cpp`; the module's two lines in
  `experimental/exp_module_hooks.h` ask for the define too. In the `--retire all` exe the 23 objects define no symbol (**Observed**, `llvm-nm`), and
  `cpp-census --rest --glue` lists no live function of them.
- **The callbacks** (317, and the two data objects `rs_ba_refs` and `rs_ai_think_spread_timer`) are Rust functions of the same symbol in
  `src/rust/pathfinding/src/rewire/<m>.rs`, so no declaration in a module changed. `rewire/world.rs` holds the two multiplayer tests (`MP_IS_HOST`,
  `MP_IS_CLIENT`).
- **The public C++ names** other units' C++ and the start-up tables still use are alias rows (898), and keep the `.addr` table's rows. They are files,
  `tools/retire-aliases/<module>.txt` (qualified name, C++ symbol, Rust export, between tabs); phoenix and ghost_rider keep their rows in
  `tools/link-build.mjs`. So many `-alternatename` arguments pass Windows' 32,767 characters: the link takes them from a response file. Four
  functions with a stack object or fewer arguments than their export are Rust under the C++ symbol: `level_load_s3d`, `alt_textures_parse_table`,
  `shadows_parse_table`, `shadows_draw_characters`. Four rows left the `.addr` table (0x4756e0, 0x4a03c0, 0x4a4ec0, 0x4a7160: their exports take
  other arguments than the original function); no scenario calls them.
- **Folding:** the 898 alias targets are at 898 different addresses in the exe (**Observed**), so the goal, state and move functions that are stored
  and compared as addresses cannot be taken for one another. Each export counts its calls in its own counter, which keeps the bodies different.
- **Checked by machine code** (**Observed**): the rewire files compiled alone, so that nothing is inlined, against the C++ glue objects. 216 of 317
  bodies are the same instruction for instruction, 7 differ only in where a string lies, 51 are level_load's `ll_call` wrappers, which outside the check
  build only pass the call on (same target), and 43 were read (zeroed instead of unwritten temporaries, another order of the same tests). Two
  planted faults (an offset, an argument) were both reported.
- The tentacle log's callback was variadic. Rust only ever calls it with the format `"%s"` and one text of at most 1,023 bytes, so it is a
  function of two pointers that writes the text.
- **Builds and play** (**Observed**): the `--rust` exe is byte for byte the exe of the round's base in every section. The `--retire all` exe links with
  unresolved 0 and multiply defined 0, `align-check` finds 0 misaligned operands, and 22 scenarios through these modules (the bosses, doors, the
  mouse, load game, level_load's console commands, shadows, AI groups, a save and a load) equal the golden traces. One of them, `phoenix-stages`,
  had one cell of one picture different at the first run, with the same OpenGL calls, and none at the second. A planted fault (the Tiger Rider's
  busy test reading 8 bytes too low, patched into a copy of the exe) differs from frame 5279 of `tiger-fight` on.

## Round 15 stage 2: `main_loop`, `startup`, `data` (2026-12-23 to 24)

Two new rows in `--retire`, and `main_loop` whole: no start-up slot (`startup`; needs `main_loop`, whose Rust `WinMain` runs the list), no glue and no C++ `WinMain` (`main_loop`),
the last data objects (`data`). `startup` and `data` need every data group. What was done and checked: [startup.md](startup.md) section 7, [main_loop.md](main_loop.md), [data-move.md](data-move.md);
what the cargo exe still takes: [spike.md](spike.md).
