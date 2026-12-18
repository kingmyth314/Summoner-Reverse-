# scene_effects: round 10 notes (2026-12-18)

Module `scene_effects` (slot `RUST_SCENE_EFFECTS`): six units of Sum.exe that put effects onto the scene.

| Unit (`src/decomp/game/`) | What | Ported |
|---|---|---|
| `unnamed_shadows_0x4a37d0.cpp` | blob shadows, the obstacle debug lines, the draw-list ray test | 14 of 15 |
| `unnamed_shadow_table_0x487440.cpp` | shadows.tbl, the characters' shadows, the walk and ground decals | 7 of 7 |
| `unnamed_decals_0x4bbe80.cpp` | level decals, `s3d_geom_block` | 12 of 15 |
| `unnamed_projectors_0x4c0250.cpp` | projected records, the face marks | 9 of 11 |
| `unnamed_lamp_glow_0x4c0a40.cpp` | lamp glows | 7 of 7 |
| `unnamed_snow_0x4946a0.cpp` | snow | 12 of 12 |

Rust: `src/rust/pathfinding/src/scene_effects.rs` and `scene_effects/` (`layout.rs`, `decals.rs`, `snow.rs`). Glue:
`src/decomp/modern/rust_scene_effects.cpp`. Header: `src/decomp/include/engine/rust/scene_effects_rust.h`. Difftest:
`tools/rust-scene_effects-difftest.mjs` (harness `scene_effects/difftest.cpp`, crate root `scene_effects/difftest_root.rs`).

Claims are tagged **Observed** (read or run), **Inferred** (concluded, not run) or **Unknown**.

## Classification: what sees each function's result (read in `gr_trace.cpp`, `repeatable-runs.md`; Observed)

| Seen by | Functions |
|---|---|
| `GrTrace` only (46) | the shadow list, records, projection and drawing (8: `shadow_list_clear` .. `shadow_collect_for_lobj` with `shadow_transform_to_lobj`); the anchor, `shadow_draw_character`, `shadows_draw_characters`; the walk and ground decals (3); the ten decal functions; the nine projector functions; the seven glow functions; `snow_cell::reset`, `snow_stop`, `snow_render`; `obstacles_debug_render` and the three console commands, only when a console command is used |
| both traces (10) | `snow_cell_alloc`, `snow_cell_free`, `snow_cell::fill`, `fill_count`, `update`, `snow_start`, `snow_update` (they decide how many random numbers are drawn, and the state trace holds the rand state); `s3d_geom_block::read`, `clear`, `lobj_raycast_draw_lists` (ray hits: ground, picks, the camera) |
| the state trace only (2) | `vector2::nearly_equal`, `vector2::to_vector3` (path finding) |
| neither (3) | `frame_sleep_when_inactive` (sleeps), `pf_debug_search_step` (empty), `shadows_parse_table` (its table is read only with `[Fixes] ShadowSizes=1`): check mode and the difftest |

How a drawn vertex reaches a record: the shadows go through `gr_poly_*` (uv and alpha per vertex, view position), the decals
through `gr_poly` (uv, rgb, and alpha with attribute 8), glows and flakes through `gr_bitmap_3d`; all end in `tmapper`
records, which hold position, uv, rgb and alpha by the vertex flags. The face marks and the projected records are seen
only through the polygons they let through.

## Pre-port check

**Step 1.** Nine functions do not byte-match (the others do): `0x4a3890` obstacles_debug_render, `0x4a3ef0`
shadow_record_add, `0x4a4890` shadow_transform_to_lobj, `0x4a4bb0` lobj_raycast_draw_lists, `0x494ab0` snow_start, `0x4bbf10`
decal_build_clip_planes, `0x4bc6b0` decals_draw_for_lobj, `0x4c0250` projector_collect_lobj_faces, `0x4c0740`
to_lobj_space.

**Step 2, each read against the disassembly** (Observed, 2026-12-18): I compared the sequence of x87 instructions and calls
of our VC6 object with the original's, then read the five that differ by hand.
- **Same sequence:** obstacles_debug_render, lobj_raycast_draw_lists, decals_draw_for_lobj, snow_start.
- **shadow_record_add: a value difference, fixed** (commit eb2fe654, **D27701, round 10, scene_effects, to renumber at
  merge**). The original stores the x and y products of the sphere's centre and of the near point as floats before it adds
  the position (all three for the far point, through out-of-line `vector3` constructors); the source kept them
  unrounded. Written with the `vector3` operators, VC6 gives the original's pattern. It moves the centre and two planes' d
  by at most the last bit, **in the plain and the settled 64-bit build too**.
