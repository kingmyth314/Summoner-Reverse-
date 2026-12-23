# The Vulkan renderer in Rust: lane vk_b (round 14 stage 2, 2026-12-22)

The vk_b section of [vk_host.md](vk_host.md) (vk_a keeps that file: the boundary, the shared state, the device and post passes); kept apart
so the two lanes merge without a conflict. Plan: [round14-plan.md](round14-plan.md), stage 2.


**Files.** Rust `src/rust/pathfinding/src/host_vk_draw.rs` (the public names and the switch, `host_fn!`), `host_vk_draw/dispatch.rs`
(vk_dispatch.cpp: the 29 `gr_opengl_*` entry points with their C++-mangled names, the back-end choice, the GrTrace hooks), `draw.rs`
(vk_draw.cpp), `tcache.rs` (vk_tcache.cpp), `scene_level.rs` (vk_scene_level.cpp), `scene_mesh.rs` (vk_scene_mesh.cpp), `pure.rs` (the
arithmetic, difftested), `ffi.rs` (the game's globals and the C++ helpers the C++ calls out of line, by their mangled names), `shared.rs` (a
declare-only mirror of `vk_internal.h`'s state and of vk_device's functions, so the lane builds and is accepted without vk_a's device).
C++: the five units with `cpp_*` renames under `RUST_HOST_VK_DRAW` (one `#define` block before the headers, so the headers' declarations
name the `cpp_` form too, with C linkage where the header has it), the whole units under `#ifndef RUST_HOST_VK_DRAW_RETIRED`;
`include/modern/vk.h` with C linkage; `modern/rust_host_vk_draw.cpp` (no code: `static_assert`s of every layout the Rust mirrors, the same
numbers as the Rust's `const` asserts).

**The switch.** Every public name of the five units is defined in Rust: `vk_internal.h`'s and `vk.h`'s by their C names, vk_dispatch's
`gr_opengl_*` by `#[export_name]` with the mangled name (gr::Mode is a 4-byte class with no user copy constructor, so it travels in a
register as the u32 the Rust takes; Observed in the exe's code, `movl %ecx, %esi` ... `jmp _Z22cpp_gr_opengl_set_modeN2gr4ModeE`).
`RustHost=0` forwards each to its `cpp_*`; under the retire row (`retired_host_vk_draw`) no `cpp_*` is named. Inside the lane the Rust
calls its own functions; vk_device's functions by C name. The data the units define (`vk_texture_layout`, `vk_texture_set`,
`modern_vk_active`) is Rust's (`#[no_mangle]`), `extern` in the C++ under the define, so both hosts use one storage.

**What is kept exactly.** The float arithmetic as the C++ evaluates it (`-ffp-eval-method=double`): an expression in double, rounded at
the store, the cast to float, a float argument or the return; a conversion to an integer straight from the double (as levelrender.rs's
difftested `(int)(x * 255.0f)` showed). Out-of-line C++ helpers are called, not rewritten: `vector3::rotate` / `unrotate` / `normalize`,
`gr_check_normal_facing`, `gr_scale_by_far_clip`, `levelrender_face_vertex_colors`, `_sum_point_lights`, `_wave_lobj`, the light
selection and shading, `ca_render_morph_vertices`, the bitmap manager, `gl_build_mipmaps` and the six `gl_convert_*`. The C++'s
quirks are kept: the lightmapped batch restart rule (D5804), all three bytes from the red in the lit lightmapped path, the plain path's
unchecked `levelrender_fan_tables[n]`, the texture creation's early return that leaves the memory pool unrestored. Nothing outlives a
level on the game's `operator new`: the texture entries, free lists and garbage lists are `Vec`s on the C heap (`host_ffi/c_alloc.rs`),
the convert and level buffers `malloc`.

**Re-entry and threads.** None of the five units runs off the game thread. Every shared value is reached as a place on a raw static,
never through a `&mut` held across a call into the device or the game (the lint `dangerous_implicit_autorefs` is allowed for the
indexing of the cache's `Vec`s through the static's raw pointer).

**The difftest** (`tools/rust-host_vk_draw-difftest.mjs`, out of the game, no device): the real `vk_draw.cpp`, `vk_tcache.cpp` and
`vk_scene_level.cpp` are compiled into `host_vk_draw/difftest.cpp` with stand-ins for vk_device and the game and recorders behind the
Vulkan function pointers, against `pure.rs` compiled alone (rustc, `--cfg vkb_mutants`).

**Planted faults** (`[Debug] RustVkDrawFault`, read at `vk_draw_init`; test only; the Rust host only):

| N | Fault | Expected to be caught by |
|---|---|---|
| 1 | blend pair 3 (`SRC_ALPHA`, `ONE_MINUS_SRC_ALPHA`) gets the destination factor `ONE`: the forwarding only (the pipelines) | PixTrace, captures; GrTrace identical. Also the difftest's pipeline check |
| 2 | a level vertex's red and blue swapped where the client arrays become vertices | PixTrace on level scenarios; GrTrace identical |
| 3 | every viewport one pixel lower (`gr_opengl_set_viewport`'s mapping) | PixTrace everywhere; GrTrace identical |

## Results

**Builds (Observed 2026-12-22, commit 868114ae):** `--rust`, `--rust-check` and `--retire host_vk_draw` each link with `unresolved 0; multiply
defined 0`; under the retire row the five units keep 0 bytes of `.text`. In the `--rust` exe, `gr_opengl_set_mode` is the Rust's: a call of
`modern_rust_host`, then `jmp cpp_gr_opengl_set_mode` (0) or the GrTrace hook, the depth count and `host_vk_draw::draw::set_mode` /
`gr_opengl_set_mode_gl` (llvm-objdump).

**The difftest (Observed 2026-12-22, 735aef3d):** 6 seeds, every check the same (the pipelines; `gr_opengl_set_mode` 10,000 modes; the viewport
10,000, half of them with a scale that puts an edge a few float steps from an integer; a draw's scissor and push constants 4,000; the tmapper's
vertices of 1,000 polygons; bitmaps 2,000; read-backs; 500 textures' sizes and levels; the free lists over 41 x 300 allocations and frees; the
renumbering of 101 index lists of up to 9,000). 12 of 12 mutants caught, and planted fault 1 (by the pipeline check). The first mutant 1, a
float form of the viewport's `floorf` argument, was not caught on any seed: it is equivalent (`floorf` takes a float, so the C++'s double
sum is rounded to float either way, and within one binade adding 0.5 is exact); it was replaced by leaving out the "no host map" case.

**In the game (game2's acceptance, 2026-12-23 01:05 to 01:46; Observed, R14 game2 results vk_b-SUMMARY.txt):** settled = main e2e56b0c's,
`--rust` and `--retire host_vk_draw` of 868114ae; every run under Vulkan with `--vkvalidate` and every trace; h0 = `--rust` with `RustHost=0`.
- list-vkval30 (30 scenarios x set, rust, h0, ret = 120 runs): **vkvalidate 0 errors, 0 warnings on all 120**. state, PixTrace, GrTrace, screen,
  sound, captures: set:rust 28 of 30, h0:rust 29 of 30, ret:rust 27 of 30 plus two single picture cells (judge14's AGAIN class). Each
  difference had one odd kind; the re-run of the five (kinds set, set2, rust, h0, ret) was identical in every pair for four of them, and
  `writer-wave-iona-vulkan` differs between two settled runs too (set:set2 from frame 1117): that scenario is not repeatable.
- `[Display] RenderScale=1.5` (characters-levels, writer-hud-buttons): h0:rust identical. `Antialiasing=4`: a few cells differ, as between
  two settled runs (vk_a's finding: Vulkan with 4 samples is not repeatable here).
- Faults against rust: **1** (blend) caught on 3 of 3 (PixTrace every frame, captures; GrTrace identical); **3** (viewport) caught on 3 of 3
  (the same); **2** (red / blue) caught on characters-levels (PixTrace from frame 660, GrTrace identical) and not on game-lightmaps-walk-vulkan
  or writer-hud-buttons: on the lightmapped path the lit colours have red = green = blue (D5804) and the unlit ones are white, so the swap
  changes no byte there (Inferred from the code); the HUD scenario draws no lit level colours.
- **The pair with vk_a's Rust device** (this branch with main 8b59af9d merged). vk_a's trial merge (game2 acc-vt-trial, 2026-12-23 00:38)
  showed h0:rust differing only in the globals image, in words of the four party model pools (flece, jekhar, joseph, rosalind
  `_model_buffer`): one word per 56-byte record, its high half equal (a float), its low half garbage that is no float of the scene
  (an address in .bss in h0, one inside .text in rust): a never-written field of records from those pools, so the pools' dead bytes
  (Observed with globals-image-diff --show; neither lane alone shows it). **Cause and fix (Observed 2026-12-23):** the C++ reference
  allocates vk_entries (new vk_entry[2800], vk_gr_opengl_texture_init) and the read-back buffer (new ubyte[], gr_opengl_read_backbuffer)
  through the game's operator new (the current memory pool), and the Rust had moved them to the C heap. b0382dab allocates both through
  `operator new[]` / `delete[]` (`_Znay`, `_ZdaPv`), with vk_entry's 80-byte layout, zeroed as the C++'s memset. With it, game2's
  acc-vm-m2 (b0382dab's `--rust`, Vulkan, set / h0 / rust): characters-levels and writer-2d-worldmap identical in every pair, the globals
  image included. `--retire host_vk_draw,host_vk_device` of b0382dab (the whole C++ Vulkan renderer out) links with `unresolved 0`.
