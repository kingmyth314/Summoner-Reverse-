# main_loop: the main loop and the crash handler (round 12, 2026-12-20)

Module `main_loop` of round 12 of the full rewrite (`RUST_MAIN_LOOP`, `RUST_MAIN_LOOP_CHECK`). Rust:
`src/rust/pathfinding/src/main_loop.rs`; glue: `src/decomp/modern/rust_main_loop.cpp`; header:
`src/decomp/include/engine/rust/main_loop_rust.h`; difftest: `tools/rust-main_loop-difftest.mjs` with
`src/rust/pathfinding/src/main_loop/difftest.cpp` and `difftest_root.rs`.

## Summary

All 23 functions of the lane (`R12\lanes12.md`, "main_loop") are ported: the start-up and shutdown sequencers of
`game/summoner.cpp` (WinMain, MainLoop, LoadSettings, GameInit, setup_data_paths, cmdline_read_params, game_cleanup,
game_shutdown_systems), summoner.cfg, launch_updater, the console commands gamma / play_sound / stop_sound, game state 4's
frame (state_game_frame, game_render_frame) and level_load of `game/gameplay.cpp`, frametime_wait_us (FIXED_BUILD code of
`vsdk/frametime.cpp`) and the crash handler (`vsdk/unnamed_exceptionhandler_0x5419a0.cpp`: RecordExceptionInfo, hprintf and
the six static helpers clang inlines into RecordExceptionInfo). Nothing is left in C++ and nothing is out of scope.
Two functions are compared in check mode (RecordExceptionInfo, launch_updater: the C++ acts under recorders, then the
Rust runs dry); the other 21 are trace-only (sequencers that change every subsystem; reasons in the ledger).
Results: see "Checks" (filled in as they come).

## Times (Observed, `date`)

| Step | Time (2026-12-20, EST; progress.txt and the commit times) |
|---|---|
| start | 15:23 |
| requests filed (lead, writer, dual strike); PlantCrash committed (426e98c1) | 15:30-15:36 |
| end of the pre-port check | 15:31 |
| Rust module written, cargo check ok | 15:40 |
| glue, windows, retire row, sweep 0 lost, committed (89c17f5e) | 15:48 |
| first `--rust` link: unresolved 0, multiply defined 0 (eb0bda1a) | 15:59 |
| difftest 0 differences after two fixes (f1b01062) | 16:07 |
| cargo test 267 passed (18b3da0b) | 16:09 |

## Pre-port check (rust-port.md, "Before porting a module")

- **Byte-match status (Observed, `src/decomp/vc6-matches.txt` and `tools/vc6-compare.mjs --score`, 2026-12-20):** every
  function with an address matches the original bytes except `state_game_frame` (0x438f30, `differs`, distance 92) and
  `WinMain` (0x43e5e0, `not_found`: its `__try`/`__except` frame). `frametime_wait_us`, `mem_time_frametime_wait_us` and
  `modern_crash_filter` are not original code (FIXED_BUILD / MODERN_BUILD): no disassembly to read.
- **state_game_frame, read against the disassembly (Observed, `tools/asm.mjs fn 0x438f30` against our VC6 listing):** the
  difference starts at +0x201 (the original keeps the frame time in a stack slot and pushes it as an int move; ours loads it
  with `fld`/`fstp`; the paused and cutscene branches are merged differently) and in the EH state stores of the empty
  `profile_label` scopes. The calls, their order and arguments, the `game_flags` tests (0x1, 0x20, 0x100, 0x400, 0x4000,
  `test al, 0xa0`), the shake order (`vfx_get_camera`, `to_matrix_b`, the three adds, `matrix3::multiply` and the copy back)
  and the jump table at 0x439350 / 0x439358 (screens 4, 9, 13, 20 skip `world_mouse_frame`) are the source's. No behavioural
  difference; no C++ fix.
- **WinMain:** the code is the source's; the 64-bit build has no SEH, so the filter is an unhandled-exception filter
  installed when the host runs (`modern_crash_filter`), as the C++ does.
