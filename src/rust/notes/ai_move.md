# ai_move: round 3 notes (2026-12-14)

Module `ai_move`: the unit `src/decomp/game/unnamed_ai_move_0x4b1410.cpp` (Sum.exe 0x4b1410-0x4b513f), the AI
movement unit: the wall probes, the character avoidance, the steering jitter and path look-ahead, the wall steering,
turning, path following, the steered travel, and the traveling / cast-spell / summon-emerge / disabled / hiding /
sneaking mode handlers. 19 entries in `vc6-matches.txt` (13 match, 6 differ); tags: 4 `likely`
(0x4b15a0, 0x4b2af0, 0x4b3c80, 0x4b4100), 2 `unsure` (0x4b1aa0, 0x4b3010), the rest `exact`.
About 1,180 C++ code lines from the first ported function on (non-blank, non-comment, non-preprocessor).

Files: `src/rust/pathfinding/src/ai_move.rs` (the Rust), `src/decomp/modern/rust_ai_move.cpp` (the glue),
`src/decomp/include/engine/rust/ai_move_rust.h` (layout asserts, the reference class, declarations), the rename
windows in the unit, `tools/rust-ai_move-difftest.mjs` with `src/rust/pathfinding/src/ai_move/difftest.cpp` and
`difftest_root.rs`. No new scenario: the existing ones reach all 17 ported functions (reach.md).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (base c1d8f89 already an ancestor; Sum.exe copied; brief read) | 16:39 |
| End of the pre-port check (fix D27202 committed, strict sweep of the unit 0 lost) | 16:45 |
| First build of the Rust (`cargo check`, the game library) | 16:59 |
| Difftest: 0 differences in 170,000 cases (after one porting error found by it, below) | 17:06 |
| `--mutate all`: 17 of 17 caught | 17:07 |
| D27203 found on review, fixed (17:13); link builds through the lock (waited 17:18-17:29), all done | 17:35 |
| End (notes, commit) | 17:37 |

