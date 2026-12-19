# char_harm: characters, harm (Rust port round 11, 2026-12-19)

Module `char_harm`: the damage, spell, status effect, stat and death functions of `src/decomp/game/living_entity.cpp`
(Sum.exe 0x44dbd0-0x46335f). 41 functions and four inline helpers of the split (`R11\living-entity-split.md`).

Files: `src/rust/pathfinding/src/char_harm.rs` with `char_harm/{layout,ffi,maths,life,status,spell_hit,stats}.rs`
(`layout.rs` is an unchanged copy of char_records'), the glue `src/decomp/modern/rust_char_harm.cpp`, the headers
`src/decomp/include/engine/rust/char_harm_rust.h`, `char_harm_win.h`, `char_harm_unwin.h` (and `char_layout_rust.h`, an unchanged
copy of char_records'), 41 rename windows in the unit, `tools/rust-char_harm-difftest.mjs` with `char_harm/difftest.cpp` and
`difftest_root.rs`.

## Times (from `date`)

| Step | Time |
|---|---|
| Start, step 0 done (base e0fe820c) | 15:47 |
| Pre-port check done (with the design) | 15:56 |
| All Rust compiles | 16:05 |
| Glue compiles in both modes | 16:09 |
| First difftest run, 0 differences | 16:17 |
| End | 17:30 (about 70 minutes of it waiting for the build lock) |

## Pre-port check

1. **Open functions: none (Observed, 2026-12-19).** All 41 compiled functions of the lane read `match` in `vc6-matches.txt` and are
   tagged `exact`; 0 `likely`, 0 `unsure`, 0 non-matching. The unit's two `differs` lines (0x45ab00, 0x461dc0) belong to the other two
   lanes. So there was nothing to read against the disassembly for a decompilation error, and there is no C++ fix and no D number.
2. **The 64-bit build's arithmetic** (Observed in the clang x64 assembly of `on_death`, and by the difftest for every function):
   - an int operand goes to double directly (`cvtsi2sd`), never through float;
   - a float result that is only compared (`dist_ < 400.0f`, `ratio_ < 1.0f`) is compared unrounded against a constant that gives the
     same answer;
   - the combat skill's level (source type 6) is one expression here, so D27208's error in `spell_prepare_cast` has no counterpart
     in `get_hit_by_spell`.
   Sum.exe returns the float results of `get_skill` and `get_resistance` unrounded in st0 and the 64-bit build rounds them
   (spells.md found this in round 4). Last-bit differences of that kind stay (owner).
3. **Undefined behaviour of the original (Inferred from the code), and what the Rust does:**
   - `on_death`'s `killers[4]` overflows with a fifth living party member who is not a summon. A party is four and the summon, which is
     left out, so the game does not get there (Inferred). The difftest did, and the C++ crashed. The Rust counts no fifth.
   - `add_ap`'s `buf[16]` holds "%d AP" from strings.tbl; the Rust's holds 64 bytes, so a long translation does not overflow.
   - `on_death`, when the summon itself dies, reads `c2m->info` without a test for NULL; `spell_apply_hit_effects` reads `origin`
     without one (spells 4 and 0x67, kinds 7 and 9). Both languages crash the same way.
   - A status held by an item keeps the item's 32-bit address in the slot's `spell` union, also after the status ended.
     `status_effect_cure` with `restore_fx` would index `spells[]` with it. Its callers pass `restore_fx` for expired timed
     statuses only. Copied with raw pointers.
   - `status[id]`, `spells[spell]`, `skill[]` and `spell_group_skill[]` are not range-checked; the same raw reads.
   - No read of uninitialised memory: `lighting_sample_stub` always writes its three outputs. **No settle site.**
4. **Step 4 (dual calls): struck.** All 41 functions are the original's bytes, so a dual call can only show a callee. The brief asks for the
   damage and stat functions, so `get_resistance`, `get_skill` and `get_max_stat` are offered in `R11\dual\requests.md` if a slot is free.
   `add_hp` and `get_hit_by_spell` cannot be called twice (random numbers, effects, sounds, heap).

## Design

- **Windows.** `Character` is `MODERN_FINAL`, so `char_harm_rust.h` empties that macro and comes first in the unit (as `ui_gadget_rust.h`
  does). In a window `Character` is `Character_ch_cpp`, derived without data, and `char_harm_win.h` sends every call out of the module to
  the shims: free functions by macros, other lanes' members by shadowing members, and `ai`, `combat`, `instance` through typed views with
  the same member names. The function bodies are unchanged. `perform_spell_cast`'s window leaves `instance` alone (there it is an effect's).
- **One set of shims for both languages.** The C++ bodies and the Rust call the same 85 `char_harm_w_*` functions. `char_harm_p_*` are pure
  look-ups that the C++ bodies call directly.
- **Data stays the C++'s.** The Rust uses raw pointers and reads a field again where the C++ does after a call.
- `update_regen_and_status` has a `profile_label` on its stack whose constructor and destructor are empty (`profile.h`), so it is
  ported whole, without a frame in C++.
- `get_hit_by_spell` is split by spell group (`status_spell`, `many_statuses`, `missile_spell`, `jade_breath`, `dragon_breath`,
  `death_spell`, `spell_level`, `spell_case`). The `amount` that several cases store and the roll then overwrites is left out.

## Check mode

- **Recorded and replayed (26 functions).** The C++ runs first, for real. Each shim records its arguments (the text, vector or matrix behind a
  pointer), the watched memory before and after the call, and the result. Then the watched memory goes back to the start and the Rust
  runs against the record: at every call the number, the arguments and the watched bytes must be equal. The shim makes no call and
  writes the bytes the world left. At the end the result and the memory are compared, and the C++'s state stays. So the world changes
  once, `rand` is drawn once, and the order of stores against calls is checked.
  Watched: `this`, every character and effect object found by handle, eleven globals, and by function the player records, the links of both living
  lists, the spell cooldowns, the console's variables and the effect list.
- **Compared directly (15 functions that only read):** the C++, then the Rust. After 2,000 calls each, one in 64.
- `on_death` (2.1 million calls in the survey) and `status_effect_cure` (23.8 million) mostly have nothing to do; those calls are sampled
  the same way.
- A call made from the module's own C++ bodies, or from inside a world call, runs the C++.
- If the Rust leaves the record, that is logged at once, before anything can crash on it ("the Rust left the C++'s calls").
- Planted faults, Rust side only: `[Debug] RustCharHarmFault=1` (a status lasts twice as long), `=2` (the elemental resistance is
  1/1024 too high).

## Function ledger

W = recorded and replayed, P = compared directly. Reach: the ledger agent's survey (`living-entity-reach.md`, 49 runs) and the writer's
scenarios `writer-harm-*`. (a) = reached by a scenario, to be confirmed by the acceptance runs; (b) = the difftest, with a mutant caught.

| Function | Address | Mode | Coverage |
|---|---|---|---|
| spell_cooldown_start | 0x44dbd0 | W | (a) undead-rider, combat-phoenix, (b) |
| start_spell_recovery | 0x44dc70 | W | (a), (b) |
| spell_on_cooldown | 0x44dd30 | P | (a), (b) |
| add_hp | 0x450850 | W | (a), (b) |
| add_ap | 0x450c70 | W | (a), (b) |
| kill | 0x450d90 | W | (a), (b) |
| summon_return_lent_max_hp | 0x4536c0 | W | (a), (b) |
| on_death | 0x4537f0 | W | (a), (b) |
| resurrect | 0x454070 | W | (a), (b) |
| status_effect_add | 0x454700 | W | (a), (b) |
| status_effect_add_from_item | 0x454ff0 | W | (a), (b) |
| status_effect_cure | 0x4553a0 | W | (a), (b) |
| has_status | 0x455950 | P | (a), (b) |
| status_active | 0x455990 | P | (a), (b) |
| status_time_left | 0x4559e0 | P | (a) combat-serpent, (b) |
| status_value | 0x455a30 | P | (a), (b) |
| status_set_1c | 0x455a50 | W | (a) writer-harm-ice-coffin, (b) |
| status_set_8 | 0x455a70 | W | (a) writer-harm-ice-coffin-save, (b) |
| clear_all_effects | 0x455a90 | W | (a), (b) |
| refresh_item_status_effects | 0x455b20 | W | (a), (b) |
| update_status_effects | 0x45b6e0 | W | (a), (b) |
| update_regen_and_status | 0x45bf70 | W | (a), (b) |
| can_cast_spell | 0x45d980 | P | (a), (b) |
| perform_spell_cast | 0x45da60 | W | (a), (b) |
| play_flinch | 0x45de20 | W | (a), (b) |
| get_hit_by_spell | 0x45dea0 | W | (a), (b) |
| spell_apply_hit_effects | 0x460190 | W | (b) only: multiplayer (below) |
| is_badly_hurt | 0x4617f0 | P | (a), (b) |
| cmd_immortal | 0x461890 | W | (a), (b) |
| cmd_health | 0x4619b0 | W | (a) writer-harm-console-health, (b) |
| skill_allowed | 0x462400 | P | (a), (b) |
| get_skill | 0x462440 | P | (a), (b) |
| skill_equip_mod | 0x462540 | P | (a), (b) |
| resist_equip_bonus | 0x462660 | P | (a), (b) |
| get_resistance | 0x4626b0 | P | (a), (b) |
| equip_bonus | 0x4627c0 | P | (a), (b) |
| ap_regen_mult | 0x462810 | P | (a), (b) |
| get_max_stat | 0x462840 | P | (a), (b) |
| cmd_kill_summon | 0x463140 | W | (b); (a) char_harm-kill-summon |
| cmd_no_resist | 0x4631b0 | W | (a) writer-harm-console, (b) |
| cmd_Spell_ap | 0x4632a0 | W | (a) writer-harm-console, (b) |

- **Inline helpers (4), no window, nothing exported:** `short_min`, `ghs_assign_max`, `ghs_assign_min` are part of their callers in the Rust.
  `round_to_step`'s only caller is char_records' `scale_stats_to_level`, so it is ported there.
- **Left in C++: none. Trace-only: none.** The `console_command` objects' static initialisers are constructors and stay.
- **`spell_apply_hit_effects` is multiplayer only** (Observed by the ledger agent and checked here in the callers: spells.cpp, combat.cpp,
  multispell.cpp, unnamed_fx). By the scope rule it need not be ported. It was already written when that result came, the split names
  it, and the difftest covers it, so it stays. The lead may decide otherwise: without it, its window and export go.

## Check results

Observed, 2026-12-19:

| Check | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 247 passed |
| Difftest, seeds 1, 2, 3, 5 (400,000 cases each) | 0 differences, 0 records too full to compare |
| Mutants (56, at least one per function; 60,000 cases each) | 56 of 56 caught. The first run caught 53: one mutant was equivalent (`add_ap`, replaced), one ended the test in a caller (`has_status`, now run alone), one crashed before any difference was logged (`refresh_item_status_effects`, replaced). Those were rerun, not the other 53 |
| Strict sweep of the unit | 130 match, 0 lost (the 2 that differ are the other lanes') |
| `--rust` link build (commit e1fd6581) | unresolved 0, multiply defined 0; `.addr` written |
| In the game | the game agent's acceptance is under way. char_harm-kill-summon: settled and `--rust` identical (17:25). `--rust-check`, the other scenarios and the planted faults are open |

The difftest runs the real unit and the real glue in check mode over random worlds. Its mocks answer at random and change characters
behind the calls. What it cannot see: the --rust build's plain forwarders, and the shims' own arguments to the game.

## What the lead must run

- The acceptance in `R11\game\requests.md` (char_harm), then the full sweep, `check.mjs` and every build at the merge.
- `node tools/rust-char_harm-difftest.mjs`, and with `--mutate all`. New tool: it needs its entry in docs/tools.md.
- The merge of three lanes in `living_entity.cpp`: each has an include block above `#include <stdio.h>`. Any order works; all three empty
  `MODERN_FINAL` before the class is declared.

## Open risks

- The watched memory is a chosen list. A world call that changes something the module reads and that is not on the list would show as a false
  difference, not hide one.
- Both languages go through the same shims, so a shim that passes a wrong argument to the game would not show in check mode. The state
  trace of `--rust` against the settled build shows it (the settled build has no shims).
- The speed of `--rust` is not measured. `has_status` (33 million calls in the survey) and `status_effect_cure` now cross into the Rust.
