# ls_iona: the Iona, Ikaemosu, catacombs and sewers level scripts (round 6, 2026-12-16)

**Summary (2026-12-16):** nine level-script units are in Rust as `src/rust/pathfinding/src/ls_iona.rs`, behind
`--rust` / `--rust-check` (`RUST_LS_IONA`). They are 1,163 C++ code lines and serve ten `level_script_table` records:
- `game/level_script_ionaext.cpp` (IonaExt), `_iona_ext2.cpp` (IonaExt02, Ionaext02_v2);
- `_ikaemosu.cpp` (IkaemosTopInt), `_ikaemosl2.cpp` (IkaemosBottomInt2), `_ikaemosext.cpp` (IkaemosExt),
  `_ikaemosext2.cpp` (IkaemosExt2), `_ikaemosbottomint.cpp` (IkaemosBottomInt);
- `_catacombs.cpp` (Catacombs), `_sewers.cpp` (sewer, sewerboss).

**What is ported:** 67 of the units' 74 address-tagged functions. The 7 left are three static-initialiser pairs (the
GameTimer constructors) and one empty atexit handler.

**Check mode:** 2 functions are compared, the pure readers `ls_catacombs_lobj_state` and `ls_sewerboss_golems_dead`.
The other 65 are trace-only.

**Pre-port check:** no behavioural error found, so there is no C++ fix commit.

**Results outside the game (Observed, 2026-12-16):**
- the trace test (C++ against Rust on logging mocks) found **0 differences** in 170,000 cases (seeds 1, 2, 3), about
  1.34 million logged world calls;
- the check wrapper found **0 differences** in 170,000 compared calls;
- **67 of 67** per-function mutants were caught, plus two hand-made literal mutants (2000 XP made 2001: 34
  differences in 20,000 cases; one more `$GateC3` door call: 159; `ls_sewer_init`'s stage 4 and stage 6 trigger
  layouts swapped: 66).

**Builds (Observed, 2026-12-16):**
- the strict sweep of the nine units: 66 match, 1 differ (0x4f9ec0, as before), **0 lost**;
- `--rust` and `--rust-check` (x64 experimental clang): `unresolved 0; multiply defined 0`, no warning in the module's
  files, `.addr` written;
- plain x64 and `--config fixed` (VC6): see "Builds, the last two" at the end.

**In the game:** the porter did not run it. The game agent ran the new scenario `ls_iona-levels` twice on plain.
- It repeated (6,300 frames identical, 92 script event lines).
- It reached 54 of the 67 ported functions on the coverage build.

The `--rust` run against plain is the lead's.

## Times (Observed, from `date`)

| Step | Clock |
|---|---|
| Start (brief, rules, plan read) | 06:44:23 |
| Pre-port check, steps 1-3 (asm of 0x4f9ec0; the undefined behaviour pass after the advisor's review) | to about 06:58 |
| Scenario `ls_iona-levels` queued | about 07:00 |
| First build of the Rust (the difftest's rustc and clang build, through the lock) | 07:05:07 to 07:05:30, no error |
| Difftest: 0 differences on 50,000 cases | about 07:08 |
| 67 of 67 mutants caught; commit 6aa440d | about 07:13 |
| Strict sweep (lock wait 143 s) | 07:14:33 to 07:17:00 |
| `--rust` (lock wait 240 s) | 07:17:00 to 07:28:56 |
| `--rust-check` (lock wait 865 s) | 07:28:56 to 07:50:31 |
| Trace test's stage mode (after the advisor's second review), rerun: 0 differences, 67 of 67 mutants, the stage-swap mutant | about 07:52 to 08:05 |
| plain x64, `--config fixed` | 07:50:31 to 08:09:38, both unresolved 0 |
| End | about 08:12 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-3 and 5)

**Open functions (Observed, 2026-12-16):** 66 of the 67 sweep entries of the nine units byte-match
(`vc6-matches.txt`). The one that differs, also the only one tagged `likely`, is **0x4f9ec0 `ls_ikaemostopint_init`**.
None is tagged `unsure`. The 7 functions not ported are not in the sweep (static initialisers and an empty atexit
handler).

**0x4f9ec0 read against the disassembly (`tools/asm.mjs fn 0x4f9ec0`, Observed):**
- the same calls with the same arguments in the same order: music, stage 5, the `ikaemos_main_door` test with its
  door, the `ikaemos_boss_killed` test with its NPC;
- then the three byte stores (1, 1, 0).

The binary keeps the constant 1 in EBX from before the first test, which is the comment's register-allocation
difference. **No behavioural difference, so no C++ fix.**

