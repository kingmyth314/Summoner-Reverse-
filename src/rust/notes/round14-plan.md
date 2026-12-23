# Round 14 of the Rust port: plan (2026-12-22)

Drafted on 2026-12-22 at the owner's request, after round 13 (results 2c9c56c2), by a planning agent; the lead wrote it here, and the
advisor reviewed it the same day (its points are worked in: the shim split checked, every host file named, a rehearsal for the host). *(Was: "Not launched: it waits for the owner's go.")* **The owner's go: 2026-12-22, in two stages** (answers below). *Stage 1 launched 17:52 from cdecaf43 with 8 agents and passed its gate the same evening (results at the end).* It covers the host, the round that `docs/future/rust-full-port.md` and `round13-plan.md` ("After
round 13") put between the data round and the glue round. Measured on the merged `--rust` build of round 13 (`build/link-exp-clang-x64-rust`,
2026-12-22 00:07).

## Summary

Round 14 ports our own 64-bit host. It has no Sum.exe original; its reference is the C++ host:
- display, keys, brightness, the host's settings and log;
- the movies (Bink through FFmpeg);
- the Vulkan renderer;
- the features in `experimental/`;
- both shim layers (DirectSound, ACM, mmio and the timer; OpenGL);
- the harness's remaining C++ (the eight trace and image files);
- the JPEG writer's libjpeg.

About 104,000 instructions (llvm-objdump, below) in about 16,900 lines of our own C++, plus libjpeg. By instructions that is five times
round 13's function half, but much of it is hashing and logging code.

**The main design point:** half of the checks live inside the code to be ported (`GlTrace` in `gl_shims.cpp`, `DsTrace` in
`ds_shims.cpp`; `PixTrace`, `GrTrace` and the others are host files). So the round has two stages:
- **Stage 1** moves the instruments and proves each one by running the C++ and the Rust writer on the same run (byte-identical files).
- **Stage 2** ports what they measure, each part checked against a witness that did not move in the same step.

After this round: round 15 (the glue with its 22 virtual tables; stubs for multiplayer, Direct3D and Glide), then the switch.

## Every host file, by round (Observed, the folders' listings on 2026-12-22)

