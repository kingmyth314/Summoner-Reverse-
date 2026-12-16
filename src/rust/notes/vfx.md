# vfx: round 5 notes (2026-12-15)

*Renumbered at the merge (2026-12-15): D27213 is now D27229, in DECISIONS.md; this page uses the new numbers ("to renumber at merge" below is the text as written).*

Module `vfx` (slot `RUST_VFX`): the particle systems, three vsdk\geom objects of Sum.exe:
`src/decomp/vsdk/unnamed_vfx_0x536950.cpp` (the vfx object: instances, tags, the effect camera, the render state;
0x536950-0x538647), `src/decomp/vsdk/unnamed_vfx_emitter_0x55ff00.cpp` (the particle emitters; 0x55ff00-0x562a2b) and
`src/decomp/vsdk/unnamed_vfx_mesh_0x562a30.cpp` (the mesh instances; 0x562a30-0x564d62). Rust:
`src/rust/pathfinding/src/vfx.rs`. Glue: `src/decomp/modern/rust_vfx.cpp`. Header:
`src/decomp/include/engine/rust/vfx_rust.h`. Difftest: `tools/rust-vfx-difftest.mjs` (harness
`src/rust/pathfinding/src/vfx/difftest.cpp`, crate root `src/rust/pathfinding/src/vfx/difftest_root.rs`).

Code lines (non-blank, not a `//` comment, at 3dfb832): 800 + 653 + 528 = 1,981 C++; 45 of the 48 functions ported
(about 1,880 of the code lines: render_d3d is not); vfx.rs has about 3,000 code lines (mirrors, shims and the three
units).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (step 0) | 21:25 |
| Pre-port check done, C++ fix committed (6bd57f2) | 21:31 |
| Rust written, first `cargo build` of the module | 21:57 |
| Difftest first built | 22:05 |
| Difftest 0 differences (30 rounds) | 22:22 |
| Builds --rust / --rust-check / plain / fixed and the sweep done | 22:52 |
| Difftest 3 x 300 rounds 0 differences, 45 of 45 mutants | 22:55 |
| End (the last commit) | 22:53 |

The build lock's queue cost about 25 minutes of waiting in all (Observed in `R5\locks\log.txt`: waits of 32 to 219 s
per grant).

## Pre-port check (rust-port.md "Before porting a module")

**Step 1: the open functions.** Tagged `likely` or `unsure`: 3 + 7 + 4 (vfx: init_nodes, process, and the
gr_vertex_pool initialiser; emitter: get_fade, spawn, init_particle, move_particles, get_transform, render_d3d (unsure),
render; mesh: render_mesh (unsure), update_frame, and two COMDAT accessors). Not byte-matching (vc6-matches.txt):
`0x536a70` init_nodes, `0x536fb0` process; `0x5626b0` get_fade, `0x55ff30` spawn, `0x5601f0` init_particle,
`0x560a00` move_particles, `0x5612b0` get_transform, `0x561900` render_d3d, `0x561ec0` render; `0x562f60`
render_mesh, `0x563a40` update_frame. Everything else in the three units matches.

**Step 2: read against the disassembly** (Observed, 2026-12-15). For each of the 11 non-matching functions I compared
the sequence of x87 instructions and calls of our VC6 listing (`tools/vc6-compare.mjs --keep`) with the original's
(`tools/asm.mjs fn`), operand kinds normalised (a scratch script, not committed). Ten have the same sequence
(differences are registers, scheduling and stack slots, as their comments say; `fiadd` against `fild` + `faddp` in
init_particle is the same value). One did not:

- **render_mesh (0x562f60): a confirmed error, fixed (D27229, round 5, vfx, to renumber at merge; commit 6bd57f2).**
  The second pass called `gr_poly_begin(level, *(int *)&sort->key, 0, 0, 0)`: the key's bits converted to a float
  (an extra `fild`). The binary pushes the key's dword (0x563481: `mov eax, [edx]; push eax`), i.e. the float itself.
  gr_poly_begin stores z in the poly buffer for buffered (level) meshes, and `gr_poly_buffer_flush` sorts the buffered
  polygons by it, largest first; with the bits as an int converted (about 1e9 for a positive key) every level-mesh
  face sorted before every other buffered polygon (Inferred from the code: a draw-order error in the decompilation's
  builds, all of them; not run). Strict sweep after the fix: 5,618 match (unchanged).