The 64-bit build compiles the `FIXED_BUILD` branch (K130, the K150 half of BossMusic): both music flags take
`get_flag("ikaemos_boss_killed") != 0`, one more `get_flag` call than the original. The Rust ports that branch, call
order included. No runtime `[Fixes]` key guards it (Observed in the code).

**Float order:** the units compute no float. The floats are constants passed to the game, and one `!=` of
`gr_get_fade_level()` with 1.0f. Nothing to widen.

**Undefined behaviour and unchecked values (Observed in the code), and what the Rust builds do:**
1. **`navpoint_get_position("$camera007" / "$camera008")`** (`lsf_iona_ext_flag_chick_cam` / `_wood_cam`): the result
   is ignored. When the navpoint is missing, `pos` and `orient` stay unwritten (script_internal.cpp 0x4dc600, Observed).
   They go to `camera::cut_to_view_stub` (0x479430), which is **empty** and reads neither. So the unwritten values are
   never read: not a never-written read, and nothing to settle. The Rust passes zeroed locals.

   The trace test's first run showed this as 209 differences. The mock had logged `pos`, which is stack garbage in the
   C++ and zero in the Rust. The mock now logs `pos` only when the navpoint mock wrote it.
2. **`&lobjs[lobj_find_by_name("Puzzle-Ball01" / "02")]`** (`ls_catacombs_init`): the index is not checked for -1.
   Both sides compute the same address: the C++ shim `ls_iona_cb_lobj_at` does the indexing. It is read only while
   that ball's effect exists (`sync_object_positions`, `ball*_used`). The Rust counts a -1 as event
   `E_LOBJ_NOT_FOUND`, which the report prints as "Catacombs ball object not found".
3. **`lobj_from_index(lobj_find_by_name(name))`** (`ls_catacombs_lobj_state`): -1 is not checked, on both sides
   alike. `two_stage_get` always writes `open` and `locked` (level_scripts.cpp 0x4d1110, Observed), so there is no
   uninitialised read.
4. **Pointers not tested for NULL**, kept as in the original:
   - `obj_from_handle(fx)->pos`;
   - `party_member_join("Rosalind")->equipment[5]->type`;
   - each tentacle's `character`;
   - `living_from_handle(p->handle)` in the party loop.

   A NULL would crash both builds alike. Each dereference is in a one-statement C++ shim or a raw store in the Rust.
5. **`ls_sewer_create_avoid_spline`** fills entries 0-3 of the 8-entry `avoid_spline_def` and leaves 4-7
   uninitialised. `avoid_spline_create` reads only `count` (4) entries (unnamed_avoidance_0x4a6710.cpp, Observed), so
   nothing reads them. The Rust zeroes them.
6. **The never-written bytes** `cheat_gold_5fbf19` (`lsf_catacombs_boss_dead`) and `game_debug_5fc014`
   (`ls_catacombs_frame`) are read as globals by both sides. They are .bss zero, so this is defined behaviour.
7. `ls_sewer_init` compares `level_prev_filename` with "lenele1d" and sets stage 0 either way. The Rust keeps the
   compare call.

**New never-written reads for `SETTLE_UNINIT`: none.**

**Step 4 (dual calls against the original): struck, for these reasons.**
- 66 of 67 functions byte-match the original.
- The 67th (0x4f9ec0) was read against the disassembly: the difference is register allocation only.
- In the 64-bit build its `FIXED_BUILD` branch differs from the original on purpose, so a dual call would report that
  fix.
- Every function writes the world (save flags, doors, triggers, cutscenes) or only reads it. The dual-call checker
  would have nothing to learn from either kind.

## How the units are registered and dispatched (Observed in the code)

- **The hooks.** The ten rows of `level_script_table` (`game/level_scripts.cpp`, ported this round by ls_core; the
  table names the hooks by their C names) call 25 hooks of these units:
  - init, frame, use and action, by record;
  - sewerboss's leave;
  - IonaExt02's leave is `ls_ionaext02_leave` of `level_script_lenele3d.cpp`. It is ls_lenele's and not ported here.
- **The cutscene ends.** Nine functions run as `script_play_cutscene` continuations. The Rust passes its own
  `rs_ls_iona_*` cutscene ends (the `void (*)()` ABI).
