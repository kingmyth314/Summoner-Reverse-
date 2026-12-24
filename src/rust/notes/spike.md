# spike: cargo builds the exe (the inversion, round 5 pilot, 2026-12-15)

**Summary (2026-12-15):** the step between today's build and the full rewrite works. A cargo binary crate,
`src/rust/game` (package `summoner`), owns the C entry point `main`; it calls the C++ game's `WinMain`, which comes in
as a static library (`libsumgame.a`, the 334 objects of link-build's `--rust` player build without the pathfinding
crate). The ported modules come from the pathfinding crate as an rlib. `tools/spike-build.mjs` builds it. In the game
(Observed, through the game lock):
- `walk-masad` (4800 frames, `testsaves/01-barbarian-fighter.sav`): the spike exe's state trace is **identical** to
  link-build's `--rust` exe (`trace-diff`: identical, 4800 frames). Byte for byte the traces differ only in the 8
  `# cost frame` lines, which hold the frame-time measurements.
- The same holds for the **std variant** (`--std`: the exe links Rust's `std`): identical, 4800 frames.
- Both exes loaded their `.addr` (8830 addresses) and used `savetest`. The spike's table joins the same symbols as the
  reference's: the Sum.exe address and size columns are identical (`cut -f1,2` and `cmp`); only the exe addresses differ.

What this proves, and what not: the Rust `main` only forwards to `WinMain`; the C++ still owns `MainLoop` and every
frame. The **build and link side** of the inversion works. Whether Rust can own the loop (the frame-end unit, phase 4)
is not tested here (Unknown).

It took one try. The C++ needed no change, and cargo fetched nothing: `--offline`, with windows-sys 0.61.2 and
windows-link 0.2.1 from the pathfinding crate's `Cargo.lock`. cargo alone cannot finish the exe, though. It has no
step after the link, so the `.addr` file is written by the wrapper script (`tools/spike-build.mjs`).

The branch stays a spike. It is not merged in the round.

**Update (2026-12-16, round 7, step 0.3; Observed by the lead):** rebased onto round 7's prep commit 20682d9 and merged
into `main` as a second build path beside `link-build` (the porters' builds do not use it).
- **One conflict:** round 6 had added the `--retire` alias rows to the address-table code, which this branch had moved
  into `tools/addr-table.mjs`. Both changes are kept: `writeX64AddrTable` takes the aliases as a fourth argument, and
  link-build passes `retire.aliases`.
- **Re-proof:** `link-build --rust` and `spike-build` from the rebased tree both link with unresolved 0; both `.addr`
  tables have 8,719 rows. On `walk-masad` the spike exe's trace is identical to the `--rust` exe's, all 4,800 frames
  (`trace-diff`, lengths checked; game slot 1, `rebuilt-test2`, 19:58).
- The std variant was not rebuilt or rerun.

## Times (Observed, from `date`)

| Step | Clock |
|---|---|
| Start (rules read) | 21:25:58 |
| Reference build (`link-build --config experimental --compiler clang --arch x64 --rust`, full recompile, 338 units) | 21:29:56 to 21:33:28 |
| First spike build (llvm-ar plus cargo, pathfinding compiled as an rlib for the first time) | 21:33:46 to 21:34:01 (15 s), PE header and imports right on the first try |
| Acceptance run, reference then spike (game lock) | 21:35:32 to 21:36:04 |
| std variant: first build failed (see below), second built | 21:36:06 to about 21:37 |
| Acceptance run, std variant (game lock) | 21:37:25 to 21:37:43 |
| Rebuild check after the last source change (link-build relink, then spike-build) | 21:40:17 to 21:40:20 |

## What was built

| File | What |
|---|---|
| `src/rust/game/Cargo.toml`, `Cargo.lock` | the bin crate `summoner`: depends on `pathfinding` (path) and `windows-sys` (features `Win32_System_LibraryLoader`, `Win32_System_Environment`, `Win32_System_Threading`). The pathfinding crate's profile is copied (`opt-level 2`, `codegen-units 1`, `panic abort`, `debug 1`), because cargo ignores a dependency's `[profile]`. Feature `std` (below) |
| `src/rust/game/src/main.rs` | `#![no_std] #![no_main]` (without the feature `std`), `#![windows_subsystem = "windows"]`. `#[no_mangle] extern "C" fn main` gets `GetStartupInfoA`, `GetModuleHandleA(NULL)` and `GetCommandLineA` through windows-sys. It skips the program name in the command line, as MinGW's own `main` (crtexewin.c) does, and calls `WinMain` |
| `src/rust/game/build.rs` | the link line: `libsumgame.a` linked whole (`static:+whole-archive,-bundle`), link-build's 18 `-l` libraries, `-l:libc++.a -l:libunwind.a`, `--image-base,0x400000`, `-Xlink=-largeaddressaware:no`, `--disable-high-entropy-va`, `--no-gc-sections`, `-Map=`. Paths come only from `SUMMONER_CPP_LIB_DIR` and `SUMMONER_MAP` |
| `tools/spike-build.mjs` | the wrapper: archives `objs-x64.rsp` (without `libpathfinding.a`) with llvm-ar, runs `cargo build --release --offline --target x86_64-pc-windows-gnullvm` (target dir `build/rust-game`, or `build/rust-game-std`), copies the exe to `build/spike/<name>.exe`, checks the PE header and writes `<name>.addr` from the map |
| `tools/addr-table.mjs` | the x64 `.addr` writer, moved out of `tools/link-build.mjs` unchanged and used by both. On the reference map it gives a byte-identical `.addr` (Observed, `cmp`) |
| `src/rust/pathfinding/Cargo.toml` | `crate-type = ["staticlib", "rlib"]`, and feature `std_host` |
| `src/rust/pathfinding/src/lib.rs` | under `std_host`: not `no_std`, and no `#[panic_handler]` or `rust_eh_personality` (std brings both) |

After these changes link-build's `--rust` exe has the same `.text` as before (Observed, an md5 of the disassembly). The
rlib crate type and the feature do not change the game's static library.

## Findings, each Observed unless tagged

1. **The C++ as a library.** The 334 objects link as an archive with `+whole-archive`. Without it, a member nothing
   refers to would be left out silently (Inferred, not tried). link-build links every object, so the whole archive is
   the equivalent. The C++ entry stays `WinMain`, with C linkage from `<windows.h>`; nothing in the C++ changed.
2. **The C runtime start-up is unchanged.** The entry is still `WinMainCRTStartup` at RVA 0x1000, in both exes.
   `__tmainCRTStartup` calls `_initterm` and `__main` (the C++ static constructors), then `main`. rustc's `main` also
   calls `__main` first, as clang's does for a MinGW target; `__main` runs the constructors once (disassembly of
   0x401460).
3. **The link line.** rustc links with llvm-mingw's C driver (`x86_64-w64-mingw32-clang`, looked up on PATH; the
   wrapper puts `CLANG_DIR` first). Its flags are `-nolibc --unwindlib=libunwind -static-libgcc`, then `-Wl,-Bdynamic
   -lmingw32 -lmingwex -lmsvcrt -lkernel32 -luser32`, `--nxcompat` and `--gc-sections`. So:
   - libc++ is not linked by the C driver. It has to be named by file (`-l:libc++.a`), or the `-Bdynamic` before it
     picks `libc++.dll.a`. The exe imports no libc++ or libunwind DLL.
   - rustc's `--gc-sections` is switched off again (`--no-gc-sections`). lld's MinGW default, which link-build gets,
     is not to collect sections.
