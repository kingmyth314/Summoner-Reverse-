# evil_joseph: round 4 notes (2026-12-15)

Module `evil_joseph` (define `RUST_EVIL_JOSEPH`): two units, one Rust module.

| Unit | Sum.exe | Contents | Functions ported |
|---|---|---|---|
| `src/decomp/game/unnamed_evil_joseph_0x4c3470.cpp` | 0x4c3470-0x4c4167 | the Evil Joseph boss (species 0xc9) and his four helpers; `boss_target_list_find` (also called by the Phoenix Rider, Machival, Pyrul and the Murod: grep of src/decomp/game) and `boss_resurrect_full` (also the Ghost Rider's) | 20 |
| `src/decomp/game/unnamed_cutscene_camera_0x493e50.cpp` | 0x493e50-0x494696 | `camera_sequence::get_state`, the cutscene camera shot (`read_track`, `sample`), the blend sequence (`time_left`, `advance`), `cutscene_camera_tracks_clear` | 6 |

Files: `src/rust/pathfinding/src/evil_joseph.rs` (the Rust), `src/decomp/modern/rust_evil_joseph.cpp` (the glue),
`src/decomp/include/engine/rust/evil_joseph_rust.h` (layout asserts, the window classes, declarations), the rename
windows in the two units, the difftest (`tools/rust-evil_joseph-difftest.mjs`,
`src/rust/pathfinding/src/evil_joseph/difftest.cpp`, `difftest_root.rs`), one scenario
(`tools/repro/evil_joseph-fight.txt`, queued for the game agent at 06:44).

**The scenario (Observed by the game agent, 2026-12-15 06:52, scen-queue/evil_joseph-fight.result):** ran, 19,200
frames, two plain runs identical frame for frame, the coverage build identical to plain; on the coverage build all 20
functions of the Evil Joseph unit were called above the load-and-exit baselines (reach.md had 7, by the load only), and
6 of 11 of the camera unit (the result file gives only the count; which six is Inferred: the four ported ones the blend leaves, plus the not ported get_pos / get_orient, as in reach.md). The game
agent copied it to tools/repro/ on its branch as well.

Names (rule 5b): every Rust export is `rs_evil_joseph_<name>` (the camera's `rs_evil_joseph_cam_<name>`, the two shared
functions `rs_evil_joseph_boss_target_list_find` / `rs_evil_joseph_boss_resurrect_full`), every shim
`rs_evil_joseph_cb_<name>`, the counters `rs_evil_joseph_counters`.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read; fast-forward to f1be97c; Sum.exe and hybrid-addrs.txt copied) | 06:34 |
| End of the pre-port check (and the scenario queued) | 06:44 |
| First build of the Rust (cargo, the game library) | 06:51 |
| Difftest 0 differences (200,000 cases) | 06:59 |
| `--mutate all`: 35 of 37, then the two width cases added: 37 of 37 | 07:01-07:04 |
| `--rust`, `--rust-check`, plain x64, `--config fixed` linked; both sweeps 0 lost | 07:03-07:19 |
| After the advisor's review: counters of find_teleports / init_move_tables, the idle and pick snapshots fixed; difftest, mutants and both Rust builds again | 07:20-07:23 |
| End (notes, commit) | 07:25 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

**Step 1, the open functions (Observed).** Every compiled function of both units is in `src/decomp/vc6-matches.txt` as
`match`: 19 Evil Joseph entries (0x4c34e0-0x4c40d0) and 12 camera entries (0x493f20-0x494680). No `unsure` tag. The
`likely` tags are only on functions with no source text of their own or that are not ported:
- `init_evil_joseph_timers` 0x4c3480 (the GameTimer constructors), the camera unit's `init_empty_493ef0` / `init_empty_493f10`
  (empty initialisers of the vector3 / cquat pools): compiler-generated, not ported;
- `evil_joseph_check_stage_b`: folded into `empty_function` 0x4f13e0 in the binary (`ret`), empty in the C++ as well.

