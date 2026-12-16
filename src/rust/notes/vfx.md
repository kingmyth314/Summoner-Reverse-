# vfx: round 5 notes (2026-12-15)

Module `vfx` (slot `RUST_VFX`): the particle systems, three vsdk\geom objects of Sum.exe:
`src/decomp/vsdk/unnamed_vfx_0x536950.cpp` (the vfx object: instances, tags, the effect camera, the render state;
0x536950-0x538647), `src/decomp/vsdk/unnamed_vfx_emitter_0x55ff00.cpp` (the particle emitters; 0x55ff00-0x562a2b) and
`src/decomp/vsdk/unnamed_vfx_mesh_0x562a30.cpp` (the mesh instances; 0x562a30-0x564d62). Rust:
`src/rust/pathfinding/src/vfx.rs`. Glue: `src/decomp/modern/rust_vfx.cpp`. Header:
`src/decomp/include/engine/rust/vfx_rust.h`. Difftest: `tools/rust-vfx-difftest.mjs` (harness
`src/rust/pathfinding/src/vfx/difftest.cpp`, crate root `src/rust/pathfinding/src/vfx/difftest_root.rs`).

RESULTS-PLACEHOLDER