- **Float order:** the only float arithmetic is state_game_frame's time and shake adds (single float adds: exact in either
  evaluation), GameInit's printf argument (`(double)(t1 - t0) * (double)0.001f`, never rounded to float: Observed in the
  clang x64 assembly) and gr_init's `cfg_34 ? true : false` passed to a float parameter (clang: `movsbl` + `cvtsi2ss` of the
  raw byte).
- **Undefined behaviour / never-written reads:** none new. `cmdline_flag_60ad6d` / `_60ad6e` are read and never written
  (zero, .bss): not a never-written read of fresh memory. No settle site added.
- **Bytes from summoner.cfg (Observed, clang x64 assembly of summoner_cfg_load):** Summoner_options is read raw from the
  file, so its bools can hold any byte; the Rust reads them as bytes and copies clang's tests: `eax == 1` (cmpb $1),
  pxo flags `(flags & ~3) - cfg_3c + 2`, "loaded" as the unsigned test `size > 0x3f` (a negative `File::size` counts as
  loaded), `cfg_34` sign-extended to float.
- **Argument order (Observed):** clang evaluates the calls in argument lists left to right (snd_init: `os_get_main_wnd`
  before `cmdline_param_dsinit.found()`; gr_init: `exp_ini_int` only when the renderer is not OpenGL, then `os_get_main_wnd`).

### Step 4 (dual calls): struck for all 23 (copied to `R12\dual\requests.md`, 15:36)

None has state the dual-call checker can copy and run twice: the sequencers (WinMain, MainLoop, LoadSettings, GameInit,
game_cleanup, game_shutdown_systems, setup_data_paths, cmdline_read_params) run once per process and initialise the
subsystems themselves; state_game_frame / game_render_frame are the whole frame and level_load the whole level load;
summoner.cfg is file I/O plus sound and options state; the console commands drive the console parser and sound streams;
the crash handler runs only in a crash; launch_updater starts a process (never run); frametime_wait_us is not original
code and sleeps.

### The scope ledger

All 23 functions have callers in the single-player game (Observed, reach-r6.md and `R12\lanes12.md`): nothing is out of
scope. The six static helpers of the crash handler (GetFilePart, GetExceptionDescription, PrintTime,
RecordSystemInformation, ShowModuleInfo, RecordModuleList) are not in the census because clang inlines them into
RecordExceptionInfo (626 instructions; Observed: `R12\rust.tsv` lists only RecordExceptionInfo and hprintf for the unit):
they are ported as private Rust functions.

## Design