- **Hook pointers are only called, never compared** (khosani_lab.md, "How the unit is registered").
- **The rename windows** (under `RUST_LS_IONA` only; each `#ifdef` stands above the `// 0xADDR` comments, so the
  sweep still finds every function):
  - the 25 hooks are `#define`d to `cpp_<name>` after the includes;
  - `ls_catacombs_lobj_state` and `ls_sewerboss_golems_dead` are renamed only around their definitions, so their C++
    callers call the public name, which the glue compares in the check build;
  - `level_script_ionaext.cpp`: the lift's **function-local static `GameTimer`** (0x257eb00, `ls_ionaext_elevator_timer`)
    becomes a file-scope global of the same name, so the Rust uses the same object. Its only initialisation is
    `GameTimer()` either way, constructed at load rather than on the first call (`GameTimer` has no destructor). This
    is a layout change in that build only. It also lets `modern/repro.cpp` hash the timer, which scripts-check.md
    lists as unreachable (a change to the trace for the lead, not made here).
- **The glue** (`modern/rust_ls_iona.cpp`) defines the 25 hooks and the 2 readers:
  - `--rust`: each forwards to `rs_ls_iona_<name>`;
  - check build: `RG_TRACE_ONLY`, and the two readers compared through `RG_NESTED` / `rg_begin` / `rg_ck_i` /
    `rg_end`.

  There are 75 one-statement shims `ls_iona_cb_*` (rule 5b): every C++ call, every macro (`XSTR`,
  `level_script_name`, `level_prev_filename`, `level_entry_point`, `titus_combat_enabled`, `lobjs`) and every field
  of another unit's structure (the timers, `obj` / `lobj` positions, the tentacles, the party list, the characters'
  flags, `dialogue_action`'s `kind` and its 32-bit `name` pointer). The Rust reads plain C++ globals by name: the
  units' own, plus `game_flags`, `cur_level_index`, `level_music`, `level_script_event_active`, `rosalind_joined`,
  the two `tentacle_beast_*` values and the two never-written bytes.

**Save format:** the units save nothing of their own. Their globals are rebuilt by each init hook and are not in the
save. Every saved bit goes through `savegame::set_flag` (shim `ls_iona_cb_set_flag`) with the same level index, name
and value, in the same order, as the C++. So the save bytes are those of the C++ build (Inferred from the code; the
trace test compares the order and arguments of every `set_flag` call, Observed).

## The function ledger (74 address-tagged functions: 67 ported, 7 left in C++)

**Ported + check mode (2):** 0x4fe5b0 `ls_catacombs_lobj_state`, 0x4ee220 `ls_sewerboss_golems_dead`. Coverage class
(a) for both: `ls_iona-levels` reached them on the coverage build. Both also have (b) mutants, caught by the check
test.

**Ported, trace-only (65).** Coverage: (b) for all 65 (trace test, per-function mutant caught). Class (a) as well
where `ls_iona-levels` reached the function on plain (game agent, 2026-12-16); the reach on `--rust` is the lead's run.

| Unit | Functions (address) | Reached by ls_iona-levels |
|---|---|---|
| ionaext (11) | init 4f7220, frame 4f7270, flag_chick_cam 4f72c0, played_intro 4f7370, nar_iona_cs_end 4f73c0, flag_sweep 4f73d0, flag_wood_cam 4f7440, found_rosalind 4f74f0, rosl_intro_cs_end 4f75a0, fade_place_party_frame 4f75d0, action 4f7760 | 9; not rosl_intro_cs_end, action |
| iona_ext2 (5) | init 4f4570, frame 4f4650, luminar_intro_cs_end 4f4860, luminar_death_cs_end 4f4890, rosalind_remark 4f48d0 | 2; not the two ends, remark |
| ikaemosu (7) | init 4f9ec0, frame 4f9f50, main_door 4f9fa0, found_boss 4fa050, pking_intro_cs_end 4fa110, boss_killed 4fa140, use 4fa230 | 6; not pking_intro_cs_end |
| ikaemosl2 (5) | init 4eee60, frame 4eeef0, titus_intro_cs_end 4ef090, titus_death_cs_end 4ef0c0, jekhar_remark 4ef0e0 | 3; not titus_death_cs_end, jekhar_remark |
| ikaemosext, ikaemosext2, ikaemosbottomint (5) | 4f9e50, 4f9e70, 4ef120, 4ef140, 4fa400 | 5 |
| catacombs (14 besides lobj_state) | init 4fde80, ball1_used 4fdfc0, ball2_used 4fe030, boss_dead 4fe0a0, frame 4fe1c0, statues 4fe250, bones 4fe2c0, way 4fe330, maindoor_open 4fe380, iona_comment 4fe410, sync_object_positions 4fe460, carados_cutscene 4fe4c0, carados_intro_cs_end 4fe580, use 4fe5e0 | 12; not iona_comment, carados_intro_cs_end |
| sewers (18 besides golems_dead) | sewer_init 4ed7e0, sewerboss_init 4edc30, sewerboss_leave 4edd30, sewer_frame 4edd50, scene_a 4edd90, found_crate 4edde0, the six remarks 4ede50-4ee070, sewerboss_frame 4ee0e0, found_tb 4ee260, tb_intro_cs_end 4ee2d0, create_avoid_spline 4ee3c0, use 4ee4f0, action 4ee580 | 15; not tb_intro_cs_end, create_avoid_spline, action |

