# char_records: round 11 notes (2026-12-19)

Module `char_records` of round 11 (`round11-plan.md`, lane 6): the record functions of `game/living_entity.cpp`
(Sum.exe 0x44ddb0-0x463080) in Rust: a character's creation and end, its name, experience and the rings' experience,
loot, team, speech and floating text, the hero models, and the LENT save record. `char_harm` and `char_motion` port the
rest of the file in the same round.

Files: `src/rust/pathfinding/src/char_records.rs` (the float expressions, with unit tests), `char_records/game.rs` (the
functions), `char_records/shims.rs` (the C++ data and the calls out), `char_records/layout.rs` (the shared layout),
`src/decomp/modern/rust_char_records.cpp` (the glue), `src/decomp/include/engine/rust/char_records_rust.h`,
`char_records_world.h`, `char_layout_rust.h`, the 29 rename windows in `game/living_entity.cpp`,
`tools/rust-char_records-difftest.mjs` with `char_records/difftest.cpp`.

## The shared layout

No earlier module had a whole mirror of `Character` (Observed: they reach it by single offsets). `layout.rs` has one, with
`ai_state`, `living_combat`, `status_effect`, `char_info`, `ItemType`, `item_info`, `move_info`, `Player`, `script_object`,
`item_obj`, `container` and the unit's table records. It was written from clang's record dump
(`-Xclang -fdump-record-layouts-complete`), not by hand; every size and field offset is asserted in Rust and, with the same
numbers, on the C++ structures (`char_layout_rust.h`, 400 asserts). char_harm and char_motion keep copies.

Two structures need explicit padding (`_rpad_*`), where a C++ union's alignment comes from a member the Rust does not
name: `ItemType` before the armour textures, `script_object` before its actions.

## Pre-port check (rust-port.md "Before porting a module")

**Step 1 (Observed, `vc6-matches.txt`).** 29 of the lane's 30 compiled functions byte-match. The one that does not is
`Character::say` (0x461dc0, `likely`).

**Step 2.** `say` was read instruction by instruction against the disassembly: the search for the character's own record,
then a free one, then the one with the least time left (`best > time_left`, strict, from 100.0); the clear of 255 bytes;
the width table by `resolution_index`; the cut at `lens[i] + total + 1 > 0xff`; the order of the string calls. The
differences are two register choices (D21601). **No behavioural error, no C++ fix, no D number.**

**Step 3, undefined behaviour of the original, and what the Rust does:**
- `monster_drop_loot`'s `drops[16]` can receive more than 16 items (gold, up to 17 table rows, two held items, a unique
  one): the C++ writes past the array. The Rust has room for 64 and counts the case ("more than 16 drops").
- `say`'s `quoted[256]` overflows for a text of more than 253 characters. The Rust cuts at 1,021 and counts it. Also,
  `gr_split_str` writes `offsets[5] = -1` after a fifth line, one past the C++'s array; the Rust's has the slot.
- `add_xp` with `quiet` never ends when skill points are left and no entry of the progression table can be raised (known,
  game-bugs.md). Kept.
- `is_enemy` shifts 1 by the team: masked to 5 bits, as x86 does.
- `set_underwear_textures`' tables are indexed by `part` without a check, as in the C++ (every caller passes 0 to 5).
- No read of a never-written value was found: **no settle site**.

**Step 4 (dual calls): done for `say`, struck for the other 29** (byte matches: a dual call could only repeat the proof).
`say` against the original: 400 calls on pt-22 (the Wolong caverns), 400 the same, 0 different (the game agent, Observed,
2026-12-19; new and repeated lines are not told apart in its log).

**The scope ledger.** Every function of the lane has a caller in the running source (read, 2026-12-19). None is left out for
scope. `cmd_chance_gold` is reached from the console only.

**Build branches:** `exp_cheat_scale_xp` (`[Cheats] XpMultiplier`) through a shim; K100 (a ring at exactly 60,000) is
compile-time, so the Rust has the fixed form.

## The port

- **Windows:** char_motion's device. `Character` is `MODERN_FINAL`, so `char_records_rust.h`, included first in the unit,
  empties that macro before the class is declared; the reference class `Character_cr_cpp` derives from `Character`, and
  `#define Character cr_cls` names the reference class in a definition's qualifier but the real class inside it.
  `init` and `deinit` end their rename at the opening brace, because their bodies call `ai.init()` and `obj::deinit()`.
- **`deinit` is the class's one virtual function.** Its definition is now in the glue, so `Character`'s vtable is emitted
  there in the Rust builds.
- The data stays C++'s. The module's own functions call each other through the public names.

### Check mode

| Form | Functions |
|---|---|
| Rust, then C++, over a snapshot | 17: the pure and record-only ones; `save_state` and `get_display_name` with a buffer of the Rust's own |
| C++ first, recorded; the Rust replays | 8: `add_xp`, the three ring functions, `monster_drop_loot`, the three model functions |
| trace-only | 4: `init`, `deinit`, `load_state`, `cmd_chance_gold` |

