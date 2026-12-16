# visibility_states: round 5 notes (2026-12-15)

*Renumbered at the merge (2026-12-15): D27530-D27532 are now D27213-D27215, in DECISIONS.md; this page uses the new numbers ("to renumber at merge" below is the text as written).*

Module `visibility_states`, two units:
- `src/decomp/game/pathfinding_visibility.cpp` (Sum.exe 0x4b77f0-0x4b87bd): the point visibility of the pathfinding
  graphs, a rotational sweep (the graph points sorted by direction round the query point, the cell edges below it as
  the initial edge lists, then each point tested against the nearest edge of its layer while its two wall edges are
  swapped in or out). 11 functions. Only `determine_point_visibility` is called from outside, by the search's
  `pf_compute_endpoint_visibility` (already Rust, module `search`) when the console's `precalc_vis_method` is on (off by
  default).
- `src/decomp/game/unnamed_states_0x431870.cpp` (0x431870-0x4323da): the boot (1), title (2) and load-game (8) states
  of the game sequence, the build stamp screen, `game_change_level`, the `us_open_demo` console command. 14 compiled
  functions plus the compiler's static initialisers, constructors and destructors.

25 functions ported; 12 compared in `--rust-check`, 13 trace-only.

Files: `src/rust/pathfinding/src/visibility_states.rs` (the Rust: `maths` with its tests, and the game part;
1,260 non-blank, non-comment lines), `src/decomp/modern/rust_visibility_states.cpp` (the glue: 63 shims, the public
names, check mode, the report), `src/decomp/include/engine/rust/visibility_states_rust.h` (layout asserts,
declarations), the rename windows in both units, the difftest (`tools/rust-visibility_states-difftest.mjs`,
`src/rust/pathfinding/src/visibility_states/difftest.cpp`, `difftest_root.rs`), one scenario
(`tools/repro/visibility_states-precalc.txt`, not run by the porter).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read, base 3dfb832 checked, Sum.exe and hybrid-addrs.txt copied) | 21:25 |
| End of the pre-port check (fix committed, 7cf3a0e) | 21:32 |
| First build of the Rust (cargo, the game target) | 21:44 |
| Difftest: 0 differences, 25 of 25 mutants, 3 float controls | 21:50-21:54 |
| Strict sweep of both units after the windows; port committed (10f3da5) | 21:55 |
| Link builds (four, through the lock; about 10 minutes of lock wait) | 21:56-22:17 |
| End | 22:18 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

**Open functions (Observed, 2026-12-15).** In `vc6-matches.txt` 20 of the 25 functions match and five differ:
`pathvis_add_edge_node` 0x4b7d30, `do_single_vis_check` 0x4b8230, `determine_point_visibility` 0x4b8350,
`pathvis_bsp_contains` 0x4b86e0 (all four tagged `likely`) and `state_title_enter` 0x431e20 (`likely`). Also tagged
`likely` but matching or not compiled code: `loadgame_fill_save_list` (inline), the two shared static initialisers
(list boxes, buttons). `loadgame_debug_hook` is `unsure` (an empty function with no address of its own: identical-code
folding; the Rust leaves its calls out, as they do nothing).

**Read against the disassembly (Observed; `node tools/asm.mjs fn`, every instruction):**
- `pathvis_add_edge_node`: the pool-exhausted path loops on DebugError (`jmp 0x4b7d5b` back to the argument pushes),
  as `VSDK_ERROR`'s `for (;;)`; the unlink stores next before prev and zeroes both. Same as the C++.
- `state_title_enter`: `(prev == 14 ? 2 : 1) | (game_flags & 0x1c)` by `sete` / `inc`. Same as the C++.
- `do_single_vis_check`: the midpoint is `fld; fadd; fmul 0.5; fstp` (rounded once at the store, as the 64-bit build);
  the bsp root at `pf_graphs[size][layer] + 0x1c`; `seg2d_segment_intersect(&seg, e, NULL) == 1`, then the `all`
  test. Same.
- `determine_point_visibility`: the control flow, the flag stores (`or byte [n+4], 1` / `and word [n+4], 0xfffe`), the
  pending-group flush, the free loop and the timing report all as the C++. The report's percentages are
  `fild; fmul 100.0f; fdiv total` (double), as the 64-bit build.
