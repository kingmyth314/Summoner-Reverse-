# small_bosses: round 3 notes (2026-12-14)

Module `small_bosses` (define `RUST_SMALL_BOSSES`): three small boss units, one Rust module.

| Unit | Sum.exe | Boss | Functions ported |
|---|---|---|---|
| `src/decomp/game/unnamed_murod_0x4c5140.cpp` | 0x4c5140-0x4c5c1b | the Murod (species 0xb7) | 13 |
| `src/decomp/game/unnamed_murod_oni_0x4c5c20.cpp` | 0x4c5c20-0x4c6470 | the Murod Oni (0xb8) | 18 |
| `src/decomp/game/unnamed_giant_salamanka_0x4c8030.cpp` | 0x4c8030-0x4c8d03 | the Giant Salamanka (0xac) | 20 |

Files: `src/rust/pathfinding/src/small_bosses.rs` (the Rust), `src/decomp/modern/rust_small_bosses.cpp` (the glue),
`src/decomp/include/engine/rust/small_bosses_rust.h` (layout asserts, declarations), the rename windows in the three
units, the difftest (`tools/rust-small_bosses-difftest.mjs`, `src/rust/pathfinding/src/small_bosses/difftest.cpp`,
`difftest_root.rs`), one scenario (`tools/repro/small_bosses-gsal-console.txt`).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read; base c1d8f89 already an ancestor; Sum.exe copied) | 16:39 |
| End of the pre-port check | 16:45 |
| First build of the Rust (cargo, the game library) | 16:54 |
| `--rust` links (unresolved 0; multiply defined 0) | 16:59 |
| Difftest 0 differences, mutants run | 17:04-17:07 |
| `--rust-check`, plain x64, `--config fixed` linked | 17:28 (queued behind the lock from 17:08) |
| Strict sweep of the three units | 17:50 (19 min waiting for the lock) |
| End (notes, commit) | 17:52 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

**Step 1, the open functions (Observed).** All 51 compiled functions of the three units are in
`src/decomp/vc6-matches.txt` as `match` (12 Murod, 14 Murod Oni, 19 Giant Salamanka entries). No `unsure` tag. The
`likely` tags are only on functions with no source text of their own:
- the three GameTimer constructors `init_murod_timers` 0x4c5150, `init_murod_oni_timers` 0x4c5c30,
  `init_giant_salamanka_timers` 0x4c8040 (compiler-generated; not ported);
- the folded bodies: `murod_unload`, `murod_oni_unload`, `murod_oni_check_stage`, `murod_oni_fire_attack`,
  `giant_salamanka_ai_idle` (all `empty_function` 0x4f13e0: `ret`, Observed with `tools/asm.mjs fn 0x4f13e0`) and
  `murod_oni_cast_special` (`ls_test_use` 0x4f29c0: `xor al, al; ret`, Observed). Same as the C++.

**Step 2, read against the disassembly.** With every function a byte match there is nothing to compare against the
original that the sweep does not already prove. What the port depends on instead is the 64-bit build's code, read in
the clang x64 objects of the three units (compiled with the build's flags, `llvm-objdump`; Observed):
- `murod_ai_leap`: the tint `(t - 73) * (1.0f / 12.0f)` is evaluated in double with the constant folded in **double**
  (0x3fb5555555555555, not the float 1/12); the clamp compares the double against -2^-150 and 1 + 2^-29 (clang's exact
  form of the rounded-float compare). The alpha `255 - (int)((t - 85) * 25.5)`: clang compiled the clamp as
  `a = 255 - x; if (a >= 255) a = 255; result = x < 256 ? a : 0`, so for cvttsd2si's 0x80000000 (a NaN `t`) the byte is
  0xff, where plain C semantics with wrapping would give 0. The Rust copies clang's form (`maths::leap_alpha`).
- `murod_try_self_heal`: `hp / last_health < 0.8f` is `divsd` + `ucomisd` (the quotient unrounded); `murod_filter_target`:
  `threat[2] / threat[3] > 0.25f` likewise. `giant_salamanka_check_stage`'s `hp / (float)max` is a `divss` (stored in
  a float local first).
- `giant_salamanka_ai_select_action`: the score `5 - (t0 * 3 + t1)` in double, rounded at the store; `dist =
  (float)sqrt(dz*dz + dx*dx)` (packed `mulpd`/`addpd`, `sqrtsd`); the cone test `(dz*dir.z + dx*dir.x) / dist > cos` in
  double against the widened float; `dist < range_max`, `dist > range_min` in float. `cum[i] /= sum` is a `divss`.
