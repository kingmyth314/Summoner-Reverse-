# Shared glue helpers (2026-12-13)

One agent, after round 1 and before round 2: one shared version of each device the round-1 agents invented, the five
round-1 modules (and the two pathfinding modules where cheap) moved onto it with no change in behaviour, and a rand
accessor so that functions that draw random numbers can be compared in check mode. The brief for the next round is in
[README.md](README.md), "Shared helpers".

Start: 20:40 (2026-12-13). End: 21:23, see [Times](#times).

## Survey (Observed in the code, 2026-12-13, before any change)

### The member-function window (the C++ reference body of a function whose public name the glue defines)

| Variant | Used by | How |
|---|---|---|
| per-function rename | pfgeom, pathfinding, ghost_rider (free functions), khosani_lab, matrix (3 free functions) | `#define name cpp_name` ... `#undef name` around each ported definition in the unit; the glue defines `name` |
| data-less derived class | ghost_rider (`ai_state_gr_cpp : ai_state`, 8 members), matrix (`cpp_matrix_ref::matrix : ::matrix`, `matrix43`) | the window also `#define`s the class name to the derived one, so the body becomes a member of the derived class; the glue calls it through a `static_cast` of `this` |
| class rename for the whole unit | camera | `#define camera cpp_camera` before the unit's includes (the unit defines every member), plus `extern "C"` entry points `cpp_camera_<name>` at the end of the unit |
| hook at the top of each body | combat | `RC_HOOK(f, return rc_<name>(...);)` as the first line of each of the 58 bodies; `rc_divert` decides whether the glue takes the call or the C++ body runs |

### The check-mode frame

| Piece | pfgeom | pathfinding | combat | ghost_rider | camera | matrix | khosani_lab |
|---|---|---|---|---|---|---|---|
| order | Rust first | Rust first | C++ first | Rust first | Rust first; C++ first when a cutscene shot is sampled | Rust first (on copies, no restore) | C++ first |
| depth guard | none (no recursion through public names) | `pfr_depth` | `rc_depth` (+ `rc_body_once` for trace-only calls through the hook) | `gr_depth` | `cam_depth` | `thread_local mx_depth` (+ sampling, `RustMatrixCheckEvery`) | `kl_depth` |
| snapshot | struct of the globals | named range list with kinds, by scope | up to 4 `living_combat` records by value, field-named report | named range list (`rng_add`, 24 ranges, 32 KB) | struct (camera, occluders, fog, game_flags, sequence objects), field-named report, view masking | `this` and out-parameters copied | struct of the puzzle state, plus a record/replay of the avoidance splines |
| difference text | `ck_note/ck_f/ck_i/ck_p/ck_v2` | the same plus `ck_pc/ck_node/ck_path` | its own (field names) | `ck_note/ck_i/ck_p`, first differing dword per range | first differing word, field name | `ck_note/ck_fs/ck_i` | block names |
| log throttle | `logged < 10 \|\| diffs % 1000 == 0` | same | same | same | `++logged > 10 && % 1000` (the same numbers) | same | `diffs <= 10 \|\| diffs % 1000 == 0` (the same numbers) |
| "differs" line | `(#d of c calls):%s inputs %s` | `(#d of c compared calls):%s inputs %s` | `(#d of c calls):%s` | `(#d of c compared calls):%s` | `(#d of c calls): %s +0x%zx: Rust %08x, C++ %08x` | `(#d of c compared calls):%s inputs%s` | `(#d of c compared calls):%s; open cells %s; S0 splines %d` |

### The counters and the report

All seven count per function and side; all but pfgeom read the Rust's own counter array and log a total line, the
per-function lines and NOT CALLED lines every 5 s and at exit, from a frame hook with the same 15 lines of
`GetTickCount` / `atexit` code. The formats differ in detail (functions per line 5 / 6 / 8, combat's four columns,
ghost_rider's `(c)/(t)` tags, khosani_lab's "C++ entry calls" and single NOT CALLED line, extra totals in camera,
khosani_lab, pathfinding, matrix). pfgeom (the pilot) has no Rust counters, no depth guard, a "differences/calls" format
and no NOT CALLED line, and logs only in the check build.

The Rust counter statics: six modules, six copies of the same 10 lines (`#[repr(C, align(16))]` struct, `#[no_mangle]`
static, `count`), four with `unsafe fn count`, two (camera, matrix) with a safe one. pfgeom has none.

### Shims (rs_cb_*)

Every module: `extern "C"` functions in its glue file, prefixed per module (`rs_cb_gr_`, `rs_cb_camera_`,
`rs_cb_matrix_`, `rs_cb_kl_`, combat's `rsc_`, pathfinding's `rs_cb_`), one line each. Nothing to share beyond the
convention; several modules have their own shim of the same C++ function (`living_from_handle`: combat, ghost_rider,
camera; `vector3::normalize`: combat, matrix, pathfinding). Left as they are: a shim is one line, and a shared one would
tie the modules' link names together.

### Rounding helpers (Rust)

| Helper | Defined in | Used by |
|---|---|---|
| `w(x) -> f64` (or `Wide`) | every module | every module; pfgeom, search and khosani_lab switch `Wide` to f32 for their negative controls |
| `cvtt` (x86 cvttsd2si) | pfgeom (with the `naive_int` experiment), ghost_rider (`maths::cvtt`, the same function) | pfgeom, search, combat (imported from pfgeom), ghost_rider |
| `floor_i32`, `ceil_i32` | pfgeom | pfgeom, combat |
| `sqrt_f64` / `sqrtsd` (SSE2 sqrtsd) | pfgeom, matrix (the same code) | pfgeom, search, combat, matrix |
| `fabsf` | camera, matrix (the same code) | camera, matrix |
| `sqrt_errno` | matrix | matrix only |

### rand

| Module | How |
|---|---|
| combat | C++ first; `#define rand rc_rand` in the unit records the C++'s draws, the Rust's `rsc_rand` replays them; the number of draws is compared |
| ghost_rider | every function that can draw is trace-only (6 of them, among others) |
| matrix | `set_random` trace-only |
| camera, khosani_lab, pfgeom, pathfinding | draw nothing (Observed by their agents) |

## Design

Shared primitives, not one frame: round 1 has both orders (Rust first; C++ first in combat, khosani_lab and the
camera's shot path), and snapshots of very different shapes. What all seven share is small and now exists once.

**The rand accessor** (`src/decomp/include/modern/repro_rand.h`, defined in `modern/repro.cpp`, 64-bit only):
`repro_rand_get(repro_rand_state *)` / `repro_rand_set(const repro_rand_state *)`, where the state is three numbers
restored together: the generator's `holdrand`, the call count (the trace's `r <state> <calls>` field) and the frame's
`StateTraceRand` log length. Decision on the call count: it is restored with the state, so the side that ran first
leaves no trace; after a compared call the count is what the C++ alone would have made, and a check-build trace reads
like a plain build's in that field (Inferred from the code; not run in the game). The log length is only restored on
the game thread (the log counts only its calls). The 32-bit clang build keeps the CRT's rand and does not declare the
accessor; it builds unchanged (Observed below). A stand-in (`#define REPRO_RAND_STANDIN` before the include) gives a
difftest the same generator and the accessor without repro.cpp; the matrix difftest uses it.

**C++: `src/decomp/include/engine/rust/rust_glue.h`**, header-only (the difftests link one glue file with stand-ins,
never a shared .cpp; so every function is static or inline and all state lives in the including file). It sits in
`include/engine/rust/` next to the module headers rather than in `modern/`, so the difftests, which compile with
`-I src/decomp/include` only, find it too.
- `rg_module` + `RG_COUNTERS` / `RG_MODULE`: the name, function names, the Rust's counter array, the C++ / compared /
  differing counts, the compared flags, the depth guard. `rg_nested`, `RG_NESTED`, `RG_TRACE_ONLY`.
- `rg_report(module, rg_report_fmt, check, when, extra)` and `rg_tick`: the round-1 report, every variant selected by
  a descriptor (functions per line, combat's 4 columns, ghost_rider's tags, khosani_lab's wording and single NOT
  CALLED line, matrix's 936-byte NOT CALLED cap, a caller-formatted extra on the total line). The lines are byte for
  byte the old ones (Observed: the difftests that print them give identical output, below), so no parser changed.
- `rg_check`: `rg_note`, `rg_ck_i` / `rg_ck_f` / `rg_ck_p` / `rg_ck_floats` (the old formats), `rg_begin` / `rg_end`
  (depth guard, counts, the throttle "first 10 per function, then every 1000th": all three old spellings give the
  same numbers), `rg_log_diff` ("rust M: name differs (#d of c " + the module's own tail, so each module keeps its
  wording: "calls)" or "compared calls)", inputs, field names).
- `rg_snapshot`: ghost_rider's named range list (64 ranges, 32 KB, duplicates skipped), with the rand state as an
  option (`rg_snap_rand`) and a compare that notes the first differing word per range and the rand state and draws.
  `rg_rand` alone for a module whose snapshot is its own (matrix).
- `RG_CPP_REF(Ref, p)`: the cast to the data-less derived class of the window device.

**Rust: `src/rust/pathfinding/src/glue.rs`** (pure: no extern, no feature, so the pilot's `--no-default-features`
difftest and the stand-alone crate roots of the matrix and khosani_lab difftests have it too; both roots now include it
by path):
- `rs_counters!` (the aligned struct, the `#[no_mangle]` static, `count`; a compile-time assert of the alignment);
- `cvtt`, `floor_i32`, `ceil_i32` (pfgeom's, with its `naive_int` experiment), `sqrt_f64` (sqrtsd), `fabsf`; 4 tests.
  `w` / `Wide` stay per module (each module's negative control switches it).

**The window device for the next round:** the data-less derived class (ghost_rider's and matrix's idea): it needs no
change to the shared header, keeps the bodies unchanged and works for any subset of a class's members. Documented in
the README with a cast helper. Not forced on the others:
- camera keeps its class rename: it ports nearly the whole class, and the rename (one `#define` before the includes)
  is simpler there;
- combat keeps its hooks: moving 58 functions to windows means rewriting the window of every body in a 2,000-line unit
  that VC6 also compiles (a sweep risk) for no change in behaviour.

## What moved, what stayed

| Module | Moved onto the shared helpers | Stayed its own (why) |
|---|---|---|
| ghost_rider | everything: counters, report, tick, depth guard, snapshot (`rg_snapshot` is its range list), difference text and log, rand | - |
| matrix | counters, report, tick, depth guard (module record `thread_local`, so per thread as before), difference text and log, rand (`rg_rand`) | the copy-based snapshot (its functions write only `this` and out-parameters: copies are simpler than ranges), the sampling |
| camera | counters, report, tick, depth guard, log throttle and line | the struct snapshot with field names, the two orders, the free-look masking (camera-specific) |
| combat | counters, report, tick, depth guard, log throttle and line | the record snapshot with field names; the rand record / replay (exact for the compared functions, needs nothing from the harness; the accessor would have needed a stand-in there); the hooks |
| khosani_lab | counters, report, tick, depth guard, log throttle and line | the puzzle-state snapshot and the spline record / replay (C++ first, real spline pool) |
| pathfinding | counters, report, tick (Rust: `rs_counters!`, helpers from glue via pfgeom) | the scoped range snapshot with kinds, the door memo, the recorder (more than the shared one does; moving it buys nothing) |
| pfgeom | Rust helpers now live in glue.rs (pfgeom re-exports them) | the C++ glue entirely: the pilot's reporter has no Rust counters, no depth guard and a different line format ("differences/calls", no NOT CALLED), and logs only in the check build; matching it with the descriptor would have meant a second report for one module |

Ported function bodies: unchanged in every module (only helper definitions were replaced by `use` of the shared ones).

## Functions that became compared (rand)

| Function | Snapshot added | Reason it is safe (Observed in the code, 2026-12-13, unless marked) |
|---|---|---|
| `ghost_timer_set_random`, `ghost_timer2_set_random` | rand | SetTimeout writes only the 4-byte timer in `ghost`, from the frame's ticker |
| `ghost_choose_move_target` | rand, the pfgeom globals | writes `ghost`'s summon fields; `pf_point_is_navigable` writes `pf_cur_*`, `seg2d_*`, the grid results; `ghost_find_floor_below` (nested: C++) as already compared |
| `ghost_choose_attack` | rand, the owner's Character, the pfgeom globals | writes `ghost`, `owner->combat.state`; `boss_target_list_build` / `ai_score_target` write only their list and query; `count_attackers`, `count_engaged_attackers` read; `has_line_of_sight_to` goes to `lobj_raycast_draw_lists` (caller's ray and hit; Inferred below `lobj_raycast`, as in camera.md); `is_busy` / `attack_rating` are combat's compared getters (they compare themselves) |
| `ghost_attack_test` | rand, the combat records of the attacker, of each member of cur_character's AI group (at most 6) and of their opponents | `living_combat_test_defense` is combat's compared function: it writes those records and draws rand (combat.md) |
| `matrix::set_random` | rand (`rg_rand`) | writes only `this`; `random_direction` draws |
| `ghost_wander_start` | - (stays trace-only) | `path_find_new` writes the path-node pool and the AI's path, and the mount's `set_mode` changes its AI |

Nesting (Inferred from the code): a compared ghost function whose callee is another module's compared function
(combat's `test_defense`, `attack_rating`, `is_busy`; pfgeom's `pf_point_is_navigable`) runs that comparison on both
of its sides; each inner frame restores what it changed (records, rand) before the outer one reads the state, so the
saves nest as a stack. Expect the combat and pfgeom compared-call counts in a check soak to rise a little: they now
also count the ghost functions' Rust sides.

## Verification (2026-12-13)

Every out-of-game test was run before any change (at 1519775) and after, with the same seeds, and the outputs compared
line by line.

| Check | Result |
|---|---|
| `cargo test --release` | 41 passed (37 before, plus glue.rs's 4) (Observed) |
| `link-build --config experimental --compiler clang --arch x64`, the same with `--rust` and `--rust-check` | unresolved 0; multiply defined 0 each (Observed) |
| `link-build --config experimental --compiler clang` (32-bit) | unresolved 0; multiply defined 0 (Observed) after a one-line fix in repro.cpp: `strnlen`, which VC6's headers lack, stopped it (Observed on this branch, on a line that is the same at 1519775, so the build was broken there too since 1e510f2: Inferred, base not built); it is now a bounded loop |
| combat difftest, 50,000 cases seed 3 | 0 differences, glue 0; output identical to before (Observed) |
| combat negative control (`--features naive_f32`) | caught: 244 differences, glue 10. The count varies from run to run in the same code (247, 248, 247 at 1519775; 251, 252, 253, 244 after; Observed), so this harness is not deterministic (Inferred: heap addresses); the glue's 10 is stable |
| camera difftest, 20,000 cases seed 3; `--check-wrapper` | 0 in 818,026 compared calls; check wrapper 0 lines; both outputs identical to before (Observed, after the fix below) |
| camera negative control (a temporary edit: one distance sum in f32, reverted) | caught: 219 differences, the check wrapper 10 lines (Observed). The camera has no negative-control switch; round 1 used a temporary edit too |
| matrix difftest 50,000 cases; `--naive`; `--check-wrapper` 2,000; `--check-wrapper --naive` | 0; 383,948; 0; 5,673 (wrapper's own count); all four outputs identical to before (Observed). The check wrapper now also compares `set_random` (with the rand stand-in) |
| khosani_lab difftest 50,000; `--naive`; `--trace` 20,000 | 0; 14,075; 0; identical to before (Observed) |
| pfgeom `--check-wrapper` 20,000; `pathfinding-replay synth 20000 3` | identical to before, 0 differences (Observed) |
| strict sweep | 5,618 matched, 0 lost (Observed) |
| `node tools/check.mjs` | 0 errors, 0 warnings (Observed) |
| `node tools/docs-check.mjs` | 0 problems (Observed) |
| The rand restore, out of the game | the matrix check-wrapper test now also compares, after each `set_random` through the wrapper, the rand state and the number of draws with those of the C++ alone: equal in 2,000 of 2,000 (Observed); with the restore taken out of the glue (a temporary edit, reverted) all 2,000 rounds fail (Observed) |
| The README's minimal example | compiles: the C++ (`-fsyntax-only`, both builds) against a stub module header, the Rust as a crate with glue.rs (Observed); never linked or run |

**A finding on the way (Observed):** the camera check-wrapper test's output depends on the stack layout of the glue's
`cam_run`. With the `rg_check` (512 bytes) on `cam_run`'s stack, the Rust-side counters of three internal functions
changed (add_occluder 98,170 to 98,177, view_high 3,637 to 3,631, view_low 4,136 to 4,143; set_view_params 7,773 to
7,774), with every comparison still equal; with the same code and the old glue file the output is the old one, and with
`static rg_check` it is again byte for byte the old one. So some C++ the test runs (the camera unit, a shim, or one of
the test's stand-ins) reads uninitialised stack memory and feeds it into the camera state, which both sides then share
(Inferred). Not a C++ local of the three units the test compiles: building each of them in turn with
`-ftrivial-auto-var-init=pattern` and `=zero` left the output unchanged (Observed), so the read is more likely past the
end of a stack object or of its padding (Inferred). Open; the glue keeps the check record static (one outermost
comparison at a time), which keeps the old layout and the old output. "Identical to before" for this test holds only
with that. For the lead: worth finding before the camera is trusted further.

**Closed (round 2 side job, 2026-12-13, Observed; details in camera.md, "The check-wrapper's layout dependence"):** not
an uninitialised read and not the stack. The test's stand-in `Character::is_enemy` (camera/difftest.cpp) answered from
bit 14 of the character's address, and the 512 bytes the stack-or-static choice moves between `.bss` and the stack
shift the test's static `ch_store` (0x1400b9fe0 with the static record, 0x1400b4d60 without, by `llvm-nm`), which
flips that bit for every character. Both sides call the same stand-in, so every comparison stayed equal while
`enemy_near_leader` and so `view_high` / `view_low` changed. The inference above ("reads uninitialised stack memory")
was wrong. The stand-in now uses the character's index in `ch_store`; the output is the same for the static record,
the stack record, and with 0x2340 bytes of padding before `ch_store`. The camera's ported code and the glue were not
at fault; no behaviour changes.

Not run: the game (another agent has it). The five newly compared ghost_rider frames are compile-only: no test runs
them (no ghost_rider difftest yet). Unknown until the lead's runs below: their behaviour in the game;
`ghost_choose_attack` is the one to watch (the widest callee tree). To revert one to trace-only: put its
`TRACE_ONLY(F_..., cpp_...)` line back in modern/rust_ghost_rider.cpp and set its `fn_checked` entry to 0.

Log lines that changed (nothing in tools/ parses them; Observed by grep): the check-mode banners of matrix (no
"(set_random: C++ only)") and ghost_rider ("18 check-mode ... 21 trace-only" instead of 13 / 26). A `differs` line can
now end with " rand rs ... cpp ...;" (rand state and draws) or " snapshot full (...)" (a range that did not fit in
the snapshot: such a call is reported as a difference instead of being silently unsound).

## For the lead: runs at the merge

1. The five repeatable scenarios (`tools/repro/undead-rider.txt`, `camera-rider.txt`, `combat-golems.txt`,
   `walk-masad.txt`, `khosani-lab.txt`) with `tools/repro-run.mjs`, `--rust` build against the plain build, compared
   with `tools/trace-diff.mjs`. Expected: identical, as on 2026-12-13 (no ported body changed; the Rust counters
   moved into a macro with the same layout).
2. The same five with the `--rust-check` build against the plain build. Expected: identical, including the trace's
   rand state and call count (`r` field): the newly compared functions restore the rand state, its call count and the
   rand log after the Rust side. This is the first in-game test of the accessor. The undead-rider and camera-rider
   scenarios exercise the ghost functions. If the `r` field drifts while the game state does not, the accessor's
   restore is incomplete.
3. A 48-level check soak (`--rust-check`). Expected: 0 differences; the same three level failures as every build;
   `rust ghost_rider:` lines now show 18 compared / 21 trace-only functions, with calls on the Rust side for
   `ghost_timer_set_random`, `ghost_timer2_set_random`, `ghost_choose_attack`, `ghost_choose_move_target`,
   `ghost_attack_test` where the Undead Rider fights; `matrix::set_random` no longer in the Rust NOT CALLED line when
   it is called. The combat and pfgeom compared-call counts rise slightly (the ghost functions' Rust sides call their
   wrappers too).
4. Optionally with `[Debug] StateTraceRand=1` on one check-build scenario: the R lines should equal the plain build's.

The coverage agent's ghost_rider difftest, if it links `modern/rust_ghost_rider.cpp` in check mode, now needs the rand
accessor: `#define REPRO_RAND_STANDIN` and `#include "modern/repro_rand.h"` in one of its files (as the matrix difftest
does), and the pfgeom globals (`seg2d_*`, `pf_cur_*`, `pf_grid_cell_*`) defined.

## Times

Start 20:40, end 21:23 (2026-12-13), about 45 minutes: survey and baseline difftests about 12 minutes, the helpers
and the refit about 15, the camera stack-layout chase about 12, builds, sweep, checks, notes and the review fixes the
rest. Full x64
builds took 2 to 2.5 minutes each (another agent shared the machine).