| File | Round |
|---|---|
| `modern/` agent, repro, registry | already Rust (rounds 5 and 6); their C++ goes at the switch |
| `modern/` display, keys, gamma, bink, host | 14 |
| `modern/` ds_shims, gl_shims (with `include/modern/ds_shims.h`, `gl_shims.h`, `gl_redirect.h`) | 14 |
| `modern/` screen_trace, gr_trace, pix_trace, sound_trace, file_trace, table_image, globals_image, startup_lists (with `sound_trace.h`) | 14 |
| `modern/` vk_device, vk_dispatch, vk_draw, vk_tcache, vk_post, vk_scene_level, vk_scene_mesh, `vk_internal.h`, `include/modern/vk.h`, `shaders/` (7 shaders and the FSR headers) | 14 |
| `experimental/` all 11 files | 14 |
| `include/modern/` modern.h, repro_alloc.h, repro_rand.h, repro_time.h | the declarations the C++ needs; they go at the switch |
| `modern/rust_*.cpp` (105 glue files) | 15 |
| `src/link/` binkw32.c, eax.c, eax.def (import-library stubs), jpeg_stub.c (the 32-bit build's libjpeg stand-in) | the 32-bit builds' link support; not in the Rust exe (Inferred from their comments); they stay with the C++ builds |
| `src/link/` x64_stubs.c (the 64-bit build's EAX stand-in), dx7guids.c (DirectX 7 interface ids) | 15, with the Direct3D and EAX stubs |
| `src/link/` clang_support.cpp (`operator new[]` for clang) | the switch: the Rust exe needs none (Inferred) |

## What is already Rust (Observed, AGENTS.md and the notes)

- `modern/registry.cpp` (round 5, `registry.md`).
- `modern/agent.cpp` and `modern/repro.cpp` (round 6, `harness.md`; `[Debug] RustHarness=1` is the default under `--rust`, 0 picks the C++).
- The OS window, its window procedure `os_wndproc`, and input (round 7, `input_os`).
- The JPEG writer's own function (round 11, `bitmaps/port.rs`), which calls libjpeg through `extern "C"`.
- The start-up order: `main_loop.rs` calls `modern_host_init` first in `WinMain`, then the agent, repro, plant-crash and keys init in
  `LoadSettings`.

The census counts the C++ agent and repro as live only because a key picks the side at run time. They are not ported again.

## How the counts on this page differ

- The census counts live functions, each once. llvm-objdump counts every function in an object, dead ones and inline copies included;
  instructions are the disassembled lines.
- The census groups units by a regular expression (`cpp-census.mjs`, Observed) that names only seven files as harness. So `table_image`,
  `globals_image` and `startup_lists` fall into its "host" group. That is why its host grew from 50 functions and 4,649 instructions (round
  11, `cpp-left.md`) to 173 and 18,860. The real host (display, keys, gamma, bink, host) is 58 functions and 5,731 instructions by objdump.
- The census ran without `--plain`, so its game-unit "ported" column is only a name match; that does not touch the groups outside `game/`
  and `vsdk/`.

## What the counts say

**1. `node tools/cpp-census.mjs build/link-exp-clang-x64-rust --rest`** (Observed, 2026-12-22). Live C++ outside `game/` and `vsdk/`:

| Census group | Units | Functions | Instructions |
|---|---|---|---|
| glue `modern/rust_*` (round 15) | 105 | 9,918 | 56,208 |
| test harness and traces | 7 | 158 | 44,128 |
| shim layers | 2 | 139 | 21,270 |
| "host" (with the three image files) | 7 | 173 | 18,860 |
| Vulkan renderer | 7 | 109 | 12,993 |
| libjpeg 6b | 23 | 125 | 12,862 |
| features `experimental/` | 11 | 59 | 5,138 |

- **Game units, live:** `movie_play` 76, `movie_blit_frame` 228 and `gr_opengl_set_pixel_format` 29 instructions belong to this round;
  `levelrender_draw_list_d3d` 1,592 and `_glide` 1,242 to round 15's stubs.
- **Data still defined in C++:** host and other, 433 variables (1,220,981 bytes) and 37 constants (57,055 bytes); harness, 175 variables
  (181,712 bytes) and 15 constants (16,198 bytes). They move with their code.

**2. llvm-objdump per object** (Observed, 2026-12-22; every function in the object) and the source lines:

| Part | Objects (functions / instructions) | Total | C++ lines |
|---|---|---|---|
| harness instruments | screen_trace 7/11,886; table_image 119/13,901; gr_trace 38/5,738; sound_trace 56/4,951; file_trace 10/3,967; pix_trace 4/1,207; globals_image 3/389; startup_lists 1/257; experimental/repro 8/313 | 246 / 42,609 | 5,365 |
| shims | ds_shims 89/14,177; gl_shims 68/8,273 | 157 / 22,450 | 2,558 |
| host | display 19/1,921; keys 15/1,602; bink 8/983; gamma 6/908; host 10/317 | 58 / 5,731 | 1,804 |
| Vulkan | device 32/3,984; draw 25/2,292; tcache 18/1,835; post 10/1,780; scene_level 1/1,640; dispatch 29/1,056; scene_mesh 1/804 | 116 / 13,391 | 4,641 with `vk_internal.h`; 7 shaders, 233 GLSL lines |
| features | widescreen 21/2,060; controller 5/776; autosave 4/500; hires 5/413; display 3/335; cheats 5/311; exp_config 4/281; exp_hooks 3/249; levelreverb 1/129; gameopts 1/81 | 52 / 5,135 | 2,536 |
| libjpeg (compression only) | 24 objects | 137 / 14,427 | 9,558 (IJG source, not in the repository) |
| game-unit leftovers | the three functions above | 3 / 333 | |
| **to port** | | **about 104,000** | **about 16,900 own, plus libjpeg** |

Already Rust and not counted above: agent 37/5,082, repro 22/13,077, registry 9/1,141.

**3. APIs used (Observed):** FFmpeg, 26 functions loaded at run time with `GetProcAddress` (`bink.cpp`); Vulkan, 95 functions through
`vulkan-1.dll` and `vkGetInstanceProcAddr` (`vk_device.cpp`); OpenGL, about 45 OpenGL 1.1 entries and 2 ARB calls (`gl_shims.h`), the
OpenGL 2.0 calls in `gamma.cpp`, and WGL; XInput in `experimental/controller.cpp`.

## Crates (Observed in the cargo cache, 2026-12-22, unless marked)

- **Only `windows-sys` 0.61.2 and `windows-link` 0.2.1 are downloaded.** Its source declares the OpenGL 1.1 and WGL functions, GDI+,
  XInput, ACM, mmio, `timeSetEvent`, `waveOutOpen`, `ChangeDisplaySettingsExA` and `SetDeviceGammaRamp`. New features of it cost no
  download.
- **It has no DirectSound** (`DirectSoundCreate` is absent). DirectSound is declared by hand: `#[link(kind = "raw-dylib")]` to
  `dsound.dll`, `#[repr(C)]` method tables, as the owner asked on 2026-12-17. No crate.
- **`gl` is not needed:** `windows-sys` has OpenGL 1.1 and WGL, and the extensions come through `wglGetProcAddress`, as in the C++. `gl`
  would also bring `gl_generator` and its dependencies (Inferred).
- **`ffmpeg-sys-next` is not recommended.** It generates bindings with bindgen at build time, which needs libclang (Unknown if it fits), and
  it links FFmpeg, while the C++ loads it at run time. Instead: a hand-written table of the 26 function pointers and `#[repr(C)]` structs
  with only the fields used, guarded by a layout check (a small C++ program built against FFmpeg n9.0's headers prints `offsetof` and
  `sizeof`; compared with Rust's `offset_of!`).
- **`ash` 0.38 is the one crate worth its download**, for 95 functions and their structs. Approved by name but not downloaded, so the
  download needs the owner's yes. The crate is `no_std`; whether `ash` builds with `default-features = false` there is Unknown until tried
  (step 0's pilot). Without it: hand-written FFI for the 95 functions, checked against `vulkan_core.h` by the same layout check; the Vulkan
  lanes grow by about a third (Inferred).

## libjpeg: three options for the owner

Only the screenshot path calls it (`gr.cpp`, Observed), so saves are unaffected.

| Option | Crate or download | Effect on the checks |
|---|---|---|
| **A. Port the compression path** (24 files, about 9,558 lines) | none | byte-identical JPEGs; difftestable like game code (random pictures against the C library). Puts IJG-derived source in the repository; the IJG licence asks for a notice (Inferred from its README) |
| **B. GDI+ flat API through `windows-sys`** | none | other bytes: `writer-shot-jpeg`'s byte comparison becomes a comparison of decoded pixels within a tolerance (testing-only, listed) |
| C. a JPEG crate | needs the owner's OK | as B |

The plan assumes A unless the owner picks otherwise. Under B the jpeg lane shrinks to about one hour.

## Step 0: before any lane starts (helpers a and b)

1. **A side switch for the host:** `[Debug] RustHost=0|1`, default 1 under `--rust`, as with `RustHarness`. The host has one window, one
   device and one sound card, so `--rust-check` cannot run both sides; the switch lets one exe run either host, and repeatable runs compare
   0 against 1. The census learns to count the C++ behind the switch as reference.
2. **A dual mode for the instruments:** `[Debug] RustTraces=2`. The same events go to the C++ and the Rust writer, each writing its own
   file, as `RustHarness=2` did in round 6.
3. **Two new traces, written by both hosts (testing-only):** `[Debug] HostTrace=1`, one line per Win32 call of the host that changes the
   window, the display mode, the gamma ramp (hashed), the cursor clip or a thread; `[Debug] MovieTrace=1`, a hash of every frame
   `BinkCopyToBuffer` writes and every audio block given to `waveOut`.
4. **A Vulkan validation baseline** on the settled build (not checked in round 13): `repro-run --vkvalidate` sets `VulkanValidation=1` and
   counts the validation errors and warnings in `summonerfix.log`.
5. **The crates pilot (helper_b):** `ash` inside the `no_std` staticlib (if the owner says yes); the new `windows-sys` features; the FFmpeg
   and Vulkan layout-check programs; the shaders: the Rust embeds the same `glslc` output, compared byte for byte.
6. **C names:** the Rust shims keep the exact C names the C++ reference units call (`gl_shim_*`, `ds_shim_*`); the C++ shims become
   `cpp_*` behind the switch.
7. **The check-mode recorders are not ported:** `--rust-check` keeps the C++ shims' recorders for `gl_backend` and `ds_layer`. They go at
   the switch with the other check glue.

## Stage 1: the instruments (8 agents, about 4 to 6 hours, Inferred)

| Lane | Contents |
|---|---|
| traces_a | screen_trace, gr_trace, pix_trace (2,305 lines) |
| traces_b | sound_trace, file_trace, globals_image, startup_lists, experimental/repro (1,608 lines) |
| table_image | table_image (1,452 lines; its exception handler `ti_veh` reads Sum.exe addresses) |
| ds | the half of ds_shims that hashes and logs (`DsTrace`); the C++ shims call it in dual mode |
| gl | the half of gl_shims that hashes and logs (`GlTrace`, texture numbering, array state) |
| helper_a, helper_b | step 0 |
| game agent | the baselines: settled against settled under OpenGL and Vulkan (the noise), and the validation counts |

*The split was checked on 2026-12-22 (the lead read both files, Observed):* each shim file has three parts, not two. `ds_shims.cpp`: the
trace (`dt_*`, `ds_fnv`, `ds_trace_frame`, about lines 164 to 340), the check-mode recorder (`ds_shim_rec_*`, `replay_*`, about 377 to
690) and the forwarding proxies (from `ds_shim_DirectSoundCreate`, line 693). `gl_shims.cpp`: the check-mode recorder (`gls_*`, lines 110
to 402), the trace (`glt_*`, 424 to 828) and stubs; the forwarding shims are generated from the call list in `gl_shims.h` (an X-macro). So the trace halves can move alone,
the recorders stay C++ (step 0 item 7), and stage 2 ports the forwarding.

**Gate:** in dual mode every instrument writes byte-identical files on at least 30 scenarios that between them use every trace key, and
each lane's three planted faults (a wrong hash seed, a skipped field, an epoch off by one) are caught. If not, stage 2 does not start on
the part whose witness failed.

## Stage 2: the host itself (7 more agents, about 6 to 9 hours to merged, Inferred)

| Lane | Contents | Witness that did not move |
|---|---|---|
| ds (continues) | the DirectSound proxies (method tables in `vsdk/snd/ds.h`'s slot order, `QueryInterface` wrapping, never freed), ACM with its enumeration trampoline, mmio, the timer | `DsTrace`, proven in stage 1. `SoundTrace` sees only the game side, so a test-only `[Debug] DsReadBack=1` asks the device back after each Set call and logs the answer |
| gl (continues) | the 47 forwarding shims, `gr_opengl_set_pixel_format` | `PixTrace` and captures; `GlTrace` |
| display | display.cpp (window modes, exclusive mode, viewport mapping, captures), gamma.cpp (brightness pass, ramp, badge), host.cpp (ini, address table, log) | `PixTrace` under OpenGL and Vulkan, `HostTrace`, the state trace |
| keys | keys.cpp (bindings, console keys, speed key, the hotkey and ini-watcher threads), experimental/controller.cpp | the state trace with each ini section set; difftests of the parsers and the pad mapping |
| movies | bink.cpp, `movie_play`, `movie_blit_frame` | `MovieTrace`; outside the game, a difftest of the eight Bink calls on every movie (each frame in both surface types, the audio) |
| vk_a | vk_device (instance, validation and its debug callback, swapchain, frames, exclusive full screen), vk_post (FSR, downscale, brightness), shaders | `GrTrace` in, `PixTrace` and captures out; validation 0 errors and 0 warnings on both builds |
| vk_b | vk_dispatch, vk_draw, vk_tcache, vk_scene_level, vk_scene_mesh | as vk_a |
| features | autosave, cheats, widescreen, gameopts, hires, levelreverb, display (frame cap, vsync), exp_config, exp_hooks | difftests of the pure parts; scenarios with each key on; `FileTrace` for the autosave files |
| jpeg | option A, the compression path | difftest against libjpeg on random pictures (byte-identical), with mutants; `writer-shot-jpeg` |

The stage 1 porters who are left move into stage 2 lanes or check the merge. The multiplayer screens are not ported (owner).

## Risks

- **Threads.** The stream timer calls back from a multimedia-timer thread; the Rust uses the same locking as the C++. The keys threads write
  game state while the game thread reads it; the C++ has that race too, and the Rust keeps the behaviour with explicit atomics. With
  `panic = "abort"` a panic on any thread ends the game with no message.
- **Callbacks from Windows.** `os_wndproc` (Rust since round 7) calls into the host, and the host's own `SetWindowPos` and display changes
  send messages back into it at once. That re-entry rules out Rust `&mut` references to host state: raw statics only, as in the other lanes.
  Also the ACM trampoline, the timer, `ti_veh` and the Vulkan debug callback, each with `extern "system"`.
- **COM-like method tables.** DirectSound and its EAX property set: hand-written tables, slot order checked against `ds.h` by a layout test.
  The proxies are never freed, as in the C++. WIC is avoided; GDI+ under option B is flat.
- **The GPU.** Only one GPU was ever tested (`vulkan-renderer.md`). Synchronisation faults may show only elsewhere, so a few runs with the
  layer's synchronisation validation are added (Inferred that the SDK allows it). Resize, minimise, focus and exclusive mode cannot be made
  repeatable: the game agent runs a written checklist on both builds.
- **Start-up order.** `modern_host_init` first, then the init calls; the window before the renderer; Vulkan falls back to OpenGL if it
  fails; FFmpeg loads at the first `BinkOpen`; the features start at the first frame. Checked by `HostTrace`'s first lines and
  `tools/init-trace.mjs`.
- **An instrument and what it measures moving together:** prevented by the two stages.

## How it is accepted

- **Stage 1:** the gate above.
- **Per lane:** the witness is identical between settled and `--rust`, and between `RustHost=0` and `1` in one exe; three planted faults
  caught, at least one in the forwarding only (a wrong blend factor, volume or pan, a frame off by one); difftests with mutants for the pure
  parts.
- **A rehearsal for the host:** `RustHost` is a switch at run time, so it does not prove that the exe links without the C++ host. Each
  host lane adds its files to `--retire` (as the game lanes did), and the rehearsal exe must link with `unresolved 0` and play the batch.
- **The instruments in dual mode at the merge:** the merged batch, or at least 100 scenarios of it, also runs with `RustTraces=2`, so a fault
  in a Rust instrument cannot hide a fault in the Rust host.
- **At the merge:** the whole batch (416 scenarios and the editor's 14) on four builds; Vulkan on at least 30 scenarios with validation
  counted, 0 errors and 0 warnings on settled and `--rust`; each display and brightness mode at least once; movies with `MovieTrace`; saves
  both ways; the sweep (0 lost), `check.mjs`; speed within 5%.
- **The census afterwards:** no live C++ outside `game/` and `vsdk/` except the glue (round 15), multiplayer, Direct3D and Glide, and the
  C++ behind `RustHost=0`, `RustHarness=0` and `RustTraces=2`; the host's and harness's data defined in Rust; every exception listed by
  name.

## Added to "Before the switch" (when launched)

- `[Debug] RustHost`, `RustTraces=2`, `HostTrace`, `MovieTrace`, `DsReadBack` and the C++ host's matching hooks: they go with the harness.
- The FFmpeg and Vulkan layout-check programs: test tools.
- Under option B, the tolerance comparison of `writer-shot-jpeg`; under A, the IJG notice in the docs.
- The shims' check-mode recorders stay C++ until the switch.

## Runs on the owner's desktop

The display-mode, exclusive full-screen, gamma-ramp and movie-sound checks change the real screen and the sound card. The game agent runs
them only in a time window the owner gives, and writes down how the screen comes back after a crash: the C++ host restores the gamma ramp
when the window closes (`gamma.cpp`); if the game dies, the ramp stays until Windows resets it (sign out, or a display mode change). Each
such run ends by checking the ramp is the original (Inferred that a small tool can read it back with `GetDeviceGammaRamp`).

## Time (Inferred)

- Stage 1: 4 to 6 hours (round 6 ported 2,633 harness lines with one agent in about 3 hours).
- Stage 2: 6 to 9 hours to merged; the largest lanes are about 2,000 lines, with hardware tests that cannot be difftested.
- The batch with the Vulkan, display-mode and movie runs: about 8 hours (round 13: 6 h 40 min for 416 scenarios on four builds).
- **In all, about 18 to 24 hours from launch.** If stage 2 runs long, Vulkan becomes a round of its own; nothing else depends on it.

## The agents (15)

Stage 1 (8): helper_a, helper_b, traces_a, traces_b, table_image, ds, gl, the game agent. Stage 2 adds 7: display, keys, movies, vk_a, vk_b,
features, jpeg. The lead merges, keeps the counts and checks every folder every 30 minutes. The game slot is the bottleneck.

## Questions for the owner

**The owner's answers (2026-12-22):**
1. Go, in two stages with the gate after stage 1.
2. `ash` may be downloaded (helper_b, step 0).
3. `gl` and `ffmpeg-sys-next` are dropped, as they are no longer needed.
4. libjpeg: option A, port the compression path (with the IJG notice).
5. The test-only hooks may be added.
6. The runs that change the owner's screen or sound card (display modes, exclusive full screen, the gamma ramp, movie sound) go at the start
   of stage 2, where possible in one block; the lead tells the owner before they start.

The questions as asked:

1. Go for round 14 in two stages, with the gate after stage 1?
2. May helper_b download `ash` 0.38? Without it, Vulkan is hand-written FFI.
3. Leave out `gl` and `ffmpeg-sys-next` (`windows-sys` and a hand-written table cover them, with no download)? Both were approved earlier
   (2026-12-17, 2026-12-18); if the owner agrees, the two rows of "Before the switch" that name `gl` change.
4. libjpeg: A (port, byte-identical, IJG-derived source in the repository), B (GDI+, other bytes) or C (a crate)? Under A the public repository
   gets a second piece of third-party code (AGENTS.md says the only one is AMD's FSR headers) and the IJG notice.
5. The test-only hooks in the C++ host (`HostTrace`, `MovieTrace`, `DsReadBack`, the dual trace mode): allowed, as `GlTrace` and `DsTrace`
   were in rounds 9 and 10?


Main files: `src/decomp/modern/ds_shims.cpp`, `gl_shims.cpp` (with `include/modern/gl_shims.h`), `vk_device.cpp`, `display.cpp`;
`src/rust/pathfinding/Cargo.toml` and `src/rust/pathfinding/src/main_loop.rs` (the start-up order).

## Stage 1 results (2026-12-22, 17:52 to about 21:00)

**The gate is passed (Observed).** All eight agents finished; their work is on main (874cf79f, the last lane merge).
- **Dual mode on the merged main** (`RustTraces=2`, `--rust`, 30 scenarios under OpenGL and 10 under Vulkan, every trace on): 399 of 400 C++/Rust file
  pairs byte-identical, the repro check 0 differences in every run. The one pair that differed was the screen trace of `writer-files-save-reload` at
  frame 2,042, after the scenario's last frame (1,800), during the run's shutdown: the C++ writer read `pending 0`, the Rust one `pending 1`. Two
  dual re-runs were identical (**Inferred:** the two writers read a value that changes between their reads; stage 2 can let both read one snapshot).
- **Per lane:** traces_a (screen, Gr, Pix) 45 scenarios, 135 pairs, 9 of 9 planted faults caught; traces_b (sound, file, globals image, start-up
  lists, repro clock) 30 scenarios, 120 pairs, its faults caught (fault 1 shows only where `eax_set_listener_props` runs, which no scenario
  calls); table_image 29 runs; ds 13 sound scenarios and an out-of-game difftest on the real shims; gl 18 scenarios and a difftest over all 48
  entry points. Each lane has a difftest of its number printing against the C runtime.
- **Settled against `--rust`** (`RustTraces=0`, every trace): 30 of 30 after the re-run (one odd picture cell, gone in the re-run; the known path grid).
- **Vulkan validation** (`repro-run --vkvalidate`, new): 0 errors and 0 warnings in all 20 runs, 10 settled and 10 `--rust`.
- **The rehearsal** (`--retire`, 71 modules: round 13's 68 and traces_a, traces_b, table_image): links with `unresolved 0`, 5 of 5 identical.
- **Step 0:** the `RustTraces` and `RustHost` switches; `HostTrace` (settled = `--rust`, 10 lines each); the census counts C++ behind a switch as
  reference; `ash` 0.38.0 builds in the `no_std` library behind `host_vulkan` (one crate fetched, checksum in `host-crates.md`), with a small
  allocator over the C heap; 18 `windows-sys` features (no download; no `DirectSoundCreate`, so DirectSound is declared by hand); `tools/host-ffi-check.mjs`
  (966 lines: FFmpeg's 55 fields, Vulkan's 99 structures, the 7 shaders, all agree); the C-names device proved on a throw-away branch.
- **Found in passing:** the 32-bit clang build had not compiled since 2026-12-20 (two atomics in `modern/repro.cpp` that VC6's headers lack); fixed
  with compiler built-ins (ab83dc81).

**Carried to stage 2:** the screen trace's shutdown read; the C++ argument words of `DsTrace`'s call lines (still C++ in stage 1); `traces_b`'s layout
table to become Rust constants before the switch; its thread freeze for the dual-mode globals image (Inferred safe, not proved); the desktop runs
(display modes, exclusive full screen, gamma, movie sound) at the start of stage 2, after the owner is told.

## Stage 2 results (2026-12-22 21:56 to 2026-12-23 about 12:00)

**All ten lanes passed their acceptance and are on main (4095663a, the last merge, 02:45); the merged batch passed (Observed).** Each lane
renamed its C++ `cpp_*` behind `RUST_HOST_<PART>`, kept it whole as the reference, and lets `[Debug] RustHost=0|1` pick the side in one exe.
`--retire` now takes 80 modules (round 13's 68, stage 1's three, the nine `host_*` rows) and links with `unresolved 0`.

| Lane | What moved to Rust | Notes |
|---|---|---|
| helper | the host-part defines, cargo features and retire rows; the screen trace's one snapshot; `traces_b`'s layout as 129 Rust constants; glslc's short output path; the census | `host-cnames.md`, `host-census-r14.md` |
| ds2 | the 61 `ds_shim_*` (DirectSound, ACM, mmio, timer) and every argument word of `DsTrace`; new `[Debug] DsReadBack` | `ds_host.md` |
| gl2 | the 48 `gl_shim_*` and `gr_opengl_set_pixel_format` | `gl_host.md` |
| display | `modern/display.cpp`, `gamma.cpp`, `host.cpp` | `display_host.md` |
| keys | `modern/keys.cpp`, `keynames.h`, `experimental/controller.cpp` | `keys_host.md` |
| movies | the eight Bink calls through FFmpeg, `movie_play`, `movie_blit_frame`; new `[Debug] MovieTrace`, `MovieSilent` | `movies_host.md` |
| vk_a | `vk_device.cpp`, `vk_post.cpp` (with `ash`), the shared Vulkan state | `vk_host.md` |
| vk_b | `vk_dispatch.cpp`, `vk_draw.cpp`, `vk_tcache.cpp`, `vk_scene_level.cpp`, `vk_scene_mesh.cpp` | `vk_host_vk_b.md` |
| features | the nine files of `experimental/` but `controller.cpp` and `repro.cpp` | `features_host.md` |
| jpeg | libjpeg 6b's compression path (22 of 24 files; progressive and transcoding left out, unreachable) | `jpeg.md`; IJG notice in `docs/credits.md` |

**Per lane (game2's acceptances, `RustHost=0` against 1 and settled against `--rust`):** every lane identical on its scenarios in every trace,
after re-runs of single-run noise; each lane's three planted faults caught in the game (some after a new fault or scenario: vk_a 1, features
1 to 3, keys 1, ds2 2). Each lane has an out-of-game difftest with 0 differences and its mutants caught (movies 11/11, keys 13/13, display
18/18, vk_b 12/12, features 29/29, jpeg 29/29, gl2 and ds2 by faults and controls).

**The merged batch (game2, 02:24 to 11:50, on 4095663a):**
- 421 scenarios on four builds (settled, `--rust`, `--rust-check`, `--retire` 80): settled = `--rust` = `--retire` in every repeatable trace.
- The four scenarios that crash in every build since rounds 5 and 6 crash again, settled included (**Unknown** cause).
- Table image: the path grid and door records of 25 level scenarios differ between the settled build and the Rust builds, and between the Rust
  builds, with state and pictures identical (**Inferred:** pointer bytes, the known class).
- `--rust-check` only: `keys-bindings-mouse` makes one extra random call from frame 423 (3 of 3 runs), and `writer-ls-jadetemple-v2` differs in
  pixels at frames 6,420 and 6,480 (3 of 3). Neither shows in `--rust` or the rehearsal exe; cause **Unknown**.
- Vulkan: 30 scenarios with `--vkvalidate`, 0 errors and 0 warnings on 60 of 60 runs. Dual (`RustTraces=2`), 100 scenarios: 990 of 990 file pairs
  identical. Editor: 42 of 42. Saves: each build loads the other's, 900 identical frames; `Sum-orig.exe` loads the `--rust` save and walks.
- `Antialiasing=4` is not repeatable even settled against settled, on both renderers: leave it out of byte comparisons.
- game2's cleanup deleted the traces of 113 scenarios mid-run; 85 were run again on all four builds, the other 28 are judged from its saved first pass.

**Found in the round:**
- The desk block's "no ramp in an OpenGL window" was the scenario: `writer-options-playmenu` clicks at the borderless window's positions, so in
  `Mode=Window` the options screen never opened (display lane). The fixed scenario `display-window-options` goes to the desktop block.
- A NaN `XpMultiplier` became `INT_MIN` in the C++ and 0 in the first Rust (features difftest); the Rust now gives the C++'s result.
- vk_b's Rust first allocated two buffers from the C heap; the C++ allocates them with the game's `operator new`, so unused bytes of the model
  pools differed in the globals image. Fixed (b0382dab).
- gl2's fault 1 (a wrong blend factor) also changed the game state in `walk-masad` from frame 3,022 (**Unknown** why).
- The keys watcher's loop (in the C++, kept): an ignored `[ConsoleKeys]` line is logged at each reload, and that write starts the next reload.
- glslc cannot write a path over 260 characters (fixed by a short temporary file, 4a4e4b75).

**Speed (Observed; the lead, nothing else running, 10 rounds after a warm-up, on 4095663a):** the median of the per-round ratios, `--rust`
against plain: `levels48` -0.8%, `writer-pyrul_machival-machival-fight` -2.4%, `writer-ls-wolong2` -0.8%.

**The second desktop block (2026-12-23 13:40 to 14:45, 79 runs, settled, `RustHost=0` and `--rust`):** every repeatable run identical across the
three in every mode, brightness method and movie case, and against the first block's reference; every planted fault caught; the gamma ramp
equal to the saved one after each run. Details: [rust-port.md, round 14](../../../docs/future/rust-port.md#parallel-round-14-2026-12-22-to-23).
After the exclusive 1080 Vulkan run at 14:37 the test machine's audio endpoints read "not present" (Unknown cause).