**The recorded form.** In the check build, `char_records_world.h` sends the world calls of those 8 C++ bodies through `crw_*`
functions: the call is made, and its arguments, its answer, the character record and the rand state before and after it are
kept. The Rust then runs from the state before the call. Each of its world calls is compared with the record, the character
and the rand state at that moment too, and gets the recorded answer; nothing is made twice. The C++'s end state stays.
A call with more than 256 world calls is not compared, and is counted. Two things are not compared: the arguments of
`container::add_item` (a member call the C++ makes directly), and the original's debug `printf`s.

**Why four are trace-only:** `init`, `deinit` and `load_state` create or take down the object, its instance, its AI state, items,
lights and effects, most of them through member functions, and later calls read what earlier ones made: a replay would have
to restore half the game's pools. The difftest covers them with mocks. `cmd_chance_gold` reads the console's parser.

### Function ledger

Reach: the ledger agent's survey (`living-entity-reach.md`, Observed on the C++ build, 2026-12-19; 49 runs). Class (a): a
scenario reaches it; (b): the difftest covers it and a mutant of it is caught.

| Function | Address | Check mode | Calls in the survey | Class |
|---|---|---|---|---|
| scale_stats_to_level | 0x44ddb0 | compared | 9,968 | (a), (b) |
| init | 0x44e1c0 | trace-only | 5,241 | (a), (b) |
| get_name | 0x44ed90 | compared | 8,573,284 | (a), (b) |
| set_name | 0x44edb0 | compared | 10,417 | (a), (b) |
| deinit | 0x44edf0 | trace-only | 5,241 | (a), (b) |
| add_xp | 0x44fab0 | recorded | 176 | (a), (b) |
| ring_add_xp | 0x44ffc0 | recorded | 21 | (a), (b) |
| ring_check_summon_unlock | 0x450220 | recorded | 273 | (a), (b) |
| rings_add_xp_all | 0x450420 | recorded | 36 | (a), (b) |
| monster_drop_loot | 0x450e30 | recorded | 22 | (a), (b) |
| set_team | 0x454610 | compared | 10,441 | (a), (b) |
| set_team_mask | 0x454640 | compared | 10,441 | (a), (b) |
| set_flag_2_4 | 0x454670 | compared | 4,867 | (a), (b) |
| clear_flag_2_4 | 0x4546b0 | compared | 103 | (a), (b) |
| save_state | 0x457150 | compared | 553 | (a), (b) |
| character_save_state_size | 0x4587f0 | compared | 6,297 | (a), (b) |
| load_state | 0x458800 | trace-only | 2,521 | (a), (b) |
| is_enemy | 0x461ad0 | compared | 845,956 | (a), (b) |
| get_team | 0x461b60 | compared | 517,044 | (a), (b) |
| say | 0x461dc0 | compared | 885 | (a), (b) |
| set_floating_text | 0x461fe0 | compared | 2,183 | (a), (b) |
| get_display_name | 0x462070 | compared | 2,449 | (a), (b) |
| is_main_hero | 0x462380 | compared | 11,883 | (a), (b) |
| apply_hero_model | 0x4628a0 | recorded | 329 | (a), (b) |
| set_underwear_textures | 0x462a20 | recorded | 2,788 | (a), (b) |
| set_armour_alt_texture | 0x462c80 | recorded | 59 | (a), (b) |
| living_entity_reset_tables | 0x462d80 | compared | 107 | (a), (b) |
| hero_model_prefix | 0x462ec0 | compared | 1,924,188 | (a), (b) |
| cmd_chance_gold | 0x463080 | trace-only | 0 | (a) since: `writer-harm-console` and two more; (b) |

