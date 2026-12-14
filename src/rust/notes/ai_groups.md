# ai_groups: round 3 notes (2026-12-14)

Module `ai_groups`: the unit `src/decomp/game/unnamed_ai_groups_0x492b00.cpp` (Sum.exe 0x492b00-0x493e41): ten AI
groups of up to six members that share an enemy list and think together every 1-2.5 s (who attacks whom, the casters'
support spells), and the `party_controller_check` console toggle. 18 compiled functions (all byte-match), 2 static
initialisers of the group array, 2 of the console object. About 330 code lines. The second shared-data module of
round 3 (design: `objects-design.md`; the first module: `objects.md`, same agent).

Files: `src/rust/pathfinding/src/ai_groups.rs`, `src/decomp/modern/rust_ai_groups.cpp`,
`src/decomp/include/engine/rust/ai_groups_rust.h`, the windows and data guard in the unit,
`tools/rust-ai_groups-difftest.mjs` with `src/rust/pathfinding/src/ai_groups/difftest.cpp` and `difftest_root.rs`, and
the scenario `tools/repro/ai_groups-console.txt`.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (shared with objects) | 16:39 |
| End of the pre-port check (both modules) | 16:49 |
| First build of the Rust module (cargo) | 17:10 |
| Difftest at 0 differences (first run) | 17:13 |
| Every mutant caught | 17:16 |
| End | (below) |

## Pre-port check

**Steps 1-2 (Observed).** All 18 compiled functions byte-match Sum.exe (`vc6-matches.txt`), every tag `exact`. **No
C++ fix.** The 64-bit build compiles the `FIXED_BUILD` forms of three functions (G211 `think_style1` returns after its
order; C210 `think_caster` counts a member once; G210 `collect_enemies`' cone test `>=`): ported in those forms only.

**Step 3, undefined behaviour (Observed in the code):**
- `ai_group_remove_member`: the `-1` after the shift is written to `members[j]` with the loop variable after the loop,
  so `j` is 6 (the field `num_enemies`) whenever the member was found, and 7 (`enemies[0]`) for a full group without
  the member. Kept: the Rust writes through the same raw offset; the event counter `remove_member writes past
  members[]` counts it (it is the common case, not an error path: expect it to be high).
- `ai_group_think_caster`: `boss_target list[6]` is stack memory the C++ leaves uninitialised where the code does not
  write it (`dist`, and the records past the member count); `choose_support_spell` receives it. The Rust's is zeroed.
  Without `FIXED_BUILD` (C210) the candidate count can reach twice the members and index past `list[6]`; the 64-bit
  build has the fix, so it does not.
- `ai_group_think_caster`'s `foe` loop reads `ai_think_enemies[i]->combat` without a NULL test (the original's;
  `collect_enemies` never stores NULL there, a stale entry could be). Kept.
- Unchecked indexes kept as raw offsets: `members[count]` in `add_member` (count is at most 6), `ai_think_members[n]`
  in `collect_enemies` (n at most `count`), `ai_think_enemies[i]` for `i < num_enemies`.

**Step 4, dual calls: struck.** Every function byte-matches Sum.exe.

## Design (objects-design.md)

- Rust statics under the C names: `ai_groups` (10 x 0x54, padded to 848 by the 16-byte alignment), `ai_think_enemies`
  (10 pointers), `ai_think_num_members`, `ai_think_members` (6). They start as the C++ array constructor left them:
  zero, every timer -1. The unit's definitions are under `#ifndef RUST_AI_GROUPS`; `Party_controller_check` and the
  console object stay C++.
- C++ writers outside the ported code (grep, Observed): through `c->ai.group`, `player.cpp:508` (the leader) and
  `level_scripts.cpp:428-429` (`read_groups`: the flags and `timer.SetTimeout(0)` after `ai_group_create`).
  `level_scripts.cpp:373` (`write_groups`) **reads** the groups by name (the brief called it a write). Readers through
  `ai.group`: spells.cpp, boss_ai.cpp, gameplay.cpp, ai_combat, ai_think (its C++ and its round-2 Rust), ghost_rider,
  machival. Re-grepped for `group->` writes and `->timer.` calls (advisor, 2026-12-14): only those two.
