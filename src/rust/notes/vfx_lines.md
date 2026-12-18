# vfx_lines: round 10 notes (2026-12-18)

Module `vfx_lines` (slot `RUST_VFX_LINES`): the data side of the effect files and the 3D drawing helpers.
- `src/decomp/vsdk/unnamed_vfx_channel_0x55b440.cpp`: the key channels, the force states;
- `src/decomp/vsdk/unnamed_vfx_dummy_0x55fc70.cpp`: the dummies;
- `src/decomp/vsdk/unnamed_vfx_material_0x564d70.cpp`: materials, texture layers, tags, the effect camera;
- `src/decomp/vsdk/unnamed_gr_line_0x53e520.cpp`: 3D lines, `gr_poly`, camera-facing quads, line quads.

Code lines (non-blank, not a `//` line): 1,111 C++ in the four units at e13592e0, 1,089 Rust.

Rust: `src/rust/pathfinding/src/vfx_lines.rs`. Glue: `src/decomp/modern/rust_vfx_lines.cpp`. Header:
`src/decomp/include/engine/rust/vfx_lines_rust.h`. Difftest: `tools/rust-vfx_lines-difftest.mjs`.

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**.

## What sees the results (read in `gr_trace.cpp`, 2026-12-18; Observed unless tagged)

| Functions | `GrTrace` | State trace | What checks them |
|---|---|---|---|
| the 11 of `gr_line` but the console command | yes: `tmapper`, `line_3d` (vertices, colour, texture) | no | `GrTrace`, difftest |
| `cmd_use_buffered_alpha_polys` | only when typed (the order of the polygons) | no | the new scenario, difftest |
| channels, forces, dummies, curves | yes, through positions, sizes and colours of the polygons | no field of their own; a tag's position can place a game object (Inferred) | check mode, `GrTrace`, difftest |
| `vfx_camera_desc::get_transform` | yes: the view of every later record | the camera, if recorded (Inferred) | check mode, `GrTrace`, difftest |
| the relocations | yes, through everything read afterwards | no | check mode, difftest |
| the two bitmap loaders | the texture's name | no | `GrTrace`, difftest |
| **`get_frame_bitmap`, `get_frame_bitmap_frac`** | **only the texture's name, not the frame they choose** | no | **check mode, difftest, captures, `GlTrace`** |

The last row is the blind spot: `bm_get_filename` gives an animation frame its header's name, so a wrong frame hashes
the same. No function is proposed for round 11.

## Pre-port check (rust-port.md, "Before porting a module")

**Step 1.** 54 of the 59 functions match byte for byte. Not matching: `0x55bc00` `vfx_channel::eval`, `0x53edd0`
`gr_bitmap_3d_oriented_quad`, and three unreferenced stubs (`0x564ef0`, `0x5653e0`, `0x5653f0`).

**Step 2, read against the disassembly** (Observed). `vfx_channel::eval`: the same tests, masks (14-bit frame, 16-bit
cursor) and results in every branch; only registers and block layout differ. `gr_bitmap_3d_oriented_quad`: the same
order of float operations, the same constants. The three stubs zero six dwords, zero two dwords, and return: as written.

**One confirmed error, in the 64-bit build only: D27610 (to renumber at the merge), commit b8152285.** In
`get_frame_bitmap` and the three curve samplers the binary multiplies by the **float** constants 1/15 (0x581e68,
0x3d888889) and 1/255 (0x57f030, 0x3b808081), and `get_frame_bitmap` keeps the frame rate unrounded on the x87 stack
(0x564dc8-0x564de1). clang (`-ffp-eval-method=double`) folded both constants in double and rounded the rate. The double
1/15 is below 1/15 and the float above it, so at exact multiples of a frame the product fell just below the whole number
and the animation showed **the frame before**: 18,915 of 194,616 sampled times (9.7%; Observed, a model of both
computations, the x87 in 53-bit precision). The curves differed in the last bit in 83% of a million samples; as a byte
(x 255, truncated) in 95. The same class as D27225 / D27226 / D27230. VC6 is unchanged: 0 lost.
*The plain, settled and `--rust` builds all change*, so captures of animated effects differ from builds before it.