Fifteen agents shared the machine (link builds through the round's lock).

## Pre-port check (rust-port.md "Before porting a module", steps 1-3 and 5)

**Open functions (Observed, 2026-12-14).** The six that differ in `vc6-matches.txt`: `ai_find_nearest_wall_hit`
0x4b15a0 (likely), `avoid_characters` 0x4b1aa0 (unsure), `turn_towards` 0x4b2af0 (likely), `follow_path` 0x4b3010
(unsure), `travel_steer_update` 0x4b3c80 (likely), `mode_traveling_frame` 0x4b4100 (likely). Every one's first
difference (`VC6_STRICT=1 node tools/vc6-compare.mjs`) is the EH frame setup (`jmp ___CxxFrameHandler` against the
original's frame), then register and frame layout.

**How they were read.** Because of D27200 (round 2: an x87 operation order 1 ulp off), each was compared against the
disassembly as its sequence of x87 operations and calls: a scratch tool (not committed) took the VC6 listing
(`vc6-compare --keep`) and `tools/asm.mjs fn`, normalised each x87 instruction (struct displacements kept, constants
by value, stack slots as one class, `fxch` dropped) and aligned the two sequences (longest common subsequence). Every
unaligned hunk was then read in the raw disassembly. Two kinds of hunk are not the source's: VC6 8966 reorders the
terms of a written `a.z * b.z + a.y * b.y + a.x * b.x` (it emits x first; Sum.exe follows the source, z first: the
facing tests of avoid_characters, turn_towards' side, travel_steer_update's facing test, the comment on 0x4b3c80
already says so), and the x87 keeps some vector3 temporaries unrounded where the 64-bit build rounds at the C++'s
stores (as ai_think's notes describe). Neither changes what the 64-bit build computes from the source, which is
already the binary's order. Results per function (Observed):

- **0x4b15a0 ai_find_nearest_wall_hit** (820/820 bytes): 51/51 x87 and call operations; the only unaligned ones are a
  product scheduled before a load (`(a.y - b.y) * dir.x + (b.x - a.x) * dir.z`: the same products and one add). The
  bounding box (two if / else pairs), the cell test (`fcomp; test ah, 1` / `test ah, 0x41`), the edge orientation by
  PF_EDGE_SIDE, `< 0` then `seg2d_segment_intersect == 1`, `d = dx * dx + dy * dy` (the binary sums dy first:
  commutative), the obstacle loop (count test first, flags 1 and 2, layer, size, `avoid_segment_hits_prim(..., -0.1f)`,
  the outline from `points[count - 1]`): all as the C++.
- **0x4b1aa0 avoid_characters** (2477 against 2631 bytes): 365 against 373 operations; read in full. The cur_character
  overlap (with the dead load of the group flag byte at 0x4b1b73), the speed test `x*x + z*z + y*y < 0.05`, the
  last-avoided character, the nearest collision (`flags & 0x22`, the target and its mount skipped, `< 50.0`, `t > 0 &&
  t < t_hit`), the follow-mode overlap, and the steer block (side 0.8, the navigable test twice, `blocked` reset,
  `dist`, overlap `* 2` as `fadd st, st`, `-(dot * moving_turn_rate) / overlap`, `* -1.5` when blocked, travel_dest
  one unit sideways, `dot(fvec) > 0.5 && t_hit < 0.5`, path_started 2): all as the C++. The vector temporaries the
  x87 keeps unrounded (`vel.x * t` before the add, `op.x` before `ap.x - op.x`) are the compilers' difference.
  **Not matched, VC6 builds only (Observed):** in the steer block the binary stores `overlap` (`fst [esp+0x20]`) and
  divides by the stored float (`fdiv [esp+0x20]`) and dots the stored `push`; our VC6 output keeps overlap on the x87
  stack (`fdivrp`) and one product unrounded. A last-bit difference of `steer_side` (ai_state +0x20c in Sum.exe) is
  possible there in VC6 builds and dual calls; the 64-bit build follows the source (overlap and push stored as floats,
  as the binary). Not chased (a source form for VC6's register choice, not a value of the source).
- **0x4b2af0 turn_towards** (1302/1302 bytes): 102/102 operations, the only hunk the side test's term order (VC6 x
  first; the binary and the source z first). Constants 120.0, 57.295776, 0.95, 0.3, 0.707, 0.01 as the C++.
- **0x4b3010 follow_path** (3210/3210 bytes): 294 against 295 operations. **One error, fixed (D27202, below):** the
  clear-distance loop's length summed `dn.x^2 + dn.y^2 + dn.z^2`; the binary (0x4b3a06-0x4b3a14) sums x, z, then y.
  **A second one, fixed (D27203, below; found by the advisor's review of this reading, 2026-12-14):** `dist =
  sqrt(dir.x^2 + dir.z^2)` after the three member stores: the binary squares the unrounded x87 differences
  (0x4b34b1-0x4b34da: `fld st(1); fmulp st(2), st; fld st(0); fmul st, st(1)`), our VC6 output reloaded the rounded
  floats. The rest that was read aligned or was code placement (the `forward_speed < 0.01` test of the `r` branch
  placed after the pop loop, the insert block after the re-search): the brake `(2s)^2 / (slowdown * s * 2)` (both doublings `fadd st,
  st`), the facing speed `(y + z + x + 1) * 0.5 * speed_scale`, the turn factor index `(x + z + y) * 5 + 5.5` through
  `_ftol` and the table 0x59d6e8, the constants 0.75, 0.2, 1.5, 0.001, 0.0001, 0.5.
- **0x4b3c80 travel_steer_update** (1146/1146 bytes): 120/120, the hunks the facing test's term order (documented on
  the function) and the side vector's add order (`fvec + rvec` per component: commutative).
- **0x4b4100 mode_traveling_frame** (1168/1168 bytes): 79/79 operations aligned, 0 unaligned; the jump table, the
  follow cases (`s < speed_scale ? s : speed_scale`), the wait case, the wander loop (`frand() * wander_radius +
  0.1`, `2.0 > r`, the integer zero store of p.y, 10 tries, `path_to(pos, layer, &p, layer, 0, size, 0, 1)`,
  `speed_scale == walk_speed`) read in the raw disassembly: as the C++.

**C++ fix: D27202** (round 3, ai_move; DECISIONS.md not edited, the comment is in the unit),
commit 836b118: `clear - (float)sqrt(dn.x * dn.x + dn.z * dn.z + dn.y * dn.y)` (was x, y, z). VC6 8966 now emits the
binary's sums (z^2 + x^2, then y^2: the same value as the binary's x^2 + z^2); the function still differs (its frame),
so `vc6-matches.txt` is unchanged; the strict sweep of the unit: 13 match, 0 lost (Observed). Unlike D27200 this
changes the 64-bit build too (its double sum follows the source order): in rare cases the last bit of the double sum,
and through the sqrt the rounded float (Inferred: very rare; a last-bit difference of a look-ahead distance compared
with 0). The Rust follows the fixed C++. **Open risk:** merged-tree plain traces may differ from pre-round-3 reference
traces in path-following scenarios because of D27202; that is not a porting error.

**C++ fix: D27203** (round 3, ai_move): follow_path's direction to the first node is written
`dir = vector3(target.x - owner->pos.x, 0.0f, target.z - owner->pos.z)` (the constructor form of D16303; was three
member stores). VC6 8966 then squares the unrounded differences as the binary (Observed with the x87 sequence
alignment: the hunk is gone; dz^2 + dx^2 against the binary's dx^2 + dz^2, the same value). The function still
differs (its frame); strict sweep below. The 64-bit build rounds the constructor's float arguments as it rounded the
stores, so it is unchanged (Inferred from the semantics; the difftest gives 0 differences with the unchanged Rust).
Only the VC6 builds and dual calls move closer to the original (`ai_path_remaining`, 0x247e874, and the distance).

**Undefined behaviour of the original, and what the Rust builds do** (Observed in the code; the effect Inferred):
- **follow_path's turn speed factor** `ai_turn_speed_factors[(int)(cos * 5.0f + 5.5f)]` is not bounded: a NaN or
  zero node direction (`nd.normalize()` of a zero vector, the next node on the owner) gives `cvttsd2si`'s INT_MIN,
  and a cosine a little above 1 by rounding gives 11. The C++ reads out of the 11-entry table. The Rust reads the same
  address (a raw read at the same offset, so both sides agree) and counts it in the event "turn factor index out of
  range" (the report's total line). Not fixed in C++.
- **wall_avoid_steer reads `path->pos` unchecked** after a hit; its one caller (follow_path) has a path. Kept (both
  crash alike on NULL; the difftest gives it a path).
- **turn_towards reads `get_current_move()->id` unchecked** when `move_playing(turn_move)` is true (then a move plays).
  Kept.
- **`(int)m` move pointers** (turn_towards, mode_disabled_frame, mode_sneaking_frame pass a `move_info *` to
  `play_move(int)`): the 64-bit build truncates the pointer as the C++ does; the Rust passes the same truncated value.
- No loop that cannot end: the path pops end at NULL, the probe loop ends when no layer crossing is left (as the C++),
  the wander loop at 10 tries, the living and party lists are circular.

**The ai_think-stealth crash** (lead, 2026-12-14: every build, `get_anim_root_speed(anim = -1)` from
`update_locomotion_anim` in `ai_move_frame` after a sneak). The reading explains it (Inferred from the code, not run):
`mode_sneaking_frame`'s entry (sub-mode 0x0c) sets the owner's flag 0x400 **before** it looks up and plays the
sneak-in move (variation 0x27, category 10), and returns without clearing it when the move is missing or refused.
`update_locomotion_anim` takes the 0x400 branch for any character with that flag: `walk = anim_cloaked_sneak`, and
`instance->get_anim_root_speed(walk)` with -1 is the null read. The scenario has **Joseph** sneak through a direct
`character_use_skill` call with max_skills; Joseph is not a thief, so his anim_cloaked_sneak is presumably -1
(Unknown; the game agent's `stealth-skills.txt` sneaks with Flece and does not crash). Even when the sneak-in move
plays, the entry ends with go_idle and flag 0x400 still set (it is cleared only when leaving), so any character
without the cloaked animations crashes at its next locomotion update. `mode_sneaking_frame` byte-matches 0x4b4eb0, so
this is the original's behaviour, not a decompilation error; whether a player can reach it (the skill offered only to
characters with the animations) is Unknown. Not fixed. The Rust counts the entries whose sneak-in move did not start
in the event "sneak entered without its move", so the lead's `--rust` run of the scenario shows which case it is (0:
the move played, and the missing animation is the cloaked walk).

**Step 4 (dual calls against the original in the game): a request to the lead.** All six non-matching functions keep
their state in Sum.exe's .data/.bss (the characters and their AI states, the path-node pool, the navigation graphs and
pools, the avoidance obstacles, the unit's wall-hit record); none loads files or allocates heap memory (Inferred from
the code: the path nodes come from the static pool, ai_path_find from the static search pools). Caveat: turn_towards
plays the turn moves only with `Use_turn_anims` (off unless the console command `Turn_anims` sets it), so with the
default it does not reach play_move. A callee listed with its caller is not checked, hence three runs:
- run 1: `0x4b4100 v` (mode_traveling_frame);
- run 2: `0x4b3010 b`, `0x4b3c80 v` (follow_path, travel_steer_update: neither calls the other);
- run 3: `0x4b2af0 b`, `0x4b1aa0 b`, `0x4b15a0 b` (turn_towards, avoid_characters, ai_find_nearest_wall_hit: none
  calls another of the three).

Saves: `testsaves/01-barbarian-fighter.sav` with walk-masad's clicks (the party follows Joseph: follow sub-modes,
the avoidance, the wall probes) and `testsaves/02-iron-golem.sav` with combat-golems' clicks (enemies and summons
traveling and turning). A hybrid DLL built from this source is needed (D27202 and D27203 are in the C++ now: `node
tools/hybrid-build.mjs src/decomp/game/unnamed_ai_move_0x4b1410.cpp --only 0x4b3010` and so on). What may still
differ by one unit in the last place, from the reading: `steer_side` (ai_state +0x20c) from avoid_characters (the
overlap kept on the x87 stack, above), and anything downstream of the x87 temporaries the binary keeps unrounded where
our VC6 output stores them; follow_path's `ai_path_remaining` (0x247e874) should now be **same** (Inferred). Not done
in this round (the porting agent may not run the game).

## The function ledger (17 ported; 2 left in C++)

| Function | Address | Ledger | Coverage class |
|---|---|---|---|
| ai_find_nearest_wall_hit | 0x4b15a0 | ported, check mode | (a) 53,089 C++ calls (reach.md); (b) mutant caught |
| ai_probe_move_for_walls | 0x4b18e0 | ported, check mode | (a) 52,995; (b) |
| closest_approach_time | 0x4b1a00 | ported, check mode | (a) 44,329; (b) |
| avoid_characters | 0x4b1aa0 | ported, check mode | (a) 50,927; (b) |
| steer_jitter | 0x4b2510 | ported, check mode (draws rand: snapshot with the rand state) | (a) 11,010; (b) |
| path_closest_point | 0x4b2670 | ported, check mode | (a) 11,010; (b) |
| wall_avoid_steer | 0x4b2890 | ported, check mode | (a) 55,196; (b) |
| turn_towards | 0x4b2af0 | ported, trace-only (turns the owner, plays the turn moves) | (a) 417,238; (b) |
| follow_path | 0x4b3010 | ported, trace-only (path pool, searches, speed) | (a) 77,906; (b) |
| travel_steer_update | 0x4b3c80 | ported, trace-only (paths and goals of other members, set_mode) | (a) 164, gametarget-mouse only; (b) |
| mode_traveling_frame | 0x4b4100 | ported, trace-only (set_mode, paths, rand, mp) | (a) 376,985; (b) |
| mode_cast_spell_frame | 0x4b4590 | ported, trace-only | (a) 26,282; (b) |
| summon_emerge_update | 0x4b4660 | ported, trace-only (equips, spells, avoidance areas) | (a) 1,722; (b) |
| cast_spell_update | 0x4b4920 | ported, trace-only (spells, moves, mp) | (a) 25,669; (b) |
| mode_disabled_frame | 0x4b4ad0 | ported, trace-only (moves, status effects) | (a) 3,364; (b) |
| mode_hiding_frame | 0x4b4d80 | ported, trace-only (set_mode, goals) | (a) 428, stealth-skills only; (b) |
| mode_sneaking_frame | 0x4b4eb0 | ported, trace-only (moves, party hold, cooldown) | (a) 908, stealth-skills only; (b) |
| cmd_Turn_anims, cmd_turn_scaler | 0x4b1440, 0x4b1530 | left in C++: console commands (round 1's rule), never called in the 49 reach runs | - |
| the two console_command initialisers, vector3::dot COMDAT | | left in C++: static initialisers / a header inline | - |

Counts in (a) are the C++ build's entry counts over 49 runs (scratchpad reach.md, Inferred for the plain game in the
six scenarios its caveat names); class (a) holds once the lead has run those scenarios plain against `--rust` with
identical traces. Totals: **17 ported** (7 check mode, 10 trace-only); **(a)** all 17 reached by existing scenarios
(pending the lead's runs); **(b)** all 17 with a caught mutant; **(c)** none.

**The profile_label functions** (11 of the 17): their only unwind action is profile_label's empty destructor; the
64-bit build compiles with `-fno-exceptions` and emits nothing for it (as ai_think and pathfinding found). Ported.

**follow_path's reference keeps its name.** The rename window turns `ai_state::X` into `ai_state_am_cpp::cpp_X`
for 13 members, but follow_path's body calls `mount->ai.follow_path(speed)` on a plain ai_state, which a renaming
macro would break. So ai_state_am_cpp declares `bool follow_path(float)` itself (hiding the public one; the window
only defines `ai_state` as `ai_state_am_cpp`), and the one other body that calls follow_path on `this`,
mode_traveling_frame, reaches the public name through the inline `am_pub_follow_path` (a function-like macro in its
window). The shared device otherwise unchanged (README "Shared helpers").

**Inlined helpers.** The Rust writes out three trivial helpers of other units instead of calling them:
`vector2::from_xz` (0x4a4ee0, pfgeom unit: x and z copied), `vector2::to_vector3` (0x4a4ec0: (x, 0, y)) and the
header inline `Character::get_center`. Everything else out of the unit goes through the 91 shims `rs_cb_am_*`.

## Floats (the 64-bit build, `-ffp-eval-method=double`)

Read from the C++ and checked by the difftest (every float argument of a mock is logged by its bits, every float the
functions store is compared):
- compared unrounded in f64: the written-out dot products (`a.z * b.z + a.y * b.y + a.x * b.x`, kept in this order),
  `d2 < r * r`, `vel.x^2 + vel.z^2 + vel.y^2 < 0.05f`, closest_approach_time's `< 0.0001f`, wall_avoid_steer's
  `remaining^2 <= d2`, `d.z * f.x - d.x * f.z < 0`;
- `acos(float)` is `acosf` (Observed in the clang x64 assembly of the unit); every `sqrt` is of a double sum (SSE2
  sqrtsd); `(int)` of a double is cvttsd2si (the turn factor index, the alpha byte); `min` is vsdk.h's macro
  (`a < b ? a : b`: NaN gives 2.0);
- the int `GetElapsedTime()` times `0.002f` is converted straight to double;
- the vector3 operators round each component; `dot` and `len` round at the return.

## Check mode: snapshots

- ai_find_nearest_wall_hit, ai_probe_move_for_walls: the unit's wall-hit record (6 globals), seg2d_denom / cross /
  param, pf_cur_size / layer / graph.
- closest_approach_time: nothing (writes nothing; the result compared by bits).
- avoid_characters, path_closest_point: the whole ai_state (0x260 bytes), seg2d_*, pf_cur_*.
- steer_jitter: the ai_state and the rand state (frand_range).
- wall_avoid_steer: the ai_state, the wall-hit record, seg2d_*, pf_cur_*.
- The callees run twice are getters or write only those (listed at the top of the glue; bodies read 2026-12-14:
  size_radius, get_forward_velocity (ai_suspended, then its out-parameter), get_speed, get_mount, GameTimer::elapsed,
  avoid_prim_overlap and pf_bsp_find_cell write nothing; timer_get reads QueryPerformanceCounter or, with
  `[Debug] FixedFrameTime`, the virtual clock `repro_clock_us` without advancing it, and its result is unused). Nested modules of rounds
  1-3: pfgeom / pathfinding's compared functions (pf_point_is_navigable, pf_first_edge_crossing, the segment tests)
  restore their own writes, and theirs are a subset of this snapshot; the characters' and AI's getters (size_radius,
  get_forward_velocity, get_speed, is_mode, living_from_handle, get_mount) write nothing. Hot: wall_avoid_steer,
  avoid_characters and the probes are called about 50,000 times over the 49 reach runs, not millions, so no sampling.

## Tests (Observed, 2026-12-14)

| Test | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 59 passed (2 new: the turn factor index, the alpha byte and the band reflection) |
| `node tools/rust-ai_move-difftest.mjs --cases 170000` | 0 differences, 10,000 calls of each of the 17 functions |
| `node tools/rust-ai_move-difftest.mjs --mutate all` (20,000 cases each) | 17 of 17 mutants caught (6 to 1,073 differences in about 1,177 calls of the mutated function) |
| `link-build --config experimental --compiler clang --arch x64`: `--rust`, `--rust-check`, plain; `--config fixed` (VC6) | each: 259 units, unresolved 0, multiply defined 0 (17:30-17:35) |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --only unnamed_ai_move --check src/decomp/vc6-matches.txt` (with the windows and both fixes) | 13 match, 6 differ, 0 lost |

**A porting error the difftest found** (Observed): the first run had 5 differences (avoid_characters, follow_path,
mode_traveling_frame): the Rust did not reset `blocked` at the start of the steer block, so a `blocked` from the
last-avoided character's test reached the `* -1.5`. Fixed in the Rust; 0 since. The difftest also needed a path for
wall_avoid_steer called alone (both sides crash on NULL, as in the game: its caller always has one).

The difftest's limits: its mocks answer at random (seeded alike for both sides), so it proves the same calls with the
same arguments in the same order and the same writes for the same answers, not that the answers are the game's.

## What the lead must run

1. The existing scenarios plain against `--rust` and against `--rust-check` (tools/repro-run.mjs, trace-diff): they
   reach all 17 functions (stealth-skills for the hiding and sneaking frames, gametarget-mouse for
   travel_steer_update). `rust ai_move:` lines in experimental.log give the counts and the two event counters.
2. `tools/repro/ai_think-stealth.txt` on `--rust` once, for the event "sneak entered without its move" (see the crash
   above); it still crashes.
3. The check soak: 7 compared functions.
4. Step 4's dual calls (above), when the game is free.
5. After merges: rerun this difftest (`node tools/rust-ai_move-difftest.mjs`, `--mutate all`).

## Requests for shared files (not edited: the brief's limits)

- docs/tools.md: the new tool `tools/rust-ai_move-difftest.mjs`.
- DECISIONS.md: D27202 and D27203 (numbered at the merge, 2026-12-14; first D27331 and D27332).
- Nothing else.

## Round 4 step 0 (2026-12-15): D27202 against the original

Round 3's dual calls left D27202 (follow_path 0x4b3010: the clear-distance length sums x, z, y as the binary, not x,
y, z) undecided: fixed and reverted both matched the original in all 563 calls. Round 3 thought the changed line had
not run. **It runs in nearly every call; the two orders still cannot be told apart, in the game or outside it.
D27202 stays, on the reading of the binary alone.**

**Where the line runs (Observed in the code).** `pf_check_direct_walk` (0x49e620) returns true only when a closed
door's wall crosses the move (then follow_path frees the path and returns). Otherwise it returns false, and the line
`clear = clear - (float)sqrt(dn.x^2 + dn.z^2 + dn.y^2)` runs, once per path node until `clear` is spent. Only the
early returns (blocked by a wall probe, no path, the first frame of a path, the node-popping loop emptying the path)
skip it.

**Counted in the game (Observed, Sum-orig.exe with SummonerFix's dual-call checker, 2026-12-15).** A probe build of
follow_path (scratch copy only, never committed) counted per call how often the line ran, how often `dn.y` was not
zero, how often the two orders' 53-bit sums differed, and how often the float lengths differed, and wrote the four
counts into the bytes of `ai_path_remaining` (0x247e874), a global the checker compares, so each call that ran the
line shows as a difference carrying the counts:

| Save (first 250 calls after the load) | calls | ran the line | line runs | dn.y != 0 | 53-bit sums differ | float lengths differ |
|---|---|---|---|---|---|---|
| 07-fire-salamanka (hills) | 250 | 230 | 230 | 228 | 0 | 0 |
| 08-giant-salamanka (Khosani laboratory) | 179 | 151 | 150 | 150 | 0 | 0 |
| 02-iron-golem (Lenele sewers) | 237 | 225 | 225 | 222 | 0 | 0 |

(The 08 run ended at 179 calls when the scenario's commands ended; three count bytes that happened to equal the
original's bytes are not logged, so they are not counted: the 150 runs are a lower bound.) So the line ran 605 times, 600 of them with a height difference, and the two orders gave the same sum every
time. The loop ran one node per call in these scenarios.

**The rate outside the game (Observed, a JavaScript model at 53 bits, which is the x87 at the game's precision and
the 64-bit build's double alike):** 40 million random `dn` (floats; x and z up to 30 units, y up to 4 units in half the
cases): the two sums differ in 13,133 cases (0.07% of those with a height), and the float lengths `(float)sqrt` in
**none**. A last-bit difference in a 53-bit sum moves the square root by about half a unit at 53 bits, and the
conversion to float changes only if that crosses a float rounding boundary, about one chance in 2^29 per differing
sum (Inferred). At about 0.07% x 2^-29 per call, no dual-call run can show it.

**Dual calls (Observed):**

| Build of follow_path | Save | Calls compared | Same | Differ |
|---|---|---|---|---|
| D27202 as merged | 07 | 250 | 250 | 0 |
| D27202 reverted (scratch copy) | 07 | 250 | 250 | 0 |
| D27202 as merged | 08 | 232 | 232 | 0 |
| D27202 reverted (scratch copy) | 08 | 58 | 58 | 0 |

Together: as merged 482 of 482 same, reverted 308 of 308 same (on 08 the calls came only while the party walked, in the last seconds of each run: 06:20:47-06:20:54 for the merged
form, 06:21:32-06:21:38 for the reverted one, Observed in the logs; why the reverted run's walk started later is Unknown). In the probe runs on 08 two calls also differed in `mouse_buttons_live` (0x257efe8) and `gameseq_state_next` (0x5b27e8): state the message handler and the agent write while a call runs (Inferred: the closing commands), not follow_path, and absent from the plain runs.

**Result:** both forms match the original in every call; the line ran in about 92% of them. The fix cannot be
confirmed or refuted by running the game: its effect on the float length is below one in a billion calls (Inferred
from the rate above), and `clear` itself is a local of follow_path's frame that the checker does not compare (a different `clear` would only show if it changed how many nodes the loop checks). D27202
rests on the binary's instruction order (0x4b3a06-0x4b3a14, DECISIONS.md), which is the stronger evidence here.
Nothing changed.
