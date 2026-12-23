# The host's crates and interfaces: round 14, step 0 (helper_b, 2026-12-22)

Round 14's plan (`round14-plan.md`, step 0 items 4 and 5) asked for the crates stage 2 needs, a check of every structure the host shares
with FFmpeg and Vulkan, the shaders' words, and a count of the Vulkan validation layer's messages. Nothing here is used by the game yet:
the stage 2 lanes (movies, vk_a, vk_b, display, keys, ds, gl) build on it.

**Summary** (all Observed on 2026-12-22 unless marked):
- **`ash` 0.38.0 builds inside the `no_std` static library**, with `default-features = false` (no loader, no `std`), behind the cargo
  feature `host_vulkan`. It needs `alloc`, so the library got its first global allocator (`host_ffi/c_alloc.rs`, the C runtime's heap),
  only under that feature. The one download: `ash` itself, no other crate.
- **`windows-sys` has every Win32 function the C++ host calls** once 18 features are added (195 functions; a test names each one).
  It has **no DirectSound**: stage 2 declares `DirectSoundCreate` and the method tables by hand, as planned.
- **`tools/host-ffi-check.mjs`** compares Rust and C: FFmpeg (8 structures, 55 fields, 16 constants), Vulkan (99 structures, 787
  fields, ash's types against `vulkan_core.h` 1.4.363), the shaders (7, 7,535 words). All agree; three planted faults are caught.
- **`repro-run.mjs --vkvalidate`** counts the validation layer's errors and warnings. The settled build gives 0 and 0 on two scenarios.

## 1. ash

| | |
|---|---|
| Cargo.toml | `ash = { version = "=0.38.0", default-features = false, optional = true }`; feature `host_vulkan = ["dep:ash"]` |
| Fetched (cargo, 17:55) | `ash v0.38.0+1.3.281`, nothing else (`libloading` belongs to the feature `loaded`, which is off) |
| Cargo.lock | `name = "ash"`, `version = "0.38.0+1.3.281"`, `source = "registry+https://github.com/rust-lang/crates.io-index"`, `checksum = "0bb44936d800fea8f016d7f2311c6a4f97aebd5dc86f09906139ec848cf3a46f"` |
| Its features | `default = ["loaded", "debug", "std"]`; off here: `loaded` (libloading), `debug` (`Debug` on every structure), `std`. `linked` (link `vulkan-1` at build time) is off too: the C++ loads `vulkan-1.dll` at run time, and so will the Rust |
| `src/rust/game/Cargo.lock` | unchanged: an optional dependency of a path dependency that no feature turns on is not locked there |

**The first build failed:** `error: no global memory allocator found but one is required; link to std or add #[global_allocator]`.
`ash` is `no_std` without `std`, but it says `extern crate alloc;` (its `enumerate_*` calls return `Vec`s). The crate had no allocator,
because nothing before needed `alloc`. `host_ffi/c_alloc.rs` adds one under `host_vulkan` only (and not in tests or `std_host`, where
`std` brings its own):
- alignment up to 16 goes to `malloc` / `calloc` / `realloc` / `free` (the x64 CRT aligns `malloc` to 16), more to `_aligned_malloc` /
  `_aligned_free`; `dealloc` picks the free by the same test on the layout it is given;
- the C runtime's heap, not the game's `operator new`, which allocates from the level's pool (AGENTS.md).

Then `cargo build --release --target x86_64-pc-windows-gnullvm --features host_vulkan` (target folder `build/rust-pathfinding-host_vulkan`)
built `libpathfinding.a` with `rs_host_vk_pilot` defined and `malloc` / `_aligned_malloc` undefined (llvm-nm), no `std` symbol. The pilot
(`host_ffi/vk_pilot.rs`, never called) fills `ApplicationInfo` and `InstanceCreateInfo` as `vk_device.cpp` does and makes ash's function
tables with `Entry::from_static_fn` from a `vkGetInstanceProcAddr` pointer, the way stage 2 will. Not done: an exe linked with the feature
(the library refers to all of the game's C++, so only a link build can link it; link-build has no switch for it yet: helper_a owns it).

## 2. windows-sys features

Added to the dependency (no download, the same 0.61.2 source): `Win32_Globalization`, `Win32_Graphics_Gdi`, `Win32_Graphics_OpenGL`,
`Win32_Security`, `Win32_Storage_FileSystem`, `Win32_System_Com`, `Win32_System_Diagnostics_Debug`, `Win32_System_IO`,
`Win32_System_Kernel`, `Win32_System_LibraryLoader`, `Win32_System_Memory`, `Win32_System_Performance`, `Win32_System_SystemInformation`,
`Win32_System_Threading`, `Win32_UI_ColorSystem`, `Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_Input_XboxController`,
`Win32_UI_WindowsAndMessaging`. Already there: `Win32_Foundation`, `Win32_Media`, `Win32_Media_Audio`, `Win32_Media_Multimedia`,
`Win32_System_Registry`, `Win32_System_WindowsProgramming`.

How they were found: every identifier followed by `(` in `modern/*.cpp` (not `rust_*`), `experimental/*.cpp` and `include/modern/*.h`,
matched with the functions windows-sys declares (16,263 `link!` lines). 196 matched; one is a false match (`send` is a static function of
`controller.cpp`). Eight needed a second feature for a parameter's type: `CreateFileA`, `CreateDirectoryA`, `RegCreateKeyExA`,
`CreateThread`, `CreateProcessA` (`Win32_Security`), `ReadFile`, `WriteFile` (`Win32_System_IO`), `AddVectoredExceptionHandler`
(`Win32_System_Kernel`). The test `host_ffi::win32_check::host_win32_functions_exist` names all 195; it compiles and passes.

| Area | Feature | Functions (some) |
|---|---|---|
| OpenGL 1.1, WGL, pixel formats | `Win32_Graphics_OpenGL` | 73: `glBegin` ... `glViewport`, `wglCreateContext`, `wglGetProcAddress`, `ChoosePixelFormat`, `SwapBuffers` |
| GDI, display settings, monitors | `Win32_Graphics_Gdi` | 18: `ChangeDisplaySettingsA`, `EnumDisplaySettingsA`, `MonitorFromWindow`, `CreateDIBSection`, `TextOutA` |
| gamma ramp | `Win32_UI_ColorSystem` | `GetDeviceGammaRamp`, `SetDeviceGammaRamp` |
| XInput | `Win32_UI_Input_XboxController` | types only: `controller.cpp` loads `xinput1_4` / `1_3` / `9_1_0` at run time; windows-sys's own `XInputGetState` would import `xinput1_4.dll` at load time, so stage 2 keeps the run-time load |
| waveOut, ACM | `Win32_Media_Audio` | 20: `waveOut*`, `acmDriverEnum`, `acmStreamOpen` ... |
| mmio | `Win32_Media_Multimedia` | 9: `mmioOpenA`, `mmioDescend`, `mmioRead` ... |
| multimedia timer | `Win32_Media` | `timeSetEvent`, `timeKillEvent`, `timeBeginPeriod`, `timeEndPeriod`, `timeGetTime` |

**DirectSound:** no `DirectSoundCreate` and no `IDirectSound` anywhere in windows-sys 0.61.2 (grep of its source: only two property-set
GUIDs named `KSPROPSETID_DirectSound3D*` in `Media/KernelStreaming`). Stage 2's ds lane declares it by hand (`raw-dylib` to `dsound.dll`).

**A cost, Observed:** windows-sys's functions are `raw-dylib` imports, and rustc writes one import member into `libpathfinding.a` for every
function of every enabled feature (`registry.md`). The library had 968 members (671 of them imports) before; with all 18 new features
it has 5,459 (5,162 imports; 21.4 MB against 20.7 MB). The linker takes only those referenced:
- `link-build --config experimental --compiler clang --arch x64 --rust` (18:22 to 18:34, a full recompile): `unresolved 0; multiply defined 0`,
  `.addr` written;
- the exe imports the same 452 functions from the same DLLs as main's `--rust` exe of cdecaf43 (llvm-objdump `-p`). Only the case of five DLL
  names differs (`GDI32.dll`, `KERNEL32.dll`, `OPENGL32.dll`, `USER32.dll`, `GLU32.dll` here, lower case in main's): the import descriptor
  now comes from llvm-mingw's import libraries, not from the Rust library's members (Inferred). Windows compares DLL names without case;
- that exe plays both trial scenarios under `--vkvalidate` (section 4).

## 3. tools/host-ffi-check.mjs: the layouts

`node tools/host-ffi-check.mjs [--gen] [--gen-dir DIR] [--fault 1|2|3] [--keep]`, under the build lock (it builds a C++ program and runs
`cargo test`). Its two sides print the same lines: `T size N align A` (complete types), `T.field offset size`, `const NAME value`, `spv NAME
N words...`; any line that differs, or is on one side only, fails the check.
- **C side:** a program the tool writes to `build/host-ffi/` and builds with llvm-mingw's `x86_64-w64-mingw32-clang++` against
  `FFMPEG_DIR\include`, `VULKAN_SDK\Include` and the link build's `vk_shaders.h`.
- **Rust side:** `cargo test --release --features host_vulkan host_ffi_dump` (target folder `build/rust-host-ffi`), which writes its lines to
  the file in `HOST_FFI_OUT`. Without that variable the test does nothing, so a plain `cargo test` passes.

**FFmpeg** (`host_ffi/ffmpeg.rs`): the fields `bink.cpp` reads. FFmpeg allocates every structure, so the Rust declares each one only up to
the last field read (a prefix, never sized): `AVFrame`, `AVPacket`, `AVFormatContext`, `AVStream`, `AVCodecParameters`. `AVRational` and
`AVChannelLayout` are complete (`bink.cpp` keeps them by value; sizes 8 and 24). `AVCodecContext`'s five fields (`width` 112, `height` 116,
`sample_rate` 344, `sample_fmt` 348, `ch_layout` 352) lie past about 40 others, so they are an offset table (`codec_ctx`). Also the 16
constants (the pixel and sample formats, the media types, `AV_TIME_BASE`, the four `SWS_*` flags, the five library major versions, which are
the DLL names' numbers). Not checked: the 26 functions' signatures (stage 2's movies lane writes them; a layout check cannot see them).

**Vulkan** (`host_ffi/vk_layout_gen.rs`, generated): every `Vk*` structure or union the renderer's files name (`modern/vk_*.cpp`,
`vk_internal.h`, `include/modern/vk.h`), 71, and those nested in them by value or pointer, 28 more: 99. For each the C side prints size,
alignment and every field; the Rust side the same from ash's type, field by field in order (ash's `_marker` left out; the names compared
after dropping `_` and case, and `type` = `ty`). The generator reads the headers and ash's `src/vk/definitions.rs`; `--gen` rewrites the
file, and a stale file (a header, ash or a `vk_*.cpp` changed) stops the check. **ash 0.38.0 is generated from Vulkan 1.3.281 and the SDK's
headers are 1.4.363: the 99 structures agree all the same (787 fields).** A bit field would stop the generator; none of the 99 has one.
Not checked: the `VK_STRUCTURE_TYPE_*` values and other enums, and the 95 function types.

**Shaders** (`host_ffi/vk_shaders.rs`, `build.rs`): the crate's first build script. Only under `host_vulkan` it runs the SDK's `glslc` on
`src/decomp/modern/shaders/*.vert|frag` with link-build's options (`-O --target-env=vulkan1.2`; binary output instead of `-mfmt=num`), and
the Rust embeds each file as `[u32; N]` named as the C++'s arrays (`vk_spv_<file>`). The C side compiles the link build's
`obj/gen/vk_shaders.h` (the arrays the exe embeds) into its program and prints them. Default `--gen-dir`: the newest
`build/link-*-clang-x64*/obj/gen` of the checkout.

**Results** (2026-12-22, about 18:15; C++ words from the main checkout's `build/link-exp-clang-x64-rust`, built from cdecaf43):
`FFmpeg: 8 structures, 55 fields, 16 constants; Vulkan: 99 structures, 787 fields; shaders: 7, 7535 words` / `Rust and C agree (966 lines)`.
The same at about 18:44 with the C++ words from this worktree's own `--rust` link build of 57ee45fe (the default `--gen-dir`).

**Planted faults** (`--fault N`, in the Rust side's dump), each caught with exit 1:

| N | Fault | Report |
|---|---|---|
| 1 | `AVCodecContext.width` 4 bytes off (a wrong hand-written offset) | `differs: C AVCodecContext.width 112 4 / Rust ... 116 4` |
| 2 | `VkSwapchainCreateInfoKHR.imageExtent` left out (a Rust structure lacking a field) | `only in C: VkSwapchainCreateInfoKHR.imageExtent 44 8` |
| 3 | one word of the first shader changed | `differs: vk_spv_downscale_frag ...` (the run printed the line's start; the report now names the first differing word's index, not run again with a fault) |

## 4. repro-run.mjs --vkvalidate

`--vkvalidate` sets `[Display] Renderer=Vulkan` and `[Debug] VulkanValidation=1`; the screen mode stays the folder's, except that
`Mode=Exclusive` becomes `Window` (stage 1 changes no display mode). After the run it reads `summonerfix.log`, which the host deletes at
each start (`host.cpp`), so the whole file is the run's: the lines `vulkan: ERROR ...` and `vulkan: warning ...` that `vk_debug_callback`
writes (warnings and errors only; the exe logs the first 200 of a run, so 200 means "at least"). It prints `vkvalidate: N errors, M warnings`
and writes `TRACE.vkval.txt` (the line, the counts per message id `VUID-...`, then the messages without their times). A log without
`vulkan: validation layer on` fails the run (no Vulkan SDK layer, or the renderer fell back to OpenGL). `--vkcount LOG --out TRACE` counts
a kept log without a run (a synthetic log with two errors and a warning gave `2 errors, 1 warnings` and the two ids).

*Corrected the same day:* the first version counted only the log's part after its size before the start; the host deletes the log at
start, so it counted nothing (Observed: "validation layer did not start" on both trial runs).

**Trial runs** (game slot 3, `Sum-game14b0set.exe`, the game agent's settled build of cdecaf43, copied in as `Sum-helperb-set.exe`):

| Scenario | Frames, wall time | Result |
|---|---|---|
| `undead-rider` | 6,000, 28.6 s | 0 errors, 0 warnings (GPU: Intel Arc 140V, Vulkan 1.4.328; swapchain 2560x1440, 3 images, present mode 0) |
| `writer-fxs-snow-luminar` | 2,700, 19.6 s | 0 errors, 0 warnings |

The same two on this worktree's `--rust` exe (the new features in, `Sum-helperb-rust.exe`, slot 2): `undead-rider` 6,000 frames in
28.7 s, `writer-fxs-snow-luminar` 2,700 in 20.2 s, 0 errors and 0 warnings each. The ini came back as it was each time; no save changed. The baseline runs (plan: at least 30 Vulkan scenarios on settled and `--rust`) go to the
game agent.

**glslc and long paths (helper, 2026-12-23, Observed):** glslc cannot open an output file whose path is longer than MAX_PATH; in
game2's deep worktree the cargo folder of `--retire host_gl` made `OUT_DIR\downscale_frag.spv` 272 characters and every such build
failed in `build.rs`. `build.rs` now has glslc write a short temporary file (`%TEMP%\pf-glslc-<pid>-<name>.spv`), copies it into
`OUT_DIR` with std (which takes long paths) and removes it. A test build with the same 272-character `.spv` path then finished, and
`tools/host-ffi-check.mjs` still finds the 7 shaders' 7,535 words equal to the C++ exe's. Cargo itself still fails when a build
script's own exe passes MAX_PATH (a target folder of about 198 characters): keep worktrees shallow.
