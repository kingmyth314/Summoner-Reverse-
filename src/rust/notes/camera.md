# Round 1: camera (game/unnamed_camera_0x4778b0.cpp), 2026-12-13

**Summary:** the game camera is in Rust (`src/rust/pathfinding/src/camera.rs`) behind `--rust` / `--rust-check`: 41 of
the unit's 55 functions, everything with arithmetic or state, `camera::frame` included. The rest stays in C++: the
console commands and their initialisers, the constructor and destructor, the two empty static destructors, and
`camera::free_sequence` (it deletes a C++ object). The pre-port check found nothing to fix: all 47 written functions
byte-match, and the 2 `unsure` ones are compiler-generated empty destructors. Outside the game: **0 differences in
20.4 million compared calls** (difftest, 5 seeds), against 45,349 in 818,029 for a deliberately naive f32 port; the
check mode itself, run outside the game on the public names, gave **0 differences in 930,578 compared calls**
(3 seeds). Not run in the game (the lead does that). Times: 11:59 to 12:44, about 44 minutes for 691 lines of
ported C++ code (Observed from the clock).

## Pre-port check (rust-port.md "Before porting a module", steps 1-3 and 5)

**Step 1, the open functions (Observed, 2026-12-13).** The lead's count is 55 functions. 47 are written functions,
and all 47 are in `src/decomp/vc6-matches.txt` as `match`. The other 8 are compiler-generated and not swept: the six
static-initialiser thunks and initialisers of the three console commands (0x4778b0 / 0x4778c0, 0x477960 / 0x477970,
0x477a50 / 0x477a60), and the two static destructors of `camera::frame`'s statics (0x478d00, 0x478d10). The 2 functions
tagged `unsure` are those two destructors. No function is tagged `likely`.

**Step 2, read against the disassembly (Observed).** `node tools/asm.mjs fn 0x478d00` and `fn 0x478d10`: each is a bare
`ret`, as the C++ says (`cam_vec`'s empty destructor). The `unsure` tag is about which static each one belongs to (the
guard bits), not about behaviour; there is no behaviour to differ. The other 47 match byte for byte, so their
behaviour is the original's by construction. **No C++ fix; no D number needed.**