4. **The image below 2 GB without patching.** lld's MinGW driver has no `--disable-large-address-aware`: lld 23
   reports "unknown argument" for it. It does pass `-Xlink=` options to its COFF linker, though, and
   `-Wl,-Xlink=-largeaddressaware:no` clears the flag. link-build's comment ("no switch for it") is out of date;
   link-build could use the same option instead of patching the header. The PE header fields of the two exes are
   identical: base 0x400000, Characteristics 0x2, DllCharacteristics 0x8140 (dynamic base, NX, terminal-server
   aware), subsystem GUI, stack and heap reserves.
5. **Imports.** The two exes import the same 26 DLLs. The one difference is the case of `kernel32.dll`: windows-sys
   declares its imports `raw-dylib` with the name `"kernel32.dll"` verbatim, and lld merges them with the
   import-library ones under that name (the name is Observed; that the raw-dylib declarations set it is Inferred).
   `GetStartupInfoA` is called through a `jmp *__imp_GetStartupInfoA` thunk at 0x6cee20; lld's map does not list
   import thunks, so which input supplied it (rustc's raw-dylib import library, made in a temporary folder at link
   time, or llvm-mingw's `libkernel32.a`) is not shown (Unknown). Observed: windows-sys's raw-dylib imports needed
   nothing extra in a cargo-built exe. Inside link-build's static library, the registry pilot's case, this spike says
   nothing (Unknown).
6. **`.addr`.** cargo has no post-link step (build.rs runs before compiling), so a wrapper or a cargo
   subcommand/xtask must write it from the map. The spike's table has 8830 rows, the same as the reference's. Its
   addresses differ, because the layout differs (Rust's `main` comes first).
7. **std.** A `std` exe cannot use the pathfinding crate as it is, because the crate defines `#[panic_handler]` and
   `rust_eh_personality`.
   - First try (Observed): the panic handler was gated but the crate stayed `no_std`. That failed with "`#[panic_handler]`
     function required" for the `pathfinding` lib. The cause is Inferred: cargo also builds the dependency's
   `staticlib` crate type, which then has no handler.
   - Under `std_host` the crate is not `no_std` either. Then it builds and links.
   - The std exe is 4.4 MB larger (21.9 MB against 17.6 MB). It imports five more DLLs: `USERENV`, `WS2_32`,
     `api-ms-win-core-synch-l1-2-0`, `bcryptprimitives`, `ntdll`.
   - It still uses `#![no_main]`, so std's runtime set-up (`lang_start`: the stack-overflow handler, the main thread's
     name) does not run. Its trace is identical too.
   - So the std run shows only that linking std beside the C++ does not change the game: `main.rs` uses nothing from
     std. Whether std's allocator, files and threads work beside the C++ runtime is not tested (Unknown; both use
     the same UCRT, Inferred).
