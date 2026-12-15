# avoidance (Rust port round 4, 2026-12-15)

Unit: `src/decomp/game/unnamed_avoidance_0x4a6710.cpp` (Sum.exe 0x4a6710-0x4aa77f): the obstacle avoidance. Spells and
summons register avoidance areas (`avoid_area_add`); each becomes one obstacle per size class (a box or an octagon);
overlapping obstacles merge into avoidance polygons; each polygon is clipped against the nav walls into a segment
list whose corners join the A* graph (`avoid_do_poly_seg_list_links`); the avoidance splines are extra walls; the
"avoidance" console command. 67 functions in `vc6-matches.txt` (61 match, 6 differ), all 67 ported; the four static
initialisers (constructors) stay C++. About 1,600 C++ code lines from the first function on (non-blank, not a
comment or preprocessor line).

Callers (grep, 2026-12-15): pathfinding.cpp and its Rust (search.rs, through its `rs_cb_avoid_*` shims: the hot
`rect2d_overlap`, `avoid_poly_get`, `avoid_prim_from_segment`, `avoid_prim_overlap`, `avoid_poly_add_search_nodes`,
the spline getters), the geometry unit, ai_move (round 3: `avoid_segment_hits_prim`, `avoid_area_remove`), gametarget
(`avoid_point_blocked`), spells.cpp and the fx unit (`avoid_area_add`, `avoid_area_remove`,
`avoid_area_contains_point`), the level scripts (`avoid_spline_create`, `avoid_spline_free`), multi_door / shadows
(`avoid_record_axis_at`).

Files: `src/rust/pathfinding/src/avoidance.rs`, `src/decomp/modern/rust_avoidance.cpp` (glue),
`src/decomp/include/engine/rust/avoidance_rust.h` (layout asserts, the X-macro list of the 67 functions with their
cpp_ / rs_ declarations, the shims), the rename windows in the unit, `tools/rust-avoidance-difftest.mjs` with
`src/rust/pathfinding/src/avoidance/{difftest.cpp,difftest_root.rs}`, `tools/repro/avoidance-console.txt`.

## Times (from `date`)

| Step | Time |
|---|---|
| Start (step 0: fast-forward to f1be97c; Sum.exe and hybrid-addrs.txt copied) | 06:34 |
| Pre-port check done (the six non-matching functions read in the disassembly) | 06:46 |
| Rust written, first build (`cargo build --release`, the crate with avoidance.rs) | about 06:58 |
| Difftest: 0 differences in 100,000 cases (first full run) | 07:14 |
| `--mutate all`: 65 of 67 caught; the two weak mutants replaced, 67 of 67 | 07:20 |
| Check-glue difftest 0 differences (after merge_shared_segments became trace-only) | 07:26 |
| Strict sweep of the unit (61 matched, 0 lost); link builds x64 `--rust`, `--rust-check`, plain, VC6 `--config fixed`: unresolved 0, multiply defined 0 (through the lock; `.addr` written) | 07:27-07:37 |
| cargo test --release: 98 passed | 07:26 |
| End (notes, commit) | 07:39 |

## Pre-port check (rust-port.md, "Before porting a module")

1. **Open functions (Observed, 2026-12-15).** Six do not byte-match, and they are the six tagged `likely`:
   `avoid_prim_overlap` 0x4a6e00, `avoid_merge_obstacle_polys` 0x4a73f0, `avoid_clip_segments` 0x4a8df0,
   `avoid_create_obstacle_polys` 0x4a9440, `avoid_add_primitive` 0x4a9eb0, `avoid_poly_add_search_nodes` 0x4aa400
   (`vc6-compare --score` distances 13, 233, 331, 320, 355, 8). No `unsure`. The unit has no `FIXED_BUILD`,
   `EXPERIMENTAL_BUILD` or `MODERN_BUILD` branch.
