# The Vulkan renderer in Rust (round 14 stage 2, vk_a and vk_b, 2026-12-22)

Plan: [round14-plan.md](round14-plan.md), stage 2. Two lanes: **vk_a** ported `modern/vk_device.cpp` and `modern/vk_post.cpp` (and owns the
shared state of `vk_internal.h`), **vk_b** `vk_dispatch.cpp`, `vk_draw.cpp`, `vk_tcache.cpp`, `vk_scene_level.cpp`, `vk_scene_mesh.cpp`. Both
use the `ash` 0.38 crate's types and function types (feature `host_vulkan`, notes/host-crates.md), never its loader.

## The boundary (agreed 2026-12-22, 22:06)

- **vk_a owns the shared state:** `vkc`, `vk_frames`, `vk_frame_index`, `vk_image_index`, `vk_recording`, `vk_render_done`, `vk_stats`,
  `vk_timing` and the 93 function pointers (`VK_INSTANCE_FUNCS`, `VK_DEVICE_FUNCS`). Under `RUST_HOST_VK_DEVICE` the Rust defines them
  (`#[no_mangle]`, the C++ layout) and `vk_device.cpp` only declares them, so the C++ host behind `RustHost=0` and the Rust use one storage.
  vk_b owns `vk_texture_layout`, `vk_texture_set`, `modern_vk_active` the same way.
- **`vk_internal.h` has C linkage** since 2026-12-22 (`extern "C" { ... }` around its declarations): every function and variable is reached by
  its plain name from Rust. `vk_log` stays a C++ variadic (Rust cannot define one): under the define it is in the glue file
  `modern/rust_host_vk_device.cpp`, so it survives `--retire`.
- **Every call across the boundary uses the public C name**, Rust to Rust too, so each lane's `RustHost` switch and `cpp_*` rename apply and
  neither cargo feature needs the other.
- **`host_vk_shared.rs`** (feature `host_vulkan`, vk_a's): the `#[repr(C)]` mirrors of `vk_buffer`, `vk_context`, `vk_frame`,
  `vk_frame_stats`, with size and offset asserts that the glue's `static_assert`s repeat with the same numbers (`vk_context` 1,672 bytes,
  `device` at 1,360, `swap_format` 1,408, `samples` 1,616, `validation_errors` 1,668; `vk_frame` 112; `vk_frame_stats` 64; `vk_buffer` 32;
  vk_b probed the same offsets with clang++ independently, Observed 2026-12-22); the shared statics and the function pointers at one path
  (defined under `host_vk_device`, `extern` otherwise); `vkf!(name)` calls a pointer (a null one panics, where the C++ would call address 0);
  `extern "C"` declarations of every `vk_internal.h` function.

## vk_a: the device and the post passes

**Files.** Rust `src/rust/pathfinding/src/host_vk_device.rs` (the public names and the switch), `host_vk_device/device.rs`
(vk_device.cpp, function for function, in its order), `host_vk_device/post.rs` (vk_post.cpp), `host_vk_device/sys.rs` (the glue's shims and
the log line). C++: `modern/vk_device_cnames.h` (the `cpp_*` renames), `modern/rust_host_vk_device.cpp` (the glue), `vk_device.cpp` and
`vk_post.cpp` behind `RUST_HOST_VK_DEVICE` / `_RETIRED`.

**The switch.** `vk_internal.h`'s names are defined in Rust (`public!` in `host_vk_device.rs`): `RustHost=0` forwards to the `cpp_*` function,
1 runs the Rust body. vk.h's six (`vk_init`, `vk_init_context`, `vk_gr_init`, `vk_gr_opengl_close`, `vk_gr_opengl_flip`, `vk_window_active`)
have C++ linkage in the C++ callers (`vk_dispatch.cpp`, `display.cpp`), so the glue defines them and picks `rs_vk_*` or `cpp_vk_*`; their
`cpp_*` forms are declared `extern "C"` in `vk_device_cnames.h` before vk.h, so they link whichever linkage vk.h ends with (vk_b's commit
gives vk.h C linkage). Under the retire row (`retired_host_vk_device`) no `cpp_*` is named.

**What stays as it was.** The log lines: the Rust formats each line with the C++'s `_vsnprintf` through the glue (`vkh_fmt`, 1,023 bytes as
`vk_log`) and logs it with `modern_log("vulkan: %s")`, so `summonerfix.log` gets the same bytes, and `repro-run --vkvalidate` counts the
Rust's validation messages as the C++'s (the debug callback is `extern "system"`, counts errors into `vkc.validation_errors` and logs the first
200). (Since round 15, 2026-12-23, the Rust formats these lines itself and `vkh_fmt` is gone: [format.md](format.md).) The host trace's three `vkReleaseFullScreenExclusiveModeEXT` lines and the acquire line: the same text through `modern_host_trace("%s")`.
The shaders: build.rs's glslc words, which `tools/host-ffi-check.mjs` compares with the C++ exe's (helper_b, step 0). No allocation through
the game's `operator new`: the layer and extension lists use `malloc` / `free` as the C++'s `new[]` did; read-backs `malloc`.

**Re-entry.** `vk_window_active` is called from the window procedure (`WM_ACTIVATE`), possibly inside a frame's recording; the Rust reaches
every shared value as a place on the static (`vkc.fse_acquired = false`), never through a `&mut` held across a call (the Risks).

