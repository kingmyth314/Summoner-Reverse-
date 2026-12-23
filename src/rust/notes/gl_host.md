# gl_host: the OpenGL shims' forwarding in Rust (round 14 stage 2, gl2, 2026-12-22)

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**. Plan:
[round14-plan.md](round14-plan.md), "Stage 2" (the gl row). The trace half moved in stage 1: [gl_trace.md](gl_trace.md), "The Rust writer".

## What moved

`src/rust/pathfinding/src/host_gl.rs` (define `RUST_HOST_GL`, cargo feature `host_gl`, both set by `--rust`, `--rust-check` and
`--retire`; helper's rows, `tools/rust-build.mjs` `HOST_PARTS`):

- the 47 entry points of `GL_SHIM_VOID_ENTRIES` (`include/modern/gl_shims.h`) and `gl_shim_glGetString`: OpenGL 1.1 through
  `windows-sys` (`Win32_Graphics_OpenGL`, opengl32.dll), the two ARB entry points through the pointers `gl_init_multitexture` takes from
  `wglGetProcAddress` (`gl_active_texture_arb`, `gl_client_active_texture_arb`, read at each call as the C++ does), `glViewport` and
  `glReadPixels` through the host's `modern_gl_viewport` / `modern_gl_read_pixels` (display.cpp, by their C++ symbols), and the count
  `gl_shim_clears` that PixTrace reads;
- `gr_opengl_set_pixel_format` (0x54f680, `vsdk/gr_opengl.cpp`): the same descriptor (double-buffered RGBA, 16-bit colour and depth),
  `modern_choose_pixel_format` (the `[Display] Antialiasing` choice) and `SetPixelFormat`, `gl_pixel_format` written as before.

No `gl` crate (the owner dropped it, 2026-12-22): `windows-sys` 0.61.2 only, no new feature of it.

## The names and the switch (helper_a's `host-cnames.md`)

- The public C names (`gl_shim_*`, `_Z26gr_opengl_set_pixel_formatP5HDC__`) are the Rust's. Every caller keeps its call: the C++ units
  (`gr_opengl.cpp`, `levelrender.cpp`, the character mesh, through the macros of `gl_shims.h`) and the Rust ports (`gl_backend.rs`,
  `levelrender`, `ca_mesh`), whose `extern "C"` declarations now resolve to the crate's own definitions.
- Under `RUST_HOST_GL` the C++ shims are `cpp_gl_shim_<name>` (the X-macro `GL_SHIM_DEFINE` pastes the prefix itself: passing the name
  on to another macro would expand `glClear` and its like, which are macros by then) and the C++ body is
  `cpp_gr_opengl_set_pixel_format`. Both stay whole: `[Debug] RustHost=0` calls them, in the same exe.
- `RustHost=1`: the Rust shim calls `gl_shim_pre_<name>` (C++, generated from the same X-macro): exactly the C++ shim's part before
  its call, i.e. the record of the C++ GlTrace writer, of the Rust GlTrace writer (`rs_gl_trace_*`, stage 1) and of the check-mode
  recorder. It returns 0 for a replay (`gls_m == 2`), whose call is not made: the Rust then returns without calling OpenGL. Else the
  Rust makes the call and passes the answers to `gl_shim_post_glReadPixels`, `gl_shim_post_glGetIntegerv`, `gl_shim_post_glGetString`
  (the recorder notes them); `gl_shim_pre_glGetString` gives a replay's answer back.
- So the witnesses did not move in this step: GlTrace (both writers) and the recorder are recorded by the same C++ in both hosts;
  what moved is only what happens after the record. PixTrace and the captures see the result.
- `RustHost` is read once (at the first OpenGL call; `host.cpp` reads the key at start-up) and kept in an atomic.
- `--retire host_gl` (`RUST_HOST_GL_RETIRED`, feature `retired_host_gl`): the `cpp_gl_shim_*` and `cpp_gr_opengl_set_pixel_format`
  are compiled out; the hooks, the recorder and the C++ trace writer stay (they are instruments, C++ until the switch); the Rust calls
  its own body only.

**Threads, re-entry:** OpenGL is called from the game thread only (as the recorder already assumes). No Rust state but two atomics
(the switch and the fault key); nothing is held across a call.

## Planted faults: `[Debug] RustGlFault=1..3`

Test only; in the Rust forwarding after the record, so GlTrace must stay identical while the pixels differ: 1 the blend function's
`GL_ONE_MINUS_SRC_ALPHA` destination factor passed as `GL_ONE`; 2 `GL_TEXTURE_ENV_MODE` `GL_MODULATE` passed as `GL_REPLACE`; 3
`GL_TEXTURE_MAG_FILTER` `GL_LINEAR` passed as `GL_NEAREST`. Under `RustHost=0` the key does nothing. Read through
`gl_shim_rs_fault()` (C++, `modern_ini_int`). The three are pure functions (`host_gl/pure.rs`) with a unit test.

## The difftest: `node tools/rust-host_gl-difftest.mjs`

`src/rust/pathfinding/src/host_gl/difftest.cpp` links the real `modern/gl_shims.cpp` (`RUST_HOST_GL`, the C++ GlTrace writer on) and
the Rust module compiled alone (`host_gl/difftest_root.rs`, rustc with windows-sys from a cargo build in `build/`). A hidden 128 x 96
window gets its pixel format from `gr_opengl_set_pixel_format` (so that is under test too) and a real OpenGL context. Each frame:
viewport, matrices, clear, then 20 to 80 random operations through the shims (state, blend factors, fog, textures with uploads, sub
uploads, filters, unpack alignment 1 and 4, texture environments, deletes, the second unit through the ARB pointers, vertex / colour /
texture coordinate arrays with `DrawArrays`, `DrawElements`, `ArrayElement`, immediate mode with `Color4ub(v)`, `Vertex2i`, `Vertex3f`,
`Recti`, `PushMatrix`, `DepthRange`, queries); every 7th frame a check-mode record of 12 operations and their replay (the replay's
differences must be 0 and the pixels read before and after it identical: a replay draws nothing). Each frame is read back through
`gl_shim_glReadPixels` and its hash written with the queries' answers and `gl_shim_clears`.

**Observed 2026-12-22** (2 seeds, 60 frames, the first run): pixel format 7, multitexture present; 58 and 53 frames with lit pixels;
`RustHost=0` twice identical (the driver is repeatable), `0` against `1` identical in the frame lines and in the C++ GlTrace files (14 KB
each); 8 replays per seed, 0 wrong; faults 1, 2, 3 caught by the pixels (frames 3, 13, 5), GlTrace unchanged by each, and under
`RustHost=0` the fault key changes nothing.

**Observed 2026-12-22, the default run** (6 seeds of 300 frames, on 9db02ca9): in each seed 285 to 295 frames with lit pixels, 42
replays and 0 wrong, `RustHost=0` twice identical and `0` against `1` identical in the frame lines and the C++ GlTrace (72 KB each); the
three faults caught at the same frames, GlTrace unchanged, `RustHost=0` unchanged. **Negative control** (not committed): with the Rust
shims making a replayed call too (`gl_shim_pre_*`'s answer ignored), seed 1 of 30 frames fails: one of its 4 replays changed the pixels
(`R 28 ... CHANGED`; the others replayed state only), so the test sees a replay that reaches OpenGL.

## Builds

**Observed 2026-12-22:** `--rust`, `--rust-check` and `--retire host_gl` (experimental, clang x64): `unresolved 0; multiply defined 0`
(the rehearsal: "retired host_gl: .text kept modern/gl_shims.cpp 38747, vsdk/gr_opengl.cpp 21233"; its objects define no `cpp_*`, but all 48
`gl_shim_pre_*`). The strict sweep of `vsdk/gr_opengl.cpp`: 50 matched, 0 lost (a first form, `int cpp_gr_opengl_set_pixel_format(HDC)` under
`#ifdef` after the address comment, lost 0x54f680: the sweep takes the first definition after the comment; now a name macro). With `--rust`: `llvm-nm`: `modern_gl_shims.obj`
defines `cpp_gl_shim_glBegin` and `gl_shim_pre_glBegin`, not `gl_shim_glBegin`; `vsdk_gr_opengl.obj` defines
`_Z30cpp_gr_opengl_set_pixel_formatP5HDC__` and calls the public name; the Rust library defines `gl_shim_glBegin`,
`gl_shim_glGetString` and `_Z26gr_opengl_set_pixel_formatP5HDC__`.

## In the game (game2's acceptance, R14 `game2/results/gl2-SUMMARY.txt`)

**Observed 2026-12-23** (9db02ca9; game2's builds: settled, `--rust`, `--rust-check`, each `unresolved 0`; OpenGL, the test folders'
borderless window; every trace on, `HostTrace` too), stage 1's 18 OpenGL scenarios (fog by console twice, lightmaps, `walk-masad`,
`writer-tex-formats`, two save and reload scenarios, level changes, fights, effects, the world map, menus, a cutscene, `levels48`):
- `RustHost=0` against `1` in the same `--rust` exe: **18 of 18 identical** in every instrument (state, PixTrace, GlTrace, GrTrace,
  screen, tables, files, globals, start-up lists, captures; the host trace apart from the focus lines, as in game2's smoke).
- settled against `--rust`: 16 of 18 identical; `writer-tex-formats` (state from frame 596, then pix, GL, Gr) and
  `writer-sound-level-change` (one PixTrace picture, 2:960, GL the same) differ. In both `RustHost=0` equals `1`, and `RustHost=0` runs
  the C++ shims, which are the settled build's: so the difference is not the forwarding's (Inferred). settled against `--rust-check`:
  the same two and `writer-fxs-snow-luminar` (state from 2103). **Run again** (game2, 00:47 to 00:51, kinds set, set2, rust, h0, check):
  set against set2, rust and check identical in all three, h0 against rust identical in two (in `writer-tex-formats` one run wrote no
  screen trace: "trace formats 4 / none"); so the first differences did not repeat: run-to-run (Observed), cause Unknown.
- The rehearsal (`--rust --retire host_gl`, game2's build, `unresolved 0`) against `--rust`: 16 of 18 identical (`levels48`: the known
  `pf_grid` table); `lights-spot-captures` and `tentacle-fight` differed in one frame (the screen trace's mouse at the epoch, one GL
  call more or less at frame 1). Run again (rust, rust2, ret, ret2): all 8 pairs identical (Observed): run-to-run.
- The faults (`walk-masad`, `game-lightmaps-walk`, `writer-2d-worldmap`): **9 of 9 caught** by PixTrace from the first picture
  (frame 60) and by the captures; GlTrace identical in 8 of 9. In `walk-masad` under fault 1 the state trace diverges at frame 3022 and
  GlTrace follows from 3021: a different picture changed what the game did later (Unknown how; faults 2 and 3 did not).

## Not here

- The check-mode recorder (`gls_*`) and both GlTrace writers: instruments, C++ until the switch (plan step 0 item 7).
- The OpenGL calls of the host itself (`modern/gamma.cpp`'s brightness pass, `modern/display.cpp`'s bars, captures, the real viewport
  and read-back, the swap): the display lane's. The `wgl*` calls, `DescribePixelFormat` and `SwapBuffers` of `gr_opengl.cpp`: game
  code of the back end (`gl_backend`, round 11), unchanged.
