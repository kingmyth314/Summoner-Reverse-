# serpent: round 3 notes (2026-12-14)

Module `serpent`: the unit `src/decomp/game/unnamed_serpent_0x495290.cpp` (Sum.exe 0x495290-0x497aba), the Serpent
Rider boss: its stages and the mount, the attack choice of the serpent and its two illusion copies ("parts"), the
illusion, the whip, its animation sets and four console commands. 43 compiled functions plus two folded ones
(`serpent_script_hook`, `serpent_dismount`); about 1,100 code lines.

Files: `src/rust/pathfinding/src/serpent.rs` (the Rust), `src/decomp/modern/rust_serpent.cpp` (the glue),
`src/decomp/include/engine/rust/serpent_rust.h` (layout asserts, declarations), the rename windows in the unit, the
difftest (`tools/rust-serpent-difftest.mjs`, `src/rust/pathfinding/src/serpent/difftest.cpp`, `difftest_root.rs`),
one scenario (`tools/repro/serpent-console.txt`, not run).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read; base c1d8f89 already an ancestor; Sum.exe copied) | 16:39 |
| End of the pre-port check | 16:43 |
| Rename windows committed (strict sweep of the unit: 40 matched, 0 lost) | 16:52 |
| First build of the Rust (cargo, the game library) | 16:57 |
| Difftest: 0 differences on the first run | 17:00 |
| Difftest 300,000 cases 0 differences; 57 of 57 mutants caught | 17:20 |
| `--rust` links (after 48 min in the build lock), then `--rust-check`, plain, VC6 `fixed` | 17:50-17:57 |
| End (notes, commit) | 17:59 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

**Open functions (Observed, 2026-12-14).** Of the unit's 43 compiled functions in `vc6-matches.txt`, 40 match and three
differ, the three tagged ones: `serpent_anim_remap_in` 0x495d00 (likely), `serpent_choose_attack` 0x496330 (unsure),
`serpent_illusion_start` 0x496ba0 (likely). The two folded `likely` ones: `serpent_script_hook` (folded into
`empty_function` 0x4f13e0: `ret`) and `serpent_dismount` (folded into `boss_dismount` 0x49c610).

**Read against the disassembly (`node tools/asm.mjs fn`, Observed):**
- 0x495d00 `serpent_anim_remap_in`: get_mount, the NULL exit, get_rider and `ready = r->flags & 1`, the count stored
  then re-read every iteration, the compares with the mount's anim_stand / anim_walk / anim_run (0x5ac / 0x5bc / 0x5c0,
  32-bit), slot 3 or 0, 4, 5 to 0x2451dac + 4i and the weight to 0x2451db4 + 4i in the three matching branches only.
  Same as the C++; the difference is the register rotation the tag names (D20903).
- 0x496330 `serpent_choose_attack`: every branch as the C++: the three is_mode exits, the busy-slot exit, the
  offense-point loop (uvec, tag_pos + centre_offset per component), list_build / find_b with the -1 exit, skill 0x55,
  the timer seeding, the CF_DEAD (0x80) test; stage 1: special / first (`first_attack == 1`, cleared), the condition
  `!busy || frand() >= 0.3f || first` (fcomp 0x581970, C0 tested), serpent_pick_target and the 10,000-15,000 timer, the
  wander exit (`count_attackers > 1`, pending 0x20, return 1), the re-pick under `(a_elapsed && (!busy || frand() >=
  0.2f)) || tc == NULL`; **at 0x496683 the asleep test is passed the old asleep byte (`and eax, 0xff`), not the new
  index**: the original's G213, which the FIXED_BUILD line fixes (the 64-bit build compiles the fix; the Rust ports the
  fixed line). The attack (`count < 2 && frand() > 0.5 && !busy`, test ah 0x41), the sleep re-pick (`asleep && n > 1 &&
  frand() < 0.9`); stage 2: the re-pick only for idx 0, `!busy_or_asleep || frand() >= 0.85f` (0x581b14 = 0.85f),
  part_target = target first, then h; stage 3: the paralysed test on list[cur].flags & 4, the in-whip count (0x100), the
  four weights (5, rear 1 / 0, `in_whip + 1.0f` by fild / fadd, front 2 / 0), `rand() % 4` (signed, `and 0x80000003` /
  `dec / or -4 / inc`) when the pick is -1, and the jump table at 0x496af0 = 0x496a4d / 0x496a66 / 0x496a80 / 0x496a9b:
  cases 0-3 as the C++ (anim_b [2][3]; anim_d [2][2] 0x52; anim_f [2][0] 0x53; anim_c [2][1] 0x51); the attack-table
  addresses decode to the C++'s [stage][slot]. Same as the C++.
