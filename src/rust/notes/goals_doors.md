# goals_doors: round 4 notes (2026-12-15)

Module `goals_doors`: the unit `src/decomp/game/unnamed_goals_doors_0x475180.cpp` (Sum.exe 0x475180-0x4778ab): the
multiplayer handle and player-list helpers, the AI goal slots (evaluate, sort, find, alloc, add, remove, dispatch), the
AI service request, the doors and the level object / level record lookups. 67 compiled functions, 63 byte-match; 65
ported, 2 left in C++. 1,245 code lines of C++ (non-blank, non-comment, before the windows).

Files: `src/rust/pathfinding/src/goals_doors.rs`, `src/decomp/modern/rust_goals_doors.cpp`,
`src/decomp/include/engine/rust/goals_doors_rust.h`, the rename windows in the unit,
`tools/rust-goals_doors-difftest.mjs` with `src/rust/pathfinding/src/goals_doors/difftest.cpp` and `difftest_root.rs`,
and the door scenario, which the game agent ran as `tools/repro/goals_doors-doors-v2.txt` (its branch; see "The door scenario").

## Times (Observed, from the clock, EST)

| Step | Time |
|---|---|
| Start | 06:34 |
| End of the pre-port check (reading, step 4 request) | 06:45 |
| First build of the Rust module (cargo) | 06:54 |
| First `--rust` link build (unresolved 0, multiply defined 0, `.addr` written; the lock log) | 07:04 |
| Difftest at 0 differences (seeds 1-12, 100,000 cases each, the first NaN-lenient compare) | 07:20 |
| Difftest at 0 differences with the strict compare (seeds 1-10) | 07:24 |
| Every mutant caught (65 of 65) | 07:26 |
| End | 07:34 |

## Pre-port check

**Step 1 (Observed).** Open functions: four, each tagged `likely` and not byte-matching (`vc6-matches.txt` "differs";
the sweep's `--only goals_doors`: 63 match, 4 differ): `matrix3_pack_orientation` 0x475380, `matrix3_unpack_orientation`
0x475430, `ai_goal_evaluate` 0x475830, `door_find_floor_point` 0x476ab0. No `unsure` function. The other 63 are `exact`
and byte-match.

**Step 2, read against the disassembly (`tools/asm.mjs fn`, `vc6-compare.mjs --score`; Observed, 2026-12-15):**
- `matrix3_pack_orientation`: the same stores (signs byte at +0x10; rvec.x / rvec.y stored twice, the game bug in the
  comment); only the frame differs (0x10 against 8). No behavioural difference.
- `ai_goal_evaluate`: the jump table 0x475cd4 read entry by entry (1 attack, 2 and 8 follow / protect, 3-5 cast, 6
  switch-combat, 7 / 10 / 11 / 13 / 17 keep, 9 pathfind, 12 goto-navpoint, 14 backstab, 15 sneak, 16 hide) and every
  case's tests and results against the C++: the same, including the sneak verdict (`not dl; movsx; and 1; or 2` is
  `flags & 1 ? DONE : SUSPEND`) and the NULL target read of a cast-at-target goal during a cutscene (the original's
  bug). No behavioural difference.
- `door_find_floor_point`: the same loops, edge test (`flags & 2`, door byte +0xa), ray fields and hit test. The
  binary keeps `dir.x * t` unrounded where the C++ rounds it, but `dir.x` is 0 (and `dir.z`), so the result is the
  same. No behavioural difference.
- `matrix3_unpack_orientation`: **a precision difference of the 64-bit build, not fixed** (advisor, 2026-12-15: record
  it as an open item, as vecquat's `cquat::multiply`). The original (x87 at the CRT's 53-bit precision) keeps
  `a = 1 - r0*r0` and `u0*u0` unrounded on the stack and spills `r1*r1` and `u1*u1` as floats (`fstp [esp]`,
  `fstp [esp+8]`); its square roots take the unrounded differences. The 64-bit build rounds `a` to float at its
  assignment and every `fabsf` argument to float, and its square roots are float square roots. So `rz`, `uz`, `fx`, `fy`
  (and `fz` through them) can differ from the original in the last bit. Multiplayer only (NEW_LEP); never called in a
  single-player run (reach: 0). The Rust copies the 64-bit build. **Open item for the lead**: a 64-bit-only fix like
  D27201 (spell `a` as double and the two squares as floats under `MODERN_BUILD`) if the multiplayer path is ever run.

