# ghost_rider: round 1 notes (2026-12-13)

Module `ghost_rider`: the unit `src/decomp/game/unnamed_ghost_rider_0x4b9e70.cpp` (Sum.exe 0x4b9e70-0x4bbe77), the
Ghost (Undead) Rider boss: its AI (stages, target and move choice, wandering, the minion summons), its animation
sets, the mount handling and four console commands. 979 code lines, 49 tagged entries, 3 `likely`, 0 `unsure`.

Files: `src/rust/pathfinding/src/ghost_rider.rs` (the Rust), `src/decomp/modern/rust_ghost_rider.cpp` (the glue),
`src/decomp/include/engine/rust/ghost_rider_rust.h` (layout asserts, declarations), the rename windows in the unit.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read) | 11:59 |
| End of the pre-port check | 12:08 |
| First build of the Rust (cargo, the game library) | 12:21 |
| End (builds, checks, notes, commit) | 12:31 |

Build times with the other agents building at once: x64 `--rust` 3 min 36 s and `--rust-check` 3 min 11 s (full recompiles: the define set changed), the plain x64 build 1 min 59 s at the start, `--config fixed` (VC6) 1 min 4 s, the strict sweep 1 min 27 s, `node tools/check.mjs` 1 min 26 s; about 1 min 40 s is the usual full x64 build alone.

## Pre-port check (rust-port.md "Before porting a module", steps 1-3 and 5)

**Open functions (Observed, 2026-12-13).** Of the unit's 39 compiled functions in `vc6-matches.txt`, 38 match and one
differs: `ghost_anim_remap_in` 0x4bb610. The three `likely` tags:
- `init_ghost_timers` 0x4ba080: the compiler's initialiser for the GameTimers of `ghost`; there is no source text to
  check, and the port does not touch it (static initialisers stay C++).
- `ghost_script_hook`: folded into `empty_function` 0x4f13e0 in Sum.exe; the body is empty. Nothing to check.
- `ghost_anim_remap_in` 0x4bb610 (the one that differs): read against `tools/asm.mjs fn 0x4bb610`. The listing has
  the same control flow and the same stores as the C++: the mount from `character_get_mount`, `ready` from the
  rider's flags (+0x320 & 1, CF_COMBAT_READY), the count stored to 0x2480320, then per entry a compare with the
  mount's +0x5ac (anim_stand), +0x5bc (anim_walk), +0x5c0 (anim_run); the kind (3 or 0, 4, 5) to 0x2480324 + 4i and
  the weight to 0x248032c + 4i in each matching branch only, nothing for other anims. The difference is the register
  rotation the tag already names (D22100). No behavioural difference.

**C++ fixes:** none needed (no D number taken).

**Undefined behaviour of the original, and what the Rust builds do (Observed in the code, Inferred for the effect):**
- `ghost_choose_attack`'s `boss_target list[5]` (stack) against `boss_target_list_build`, which writes one entry per
  member of cur_character's AI group that passes, up to `members[6]`. A group of six candidates would overflow the C++
  stack array. The Rust gives the list six entries, so a sixth candidate lands inside the Rust's own array instead of
  on whatever follows it on the stack. Not seen in the game (a party is at most Joseph, two companions and a summon;
  Inferred).
- `ghost_anim_remap_in` / `_out`: the index runs to `set->count` / `ghost_remap_count`, not bounded by the two
  `remap_kind` slots (a count above 2 would write into `remap_weight` and on). The blend set has two entries, so the
  count is at most 2 (Inferred). The Rust keeps the unbounded raw-pointer index, as the C++.
- `ghost_point_in_attack_cone`: `offense_points[move->offense_point]` is not bounded (the table parser's
  `atoi(name) - 1`; a bad table gives -1 or 10+). Kept unbounded in the Rust. A NULL move (`ghost_cur_move` NULL in
  `ghost_attack_test`) would crash both sides alike.
- `ghost_find_floor_below`: `level_layer_ground[layer]` is not bounded (20 entries). Kept.
- No uninitialised read that decides anything: `p` in `ghost_choose_move_target` is only used after the loop found a
  point; `old_a` / `old_b` of the weapon swap are written by `character_equip_item` (the Rust starts them at NULL);
  the lobj ray's other fields are written by `lobj_raycast` before it reads them (the Rust zeroes the ray).
- No loop that cannot end: every loop is bounded (8 or 10 tries, two minions, the offense points, the AI group) or
  walks the living list, which the game keeps circular.