- One instance in the check build; the layout record `rs_ai_groups_layout` is checked by the glue at the first frame
  (`rust ai_groups: layout same: ...`).

## Floats (Observed in clang's x64 output of the unit, 2026-12-14)

- `combat_think`: `a / b > 0.4f` and `think_caster`: `ap / (float)max > 0.25f`, `foe / own > 3.0f` divide in double
  (`divsd`) and compare unrounded; the short AP converts straight to double.
- `think_caster`: `frac = hp / (float)max` is `divss`; the score is double (`mulsd` / `subsd` / `addsd`) rounded once
  (`cvtsd2ss`); clang folds `score > 0.0f` into `double > 2^-150`, the same as rounding first; `own += rating`,
  `total += score`, `score /= total` are float operations.
- `collect_enemies`: the direction is three float differences, the dot product double in the order x, z, y against
  `(double)0.71f`; `fabsf` of the float difference compared with 3.0f; `distance` returns a float compared as floats.

## Function ledger

| Address | Function | Status | Check build | Reach (reach.md) | Class |
|---|---|---|---|---|---|
| 0x492b30 | ai_groups_reset | ported | compared (all groups) | load/exit | a (load) + b |
| 0x492b60 | ai_groups_restart_timers | ported | compared (all groups) | 51 | a + b |
| 0x492ba0 | ai_group_create | ported | compared (all groups, c->ai.group) | 62 | a + b |
| 0x492c50 | ai_group_add_member | ported | compared (the group, c->ai.group) | 123 | a + b |
| 0x492ca0 | ai_group_remove_member | ported | compared (the group, c->ai.group) | 221 | a + b |
| 0x492d30 | ai_groups_frame | ported | trace-only (orders) | 184,407 | a + b |
| 0x492db0 | ai_group_combat_think | ported | trace-only (orders) | 1,957 | a + b |
| 0x493000 | ai_group_count_helpless | ported | compared (result) | 4,352 | a + b |
| 0x493040 | character_is_helpless | ported | compared (result) | 1,237 | a + b |
| 0x493080 | ai_member_skips_group_orders | ported | compared (result) | 2,873 | a + b |
| 0x4930d0 | ai_group_think_style0 | ported | trace-only (orders) | 425 | a + b |
| 0x493220 | ai_group_order_attack | ported | trace-only (goals, combat mode) | 263 | a + b |
| 0x493290 | ai_group_think_style1 | ported | trace-only | 269 | a + b |
| 0x493570 | ai_group_think_style2 | ported | trace-only | 115 | a + b |
| 0x4936c0 | ai_group_think_caster | ported | trace-only (casts) | 1,403 | a + b |
| 0x493ac0 | ai_group_collect_enemies | ported | compared (the group, the think arrays, rand) | 1,957 | a + b |
| 0x493ce0 | ai_group_shuffle_enemies | ported | compared (the group, ai_think_enemies, rand) | 1,932 | a + b |
| 0x493d90 | cmd_party_controller_check | ported | trace-only (prints) | 0 | b (a if the lead runs `ai_groups-console.txt`) |

Static initialisers: the group array's two (0x492b00, 0x492b10) are replaced by the Rust static's initialiser (zero,
timers -1); the console object's two (0x493d60, 0x493d70) stay C++. **Counts: 18 ported (10 compared, 8 trace-only), 0
left in C++.** Classes: 17 (a) + (b), 1 (b) only (pending the new scenario), 0 (c).

## The difftest (Observed)

`node tools/rust-ai_groups-difftest.mjs [--cases N] [--seed S] [--mutate NAME|all]`. One instance as in the check
build. Twelve fake characters (handles, types, positions, forward vectors, flags, AI flags / target / group / first
goal flags, HP, AP as a short, view ranges; some on the living list) and an answer table per character for every query
(statuses, combat style, max HP / AP, line of sight, is_enemy, modes, engaged and attacker counts, cast permissions,
attack ratings, the support spell and its pick, the player flags); random groups and think arrays; one case in two of
the caster / combat-think rows set up for the caster's second stage (weak members, strong enemies). The mocks log
every call with its arguments (floats by bits; the support spell mock logs the candidate list); rand, frand and the
console's `arg_type` replay the same sequence on both sides.
- **360,000 cases (20,000 per function), 0 differences** (6 s); **18 of 18 mutants caught** (`--mutate all`, 20,000
  cases each, e.g. reset 1,112 of 1,112, the caster's group spell 35, the cone constant 2, style0's nearest pick 2).
