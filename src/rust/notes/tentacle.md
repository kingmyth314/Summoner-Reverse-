# tentacle: round 4 notes (2026-12-15)

Module `tentacle` (define `RUST_TENTACLE`): the Tentacle Beast of the Lenele sewers (species 0x93), one unit,
`src/decomp/game/unnamed_tentacle_beast_0x4c6480.cpp` (Sum.exe 0x4c6480-0x4c8020), **with the experimental Tentacle
Beast grab** (docs/future/tentacle-grab.md; `[Experimental] TentacleGrab`, `TentacleGrabChance`, `[Debug]
TraceTentacle`), which lives in this unit under `EXPERIMENTAL_BUILD` (10 blocks).

Files: `src/rust/pathfinding/src/tentacle.rs` (the Rust), `src/decomp/modern/rust_tentacle.cpp` (the glue),
`src/decomp/include/engine/rust/tentacle_rust.h` (layout asserts, declarations), the rename windows in the unit, the
difftest (`tools/rust-tentacle-difftest.mjs`, `src/rust/pathfinding/src/tentacle/difftest.cpp`, `difftest_root.rs`),
one scenario (`tools/repro/tentacle-grab-golems.txt`; two more were withdrawn: see Coverage).

## Times (Observed, from the clock unless marked)

| Step | Time |
|---|---|
| Start (brief read; fast-forward to f1be97c; Sum.exe and hybrid-addrs.txt copied) | 06:34 |
| End of the pre-port check (Inferred: between the vc6-compare run and the first file written; not taken from the clock) | about 06:44 |
| First build of the Rust (cargo, the game library) | 06:50 |
| Difftest 0 differences (100,000 cases) | 06:59 |
| All mutants run (58 of 61; the three misses fixed and caught at 07:04) | 07:02 |
| Link builds (--rust, --rust-check, plain x64, fixed VC6) and the unit's strict sweep | 07:04-07:22 |
| Final difftest, mutants, --rust / --rust-check relinked (after the counter fix) | 07:22-07:29 |
| End (notes, commit) | 07:31 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

**Step 1, the open functions (Observed, 2026-12-15).** Of the unit's 25 compiled functions in
`src/decomp/vc6-matches.txt`, 23 are `match`; two `differs`: `ai_state::tentacle_beast_boss_load` (0x4c6d10, tagged
likely) and `tentacle_beast_frame_hook` (0x4c7960, likely). No `unsure` tag. The grab's 27 static helpers are
`EXPERIMENTAL_BUILD` code, not in the original (nothing to compare).

**Step 2, read against the disassembly (Observed: `tools/asm.mjs fn`, `VC6_STRICT=1 tools/vc6-compare.mjs --score`).**
- `boss_load` 0x4c6d10: distance 2 (828/828 bytes, 219/219 instructions); the one difference is scheduling at +0x2da
  (the binary pushes 0x87 before `mov ecx, [esi+0x4c]` for the last find_move). The x87 parts match: the HP mark
  (`fild max; fdivr hp; fsub 0.3f; fstp`), the reach (the differences kept in x87 registers, `(dz*dz + dy*dy) + dx*dx`,
  fsqrt), the squeeze point's three `fadd`. No behavioural difference.
- `frame_hook` 0x4c7960: distance 24 (806/806 bytes, 213/213); the differences start at +0xd6 and are the order of
  the step products `frametime * throw_velocity` against the copies of `r->pos` into the ray (the same three
  products, rounded at the same stores). The held victim's `uvec * 1.5`, the landing, the damping and the gravity
  read the same. No behavioural difference.

**C++ fixes:** none needed (no D number taken).

