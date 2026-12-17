# Module `input_os`: the input, keyboard, mouse and os units in Rust (round 7, 2026-12-16)

Round 7's lane 6 ([round7-plan.md](round7-plan.md), "How lanes 3 to 6 are checked"). Units:
`game/unnamed_input_0x4343a0.cpp`, `vsdk/unnamed_key_0x5093a0.cpp`, `vsdk/unnamed_mouse_0x500a30.cpp`,
`vsdk/unnamed_os_0x530b90.cpp`, `vsdk/unnamed_os_0x531bf0.cpp`: 89 functions in the reach survey.

**Summary** (details below; all Observed on 2026-12-16 unless tagged):
- **65 functions ported** to `src/rust/pathfinding/src/input_os.rs` (exports `rs_input_os_*`), plus the input unit's
  inline `slew_mode_on` inside `cmd_slew`: 66 of the plan's 67. **1 left in C++** (`cmd_sysinfo`: a `TextBuffer` local
  with a destructor). **22 not ported** (no caller in the source; confirmed by a name scan of `src/decomp`, `src/rust`,
  `src/summonerfix`, `src/link`, see the ledger).
- **The pre-port check found nothing to fix:** all 89 functions are byte-identical to Sum.exe (`vc6-matches.txt`), none
  is `likely` or `unsure` (the only `likely` line is `ccmd_sysinfo`'s static initialiser, not a function). Step 4 (dual
  calls) is struck for that reason.
- **Check mode: C++ first, with a world-call recorder** (registry.md's dry mode turned round; "Check mode" below).
  60 functions are compared in `--rust-check`; 3 are trace-only in the game (`input_drain_events`,
  `player_input_frame`: their callees change the interface and the camera; `os_atexit_nop`: the C++'s is a file static),
  and 2 more are compared only in the difftest (`cpu_identify`, `PrintSystemInfo`: real-clock spin loops).
- **Difftest: 0 differences** (`tools/rust-input_os-difftest.mjs`, on a fake world: no real window, key, cursor or
  clock is touched). Mutants: see "Coverage".
- **4 settle sites** (`#if defined(RUST_INPUT_OS) || defined(SETTLE_UNINIT)`): the three keyboard-state buffers of
  the NumLock functions and `mouse_update`'s cursor point, unwritten when the Win32 call fails.
- **No new crate feature**: every Win32 call goes through the glue's shims (C++), so the Rust needs no `windows-sys`
  feature and none is listed for Cargo.toml.

## Times (from `date`, 2026-12-16, EST)

| Step | Time |
|---|---|
| start (step 0) | 19:45:35 |
| end of the pre-port check | 19:55:13 |
| first build of the Rust (cargo, clean) | about 20:12 |
| `--rust-check` linked, unresolved 0 (first version) | about 20:20 |
| difftest 0 differences, first commit (eb9ca0a) | 20:24:45 |

The rest of the times are in "Check results" and the final report.

## Pre-port check (rust-port.md "Before porting a module")

Steps 1-3 (Observed by reading, 2026-12-16): `grep "Confidence: (likely|unsure)"` over the five units finds one line,
the static initialiser of `ccmd_sysinfo` (`init_ccmd_sysinfo`, compiler-generated); every function of the units is in
`vc6-matches.txt` as `match`. No float operation order to settle against the disassembly (the byte matches are the
evidence). The 64-bit forms (`MODERN_BUILD`, `FIXED_BUILD`) were read against their 32-bit originals:
- `camera_process_input`: the experimental build compiles `FIXED_BUILD`'s K191 (EdgeTurnAfterDrag: the release test
  on last frame's held bit) unconditionally (no runtime `[Fixes]` check in the source), and the cursor is
  `exp_mouse_raw_x/y` (widescreen). Ported in that form.
- `key_mark` calls `modern_key_bind`, `key_to_ascii` `modern_key_physical`, `mouse_msg_handler` sends the buttons
  through `modern_mouse_button` (which calls `mouse_mark_button` back), `mouse_update` / `mouse_set_pos` use
  `modern_screen_to_client` / `modern_client_to_screen`, `os_wndproc` asks `modern_window_activate` first,
  `cpu_identify` uses the `__cpuid` intrinsic, `os_init` reads `[Debug] MultiInstance` (round 6; kept exactly: the
  mutex is neither opened nor created when it is set).
- `key_msg_handler` under `FIXED_BUILD`: latency 0 while `exp_repro_virtual` (FixedFrameTime).

Undefined behaviour and unchecked indexes (kept as the C++ has them, raw pointer arithmetic in the Rust, no panic):
`key_is_down`, `mouse_is_down`, `mouse_was_double_clicked`, `mouse_time_since_press`, `mouse_was_pressed`,
`mouse_was_released` (no range check), `os_add_msg_handler` (no check of the 32 slots), `key_inkey`'s queue head (read
from memory), `os_find_previous_instance`'s backward scan (no lower bound: a path without `\`, `/` or `:` before
`.exe` reads before the buffer in both). Integer overflow (signed wrap in the C++) is `wrapping_*` in the Rust.
Never-written reads: the four settled below. No C++ fix: nothing behavioural was found wrong.