- `murod_oni_offense_point_reaches`: `vector3::dot` is inline: `(x*dx + y*dy) + z*dz` in double, rounded at the return.
- `murod_start_leap`: `floor((double)frand() * (double)count)` (the double `floor` of the unrounded product).
- The timer helpers (`murod_set_attack_timer`, `murod_oni_set_attack_timer`): `(double)frand() * (double)(max - min)`,
  truncated.
- **`giant_salamanka_set_flinch` (D6901's hang):** the source's `if (m->action == NULL) continue;` never advances the
  list (the original hangs on such a move). clang treats that side-effect-free endless loop as undefined (C++ forward
  progress) and removes the test: the 64-bit build reads `action[5]` through the NULL pointer instead (Observed:
  `movzbl 0x5(%r13)` with no test). So the 64-bit build crashes where the original hangs. The Rust does the same read
  (`read_volatile` at address 5). Not reached with the game's tables (Inferred: reach.md shows three loads that
  returned).
- The `== true` / `== false` tests of the state bools compile as `cmpb $1` / `cmpb $0`; the Rust compares the u8 the
  same way. `giant_salamanka_stage_attack_enabled` returns the raw byte (the Rust returns `byte != 0`; the bytes are 0
  or 1).

**C++ fixes:** none needed (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do (Observed in the code, Inferred for the
effect):**
- `murod_start_leap`: `Character *members[5]` has no bound (a sixth living party record writes past it). The Rust's
  array has eight entries; the event `EV_MUROD_MEMBERS` counts a store from the sixth. The party has at most four
  members (Inferred).
- `murod_ai_select_action`, `murod_oni_ai_select_action`: `boss_target list[5]` against `boss_target_list_build`,
  which writes one entry per AI-group member (up to six), as in the phoenix module: the Rust lists have six entries.
- `murod_oni_collect_area_hits`: `area_hits[5]` against a group of up to six: a sixth hit writes at `murod_oni` +
  0x310, past the object. The Rust writes the same address (raw pointer) and counts `EV_ONI_AREA_HITS`.
- `giant_salamanka_ai_select_action`: the living-list loop stores before its `count >= 5` test, so five live threat
  records and a party-type entity not among them write `cand[5]` and `cum[5]`, past both stack arrays. The C++'s
  result then depends on the stack layout; the Rust's arrays have six entries and `EV_GSAL_CANDIDATES` counts the
  event. The threat table holds the boss's attackers (the party and its summons), so five records plus a sixth party
  entity is possible but rare (Inferred; a game-bug candidate, not checked in the game, not in `game-bugs.md`).
- `gsal.moves[stage - 1]`, `gsal.stage_move_id[stage - 1]`: the stage is not bounded (a forced stage outside 1-3 sets
  0, which `cmd_gs_stage` cannot store). The Rust uses the same address and counts `EV_GSAL_STAGE`.
- `giant_salamanka_set_flinch`: the stage digit gives -1..8, not bounded: the same address, `EV_GSAL_FLINCH` counted.
  The C++'s `sprintf` of an error into a local buffer that nothing reads is not done in the Rust (its only effect
  would be a crash on a bad `anim_file` or a message longer than 128 bytes).
- Reads through NULL alike in both languages: `murod_filter_target` reads the handle before its NULL test;
  `giant_salamanka_ai_select_action` reads `living_from_handle(threat.handle)->flags` without a test; murod's
  `target->has_status` after a pick that found no character; `murod_oni_collect_area_hits` with no current move.
- The move pointer passed as `play_move`'s int (Murod: `(int)m`): the 64-bit build truncates it to its low 32 bits;
  the Rust passes the same truncated value.
- No other loop that cannot end: the living and party lists are circular in the game, the rest are bounded.

**Step 4 (dual calls against the original in the game): struck.** Every function byte-matches Sum.exe (the sweep), so a
dual call compares two copies of the same machine code; the `likely` ones are folded bodies (`ret`, `xor al, al`),
read above, and three constructors that are not ported. Nothing in this module is open in the sense of step 4.

**Step 5:** this section.

## The function ledger (51 functions; 3 constructors and 2 console objects left in C++)