- `pathvis_bsp_contains`: the control flow and the compares are the C++'s, but **the arithmetic is not the 64-bit
  build's** (below).

The float operations of every function of the visibility unit, matching or not, were also read for the x87 order
(round 2's lesson, D27200). `add_or_remove_edge` is compiled without optimisation, so every value goes through its
float local, as in the 64-bit build. Three places keep values on the x87 stack where the 64-bit build rounded them to
float. All three are 64-bit-only errors; the VC6 code is right in each, and its bytes do not change.

**Fixed first, own commit 7cf3a0e** (`MODERN_BUILD` only; D numbers of round 5, visibility_states, to renumber at
merge; DECISIONS.md is not this porter's file, so the entries are here and in the code comments):
- **D27213**, `sort_points_clockwise`, the tie break of two points in one direction: `dx`/`dy` of the new point are
  stored (`fstp` at 0x4b78c3 / 0x4b78cd), but the listed point's differences stay on the stack
  (0x4b79b7..0x4b79dd). Under `MODERN_BUILD` `pdx`, `pdy` are doubles. The difference of two floats of different
  magnitude often needs more than 24 bits, so the old rounding changed the comparison's operands in their last bits
  (Inferred); it decides the order of points on one ray.
- **D27214**, `make_initial_edge_tree`: `float_lerp_range` (0x4a4f00) returns its x87 result without rounding (no
  `fstp` before the `ret`), and the caller subtracts `pt->y` from it, stores the float `d` (`fst` at 0x4b7c33) and tests
  the unrounded value (`fcomp` at 0x4b7c37). The 64-bit `float_lerp_range` rounds its return (its own unit, pfgeom,
  already ported, keeps that: it is the C++ function's signature). Under `MODERN_BUILD` the unit computes the
  expression in double itself (`pathvis_lerp_range_wide`, static inline, the same expression), stores `(float)` of the
  difference and tests the double. Effect: `d`, the stored `dist` and the `dx`/`dy` of the initial edges could be one
  unit in the last place off, through double rounding (Inferred).
- **D27215**, `pathvis_bsp_contains`: case 2 keeps the split line's normal and the side value on the stack
  (0x4b870e..0x4b872a, then `fcom` against the float constants); the 64-bit build rounded the normal (the `vector2`
  constructor's float parameters) and compared the side as a float (clang folds that into a double compare against
  9.9999993835808723e-5, Observed in its assembly). Case 1 compares the unrounded `pt->x - p->x`
  (0x4b8763..0x4b8774). Under `MODERN_BUILD` `nx`, `ny`, `side` and `d` are doubles. Effect: a point near a split line
  could take the other side or the both-sides path (Inferred).

Checks of the fix: the strict sweep of both units stays 0 lost (20 matched, Observed, twice: after the fix and after
the windows). The difftest's three float controls (each undoes one fix in a copy of the unit) are caught: D27213 825
differences in 8,000 calls of the sort, D27214 3,177 of 8,000, D27215 1 of 8,000 direct calls (14 in all, through the
visibility check and the sweep) (Observed, 200,000 cases each). Whether the game sees them is Unknown: the unit runs
only with `precalc_vis_method`.

**Undefined behaviour of the original (step 3), and what the Rust builds do:**
- `determine_point_visibility` stores a 51st and later point of one sweep ray past `pending[50]`: in the original over
  its SEH record (`pending[50]` is the saved `fs:[0]` link, restored at the return) and then the return address; in the
  64-bit build over whatever lies above the array. The Rust keeps 1,024 entries (the intent: every point of the group
  flushed), counts each store past 50 (`pending past 50` in the report) and drops stores past 1,024 (`past 1024`).
  The C++ is unchanged. Not reached by the difftest (no world has 51 points on one ray).
- `pathvis_bsp_contains` loops for ever on a node of an unknown type, in both (counted once per call in the Rust).
- An exhausted edge pool (100 edges) calls DebugError for ever, in both. Reached by the difftest (its mock jumps out);
  the call logs agree.
- `pathvis_alt_mode` is never written (false); its branch in `make_initial_edge_tree` reads a pointer at +0x14 of a
  `pf_edge` (unaligned in the 64-bit layout). Ported as the C++ reads it; never run.
- `loadgame_level_list_cb` refills the save list from a NULL selection unchecked (the original's bug, state 8 only):
  the Rust's shim reads the text as the C++ does.

**Step 4, dual calls (request to the lead).** The checker copies `.data`/`.bss` but not the heap, and the graph nodes
live in the level's heap block, so for the sweep only the `.bss` results compare: the edge pool's final contents
(every freed edge keeps its a, b, dist, dx, dy), the lists, the flags. Requested, with `[ConsoleKeys]
Numpad1=precalc_vis_method` pressed after the load and the party walked (as `tools/repro/visibility_states-precalc.txt`)
on `testsaves/01-barbarian-fighter.sav`, each in its own run:
- `pathvis_bsp_contains` 0x4b86e0 (kind `b`): pure, its result is the whole answer. Tests our VC6 code of a function
  that does not byte-match.
- `do_single_vis_check` 0x4b8230 (kind `i`): reads only; the same.
- `determine_point_visibility` 0x4b8350 (kind `v`) with `DualIgnore` for `string_buffer` (0x257ed80, 512 bytes: the
  timing report) and the four read_tsc totals (0x247ec88, 0x247ecf4, 0x247fca0, 0x247fcb8: rdtsc is not on the
  virtual clock).
- `pathvis_add_edge_node` 0x4b7d30 (kind `i`).
These test the VC6 code only; D27213-D27215 are 64-bit-only and are not seen by them.
Struck: `state_title_enter` 0x431e20 (the other non-matching function): it resets the objects, the party inventory and
the items and starts music, which allocate and free heap memory, and the checker must not be given such functions
(docs/tools.md). Its reading above found no difference.

## The function ledger

| Function | Address | Ported | Check mode | Coverage class |
|---|---|---|---|---|
| sort_points_clockwise | 0x4b77f0 | yes | compared | (a) precalc scenario if it runs; (b) difftest, mutant caught |
| make_initial_edge_tree | 0x4b7af0 | yes | compared | (a)? / (b) |
| pathvis_add_edge_node | 0x4b7d30 | yes | compared | (a)? / (b) |
| pathvis_edge_pool_init | 0x4b7da0 | yes | compared | (a)? / (b) |
| pathvis_insert_sorted | 0x4b7df0 | yes | compared | (a)? / (b) |
| add_or_remove_edge | 0x4b7e80 | yes | compared | (a)? / (b) |
| pathvis_free_edge_node | 0x4b8150 | yes | compared | (a)? / (b) |
| pathvis_insert_by_side | 0x4b8190 | yes | compared | (a)? / (b) |
| do_single_vis_check | 0x4b8230 | yes | compared | (a)? / (b) |
| determine_point_visibility | 0x4b8350 | yes | compared | (a)? / (b) |
| pathvis_bsp_contains | 0x4b86e0 | yes | compared | (a)? / (b) |
| game_change_level | 0x431a40 | yes | trace-only | (a) every scenario (loadsave calls it), (b) |
| cmd_us_open_demo | 0x431ba0 | yes | trace-only | (a) precalc scenario if it runs; (b) |
| state_boot_enter | 0x431c60 | yes | trace-only | (a) every run (the main menu at start) (Inferred), (b) |
| build_stamp_show | 0x431cb0 | yes | trace-only | (a) as state_boot_enter, (b) |
| state_boot_leave | 0x431df0 | yes | compared | (a) every run (Inferred), (b) |
| state_boot_frame | 0x431e00 | yes | trace-only | (a) every run (Inferred), (b) |
| state_title_enter | 0x431e20 | yes | trace-only | (a) every scenario (state 2 after game_change_level), (b) |
| state_title_frame | 0x431e70 | yes | trace-only | (a) every scenario, (b) |
| state_loadgame_enter | 0x431e80 | yes | trace-only | (b): state 8 is never entered in v1.40 |
| loadgame_level_list_cb | 0x432200 | yes | trace-only | (b) |
| loadgame_list_dblclick_cb | 0x4322c0 | yes | trace-only | (b) |
| loadgame_load_cb | 0x4322e0 | yes | trace-only | (b) |
| state_loadgame_frame | 0x432370 | yes | trace-only | (b) |
| state_loadgame_leave | 0x4323d0 | yes | trace-only | (b) |
| the static initialisers, constructors, atexit destructors of the load-game objects and ccmd_us_open_demo; ui_listbox's destructor COMDAT | 0x431870-0x431950, 0x431b70, 0x431b80 | no: compiler-generated constructors / destructors | - | - |
| loadgame_debug_hook | (none) | no: empty, no address; its calls dropped | - | - |

Counts: 25 ported (12 compared, 13 trace-only), 0 class (c). The class (a) entries marked "?" depend on the precalc
scenario: reach.md (round 5) had not appeared when these notes were written; the states entries marked (a) are
Inferred from the code (agent.mjs `loadsave` calls `game_change_level`; every run starts in state 1). Every function has
its mutant caught in the difftest, so every one is at least class (b).

**Why the 13 are trace-only:** `gameseq_set_state` runs the leave and enter functions of the states; the others change
the interface screen, the music, the objects, the party inventory, the items, the level names, the console's argument
parser, the load-game screen's gadgets and the file system's find list (heap). No snapshot takes those back.
`state_boot_leave` writes only `cursor_visible`: compared.

**Why the 11 visibility functions can be compared:** what they write is the unit's `.bss` (lists, pool, free list, ray
flag, pending edge, origin, target, init flag; the four read_tsc totals are written by both sides and not compared), the
nodes of `pf_graphs[pf_cur_size][pf_cur_layer]` (only the sort and the sweep write nodes, and only that graph's) and
`string_buffer` (the timing report: clock readings, not compared). Their calls out are `read_tsc`, `timer_get` (both
harmless twice, as the search module found), and the geometry unit's pure `seg2d_segment_intersect` /
`seg2d_point_left_of`. The snapshot holds up to 1 MB (`RG_SNAP_BYTES` set before rust_glue.h), enough for 16,000 nodes.
Nested modules: inside a comparison the only other module's code is pfgeom's two seg2d tests (pure). The caller,
`pf_compute_endpoint_visibility`, is the search module's; in its own check mode it runs `determine_point_visibility`
once per side, and each of those is one outermost comparison here (the depth guards are per module).

## Traps (Observed)

- `level_filename`, `level_script_name`, `level_prev_filename`, `level_entry_point` are macros for `level_info`'s
  members: a glue struct with fields of those names did not compile. The Rust gets the members' addresses from one
  shim (`rs_visibility_states_cb_globals`).
- The difftest renames the glue's public names with llvm-objcopy, references included, so the callback pointers the
  glue's shim stores are the renamed copies: the test maps them back before comparing. And `file_find_files`' nodes
  come from the heap, so the entry texts pointing into them differed between the sides: the test's `operator new` is a
  bump arena that restarts per side.
- The float controls: undoing D27214's compare alone (`d < 0.0f` for `dw < 0.0`) cannot be seen (the sign survives the
  rounding); the control that undoes the unrounded lerp is the one that shows. D27215's rounded normal shows only with
  points near a split line: the difftest puts half its BSP queries within 1e-6 to 1.1e-4 of the node's split.

## Check results

| Check | Result |
|---|---|
| `cargo test --release` | 133 passed (3 new: `visibility_states::maths`) (Observed) |
| Difftest, 1,000,000 cases (40,000 per function) | 0 differences, 15 s (Observed) |
| Mutants (`--mutate all`, 20,000 cases each) | 25 of 25 caught, and the three float controls (Observed) |
| Strict sweep of both units | 20 matched, 0 lost (Observed) |
| Link builds (Observed, 22:17) | `--rust`, `--rust-check`, plain x64 (experimental clang) and `--config fixed` (VC6): unresolved 0, multiply defined 0; each wrote its `.addr` |

## What the lead must run

- `node tools/rust-visibility_states-difftest.mjs` and `--mutate all` (expect 0 differences, every mutant caught; the
  `--mutate all` list has 28 lines, the last three are the float controls).
- The scenario `visibility_states-precalc` on plain, `--rust` and `--rust-check` (the game agent's queue first). Risk:
  the sweep is a developer feature that the shipped game never turns on; on a real level the initial edge lists of all
  20 layers may pass the pool's 100 edges, and the original then calls DebugError for ever (Inferred from the code:
  the original would do the same). If it does, the scenario is a crash of every build, not of the port.
- In `--rust-check` runs: the `rust visibility_states:` lines (12 compared functions; with the sweep off only
  `state_boot_leave` is compared) and the event counters (expected 0).
- The dual calls above (step 4).
- At the merge: renumber D27213-D27215 and add them to DECISIONS.md (text in "Pre-port check").
