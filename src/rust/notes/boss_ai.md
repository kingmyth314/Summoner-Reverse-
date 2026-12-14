# boss_ai: round 3 notes (2026-12-14)

Module `boss_ai`: the unit `src/decomp/game/boss_ai.cpp` (Sum.exe 0x4a04b0-0x4a363b), the code all bosses share: the
species switches that forward to the per-boss units (load, unload, stage check, idle and combat frame, the attack
hooks of living_combat, the anim remaps, the ride / foot anims, the dismounts), the threat tables, the boss target
list and its weighted pick, the mount handling, two random helpers, the rider sound and the level page-in. 58
compiled functions (2 not byte-matching), about 1,324 code lines.

Files: `src/rust/pathfinding/src/boss_ai.rs` (the Rust), `src/decomp/modern/rust_boss_ai.cpp` (the glue),
`src/decomp/include/engine/rust/boss_ai_rust.h` (layout asserts, the address table, declarations), the rename windows
in the unit, the difftest (`tools/rust-boss_ai-difftest.mjs`, `src/rust/pathfinding/src/boss_ai/difftest.cpp`,
`mocks.inc`, `difftest_root.rs`) and the two generators of the 171 per-boss shims and mocks (`gen-shims.mjs`,
`gen-mocks.mjs` in the same folder).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read, base c1d8f89 already an ancestor, Sum.exe copied) | 16:39 |
| End of the pre-port check | 16:41 (the reading of the two open functions; the UB list was finished while porting) |
| First build of the Rust (cargo, the game library) | 16:57 |
| `--rust` links (unresolved 0; multiply defined 0) | 17:12 (390 s of it waiting for the build lock) |
| Difftest: 0 differences in 300,000 cases | 17:09 |
| Mutants 63 of 63, notes | 17:30 |
| End (all builds, the last waiting 37 minutes for the lock) | 17:58 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

**Open functions (Observed, 2026-12-14).** Of the unit's 58 compiled functions in `vc6-matches.txt`, 56 match and two
differ, the two tagged `likely`: `boss_ai_unload` 0x4a04d0 and `boss_move_in_range_dispatch` 0x4a0ea0. No `unsure`.

**Read against the disassembly (`node tools/asm.mjs fn`, the jump tables decoded from the raw bytes with a small PE
reader, Observed):**
- 0x4a04d0 `boss_ai_unload`: `species - 0x51`, bound 0x78, byte table 0x4a0578 / dword table 0x4a053c. Species to
  target: 0x51 luminar_free_bitmap, 0x57 tiger_unload, 0x58 phoenix_unload, 0x59 serpent_unload, 0x5a ghost_unload,
  0x93 tentacle_beast_unload, 0xac giant_salamanka_free_bitmap, 0xc9 evil_joseph_unload, and 0xb1, 0xb7, 0xb8, 0xc1,
  0xc4, 0xc5 to `empty_function` (the folded evil_urath / murod / murod_oni / titus / pyrul / machival unloads), 107
  other values to the `ret`. Every case is a tail jump with ECX unchanged. Same as the C++; the difference is layout.
- 0x4a0ea0 `boss_move_in_range_dispatch`: table 0x4a100c / 0x4a0fd8. 0x51 and 0xb7 share the radius block, 0x57 tiger,
  0x58 boss_move_target_in_range(phoenix_cur_attack 0x2452920), 0x59 serpent, 0x5a (ghost_cur_move 0x2480810), 0x93
  tentacle, 0xac giant salamanka, 0xb8 (murod_oni_current_move 0x248c2dc), 0xc1 (titus_current_move 0x248b90c), 0xc4
  (pyrul_cur_move 0x2480290), 0xc5 (machival_current_move 0x248b30c), 0xc9 (evil_joseph_current_move 0x248bc8c); Evil
  Urath (0xb1) falls to `xor eax, eax`. The radius block: `attack_radius` stored to the stack before the call, then
  `fld r; fcomp st(1); fnstsw; test ah, 0x41; jne false`: true only when r > distance (C0 and C3 clear), false for
  equal and for NaN, as the C++'s `r > d`. The x87 order is a single compare: no rounding question.
- The float expressions of the byte-matching functions were read in the clang x64 object instead (below, Traps).

**C++ fixes:** none needed (no D number taken).

**Undefined behaviour of the original, and what the Rust builds do (Observed in the code, Inferred for the effect):**
- `rand_weighted_index`'s `float cum[10]` has no bound: n > 10 writes past it. The Rust needs no array (it recomputes
  the same running f32 sums in the same order in the second pass), so it overruns nothing; an event counter counts
  n > 10 (`rand_weighted_index n > 10`). Its one caller in the scenarios (the serpent) passes a constant count
  (Inferred: 4 calls in combat-serpent).