**Planted faults** (`[Debug] RustVkFault`, read at `vk_init`; test only):

| N | Fault | Expected to be caught by |
|---|---|---|
| 1 | the frame's first colour clear dark red (0.25, 0, 0) instead of black (`rs_vk_resume_rendering`): the forwarding only. The test folders' game is 1024x768 in a 2560x1440 borderless window, and the game's own clear covers only its clip rectangle (`vk_gr_opengl_clear`), so only this clear colours the bars (Inferred) | PixTrace (the bars' cells) and captures, every frame |
| 2 | the read-back's red and blue swapped (`vk_read_image`) | PixTrace and captures, every frame |
| 3 | the depth image's layout barrier at the frame's start left out (`rs_vk_begin_frame`) | `--vkvalidate`: layout errors |

*Corrected 2026-12-23:* fault 1 was first the depth attachment cleared to 0.5 instead of 1.0. It was **not caught** (Observed: pix, Gr and
captures identical to `RustHost=0` on all three fault scenarios), because the game clears the depth buffer itself at the start of each 3D
frame (`vk_gr_opengl_zbuffer_clear`, depth 1.0), so the pass's own clear value is never seen. Replaced by the clear colour (31b5652a).

## vk_a: results (2026-12-22 23:03 to 2026-12-23, game2's acceptance; Observed unless marked)

Builds of this lane (commit 94674c7f = e2e56b0c + helper 98ab1ea8, 9e96e175, 664e8211): `--rust`, `--rust-check`, `--retire host_vk_device`
and the settled x64 build (`--define SETTLE_UNINIT`) all link with `unresolved 0; multiply defined 0`; in the retire exe `vk_device.cpp` and
`vk_post.cpp` define nothing (llvm-nm). Every run below: `[Display] Renderer=Vulkan`, `repro-run --vkvalidate`, HostTrace, the folders'
borderless window (1024x768 game in 2560x1440); `h0` = the `--rust` exe with `RustHost=0` (the C++ device and post passes in the same exe);
`set` = main e2e56b0c's settled exe. Results file: game2's `vk_a-SUMMARY.txt`.

| Runs | set : rust | h0 : rust | vkvalidate |
|---|---|---|---|
| list-vk10 + `vk-speed-badge` (11 scenarios: levels, the Undead Rider, snow, a cutscene, a conversation, the world map, texture formats, lightmaps, the console, the main menu, the FAST badge) | 11 of 11 identical (state, pix, Gr, Gl, tables, files, globals, start-up, screen, sound, captures) | identical but for the globals image (below) | 33 of 33 runs 0 errors, 0 warnings |
| `RenderScale=0.75` (FSR 1 EASU + RCAS), 3 scenarios | 3 of 3 identical | the same | 9 of 9 0/0 |
| `RenderScale=1.5` (the box filter), 3 scenarios | 3 of 3 identical | the same | 9 of 9 0/0 |
| `Antialiasing=4`, 3 scenarios | pix differs in 2 to 6 cells of a few pictures | the same | 9 of 9 0/0 |

- The pictures change with the mode (`characters-levels` pix hashes 80d2b225 at scale 1, d538d1c0 at 0.75, 7f08b70f at 1.5, the same in
  rust and h0 each time), so the scale passes ran.
- **Antialiasing=4 is not repeatable on this GPU in itself:** settled against settled and rust against rust (two runs of one exe) differ in
  the same way (2 cells in 3 to 16 pictures per scenario, game2's `aa4noise`). So the AA differences above are run-to-run, not the port.
- **The globals image, h0 : rust:** the device-level function pointers (`vkAcquireNextImageKHR` ... the ones `vkGetDeviceProcAddr`
  returns) differ in their high bytes only (`vkCreateBuffer` b0c7661500000000 against b0c7ef1400000000): the layer's or driver's DLL is
  loaded at another base. They differ the same way between two runs of one host (h0 against h0, rust against rust), so they are run-to-run.
  Under `--rust` these are Rust statics, which the image has no C++ type for, so their raw words are compared; against the settled exe they
  compare as identical (**Inferred:** the settled exe's typed pointers are compared by place). In the `Antialiasing=4` runs also `vkc`
  (+1392 = `hwnd`, the window handle) and `vk_stats` (+16 = `texture_ms`, a measured time) differ, again between two runs of one host too.
- Host traces: identical set : rust : h0 in all 11 (9 game-thread lines each; no exclusive mode in these runs).
- **Faults** (`characters-levels`, `writer-2d-worldmap`, `game-lightmaps-walk`, each against h0): 2 caught in every picture (108 cells
  each: the game's area) and in the captures; 3 caught by validation (`vkvalidate: 10 errors` in each run, pictures
  equal); 1, the depth clear, not caught (above); 1, the clear colour (31b5652a, 2026-12-23 00:11, game2's `acc-v2-f1`): caught in every
  picture of the three, 36 cells each (the bars: 36 + 108 = the whole picture), GrTrace identical (the forwarding only), and in the captures.
- Exclusive full screen, the focus checklist and the gamma ramp under Vulkan: in `R14\lead\desk2.md` for the lead's block (not run here).

## vk_b

vk_b's section: [vk_host_vk_b.md](vk_host_vk_b.md) (dispatch, draw, tcache, the two scene draw lists; its own difftest and faults).