**Step 3, undefined behaviour (Observed in the code):**
- `door_find_floor_point`: `pf_edge *edges[4]` takes every navigation edge of the door, without a bound. More than four
  edges of one door overwrite the C++'s stack frame. The Rust keeps up to 64 (and searches those) and counts the case:
  event **floor point with more than 4 door edges**. Inferred: doors have at most four edges (the comment says so; the
  game's levels never showed otherwise), so the count should stay 0.
- `ai_state::goal_alloc`: with every slot kept (flag 1) `best` stays -1 and the leader code writes
  `goals[-1].flags |= 0x100`, inside ai_state (offset 0x64 in the 64-bit build). Kept: the Rust writes the same
  address; event **goal_alloc writes goals[-1]**.
- NULL reads kept as reads (the C++ faults there, the Rust faults there through a volatile read): `ai_goal_evaluate`'s
  cast-at-target goal without its target during a cutscene, and the follow goal of a type-7 owner without a player
  record; `door_in_use_range`, `lobj_is_door` and `door_find_floor_point` on a door-flagged object without a door
  record.
- Unchecked indexes kept as raw offsets: `mp_net_handle_map[handle_to_index(h)]` in the two net-handle readers,
  `lobjs[i]`, `lobjs[doors[i].lobj_index]`, `layers[n]`, `pf_grid_cell_results[c]`.
- `mp_quantize_position`'s `(short)` of an out-of-range value: `cvttsd2si` to 32 bits, then the low 16 (glue::cvtt,
  then `as i16`), as clang compiles it.
- The pointer differences `l - lobjs` and `d - doors` are exact divisions in clang (shift, then the modular inverse);
  the Rust computes them the same way (`div_exact_144`, `div_exact_152`, tested in `cargo test`).

**Step 4, dual calls (request to the lead):**
- `ai_goal_evaluate` 0x475830 (differs, likely): the checker can copy its state (the goal record and the ai_state it
  reads; its callees are getters). Save: any save with AI goals running, e.g. testsaves/09 or pt-11 (`ai_goal_evaluate`
  ran 172,643 times over all the round-3 scenarios together, beyond load in 51 of them). The type-12 goal on the running goal moves
  its owner: exclude it or accept that one side moves the owner.
- `door_find_floor_point` 0x476ab0 (differs, likely): called at level load for every door (545 calls); it writes the
  door's floor point and the pathfinder's cell list; it allocates nothing (docs/tools.md's rule for the checker). Round 3
  checked `ai_state::load` at load on pt-01, so the same at load on pt-11 (doors with named paths), 0x476ab0 kind `v`.
- `matrix3_pack_orientation` / `matrix3_unpack_orientation`: **struck**, multiplayer only (no single-player caller).

## The port

- **Float semantics** (read in the clang x64 assembly of the unit, 2026-12-15; the module comment lists them): f64
  evaluation rounded at stores, arguments, casts and returns; the two folded double constants of
  `mp_dequantize_position`; the sign flips of `matrix3_unpack_orientation` (`xorps`, so `-x`).
- **qsort / bsearch**: the Rust calls the C runtime's own (`ai_goal_compare` never returns 0, so the order of equal
  goals is the CRT's algorithm; ai_think did the same). Their comparators are the Rust exports.
- **Left in C++**: `lobj::lobj()` (a constructor, reached 139,560 times at load) and `mp_handle_new_mon` (it runs
  `~Character` and `operator delete`; multiplayer only, never reached).
- **Names**: every export is `rs_goals_doors_<name>`, every shim `goals_doors_cb_<name>`, the counters
  `rs_goals_doors_counters` (65 functions and 2 events).
- **No calls into another module's Rust**: the AI getters (`is_mode`, `is_casting`, ...) and the door helpers of other
  units are called through shims under their C names, so after the merge they reach whichever side owns them.

## Check mode (--rust-check)

- **18 trace-only**: `goal_remove` (it frees the goal's path in the path pool) and everything that reaches it
  (`goals_remove_type9`, `goals_remove_type1`, `goals_remove_types_3_5`, `goal_add`, `goals_clear`,
  `goals_remove_unmarked`, `ai_goals_validate`), `process_goals` (the goal handlers), `door_start_move` (a sound, the
  saved two-stage state) and its callers (`door_set_open`, `door_set_closed`, `door_toggle_state`,
  `door_apply_saved_state`), the multiplayer senders and the host's handler (`mp_broadcast_packet_3e`,
  `ai_service_request`, `mp_handle_srv_req`), and `door_find_floor_point` (it writes the pathfinder's cell list
  `pf_grid_cell_results` and the ray-cast globals; load only).
- **47 compared**, each with its snapshot in the glue (Rust first, the C++ result used). Two of them route a call to the
  C++ alone when it would change the world: `ai_goal_evaluate` on the running goto-navpoint goal (12: the owner is put
  on the point, `find_ground` runs) and `door_update` when the auto-close wait is over (it starts a move). Those count
  as C++ calls and in the report's "routed to the C++ alone".
- **pick_layer's snapshot** holds `pf_cur_size`, `pf_cur_layer` and `pf_cur_graph`: `pf_point_is_navigable` selects
  the graph. `goal_alloc`'s holds the whole ai_state (so `goals[-1]` too), `ai_goal_next_id` and the leader's player
  flags. `lobjs_hide_by_prefix` / `lobjs_show_by_prefix` write every level object's flags: too many ranges for
  `rg_snapshot`, so the glue saves, restores and compares the flags itself (up to 16,384 objects).
- **Nesting**: the depth guard catches calls through the public names. The Rust side of a compared function reaches
  only pure siblings by direct Rust calls (door_from_lobj, door_is_open, lobj_is_door, get_layer_n, goal_find,
  ai_goal_type_fields). Calls from other modules' comparisons into this unit compare here at depth 0 (getters, or
  functions whose snapshot is their own); the trace-only ones run the C++ alone.
