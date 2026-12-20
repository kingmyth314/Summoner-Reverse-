# Round 1, module combat (game/combat.cpp), 2026-12-13

The melee combat unit of Sum.exe (0x463360-0x468c77): 69 functions, 1,989 code lines. Ported to
`src/rust/pathfinding/src/combat.rs` behind `RUST_COMBAT` / `RUST_COMBAT_CHECK`. One agent, branch
`worktree-agent-a6f5ca0c3e7564a34`.

## Times (Observed, from `date`)

| Step | Time |
|---|---|
| Start (brief read) | 11:59:37 |
| End of the pre-port check | 12:19:25 |
| First Rust compile (`cargo build`) | about 12:25 |
| First game build with the Rust (`--rust`, 2 min 46 s) | 12:32:08 - 12:34:55 |
| Check build (`--rust-check`, 3 min 30 s) | 12:35:04 - 12:38:34 |
| Differential test working, 500,000 cases | 12:47 |
| First complete commit (port, test, notes) | 12:52 |
| End (review fixes: callee reads, the constructor's check, `static mut`, re-reads; rebuilt, retested) | 13:01 |

So about 55 minutes to the first complete commit and 62 minutes in all for the module (1,910 C++ code lines ported), the out-of-game test included. Build times with
five agents building at once (Observed): plain x64 1 min 50 s (all units), `--rust` 2 min 46 s, `--rust-check`
3 min 30 s, VC6 `--config fixed` 44 s, strict sweep 1 min 7 s.

## Pre-port check (rust-port.md "Before porting a module")

**Open functions (Observed):** the unit has 0 `unsure` and 7 `likely` functions, and those 7 are exactly the 7 that
do not byte-match in `src/decomp/vc6-matches.txt` (the other 56 compiled functions match):
`ai_choose_special` 0x463d00, `combat_position_modifier` 0x464d00, `get_protection` 0x464de0, `melee_damage`
0x464f50, `combat_get_weapon_tag_position` 0x4665f0, `chain_check_window` 0x466ae0, `blood_splot_place` 0x468760.

**Read against the disassembly (Observed, `tools/asm.mjs fn`, constants and jump tables read from Sum.exe):**
- Every float constant the seven load (0.2, 0.25, 0.5, 0.15, 0.01, 0.75, 0.1, 0.6, 10, 1.2, 2.5, 0.7, 4, 8, 0.3,
  -0.1, -2/3, -0.25, -0.75, 1.3, 25, 0.95, 0.9, 2, 100, 200) is the C++'s.
- `melee_damage`'s two jump tables decoded from the raw bytes (byte table 0x465d40 for skills 0xa..0x55 through
  0x465d24; dword table 0x465d8c for 0x38..0x4f): every case maps to the C++'s case, including `SKILL_MEDEVAN_TECHNIQUE`
  (0x40) falling to the default (damage 0) in the first and to no case in the second. `chain_check_window`'s table:
  only state 1 does work, as written.
- Compare kinds (the `test ah, 0x41` / `0x1` forms), branch order, the order of the summed terms
  (protection: level, 6, 8, 7, 4, 3; position facing: z, y, x; the AXESPIN and tag distances: z, x, y and z, y, x),
  struct offsets and call targets agree with the C++.
- `melee_damage`'s self-cast cases (0x465624-0x465bfe: mend, steelskin, overpower with `get_hit_by_spell` and the
  hit sound after either branch; bless, revitalize, prayer with `spell_cast_execute` and no sound; spells 0x0, 0x13,
  0x10, 0x15, 0x4, 0x16) were read by their calls and pushed constants, the rest instruction by instruction.
  `combat_get_weapon_tag_position`'s start, end and bone loop were read in full, its middle (the inline matrix
  copies) by its calls only.
