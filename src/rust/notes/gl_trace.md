# gl_trace: repeatable pixels, the OpenGL shims and their log (round 10, helper, 2026-12-18)

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**.

## Job 1: the same pixels in every run

Two causes, both older than the port:

1. **The animated textures' clock.** `bm_get_current_frame` picks a frame from the absolute value of
   `milliseconds_unpaused`, which counts from the program's start, menu included. The epoch (`experimental/repro.cpp`)
   now sets it to 0, its start value, under the repeatable-run keys only. The state trace prints it relative to the
   epoch, so it reads as before.
   **Observed:** the water was this too. The first test of the clock used `poke 257f08c 10000`, but `poke` writes one
   byte, so only the low byte was made equal. With all four bytes set, the difference on `walk-masad` fell from 12% of
   the pixels to 45 and 94 pixels.
   Why a reset and not a repeatable menu: the menu's length in frames depends on the wall clock; the other clocks are
   reset at the epoch as well.
2. **The font atlas.** `gr_font_create` allocates the atlas with `new uint16_t[]` and writes only the glyphs. The texels
   between them are heap bytes, and texture filtering mixes them into the right and bottom edge of a glyph: 38 to 94
   pixels, at most 6 levels, on the fading damage numbers. Settled to transparent under
   `#if defined(RUST_GR2D) || defined(SETTLE_UNINIT)`.

`GrTrace` did not see the first: it recorded an animated texture by name. It now adds the current frame, and for a level
object its groups' textures. **Observed:** with the clock set apart by hand at frame 1 of `walk-masad`, the new trace
differs at that frame and names the call (`page_in` of `ftn.vbm`, frame 1 against 28). It cannot see the second, which is below the calls it records; `GlTrace` does.

**Observed** (one folder, `walk-masad` at frames 300, 1,209, 2,400, 3,600, 4,500 and `writer-spells-summon-console` at 305, 800,
1,300, 1,800, 2,300; a command given late runs at the next free frame, the same one in every run):

| Runs | Result |
|---|---|
| the clock fix alone: settled four times, `--rust` once, the first run after copying the exe included | 8 of 10 captures byte-identical; the walk at 3,600 and 4,500 differed between most pairs, settled pairs included (the atlas) |
| both fixes: settled twice, `--rust` once, the first run after the copy included | all 10 captures byte-identical |
| state traces, settled against `--rust`: `combat-golems`, `fx-firewall-areas`, `mainmenu-screen`, `undead-rider`, `writer-saveload-playmenu-v3` (two epochs) | identical (before the atlas fix) |
| without the repro keys | the clock went on from 0x8f4 to 0x964 over the load; no epoch line in experimental.log |
| with them | `repro: epoch 1 (seed 12345, tickers 1 / 18784, animation clock 18783 -> 0)` |

Two sessions of one agent must not use the same exe name, even in different folders: `agent.mjs stop` ends the game by
name. An `undead-rider` run was lost that way and repeated under a name of its own.

## Job 2: the shims and GlTrace

- `modern/gl_shims.cpp`, `include/modern/gl_shims.h`: one C function per OpenGL call of `vsdk/gr_opengl.cpp`,
  `game/levelrender.cpp` and `vsdk/unnamed_ca_mesh_0x50af80.cpp` (48 entry points, the two multitexture pointers
  included), in the 64-bit builds. Each unit defines `GL_SHIM_UNIT` and includes the header last; its calls are then
  macros. The bodies are unchanged. `modern/rust_ca_mesh.cpp` (the round 5 glue, which draws for the Rust) has the same include.
- `glViewport` and `glReadPixels` still reach `modern_gl_viewport` and `modern_gl_read_pixels`, now from inside the shims.
- The log: docs/tools.md, "The OpenGL call hash"; what each call contributes is at the top of `gl_shims.cpp`.
- `tools/rust-ca_mesh-difftest.mjs` links the glue without `gl_shims.cpp`: the header holds a stand-in for it.