2. **Read against the disassembly** (`tools/asm.mjs fn`, every instruction of the six; Observed):
   - **Control flow, constants, offsets, call targets: as the C++ in all six.** prim_overlap: the two passes, the
     four tests per pass and their operand orders, `test byte [a], 8` for the box break, the axes c / d of the second
     pass. merge_obstacle_polys: the all-inside branch (bounds, count, the obstacle index by `imul 0x78787879` =
     / 0x88), the walk (count >= 30, the swap of the two outlines, `next == start && cur == poly`), the parity test,
     the bounds by max / min (`test ah, 0x41` / `test ah, 1`) in the order max_y, min_y, max_x, min_x of rect2d's
     layout. clip_segments: navigable test (size, layer order), the cell walls (door flag 2, search stamp), the
     sorted hits, the four add_segment calls with the same arguments, the odd-count failure, the wall marks and the
     backup list (`cmp 0x63; jg`), the offset_state `== -1` stores, merge_shared only for door lists with crossings,
     the corner nodes (flags 0x200, the 0.03 push for soft lists), the link pass. create_obstacle_polys: the
     prohibit bit `(char)~flags & 4 >> 2`, the overlap tests and their argument orders, the n == 1 path (count > 3
     refused without freeing, the backup count reset only there, `(short)` result tested with `test ax, ax`), the
     n > 1 path (n > 3, total > 3, qsort, the triple loop with the -1 marks and the "bad intersection" print), the
     failure path restoring only list[0]'s OFF flag. add_primitive: the switch, the counts, the box and octagon
     points and axes, the bounds, the create / free. poly_add_search_nodes: u tested before t, the two breaks, the
     three length exits.
   - **No decompilation error found.** Not fixed, open (64-bit build only; for the lead): the original's x87 code
     keeps some values unrounded where the 64-bit build rounds them, and rounds some the 64-bit build keeps in
     double. These are the compilers' difference (as round 3's ai_move notes call it), not a value of the source, and
     the Rust copies the 64-bit build:
     - `avoid_prim_overlap`: `ku`, `kv`, `kw` stay on the x87 stack (53 bits); the 64-bit build stores them to float.
     - `avoid_add_primitive`, every outline point: the original rounds the first partial sum of **y** to a float
       (`fld a.y; fadd c.y; fstp [esp+0x28]`, 0x4a9f53..) and keeps x's unrounded; our source sums both in one
       expression, so the 64-bit build rounds once for both. The pattern looks like an inlined vector2 temporary (`*centre +
       *a + *b`) whose y the compiler spilled. Our VC6 build sums y without the spill (Observed in the listing), so the
       VC6 build differs from the original there too.
     - `avoid_clip_segments`: the hit point's y (`dy` and `dy * t` stored, 0x4a90a4 / 0x4a90bf) and the pushed
       corner's y (`offset.y * 0.03` stored, 0x4a92f0); x unrounded.
     - `avoid_poly_add_search_nodes`: the hit point's x keeps `b.x - a.x` and `* t` unrounded (the 64-bit build's
       vector2 operators round each), y as the 64-bit build; and the length is returned from vector2::len in st0
       unrounded where the 64-bit build returns a float.
     Effect: a last-bit difference of an obstacle's outline point, a clip point or a path cost (Inferred: a path
     differs only where a comparison lands on that bit). The forms the binary computes (MODERN_BUILD candidates, not
     tested): add_primitive `y = (float)(a.y + c.y) + b.y` (and so on per point), x unchanged; clip
     `hit.y = (float)((float)(cur.y - prev.y) * t) + prev.y`, `pushed.y = (float)(offset.y * 0.03f) + pos.y`;
     poly_add_search_nodes `hit.x = (b.x - a.x) * t + a.x` in double, the length in double; prim_overlap `ku`, `kv`,
     `kw` as doubles. Whether to change the 64-bit game is the lead's decision (D27204 was made after an out-of-game
     test of this kind).
   - The original's x87 comparisons are not IEEE for NaN (`fcom; test ah, 1` is true when unordered); the 64-bit
     build's are. Only NaN inputs differ (none expected).