8. **Build times.** 15 s for the first spike build, which compiles the pathfinding crate as an rlib. About 3 s for a
   relink: the wrapper rewrites the archive, so cargo always relinks. The C++ is still compiled by link-build, which
   has to run first.

## What the later phases should do differently

- The **build and link side** of the inversion is not the large risk the plan assumed: linked like this, the C++
  runs unchanged under a Rust entry. Rust owning the main loop is still untested (Unknown). What remains of the
  build risk:
  - cargo cannot write the `.addr`;
  - cargo cannot compile the C++ without a `cc`-style build-dependency, which would be a download, or a build.rs that
    calls clang itself;
  - link-build remains the C++ compiler until the C++ is gone.

  One cargo-driven build needs either a build.rs that runs link-build's compile step (or calls clang itself, with no
  crate), or an xtask. The `.addr` writer moves into that step.
- **Decide std early.** The crate's own `panic_handler` / `rust_eh_personality` belong to the static-library era. For
  the cargo-built exe, the feature should go the other way: `std` by default for the exe, and a `staticlib_shim`
  feature (or the `std_host` gate kept) for link-build's library.
- **Keep `#![no_main]` and the C `main` until the C++ is gone.** Then the MinGW start-up (constructors, `_setargv`,
  `fpreset`) stays exactly the one link-build's exe has, which is part of why the trace matches.
- link-build could drop its PE header patch for `-Wl,-Xlink=-largeaddressaware:no` and `--disable-high-entropy-va`.
  That is not done on this branch; link-build's link line is unchanged here.
- Not tested (Unknown): `--rust-check` and `--profile-units` builds through the spike, other scenarios than
  walk-masad, and a debugger or crash dump on the spike exe (`modern_crash_filter` is the same C++ code).

## Process notes

- Commit ede1129 has a broken `tools/link-build.mjs`: the line-ending-blind edit dropped the `addr-table.mjs` import,
  so a 64-bit link ended with "writeX64AddrTable is not defined" after the link. db01109 fixes it; the acceptance
  runs used exes built before the edit and rebuilt after the fix with the same `.text` (Observed, md5 of the
  disassembly).
