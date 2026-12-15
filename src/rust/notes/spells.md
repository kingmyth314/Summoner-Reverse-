# spells (Rust port round 4, 2026-12-15)

Unit: `src/decomp/game/spells.cpp` (Sum.exe 0x479b60-0x47f857): the spell table's lookups, the status tables, the cast
parameters (`spell_prepare_cast`, its resist, target value and damage rolls), the effects of a prepared cast
(`spell_cast_launch_effects`), the sounds, the ground effects and their floor probes, the missile slots, the summons and
the spell effect records. 2,282 code lines (non-blank, not a `//` comment); 1,381 of them in the 36 ported functions.

Files: `src/rust/pathfinding/src/spells.rs` (2,085 code lines), `src/decomp/modern/rust_spells.cpp` (glue),
`src/decomp/include/engine/rust/spells_rust.h` (layout asserts, cpp_ / rs_ declarations), the rename windows in the
unit, `tools/rust-spells-difftest.mjs` with `src/rust/pathfinding/src/spells/{difftest.cpp,difftest_root.rs}`. The
scenario is the game agent's `tools/repro/spells-console-v3.txt` (on its branch; my first version crashed, below).

## Times (from `date`)

| Step | Time |
|---|---|
| Start (step 0: fast-forward to f1be97c; Sum.exe and hybrid-addrs.txt copied) | 06:34 |
| Pre-port check done, both C++ fix commits (a660a8f, 864d4b6) | 06:56 |
| First build of the Rust (cargo, the crate with spells.rs) | 07:12 |
| First `--rust` link build: unresolved 0, multiply defined 0, `.addr` written | 07:22 |
| Difftest 0 differences (300,000 cases, two seeds) | 07:25 |
| Mutants caught (36 of 36; 20 of 20 through the check wrappers) | 07:31 |
| Builds and the final sweep done (all through the lock) | 07:40 |
| End | 07:42 |

## Pre-port check (rust-port.md, "Before porting a module")

1. **Open functions (Observed, 2026-12-15).** Seven of the 39 functions in `vc6-matches.txt` do not byte-match:
   `spells_parse_table` 0x47a190, `spell_prepare_cast` 0x47abe0, `spell_cast_execute` 0x47c5d0,
   `spell_cast_launch_effects` 0x47d420, `summon_create` 0x47e900, `spell_target_value` 0x47f2a0, `spell_roll_amount`
   0x47f4d0. All seven are tagged `likely`; so are the two localize slot initialisers (static initialisers, not ported).
   No `unsure`.
