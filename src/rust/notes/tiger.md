# tiger: round 3 notes (2026-12-14)

Module `tiger`: the unit `src/decomp/game/unnamed_tiger_0x499e50.cpp` (Sum.exe 0x499e50-0x49c83a), the Tiger Rider
boss: its three weapon stages (spear, axe, on foot), the target choice, the mounted charge (sub-mode 0x1f), the
reposition (0x20) and wander (0x21) moves, the weapon move (0xe), the animation sets, the mount handling, four console
commands and `boss_dismount`, the one dismount Sum.exe keeps for all three riders. 1,305 code lines (the plan's count);
48 compiled functions plus two folded ones (`tiger_dismount`, `tiger_script_hook`).

Files: `src/rust/pathfinding/src/tiger.rs` (the Rust), `src/decomp/modern/rust_tiger.cpp` (the glue),
`src/decomp/include/engine/rust/tiger_rust.h` (layout asserts, declarations), the rename windows in the unit, the
difftest (`tools/rust-tiger-difftest.mjs`, `src/rust/pathfinding/src/tiger/difftest.cpp`, `difftest_root.rs`), two
scenarios (`tools/repro/tiger-console.txt`, `tools/repro/tiger-hp.txt`, not run).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read, base c1d8f89 already an ancestor, Sum.exe copied) | 16:39 |
| End of the pre-port check | 16:44 |
| First build of the Rust (cargo check of the game library, cargo test of `maths`) | 16:52 |
| Difftest: 0 differences in 100,000 cases (first run) | 16:59 |
| Mutants: first run 58 of 60 (one replaced, one dropped); after the advisor's review six more for the charge arithmetic and the weights: 65 of 65 | 17:02-17:20 |
| `--rust` link (waited for the lock) | 17:11 |
| Sweep, `--rust-check`, plain x64, `--config fixed` (through the lock, mostly waiting) | 17:12-17:42 |
| End | 17:44 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

**Open functions (Observed, 2026-12-14).** Of the unit's 48 compiled functions in `vc6-matches.txt`, 45 match and
three differ: `tiger_combat_update` 0x49b6e0 (`unsure`), `tiger_ai_frame` 0x49bed0 (`likely`), `tiger_anim_remap_in`
0x49c130 (`likely`). The two folded `likely` ones: `tiger_dismount` (folded into `boss_dismount` 0x49c610) and
`tiger_script_hook` (folded into `empty_function` 0x4f13e0). No other tag is `likely` or `unsure`.

**Read against the disassembly (`node tools/asm.mjs fn`, the jump table and the float constants read from Sum.exe's
bytes; Observed):**
- 0x49b6e0 `tiger_combat_update`, the x87 order followed instruction by instruction: `accel = speedup_rate *
  speed_scale`; `v` = the velocity's length, `fsqrt` of `(vx*vx + vy*vy) + vz*vz`, kept on the stack unrounded (the
  inline `len()`); `disc = (accel*dist)*2 + v*v` (`fadd st0,st0` for the doubling, the sum the C++'s in the other order:
  the same value), stored rounded to float at [esp+0x10] but compared with 100 (0x57e6b4) unrounded; the coast branch
  `dist - (100 - v*v) / (accel + accel)`, `coast * 0.1f` (0x5819a8) against `trigger_time` (`fcom`), `reach =
  trigger * 10` or `((10 - accel*at) + 10) * at * 0.5 + coast` (0x57eb7c, 0x57e6b0); the other branch `fsqrt` of the
  **rounded** disc, `w = vmax - trigger*accel`, `(vmax*vmax - w*w) / (accel + accel)`; then `reach < dist` (`fcomp
  st(1)`, `test ah, 1`), the 0.01 test (0x5818ec) `dist <= 0.01`; the call order (roar, follow_path,
  get_current_move, combat.update(0xb8), go_mount_idle; ai_move_flags |= 4, update, the two claim_attack_slot calls,
  alert_guards) and the argument order of `ix_point_linesegment(&t->pos, &self, &dest, &closest)`. Same as the C++.
  The block order differs (the tag's "fire still differs"); the operation order does not.
- 0x49bed0 `tiger_ai_frame`: the jump table at 0x49c0e0 with the index bytes at 0x49c108 (submode + 1): -1 returns,
  14 the stage move, 15 melee, 16 ranged, 22 / 23 close in, 0x1e approach, 0x1f charge, 0x20 reposition, 0x21 wander,
  the rest past the switch; the choose_attack results 0 (go_idle), 1 (pending sub-mode 0x21 or 0xe), 3 (by move
  index); the target written twice, then `owner->combat.target`; the stage-move ending. Same as the C++.
- 0x49c130 `tiger_anim_remap_in`: slot to 0x2452aa0 + 4i and weight to 0x2452aa8 + 4i in the three matching branches
  only; the loop rereads `set->count`; the mount's anim_stand / walk / run at 0x5ac / 0x5bc / 0x5c0 (32-bit). Same as
  the C++; the difference is register allocation (D19401).
- `boss_dismount` 0x49c610: the mount's mount_flags 0, mount_link -1, ai.target -1, flags &= ~0x20; the rider's
  mount_flags 0, mount_link -1, flags |= 1. Same as the C++ `tiger_dismount` and `boss_dismount`.
- Worth a line (Observed), not a fix: on a NaN the x87 compares go the other way from the 64-bit build's in two places
  (`reach < dist` returns on unordered in VC6, `dist <= 0.01` fires on unordered in VC6); both are the compilers'
  semantics of the same source, not a source difference. The 64-bit build and the Rust agree.

**C++ fixes:** none needed (no D number taken).

**Undefined behaviour of the original, and what the Rust builds do (Observed in the code, Inferred for the effect):**
- `tiger_pick_target`'s `tiger_candidate cand[5]` against an AI group of up to six members (`ai_group.members[6]`):
  a sixth member would be written past the array. The group is cur_character's (the party's), which has at most four
  members (Inferred), so the game never does. The Rust's array has 16 entries and counts the event
  (`rs_tiger_counters[50]`, logged as "events: pick_target group over 5 members N" in the `rust tiger:` lines;
  expected 0); a count above 16 is treated as 16. The difftest keeps groups at five members or fewer.