**Observed** 2026-12-18:
- Before the atlas fix, `GlTrace` differed between two settled runs from frame 1, in an upload, while `GrTrace` was
  identical. After it, two settled runs, and settled against `--rust`, are identical in every frame of both scenarios.
- **Planted fault** (not committed): one bit of the second level of every filtered texture, after `gl_build_mipmaps`.
  Caught at frame 1: the 76 uploads that differ are all level 1, and the draws that use them follow. `GrTrace` of the same
  `walk-masad` run is identical.
- `Renderer=Vulkan` starts and plays the summon scenario; the log then has 0 calls a frame.
- The strict sweep of the units touched: 0 lost (83 matched). Plain, settled, `--rust`, `--rust-check`, 32-bit clang and
  `--config fixed` link with unresolved 0. The mesh difftest: 0 differences.

### A GrTrace record that differs between sessions (Observed 2026-12-18)

On the summon scenario `GrTrace` is identical within a session (settled twice, `--rust`) but not between sessions with
other `#ini` lines: a `mesh` record, first at frame 1,440. The captures at frames 1,800 and 2,300 are byte-identical
across those sessions, so it is not drawn. The recorder hashed `times[anim]` for any index below 100, while
`alloc_buffers` sets only the character's own animations. With the index bounded, two of the `#ini` sets that had
differed are identical, and so are OpenGL and Vulkan, which had differed too (**Observed**, one session). That the unset
entries were the cause is **Inferred**: a dump of frame 1,440 before the change happened to show no difference.

### A crash of the log itself, fixed (2026-12-18)