**Branches of `monster_drop_loot` (the game agent's branch counts, Observed, 2026-12-19).** Reached: gold, the table, the
container (unlocked, rolled without a lock, locked), six unique items (Slave Pit Key, Tome Page 8, Azha's Femur, Jarl's Sword,
Zane's Bow, Silk Garments). Class (b) alone: the Eraekor Gemstone, the Ring of Forest, the Worn Katana, the multiplayer
lines, and the drop of a held weapon or shield. All 32 weapons and shields the runs saw had bit 2 of `weapon_flags`, which
refuses the drop; whether any monster carries one without it is Unknown. `tools/repro/char_records-loot-korel.txt` and
`-loot-zane.txt` ran (repeatable on the settled build).

Not ported here, of the split's 32:
- `living_entity_create` (0x461b80): already Rust since round 3 (module `characters`).
- `Character::Character` (0x44e060): a constructor, left in C++.
- `mesh_tag`: an inline helper of one line; `init`'s use is the shim `char_records_mesh_tag`, and char_motion's C++ still needs it.

## The difftest

`node tools/rust-char_records-difftest.mjs [--cases N] [--seed S] [--mutate NAME|all]`. The tool cuts the 29 windows out of
the unit, so it runs the unit's current text. Each case is a random world and one call, made through the C++ body and
through the public name, with a mock of every callee. Compared: the result, every byte of the world, the random numbers
drawn, the ordered log of the calls into other code. It builds two exes:
- **the Rust build:** the C++ against the Rust;
- **the check build:** the C++ against the glue's check mode. It shows that check mode changes nothing: the same end state, the
  same random numbers, and every call that changes the game made once. The world mocks draw random numbers and change the
  character on purpose.

**Results (Observed, 2026-12-19, 17:38, seed 1):** 290,000 cases (10,000 per function) in each build: **0 differences**, and 0 logged
by the glue. **All 45 mutants caught** (2,000 cases of the function each), by the Rust build and, for the 25 checked
functions, by check mode's own log too. The glue logs a function's first 10 differences, so its counts stop near 10. The
thinnest: `say`'s choice between two records with exactly equal time left (2 of 2,000 cases).

**A hole the mutants found (Observed, 2026-12-19, 17:22).** The first two clean runs (290,000 cases in each build) proved less than
they seemed to: the unit's tables `team_enemy_masks`, `character_speech_times` and `hero_model_prefix_table` lie outside the
windows, so the test linked them as zeroed stubs. Every team had the mask 0 and every speech the line width 0. The mutants of
`set_team` and `say` were not caught, which showed it. Now the tables are cut from the unit too, and an undefined symbol that
is not in the test's list of data it fills in itself stops the build. Four more mutants were missed: one for want of a name with
a `$` in it, two changed only a float's last bits before a rounding to a whole number, one was equivalent to the original.

A false difference found on the way (Observed): the first world handed out an item record that the character still held, and
the replay read the changed record (35 of 10,000 loot calls). The game's item pool never gives out a record in use. It shows
what the recorded form relies on: **records the Rust reads during the replay must not be changed by the recorded calls**,
except the character itself, whose bytes the record puts back.

Other checks (Observed, 2026-12-19): `cargo test --release`: 246 passed. Strict sweep of the unit with the
windows in: 130 match, 2 differ (as before the round), 0 lost. One `--rust` link build: 259 units, unresolved 0, multiply defined 0 (done at 16:53, at 9fe85192; later commits changed the test tool and merged 7116bdd2).

## What the lead and the game agent must run

In `R11\game\requests.md`, with the commit: `writer-records-save-effects`, `-levelup`, `-armour-models`, `-loot-golems`,
`-loot-named`, `-summon-dismiss`, and `writer-ls-wolongcaverns` for `say`; saves across builds (`tools/save-check-pair.sh`, and
a `--rust` save in the original). Planted faults: `[Debug] RustCharRecordsFault=N` (only the Rust's shims have them):

| N | Fault | Scenario | Must be caught by |
|---|---|---|---|
| 1 | a saved timer is 1,000 ms too long | writer-records-save-effects | FileTrace; `save_state differs` in check mode |
| 2 | a level-up gives 1 HP more | writer-records-levelup | the state trace; `add_xp differs` |
| 3 (hard) | a helmet's render mask is the next hero model's | writer-records-armour-models | GrTrace / PixTrace / captures only; `hero_model_prefix differs` |

## Open

- **The merge:** main (30e09303, with char_harm and char_motion) and this branch conflict in one place, the include blocks at the
  top of `game/living_entity.cpp`: keep all three. Tried in a scratch folder: the unit and the three glue files compile plain, as
  `--rust` and as `--rust-check` (Observed; not linked, not run).
- At the merge with the other two character lanes: all three headers empty `MODERN_FINAL`; in their builds clang then warns once
  about the pool object's destructor call (`-Wdelete-non-abstract-non-virtual-dtor`, living_entity.cpp 165).
- With all three lanes in, the last callers of `round_to_step` and `mesh_tag` in the Rust build are the `cpp_*` bodies. They stay.
- The Rust has not run in the game yet (Unknown until the game agent's acceptance).

## Times (2026-12-19, from the clock)

| Step | Time |
|---|---|
| Start | 15:47 |
| The shared layout announced (a corrected copy at 15:49) | 15:49 |
| End of the pre-port check | 15:56 |
| Rust, glue and windows committed, both configurations compiling | 16:05 |
| First difftest run (its world then corrected three times) | 16:17 |
| The link build clean; acceptance requested | 16:55 |
| Difftest clean with the unit's own tables, all mutants caught | 17:38 |

Most of the time after 16:14 was the build queue (2 to 14 minutes a turn). 1,114 C++ code lines ported; the Rust has 1,660 lines
without the layout, the glue 816.