- **Data stays C++'s**, reached through one table of pointers, `main_loop_d` (the header's `main_loop_data`): several of
  the names are macros into structures (`camera_view_pos` = `game_camera.view_pos`, `level_filename` = `level_info.filename`,
  `mp_netgame_state`, `pxo_cfg_flags`), so the compiler resolves them. Size and offsets asserted in the glue
  (`SummonerOptions` 0x40 with its offsets, the table's size, `File` 0x118, `GameTimer` 4).
- **Rust-owned statics (a deviation from "data stays C++", listed as the advisor asked):** `fog_text_timer`
  (game_render_frame's function-local `static GameTimer`, starts at -1 as its constructor sets it), `listener_velocity`
  (state_game_frame's function-local `static vector3`, always zero), `been_here` (RecordExceptionInfo's function-local
  flag), and frametime_wait_us' file statics (the waitable timer, its `SetWaitableTimer` pointer, the tried flag). The C++
  keeps its own copies for the reference bodies; `--retire main_loop` removes those bodies, so the Rust must own them.
- **Calls out** go through `extern "C"` shims `rs_main_loop_cb_*` with the C++'s arguments, except the C runtime (sprintf,
  printf, _stricmp, strstr, strcpy, strcat, strrchr, memset) and the read-only Win32 calls of the crash handler and of
  frametime_wait_us (GetModuleFileNameA, VirtualQuery, GetSystemInfo, GlobalMemoryStatus, GetUserNameA, the module file's
  CreateFileA / GetFileSize / GetFileTime / CloseHandle, the file-time conversions, lstrcpyA / lstrlenA, wsprintfA /
  wvsprintfA; GetModuleHandleA, GetProcAddress, WaitForSingleObject and the timer functions it looks up), declared
  `extern "system"` in the Rust (no Cargo feature needed). The crash log's own create / seek / write / close and its clock
  (`GetSystemTimeAsFileTime`) go through shims, so check mode can record them and the difftest can redirect them.
- **hprintf** is a Rust variadic (`args: ...`, passed on to `wvsprintfA` as the C `va_list`), helper_a's device 3 pattern.
  It has no public C++ name (a static of the unit), so it needs no `FO_VARIADIC_JMP`.
- **The File locals** (summoner_cfg_load, summoner_cfg_save, level_load, cmd_play_sound) live in a Rust `MaybeUninit`
  slot of 0x118 bytes, constructed and destroyed explicitly on every path, in the C++ order, through helper_a's device 1
  (`file_objects_File_ctor` / `_dtor`, merged from main 3f8141d0; before that merge, glue shims doing the same placement
  new were used).
- **modern_crash_filter** is a Rust `extern "system"` function handed to `SetUnhandledExceptionFilter` by the Rust WinMain;
  it calls the public `RecordExceptionInfo` (glue), so in `--rust-check` the comparison runs from either side's filter.
- **frametime_wait_us**: the C++ static stays the reference under its own name (FrameDone's C++ reference still calls it,
  so `--retire main_loop` keeps it); only its `mem_time_frametime_wait_us` wrapper is windowed.
- **Planted crash:** `[Debug] PlantCrash=<frame>` (modern/repro.cpp, one block at its end, the lead's permission
  2026-12-20; LoadSettings calls `modern_plant_crash_init` after `modern_repro_init`): at that frame of a repeatable run a
  null write from the frame hook, chained in front of whichever harness hook is set, in every 64-bit build. For the list
  "Before the switch" (the lead adds it).

## Check mode (`--rust-check`)

| Function | Form |
|---|---|
| RecordExceptionInfo | compared, C++ first (a crash skips the at-exit report, so a match is logged at once: `rust main_loop: RecordExceptionInfo compared: ... identical`): the C++ writes errorlog.txt for real, its `WriteFile` bytes and its `GetSystemTimeAsFileTime` value recorded (macros in the unit under `RUST_MAIN_LOOP_CHECK`); then the Rust runs dry (its log shims write into memory, its clock replays the C++'s); results and the texts compared byte by byte. A C++ report that wrote nothing (log not created, or the been-here flag) compares the result only. |
| launch_updater | compared, C++ first: its `CreateProcess` goes through a recorder (acts and records); the Rust runs dry (the shim records); call count, command line and STARTUPINFO compared |
| the other 21 | trace-only: start-up, the frame, the level load, shutdown, the console's sound commands, summoner.cfg change every subsystem (rendering, sound, files, the registry, the console parser) and cannot run twice; frametime_wait_us sleeps; hprintf and modern_crash_filter run inside RecordExceptionInfo / WinMain |

## Function ledger

| Function | Unit | State | Coverage class |
|---|---|---|---|
| state_game_frame | gameplay | ported, trace-only | (a) every scenario in state 4; (b) mutant |
| game_render_frame | gameplay | ported, trace-only | (a); (b) mutant |
| level_load | gameplay | ported, trace-only | (a) every level load; (b) mutant |
| LoadSettings | summoner | ported, trace-only | (a) every run (start-up); (b) mutant |
| GameInit | summoner | ported, trace-only | (a) every run; (b) mutant |
| setup_data_paths | summoner | ported, trace-only | (a) every run; (b) mutant |
| game_cleanup | summoner | ported, trace-only | (a) at exit; (b) mutant |
| cmd_play_sound | summoner | ported, trace-only | (a) writer-console-summoner; (b) mutant |
| summoner_cfg_load | summoner | ported, trace-only | (a) every run; (b) mutant |
| launch_updater | summoner | ported, check mode | (b) mutant (never run: multiplayer's updater flag) |
| cmd_gamma | summoner | ported, trace-only | (a) writer-console-summoner; (b) mutant |
| cmdline_read_params | summoner | ported, trace-only | (a) every run; (b) mutant |
| summoner_cfg_save | summoner | ported, trace-only | (a) options screen scenarios; (b) mutant |
| cmd_stop_sound | summoner | ported, trace-only | (a) writer-console-summoner; (b) mutant |
| MainLoop | summoner | ported, trace-only | (a) every run; (b) mutant |
| console_sound_stop | summoner | ported, trace-only | (a) writer-console-summoner; (b) mutant |
| WinMain | summoner | ported, trace-only | (a) every run; (b) mutant |
| game_shutdown_systems | summoner | ported, trace-only | (a) at exit; (b) mutant |
| modern_crash_filter | summoner | ported (Rust-internal), trace-only | (b) mutant (through WinMain's filter); planted crash |
| frametime_wait_us | frametime | ported (Rust-internal), trace-only | (b) mutant; free run with FrameRateCap (game agent) |
| mem_time_frametime_wait_us | frametime | ported, trace-only | (b) mutant; free run |
| RecordExceptionInfo | exceptionhandler | ported, check mode | (b) mutant (crash mode); planted crash |
| hprintf | exceptionhandler | ported (Rust-internal), trace-only | (b) mutant (crash mode); planted crash |

Counts: 23 ported, 2 check mode, 21 trace-only, 0 left in C++, 0 not ported.

## Checks

All Observed, 2026-12-20, on this branch.

- **Strict sweep** of the four units (`VC6_STRICT=1 node tools/vc6-sweep.mjs --only "summoner\.cpp|gameplay\.cpp|frametime\.cpp|exceptionhandler"`):
  71 matched, **0 lost** (after the windows, the check-mode recorders, the PlantCrash call and the settle site; all under
  defines the shipped build does not set).
- **`--rust` link** (eb0bda1a): 259 units, unresolved 0, multiply defined 0, `.addr` written.
- **`--retire main_loop`** (9a45cd85): unresolved 0, multiply defined 0; `llvm-nm` finds none of the module's 20 `cpp_*`
  references in the exe (215 `rs_main_loop_*` symbols).
- **cargo test --release**: 267 passed (main_loop's host test: the summoner.cfg decisions).
- **The difftest** (`node tools/rust-main_loop-difftest.mjs`, defaults): frame mode 36,000 cases (2,000 per sequencer),
  wait mode 4 x 1,800 cases (each mix of present / missing timer functions), crash mode 6 records (seeds 12 / 30: access
  violations reading / writing with two parameters, the "location ... caused an access violation" line; 13 divide by zero,
  26 breakpoint, 39 C++ exception, 47 unknown code; reports of about 22 KB compared byte by byte with the time line
  masked): **0 differences**. Correction (2026-12-20, after the advisor's review): the first crash seeds could not reach
  the access-violation branch (its parameter count was tied to the code); the seeds and the derivation were changed and
  the run repeated at the final commit.
- **Mutants** (`--mutate all`, one change per function in the C++ reference; 18,000 frame cases each): **23 of 23 caught**
  (state_game_frame 169 differences in 1,000 calls, LoadSettings 40, GameInit 24, summoner_cfg_load 75, the rest 191 to
  1,000; RecordExceptionInfo and hprintf 6 of 6 crash runs; modern_crash_filter through WinMain's filter call, 499).
- **What the difftest found** (fixed in f1b01062): the Rust had the renderer ids as 1-3 (they are `GR_DIRECT3D` 0x66,
  `GR_GLIDE` 0x67, `GR_OPENGL` 0x68) and the console argument types as 2 / 4 (`ARG_FLOAT` 0x10, `ARG_STRING` 0x02); and a
  never-written read of the original (below).

- **Merged with main 3f8141d0** (helper_a's devices 1-4) at 97fb04ea / 90d778ea: `--retire main_loop` link unresolved 0,
  multiply defined 0; difftest 0 differences; strict sweep 0 lost; cargo test 267 passed.
- **Planted crash in the game** (game agent, 16:50, on e20c5542, results/main_loop-plantcrash.txt): settled and `--rust`
  both stopped at frame 600 and wrote the same record (access violation, "Write to location 0000000000000000", the same
  code bytes and registers); with time, hex and exe names masked they differ only in the stack dump's length (RSP at another
  offset in its page). The first ~40 scenarios passed on e20c5542 (game agent, as the lead reports); the rest of the batch
  runs on 90d778ea.

### Settle sites (1)

- `level_load` (gameplay.cpp): `num_models` is never written when the level's script table does not open
  (level_script_read_town_characters returns early) and goes to `loading_screen_load_bitmap`, which ignores it. Settled to 0
  under `#if defined(RUST_MAIN_LOOP) || defined(SETTLE_UNINIT)`; the Rust starts it at 0. Not observable in the game.
  The same pattern stands in `party_level_reset` (module gameplay, round 4; told the lead, not settled here).

### Difftest design (for whoever extends it)

- The C++ reference and the Rust run from the same random world (the globals the functions read, Summoner_options with
  random bytes in its bools, the camera, the flags); the world after each side and the ordered call log are compared.
- Mocks: hand-written for the callees that write out-values or steer the body (the registry reads, File::size / read,
  GameTick, interface_get_screen, the fog timer, vfx_get_camera, to_matrix_b, matrix::operator*, ...); every other callee is
  generated from its demangled name by the .mjs (arguments logged by type; returns 0 or 1). level_script_read_town_characters
  (another lane's parser, in gameplay.cpp) runs for real on both sides over the generated TextFile mocks.
- The glue is compiled with `MAIN_LOOP_DIFFTEST` (its public names left out: the test defines them as the C++ references;
  renaming them with llvm-objcopy would also have renamed the shim `rs_main_loop_cb_RecordExceptionInfo`'s reference).
- CreateProcessA, SetUnhandledExceptionFilter and the timer functions are redirected to mocks (`__imp_` pointers with
  llvm-objcopy) so the test never starts a process or installs a filter.

## What the lead must run

- `node tools/rust-main_loop-difftest.mjs` (0 differences) and `--mutate all --cases 18000` (23 of 23 caught).
- The acceptance (requested of the game agent): the whole batch settled vs `--rust` (main_loop is start-up and every
  frame), `--rust-check` with no `rust main_loop: ... differs`, the planted crash (`[Debug] PlantCrash=<frame>`: both builds
  write errorlog.txt; compare with the time line and the hex addresses masked), a free run with `[Experimental]
  FrameRateCap` for frametime_wait_us, and the two planted faults (patches in the round folder: `main_loop\fault-easy.patch`,
  the interface not drawn: GrTrace / GlTrace / PixTrace; `fault-hard.patch`, level_time no longer advances: only the state
  trace's camera column sees it).

## Open risks

- Every sequencer is trace-only: the in-game proof is the batch (settled against `--rust`), which the difftest's mocks
  cannot replace (the mocks know nothing of what the callees do).
- The crash report's text is compared in-process by the difftest; the planted crash compares the files of two processes
  (ASLR moves module bases between them: mask the hex addresses).
- `--rust-check`'s RecordExceptionInfo comparison runs inside a crash: if the Rust's dry run itself faulted, the process
  would end in the filter (the C++ report is already written by then).

## The retired build (round 15 stage 2, 2026-12-23)

Under `RUST_MAIN_LOOP_RETIRED` `modern/rust_main_loop.cpp` compiles to nothing.
- The 19 public names are alias rows in link-build's `RETIRE.main_loop`; `WinMain` is a Rust function (`src/rewire/main_loop.rs`), called by the C runtime's
  `main` in link-build's exe and by `src/rust/game`'s in the cargo exe. The command line passes through as before, the original parser's split of a quoted path included.
- The callbacks: 14 declarations in `main_loop.rs` bind to the target's export; the rest are bodies in `src/rewire/main_loop.rs`, each under its C++ line.
- `main_loop_d` (85 addresses) is `retired_data.rs`'s, written from the relocations of the C++ object file.
- Gone with the glue: the check mode, the counters and the at-exit report. Also not carried over: `SUMMONER_LOCALIZE_DUMP`, a test aid of localize's glue that GameInit's call passed through.
  Correction, 2026-12-24 (after the merge): the dump is carried over, by localize's own Rust (`rewire/localize.rs`).
- `mem_time_frametime_wait_us`, the crash filter and the report (`wsprintfA`, `wvsprintfA`) were Rust already; the filter is set through `SetUnhandledExceptionFilter` directly.