- **Sampling** (reach.md's call counts, over a million in the round-3 scenarios): `lobj_from_index` (38.8 M),
  `lobj_index_compare` (21.9 M), `ai_goal_type_fields` (15.2 M), `has_goal_without_flag20` (5.1 M), `door_from_lobj`
  (4.4 M), `goal_find` (3.6 M), `door_update` (3.6 M), `ai_goal_compare` (2.6 M), `lobj_index_out_of_range` (2.6 M),
  `character_is_locally_controlled` (1.0 M): the first 2,000 calls of each compared, then one in 64; the others run the
  C++ alone (counted; "not sampled" in the report).
- Float results checked with `rg_ck_f` / `rg_ck_floats` compare NaN-equal (rg_feq); the snapshots compare bytes
  (`rg_snap_compare` is a memcmp). So a door with NaN poses would log a `door_update` difference in check mode when
  the two sides' NaNs differ in sign (the difftest saw that 1 to 4 times in 100,000 random cases with NaN poses; Inferred:
  real door poses are never NaN).
- **Not run**: the glue's 47 check wrappers and 65 `--rust` forwarders are compiled and linked (both builds,
  unresolved 0) but never executed: the difftest renames the glue's public names away and calls `cpp_*` against
  `rs_goals_doors_*` directly. Their first run is the lead's.
- **Callees read for purity** (Observed in the source, 2026-12-15): get_team, has_status, is_rider, get_mount,
  is_dead_type, living_from_handle / obj_from_handle / handle_to_index (array lookups), player_from_handle (list
  walks), Player::is_leader, nw_addr_equal, cutscene_script_is_active, savegame::two_stage_get (its name hash uses a
  local Crc32), GameTimer::GetElapsedTime / GetRemainingTime, path_get_destination, can_backstab_target (is_enemy,
  distance_between_edges, normalize: getters per the ai_think notes), pf_point_is_navigable (pf_select_graph's three
  globals, in the snapshot; pf_bsp_node_find reads), quaternion_slerp and to_matrix_b (their outputs only).

## Function ledger

Class (a): reached beyond load by a round-3 scenario (reach.md) or by `goals_doors-doors-v2.txt`; (b): covered by the
difftest with its own mutant caught; (c): unverified. Every ported function has a mutant (65 of 65, below), so (a)
functions are also (b).

