# pyrul_machival: round 4 notes (2026-12-15)

Module `pyrul_machival` (define `RUST_PYRUL_MACHIVAL`): two late-boss units, one Rust module.

| Unit | Sum.exe | Boss | Functions ported |
|---|---|---|---|
| `src/decomp/game/unnamed_pyrul_0x4b87c0.cpp` | 0x4b87c0-0x4b9e62 | Pyrul (species 0xc4) | 25 |
| `src/decomp/game/unnamed_machival_0x4c0c40.cpp` | 0x4c0c40-0x4c20d8 | Machival (species 0xc5) | 27 |

Files: `src/rust/pathfinding/src/pyrul_machival.rs` (the Rust), `src/decomp/modern/rust_pyrul_machival.cpp` (the glue),
`src/decomp/include/engine/rust/pyrul_machival_rust.h` (layout asserts, declarations), the rename windows in the two
units, the difftest (`tools/rust-pyrul_machival-difftest.mjs`, `src/rust/pathfinding/src/pyrul_machival/difftest.cpp`,
`difftest_root.rs`), two scenarios (`tools/repro/pyrul_machival-pyrul-console.txt`,
`tools/repro/pyrul_machival-machival-teleport.txt`, both queued for the game agent).

Names (round 4's rule): every Rust export is `rs_pyrul_machival_<function>`, every shim `pyrul_machival_cb_*`, the
counters `rs_pyrul_machival_counters`.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read; base fast-forwarded to f1be97c; Sum.exe and hybrid-addrs.txt copied) | 06:34 |
| End of the pre-port check | 06:45 |
| First build of the Rust (cargo) | 06:55 |
| `--rust` links (unresolved 0; multiply defined 0; `.addr` written) | 07:02 |
| Strict sweep of the two units; `--config fixed` linked | 07:02, 07:03 |
| Difftest 0 differences (100,000 cases) | 07:07 |
| Plain x64 linked | 07:07 |
| Mutants, `--rust-check` | not run by the porter (it stopped at 07:11 without committing); the lead ran both at about 09:35 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

**Step 1, the open functions (Observed).** In `src/decomp/vc6-matches.txt` the Machival unit's 26 compiled functions
all `match`; the Pyrul unit's 23 compiled functions match except two, which `differ`:
- `ai_state::pyrul_choose_attack` 0x4b8da0, tagged `unsure` (D15903; the order of the timer / retarget pick blocks);
- `pyrul_fire_attack` 0x4b9670, tagged `likely`.
The other `likely` tags are on functions without code of their own: the two GameTimer constructors
(`init_pyrul_timers` 0x4b87d0, `init_machival_timers` 0x4c0c50; not ported) and the folded bodies `pyrul_stage1_reset`,
`pyrul_unload`, `machival_unload` (`empty_function` 0x4f13e0).

**Step 2, the two non-matching functions read against the disassembly (`tools/asm.mjs fn`; Observed).**
- `pyrul_choose_attack`: every call, argument and branch of the C++ is in the binary in the same order: the busy test
  (`!moving && busy` clears the combat state), the 8,000 ms retarget unless in sub-mode 0xf, `target_timer.elapsed()`
  before `pyrul_update_attack_points`, the list build, `count_attackers`; per stage the pick (mask 0, or 8 first when
  nobody attacks or `frand() < 0.3f`, with 5,000-10,000 / 20,000-30,000 ms), the retarget pick (0x80000000), the
  `pyrul_target` store before the -1 test, the special-move timers (30,000 ms), the flag 8 / flag 2 tests through
  `boss_target_list_find`, `fx_count_spells_1a_1d_4e() < 3`, the weights 0.4 / 0.4 / attackers * 0.1f (constants read:
  0x580214 = 0.1f, 0x581970 = 0.3f) and 0.5 / 0.5, the switch on `rand_weighted_index` (0 and the default the first
  move). No behavioural difference: the non-match is register and block layout (the D15903 note).
- `pyrul_fire_attack`: the jump table at 0x4b99b0 / index bytes 0x4b99c4 (decoded from Sum.exe with a byte reader):
  0x1d the wall of fire, 0x3a pushback (`disable_2f`), 0x4d / 0x4e the missiles, 0x4f the meteor storm, everything
  else returns. The wall of fire: centres, direction, `normalize_safe`, times 7.0f (0x581bf8), the cross product with
  the boss's up vector (component order checked), `normalize`, `set_from_forward_up`, `spell_place_ground_effect`, its
  result into `pyrul_ground_fx`; multiplayer: `spell_cast_execute(boss, 0x1d, -1, &pos, layer, 0, 0, 0)` and the fall
  through into the meteor storm. The missile: `pyrul_get_missile_origin`, the effect list walk (owner +0xb4, source
  +0xac against `cur_anim`), `spell_fire_missile(spell, missile, boss, target, &start, &orient)`. Same as the C++.