- **projector_collect_lobj_faces: read, left.** The original sums the first node distance z, y, x and the one in the
  face loop x, y, z; the source says x, y, z for both, VC6 emits z, y, x for both, and clang x, y, z. The order can
  only matter in the last bit of a 53-bit sum that is compared with the sphere's radius. Branches, the stack limit
  and the object list are the same.
- **decal_build_clip_planes: read, left** (D9805 covers it): VC6 expands one `len()` the original calls.
- **shadow_transform_to_lobj, to_lobj_space: read, left:** the differences are which inline members are called.
- 64-bit only, left as the owner decided for this kind (2026-12-17): values the original keeps on the x87 stack are
  rounded at their float locals (`h` in shadow_record_add, `f` in the door pose, `lu` in decal_build_clip_planes, pt.z in
  to_lobj_space, the node distance in projector_collect_lobj_faces).

**Step 3, undefined behaviour.**
- `shadows_parse_table` copies its stack record whole: `_unk40` and the bytes behind the name are never written.
  **Settled** to zero, under `RUST_SCENE_EFFECTS || SETTLE_UNINIT` (one settle site). Nothing reads those bytes.
- Vertices: `shadow_project_face`'s buffer and `decal_verts` are statics, so their unwritten fields hold the last polygon's
  values, not stack garbage; the back end does not read them (Inferred from `gr_poly_vertex` and the attribute flags).
- Kept as the original, through raw pointers: the 3-bit object count of a shadow record (K250: the eighth object lands
  behind the array of seven, the ninth starts again), a face-mark offset of -1, no bound on `lamp_glow_add`, a BSP deeper
  than 128. The Rust has no index check of its own on them.
- `snow_start` compares pointers cut to 32 bits (`(int)cp`); true for addresses below 2 GB. The Rust counts 225 cells.

**Step 4, dual calls: requested** in `R10\dual\requests.md` (all .bss state, no rand, no drawing): `0x4a3ef0` (checks
D27701), `0x4c0740`, `0x4c0250`, `0x4bbf10`, `0x4a4890`. Struck: `0x4bc6b0` and `0x4a3890` (they draw; D9806 already ran the
first), `0x494ab0` (rand, the original's state is on the heap), `0x4a4bb0` (writes the caller's stack records).

## Port

As the 64-bit experimental build compiles the units; the head comment of `scene_effects.rs` lists the rules.
- The per-face chains (`shadows_render` -> `shadow_transform_to_lobj`, `shadow_render_on_face` -> `shadow_project_face`;
  `lobj_project_records` -> the walk) call each other inside Rust. The vector members are private copies; the polygon
  tests, the vertex transform and the drawing are called by their C names.
- `projector_collect_lobj_faces`: the C++ repeats the node test for every face of a node. Nothing it reads changes between
  two faces, so the Rust tests once.
- No atomics; the counters are plain adds. The hottest function, `vector2::nearly_equal`, runs up to 90,743 times a scene
  (reach-r6.md), far below the per-vertex functions of the other lanes.
- **Hot C++ callers outside these units:** `nearly_equal` from `pathfinding.cpp` (30 million calls over the survey, in Rust
  since the search module), `test_bounds` only through the two collect functions.

## Function ledger

Compared in check mode (48): every function not named below. **No sampling** (N = 1).
Trace-only (13): `obstacles_debug_render`, `shadows_render`, `shadow_render_on_face`, `decals_draw_for_lobj`,
`lamp_glow_draw`, `snow_render` (they draw); `lamp_glow_load`, `snow_start` (load a bitmap), `s3d_geom_block::read` (memory and the
file); `frame_sleep_when_inactive` (sleeps); `cmd_obstacle_height_offset`, `cmd_snow`, `cmd_snow_render` (the console).

Left in C++ (6): the constructors `decal_record`, `projector_record`, `shadow_record`, `s3d_geom_block`, the destructor
`~s3d_geom_block`, and `~shadow_vertex_buffer` (empty). Not ported: none; every function has a caller.
The three functions with a `profile_label` are ported: its destructor is empty and the 64-bit build emits nothing for it
(as in ai_think.md).

Two forms are special. `shadow_project_face` returns a function-local static buffer: each side has its own, the wrapper
copies the C++'s into the Rust's first and compares all 32 vertices. `shadows_parse_table` runs the C++ first, then the Rust
on a second `TextFile`. Not covered by a snapshot: a character's bone cache (filled by the first side, the same value for
the second).

## Coverage