**Step 2, read against the disassembly.** With every function a byte match, the sweep already proves the VC6 code. What
the port depends on is the 64-bit build's code, read in the clang x64 objects of the two units (compiled with the
build's flags, `llvm-objdump`; Observed 2026-12-15):
- `evil_joseph_set_attack_timer` (and its inline copy in `ai_select_action`): `(double)frand() * (double)(max - min)`
  (cvtsi2sd of the int difference, no f32 rounding), truncated.
- `evil_joseph_filter_target`: `fov_range * 0.9f > dist` as `mulsd` by the widened 0.9f (0x3feccccc_c0000000) and
  `ucomisd` against the widened dist.
- `evil_joseph_ai_select_action`: `hp / (float)max` is a `divss`; the four band tests are float compares.
- `evil_joseph_pick_helper_summon`: the midpoint `(boss + t) * 0.5f` is `addps` / `mulps` (one f32 operation per
  component); `dx`, `dz` and `dd = dx * dx` are f32 (`subss`, `mulss`); `dd + dz * dz` is f64 (`cvtss2sd`, `mulsd`,
  `addsd`), then `sqrtsd`, and clang compares the unrounded root against 4 - 2^-23 (0x400fffff_f0000000), which is
  `(float)sqrt(..) < 4.0f` exactly (ties to even round 4 - 2^-23 up to 4). The scattered point `dir * r + boss` is f32
  per component. The helper index test is on the old index (`old < 3`), as clang assumes no overflow.
- `evil_joseph_check_stage`: `get_time_left() > 0.0001f` is a float compare.
- `evil_joseph_boss_load`: `evil_joseph_loaded == true` compiles as `cmpb $0` (any non-zero byte returns), while
  `ai_idle`'s `evil_joseph_combat_enabled == true` compiles as `cmpb $1`. The Rust copies each.
- `evil_joseph_destroy_effects`: clang reads `fx->fx_next` before the body and tests the sentinel first; the source's
  read of `next->fx_next` comes at the same point relative to each `fx_destroy`, so the order of reads is the same.