**Step 4 (dual calls against the original in the game) was not done this round** (the round's rule).

## The function ledger (39 compiled functions plus 10 static-initialiser entries)

Check mode (13): run both sides in `--rust-check`, the C++ result kept:
`ghost_find_rider`, `ghost_find_floor_below`, `ghost_init_move_ptrs`, `ghost_unload`, `ghost_script_hook`,
`ghost_update_attack_points`, `ghost_anim_remap_in`, `ghost_anim_remap_out`, `ghost_dismount`, `ghost_target_flags`,
`ghost_is_own_move`, `ghost_point_in_attack_cone`, `ghost_minions_deactivate`.

Ported, trace-only (26): the C++ alone in `--rust-check`; their test is the `--rust` build's state trace against the
plain build's:
- they draw random numbers: `ghost_timer_set_random`, `ghost_timer2_set_random`, `ghost_choose_attack` (frand,
  boss_target_list_pick, SetRandomTimeout), `ghost_choose_move_target` (frand, frand_range, random_direction),
  `ghost_wander_start` (random_direction), `ghost_attack_test` (the simulated defence roll's frand);
- they change the world: `ghost_rider_boss_load` (creates the six minions, swaps the weapon), `ghost_seat_rider`
  (sound), `ghost_ai_idle`, `ghost_wander_update`, `ghost_ai_frame` (AI modes, paths, combat moves),
  `ghost_update_stage`, `ghost_set_stage1_anims`, `ghost_setup_anims`, `ghost_setup_anims_unmounted`,
  `ghost_set_foot_anims`, `ghost_set_ride_anims` (boss_ensure_mount can create a mount, boss_release_mount, the
  instance's anim lists), `ghost_cast_special`, `ghost_fire_attack` (spells), `ghost_resolve_hit` (damage),
  `ghost_revive_minions` (resurrection), `ghost_set_solo` (unlinks and deletes the mount);
- the console commands `cmd_ghost_stage` (consumes the console's argument parser), `cmd_ghost_unlink`,
  `cmd_ghost_combat`, `cmd_ghost_solo`.

Left in C++ (10 entries): the four console_command objects' thunks and constructors (0x4b9e70 / 0x4b9e80, 0x4b9ed0 /
0x4b9ee0, 0x4b9f90 / 0x4b9fa0, 0x4ba020 / 0x4ba030) and `init_ghost_timers` (0x4ba070 / 0x4ba080): static
initialisers and constructors, run once at start.

## How the C++ side is wired (for the lead)

- **Rename windows**, as `pathfinding.cpp`: each function sits in `#ifdef RUST_GHOST_RIDER #define name cpp_name
  #endif ... #undef`, above its `// 0xADDR` comment (so the sweep still finds it). The bodies call the public names,
  so a trace-only C++ parent in check mode still reaches the check-mode helpers through the glue (that is how
  `ghost_update_attack_points`, `ghost_point_in_attack_cone`, `ghost_find_floor_below` and `ghost_target_flags` get
  compared calls).
- **The eight ai_state members** cannot be renamed in `ai_state` (ai.h is shared). Their windows also
  `#define ai_state ai_state_gr_cpp`: the C++ bodies become members of `struct ai_state_gr_cpp : ai_state` (no data,
  declared in `ghost_rider_rust.h`), and the glue defines the real `ai_state::ghost_*` members, calling the C++ as
  `static_cast<ai_state_gr_cpp *>(this)->cpp_ghost_*()`. ai_state has no virtual functions and is not final.
- Shims are named `rs_cb_gr_*` so they cannot clash with other modules' `rs_cb_*` at the merge.
- The Rust reads Character, ai_state, living_combat, ai_group, char_info and character_instance by byte offsets
  (taken from a compile of the 64-bit headers on 2026-12-13); `ghost_rider_rust.h` asserts every one of them under
  `_WIN64`, so a layout change breaks the build instead of the game.

## Traps found (Observed, 2026-12-13, in the clang x64 object of the unit)

- `ghost_timer_set_random` / `ghost_timer2_set_random`: `frand() * (max - min)` is a double product (`cvtss2sd`,
  `cvtsi2sd`, `mulsd`) truncated with `cvttsd2si`. In f32 the product k/32768 * 20000 rounds before the truncation;
  the cargo test finds such a k.
- `ghost_wander_start`: the inline `len_sq()` of `d` is compared with 49 in double, never rounded to float (`ucomisd`
  against the double 49.0).
- `ghost_point_in_attack_cone`: the dot product is compared in double against the widened `cos_max_angle`
  (`ucomisd`), unrounded; a NaN dot passes the test (`setbe`), as `if (dot < cos) return false` does in C.
- `ghost_find_floor_below`: the hit height is computed in double and rounded to float before the compare.
- The rest is one f32 operation per stored value: the vector operators round each component (`addps` / `mulps`
  on two lanes plus `addss` / `mulss` on the third).

## The rand state (a limit of this round)

**Update 2026-12-13 (helpers.md):** the accessor now exists (modern/repro_rand.h: state, call count and the trace's rand log length). Five of the six functions below are compared since: the two timer helpers, ghost_choose_attack (with the owner's Character and the pfgeom globals in the snapshot), ghost_choose_move_target (pfgeom globals), ghost_attack_test (the combat records of the attacker, the AI group and their opponents). ghost_wander_start stays trace-only (path_find_new writes the node pool and the AI path). Check mode: 18 compared, 21 trace-only. The text below is the state before.

The 64-bit build's `rand` (`modern/repro.cpp`) keeps its state in a `static thread_local` with no accessor, and that
file is not this module's. So the glue cannot save and restore the rand state around the Rust side, and every function
that can draw a random number is trace-only (the lead's brief asked for that too). A shared change the lead could make
at the merge: export `repro_rand_get()` / `repro_rand_set(unsigned)` from `repro.cpp`; then `ghost_choose_attack`,
`ghost_choose_move_target`, the timer helpers and `ghost_attack_test` could get check mode (their other state: `ghost`,
the owner's `combat.state` / `combat.hits`, the pfgeom globals of `pf_point_is_navigable`).

(Not used, noted for the lead: the state can also be recovered from three outputs, because the generator is the
CRT's LCG and bit 31 never reaches an output; that costs 2^16 steps and three draws per call, and leaves bit 31 of the
traced state unknown.)

## Out-of-game test

No `tools/rust-ghost_rider-difftest.mjs`: the unit is AI glue over C++ objects (characters, AI states, timers, the
level's objects), and its own arithmetic is the four expressions above. Those are `maths::*` in `ghost_rider.rs`,
checked by `cargo test` (3 tests, including one that fails if the timer product were evaluated in f32). Everything
else is checked in the game: the check mode for the 13 helpers, the state trace for the rest.

*Added later on 2026-12-13 (the coverage work, `src/rust/notes/coverage.md`):* there is now
`tools/rust-ghost_rider-difftest.mjs`, for 21 of the 39 functions (those that draw no random number and need no AI
state, navigation mesh or level geometry) on stand-ins with logging mocks: 0 differences in 300,000 cases, and a
one-line mutant of each of the 21 caught. Two new scenarios (`rider-stages`, `rider-console`) and the round's own ran
38 of the 39 in Rust with identical traces; `ghost_script_hook` (empty) is covered by the difftest only.

## Check results

All Observed on 2026-12-13, in this worktree:

| Check | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 20 passed (3 new: the timer product, the floor height and distance test, the cone angle) |
| `link-build --config experimental --compiler clang --arch x64` | unresolved 0; multiply defined 0; no `rs_ghost` / `rs_cb_gr` symbol in the map |
| the same with `--rust` | unresolved 0; multiply defined 0 |
| the same with `--rust-check` | unresolved 0; multiply defined 0 |
| `--config fixed` (VC6) | unresolved 0; multiply defined 0 |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --check src/decomp/vc6-matches.txt` | 5,618 matched, 0 lost |
| `node tools/check.mjs` | 0 errors, 0 warnings |
| clang warnings in the unit and the glue (all three x64 builds) | 0 |

No game run (the game was reserved for another agent): the check mode's numbers and the state trace are the lead's to
take (below). Unknown until then: whether any check-mode function differs in the game, and whether the --rust trace
equals the plain one.

## Code lines

- C++ ported: 931 code lines (the 39 function bodies with their signatures; the unit has 979, the rest are includes,
  defines, globals and the four console_command objects).
- Rust: 1,385 code lines (`ghost_rider.rs`, 1,552 lines in all, with the layout mirrors, the 100-odd shim
  declarations and the tests).
- Glue: 559 (`rust_ghost_rider.cpp`) and 131 (`ghost_rider_rust.h`).

## What the lead must run in the game (Not run by this agent: the game was reserved for another agent)

1. With the branches merged, in the main checkout (it has `build/hybrid-all/hybrid-addrs.txt`, for the `.addr`):
   `node tools/link-build.mjs --config experimental --compiler clang --arch x64` and the same with `--rust` and with
   `--rust-check`; copy the three exes with their `.addr`, `.fixes` and `.map` into the 64-bit test folder.
2. The main test: `node tools/repro-run.mjs --save testsaves/04-undead-rider.sav --script tools/repro/undead-rider.txt
   --out <A> --exe Sum-exp-clang-x64.exe`, then the same with `Sum-exp-clang-x64-rust.exe` into `<B>`, then
   `node tools/trace-diff.mjs <A> <B>`: expected identical over the 6,000 frames. This is the only test of the 26
   trace-only functions.
3. `--rust-check` on the same scenario with `[Debug] ExperimentalLog=1`: in `experimental.log`, expect no
   `rust ghost_rider: ... differs` line, and read the last `rust ghost_rider: 5 s:` block. In this build the
   trace-only functions show only C++ counts (`(t)`), the check-mode ones Rust / C++ / differences (`(c)`).
   Expected callers in that fight: `ghost_update_attack_points`, `ghost_target_flags`, `ghost_is_own_move`,
   `ghost_point_in_attack_cone`, `ghost_anim_remap_in` / `_out` (while mounted), `ghost_find_floor_below` (only when a
   summon point is nearer than 4 to the target). `ghost_init_move_ptrs` / `ghost_unload` run at the level load and
   exit, `ghost_dismount` / `ghost_minions_deactivate` / `ghost_find_rider` only from level scripts or console
   commands, `ghost_script_hook` from the boss script hook. A `NOT CALLED` line lists the rest.
4. The check build's own state trace is comparable with the plain build's (nothing in it changes the game: the
   compared functions draw no random numbers and their state is restored before the C++ runs).

## Stage 3 after Ghost-Dismount: the original does the same (round 2 side job, 2026-12-13)

**Question** (from coverage.md, scenario RS): after the Ghost-Dismount cutscene the rider stayed at stage 2 down to
`npchp 0.25`, because `ghost_set_foot_anims` forces `ghost_target_stage = 2`. Is that the original's behaviour or a
decompilation error?

**Answer: the original does the same** (Observed in Sum.exe's code; not run in the original game).
- The four functions involved byte-match in `src/decomp/vc6-matches.txt`: `ghost_update_stage` 0x4bb4c0,
  `ghost_set_foot_anims` 0x4bb720, `ghost_set_ride_anims` 0x4bb870, `ghost_set_solo` 0x4bbd80 (all `match`).
- The disassembly (`node tools/asm.mjs fn 0x4bb720`) ends with `mov eax, 2` and the stores to 0x2480310
  (`ghost_stage`) and 0x2480314 (`ghost_target_stage`). `ghost_update_stage` (`fn 0x4bb4c0`) first loads 0x2480314;
  when it is not 0 and equals 0x2480310 it jumps to the exit (0x4bb605) before the HP test at 0x4bb53f.
- Every write to 0x2480314 in game code (`node tools/asm.mjs grep "0x2480314"`, and the same for any 0x24803xx
  operand, so no pointer to it is formed): `cmd_ghost_stage` (console), `ghost_rider_boss_load` (0 or 3, once per
  level), `ghost_update_stage` (back to 0 only for a value outside 1-3), `ghost_set_foot_anims` (2),
  `ghost_set_ride_anims` (1), `ghost_set_solo` (3; called by the Jadetemple level script and the console). The array
  writes of `ghost_anim_remap_in` start at 0x2480324, above it. So in Rand_ForestNite1, once
  `boss_set_foot_anims` has run (its only caller is `script_entry_start`, 0x4dd1bc, on a PLAY_ACTION after a
  DISMOUNT_ANIM action of a type-9 character), nothing but a mount action, the console or a new level changes the
  target stage again. The HP-driven stage 3 (below 30 %) cannot come.
- That the Ghost-Dismount cutscene does run `ghost_set_foot_anims` was Observed in the 64-bit build (coverage.md,
  RS: 967 calls). It is Inferred, not Observed, for the original exe; its script code is the same byte-matched
  `script_entry_start` path.

So this is game behaviour, not a decompilation error. Whether it is a bug (the stage 3 summons and the on-foot fight
of the Rand_ForestNite1 encounter never happen) is Unknown: Volition may have meant the forest fight to end at stage 2
(the rider escapes at 0 HP there; stage 3 on foot is how the Liangshan and Jadetemple fights start). It is not in
`docs/sum-exe/game-bugs.md`: a bug goes there only once confirmed in the original game too.