`GlTrace=1` ended the game on `writer-lights-lab-fight` after frame 227 and on `lights-spot-captures` after frame 2,699, at
its level change, on the settled, `--rust` and `--rust-check` builds alike (the game agent's finding). The fault was the
log's, not the game's or the driver's: with the table changed and nothing else, both scenes run to the end. The log kept its textures in a
`std::unordered_map`, and the game replaces the global `operator new` with one that allocates from the current mempool
(`vsdk/memory.cpp`). A texture first bound while a pool was current got its node inside that pool, and the node
was gone when the pool was emptied. The table is now an array from `realloc`, indexed by the OpenGL name.

**Observed** 2026-12-18:
- The old table with a probe (not committed) crashed at the same frames, 227 and 2,699, after placing 9 and 7 nodes in game
  mempools at frame 1. Which pools they were is **Unknown**; that their emptying caused the crash is **Inferred** from this and
  from the fix.
- With the new table, settled twice and `--rust` once, in one folder, are identical in every frame of the log and of the
  state trace: both scenes to their ends (4,300 and 7,200 frames, the second with a level change), `writer-sound-level-change`
  and `writer-saveload-playmenu-v3` (two epochs each, a load from the menu and a reload).

A `GlTrace=1` run made before this fix took memory from the game's pools: do not use one to judge stale-memory questions.

**For any code in `modern/`:** no `new` and no C++ container for something that outlives a call. It lands in the game's
current pool, and it also moves what the game allocates next. `gl_shims.cpp` was the only file in `modern/` or
`experimental/` that used such a container (a search, 2026-12-18).

### What GlTrace does not see

- **Places that reach OpenGL without a shim** (Observed, a search of `src/decomp` and `src/rust`, 2026-12-18):

  | Where | What |
  |---|---|
  | `modern/gamma.cpp` | the brightness pass over the finished frame (`shader_init`, `shader_pass`) and the speed badge |
  | `modern/display.cpp` | the bars beside the picture (`clear_rect`), captures (`save_frame`), and the real `glViewport` / `glReadPixels` behind the two shims |
  | `vsdk/gr.cpp` | one `glFinish` in `gr_finish` |
  | `vsdk/gr_opengl.cpp` | `wgl*`, the pixel format calls, `SwapBuffers`; `gluLookAt` / `gluPerspective` in a function without a caller |
  | `experimental/display.cpp` | the swap interval (`wglSwapIntervalEXT`) |

  No Rust source calls OpenGL itself: the character mesh draws through its glue.
- The answers of `glReadPixels`, `glGetIntegerv` and `glGetString`: only the call is recorded.
- The driver: the same calls can still give other pixels on another machine (Inferred). The captures stay the check there.
- The Vulkan renderer: it makes none of these calls.
- A texture coordinate array is left out while its unit has no texture on, because `gr_opengl_tmapper` leaves the
  coordinates of untextured vertices unset.

## Job 3: what a stream refill writes

`DsTrace` now also hashes exactly the bytes each ACM refill copies into the sound buffer: the converter's count, taken
from the `acmStreamConvert` between a thread's `Lock` and `Unlock`, as one running hash per stream in blocks of 16 KiB
(`b wrt` lines). A PCM refill reads straight into the buffer through `mmioRead`, whose blocks were there already.

**Observed** on `walk-masad` (`--no-results`): two settled runs, and settled against `--rust`, identical;
`SNDSTREAM_PLANT_FAULT_ACM` differs in 4 streams, and is not seen when the `b wrt` lines are taken out. On the summon
scenario the data is identical, but the order of two channels' volume calls differs between two settled runs as well
(the same class as in ds_trace.md, real-time answers; Inferred).

## The recorder: check mode for the drawing units (round 11, helper, 2026-12-19)

`modern/gl_shims.cpp` records and replays, as `ds_shims.cpp` does for the sound. The C++ side runs first, its calls made and
recorded; then the Rust side runs, and each of its calls is matched to the next record and answered from it. None of the Rust
side's calls reaches OpenGL or `GlTrace`. The interface is in `include/modern/gl_shims.h`.

**Rules**
- A call is compared by name, by its value arguments (floats by their bits, every NaN alike) and by the data it reads: an
  upload's pixels, a draw's indexes and the bytes of the enabled arrays for the vertices it reads. Never a pointer.
- A texture coordinate array is left out while its unit has no texture on, as in the log.
- A draw counts the bound textures by their OpenGL names, not by content: in the replay the C++ side's uploads have already
  happened. The uploads are compared themselves.
- Answers: `glGetIntegerv`, `glReadPixels` (the bytes) and `glGetString` (the pointer), from the record.
- The arrays and the bound textures may have been set before the comparison. So the shims follow them from the program's start in
  every build that checks a drawing module; the replay works on a copy taken at `gl_shim_rec_begin`.
- Nesting: a begin inside a comparison only counts. `gl_shim_suspend` / `_resume` put a record aside, 8 deep, with room for a
  comparison inside. What the suspended calls left behind is noted in the record, and the replay takes it over at that place.
- `GrTrace` records nothing during a replay, so a Rust side that calls the dispatcher is not counted twice.

**Limits**
- Vulkan has no recorder. A compared function that reaches `vk_dispatch.cpp` by a public name would act twice under
  `Renderer=Vulkan`; such calls are recorded one level up, in the glue.
- At most 65,536 calls a comparison; the rest is counted only, and `gl_shim_replay_end` says so.
- A difference names the call, its first six values and its place, not the vertex.

## The Rust writer (round 14 stage 1, gl, 2026-12-22)

`src/rust/pathfinding/src/gl_trace.rs` (define `RUST_GL_TRACE`, cargo feature `gl_trace`, both set by `--rust`, `--rust-check` and
`--retire`) is the trace half of `modern/gl_shims.cpp`: what each call contributes (`glt_*`), the texture numbering, the followed
array and unit state, the C lines and `gl_trace_frame`'s per-frame line. The C++ writer is unchanged and stays the reference.

**How it is fed.** `[Debug] RustTraces` (helper_a's switch, `modern_rust_traces()`) is read in `glt_init`: 0 the C++ writer
only (as before; the Rust is never called), 1 the Rust writer only, 2 both. Under 1 and 2 each shim, after the C++ record,
calls the Rust export of the same entry (`rs_gl_trace_<name>`, with the shim's arguments) when the call reaches OpenGL, that is
when the check-mode recorder is not replaying (`gls_m != 2`). A replay's calls are not made and work on a copy of the state, and
the C++ log skips them too (`glt_rec` needs `gls_m != 2`; an upload's numbering and `DeleteTextures`' clearing are skipped in a
replay as well), so the Rust writer, which follows only the real state, sees exactly the calls the C++ log sees.
`gl_trace_frame` calls `rs_gl_trace_frame` first. Under 2 the Rust file is the C++ one with `.rs` before the extension
(`agent\gltrace.rs.txt`; `glue::trace_path_rs`); the log line is `gl trace (Rust): <path>`.

**What is still C++ in this lane** (glue `modern/rust_gl_trace.cpp`, compiled in every 64-bit build so the library always
links): the host's settings, folder and log (`modern_ini_int`, `modern_ini_str`, `modern_dir`, `modern_log`, `modern_host`),
and the repeatable runs' `exp_repro_frame` / `exp_repro_epochs` (read through two accessors, so the Rust does not depend on
which side defines them). The file goes through the C runtime (`fopen("w")`, `setvbuf` 1 MiB, `fwrite`, `fflush` each frame),
so its text-mode line ends are the C++ writer's. All numbers are printed in Rust, `%.9g` and `%g` included (`fmt_g`: core's
exact digits, C99's choice between the two styles, the UCRT's `inf`, `nan`, `-nan(ind)` and `nan(snan)`).

**The difftest** `node tools/rust-gl_trace-difftest.mjs` (`src/rust/pathfinding/src/gl_trace/difftest.cpp`): the real
`gl_shims.cpp` with `RUST_GL_TRACE` and the Rust module (rustc alone) on random calls of all 48 entry points, opengl32.dll with
no context (every call a no-op). Random arrays of floats with any bits (NaNs, infinities, denormals), unpack alignments 1 to 8 and
bad values, texture names up to 6,000 (the table's growth), deletes of unbound names, epochs, `GlTraceLast`, C lines, relative and
absolute `GlTraceFile`s, and check-mode comparisons (record, replay, suspend inside a replay) in the middle of the calls. Checks:
the printer against `_snprintf` on doubles; per seed `RustTraces=2` byte-identical pair; `RustTraces=0` against `1` (two runs)
identical; each planted fault caught.

**Observed 2026-12-22** (2 seeds, 1,500 frames, 100,000 doubles; the first run of the test): the printer 0 differences in
200,080 numbers; both seeds identical (1,078,966 bytes with 12,867 C lines and three epochs; 293,513 bytes); 0 against 1
identical; faults 1, 2 and 3 caught at the first frame line they touch. The default run (8 seeds of 3,000 frames, 752 to 842
check-mode comparisons each, 1 to 10 epochs, `GlTraceLast` in two, C lines in four with up to 49,089 lines; 400,000 doubles):
all identical, the printer 0 differences in 800,080 numbers, the three faults caught. **Negative control** (not committed): with
the replay test taken out of the C++ shims (`GLT_RS` calling the Rust in a replay too), both seeds of a short run differ at
the first frame, in the dual pair and between `RustTraces=0` and `1`: the test sees the recorder's replays.

**In the game, Observed 2026-12-22** (the game agent, code g1 = 1c714469, under OpenGL, `R14\game\results\gl-SUMMARY.txt`):
- 18 scenarios (fog by console twice, lightmaps (multitexture), `walk-masad`, `writer-tex-formats`, two save and reload scenarios
  (the thumbnail's `glReadPixels`), level changes (`writer-sound-level-change`, `lights-spot-captures`, `levels48`,
  `characters-levels`), fights, effects, the world map, menus, a cutscene): settled against `--rust` identical in every trace
  (`levels48`: the known `pf_grid` table difference), and in the `--rust` run with `RustTraces=2` `gltrace.txt` and
  `gltrace.rs.txt` byte-identical in 18 of 18.
- With C lines (`GlTraceDumpFrom=1`, `GlTraceDumpTo=400`) on `writer-console-snow` and `game-lightmaps-walk`: identical (201 MB and
  83 MB, 3.2 million C lines, the `%.9g` of `Ortho`, `Fogf`, `Fogfv`, `ClearDepth`, `DepthRange` and the `%g` of the draws' first
  vertex among them). 34 of the 48 entry points appear in those frames; not in them: `AlphaFunc`, `CullFace`, `GetIntegerv` and
  `GetString` (called at start-up, before the first epoch: followed, not recorded), `ReadBuffer` / `ReadPixels` (save thumbnails),
  `Begin`, `Color4ubv`, `Vertex2i`, `Vertex3f`, `End` (the line drawing), `TexSubImage2D` (a dirty texture's update), and
  `ArrayElement` and `PushMatrix`, which have no caller in the game (`gl_set_vertex_arrays`, `gr_opengl_setup_view`; Observed in
  `vsdk/gr_opengl.cpp`). Those are covered by the difftest; in the game only through the F lines' hashes. Four more dual runs
  (`writer-saveload-playmenu-v3`, `writer-2d-worldmap`, `screens-journal`, `writer-tex-formats`) identical; in the save
  scenario 8 frames carry query calls, up to 2 a frame (`ReadBuffer` and `ReadPixels` of the thumbnail; Inferred from the kind
  counts, the F lines do not name calls).
- Faults 1, 2 and 3 caught in each of the three scenarios they ran on (fault 2 on the lightmaps walk too: that level sets the fog colour).

**Planted faults** `[Debug] RustGlTraceFault=1..3` (the Rust writer only, test only): 1 the pixel hash of an upload starts
from a wrong seed (every frame with an upload); 2 `Fogfv` leaves out the fog colour's alpha (frames that set the fog colour:
fog scenarios); 3 the F lines' frame number one too high (every frame).

### What stage 2's gl lane ports (Inferred from the file, 2026-12-22)

- The 47 forwarding shims and `gl_shim_glGetString` (generated from `GL_SHIM_VOID_ENTRIES` in `include/modern/gl_shims.h`),
  with `call_glViewport` / `call_glReadPixels` (through `modern_gl_viewport` / `modern_gl_read_pixels`, the display lane's),
  `call_glGetIntegerv` and `gl_shim_clears` (read by `modern/pix_trace.cpp`); the OpenGL 1.1 functions through `windows-sys`, the
  two ARB pointers as now (`gl_active_texture_arb`, set by `gl_init_multitexture`). The C names stay (`host-cnames.md`).
- `gr_opengl_set_pixel_format` (29 instructions, `vsdk/gr_opengl.cpp`).
- Then the Rust shims call `rs_gl_trace_<name>` directly; the dual mode keeps working only while the C++ shims exist behind
  `RustHost=0`. The trace's dependence on the recorder is one test (`gls_m != 2`): the Rust shims need the same "is this call
  replayed" answer from the C++ recorder (`gl_shim_mode()`), which stays C++ until the switch (plan, step 0 item 7).
- At the switch: the glue `modern/rust_gl_trace.cpp` (settings, log, the repro counters) and the CRT file calls.
- **Done in stage 2 (gl2, 2026-12-22): [gl_host.md](gl_host.md).** One change from the list above: the Rust shims do not call
  `rs_gl_trace_<name>` themselves; they call the C++ `gl_shim_pre_<name>`, which records for both writers and the recorder as the C++
  shim does, so the dual mode works in both hosts and GlTrace stays a witness that did not move.