- `cutscene_camera_sequence::read_track` (64-bit offsets: shot +0x18 the anim_track; key pointers PTR32):
  - the pool addresses are formed in 32-bit arithmetic (`leal` of count * size, `addl` to the pool's low 32 bits) and
    stored as 4-byte fields; the key loops reload the pointer (zero-extended) and the count (`movzwl`) each time;
  - `(int)(d * 4800.0f)`: `cvtss2sd`, `mulsd` 4800, `cvttsd2si`; `fov = f * 1.6949153f` a `mulss`;
  - `(short)(q * 16383.0f)`, `(signed char)(f * 127.0f)`, `(signed char)(f * 2.54f)`: `mulsd` (2.54f widened:
    0x400451eb_80000000), `cvttsd2si` to 32 bits, then the low 16 / 8 bits (an out-of-range or NaN value gives
    0x80000000, so 0);
  - `shot_start >= 0.0f` and `d >= 0.4f` are float compares (a NaN start skips the shift).
- `cutscene_camera_sequence::sample` (FIXED_BUILD form, G3): `cvtsi2ss` of the zero-extended u32 difference, then
  `cvtss2sd`, `mulsd` by the widened 0.001f, `addsd` the widened offset, one `cvtsd2ss`; the two clamps are
  `cmpless` selects (a NaN keeps t); `(int)(t * 4800.0f)` in f64. The clock is `exp_repro_time_ms` and the cutscene's
  `start_time` / `time_offset`.
- `camera_blend_sequence::time_left`: `(blend_out + blend_in) + hold - elapsed` in f64, rounded at the return.
- `camera_blend_sequence::advance`: `elapsed += dt` (`addss`); the total `hold + blend_in + blend_out` in f64,
  rounded; `elapsed / blend_in` a `divss`; `up = hold + blend_in` an `addss`; the ramp-down `1 - (elapsed - up) /
  blend_out` in f64; `u = 1 - w` an `subss`; the unwraps `a - b > 3.1415927f` in f64 against the widened constant,
  the corrections `addss -6.2831855f`; the three angle mixes `a * u + b * w` in f64 (`mulpd` / `addpd`), rounded at
  set_from_angles' arguments; the position `target_pos * w + eye_pos * u` per component in f32 (`mulps` / `addps`).

**C++ fixes:** none needed (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do (Observed in the code, Inferred for the
effect):**
- `evil_joseph_ai_select_action`: `boss_target list[5]` against `boss_target_list_build`, which writes one entry per
  candidate (up to six, as the phoenix and small_bosses notes found). The Rust's list has eight entries; the event
  `EV_LIST6` counts a sixth.
- `read_track`: the four key pools (250 position keys, 250 rotation keys, 500 + 500 control entries) are never checked
  against their sizes. The Rust forms the same 32-bit addresses (writing past the pools exactly where the C++ would)
  and counts `EV_POS_POOL` / `EV_ROT_POOL`. A cutscene's shots share the pools (cleared by `cutscene_camera_tracks_clear`
  per cutscene), so this needs a cutscene with more than 250 keys of one kind (Inferred: not checked against the game's
  .csc files).
- `evil_joseph_ai_frame`: `teleports[teleport_index]` is not bounded; result 1 comes only right after
  `ai_select_action` set the index to 1..4. The Rust uses the same address.
- `evil_joseph_pick_helper_summon`: `helpers[helper_index]` and `helpers[rand() % 4]` are not bounded; the game's index
  runs from -1 upwards (boss_load sets -1) and rand is non-negative. The Rust uses the same addresses (raw offsets).
  `vector3 dir` is uninitialised before `random_direction`, which writes all three components (Inferred from its
  comment in vector.h); the Rust starts from zero.
- Reads through NULL alike in both languages: `evil_joseph_get_attack_move_id` with no current move (the binary's
  comment: not NULL-checked), `boss_target_list_find` on a candidate without a character.
- No loop that cannot end: the effect list is circular through its sentinel, the rest are bounded.

**Step 4 (dual calls against the original in the game): struck.** Every compiled function of both units byte-matches
Sum.exe (the sweep), so a dual call would compare two copies of the same machine code; the `likely` ones are not ported
or folded into `ret`. The 64-bit build's float forms listed above are what the Rust copies, and the difftest's width
mutants check that the Rust keeps them. Nothing is open in the sense of step 4.

**Step 5:** this section.

## The function ledger (26 functions ported; left in C++ listed below)

| # | Function | Ported | Check mode | Coverage |
|---|---|---|---|---|
| 0 | `cmd_darkjo_combat` 0x4c34e0 | yes | trace-only (the console's print) | (a) evil_joseph-fight; (b) |
| 1 | `evil_joseph_spawn_helpers` 0x4c3500 | yes | trace-only (living_entity_create) | (a) lateboss-evil_urath, ai-machival-cast-point; (b) |
| 2 | `ai_state::evil_joseph_boss_load` 0x4c35e0 | yes | trace-only (boss_ai_parse_table reads a file; the spawns) | (a) the same; (b) |
| 3 | `evil_joseph_find_teleports` 0x4c3720 | yes | compared | (a) the same, evil_joseph-fight; (b) |
| 4 | `evil_joseph_init_move_tables` 0x4c3790 | yes | compared | (a) the same; (b) |
| 5 | `evil_joseph_unload` 0x4c37f0 | yes | compared | (a) the same; (b) |
| 6 | `ai_state::evil_joseph_ai_idle` 0x4c3800 | yes | compared while the combat flag is clear; with it set the C++ alone (it may enter combat) | (a) evil_joseph-fight; (b) |
| 7 | `ai_state::evil_joseph_ai_frame` 0x4c3860 | yes | trace-only (AI modes, paths, combat moves) | (a) evil_joseph-fight; (b) |
| 8 | `evil_joseph_cast_special` 0x4c3980 | yes | compared, except the call that casts (C++ alone) | (a) evil_joseph-fight; (b) |
| 9 | `ai_state::evil_joseph_ai_select_action` 0x4c39b0 | yes | trace-only (boss_target_list_build through other modules) | (a) evil_joseph-fight; (b) |
| 10 | `boss_target_list_find` 0x4c3c70 | yes | compared | (a) phoenix-*, combat-phoenix, lateboss-pyrul (647 calls); (b) |
| 11 | `evil_joseph_set_attack_timer` 0x4c3ca0 | yes | compared (rand state) | (a) evil_joseph-fight; (b) |
| 12 | `evil_joseph_pick_helper_summon` 0x4c3cd0 | yes | compared (rand state, pf_cur_size / pf_cur_graph) | (a) evil_joseph-fight; (b) |
| 13 | `ai_state::evil_joseph_check_stage` 0x4c3f20 | yes | trace-only (revives helpers) | (a) evil_joseph-fight; (b) |
| 14 | `ai_state::evil_joseph_check_stage_b` (folded) | yes | compared | (a) evil_joseph-fight; (b) |
| 15 | `boss_resurrect_full` 0x4c3fb0 | yes | trace-only (resurrect, the animation instance) | (a) ai_combat-summons (the Ghost Rider's call); (b) |
| 16 | `evil_joseph_fire_attack` 0x4c4020 | yes | compared, except the call that casts (C++ alone) | (a) evil_joseph-fight; (b) |
| 17 | `evil_joseph_filter_target` 0x4c4080 | yes | compared (`*t`) | (a) evil_joseph-fight; (b) |
| 18 | `evil_joseph_get_attack_move_id` 0x4c40b0 | yes | compared | (a) evil_joseph-fight; (b) |
| 19 | `evil_joseph_destroy_effects` 0x4c40d0 | yes | trace-only (fx_destroy) | (a) evil_joseph-fight (the kill at 16,800); (b) |
| 20 | `camera_sequence::get_state` 0x493f70 | yes | compared | (a) 35 scenarios (152,449 calls); (b) |
| 21 | `cutscene_camera_sequence::read_track` 0x493fd0 | yes | trace-only (the File's position) | (a) 33 scenarios; (b) |
| 22 | `cutscene_camera_sequence::sample` 0x494310 | yes | compared when the clock did not move (below) | (a) 35 scenarios (76,373 calls); (b) |
| 23 | `camera_blend_sequence::time_left` 0x4943f0 | yes | compared | (b) only; in the game (c): never reached (no constructor or creation of a blend in Sum.exe, camera_sequence.h; reach.md 0 calls) |
| 24 | `camera_blend_sequence::advance` 0x494400 | yes | compared (the blend object) | (b) only; (c) in the game, as 23 |
| 25 | `cutscene_camera_tracks_clear` 0x494680 | yes | compared | (a) 22 scenarios; (b) |

Counts: 26 ported; 18 compared in `--rust-check` (three of them with a C++-alone branch), 8 trace-only.

Left in C++ (not ported), with the reason: `camera_sequence::camera_sequence(int)`, `~camera_sequence`,
`cutscene_camera_sequence::cutscene_camera_sequence`, `~cutscene_camera_sequence` (constructors / destructors, vtables);
`cutscene_camera_sequence::get_pos` / `get_orient` (virtual); `init_evil_joseph_timers`, the four key-pool initialisers
and the static-initialiser thunks (compiler-generated); the `ccmd_darkjo_combat` console_command object (a
constructor; it points at the public `cmd_darkjo_combat`, which the glue defines). No function with destructor locals,
EH frames or variadic arguments among the ported ones.

**Nested calls and other modules.** Round 1's camera module calls `get_state`, `sample`, `time_left` and `advance`
through the public names, also on its Rust side and inside its own comparisons (its snapshot holds the sequence
object). This module's depth guard is its own, so a `sample` called inside a camera comparison is compared here with a
snapshot of the shot (the only thing `sample` writes). boss_ai (round 3) dispatches to this unit's C names
(`evil_joseph_filter_target` runs inside `boss_target_list_build`, `cast_special`, `fire_attack`, `check_stage`,
`get_attack_move_id`, `unload`); the phoenix (round 2) and pyrul_machival (round 4) call `boss_target_list_find`, and
the Ghost Rider (round 1) calls `boss_resurrect_full`: all by their C names. `pick_helper_summon` calls vecquat's
`random_direction` and pfgeom's `pf_point_is_navigable` by their C names; both run nested under their own guards.

## Check mode (`--rust-check`)

Details in the header comment of `src/decomp/modern/rust_evil_joseph.cpp`. In short:
- Outermost calls only (depth guard). Snapshot: `evil_joseph` (0x358 bytes), the nine move pointers, the four loose
  words, `evil_joseph_loaded`, the four key-pool counts; per function the owner character (`ai_idle`), `*t`
  (`filter_target`), the rand state (`set_attack_timer`, `pick_helper_summon`), `pf_cur_size` / `pf_cur_graph`
  (`pick_helper_summon`), the shot (`sample`), the blend (`advance`).
- `pick_helper_summon` calls `pf_point_is_navigable`, whose `pf_select_graph` writes `pf_cur_size`, `pf_cur_layer` and
  `pf_cur_graph` (Observed in unnamed_pfgeom_0x4a4ee0.cpp; the first draft of the snapshot missed `pf_cur_layer`, found
  in review before any run). All three are in its snapshot.
- `ai_idle`'s test for the C++-alone branch does not call `Character::get_current_move`: that is not a pure read
  (`move_playing` sets `cur_anim = -1` when the move has ended, living_entity.cpp), so an extra call would change the
  game. The first draft called it; fixed before any run. With the combat flag set the whole call runs the C++ alone.
- **Check mode has only been compiled and linked, never run** (no game runs in the porting round; the difftest calls
  the bodies directly, not the check wrappers). The lead's `--rust-check` run is its first execution.
- **The clock in `sample`:** it reads the cutscene clock (timeGetTime, or the virtual clock of `[Debug]
  FixedFrameTime`). The glue reads the clock before the Rust and after the C++; when the two readings differ (a
  millisecond boundary passed), the call is not compared (no difference can be claimed) and is counted in the total
  line as "sample: clock moved". With FixedFrameTime the clock does not move inside a frame (Inferred from
  repro.cpp: `exp_repro_time_ms` returns the virtual clock), so every call is compared there.
- **Counters** every 5 s and at exit (`rust evil_joseph:` lines, `(c)` / `(t)` tags, NOT CALLED lines per side), with
  the three event counters and the clock-moved count on the total line.

## Traps

- **PTR32 key pointers.** The 64-bit anim_track's key pointers are 4-byte fields (`__ptr32 __uptr`), stored from the
  low 32 bits of the pool address and read back zero-extended. The Rust stores and reads u32 the same way. A test exe
  at mingw's default image base (above 4 GB) would fault on the C++ side: the difftest links at 0x400000 and clears
  the large-address-aware and high-entropy flags, as link-build.mjs does for the game.
- **Float-to-small-int stores.** `(short)` and `(signed char)` of a float product are cvttsd2si then truncation (an
  out-of-range or NaN value gives the low bits of 0x80000000). The Rust uses `cvtt(..) as i16 / as i8`, never `as`
  from the float.
- **The `== true` tests differ by site** (`cmpb $0` for `evil_joseph_loaded`, `cmpb $1` for `combat_enabled`).
- **The harness's own mutable state.** The first difftest run differed in `spawn_helpers` / `boss_load` (812 of 819
  calls): the mock's handle counter was not reset between the two sides. Fixed in the test (not the port).
- **Width cases that random worlds never hit.** The sqrt width of `pick_helper_summon` and the `d * 4800` width of
  `read_track` were not caught at first (35 of 37 mutants). The difftest now builds one case in three at the boundary:
  for `pick_helper_summon` dx = 4 - 2^-22 and dz^2 = 1.25 * 2^-20 (the f64 root rounds to 4, the f32-rounded sum's to
  4 - 2^-22); for `read_track` a shot start whose `d * 4800` lies just below an integer. Both are caught since.
- The shipped (non-FIXED_BUILD) form of `sample` is in the Rust (`maths::shot_time_shipped`, chosen by the shim
  `rs_evil_joseph_cb_g3_fixed`) but Inferred from the source only: the 64-bit player build always has FIXED_BUILD.

## Check results (Observed, 2026-12-15, in this worktree)

| Check | Result |
|---|---|
| `cargo test --release evil_joseph` (src/rust/pathfinding) | 6 passed (the timer product, the filter compare, the summon distance, the key bytes, the shot clock, the blend arithmetic; the width tests assert that the f32 form differs somewhere) |
| `node tools/rust-evil_joseph-difftest.mjs --cases 200000` | 0 differences (all 26 functions, about 7,700 cases each) |
| `node tools/rust-evil_joseph-difftest.mjs --mutate all` | 37 of 37 caught (26 one per function, 4 more for the larger functions, 7 width mutants) |
| `link-build --config experimental --compiler clang --arch x64 --rust` | unresolved 0; multiply defined 0 (`.addr` written beside the exe); again after the review fixes |
| the same with `--rust-check` | unresolved 0; multiply defined 0; again after the review fixes |
| the same plain (no Rust) | unresolved 0; multiply defined 0 |
| `--config fixed` (VC6) | unresolved 0; multiply defined 0 |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --only unnamed_evil_joseph_0x4c3470 --check src/decomp/vc6-matches.txt` | 19 match, 0 differ; 19 matched before, 19 now, 0 lost |
| the same for `unnamed_cutscene_camera_0x493e50` | 12 match, 0 differ; 12 before, 12 now, 0 lost |
| `cargo test --release` (the whole crate) | 103 passed |

## Code lines

- C++ of the two units: 436 + 183 non-blank, non-comment lines before the windows (the globals included); the 26
  ported bodies are most of it.
- Rust: 1,108 code lines (`evil_joseph.rs`, with the layout mirrors, the 57 shim declarations and the tests).
- Glue 392 (`rust_evil_joseph.cpp`) and header 136; difftest 806 + 152 (driver).

## Shared changes wanted (not made: not this module's files)

- `docs/tools.md`: an entry for `tools/rust-evil_joseph-difftest.mjs`.
- `src/rust/notes/coverage.md`: the classes above.
- `tools/repro/evil_joseph-fight.txt` is also committed by the game agent on its branch (worktree-agent-af620eb41cc058bf0),
  the same bytes as here (its header still says "not run"; left unchanged so the two adds merge cleanly).

## What the lead must run in the game

1. With the branches merged: the three x64 builds (plain, `--rust`, `--rust-check`).
2. Existing scenarios, plain against `--rust`: `lateboss-evil_urath` (the load, the helpers, the teleports),
   `ai_combat-summons` (`boss_resurrect_full`), `combat-phoenix` / `phoenix-*` / `lateboss-pyrul`
   (`boss_target_list_find`), and any cutscene scenario (`khosani-lab`, `combat-serpent`, `small_bosses-murod`: the
   camera shot's read, sample, state).
3. `evil_joseph-fight` (new, save 22; repeatable on plain, Observed by the game agent): plain against `--rust` and
   `--rust-check`. It is the only in-game test of the Evil Joseph AI (13 functions that nothing else reaches).
4. `--rust-check` with `[Debug] ExperimentalLog=1`: no `rust evil_joseph: ... differs` line; the last
   `rust evil_joseph: 5 s:` block, the NOT CALLED lines, the three event counters (expected 0) and "sample: clock
   moved" (expected 0 with FixedFrameTime).
