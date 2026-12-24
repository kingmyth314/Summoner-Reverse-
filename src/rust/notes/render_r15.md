# Round 15 stage 2, lane s2_render: the rendering glue leaves the retired build (2026-12-23)

Modules: gr2d, gr3d, gl_backend, bitmaps, levelrender, render_scene, lights, vfx, vfx_lines, ca_mesh, effect_mem, matrix, vecquat, host_gl, gl_trace,
host_vk_device, host_vk_draw, host_jpeg, gr_stub. In `link-build --retire all` their glue files (`src/decomp/modern/rust_<m>.cpp`) compile to nothing;
in every other build nothing changed.

## How

- **The whole file has one guard:** `#if defined(RUST_<M>) && !defined(RUST_<M>_RETIRED)` on the line of the old `#ifdef RUST_<M>`, so no line moves. The same
  condition stands on the 13 modules' lines in `include/experimental/exp_module_hooks.h` (the counters' frame and level hooks go with the file).
- **The callbacks that do work** are in `src/rust/pathfinding/src/rewire/<m>.rs`, under the callback's own symbol, with the C++ line above each body.
- **The public C++ names** that C++ or Rust outside the module still uses are linker aliases in the module's RETIRE row (`tools/link-build.mjs`): 135. A name whose
  C++ was more than a jump has a Rust function with the C++ symbol instead: `gr_init`, `bm_init`, `gr_opengl_init_gl`, `gr_opengl_init_context_gl` (they read the
  planted fault's key), `levelrender_face_vertex_colors` (it drops an argument), and the functions that return a class (`matrix::operator*`, `vector3::rotated`,
  `cquat::exp` ...): on Win64 the result's address is the first argument and is returned, `this` the second; the Rust export takes it last.
- **effect_mem.cpp** kept two functions for path_assets on the unit's static arrays (`path_assets_effects_reset_statics`, `.._string_pool_init`): now in rewire/effect_mem.rs.
- **vk_log** is a C-variadic Rust function with the C runtime's `_vsnprintf`, as the C++ was.
- **Direct3D and Glide:** the callbacks that called their functions call gr_stub.rs under the same names. Those that called a COM table or the Glide DLL's pointer
  (`ca_mesh_cb_vb_lock`, `.._vb_unlock`, `.._d3d_draw`, `.._glide_draw`, `levelrender_cb_create_vertex_buffer`, `.._release_vertex_buffer`) log one line and do nothing.
  The C++ would have called through a NULL pointer; no 64-bit build reaches them, because `gr_screen.mode` is OpenGL's there (Inferred from gr_stub.rs and the settings).


## Proof (2026-12-23, all Observed; the exe is `--retire all` of this branch)

- `--rust` against the base build: 0 bytes differ in every section. Sweep: 5,618 match, 0 lost. The retired exe also links without `VULKAN_SDK` (not played).
- 259 units, `unresolved 0; multiply defined 0`; `align-check`: 20,754 aligned memory operands, 0 misaligned.
- `cpp-census --rest`: no function and no data of the 17 glue files is in the exe (host_gl and gr_stub have none of their own). Of the modules' original units, 8 start-up
  slots of 5 instructions are live (levelrender, render_scene, bmpman, effect_mem, gr, gr_3d, gr_line, vfx_mesh: the start-up lane's), and the functions the game never
  calls (dead in the original as well) stay in the units, unreachable.
- 22 bodies with branches, loops or arithmetic against the C++ glue objects of the base build: 20,000,080 comparisons, 0 differences; 6 of 6 planted faults caught.
  69 callbacks also ran equal on stubs with every outgoing call logged. The one-line forwarders whose C++ leads to a constructor or to Windows were only read, twice.
- In the game against the golden set: 17 OpenGL scenarios and 4 Vulkan ones, no new difference (state, screen, picture, OpenGL, `Gr`, sound, tables). The 4 Vulkan runs:
  0 validation errors, 0 warnings. `writer-shot-jpeg`: the six pictures have the golden hashes; the names' numbers depend on the files in the folder.
  Planted faults caught in play: `RustGr2dFault=1` (picture, OpenGL and `Gr` traces), `RustVkFault=2` (picture).

## What is different in the retired build

- **The `.addr` table has 459 rows fewer** than the base retired build: the public C++ names that nothing uses any more have no alias. No scenario in `tools/repro/`
  and no tool that runs on a retired exe names one of them. An agent command with such an address waits 10 s and fails; an alias row brings the address back.
- **Aliases are for C++ callers and the table only.** Rust calls the `rs_*` exports.

## Checks that were empty at first (2026-12-24)

- **`glue-rewire --make-ir` without `--features` compiles no `retired_*` feature**, so `--abi-check` saw none of `src/rewire/` and reported 0. With all of them: 58 of 22,055 calls
  disagreed. 54 were the Direct3D and Glide stubs of `gr_stub.rs`, which declared no arguments (never reached); they declare them now. Four rows are left: `vk_log` (variadic on
  both sides, the tool misreads it), `editor_world.rs`'s `matrix_mul` and `vector3_rotated` (no result declared) and `rs_ui_widgets_cb_is_checked` (u8 against bool), the
  last three in other modules and harmless on x64 (Inferred).
- `--verify` (on the `--rust` build, with the plain IR): 5,024 as the machine code says, 0 wrong, 181 it cannot decide (hand-written bodies and public C++ names, all lanes).