3. **Undefined behaviour of the original (Inferred from the code; none fixed):**
   - `avoid_area_rebuild`'s `others[3]` (D7503): a polygon of 5 or more obstacles overruns it. create_obstacle_polys
     refuses merges above 3 obstacles plus the new one, so a polygon has at most 4 and `others` at most 3 (Inferred);
     the Rust's array is larger and counts the event (`rebuild_others>3`).
   - `avoid_clip_segments`' `hits[98]` is unbounded (the original's frame); the Rust keeps 2,048 and counts past 98.
   - `avoid_merge_shared_segments`: `refs[40]` / `done[40]` unbounded (counted past 40); and **the previous segment of
     a reference at `segs[index - 1]` or `segs[index - 2]`**, which is `segs[-1]` when two references of the same side
     lie next to each other along a wall; the original then reads a garbage corner index there and writes a normal and
     a corner offset through it (in the difftest's fake worlds this crashes the C++ reference; counted as
     `shared_segs[-1]`). Kept as the C++ (raw pointer arithmetic); see the check mode.
   - `avoid_seglist_ensure_corner_offset`: a corner on no segment reads `segs[-1]` (counted); a corner on one
     segment without a wall dereferences NULL (the clip never asks: such corners already have state 1).
   - `avoid_merge_obstacle_polys` reads an uninitialised stack polygon's bounds when the obstacle is neither box nor
     circle (never: every obstacle is one; counted; the Rust's is zeroed).
   - `avoid_do_poly_seg_list_links` can write link 20 (the link block's flags word) when the other lists already
     filled 20 (counted, `links>=20`; kept: the same address). `avoid_seglist_add_segment` can write `segs[30]` and
     on (counted). `avoid_spline_create` stores past `points[8]` for descriptions of more than 8 (counted).
   - `avoid_area_contains_point`, `avoid_spline_point_free` and others index without a range test; kept.
4. **Step 4 (dual calls against Sum-orig.exe), request to the lead.** The checker copies the state of a function's
   arguments; the pure float functions qualify (they read an obstacle or a primitive and return a bool or float):
   - `avoid_prim_overlap` 0x4a6e00 (734,460 calls; ku / kv kept on the x87 stack, above);
   - `avoid_poly_add_search_nodes` 0x4aa400 (42,016 calls; the hit x and the unrounded length);
   - `avoid_box_contains_point` 0x4a6b90 (324,351 calls) and `avoid_prim_test` 0x4a6d20;
   - `avoid_circle_contains_point` 0x4a6bf0 (0 calls in the survey: only with a circle area, writer-blizzard-avoid);
   - `avoid_box_box_overlap` 0x4a6f90 (97 calls).
   Saves: `testsaves/04-undead-rider.sav` with summons (ai_combat-summons.txt: the area of a summon), and
   `testsaves/playthrough/pt-35-lenele-palace-khosani-scrolls.sav` with writer-blizzard-avoid.txt for the circles.
   These test the VC6 path; the 64-bit differences above are not seen by a dual call (as round 3's avoid_characters).
   **Struck for the rest:** `avoid_add_primitive`, `avoid_clip_segments`, `avoid_create_obstacle_polys` and
   `avoid_merge_obstacle_polys` write the avoidance tables, the nav walls' marks and stamps and the link blocks (the
   checker would have to copy all of them); the pool and list functions byte-match and hold no float.
   *Update (2026-12-15, the lead's dual-call agent, Observed):* `avoid_add_primitive` was dual called after all
   (kind `i`): 0 of 2 calls the same on save 04 (box) and 1 of 8 on pt-35 (circle), floats in `avoid_seglists` 1 to
   about 50 units in the last place off; a scratch copy rounding the y partial sums to float as above gave 10 of 10
   on each. So the VC6 difference predicted in step 2 is real; not fixed in the source yet
   (docs/future/rust-port.md, "Parallel round 4", dual calls). The six requested functions matched in every call.
5. Recorded here.

## How it is ported

- Every function is a `#[no_mangle] rs_avoidance_<name>` export; calls between the unit's functions are plain Rust
  calls (counted). Raw pointer arithmetic (`wrapping_offset`) everywhere, so an index the C++ takes out of range reaches
  the same memory. Record indices (`ob - avoid_obstacles` and the like) are clang's exact division (`exact_index`), so
  a pointer off a record boundary gives the same index as the C++.
- Out of the unit through the shims `avoidance_cb_*`: vector2::len / len_sq / normalize / negate (the vector unit,
  round 3's vecquat), vector3::random_direction, seg2d_intersect_params, seg2d_point_left_of, pf_node_index,
  pf_mark_nodes_visible_from_point, pf_point_is_navigable, pf_cells_along_segment, pf_next_search_id, the graph
  `&pf_graphs[size][layer]`, timer_get, process_command, print_to_console. CRT direct: printf, puts (clang turns
  `printf("...\n")` into puts), sprintf, strcat, _stricmp, qsort, memset, memcpy, asinf, sin.
- The data stays C++'s (every table of the unit; `avoid_link_blocks` is declared in avoidance_rust.h because the
  unit's header does not).

## Traps (Observed in the clang x64 assembly of the unit, 2026-12-15)

- `fabs(expr)` takes the unrounded double (the double overload: `andpd` on the `addsd` result), so the box test and
  the overlap tests compare doubles; `fabsf(expr)` in avoid_circle_contains_point rounds its argument first.
- `asin(s)` of a float is `asinf`; `sin(ang * 0.5f)` is the double `sin` of the double product (calls `asinf` and
  `sin`, Observed).
- `kv = fabs(...)` and `k_bb = fabs(...)` round to float at the assignment; `ku = fabs(dot(...))` is the float
  overload of a rounded dot. `(kw = fabs(...)) * a->half_b` uses the rounded kw.
- Sums of three floats (`c.x + a.x + b.x`, `a.x * K + c.x + b.x`), the clip's hit point and the pushed corner are one
  double expression each, rounded once; the inline vector2 operators round per component.
- `rect2d_overlap(rect2d, rect2d)` passes 16-byte structs by reference to a copy (Win64); the Rust's extern "C" by
  value does the same.

## Check mode

- **Trace-only (10):** cmd_avoidance (console), avoid_clear_segment_flags (the walls of every list),
  avoid_area_rebuild, avoid_do_poly_seg_list_links (pf_mark_nodes_visible_from_point writes the graph's flags),
  avoid_merge_shared_segments, avoid_clip_segments (wall stamps, the search id, the grid result array),
  avoid_create_obstacle_polys, avoid_area_add (random draws), avoid_area_remove, avoid_add_primitive. The functions
  they call are compared one by one (their C++ bodies call the public names).
- **merge_shared_segments is trace-only because of the original's `segs[-1]` path:** the check-glue difftest found one
  call that differed (a stale pointer-sized value at `avoid_seglists +0x4100`), on a world where the path was taken
  (`shared_segs[-1]` 2 in that seed). And `calc_shared_corner_offset` runs C++ only when its segment arguments are not
  records of the lists or its corners are out of 0..29 (what that path passes): a NaN sign from garbage differed there.
- **Compared (57):** the read-only ones return their result; the writers snapshot what they write: out-parameters
  (prim_from_segment, nearest_edge_hit, poly_from_obstacle, merge_obstacle_polys, rect2d_add_point,
  collect_segment_refs with 40 entries, sort_refs), whole tables for the pools (avoid_seglists 54,320 bytes for the
  corner offsets and add_segment; avoid_link_blocks 84,000; splines, points and counts; ...), every table for
  avoid_reset, and for avoid_seglist_free / avoid_age_segments each nav wall they touch. `RG_SNAP_BYTES` 262,144,
  `RG_SNAP_RANGES` 160. None draws a random number. No sampling: the hottest (rect2d_overlap and avoid_poly_get, 13
  million calls each in the survey) take no snapshot.
- Nested modules: the compared functions call only the vector unit (writes the vector passed), seg2d_intersect_params
  (its out floats, locals), seg2d_point_left_of and pf_node_index (reads). The pathfinding module's check mode calls
  these avoidance functions inside its own snapshot (rust-port.md: "pure, or write only their out-parameter"); that
  still holds.
- Events (Rust side, the report's `events` part, expected 0 in normal play): rebuild_others>3, clip_hits>98,
  shared_refs>40, corner_on_no_segment, merge_uninit_other, links>=20, segs>=30, spline_points>8, shared_segs[-1].

## The function ledger and coverage

All 67 ported. Class (a): reached by a round-3 scenario on the C++ build beyond load (round 4's reach.md), to be run
plain against `--rust` by the lead; class (b): difftest with a caught mutant. Every function has a caught mutant.

| Function | Mode | Class |
|---|---|---|
| cmd_avoidance | trace-only | (b); (a) once writer-avoidance-console / avoidance-console run |
| avoid_clear_segment_flags | trace-only | (b); (a) with writer-avoidance-reset / avoidance-console |
| avoid_box_contains_point, _exact, avoid_prim_test, avoid_prim_test_exact | compared | (a) |
| avoid_circle_contains_point, _exact, avoid_poly_points_in_circle | compared | (b); (a) with writer-blizzard-avoid |
| avoid_prim_from_segment, avoid_prim_overlap, avoid_segment_hits_prim, avoid_box_box_overlap, avoid_poly_points_in_box | compared | (a) |
| rect2d_overlap, seg_params_in_range, avoid_poly_nearest_edge_hit, avoid_poly_from_obstacle, avoid_merge_obstacle_polys | compared | (a) |
| the link blocks, spline points and splines (alloc, get, free, free_index, create: 11) | compared | (a) |
| avoid_seglist_alloc, avoid_poly_alloc, avoid_obstacle_alloc, avoid_area_alloc, avoid_obstacle_free | compared | (a) |
| avoid_seglist_mark_free, avoid_area_free, avoid_seglists_clear_refs, avoid_seglist_free, avoid_poly_release | compared | (a) |
| avoid_area_rebuild | trace-only | (a) |
| avoid_seglist_calc_corner_offset, _shared_corner_offset, _ensure_corner_offset | compared | (a) |
| avoid_do_poly_seg_list_links | trace-only | (a) |
| rect2d_add_point, avoid_seglist_add_segment, ptr_array_contains, avoid_collect_segment_refs | compared | (a) |
| qsort_cmp_float_asc, avoid_ref_entry, avoid_sort_refs_along_segment | compared | (a) |
| avoid_merge_shared_segments | trace-only | (a) (10 calls in the survey) |
| avoid_clip_segments, avoid_create_obstacle_polys, avoid_area_add, avoid_area_remove, avoid_add_primitive | trace-only | (a) |
| avoid_qsort_cmp_poly_word | compared | (a) (1 call: phoenix-porter-console) |
| avoid_age_segments | compared | (b) (a merged polygon that fails to clip; 0 calls in the survey) |
| avoid_reset, avoid_obstacles_overlap, avoid_poly_get, avoid_poly_add_search_nodes, avoid_point_blocked, avoid_area_contains_point | compared | (a) |
| avoid_record_axis_at | compared | (b) (obstacles_debug_render only) |

Counts: 57 compared, 10 trace-only, 0 left in C++. Class (a) 60 by reach.md; 5 more (cmd_avoidance,
clear_segment_flags, the two circle tests, points_in_circle) once the writer's scenarios run on `--rust`; (b) only:
avoid_age_segments, avoid_record_axis_at. (c): none.

## The difftest

`node tools/rust-avoidance-difftest.mjs [--cases N] [--seed S] [--mutate NAME|all] [--check-glue]`. Fake worlds: closed
wall loops on separate cells of a grid (walls never cross, as on a level), door walls on their own, navigability as
the even ray-crossing parity of the loops (so the clip's inside / outside state agrees with the walls it crosses),
all cells returned by the grid query, visibility graphs per size class and layer, and the avoidance tables built by
the C++ from random add_primitive / area_add / area_remove / spline_create calls. One rule keeps the worlds inside what
the original survives (prohibit_rule): a second prohibit obstacle of a size class and layer goes in only on top of
the first (so that it merges), else it is made soft. Even so, the original's `segs[-1]` path still crashes the C++
reference about once in 3,600 cases; the run then ends with its counts (exit 3) and the driver goes on with the next
seed. A crash of the Rust alone would count as a difference (none).

Results (Observed, 2026-12-15): 0 differences in 100,000 cases (seed 1) and in 200,000 (seed 7); every function
called directly about 1,500 times per 100,000 cases (avoid_ref_entry and sort_refs about 200); `--mutate all` 67 of
67 caught (20,000 cases each); `--check-glue` 0 differences counted by the check wrappers in 100,000 cases (seeds 1
and 50).

## What the lead must run

- New tool for docs/tools.md (not edited here, the brief forbids it): `tools/rust-avoidance-difftest.mjs`.

- The scenarios of reach.md that call the unit (most of them: ai_combat-summons, the boss fights, khosani-lab, ...),
  plain against `--rust` and `--rust-check`; the writer's writer-avoidance-console, writer-avoidance-reset,
  writer-blizzard-avoid (they reach cmd_avoidance, clear_segment_flags and the circles), and
  `tools/repro/avoidance-console.txt` (save 04; queued for the game agent).
- In check mode, look at the `events` part of the `rust avoidance:` lines: a `shared_segs[-1]` above 0 means the
  original's garbage path ran in the game.
- The dual calls of step 4 above.

## Open

- The 64-bit build against the original's x87 rounding in prim_overlap, add_primitive, clip_segments and
  poly_add_search_nodes (pre-port check, step 2): not changed; the lead's decision.
- The original's `segs[-1]` path in merge_shared_segments: real levels apparently avoid it (10 calls in the survey,
  no crash; Inferred), the fake worlds do not always.
