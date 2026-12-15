# late_bosses: round 4 notes (2026-12-15)

Module `late_bosses` (define `RUST_LATE_BOSSES`): three late boss units, one Rust module.

| Unit | Sum.exe | Boss | Functions ported |
|---|---|---|---|
| `src/decomp/game/unnamed_evil_urath_0x4c4170.cpp` | 0x4c4170-0x4c513b | Evil Urath (species 0xb1) | 20 |
| `src/decomp/game/unnamed_luminar_0x4c8d10.cpp` | 0x4c8d10-0x4ca6f3 | Luminar (0x51), and `ai_state::predict_owner_position` | 23 |
| `src/decomp/game/unnamed_titus_0x4c20e0.cpp` | 0x4c20e0-0x4c3467 | Titus (0xc1) | 29 |

Files: `src/rust/pathfinding/src/late_bosses.rs` (the Rust), `src/decomp/modern/rust_late_bosses.cpp` (the glue),
`src/decomp/include/engine/rust/late_bosses_rust.h` (layout asserts, declarations), the rename windows in the three
units, the difftest (`tools/rust-late_bosses-difftest.mjs`, `src/rust/pathfinding/src/late_bosses/difftest.cpp`,
`difftest_root.rs`), three scenarios (`tools/repro/late_bosses-titus-console.txt`, `late_bosses-luminar-console.txt`,
`late_bosses-urath-console.txt`), queued in the round's `scen-queue` for the game agent.

