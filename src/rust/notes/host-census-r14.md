# The host's census after round 14 stage 2 (helper, 2026-12-23)

Plan: [round14-plan.md](round14-plan.md), "How it is accepted", the census afterwards. Tool: `tools/cpp-census.mjs --plain P --rest
--host-names FILE` (docs/tools.md). Observed 2026-12-23 on the `--rust` build of main c42f94bf (all nine stage 2 lanes) with helper
4a4e4b75 merged, against the plain x64 build of the same tree. "Behind a switch": reached only from a `cpp_*` entry point (the C++
side of `RustHost`, `RustHarness`, `RustTraces`), so reference, not code to port.

## Live C++ outside `game/` and `vsdk/`, before and after stage 2

| Group | to port before (9e96e175, 2026-12-22) | to port after | behind a switch after |
|---|---|---|---|
| shim layers (`gl_shims`, `ds_shims`) | 138 functions, 20,297 instructions | 84, 8,660 | 127, 18,131 |
| Vulkan renderer (`vk_*`) | 109, 13,028 | 0 | 108, 13,330 |
| libjpeg 6b (C) | 125, 12,862 | 0 | 125, 12,862 |
| host (`modern/` display, gamma, host, keys, bink, ...) | 57, 5,005 | 3, 123 | 63, 6,219 |
| features (`experimental/`) | 51, 4,832 | 0 | 60, 5,273 |
| test harness and traces | 50, 3,257 | 50, 3,257 | 237, 55,023 |
| link support (`src/link`) | 1, 1 | 1, 1 | 1, 1 |
| glue of the Rust modules (`modern/rust_*`, round 15) | 9,839, 57,399 | 10,029, 59,133 | 168, 627 |

## What is still C++ and not behind `RustHost=0`, by name

- **host (3):** `modern_host_trace`, `modern_host_trace_init`, `modern_host_trace_on` (`modern/host_trace.cpp`): HostTrace, a test
  instrument both hosts write through (step 0 item 3; "Before the switch" list).
- **shim layers (84):** the OpenGL check-mode recorder, 58 functions, 6,931 instructions (`gl_shim_pre_*`, `gl_shim_post_*`, `gls_init`,
  `gls_text`, the helpers `begin`, `end`, `draw_arrays`, `upload`, `ints`, `reals`, `det`): stays C++ until the switch (plan step 0
  item 7); GlTrace's dispatch, 6 (`glt_glBindTexture`, `glt_glDeleteTextures`, `glt_glDrawArrays`, `glt_glDrawElements`,
  `glt_glReadPixels`, `gl_trace_frame`): the C++ GlTrace writer's entry, reached by the Rust shims as well; the DsTrace writer, 7
  (`dt_init`, `dt_hblocks_locked`, `dt_refill_unlock`, `ds_trace_host_dir`, `ds_trace_host_ini_int`, `ds_trace_host_ini_str`,
  `ds_trace_host_log`); and 13 small helpers the Rust DirectSound host calls (`ds_handle_add`, `ds_host_handle_add`, `_id`, `_remove`,
  `ds_host_hblocks`, `ds_host_line_begin`, `ds_host_line_end`, `ds_host_refill_convert`, `ds_host_refill_lock`, `_unlock`,
  `ds_shim_mode`, `gl_shim_mode`, `gl_shim_rs_fault`): the shared handle table and lock of ds_shims.cpp, which ds2's notes keep in C++
  under every define (`ds_host.md`).
- **test harness and traces (50):** `modern/sound_trace.cpp`'s call hooks around the sound library (`snd_*`, `sound_*emitter*`,
  `eax_*`, `sl_call::*`, 43) and `modern/repro.cpp`'s `rand`, `srand`, `repro_rand_get`, `modern_repro_time`, `modern_alloc_note`,
  `modern_plant_crash_init`, `plant_crash_tick` (7): the harness, unchanged by round 14 (they go with the harness at the switch).
- **link support (1):** `operator new[](unsigned long long)` (`clang_support`).
- **features, Vulkan, libjpeg:** nothing left outside the switch.

Inferred: everything above is test instrument, check-mode recorder, harness or shared state the lanes chose to keep in C++; no host
behaviour of the player build is left outside `RustHost`. The lists are in the helper's round folder (`census/host-after.tsv`); they
are not checked in (a build's output).