Reach: `reach-r6.md`, and this round's runs on the coverage build (the game agent's `.result` files, Observed).
- **(a) reached by a scenario: 60.** 55 in round 6's survey; new this round: `cmd_obstacle_height_offset`, `cmd_snow`,
  `cmd_snow_render` (`writer-console-snow`, console commands a player could type), `frame_sleep_when_inactive` and
  `pf_debug_search_step` (`writer-debug-flags`, through poked debug variables: a note, no player path).
- **(b) the difftest with a caught mutant: 1.** `lamp_glow_set` (its caller runs, its condition held in no scenario).
- **(c) unverified: none.**

Every one of the 61 also has its own mutant in the difftest. Scenario of this module:
`tools/repro/scene_effects-shadow-sizes.txt` (`[Fixes] ShadowSizes=1`, the branch every other scenario leaves off; it ran twice
identical on plain, Observed). `writer-fxs-palace-lamps` draws no lamp glow; `scene_effects-shadow-sizes`,
`writer-fxs-shadows-fire-v2` and `writer-vfx-obstacle-lines` do.

## Results

**Acceptance (Observed, the game agent, 2026-12-18, exes from ec6ad2c6):** nine scenarios (`walk-masad`, `combat-golems`,
`writer-fxs-shadows-fire-v2`, `writer-fxs-snow-luminar`, `writer-scene-lab-doors`, `scene_effects-shadow-sizes`,
`writer-console-snow`, `writer-vfx-obstacle-lines`, `writer-debug-flags`), settled against `--rust`: state trace, `GrTrace` and
the 41 captures identical. `--rust-check`: no `differs` line in 4,377,125 compared calls (the nine runs together).

**Planted faults:** `SCENE_EFFECTS_FAULT_UV` (the shadow texture shifted by 0.001): `GrTrace` differs in 3,982 of 4,801 frames of
`walk-masad` (kind `tmapper` only), the state trace does not. `SCENE_EFFECTS_FAULT_TABLE` (shadows.tbl's numbers x 1.01): the check
mode reports `shadows_parse_table`; with `--rust` every trace of `walk-masad` stays identical, as predicted, and
`scene_effects-shadow-sizes` shows it (1,200 of 1,201 frames, all four captures).

**Dual calls against Sum.exe (Observed, the game agent, 2026-12-18):** 0 differences in all five functions:
`shadow_record_add` (with D27701), `to_lobj_space`, `projector_collect_lobj_faces`, `decal_build_clip_planes`: 60 calls in each
of two sessions; `shadow_transform_to_lobj`: 60, 400 and 792, the last with doors swinging. So the different sum order in
`projector_collect_lobj_faces` did not show in these calls.

| Check | Result (Observed, 2026-12-18) |
|---|---|
| Strict sweep of the six units, after D27701 and the windows | 55 match, 0 lost |
| `cargo test --release` | 221 passed (the module is behind `cfg(not(test))`, as vfile.rs) |
| This branch's link builds | `--rust`, `--rust-check`, settled: unresolved 0, multiply defined 0 |
| Plain x64, `--config fixed`, the full sweep, the merged tree's builds | **not run on this branch:** by the game agent / the lead (the lead's request, 18:15) |
| Difftest and mutants | seeds 1-4, 300 rounds each: 0 differences in 1,064,762 comparisons, every function run; 61 of 61 mutants caught |

The difftest's first full run caught 60 of 61 mutants. The missed one (`|=` to `^=` on the face marks in
`projector_collect_lobj_faces`) showed only in the row of `lobj_project_records`, because the direct case always started
from cleared marks. It now starts from partly set ones.

## Size and times (Observed, from the clock)

1,590 C++ code lines (the whole units), 2,116 Rust code lines (layouts and shims included).

| Step | Time |
|---|---|
| Start | 16:51 |
| Pre-port check done, D27701 committed | 17:01 |
| Rust written | 17:11 |
| First `--rust` link | 17:25 |
| Difftest: first run with 0 differences | 17:56 |
| Difftest final, 61 of 61 mutants | 18:53 |

Most of the time after 17:15 was the build lock's queue (waits of 10 to 40 minutes a ticket).

## For the lead

- Renumber **D27701** and enter it in DECISIONS.md: it changes the plain, fixed and settled builds (last bit).
- Build the merged tree (plain, `--config fixed`, settled, `--rust`, `--rust-check`), the full sweep, and the speed.
- The two fault defines and `rust_scene_effects_test_depth` (for the difftest) stay in the glue; they do nothing by default.
- Open: the sum order of `projector_collect_lobj_faces` (0 differences in 120 dual calls; left).
