# Module ca_mesh (Rust port round 5, 2026-12-15)

Unit: `src/decomp/vsdk/unnamed_ca_mesh_0x50af80.cpp` (Sum.exe 0x50af80-0x50d9ab, 885 lines at the prep commit, 766 code
lines). Rust: `src/rust/pathfinding/src/ca_mesh.rs`. Glue: `src/decomp/modern/rust_ca_mesh.cpp`; header:
`src/decomp/include/engine/rust/ca_mesh_rust.h`. Difftest: `tools/rust-ca_mesh-difftest.mjs` with
`src/rust/pathfinding/src/ca_mesh/difftest.cpp`. Defines `RUST_CA_MESH` / `RUST_CA_MESH_CHECK`.

## What the unit is (Observed in the code, 2026-12-15)

The character **mesh renderer**, not part of the animation chain itself but its consumer. `character_instance::render`
(vsdk/unnamed_ca_render_0x520420.cpp) sets the character and instance (`ca_render_set_instance`), the mesh
(`ca_render_set_mesh`: the character's .vim or its shadow mesh) and calls `ca_render_mesh`, which scales the light record's
alpha by the fog and calls the back end of `gr_screen.mode`: Glide, Direct3D or OpenGL. Each back end skins every vertex
with the instance's `skin_matrices` (built by character_instance, round 3, from skeleton's keys, round 4), applies the
morph targets of the current anim (`ca_render_morph_vertices`, skeleton's `skeleton_morph` records), rotates into the
view, projects, lights (`lights_shade_vertices`), tints, and draws the visible triangles (and a tint pass and the vfx
environment pass). Item meshes (shop, inventory, items on the ground, crates) come through `ca_render_mesh` without an
instance: the bind pose, unskinned. In the 64-bit build the OpenGL back end is `gr_opengl_render_character_mesh_gl`, the
OpenGL side of modern/vk_dispatch.cpp; with `[Display] Renderer=Vulkan`, `modern/vk_scene_mesh.cpp` (a copy of the OpenGL
back end, not this unit) draws instead and calls only `ca_render_morph_vertices` here. The test folder runs OpenGL
(Observed in its summonerfix.ini). Glide and Direct3D are compiled into the 64-bit build and selectable through the
registry answer (`[Display] Renderer`), but no scenario uses them (Inferred from the ini).

## Pre-port check (rust-port.md "Before porting a module"; 21:25-21:39)

**Step 1, open functions (Observed).** Twelve compiled functions (the nine static initialisers and `ca_ramp_points`'
initialiser are compiler-generated and not ported). Nine byte-match (`vc6-matches.txt`); three do not, all `unsure`:
`gr_glide_render_character_mesh` 0x50b4c0, `gr_d3d_render_character_mesh` 0x50c130, `gr_opengl_render_character_mesh`
0x50cd00 (`tools/vc6-compare.mjs`: the frame size and register allocation from the first instructions). No `likely`.

**Step 2, read against the disassembly (Observed, `tools/asm.mjs fn`, our VC6 listing, an x87 sequence alignment, and the
clang x64 object).** Control flow, constants (0x580dec 0.0625, 0x580e04 0.75, 0x581ad0 786432, 0x581d38 1224, 0x57ef28
1000, 0x581d3c 2048, 0x57f030 the float 1/255, read from Sum.exe), struct offsets, call targets and the triangle and seam
logic agree with the source in all three back ends. The float order did not:
- **The bone transforms.** The binary sums each row in an order of its own per back end and per row (OpenGL: the
  position rows z, y, x; the normal's y and z rows x, z, y, its x row z, y, x; Glide: z, y, x everywhere; Direct3D: the
  position's y and z rows y, x, z, its x row y, z, x, the normal as OpenGL's), then the translation. The source is
  written x, y, z. VC6 reassociates (D504), so our VC6 build gives z, y, x for most rows; the clang build evaluates in
  source order. 
- **Values kept on the x87 stack.** Each bone's skinned y is used unrounded for the weighted sum (OpenGL 0x50d0fc,
  Glide 0x50b86f, Direct3D 0x50c5a3: `fmul st, st(1)` on the sum still on the stack); 1 / z is used unrounded for the
  screen x (0x50d2c9, 0x50ba5f, 0x50c799: `fst` then `fmul`); Glide's vfx alpha `vfx_render_alpha * 1/255` stays on
  the stack (0x50bfab) and uses the float constant; `ca_render_morph_vertices` (which byte-matches) keeps the frame, t
  and u on the stack (0x50b21c, 0x50b300) and loads the tick difference with an exact `fild`. The clang build rounded
  all of them to float.