- `tiger_rider_set_flinch`: the stage index is `atoi` of one character minus 1 (-1..8), not bounded; `p += 9` reads past
  a short $Action. Kept unbounded in the Rust (raw pointer offsets into `tiger`; in the 64-bit layout every index of
  -1..8 lands inside `tiger`, Observed from the offsets). The C++'s dead `sprintf` into a local buffer is not done.
- `tiger_stage_move_update`, `tiger_restore_ride_anims`: `attachments[4 - tiger_spear_uses_left]` is not bounded
  (stage_move_update's switch keeps uses in 0..4; restore_ride_anims does not test). `tiger_move_done_hook` decrements
  without a floor. Kept unbounded in the Rust (a raw offset from attachments[0], the same address the C++ writes).
  Inferred: the game keeps the count in 0..4 (stage 2 starts when it reaches 0).
- `tiger_stage_move_update` reads `get_current_move()->id` without a NULL test; `tiger_wander_update` reads through
  the target in steps 3-5 and `tiger_get_attack_range` through `tiger_weapon` without one. Both languages read through
  the pointer (a crash on NULL); the difftest gives them non-NULL ones.
- `tiger_anim_remap_in` / `_out`: the index runs to `set->count` / `tiger_anim_remap_count`, not bounded by the two
  slots; `loco_anims[remap_slot[i]]` is not bounded. Kept in the Rust (raw pointers).
- `tiger_check_stage`: `hp / (float)max` with a max of 0 gives inf or NaN; NaN fails both `< 0.5` and `> 0.5`, so
  stage 1 (both languages alike).
- `tiger_stage_move_update` passes the move pointer as `play_move`'s int: the 64-bit build truncates it to its low
  32 bits (a clang warning since before this port); the Rust passes the same truncated value.
- `tiger_seat_rider`'s `float t` is read by nothing before `get_set_time(&t, false)` writes it; the Rust starts it at 0.
  `ai_target_query q` in `tiger_pick_target` has `rating` unset; `ai_score_target` reads it only when `result` is
  set, and `result` starts NULL, so the Rust's 0 is never read.
- `tiger_current_move_index`: a pointer difference divided by the record size; clang emits an exact division (`sar 5`),
  so a misaligned `tiger_cur_move` rounds down; the Rust shifts the same way (the difftest has a misaligned case).
- No loop that cannot end: the living list is circular in the game; the rest are bounded.

**Step 4 (dual calls against the original in the game): a request to the lead / game agent, not done by this agent**
(no game runs allowed). The dual-call checker (`[Hybrid] Dual=`, docs/tools.md, `src/summonerfix/dualcall.c`) copies
`.data`/`.bss`, the caller's stack and the CRT rand state:
- `0x49c130 v` `tiger_anim_remap_in` (writes `tiger` 0x2452a9c-0x2452aaf, reads the caller's blend set on the stack and
  the mount). The best candidate: reach.md has 32 calls in sv-12 / walk-masad.
- `0x49b6e0` `tiger_combat_update`: **not** listable as a whole: it calls `get_hit_by_spell` (effects, sounds),
  `living_combat::update`, `claim_attack_slot` and `follow_path` (the AI's path pool and the mount), which the checker
  does not undo ("functions that ... allocate ... must not be listed"). Its arithmetic was read instruction by
  instruction above; its test is the difftest (with the boundary cases) and the scenario comparison.
- `0x49bed0` `tiger_ai_frame`: not listable for the same reason (set_mode, the paths, the attacks).
- Save: `testsaves/12-tiger-rider.sav` with the game agent's `tools/repro/tiger-fight.txt` (remap_in runs while the
  rider is mounted).

## The function ledger (48 compiled + 2 folded functions, plus the static-initialiser entries)

Check mode (27): both sides run in `--rust-check`, the C++ result kept: `tiger_find_rider`, `tiger_current_move_index`,
`tiger_set_ride_stand_anims`, `tiger_set_stage1_anims`, `tiger_set_stage2_anims` (the character),
`tiger_rider_set_flinch`, `tiger_pick_wander_point` (rand, the pathfinding geometry globals), `tiger_init_move_table`,
`tiger_load_anims`, `tiger_reset_b58`, `tiger_reset_b50`, `tiger_reset_b54`, `tiger_reset_move_state`,
`tiger_cache_move_b8`, `tiger_threat_find`, `tiger_pick_target` (rand), `tiger_choose_attack` (the owner, rand),
`tiger_anim_remap_in`, `tiger_anim_remap_out` (the blend set), `boss_dismount`, `tiger_dismount` (rider and mount),
`tiger_script_hook`, `tiger_move_done_hook`, `tiger_move_in_range`, `tiger_get_attack_range` (`*out`),
`tiger_restore_ride_anims` (the rider), `tiger_move_trigger` (the character's trigger latches). The snapshot always
holds `tiger`, `tiger_mount`, `tiger_wander_misses`.

Ported, trace-only (23): the C++ alone in `--rust-check`; their tests are the difftest and the `--rust` build's state
trace against the plain build's:
- items, the mount and the animation instance: `tiger_equip_weapon`, `tiger_swap_weapon`, `tiger_setup_anims`,
  `tiger_set_ride_anims`, `tiger_set_foot_anims`, `tiger_set_solo`, `tiger_check_stage` (through them),
  `tiger_boss_load`, `tiger_unload` (item_free: a second run would free twice);
- AI modes, paths, the attacks: `tiger_wander_start`, `tiger_path_to_target`, `tiger_combat_update`,
  `tiger_approach_target`, `tiger_wander_update`, `tiger_reposition_update`, `tiger_ai_frame`, `tiger_ai_idle`
  (enter_combat), `tiger_stage_move_update` (play_move);
- a sound: `tiger_seat_rider`; the console: `cmd_tiger_stage`, `cmd_tiger_unlink`, `cmd_tiger_combat`,
  `cmd_tiger_solo`.

Left in C++ (10 entries): the four console_command objects' thunks and constructors (0x499e90 / 0x499ea0, 0x499f00 /
0x499f10, 0x499fc0 / 0x499fd0, 0x49a050 / 0x49a060) and `init_tiger_timers` (0x499e50 / 0x499e60, the
compiler-generated constructor of `tiger`): static initialisers and constructors.

**Nested calls (the brief's point):** the compared functions reach three other modules' compared functions:
ai_think's `ai_score_target` (from `tiger_pick_target`; writes only its query, on the caller's stack), combat's
`living_combat::is_busy` (from `tiger_choose_attack`; reads) and pfgeom's `pf_point_is_navigable` (from
`tiger_pick_wander_point`; its globals are in our snapshot too). Each compares itself inside our snapshot and restores
what it changed before returning, so the saves nest as a stack (as ghost_rider's notes describe). Nothing of the
round-3 modules that are not yet merged is reached by a compared tiger function, as far as the code shows (the
callees are read-only lookups: living_from_handle, get_mount / get_rider, charinfo_find_anim / find_move,
distance_between_edges with point -1, the GameTimer methods). The other way round: boss_ai.cpp (round 3's boss_ai
module) calls `tiger_check_stage`, `tiger_seat_rider`, `tiger_ai_frame`, `tiger_ai_idle` and the dispatch hooks; the
first four are trace-only here, the hooks compared with their own snapshot.

**The compared functions' other callees, read (Observed in the source, 2026-12-14):** `charinfo_find_anim` and
`charinfo_find_move` (characterinfo.cpp) walk the char_info's move lists and return; `Character::find_move` calls
`charinfo_find_move`; `charinfo_boss_radius` (boss_ai.cpp, from `distance_between_edges` with point -1) is a switch
on the species; `GameTimer::elapsed` / `GetRemainingTime` read the timer and the ticker, `SetTimeout` writes only the
timer, `SetRandomTimeout` draws one `rand()` and calls SetTimeout; `Character::move_trigger_mark` writes only the
character's `trigger_latch`. None writes outside the snapshots listed above.

**rand:** `tiger_choose_attack` calls `rand()` directly (stage 3's `rand() % 3`); the Rust calls it through the shim
`rs_cb_tg_rand`, which calls the same `rand`. In the 64-bit build that is modern/repro.cpp's `rand`
(modern/repro_rand.h: the build has its own rand / srand with the CRT's algorithm), one global symbol for the unit and
the glue alike, so both sides draw from the same generator and `rg_snap_rand` saves and restores it.

## Coverage (the brief's exit rule; reach.md read at 16:40)

reach.md (the lead's survey, C++ build): 18 of the 50 reached, mostly at load (sv-12, sv-17, sv-18, the Jade Temple
play-through save): `tiger_ai_idle`, `tiger_boss_load`, `tiger_check_stage`, `tiger_seat_rider`, `tiger_anim_remap_in`,
`tiger_anim_remap_out`, `tiger_cache_move_b8`, `tiger_equip_weapon`, `tiger_find_rider`, `tiger_init_move_table`,
`tiger_load_anims`, the four resets, `tiger_rider_set_flinch`, `tiger_setup_anims`, `tiger_unload`. The 32 others,
the whole fight, never ran: no scenario starts it.

| Class | Functions |
|---|---|
| (a) reached by an existing survey run (sv-12 etc.; the lead's plain vs `--rust` run of those saves pending) | the 18 above |
| (b) the difftest, a mutant of the function caught | all 50 (65 mutants: one per function, 14 more for the branch families and the arithmetic of the non-matching three, choose_attack and pick_target, one width mutant); for the 32 not reached it is the only test until a fight scenario runs |
| (a) pending: written for them, not run (Inferred from the code) | `tiger-console.txt`: the four commands, the stage-1 fight (choose_attack, pick_target, the wander, the weapon move, move_done_hook, move_in_range, get_attack_range), stage 2 (swap_weapon, the charge: reposition, approach, path_to_target, combat_update, move_trigger), equip_weapon, setup_anims, set_solo; `tiger-hp.txt`: the HP stages, Tiger-Dismount (set_foot_anims, tiger_dismount through the dispatch, Unknown), stage 3's choose_attack branch, Tiger-Escape; and the game agent's `tiger-fight.txt` |
| (c) unverified | none (every function is in (b)); `boss_dismount` has no caller in the source (the dispatcher calls the per-rider names), so no scenario can reach it: (b) only |

Limits: the difftest's mocks answer from hashes, not from game logic: it proves the two languages agree on the same
answers, not that the answers are the game's. Width: in this unit every f64-evaluated value feeds only a comparison
(reach against dist, the dot product against its limits, the weights against the roll, the length against
min_dist), so the evaluation width shows only at a decision boundary. The difftest puts half the charge cases on the
boundary (the trigger time set so that the mount reaches the target exactly), which catches the `w` width mutant
(3 differences in 2,079 calls); mutants rounding `v * v` inside `disc` or pick_target's weight were not caught in
100,000 cases and were dropped. The four `maths` host tests each fail if their expression were evaluated in f32.

## Traps (Observed, 2026-12-14, in the clang x64 assembly of the unit: `clang++ -S` with the build's flags and
RUST_TIGER)

- `vector3::len()` is inline: `(double)(float)sqrt(x*x + y*y + z*z)`: `cvtss2sd` of each component, `mulsd`,
  `(x*x + y*y) + z*z` with `addsd`, `sqrtsd`, `cvtsd2ss`. The Rust's `len3` does the same (not an f32 sqrt of an
  f32 sum).
- `tiger_pick_wander_point`'s dot product: `(dir.x*to.x + dir.z*to.z) + dir.y*to.y` in `mulsd` / `addsd`, one
  `cvtsd2ss`, then `ucomiss` against the limits; `dir *= s`, `dir += target->pos` are `mulss` / `mulps` /
  `addps` (f32).
- `tiger_pick_target`: `s += threat[0]`, `* 0.1f`, `+ 10.0f` are `addss` / `mulss` / `addss` (f32);
  `w = base - (t0 * 3.0f + t1)` is `mulsd` / `addsd` / `subsd` and one `cvtsd2ss`; `score /= total` `divss`.
- `tiger_combat_update`: every statement in f64 (`mulsd`, `addsd`, `divsd`) and rounded at its float store
  (`cvtsd2ss`), except two spots where LLVM folded the rounding into the compare: `disc > 100.0f` is `ucomisd` of
  the unrounded f64 sum against 100.00000381469727 (the midpoint between 100 and the next float), which is exactly
  "the rounded disc > 100" (100.0f is even, so the midpoint itself rounds down); and `(float)sqrt(disc)` is
  `sqrtss` / `sqrtf` of the rounded disc (equal to the double sqrt rounded). `coast * 0.1f > trigger_time` is
  `ucomisd` unrounded (0.1f widened to 0.10000000149011612); `trigger_time - coast * 0.1f` is compiled as
  `trigger_time + coast * -0.1f` (the same value). The Rust rounds `disc` and compares the f32 (the same result).
- The ai_state members reach other characters' AI through `m->ai.<member>`: the shims take the ai_state pointer
  (`ch_ai(m)`), never the Character.
- The bools of `tiger` are `u8` in the Rust mirror; where the C++ compares with `true` (`charging == true`,
  `tiger_combat == true`, `move_trigger_pending == true`) the Rust tests `== 1`; the game stores only 0 and 1.
- `tiger_wander_update`'s switch falls through 0 -> 1 and 3 -> 4; the Rust applies the two entry steps first.

## Check results

All Observed on 2026-12-14, in this worktree:

| Check | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 61 passed (4 new: len, dot, weight, charge reach; each fails if its expression were evaluated in f32) |
| `node tools/rust-tiger-difftest.mjs --cases 100000` (seed 1) and `--cases 300000 --seed 7` | 0 differences (all 50 functions, about 2,000 / 6,000 cases each) |
| `node tools/rust-tiger-difftest.mjs --mutate all` | 65 of 65 caught (17:16-17:20) |
| `link-build --config experimental --compiler clang --arch x64` with `--rust` / `--rust-check` / plain | unresolved 0; multiply defined 0 each; 192 clang warnings, the unit's one the old `(int)m` cast |
| `link-build --config fixed` (VC6) | unresolved 0; multiply defined 0 |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --only unnamed_tiger --check src/decomp/vc6-matches.txt` | 45 matched, 0 lost |

Mutants not caught and changed (Observed): `reach = trigger_time * 10.0f` -> 9 and `coast * 0.1f > trigger * 2` are
equivalent below the mount's speed cap (that branch always returns); replaced by the inverted test. Two width mutants
(`v * v` rounded inside `disc`; pick_target's weight rounded) gave 0 differences and were dropped: an open risk, covered
only by the host tests and the assembly reading above.

## Code lines

- C++ ported: about 1,270 code lines (the unit's 1,305 less includes, defines, the three globals and the four
  console_command objects).
- Rust: `tiger.rs`, about 1,500 code lines with the layout mirror, the 70 shim declarations and the tests.
- Glue: `rust_tiger.cpp` and the header; difftest `difftest.cpp` and the driver.

## Shared changes wanted (not made: not this module's files)

- `docs/tools.md`: an entry for `tools/rust-tiger-difftest.mjs` (the brief: new tools go there).
- `tools/rust-mutants.mjs` does not know this module; the difftest's own `--mutate` covers it.

## What the lead must run in the game

1. With the branches merged: the three x64 builds (plain, `--rust`, `--rust-check`).
2. The game agent's `tiger-fight.txt` and this module's `tiger-console.txt` and `tiger-hp.txt` (save 12), each plain
   twice (repeatable?) and plain against `--rust` with `tools/repro-run.mjs` / `tools/trace-diff.mjs`: expected
   identical. This is the only in-game test of the 23 trace-only functions. The two of this module were written
   without a run: check the log for a cutscene still playing at the first command (the headers say what to move).
3. The same on `--rust-check` with `[Debug] ExperimentalLog=1`: no `rust tiger: ... differs` line; the event count
   "pick_target group over 5 members" 0; read the NOT CALLED lines and put the 32 functions reach.md lists as never
   reached into class (a) where the scenarios reach them.
4. Step 4 above, if there is game time: `[Hybrid] Dual=` with `0x49c130 v` on the 32-bit original (SummonerFix) in
   the Tiger Rider fight.
5. The state trace does not hash the boss records (round3-plan.md: "partly"): `tiger`'s own fields show only through
   their effects (AI modes, positions, HP, the attachments). Check mode compares `tiger` for the 27 compared functions.
