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

