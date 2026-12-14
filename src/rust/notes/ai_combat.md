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
