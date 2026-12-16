# Module ca_mesh (Rust port round 5, 2026-12-15)

*Renumbered at the merge (2026-12-15): D27580 is now D27228, in DECISIONS.md; this page uses the new numbers ("to renumber at merge" below is the text as written).*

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

**C++ fix (D27228, round 5, ca_mesh, to renumber at merge; commit af6b1fb).** Under `MODERN_BUILD` only: the sums in the
binary's order and the stack values as doubles (`typedef double ca_x87`, as D27208 did). VC6 code unchanged: strict sweep
of the unit 9 matched, 0 lost (Observed, 2026-12-15). Effect: the clang builds' skinned and projected vertices now round as
the original's (last bits of the screen positions, the colours derived from them, and the back-face test of near-edge
triangles); nothing in the game state (Inferred: the buffers feed only drawing). **Not reached by the fix:**
`modern/vk_scene_mesh.cpp`, the Vulkan copy of the OpenGL back end (not this module's file): it keeps the old order,
so OpenGL and Vulkan now differ in the last bits. Shared change for the lead: apply D27228's OpenGL forms there. **Open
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
copy, so a dual call would see the first call's key; it byte-matches anyway, and its x87 semantics are what D27228 moved
the clang build to. Struck for the three back ends: they draw (Glide / Direct3D / OpenGL calls), lock the vertex buffer,
push and pop the light selection and the instance, so a second call is not side-effect free. Struck for the setters (byte
matches). No request.

## Port

As the 64-bit experimental build compiles the unit with D27228 (details in the head comment of ca_mesh.rs). All data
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

All 12 compiled functions ported (the nine `vector3` buffer initialisers and `ca_ramp_points`' initialiser are
compiler-generated and stay C++; nothing else left in C++). Calls: the game agent's preliminary reach.md of
2026-12-15 22:15 (40 scenarios, coverage build of 3dfb832, before D27228).

| Function | Addr | Check mode | Calls (40 scenarios) | Class |
|---|---|---|---|---|
| gr_load_reflection_map | 0x50b130 | trace-only (bm_load) | 40 (once at start-up) | (a) load only, (b) |
| ca_render_morph_vertices | 0x50b150 | compared, sampled | 217,628 (6 scenarios beyond load) | (a), (b) |
| ca_ramp_curve_eval | 0x50b450 | compared | never (no caller) | (b) |
| gr_glide_render_character_mesh | 0x50b4c0 | trace-only | never (Renderer=OpenGL) | (b) |
| gr_d3d_render_character_mesh | 0x50c130 | trace-only | never (Renderer=OpenGL) | (b) |
| gr_opengl_render_character_mesh (_gl) | 0x50cd00 | trace-only | 2,225,629 (40) | (a), (b) |
| ca_render_set_instance | 0x50d6c0 | compared | 2,461,700 (40) | (a), (b) |
| ca_render_set_mesh | 0x50d6e0 | compared | 3,220,408 (40) | (a), (b) |
| ca_render_mesh | 0x50d6f0 | trace-only | 2,225,629 (40) | (a), (b) |
| ca_render_has_mesh | 0x50d7b0 | compared | never (no caller) | (b) |
| ca_render_set_flags | 0x50d7c0 | compared | never (no caller) | (b) |
| ca_render_stub_ret | 0x50d7d0 | compared | never (no caller) | (b) |

Counts: 12 ported, 7 compared, 5 trace-only, 0 left in C++. Classes: (a) 6 (each also (b)), (b) only 6, (c) 0.

**Caveat on class (a) (Inferred from repro.cpp's hashes, docs/future/repeatable-runs.md):** the state trace hashes the
game state, not the render buffers, so an identical trace shows that the Rust renderer did not disturb the game
(`ca_render_mesh` writes the caller's light record, the morph search its cached key), not that it drew the same
vertices. The drawing is checked by the difftest (every work buffer, the vertex buffer and every draw call with the
vertices it hands over, byte by byte) and, in the game, by comparing captures: scenario `tools/repro/ca_mesh-captures.txt`
(queued for the game agent; inventory-shop's moves with five captures: characters skinned, the shop's and the
inventory's item meshes unskinned, a gold pile). The lead compares its pictures plain against `--rust`.

## Difftest (Observed, 2026-12-15)

`node tools/rust-ca_mesh-difftest.mjs [--rounds N] [--seed S]` and `--mutate all` (through the build lock). Random worlds:
1 to 3 sub-meshes of 1 to 300 vertices (one case in ten up to 1,990), up to 600 triangles with group bits and two-sided
flags, seams (`block4`), four bone weights summing 16, morph targets (0 to 5 per anim, 2 to 8 keys, cached keys,
zero-length anims), views in front and random, fog, tint, the vfx pass, Direct3D vertex-buffer positions near the
1,000 wrap, a light record with an appearance table and an alpha above 255, stale garbage in every buffer.
- 3,000 rounds x 12 functions, seed 1: **0 differences** (36 s); events (Rust): morph keys outside the array 3,462,
  zero-length morph anims 653, the others 0 (the generator keeps seams after their source and at most 600 triangles).
- **NaN sign (Observed, the first run):** 16 of 3,600 cases differed only in a NaN's sign in `ca_skin_positions[].y`
  (C++ 0x7fc00000, Rust 0xffc00000). clang's SLP vectoriser computes the screen y `1 - z * y` as `(-z) * y + 1` (packed
  with the x), which flips the sign of a NaN z (1 / 0 views). The sign of a NaN is not part of either side's semantics
  (LLVM also commutes products, which picks which NaN propagates), so the difftest compares floats by bits with every
  NaN equal, as rust_glue.h's `rg_feq` does. **Risk for check mode:** the snapshot comparison of
  `ca_render_morph_vertices` is byte-wise; a morph with two keys at the same time or a zero-length anim gives NaN
  vertices, whose sign could differ the same way (not seen in the difftest's 653 zero-length cases, which compared
  bitwise equal before the change).
- Mutants: **12 of 12 caught** (300 rounds each), among them D27228's two forms (each bone's y rounded to float in
  Glide and OpenGL, the morph blend factor rounded): 110 to 300 of 300 cases differ per mutant.

## Builds and checks (Observed, 2026-12-15)

- `cargo test --release` in src/rust/pathfinding: 135 passed (5 of them ca_mesh's).
- `--config experimental --compiler clang --arch x64 --rust`: unresolved 0, multiply defined 0, `.addr` written.
- `--rust-check`, plain x64 (both with the Vulkan SDK) and `--config fixed` (VC6): unresolved 0, multiply defined 0 each;
  `.addr` beside each 64-bit exe.
- Strict sweep of the unit (`VC6_STRICT=1 node tools/vc6-sweep.mjs --only unnamed_ca_mesh --check src/decomp/vc6-matches.txt`):
  9 matched, 0 lost (after D27228, and again at 22:37 with the rename windows).

## What the lead must run

1. Scenarios plain against `--rust` and `--rust-check` (any with characters on screen reach the OpenGL back end; the
   morph function: giant_salamanka-console, khosani-lab, evil_joseph-fight, lateboss-evil_urath,
   late_bosses-urath-console, ai-machival-cast-point). The traces should be identical: under `RUST_CA_MESH` the C++ is
   unchanged (no settlement in this module). The `rust ca_mesh:` lines: the setters and the morph function compared,
   0 differences expected; the events line (seam before, vertices past 2000, indices past, morph keys, morph vertex,
   morph length 0).
2. `tools/repro/ca_mesh-captures.txt` plain, `--rust` and `--rust-check`, and compare the five captures picture by
   picture (the trace cannot see the drawing).
3. **Shared changes (not made, files of other owners):** apply D27228's OpenGL forms to `modern/vk_scene_mesh.cpp` (the
   Vulkan copy of the OpenGL back end), or OpenGL and Vulkan differ in the last bits of the vertices; renumber D27228
   and add its entry to DECISIONS.md (text: the comment above `typedef ca_x87` in the unit and the pre-port check
   above).
4. Plain x64 changed with D27228 (rendering only, Inferred): a trace difference against a pre-D27228 plain build is not
   expected, a capture difference is (last-bit vertex positions).

## Times (from `date`, 2026-12-15)

Start 21:25:52. Pre-port check done and D27228 committed 21:39. First build of the Rust (cargo, the crate) 21:48.
Difftest 0 differences 22:10, mutants 12 of 12 22:13. The four link builds 22:16-22:34, the last sweep 22:37. End 22:40.
Code lines: C++ unit 766 (prep commit), Rust 1,169 non-comment lines (the mirrors and the three back ends written out),
glue 337.
