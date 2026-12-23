# display: the window, brightness and settings host in Rust (round 14 stage 2, 2026-12-22)

Plan: [round14-plan.md](round14-plan.md), stage 2, lane `display`. Module `src/rust/pathfinding/src/host_display.rs` and folder
`host_display/` (cargo feature `host_display`, C++ define `RUST_HOST_DISPLAY`, both set by `--rust`, `--rust-check`, `--retire`);
glue `src/decomp/modern/rust_host_display.cpp`; retire row `host_display` (`RUST_HOST_DISPLAY_RETIRED`, feature
`retired_host_display`).

## What moved

The three host units, every function (Observed in the source, 2026-12-22):
- `modern/host.cpp`: `modern_host_init` (the paths, SummonerFix's detection, the address table, `RustTraces`, `RustHost`,
  `TestSaves`, the start-up calls of the globals image and the start-up lists), `modern_log`, `modern_ini_int` / `_str`,
  `modern_dir`, `modern_ini_path`, `modern_save_folder`, `modern_sum_va`, `modern_host`, and the extern "C" switches
  `modern_rust_host`, `modern_rust_traces`, `modern_rust_trace_path`;
- `modern/display.cpp`: the window modes (borderless, window, exclusive with its display mode), activation, the antialiased
  pixel format (the probe window), the output map, the viewport and read-back mapping, the bars, the captures (OpenGL and
  Vulkan), the mouse mapping, the agent's cursor;
- `modern/gamma.cpp`: `[Display] Brightness` (the OpenGL 2.0 shader pass, the monitor ramp, the Vulkan back end's choice)
  and the fast-mode badge.

## How the switch works

- Under `RUST_HOST_DISPLAY` each unit's public functions are renamed `cpp_*` by a `#define` block after its includes (the
  bodies are untouched, the C++ stays whole as the reference, owner 2026-12-17); the glue defines the public C++ names, which
  every caller keeps (gr.cpp, gr_opengl.cpp, the mouse and OS units, agent.cpp, the Rust ports' glue, vk_device.cpp,
  vk_post.cpp, gl2's Rust shims by their C++ symbols), and calls `rs_host_display_*` or `cpp_*`.
- **`[Debug] RustHost` is read by the Rust itself.** `modern_host_init` is the first call of WinMain; the glue's version calls
  `rs_host_display_init`, which computes the paths and SummonerFix's check, reads `RustHost` and, under 0, returns (the glue
  then runs `cpp_modern_host_init`, which does everything again in the C++ statics). Under 1 the Rust does the whole init.
  The value is fixed from then on, so the two hosts' statics never mix. Before the init both sides answer as the C++ did
  before its init (empty paths).
- **The extern "C" switches** are defined by the Rust (`#[no_mangle]`), as host-cnames.md rule 1 asks: `modern_rust_host`
  returns the value read (the same in both hosts); `modern_rust_traces` and `modern_rust_trace_path` forward to the C++'s
  under `RustHost=0` (`dh_cpp_*`, not in the rehearsal).
- **`modern_log` stays a C++ variadic function in the glue** (stable Rust cannot define a C variadic function). It formats
  the message once with `_vsnprintf` into 2,048 bytes; under 1 the Rust stamps the time and cuts and writes it exactly as
  host.cpp does (a message over 1,008 bytes is the time stamp alone: the C++'s `_vsnprintf` returns -1 there); under 0 it
  goes to `cpp_modern_log("%s", msg)`, which gives the C++'s own line (difftested, row `log`).
- The rehearsal (`--retire host_display`): the three units are compiled out (`HOST_DISPLAY_CPP` 0), the glue calls the Rust
  alone, and the Rust (`retired_host_display`) treats itself as on whatever `RustHost` says; `modern_rust_host` still answers
  the ini's value, for the other lanes.

## Rules kept

- **Raw statics only:** `SetWindowPos`, `ShowWindow` and the display changes send messages back into `os_wndproc` and from it
  into `modern_window_activate` before they return; no reference to host state is held across a Win32 call. The agent
  thread's cursor and capture request are atomics (the C++'s `Interlocked*`), the capture path a raw buffer written before
  the flag, as in the C++.
- **Callbacks:** the two `atexit` handlers (`exclusive_leave`, `ramp_at_exit`) are `extern "C"`; the probe window's class takes
  `DefWindowProcA` itself (`extern "system"`).
- **No allocation but the C heap** (`malloc` / `calloc` / `realloc` / `free`), as the C++ (AGENTS.md: nothing from the game's
  `operator new`). Nothing panics: slices are checked, the Win32 and OpenGL calls are declared by hand with the C prototypes
  (`host_display/sys.rs`; windows-sys's `DEVMODEA`, `PIXELFORMATDESCRIPTOR`, `POINT`, `RECT`, `SYSTEMTIME`, with size checks).
- **The log and the host trace lines are the C++'s byte for byte:** the printf conversions they use (`%d`, `%lu`, `%#lx` with
  its "0" for zero, `%08x`, `%.4f`, `%.2f`, `%g`) are in `cfmt.rs`, difftested against the C runtime (row `fmt`).

## Faults (test only, `[Debug] RustDisplayFault=1..3`, read under RustHost=1)

All three are in the forwarding: the arguments the Rust gives OpenGL or Win32.
1. every mapped viewport one pixel to the right (`glViewport`): the picture (PixTrace);
2. the window one pixel narrower at set-up (`SetWindowPos`): HostTrace's line and the picture;
3. the bars cleared dark blue instead of black (`glClearColor`): the picture wherever there are bars (the test folders'
   2560x1440 borderless window has bars beside the 4:3 game).

