# ai_think: round 2 notes (2026-12-13)

Module `ai_think`: the unit `src/decomp/game/unnamed_ai_think_0x4b5140.cpp` (Sum.exe 0x4b5140-0x4b77ef), the AI think
unit: the party formation, the target scoring and the attack target choice, following a character, the goal
handlers, the attack-slot spreading of the party's enemies, and `ai_state::think`. About 906 C++ code lines from the
first function on (code and its data); 29 entries in `vc6-matches.txt` (25 match, 4 differ); tags: 4 `likely`,
4 `unsure` (counting the four empty think hooks under one tag), the rest `exact`.

Files: `src/rust/pathfinding/src/ai_think.rs` (the Rust), `src/decomp/modern/rust_ai_think.cpp` (the glue),
`src/decomp/include/engine/rust/ai_think_rust.h` (layout asserts, declarations), the rename windows in the unit,
`tools/rust-ai_think-difftest.mjs` with `src/rust/pathfinding/src/ai_think/difftest.cpp` and `difftest_root.rs`,
the scenario `tools/repro/ai_think-stealth.txt`.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (base fast-forwarded to baa4bf8, brief read) | 22:00 |
| End of the pre-port check | 22:08 |
| First build of the Rust (cargo, the game library) | 22:25 |
| `--rust` and `--rust-check` x64 builds linked (unresolved 0, multiply defined 0) | about 22:31 |
| Difftest: 0 differences; 32 of 32 mutants caught (after the steering, 22:39) | 22:39 |
| End (all builds, sweep, check.mjs, notes, commit) | 22:41 |

Seven agents shared the machine: one full x64 build took 3 to 10 minutes.

## Pre-port check (rust-port.md "Before porting a module", steps 1-3 and 5)

**Open functions (Observed, 2026-12-13).** The four entries that differ in `vc6-matches.txt` are also the four with a
`likely` / `unsure` tag that have code: `pick_attack_target` 0x4b5900 (likely), `goal_do_travel` 0x4b62a0 (likely),
`ai_choose_attack_slot` 0x4b6a90 (likely), `party_spread_attackers` 0x4b6c10 (unsure). Each was read in full against
`node tools/asm.mjs fn ADDR`, and `VC6_STRICT=1 node tools/vc6-compare.mjs` on the unit gives the first difference:

- **0x4b5900 pick_attack_target** (401/401 bytes, first difference +0x19, the EH frame setup of the profile_label):
  the target re-validation (`[eax+0x320] & 0x80`, CF_DEAD), the reach test (`fcompp` of the distance against
  `attack_radius * 1.5 + 2.0`, return when below), the type-9 return, the query fields (self, max_attackers, best =
  fov_range +0x220, result 0, rating 0), the scan, the keep test (`living_from_handle(cur)` only with a result), the
  table index `[owner team * 4 + best team]` (0x581bb0) times 10: all as the C++. No behavioural difference.