- While diagnosing that, one default `tools/link-build.mjs` (the shipped VC6 configuration, 0 units compiled, a
  relink in this worktree) ran outside the build lock by mistake.
- `node tools/check.mjs` (through the build lock): 0 errors, 0 warnings; the sweep skipped (no game, engine or header
  change).
- repro-run copies the save to `savetest\repro.sav`, not over `summoner40.sav`.

## Test folder

Both sessions saved `summonerfix.ini` and restored it byte for byte (`cmp`). The four exes and `.addr` files were
copied in under literal names (`Sum-x64-spikeref`, `Sum-x64-spike`, `Sum-x64-spikestd`) and removed by those names
afterwards. Only the test save `testsaves/01-barbarian-fighter.sav` was used, through repro-run's `loadsave`
(`savetest`).

## Round 15 step 0: the cargo exe from a `--retire` build, and who runs first (2026-12-23)

**Summary.** `spike-build --from` a `link-build --retire` folder now links: link-build writes what its retire link adds into the build
folder (`retire.json`), and spike-build passes the same to cargo. On the retire-80 rehearsal (the 80 modules of the round's list, this
branch) the cargo exe and link-build's exe play 10 scenarios identically in every trace. In both exes the C runtime runs all 87 static
initialisers before the C entry `main`, and `main` calls the C++ `WinMain`; in the cargo exe that `main` is the Rust one of
`src/rust/game`.

### The problem (Observed by the lead, 2026-12-23)

`spike-build --from build/link-exp-clang-x64-rust-retire-80modules` failed with lld's "undefined symbol" for the retired modules' public
names (first `ai_state::phoenix_ai_idle()`, `ghost_cast_special(Character*, int)`). A retired module's C++ callers still call the C++ names;
link-build's link makes each such name an lld `/alternatename` alias of the Rust export (`RETIRE[M].aliases`, passed as
`-Wl,-Xlink=-alternatename:<mangled>=rs_<name>`), and spike-build passed nothing of the kind.

### What changed

- **`tools/link-build.mjs`:** every 64-bit Rust link (`--rust`, `--rust-check`, `--retire`) writes `DIR/retire.json`: the retired modules,
  their cargo features (`retired_ls_common`, `retired_host_*`), the alias rows and the linker arguments made from them (`linkArgs`, the
  same list its own clang++ line now uses). Empty lists without `--retire`. The `RETIRE` table stays in link-build, the one source.