- **Result: no behavioural error. No C++ fix, so no D number.**
- What the original computes differently and no build reproduces (Inferred, not errors of the C++): the original
  keeps some intermediates in x87 extended precision where the C++ rounds them to float in the 64-bit build
  (`chain_check_window`'s window through its loop, the five protection products, the three facing products,
  `blood_splot_place`'s scaled radius). The 64-bit build already differs there from the original by its
  `-ffp-eval-method=double`; the Rust copies the 64-bit build.

**Undefined behaviour and its choice in the Rust (Observed in the code):**
- `pick_attack_move`'s `moves[10]`: `charinfo_collect_moves` does not check its `max` (10), so a character with more
  than 10 matching moves overflows the stack array. The Rust has the same 10-entry array and passes the same `max`;
  the overflow stays as undefined as in the C++ (no game data is known to reach it; Unknown).
- `roll_defense`'s `1500 / owner->level`: integer division, a level of 0 faults in the C++ and panics (aborts) in the
  Rust. Both end the game.
- Float to int: `(int)dmg` (the mug's gold) and `(int)floor(result)` (the damage) use the x86 conversion (`INT_MIN`
  when out of range or NaN); the Rust uses pfgeom's `cvtt` / `floor_i32`, not Rust's saturating `as`.
- `spawn_blood` / `blood_splot_place` dereference `get_target()` without a test, and
  `combat_get_weapon_tag_position` calls `attacker->get_current_move()` before testing `attacker` for NULL: both
  copied (a NULL faults either way).
- `blood_splot_place`'s `do { random_unit_vector } while (len < 0.03)` ends only by chance (practically always).
- Two pointer-to-int casts the 64-bit build compiles with a warning: `play_move((int)move, ...)` and
  `spell_cast_execute(..., (int)itype, ...)`. The Rust passes the same truncated values (the shim casts the move
  pointer as combat.cpp does; the item pointer's low 32 bits).
- No read of uninitialised memory was found.
  **Correction (2026-12-19, round 11):** there is one. `combat_get_weapon_tag_position` reads `tag_pos` and `tag_orient` after
  `vim_get_tag_transform`, which writes nothing when the weapon's mesh has no tag of the move's name; the original reads them
  unwritten. They choose the bone a hit effect is attached to. **Observed** in `ls_world-worldmap-early-v2` from frame 1408: the blood
  of an arrow hit was drawn about 115 pixels apart in the settled build and in all three Rust builds, with the same game state.
  The Rust has them zero (the hit point is then the hand bone's position); since 2026-12-19 the C++ has too, under `RUST_COMBAT` or
  `SETTLE_UNINIT`. After that state, `GrTrace`, `GlTrace` and all 80 pictures are identical. Found because the round compares the
  picture in every scenario.

**Step 4 (dual calls in the game) was not done this round** (brief).

## Design

- **Hooks, not rename windows.** 49 of the 58 ported functions are members of `living_combat`, and a member
  cannot be renamed with a `#define` without changing its class in `engine/combat/combat.h` (not this module's
  file). So each ported function opens with three lines under `RUST_COMBAT`:
  `RC_HOOK(RC_<NAME>, return rc_<name>(this, ...);)` (`engine/rust/combat_rust.h`). `rc_divert()` sends the call to
  the glue (`modern/rust_combat.cpp`) or lets the C++ body run. Without `RUST_COMBAT` the hook lines are not compiled:
  strict sweep 0 lost (Observed). The bodies' own calls keep the public names, so in check mode they reach the hook
  again and run their C++ bodies while a comparison is open.
- **Data stays C++'s.** `living_combat` has a full `#[repr(C)]` mirror with offset asserts; `Character`, `char_info`,
  `ItemType`, `item_info`, `move_info`, `ai_state`, `material`, `spell_info` and `mp_player` are reached by their
  64-bit field offsets, which `combat_rust.h` also `static_assert`s (offsets measured with a clang x64 probe,
  Observed). Globals by their plain names (`game_flags`, `cur_character`, `mp_local_player`, `Super_power`,
  `party_gold`, `reported_frametime`, `living_list`, `materials`, `spells`).
- **Calls out** go through 94 `extern "C"` shims `rsc_*` in the glue (prefix chosen so the five modules' shims do
  not collide at the merge). The matrix and vector units (another round-1 module, `matrix`, for the matrix one) are
  called by their C names through shims, never Rust to Rust.
- **The Rust never holds a reference across a call:** every record field is read and written through the raw
  pointer, and the C++ globals the C++ changes are `static mut`, because the C++ the Rust calls can change them (a
  death resets records). Where the C++ re-reads a member after a world-changing call, the Rust re-reads it too
  (`skill` in the axe spin loop, `opponent` in `update_exchange` and `resolve_exchange`); `owner` and `info`, which
  nothing changes after creation, are kept in locals.
- **FIXED_BUILD fixes:** G13 AimedAttackSkill, K20 MetalHitEffects, G300 RobeOfRestoration, G31 BossSpellInRange are
  compile-time in the C++ (no runtime `[Fixes]` check exists for them), so the Rust has them unconditionally.
- **cargo test:** `combat.rs` is `#![cfg(not(test))]`: the module is all calls into the game, which a unit-test
  binary does not link. Its tests are the differential test and the check build.

## Check mode (`--rust-check`)

- **Compared (27 functions):** those that write only `living_combat` records (plus `string_buffer` and the CRT rand
  state): the getters and setters, `pick_parry`, `pick_dodge`, `queue_counter_attack`, `attack_rating`,
  `weapon_skill`, `has_weapon_skill`, `speed_share`, `ai_choose_special`, `pick_attack_move`,
  `living_combat_test_defense`, `roll_defense`, `defense_in_time`, `combat_position_modifier`, `get_protection`,
  `chain_check_window`, `combat_get_weapon_tag_position`, `character_get_bone_world_matrix`, and `melee_damage`
  except for the 13 skills whose damage changes the world (life leech, mind drain, sacrifice, confusion, mug, axe
  spin, earthshaker and the six self-casts; `rs_combat_melee_damage_has_effects`). One outermost call saves the
  records it can write (this, this->opponent, the record argument and its opponent), **runs the C++ first** and
  records its `rand()` values, restores the records, runs the Rust with the recorded values replayed, puts the C++
  records back and compares results, out-parameters, every record byte and the number of draws.
- **The CRT rand state:** the UCRT keeps it per thread with no accessor, so it cannot be saved. Instead the C++ side
  runs first (the unit's `rand` / `frand` are `#define`d to recording versions in combat.cpp under
  `RUST_COMBAT_CHECK`), and the Rust side gets the same values from the record (`rsc_rand`). The CRT advances once,
  as in the plain build. The compared functions' callees were read for that (Observed, 2026-12-13):
  `Character::get_skill`, `skill_allowed`, `has_status`, `status_value`, `get_resistance`, `get_max_stat` (and the
  equipment bonuses they call), `find_move`, `find_move_alt`, `move_trigger_time_left`, `get_current_move`,
  `ai_state::is_mode`, `is_disabled_any`, `charinfo_collect_moves`, `move_get_trigger_time`, `party_count_active`,
  `living_from_handle`, `skill_is_combat_special`, `vim_find_tag`, `vim_get_tag_transform` and the bone transform
  (`compute_bone_matrix` / `build_bone_matrices`): none draws a random number or writes game state, except the bone
  cache, which the first side fills for the frame and the second side reads back unchanged (same values; an
  out-of-range bone would print its "CHAR INST" console line twice).
  **Update 2026-12-13 (helpers.md):** the 64-bit build's rand state is readable now (modern/repro_rand.h), but combat keeps its record / replay: it is exact for the compared functions (they draw only through the unit's own rand / frand; the callee draws, rand_int_range and random_unit_vector, are in trace-only functions), and it needs nothing from the difftest harness.
- **The constructor:** `living_combat()` calls `reset()` before `opponent` is written, so the check of `reset`
  saves only its own record (it writes nothing else) and never reads the uninitialised pointer.
- **Trace-only (31 functions):** the rest change the world (moves played, damage, statuses, effects, sounds, spells,
  decals, net messages) and run the C++ only in check mode, through a one-shot pass of the hook that does not open a
  comparison, so the compared functions they call are still compared (for example `roll_defense` inside
  `resolve_exchange`, `melee_damage` inside `apply_melee_hit`).
- **Counters** every 5 s and at exit (`[Debug] ExperimentalLog=1`): a total line, per-function lines
  `name Rust calls/C++ calls/compared/differences` (`rust combat: ... per function`), and `NOT CALLED` lines (the
  Rust side lists only the compared functions in check mode; the trace-only ones run no Rust there by design).
  Differences: `rust combat: <name> differs (#n of m calls): <result / record fields / rand draws>`, the first 10
  per function, then every 1000th. The `--rust` build logs its Rust counters.

## Function ledger (69)

**Ported + check mode (27):** `reset`, `pick_parry`, `pick_dodge`, `queue_counter_attack`, `attack_rating`,
`weapon_skill`, `has_weapon_skill`, `speed_share`, `ai_choose_special`, `pick_attack_move`,
`living_combat_test_defense`, `roll_defense`, `defense_in_time`, `combat_position_modifier`, `get_protection`,
`melee_damage` (13 skills trace-only), `combat_get_weapon_tag_position`, `character_get_bone_world_matrix`,
`chain_check_window`, `set_owner`, `get_target`, `set_target`, `is_busy`, `set_38`, `set_special_skill_species89`,
`get_special_skill`, `set_40`.

**Ported, trace-only (31):** `send_net`, `play_attack`, `play_special`, `play_flinch_secondary`, `play_flinch`,
`play_defense`, `fire_weapon_missile`, `begin_attack`, `begin_attack_thunk`, `ranged_attack`,
`living_combat_resolve_hit_vs`, `play_skill_attack`, `resolve_exchange`, `apply_melee_hit`, `combat_spawn_hit_vfx`,
`combat_play_weapon_hit_sound`, `update_exchange`, `combat_spawn_spark_vfx`, `update_attack`, `update_ranged`,
`trigger_special_ability`, `trigger_reflex_ability`, `update_special`, `character_break_paralysis_on_hit`,
`resolve_hit`, `flinch_if_idle`, `update`, `update_boss_attack`, `apply_net_exchange`, `blood_splot_place`,
`spawn_blood`.

**Left in C++ (11):**
- `cmd_bloodspots` 0x463390, `cmd_death` 0x463480, `cmd_Super_power` 0x464040: console commands (sprintf and
  console glue, no game logic);
- their static initialisers `init_ccmd_bloodspots(_thunk)` 0x463360 / 0x463370, `init_ccmd_death(_thunk)`
  0x463450 / 0x463460, `init_ccmd_Super_power(_thunk)` 0x464010 / 0x464020: constructors of the `console_command`
  objects;
- the `living_combat` constructor 0x4681b0 (a constructor; it constructs the GameTimer member);
- `operator*(float, const vector3 &)` 0x468a90: a vector COMDAT that landed in this unit, with 16 callers in other
  units; porting it would move their code too.

## Traps found (Observed, 2026-12-13)

- **A constant expression of float literals is folded in double:** `dmg * (-2.0f / 3.0f)` multiplies by the double
  -0.666... (the clang assembly's constant is `0xbfe5555555555555`), not by the float the original loads
  (-0.6666667). The Rust uses the double.
- **int to float before the double evaluation:** `(float)ap / get_max_stat(1)` converts the int to float first (the
  usual conversions), then evaluates in double; written `w(max as f32)`.
- **Comparisons of one sum:** `r < dodge_chance + parry_chance` compares the unrounded double sum, and
  `defender->pos.y + 0.25f < attacker->pos.y` too; the Rust compares in f64 there.
- **The pointer casts** (`(int)move`, `(int)itype`, above).
- **Aliasing:** a first draft held `&mut living_combat` across calls into the C++; rewritten with raw pointers only
  before the first build (Inferred: with a reference the compiler could keep stale fields after a call that resets
  the record).
- **The difftest's link:** the Rust library is one object, so it drags in the pathfinding and the other round-1
  modules' references; the test links with `/force:unresolved`, but first links without it and fails if any
  undefined symbol is referenced from the test's own objects (that caught `matrix::matrix(const matrix &)`, which
  `rc_bone_world_matrix` calls; without the check it was a call to address 0).

## Check results

**Out of the game (Observed, `node tools/rust-combat-difftest.mjs`, 2026-12-13):** each case is a random fake world
(6 characters with random records, skills, statuses, items, moves, AI answers, multiplayer roles) and one random
call of one of the 58 ported functions, made once through the public C++ name (the check build's hooks and glue:
compared functions compare inside, trace-only ones run the C++ body) and once through the Rust export, on the same
world and the same CRT seed; result, every byte of the world and the ordered log of world-changing calls (moves
played, hit points, statuses, effects, sounds, spells, decals, hud messages, net sends) are compared.

| Run | Result |
|---|---|
| seeds 1-6, 100,000 cases each (about 1,700 per function per seed), 0.9 s each | **0 differences**; the glue's check mode logged 0 differences |
| `--features naive_f32` (negative control: five expressions in plain f32), seed 1, 20,000 cases | **91 differences**: `get_protection` 61, `melee_damage` 17, `resolve_hit_vs` 6, `resolve_hit` 4, `apply_melee_hit` 3; the glue's check mode logged its own (10, rate-limited) |

Blind spots (Observed / Inferred): the naive versions of `combat_position_modifier`'s height test and
`roll_defense`'s total gave no difference on the random data (a rounding rarely moves a value across those
comparisons). The stubs are not the game: real move tables, AI states and animation triggers are only in the game
(the lead's runs). The multiplayer paths ran only against stubs.

**In the game:** not run (another agent had the game).

## Builds (Observed)

- `cargo test --release`: 17 passed (the existing pfgeom and search tests; combat is not compiled under test).
- `link-build --config experimental --compiler clang --arch x64`: unresolved 0; multiply defined 0; no `rs_combat`
  symbol in the map.
- The same with `--rust` and `--rust-check`: unresolved 0; multiply defined 0. No new clang warning (192 before and
  after; the unit's pointer-cast warnings are the old ones).
- `--config fixed` (VC6): unresolved 0; multiply defined 0.
- Strict sweep: 5,618 matched, 0 lost. `node tools/check.mjs`: 0 errors, 0 warnings.

## Code lines

| Item | Code lines / file lines |
|---|---|
| The C++ unit | 1,989 code lines; 1,910 in the 58 ported functions, 79 in the 11 kept |
| `combat.rs` (rustfmt-ish style, mirrors, offsets, shim declarations, the naive_f32 control) | 2,462 / 2,719 |
| Glue `modern/rust_combat.cpp` (shims, forwarders, check mode, counters) | 589 / 677 |
| `engine/rust/combat_rust.h` | 193 / 225 |
| combat.cpp hooks and include block | 186 lines (58 x 3 + 12) |
| Differential test (`difftest/combat/difftest.cpp`, `data.c`, `tools/rust-combat-difftest.mjs`) | 681 / 762 |

## What the lead must run in the game

1. In the main checkout after the merge: `node tools/link-build.mjs --config experimental --compiler clang --arch x64
   --rust-check` and `--rust`; copy the exes with their `.addr`, `.fixes`, `.map` into the 64-bit test folder;
   `[Debug] ExperimentalLog=1`.
2. Check build: the Undead Rider fight (`testsaves/04-undead-rider.sav`), the walk into the Barbarian Fighter's
   fight, and the 48-level soak. In `experimental.log`: no `rust combat: ... differs` line; the `rust combat: 5 s:`
   per-function lines show which compared functions ran. Functions to look for in a fight: `roll_defense`,
   `melee_damage`, `speed_share`, `get_protection`, `combat_position_modifier`, `chain_check_window` (the player's
   chain clicks), `pick_attack_move`, `ai_choose_special`, `combat_get_weapon_tag_position`.
3. The trace-only functions: the `--rust` build against the plain build with the repeatable runs
   (`tools/repro-run.mjs` with the two scenarios, then `tools/trace-diff.mjs`): expected identical traces. The check
   build itself should also trace like the plain build (it continues with the C++ results and draws the same random
   numbers).
4. Not reached by those scenarios, probably: the boss paths (`update_boss_attack`, the serpent and phoenix hooks:
   a boss save from `testsaves/`), the backstab (`update_special`), the ranged attack (`update_ranged`,
   `fire_weapon_missile`), the chain skills (combat option on, player chain clicks), multiplayer
   (`send_net`, `apply_net_exchange`; not testable without two machines).

## Open risks

- The 31 trace-only functions are compared only by the stubbed difftest and by the lead's trace comparison.
- The difftest's stubs never call back into the unit (the game's `add_hp` can kill and reset records): values the
  Rust keeps across a world-changing call are tested there only where the stubs change them.
- `string_buffer` (the counter-attack message) is written by both sides in check mode and not compared.
- The recorded-rand scheme assumes the compared functions' callees never call `rand` (true for the callees read on
  2026-12-13) and that only the main thread runs combat.
- `frand` is computed in the Rust (`rand() * (1/32768)`), not called: if vsdk's `frand` ever changes, both must.
- No shared file was changed. For the lead at the merge: `tools/rust-combat-difftest.mjs` needs its entry in docs/tools.md (AGENTS.md: new tools go there; docs/ was off limits this round); the symbol prefixes `rs_combat_`, `rsc_`,
  `rc_` and `RC_` are this module's.
