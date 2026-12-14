# phoenix: round 2 notes (2026-12-13)

Module `phoenix`: the unit `src/decomp/game/unnamed_phoenix_0x497ac0.cpp` (Sum.exe 0x497ac0-0x499e41), the Phoenix
Rider boss: its AI (stages and the rebirth, the attack choice per stage, the reposition and dive, the special
strikes), its animation sets, the mount handling and four console commands. 1,024 code lines; 36 compiled functions
plus two folded ones (`phoenix_script_hook`, `phoenix_dismount`); tags: 1 `unsure`, 4 `likely` (the brief's "2 / 4"
counts the word "unsure" in the file header too).

Files: `src/rust/pathfinding/src/phoenix.rs` (the Rust), `src/decomp/modern/rust_phoenix.cpp` (the glue),
`src/decomp/include/engine/rust/phoenix_rust.h` (layout asserts, declarations), the rename windows in the unit, the
difftest (`tools/rust-phoenix-difftest.mjs`, `src/rust/pathfinding/src/phoenix/difftest.cpp`, `difftest_root.rs`),
two scenarios (`tools/repro/phoenix-stages.txt`, `tools/repro/phoenix-console.txt`).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read, base fast-forwarded to baa4bf8) | 22:00 |
| End of the pre-port check | 22:08 |
| First build of the Rust (cargo, the game library) | 22:16 |
| `--rust` links (unresolved 0; first commit) | 22:19 |
| Difftest: 0 differences, 38 of 38 mutants caught | 22:31 |
| End (builds, checks, notes, commit) | 22:41 |

Builds with the other agents building at once (Observed): x64 plain (full) 2 min 59 s, `--rust` 2 min 35 s,
`--rust-check` 2 min 38 s (full recompiles: the define set changed), `--config fixed` (VC6) 58 s, the strict sweep
1 min 30 s; the difftest builds and runs 300,000 cases in about 20 s, all 46 mutants in 1 min 35 s.

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

**Open functions (Observed, 2026-12-13).** Of the unit's 36 compiled functions in `vc6-matches.txt`, 33 match and
three differ, the three tagged ones: `phoenix_reposition_update` 0x497da0 (likely), `phoenix_choose_attack` 0x498a20
(unsure), `phoenix_anim_remap_in` 0x499ad0 (likely). The two folded `likely` ones: `phoenix_script_hook` (empty, folded
into `empty_function` 0x4f13e0: `ret`) and `phoenix_dismount` (folded into `boss_dismount` 0x49c610).

**Read against the disassembly (`node tools/asm.mjs fn`, Observed):**
- 0x497da0 `phoenix_reposition_update`: the downed-member scan (AI mode (8, 0x2d)), the midpoint `(a + b) * 0.5`, the
  side direction `(-(a.z - mid.z), 0, a.x - mid.x)`, normalize, `mid + dir * 4.5` (0x581b20), the two path tries, the
  second to `-dest` (all three components negated, 0x497f5b-0x497f8a); the centre in the frame slots 0x28-0x30 is
  `mid`, the first downed member's position, or the owner's; lo / hi 3 / 6 (dive), 15 / 20 (stage 1), 5 / 8; the loop
  `edi = 7; ... mov eax, edi; dec edi; test eax, eax; jne` runs 8 times; the mount's set_mode (11, -1) or the own
  (2, -1), the 5,000 ms wander timer, else timer_c4 500 and false. Same as the C++.
- 0x498a20 `phoenix_choose_attack`: every branch as the C++: the busy call whose result is dropped, the stage-1 path
  (the pick only when c0 elapsed or the target is not in the list; the d4 roll with `attackers >= 2` tested before the
  0.05 compare), the stage-2 path (the roll stored as a float; far pick when no attacker or r < 0.3; the cc branch;
  the ranged repeat `r < 0.3 / (ranged_count * 0.25 + 1)`; `ranged_count = 0` on the not-far path, 0x498eb3), the
  stage-3 path (the re-pick tests only `c0_elapsed`, 0x498f77, not `cur == -1`; no `ranged_count = 0`; the
  ground-effect override of the roll; the two frand draws whose results are dropped, 0x498f7f and 0x4991c5).