- **`tools/spike-build.mjs`:** reads `DIR/retire.json`; passes the retired cargo features to the crate (own cargo folder
  `build/rust-game-r<6 hex>` when there are any, so the normal spike's is not rebuilt), the aliases to the link (a response file
  `build/spike/<NAME>.link.rsp`, `SUMMONER_LINK_RSP`), and the alias rows to the `.addr` (`writeX64AddrTable`'s fourth argument, as
  link-build). A folder whose `defines.txt` has a `RUST_*_RETIRED` but no `retire.json` is refused (linked before this change).
  What the retire link leaves out (the retired bodies; libjpeg's objects with `host_jpeg`) is already absent from `objs-x64.rsp`.
- **`src/rust/game/build.rs`:** `SUMMONER_LINK_RSP` set: `cargo:rustc-link-arg-bins=@<file>` (and a rerun when it changes). Unset: the
  link line as before.
- **`tools/init-trace.mjs --main`:** also a breakpoint on the C entry `main` (below).
- **`tools/exe-objects.mjs` (`normalName`):** a Rust symbol's crate hash is dropped (the v0 disambiguator `Cs<base62>_`, the legacy
  `17h<16 hex>E`). link-build builds the crate as a staticlib and spike-build as an rlib, and the two compiles get other hashes: without this,
  `globals-image-diff.mjs` called the same function (`pathfinding::host_ds::ds_rs_unshimmed`, in `ds_rs_vt_B/D/L/P`'s unused slots) two
  places, and Rust switch tables "only in A" and "only in B" (Observed on `ui_screens-menus`; after the change 0 only in A or B).

### Checks (Observed, 2026-12-23)

| Check | Result |
|---|---|
| normal spike unchanged: `link-build --rust --out build/s15r`, then spike-build of 60b12cbb (its `build.rs` and script) and of this branch | both link; the two `.addr` are byte-identical (8,783 rows); the two exes differ in 2 bytes (the PE header's and the debug directory's time stamps) |
| `.addr` against link-build's | the Sum.exe address and size columns are identical for the normal pair and for the retire-80 pair |
| retire-80: `link-build --retire <80> --out build/s15r80` | unresolved 0, multiply defined 0; `retire.json`: 80 modules, 84 aliases, 9 cargo features |
| retire-80 cargo exe (`spike-build --from build/s15r80`) | links, PE header right (base 0x400000, not large-address aware, no high-entropy VA), 8,783 `.addr` rows |

Branch commit 7dde9b3e (plus the exe-objects change); toolchain as in AGENTS.md.

### Ten scenarios, link-build's retire-80 exe (`ret`) against the cargo exe (`car`)

Both exes of the same commit, one after the other in one game slot, windowed; `repro-run --pixtrace 60 --gltrace --grtrace --tableimage
--filetrace --globalsimage --startuplists`, `#ini` ExperimentalLog, ScreenTrace(+Draws), SoundTrace, DsTrace, HostTrace, MovieTrace and
MovieSilent=1 (round 14's `one14.sh`, with `movietrace.txt` added to its file list). Judged with round 14's `judge14.mjs` (pair `ret:car`),
`host-trace-diff.mjs`, `cmp` of the movie traces and the captures' md5.

| Scenario | What it covers | Frames | Verdict |
|---|---|---|---|
| `walk-masad` | a level, walking | 4,800 | identical |
| `localize-levels` | several level loads | 4,200 | identical |
| `combat-golems` | combat | 5,400 | identical |
| `tiger-fight` | a boss | 6,600 | identical |
| `ui_screens-menus` | the menus | 1,800 | identical (10 captures) |
| `writer-inv-basic` | in-game screens (inventory) | 2,100 | identical (14 captures) |
| `writer-dialogue-azha` | a conversation | 2,400 | identical (8 captures) |
| `ls_core-save-load` | a save and a load | 5,400 | identical (54 script events) |
| `writer-states-credits-debughelp` | a movie (`geeks.bik`, MovieSilent) | 1,800 | identical; MovieTrace byte-identical (8,034 lines, `C 4548 4548 3483 0`) |
| `writer-lights-fire-vulkan` | Vulkan | 1,100 | identical but the globals image (below) |

In all ten: the state trace identical (`trace-diff`; the bytes too outside the `# cost` lines), PixTrace, GlTrace, GrTrace, FileTrace and the
table image byte-identical, the screen trace, the start-up lists and the sound trace the same by their tools. The Vulkan run logged no validation line (the layer was not
asked for: no `--vkvalidate`).
What differs, and why it is not the exes:
- **HostTrace:** 7 of 10 differ only in the focus events: `SetWindowPos game HWND_BOTTOM` (focus lost, `modern_window_activate`) and
  `HWND_TOP ... SWP_NOACTIVATE` (focus gained), present in one run and not the other or at another frame. Every other line is identical.
  Inferred cause: other game windows opening in the other slots (two of my runs at a time, and other agents').
- **Sound:** 4 scenarios differ only in device answers (`snd_play_3d ... = s-1` against `= s70`: no voice free at that moment); the game's
  calls are the same (`sound-trace-diff --top`). DsTrace differs in 4 (real time; round 14's rule: not counted).
- **Globals image:** in the nine OpenGL runs only the round 14 judge's expected objects (`install_path`, which holds the exe's name; the
  `rs_*_counters`; a Rust switch table of relative offsets, which is code layout). In the Vulkan run also the `vk*` dispatch pointers
  (about 90 objects) and more counters: they differ the same way between two runs of **one** exe (`ret` against `ret`, `car` against `car`,
  a second pair of runs: Observed), because the Vulkan DLLs load below 4 GB at another address each run and the tool reads such a word as a
  number. So no difference of the exes; judge14's expected list lacks them (`requests.md`).

### Who runs first in the cargo exe (Observed with `init-trace.mjs --main` on all four exes, and the disassembly)

1. `WinMainCRTStartup` (llvm-mingw's `crt2.o`, RVA 0x1000) and `__tmainCRTStartup`: the C runtime's set-up, then `_initterm` (no C
   initialisers of ours: `init-order.mjs` lists no `crt` entries) and `__main`, which runs the `.ctors` list once (it sets `initialized`).
2. The **87 static initialisers**, in the predicted order (the `.ctors` list from its last entry to its first, reverse link order). The
   same 87 names in the same order in link-build's `--rust` exe, the cargo exe built from it, the retire-80 exe and the retire-80 cargo exe
   (the retired modules keep their initialisers). First libc++'s `_GLOBAL__I_000100` (`chrono.cpp`), then 5 glue units
   (`modern/rust_parse_strings`, `_objects`, `_ls_wolong`, `_level_load`, `_ai_think`), 15 `vsdk/` units, 66 `game/` units, `game/ai.cpp` last.
   No Rust code runs before `main`: the crate has no initialisers.
3. **`main`**: in link-build's exes MinGW's own (`crtexewin.c`, linked late: RVA 0x4fbe20 in `--rust`, 0x3af1a0 in retire-80); in the cargo
   exe the Rust `main` of `src/rust/game/src/main.rs` (RVA 0x1460, right after the C runtime's start-up code). It is entered after all 87.
   rustc puts a call of `__main` at its start (0x401473), which returns at once.
4. `main` reads `GetStartupInfoA`, `GetModuleHandleA`, `GetCommandLineA` and calls **`WinMain`** (the C++ `game/summoner.cpp`, 0x43e5e0 in
   Sum.exe). From there the C++ owns the start: the ini, the log, the window, `MainLoop`.

So today the cargo exe's start-up order is the C runtime's, and Rust owns only the step between the C runtime and `WinMain`. For the startup
lane (Inferred): the 87 initialisers (of which the start-up slots) can become one ordered Rust list called from the Rust `main` before
`WinMain`; with no C++ initialiser left, `__main` finds an empty list, and the order the list keeps is the observed one above.

### Runs and folders

Game folders `rebuilt-test` and `rebuilt-test2` (two runs at a time), 16:39 to 17:02; exes copied in as `Sum-spikeret-<a..d>`, `Sum-spikecar-<a..d>`
with their `.addr` and removed by those names after each scenario; `ls_core-save-load`'s `quicksave.sav` put back after each build. The
`init-trace` runs held a game slot but used no folder. Runs from before the crash of 16:15 were discarded; all of the above is from after it.

## Round 15 stage 2: the cargo exe from the start-up lane's retired build (2026-12-23)

`spike-build --from` the `--retire all` folder links and starts with no C++ initialiser slot and no C++ `WinMain`: the Rust `main` of `src/rust/game` calls the Rust
`WinMain` (`rewire/main_loop.rs`), which runs the start-up list first (Observed, `init-trace.mjs --main`: `main` after 5 initialisers, then `WinMain`, then the 67 of
the table in order).

**What it still takes from C++ (Observed, `llvm-nm` on the 415 objects of `objs-x64.rsp`, on this lane's branch alone).** 256 objects define nothing and can be left
out now. 159 define something:
- the glue of 113 modules, which the other lanes of stage 2 empty:
  `ai`, `ai_combat`, `ai_groups`, `ai_move`, `ai_think`, `allocators`, `automap`, `avoidance`, `bitmaps`, `boss_ai`, `ca_mesh`, `camera`,
  `char_harm`, `char_motion`, `char_records`, `character_instance`, `characterinfo`, `characters`, `combat`, `console_saves`, `conversation`,
  `cutscene`, `dialogue`, `ds_layer`, `editor_files`, `editor_windows`, `editor_world`, `effect_mem`, `engine_misc`, `evil_joseph`, `features`,
  `file_objects`, `files`, `fx`, `game_misc`, `game_sound`, `gameplay`, `gametarget`, `ghost_rider`, `gl_backend`, `goals_doors`, `gr2d`, `gr3d`,
  `harness`, `host_display`, `host_jpeg`, `host_keys`, `host_vk_device`, `hud`, `input_os`, `inventory`, `items`, `khosani_lab`, `late_bosses`,
  `level_load`, `levelrender`, `lights`, `listbox`, `localize`, `ls_common`, `ls_core`, `ls_iona`, `ls_lenele`, `ls_temples`, `ls_wolong`,
  `ls_world`, `mainmenu`, `matrix`, `mem_time`, `movies`, `mp_shared`, `object_life`, `objects`, `options`, `parse_strings`, `party_inventory`,
  `path_assets`, `pathfinding`, `pfgeom`, `phoenix`, `player`, `pyrul_machival`, `registry`, `render_scene`, `saveload`, `scene_effects`, `serpent`,
  `shops`, `side_screens`, `skeleton`, `skill_spell`, `small_bosses`, `sndstream`, `sound_lib`, `spells`, `status`, `table_image`, `tables_game`,
  `tables_levels`, `tentacle`, `tiger`, `traces_a`, `traces_b`, `ui_core`, `ui_gadget`, `ui_screens`, `ui_widgets`, `ui_window`, `vecquat`, `vfile`,
  `vfx`, `vfx_lines`, `visibility_states`;
- 46 other objects. The census finds live functions only in 7 of the game's units among them (marked with a star; 19 functions, 88 instructions); the other game units hold
  dead code only, so the merge can drop those objects as soon as the link needs no name of theirs:
  `experimental_repro`, `game_combat *`, `game_conversation`, `game_gamesound` +, `game_s3d`, `game_unnamed_decals_0x4bbe80`, `game_unnamed_fx_0x489c40 *`,
  `game_unnamed_states_0x431870`, `modern_registry`, `modern_repro`, `vsdk_character`, `vsdk_cmdline *` +, `vsdk_console *`, `vsdk_effect_mem *`,
  `vsdk_frametime` +, `vsdk_gr`, `vsdk_gr_font`, `vsdk_matrix`, `vsdk_memory`, `vsdk_norlsallocpool`, `vsdk_registry`, `vsdk_skeleton`, `vsdk_stringpool`,
  `vsdk_timer` +, `vsdk_timestamp` +, `vsdk_unnamed_attached_lights_0x51fb10`, `vsdk_unnamed_bezier_0x558a30`, `vsdk_unnamed_build_stamp_0x52f450` +, `vsdk_unnamed_clip_0x5590b0`,
  `vsdk_unnamed_debug_stubs_0x531c10`, `vsdk_unnamed_gr_3d_0x50d9b0`, `vsdk_unnamed_gr_line_0x53e520`, `vsdk_unnamed_lights_0x51e070`,
  `vsdk_unnamed_linefile_0x558340`, `vsdk_unnamed_listbox_0x52ca60`, `vsdk_unnamed_movie_0x5172f0 *`, `vsdk_unnamed_os_0x531bf0`,
  `vsdk_unnamed_poly_clip_0x5519c0`, `vsdk_unnamed_poly_split_0x55f110`, `vsdk_unnamed_string_0x5566e0 *`, `vsdk_unnamed_time_format_0x532660`,
  `vsdk_unnamed_ui_manager_0x52f570`, `vsdk_unnamed_ui_slider_0x55e040`, `vsdk_unnamed_vfx_channel_0x55b440`, `vsdk_unnamed_vfx_material_0x564d70`,
  `vsdk_window`.

A plus marks the units that still hold a live C++ data object on this branch: eight objects (`tables_game_gs_d`, `files_cmdline_head`, `mem_time_ft_d`, the tables of `timer.cpp` and
`timestamp.cpp`, the build stamp's three). Their Rust is in the branches of s2_scripts (the first) and s2_system (the others), so they are gone after the merge (Inferred; the first
retired build of this lane had all eight in Rust and linked and played, Observed).

`clang_support.obj` and `x64_stubs.c` are out (`harness` and `data` rows). `build.rs` links the C++ archive whole; with an empty object list the archive, `libc++` and its one
initialiser (`chrono`) can go too.
