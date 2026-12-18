# Rust port round 10: the module gr3d (3D projection, clipping and polygons), 2026-12-18

Five units, one lane, because they call each other per vertex: `vsdk/unnamed_gr_3d_0x50d9b0.cpp` (the 3D view state),
`unnamed_clip_0x5590b0.cpp` (the polygon and line clipper, the bounding box helpers), `unnamed_poly_clip_0x5519c0.cpp`
(polygons against planes), `unnamed_poly_split_0x55f110.cpp` (polygons cut along texture sections) and
`unnamed_gr_poly_0x5450c0.cpp` (the polygon builder and its command buffer). Rust: `src/rust/pathfinding/src/gr3d.rs`;
glue `src/decomp/modern/rust_gr3d.cpp`; header `src/decomp/include/engine/rust/gr3d_rust.h` (one table of all
functions); differential test `tools/rust-gr3d-difftest.mjs` with `src/rust/pathfinding/src/gr3d/difftest.cpp`.

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**.

**Summary (Observed, 2026-12-18):** 65 of the 93 functions ported, 60 of them compared in check mode (sampled) and 5
trace-only. The pre-port check found no error in the C++ and no never-written read; it lists ten groups of 64-bit rounding
spots, left as they are. Out of the game: 0 differences in 3,900,000 cases, and a mutant of every ported function caught
(65 of 65). **Not run in the game yet** (the game agent's runs are requested). The speed is not measured.

## Pre-port check (rust-port.md, "Before porting a module")

**Steps 1 and 2 (Observed: the tags, `vc6-matches.txt`, `tools/asm.mjs fn`).** 93 functions: 87 match byte for byte,
6 differ. No `unsure` function with a body. Each of the six was read instruction by instruction, the float order included:

| Function | Finding |
|---|---|
| `gr_setup_3d` 0x50dec0 | the same operations in the same order; no behavioural difference |
| `gr_project_vertex` 0x50ea50 | the same |
| `gr_classify_sphere_view` 0x5594f0 | the same (differs on NaN input only: the binary's `z + r <= 0` test is also taken by a NaN); no caller |
| `polygon_clip_2d` 0x5519f0 | the same; no caller |
| `gr_poly_split_sections_draw` 0x55f110 | the same, list code included |
| `gr_poly_split_edge_vertex` 0x55f900 | the same |

The `likely` COMDATs (`gr_clip_plane::set_from_points`, `set_from_normal`, `plane::transform`) were read too: no
difference. **No C++ fix was needed.**

**64-bit rounding spots, left as they are.** The 64-bit build rounds a `float` local at its assignment; Sum.exe keeps
some of them on the x87 stack. These are last-bit differences between the 64-bit build and Sum.exe, the same in the C++ and
the Rust, so no Rust test sees them. Read in the listings (Observed); whether any is visible in the game is Unknown:

| Function | Value kept unrounded in Sum.exe |
|---|---|
| `gr_setup_3d` | the field of view in radians (0x50df5f), `s = depth scale / zfar` (0x50e092) |
| `gr_get_view_fov`, `gr_fov_to_vertical` | the angle (0x50e5a0, 0x50e5e0), and in the second the tangent |
| `gr_offset_point_depth` | the new z and its ratio (0x50ea00) |
| `gr_project_vertex` | `1 / z` in both products (0x50ea87 is `fst`), the clamped y (0x50eb1d) |
| `gr_screen_to_world_ray` | `dir.x` before its scaling (0x50ebf8) |
| `gr_set_far_clip` | the distance in `1 / d` (0x50e7de) |
| `gr_clip_edge` | `t` (0x5590e0) |
| `gr_poly_clip_edge` | the z difference at the far plane (0x545ac0; its `t` is stored) |
| `polygon_clip_to_plane` | `-in[next] . normal` (0x551d8b) |
| every `plane::distance_to_point` and `vector3::dot` result | returned in st0, unrounded |

Owner, 2026-12-17: such spots stay as they are unless a game difference is traced to one. The brief says the same
("port what the 64-bit build compiles"). Reported to the lead.

**Step 3, undefined behaviour (Observed in the code):**
- No never-written read: **no settle site**. `gr_poly_buffer_flush` builds its vertices on the stack and sets only codes,
  position and flags; `gr_project_vertex` sets sx, sy and sw before they are read, `gr_tmapper_multipass` sets `_unk1a`
  and whatever its passes use. `u2` / `v2` are read only in a multitexture mode, and those modes are used by the level
  drawing alone (grep of the four modes), never through `gr_poly_*`.
- Fixed arrays without a bound: the instance stack (5), the temporary vertices (64), the clip pool (64), the pass slots (4),
  `gr_poly_vertices` (32). The Rust indexes them by raw pointer, as the C++.
- Stack arrays without a bound, made larger in the Rust so that an overlong polygon cannot leave them (the C++ would
  overwrite its own stack): the two lists of `gr_poly_end` (32 there, 80 here), the vertices of `gr_poly_buffer_flush`
  (25, 40), the scratch polygon of `polygon_clip_to_planes` (32, 64). No difference below the C++'s bounds.
- **A latent overflow of the original.** `gr_poly_split_sections_draw` can cut a polygon 31 times and takes two pool
  vertices per cut, on top of those the clipper took, so it can ask for more than the pool's 64. The difftest's first inputs
  did that and the plain C++ crashed in `gr_poly_alloc_clip_vertex` (Observed, 2026-12-18, out of the game). It needs a
  bitmap larger than the card's limit, so no scenario reaches it. The Rust has the same flaw; the test now keeps to few sections.

**Step 4 (dual calls):** requested for `gr_project_vertex` and `gr_setup_3d` (`R10\dual\requests.md`). Struck for the other
four non-matching functions: two have no caller, and the two of the split unit run only with a bitmap larger than the
card's texture limit.

## What sees each function (read in `gr_trace.cpp` and the callers, 2026-12-18)

| Functions | `GrTrace` | State trace | Otherwise |
|---|---|---|---|
| `gr_setup_3d`, `gr_setup_frustum`, `gr_set_far_clip`, `gr_start_instance`, `gr_stop_instance` | yes: the view in each `level` record (position, matrix, projection, far clip); the light frame and the frustum planes only through what they cull and colour | no | check mode (not `gr_setup_3d`) |
| `gr_rotate_vertex`, `gr_rotate_vertices`, `gr_code_vertex`, `gr_project_vertex`, `gr_offset_point_depth`, `gr_vector_scaled_z`, `gr_clip_*` (5), all `gr_poly_*` (24) | yes: vertex positions, uvs, colours and passes of the `tmapper` and `line_3d` records | no | check mode |
| `polygon_clip_to_plane(s)`, `polygon_touches_planes`, `plane_classify_point` | yes: the decal and shadow polygons | no | check mode |
| `sort_by_float_key`, `float_key_less` | yes: the order of the effect mesh faces | no | check mode |
| `gr_cull_sphere`, `gr_cull_bounding_box`, `bbox_get_corner`, `bbox_corner_indices_from_normal` | yes: what is drawn at all | the sphere: yes (ai.cpp, living_entity.cpp and objects.cpp use it; Inferred) | check mode |
| `gr_get_eye`, `gr_get_view_fov`, `gr_screen_to_world_ray`, `gr_fov_to_vertical` | partly | yes: the world mouse (Inferred) | check mode |
| `bbox_from_points`, `bbox_expand_by_vector`, `matrix43_compose` | no | yes: the swept collision boxes, a summon's position (Inferred) | check mode |
| `gr_light_desc::reset` | yes: the `mesh` record's light description | no | check mode |
| **`gr_check_normal_facing`** | **only for effect meshes.** The level and character mesh calls are hashed at their start; the faces they drop are inside | no | check mode, `GlTrace`, captures |
| **`gr_scale_by_far_clip`** | hardly: the fades inside the level call, the fog range inside the back end | no | check mode, `GlTrace`, captures |
| `gr_poly_split_sections_draw`, `_at_tex_line`, `_edge_vertex`, `float_strictly_between`, `gr_project_size` | never run | no | difftest only |

## The function ledger

**Ported, compared in check mode (60)** and **ported, trace-only (5):** `gr_setup_3d`, `gr_poly_end`,
`gr_poly_clip_and_draw`, `gr_poly_buffer_flush`, `gr_poly_split_sections_draw` call the back end, and a buffered
`gr_poly_begin` that finds the buffer full runs the C++ alone (it flushes). All 65 names: `GR3D_FUNCTIONS` in
`gr3d_rust.h`.

**Left in C++ (5):** the console commands `cmd_far_min`, `cmd_far_max`, `cmd_zmult`, `cmd_zmax` (`process_command` can
longjmp, `sprintf` is variadic; round 1's rule) and the constructor `gr_light_desc::gr_light_desc` (it calls `reset`, which
is ported).

**Not ported (23; the reasons of `reach-r6.md` confirmed by grep of the source and the Rust):**

| Function | Reason |
|---|---|
| `gr_code_point`, `gr_rotate_delta_vec`, `gr_plane_faces_viewer`, `gr_get_normal_facing_dot`, `gr_get_frustum_planes`, `gr_cull_bounding_box_transformed`, `gr_save_3d_state`, `gr_restore_3d_state` | no caller in the source |
| `gr_light_record::reset`, `gr_light_record::read` | no caller. *Corrects reach-r6.md*, which says "a caller runs": its name scan met other classes' `read` and `reset` |
| `gr_classify_sphere_view`, `bbox_from_segment`, `bbox_overlap`, `bbox_add_point`, `bbox_union`, `bbox_silhouette_corners`, `bbox_straddles_plane`, `bbox_transform` | no caller |
| `polygon_clip_2d`, `polygon_any_point_in_front`, `sphere_intersects_plane_volume`, `sphere_inside_plane_volume` | no caller |
| `gr_poly_get_section` | called by the Direct3D and Glide back ends only, which are not carried over |

**Corrections to the brief (Observed):** `unnamed_poly_split` does have a caller: `gr_poly_clip_and_draw` calls
`gr_poly_split_sections_draw` when a bitmap is larger than the back end's limit, 2048 in both back ends. No scenario has
such a bitmap; whether a texture pack does is Unknown. So its four functions are ported. `gr_project_size` has a caller,
`gr_draw_sphere` (the script editor and a light debug drawing), and is ported because it is one line.

**Coverage classes:** (a), 60 functions, reached by scenarios (`reach-r6.md`; pending the game agent's runs); (b), 5: the
four of the split unit and `gr_project_size`, each with a caught mutant; (c), none. Every function of class (a) has a
caught mutant as well.

## Hot functions

- **Inside Rust** no function of the module goes through an exported name, and the few vector3 and matrix members the units
  call (`rotated`, `unrotated`, `unrotate`, `normalize`, `vector3_perp`, the two matrix products) are written out in
  `gr3d.rs`. In the plain build `rotated` is a call into the vector unit from `gr_rotate_vertex` and
  `gr_rotate_vertices`. The vecquat and matrix modules therefore count fewer calls than before.
- **Each public C++ name is one `jmp`** to its Rust export (Observed in the assembly).
- **Counters:** functions called more than a million times a run are not counted in `--rust`; their counter is set to 1 at
  the first call, so the `NOT CALLED` line stays true. The others count one plain add per call.
- **C++ callers outside the lane that lose nothing by inlining** (they called another unit before, too), with the calls over
  the 108 scenarios (reach-r6.md): `gr_check_normal_facing` 4.1 billion (levelrender, the character mesh, the effect
  meshes), `plane_classify_point` 2.5 billion (now all inside Rust), `gr_code_vertex` 0.87 billion, `gr_project_vertex`
  0.85 billion, `gr_poly_vertex` and `gr_poly_uv` 0.55 billion each, `gr_cull_sphere` 0.50 billion,
  `polygon_touches_planes` 0.42 billion. If the speed limit is missed, `gr_check_normal_facing` is the first suspect; a
  facing test over a whole face list in one Rust call would need a change in the callers (round 11's units).
- Not measured here (the machine is shared).

## Check mode

- A compared call lists every byte it can write (`snap_*` in the glue), runs the Rust, writes the bytes back, runs the
  C++, and compares the bytes and the result. Nothing outside the module runs inside a comparison except
  `bm_get_dimensions`, which only reads.
- **Sampling:** the first 2,000 outermost calls of each function, then one in **N = 64** (`[Debug] RustGr3dCheckFirst`,
  `RustGr3dCheckEvery`). A run makes about 130 million calls of the module (Inferred from reach-r6.md), so about 2 million
  are compared. The time a `--rust-check` run takes is Unknown until the game agent runs it.
- The trace-only bodies call the public names, so the clipping inside `gr_poly_end` is compared.

## Traps

- **Folded roundings.** clang compares the unrounded double with 2^-150 for `> 0.0f`, 0x3ffffffff0000000 for `>= 2.0f` and
  0x3f70624defffffff for `> 0.004f`. They are the float comparison of the rounded value, not new constants (`ls_wolong.md`).
- **`unrotated` and `unrotate` add in different orders** (D15200); `gr_start_instance` uses the first, `matrix43_compose`
  and `gr_screen_to_world_ray` the second.
- **`atanf` or `atan`:** `gr_fov_to_vertical` calls `atanf` on its float argument and `atan` on the double expression.
- **`gr_clip_plane` is a class and a function.** The module header must not include the clip unit's header, or the class
  needs its `class` tag in the 3D unit.
- `gr_poly_rgb` keeps the original's slip (D5012): with the tint on, red takes the green result.

## Check results (Observed, 2026-12-18)

| Check | Result |
|---|---|
| `node tools/rust-gr3d-difftest.mjs --cases 20000`, seeds 1 to 3 (the plain units against the Rust) | **0 differences** in 3,900,000 cases (65 functions) |
| `--check-wrapper` (the units with the windows, the glue comparing every call) | 0 wrong results in 195,000 cases; the glue compared 3,439,683 calls and logged 0 differences |
| `--mutate` (one change per function, 5,000 cases each) | **65 of 65 caught** |
| `cargo test --release` | 226 passed (5 of them this module's) |
| `link-build` x64: `--rust` | unresolved 0; multiply defined 0 |
| `link-build` x64 `--rust-check` and plain, and `--config fixed` (VC6) | linked (the fixed build: unresolved 0; multiply defined 0). These builds are from 17:48, before the NaN change of the check glue (18:35); the final link builds are the game agent's and the lead's |
| strict sweep of the five units | 87 match, 6 differ (the six above), **0 lost** |

The test compares bit for bit, the content of every draw included (the stand-in for `gr_tmapper_multipass` logs the
vertices, pass values and passes). The weakest mutant was `gr_offset_point_depth`'s (0.004 against 0.005): 4 of 5,000
cases.

**Test findings, not port errors:** the first inputs overflowed the clip pool in the C++ (above), then again through
stale uvs of a sectioned pass that was not enabled; both are kept out of the inputs now. The first wrapper run logged 563
NaN sign differences (now forgiven in the glue) and 1,319 false ones from the test's own log of the bitmap lookup (fixed).

## Code lines (non-blank, not `//` comments; Observed)

The five C++ units 1,977 before the windows; the Rust 1,974 (tests included); the glue 431, its header 149; the difftest
about 880.

## Times (Observed, from the clock)

Start 16:51; end of the pre-port check 17:02; first build of the Rust 17:10; glue built 17:16; first difftest run 17:29
(61 of 65 functions with 0 differences, the other four stopped by the test's own inputs); the link builds done 17:48;
end 18:45. Waiting for the build lock took most of the time after 17:20.

## What the lead must run

1. The runs in `R10\game\requests.md`: settled against `--rust` (state trace, `GrTrace`, captures), `--rust-check`, and the
   two planted faults (`--define GR3D_FAULT_PROJECT`: `GrTrace` must catch it; `--define GR3D_FAULT_FACING`: check mode,
   `GlTrace` and the captures must).
2. The speed of `--rust` against plain.
3. After a merge: `node tools/rust-gr3d-difftest.mjs` (and `--mutate all`).

Shared files to update at the merge: `docs/tools.md` (the difftest), `AGENTS.md` (`RUST_GR3D`), and the two `[Debug]` keys
`RustGr3dCheckFirst` / `RustGr3dCheckEvery`.

## Open risks

- **Speed (Unknown):** `gr_check_normal_facing` runs about 38 million times a scenario, each through one more jump than in
  the plain build.
- Check mode forgives two NaNs that differ in the sign alone (the compilers write 1 - k * y in two ways; only NaNs or
  0 / 0 give it). Other NaN differences in memory would be logged.
- The module writes out vector and matrix arithmetic that the vecquat and matrix modules also hold. A later change of that
  arithmetic must be made in both.
