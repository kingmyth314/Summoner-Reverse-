# Rust port round 11: the module levelrender (the level drawing), 2026-12-19

Unit: `src/decomp/game/levelrender.cpp` (Sum.exe 0x48db30-0x492af0). Rust: `src/rust/pathfinding/src/levelrender.rs`; glue
`src/decomp/modern/rust_levelrender.cpp`; headers `src/decomp/include/engine/rust/levelrender_rust.h` and
`levelrender_record.h`; differential test `tools/rust-levelrender-difftest.mjs` with
`src/rust/pathfinding/src/levelrender/difftest.cpp`. Defines `RUST_LEVELRENDER` / `RUST_LEVELRENDER_CHECK`.

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**.

**Summary:** 11 of the unit's 13 functions ported, 7 compared in check mode, 4 not (the console commands, and an inline function
that the draw list's comparison covers). The Direct3D and Glide draw lists stay C++ (the plan). No C++ error found, no settle site.
**Not run in the game** (the game agent's runs are requested); the speed is not measured.

## Pre-port check (rust-port.md, "Before porting a module"; 15:47 to 16:12)

**Steps 1 and 2 (Observed).** Every function with a body that does not match byte for byte was compared with Sum.exe. The unit's
other `likely` / `unsure` tags are on empty static initialisers (`init_empty_*`: which object each belongs to).

| Function | Tag | How it was read | Finding |
|---|---|---|---|
| `levelrender_wave_lobj` 0x48de60 | likely | every instruction | the same operations in the same order |
| `levelrender_face_vertex_colors` 0x48f8c0 | likely | every instruction | the same |
| `levelrender_draw_list_opengl` 0x491500 | likely | every instruction | the same calls, constants, offsets, limits and float order |
| `levelrender_draw_list_glide` 0x48e6c0 | likely | float sequence only | the same operations; a few products with their operands swapped |
| `levelrender_draw_list_d3d` 0x48fdb0 | likely | float sequence only | the same |
| `levelrender_sum_point_lights` 0x48fbb0, `level_lights_setup` 0x48e520, the rest | exact | byte match | - |

The float sequences were also compared by a script for all five: the x87 instructions of Sum.exe against those of our VC6
listing, aligned. What is left over is spelling, copies kept on the x87 stack instead of reloaded, and swapped operands of a
product. The control flow of the Direct3D and Glide lists was **not** read: they stay C++ and no 64-bit scenario selects them.

**64-bit rounding spots, left as they are** (the owner's rule of 2026-12-17: last bits stay). The 64-bit build rounds these to
float; Sum.exe keeps them on the x87 stack. The C++ and the Rust do the same here, so no Rust test sees them:

| Where | Value kept unrounded in Sum.exe |
|---|---|
| draw list, lightmapped vertices | `1 / z` in both screen products (0x49197a). The plain path stores it (0x4924a9), as ours |
| draw list, plain vertices | the second `1 / z` in the texture coordinates (0x492548) |
| draw list, everywhere | the depth before its comparison with `Gr_3d_zmax`, the fog factor, `gr_scale_by_far_clip`'s result |
| `levelrender_wave_lobj` | the noise (`perlin_noise3`'s result in st0), one edge component in two of the three normals |
| `levelrender_sum_point_lights` | the light's factor `f` |

`modern/vk_scene_level.cpp` is a copy of the OpenGL list and rounds in the same places (Inferred from its macros).

**Step 3, undefined behaviour (Observed in the code).**
- **No never-written read that needs settling**: no settle site.
- Colour bytes of a lightmapped vertex are written only with point lights; without them a draw hands over what an earlier
  object left. Defined memory (.bss), the same on both sides.
- **The fan tables.** The path without a lightmap has no test for more than 8 corners, the other has one (`n > 8`).
  `levelrender_fan_tables[9]` would be the next variable. It cannot happen (Inferred): `gr_clip_polygon` never cuts against the plane
  "behind" (its loop ends before 0x20), so a triangle meets at most five planes and has at most 8 corners. The difftest saw 8 corners,
  never 9. The Rust reads the table raw, as the C++, and counts the event (`polygons past the fan tables` in the report).
- A lightmapped group whose first face has texture 0 would read `level_texture_bms[-1]`; raw on both sides.
- The arrays hold 4,000 vertices, 4,512 with the clipped corners, 9,000 indices, without bounds checks. The Rust uses raw pointers.

**Step 4, dual calls:** done by the game agent for `levelrender_wave_lobj` (285 calls) and `levelrender_face_vertex_colors` (1,000 calls),
which write only .bss: no difference (Observed, `R11\dual\results.md`). Struck for the three draw lists: they draw, and the OpenGL one changes the texture cache.

## The function ledger

| Function | Form | Coverage class |
|---|---|---|
| `cmd_time_mult` 0x48dc50, `cmd_space_mult` 0x48dd10, `cmd_small_mesh_threshold` 0x48ddd0 | ported, trace-only (they parse the console's input and print) | (a) `writer-wave-console` (the coverage run of 16:21), (b) |
| `levelrender_wave_lobj` 0x48de60 | ported, compared, every call | (a) `writer-tour-wolong2`, (b) |
| `levelrender_create_vertex_buffer` 0x48e470, `levelrender_free_d3d_vertex_buffer` 0x48e4f0 | ported, compared outside Direct3D (there they do nothing), trace-only with it | (a) for the test of the mode, (b) for the rest |
| `level_lights_setup` 0x48e520 | ported, compared by record and replay, every call | (a), (b) |
| `levelrender_depth` (inline, ours) | ported; compared inside the draw list | (a), (b) |
| `levelrender_face_vertex_colors` 0x48f8c0 | ported, compared, sampled | (a), (b) |
| `levelrender_sum_point_lights` 0x48fbb0 | ported, compared, sampled | (a), (b) |
| `levelrender_draw_list_opengl` 0x491500 | ported, compared by record and replay, sampled | (a), (b) |
| `levelrender_draw_list_glide`, `levelrender_draw_list_d3d` | left in C++ (the plan: those back ends are not carried over) | not applicable |
| static initialisers, empty exit handlers, the console command objects | the compiler's | not applicable |

Counts: 11 ported (7 compared, 4 not), 2 left in C++, 0 without a caller. Class (a) is the reach of `reach-r6.md`, pending this
round's runs. Class (c), unverified: none.

## Check mode: record and replay at the unit's edge

The draw list draws, binds textures and changes the graphics mode. So in `--rust-check` **the C++ runs first** with its real calls, each
noted by a wrapper (`lr_*` in the glue, put into the C++ body by the macros of `levelrender_record.h`). Then the arrays are put back, the Rust
runs, and its calls are compared with the notes, answered from them and **never made**. Last, both sides' arrays are
compared and the C++'s put back.

- Noted: `gr_opengl_set_mode`, `gr_opengl_tcache_set` (with the two scales it returns), the five client array and texture unit calls,
  `glDrawArrays`, `glDrawElements`, and the four light calls of `level_lights_setup`. A draw also notes a hash of every vertex it
  reads, at that moment: a batch that restarts at 0 overwrites them.
- The unit needs nothing of the recorder in `modern/gl_shims.cpp`. gl_backend's comparisons run inside as its own outermost calls.
- The snapshot: all work arrays, the three face vertices, the clip pool and its lists, and for a waving object the accumulators and
  the timer (about 650 KB), in .bss.
- **Two things moved to the glue** under `RUST_LEVELRENDER`: the draw list's two function-local arrays and the waving objects'
  function-local timer. Both sides must share them, or an unsampled call would leave the two sides with different old values.
- Sampling: the first 2,000 outermost calls of each, then one in 64 (`[Debug] RustLevelrenderCheckFirst`, `RustLevelrenderCheckEvery`).
- Nothing in the unit draws random numbers.

## Hot functions

- Inside the Rust draw list no call goes through an exported name. `gr_check_normal_facing` (4.1 billion calls in `reach-r6.md`),
  `gr_scale_by_far_clip` and `vector3::rotate` are written out in the module; gr3d's and vecquat's own counts drop accordingly.
- The per-vertex functions' calls are added up in locals and counted once per draw list. From outside (the Vulkan copy, the
  Direct3D and Glide lists) their counter is only set to 1.
- The view, the projection, the tint and the fog are read once per call: nothing the loops call writes them (Inferred from the callees).

## Traps

- With the far fade the clipped polygon's `sw` is overwritten while the fan is written out, and a later corner of the fan reads the
  changed value as its 1 / z (the original's behaviour, kept). Mutant `lm_far_fade_kept`.
- With point lights, an unclipped lightmapped corner takes its red in all three bytes (the original's slip, D5804).
- `min(1.0f, f * c)` is a macro: the product is compared and added in double. `float_max` is a function: its argument is rounded first.
- The second half of `levelrender_wave_lobj` fills accumulators that nothing reads; the Rust keeps it, because they are state.
  **No picture can show an error there**, only check mode and the difftest.

## Check results (Observed, 2026-12-19)

| Check | Result |
|---|---|
| `node tools/rust-levelrender-difftest.mjs --cases 3000`, seeds 1 to 3 (the plain unit against the Rust) | **0 differences** in 270,000 cases; per seed about 78,000 draws of 1.4 million vertices and 155,000 clipped polygons |
| `--check-wrapper --cases 1000` (the windows and the glue in check mode, every call compared) | 0 wrong results and 0 logged differences in 30,000 cases |
| `--check-wrapper --define LEVELRENDER_FAULT_DRAW`, `LEVELRENDER_FAULT_WAVE` | both reported by check mode (the draw fault as a differing `glDrawArrays` count, the wave fault in the wave's and the draw list's comparisons) |
| `--mutate all` (600 cases each) | **33 of 33 caught**; the weakest, about 1% of the cases: `lm_batch_limit`, `lm_over_8`, `pl_cap` |
| dual calls of our C++ (not the Rust) against `Sum-orig.exe` (the game agent, `R11\dual\results.md`) | `levelrender_wave_lobj` 285 calls (Wolong2), `levelrender_face_vertex_colors` 1,000 calls: no difference |
| `cargo test --release` | 248 passed (4 of them this module's) |
| strict sweep of the unit | 7 match, 5 differ (the five above), **0 lost** |
| `link-build --rust` | unresolved 0; multiply defined 0 (16:21, before the merge of the helper's commits) |

The difftest compares every work array and the whole log of world calls bit for bit (NaNs alike in float arrays); a draw logs each vertex it
reads. Two mutants of the first run were missed for faults of the test, not of the port: one changed nothing (`c >= 256`), and no
triangle had 8 corners, so a view with a triangle across all four sides and the far plane was added.

**Which check sees the waving object** (read in the code): `GrTrace` does not (it hashes the mesh before the draw list moves it); the state
trace does not; `GlTrace` does (it hashes the vertices of a draw), and so should `PixTrace` and captures when the object is in view (Inferred).
Under Vulkan the same public function runs, and only the pictures can tell.

## Planted faults (`link-build --define ...`)

| Define | What | Must be caught by |
|---|---|---|
| `LEVELRENDER_FAULT_DRAW` (easy) | one lightmapped draw in 64 loses its last triangle | `GlTrace`, `PixTrace`, captures, check mode; **not** `GrTrace`, not the state trace |
| `LEVELRENDER_FAULT_WAVE` (hard to see) | the waving objects' noise 2% too large | `GlTrace` and check mode on a level with a waving object; captures there if it is in view |

## What the lead must run

1. `R11\game\requests.md`, "levelrender".
2. The speed test of the merged tree: this unit's draw list is one of the hottest functions of the game.

## Code lines (non-blank, not `//` comments; Observed)

The C++ unit 1,456 before the windows (with the Direct3D and Glide lists); the Rust 1,108; the glue 669; the headers 133; the
difftest 655.

## Times (from the clock, 2026-12-19)

Start 15:47; end of the pre-port check 16:12 (beside the port: the OpenGL path was read before the Rust was written); first
build of the Rust 15:55; first difftest with 0 differences 16:03; link build 16:21; end 16:32. Waiting for the link build took most
of the time after 16:13.
