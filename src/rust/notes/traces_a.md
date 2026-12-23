# Round 14 stage 1, `traces_a`: the screen trace, GrTrace and PixTrace writers in Rust (2026-12-22)

The lane `traces_a` of round 14's stage 1 (`src/rust/notes/round14-plan.md`, "Stage 1: the instruments"): the three C++
writers `src/decomp/modern/screen_trace.cpp` (1,247 lines), `gr_trace.cpp` (756) and `pix_trace.cpp` (302) in Rust under
`RUST_TRACES_A` (cargo feature `traces_a`). Host code with no Sum.exe original: the reference is the C++ writers, which stay
compiled whole under `cpp_*` names (owner, 2026-12-17: no C++ leaves the build).

## Summary

- **Where:** `src/rust/pathfinding/src/traces_a.rs` and `traces_a/` (`screen.rs`, `gr.rs`, `pix.rs`; `out.rs` the hashes and
  the number printing; `fields.rs` / `fields_list.rs` the data reads; `sys.rs` the C runtime, OpenGL and the glue's shims).
  Glue: `src/decomp/modern/rust_traces_a.cpp`; the descriptor list `src/decomp/include/engine/rust/traces_a_rust.h`.
- **The switch** is helper_a's `[Debug] RustTraces` (docs/tools.md, "Round 14, step 0"): 0 the C++ writers (the default in
  stage 1), 1 the Rust writers alone, 2 both on the same calls, the Rust files with `.rs` before the extension
  (`agent\screentrace.rs.txt`, `agent\grtrace.rs.txt` or `repro-grtrace.rs.txt`, `agent\pixtrace.rs.txt`, a saved odd picture
  `pixodd-E-F.rs.bmp`).
- **Difftest (Observed, 2026-12-22):** `node tools/rust-traces_a-difftest.mjs`: 0 differences on 400,000 cases of each row
  (`%g` and `%.9g` of floats and doubles through `_vsnprintf`, a text-mode `fprintf` file read back, the integer
  conversions, st_hasher, grt_hasher, the picture hash); 10 of 10 mutants caught.
- **Acceptance:** dual-mode runs through the game agent (below, "Acceptance").
- **Planted faults:** `[Debug] RustTracesAFault=1..3` (below).

## How it is built

**Data.** The writers read about 300 of the game's globals and the fields of some 30 record types (the screens' state,
the HUD, the window list, gr_screen, vertices, level objects, meshes, animation instances). As round 6's harness did
(`harness.md`), the Rust reads them through one table of descriptors filled by the compiler: the glue expands
`TRACES_A_FIELDS(F, G, S, K)` into `rs_traces_a_fields[]` (543 entries: the address of a global, or offsetof / sizeof of a
field, with its size and kind), and `traces_a/fields_list.rs` holds the same names in the same order (generated:
`node src/rust/pathfinding/src/traces_a/genfields.mjs src/decomp/include/engine/rust/traces_a_rust.h
src/rust/pathfinding/src/traces_a/fields_list.rs`; `--check` as the third argument compares). The Rust checks the names at the
first use and stays off with a log line on a mismatch. So no offset is written by hand, and a global that moved into a
Rust data group (round 13) is read where it now lives. A read converts as the C++ expression does: `x.i(field)` is the field
loaded by its kind (sign or zero extension, a `PTR32` pointer zero-extended) and truncated to int; `x.bytes(&f, 4)` of a
float is its raw bits.

Two things offsetof cannot name are handled apart: `lobj_face`'s bit fields (`lightmap : 24`, `_unk7 : 8`) are read from
the dword at +4 and split with shifts, and the glue's `ta_lobj_face_probe()` (descriptor `K_LF_WORD`) checks at start that a
face with lightmap -2 and `_unk7` 5 holds 0x05fffffe there; `hud_drag_flags` (a bit-field struct) is hashed by its dword, as
the C++ does with `memcpy`.

The screen trace's declarations of the screens' `.bss` (the record types mirrored under each unit's own struct name) moved
unchanged from `screen_trace.cpp` into `src/decomp/include/modern/screen_trace_data.h`, so the glue declares the same objects.

**Calls out** (`sys.rs`; the glue's `ta_*` shims): the ini keys and the log (`modern_ini_int`, `modern_ini_str`,
`modern_log`, `modern_host`, `modern_dir`), the bitmap manager (`bm_get_filename`, `bm_get_dimensions`, the animated
frame), `credits_timer.valid()`, `gl_shim_mode()`. The files are the C runtime's (`fopen(path, "w")`, `setvbuf`, `fwrite`,
`fflush`, as the C++: text mode, so the lines end in CR LF in both). PixTrace's OpenGL reads go to `opengl32.dll` directly,
as the C++'s do (nothing of it reaches GlTrace).

