# character_instance: round 3 notes (2026-12-14)

Module `character_instance` (slot `RUST_CHARACTER_INSTANCE`): the unit `src/decomp/vsdk/character_instance.cpp`
(Sum.exe 0x5194b0-0x51b6a1), the animation instances: per anim a time and a weight, the shared phase of the state
anims, the action anims' own clocks and per-bone fades, the anim triggers and speed slots, the blended bone matrices
with their per-frame cache, and the root motion and turn. 53 compiled functions (2 not byte-matching, both tagged
`unsure`); about 800 code lines (the plan's count: 797).

Files: `src/rust/pathfinding/src/character_instance.rs` (the Rust), `src/decomp/modern/rust_character_instance.cpp`
(the glue), `src/decomp/include/engine/rust/character_instance_rust.h` (layout asserts, the reference class, the
exports), the rename windows and two UB settlements in the unit, the difftest (`tools/rust-character_instance-difftest.mjs`,
`src/rust/pathfinding/src/character_instance/difftest.cpp`, `difftest_root.rs`).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read; base c1d8f89 already an ancestor; Sum.exe copied) | 16:39 |
| End of the pre-port check | 16:49 |
| First build of the Rust (rustc, the module alone) | 17:01 |
| Difftest: 0 differences (first full run) | 17:08 |
| First commit (port, glue, difftest; 47 of 49 mutants, then 49 of 49) | 17:27 |
| `--rust` links (unresolved 0; waited 16 min for the build lock) | 17:30 |
| Strict sweep of the unit, VC6 `fixed` (waited 24 min for the lock) | 17:52 |
| `--rust-check`, plain x64 | 17:57 / 18:01 |
| End | 18:03 |

Builds (Observed): `--rust` and `--rust-check` about 2 min each (full recompiles), VC6 `fixed` under 1 min, the sweep
of the unit under 1 s; the build lock's 15-s polling lost to agents chaining builds, so most of the wall time after
17:27 was waiting.

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed).** By `vc6-matches.txt` and `tools/vc6-compare.mjs`: 51 of 53 match. The two that
differ are the two `unsure` ones: `build_bone_matrices` 0x519ac0 (1,597 of 1,637 bytes, the first difference at +0xa,
the register save order) and `increment_tick` 0x51a230 (1,087 of 1,128 bytes, the first difference at +0x17, the EH
frame layout). No `likely` function in the unit.

