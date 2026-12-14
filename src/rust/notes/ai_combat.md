# ai_combat: round 3 notes (2026-12-14)

Module `ai_combat`: the unit `src/decomp/game/unnamed_ai_combat_0x4bce60.cpp` (Sum.exe 0x4bce60-0x4c0245), the AI's
combat mode: the approaches (random offset, attack points, attack slots), the combat decision `combat_approach`, the
ready stance, the melee / ranged / close strikes, the spell choice of casters and healers, and the dispatcher
`ai_state::mode_combat_frame`. About 1,450 C++ code lines; 28 entries in `vc6-matches.txt` (24 match, 4 differ); tags:
1 `unsure`, 4 `likely` (one of them the empty initialiser), the rest `exact`.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (base c1d8f89 checked, Sum.exe copied, brief read) | 16:39 |
| End of the pre-port check | 16:51 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-3 and 5)

**Open functions (Observed, 2026-12-14).** `VC6_STRICT=1 node tools/vc6-compare.mjs` on the unit: 24 match, 4 differ,
the same four as `vc6-matches.txt`. Tagged `likely` / `unsure`: the same four plus `init_empty_4bce70` (a bare `ret`,
no source text). Each of the four was read against `node tools/asm.mjs fn ADDR` and set side by side with our VC6
listing (`tools/vc6-compare.mjs --keep`, `tools/vc6-side.mjs`), every float sequence included:

- **0x4bd2a0 approach_attack_slot** (unsure; 1848/1848 bytes, frame 0xc8 against 0xb8, then register choice): the
  edge distance and `within_attack_radius`; `dest = pos + centre_offset` (y, z through rounded temporaries, x on the
  stack, both sides); the lead test (`forward_speed > 0`, `< 0.1` gives 100, else `dist / forward_speed`;
  `!(dist < 5) && lead > 0`); `reach = target_r + owner_r + attack_range - 0.2` (the same `fadd`/`fsub` order on both
  sides); the target-point branch (frees `attack_point_users[_unk7c]`); the free-slot scan (`obj_from_handle(h) == 0 ||
  h == owner->handle`); the slot positions `dir * reach + dest` (x product unrounded on the stack, y and z rounded:
  the same on both sides, D9610); the nearest-slot scan; the slot-mid switch, decoded from the jump table at
  0x4bd9ac: sums 2 / 4 / 6 give sum / 2, 3 gives 4, 5 gives 0, others -1; `mid = mid * reach + (pos + centre)` (the
  original adds `pos.x + centre.x`, ours `centre.x + pos.x`: one rounding of the same two floats, equal); the two
  straight-walk tests; the retry on a slot that is not navigable (back to the scan, `found` cleared); the waypoint's two
  directions (all three components, then y = 0, `normalize_safe`, flag 2); `ms = min(best * 0.3, 2.5) * 1000` through
  `_ftol` (one `fmul`, `fcom 2.5`, `fmul 1000` on both sides); the fallback (nearest navigable point, path with the
  reach as bias, `claim_attack_slot(.., 1000, -1)`). No behavioural difference.
- **0x4bda50 combat_approach** (likely; 649/655 bytes, first difference +0xe8): the boss branch loads `owner->info`
  once in the original and twice in ours; the order of the `boss_get_move_range` argument pushes differs, but that
  function only writes its two arguments (boss_ai.cpp 0x4a26f0, Observed) and combat_approach never reads them. The
  rest is the same instructions one line later. `attack_radius + 0.2 > dist` is the unrounded sum on both sides. No
  behavioural difference.
- **0x4bdce0 combat_toggle_ready_stance** (likely; 953/953 bytes): the prologue order, `ready` in `bl` against `al`
  and the epilogue order. The stance blend (`fild elapsed; fmul 0.002; fcom 0.5 ...; fmul pi; fcos; fadd 1; fmul 0.5`,
  then `1 - s`) is the same on both sides; the x87 code keeps `t` unrounded, as our VC6 output does (a compiler matter:
  the 64-bit build rounds `t` to float at its store). No behavioural difference.
