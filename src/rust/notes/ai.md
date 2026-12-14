# ai: round 3 notes (2026-12-14)

Module `ai`: the unit `src/decomp/game/ai.cpp` (Sum.exe 0x471ff0-0x475178), the AI frame (`ai_frame`, `ai_do_frame`,
`ai_update_perception`), the `ai_state` members (modes and their tests, attack slots, paths, the goal wrappers,
disabling, direct orders, the savegame record) and the tracked cast effects. 88 entries in `vc6-matches.txt` (86
match, 2 differ). About 1,195 C++ code lines in the 80 ported functions (non-blank, non-comment lines inside the
rename windows; the plan's 1,437 counts the whole file, with the data tables, the console commands and the static
initialisers).

Files: `src/rust/pathfinding/src/ai.rs` (the Rust), `src/decomp/modern/rust_ai.cpp` (the glue),
`src/decomp/include/engine/rust/ai_rust.h` (layout asserts, declarations), the rename windows in the unit,
`tools/rust-ai-difftest.mjs` with `src/rust/pathfinding/src/ai/difftest.cpp` and `difftest_root.rs`, the scenario
`tools/repro/ai-save-knock.txt`.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (base c1d8f89 already in the branch, Sum.exe copied, brief read) | 16:39 |
| End of the pre-port check (the D27310 fix, the unit's strict sweep 0 lost, committed) | 16:44 |
| First build of the Rust (cargo, the game library) | 16:56 |
| Difftest: 0 differences in 240,000 cases | 17:06 |
| 80 of 80 mutants caught | 17:25 |
| `--rust` linked (unresolved 0, multiply defined 0) | 17:16 |
| `--rust-check`, plain x64, VC6 `fixed` linked (each unresolved 0, multiply defined 0; the build lock's queue held them about 20 minutes) | 17:52 |
| End (notes, commit) | 17:55 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-3 and 5)

**Open functions (Observed, 2026-12-14).** The two entries that differ in `vc6-matches.txt`: `ai_state::load` 0x4747e0
(likely) and `cast_effect_track_add` 0x4750b0 (likely). The other `likely` / `unsure` tags are on code that is not
ported: the static initialisers (`init_empty_*` unsure: which initialiser is which; `init_realtimetimers_22e48e0`,
`init_strptrs_22e49a0` likely) and the folded `~ai_state` (likely). Both open functions were read in full against
`node tools/asm.mjs fn ADDR` and `VC6_STRICT=1 node tools/vc6-compare.mjs src/decomp/game/ai.cpp --keep`:

- **0x4747e0 ai_state::load** (274/274 bytes, 90/90 instructions, first difference +0x1: the register choice of the
  owner load, D19002): the combat style store, the type test (5 or 4, `cmp eax, 5; je; cmp eax, esi(4)`), the five
  goals at +0x8c in steps of 0x34 (type, flags, id, time, priority, pos x/y/z, layer, spell as 32-bit copies), the
  name-hash walk of the living list (`character_get_name`, `name_hash_nocase`, the first match wins, -1 when none),
  the arg copy, the byte count: all as the C++. No float arithmetic (the floats are copied as 32-bit words). No
  behavioural difference.
- **0x4750b0 cast_effect_track_add** (161/164 bytes): the checks (object, instance, `effect_get_base`, spell
  `< 0x26`), the free-slot walk (pointer end 0x22e498c, count 5 when full), the stores, and the time:
  `fild num_frames; fmul [0x581a08] (float 1/15); fmul [0x580210] (1.5); fstp`: **one rounding**. VC6 keeps the C++'s
  float local `t` in st0 too (Observed in the listing), so the VC6 code is the original's. **But the 64-bit build was
  not** (Observed in the clang x64 assembly of the unit): clang rounded `t` to float at the local, and folded
  `1.0f / 15.0f` in double (`0x3fb1111111111111`, not the float `0x3db88889`). Against the original's value: one ulp
  off for 1,170 of the frame counts 0-2,000 (15, 30, 45, 60 among them; a script over every count, scratch only).
  **Fixed as D27310** (round 3, ai, to renumber at merge; commit af670e7): under `MODERN_BUILD` only, `double t =
  num_frames * (float)(1.0f / 15.0f)`; clang now emits `cvtsi2sd; mulsd 0x3fb1111120000000; mulsd 1.5; cvtsd2ss`
  (Observed), which is the original's single rounding. The one-expression form was tried first: VC6 folds `1/15 * 1.5`
  into one constant, so it changes the shipped bytes; the `#ifdef` form leaves the VC6 output as before (strict sweep
  of the unit: 86 matched, 0 lost, Observed). Effect in the game (Inferred): the tracked effect's countdown differs by
  one ulp, so its expiry can move by a frame only when the sum lands exactly on zero; small, but the plain 64-bit build
  now computes the original's value. The Rust copies the fixed form (`maths::cast_time`, with a host test).
- **x87 order in the matching functions.** The 86 matching functions compile to the original's bytes under VC6, so
  their x87 order is the original's. The 64-bit build rounds where the C++ stores (`-ffp-eval-method=double`); the
  Rust copies the 64-bit build. Read for this round (Observed in the clang assembly): every float expression of the
  ported functions is one operation (the vector operators, `+=`, `*=`), a `dot` (double sum, rounded at the return), or
  path_begin's `dz * dz + dx * dx < 0.0025000002f` (in double); no folded constant expression other than the one fixed.

**Undefined behaviour of the original, and what the Rust builds do** (Observed in the code; the effect Inferred):
- **set_mode's attack point index.** Leaving combat clears `t->ai.attack_point_users[_unk7c]` with no bound on
  `_unk7c` (an index 0..7 into the target's eight users when the code is right). The Rust writes the same address (no
  index check, as the C++) and counts each write outside 0..7 in the event "attack point index out of range" (the
  report's total line). Expected 0 in the game.
- **ai_frame's multiplayer block** reads `mp_local_player` without a null test (the game sets it in multiplayer); kept.
- **begin_emerge** passes the move record to `play_move` as `(int)m`, a pointer truncated to 32 bits in the 64-bit
  build (the C++'s own cast, kept by the shim). Whether play_move can use it in the 64-bit build is the C++'s
  question, not the port's (both builds do the same).
- **ai_do_frame's averages:** `acc * 1000 / 500` is signed overflow in C when `acc` is large; clang folds it into
  `acc * 2` (Observed: `addl %eax, %eax`, `paddd`), so the Rust computes `wrapping_mul(2)`, as the 64-bit build does.
- **knock_down_local's "already down" branch cannot run** (Inferred from the code, 2026-12-14, found by the difftest's
  mutant): the function returns 0 first when `can_be_knocked_down()` is false, and that is false whenever
  `is_knocked_down()` is true, so the following `if (is_knocked_down() == true)` (restart the mode timer when the new
  time is longer, NOTES.md's "second knock-down") is dead code in the C++ and in Sum.exe's 0x4742b0 alike (the unit
  byte-matches). A second knock-down while down is simply refused. Not a port question; not checked in the game, not in
  game-bugs.md.
- No loop that cannot end: the mount chains (go_idle, path_find_new) end at the first character without a mount, as
  the C++; the path walks end at a null `next`; the living and object lists are circular with a sentinel.

**Step 4 (dual calls against the original in the game): a request to the lead.** Both open functions keep their state
in Sum.exe's .data/.bss and the characters; neither allocates or loads files:
- `0x4747e0 i` (ai_state::load): reached only at a save load (2,287 calls in reach.md, load/exit only). A dual call
  at load time copies the living list too; worth one run with a play-through save (`testsaves/playthrough/`), list file
  `0x4747e0 i`, `DualSamples=50`.
- `0x4750b0 v` (cast_effect_track_add): reached by every spell cast (138 calls; undead-rider, combat-phoenix).
  Expected **different** from the shipped hybrid DLL before D27310? No: the VC6 code was already the original's (the
  fix is MODERN_BUILD only), so a dual call checks only the VC6 path; still worth one run on the Phoenix Rider save
  (`testsaves/09-phoenix-rider.sav`), list `0x4750b0 v`. The 64-bit fix itself is checked by the arithmetic above, not
  by a dual call (the checker runs the 32-bit original).
Not done in this round (the porting agent may not run the game).

## The windows

Each ported definition is renamed to `cpp_<name>` (the members to members of `ai_state_ai_cpp`, the shared window
device). In three functions the window closes between the signature and the body's `{` (the `#undef` lines sit there),
so the body's tokens keep their names: `reset` (the body calls `GameTimer::reset`), `go_idle` (it calls the mount's
`go_idle`), `path_find_new` (its local `ai_state *ai = this` names the class). `tools/lib/vc6obj.mjs`'s
`sourceFunctions` reads up to eight lines for the signature, so the three are still found (the unit's strict sweep:
86 matched, 0 lost, Observed).

## The function ledger (80 ported; 23 not ported)

Coverage class: (a) reached by a scenario on the C++ build (reach.md counts; the lead's plain-vs-`--rust` runs
confirm it), (b) a caught mutant in the difftest, (c) unverified. Every ported function has its own mutant.

| Function | Address | Ledger | Coverage |
|---|---|---|---|
| call_for_help | 0x472200 | trace-only (sound, goals of others) | (a) 437; (b) |
| init | 0x472380 | trace-only (set_mode, rand through SetRandomTimeout) | (a) 2,781; (b) |
| shutdown | 0x472420 | trace-only (path pool, boss unload) | (a) 2,781; (b) |
| reset | 0x472450 | trace-only (boss load, go_idle, goals, path pool, animation) | (a) 3,934; (b) |
| reset_party_member | 0x4725e0 | trace-only (as reset) | (a) 4; (b) |
| count_attack_slots_used | 0x4726a0 | check mode | (a) 69; (b) |
| attack_slot_direction | 0x4726d0 | check mode (*out) | (a) 2,469,562; (b) |
| pick_attack_slot | 0x472780 | check mode | (a) 3,493; (b) |
| claim_attack_slot | 0x472840 | check mode (the attacker slots) | (a) 499,042; (b) |
| offset_point_sideways | 0x4729b0 | check mode (travel_dest) | (b) only (never reached) |
| ai_frame | 0x472a90 | trace-only (the whole frame: think, the mode handlers, ai_move_frame, on_death) | (a) 8,427,974; (b) |
| ai_update_perception | 0x472e80 | check mode, sampled 1 in 16 (the character, rand) | (a) 8,407,454; (b) |
| is_traveling_sub0, is_traveling_sub1, is_following_leader, is_combat_e_or_sneak_attack, is_attacking, is_combat_sub10, is_combat_sub16_17, is_combat_sub16, is_casting | 0x4730c0-0x4731d0 | check mode | (a) 278,938 / 278,348 / 86,541 / 7,536,978 / 215,722 / 10,112 / 2,034 / 11,184 / 32,373; (b) |
| is_combat_sub11 | 0x4731e0 | check mode | (b) only |
| is_mode | 0x473200 | check mode | (a) 13,179,569; (b) |
| set_mode | 0x473320 | trace-only (handle slots, mp, cooldown, add_sneak, combat target, mount, frand) | (a) 38,410; (b) |
| get_mode, set_18, get_combat_style, path_get_destination, count_engaged_attackers, count_attackers | 0x473600-0x473750 | check mode | (a) 1,220,293 / 2,781 / 116,844 / 4,719 / 7,166 / 1,518; (b) |
| can_backstab_target | 0x4737a0 | check mode | (b) only |
| go_inactive, go_idle, go_mount_idle, begin_emerge | 0x473880-0x473970 | trace-only (set_mode; begin_emerge plays a move) | (a) 6,493 / 5,673 / 42 / 8; (b) |
| class_die | 0x4739e0 | trace-only (kill / fx_end_owned, printf) | (b) only |
| travel_to_xyz, travel_to_point, path_begin, set_path, path_find_new | 0x473a40-0x473c40 | trace-only (set_mode, goals, the path pool, mp) | (a) 164 / 541 / 4,135 / 150 / 3,985; (b) |
| path_find_append | 0x473d80 | trace-only | (b) only |
| path_to, add_travel, add_attack, set_combat_mode_goal | 0x473e50-0x473fd0 | trace-only (paths, goals) | (a) 279 / 26 / 1,111 / 197; (b) |
| add_cast_spell, add_cast_at_point | 0x4740c0, 0x474130 | trace-only (goal_add) | (b) only |
| add_cast_at_target, add_move_to, add_move_to_timed | 0x4740e0-0x474190 | trace-only (goal_add) | (a) 119 / 286 / 821; (b) |
| add_skill_from_behind | 0x4741d0 | trace-only (goal_add) | (b) only |
| knock_down_local, knock_down, disable_2f_local, disable_2f | 0x4742b0-0x4743e0 | trace-only (set_mode, hud, mp) | (a) 5 / 5 / 4 / 4; (b); ai-save-knock aims at knock_down_local's second branch |
| disable_31 | 0x474410 | trace-only | (b) only |
| add_hide, add_sneak | 0x474440, 0x474480 | trace-only (goal_add, go_idle) | (a) 1 / 1 (stealth-skills); (b) |
| attack_target, attack_target_sub10, net_attack_target, start_travel, charge_target, travel_to_current_dest, enter_sneaking, enter_hiding | 0x4744a0-0x474690 | trace-only (set_mode, combat target, speed) | (b) only (never reached) |
| save | 0x4746d0 | check mode (the out buffer) | (b); tools/repro/ai-save-knock.txt aims at it (savenow) |
| load | 0x4747e0 | check mode (the ai_state) | (a) 2,287 (load only); (b) |
| ai_global_init | 0x474900 | trace-only (pathfinding_init) | (a) 47 (load only); (b) |
| ai_do_frame | 0x474950 | trace-only (every frame of every character) | (a) 220,532; (b) |
| enter_combat | 0x474fc0 | trace-only (set_mode) | (a) 644; (b) |
| is_disabled_2c, is_knocked_down, is_disabled_2e, is_disabled_any, can_be_knocked_down | 0x474fd0-0x475030 | check mode | (a) 1,066 / 1,076 / 1,068 / 1,066 / 5; (b) |
| cast_effect_tracks_reset, cast_effect_track_add, cast_effect_track_count | 0x475090-0x475160 | check mode (the tracks) | (a) 51 / 138 / 219; (b) |
| ai_state::ai_state, ~ai_state | 0x4722f0, folded | not ported: constructor / destructor (the brief) | - |
| the 7 console commands (cmd_ai_frame_update_rate, cmd_slowdown_scaler, cmd_attack_point, cmd_offense_point, cmd_ai_state, cmd_pause_ai, cmd_ai_wander) | 0x4720e0-0x474f00 | not ported: console commands (round 1's rule: sprintf / the console parser, variadic) | - |
| the static initialisers and their thunks (init_empty x2, init_realtimetimers, init_strptrs, 7 console_command constructors) | 0x471ff0-0x474ee0 | not ported: static initialisers (no source text but the definitions) | - |
| ai_global_close | folded | not ported: the empty atexit handler (clang does not even register it: Observed, no atexit call in ai_global_init) | - |

Totals: **80 ported, 34 check mode, 46 trace-only.** Class (a): 61 functions reached on the C++ build (pending the
lead's plain-vs-`--rust` runs); (b): all 80 have a caught mutant (see "Tests"), and for 19 never reached that is their
only evidence: offset_point_sideways, is_combat_sub11, can_backstab_target, class_die, path_find_append,
add_cast_spell, add_cast_at_point, add_skill_from_behind, disable_31, attack_target, attack_target_sub10,
net_attack_target, start_travel, charge_target, travel_to_current_dest, enter_sneaking, enter_hiding, save (until
ai-save-knock runs); (c): none.

## Floats and constants (Observed in the clang x64 assembly of the unit, 2026-12-14)

- **ai_global_init is folded by clang**: no cos / sin call, the 16 directions are 12 `movaps` of constants, and no
  `atexit` (the handler is empty). The Rust stores the same 48 floats (`maths::AI_DIRECTIONS`, the bits of the
  object's constant pool; a host test checks they are the circle). A runtime `cos` could differ from the compile-time
  fold in the last bit; the port follows the build.
- `1.0f / 15.0f` folded in double (the D27310 fix makes it the float).
- `acc * 1000 / 500` folded into `acc * 2`.
- `(int)frand_range(...)`: `cvttss2si` (the Rust's `cvtt`).
- `vector3::dot` is `(x*vx + y*vy) + z*vz` in double, rounded at the return; `get_center` and the operators round each
  component.

## Check mode

- Snapshots: attack_slot_direction `*out`; claim_attack_slot the five attacker slots; offset_point_sideways
  `travel_dest`; ai_update_perception the whole Character (0x828 bytes) and rand; set_18 `combat_style`;
  path_get_destination `*out`; save the out buffer (4 bytes, or 244 for a monster or an NPC); load the whole ai_state;
  the three cast-effect functions `cast_effect_tracks`. The other 23 compared functions write nothing (results only).
- **Sampling:** ai_update_perception (8.4 million calls over the reach runs) is compared in one call of 16 (the
  other calls run the C++ alone, counted as C++ calls). The mode tests (is_mode 13 million, is_combat_e_or_sneak_attack
  7.5 million) are compared in every call: they take no snapshot, so a comparison is two loads and a compare per side.
  ai_frame and ai_do_frame are trace-only (they run every other AI unit).
- Nested modules: ai_think, ai_combat, ai_move and the boss units call these functions by their public names from
  inside their own comparisons; this module's comparisons save and restore only what they write, so a nested
  comparison changes nothing the outer snapshot does not already cover, and its depth guard is this module's.

## Tests (Observed, 2026-12-14)

| Test | Result |
|---|---|
| `node tools/rust-ai-difftest.mjs --cases 240000` | 0 differences, 3,000 calls of each of the 80 functions (after the steering below too) |
| `node tools/rust-ai-difftest.mjs --mutate all` (16,000 cases, 200 calls per function) | **80 of 80 mutants caught** (1 to several hundred differences in 200 calls; the weakest: 1). Three first missed and were fixed by steering (half the cases): call_for_help (a monster team close together, idle, without targets), ai_update_perception (an active idle monster outside multiplayer, the sphere test), the disabled sub-modes (is_knocked_down etc.); knock_down_local's first mutant sat in the dead branch (above) and was moved to the live one. A transient "Permission denied" on the mutant exe stopped the first run: the link now retries |
| `cargo test --release` (src/rust/pathfinding) | 61 passed (4 new: the directions, the slot table, the cast time's one rounding, the dot / path-start tests) |
| `link-build --config experimental --compiler clang --arch x64 --rust` | 259 units, unresolved 0, multiply defined 0 (17:16) |
| `link-build ... --rust-check`; plain `--config experimental --compiler clang --arch x64`; `--config fixed` (VC6) | each 259 units, unresolved 0, multiply defined 0 |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --only "game/ai\.cpp" --check src/decomp/vc6-matches.txt` (with the windows) | 86 matched, 0 lost |

## What the lead must run

1. The existing scenarios plain against `--rust` and `--rust-check` (61 of the 80 functions reached on the C++ build,
   reach.md); `rust ai:` lines give the Rust's counts and the event "attack point index out of range" (expected 0).
2. The new `tools/repro/ai-save-knock.txt` (testsaves/02-iron-golem.sav): ai_state::save through `savenow`. Unknown
   until run whether savenow and knock behave there as planned.
3. The check soak: 34 compared functions; the mode tests run millions of compared calls (no snapshot);
   ai_update_perception compares one call in 16.
4. Step 4's dual calls (above), when the game is free.
5. After each merge batch: `node tools/rust-ai-difftest.mjs` and `--mutate all`.

## Merge risks

- The shim names `rs_cb_ai_move_frame` (Character::ai_move_frame) and `rs_cb_ai_combat_set_target` start like the
  ai_move and ai_combat modules' likely prefixes; a duplicate symbol at the merge would show as "multiply defined" and
  needs a rename on one side (not renamed here: the builds were already queued).
- Other modules that mock or define ai.cpp's public names in their difftests (ai_think's difftest does, for is_mode,
  add_attack, go_idle ...) are unaffected: they link the unit they test, not this glue.

## Requests for shared files (not edited: the brief's limits)

- docs/tools.md: the new tool `tools/rust-ai-difftest.mjs`; docs/future/repeatable-runs.md: the scenario
  `tools/repro/ai-save-knock.txt`.
- DECISIONS.md: D27310 (the text is in the unit's comment and above), to renumber at the merge.