**What the port follows: the 64-bit build's code** (read in the clang x64 object of the unit, `llvm-objdump`;
Observed): with `-ffp-eval-method=double`,
- the HP mark (boss_load, resurface) is f64 `hp / (float)max - 0.3f`, one rounding;
- the reach is the inline `operator-` (each difference rounded to f32 by the constructor) and the inline `len`
  (`(double)(float)sqrt(x*x + y*y + z*z)`: f64 sum, sqrtsd, rounded): unlike the original, which keeps the
  differences unrounded in x87 registers and sums `(z² + y²) + x²` (Inferred: a last-bit difference of the reach
  between the 64-bit build and the original is possible; the port copies the 64-bit build);
- the original release's throw: `vector3 d(...)` rounds each difference (subss) and `d * (2.0f / 3.0f)` multiplies by
  the float 2/3 (mulss); the grab's throw `(swipe - pos) * (2.0f / 3.0f)` is subsd, mulsd by the **double** 2/3, one
  rounding;
- the grab's take: `d < t->reach + 1.0f` is addsd, ucomisd (f64, unrounded);
- the flight: `1 - dt * 0.75` (compiled as `dt * -0.75 + 1`, the same IEEE result), `vy - dt * gravity`,
  `dt * 9.8f + gravity`, each f64 with one rounding; the grab's fall test `y < floor_y - 3.0f` is addsd, ucomisd (f64);
  the grab's held victim `p.x -= uvec.x * 1.5f` f64 per component (the original form: two f32 operations);
- cmd_tentacles' `(int)floor(frand() * 4.0f)`: the double floor of the (exact) product.

**Step 3, undefined behaviour of the original, and what the Rust builds do (Observed in the code, Inferred for the
effect):**
- `boss_load`: the record index is not bounded: a fifth tentacle (all four records taken) writes a record past the
  array, over `tentacle_beast_grab_timer` and the globals after it. The Rust uses the same address (raw pointer) and
  counts `EV_RECORD_PAST_END`. The game has four tentacles and the first load of a level clears the records
  (Inferred). The difftest leaves this case out (one record is always free there): the overwritten globals include
  `tentacle_beast_active_tentacle`'s neighbours, and the two languages' layouts of the test's data are not the game's.