**Step 4 (dual calls against the original): struck.** The dual-call checker compares a Sum.exe function with our VC6
code; all 89 functions of these units are byte-identical to the original, so the comparison would be of the original
with itself. Noted in `R7\dual\requests.md` as "no request".

**The scope ledger: confirmed** (Observed, name scan 2026-12-16 of `src/decomp`, `src/rust`, `src/summonerfix`,
`src/link`, outside the units and their headers): none of the 22 is named anywhere else. Not ported:
`key_clear`, `key_disable_debug_modifier`, `key_enable_debug_modifier`, `key_get_release_count`,
`key_get_shift_status`, `key_getch`, `key_is_modifier`, `key_putkey`; `mouse_get_press_count`,
`mouse_get_release_count`, `mouse_is_hidden`, `mouse_keep_centered_disable`, `mouse_keep_centered_enable`,
`mouse_set_hidden`, `mouse_set_pos_xyz`, `mouse_set_visible`; `os_clipboard_get_text`, `os_set_window_title`,
`os_stub_ret_530c40`, `os_stub_ret_530c50`; `os_stub_ret_m1_531bf0`, `os_stub_ret_m1_531c00`. They stay C++ in every
build (no rename window), calling the public names.

## The port

Files: `src/rust/pathfinding/src/input_os.rs` (the Rust), `src/decomp/modern/rust_input_os.cpp` (the public names,
the world shims, the forwarders, the check, the report), `src/decomp/include/engine/rust/input_os_rust.h` (new: the
indices, the `cpp_*` and `rs_*` declarations, the shims, and the units' check-mode `#define`s), and the four units: a
rename window per ported function, the header include, and (os unit, under `RUST_INPUT_OS` only) `os_critical_section`
and `os_main_thread` lose `static` so the Rust can name them.

**Data stays C++'s** (the harness, `peek`, the interface and the HUD read it): `key_tab` (the 0x1468-byte
`key_tables`, mirrored with a size assert), `key_down_state` and the key scalars, `mouse_buttons` /
`mouse_buttons_live` (`mouse_button`, 0x10 bytes, asserted), the mouse scalars, the os globals, the input unit's
flags. The Rust reads the C++ `bool`s as bytes (`u8`): a byte read cannot be an invalid Rust `bool`.

**Calls out of the module**: the world shims `input_os_w_*` (below) for the clock, the OS and every call that can call
back; plain forwarders `input_os_c_*` for the game (the interface, the camera's methods, the console, the key bindings,
the `RealtimeTimer` methods, the DirectInput COM calls, the function pointers the Rust registers). Calls between the
module's own functions stay in Rust (the C++ bodies call the public names, as the README's window device has it).

**Win32 from the Rust: no `windows-sys` feature needed.** The Rust declares no Win32 function; the shims are C++.

## Check mode