- `serpent_part_busy[serpent_part_index(c)]` and `serpent_part_move[...]` (3 entries): the index is not bounded by the
  C++; `serpent_part_index` returns 0..`serpent_num_extra_parts`. The Rust reads the same address through a raw pointer
  and counts an index >= 3 (event counter).
- `boss_mount_pick_flee_point`: `pf_point_lists[info->size][layer]` is not bounded; the Rust reads the same address
  and counts a size outside 0..2 or a layer outside 0..19.
- `boss_get_attack_move_id` reads `->variation` through the current-move pointers without a test (a NULL pointer
  crashes both languages alike); `charinfo_boss_height` / `_radius` index the size tables by `info->size` unbounded
  (raw pointer in Rust).
- `boss_target_list_build` writes one entry per AI-group member (up to 6) or per party record into the caller's list,
  unbounded (the phoenix and ghost_rider modules found the callers' arrays of 5; their notes). The Rust writes through
  the same raw pointer.
- `boss_target_list_pick` reads `list[pick].character->handle` without a test; a pick lands on an entry without a
  character only when the first entry has none and the roll is exactly 0 (Inferred). Both languages alike.
- `boss_turn_rate_override` follows `get_rider` up the chain without a bound; a cycle would not end in either
  language (the game's mount links are one level, Inferred).
- `ai_target_query` in `boss_target_list_build`: the C++ leaves its two padding words uninitialised; the Rust zeroes
  them. `ai_score_target` reads neither (Observed in the ai_think unit).
- No loop that cannot end otherwise: the living and party lists are circular in the game.

**Step 4 (dual calls against the original in the game): a request to the lead, not done by this agent** (no game
runs allowed). The checker (`[Hybrid] Dual=`, docs/tools.md) copies `.data`/`.bss` (the living-entity pool and every
boss state object are there), the caller's stack and the rand state:
- `0x4a0ea0 b` `boss_move_in_range_dispatch` (the `likely` Luminar / Murod radius block is the one worth a dual
  call; it reads the character, the char_info and the boss state, calls distance_between_edges and the per-boss reach
  tests, all read-only). Saves: `testsaves/18-murod.sav` (the Murod branch) and `testsaves/20-luminar.sav` (Luminar);
  reach.md has it in the rider fights (260 calls), so `testsaves/04-undead-rider.sav` covers the table's other cases.
- `0x4a04d0` `boss_ai_unload`: **struck**. Its Luminar and Giant Salamanka cases free a bitmap (the bitmap system's
  heap, which the checker does not copy: "functions that ... free memory must not be listed"), the others tail-jump
  into unloads that run once per level end; the jump table was read byte for byte above.

## The function ledger (58 compiled functions, plus the 2 static-initialiser entries)

Check mode (37): both sides run in `--rust-check` (Rust first), the C++ result kept. The snapshot per function:

| Function | Snapshot (beyond the return value) |
|---|---|
| boss_move_target_in_range | boss, target |
| boss_move_in_range_dispatch, boss_hook_dispatch_51_c1 | every boss state, boss, target |
| boss_attack_stuns_dispatch, boss_attack_knocks_down_dispatch, boss_stage_attack_enabled_dispatch, boss_get_attack_move_id | every boss state |
| boss_get_threat_table, species_is_boss, charinfo_boss_height, charinfo_boss_radius, charinfo_index_from_species, character_target_point_count, boss_species_mounted_stage, species_is_boss_b, character_is_serpent_part, character_is_not_boss, character_uses_pathfinding, boss_threat_find | none (pure: reads only) |
| boss_threat_decay, boss_threat_add | the owner's threat table |
| boss_anim_remap_in, boss_anim_remap_out | the four riders' states, the blend set |
| boss_turn_rate_override | the owner |
| boss_mount_pick_flee_point | `*out` |
| boss_script_hook_stub | the character |
| boss_dismount_dispatch, rider_unlink_mount | rider, mount (and the riders' states for the dismount) |
| boss_clear_current_move | every boss state (the move pointers, the serpent's slots, the tiger's spear count, the Luminar timer) |
| boss_get_move_range | `*min`, `*max`, the AI's attack_range, every boss state, the owner |
| boss_get_attack_range | `*out`, every boss state, the character |
| boss_target_filter_dispatch | `*t`, every boss state, boss, candidate |
| boss_target_list_build | the list (one entry per group member / party record), every boss state, boss |
| boss_target_list_pick | the list, the rand state |
| rand_int_range, rand_weighted_index | the rand state |
| boss_rider_sound_timer_reset | the sound timer |

"Every boss state" is the state objects tiger, serpent, phoenix, ghost, gsal, pyrul, titus, machival, evil_joseph,
murod_oni, plus evil_urath_current_move, murod_threat_table, evil_urath_threat_table and luminar_attack_timer (about
14 KB; `RG_SNAP_BYTES` raised to 64 KB in the glue). The per-boss callees of the check-mode functions were read in
their units (2026-12-14) and write nothing but these (the remaps: their state's slots; the dismounts: rider and
mount; the filters: the record's flags; the tests: nothing); the snapshot holds the boss states anyway where the
calls are few, so a callee that writes after all shows up as a difference instead of a silent double write.

Ported, trace-only (20): the C++ alone in `--rust-check`; their tests are the difftest and the `--rust` build's state
trace against the plain build's:
- the per-boss dispatchers of every boss unit (AI modes, paths, spawns, sounds, table parses): `boss_ai_unload`,
  `boss_ai_load`, `boss_ai_check_stage`, `boss_ai_idle_dispatch`, `boss_ai_frame`;
- spells, missiles, damage, effects: `boss_cast_special_dispatch`, `boss_attack_trigger_dispatch`,
  `boss_counter_hit_dispatch`, `boss_attack_test_dispatch`, `boss_attack_resolve_dispatch`, `serpent_part_on_hit`;
- the mount: `boss_ensure_mount` (living_entity_create), `boss_release_mount` (a move goal);
- anim sets and hooks: `boss_set_ride_anims`, `boss_set_foot_anims`, `boss_ai_do_frame_hook`,
  `boss_move_trigger_dispatch` (move_trigger_mark);
- sound and loading: `boss_rider_random_sound`, `level_preload_effects`, `level_page_in_characters`.

Left in C++ (1 + 2): `boss_ai_parse_table` (0x4a1790: a `File` and a `TextFile` local with destructors, the EH frame;
the brief's rule), and the static initialiser of `boss_rider_sound_timer` (0x4a04b0 / 0x4a04c0, compiler-generated).

**Nested calls (the brief's point on other modules).** The check-mode functions call into other modules of rounds
1-3 by their C names: the riders' anim remaps and dismounts (phoenix, ghost_rider, serpent, tiger), their evaluate
/ filter functions, `ai_score_target` (ai_think, check mode there: it writes only its query, on the calling side's
stack), the Giant Salamanka's and the small bosses' read-only tests (small_bosses). Each runs once per side; a module
that compares inside one side restores what it changed. Everything they can write is in this module's snapshot (the
boss state objects, the characters, the list), so the two sides start from the same world. The other way round:
ai_think's `think()`, combat and the AI units reach the trace-only dispatchers and the check-mode helpers here; an
outer snapshot of theirs has to hold what those write (the boss states, the characters).

## Traps found (Observed, 2026-12-14, in the clang x64 object of the unit)

- `boss_threat_decay`: `t0 - ft * t0 * 0.1f` compiles as `t0 + (ft * t0) * -0.1f` in f64 (the same value), the
  constant 0.1f widened; `(1.0f / 60.0f)` is folded **in double** (-1.6666666666666666E-2 in `.rdata`), not the float
  quotient; the frame time is reloaded after the first store (aliasing), which the Rust does too.
- `boss_target_list_pick`: `sum -= t1 + t0` (`cvtps2pd`, `addsd`, `subsd`, `cvtsd2ss`), `sum * 0.1f + 2.0f` and
  `w - (t0 * 3.0f + t1)` in f64 rounded at the store; the x1.2 is one `mulss`, the sums and the divisions single f32
  operations (the division is vectorised, the same per element).
- `rand_int_range`: `cvtsi2sd` of `hi - lo` straight to double (not through float), `mulsd`, `cvttsd2si`.
- `boss_mount_pick_flee_point`: `d` is a vector2 built with `subps` (two f32 subtractions); its length goes through
  the out-of-line `vector2::len_sq` (a shim; the vecquat module's function, by its C name).
- `character_target_point_count`: `num_target_points` is a short.
- `boss_get_move_range` reads `*max` back for `attack_range` after storing `*min` (they may alias); the difftest
  passes the same float for both in half the cases.
- Bools returned by the per-boss tests are 0 / 1; `tiger_move_in_range` and `giant_salamanka_target_in_reach` return
  int and are tested `!= 0`.

## Check results

All Observed on 2026-12-14, in this worktree (filled in below as they finished).

| Check | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 60 passed (3 new: the decay, the weights and the int range, each failing if its expression were evaluated in f32) |
| `link-build --config experimental --compiler clang --arch x64 --rust` | unresolved 0; multiply defined 0; no new warning in the unit or the glue |
| the same with `--rust-check` | unresolved 0; multiply defined 0 (17:54, after 2,207 s waiting for the lock) |
| the same without `--rust` | unresolved 0; multiply defined 0 |
| `--config fixed` (VC6) | unresolved 0; multiply defined 0 |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --only boss_ai --check src/decomp/vc6-matches.txt` | 56 match, 2 differ (the two above), 0 lost; the `#undef ai_state` between boss_turn_rate_override's signature and its `{` did not lose it |
| `node tools/rust-boss_ai-difftest.mjs --cases 300000` | 0 differences (all 57 functions, about 5,260 cases each) |
| `node tools/rust-boss_ai-difftest.mjs --mutate all` | 63 of 63 caught (57 one per function, 6 width mutants). The first run caught 58: five needed a world change, not more cases: ties for the `>` / `<=` boundary mutants (distances, radii and ranges on a 0.5 grid half the time, integer graph points, a quarter of the rolls exactly 0 / 1/4 / 1/2 / 3/4, integer weights), the tiger / serpent in their turning stage for boss_turn_rate_override, and ranges up to 1e9 for rand_int_range's width mutant |

No game run (the brief): the check mode's numbers and the state trace are the lead's to take.

## Coverage (the brief's exit rule; reach.md, read 16:40)

| Class | Functions |
|---|---|
| (a) reached by an existing scenario (reach.md, C++ build; the lead's plain vs `--rust` run pending) | 56: every ported function but `character_is_not_boss`. Thin ones: `rand_int_range` (2 calls, walk-masad), `charinfo_index_from_species` (2), `boss_mount_pick_flee_point` (2, phoenix-porter-console and rider-console), `rand_weighted_index` (4, combat-serpent), `boss_script_hook_stub` (6), `boss_set_ride_anims` (7), `boss_dismount_dispatch` / `boss_set_foot_anims` (8). `boss_ai_unload`, `boss_rider_sound_timer_reset` and the two level functions run at level loads (localize-levels, camera-modes) |
| (b) the difftest, a mutant of the function caught | all 57 (57 mutants plus 6 width mutants); `character_is_not_boss` (no caller reached in 49 runs) has only this |
| (c) unverified | none |

Caveat (reach.md's, Observed by the lead): the five Phoenix-save scenarios and combat-serpent differed between the
coverage build and plain; counts from those are Inferred for the plain game. Several functions here are reached only
by them (`boss_dismount_dispatch`, `boss_set_ride_anims`, `boss_script_hook_stub`, `character_is_serpent_part`).

Limits: the difftest's mocks answer from hashes, not from game logic: it proves the two languages agree on the same
answers (including every call into another unit, in order, with its arguments), not that the answers are the
game's. A counter shows a call, not the branch: the species switches have up to 14 cases each, and the scenarios
fight four riders; Luminar, Titus, Pyrul, Murod, Machival, Evil Urath and Evil Joseph's branches run in the
difftest only (Inferred from reach.md, whose fights are the riders, the golems and the salamanka).

## Code lines

- C++ ported: about 1,200 code lines (the unit's 1,324 less boss_ai_parse_table's 59 and the includes and comments
  around the functions).
- Rust: about 1,750 code lines (`boss_ai.rs`: the layouts, 196 shim declarations, the tests).
- Glue: about 670 (`rust_boss_ai.cpp`, of them 171 generated shims) and the header's 190; difftest 690 + 171 mocks +
  160 (driver).

## Shared changes wanted (not made: not this module's files)

- `docs/tools.md`: an entry for `tools/rust-boss_ai-difftest.mjs`.
- `tools/rust-mutants.mjs` does not know this module; the difftest's own `--mutate` covers it.

## What the lead must run in the game

1. With the branches merged: the three x64 builds (plain, `--rust`, `--rust-check`).
2. The rider scenarios (undead-rider, rider-stages, rider-console, camera-rider, combat-phoenix, phoenix-stages,
   phoenix-console, phoenix-porter-*, combat-serpent), combat-golems, combat-skills, khosani-lab, walk-masad and
   localize-levels, plain against `--rust` (trace-diff): expected identical. This is the only in-game test of the 20
   trace-only functions.
3. The same on `--rust-check` with `[Debug] ExperimentalLog=1`: no `rust boss_ai: ... differs` line; the three
   `events:` counters 0; read the `(c)` / `(t)` per-function lines and the NOT CALLED lines.
4. Step 4 above: `[Hybrid] Dual=` with `0x4a0ea0 b` on the 32-bit original (SummonerFix) in the Murod and Luminar
   fights.