- `tentacle_collect_area_hits` with the grab off: `hits[4]` against a group of up to six: a fifth hit writes over
  `death_anim`, a sixth over `think_timer` (G251; the grab's form stops at four). The Rust writes the same addresses
  and counts `EV_HITS_PAST_END`; `tentacle_apply_area_hits` reads them back the same way.
- `tentacle_beast_cycle_tentacles`: `(tentacle_last_cycled + 1) % 4` with a negative value would index before the
  array: the same address, `EV_CYCLE_INDEX` counted (the unit only stores 0-3).
- Reads through NULL alike in both languages (a crash in both): the original select's slot handle that does not
  resolve, the original release's victim, the three `charinfo_find_move(...)->anim` of the original grab and release,
  `battle_update`'s party members, `collect_area_hits`' group members, `cur_character`, the commands' navpoint and
  party members, `tentacle_begin_sink`'s character with a victim. The Rust reads them with `read_volatile` where the
  value is a field read (so the read is not optimised away), plain reads elsewhere.
- The move pointers passed as `play_move`'s int: the 64-bit build truncates them to the low 32 bits; the Rust passes
  the same truncated value.
- The non-experimental frame hook's ray: only `min_radius` is set by the constructor; `stop_t`, `face` and the hit
  record are left uninitialised by the C++, and `lobj_raycast_all` does not read them with these flags (Inferred
  from levelrender.h's notes: `stop_t` is read with flag 4 only). The Rust zeroes them.
- No loop that cannot end: the living and party lists are circular in the game, the rest are bounded.

**Step 4 (dual calls against the original in the game): a request to the lead.** Both non-matching functions keep
their state in Sum.exe's .bss (the records 0x248c328, the globals) and the characters; neither allocates or loads
files:
- `0x4c6d10 v` (tentacle_beast_boss_load): reached at the level load of the sewers (four calls per load in
  reach.md); one run with `testsaves/02-iron-golem.sav`, list `0x4c6d10 v`, `DualSamples=8`. Worth it for the x87
  reach (the decompiled VC6 code matches the binary's float order, so `same` is expected).
- `0x4c7960 v` (tentacle_beast_frame_hook): reached every frame while a tentacle is up (combat-golems,
  combat-skills), but in the original the held / thrown branches never run (the grab is chosen when `frand() < 0`,
  never; G250), so a dual call checks only the "nothing held" path. Low value; one run with the same save if the
  game is free, list `0x4c7960 v`, `DualSamples=200`.
Not done in this round (the porting agent may not run the game).

**Step 5:** this section.

## The function ledger (24 ported; tentacle_slot's constructor, the static initialisers and the two console objects left in C++)

The grab's 27 static helpers (`exp_tentacle_on`, `_trace`, `_index`, `_index_ok`, `_arm_grab_timer`, `_is_down`,
`_grabbable`, `_set_anims`, `_face_level`, `_snap_to_nav`, `_put_down`, `_drop`, `_pickup_point`, `_flat_distance`,
`_pick_target`, `_gate_watchdog`, `_try_grab`, `_select_action`, `_move_lead_off`, `_take_victim`, `_ai_grab`,
`_hold_tick`, `_throw_victim`, `_ai_release`, `_begin_sink`, `_fly`, `_frame_hook`) are ported as private Rust
functions (`exp_*` in tentacle.rs) called by the exports, as their C++ forms are static functions called by the
public ones. They have no counter and no check-mode entry of their own; each has a mutant in the difftest, caught
through the export that calls it (the table's fourth column). `exp_tentacle_trace` (variadic) is not a Rust function:
the Rust tests `exp_tentacle_trace_on` and calls the log shim with the same format (the shim formats with
`_vsnprintf` as exp_log does).

| # | Function | Mode | Coverage |
|---|---|---|---|
| 0 | `ai_state::tentacle_beast_ai_select_action` | check (rand) | (a)* combat-golems, combat-skills; (b) |
| 1 | `ai_state::tentacle_beast_start_grab` | trace-only | (a)* tentacle-grab-golems, tentacle-fight; (b) |
| 2 | `ai_state::tentacle_beast_ai_grab` | trace-only | (a)* tentacle-grab-golems, tentacle-fight; (b) |
| 3 | `ai_state::tentacle_beast_start_release` | trace-only | (a)* tentacle-grab-golems, tentacle-fight; (b) |
| 4 | `ai_state::tentacle_beast_ai_release` | trace-only | (a)* tentacle-grab-golems, tentacle-fight; (b) |
| 5 | `tentacle_begin_rise` | check | (b) |
| 6 | `tentacle_begin_sink` | trace-only | (a)* combat-golems; (b) |
| 7 | `ai_state::tentacle_beast_boss_load` | trace-only | (a)* load of every sewer scenario; (b) |
| 8 | `tentacle_beast_unload` | check | (a)* exit of every sewer scenario; (b) |
| 9 | `ai_state::tentacle_beast_ai_idle` | trace-only | (a)* combat-golems, combat-skills, ai-save-knock, ai_groups-console, party_inventory-strip; (b) |
| 10 | `ai_state::tentacle_beast_ai_frame` | trace-only | (a)* the same five; (b) |
| 11 | `tentacle_find` | check | (a)* the same five; (b) |
| 12 | `ai_state::tentacle_beast_check_stage` | trace-only | (a)* the same five; (b) |
| 13 | `tentacle_beast_tentacle_submerge` | trace-only | (a)* combat-golems; (b) |
| 14 | `tentacle_beast_tentacle_resurface` | trace-only | (b) |
| 15 | `tentacle_beast_battle_update` | check (C++ alone in the test mode) | (a)* the same five; (b) |
| 16 | `tentacle_beast_cycle_tentacles` | trace-only | (b) |
| 17 | `tentacle_get_attack_kind` | check | (a)* combat-skills, combat-golems; (b) |
| 18 | `tentacle_collect_area_hits` | trace-only | (a)* combat-skills, combat-golems; (b) |
| 19 | `tentacle_apply_area_hits` | trace-only | (a)* combat-skills, combat-golems; (b) |
| 20 | `tentacle_target_in_reach` | check | (a)* combat-skills, combat-golems; (b) |
| 21 | `tentacle_beast_frame_hook` | trace-only | (a)* the same five; (b) |
| 22 | `cmd_tentacles` | trace-only | (b) |
| 23 | `cmd_tentacle_test` | trace-only | (b) |

(a)*: reached by the scenario on the C++ build (round-4 reach.md, 2026-12-15); the class becomes (a) when the lead's
plain against `--rust` run of that scenario is identical. Those scenarios run with the grab off (the default ini):
they reach the original code of each function, not the grab's. Counts: 24 ported, 7 compared in check mode, 17
trace-only; (a)* 19, (b) only 5 (`begin_rise`, `resurface`,
`cycle_tentacles`, both commands); (c) none. The grab's helpers: `exp_tentacle_on` reached (99,455 calls, returning
"off"), and with the switch on, the game agent's run of `tentacle-grab-golems.txt` (Observed, scen-queue result,
2026-12-15 07:07: two plain runs identical, 5,400 frames; the coverage build 0 differing frames) reached 45 of the
unit's 52 functions: all 26 other grab helpers (pick, take, hold tick, throw, landing, drop) and the four grab /
release members. The game agent's own `tentacle-fight.txt` reaches the same grab code. Not reached by any scenario:
`tentacle_begin_rise`, `tentacle_beast_tentacle_resurface`, `tentacle_beast_cycle_tentacles` and the two commands
(class (b)). The two console scenarios this module wrote (`tentacle-console`, `tentacle-test-console`) **crashed
every build, plain included** (Observed by the game agent: `navpoint_find("$npc034")` returns NULL in the sewer
level of testsaves/02-iron-golem.sav and both commands read it without a test), so they were withdrawn from the
branch. Inferred from the code (game agent): outside the test mode nothing sets a submerged tentacle's sink timer,
so the surfacing and the rise run only from `tentacle_test`, which needs a level with `$npc034`.

**Check-mode choices.** Trace-only where a callee changes what the snapshot cannot hold: AI modes and goals (set_mode,
go_idle, goal_remove, goals_clear, set_combat_mode_goal: the handle-slot pool, the party's AI), moves (play_move),
the party leader, the camera, add_hp (the squeeze tick), living_combat_test_defense / resolve_hit_vs (the combat
records), fx_attach_to_character, the network packets, the throw (the ray, find_ground, the navigation-mesh snap) and
console input. The compared seven write only the unit's own state (the records, the globals, the grab's statics) and
the rand state (frand, SetRandomTimeout), all in the snapshot. `tentacle_beast_ai_select_action` with the grab on also
logs (exp_log): the glue drops the Rust side's log lines during a comparison (`rust_side_quiet`), so each line is
written once, by the C++ side. Its first call may read the switches (exp_ini_int, the ini file: read-only).

**Nested calls.** The compared functions call no other round-1-4 module except `distance` (vecquat, round 3: pure)
and `character_instance::get_bone_world_transform` (round 3; writes its out-parameters: locals here. Inferred: if it
caches bone matrices in the instance, the second run sees the cache the first filled, with the same values).
`living_combat::is_busy` is combat's (round 1; read-only). The other way round, boss_ai's dispatchers (round 3) call
this module's C names; the trace-only `ai_frame` calls the compared `select_action` and `tentacle_find` through their
public names, which compare there (the depth guard is 0 under a trace-only function).

## Traps

- **The grab's statics were file statics.** The Rust shares them with the C++ (the switch is read once by whichever
  side runs first), so under `RUST_TENTACLE` the unit gives them external linkage (`EXP_TENTACLE_DATA`, the only
  change to the unit besides the rename windows; the shipped and fixed builds never see it: it sits in the
  `EXPERIMENTAL_BUILD` block). This goes beyond "the unit only for the rename windows" of the brief: a shared change
  to the unit's data linkage, no change to its code. A `--rust` build of a configuration without
  `EXPERIMENTAL_BUILD` would have no such statics: the glue then defines them with the switch at 0 (not read), so
  the Rust runs the original code as that build's C++ does (Inferred; only the experimental `--rust` build was linked).