The 13 functions `ls_iona-levels` does not reach are targets of other scenarios, which are class (a) candidates once
the lead runs them plain against `--rust`:
- `tentacle-fight` (sewerboss: TB-Intro, so `tb_intro_cs_end` and `create_avoid_spline`);
- `lateboss-luminar` / `late_bosses-luminar-fight` (Luminar's intro end and remark);
- `lateboss-titus` (Jekhar's remark);
- the writer's `writer-ls-catacombs`, `-ikaemos`, `-ionaext`, `-ionaext-lift` (the lift: `action`,
  `fade_place_party_frame`), `-ionaext02`, `-sewer`, `-sewerboss`.

Until a run shows them, those 13 are class (b) only.

**Left in C++ (7):**
- 0x4f4550 / 0x4f4560, 0x4eee40 / 0x4eee50, 0x4ed7c0 / 0x4ed7d0: the static initialisers and `GameTimer` constructor
  calls of `ls_ionaext02_timer`, `ls_ikaemosbottomint2_timer` and `ls_sewerboss_music_timer`. They are constructors,
  run before anything else. The timers stay C++ objects, and the Rust reaches their methods through the shims.
- 0x4f7750 `atexit_nop_4f7750`: the compiler's empty atexit handler of the lift timer. It has no code.

## Traps found (Observed)

- **`dialogue_action::name` is `const char *__ptr32 __uptr`** in the 64-bit build (`PTR32`), a 4-byte pointer, so
  the struct is not 0x18 bytes there. The Rust does not mirror it: `ls_iona_cb_action_name` / `_kind` read it in
  C++. The trace test had to put the action names below 4 GB (`VirtualAlloc` at 0x30000000): the exe's own strings
  lie above 4 GB (image base 0x140000000), and a 32-bit pointer to them would be truncated.
- **The level_info fields and the Titus flag are macros** (`level_script_name` = `level_info.script_name`, a
  `char[32]`; `titus_combat_enabled` = `titus.combat_enabled`; `lobjs` = `level_s3d.meshes`). They are reached through
  shims, never as Rust externs.
- **`CF_COMBAT_READY` is 0x1**, not a high bit. The glue static_asserts it with `NUM_TENTACLES`, `GF_CUTSCENE`,
  `GF_CONVERSATION`, `sizeof(matrix)` (36) and `sizeof(GameTimer)` (4).
- **The C++ writes two long chains twice:** `ls_catacombs_use`'s ten-tomb test (once per tomb E / F) and
  `ls_sewer_init`'s five trigger groups (by stage). The Rust writes each once, as a table and a loop with the same call
  order. The trace test compares every call of the branches it reaches (branch reach was not measured; the stage branches
  needed the stage mode below). The 2000 XP branch needed a world mode of its own in the mocks (tombs E and
  F open, the other ten closed): before it, the 2001 XP mutant showed only 1 difference in 20,000 cases, after it 34.
- **Cargo test:** the game part is `#[cfg(not(test))] mod game`, as late_bosses does. `cargo test` checks only the
  counter layout. The real test is the difftest.

## Check results

| Run | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 155 passed (1 new: `ls_iona::tests::counter_layout`) |
| `node tools/rust-ls_iona-difftest.mjs --cases 50000 --seed 1` (before the tomb mode) | trace test **0 differences**, 390,762 world calls; check test 50,000 compared calls, **0 differences** |
| the same, `--cases 100000 --seed 3` (tomb mode) | trace test **0 differences**, 793,929 world calls, 0 unreached Rust functions; check test 100,000 compared calls, **0 differences** |
| the same with the stage mode (final mocks) | trace test **0 differences**, 794,310 world calls; check test **0 differences**; `--mutants` (seed 2): **67 of 67** |
| `--cases 20000 --seed 2 --mutants` | **67 of 67 mutants caught** (each function returns at once; caught in the trace or the check exe) |
| hand-made mutants (not committed) | `party_gain_xp(2000)` to 2001: 34 differences in 20,000 cases (1 before the tomb mode); an extra `$GateC3` door call in `sewer_init`'s stage-9 branch: 159; `sewer_triggers(1)` and `(2)` swapped (the stage 4 and 6 layouts): 66 |
| auto-generated stubs | 20, all data (the globals the mocks set up), **0 functions**: every function the units call is a logging mock |
| builds and sweep | below |

**The trace test** (`src/rust/pathfinding/src/ls_iona/tracetest.cpp`): every game function the units and the glue call
is a mock that logs its arguments (strings by content, floats with `%a`).
- **The answers:**
  - most depend only on the arguments and the case seed, with per-case biases: npc dead, near a navpoint, item counts,
    music indexes, level-object indexes and their open state;
  - some are state the calls change: the save flags (a map), the game stage, the four timers;
  - a seeded stream gives the rest: timer elapsed, fade level, effect handles, spline ids, and in half the cases the
    game stage (the real `game_stage_get`, 0x4d47b0, derives it from story flags, not from the last `game_stage_set`;
    without this the stage 4, 6 and 8 branches of `ls_sewer_init` were never reached, which the advisor found on
    review);
  - `script_play_cutscene` runs the continuation at once in half the calls (as with `No_cutscenes`), so the C++ side
    runs the C++ cutscene end and the Rust side the Rust one.
- **Per case:**
  - a random start state: every unit global, the four timers, `game_flags` with the cutscene and conversation bits,
    the never-written bytes, the script name among ten (case variants included), the previous level, the stage 0..17,
    eight fake characters, fake level objects and three fake party members;
  - then one of the 25 hooks or 9 cutscene ends, on the C++, the state put back, and the same on the Rust;
  - compared: the call logs, the result and the end state (unit globals, timers, flags map, stage, characters' flags
    and prop tags, effect positions, the shared globals).

It tests the port against the C++ on an invented world, not the game (Inferred: a world the mocks cannot produce is
not covered).

## What the lead must run

**Builds:** `--rust` and `--rust-check` (x64 experimental clang) from the main checkout after the merge. The rename
windows touch C++ under `RUST_LS_IONA` only, so plain and the VC6 builds are unchanged. The porter built them (see the end), and
the strict sweep of the nine units is below.

**Log:** `[Debug] ExperimentalLog=1`, lines `rust ls_iona:`:
- check build: the two readers' compared calls, expected **0 differences**;
- the hooks' C++ calls;
- `NOT CALLED` lists the functions a run did not reach;
- the event "Catacombs ball object not found" should be 0.

**Scenarios, plain against `--rust` with `StateTraceScripts=1`** (and against the settled reference build):
- `tools/repro/ls_iona-levels.txt`: repeatable on plain (game agent, 2026-12-16 07:10), 54 functions;
- `tentacle-fight`, `lateboss-luminar`, `late_bosses-luminar-fight`, `lateboss-titus`;
- the writer's `writer-ls-{catacombs,ikaemos,ikaemosext2,ionaext,ionaext-lift,ionaext02,sewer,sewerboss}`.

**Shared changes requested** (not made: not this porter's files):
- a `docs/tools.md` row for `tools/rust-ls_iona-difftest.mjs`;
- `modern/repro.cpp` may now hash `ls_ionaext_elevator_timer`, but only in `RUST_LS_IONA` builds. Doing it in every
  build needs the hoist outside the define, which this porter did not make. Inferred: it is better left until all
  four function-local timers are handled together.

## Open risks

- **Not run in the game by the porter.** Every claim about the game above is Inferred, except the game agent's plain
  runs of `ls_iona-levels`.
- **Mocks, not the game.** The 65 trace-only functions are compared on mocks. The frame trace with
  `StateTraceScripts=1` sees the units' globals, the save flags, the cutscene state and the use / action hook calls.
  Doors, music and remarks show only through the world.
- **The other half of the machinery.** ls_core / ls_common port the machinery these units call at the same time.
  Their shims call the C names, so the merge order does not matter (Inferred).

## For the merge

- The game agent also committed `tools/repro/ls_iona-levels.txt` on its own branch (`worktree-agent-a8ba6a61645ecc5e1`,
  per its `.result`), so both branches add that file. Inferred: they should be the same text; keep either.
- The round's reach survey (`scratchpad\round6\reach.md`, preliminary at 07:24, before `ls_iona-levels` was counted)
  lists `ls_catacombs_use`, `ls_catacombs_lobj_state` and `lsf_catacombs_flag_iona_comment` as never called by the
  scenarios it had. `ls_iona-levels` reaches the first two (game agent's `.result`). The writer's scenarios for these
  levels had no `.result` yet when this was written.

## Builds, the last two

Observed, 2026-12-16, through the build lock: plain x64 experimental clang 07:50:31 to 08:07:18 and `--config fixed`
(VC6) 08:07:18 to 08:09:38, both `unresolved 0; multiply defined 0`, no warning in the nine units.