- 0x499ad0 `phoenix_anim_remap_in`: slot to 0x2452434 + 4i and weight to 0x245243c + 4i in the three matching branches
  only; the loop rereads `set->count`; the difference is the register rotation the tag names (D20800). Same as the C++.
- `boss_dismount` 0x49c610: the mount's flags (&= ~0x20), link -1, AI target -1, mount_flags 0; the rider's link -1,
  mount_flags 0, flags |= 1. Same as the C++ `phoenix_dismount`.
- Worth a line (Observed), not a fix: the original keeps `frand() * range + lo` unrounded on the x87 stack through the
  three multiplies (0x49808f-0x4980ae); the 64-bit build rounds it to f32 first (operator*='s float argument,
  `cvtsd2ss` before `mulss`/`mulps`), and the Rust follows the 64-bit build.

**C++ fixes:** none needed (no D number taken).

**Undefined behaviour of the original, and what the Rust builds do (Observed in the code, Inferred for the effect):**
- `phoenix_reposition_update`'s `Character *down[4]` has no bound: a fifth downed party member would write past it.
  The Rust's array has eight entries and stops storing at eight (the count goes on, as in the C++); the party has at
  most four members (Inferred), so both sides agree in the game.
- `phoenix_choose_attack`'s `boss_target list[5]` against `boss_target_list_build`, which can write one entry per
  AI-group member (six), as in the ghost_rider module: the Rust list has six entries.
- `phoenix_rider_set_flinch`: the stage index is `atoi` of one character minus 1 (-1..8), not bounded; `p += 9` reads
  past a short $Action. Kept unbounded in the Rust (raw pointer offset into `phoenix`); the game's table has stages 1-3
  (Inferred). The C++'s dead `sprintf` of a message into a local buffer is not done in the Rust (no effect but a
  crash on a bad `anim_file` pointer).
- `phoenix_anim_remap_in` / `_out`: the index runs to `set->count` / `phoenix_anim_remap_count`, not bounded by the two
  slots; `loco_anims[remap_slot[i]]` is not bounded. Kept in the Rust (raw pointers); the blend set has two entries.
- `phoenix_pick_weighted_move`: an entry with no character that is not skipped (the skip needs far_only, no FAR flag
  and not the current target) is read through NULL; a skipped entry chosen by the roll too; `total` 0 gives 0/0
  scores (NaN: no pick). The lists always have characters (comment of the C++, Inferred from boss_target_list_build);
  both languages read through the pointer alike.
- `phoenix_get_attack_range` with `phoenix_cur_attack` NULL and a NULL move pointer matches and reads through NULL;
  `phoenix_cast_special` reads through a NULL `phoenix_cur_attack`. Both alike in both languages; the load sets the
  fifteen pointers, and the boss hooks call these only during an attack.