2. **Read against the disassembly (Observed).** For each of the seven, the x87 instruction sequence of our VC6 listing
   (`vc6-compare --keep`) was aligned with Sum.exe's (`asm.mjs fn`; a scratch script, constants resolved, an LCS of
   the float instructions and calls). Then every float expression of the unit, the matching functions included, was
   read in the clang x64 assembly of the unit (`-ffp-eval-method=double -O2`, the player build's flags) against the
   original, for the D27201 kind of error: where the 64-bit build rounds differently from the x87 at 53 bits.
   - `spell_roll_amount`: the same 50 x87 instructions. `spell_target_value`: the same but tail-merged constant loads.
     `summon_create`: the ring-xp chain's `get_int` calls are tail-merged (D27001), the floats the same.
     `spell_prepare_cast`: the same operations, scheduled differently (the chain bonus first in the original); the AP
     drain's `ap * level` is an integer product in ours, `fild ap; fimul level` in the original (same value: both are
     small exact integers). `spells_parse_table`: no float difference.
   - **D27207 (VC6 build; a real error).** `spell_cast_execute` and `spell_cast_launch_effects`, the weapon / armour
     triggered missile (source types 3 and 4): the original stores the `t->pos + t->centre_offset` sum's y to a
     temporary (0x47cc6e, 0x47d7c7) and adds the bone height to the stored float, so y is rounded twice. Our VC6
     code kept the sum on the x87 stack (rounded once). Fixed by assigning the sum (`vector3 hit_pos; hit_pos = ...`),
     which VC6 compiles as the binary does (distances 717 -> 425 and 663 -> 519; still not a byte match). The 64-bit
     build rounded twice already, so it is unchanged there.
   - **D27208-D27211 (64-bit build only, `MODERN_BUILD`; the VC6 code was right).** Each is a value the original keeps
     on the x87 stack and the 64-bit build rounded to float first:
     - D27208 `spell_prepare_cast`, source type 6 (a combat skill's cast): the chain bonus `chain * 0.15f + 1.0f` was a
       float local; the binary multiplies it unrounded by `(int)(level * k)` and truncates (0x47ac9b-0x47acd1). Chain
       2 and level 30: the binary's 1.30000001788 x 10 truncates to 13, the 64-bit build's 1.29999995 x 10 to 12
       (Observed in a test, `spells::tests::chain_bonus`).
     - D27209 the item missile (source type 5): in `spell_cast_execute` the start's y adds the bone height to the
       unrounded sum (0x47cac8-0x47cadc), and in both functions dir's x component subtracts two unrounded sums
       (0x47cae0 / 0x47cb00, fsub at 0x47cb20; 0x47d5c6 / 0x47d5e6 / 0x47d600; y and z go through float temporaries).
       `spell_cast_launch_effects` rounds the start's y before the bone height, as the 64-bit build did.
     - D27210 `summon_create`: `base_max_hp -= lent_max_hp` subtracts the product still on the stack (`fst` at
       0x47f0b6, `fsub st, st(1)` at 0x47f0c2), not the stored float.
     - D27211 `spell_probe_ground_point`: the floor height is stored with `fst` (0x47e442) and `v.y` subtracts the fx's
       y from the unrounded value (0x47e450).
   - **D27212 (64-bit build only; a layout error).** `spell_cast_launch_effects` copied the request's parameters to
     `(char *)&h + 0x1c`, the 32-bit place of spell_hit's bit-field word. In the 64-bit spell_hit the word is at +0x2c
     (two pointers before it, sizeof 0x60), so the copy wrote over `item` and `power` and shifted every hit field.
     Under `MODERN_BUILD` the copy goes after `power` (`SPELL_HIT_PARAMS`). Inferred effect: every direct hit of a
     prepared cast (combat skills' self-casts, triggered abilities, multiplayer packets) was applied with wrong fields
     in the 64-bit game; the round-3 scenarios never call this function (reach: 0 calls).
   - **D27212 has a sibling outside the unit (Observed in the source, not fixed: not this module's file).** The
     consumer, `Character::spell_apply_hit_effects`, reads the hit by its named fields (+0x2c in the 64-bit build), so
     the fix agrees with it. But `FX_FILL_HIT` in `game/unnamed_fx_0x489c40.cpp` (line 300, used by `fx_frame` for the
     hits of spell areas, missiles and the other effect objects, five places) copies the spell effect record with
     `memcpy((ubyte *)&(h) + 0x1c, ...)`: the same 32-bit offset, so in the 64-bit build it overwrites `item` and
     `power` and shifts kind, hit mask and amounts by four slots (Inferred from the offsets; the effect in the game is
     Unknown and should be looked at first: fx_frame's hits run in every fight). The same `SPELL_HIT_PARAMS` form fixes it.
   - Read-only claims of the check mode: `Character::is_enemy`, `get_max_stat`, `has_status`, `get_skill` and
     `get_resistance` write only locals (Observed in living_entity.cpp).
   - The D numbers are this round's, "round 4, spells, to renumber at merge"; DECISIONS.md is not edited. *Renumbered at the merge (2026-12-15): D27460-D27465 are now D27207-D27212, in DECISIONS.md; this page uses the new numbers.* The strict
     sweep of the unit stays 0 lost (32 matched).
   - **Found, not fixed (outside the unit; Inferred, for the lead and the owners of those units):** the original returns
     several float results in st0 unrounded, where every 64-bit function rounds at the return (the float ABI):
     `Character::get_resistance` for the elemental kinds 0-2 (`fadd` then `ret`, 0x4627a9), `Character::get_skill`
     (`fmul` / `fadd` then `ret`), `TextFile::ParseFloat` (`fiadd` then `ret`), `vector2::len` / `normalize` (the
     `fsqrt` result), and this unit's own `spell_target_value` (`1 - get_resistance`), `status_effect_modifier`
     (`level * 4 * 0.01`) and `spell_roll_amount`. Where a caller computes with the value before storing it, the
     64-bit build can differ in the last bit: `spell_roll_amount`'s `(1 - get_resistance(type)) * total` (damage),
     `summon_create`'s and `spell_prepare_cast`'s truncated levels from `get_skill`, `spell_place_ground_effect`'s
     `normalize() + 1.5` (and the division by the unrounded length inside `vector2::normalize`), the parser's
     `ParseFloat() * 0.01f` and `(ubyte)ParseFloat()`, and the callers of `spell_target_value` in ai_combat (scores)
     and living_entity. Fixing that class needs double returns under `MODERN_BUILD` in other units' headers; not done.
3. **Undefined behaviour of the original (Inferred from the code), and what the Rust does:**
   - `spell_prepare_cast` leaves bit 0 of its result word unwritten, and every slot its case does not write; the 0x65
     case recurses into a temporary of its frame and copies it whole (stack contents in bit 0, in slots 10-11 for
     mode 10, everywhere when the inner call returns early). The Rust updates the caller's slot as the C++ does and
     recurses into a copy of it; the check mode and the difftest leave those words out.
   - `spell_prepare_cast` of the creature spells 0x1c / 0x4f / 0x64 reads `created[0..3]`, which
     `spell_spawn_creature` leaves unwritten when it lists no friend (uninitialised locals). The Rust starts them NULL
     (a crash where the C++ reads stack garbage). In the game the caster itself is a friend, so they are written
     (Inferred). Not in the difftest; those calls run the C++ alone in check mode.
   - NULL targets read without a test: `spell_prepare_cast` 0x17 (source types 1-4), 0x18, 0x11, 0x0d and the
     `spell_target_value` calls of 0x21 / 0x67; `spell_cast_launch_effects` 0x0c / 0x65 / 0x67; `summon_create` with
     an existing handle; `cmd_summon` with no current character. Both languages crash the same way.
   - `spell_cast_execute`'s `where` is uninitialised on some paths (K301); the 64-bit build has FIXED_BUILD's K300
     start value. Not ported.
   - `spell_find_ground_points` is a do-while: `first == last` would loop for 2^32 steps. Its callers pass 7 -> 0 and
     8 -> 14.
   - `spell_effect_free` has no lower bound (a signed difference); copied, and the check snapshot adds a record outside
     the array.
   - Unbounded indexes copied with raw pointers: `spells[spell]`, `spell_group_skill[spell_get_group(spell)]` (-1 reads
     the word before the table), `skill_table`, `char_infos[ci]`.
4. **Step 4 (dual calls against the original): request to the lead.** The checker runs our VC6 build against Sum.exe,
   so it can see D27207 and the VC6 forms of the seven open functions; D27208-D27212 are 64-bit only and invisible to
   it. Requested (`[Hybrid] Dual=`, kind in brackets):
   - `spell_target_value` 0x47f2a0 (`f`): saves 18 (Murod), 19 (Pyrul), 09 (Phoenix Rider); reached 534 times in
     round 3's scenarios.
   - `spell_roll_amount` 0x47f4d0 (`f`, draws `rand`): saves 08 (Giant Salamanka), 09, 19.
   - `spell_cast_execute` 0x47c5d0 (`v`, D27207's caller; hits, effects and sounds in .bss pools): saves 04 (Undead
     Rider), 09. D27207's branch needs a weapon or armour triggered spell (source types 3 / 4), which none of the
     scenarios is known to cast (Unknown).
   - `spell_compute_resist` 0x47c510 (`v`), `spell_prepare_cast` 0x47abe0 (`i`, the result through the caller's
     stack) and `spell_cast_launch_effects` 0x47d420 (`v`, D27207): no scenario reaches them (0 calls); listed for a run
     that does.
   - Struck: `summon_create` and `spells_parse_table` (load files: vfx effects, the cutscene of a dragon summon, the
     table), `status_effect_modifier` and the other byte-matching functions (identical to the original by the sweep).

## Function ledger

Check mode: C = compared (both sides, snapshot), T = trace-only (the C++ alone in `--rust-check`). Coverage (rust-port
coverage rule): (a) reached beyond load in a round-3 scenario (reach.md of round 4) or at load in every scenario, to be
confirmed by the lead's plain / `--rust` trace runs; (b) the difftest, its per-function mutant caught. Every ported
function has its mutant in the difftest.

| Function | Address | Mode | Coverage |
|---|---|---|---|
| spells_parse_sound | 0x47a6c0 | T (advances the TextFile) | (a) at load, (b) |
| spells_free_strings | 0x47a760 | T (releases the pool) | (a) at exit, (b) |
| spells_reset_runtime | 0x47a770 | C | (a), (b) |
| spell_find_by_name | 0x47a7c0 | C | (a), (b) |
| spell_find_by_cast_id | 0x47a800 | C | (a) at load, (b) |
| spell_get_group | 0x47a830 | C | (a), (b) |
| spell_get_cast_effect | 0x47a870 | C | (a), (b) |
| spell_get_effect_1c | 0x47a880 | C | (a), (b) |
| spell_get_hit_effect | 0x47a890 | C | (a), (b) |
| damage_type_to_status | 0x47a8c0 | C | (a), (b) |
| status_effect_modifier | 0x47a9c0 | C | (a), (b) |
| spell_get_duration_ms | 0x47aa80 | C | (a), (b) |
| status_effect_duration | 0x47ab60 | C | (a), (b) |
| spell_prepare_cast | 0x47abe0 | C (the creature spells: C++ alone) | (b) |
| spell_compute_resist | 0x47c510 | C | (b) |
| spell_cast_launch_effects | 0x47d420 | T (effects, hits, summons) | (b) |
| spell_effect_pool_full | 0x47dfc0 | C | (a) spells-console-v3, (b) |
| spell_play_cast_sound | 0x47dfe0 | T (sound load and play) | (a), (b) |
| spell_play_hit_sound | 0x47e020 | T | (a), (b) |
| spell_play_sound_34 | 0x47e090 | T | (a), (b) |
| spell_place_ground_effect | 0x47e100 | T (effect, avoidance area) | (a), (b) |
| spell_find_ground_points | 0x47e280 | T (vfx nodes) | (a), (b) |
| spell_probe_ground_point | 0x47e330 | T (vfx nodes) | (a), (b) |
| spell_effect_obj_set_timer (with the inline set_xz) | 0x47e4d0 | T (effect, avoidance area) | (a), (b) |
| spell_spawn_hit_fx | 0x47e590 | T (effect, avoidance area) | (b) (the writer's blizzard scenario may reach it) |
| spell_missile_remove | 0x47e680 | C | (a), (b) |
| spell_launch_missile | 0x47e6c0 | T (vfx instance state) | (a), (b) |
| spell_fire_missile | 0x47e830 | T (missile effect) | (a), (b) |
| summon_create | 0x47e900 | T (characters, players, effects) | (a), (b) |
| summon_dismiss | 0x47f270 | T | (a), (b) |
| spell_target_value | 0x47f2a0 | C | (a), (b) |
| spell_roll_amount | 0x47f4d0 | C (rand in the snapshot) | (a), (b) |
| spell_effect_add | 0x47f660 | C | (b) |
| spell_effect_alloc | 0x47f690 | C | (b) |
| spell_effect_free | 0x47f6d0 | C | (b) |
| cmd_summon | 0x47f730 | T (creates a summon) | (a) spells-console-v3, (b) |

Left in C++ (7): `spells_parse_table` (a TextFile local whose destructor closes the file), `spell_spawn_creature`
(four Character list heads, constructed and destroyed), `spell_cast_execute` (its `spell_vec where` has a destructor,
D5508; it is empty, so the function could be ported if the lead decides the rule does not apply), the `spell_vec`
constructor, destructor and `operator=`, and the static initialisers (the two localize slot tables, the string pool,
the console command).

Counts: 36 ported, 20 compared, 16 trace-only; coverage (a) 29 (to be confirmed by the lead's runs), (b) only 7
(spell_prepare_cast, spell_compute_resist, spell_cast_launch_effects, spell_spawn_hit_fx, spell_effect_add / alloc /
free). (c): no whole function, but **the creature branch of spell_prepare_cast** (spells 0x1c / 0x4f / 0x64): it is
left out of the difftest (it reads spell_spawn_creature's unwritten results when no friend is listed), runs the C++
alone in check mode, and no scenario calls spell_prepare_cast. Its Rust is unverified.

## Traps (Observed in the clang x64 assembly, 2026-12-15)

- `No_resist` and `All_summons` are declared immutable extern statics in spells.rs, though C++ writes them (console
  commands); harmless within one call, but `static mut` would be the honest declaration (as items.rs does).

- An int operand is converted to double (`cvtsi2sd`); where clang proves the value exact it uses `cvtsi2ss` and a
  single-precision operation, which gives the same result. The Rust always converts to f64.
- `spell_roll_amount`: `(int)floor(...)` is `cvttpd2dq` then `cvtdq2ps` and a float add; the `total >= 0` test after
  `(1 - resist) * total` is a double compare against half the smallest negative denormal, the same as comparing the
  rounded float; `-party` is an `xorps` (so -0.0 for no party bonus).
- `spell_prepare_cast` returns its 0x34-byte struct through the caller's slot (NRVO) and updates the bit-field word in
  place (`and 1; or 0x7e`): the glue's `--rust` wrapper hands the Rust that slot.
- `spell_hit`'s cast parameters are at +0x2c in the 64-bit build (D27212); `spell_cast_request::item` is a `__ptr32
  __uptr` (zero-extended).
- `spell_compute_resist`: `magic + 0.5f - power * 0.04f` is computed as `(magic + 0.5) + power * -0.04` (exact
  negation, same value).
- `spell_find_ground_points` is inlined into `spell_place_ground_effect` in the C++ (its calls never reach the glue
  there); the Rust calls its own export.
- The difftest's mocks that the compared functions call must answer from their arguments, not from a call counter, or
  the `--check-glue` run's second side (the C++ after the restore) sees other answers.

## Check results (Observed, 2026-12-15)

| Test | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 100 passed (3 of them spells) |
| Difftest, seeds 1 and 7 | 0 differences in 200,000 + 100,000 cases (spell_prepare_cast and spell_cast_launch_effects get three times the cases) |
| Difftest `--check-glue` | 0 differences in 100,000 cases; the wrappers counted 0 |
| Mutants (`--mutate all`, 20,000 cases each) | 36 of 36 caught (7 to 479 differences each) |
| Mutants through the check wrappers (`--check-glue --mutate all`) | the 20 compared functions caught; the 16 trace-only NOT CAUGHT, as expected |
| Strict sweep of the unit (`VC6_STRICT=1 --only game/spells`) | 32 match, 7 differ, 0 lost (final tree) |
| Builds (through the lock) | `--rust` and `--rust-check` (rebuilt at 07:39 on the final tree), plain x64, `--config fixed` (VC6): unresolved 0, multiply defined 0 each; the `.addr` written beside both Rust exes. The 32-bit clang build was not built (it also defines `MODERN_BUILD`: D27208-D27211 then keep doubles on the x87, the original's values; D27212's `&power + 4` is +0x1c there, unchanged; Inferred) |

## The scenario

`tools/repro/spells-console.txt` (mine) called `cmd_summon` with `call0 47f730` and ended the process at frame 900 in
every run, plain included (game agent, Observed): a direct call has no console line for `process_command` to parse
(Inferred). Removed from this branch. The game agent's variant `spells-console-v3.txt` binds `summon golem` to a
console key and sends it with `postkey`; it ran, identical twice on plain and on the coverage build, and reaches
`cmd_summon` and `spell_effect_pool_full` (it is on the game agent's branch). Its variant 2, with the harness's
`summon 38` after the console golem, crashed every run at about frame 2,040 in `character_instance::sum_root_velocity`
(a second summon beside the first; Observed by the game agent, cause Unknown).

## What the lead must run

- The full sweep and check.mjs at the merge (this branch ran the unit's strict sweep and the four builds above).
- `node tools/rust-spells-difftest.mjs`, `--check-glue`, `--mutate all`.
- The scenarios that reach the unit, plain against `--rust` and `--rust-check` (reach.md: phoenix-console, khosani-lab,
  small_bosses-murod, lateboss-pyrul, undead-rider, ai_combat-summons, the Giant Salamanka saves ...), and
  spells-console-v3. **Note:** D27207-D27212 change the 64-bit plain build too (the float fixes and the spell_hit
  offset), so a plain-against-round-3 trace difference in a spell scene can come from them; with them reverted the
  round-3 plain build is the reference.
- The `rust spells:` report lines (`NOT CALLED`, `differs`) in experimental.log.
- The dual calls of step 4.