- **0x4b62a0 goal_do_travel** (314/314 bytes, +0xc8: the keep flag's stack slot, D19802): the mount's `path_to`
  arguments (mount pos / layer / pos / layer / 0 / mount size / false / true), both `set_mode(2, 0)`, the walk flag
  `(goal_flags >> 4) & 1`; without a mount the type-7 `clear_action_anims`, the keep flag `~(goal_flags >> 9) & 1`.
  No behavioural difference.
- **0x4b6a90 ai_choose_attack_slot** (301/381 bytes, frame 0x38 against 0x44, D9810): D17005's
  `second_dot = best_dot` confirmed (0x4b6b94-0x4b6b9a); the sign `setle / dec / and 2 / dec`; the tail
  `fabs; fst; call _CIasin; fmul 0.7957747; fimul sign; fiadd best`, +5.0 below 0. The x87 precision differences
  (the dot kept unrounded for the compares, the asin of the unrounded value, the result returned in st0) are the
  ones D9600 / D9810 describe: last-bit, not behaviour, and D9810's dual calls found the values equal (18 of 18).
  The 64-bit build rounds each of them to float (clang calls `asinf`); the Rust copies the 64-bit build.
  *Corrected 2026-12-14: the tail was read but not set against our VC6 output, which had `fimul sign` before the
  `fmul`. That order is not last-bit-neutral (D27200; see "The slot fraction's multiply order" below).*
- **0x4b6c10 party_spread_attackers** (1547/1547 bytes, +0x8: the frame, 0xc0 against 0x90): the 2 s timer test
  (`elapsed` first, `valid` only when not elapsed), the target scan (sub-mode 0x22 returns, `num_target_points` word
  at +0x188), the two-attacker case (`list[1] - list[0] < 0.75` else continue, slot `list[0] + 1.0` with pick 1),
  the gap scan with its wrapped indexes (`(i + 1) % n` by `idiv`, `j = i - 1` or `i + n - 1`, `jj = i - 2` or
  `i + n - 2`, kept as byte offsets 8n - 16 + 8i in the binary), the thresholds 0.75 (0x580e04), 2.0 (0x580200), 1.5
  (0x580210), the move (`floor` then `_ftol`, s1 = 0 at 5, `frac = slot - s0` stored, `1 - frac` stored, the two
  `attack_slot_direction`, `normalize_safe`, the radii t then m plus attack_range (+0x34) times 0.66 (0x581b24),
  `pf_point_is_navigable`, `path_find_new(&m->pos, layer, &dest, layer, size, 0)`, `set_mode(3, 0x22)`): all as
  the C++. Two things that are not decompilation errors: (1) the binary keeps several float temporaries on the x87
  stack (the radius sum `r`, the centre's x, the x product of `dir`), where the 64-bit build rounds them at the C++'s
  float stores; the VC6 source form gives exactly that code, so the source is right and the difference is the
  compilers' (last bit, Inferred: negligible for a navigable-point test). (2) VC6's `fcomp; test ah, 1; je` takes a
  NaN as "less" in the `< 0.75` tests, clang as not less: a whole-project difference of the two compilers, not of this
  unit (a slot is NaN only when `asinf` sees a cross product above 1 by rounding; Inferred: rare).
- The trivial ones: 0x4b5150 `init_empty_4b5150` and 0x4b71b0 `atexit_nop_4b71b0` are bare `ret`s (Observed); the
  four empty think hooks are folded into `empty_function` 0x4f13e0 (the tag's doubt is only whether they are four
  functions and their names).

**C++ fixes:** none needed (no D number taken). *Corrected 2026-12-14: one, D27200, after the dual calls (below).*

**Undefined behaviour of the original, and what the Rust builds do** (Observed in the code; the effect Inferred):
- **party_spread_attackers' slot of 5 or more.** The slot `list[i].slot + 1.0` (or `+ 0.75`) is wrapped only when
  below 0, and `ai_choose_attack_slot` returns up to about 5.25, so `s0 = floor(slot)` can be 5 or 6 (s1 6 or 7).
  `ai_state::attack_slot_direction` (ai.cpp 0x4726d0, `cmp eax, 4; ja` to the `ret`) writes nothing for those, so the
  move's `sd` is read uninitialised (the binary's `[esp+0x34]` holds whatever the stack had). **In the Rust builds
  only** (`#ifdef RUST_AI_THINK` in the unit, the pathfinding module's precedent) both sides start `sd` at zero: the
  direction is then 0 (normalize_safe makes it (1, 0, 0)) or the other slot's alone. The shipped, fixed and plain
  x64 builds are unchanged. The Rust counts each such move in the event slot "spread slot out of range" (the report's
  total line). If the lead's plain-vs-`--rust` comparison ever differs in a spread move, look here first: the plain
  build reads stack garbage there. Game-bug candidate (the missing wrap at 5), not checked in the game; not entered
  in game-bugs.md (needs the game).
- **ai_choose_attack_slot without a best slot** (every dot NaN): `attack_slot_direction(-1)` writes nothing and `sd`
  keeps slot 4's direction (defined in both). Counted as the event "choose_attack_slot without a best slot".
- **group_assign_formation's `members[5]`** is filled from the whole living list (everyone whose AI group is the
  owner's): a sixth member would overrun the C++'s stack array. A group has at most six members, so at most five
  others (Inferred). The Rust's index check stops the game instead.
- **pick_attack_target's team table** `[get_team()][get_team()]` is not bounded (teams 0..3 in the game, Inferred);
  the Rust's index check stops the game on another value.
- **NULL dereferences kept as in the C++** (both crash alike): `formation_slot_position` reads
  `owner->ai.group->leader` unchecked (called for a grouped leader only); `think_party_update`'s summon test reads
  `group->count` and `m->info` unchecked (a party member always has a group; the members' handles are live).
- No loop that cannot end: `goal_do_attack`'s `while (goal_remove(goal_find(...)))` ends when no pathfind goal is
  left; the other loops are bounded or walk the circular living list.

**Step 4 (dual calls against the original in the game): a request to the game agent / lead.** All four open functions
keep their state in Sum.exe's .data/.bss (characters, AI states, groups, the path-node pool, the function-static
timer at 0x247e91c), none allocates heap memory or loads files, so the dual-call checker (`[Hybrid] Dual=`,
docs/tools.md) can copy them. The list file, in two runs (a callee listed with its caller is not checked, so
`ai_choose_attack_slot` runs apart from `party_spread_attackers`):
- run 1: `0x4b5900 v`, `0x4b62a0 i`, `0x4b6c10 v`;
- run 2: `0x4b6a90 f` (D9810's 18 of 18 was before D17005's fix of `second_dot`; worth repeating).
Fights with several party members on one target reach all four (combat-golems, combat-skills). Not done in this round
(the porting agent may not run the game).

## The function ledger (32 ported; 4 not ported)

| Function | Address | Ledger | Coverage class (below) |
|---|---|---|---|
| group_assign_formation | 0x4b5160 | ported, check mode | (a) 12,547 C++ calls in all 12 scenarios; (b) mutant caught |
| formation_slot_position | 0x4b52e0 | ported, check mode | (a) 26,629; (b) |
| ai_score_target | 0x4b53c0 | ported, check mode | (a) 161,854; (b) |
| retaliate_on_hit | 0x4b5790 | ported, trace-only (add_attack adds a goal) | (a) 51,293; (b) |
| pick_attack_target | 0x4b5900 | ported, trace-only (add_attack) | (a) 32,101; (b) |
| follow_repath | 0x4b5a80 | ported, trace-only (path_find_new, set_mode, mp send) | (a) 96; (b) |
| follow_character | 0x4b5bd0 | ported, trace-only (paths, set_mode) | (a) 2,244; (b) |
| goal_do_attack | 0x4b6000 | ported, trace-only (goals, combat target, set_mode, process_goals) | (a) 334; (b) |
| goal_do_follow | 0x4b6240 | ported, trace-only (follow_character) | (a) 69; (b) |
| goal_do_travel | 0x4b62a0 | ported, trace-only (path_to, set_mode) | (a) 9; (b) |
| goal_do_nothing | 0x4b63e0 | ported, check mode | (b) only (never reached) |
| goal_do_approach_party | 0x4b63f0 | ported, trace-only | (b) only |
| goal_do_combat_mode | 0x4b6430 | ported, trace-only (set_mode, add_sneak) | (a) 62; (b) |
| goal_do_cast_spell | 0x4b64c0 | ported, trace-only (set_mode) | (b) only |
| goal_do_cast_at_target | 0x4b6500 | ported, trace-only (set_mode) | (a) 81; (b) |
| goal_do_cast_at_point | 0x4b6560 | ported, trace-only (set_mode) | (b) only |
| goal_do_move_to | 0x4b65c0 | ported, trace-only (path_to / set_path, set_mode) | (a) 55; (b) |
| goal_do_move_to_timed | 0x4b6690 | ported, trace-only (set_mode) | (a) 17; (b) |
| goal_do_hide | 0x4b6710 | ported, trace-only (set_mode, combat_mode_set) | (b) only; tools/repro/ai_think-stealth.txt may reach it |
| goal_do_sneak | 0x4b6790 | ported, trace-only (set_mode) | (b) only; ai_think-stealth may reach it |
| goal_do_special_attack | 0x4b6810 | ported, trace-only (combat target, set_mode) | (b) only; ai_think-stealth may reach it |
| goal_do_pickup | 0x4b68c0 | ported, trace-only (goal_remove, item_obj_pickup) | (b) only |
| party_follow_think | 0x4b6940 | ported, trace-only (follow_character, go_idle) | (a) 2,175; (b) |
| clear_target_and_idle | 0x4b6a30 | ported, trace-only (go_idle) | (b) only |
| qsort_cmp_float_field4 | 0x4b6a70 | ported inside party_spread_attackers (a static with no public name: the Rust comparator `cmp_slot` is passed to the same CRT qsort); not counted apart | with party_spread_attackers |
| ai_choose_attack_slot | 0x4b6a90 | ported, check mode | (a) 132; (b) |
| party_spread_attackers | 0x4b6c10 | ported, trace-only (path_find_new, set_mode, the timer) | (a) 29,305 (the move: 5 calls in the reach run); (b) |
| think_party_update | 0x4b71c0 | ported, trace-only (goals, slots, spread, pick) | (a) 65,406; (b) |
| think_idle, think_travel_wait, think_travel_escort, think_combat | folded | ported, check mode (empty) | (a) 19,459 / 116 / 1,330 / 38,859; (b) |
| think | 0x4b7610 | ported, trace-only (timers draw rand, everything above) | (a) 385,577; (b) |
| init_empty_4b5150 / its entry 0x4b5140 | | not ported: a static initialiser that expands to nothing (no source text) | - |
| atexit_nop_4b71b0, spread_timer::~spread_timer | | not ported: the empty atexit destructor of the static timer | - |
| character_size_radii | .data | data, stays C++ | - |

Counts in the (a) column are the C++ build's entry counts over the 12 scenarios of tools/repro/ (the game agent's
`reach.md`, 2026-12-13 22:10), not yet runs of the Rust: class (a) holds once the lead has run those scenarios plain
against `--rust` with identical traces. Totals: **32 ported** (9 check mode, 23 trace-only), plus the comparator
inside party_spread_attackers; **(a)** 23 functions reached by the existing scenarios (pending the lead's runs);
**(b)** all 32 have a caught mutant in the difftest, and for 9 (never reached) that is their only evidence:
goal_do_nothing, goal_do_approach_party, goal_do_cast_spell, goal_do_cast_at_point, goal_do_hide, goal_do_sneak,
goal_do_special_attack, goal_do_pickup, clear_target_and_idle; **(c)** none.

**The profile_label functions** (pick_attack_target, party_follow_think, clear_target_and_idle, think_party_update,
think): the brief leaves functions with destructor locals or EH frames in C++. These five have one, but its only
action is profile_label's empty destructor (vsdk/os/profile.h, folded into the bare `ret` 0x434650); the 64-bit build
compiles with `-fno-exceptions` and emits no cleanup for it (Observed in the clang assembly of the unit: no landing
pad, no call). So there is nothing to port, as the pathfinding module found for its five profile_label functions
(rust-port.md, "What was ported"). Ported.

**party_spread_attackers' function-static timer** (0x247e91c, a GameTimer with an atexit destructor): the Rust cannot
reach a function-local static, so in the Rust builds it uses a GameTimer of the glue, `rs_ai_think_spread_timer`
(constructed to -1 at start-up, as the static is at the first call; nothing else reads either), as the camera module
did for `camera::frame`'s statics. In `--rust-check` the function is trace-only, so the C++ static alone is used.

## Floats (Observed in the clang x64 assembly of the unit, 2026-12-13)

- Compared unrounded in f64: pick_attack_target's `d < attack_radius * 1.5f + 2.0f`, retaliate_on_hit's
  `da * (intelligence * 4.0f) >= dt`, follow_character's written-out `to.x * fwd->x + to.y * fwd->y + to.z * fwd->z
  < 0.0f`. Everything that goes through `dot()` is rounded at its return.
- `1.0f / 3000.0f` (follow_character) is folded in double: `0x3f35d867c3ece2a5` = 1/3000, not the float. The int
  `GetRemainingTime()` is converted straight to double (`cvtsi2sd`).
- `asin(s)` with a float `s` calls `asinf` (the C++ overload); `floor(slot)` calls `floorf`; qsort is the CRT's.
- `vector3::len` is `(float)sqrt(double sum)`; the vector operators round each component; `fabsf(a - b)` rounds the
  difference to float first (the unit's own `-Wabsolute-value` warning shows it).

## Check mode: snapshots

- group_assign_formation: the owner's whole ai_state, every member's `ai.formation_slot` (members: the living entities
  whose AI group is the owner's), the four `ai_formation_*` globals.
- formation_slot_position: `*out`. ai_score_target: `*q`. ai_choose_attack_slot, goal_do_nothing, the four hooks:
  nothing (they write only locals).
- None draws random numbers. Their callees run twice are getters (listed at the top of the glue). None of them
  enters gametarget.cpp or the Phoenix Rider unit; those two round-2 modules reach this unit from outside (the goal
  handlers through process_goals, ai_score_target through boss_target_list_build), where this unit's check-mode
  functions save and compare only what they write themselves and the trace-only ones run the C++ alone: so a nested
  call from their snapshots changes nothing their snapshot does not already cover.

## Tests (Observed, 2026-12-13)

| Test | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 43 passed (2 new: the slot table and the slot tail) |
| `node tools/rust-ai_think-difftest.mjs --cases 320000` | 0 differences, 10,000 calls of each of the 32 functions |
| `node tools/rust-ai_think-difftest.mjs --mutate all` (20,000 cases each) | 32 of 32 mutants caught (5 to 625 differences in 625 calls of the mutated function; one run hit a transient Permission denied on the mutant exe, the last nine were rerun one by one) |
| `link-build --config experimental --compiler clang --arch x64`: plain, `--rust`, `--rust-check`; `--config fixed` (VC6) | each: 259 units, unresolved 0, multiply defined 0 |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --check src/decomp/vc6-matches.txt` | 5,618 matched, 0 lost (the unit alone: 25 match, the same 4 differ as before the windows) |
| `node tools/check.mjs --no-sweep` (the sweep run above) | 0 errors, 0 warnings |

The difftest's limits: its mocks answer at random (seeded alike for both sides), so it proves that the Rust makes the
same calls with the same arguments in the same order and writes the same bytes as the C++ for the same answers, not
that the answers are the game's. Five spots are steered (half the cases) so that the deep branches run: the formation
branch of follow_character (the owner in the target's group, the target its leader), the slot pass of
party_spread_attackers (the whole group on one target), and an item or gold pile near the owner for goal_do_pickup.
A first mutant set missed four functions (a threshold that a random world almost never straddles, an object type
the world never had, D17005's second_dot whose effect on the sign is rare, the spread's deep branch); the mutants and
the steering were changed until each was caught.

## What the lead must run

1. The 12 existing scenarios plain against `--rust` and against `--rust-check` (tools/repro-run.mjs, trace-diff):
   they reach 23 of the 32 functions (reach.md); `rust ai_think:` lines in experimental.log give the Rust's counts and
   the two event counters (a nonzero "spread slot out of range" means the plain build read stack garbage in that
   move: see "Undefined behaviour").
2. The new scenario `tools/repro/ai_think-stealth.txt` (written without running the game): sneak, hide and backstab
   through `character_use_skill`; whether they reach goal_do_sneak / goal_do_hide / goal_do_special_attack is
   Unknown until run (the counters show it).
3. The check soak: `ai_think` compares in 9 functions (ai_score_target alone had 161,854 C++ calls in the scenarios).
4. Step 4's dual calls (above), when the game is free.

## Requests for shared files (not edited: the brief's limits)

- docs/tools.md: the new tool `tools/rust-ai_think-difftest.mjs` (AGENTS.md: new tools go there) and the scenario
  `tools/repro/ai_think-stealth.txt` (docs/future/repeatable-runs.md) are for the lead to list at the merge.
- Nothing else. (The difftest's mutant table lives in the tool, as ghost_rider's; `tools/rust-mutants.mjs` was not
  changed.)

*Lead, at the merge (2026-12-13/14):* `tools/repro/ai_think-stealth.txt` was run: it crashes every build, the plain
C++ one included, 150 to 200 frames after its first `callt 429410 0x16` (the sneak skill called directly): a null read
in `character_instance::get_anim_root_speed` with animation index -1, from `Character::update_locomotion_anim` /
`ai_move_frame` (lldb, Observed). Whether a player can reach it is Unknown. The goal handlers it aimed at stay class (b).
The "spread slot out of range" event counter was 0 in all 25 scenarios and both soaks.

## The slot fraction's multiply order (D27200, 2026-12-14)

**What was found.** The lead's dual calls of 2026-12-13 (reach.md, step 4) found `ai_choose_attack_slot` 0x4b6a90
different from Sum.exe in 4 of 36 calls, in st0 only, by one unit in the last place at 53 bits (Observed, by the
lead). Reading 0x4b6a90 against our VC6 listing (`tools/vc6-compare.mjs --keep`, `tools/vc6-side.mjs`; Observed):
everything up to `call _CIasin` computes the same values (the centres, d, the dots, the cross product: the same
operands and roundings, the out-of-line helpers 0x4da830 / 0x45b680 / 0x45b6b0 / 0x4b24f0 round as the inlined
code does), but the tail differed: the binary does `fmul 0.7957747; fimul sign; fiadd best`, our VC6 output did
`fimul sign; fmul 0.7957747; fiadd best`. D9600 had called the orders equal because a product by +-1 is exact.

**Why it matters (Observed).** The asin body (0x56ea14) ends in `fpatan`, which returns a full 64-bit mantissa whatever
the precision control; `fimul` obeys the control (53 bits in the game), so multiplying by the sign first rounds asin's
result to 53 bits, and the `fmul` rounds again. A test program (x87 at control word 0x27f, asin computed as
Sum.exe's body does, a million random inputs; scratch only, not committed) gives different results for the two
orders in **10.4%** of cases; the dual calls' 4 of 36 is 11%.

**The fix.** `r = sign * ((float)asin(s) * 0.7957747f) + best;` (was `(float)asin(s) * 0.7957747f * sign + best`).
VC6 8966 now emits `fmul [const]`, then `fimul sign`, `fiadd best`, as the binary (Observed in the listing). The
function still does not byte-match (301/381 bytes; D9810's frame), so `vc6-matches.txt` is unchanged; the strict
sweep: 5,618 matched, 0 lost (Observed). The form `r = asin * c; r = r * sign + best` gives the same VC6 code but a
float store clang keeps, so it was not used.

**The 64-bit build: unchanged (Observed).** The clang x64 code of the function (difftest's unit.o, both source forms
disassembled) does the same SSE operations in both forms: `asinf`'s result widened, `mulsd` by the constant, `mulsd`
by the sign, `addsd` best; only the scheduling moved. The Rust (`ai_think.rs`) was therefore not changed;
`node tools/rust-ai_think-difftest.mjs`: 0 differences in every function (ai_choose_attack_slot 3,125 calls);
`--mutate all`: all 32 mutants caught (ai_choose_attack_slot's: 523 differences in 625 calls). `cargo test --release`
57 passed. Only the VC6 builds (shipped hybrid, `--config fixed`) change: closer to the original.

**Still open (Inferred).** That this explains all 4 differing calls, until the dual calls are repeated with a hybrid
DLL built from this source (below). The dot products' compares and the asin input were already the original's.

**For the lead.** Rebuild the hybrid DLL with this unit (`node tools/hybrid-build.mjs
src/decomp/game/unnamed_ai_think_0x4b5140.cpp --only 0x4b6a90`), `[Hybrid] Dual=` a list with the one line
`0x4b6a90 f` (not 0x4b6c10 in the same run: a callee listed with its caller is not checked), `DualSamples=300`, and
rerun runs A and D (the Phoenix Rider save, 60 s of the fight, `npcgoto` to the rider, 90 s more), and if time
allows a fight with several party members on one target (combat-golems, combat-skills). Expected: every call
**same**, st0 included.
