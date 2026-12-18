# Module lights (Rust port round 10, 2026-12-18)

Units: `src/decomp/vsdk/unnamed_lights_0x51e070.cpp` (the light table and the per-vertex shading),
`src/decomp/vsdk/unnamed_attached_lights_0x51fb10.cpp` (the effects' light tracks, the 24 attached lights),
`src/decomp/vsdk/unnamed_ca_render_0x520420.cpp` (`character_instance::render`). Rust: `src/rust/pathfinding/src/lights.rs`.
Glue: `src/decomp/modern/rust_lights.cpp`; header: `src/decomp/include/engine/rust/lights_rust.h`. Difftest:
`tools/rust-lights-difftest.mjs` with `src/rust/pathfinding/src/lights/difftest.cpp`. Defines `RUST_LIGHTS` /
`RUST_LIGHTS_CHECK`. Claims are tagged **Observed** (run or read), **Inferred** or **Unknown**.

## Which check sees what (Observed in the code: `modern/gr_trace.cpp`, `modern/repro.cpp` and the callers, 2026-12-18)

The state trace has no light field. `GrTrace` sees a light only in three ways:
- **`level` records** hash each attached light given to the draw list (position in the object's frame, colour, intensity,
  range flag, near and far).
- **`tmapper` records** hash the vertex colours (flag 4) of **lit decals** (`unnamed_decals`, the blood marks) and of **lit
  effect meshes** (`fx_rec98::render_mesh`), which call `lights_shade_vertices`.
- **`mesh` records** hash the inputs of the character renderer. Its vertex colours, where nearly all of the shading calls
  come from, are computed **inside** that call: no record holds them.

| Functions | State trace | GrTrace | What checks them |
|---|---|---|---|
| The attached lights and tracks: `relocate`, `create_light`, `free_light`, `update_light`, `sample`, `attached_lights_init_slots` / `_clear_slots`, `attached_light_create` / `_free`, `attached_light::reset` (10) | no | yes: `level` (when a level object near the light is drawn) | `GrTrace`, check mode, difftest |
| `character_instance::render` (1) | no | yes: it makes the `mesh` call (which mesh, the shadow mesh or none) | `GrTrace`, difftest |
| The table and the shading: `light_reset_all`, `_set_all_enabled`, `_transform_to_instance`, `_set_ambient`, `_create_point`, `_create_spot`, `_get`, `_alloc`, `_delete`, `_set_spot_angles`, `lights_collect_enabled`, `_select_nearest`, `light_compare_brightness`, `lights_pop_selection`, `_transform_selection`, `_shade_point`, `_shade_vertices`, `_set_max_per_object`, `_set_dynamic_enabled` (19) | no | **partly**: `tmapper` colours of lit decals and effect meshes; **not** on characters and items | check mode (sampled), difftest; on characters `GlTrace` (the colour array of the draw) and captures |
| `lights_set_detail_flag` (1) | no | no: nothing reads the flag | check mode, difftest |
| `light_sample_projected_bitmap`, `gr_env_map_uv` (2) | no | would be in `tmapper` | never called in any run: difftest only |

`lights_shade_calls` and `lights_shade_light_total` are written by the shading and read by nothing; check mode and the
difftest compare them.

**The unseen callers of `lights_shade_vertices`:** `gr_opengl_render_character_mesh` (Rust, round 5) and
`modern/vk_scene_mesh.cpp` (the Vulkan copy). The seen ones: the decals and the effect meshes. `lights_shade_point` has no
caller outside its unit.

## Pre-port check (16:51 to 17:00)

**Step 1 (Observed).** 53 functions, of which 51 byte-match (`vc6-matches.txt`, strict sweep of the three units at the base:
51 matched, 0 lost). Two do not, both marked `likely`: `lights_calc_point_specular_color` 0x51f560 (distance 4) and
`gr_env_map_uv` 0x51f960 (distance 2).

**Step 2, read against the disassembly (Observed).**
- `gr_env_map_uv`: same calls, constants and operand order (atan2 of z, x; 1/pi; 1; 0.5). Only the order of a temporary's
  address and a store differs.
- `lights_calc_point_specular_color`: same tests, branches, offsets and constants. Only the order of temporaries differs. Not
  ported (no caller).
- No behavioural error, so no C++ fix.

**Float order.** The sums are in the binary's order as the 64-bit build compiles them. A few values that the original keeps
unrounded on the x87 stack are rounded to float by the 64-bit build (**Observed** in both disassemblies):

| Site | Original | 64-bit build |
|---|---|---|
| `lights_shade_point`, point light between the radii (0x51f081-0x51f0bb) | the fade `f` unrounded into the three products | `f` rounded to float |
| `lights_shade_point`, spot light (0x51edb5-0x51ee15) | `dot / dist` unrounded into the two fades | rounded |
| `gr_env_map_uv` (0x51f9e5) | atan2's result unrounded | rounded (atan2f) |
| `lights_calc_point_specular_color` (0x51f869-0x51f894, 0x51f8e6) | `f` and the final scale unrounded | rounded |

The effect is the last bit of a colour sum, so at most one step of a colour byte, now and then (Inferred). **Left as they
are and not fixed:** the owner's decision of 2026-12-17 leaves the known 64-bit rounding spots alone unless a game
difference is traced to one. These are new entries for that list. A fix would be `double` locals under `MODERN_BUILD`, as
D27228 did for the mesh renderer, in the C++ and the Rust together, and it changes plain's pictures.

**Step 3, undefined behaviour (Observed in the code).**
- `light_sample_projected_bitmap` returns an unwritten colour for a bitmap format other than 1 and 3 to 7: settled, below.
- `light_create_point` / `_spot` do not check `light_alloc`'s -1: with 400 lights in use they write the record before the
  table. The Rust writes the same address (the data is C++'s), and counts it ("light table full").
- `light_delete`, `light_get`, `light_set_spot_angles`, `attached_light_free`: unbounded indexes, raw on both sides.
- `lights_select_nearest` pushes a level without a bound. It rebuilds level 0 first, so the depth is always 2 after it.
- A projected bitmap of size 0 divides by 0: the C++ faults, the Rust panics. Both stop the game. Never reached.
- A NaN distance: the x87 tests count an unordered compare as "less", the 64-bit build does not. Old, not from the port.

**Step 4, dual calls against the original: struck, with the reasons.** The two non-matching functions are the only
candidates. `lights_calc_point_specular_color` has no caller, and `gr_env_map_uv` is called by no scenario, so a dual call
would never fire. The other 51 byte-match.

## Settle sites

One: `light_sample_projected_bitmap`'s colour, set to 0, 0, 0 at the start under
`#if defined(RUST_LIGHTS) || defined(SETTLE_UNINIT)`. Never reached in any run.

## Ledger

**Ported: 33** (32 compared in check mode, 1 trace-only). **Left in C++: 0** (the compiler's initialisers and the implicit
constructor `light::light` are not counted). **Not ported: 20.**

Class (a): reached by a scenario (reach-r6.md). Class (b): difftest with a caught mutant of that function. N: after its first
2,000 outermost calls a function compares one call in N.

| Function | Address | Check mode, N | Calls (r6 scenarios) | Class |
|---|---|---|---|---|
| `light_reset_all` | 0x51e0c0 | compared, 1 | 172 | (a), (b) |
| `light_set_all_enabled` | 0x51e100 | compared, 5 | 14,504 | (a), (b) |
| `light_transform_to_instance` | 0x51e140 | compared, 61 | 43,544,191 | (a), (b) |
| `light_set_ambient` | 0x51e230 | compared, 1 | 172 | (a), (b) |
| `light_create_point` | 0x51e290 | compared, 7 | 1,046,219 | (a), (b) |
| `light_get` | 0x51e360 | compared, 61 | 2,087,072 | (a), (b) |
| `light_alloc` | 0x51e380 | compared, 7 | 1,047,495 | (a), (b) |
| `light_create_spot` | 0x51e3f0 | compared, 1 | 1,276 | (a), (b) |
| `light_delete` | 0x51e540 | compared, 7 | 1,038,301 | (a), (b) |
| `light_set_spot_angles` | 0x51e850 | compared, 1 | 1,276 | (a), (b) |
| `lights_collect_enabled` | 0x51e910 | compared, 13 | 17,208,058 | (a), (b) |
| `lights_select_nearest` | 0x51e970 | compared, 13 | 11,932,299 | (a), (b) |
| `light_compare_brightness` | 0x51eb10 | compared, 257 | 129,483,949 | (a), (b) |
| `lights_pop_selection` | 0x51eb50 | compared, 13 | 11,932,299 | (a), (b) |
| `lights_transform_selection` | 0x51eb60 | compared, 13 | 11,270,337 | (a), (b) |
| `lights_shade_point` | 0x51ec70 | compared, 1,021 | 6,518,078,393 | (a), (b) |
| `light_sample_projected_bitmap` | 0x51f0d0 | compared, 61 | never | (b) |
| `lights_shade_vertices` | 0x51f3b0 | compared, 127 | 1,671,695,580 | (a), (b) |
| `lights_set_max_per_object` | 0x51f530 | compared, 1 | 14,749 | (a), (b) |
| `lights_set_detail_flag` | 0x51f540 | compared, 1 | 245 | (a), (b) |
| `lights_set_dynamic_enabled` | 0x51f550 | compared, 1 | 245 | (a), (b) |
| `gr_env_map_uv` | 0x51f960 | compared, 13 | never | (b) |
| `vfx_light_track::relocate` | 0x51fb40 | compared, 1 | 3,134 | (a), (b) |
| `vfx_light_desc::create_light` | 0x51fb90 | compared, 1 | 2,186 | (a), (b) |
| `vfx_light_desc::free_light` | 0x51fc80 | compared, 1 | 4,324 | (a), (b) |
| `vfx_light_desc::update_light` | 0x51fcb0 | compared, 3 | 932,831 | (a), (b) |
| `vfx_light_desc::sample` | 0x51fdc0 | compared, 3 | 990,847 | (a), (b) |
| `attached_lights_init_slots` | 0x520070 | compared, 1 | 108 (load and exit only) | (a), (b) |
| `attached_lights_clear_slots` | 0x520090 | compared, 1 | 280 | (a), (b) |
| `attached_light_create` | 0x520160 | compared, 1 | 2,162 | (a), (b) |
| `attached_light_free` | 0x5201f0 | compared, 1 | 4,293 | (a), (b) |
| `attached_light::reset` | 0x520210 | compared, 1 | 4,320 (load and exit only) | (a), (b) |
| `character_instance::render` | 0x520420 | trace-only: it draws and sets the current instance | 3,316,695 | (a), (b) |

Class (a) 31 (each also (b)), (b) only 2, (c) 0.

**Not ported, each reason confirmed by a search of `src/decomp`, `src/link`, `modern/` and the Rust for the name (Observed):
no caller anywhere.** `light_get_ambient`, `light_set_pos`, `light_get_pos`, `light_set_enabled`, `light_is_enabled`,
`light_set_radius`, `light_get_radius`, `light_set_color`, `light_get_color`, `light_set_spot_dir`, `light_get_spot_dir`,
`light_get_spot_angles`, `lights_get_selection_count`, `lights_get_selected_info`, `lights_get_selected`,
`lights_calc_point_specular_color`, `light_set_dynamic`, `light_is_dynamic`, `lights_debug_draw` (19) and
`attached_light_create_b`. The reach table gives "callers only in code not measured here" for three of them
(`lights_calc_point_specular_color`, `lights_get_selected_info`, `attached_light_create_b`); the only other file that names
them is the header that declares them. They stay compiled in C++.

## How the hot functions are built

- `lights_shade_vertices` runs `lights_shade_point`'s point-light case inline, with the colour sum in a local; only the spot
  light's case is a call. The table, the radii and the colours are read from C++'s records.
- Nothing in the loop goes through memory but the records: the position (the world's, or the instance's) is an offset taken
  once before the loop, because nothing changes `gr_instance_depth` during a shading call. The first version borrowed the
  point and the position for the spot light's call, and LLVM then kept both on the stack for every light (Observed in the
  disassembly; not timed).
- **Counters on `--rust`:** one plain add per `lights_shade_vertices` call and one for its points together; no atomics.
- **Callers outside the module, by calls:** the character renderer and the effect meshes (Rust, through the shims
  `ca_mesh_cb_shade` and vfx's), the decals (C++) and `vk_scene_mesh.cpp` (C++, Vulkan only). Each call passes the public
  C++ name, which forwards to `rs_lights_shade_vertices`. Before the port these calls were not inlined either (another unit).
- Check mode's unsampled calls cost one decrement and one add, before the depth guard's atomics. N are primes so that a
  mesh's period does not keep hiding a vertex. `[Debug] RustLightsCheckEvery=N` sets one N for all (1: every call; slow).

## Traps (Observed)

- `vector3::unrotated` adds the y and z terms first; `vector3::unrotate` (in place) adds x, y, z. The spot light's bitmap uses
  the first, `update_light` the second.
- `cos(a * 0.5f)` is the **double** cos, `acos(v.dot(w))` is `acosf`: the same C++ spelling picks by the argument's type.
- LLVM folds `(float)sum <= 0.0f` into a compare of the double with 2^-150 (half the smallest denormal). It is the rounding,
  not another threshold (ls_wolong.md has the same trap); the Rust rounds and compares with 0.
- The track samplers call `vfx_channel::eval`, which caches its last key: the order of the calls (the later frame first for the
  range and colours, the earlier first for the position) is kept, and the difftest's log checks it.
- `qsort` is the C runtime's, with a C comparison function: its order of equal keys is not a stable sort's, and lights of equal
  brightness are common (a dark point gives 0 for all).
- `attached_light::reset` is also the constructor's body, so the glue and the Rust run before `main`. Every static the glue
  uses there is constant-initialised.
- The window device's `#define relocate` would also rename the channels' `relocate` in the body, so that member keeps its name
  in the derived reference class.
- `cargo test` does not link a module whose functions read C++ globals: the file is `#![cfg(not(test))]`, as the other modules'
  game parts are.

## What a compared call can write outside its snapshot (Inferred from the callees)

- `vfx_light_desc::sample` / `update_light` on a bone: `compute_bone_matrix` fills the owner's bone cache. It is a memo of the
  same values, so the second side reads what the first computed.
- `light_sample_projected_bitmap` locks a bitmap that has no pixels yet; the second side finds them. Never reached.
- A creator with the table full and a `light_delete` of a type 1 or 4 light or of an index outside the table run the C++ alone.

## Difftest

`node tools/rust-lights-difftest.mjs [--rounds N] [--seed S]`, `--mutate all`, and `--check` (the --rust-check glue itself, by
the public names, every call compared; also with `--mutate all`). Random worlds: 0 to 400 lights in a shuffled list, points
near a light or down a spot's axis, instances, inner radius 0, range 20,000, equal sort keys, projected bitmaps of every
format, tracks with 0 to 40 frames, bones; one world in five holds zeros, denormals, infinities and NaNs. The stand-ins log
every call with its arguments. Two NaNs count as equal.

**Results (Observed, 2026-12-18).**
- 10,000 rounds, seed 1,000,003: **0 differences** in 1,459,422 cases (400,000 each for `lights_shade_point` and
  `lights_shade_vertices`).
- `--mutate all` at 300 rounds: every mutant caught, at least one per function (two for `lights_shade_point`, the point and
  the spot case; two for `light_delete`).
- `--check` at 1,000 rounds, every call compared: 0 differences in 144,972 compared calls.
- `--check --mutate all`: every mutant caught, except the two changes the glue does not compare and the tool therefore leaves
  out: `character_instance::render` (trace-only) and `light_delete` of a type 1 or 4 light.
- The first version missed the spot light's fade (a mutant of `cos_a` made no difference): its points were on the wrong
  side of the spot. The worlds now put half of the near points down the light's axis.
- `lights_calc_point_specular_color` and the other unported functions are not tested.

## What the lead and the game agent must run

Request in `R10\game\requests.md` (2026-12-18). In short:
1. Settled against `--rust`: state trace, `GrTrace`, `GlTrace` and captures, on `walk-masad`, `combat-golems`,
   `ca_mesh-captures` (characters, shop items, the interface's model lights), `lights-spot-captures` (new; ran twice
   identical on the settled build, captures byte-identical) and `writer-lights-lab-fight` (55 spot lights).
2. `--rust-check` on `walk-masad`, `combat-golems` and `lights-spot-captures`: no `rust lights: ... differs`; the `walk-masad` run
   at most about three times the `--rust` run (the choice of N is **Inferred**, not timed: porters do not measure).
3. Planted faults (`link-build --define NAME`, in the glue, on `--rust` and `--rust-check`):
   - `LIGHTS_PLANT_SHADE` (a bit of every shaded vertex's blue): `GrTrace` `tmapper` must differ where a lit decal or effect
     mesh is drawn (a fight with blood); captures and `GlTrace` differ wherever a character is drawn; check mode:
     `lights_shade_vertices differs`.
   - `LIGHTS_PLANT_INSTANCE` (the first selected light moved half a unit in the instance's frame; the hardest to see): on
     characters `GrTrace` is expected to stay **identical**; `GlTrace` and captures must differ; check mode:
     `lights_transform_selection differs`.
4. **Speed:** `lights_shade_vertices` is the hottest chain of the game; the lead's three scenes.

## Open

- The rounding spots under "Float order" (owner's list).
- `light_sample_projected_bitmap` and `gr_env_map_uv`: no run reaches them, the difftest only. In the levels of the 48-level run
  no spot light in reach of a shaded vertex has a bitmap, and no drawn effect mesh has the environment-map material (Inferred
  from the counts).

## Size and times

1,015 code lines of Rust. 2026-12-18: start 16:51; pre-port check done about 17:00; first build of the Rust 17:04
(difftest, 0 differences in its first run); first `--rust` link about 17:16; end 18:20, of which about 60 minutes were the wait
for the build lock.

**Builds (Observed):** plain, `--config fixed` and the final `--rust` link with unresolved 0, multiply defined 0.
`--rust-check` did too, before the last change to the shading loop (Rust only) and before eecf6860 was merged. The settled
link build and the final `--rust-check` one were not made here: by the game agent (acceptance) and the lead (merged tree), as the
lead decided at 18:14. The difftest, its mutants, its `--check` form and `cargo test` (221 passed) ran on the final code. The strict sweep
of the three units (51 matched, 0 lost) ran after their last edit.