Left as they are (64-bit build only, draw only, Inferred): the inline accessors `get_fade_in` / `get_fade_out` return a
float rounded at the return in the 64-bit build, where the original keeps `byte * (1/255)` unrounded on the x87 stack
for the division that follows (get_fade, a particle's size fade). At most one unit in the last place of a drawn size.

**Step 3: undefined behaviour of the original** (Inferred from the code; settled where a port must choose):
- `get_node_world_transform`: `delta` is read uninitialised when a tag's record is missing (an empty list of that kind)
  and the tag has children. The Rust uses (0, 0, 0). Not reached by the difftest (its instances have every record).
- `get_tag_transform`: for an emitter sub-tag (`VFX_TAG_EMITTER_PART`) no case runs, so `name` stays uninitialised and
  the children loop compares stack garbage (in practice often the name left by a sibling's frame at the same depth).
  The Rust uses an empty name (no child matches). The difftest gives emitters no children for that reason.
- A tag name of 68 bytes or more overflows the 68-byte `name` buffer in both functions. The Rust calls the same
  `strcpy` (into its own 68-byte buffer) and counts the case (event `long tag names`; 0 in the difftest).
- `spawn` / `move_particles` / `get_transform` take `% desc->end_frame`: an end frame of 0 divides by zero in both (the
  Rust's `wrapping_rem` panics, which aborts; the C++ faults).
- `fx_recb0::get_fade` and the particle accessors read `lifetime` (ushort) through `fixed8_to_float(short)`: a
  lifetime of 0x8000 or more is negative there (clang: `psrad`). The Rust does the same.

**Step 4: dual calls against the original: a request to the lead.** The emitter, mesh and instance records live in
effect_mem's .bss pools and the effect bases in `effects_mem_buffer` (.bss), so `src/summonerfix/dualcall.c` (it
copies .data / .bss) can copy their state. Not the functions that draw random numbers: the original's CRT keeps
`holdrand` in its per-thread data, on the heap (Inferred). Candidates, non-matching and without rand:
`0x5612b0` fx_recb0::get_transform, `0x560a00` fx_recb0::move_particles (perlin_noise3's tables are .bss; its lazy init
draws rand only on the first call), `0x563a40` fx_rec98::update_frame (writes the record, `vfx_mesh_verts` and the key
channels' caches, all .bss; a bound mesh reads the character's bone cache on the heap, read-only for the result),
`0x536a70` vfx_instance::init_nodes (writes .bss pools: records, attached lights, vif records). Save:
`testsaves/02-iron-golem.sav` with `tools/repro/combat-golems.txt` (summons and spells with emitters, forces and meshes)
or `testsaves/21-titus.sav` with `lateboss-titus.txt` (the most calls of get_transform and update_frame in reach.md).
Struck: spawn, init_particle, update, process (rand), render, render_mesh, render_d3d, get_fade (draw calls).

## Port

As the 64-bit experimental build compiles the units (clang x64, `-ffp-eval-method=double`; read in its assembly,
2026-12-15, Observed). The head comment of vfx.rs lists the rules; the ones that mattered:
- Constant expressions such as `1.0f / 15.0f`, `1.0f / 4800.0f`, `1.0f / 255.0f`, `1.0f / 127.5f` and `CQUAT_TO_FLOAT`
  (`1.0f / 16383.0f`) are folded in double (the asm's constants: `.quad 0x3f2b4e81b4e81b4f` for 1/4800).
- `desc->frames * desc->rate` converts the int straight to double (`cvtsi2sd`), not through float.
- `plane::distance_to_point` after `plane(&dir, &pos)`: clang folds the two into `f32(q . n) - f32(sum)` with the
  plane's own sum order (y, z, x) against dot's (x, y, z).
- `m.set_product_4x4(m, world)` aliases `this` and `a`: the Rust passes the same pointer twice.
- `get_node_name` / `get_tag_name` of a light: `header.name` / `header.link` are `int`s cast to a pointer, sign-extended
  (`movsxd`); every `__ptr32` array index is a 32-bit add, the light tracks (cast to an ordinary pointer) a 64-bit one.
- Function arguments are evaluated left to right (the mingw target), and the asm shows the channel evaluations of
  `get_offset(frame) * u + get_offset(next) * f` in that order (the channels' cursor caches depend on it).
- The emitter's material index is `movsx` + `shr 2` (logical) in clang; times 0x4c the address is the same as the
  arithmetic shift's (the top two bits fall out of the 32-bit product).

Calls out of the units go through `vfx_cb_*` shims in the glue (the vector / matrix / quaternion members that are out
of line, the key channels, materials, lights, dummies, cameras, force states, anim_track, vif records, bitmaps, the
renderer and the console). A trace-only function calling a compared one goes through its public name (process ->
fx_recb0::update, render_node -> update / render, init_nodes -> the record inits, fx_rec98::render -> update_frame), so
the check mode compares those inner calls; a compared function calls the Rust directly.

**Device.** The window device with data-less derived classes (README, "Shared helpers"). Four windows rename only the
class, because their bodies call another class's member of the same name: `fx_recb0::update` (fx_rec4c::update),
`vfx_base::load_bitmaps` (vfx_material::load_bitmaps), `vfx_emitter_desc::relocate` and `vfx_node_desc::relocate` (the
channels' relocate); the reference classes declare those under the public name, hiding it. The windows were inserted
by a script (the units' text is otherwise unchanged: Observed by stripping the window lines and comparing with 3dfb832).

**Left in C++:** `vfx_base::vfx_base()` (a constructor), `fx_recb0::render_d3d` (no caller in any build: Sum.exe's
Direct3D batch path for particles, never called; it is Direct3D 7 COM calls through the vertex buffer: unverified
class (c) had it been ported), the static initialisers (`gr_vertex_pool`, the camera globals, `gr_mode_vfx_flat_alpha`,
the console command). The emitter's four inline helpers (`get_bitmaps`, `get_color`, `get_fade`,
`get_billboard_axes`) and the units' inline COMDAT accessors are ported inside their callers.

## Check mode

Rust first, then the C++ on the restored state; results and snapshot compared; the game keeps the C++ state.
Snapshots (`rg_snapshot` with `RG_SNAP_RANGES 1024`, `RG_SNAP_BYTES 512 KB`, defined before the include):
- instance functions: the instance and its five rings (meshes, lights, emitters, vif records, dummies), added as runs
  of adjacent records; get_tag_transform also `attached_light_slots` (hiding a light frees its slot);
- emitter functions: the emitter, its descriptor (the key channels' cursor caches), its particle ring, its three force
  states and their descriptors (their channel caches), and the rand state;
- update_frame: the mesh record, the used part of `vfx_mesh_verts` and `vfx_mesh_face_uvs`, and the descriptor's anim,
  morph channels, uv animations and xform (their channel caches);
- out-parameters (decode_tag, get_node_transform, vfx_get_camera, setup_render_state) and the render-state globals.

Not in the snapshot (Inferred from the code): a bound emitter's or mesh's character bone cache (compute_bone_matrix
fills it on the first side; both sides get the same matrix and the cache ends as after the C++ alone).

**perlin_noise3's lazy init.** apply_forces' turbulence calls perlin_noise3, whose first call ever builds its tables
with 1,791 rand draws. Run twice, only the first side would draw them, and the check build's rand stream would leave
the plain build's. So update, move_particles and apply_forces run the C++ alone while `perlin_needs_init` is set
(counted as C++ calls). Found by the difftest (Observed: `rand rs ... (1791 draws) cpp ... (0 draws)`).

find_tag's `>>> FAILED TO GET TAG` line is printed by the C++ side only (the Rust side runs with the shim quiet).

Hot functions (reach.md, preliminary, 40 runs): apply_forces 64 million calls, render_node 6.2 million (trace-only),
update 3.2 million, update_frame 2.9 million, get_time_left and process 1.3 million. apply_forces, move_particles,
spawn, init_particle and get_transform are called from update, so in the game they are compared as part of update
(nested calls run the C++: their own rows count C++ calls). No sampling: update's snapshot is a few KB; update_frame's
can reach a few hundred KB for a big mesh (Inferred: the cost of the check build's frame, not of the others).

## The function ledger

Classes: (a) reached by a scenario (reach.md, preliminary, 2026-12-15 22:15), (b) difftest with its mutant caught,
(c) unverified. Every function also has a difftest row and a mutant.

| # | Function | Mode | Class |
|---|---|---|---|
| 0 | vfx_base::clear | check | b (never called in the game) |
| 1 | vfx_instance::release_nodes | trace-only (frees lights, vif records) | a + b |
| 2 | vfx_instance::init_nodes | trace-only (allocates lights, vif records) | a + b |
| 3 | vfx_base::relocate_node | trace-only (relocates a whole base) | a + b |
| 4 | vfx_base::load_bitmaps | trace-only (bm_load) | a + b |
| 5 | vfx_base::init_vis_flags | trace-only (writes every descriptor; no caller) | b |
| 6 | vfx_instance::process | trace-only (lights, vif records, cameras, emitters) | a + b |
| 7 | vfx_instance::stop | check | a + b |
| 8 | vfx_instance::is_stopped | check | a + b |
| 9 | vfx_instance::set_stopped | check | a + b |
| 10 | vfx_base::decode_tag | check | a + b |
| 11 | vfx_instance::get_node_name | check | a + b |
| 12 | vfx_instance::get_tag_name | check | a + b |
| 13 | vfx_instance::bind_node | check | a + b |
| 14 | vfx_instance::node_can_bind | check | a + b |
| 15 | vfx_instance::reset_flags | check | a + b |
| 16 | vfx_instance::get_node_transform | check | a + b |
| 17 | vfx_instance::get_node_world_transform | check | a + b |
| 18 | vfx_instance::find_tag | check | a + b |
| 19 | vfx_instance::get_tag_transform | check | a + b |
| 20 | vfx_instance::render_node | trace-only (draws) | a + b |
| 21 | vfx_base::get_num_tags | check | a + b |
| 22 | vfx_base::page_in_particle_bitmaps | trace-only (gr_page_in; no caller) | b |
| 23 | vfx_get_camera | check | a + b |
| 24 | vfx_instance__setup_render_state | check | a + b |
| 25 | vfx_render_state_reset | check | a + b |
| 26 | vfx_instance::get_time_left | check | a + b |
| 27 | fx_recb0::spawn | check (rand) | a + b |
| 28 | fx_recb0::init_particle | check (rand) | a + b |
| 29 | fx_recb0::apply_forces | check | a + b |
| 30 | fx_recb0::move_particles | check | a + b |
| 31 | vfx_emitter_desc::relocate | check | a + b |
| 32 | fx_recb0::init | check | a + b |
| 33 | fx_recb0::get_transform | check | a + b |
| 34 | fx_recb0::update | check (rand) | a + b |
| 35 | fx_recb0::render | trace-only (draws) | a + b |
| 36 | cmd_dump_mesh_frames | trace-only (console) | b (never called) |
| 37 | fx_rec98::init | check | a + b |
| 38 | fx_rec98::stub_ret10 | check | b (no caller) |
| 39 | fx_rec98::render | trace-only (draws) | a + b |
| 40 | fx_rec98::render_billboards | trace-only (draws) | a + b |
| 41 | fx_rec98::update_frame | check | a + b |
| 42 | vfx_node_desc::relocate | trace-only (relocates the sub-records) | a + b |
| 43 | vfx_node_desc::load_bitmap | trace-only (bm_load) | a + b |
| 44 | fx_rec98::render_mesh | trace-only (draws, lights) | a + b |
| - | fx_recb0::render_d3d | left in C++ (no caller, Direct3D 7) | - |
| - | vfx_base::vfx_base | left in C++ (constructor; no caller) | - |

30 compared, 15 trace-only, 2 left in C++. Class (a): 39 (once the lead's --rust runs of the scenarios are identical
to plain: until then "reached by a scenario on the C++ build"); (b) only: 6; (c): none.

What the state trace sees of these units is Unknown (much of it is drawn only). The renderers' results reach the trace
only as far as the trace hashes the screen; the difftest compares their calls instead (every gr_* / light / bitmap
call of the C++ and of the Rust logged by the stand-ins, with its arguments, byte for byte).

## Difftest

`node tools/rust-vfx-difftest.mjs [--rounds N] [--seed S]` and `--mutate all`. Random effect bases in an arena below
4 GB (the PTR32 fields): meshes of every kind (static, morphed, skinned, xform, sprites and lines, animated or not),
emitters of both shapes with point and plane forces, turbulence and falloff, lights, dummies, cameras, vif
descriptors, `$vis` and other tags, materials; key channels with runs, single keys, one-byte values, empty and broken
data. Random instances over them with every ring, and random calls: the compared functions through the check-mode
glue, the trace-only ones directly (the whole world saved, the Rust, the world kept, the saved world written back, the
C++, both worlds and the stand-ins' call log compared byte for byte). The real vector, matrix, quaternion, floatmath,
channel, material / camera, dummy, bit-array, Perlin, anim_track and attached-light units are linked; stand-ins for
the renderer, bitmaps, light selection, the console, character bones, the vif records and effect_get_base.

**Results (Observed, 2026-12-15, 22:48).** Three runs of 300 rounds (seeds 1, 2, 3): 0 differences in all 45 rows.
Cases per function and seed: 91 to 1,753 (get_num_tags about 13,100, process about 3,500, emitter_update about 1,500,
emitter_spawn / init_particle / apply_forces / move_particles / get_transform 130 to 163 as outermost calls, and
about 1,500 more each inside the compared update). Particle words that differed only as NaNs: 50, 14 and 176 (counted,
not reported: see below). Each run takes about a second.

**Mutants (Observed): 45 of 45 caught** (22:48-22:51 run: 44 of 45; the move_particles mutant, which changed the whole
frames' step budget, made no difference: one 1/30 s step is taken per frame whatever the budget, the 0.5 s counter of
the macro; it was replaced by one in the no-force drift and caught, 12 differences in 29 cases). Two other mutants of
the first run were replaced: get_num_tags' (+1 tag) made both sides read past the tag arrays and crash the test, and
move_particles' first one (the one-frame path) was rarely reached; the harness now also steps within one effect frame
of last_t, the game's usual step.

**What the difftest found (Observed):**
- perlin_noise3's lazy init (1,791 rand draws on the first call) on the Rust side only: the check-mode exemption above.
- NaN signs: with infinities and NaNs in the forces (an overflowing falloff), the two sides' particle velocities held
  NaNs of opposite sign (`ffc00000` against `7fc00000`) after some updates. Part of it was a real difference of
  form: `plane::distance_to_point` written as `q . n + (-sum)` flips a NaN's sign where clang's folded `q . n - sum`
  keeps it (fixed: the Rust subtracts). The rest comes from which operand's NaN an SSE add keeps when both are NaNs,
  which follows the operand order each compiler chose for a commutative add (neither language fixes it). The check
  mode therefore treats a particle velocity / position word that is a NaN on both sides as equal, and counts it.
- Harness errors only otherwise (a string outside the arena in a PTR32 field, a relocation of a shared descriptor,
  instances without a base where the C++ also dereferences it).

## Checks before the hand-off (Observed, 2026-12-15)

- `cargo test --release` in src/rust/pathfinding: 132 passed (the module's code that calls the C++ is left out of
  the unit tests, as skeleton.rs does; two layout / bit-field tests of its own).
- `--config experimental --compiler clang --arch x64 --rust` and `--rust-check`: unresolved 0; multiply defined 0;
  both wrote their `.addr` (22:52). Plain x64 (22:42) and `--config fixed` (VC6, 22:50): unresolved 0; multiply
  defined 0.
- Strict sweep of the three units (`VC6_STRICT=1 node tools/vc6-sweep.mjs --only
  "unnamed_vfx_0x536950|unnamed_vfx_emitter_0x55ff00|unnamed_vfx_mesh_0x562a30" --check src/decomp/vc6-matches.txt`):
  40 match, 0 lost. Once, at 21:30, a `--help` that the sweep does not have ran the whole sweep outside the build lock
  (5,618 match after the D27229 fix); every other build went through the lock.
- Difftest: 0 differences (3 x 300 rounds), 45 of 45 mutants caught.
- The game was not run.

## For the lead

- The C++ fix D27229 changes every build's render_mesh (the shipped configuration too: its bytes moved closer to the
  binary's; the function still does not byte-match, as before). Renumber at the merge (DECISIONS.md entry to write).
- Run the scenarios that reach the units (reach.md: lateboss-titus, late_bosses-titus-console, ikaemos-hover,
  late_bosses-luminar-fight, combat-golems, combat-skills, lateboss-pyrul, ai_combat-summons) plain against `--rust` and
  `--rust-check`; the check build's log lines are `rust vfx: ...`.
- Step 4: the dual-call request above.
- Shared change wished for (not made): none.