**Step 2, read against the disassembly (`node tools/asm.mjs fn`, and the VC6 listing of the source, Observed).**
- 0x519ac0 `build_bone_matrices`: the negative-bone and tag-bone paths (the printf, the second test of the range, the
  recursion on the tag's parent, then `ext[k].m * parent`), the cache test `frame`, the action fade
  (`action_anim > -1 && weights[action_anim] != 0`), the per-anim factor (1; 0 for the other anims on the root bone of
  a root-rotation action; else `(10 - w) * 0.1`, 0.1 from 0x580214; then `* bone_weights[bone]` (fimul) for state
  anims, 10 for the held anim, else the anim's own blend weight; then `* weights[a]`), the sum stored per anim, the
  zero-sum case (total 1, `blend[action_anim] = 1`, reached also with count 0), `inv = 1 / total`, the keys, the parent
  multiply, and the root case (pos + root with `ci_root_to_position`, else the yaw from extract_angles into turn_end,
  the motion pair, `pos.y += root.y`). Constants checked in Sum.exe: 0x57eb84 0.0, 0x57e990 1.0, 0x57eb7c 10.0,
  0x580214 / 0x5819a8 0.1f, 0x581d58 1440.0. Same as the C++.
- 0x51a230 `increment_tick`: `rate` and `total` stay in st(1) / st(0) across the first loop (51a325-51a327), `phase`
  is stored with `fst` and the unrounded sum tested against 1.0; the wrap loop; the state anims' times from
  `floor((end - start) * phase)` (fild, fmul, floor, _ftol); the trigger test; the action anims' clock and the
  larger-root-weight rule; the zero-total branch; the end-of-action loop (held anim, turn hand-over, speed slots,
  clamp). Same as the C++.
- **x87 order (the D27200 lesson):** VC6's compile of the source keeps the same values in the same registers in both
  functions (`rate` and `total` on the stack across the loop, the factor `f` unrounded from `(10 - w) * 0.1` through
  fimul and fmul to one store; Observed in the VC6 listing, `vc6-compare --keep`). The operation order is the
  original's. The differences are register allocation and the EH frame, not semantics.
- Worth a line (Inferred, not a fix): the 64-bit build rounds `f`, `rate` and `total` to float at each assignment,
  where the original keeps 64-bit mantissas; the results can differ from the original in the last bit. That is the
  64-bit build's float model (rust-port.md, "The floating point"); the Rust follows the 64-bit build.

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour, and what the Rust builds do (Observed in the code; the counts Observed in the
difftest, Unknown in the game).** Under `RUST_CHARACTER_INSTANCE` only (the shipped, fixed and plain x64 builds are
unchanged), both sides get the same defined behaviour, and the Rust counts each case in an event slot of its
counters (reported on the `rust character_instance:` total line):
1. **`blend_bone_keys` with no nonzero weight** (count 0, which `build_bone_matrices` passes for a bone that no
   active anim moves; also count >= 3 with all weights 0) sets the bone from `quaternion result`, never written. The
   original takes whatever the stack held. Both sides: the identity (0, 0, 0, 1). Counter "bone set from the
   never-written quaternion". In the difftest's random characters (bone weights 0 in 20% of the bones) this happens
   about 630,000 times in 3,000 rounds, so it is common wherever a bone has weight 0 in every active anim. Such a bone's
   rotation is garbage in the plain 64-bit build and the identity in the Rust builds; its children and tag points move
   with it. The state trace does not hash bone poses, but tag positions feed projectile and effect origins, so
   **this can make a `--rust` trace differ from plain** without a porting error (the plan's triage rule; Inferred).
2. **`build_bone_matrices` with a zero weight sum** writes `blend[action_anim] = 1`; with no action anim that is
   `blend[-1]`, below the array (the original: the `used` array's last bytes, harmless; clang: an unknown stack slot).
   Both sides skip an index outside 0..255. Counter "blend index outside the array".
3. **An anim index outside 0..num_anims** (`get_anim_root_speed` with anim -1 in the ai_think-stealth crash, the
   lenele1b `get_anim_length` crash): the Rust **keeps the C++ behaviour**: it reads `skeletons[-1]` (byte offset 80
   of ca_character) exactly as the C++ does, so the build crashes where every build crashes; it counts the index first
   in `get_anim_time_left`, `get_anim_length` and `get_anim_root_speed` ("anim index outside 0..num_anims"). The
   lead can run `tools/repro/ai_think-stealth.txt` on `--rust`: the crash should stay, with the counter at least 1 in
   the last report before it (if the report ran; it is every 5 s).

Also read: `get_tag_pos` and the other bone reads index the PTR32 bone array with a 32-bit add, as clang does; a
bone past the array reads past it in both. `alloc_buffers` uses `new int[100]` / `delete p` (scalar delete of an
array, the original's), kept through shims.

**Step 4, dual calls against the original: struck.** Every ported function reads or writes heap memory: the instance
itself is `new`ed (charinfo_create_character_instance; the static ui_character_instance's buffers are heap too), and
times, weights, the bone cache and the skinning matrices are heap arrays. `src/summonerfix/dualcall.c` copies and
compares only Sum.exe's .data / .bss (its header: "Not covered: heap memory"), so the second call would see the first
call's writes and a difference could not be seen. `build_bone_matrices` would also only hit the cache the second time.
No request to the lead.

## Port

As the 64-bit experimental build compiles the unit (clang x64, `-ffp-eval-method=double`), read in the clang assembly
of the unit (Observed, 2026-12-14; the details are in the head comment of character_instance.rs). Two findings that
matter:
- An int that meets a float in an expression is converted straight to double (`cvtsi2sd`), an explicit `(float)` cast
  through float; and `1.0f / CI_TICKS_PER_FRAME`, `1.0f / CI_FRAMES_PER_SEC` are folded in double (0.00625, 1/30). A
  host test shows the double constants give other results than float ones for some tick counts.
- clang tests `phase >= 1.0f` on the unrounded double sum against 1 - 2^-25: the same as testing the stored float.

The unit has no `FIXED_BUILD` or `EXPERIMENTAL_BUILD` branch and no runtime `[Fixes]` / `[Game]` key. The two globals
`ci_root_to_position` and `High_lod` are read by their plain names. The `profile_label` locals of `increment_tick`,
`setup_matrices`, `setup_matrices_b` and `process` (the original's EH frame) are empty inlines in the 64-bit build
(vsdk/os/profile.h), so those four functions are ported; nothing of the label is.

Calls out of the unit go through `rs_cb_ci_*` shims to the C names: quaternion_slerp, matrix43::set / operator* /
get_rotation / inverse, matrix::extract_angles / operator* (the matrix module, Rust since round 1, and the vecquat
module of this round, whichever side is built), vector3::is_valid / unrotate, anim_track::get_rotation /
get_position, skeleton::get_root_velocity, printf, DebugError, gr_page_in, progress_update, the memory report, ca_init /
ca_close and their globals, and the unit's own new / delete. The header inlines (vector operators, len, matrix43
get/set_position, transform) are repeated in Rust with the 64-bit build's rounding.

The window device (README, "Shared helpers"): `character_instance_ci_cpp` in the module header. One exception:
`get_root_velocity`'s body calls `skeleton::get_root_velocity`, so a `#define get_root_velocity` would rename that call
too; its window renames only the class, and the reference class declares a member of the same name that hides the
public one. `get_motion_delta`'s C++ body therefore reaches the C++ `get_root_velocity` directly (in check mode that
call is nested anyway; only its C++ call count is lower).

## Check mode

Snapshot per function (rust_glue.h's `rg_snapshot`, Rust first): the instance (232 bytes); for the functions that reach
the anim state or the bones also times[100], weights[100], the bone cache and the skinning matrices (per bone of the
current mesh); the out-parameters. That covers everything the functions and their callees write (the shims write only
their out-parameters, which point into the instance, its buffers or the caller's locals). The C++ side runs second on
the real objects, so the game goes on with the C++ state. Bone poses and anim times are compared this way (the trace
does not see them). The two empty `ca_system_*_stub`s also snapshot `High_lod` and `ci_root_to_position`, so a body that
wrote anything would show.

Trace-only (6): `free_buffers`, `alloc_buffers` (heap), `reset_anims` when it allocates (weights NULL; otherwise
compared), `page_in_textures` (textures), `report_memory` (the report file), `ca_system_init` / `ca_system_close`
(the engine's character pools). The difftest compares these directly (below).

**Nesting with the other modules (Inferred from the code).** The AI and boss modules call this unit through Character
(`play_move`, `update_locomotion_anim` and others). When their comparison runs, this module's functions run twice, once
per side, each time comparing on their own (the depth guard is per module) and leaving the C++ state: the other
module's snapshot must cover the instance and its four heap buffers if its compared functions reach this unit. This
module's functions call no other ported module except matrix / vecquat maths (pure on their arguments).

**Hot code and sampling.** reach.md counts 71 million `build_bone_matrices` calls over 49 runs, but almost all are
nested (the recursion to the parent, the per-bone loops of setup_matrices_b and increment_tick); the outermost entries
are `setup_matrices_b` (1.1 M), `get_tag_pos` (15.7 M, a 232-byte snapshot), `anim_trigger_hit` (15.7 M),
`get_bounding_sphere` (10 M), `compute_bone_matrix` / the transforms (3 M), `process` (1.5 M). A full snapshot is about
1 KB plus 100 bytes per bone. **Chosen: every call compared by default** (`[Debug] RustCharacterInstanceCheckEvery=1`);
if the lead's check soak is too slow, set it to a prime such as 7 or 31: every Nth outermost call of each function is
compared, the others run the C++ alone (counted as C++ calls). Not measured in the game (I cannot run it).

## The function ledger

Classes: (a) reached by a scenario on the C++ build (reach.md, "beyond load" or load only), to be confirmed by the
lead's `--rust` runs; (b) covered by the difftest, with that function's mutant caught; (c) unverified. Every ported
function also has a caught mutant.

| # | Function | Port | Class |
|---|---|---|---|
| 0 | free_buffers | trace-only | b (never called in the runs) |
| 1 | alloc_buffers | trace-only | a (load) + b |
| 2 | reset_anims | check (trace-only when it allocates) | a + b |
| 3 | rewind_anim | check | b (never called) |
| 4 | blend_bone_keys | check | a + b |
| 5 | build_bone_matrices | check | a + b |
| 6 | skeleton_get_bone_blend_weight | check | a + b |
| 7 | advance_anim_time | check | a + b |
| 8 | increment_tick | check | a + b |
| 9 | get_active_anims | check | a + b |
| 10 | setup_matrices | check | b (never called) |
| 11 | setup_matrices_b | check | a + b |
| 12 | ca_noop_1arg | check | a + b |
| 13 | ca_noop_2arg | check | b (never called; luminar_beam_hit) |
| 14 | process | check | a + b |
| 15 | get_root_velocity | check | a + b |
| 16 | get_motion_delta | check | a + b |
| 17 | get_root_offset | check | a + b |
| 18 | sum_root_velocity | check | a + b |
| 19 | take_turn_delta | check | a + b |
| 20 | get_tag_pos | check | a + b |
| 21 | get_bounding_sphere | check | a + b |
| 22 | get_bone_bind_inverse | check | b (no caller in the source) |
| 23 | ca_system_init_stub | check | a (load) + b |
| 24 | ca_system_close_stub | check | a (exit) + b |
| 25 | set_state_weight | check | a + b |
| 26 | start_anim | check | a + b |
| 27 | set_anim_speed | check | b (never called; ai_move calls it) |
| 28 | get_set_time | check | a + b |
| 29 | get_anim_time_left | check | a + b |
| 30 | get_anim_elapsed | check | b (never called; Murod, Machival, Luminar) |
| 31 | get_anim_length | check | a + b |
| 32 | clear_state_anims | check | a + b |
| 33 | clear_action_anims | check | a + b |
| 34 | stop_anim | check | a + b |
| 35 | get_anim_root_velocity | check | b (no caller in the source) |
| 36 | get_anim_root_speed | check | a + b |
| 37 | anim_trigger_hit | check | a + b |
| 38 | page_in_textures | trace-only | a (load) + b |
| 39 | ca_stub_ret30_51b380 | check | b (no caller) |
| 40 | set_pos | check | b (no caller in the game code) |
| 41 | compute_bone_matrix | check | a + b |
| 42 | get_bone_world_transform | check | a + b |
| 43 | get_bone_transform | check | a + b |
| 44 | report_memory | trace-only | b (never called) |
| 45 | ca_system_init | trace-only | a (load) + b |
| 46 | ca_system_close | trace-only | a (exit) + b |
| 47 | set_tint | check | a + b |
| 48 | imax | check | a + b |

Left in C++ (4): the two constructors and the destructor (rust-port.md: constructors and destructors are not
ported), and `cmd_high_lod` (the console command: sprintf into the shared buffer, print_to_console; never called in the
runs). Not functions of their own: the static initialisers of `ccmd_high_lod` and the two vertex buffers.

Counts: 49 ported, 43 compared in check mode, 6 trace-only, 4 left in C++. Classes: 37 (a) + (b), 12 (b) only, 0 (c).

## Difftest (Observed)

`node tools/rust-character_instance-difftest.mjs [--rounds N] [--seed S]`: random characters (1 to 24 bones in a tree,
0 to 3 tag bones, 1 to 12 skeletons with 0 to 4 rotation and position keys per bone, bone weights 0 to 10, fades,
triggers, short anims under 1440 ticks, negative and zero weights, speed slots), built below 4 GB for the PTR32 fields;
each round makes three instances and drives them through 50 to 400 random calls of every public function, through the
check-mode glue (the real snapshot and comparison of the game build). The six trace-only functions are compared
directly (Rust export against the C++ reference body on two instances, buffers and stand-in logs compared). The real
matrix, vector, quaternion, floatmath and anim_track units are linked; skeleton::get_root_velocity is a copy of its body.

**Results (Observed, 2026-12-14):** 3,000 rounds per seed, seeds 1, 2 and 3: **0 differences** each (about 45,000
compared calls per function per seed, 230,000 `process` calls; the trace-only functions 3,000 to 6,000 direct cases).
Per-function mutants (`--mutate all`, 300 rounds): **49 of 49 caught** (the numbers per function in the run's output;
two first choices were replaced: `reset_anims`' memset size, which reaches only weights the test never uses, and a
`blend_bone_keys` change that fed quaternion_slerp a parameter of -inf, below).

**Two loops of the original that never end (Observed in the difftest, on both sides; Inferred unreachable in the
game):**
- `quaternion_slerp` wraps its parameter with `while (t < 0) t += 1`: a weight of -inf never gets there. A blend
  weight of -inf comes from `skeleton_get_bone_blend_weight` with a time past the anim's end and a `fade_out` of 0.
  In the game an action anim's time passes its end only inside `increment_tick` (advance, then the clamp at the end),
  and no bone is built in between; the test's direct `advance_anim_time` calls clamp afterwards as the game does.
- `increment_tick`'s wrap loop (`phase -= 1` while `phase >= 1`) never ends at a phase of 2^24 or more. With state
  weights of both signs the weight sum can be tiny and the phase step huge; the game sets no negative weight
  (Inferred), and the test uses none.

The events in the test (3,000 rounds): blend index outside the array about 370,000, the never-written quaternion about
630,000 (random bone weights of 0 make both common); anim index out of range 0 (the test passes valid anims).

## Checks before the hand-off (Observed, 2026-12-14)

- `cargo test --release` (src/rust/pathfinding): 61 passed (4 new: the tick constants, the blend ramp, phase and
  ticks, len and transform).
- `--config experimental --compiler clang --arch x64` with `--rust`, with `--rust-check`, and plain: unresolved 0;
  multiply defined 0. VC6 `--config fixed`: unresolved 0; multiply defined 0.
- `VC6_STRICT=1 node tools/vc6-sweep.mjs --only character_instance --check src/decomp/vc6-matches.txt`: 51 match,
  0 lost (the windows and the two UB settlements are under the define only).
- Difftest: 0 differences (3 seeds x 3,000 rounds); 49 of 49 mutants caught.

## For the lead

1. Run every scenario plain against `--rust` and `--rust-check`. The `rust character_instance:` lines report the
   three events; **read "bone set from the never-written quaternion" first**: if it is large, a trace difference of
   `--rust` against plain may be this settled UB (the plain build's pose of such bones is stack garbage), not a
   porting error. To test that, build plain with the identity too (the `#else` branch of `blend_bone_keys`'s
   `result`) and compare that against `--rust`.
2. `tools/repro/ai_think-stealth.txt` on `--rust`: it should crash where every build crashes (get_anim_root_speed,
   anim -1), with the anim-index event counted.
3. New scenario, not run by me: `tools/repro/character_instance-turn-anims.txt` (walk-masad with `Turn_anims 1`),
   for `set_anim_speed`. Its third click is a guess; check that the plain runs repeat.
4. Check mode compares every call; if the soak is too slow, `[Debug] RustCharacterInstanceCheckEvery=7` (or 31).
5. Merge: no shared file changed. The difftest links matrix.cpp without RUST_MATRIX (C++), as the matrix difftest
   does with its own units; after the vecquat merge, rerun it (the shims call the C names either way).