Check mode (31): both sides run in `--rust-check`, the C++ result kept. The snapshot always holds the three units'
state (the Murod's 13 globals, `murod_oni`, its five move pointers and `murod_oni_248c000`, `gsal`,
`giant_salamanka_bitmap`); per function also the character, the out-parameters, the boss_target, the rand state.
- Murod (5): `murod_unload`, `murod_boss_load` (+ owner), `murod_check_stage`, `murod_set_attack_timer` (rand),
  `murod_filter_target` (`*t`).
- Murod Oni (12): `murod_oni_init_move_tables`, `murod_oni_init_timers`, `murod_oni_update_offense_points`,
  `murod_oni_set_attack_timer` (rand), `murod_oni_evaluate_target` (`*t`), `murod_oni_offense_point_reaches`,
  `murod_oni_get_attack_kind`, `murod_oni_move_is_kick`, `murod_oni_unload`, `murod_oni_check_stage`,
  `murod_oni_fire_attack`, `murod_oni_cast_special`.
- Giant Salamanka (14): `character_set_locomotion_anims` (+ character), `giant_salamanka_place_boss1` / `2` / `3`
  (+ character; `matrix::set_from_angles` is the matrix module's, nested under its own guard),
  `giant_salamanka_set_flinch`, `giant_salamanka_check_stage` (+ owner; the call that goes idle, HP <= 0 in a cutscene
  and not hidden, runs the C++ alone), `giant_salamanka_ai_idle`, `giant_salamanka_ai_select_action` (rand: frand and
  rand; the bone transforms write only locals), `giant_salamanka_get_missile_bone` (`*orient`, `*pos`),
  `giant_salamanka_move_has_spell`, `giant_salamanka_move_pushes`, `giant_salamanka_move_knocks_down`,
  `giant_salamanka_target_in_reach`, `giant_salamanka_stage_attack_enabled`.

*Correction (2026-12-14, before the first commit of these notes):* the first commit's message and the glue's header
said 30 compared / 21 trace-only; the table `fn_checked` always had 31 / 20 (counted again).

Ported, trace-only (20): the C++ alone in `--rust-check`; their tests are the difftest and the `--rust` build's state
trace against the plain build's:
- AI modes, moves, goals (set_mode, go_idle, enter_combat, play_move, add_cast_at_target, set_6ac):
  `murod_start_leap`, `murod_ai_leap`, `murod_end_move`, `murod_try_self_heal`, `murod_cast_spell`, `murod_ai_idle`,
  `murod_ai_frame`, `murod_oni_ai_idle`, `murod_oni_ai_frame`, `giant_salamanka_ai_frame` (also combat.update,
  claim_attack_slot, alert_guards_of_target);
- target lists built through other modules (`boss_target_list_build`: ai_score_target, the filters) and the above:
  `murod_ai_select_action`, `murod_oni_ai_select_action`;
- the boss tables (`boss_ai_parse_table` reads a file): `murod_oni_boss_load`, `giant_salamanka_boss_load`;
- combat: `murod_oni_collect_area_hits` (the defence roll writes both combat records), `murod_oni_apply_area_hits`
  (damage); effects: `giant_salamanka_fire_attack` (a missile); `giant_salamanka_free_bitmap` (bm_release);
- the console: `cmd_gs_stage` (the argument parser), `cmd_gsal_combat` (a print).

Left in C++: `init_murod_timers`, `init_murod_oni_timers`, `init_giant_salamanka_timers` (the compiler's constructors of
the timers) with their static-initialiser thunks, and the `ccmd_gs_stage` / `ccmd_gsal_combat` console objects
(constructors). No function with destructor locals, EH frames, virtual methods or variadic arguments.

**Nested calls:** the compared functions call no other round-1-3 module except `matrix::set_from_angles` (round 1,
writes the character's orientation, inside the snapshot) and `character_instance::get_bone_world_transform` (round 3;
writes its out-parameters: locals or the snapshot's ranges). The other way round, boss_ai's dispatchers (module
`boss_ai`, round 3) call this module's C names; `murod_filter_target` and `murod_oni_evaluate_target` run inside
`boss_target_list_build`, which the trace-only select functions call: nothing of this module runs twice there.

## Coverage (the exit rule; reach.md read at 16:42)

| Class | Functions |
|---|---|
| (a) reached by an existing scenario (khosani-lab; the lead's plain vs `--rust` run pending) | 18 of the Giant Salamanka: all but the two console commands |
| (a) reached only by the survey runs of saves 17, 18 and pt-28 (no-input `sv-*` runs, not `tools/repro/` scripts) | `murod_boss_load`, `murod_unload`, `murod_oni_boss_load`, `murod_oni_init_move_tables`, `murod_oni_init_timers`, `murod_oni_unload` |
| (a) pending: written, not run | `small_bosses-gsal-console.txt`: `cmd_gs_stage`, `cmd_gsal_combat` (and the forced-stage branch of `giant_salamanka_check_stage`); the game agent's `small_bosses-murod.txt` (save 18) for the Murod and Murod Oni AI |
| (b) the difftest, a mutant of the function caught | **all 51** (61 mutants: one per function, 3 width mutants, 7 more for the select functions and the stage check). For the 27 Murod / Murod Oni functions no scenario reaches yet, this is the only test |
| (c) unverified | none |

Limits: the difftest's mocks answer from hashes, not from game logic: it proves the two languages agree on the same
answers, not that the answers are the game's. Width mutants of the Giant Salamanka's score, distance and cone test are
not in the difftest (they only decide a pick, so a rounding difference almost never shows); `cargo test` holds their
f64 forms (each test fails if its expression were evaluated in f32). The Murod's filter quotient `> 0.25f` has no
width at all (a power of two: the f32 quotient rounds to 0.25 only when the f64 one equals it), so its width mutant
cannot be caught and is not in the list.

## Check results (Observed, 2026-12-14, in this worktree)

| Check | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 61 passed (4 new: the timer product, the leap tint and alpha, the quotients, the Giant Salamanka's score / distance / cone / dot; each width test fails if its expression were evaluated in f32) |
| `node tools/rust-small_bosses-difftest.mjs --cases 100000` | 0 differences (all 51 functions, about 1,950 cases each) |
| `node tools/rust-small_bosses-difftest.mjs --mutate all` | 61 of 61 caught (the first run had 62 with the filter width mutant, the only one not caught; removed, see above) |
| `link-build --config experimental --compiler clang --arch x64 --rust` | unresolved 0; multiply defined 0 (16:59, 2 min 11 s with the lock) |
| the same with `--rust-check` | unresolved 0; multiply defined 0 |
| the same plain (no Rust) | unresolved 0; multiply defined 0 |
| `--config fixed` (VC6) | unresolved 0; multiply defined 0 |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --only "unnamed_[gm][iu][ar][no][td]" --check src/decomp/vc6-matches.txt` (the three units; the lock's shell splits a `|` in the regex) | 45 match, 0 differ; 45 matched before, 45 now, 0 lost |

Two harness traps found on the way (the test's, not the port's): `args a = a0` called `matrix`'s out-of-line copy
constructor, a stub in the test (fixed with memcpy); and five live threat records plus a party entity made the C++
overflow its `cand[5]` (the test now keeps at most four live records), as did stage 4 in the select function (reads
past `gsal`; the test keeps the stage in 1-3 there).

## Code lines

- C++ ported: about 1,040 code lines of the three units (330 + 264 + 449 non-blank, non-comment lines before the
  windows; the bodies of the 51 functions are most of it).
- Rust: 1,563 code lines (`small_bosses.rs`, with the layout mirrors, the 64 shim declarations and the tests).
- Glue 460 (`rust_small_bosses.cpp`) and header 181; difftest 930 + 167 (driver).

## Shared changes wanted (not made: not this module's files)

- `docs/tools.md`: an entry for `tools/rust-small_bosses-difftest.mjs`.
- `src/rust/notes/coverage.md`: the classes above.

## What the lead must run in the game

1. With the branches merged: the three x64 builds (plain, `--rust`, `--rust-check`).
2. `khosani-lab` (existing) plain against `--rust`: the 18 Giant Salamanka functions, 7 of them trace-only (the frame,
   the load, the missile).
3. `small_bosses-gsal-console` (new, save 08) plain twice (repeatable?) and against `--rust` / `--rust-check`.
4. The game agent's `small_bosses-murod.txt` (save 18) plain against `--rust`: the only in-game test of the Murod and
   Murod Oni AI (18 trace-only functions).
5. The same on `--rust-check` with `[Debug] ExperimentalLog=1`: no `rust small_bosses: ... differs` line; the last
   `rust small_bosses: 5 s:` block (`(c)` / `(t)`), the NOT CALLED lines, and the five event counters at the end of
   the total line (expected 0).