Names (round 4's rule): every Rust export is `rs_late_bosses_<name>`, every shim `rs_late_bosses_cb_<name>`, the
counters `rs_late_bosses_counters`.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read; fast-forward to f1be97c; Sum.exe and hybrid-addrs.txt copied) | 06:34 |
| End of the pre-port check (D27206 committed, the three scenarios queued) | 06:44 |
| First build of the Rust (rustc, the difftest's crate root) | 06:59 |
| Difftest 0 differences (20,000 cases; 300,000 at 07:12) | 07:11 |
| `--rust` links (unresolved 0; multiply defined 0) | 07:19 |
| `--rust-check`, plain x64, `--config fixed` linked; strict sweep of the three units | 07:24-07:30 |
| Mutants: 128 of 136 on the first run (07:12-07:19); the eight missed ones caught after the world generator was widened (07:29) | 07:29 |
| End (notes, commit) | 07:36 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

**Step 1, the open functions (Observed, `src/decomp/vc6-matches.txt` and `tools/vc6-compare.mjs` with VC6_STRICT=1).**
65 of the three units' compiled functions match the original's bytes. Three do not:
- `ai_state::luminar_boss_load` 0x4c8dc0, `differs` (tagged likely);
- `luminar_frame_hook` 0x4c9000, `target` (likely): the bytes match, one relocation target differs;
- `ai_state::titus_ai_select_action` 0x4c2790, `differs` (the unit's only `unsure`).

The other `likely` tags are functions with no source text of their own: the three GameTimer constructors (not ported)
and the folded bodies `evil_urath_load_hook` (0x40acc0), `evil_urath_unload`, `titus_stage1_reset`, `titus_unload`
(0x4f13e0, `ret`), the same as the C++.

**Step 2, read against the disassembly (Observed, `tools/asm.mjs fn`, the VC6 listing).**
- `titus_ai_select_action`: all 1,535 bytes of 0x4c2790 read against the source: the target and busy tests, the
  8-second retarget, the pick masks (0, 0x80000000, 8), every timer value, the weights (0.4 / 0.4 / 0.2, 0.5 / 0.5,
  0.4 / 0.6), the stage-2 move 10 / 13 timer ladder, and stage 3's `handle` (esi) reused as the C++'s, including the -1
  that a failed paralysis pick stores (0x4c2c7d-0x4c2cf0). No behavioural difference. The remaining difference is the
  block placement the 2026-10-21e notes describe (distance 34).
- `luminar_boss_load`: the difference at +0x195 is the order of the operands of two commutative additions (the two
  squares of a length, the sum of the two lengths). No VC6 behavioural error. But see D27206 below: the 64-bit build
  differs from the original here.
- `luminar_frame_hook`: the wrong target is the operand order of the commutative product
  `luminar_throw_gravity * reported_frametime` (the binary loads luminar_throw_gravity first). No behavioural
  difference.

**The 64-bit build against the original (the clang x64 objects of the three units, Observed with llvm-objdump).**
- **D27206 (round 4, late_bosses, first numbered D27401), fixed, 64-bit build only (`MODERN_BUILD`).**
  `luminar_boss_load`: the binary adds 0.02 to the unrounded `fsqrt` (0x4c8e9f-0x4c8ec8) and adds the two unrounded
  lengths (0x4c8f52-0x4c8f68): one rounding each. VC6 drops the source's `(float)` cast and `vector3::len()`'s float
  return in the register, so its bytes match; clang honours both (`cvtsd2ss` before the `addss` / the sum), so the
  64-bit build rounded twice. Under `MODERN_BUILD` the two reaches are now computed in double and rounded once
  (Observed in the new object: `sqrtsd; addsd; cvtsd2ss`). The VC6 bytes are unchanged (vc6-compare: the same 21 match,
  1 target, 1 differ). Effect: the Luminar's melee and pickup reaches can be one unit in the last place off the old
  64-bit values; they are loaded once per fight. Commit daa56c5, its own commit before the port.
- Left open (the same kind, not fixed; Inferred from the clang objects and from VC6's handling of `(float)` casts in
  the register, the binary not disassembled at these spots; effect a last-bit difference at a boundary only):
  - `evil_urath_filter_target`'s `(float)sqrt(...) > 3.5f`, and the `(float)fabs(dy) > 7.0f` / `> 2.0f` height tests of
    `evil_urath_ai_select_action` / `luminar_beam_start`: the 64-bit build rounds before the compare, the binary
    compares the x87 value. Only a value that rounds onto the constant differs.
  - `luminar_frame_hook`: the binary keeps the z product of `p -= uvec * pickup.y` and the x difference of
    `d = p - t->pos` in registers (0x4c9079-0x4c90cb); the 64-bit build rounds every component of the vector
    temporaries (the vector3 operators). This is the vector operators' general x87 register allocation, which the
    whole code base shares (Inferred); a fix would be per call site. Effect: a last-bit difference in the carried
    character's position and the throw velocity.
- Everything else (the leaps' speeds, the tints, the timers, the knock-down and eruption distances) the Rust copies
  as the 64-bit build compiles it; the spots are in `late_bosses.rs` `maths` with host tests.

**Step 3, undefined behaviour of the original, and what the Rust builds do (Observed in the code, Inferred effect):**
- `evil_urath_ai_select_action`, `titus_ai_select_action`: `boss_target list[5]` against `boss_target_list_build`,
  which writes one entry per AI-group member (up to six): the Rust lists have six entries, the events `EV_URATH_LIST`
  / `EV_TITUS_LIST` count a sixth.
- `titus_collect_area_hits`: `titus_area_hits[5]` against a group of up to six: a sixth hit writes at `titus` +0x5ac
  (the 64-bit padding before `rock_erupt_move`; in the 32-bit original +0x5a4 is `rock_erupt_move` itself). The Rust
  writes the same address (raw pointer) and counts `EV_TITUS_AREA_HITS`.
- `luminar_choose_melee_move`: with a NaN distance no move is listed and `moves[0]` is read unset; the Rust's array
  starts at 0, the event `EV_MELEE_NO_MOVE` counts it.
- `luminar_frame_hook`: `ray._unk28`, `_unk2c`, `local_start`, `local_dir` and the hit record are never set before
  `lobj_raycast_all` (with flags 0 it reads none of them, Inferred from the decomp71 notes in levelrender.h); the Rust
  zeroes them.
- Reads through NULL alike in both languages (a crash in both): the leap target in the leap functions (navpoint_find
  finds no "$balc01_0N" / "$temple_0N" / "$balc02_0N"), `evil_urath_filter_target`'s handle before its NULL test,
  `titus_cast_special`'s current move, `titus_rock_erupt_damage`'s living_from_handle results, Luminar's teleport-in
  `cur_move`, `charinfo_find_move`'s 0x8d / 0x93 results.
- The move pointer passed as `play_move`'s int: the 64-bit build truncates it to its low 32 bits; the Rust passes the
  same truncated value.
- No loop that cannot end: `luminar_teleport_out`'s `rand() & 7` retry ends because the list holds at least one
  entry there; the living and party lists are circular in the game.

**Step 4 (dual calls against the original in the game): request to the lead, and strikes.**
- **Request, not possible yet:** `titus_ai_select_action` 0x4c2790 (tagged unsure, does not byte-match) on test save
  21. No save reaches it: the game agent found (2026-12-15) that `late_bosses-titus-console.txt` does not start the
  fight (Titus's character type becomes 4 after the intro, so titus_ai_frame never runs). So the module's one unsure,
  non-matching function has no check against the original; its reading against the disassembly (step 2) and the
  difftest against the C++ are all it has. **The top open risk of this module.** Once a way into the fight exists:
  its state is `titus` (0x248b3a8-0x248b957), the move pointers and the rand state; it calls
  `boss_target_list_build`, `boss_target_list_pick` and `rand_weighted_index`, whose results the checker would have
  to copy (Unknown whether it can).
- Struck: `luminar_boss_load` (the VC6 difference is the operand order of two commutative additions; the 64-bit
  difference is D27206, which a dual call of the VC6 code cannot see) and `luminar_frame_hook` (a commutative product).
- Struck: the 69 byte-matching functions (a dual call compares two copies of the same machine code).

**Step 5:** this section.

## The function ledger (72 functions; 3 GameTimer constructors and 4 console objects left in C++)

Check mode (29): both sides run in `--rust-check`, the C++ result kept. The snapshot always holds the unit's globals
(Evil Urath's 23; Luminar's 24; `titus` and the 11 move pointers); per function also the owner, `*t`, `*out`, the rand
state.
- Evil Urath (10): `evil_urath_pick_teleport_point` (rand), `evil_urath_filter_target` (`*t`),
  `boss_target_list_find_b`, `evil_urath_load_hook`, `evil_urath_unload`, `evil_urath_boss_load` (+ owner),
  `evil_urath_find_teleports`, `evil_urath_hold_height` (+ owner), `evil_urath_check_stage`,
  `evil_urath_set_attack_timer` (rand).
- Luminar (5): `luminar_choose_melee_move` (rand), `luminar_hold_attack`, `luminar_can_switch_target`,
  `luminar_delay_next_attack`, `predict_owner_position` (`*out`; pf_find_nearest_navigable_point is the pathfinding
  module's, nested under its own guard).
- Titus (14): `titus_filter_target` (`*t`), `titus_target_list_any_within`, `titus_update_turn_lock`,
  `titus_reset_attack_timers`, `titus_reset_stage_timers`, `titus_stage1_reset`, `titus_unload`,
  `titus_init_move_tables`, `titus_check_stage` (+ owner; the call that goes idle runs the C++ alone),
  `titus_set_attack_timer` (rand), `titus_update_offense_points`, `titus_get_attack_reach` (a float result),
  `titus_get_attack_kind`, `titus_hold_attack`.

Ported, trace-only (43): the C++ alone in `--rust-check`; their tests are the difftest and the `--rust` build's state
trace against the plain build's:
- the AI modes, moves, goals, effects (set_mode, go_idle, enter_combat, turn_towards, the path, play_move, fx,
  multiplayer messages): the Evil Urath idle, frame, four leap sub-modes, select, cast; every Luminar AI member
  (select, idle, frame, melee, grab start / approach / grab / release start / release, teleport out / in, beam move
  end, beam start, beam hit); Titus's end_attack, frame, select, idle, rock eruption (3), cast_special;
- `evil_urath_leap_check_path` (pf_cells_along_segment writes pf_grid_cell_results);
- the boss loads with files or bitmaps (`luminar_boss_load` bm_load, `titus_boss_load` boss_ai_parse_table),
  `luminar_free_bitmap` (bm_release), `luminar_frame_hook` (the throw: the level ray, go_idle, play_move, find_ground);
- combat: `titus_knock_down_party` (spell_cast_execute, knock_down), `titus_collect_area_hits` (the defence roll
  writes both combat records), `titus_apply_area_hits`, `titus_rock_erupt_damage` (add_hp);
- the console: `cmd_urath_combat`, `cmd_stage`, `cmd_titus_stage`, `cmd_titus_combat`.

Left in C++: `init_evil_urath_timers`, `init_luminar_timers`, `init_titus_timers` (the compiler's GameTimer
constructors) with their static-initialiser thunks, and the four `console_command` objects (constructors). No function
with destructor locals, EH frames, virtual methods or variadic arguments (`evil_urath_find_teleports` calls sprintf:
the Rust builds the three names itself).

**Nested calls:** the compared functions call no other round-1-4 module except `distance` (vecquat, round 3),
`get_bone_world_transform` (character_instance, round 3; its out-parameters are locals or inside the snapshot),
`ai_state::is_mode` / `is_disabled_any` / `is_combat_e_or_sneak_attack` (ai, round 3, read only) and
`pf_point_is_navigable` / `pf_find_nearest_navigable_point` (pathfinding; writes `*out`, inside the snapshot). The
other way round, boss_ai's dispatchers (round 3) call this module's C names (`titus_filter_target`,
`evil_urath_filter_target` inside `boss_target_list_build`, the hold / reach / kind hooks), and ai_combat calls
`predict_owner_position`; the compared ones there run under this module's depth guard.

## Coverage (the exit rule; round 3's reach-new.md)

| Class | Functions |
|---|---|
| (a) reached by an existing scenario (`lateboss-evil_urath.txt`, save 22; the lead's plain vs `--rust` run pending) | Evil Urath 19 of 20 (all but `cmd_urath_combat`) |
| (a) reached by existing scenarios | Luminar 6: `luminar_ai_idle`, `luminar_ai_select_action`, `luminar_boss_load`, `predict_owner_position`, `luminar_frame_hook`, `luminar_free_bitmap`; Titus 6: `titus_ai_idle`, `titus_boss_load`, `titus_check_stage`, `titus_init_move_tables`, `titus_stage1_reset`, `titus_unload`. Only on trivial paths (Inferred from the game agent's observation): no target, both Luminar handles -1, the frame hook during the intro, stage 1 |
| (a) by the three new scenarios (the game agent ran each twice on plain, identical, 06:52; reach on its coverage build) | `late_bosses-urath-console.txt`: all 20 Evil Urath functions, `cmd_urath_combat` among them; `late_bosses-titus-console.txt`: `cmd_titus_stage`, `cmd_titus_combat` (8 of 29); `late_bosses-luminar-console.txt`: `cmd_stage` (7 of 23). The lead's plain vs `--rust` run is pending |
| Why the Titus and Luminar fights still do not start (the game agent, Observed in the trace dumps) | both bosses' character type is 9 during the intro and 4 after it, so the boss AI frame no longer runs (Luminar's frame hook ran 1,983 times = the intro); titus_combat sets the flag, titus_ai_idle runs, but titus_ai_frame never does. So the console commands cannot start these fights; a scenario would need another way in (Unknown) |
| (b) the difftest, a mutant of the function caught | **all 72** (136 mutants, see the check results). For the 37 Luminar and Titus functions no scenario reaches (Luminar 16, Titus 21), and for the trivial-path ones above beyond those paths, this is the only test |
| (c) unverified | none |

Limits: the difftest's mocks answer from hashes, not from game logic: it proves the two languages agree on the same
answers, not that the answers are the game's.

## Check results (Observed, 2026-12-15, in this worktree)

| Check | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 100 passed (3 new: the width tests of the leap speeds, the fall and gravity products, the eruption damage and D27206's reach, each failing if its expression were evaluated in f32; the alpha / tint clamps; the timer, pick and distance helpers) |
| `node tools/rust-late_bosses-difftest.mjs` | 0 differences: 300,000 cases each with seeds 7, 11 and 5 (about 4,100 calls per function per run), 20,000 and 100,000 more; `--hist` shows every return code reached (urath select 0 / 1 / 4 / 5, titus select 0 / 1 / 3 / 5, every attack kind -1..5, find_b -1..4) |
| `node tools/rust-late_bosses-difftest.mjs --mutate all --cases 40000` | 136 of 136 caught (72 one per function, 52 more for the branch families of the frames, select functions, leaps, the throw, the beam, the knock-down, the stage checks, the G253 and C250 branches, and 12 width mutants). The first run caught 128: the boundary mutants (HP bands, the 0.15 bite-tag test, the 0.19 reach margin, the fall product, the 0.8 knock-down chance, the stage-2 follow-up) needed worlds near their thresholds; one mutant (a bool set to 2) was a bad mutant and was replaced. `titus_ai_select_action`'s 14 again with seeds 2 and 3: 14 of 14 each; the thinnest, `frand() > 0.6f` in stage 2's disabled-target branch, by 1 case in about 580 calls each time, the retarget mask by 2 and 4 |
| `link-build --config experimental --compiler clang --arch x64 --rust` | unresolved 0; multiply defined 0; the `.addr` written |
| the same with `--rust-check` | unresolved 0; multiply defined 0; the `.addr` written |
| the same plain (no Rust; the units' windows and D27206) | unresolved 0; multiply defined 0 |
| `--config fixed` (VC6) | unresolved 0; multiply defined 0 |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --only "unnamed_(evil_urath\|luminar\|titus)" --check src/decomp/vc6-matches.txt` | 65 match, 1 wrong target, 2 differ; 65 matched before, 65 now, 0 lost |

Check-mode callees read (Observed in the source, 2026-12-15): `Character::move_finished` and `get_current_move` call
`move_playing`, which clears `cur_anim` when the move has ended (living_entity.cpp 0x461450), so the four compared
functions that call them (`evil_urath_check_stage`, `luminar_hold_attack`, `luminar_delay_next_attack`,
`titus_hold_attack`) snapshot that character (added after the first `--rust-check` link; relinked, unresolved 0);
`move_trigger_time_left` and `get_698` only read; `pf_find_nearest_navigable_point` is compared by the pathfinding
module on a copy of `pos` (rust_pathfinding.cpp) and writes only `*pos`; `lobj_raycast_all` always writes
`num_hits` and reads `hit->t` only after a hit and `stop_t` only with ray flag 4 (unnamed_lobj_raycast_0x4ae890.cpp),
so the C++'s unset ray and hit fields are never read and the Rust's zeroes change nothing.

Harness traps found on the way (the test's, not the port's): Luminar's teleport-in reads the owner's `cur_move` without
a test (the test keeps it set except for titus_update_turn_lock, which tests it); a mock that fills a C++ out-parameter
must write all of it (`matrix m` in the landing and the beam is otherwise read uninitialised by the C++ side).

## Code lines

- C++ ported: 1,766 code lines of the three units (499 + 656 + 611 non-blank, non-comment lines at f1be97c, before the
  windows; the bodies of the 72 functions are most of it).
- Rust: 2,545 code lines (`late_bosses.rs`, with the layout mirrors, the 110 shim declarations and the tests).
- Glue 619 (`rust_late_bosses.cpp`) and header 225; difftest 1,180 + 248 (driver).

## Shared changes wanted (not made: not this module's files)

- `docs/tools.md`: an entry for `tools/rust-late_bosses-difftest.mjs`.
- `src/rust/notes/coverage.md`: the classes above.
- `src/decomp/include/DECISIONS.md`: D27206 (first numbered D27401; renumbered and written at the merge, 2026-12-15).

## What the lead must run in the game

1. With the branches merged: the three x64 builds (plain, `--rust`, `--rust-check`).
2. `lateboss-evil_urath` (save 22), `lateboss-luminar` (20), `lateboss-titus` (21) plain against `--rust`.
3. The three new scenarios (`late_bosses-*-console.txt`; the game agent ran each twice on plain, identical) against
   `--rust` / `--rust-check`. They do not start the Titus or Luminar fight (above): the 37 functions stay class (b).
   The game agent's branch holds copies of the same three files (same content expected: take either at the merge).
4. The same on `--rust-check` with `[Debug] ExperimentalLog=1`: no `rust late_bosses: ... differs` line; the last
   `rust late_bosses: 5 s:` block, the NOT CALLED lines, and the four event counters at the end (expected 0).
5. D27206 (commit daa56c5, which also holds the three scenarios) is under `MODERN_BUILD`, so it reaches the 32-bit
   clang build too, which this agent did not build. It changes the 64-bit plain build in `luminar_boss_load` only: a plain-against-previous-plain difference in the
   Luminar save (20) is expected to come from there.