**Step 3, undefined behaviour (Observed in the code; what the Rust builds do):**
- `camera::frame` reads `target->pos` without a NULL test (the original's). A NULL target faults in both languages.
  clang even drops the `target &&` of the first test because of the later dereference; the Rust keeps the test, and
  faults on the same read a few lines later. Same outcome.
- `find_occluders` leaves `lobj_ray` +0x28, +0x2c and the local ray unset. `lobj_raycast` reads +0x2c only with flag 2
  (the camera passes 0) and writes the local ray before reading it, so nothing reads them. The Rust zeroes them. The
  `lobj_hit` is always written by `lobj_raycast_draw_lists` (`num_hits = 0` first).
- Loops that may not end: the auto-turn loops (`while (yaw - a >= pi) a += 2 pi`) and `sync_yaw_to_target`'s never end
  on an infinite yaw or heading, or on a yaw so large that adding 2 pi no longer changes `a`. The game keeps the yaw in
  (-2 pi, 2 pi) every frame, so only a corrupt state (a bad `set_state`) reaches it. The Rust copies the loops exactly:
  same hang (the difftest's own random saved states hit it once, see Traps).
- `update_orientation` indexes `dir_history` / `dt_history` with `history_index` unchecked (always 0..3 in practice).
  The Rust indexes the same way through raw pointers, no bounds check.
- `CAMF_SEQUENCE` set with a NULL `sequence` faults in `frame` (`sequence->get_state()`), original and port alike.

**Step 4 (dual calls in the game against the original) was not done this round** (brief).

## Ledger (55 functions)

| Function | Status |
|---|---|
| 0x477af0 apply_input_deltas, 0x477ca0 auto_rotate_update, 0x477ea0 compute_eye_pos, 0x477f10 get_target_offset, 0x477f60 update_orientation, 0x478130 update_eye_position, 0x478450 camera_approach_value, 0x4784e0 add_occluder, 0x478520 find_occluders, 0x478700 smooth_height, 0x4787b0 auto_view_update, 0x478890 get_state, 0x4788e0 set_state, 0x478930 view_high, 0x478960 view_low, 0x478990 frame, 0x478d20 camera_level_reset, 0x478d40 camera_leave_level, 0x478e00 update_target_pos, 0x478e70 snap_to_target, 0x478f60 reset_default, 0x478fd0 set_height, 0x478ff0 set_target, 0x4790d0 copy_follow_view, 0x479170 set_input, 0x4792c0 start_sequence, 0x479430 cut_to_view_stub, 0x479480 update_sequence, 0x4796a0 enemy_near_leader, 0x479740 set_follow_flags, 0x479790 resume_follow, 0x4797b0 push_state, 0x4797d0 pop_state, 0x4797f0 end_sequence, 0x479830 set_view_params, 0x479870 set_default_view_params, 0x4798b0 sync_yaw_to_target, 0x479930 set_mode, 0x479a60 cycle_mode, 0x479ad0 set_sequence_transform | **ported + check mode** (40). start_sequence is trace-only in the one case where a blend runs when it is called (it would delete the blend before sampling the new shot) |
| 0x4791a0 free_look_update | **ported, trace-only** (1): it reads the Ctrl keys, the mouse and the movement keys, and `key_down_time` consumes the held time. Inside `frame` it runs on the Rust side with the keys up, and the view is left out of that comparison |
| 0x4778b0, 0x4778c0, 0x477960, 0x477970, 0x477a50, 0x477a60 | **left in C++** (6): static initialisers (the `console_command` constructors), run once |
| 0x4778e0 cmd_zoom_limit, 0x477990 cmd_geom_avoid, 0x477a80 cmd_mlook_sensitivity | **left in C++** (3): console commands; two call the variadic `sprintf`, all print to the console, none has arithmetic worth comparing |
| 0x478d70 camera::camera, 0x478df0 camera::~camera | **left in C++** (2): constructor and destructor |
| 0x478d00, 0x478d10 | **left in C++** (2): compiler-generated empty static destructors |
| 0x479440 free_sequence | **left in C++** (1): it deletes the blend sequence (the scalar deleting destructor); porting it would move ownership of a C++ object |

Counts: 40 ported + check mode, 1 ported trace-only, 14 left in C++.

## How it is built

- **The rename device.** The camera is a class with members, so the pilot's `#define name cpp_name` window would need
  the header changed. Instead, under `RUST_CAMERA`, the unit defines `camera` as `cpp_camera` *before its includes*: the
  whole class is called `cpp_camera` in that file (same layout, other mangled names), and the three ported free
  functions get a `cpp_` prefix the same way. At the end of the unit, under the same define, 46 one-line `extern "C"`
  entry points (`cpp_camera_<name>`) let the glue call each body. `modern/rust_camera.cpp` defines the real `camera::`
  members (constructor and destructor included, forwarding to the C++ bodies). `game_camera` itself is
  untouched: variables are not mangled, so `extern cpp_camera game_camera` is the same symbol (Observed: the builds
  link with 0 unresolved). Without the define the preprocessed unit is unchanged: the `#ifdef` blocks sit above the
  first `// 0xADDR` comment and after the last function (strict sweep below).
- **`camera::frame`'s statics.** `last_pos` / `last_target_pos` are function-local statics; in the clang object they are
  local symbols (`b` in `llvm-nm`, Observed), so the Rust cannot share them. The Rust uses two C++ globals of the glue
  instead (`rs_camera_last_pos` / `rs_camera_last_target_pos`, zero at start like the C++ statics' first value). In
  check mode each side keeps its own pair; they stay equal while the sides agree, and a drift would show in the
  occluder list. Not directly comparable (Inferred: low risk, two compares and two copies).
- **Calls out** go through `rs_cb_camera_*` shims in the glue, by their C names: the matrix members
  (`set_from_forward`, `set_from_forward_up`, `orthogonalize`, `extract_angles`, the copy, angle constructor and
  product), so they reach whichever side the round's matrix module links; `vector3::is_zero` / `unrotate`,
  `distance`, `distance_squared`; the timers; the fog presets; `lobj_raycast_draw_lists`; the object and character
  fields (no `obj` / `Character` mirror in Rust); the sequences; the input. `vector3::zero` is written inline (three
  stores). `sinf`, `cosf` and `atan` are the CRT's, called directly.
- **No `&mut camera` in Rust:** every access is through the raw pointer, because C++ called from the Rust (the blend's
  `advance`) reads the camera through its own pointer.

## Traps found (Observed, 2026-12-13, in the unit's x64 assembly)

- **`(float)sin(yaw)` is `sinf(yaw)`** (and cos): clang narrows the call, the argument is the float and the result is
  rounded by `sinf` itself. A port calling the double `sin` and rounding would differ in the last bit now and then.
  `atan(x / z)` stays the double `atan` of the double quotient, not rounded first.
- **Comparisons on unrounded doubles.** After `yaw += ...`, `r = ...` and `len()`, clang compares the double value with
  a constant one double ulp inside the float constant's rounding boundary (`.rdata`: 0x401921fb6fffffff for 2 pi,
  0x3ff4ccccd0000000 for 1.3, 0x3f50624dd0000001 for 0.001). That is exactly the comparison of the stored float, so
  the Rust compares floats. The auto-turn loops have no store in between, so they compare the double difference
  (`yaw - a >= pi`), and so does the Rust.
- **The mouse deltas go straight from int to double** (`cvtsi2sd`), and `0.01f` is the float constant widened.
- `1.0f / n` (n an int) and `1.0f / (k * k)` are double quotients rounded to the float parameter of `operator*=` /
  `operator*`.
- **`lobj_raycast_draw_lists` writes a stage byte 0 / 1 / 2 through its `bool *blocked`.** The Rust's local is a `u8`
  (a Rust `bool` holding 2 is undefined behaviour); found in review before any test could show it (the first stand-in
  wrote only 1). The stand-in now writes 1 and 2.
- **The difftest harness, not the port:** a stateful stand-in for the ray test (a hit counter shared by both sides)
  made the check-mode test report 6,402 differences in 123,816 calls, all in the occluder list; the real
  `lobj_raycast_draw_lists` is stateless, and with a stateless stand-in the count is 0. Random saved states with random
  float bits put an infinite yaw on the state stack and hung both sides in the auto-turn loop (the original's loop);
  the harness now draws plausible saved states.

## Check mode (`--rust-check`)

Details in the header comment of `src/decomp/modern/rust_camera.cpp`. In short:
- Only the outermost call compares (depth guard). Snapshot: the camera object, `camera_occluders` and its two
  counters, `fog_near_distance` / `fog_far_distance` (the view presets write them), `game_flags` (end_sequence clears
  0x800), the running sequence object and the shot passed to `start_sequence`.
- **Two orders.** Rust first by default. **C++ first when a cutscene shot is sampled** (`start_sequence`, or any call
  while a shot runs): `cutscene_camera_sequence::sample` reads `timeGetTime`, so a second sampling could land on
  another millisecond. The C++ runs, its sampled shot is copied into the restored state, and the Rust then runs with
  its `sample()` calls skipped.
- **Deferred delete:** on the Rust side `free_sequence` only clears the camera's pointer; the C++ side deletes. A
  sequence the C++ deleted is not compared.
- **Free-look masking:** on the Rust side the Ctrl and movement keys read as up; that call's view_pos / view_orient
  are left out of the comparison and counted ("free-look masked").
- **CRT rand:** no rand call is reachable from the camera (Observed by grep for `rand`, `frand` and `SetRandomTimeout`
  in the callees' units, 2026-12-13: the ray test units (`unnamed_lobj_raycast_0x4ae890.cpp`, `unnamed_shadows_0x4a37d0.cpp`),
  the shot and blend (`unnamed_cutscene_camera_0x493e50.cpp`), `anim_track` (`unnamed_anim_track_0x550660.cpp`),
  `tcb_ease`, `matrix.cpp` (only `set_random`, not called), the vector unit (only the random-direction members, not
  called), `timestamp.cpp` (only `SetRandomTimeout`, not called), `is_enemy`. It is not saved. If it were needed: repro.cpp keeps the 64-bit build's rand state static and
  thread-local, so a shared accessor would have to be added there (not mine to edit).
- **Counters** every 5 s and at exit (`rust camera:` lines): totals, per function "Rust calls / C++ calls /
  differences", and `NOT CALLED` lines per side. Rust calls include nested calls (the Rust's internal calls count);
  C++ calls count only entries through the public names, so the internal functions (apply_input_deltas,
  update_eye_position ...) always show 0 C++ calls and appear in the C++ side's `NOT CALLED` line. That is expected:
  they are compared as part of `frame`.

## Results (Observed, 2026-12-13)

| Check | Result |
|---|---|
| `cargo test --release` | 24 passed (7 new camera tests) |
| `node tools/rust-camera-difftest.mjs`, seeds 1-5, 100,000 cases each (all 41 functions per case) | **0 differences** in 20,449,832 compared calls (about 4.09 million per seed) |
| The same with a naive port (every expression in f32; a temporary edit, reverted), 20,000 cases | **45,349 differences** in 818,029 calls, in 11 functions (compute_eye_pos 9,115, reset_default 9,678, get_target_offset 4,636, update_orientation 4,636, update_eye_position 4,543, snap_to_target 3,966, frame 3,909, set_target 2,856, camera_approach_value 1,669, apply_input_deltas 254, auto_rotate_update 87) |
| `node tools/rust-camera-difftest.mjs --check-wrapper` (the glue built with RUST_CAMERA_CHECK, random sequences of public calls on game_camera), seeds 1-3, 50,000 cases | **0 differences** in 930,578 compared calls; per seed about 19,000 trace-only calls, 64,000 in the C++-first order, 8,800 free-look masked |
| The same with the stateful ray stand-in (harness error, above) | 6,402 differences in 123,816 calls: the check mode reports what it should |
| `link-build --config experimental --compiler clang --arch x64` (no Rust) | unresolved 0; multiply defined 0; no `rs_camera` / `rs_cb_camera` symbol in the map |
| The same with `--rust` / `--rust-check` | unresolved 0; multiply defined 0 (3 min 38 s / 3 min 31 s, full recompiles while other agents built) |
| `--config fixed` (VC6) | unresolved 0; multiply defined 0 (1 min 49 s) |
| Strict sweep (`VC6_STRICT=1`) | 5,618 matched, **0 lost** (1 min 18 s) |
| `node tools/check.mjs` (after the follow-up fixes, 12:42) | 0 errors, 0 warnings (sweep 0 lost included) |
| After the follow-up fixes (`blocked` as a byte, the globals `static mut`): `cargo test`, difftest seed 6, `--check-wrapper` seed 4, the three clang builds relinked | 24 passed; 0 differences in 4,090,035; 0 differences in 310,936; unresolved 0 / multiply defined 0 each |

The difftest's limits (Inferred): both sides call the same stand-ins, so it checks the camera's own arithmetic and
control flow, not the matrix, ray or timer code; its inputs are finite (no NaN or infinite camera fields); the blend
sequence (state 1) is not exercised in the difftest (no constructor in Sum.exe to make one), only in the game.

## Code lines (non-blank, not a `//` comment)

| Part | Lines |
|---|---|
| The C++ unit (lead's count) | 824 |
| **C++ code ported**: the bodies of the 41 ported functions | **691** (the 14 left in C++: 89 lines of bodies; the rest of the 824 is includes, globals, the console command objects and the helper class) |
| `camera.rs` without its tests (mirrors, asserts, 41 functions, 41 exports) | 1,249 (1,085 without the exports) |
| `camera.rs` tests and test stand-ins | 240 |
| Glue `modern/rust_camera.cpp` (shims, check mode, report, public names) | 574 |
| `engine/rust/camera_rust.h` | 117 |
| The unit's rename device and entry points | about 70 |
| Difftest (`src/rust/pathfinding/src/camera/difftest.cpp`, `tools/rust-camera-difftest.mjs`) | 517 |

## Times (Observed from `date`)

| Step | Time |
|---|---|
| Start (brief read) | 11:59:37 |
| End of the pre-port check (assembly read included) | 12:08:33 |
| First build of the Rust (`cargo build --release`) | 12:18:10 |
| `--rust` build done | 12:23:32 (3 min 38 s) |
| `--rust-check` build done | about 12:28 (3 min 31 s) |
| Difftest 0 differences | about 12:30 |
| End (checks, notes, commits) | 12:43:36, the second commit (about 44 minutes in all; 691 lines of C++ code ported, about 940 lines per agent-hour) |

## What the lead must run in the game

1. Merge; build `--rust-check` in the main checkout (it has `build/hybrid-all/hybrid-addrs.txt`), copy the exe with
   `.addr`, `.fixes`, `.map` to the 64-bit test folder, `[Debug] ExperimentalLog=1`.
2. Anything that moves the camera every frame: the walking script, the 48-level soak. In `experimental.log`:
   `rust camera: ... differs` lines (expected none), the `5 s:` lines, and the Rust side's `NOT CALLED` line (the C++
   side's lists the internal functions, expected).
3. **Coverage the soak may miss:** a cutscene with camera shots (start_sequence / update_sequence, the C++-first order),
   a blend sequence ending in `frame` (the deferred delete), F12 (`cycle_mode`), the world map (cur_level_index 4),
   free look with Ctrl held (masked: trace-only), `sync_yaw_to_target`, `set_sequence_transform`, `cut_to_view_stub`.
   The counters show which ran.
4. The `--rust` build against the plain build with `tools/repro-run.mjs` and `tools/trace-diff.mjs`: the trace records
   the camera every frame, so the first differing frame, if any, is exact. Note: `--rust` links every round-1 module;
   compare per module if a trace differs.

## Open risks and requests for the lead

- **Shared files I did not touch:** `docs/tools.md` needs an entry for `tools/rust-camera-difftest.mjs`.
- **The matrix module** (round 1) is called through the C names; if it changes `matrix::set_from_forward` and friends,
  the camera's results follow it in both sides alike. Its own check mode covers that.
- **frame's statics** cannot be compared directly (above).
- **Two trace-only paths**: free look, and start_sequence over a running blend; covered only by the frame-by-frame
  trace comparison.
- The difftest links with `-force:unresolved` because the crate's other modules refer to globals it does not define;
  the tool fails if a camera symbol is among the unresolved ones. If a later module's code ran at start-up this could
  crash the harness; nothing does now.

## The check-wrapper's layout dependence: a stand-in, not an uninitialised read (round 2 side job, 2026-12-13)

**Summary (Observed):** the `--check-wrapper` output that changed with the placement of the glue's 512-byte
`rg_check` record (helpers.md, "A finding on the way") came from the test harness, not from the camera, the glue or
the Rust. The stand-in `Character::is_enemy` in `src/rust/pathfinding/src/camera/difftest.cpp` answered from
`(uintptr_t)c >> 14 & 1`, bit 14 of the character's address. The characters live in the test's static `ch_store`
(6 slots of 0x4000 bytes), so that bit alternates between characters and its phase depends on where the linker puts
`ch_store`. A static record adds 512 bytes to `.bss`, a stack record does not, and `ch_store` moves: 0x1400b9fe0 with
the static record, 0x1400b4d60 with the record on the stack (`llvm-nm` of the two test exes). 0xb9fe0 >> 14 is even,
0xb4d60 >> 14 odd: every character's enemy flag flipped. Both sides call the same stand-in, so every comparison
stayed equal, while `enemy_near_leader`, and through `auto_view_update` / `set_mode` the choice of `view_high` /
`view_low` changed, and with the view the occluder search (Inferred for add_occluder): exactly the counters that moved.

**How it was found.** The lead's report reproduced (seed 3, 20,000 cases: add_occluder 98,170 / 98,177, view_high
3,637 / 3,631, view_low 4,136 / 4,143, set_view_params 7,773 / 7,774). A per-call hash of `game_camera` differed from
the very first call, which pointed at pointers in the state (the camera's `target` and `sequence` point into the
test's statics), so at the data layout rather than at the stack; `llvm-nm` showed `ch_store` moving, and the only
stand-in that reads an address as a number was `is_enemy`. That also explains the earlier negative result: the
`-ftrivial-auto-var-init` builds could not change anything, since no uninitialised variable was involved.

**The fix (harness only):** `is_enemy` now takes the parity of the character's index in `ch_store` (anything outside
it counts as odd), which gives the answers of the old static-record build. The camera's ported code, the glue and the
Rust mirrors are unchanged (the mirrors' sizes and offsets were already asserted on both sides, `camera_rust.h` and
`camera.rs`). No behaviour of the port changes; the round-1 results stand. The glue keeps the record static (one
outermost comparison at a time), now only for that reason; its comment says so.

| Check (seed 3, 20,000 cases, `--check-wrapper`) | Result |
|---|---|
| fixed stand-in, record static (`ch_store` at 0x1400b9fe0) | byte for byte the old recorded output (0 difference lines) |
| fixed stand-in, record on the stack (0x1400b4d60) | the same, byte for byte |
| fixed stand-in, record static, 0x2340 bytes of padding before `ch_store` (0x1400bc320; a temporary edit, removed) | the same, byte for byte |
| old stand-in with that padding (temporary) | the moved counters again (98,177 / 3,631 / 4,143 / 7,774): the cause reproduced in a third layout |

After the fix (Observed, 2026-12-13): `cargo test --release` 41 passed; `link-build --config experimental --compiler
clang --arch x64` plain, `--rust`, `--rust-check`: unresolved 0, multiply defined 0 each; the plain difftest (seed 3,
20,000 cases) 0 differences in 818,026 compared calls; `--check-wrapper` (seed 3, 20,000) 0 difference lines, output
identical to the old one; negative control (a temporary edit in `camera.rs`, `get_target_offset`'s averaging
`avg.y *= s * 1.001`, reverted) caught: 11,554 differences in the difftest, 16 difference lines in the check wrapper;
`node tools/check.mjs` 0 errors, 0 warnings (strict sweep 5,618, 0 lost). The game was not run.

Times: 22:00 to 22:14 (about 14 minutes, the stage-3 reading of ghost_rider.md included; three x64 builds 7 minutes of
it).