- **The view rotations** of Glide and Direct3D sum z, x, y (and z, y, x for Glide's forward row) where the source
  has x, y, z; the OpenGL back end's source already has the binary's order.

**C++ fix (D27580, round 5, ca_mesh, to renumber at merge; commit af6b1fb).** Under `MODERN_BUILD` only: the sums in the
binary's order and the stack values as doubles (`typedef double ca_x87`, as D27208 did). VC6 code unchanged: strict sweep
of the unit 9 matched, 0 lost (Observed, 2026-12-15). Effect: the clang builds' skinned and projected vertices now round as
the original's (last bits of the screen positions, the colours derived from them, and the back-face test of near-edge
triangles); nothing in the game state (Inferred: the buffers feed only drawing). **Not reached by the fix:**
`modern/vk_scene_mesh.cpp`, the Vulkan copy of the OpenGL back end (not this module's file): it keeps the old order,
so OpenGL and Vulkan now differ in the last bits. Shared change for the lead: apply D27580's OpenGL forms there. **Open
(VC6 build only):** our VC6 build reassociates the OpenGL and Direct3D normal rows and reloads the rounded y, so the
VC6 (fixed, shipped-reference) build still differs from the binary there; the functions did not byte-match before and do
not now.

**Step 3, undefined behaviour (Observed in the code and the x64 assembly).**
- No uninitialised stack read: unlike skeleton's `get_root_rotation` and character_instance's `blend_bone_keys`, every
  local is written before it is read (`bone_pos` / `bone_nrm` per bone; OpenGL's `w` on both paths; Direct3D's
  `u_scale` / `v_scale` are only out-parameters of `gr_d3d_tcache_set`, never read; Glide sets them to 0). So no settlement
  is needed and both sides stay as plain.
- Stale reads of defined memory, the same on both sides (data stays C++'s): a seam copy (`block4` >= 0) copies the done
  flag and buffers of an earlier vertex, which may be from an earlier sub-mesh or mesh (`dup == 0` copies the vertex's
  own stale flag); a triangle index past the sub-mesh's vertices reads stale flags.
- Out-of-range accesses, done raw by both sides and counted as events in the Rust: a seam copy from before the arrays
  (`j - d < 0`), a sub-mesh with more than 2000 vertices (the buffers are 2000 or 4000), an index list past
  `ca_mesh_indices` (more than 666 visible triangles; in this build's layout the next variable is not the original's),
  a morph key outside its array (`keys[-1]`, `keys[num_keys]` from the cached-key search), a morph vertex past
  `ca_morph_vertices`, a morph anim with `end == start` (frame inf or NaN: `(int)` gives INT_MIN, the search falls to
  the fallback loop).

**Step 4, dual calls against the original.** Request to the lead: `ca_render_morph_vertices` 0x50b150 writes only
.bss (`ca_morph_vertices`) and the morph records' cached key (heap, `skeleton_morph::_unk08`), which `dualcall.c` does not
copy, so a dual call would see the first call's key; it byte-matches anyway, and its x87 semantics are what D27580 moved
the clang build to. Struck for the three back ends: they draw (Glide / Direct3D / OpenGL calls), lock the vertex buffer,
push and pop the light selection and the instance, so a second call is not side-effect free. Struck for the setters (byte
matches). No request.

## Port

As the 64-bit experimental build compiles the unit with D27580 (details in the head comment of ca_mesh.rs). All data
stays C++'s: the Rust reads and writes the unit's buffers and the gr globals through their (unmangled) symbols, and the
records at the 64-bit offsets asserted in ca_mesh_rust.h and the glue. Calls out through `ca_mesh_cb_*` shims (bm_load,
the bezier, vector3 rotate / unrotate / normalize, the 3D instance, the lights, the back ends' graphics calls, the
OpenGL dispatcher). `ca_render_mesh` calls the Rust Glide and Direct3D back ends directly and the OpenGL one through
`gr_opengl_render_character_mesh` (vk_dispatch: OpenGL or Vulkan), as the C++ does.

Traps (Observed): the bool fields of gr_screen are compared with 1 (clang's `cmp byte ptr [..], 1`); RGBA_MAKE shifts
an int alpha (`light->_unk08` above 255 loses its high bits); `(int)light->model_prefix << 6` takes the pointer's low
32 bits (the 64-bit `gr_light_desc` has it at +0x20); the PTR32 sub-mesh index wraps in 32 bits; the cached key is a
short.

## Check mode

Compared (7): `ca_render_morph_vertices` (snapshot: `ca_morph_vertices` and the current anim's morph records; the first
2,000 calls, then one in `[Debug] RustCaMeshMorphEvery`, default 16), `ca_ramp_curve_eval` (result), the four setters,
`ca_render_has_mesh`, `ca_render_stub_ret` (the render globals). Trace-only (5): `gr_load_reflection_map` (loads a
bitmap), the three back ends and `ca_render_mesh` (they draw, push / pop the light selection and the 3D instance, lock
the vertex buffer, and `ca_render_mesh` rewrites `light->_unk08`; none can run twice). The morph function's snapshot
covers everything it writes (it calls nothing). No ported function draws random numbers.

## Ledger

(filled in below)