- 0x496ba0 `serpent_illusion_start`: the part exit through boss_part_deactivate, the loop from 1 to `num_extra_parts`
  (one short, as the comment says), find_move(0, illusion_anim), play_move(m, 1.0, 1, 1, 0) and go_idle on -1, the
  effect, `1000 - ftol(len * [0x581a24])` with 0x581a24 = -1000.0f, the bands > 2000 / > 0 / <= 0, `(rem - 1000) * 255
  / 1000` (magic 0x10624dd3, sar 6: truncation), the alpha at instance +0xb4, the untargetable flag 0x20000, the party
  freeze and set_mode(3, 0x39). Same as the C++.
- `boss_dismount` 0x49c610: the mount's flags &= ~0x20, mount_flags 0, link -1, AI target -1; the rider's mount_flags 0,
  link -1, flags |= 1. Same as the C++ `serpent_dismount`. `empty_function`: `ret`.
- The x87 order (the round-2 lesson, D27200): the three non-matching functions have only single float operations
  (`in_whip + 1.0f`, the product `len * -1000.0f` into ftol, the frand compares), so no operation-order question.
  .rdata constants read from Sum.exe: 0.85f, 6.25f, 49.0f (this unit's), -1000.0f.

**C++ fixes:** none needed (no D number taken).

**Undefined behaviour of the original, and what the Rust builds do (Observed in the code, Inferred for the effect):**
- `serpent_choose_attack`'s `boss_target list[5]` against boss_target_list_build, which writes one entry per AI-group
  member (up to six): the Rust list has seven entries after a guard; an event counter `list over five` counts a
  build of more than five (the C++ then overwrote its stack).
- Stage 3 of `serpent_choose_attack` reads `list[cur].flags` after the re-find, with `cur` -1 if `h` is not in the
  list. h is the target (found in the list at the top) or a pick from the list (Inferred), so it does not happen in the
  game. The C++ would read the stack before its list; the Rust reads a zeroed guard entry and counts `stage-3
  list[-1]`. Not changed in the C++ (the brief allows only the rename windows there).
- `serpent_pick_target`'s `float weights[5]`: a NULL candidate leaves its weight uninitialised and a sixth candidate
  writes past it. The Rust gives a NULL candidate 0 and counts `NULL pick candidate`; its array has ten entries
  (rand_weighted_index's own limit). The lists always have characters (Inferred from boss_target_list_build).
- `serpent_rider_set_flinch`: the stage index is `atoi` of one character minus 1 (-1..8), not bounded, and `p += 9`
  reads past a short $Action. In the 64-bit layout `flinch_area` is the last field, so stage 4 ("stage4_flinch_area")
  writes past the end of `serpent`. Kept in the Rust (the same address arithmetic on raw pointers); the game's table has
  stages 1-3 (Inferred). The dead `sprintf` into a local buffer is not done in the Rust.
- `serpent_anim_remap_in` / `_out`: the index runs to the set's count / `serpent_anim_remap_count`, not bounded by the
  two slots; `loco_anims[remap_slot[i]]` is not bounded. Kept (raw pointers).
- `serpent_whip_test`: the member is not NULL-checked (a missing handle reads through NULL in both) and `whip_hits[5]`
  is not bounded (a sixth hit writes `part_target[0]`, the same address in both); a group has at most six members.
- `serpent_part_index`, the illusion loops and `serpent_set_solo` index `handles` / `part_pos` up to
  `num_extra_parts + 1`, which `serpent_spawn_rider` keeps at 0..2: raw pointers, as the C++.
- `serpent_seat_rider`'s `float t` is written by `get_set_time(&t, false)` before it is read; the Rust starts it at 0.
- `serpent_check_stage`: `hp / (float)max` with a max of 0 gives inf or NaN; NaN fails both `< 0.25` and `< 0.5` in
  both.
- `serpent_illusion_start` passes the move pointer as `play_move`'s int: the 64-bit build truncates it to its low 32
  bits; the Rust passes the same truncated value.
- No loop that cannot end: every loop is bounded by a count or a retry counter.

**Step 4 (dual calls against the original in the game): a request to the lead, not done by this agent** (no game
runs allowed). The dual-call checker (`[Hybrid] Dual=`, docs/tools.md) copies `.data`/`.bss`, the caller's stack and
the CRT rand state:
- `0x495d00 v` `serpent_anim_remap_in` (writes `serpent`, reads the caller's blend set on the stack): about 2,200 calls
  in combat-serpent (reach.md). The best candidate.
- `0x496330 i` `serpent_choose_attack` (the unsure one; writes `serpent` and the owner's AI mode through set_mode,
  draws rand, builds its target list on its own stack through boss_target_list_build): about 740 calls in
  combat-serpent. If the checker refuses set_mode's handle-slot writes, strike it with that reason.
- `0x49c610 v` `boss_dismount` (the folded `serpent_dismount`, likely): writes the rider and the mount; it runs once in
  combat-serpent (the dismount cutscene). Requested; low value (it byte-matches as the tiger's copy).
- `serpent_script_hook`: **struck**: folded into `empty_function` 0x4f13e0, a bare `ret`.
- `0x496ba0` `serpent_illusion_start`: **struck**: it plays a move and attaches an effect (state the checker does not
  copy back), and nothing in the game reaches it (below).
- Save: `testsaves/11-serpent-rider.sav` (the forest fight).

## The illusion is unreachable (Observed in the code and in Sum.exe, 2026-12-14)

`serpent_ai_frame` starts the illusion only when `serpent_choose_attack` returns 1 with `pending_submode == 0x38`, and
nothing in the source writes 0x38 to it (grep `pending_submode`: only the stage-1 wander writes 0x20, and the memset of
the load). Sub-modes 0x38 / 0x39 are set only on that path. So `serpent_place_parts`, `serpent_illusion_start`,
`serpent_illusion_update` and `serpent_illusion_freeze_party` cannot run in the game (and `serpent_part_update_alpha`'s
illusion exit and `serpent_part_check_timeout`'s deactivation never fire: `illusion_timer` is set only by the illusion).
In the binary too (Observed, `node tools/asm.mjs grep 24523a8`): the only store to `serpent_pending_submode` is
`mov [0x24523a8], 0x20` at 0x4965ec (serpent_choose_attack), besides the load's `rep stosd`; the only callers of
0x4970a0 / 0x496ba0 / 0x496d60 are in serpent_ai_frame; no `set_mode(.., 0x38)` / `0x39` outside the unit (grep of
the C++). So the decompilation lost no writer: the original cannot start the illusion either. These four are class (b) only.

## The function ledger (43 compiled + 2 folded functions, plus 10 static-initialiser entries)

Check mode (22): both sides run in `--rust-check`, the C++ result kept: `cmd_serpent_unlink` (the rider and the mount),
`serpent_get_rider`, `serpent_rider_set_flinch`, `serpent_unload`, `serpent_anim_remap_in`, `serpent_anim_remap_out`
(the blend set), `serpent_ai_idle` (the ai_state), `serpent_target_weight`, `serpent_pick_target` (rand),
`serpent_part_is_asleep`, `serpent_part_is_busy`, `serpent_part_is_busy_or_asleep`, `serpent_timer_a_set_random`
(rand), `serpent_timer_b_set_random` (rand), `serpent_evaluate_target` (`*t`), `serpent_place_parts` (rand),
`serpent_part_update_alpha` (the instance's alpha byte), `serpent_part_index`, `serpent_script_hook`,
`serpent_dismount` (the rider and the mount), `serpent_set_cutscene_walk_anim` (the rider), `serpent_move_in_range`.
The snapshot always holds `serpent`, the seven move ids, `serpent_mount`, `serpent_boss_needs_setup`.

Ported, trace-only (23): the C++ alone in `--rust-check`; their tests are the difftest and the `--rust` build's state
trace against the plain build's:
- they change AI modes or activity (set_mode, go_idle, set_ai_active, goals_remove_type1): `serpent_choose_attack`
  (also boss_target_list_build: ai_score_target and the per-boss filter), `serpent_ai_frame`, `serpent_wander_update`,
  `serpent_illusion_freeze_party`, `serpent_illusion_start` (also a move and an effect), `serpent_illusion_update`
  (effects, find_ground), `boss_part_deactivate`, `serpent_part_check_timeout`;
- they find paths: `serpent_wander_start`;
- spawns, the mount, animation sets: `serpent_spawn_rider` (living_entity_create, boss_ensure_mount),
  `serpent_setup_anims` / `serpent_deactivate_parts` (boss_release_mount), `serpent_boss_load`, `serpent_check_stage`,
  `serpent_set_foot_anims`, `serpent_set_ride_anims` (the instance's anim lists, update_locomotion_anim),
  `serpent_set_solo` (rider_unlink_mount, process_anim);
- sound: `serpent_seat_rider` (boss_rider_random_sound);
- the whip: `serpent_whip_test` (living_combat_test_defense rolls the defence), `serpent_whip_resolve_hit` (damage);
- the console: `cmd_serpent_stage` (the argument parser), `cmd_serpent_solo`, `cmd_serpent_combat` (prints).

Left in C++ (10 entries): the four console_command objects' thunks and constructors (0x495310 / 0x495320, 0x495370 /
0x495380, 0x495420 / 0x495430, 0x495470 / 0x495480) and `init_serpent_timers` (0x495290 / 0x4952a0, the
compiler-generated constructor of `serpent`): static initialisers and constructors. No function of the unit has
destructor locals, EH frames, virtual dispatch or variadic arguments.

**Nested calls.** None of the 22 compared functions calls a function of another module that writes state outside the
snapshot: they reach boss_ai (`rand_weighted_index`: rand, in the snapshot; `character_is_serpent_part`,
`boss_move_target_in_range`: read only), vecquat (`normalize_safe` on a local, `random_direction`: rand), characters
(`status_time_left`, `distance_between_edges`: read only), pathfinding (`pf_find_nearest_navigable_point`: writes the
caller's local). If those modules' check modes run nested, each compares and returns the C++ result, so they leave the
same state (Inferred). The other way round: boss_ai's `boss_target_filter_dispatch` calls `serpent_evaluate_target`
(compared here) from inside `boss_target_list_build`, and boss_ai's dispatchers call most of this unit's members.

## Coverage (the brief's exit rule; reach.md read at 16:40)

reach.md (the lead, the 29-unit C++ coverage build, 49 runs): 31 of the 45 reached, all by `combat-serpent` and the
three Liangshan saves (`sv-15`, `sv-16`, `sv-pt-26-liangshan-arrival`). Caveat (reach.md): combat-serpent's trace on that
build differed from plain from frame 464 (cause Unknown), so its counts are Inferred for the plain game.

| Class | Functions |
|---|---|
| (a) reached by an existing scenario (combat-serpent, sv-15/16, sv-pt-26; the lead's plain vs `--rust` run pending) | 31: `serpent_ai_frame`, `serpent_ai_idle`, `serpent_boss_load`, `serpent_check_stage`, `serpent_choose_attack`, `serpent_part_check_timeout`, `serpent_seat_rider`, `serpent_anim_remap_in`, `serpent_anim_remap_out`, `serpent_deactivate_parts`, `serpent_dismount`, `serpent_evaluate_target`, `serpent_get_rider`, `serpent_move_in_range`, `serpent_part_index`, `serpent_part_is_asleep`, `serpent_part_is_busy`, `serpent_part_update_alpha`, `serpent_pick_target`, `serpent_rider_set_flinch`, `serpent_script_hook`, `serpent_set_cutscene_walk_anim`, `serpent_set_foot_anims`, `serpent_set_ride_anims`, `serpent_set_solo`, `serpent_setup_anims`, `serpent_spawn_rider`, `serpent_target_weight`, `serpent_timer_a_set_random`, `serpent_timer_b_set_random`, `serpent_unload` |
| (b) the difftest, a mutant of the function caught | all 45 (57 mutants); for the 14 not reached it is the only test until a scenario runs |
| (a) pending: written for them, not run (Inferred from the code) | `serpent-console`: the four commands, `serpent_part_is_busy_or_asleep` (stage 2), `serpent_whip_test` / `serpent_whip_resolve_hit` (stage 3, when the whip skill is chosen and hits), `serpent_wander_start` / `serpent_wander_update` (stage 1 with two attackers; Unknown whether it happens), `boss_part_deactivate` (stage 3 deactivates the parts) |
| (b) only, unreachable in the game | `serpent_place_parts`, `serpent_illusion_start`, `serpent_illusion_update`, `serpent_illusion_freeze_party` (above) |
| (c) unverified | none |

Limits: a scenario counter shows calls, not branches. The difftest's mocks answer from hashes, not from game logic: it
proves the two languages agree on the same answers, not that the answers are the game's. Two float slivers a random
difftest cannot hit (the f32 rounding of `len_sq()` / `dot()` before the compare, against the whip's unrounded sum) are
covered by `cargo test` (`dot_rounds_before_the_compare`).

## Traps found (Observed, 2026-12-14, in the clang x64 object of the unit)

- The timer helpers: the product in f64 (`cvtss2sd`, `cvtsi2sd`, `mulsd`), truncated with `cvttsd2si`.
- `serpent_illusion_start`: `get_anim_length(0) * -1000.0f` in f64 and truncated directly: an f32 product would
  truncate to another integer for lengths like 1.234f (the width mutant and `illusion_timeout_in_f64`).
- `serpent_place_parts`, `serpent_wander_start`: `d.len_sq()` is inline and returns float; clang compares the f64 sum
  with 6.2499997615814209 / 49.000001907348633, the rounding midpoints, which is the f32 compare of the rounded sum.
  `serpent_evaluate_target`: `-(dot) > 0.707f` becomes an f64 compare with -0.70700004696846008, the third test rounds
  (`cvtsd2ss`) and compares in f32. The Rust rounds the f64 sum to f32 and compares in f32.
- `serpent_whip_test` writes the dot product out: the f64 sum compared unrounded with the widened cos_max_angle
  (`ucomisd`). The Rust keeps the f64 sum there.
- The dot products are `(x*x' + y*y') + z*z'` with the y term computed even though y was cleared (it is whatever
  normalize_safe left).
- `serpent_first_attack == true` compiles as a compare with 1 (the Rust reads `== 1`); the other bools `!= 0`.
- `rand() % 4` is the signed remainder (Rust's `%` on i32 is the same); the rand call goes through a shim so the
  64-bit build's rand (modern/repro_rand.h) is the one drawn.
- The fight state's 64-bit layout differs from the 32-bit one after `part_busy` (pointers): 0x668 bytes, asserted on
  both sides.

## Check results

All Observed on 2026-12-14, in this worktree:

| Check | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 61 passed (4 new: the timer product, the illusion timeout, the f32 rounding of len_sq / dot before the compare, the fades; the width tests fail if the expression were evaluated in f32) |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --only unnamed_serpent --check src/decomp/vc6-matches.txt` (after the rename windows) | 40 matched, 0 lost |
| `link-build --config experimental --compiler clang --arch x64` (plain) | unresolved 0; multiply defined 0; no `rs_serpent` / `rs_cb_sp` symbol in the exe |
| the same with `--rust` | unresolved 0; multiply defined 0 (the tree's other round-3 slots are still empty stubs here) |
| the same with `--rust-check` | unresolved 0; multiply defined 0 |
| `--config fixed` (VC6) | unresolved 0; multiply defined 0 |
| `node tools/rust-serpent-difftest.mjs --cases 300000` | 0 differences (all 45 functions, about 6,600 cases each); the three event counters 0 |
| `node tools/rust-serpent-difftest.mjs --mutate all` | 57 of 57 caught (one per function, eleven more for serpent_choose_attack's branch families and the G213 line, two width mutants: the timer product and the illusion timeout rounded to f32). The first run caught 54: the evaluate mutant (0.707 to 0.7, too narrow a window) was replaced, and the world now skips the choice's early exits in most cases; the deep choice mutants are still caught by only 1 to 13 differences in 100,000 cases |

No game run (the brief): the check mode's numbers and the state trace are the lead's to take. The lock wait for the
first link build was 48 minutes (16:59-17:48).

## Code lines

- C++ ported: about 1,000 of the unit's 1,102 code lines (the 45 function bodies with their signatures; the unit's rest is includes, data,
  comments and the four console objects).
- Rust: about 1,650 code lines (`serpent.rs`, 1,851 lines in all, with the layout mirrors, the 64 shim declarations and the tests).
- Glue: about 565 (`rust_serpent.cpp`) and the header's 163; difftest about 800 + 156 (driver).

## Shared changes wanted (not made: not this module's files)

- `docs/tools.md`: an entry for `tools/rust-serpent-difftest.mjs` (the brief: new tools go there).
- `tools/rust-mutants.mjs` does not know this module; the difftest's own `--mutate` covers it.

## What the lead must run in the game

1. With the branches merged: the three x64 builds (plain, `--rust`, `--rust-check`).
2. `combat-serpent` (existing; mind the frame-464 caveat of reach.md: compare plain against `--rust`, not against the
   coverage build) and `serpent-console` (new), each plain against `--rust` with `tools/repro-run.mjs` and
   `tools/trace-diff.mjs`: expected identical. Also the Liangshan saves (sv-15, sv-16, sv-pt-26) for `serpent_set_solo`
   and the load on foot. This is the only in-game test of the 23 trace-only functions.
3. The same on `--rust-check` with `[Debug] ExperimentalLog=1`: no `rust serpent: ... differs` line; read the last
   `rust serpent: 5 s:` block and the `events` line (all three expected 0), and the NOT CALLED lines.
4. Step 4 above: `[Hybrid] Dual=` with `0x495d00 v` and `0x496330 i` on the 32-bit original (SummonerFix) in the
   Serpent fight (save 11).

**Lead, 2026-12-14 (merge):** the scenario this note calls `serpent-console.txt` is in the repository as `tools/repro/serpent-porter-console.txt`. The name `serpent-console.txt` was taken by the scenario writer's file (its timing moved by the game agent), as with phoenix in round 2.