- **0x4bea80 choose_support_spell** (likely; 285/285 bytes): `ebx` and `ebp` swapped; nothing else. No behavioural
  difference. (The 64-bit build compiles the `FIXED_BUILD` branch, G229, which the original does not have.)

**C++ fixes:** none needed (no D number taken).

**Undefined behaviour of the original, and what the Rust builds do** (Observed in the code; the effect Inferred):
- **combat_cast_frame's `list[10]` is never initialised.** `consider_life_drain` adds its running total to each
  record's old `score` (`score += total`), which nothing in this call may have written (only
  `consider_blind_or_silence` past its 30 % roll sets every score first); `consider_area_spell` reads `dist`, which
  G241 (FIXED_BUILD) fills for the group list but not for the record `choose_offensive_spell` appends for the current
  target. **In the Rust builds only** (`#ifdef RUST_AI_COMBAT` in the unit, ai_think's precedent) both sides start
  the list zeroed; the shipped, fixed and plain x64 builds are unchanged.
- **The healer list overrun:** with 10 live enemies in the target's group, none of them the owner, the healer branch
  writes `list[10]` (one past the array). The Rust's list has 11 records and counts the event "healer list overrun".
- **approach_target_point without a free point** writes `target->ai.attack_point_users[-1]` (the fifth attacker
  slot's timer, NOTES.md). Kept in the Rust by the same byte offset; counted as the event "attack point -1".
- **choose_offensive_spell with 10 records and the target not among them** leaves `*out` NULL and
  `rate_spell_targets` reads through it (both crash alike; not reachable with the caller's lists unless a group has
  ten enemies).
- No loop that cannot end: the slot retry loop drops one slot per pass; the goal loop in `mode_combat_frame` ends when
  `goal_find` finds no attack goal.

**Step 4 (dual calls against the original in the game): a request to the lead.** The four non-matching functions keep
their state in Sum.exe's `.data`/`.bss` (characters, AI states, the path-node pool, the spell timers), except as noted:
- run 1: `0x4bda50 b` (combat_approach), `0x4bea80 i` (choose_support_spell), `0x4bdce0 b`
  (combat_toggle_ready_stance);
- run 2: `0x4bd2a0 b` (approach_attack_slot, alone: combat_approach calls it, and a callee listed with its caller is
  not checked).
- Caveats: `combat_toggle_ready_stance` calls `play_move`, which writes the heap-allocated `character_instance`
  (Observed: `new character_instance`, characterinfo.cpp); the checker does not copy the heap, so a call that starts a
  stance move can show a false difference (the other calls only read it). `choose_support_spell` in the hybrid is the
  original's pick (no FIXED_BUILD); G229's branch is covered by the difftest only.
- Saves: 09-phoenix-rider, 04-undead-rider and 02-iron-golem (AI combat on both sides at once; the healer and the
  stance change come with the party's combat).
- Not done in this round (the porting agent may not run the game).

## The port

Files: `src/rust/pathfinding/src/ai_combat.rs` (the Rust, 1,959 non-blank non-comment lines for 1,447 C++ code
lines), `src/decomp/modern/rust_ai_combat.cpp` (the glue: shims `rs_cb_ac_*`, the forwards, check mode),
`src/decomp/include/engine/rust/ai_combat_rust.h` (layout asserts, `ai_state_ac_cpp`, declarations), the rename
windows in the unit, `tools/rust-ai_combat-difftest.mjs` with `src/rust/pathfinding/src/ai_combat/difftest.cpp` and
`difftest_root.rs`. The shared helpers are used as they are (`rs_counters!`, `cvtt`, `sqrt_f64`, `fabsf`, `RG_MODULE`,
`RG_NESTED`, `RG_TRACE_ONLY`, `RG_CPP_REF`, the snapshot with `rg_snap_rand`); no device of its own.

The C++ unit changes only under `RUST_AI_COMBAT`: the 28 windows, the include, and combat_cast_frame's list (11
records, zeroed; "Undefined behaviour" above). The shipped, fixed and plain x64 builds compile the same code.

**Floats (Observed in the clang x64 assembly of the unit, 2026-12-14).**
- Unrounded double compares: `dist < attack_range + 0.2f` (within_attack_radius), `attack_radius + 0.2f > dist`
  (combat_approach). clang folds `(float)x >= 0.5f` and `len() > 0.1f` into double compares against the rounding
  midpoints: the same results as rounding first, which the Rust does.
- One double expression rounded once: approach_attack_slot's reach (`owner_r + target_r + attack_range - 0.2`) and
  `ms` (`best * 0.3` with `minsd 2.5`, `* 1000`, `cvttsd2si`); rate_spell_targets' `score * weight - cost / ap * 5`
  (the short AP converted straight to double, the division unrounded) and `weight += r * 5`; consider_poison's
  `total += hp / (float)max` (the division in double); consider_life_drain's `total += 1 / (_unk690 + 1) * 0.5`; the
  recovery scaling `(1 - (float)((float)rem / (double)(rec * 1000))) * r`; `50 - frac * 100`.
- Single operations in f32: the vector operators (each component), `frac = hp / (float)max`, `dist *= 0.44444445f`,
  `rating * 1.25` (exact as one rounding), the running totals.
- The stance blend: `t` rounded to float, then the CRT's double `cos(t * pi)`, cast to float, `(c + 1) * 0.5` rounded.

**Left in C++:** nothing with code. `init_empty_4bce70` / its entry 0x4bce60 have no source text; `cast_result_zero`
(a static inline helper, D23002) is inside combat_approach in the Rust (`== 0`).

## The function ledger (28 ported)

Coverage classes: (a) reached by a scenario (reach.md, 2026-12-14; class (a) holds once the lead's plain-vs-`--rust`
runs are identical), (b) difftest with a caught mutant (all 28), (c) unverified (none).

| Function | Address | Ledger | Class |
|---|---|---|---|
| within_attack_radius | 0x4bce80 | check mode | (a) 113,050; (b) |
| approach_random_offset | 0x4bcea0 | trace-only (path, set_mode, mp) | (a) 152; (b) |
| approach_target_point | 0x4bcff0 | trace-only (path, attack points) | (a) 174; (b) |
| approach_attack_slot | 0x4bd2a0 | trace-only (path nodes, claim) | (a) 3,310; (b) |
| combat_start_approach | 0x4bd9c0 | trace-only (timer, set_mode) | (a) 3,462; (b) |
| combat_approach | 0x4bda50 | trace-only (goals, set_mode, attack_range) | (a) 9,705; (b) |
| combat_toggle_ready_stance | 0x4bdce0 | trace-only (play_move, flags, timer) | (a) 12,479; (b) |
| chase_target_until_in_range | 0x4be0a0 | trace-only (path, claim) | (b) only (never reached: Luminar) |
| combat_close_in | 0x4be280 | trace-only (set_mode, follow_path) | (a) 21,695; (b) |
| combat_face_target | 0x4be470 | trace-only (turn_towards, approaches) | (a) 100,026; (b) |
| combat_melee_attack | 0x4be5f0 | trace-only (combat update, claims, guards) | (a) 92,450; (b) |
| combat_ranged_attack | 0x4be760 | trace-only (combat update) | (a) 7,620; (b) |
| combat_follow_and_strike | 0x4be840 | trace-only (follow_path, combat update) | (b) only (never reached) |
| combat_close_strike | 0x4be8a0 | trace-only (go_idle, add_attack) | (b) only (never reached) |
| ai_score_support_targets | 0x4be940 | check mode (the list) | (a) 1,029; (b) |
| choose_support_spell | 0x4bea80 | check mode (list, *out, rand) | (a) 1,029; (b) |
| rate_spell_targets | 0x4beba0 | check mode (the choice, count, total) | (a) 485; (b) |
| consider_blind_or_silence | 0x4bee40 | check mode (list, *out, rand) | (a) 80; (b) |
| consider_area_spell | 0x4befe0 | check mode (rand) | (a) 143; (b) |
| consider_power_leech | 0x4bf0c0 | check mode (list, rand) | (a) 71; (b) |
| consider_death | 0x4bf1d0 | check mode (list, rand) | (a) 71; (b) |
| consider_poison | 0x4bf320 | check mode (list, rand) | (b) only (never reached) |
| consider_jade_beam | 0x4bf460 | check mode (list, rand) | (b) only (never reached) |
| consider_life_drain | 0x4bf5a0 | check mode (list, rand) | (b) only (never reached) |
| choose_offensive_spell | 0x4bf700 | check mode (list + the appended record, *out, rand) | (a) 80; (b) |
| combat_cast_frame | 0x4bfaa0 | trace-only (goals, process_goals, approach) | (a) 6,662; (b) |
| alert_guards_of_target | 0x4bfed0 | trace-only (retaliate, add_attack) | (a) 90,849; (b) |
| mode_combat_frame | 0x4bff60 | trace-only (everything above, boss_ai_frame) | (a) 198,179; (b) |

Totals: 28 ported, 12 check mode, 16 trace-only; (a) 22 (pending the lead's runs), (b) 28, of them 6 class (b) only;
(c) none. No hot function needs sampling: the most called compared one, within_attack_radius (113,050 calls over 49
runs), writes nothing and snapshots nothing.

**Check mode and nested modules.** The compared functions call only getters and frand (list in the glue's header
comment); none calls into another round-3 module's writing code, so other modules' calls nested inside these snapshots
cannot write anything uncovered. The trace-only functions call ai.cpp, ai_move, ai_think and boss_ai by their C
names; those modules decide their own check mode. choose_support_spell is also called by ai_groups (the snapshot
covers the caller's `count` records).

## Tests (Observed, 2026-12-14)

| Test | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 61 passed (4 new: mid slots, claim ms, recovery scale, spell score) |
| `node tools/rust-ai_combat-difftest.mjs --cases 280000` | 0 differences, 10,000 calls of each of the 28 functions |
| `node tools/rust-ai_combat-difftest.mjs --mutate all` (20,000 cases each) | 28 of 28 caught (1 to 715 differences in about 714 calls of the mutated function); mode_combat_frame's first mutant (the AIS_22 2.5 s test) was not caught, replaced by `priority = 0` (caught, 8 in 3,571 at 100,000 cases) |
| `link-build --config experimental --compiler clang --arch x64`: `--rust`, `--rust-check`, plain; `--config fixed` (VC6) | each: 259 units, unresolved 0, multiply defined 0 (the first `--rust` failed: `rs_combat_ranged_attack` already exported by the round-1 combat module; every export of this module is now `rs_ac_<name>`) |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --only unnamed_ai_combat --check src/decomp/vc6-matches.txt` | 24 matched, 0 lost (the same 4 differ) |

Times: first build of the Rust 17:00; port, difftest, mutants done 17:12; lock builds 17:31-17:37 (waited about 22 min
for a slot); end 17:38.

## What the lead must run

1. The existing scenarios plain vs `--rust` and vs `--rust-check` (22 of 28 functions reached, reach.md); the
   `rust ai_combat:` lines give the counts and the events "attack point -1" and "healer list overrun".
2. Step 4's dual calls (above), two runs.
3. Shared-file request: list `tools/rust-ai_combat-difftest.mjs` in docs/tools.md. For the next round: prefix every
   module's Rust exports (`rs_<module>_` or similar); bare `rs_<name>` clashed across modules here.