## The desk block's finding (2026-12-22, Observed)

"OpenGL with `Mode=Window` and `Brightness=Ramp` never sets the ramp" is the scenario, not the host: in
`b-ramp-window-options-playmenu` the options screen never opened (the command log has screen 9 at frame 240 and screen 8 at
3,340, where borderless has screen 12; the screen trace has no `S12` line, borderless 197). `writer-options-playmenu`'s click
positions are capture pixels of the 2560x1440 borderless window; in a 1600x1200 window (scale 1.5625, no bars) the play
menu's Options click (637, 418) lands on game pixel (815, 535) instead of (509, 445). So `gr_gamma` stayed 1.0 and
`modern_brightness` returned before `ramp_apply`; its foreground check was not involved (`info`: foreground=1). No host
change; the Rust keeps the C++ behaviour. A window-mode ramp run needs window-mode positions (`R14\lead\desk2.md`).

## Checks

- **Difftest** `tools/rust-host_display-difftest.mjs` (out of the game): the units' own code, extracted from their source by
  the tool (get_map, round_int, window_rect with the real `AdjustWindowRect`, the viewport edges, the box filter, both capture
  down-samplings, the BMP headers, modern_log's line, the address table's `fscanf` loop, `qsort` and look-up, the ramp's loop,
  the FNV hash, the glue's formatting) and the C runtime's printf, against `pure.rs` / `cfmt.rs`, with mutants
  (`--mutate all`). Results below.
- **In the game** (game2): RustHost=0 against 1 in one exe and settled against `--rust`, PixTrace, HostTrace, the state trace,
  GlTrace, the captures; OpenGL and Vulkan; the faults. Results below.
- **Desk runs** (the lead's block): `R14\lead\desk2.md`.

## Results

**Builds (Observed 2026-12-22, commit 04f406cb):** `--rust`, `--rust-check` and `--retire host_display` each `unresolved 0; multiply defined 0`
(x64 clang, experimental). The rehearsal: `retired host_display: .text kept modern/display.cpp 0, modern/gamma.cpp 0, modern/host.cpp 0,
modern/rust_host_display.cpp 1029 bytes`. In the `--rust` map the public `modern_rust_host` / `modern_rust_traces` are the Rust object's and
`cpp_modern_rust_host` / `cpp_modern_rust_traces` the C++'s. Not built by this lane: plain, settled and the 32-bit builds (the units compile
there as before: no define of this lane reaches them; Inferred).

**Difftest (Observed 2026-12-22, 0f1117f4):** 200,000 cases, every row 0 differences (map 200,000; window_rect 50,000; viewport 200,000; box
12,500; capture 24,734; bmp 12,367; scan 3,125 address tables; sum_va 25,000; log 50,000; fmt 400,000; ramp 12,500; fnv 12,500). Mutants: 18 of
18 caught (`sumva-size` only after the look-ups were also aimed at a row's end, 0f1117f4). Found on the way, in the test, not the port: two
equal Sum.exe addresses in a table sort differently under `qsort` and Rust's `sort_unstable` (the look-up then finds another row); the
`.addr` files have none twice (Observed: 8,783 rows, 0 repeated), and the difftest now writes distinct ones. `cargo test --features
host_display host_display`: 6 passed.

**In the game (Observed 2026-12-23, game2, exe of 04f406cb; settled = main e2e56b0c):** every run with HostTrace, PixTrace, GlTrace,
GrTrace, the state, screen, sound, file, table and globals traces, captures.
- OpenGL, the folders' 2560x1440 borderless window, 13 scenarios (saves and loads with thumbnails, menus, the world map, captures, level
  loads, a cutscene, `writer-shot-jpeg` in a 1280x960 window, `display-badge`): RustHost=0 against 1 in one exe identical on all 13 (every
  trace and every capture); settled against `--rust` identical on 12, and on `writer-saveload-playmenu-v3` one picture of 91 differed in
  settled alone (h0 = rust), which a re-run (settled twice, h0, rust) did not repeat. Host traces identical once the focus lines of parallel
  runs are left out (game2's filter); `summonerfix.log` differs between the hosts only in the `RustHost=1` line (and the globals image's
  size by 1 KB, the Rust's own statics).
- Vulkan, 6 scenarios: h0 against rust identical on all 6. `display-badge`'s first version gave settled a different frame 240 (2 cells):
  its speedkey came on a hashed frame, at a moment of the hotkey thread (the scenario's fault; fixed in ee71344d, then identical in
  OpenGL and Vulkan, set = h0 = rust).
- Antialiasing=4 (OpenGL, 2): the pictures differ in every pair, settled against h0 too (both C++): MSAA is not repeatable here, as game2
  found for Vulkan. The probe window's `CreateWindowA` / `DestroyWindow` lines are in all three hosts' traces.
- The faults, on 3 scenarios each: 1 (viewport) and 3 (bars) make every PixTrace frame differ (108 and 36 cells) with GlTrace the same
  (forwarding only), 2 (window narrower) every frame (117 cells) and the host trace's `SetWindowPos ... 2559 1440` line. 3 of 3 caught.
- The rehearsal exe (`--retire host_display`) against `--rust`: identical on the 3.
- Not run by game2: `Brightness=Shader` (a gamma scenario): in `R14\lead\desk2.md` with the window modes, exclusive and the ramp.