- `phoenix_check_stage`: `hp / (float)max` with a max of 0 gives inf or NaN; NaN fails both `< 0.3` and `< 0.66` in
  both (the clang `ucomiss` / `setbe` and Rust's `<` agree on unordered).
- `phoenix_stage_transition_move` passes the move pointer as `play_move`'s int: the 64-bit build truncates it to its
  low 32 bits (a clang warning since before this port); the Rust passes the same truncated value.
- `phoenix_seat_rider`'s `float t` is read by nothing before `get_set_time(&t, false)` writes it; the Rust starts it at 0.
  `phoenix_boss_load`'s `old1` / `old2` are written by `character_equip_item`; the Rust starts them NULL.
- No loop that cannot end: the living, party and effect lists are circular in the game; the rest are bounded.

**Step 4 (dual calls against the original in the game): a request to the game agent / lead, not done by this agent**
(no game runs allowed). The dual-call checker (`[Hybrid] Dual=`, docs/tools.md) copies `.data`/`.bss`, the caller's
stack and the CRT rand state, so it fits the open functions whose state is static data and the stack:
- `0x498a20 i` `phoenix_choose_attack` (the unsure one; writes `phoenix` 0x2452420-0x24529f7 and the owner's AI mode
  through set_mode; reads the boss_target list it builds on its own stack; draws rand). The best candidate. Listed
  alone (its callee `phoenix_pick_weighted_move` 0x499250 is byte-matched and may be checked in a separate run).
- `0x499ad0 v` `phoenix_anim_remap_in` (writes `phoenix` and reads the caller's blend set on the stack).
- `0x497da0 b` `phoenix_reposition_update`: **not** listable: `ai_path_find_new` allocates path nodes from the
  pool (heap-like state the checker does not copy back reliably: "functions that ... allocate ... must not be listed").
  Struck for that reason; its test is the difftest and the scenario comparison.
- Save: `testsaves/09-phoenix-rider.sav` (the fight; choose_attack runs about 3,300 times in combat-phoenix's 6,000
  frames, remap_in about 1,900, by reach.md).

## The function ledger (36 compiled + 2 folded functions, plus 9 static-initialiser entries)

Check mode (15): both sides run in `--rust-check`, the C++ result kept: `phoenix_find_rider`,
`phoenix_set_dive_point`, `phoenix_timer_c4_set_random` (rand), `phoenix_rider_set_flinch`, `phoenix_unload`,
`phoenix_timer_c0_set_random` (rand), `phoenix_pick_weighted_move` (rand, the list's scores), `phoenix_threat_find`,
`phoenix_get_attack_range` (`*out`), `phoenix_select_ranged_move`, `phoenix_anim_remap_in`, `phoenix_anim_remap_out`
(the blend set), `phoenix_script_hook`, `phoenix_dismount` (rider and mount), `phoenix_evaluate_target` (`*t`). The
snapshot always holds `phoenix`, the fifteen move pointers, `phoenix_mount`, `phoenix_loaded`.

Ported, trace-only (23): the C++ alone in `--rust-check`; their tests are the difftest and the `--rust` build's state
trace against the plain build's:
- they change AI modes (`ai_state::set_mode` releases the handle-slot pool's slot, writes the mount's AI, the combat
  target, can call `go_mount_idle`): `phoenix_choose_attack`, `phoenix_ai_frame`, `phoenix_wander_update`,
  `phoenix_end_move_3a`, `phoenix_end_move_3b`, `phoenix_ai_idle` (enter_combat); `phoenix_choose_attack` also
  builds its list through `boss_target_list_build` (`ai_score_target`, the ai_think module's) and the offense points'
  bone transforms;
- they find paths: `phoenix_reposition_update` (the path-node pool, the AI's path);
- moves, spells, effects, damage, sounds, items: `phoenix_stage_transition_move` (play_move), `phoenix_check_stage`
  (through it and the anim sets), `phoenix_cast_special`, `phoenix_special_strike`, `phoenix_seat_rider` (sound),
  `phoenix_boss_load` (equips the Phoenix Bow, parses the table);
- animation sets and the mount (`boss_ensure_mount` can create a mount, `boss_release_mount`, the instance's anim
  lists): `phoenix_set_stage1_anims`, `phoenix_setup_anims_wrapper`, `phoenix_setup_anims`, `phoenix_set_foot_anims`,
  `phoenix_set_ride_anims`, `phoenix_set_solo` (rider_unlink_mount);
- the console commands `cmd_phoenix_stage` (consumes the console's argument parser), `cmd_phoenix_unlink`,
  `cmd_phoenix_solo`, `cmd_phoenix_combat` (prints).

Left in C++ (9 entries): the four console_command objects' thunks and constructors (0x497ac0 / 0x497ad0, 0x497b20 /
0x497b30, 0x497c20 / 0x497c30, 0x497c70 / 0x497c80) and `init_phoenix_timers` (0x497cc0 / 0x497cd0, the
compiler-generated constructor of `phoenix`): static initialisers and constructors.

**Nested calls (the brief's point on ai_think / gametarget):** none of the 15 compared functions calls into another
round-2 module (their callees: the living list, get_mount / get_rider, charinfo_find_move, frand; and this module's
own phoenix_threat_find, which the depth guard runs as C++). So nothing of ai_think or gametarget runs inside a phoenix
snapshot (Observed in the code). The other way round: ai_think's `think()` reaches `phoenix_ai_frame`,
`phoenix_ai_idle` and `phoenix_check_stage` through boss_ai.cpp; these write `phoenix`, the owner's and the mount's
characters, the handle slots, the path pool and the rand state. An ai_think snapshot around `think()` would have to
cover all that (Inferred; ai_think's choice).

## Coverage (the brief's exit rule; reach.md read at 22:22)

reach.md (the game agent, C++ build, 12 scenarios): 26 of the 38 reached, all by `combat-phoenix`. Never reached:
the four console commands, `phoenix_set_dive_point`, `phoenix_reposition_update`, `phoenix_wander_update`,
`phoenix_end_move_3a`, `phoenix_end_move_3b`, `phoenix_setup_anims_wrapper`, `phoenix_setup_anims`,
`phoenix_set_solo`.

| Class | Functions |
|---|---|
| (a) reached by an existing scenario (combat-phoenix; the lead's plain vs `--rust` run pending) | 26: `phoenix_find_rider`, `phoenix_timer_c4_set_random`, `phoenix_seat_rider`, `phoenix_boss_load`, `phoenix_rider_set_flinch`, `phoenix_set_stage1_anims`, `phoenix_unload`, `phoenix_ai_idle`, `phoenix_choose_attack`, `phoenix_timer_c0_set_random`, `phoenix_pick_weighted_move`, `phoenix_threat_find`, `phoenix_ai_frame`, `phoenix_stage_transition_move`, `phoenix_check_stage`, `phoenix_get_attack_range`, `phoenix_cast_special`, `phoenix_special_strike`, `phoenix_select_ranged_move`, `phoenix_anim_remap_in`, `phoenix_anim_remap_out`, `phoenix_set_foot_anims`, `phoenix_script_hook`, `phoenix_dismount`, `phoenix_set_ride_anims`, `phoenix_evaluate_target` |
| (b) the difftest, a mutant of the function caught | all 38 (46 mutants, 3 of them width mutants); for the 12 not reached it is the only test until the new scenarios run |
| (a) pending: written for them, not run (Inferred from the code) | `phoenix-console`: the four commands, `phoenix_setup_anims`, `phoenix_setup_anims_wrapper`, `phoenix_set_solo`; `phoenix-stages`: `phoenix_setup_anims` (stage 2 after PHNX-Dismount), the wrapper (stage 3), the end moves and the stage-3 reposition / wander / dive (`phoenix_reposition_update`, `phoenix_wander_update`; Unknown whether the roll happens in 160 s), the rebirth and the escape |
| (c) unverified | none (every function is in (b)); `phoenix_set_dive_point` is the one least likely in a scenario: stage 1 only, after the reposition roll (`attackers >= 2` or a 5 % roll when d4 elapses) |

Limits: a scenario counter shows calls, not branches; reach.md's branch columns show `phoenix_choose_attack` ran
almost only its stage-1 paths (Observed). The difftest's mocks answer from hashes, not from game logic: it proves the
two languages agree on the same answers, not that the answers are the game's.

## Traps found (Observed, 2026-12-13, in the clang x64 object of the unit)

- The timer helpers and their inlined copies (`phoenix_wander_update`, the two in `phoenix_choose_attack`): the
  product in f64 (`cvtss2sd`, `cvtsi2sd`, `mulsd`), truncated with `cvttsd2si`.
- `phoenix_choose_attack`'s ranged repeat: `0.3f / (ranged_count * 0.25f + 1.0f)` in f64 with the float constants
  widened (0.3f is 0.30000001192092896 in `.rdata`, not 0.3), compared unrounded with the roll (`ucomisd`). With 15-bit
  rolls (k / 32768) no roll lies between the f64 quotient and its f32 rounding, so f32 would give the same game
  (Inferred); the Rust keeps f64. The 0.05 and 0.3 roll compares are f32 (`ucomiss`).
- `phoenix_pick_weighted_move`: `threat_sum -= t0 + t1` (`cvtps2pd`, `addsd`, `subsd`, `cvtsd2ss`), `threat_sum * 0.1f +
  2.0f` (0.1f widened), `base - (t0 * 3.0f + t1)`: each in f64, rounded at the store; the x1.2 and the sums are one f32
  operation each.
- `phoenix_reposition_update`: `hi - lo` (exact), the scale `frand() * range + lo` in f64 rounded to f32 at
  operator*='s argument; the three products and the centre sums f32.
- `phoenix_special_strike` (FIXED_BUILD G215, the form the 64-bit build compiles): `(d.y*d.y + d.x*d.x) + d.z*d.z` in
  f64 against the f32 `r2` widened (`ucomisd`); the knock-down `frand_range(5, 10) * 1000.0f` in f64, truncated.
- `phoenix_check_stage` calls `get_max_stat` before any test (the hp is read first); the stage-trigger test compiles as
  `cmpb $1` (a bool is 0 or 1).
- `phoenix_stage_transition_move`: `(float)max * 0.5f` is one f32 multiply (`cvtsi2ss`, `mulss`).
- The bools of `phoenix` are `u8` in the Rust mirror (read `!= 0` / `== 1`), so a byte other than 0 / 1 is not
  undefined behaviour in Rust; the game stores only 0 and 1.

## Check results

All Observed on 2026-12-13, in this worktree:

| Check | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 45 passed (4 new: the timer product, the ranged repeat, the weights, the blast distance; each fails if its expression were evaluated in f32) |
| `link-build --config experimental --compiler clang --arch x64` | unresolved 0; multiply defined 0; no `rs_phoenix` / `rs_cb_px` symbol in the exe |
| the same with `--rust` | unresolved 0; multiply defined 0 |
| the same with `--rust-check` | unresolved 0; multiply defined 0 |
| `--config fixed` (VC6) | unresolved 0; multiply defined 0 |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --check src/decomp/vc6-matches.txt` | 5,618 matched, 0 lost |
| `node tools/check.mjs` | 0 errors, 0 warnings (with the sweep: 5,618, 0 lost) |
| clang warnings (all three x64 builds) | 192, as before the port; the one in the unit is the old `(int)m` cast |
| `node tools/rust-phoenix-difftest.mjs --cases 300000` | 0 differences (all 38 functions, about 7,900 cases each) |
| `node tools/rust-phoenix-difftest.mjs --mutate all` | 46 of 46 caught (one per function, five more for choose_attack's branch families, three width mutants: the two weight expressions and the timer product rounded to f32) |

No game run (the brief): the check mode's numbers and the state trace are the lead's to take.

## Code lines

- C++ ported: about 975 code lines (the 38 function bodies with their signatures; the unit has 1,024, the rest are
  includes, defines, globals and the four console_command objects).
- Rust: about 1,500 code lines (`phoenix.rs`, 1,705 lines in all, with the layout mirrors, the 62 shim declarations
  and the tests).
- Glue: about 455 (`rust_phoenix.cpp`) and the header's 171 lines; difftest 817 + 190 (driver).

## Shared changes wanted (not made: not this module's files)

- `docs/tools.md`: an entry for `tools/rust-phoenix-difftest.mjs` (the brief: new tools go there).
- `tools/rust-mutants.mjs` does not know this module; the difftest's own `--mutate` covers it.

## What the lead must run in the game

1. With the branches merged: the three x64 builds (plain, `--rust`, `--rust-check`), as in round 1.
2. `combat-phoenix` (existing), `phoenix-stages` and `phoenix-console` (new), each plain against `--rust` with
   `tools/repro-run.mjs` and `tools/trace-diff.mjs`: expected identical. This is the only in-game test of the 23
   trace-only functions.
3. The same three on `--rust-check` with `[Debug] ExperimentalLog=1`: no `rust phoenix: ... differs` line; read the
   last `rust phoenix: 5 s:` block (`(c)` compared, `(t)` trace-only) and the NOT CALLED lines, and put the twelve
   functions reach.md lists as never reached into class (a) where the new scenarios reach them.
4. Step 4 above, if the game agent has time: `[Hybrid] Dual=` with `0x498a20 i` on the 32-bit original (SummonerFix)
   in the Phoenix fight.

*Lead, at the merge (2026-12-13):* the game agent wrote two scenarios under the same names, and ran them (repeatable).
They keep the names `phoenix-stages.txt` / `phoenix-console.txt`; this agent's two are now
`tools/repro/phoenix-porter-stages.txt` / `phoenix-porter-console.txt`. References above to the old names mean these.