- **x87 / float order of the 64-bit build** (the D27200 lesson), read in the clang x64 objects of the two units
  (compiled with the build's flags, `llvm-objdump`; Observed): the cone dots of `pyrul_point_in_attack_cone` and
  `machival_offense_point_reaches` are summed `(x + y) + z` in double and compared unrounded (`ucomisd`);
  `machival_count_targets_in_reach` rounds its dot to float first (`cvtsd2ss`, the local `dot`);
  `machival_knock_down_party`'s `len_sq() < 64.0f` compares the double sum against 64 - 2^-19 (.rdata, 0x404FFFFFF0000000:
  clang's exact form of the rounded float compare), `machival_collect_area_hits`'s `dz*dz + dx*dx < 64.0f` against 64.0
  (unrounded); the fire attack's cross product is `mulpd` / `subpd` then `cvtpd2ps`; the timers `(double)frand() *
  (double)(max - min)` truncated; the weights `n * 0.1f` / `n * 0.5f` convert the int straight to double (`cvtsi2sd`,
  not through float). `pyrul_check_stage`'s `hp / (float)max` is one `divss`. The Rust copies each (pyrul_machival.rs,
  the module comment); each has a cargo test that fails in its f32 form.

**C++ fixes:** none needed (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do** (Observed in the code, Inferred for the
effect):
- **The offense point -1.** `pyrul_point_in_attack_cone` and `machival_offense_point_reaches` index the offense points
  with the move's point without a check, and every retail move has -1 (the unit's comment, bosses.md): the read is
  `offense_points[-1]`, the 28 bytes before the array, which are the last threat record (`pyrul` +0x74, `machival`
  +0x68, in both layouts). The Rust reads the same address (raw pointer) and counts `EV_PYRUL_POINT` / `EV_MACH_POINT`;
  these two events are expected to be non-zero in the game.
  *Correction (2026-12-15, the lead's merged runs, Observed):* both events stayed 0 in every scenario, although
  `pyrul_point_in_attack_cone` ran up to 56 times per run (lateboss-pyrul, pyrul_machival-pyrul-console) and
  `machival_offense_point_reaches` up to 660 times (ai-machival-cast-point, evil_joseph-fight). So the moves the game passes there
  have a point inside 0-9, and "every retail move has -1" does not hold for these calls; which moves have -1 is Unknown.
- **A sixth hit.** `pyrul_attack_test_class0 / 2`, `machival_attack_test` and `machival_collect_area_hits` write
  `hits[n++]` for each AI-group member (up to six) that passes: a sixth lands past `hits[5]`. In the 64-bit build that
  is `pyrul`'s tail padding (+0x5ac) and the low half of `machival.teleports[0]`; in the original (32-bit) it is the
  global `pyrul_move_1_2` (0x24802d0) and `machival_teleports[0]` (0x248b350). The Rust writes the same address and
  counts `EV_PYRUL_HITS` / `EV_MACH_HITS`. A game-bug candidate (a Pyrul move pointer or a Machival teleport navpoint
  replaced by a handle), not checked in the game, not in `game-bugs.md`.
- `pyrul_choose_attack`, `machival_ai_select_action`: `boss_target list[5]` against `boss_target_list_build`, which
  writes one entry per AI-group member (up to six), as in small_bosses: the Rust lists have six entries, the events
  `EV_PYRUL_LIST` / `EV_MACH_LIST` count a sixth.
- `machival_pick_random_party_member`: `int handles[5]`, no bound (the party has at most four): eight in the Rust,
  `EV_MACH_PARTY` counts a sixth.
- Reads through NULL alike in both languages: `machival_teleport` when the random navpoint is missing (`$tele_0N` not
  in the level: `teleport_navpoint` NULL, then its `heading` when there is no target, and `machival_ai_special_move`'s
  `pos`); `pyrul_get_missile_origin` passes tag -1 to the bone call when the boss has no `$missile01`. Its copy of the
  boss's frame in that case is a dead store: `get_bone_world_transform` writes both outputs whatever the tag
  (vsdk/character_instance.cpp), so nothing can observe it (found when its first mutant was not caught; the mutant
  now changes the tag passed).
- `machival_ai_select_action` casts the party spell at the end with the `target` read at the top: NULL when it was
  hidden or gone even after a new pick (`add_cast_at_target(0x5b, NULL, 5000)`). The Rust passes the same local.
- `pyrul_check_stage` with a max HP of 0: `hp / 0.0f` is inf or NaN; NaN is stage 1 in both (no compare is true).
- The move pointer passed as `play_move`'s int (`(int)move`): the 64-bit build truncates it to its low 32 bits; the
  Rust passes the same truncated value (as small_bosses).
- No loop that cannot end: the party and effect lists are circular in the game, the rest are bounded.

**Step 4 (dual calls against the original in the game): a request to the lead for one function, struck for the rest.**
- Request: `ai_state::pyrul_choose_attack` 0x4b8da0, kind `i`, save `testsaves/19-pyrul.sav` with
  `tools/repro/lateboss-pyrul.txt`'s opening (the fight from about frame 1,200). It writes only `.bss` (`pyrul`, its
  timers), the rand state and, in one path, `owner->combat.state` (the boss's record). Caveat: if the checker does not
  copy the character records (heap), a call that clears the combat state could show a false difference; a difference
  only there is not a finding by itself.
- Struck, `pyrul_fire_attack` 0x4b9670: it fires missiles, places ground effects and casts spells (effect records,
  sounds, possibly allocations), which the checker must not run twice (docs/tools.md, "Dual calls": no allocators);
  its semantics were read in full above, the jump table included.
- Struck, the other 47 compiled functions: they byte-match Sum.exe (the sweep), so a dual call compares two copies of
  the same machine code.

**Step 5:** this section.

## The function ledger (52 functions; 2 timer constructors and 3 console objects left in C++)

Check mode (28): both sides run in `--rust-check`, the C++ result kept. The snapshot always holds both state objects
whole (`pyrul` 0x5b0 bytes with its padding, `machival` 0x370 with its teleport table) and the 17 move pointers; per
function also the character, the out-parameters, the boss_target, the rand state.
- Pyrul (15): `pyrul_target_filter` (`*t`), `pyrul_timer_a_reset`, `pyrul_timer_b_reset`, `pyrul_stage1_reset`,
  `pyrul_unload`, `pyrul_init_move_ptrs`, `pyrul_check_stage` (+ owner; the call that goes idle runs the C++ alone),
  `pyrul_timer_set_random` (rand), `pyrul_update_attack_points`, `pyrul_cast_special` (the casts, spells 0x4d-0x4f, run
  the C++ alone), `pyrul_get_missile_origin` (`*orient`, `*pos`), `pyrul_move_range` (float result by bits),
  `pyrul_is_own_move`, `pyrul_point_in_attack_cone`, `random_stun_duration` (rand).
- Machival (13): `machival_filter_target` (`*t`), `machival_offense_point_reaches`, `machival_reset_timers` (rand),
  `machival_find_teleports`, `machival_init_move_tables`, `machival_count_targets_in_reach` (the three counts),
  `machival_pick_random_party_member` (rand), `machival_set_attack_timer` (rand), `machival_update_offense_points`,
  `machival_check_stage`, `machival_knock_down_party` (the knock-down move, spell 0x3b, runs the C++ alone),
  `machival_get_attack_kind`, `machival_unload`.

Ported, trace-only (24): the C++ alone in `--rust-check`; their tests are the difftest and the `--rust` build's state
trace against the plain build's:
- the console (the argument parser, the prints): `cmd_pyrul_stage`, `cmd_pyrul_combat`, `cmd_machival_combat`;
- AI modes and goals (enter_combat, go_idle, set_mode, the combat approach / melee / close-in, claim_attack_slot,
  alert_guards_of_target): `pyrul_ai_idle`, `pyrul_ai_frame`, `machival_ai_idle`, `machival_ai_frame`,
  `machival_ai_melee`;
- target lists built through other modules (`boss_target_list_build`: ai_score_target, the filters), casts and the
  teleport: `pyrul_choose_attack`, `machival_ai_select_action`;
- the boss tables (`boss_ai_parse_table` reads a file): `pyrul_boss_load`, `machival_boss_load`;
- spells and moves: `pyrul_fire_attack` (missiles, ground effects, casts, pushback), `machival_cast_spell_at`,
  `machival_cast_spell` (play_move, cast goals), `machival_teleport`, `machival_ai_special_move`,
  `machival_ai_wait_move_end` (play_move, set_mode, set_6ac, the multiplayer message, the boss's position);
- combat (the defence roll writes both combat records; damage): `pyrul_attack_test_class0`, `pyrul_attack_test_class2`,
  `pyrul_resolve_hit`, `machival_attack_test`, `machival_collect_area_hits`, `machival_apply_area_hits`.

Left in C++: `init_pyrul_timers`, `init_machival_timers` (the compiler's constructors of the timers) with their
static-initialiser thunks, and the `ccmd_pyrul_stage` / `ccmd_pyrul_combat` / `ccmd_machival_combat` console objects
(constructors). No function with destructor locals, EH frames, virtual methods or variadic arguments
(`machival_find_teleports`' `sprintf` into a local is done in Rust without it: "$tele_01" .. "$tele_06").

**Nested calls:** the compared functions call no other round-1-4 module except `vector3::normalize_safe(_length)`
(vecquat, a local) and `character_instance::get_bone_world_transform` (writes its out-parameters: locals or the
snapshot's ranges); `rand_int_range` / `rand_weighted_index` (boss_ai) are reached only from compared functions that
snapshot the rand state or from trace-only ones. The other way round, boss_ai's dispatchers (round 3) call this
module's C names; the two filters run inside `boss_target_list_build`, which the trace-only choice functions call.

## Coverage (the exit rule; round 3's `reach-new.md` and `round3/game/lb/reach.json` read at 06:38)

| Class | Functions |
|---|---|
| (a) reached by an existing scenario (`lateboss-pyrul`, save 19) | 20 of Pyrul: all but `cmd_pyrul_stage`, `cmd_pyrul_combat`, `pyrul_timer_b_reset`, `pyrul_get_missile_origin`, `random_stun_duration` |
| (a) reached by an existing scenario (`ai-machival-cast-point`, pt-42b) | 23 of Machival: all but `machival_pick_random_party_member`, `machival_teleport`, `machival_ai_special_move`, `machival_ai_wait_move_end` |
| (a) pending: written, queued for the game agent | `pyrul_machival-pyrul-console` (save 19): `cmd_pyrul_combat`, `cmd_pyrul_stage`, `pyrul_timer_b_reset`, likely `pyrul_get_missile_origin` (stage 3 missiles); `pyrul_machival-machival-teleport` (save 22): the teleport chain and the party spell's random member (Inferred, not run) |
| (b) the difftest, a mutant of the function caught | **all 52** (see "Check results"). `random_stun_duration` (living_entity.cpp's stun) has no scenario and stays (b) |
| (c) unverified | none |

Limits: the difftest's mocks answer from hashes, not from game logic: it proves the two languages agree on the same
answers, not that the answers are the game's.

## Check results (Observed, 2026-12-15, in this worktree)

| Check | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 103 passed (6 new: the timer product, the cone dot, the reach dot, len_sq against the area sum at the 64 boundary, the cross product, the weights; each fails in its f32 form) |
| `node tools/rust-pyrul_machival-difftest.mjs --cases 100000` | 0 differences (all 52 functions, about 1,900 cases each) |
| `node tools/rust-pyrul_machival-difftest.mjs --mutate all` | 66 of 66 mutants caught (run by the lead at about 09:35: the porter stopped at 07:11 before this step) |
| `link-build --config experimental --compiler clang --arch x64 --rust` | unresolved 0; multiply defined 0; `Sum-exp-clang-x64-rust.addr` written |
| the same with `--rust-check` | unresolved 0; multiply defined 0 (the lead, about 09:36) |
| the same plain (no Rust) | unresolved 0; multiply defined 0 |
| `--config fixed` (VC6) | unresolved 0; multiply defined 0 |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --only "unnamed_(pyrul\|machival)" --check src/decomp/vc6-matches.txt` | 47 match, 2 differ (the two above), 0 lost |

## Code lines

- C++ ported: 1,207 code lines of the two units (635 + 572 non-blank, non-comment lines before the windows).
- Rust: 1,747 code lines (`pyrul_machival.rs`, with the layout mirrors, the 66 shim declarations and the tests).
- Glue 491 (`rust_pyrul_machival.cpp`) and header 192; difftest 996 + 177 (driver).

## Shared changes wanted (not made: not this module's files)

- `docs/tools.md`: an entry for `tools/rust-pyrul_machival-difftest.mjs`.
- `src/rust/notes/coverage.md`: the classes above.

## What the lead must run in the game

1. With the branches merged: the three x64 builds (plain, `--rust`, `--rust-check`).
2. `lateboss-pyrul` (save 19) and `ai-machival-cast-point` (pt-42b), plain against `--rust`: the 43 functions of
   class (a).
3. The two new scenarios once the game agent has run them twice on plain (`scen-queue/*.result`), plain against
   `--rust` / `--rust-check`.
4. The same on `--rust-check` with `[Debug] ExperimentalLog=1`: no `rust pyrul_machival: ... differs` line; the last
   `rust pyrul_machival: 5 s:` block (`(c)` / `(t)`), the NOT CALLED lines, and the seven event counters at the end of
   the total line (the two offense point events non-zero is expected; the other five 0).
5. Optional (step 4): the dual call of `pyrul_choose_attack` 0x4b8da0 on save 19.