**Number printing** (`out.rs`) is the Rust's own: `%d %u %x %08x %016llx %lld` by hand; `%g` and `%.9g` from core's exactly
rounded `{:.*e}` / `{:.*}` with the C rule (the `%e` form when the exponent is below -4 or at least the precision, trailing
zeros removed, a two-digit signed exponent) and the Universal C runtime's spellings `inf`, `nan`, `-nan(ind)` (the default
NaN) and `nan(snan)`. A float argument is promoted as a variadic call does (a NaN keeps its payload and is quieted).
Observed on 2026-12-22 by the difftest: identical to the C runtime the game's C++ is built with (llvm-mingw, UCRT) on every
case, ties at the sixth and ninth digit included.

**The glue's dispatch** (`rust_traces_a.cpp`): each C++ writer's public names are renamed `cpp_*` by a `#define` block at its
top under `RUST_TRACES_A`, and the glue defines the public names:
- the screen trace: `modern_screen_trace_frame` calls the C++ writer, the Rust one or both; `exp_ui_draw_hook` (the
  widescreen wrappers' hook) is the glue's, set each frame to a dispatcher when either side records the draws;
- GrTrace: vk_dispatch.cpp's `grt_*` entry points (at depth 0, while `grt_on != 0`) and `modern_gr_trace_frame` (which also
  calls `gl_trace_frame`, the gl lane's); under RustTraces=1 the glue sets `grt_on` from the Rust side;
- PixTrace: `modern_pix_trace_wanted` asks both sides and remembers each answer; the picture goes to the side(s) that wanted
  it; the vk path reads into the C++ buffer (the Rust one when alone); the OpenGL path lets each side read the back buffer
  itself, the C++ first. In dual mode the Rust side plants nothing: `PixTracePlant`'s change made by the C++ side stays in the
  buffer, so both hash the same pixels.

## Planted faults (`[Debug] RustTracesAFault=1..3`, test-only)

One key for the three Rust writers (logged at start as "rust traces_a: planted fault N"); each must make the Rust file
differ from the C++ one in a dual run:

| N | screen trace | GrTrace | PixTrace |
|---|---|---|---|
| 1 a wrong hash seed | the state hash starts from the basis xor 1 (every S line) | every frame hash starts from the basis xor 1 (every F line) | the picture's hash xor 1 (every P line) |
| 2 a skipped field | `game_mouse_z` left out of the state hash (every S line) | the tmapper's vertex count left out (every frame with a tmapper call) | the last cell left out of the P line |
| 3 off by one | the epoch of the E line + 1 | the epoch of the E line + 1 | the frame of the P line + 1 |

## Difftest

`node tools/rust-traces_a-difftest.mjs [--cases N] [--seed S] [--mutate NAME|all]`. The C++ side
(`traces_a/difftest.cpp`) includes `build/traces_a-difftest/extracted.h`, which the tool writes from the writers' own source
(`struct st_hasher` of screen_trace.cpp, `struct grt_hasher` of gr_trace.cpp, and the picture hash of
`modern_pix_trace_picture` from its first line to the end of the loop over the cells): the reference is the C++'s code, not
a copy. It is compiled with the 64-bit player build's flags, so its printf is the game's. The Rust side is `out.rs` alone
(`traces_a/difftest_root.rs`, rustc).

Rows (Observed, 2026-12-22, 200,000 cases): `g-float`, `g9-float` (float arguments of eight kinds: random bits, binary
fractions, halves, short decimals, the specials with every NaN kind, near powers of ten, small integers, unit-range values),
`g-double`, `g9-double`, `fprintf` (25,001 lines through a text-mode file, CR LF), `ints`, `st_hasher` and `grt_hasher`
(random sequences of their operations), `pix` (104 pictures, 1280x720 among them, both row orders): 0 differences.

Mutants (`--mutate all`, Observed 2026-12-22): 9 of 10 caught at first; `nan-canon` (an infinity taken for a NaN) was not,
because the test made an exact infinity only with chance 2^-23. The test now makes exact infinities on half the float
operations (2026-12-22). Rerun (Observed, 2026-12-22 18:55): 0 differences on 400,000 cases of each row, and **10 of 10
mutants caught** (`g-threshold`, `g-exp-digits`, `g-trailing`, `nan-ind`, `hex-pad`, `bulk-fold`, `nan-canon`, `s-max`, `pix-alpha`,
`pix-row`).

## Acceptance

By the game agent (R14 game results `traces_a-SUMMARY.txt`), Observed 2026-12-22, `--rust` exe of fe2660ef (77e5f885 merged with
main a5a11a97), dual mode (`RustTraces=2`), every run with ScreenTrace, ScreenTraceDraws, GrTrace and PixTrace 60 on:
- **The lists:** 44 scenarios (40 OpenGL, 4 Vulkan; writer-options-playmenu left out, it moves the gamma; writer-shot-jpeg run apart):
  the screen, Gr and Pix pairs **byte-identical in all 132**. Between them: screens 1 to 14, 20, 21, 22, the item popup, the tutorial
  hint, the world map with its NaN corners, the window list (state 8), the 2D draws; levels, meshes, multitexture, fog, tint, snow, a
  cutscene; OpenGL and Vulkan pictures. The smoke before them (77e5f885, writer-hud-buttons and game-lightmaps-walk): 6 of 6.
- **Extra keys:** GrTraceDumpFrom/To (khosani 280-340 with the NaN frame, tentacle-fight 1-300), ScreenTraceBeforeEpoch with
  GrTraceBeforeEpoch, ScreenTraceSaveTimes with ScreenTraceEvery, ScreenTraceDumpFrom/To with ScreenTraceDrawsSkip, PixTracePlant
  with PixTraceSave, PixTraceRef: all pairs identical. **GrTraceCalls=1 on game-lightmaps-walk: the Rust file was 4 lines short**, the C
  lines written after the last F line (frame 2420): the Rust writers kept bytes in a buffer of their own between frames, which
  nothing drained when the process ended, while the C++'s are in the C runtime's stream, flushed at exit. Fixed in 486b2c1e (every
  byte straight into the stream); re-run below.
- **RustTraces=1 against 0** (two runs of one exe, 3 scenarios): Gr and Pix identical on all three, the screen trace on
  writer-hud-buttons; on screens-journal and writer-console-snow the screen traces are identical up to the scenario's last frame
  (1800, 1050) and differ after it (frames 1877, 1130: the game state while the run is being stopped, real time), where Gr and Pix
  no longer write (StateTraceLast) and the screen trace still does (no ScreenTraceLast). Not a writer difference (Inferred).
- **Planted faults:** RustTracesAFault=1, 2 and 3 on writer-hud-buttons: all three pairs differ in each (9 of 9 caught).
- **The rerun on 486b2c1e** (the stream fix; Observed 2026-12-22 19:58): GrTraceCalls=1 on game-lightmaps-walk identical (100,518,587
  bytes each); six of the list 18 of 18 pairs identical; fault 2 caught again in all three; PixTraceSave=180 (with the plant): the C++
  and Rust saved pictures md5-identical; PixTraceRef against a settled run: no odd picture from either writer, pairs identical (the
  "Rust-only odd picture" of the first PixTraceRef run was the PixTraceSave run's `.rs.bmp` left in `agent\`, which the run scripts
  did not delete; the game agent's script deletes it now); RustTraces=1 against 0 with ScreenTraceLast: all three files identical on
  both scenarios.
- **In all:** 45 scenarios of the lists (41 OpenGL with writer-shot-jpeg, 4 Vulkan) plus the extra-key runs, every pair of the
  three writers byte-identical; 3 faults x 3 writers caught.

## Builds (Observed, 2026-12-22)

- `--rust`, plain x64 and `--rust-check` (all with `--recompile`): `unresolved 0; multiply defined 0`.
- `--retire traces_a` (helper_a's row; `RUST_TRACES_A_RETIRED`): the three C++ writers are not compiled (each file's guard), the
  glue defines `grt_on` / `grt_depth`, leaves out every call of a C++ writer (`CPP_W`) and takes RustTraces as 1:
  `unresolved 0; multiply defined 0` (merged with main 6e4f41c9).
- The 32-bit clang build (`--compiler clang`) does not link, for a reason outside this lane: `modern/repro.cpp` lines 1717 and
  1776 (`InterlockedCompareExchange`, `InterlockedIncrement64`, since 3ac66223 of 2026-12-20) do not compile there; screen_trace.cpp
  (the only one of the three in that build) compiles. Reported to the lead.
- A lesson of the day: object folders copied from another worktree (to save compile time) were taken as fresh, because their
  times were newer than this checkout's sources, and they held another lane's newer code (the plain x64 link failed on
  HostTrace symbols). Only a `--recompile` build is evidence.

## Not ported, and why

- Nothing of the three writers is left in C++ behind the switch; the C++ writers themselves stay (the reference).
- The `ta_*` shims are C++: they call C++ functions with mangled names (the ini, the log, the bitmap manager, a timer
  member). They go with the glue (round 15).

## Stage 2: one copy of the game state for both writers (helper, 2026-12-22)

Stage 1's gate (round14-plan.md, "Stage 1 results") had one pair of 400 that differed: the screen trace of `writer-files-save-reload`
at frame 2,042, after the scenario's end, the C++ `pending 0` and the Rust `pending 1`. **Cause (Observed in the source):** the
agent's `quit` command calls `gameseq_set_state(3)` on the agent thread, not through `run_sync` (`modern/agent.cpp`), so the state
can change between the two writers' reads in one frame. **Change:** under `RUST_TRACES_A` the glue copies `gameseq_state_cur` and
`gameseq_state_pending` into `st_snap_state_cur` / `st_snap_state_pending` at the top of `modern_screen_trace_frame`, before either
writer; the C++ writer reads the copy (`ST_STATE_CUR`, `ST_STATE_PENDING` in `screen_trace.cpp`) and the Rust's field-table rows
`G_STATE` and `G_STATE_PENDING` point at it. Builds without `RUST_TRACES_A` read the live values as before. Not covered (Inferred):
another field of the hash that a thread other than the game's writes (the other agent commands were not audited for it; Unknown).