**Left as they are (Inferred, last-bit only, 64-bit build):**
- the quad's four products (`height * sa` ...): the binary spills two of them to floats, clang keeps all in double;
- `quaternion::unpack_short4` (`quaternion.h`, not this lane's file): 1/16383 folded in double where the binary has the
  float 0x581d78 (as `vfx.rs` already does). The Rust follows the C++ here; a fix must change both modules.

**Step 3, values never written:** none reaches a reader, so **no settle site**. The four functions that build vertices on
the stack leave `sx`, `sy`, `sw` (written by `gr_project_vertex` before use), `u2`, `v2`, `r`, `g`, `b`, `a` (read only with
their `_unk1a` bit, which is set to 1) unset. `gr_line_quad_3d` is always buffered, and `gr_poly_vertex` then copies only
the clip codes and the position, which `gr_rotate_vertex` writes. `gr_bitmap_3d*`'s centre vertex leaves `_unk1a` unset;
nothing reads it. The Rust starts all of them at zero. One exception in a function not ported: `gr_draw_sphere` and
`gr_draw_arrow_3d` leave `_unk1a` unset, and `GrTrace` hashes it in `line_3d` (script editor only).

**Step 4, dual calls:** `0x55bc00` against the original in the game: 60 of 60 compared calls the same (Observed by the
game agent, 2026-12-18, `02-iron-golem`, a summon and walls of fire; the C++ as at e13592e0, unchanged since). Struck for `0x53edd0` (it draws) and the three
stubs (never called).

## The scope ledger

| Functions | State | Class |
|---|---|---|
| `fx_rec4c::clear`, `update`, `get_transform`; `vfx_force_desc::relocate`, `get_channel64/70/7c/88/94`; `vfx_node::get_pos`, `get_orient`; `vfx_quat_channel::eval`, `relocate`; `vfx_vec_channel::relocate`; `vfx_node_header::relocate` (15) | check mode, every call | a + b |
| `vfx_vec_channel::eval`; `vfx_channel::eval` (2) | check mode, sampled: one call in 7; one in 17 | a + b |
| `fx_rec2c::reset`, `update`; `vfx_dummy_desc::relocate` (3) | check mode | a + b |
| `vfx_tex_layer::get_frame_bitmap`, `get_frame_bitmap_frac`, `relocate`; `vfx_material::eval_curve34/44/48`, `relocate`; `vfx_base_tag::relocate`; `vfx_camera_desc::get_transform`, `relocate` (10) | check mode | a + b |
| `vfx_material::load_bitmaps`, `vfx_tex_layer::load_bitmap` (2) | trace-only (`bm_load`) | a + b |
| `gr_set_use_buffered_alpha_polys` (1) | check mode | a + b |
| `gr_clip_and_project_poly` (1) | check mode, one call in 7 | a + b |
| `gr_line_3d`, `gr_line_3d_world`, `gr_poly`, `gr_bitmap_3d_projected`, `gr_bitmap_3d_oriented_quad`, `gr_bitmap_3d`, `gr_bitmap_3d_oriented`, `gr_line_quad_3d` (8) | trace-only (they draw) | a + b |
| `cmd_use_buffered_alpha_polys` (1) | trace-only (the console) | a (`vfx_lines-buffered-console`, 4 calls on the coverage build, 17:16) + b |
| `vfx_material::vfx_material`, `vfx_channel::vfx_channel` (2) | left in C++: constructors, no caller | - |
| `vfx_material::reset`, `vfx_channel::clear` (2) | not ported: called only by those two constructors | - |
| `vfx_zero_record18`, `vfx_stub_564f10`, `vfx_ptr_pair`, `vfx_stub_5653f0` (4) | not ported: no reference | - |
| `gr_poly_project_to_screen`, `gr_bitmap_3d_oriented_quad_facing`, `gr_line_3d_points`, `gr_draw_arrow_3d_points`, `gr_draw_axes_3d` (5) | not ported: no caller | - |
| `gr_draw_arrow_3d_between` (1) | not ported: its only caller is `gr_draw_axes_3d` | - |
| `gr_draw_sphere` (1) | not ported: the script editor, and `lights_debug_draw`, which has no caller | - |
| `gr_draw_arrow_3d` (1) | not ported: the script editor only | - |

43 ported (32 compared, 11 trace-only), 16 not ported (2 constructors, 14 for scope). Every scope reason was checked by
reading the callers. Class (a) means reached by a scenario on the C++ build (`reach-r6.md`); it stands once the `--rust`
runs are identical. Class (c): none.

The script editor's two wire shapes must come with the script editor (round 12).

## The port

- **Float rules** (the head comment of `vfx_lines.rs`): f64 inside an expression, f32 at stores, arguments and returns.
- **Left out on purpose** (each writes only a local of the original): the three matrix calls at the end of
  `fx_rec2c::update` (the original's bug: the bone's rotation is computed and then overwritten), the split and rebuild of
  the bone matrix into the same twelve floats, and the call of the empty `gr_noop_507d20`.
- **The original's bugs kept:** the `!flags & 1` slip of both projected quads; `gr_clip_and_project_poly` returns 0 for a
  vertex behind the viewer without freeing the temporary vertices.
- **The back-end switch** of `gr_line_3d` is one C++ shim (`vfx_lines_cb_back_line_3d`). The 64-bit build always takes
  `GR_OPENGL`, where `vk_dispatch.cpp` picks OpenGL or Vulkan; the Direct3D and Glide cases stay C++ and unreachable.
- **No index checks**: key data, curves and the 25-entry clip lists are raw pointers, so a bad file or a polygon of too
  many vertices does what the C++ does. No counter was needed.
- **Window device:** only the class is renamed, for every member, because most bodies call another class's `eval` or
  `relocate`; the reference class declares the same name and hides the public one.

### Hot functions (calls over round 6's scenarios)

`vfx_channel::eval` 863 million, `gr_clip_and_project_poly` 149 million, `vfx_vec_channel::eval` 122 million,
`get_frame_bitmap` 116 million, `eval_curve44` 112 million, `eval_curve48` 69 million, `gr_bitmap_3d` 57 million,
`gr_bitmap_3d_projected` 48 million, `gr_poly` 47 million, `get_frame_bitmap_frac` 45 million.
- Inside the module the calls are Rust to Rust: `vec_eval`, `quat_eval`, the force channels, `gr_bitmap_3d` down to
  `gr_poly`. The counters are plain adds at the exports only.
- **Calls that gained a hop** (C++ callers outside the module, which lost nothing inlined: the units were separate
  objects before): the COMDAT accessors of `vfx.h` (`sample`, `eval_fixed12`, the emitter's `eval_channel_*`, the uv
  channels) into `vfx_channel::eval`, reached from `vfx.rs` through its own `vfx_cb_ch_eval` shim; `gr_poly` into
  `gr_poly_vertex` / `uv` / `rgb` / `alpha` (the module gr3d); the quads into `gr_code_vertex`, `gr_project_vertex`,
  `gr_rotate_vertex` (gr3d). If the speed limit is missed here, the first two are the place to look: one direct
  Rust call from `vfx.rs` and one from this module to gr3d would remove the hops.

## Check mode

Rust first, the saved state back, then the C++, whose state and result the game keeps. Snapshots: the record, the
descriptor with its channels (their cursor caches), the out-parameters. `gr_clip_and_project_poly`: the Rust works on a
copy of the pointer list (how much room the caller's has is not known); the vertices, the temporary vertices and both
clip lists are saved. Not covered: the bone cache `compute_bone_matrix` fills on the first side, as in `vfx`.
Sampling is by count: `vfx_channel::eval` 17 (a prime, so that x, y, z and w all get compared), `vfx_vec_channel::eval`
and `gr_clip_and_project_poly` 7. The factor-of-three limit on `walk-masad` was not measured (Unknown; rule: no timing).

## Difftest

`node tools/rust-vfx_lines-difftest.mjs [--rounds N] [--seed S]`, `--mutate all`. Real vector, matrix, quaternion,
clip and polygon-buffer units; stand-ins for the projection, the back end, bitmaps, bones and the console. Compared
functions run through the glue with every call compared; the 11 others directly, the whole world and the log of back-end
calls compared. One drawing call in ten starts with a full polygon buffer, so `gr_poly_begin` flushes.

Results (Observed, 2026-12-18): three runs of 20,000 rounds (seeds 1, 2, 3): 0 differences in all 43 rows,
20,000 to 320,000 cases per function and seed. Mutants (400 rounds): 43 of 43 caught.

**What it found:** the shims called `sin` and `cos`; clang compiles `(float)sin(angle)` of a float to `sinf`, and 4 of
8,000 quads differed in the last bit. The shims now hold the C++'s own expression.
**The first mutant run caught 41 of 43** and showed two gaps in the test, not in the port: the sort key of a buffered
polygon was in no compared value (the recorded bytes are now compared), and no polygon was clipped away wholly at a corner
of the view (such vertices are now made). Then 43 of 43. The `frame_bitmap` mutant is the error D27610 fixed.
**What it would not have found but reading did:** `gr_poly` must read the colour and texture *after* `gr_poly_begin`,
which can flush and leave others behind (the full-buffer cases were added for it).

## Checks

All Observed, 2026-12-18:
- `cargo test --release`: 224 passed (3 of this module).
- Links, "unresolved 0; multiply defined 0": x64 `--rust` (before the font fix 4d8f97b4 was merged), `--rust-check`,
  `--config fixed` (VC6); plain x64: by the lead at the merge. No settled build: no settle site.
- Strict sweep of the four units after the windows: 54 match, 0 lost.
- The units' text outside the windows is unchanged since the D27610 commit (the window lines stripped and compared).
- The game was not run by the porter. The acceptance runs had not come back when this was written (Unknown).

## For the lead

- Renumber D27610 (DECISIONS.md entry to write). It changes the plain build: rebuild plain, settled and `--rust` from the
  same tree before comparing captures.
- Acceptance (requested in `R10\game\requests.md`): `combat-golems`, `fx-firewall-areas`, `lateboss-titus`,
  `writer-gameplay-console` (the only scenario kind with 3D lines), `vfx_lines-buffered-console`.
- Planted faults (defines, in the glue): `VFX_LINES_FAULT_QUAD` (`--rust`; camera-facing quads 0.1% too large):
  `GrTrace` must differ. `VFX_LINES_FAULT_FRAME` (an animated texture shows its next frame): `--rust-check` must log
  `frame_bitmap differs`; with `--rust`, `GrTrace` is expected to stay identical and the captures (and `GlTrace`) to differ.
- Compare captures settled against `--rust`, with the helper's font fix 4d8f97b4 in both. Two plain runs of
  `vfx_lines-buffered-console` differed in 6 of 7 captures (game agent, 17:16, before that fix; the cause there is Inferred).

## Times (Observed, from the clock)

Start 16:51. D27610 found and committed, Rust written: 17:03. First difftest build 17:08. 0 differences, committed:
17:13. The mutants, the test's gaps closed: 17:31. The
rest was the build lock's queue (up to 24 minutes a turn): the VC6 build ended 17:57.
