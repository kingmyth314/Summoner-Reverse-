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
200). The host trace's three `vkReleaseFullScreenExclusiveModeEXT` lines and the acquire line: the same text through `modern_host_trace("%s")`.
The shaders: build.rs's glslc words, which `tools/host-ffi-check.mjs` compares with the C++ exe's (helper_b, step 0). No allocation through
the game's `operator new`: the layer and extension lists use `malloc` / `free` as the C++'s `new[]` did; read-backs `malloc`.

**Re-entry.** `vk_window_active` is called from the window procedure (`WM_ACTIVATE`), possibly inside a frame's recording; the Rust reaches
every shared value as a place on the static (`vkc.fse_acquired = false`), never through a `&mut` held across a call (the Risks).

**Planted faults** (`[Debug] RustVkFault`, read at `vk_init`; test only):

| N | Fault | Expected to be caught by |
|---|---|---|
| 1 | the frame's first colour clear dark red (0.25, 0, 0) instead of black (`rs_vk_resume_rendering`): the forwarding only. The game never draws the bars around its picture (1024x768 in a 2560x1440 window), so only that clear colours them | PixTrace (the bars' cells) and captures, every frame |
| 2 | the read-back's red and blue swapped (`vk_read_image`) | PixTrace and captures, every frame |
| 3 | the depth image's layout barrier at the frame's start left out (`rs_vk_begin_frame`) | `--vkvalidate`: layout errors |

Results: below, when the runs are in.