- The first `--mutate all` missed three: two were rounding / equality mutants that random data does not reach
  (`(float)(a / b) > 0.4f`, `d <= best_dist`; replaced by logic mutants) and the caster's second stage was never
  reached (the generator now builds it). A float-precision mutant of the caster's score (rounding each operation)
  stays uncaught: the score reaches the outside only through the member picked by `frand`; its order was read in the
  assembly instead (above).

## Results of the required checks

(the builds are listed at the end of this file)

## What the lead must run

1. The scenarios plain against `--rust` and `--rust-check`. The state trace does not hash the groups (Observed:
   `modern/repro.cpp` hashes each character's AI record, its modes, targets and goals, which the group orders set):
   the groups' effects are visible, the groups themselves are not. In `--rust-check`, `grep "rust ai_groups"
   experimental.log`: `layout same`, no `differs` line.
2. The new `tools/repro/ai_groups-console.txt` (testsaves/02-iron-golem.sav; the console command, three argument
   forms) plain against `--rust`: the trace must be identical (nothing reads the variable).
3. Optional: `node tools/rust-ai_groups-difftest.mjs --cases 1000000`, `--mutate all`.

## Open risks

- **The check wrappers have not run yet** (the difftest calls `cpp_*` and `rs_*` directly): the lead's
  `--rust-check` run is their first test.

- `ai_group_remove_member`'s write past `members[]` lands on `num_enemies` in both builds; in the plain 64-bit build
  that is the same field (the struct has no pointer, so its layout is the 32-bit one).
- Another module whose difftest links the whole library and defines its own `ai_groups` stand-in would now fail to
  link (duplicate symbol). None does today (grep).

## Results of the required checks, both modules (Observed, 2026-12-14)

| Check | Result |
|---|---|
| `cargo test --release` | 59 passed (new: the objects data's sizes, the groups' initial state and sizes) |
| `--config experimental --compiler clang --arch x64 --rust` | 259 units, `unresolved 0; multiply defined 0` (17:49) |
| the same with `--rust-check` | `unresolved 0; multiply defined 0` (17:44) |
| plain x64 clang, `--config fixed` (VC6) | both `unresolved 0; multiply defined 0` |
| `VC6_STRICT=1 vc6-sweep --only game/objects\.cpp` / `--only unnamed_ai_groups_0x492b00` | 40 of 40 and 18 of 18 matched, **0 lost** (a first run with `(a\|b)` in the regex failed: cmd.exe, which the build lock's `shell: true` uses, took the `\|` as a pipe) |
| objects difftest | 270,000 cases, 0 differences; 27 of 27 mutants caught |
| ai_groups difftest | 360,000 cases, 0 differences; 18 of 18 mutants caught |

**No C++ definition of the Rust-owned data in the `--rust` exe (Observed, llvm-nm and the map, 17:49):**
`llvm-nm --defined-only` of `game_objects.obj`, `game_unnamed_ai_groups_0x492b00.obj`, `modern_rust_objects.obj` and
`modern_rust_ai_groups.obj` lists for the 13 names only `R .refptr.<name>` (MinGW's references to an external), and
defines `obj_active_list` and `Party_controller_check` (C++'s). The map places all 13 in
`pathfinding-*.rcgu.o`: `.data$ai_groups` (0x350 = 848, align 16), `.data$obj_handle_max`, `.data$obj_handle_next`,
`.bss$ai_think_enemies` (0x50, 16), `.bss$ai_think_members` (0x30, 16), `.bss$ai_think_num_members`,
`.bss$item_obj_pool` (0x30e10 = 200,208, 16), `.bss$num_objects`, `.bss$obj_free_list`, `.bss$obj_slots` (0x5dc0 =
24,000, 16), `.bss$obj_slots_unk_9438a8`, `.bss$obj_used_list`, `.bss$objects_initialized`.

**Times:** builds queued for the shared lock from 17:04 to 17:42 (the lock polls; 2,582 s for the first slot); end of
the work 17:50. Code lines ported: objects about 440, ai_groups about 330.