**The problem** (the plan's table): the key and mouse functions read the clock and take a lock, the os unit pumps
messages, creates the window and the mutex, and calls back into the game (DispatchMessage, the handlers, EnumWindows),
and the window procedure receives messages sent from inside other calls (SetForegroundWindow, SetWindowPos, ...).
Run twice, these change the world twice, and a Rust-first dry run cannot know a window handle or a message the C++
has not got yet.

**The form: C++ first, world calls recorded and replayed** (modern/rust_input_os.cpp, `io_begin` .. `io_end`):
1. the snapshot of the unit state the function can write (groups: keyboard, mouse, os, input; plus the caller's
   out-values and in-arrays, and `game_camera` for the three that call its methods) is saved;
2. the C++ runs. Each world call is made and recorded (kind, arguments as integers or string hashes, result,
   out-bytes). A made call runs at a fresh top level: the module's depth guard is 0 inside it, so what it calls back
   (DispatchMessage -> `os_wndproc` -> the handlers -> `key_msg_handler` -> `key_mark` ...) is compared on its own,
   at its own level (a stack of 12 contexts, each with its record list and snapshot);
3. for the call-back-capable kinds (PeekMessage, DispatchMessage, EnumWindows, a handler, SetWindowPos,
   DefWindowProc, CreateWindowEx, SetForegroundWindow, SetActiveWindow, `modern_window_activate`, exit) the changes
   the call made to the compared state are recorded too, as runs of changed bytes (`fx`);
4. the C++'s end state is kept, the saved state written back, and the Rust runs in replay: each world call takes the
   C++'s next record (the same kind and arguments, or a difference is noted), returns its result and out-bytes,
   applies its `fx` bytes, and makes nothing;
5. results, the snapshot and the record lists (both lengths) are compared; the C++'s end state is written back.

Calls the C++ and the Rust both make for real (they change only state in the snapshot, or nothing): the camera's
methods (`game_camera` snapshotted), `modern_mouse_button` (calls `mouse_mark_button` back, which then runs its C++
body nested on both sides: its world calls recorded on the C++ side and replayed on the Rust side), the key bindings,
the `RealtimeTimer` methods (they read `Timestamp_realtime_ticker`, a per-frame value, not a clock), the interface
reads, and the DirectInput COM calls (dead in v1.40: `mouse_use_cursor` starts at 1 and nothing clears it, D2903; if
it were ever cleared, the device calls would run twice in `--rust-check`, Inferred).

Calls from other threads run the C++ alone, uncounted in the comparison and unrecorded (the host's hot-key thread
calls `os_get_main_wnd` every 15 ms, modern/keys.cpp `poll_hotkeys`; the report counts them).

| Form | Functions |
|---|---|
| compared (C++ first, recorder) | 60: every ported function but the five below |
| compared only in the difftest | `cpu_identify`, `PrintSystemInfo` (spin on the real clock for 100 ms / 1 s: millions of `timeGetTime` records; never reached in the survey; `input_os_check_heavy = 1` compares them) |
| trace-only in the game, compared directly in the difftest | `input_drain_events`, `player_input_frame` (PollInputEvents, interface_frame and the camera's frame change state no snapshot holds; run twice they would process the input twice; their leaves `player_read_mouse_input`, `camera_process_input` and the key and mouse calls are compared on their own), `os_atexit_nop` (the C++'s is a file static, registered by the C++'s `os_init`; the Rust's runs only in `--rust`) |

Known limits (Inferred): the agent thread writes `is_main_wnd_active = true` every 20 ms (modern/agent.cpp
`agent_thread`); landing inside a comparison of `os_wndproc` / `os_foreground` it can show as a one-off difference in
agent-mode runs. A world-call failure that leaves a C++ buffer unwritten is recorded as the C++ saw it, so the check
stays consistent; the settled reads below cover the `--rust` side.

**Speed** (Inferred from the survey's counts: about 25,000 calls of the hottest function per scenario run): no
sampling; each compared call copies its snapshot three times (at most about 7 KB).

## Settled never-written reads (4, under `RUST_INPUT_OS || SETTLE_UNINIT`)

| Site | Read | Settled to |
|---|---|---|
| `key_numlock_off`, `key_numlock_on`, `key_numlock_is_on` | `BYTE state[256]` when GetKeyboardState fails | 0 (all bytes) |
| `mouse_update` | `POINT pt` when GetCursorPos fails (another desktop active: the lock screen, a UAC prompt) | {0, 0} |

## The function ledger

Classes (coverage.md): (a) reached by a scenario (reach-r6.md); (b) difftest with a caught mutant; (c) unverified.
Every function has a mutant in the difftest (table in `tools/rust-input_os-difftest.mjs`; results in "Coverage").

| Unit | Function | Status | Check | Class |
|---|---|---|---|---|
| input | cmd_slew (+ inline slew_mode_on) | ported | compared | a (camera-modes) + b |
| input | input_drain_events | ported | trace-only | a + b (direct) |
| input | player_input_frame | ported | trace-only | a + b (direct) |
| input | player_read_mouse_input | ported | compared | a + b |
| input | camera_process_input | ported | compared | a + b |
| input | camera_key_yaw, camera_key_zoom, camera_key_extra_axis | ported | compared | a + b |
| input | slew_set_enabled | ported | compared | a (camera-modes) + b |
| key | key_mark, key_remap_layout, key_on_keydown, key_on_keyup, key_msg_handler, key_flush, key_down_time, key_inkey, key_get_press_count, key_is_down | ported | compared | a + b |
| key | key_init, key_close, key_numlock_fix | ported | compared | a (load/exit) + b |
| key | key_numlock_off, key_numlock_on, key_numlock_is_on | ported | compared | b (Windows 9x only, Inferred unreachable on NT) |
| key | key_to_ascii, key_queue_not_empty | ported | compared | b (writer asked) |
| key | 8 functions (ledger above) | not ported | | no caller |
| mouse | mouse_update, mouse_flush, mouse_mark_button, mouse_get_pos, mouse_is_down, mouse_was_double_clicked, mouse_time_since_press, mouse_was_pressed, mouse_was_released, mouse_get_delta, clamp_int, mouse_msg_handler | ported | compared | a + b |
| mouse | mouse_init, mouse_close, mouse_di_init, mouse_di_close, mouse_move_to, mouse_set_pos | ported | compared | a (load/exit) + b |
| mouse | mouse_clear_clicks | ported | compared | b (writer asked) |
| mouse | mouse_di_read | ported | compared | b (DirectInput, dead in v1.40) |
| mouse | 8 functions | not ported | | no caller |
| os | os_get_main_wnd, os_foreground, os_poll, os_pump_messages, os_wndproc, os_find_window_callback | ported | compared | a + b |
| os | os_add_msg_handler, os_init, os_find_previous_instance, os_init_window, os_create_window, os_close_main_window, os_seed_random | ported | compared | a (load/exit) + b |
| os | os_atexit_nop | ported | trace-only | a (load/exit, the C++'s) + b (direct) |
| os | timer_wait | ported | compared | b (writer asked) |
| os | cpu_read_tsc | ported | compared | b; a if input_os-sysinfo runs |
| os | cpu_identify, PrintSystemInfo | ported | difftest only | b; a if input_os-sysinfo runs |
| os | cmd_sysinfo | left in C++ | | TextBuffer local with a destructor; a if input_os-sysinfo runs |
| os | 4 functions | not ported | | no caller |
| os (0x531bf0) | os_stub_ret_m1_531bf0, os_stub_ret_m1_531c00 | not ported | | no caller |

Counts: ported 65 (+ the inline), compared in the game 60, trace-only 3, difftest-only 2, left in C++ 1, not ported
22. Class (a): 54 (the survey's scenarios or load/exit); class (b) only: 11; class (c): none.

## Traps found

- **`camera_key_yaw` / `camera_key_zoom`**: `(int)(key_down_time(a) - key_down_time(b))` subtracts two floats in
  double (`-ffp-eval-method=double`) before the truncation. In f32, `1.0f - 3e-8f` rounds to 1.0 and truncates to 1;
  in f64 it is 0.99999997 and truncates to 0. The Rust widens first (`w(l) - w(r)`); the difftest forces the case.
- **Argument evaluation order** is part of the world-call order: `key_down_time(Left)` before `(Right)`,
  `GetSystemMetrics(SM_CXSCREEN)` before `(SM_CYSCREEN)` (clang, x86_64-w64-mingw32, left to right; the record lists
  would show a swap).
- **A difftest stand-in for a real Win32 call**: the C++'s `DirectInputCreateA` first went to dinput.dll while the
  Rust's went to the fake (34 differences in `mouse_di_init`): every world entry of the C++ must go through the same
  shim as the Rust's.
- **Call-backs change the compared state**: DispatchMessage's `os_wndproc` sets `is_main_wnd_active` inside
  `os_pump_messages`' comparison; without the `fx` replay the Rust's state differed (the difftest's first run).

## Check results

See the final section, "Results" (filled in at the end of the round).

## What the lead must run

- `cargo test --release` in src/rust/pathfinding; `node tools/rust-input_os-difftest.mjs` (0 differences) and
  `--mutate all` (every mutant caught).
- Builds: `--rust`, `--rust-check`, `--define SETTLE_UNINIT`, plain x64, `--config fixed` (VC6), and the strict sweep
  of the four units (they changed: rename windows, settle sites, two statics).
- Scenarios (the harness's keys and clicks go through this module): after "check mode passed" in
  `R7\input_os\progress.txt`. A `--rust-check` run of any scenario (walk-masad is enough) should log
  `rust input_os: ... 0 differences in N compared calls`. `tools/repro/input_os-sysinfo.txt` (new) reaches
  cmd_sysinfo, PrintSystemInfo, cpu_identify, cpu_read_tsc and cmd_slew / slew_set_enabled.

## Results

All Observed on 2026-12-16 in this worktree:
- `cargo test --release` (src/rust/pathfinding): 170 passed, 0 failed (input_os's own test: the C string helpers and
  the text builder; the game side is `#[cfg(not(test))]`, as ui_screens does).
- **Difftest** (`node tools/rust-input_os-difftest.mjs --cases 30000 --seeds 4`): **0 differences** in 120,000 random
  calls, every one of the 65 functions called (about 1,800 calls each), 6.9 s. Through the glue's check (C++ first,
  recorder, replay) for 62 (cpu_identify and PrintSystemInfo with `input_os_check_heavy = 1`), directly for the three
  trace-only ones.
- **Mutants** (`--mutate all`, one change per Rust function, 68 in all, `slew_mode_on`, `set_numlock` and `scancode_of`
  included): the first run caught 61 of 68; the 7 missed were 4 weak cases in the difftest (the f32/f64 truncation of
  camera_key_yaw, the AZERTY codes, NumLock state 1, the TSC step too small for cpu_identify's MHz rounding) and 3 weak
  or equivalent mutants (key_to_ascii's 0x7e entry is 0xff either way; mouse_di_init's coop flags are not observed by
  the fake device; clamp_int's off-by-one at hi + 1 only). After strengthening the difftest and replacing the three
  mutants: **7 of 7 caught**, so 68 of 68 (the 61 were caught on the weaker difftest; the stronger one only adds cases).
- `--rust-check` and `--rust` (x64 experimental clang): unresolved 0; multiply defined 0.
- Plain x64, `--define SETTLE_UNINIT` (x64) and `--config fixed` (VC6): unresolved 0; multiply defined 0.
- Strict sweep of the five units (`VC6_STRICT=1 node tools/vc6-sweep.mjs --only 'unnamed_(input_0x4343a0|key_0x5093a0|mouse_0x500a30|os_0x530b90|os_0x531bf0)' --check src/decomp/vc6-matches.txt`):
  88 match, 88 matched before, **0 lost** (the survey's 89 counts the inline slew_mode_on, which VC6 does not emit
  separately).
- Not run (Unknown until the game agent runs it): any scenario on the `--rust` / `--rust-check` exes; requested in
  `R7\game\requests.md` (walk-masad, writer-console-engine, gametarget-mouse, inventory-shop, camera-modes,
  input_os-sysinfo; plain and settled against `--rust`, and the `rust input_os:` lines of a `--rust-check` run).
- End: 2026-12-16 21:02.