| Function | Ported | Check mode | Class |
|---|---|---|---|
| mp_player_find_by_addr, mp_player_find_by_id, mp_player_find_by_name | yes | compared | (b) multiplayer |
| mp_obj_from_net_handle, mp_local_handle_from_net, mp_handle_to_net | yes | compared | (b) multiplayer |
| mp_map_net_handle | yes | compared (map entry, net handle) | (b) multiplayer |
| mp_all_players_have_status | yes | compared | (b) multiplayer |
| matrix3_pack_orientation, matrix3_unpack_orientation | yes | compared | (b) multiplayer |
| mp_broadcast_packet_3e | yes | trace-only (sends) | (b) multiplayer |
| mp_handle_new_mon | **C++** (destroys characters) | - | - |
| mp_quantize_position, mp_dequantize_position | yes | compared | (b) multiplayer |
| character_is_locally_controlled | yes | compared, sampled | (a) |
| ai_goal_evaluate | yes | compared (type 12 running: routed) | (a) |
| ai_goal_compare | yes | compared, sampled | (a) |
| ai_goals_sort | yes | compared | (a) |
| goals_remove_type9, goals_remove_type1, goals_remove_types_3_5 | yes | trace-only | (a) |
| goal_find | yes | compared, sampled | (a) |
| ai_goal_type_fields | yes | compared, sampled | (a) |
| goal_alloc | yes | compared | (a) |
| goal_add, goal_remove, goals_clear, process_goals, ai_goals_validate | yes | trace-only | (a) |
| has_goal_without_flag20 | yes | compared, sampled | (a) |
| goals_mark_keep | yes | compared | (a) |
| goals_remove_unmarked | yes | trace-only | (a) |
| ai_service_request, mp_handle_srv_req | yes | trace-only | (b) multiplayer |
| lobj_index_compare | yes | compared, sampled | (a) |
| name_ptr_stricmp_compare | yes | compared | (a) |
| door_from_lobj | yes | compared, sampled | (a) |
| door_is_open | yes | compared | (a) |
| lobj_door_is_open | yes | compared | (b) (reach 0; gametarget calls it after a failed toggle) |
| door_in_use_range | yes | compared | (a) |
| door_find_floor_point | yes | trace-only | (a) |
| door_set_open, door_set_closed | yes | trace-only | (a) (`goals_doors-doors-v2.txt`, `dooropen`) |
| door_toggle_state | yes | trace-only | (a) (3 calls, gametarget-lab-interact) |
| door_start_move | yes | trace-only | (a) |
| door_update | yes | compared (auto-close: routed), sampled | (a) |
| door_find_by_name | yes | compared | (b) (only the console's door_open / door_close / door_toggle NAME reach it) |
| lobj_is_door | yes | compared | (a) |
| door_apply_saved_state | yes | trace-only | (a) |
| door_is_open_by_name | yes | compared | (a) |
| lobj_find_textured_record | yes | compared | (b) (reach 0) |
| level_marker_find, level_vis_record_find, level_trigger_record_find | yes | compared | (a) |
| lobj_get_layer | yes | compared | (b) (reach 0) |
| lobj::lobj | **C++** (constructor) | - | - |
| lobj::get_layer_n, lobj::pick_layer, lobj::set_layer_n | yes | compared | (a) |
| lobj_index_out_of_range | yes | compared, sampled | (a) |
| lobj_get_bbox, lobj_get_bounding_sphere, lobj_get_count | yes | compared | (a) |
| lobj_from_index | yes | compared, sampled | (a) |
| lobj_find_by_name | yes | compared | (a) |
| lobjs_hide_by_prefix, lobjs_show_by_prefix | yes | compared (own flags check) | (a) |

Counts: 65 ported (47 compared, 18 trace-only), 2 left in C++. Classes: 46 (a) (44 by round-3 reach, 2 by the door
scenario), 19 (b) only (15 multiplayer, `lobj_door_is_open`, `door_find_by_name`, `lobj_find_textured_record`,
`lobj_get_layer`), 0 (c).

## The difftest

`node tools/rust-goals_doors-difftest.mjs [--cases N] [--seed S] [--mutate NAME|all]` (through the build lock: it
links an exe). Random fake worlds (four characters with AI states and five goals each, players, a multiplayer list,
twelve level objects, up to six door records sorted by object, the name index, navpoints, vis sets, named paths, waving
records, navigation edges with at most four per door, wall-grid cells, the net handle map, the packet table); every
function called directly in turn on both sides from the same start. Mocks log every call (objects by region and
offset, floats by bits) and answer from a generator restarted at the same seed. Compared: the result, every byte of
the world (a float word whose two NaNs differ only in the sign counts as equal), the ordered call log.

Results (Observed, 2026-12-15): 0 differences in 100,000 cases for each of the seeds 1 to 10 (about 1,540 calls of
each function per seed; 2 s per 100,000 cases). Mutants (`--mutate all`, 65,000 cases each, 1,000 calls of the mutated function): **65 of 65
caught**. The weakest: door_in_use_range 1 difference in 1,000 calls (the mutant moves the range from 36 to 30
squared units), lobj_door_is_open 5, ai_goal_evaluate 6, process_goals 9; the others 15 to 1,000.

The first mutant run (20,000 cases) caught 62: `ai_goal_evaluate` (its random goals rarely reached the attack case;
the generator now gives the evaluated goal every type equally, the running goal half the time and a combat-ready owner
more often), `goal_remove` (the NaN trap below) and `door_from_lobj` (its mutant crashed the test, because the
mutated C++ reported doors the Rust's lobj_is_door then read through NULL; the mutant now changes the flag test).

The faulting inputs of the original (above) are not generated: a door flag without its record for the functions that
read it, a NULL target read during a cutscene (the cutscene mock answers no after a failed lookup), a missing player
record of a type-7 owner in the AI functions.

## Traps

- **alignas(16) on an element type pads it**: the difftest's first form wrapped `door_info` (0x98) and `s3d_navpoint`
  (0x38) in `alignas(16)` byte structs, so the arrays had a stride of 0xa0 / 0x40 and the code read the second record
  at the wrong place. The arrays now carry the alignment, the elements none (static_assert on their sizes).
- **ints are NaN patterns**: the first NaN-equal compare took any two NaN words as equal, so the `goal_remove` mutant
  (priority -1 written as -2: 0xffffffff against 0xfffffffe) went unseen. Now only a sign difference of two NaNs is
  forgiven.
- **NaN payloads**: `door_update`'s pose blend `closed * e + open * (1 - e)` with NaN poses gave a NaN of the other sign
  in 1 to 4 of 100,000 cases: clang orders the x and y products `(1 - e) * open` and the sums `(open part) + (closed
  part)`, so a different NaN operand comes first. The values are NaN on both sides; the difftest compares float words
  NaN-equal, as the glue's rg_feq does.
- `PURE` is a macro of the Windows headers: the glue's helper is `GD_PURE`.

## Builds and checks (Observed, 2026-12-15, through the build lock)

- `cargo test --release`: 99 passed (the module's two: the layout numbers, the exact divisions).
- `--config experimental --compiler clang --arch x64 --rust`: unresolved 0; multiply defined 0; `.addr` written.
- the same with `--rust-check`: unresolved 0; multiply defined 0; `.addr` written.
- plain x64 (`--config experimental --compiler clang --arch x64`): unresolved 0; multiply defined 0.
- `--config fixed` (VC6): unresolved 0; multiply defined 0.
- strict sweep of the unit (`VC6_STRICT=1 node tools/vc6-sweep.mjs --only goals_doors --check src/decomp/vc6-matches.txt`,
  after the windows): 63 match, 4 differ, **0 lost**.
- The game was not run (brief); the check build's `rust goals_doors:` lines are the lead's to read.

## The door scenario (Observed by the game agent, 2026-12-15)

- `goals_doors-doors.txt` (written without a run, queued 06:45) **crashed** every run, in the agent harness, not in
  the game: `out()` in `src/decomp/modern/agent.cpp` appends to one 16,384-byte buffer for the whole frame-mode script
  and has no guard when it is full; eight `doors 60` listings overflowed it (the game agent's reading;
  `writer-doors-console` crashed the same way). A harness bug for the lead (agent.cpp is not this module's file).
- The game agent's variant `goals_doors-doors-v2.txt` (only the first and last `doors 60`) **ran**: two plain runs
  identical over 2,400 frames, the coverage build identical; 24 of the unit's 67 functions above the load baselines,
  `door_set_open` and `door_set_closed` among them. It is on the game agent's branch; this branch drops the crashing
  first form.

## Non-blocking items

- The Rust's `ray`, `hit` and `q` buffers are byte arrays written through float / int pointers: misaligned writes
  by Rust's rules, harmless on x86 (Inferred); `[u32; N]` buffers would be cleaner (a change for the next round).
- The `door_in_use_range` mutant is caught once in 1,000 calls: few random cases land at a distance between 5.5 and 6.
- `fn_names` has `lobj::get_layer_n` etc.; matrix's glue already reports names with `::`.
- The difftest needs a docs/tools.md entry (the lead's file).

## What the lead must run

- `goals_doors-doors-v2.txt`: plain against `--rust` (`door_set_open`, `door_set_closed`, `door_start_move`'s
  reversal branch).
- The round-3 scenarios that reach the goals (all 54 call `process_goals`) and the Khosani lab ones (doors), plain
  against `--rust` and `--rust-check`; in the check build the `rust goals_doors:` lines should show 0 differences, the
  two events 0 (Inferred), and the routed count.
- The dual calls of step 4 if the checker can take them.

## Code lines ported

Non-blank lines that are not a `//` comment (Observed): the unit 1,245 (before the windows); the Rust module 1,736
(rustfmt's vertical layout; doc comments not counted); the glue 781; the difftest 984.