- **The counters count in the function bodies**, not in the exports: most of this unit's calls come from inside it
  (`tentacle_find`'s 231,108 calls in reach.md are its in-unit callers' sum; `select_action`'s all come from
  `ai_frame`), and coverage.md's class (a) reads the `--rust` build's Rust counters, nested calls included. (Corrected
  before the first build that was tested: the first version counted in the exports only and would have shown these
  as NOT CALLED; advisor, 2026-12-15.)
- **Names (rule 5b):** the exports are `rs_tentacle_<name>` (the two commands `rs_tentacle_cmd_tentacles` /
  `_cmd_tentacle_test`), the shims `rs_tentacle_cb_<callee>`, the counters `rs_tentacle_counters`.
- **Variadic log lines.** The Rust calls a variadic shim (`rs_tentacle_cb_log`, Rust's C-variadic call: f64 for
  every float, as C's default promotion) that formats with `_vsnprintf` into 1,024 bytes, as exp_log does, then writes
  `"%s"`. The text is the C++'s; the difftest compares it.
- **Pointer equality of the move pointers.** `tentacle_move_1 / _2 / _86` may be equal (two NULL lookups): the
  original's ladder then takes the squeeze search for a swipe roll. The Rust compares the pointers the same way; the
  difftest makes them equal or NULL now and then.
- `tentacle_beast_active_tentacle` is a global the C++ re-reads after each call; the Rust reads it where the C++ names
  it (`act()`), and keeps a local only where the C++ does (`t = tentacle_beast_active_tentacle` in the grab's forms).

## Check results (Observed)

- `cargo test --release` (src/rust/pathfinding): 100 passed (3 of them this module's: the f64 spots against their f32
  forms, each test asserting that the f32 form differs somewhere).
- Difftest (final code, 2026-12-15 07:26): 0 differences in 100,000 cases (seed 1; 50,073 with the grab on, 49,927
  off or unread) and in 100,000 more (seed 7); every function called about 4,100 times, about half of them with the
  switch on. The Rust side's grab events over seed 1: 42 picks, 308 takes, 170 throws, 516 landings, 11,375 drops.
- Mutants: 61 (24, one per function, in the original code; 27, one per grab helper, caught through their callers; 1
  for the grab's four-hit limit in `tentacle_collect_area_hits`; 9 width mutants): **61 of 61 caught**. On the way:
  the first run caught 58 (`tentacle_find`'s first mutant crashed every caller and was replaced; the cycle's rise and
  the grab's fall test needed worlds that reach them); after the thin-mutant worlds were added the grab take's width
  mutant (1 difference before) was lost and got a world of its own (the reach boundary: 212 differences now). The
  four-hit limit stays thin (3 differences in 4,242 calls).
- Builds (Observed, through the lock): `--config experimental --compiler clang --arch x64` with `--rust` and with
  `--rust-check` (relinked 07:25 after the counter fix), plain x64 and `--config fixed` (VC6): each "unresolved 0;
  multiply defined 0", and a `.addr` beside each exe. Strict sweep `--only tentacle`: 23 match, 2 differ (boss_load,
  frame_hook, as before), **0 lost**.
- Not run: the game (the porter may not); the full sweep and check.mjs (the lead's, at the merge).

## What the lead must run

1. The scenarios reached by this unit (above, (a)*) plain against `--rust`, `tentacle-grab-golems` (the grab on) included;
2. A `--rust-check` run of combat-golems, combat-skills and tentacle-grab-golems: `rust tentacle:` lines with 0
   differences, and the Rust counters of the `--rust` run for class (a).
3. Step 4's dual calls (above), when the game is free.
