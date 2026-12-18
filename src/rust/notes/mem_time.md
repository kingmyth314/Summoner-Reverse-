# Module `mem_time`: the clock, the tickers, the frame time and the error box (round 7, 2026-12-16)

Round 7's lane 5 ([round7-plan.md](round7-plan.md)). Units: `vsdk/timer.cpp`, `vsdk/timestamp.cpp`,
`vsdk/frametime.cpp`, `vsdk/debug.cpp`, `vsdk/unnamed_debug_stubs_0x531c10.cpp`. **`vsdk/memory.cpp` and
`vsdk/norlsallocpool.cpp` stay C++** (the allocator measurement below is not clean; owner's rule, 2026-12-16).

Files: `src/rust/pathfinding/src/mem_time.rs` (the Rust), `src/decomp/modern/rust_mem_time.cpp` (public names, world
shims, recorders, check mode), `src/decomp/include/engine/rust/mem_time_rust.h` (new: reference bodies, data tables,
layouts), the five units (rename windows and one data table each), `tools/rust-mem_time-difftest.mjs` and
`src/rust/pathfinding/src/mem_time/difftest.cpp` / `difftest_root.rs`.

**Summary:**
- 36 functions ported, all compared in check mode (none trace-only); 3 left in C++ (the two timer constructors,
  `frametime_wait_us`); 12 not ported (scope reasons confirmed by grep).
- All 50 functions of the five units are VC6 byte matches; the pre-port check read the x64 code of the ported
  functions for the float forms and the wrapping arithmetic. No C++ fix. No never-written read, so no settle site.
- The check mode is run out of the game by the difftest, which links the real glue in `RUST_MEM_TIME_CHECK`: see
  "Check results".

## Times (from `date`, 2026-12-16, EST)

| Step | Time |
|---|---|
| start (step 0) | 19:45 |
| allocator measurement done | 19:55 |
| end of the pre-port check (x64 disassembly read, scope confirmed) | 20:05 |
| first build of the Rust (cargo test) | 20:12 |
| first difftest run (the hangs below) | 20:17 |
| the limiter's compiled compare found and matched | 20:58 |
| difftest 0 differences, 55/55 mutants | 21:23 |
| "check mode passed" written (150,000 cases, 0 differences; --rust / --rust-check built) | 21:28 |
| end | 21:40 |

## The allocator question (measured first, 2026-12-16)

The plan asks two things before `memory.cpp` / `norlsallocpool.cpp` may be ported.

**1. Does the state trace hash any pointer or block address? No (Observed, by reading `modern/repro.cpp`).**
- Every hash reads fields by member; pointers appear only as "set or not" (`c.sequence != NULL`, `so.path != NULL`,
  `cutscene_done_callback != NULL`, script variables of kind `SV_P` reduced to one byte by `sv_canon`), items as their
  type index, characters as handles.
- The raw-byte sites, each read: `h.bytes(&spell_effects[e], sizeof(spell_effect))` (line 252): the record is a bit
  field word and `int data[12]`, filled from `spell_cast_params` (ints and floats; spells.h); the save blobs
  (lines 294-302, 546-559): the save buffer is `memset` to 0 before its blocks are laid out
  (`game/level_scripts.cpp:1865`), so no never-written heap byte is hashed; the script variables' default kinds
  (848, 862): the bytes of game variables, pointers and sound handles canonicalised first.
- Not checked (Inferred): whether the game's behaviour itself depends on an address (iteration in address order). The
  repeated proof runs of repeatable-runs.md are identical, which they would not be if it did, given (2).

**2. Would a Rust allocator change a fresh block's contents? Not shown clean.**
- Observed: the 64-bit `--rust` exe (main checkout, round 6) imports `malloc` / `free` / `calloc` from the UCRT
  (`api-ms-win-crt-heap`) and no `HeapAlloc`: the Rust in the exe never allocates today.
- Observed (a stand-alone measurement, `R7/mem_time/allocq/allocq.rs`, not committed: rustc 1.100.1, gnullvm,
  Windows 11 26300): a fixed sequence of 20,000 allocations and frees, all through the CRT's `malloc` (A) or all
  through Rust's `std::alloc::System` (B), each run three times: every run gave a different hash of the fresh blocks'
  never-written bytes and a different address layout, **A against A included**; a block freed and asked for again at
  once (same size, same allocator) was never handed back at the same address (the heap randomises).
- So the measurement cannot show "no change": the CRT heap's fresh contents already differ from run to run of the
  same exe. Its limits: a stand-alone exe, not the game; Windows' heap policy for the game's process was not read.
- Inferred: a port whose Rust keeps calling the CRT's `malloc` in the same order would hand out the same kind of
  blocks; but that is an argument, not the clean measurement the owner's rule asks for.

**Decision (owner's rule):** both answers must be clean; (2) is not, so `memory.cpp` (19 functions) and
`norlsallocpool.cpp` (14) stay C++ in this round. A later round can take them up with an in-game measurement (two
builds that differ only in the allocator, compared frame by frame under `FixedFrameTime`).

## Pre-port check (rust-port.md "Before porting a module")

**Steps 1-3.** All 50 functions of the five units are VC6 byte matches (`vc6-matches.txt`): there is no `likely` /
`unsure` or non-matching function to read against the Sum.exe disassembly. What the port follows is the 64-bit
experimental build, so the x64 code of the units was read (clang with link-build's flags, `llvm-objdump`, Observed):
- `FrameDone`: `delta * 0.000001f` is `cvtsi2sd`, `mulsd` by the float constant **widened to double**
  (0x3eb0c6f7a0000000 = 9.99999997e-7), `cvtsd2ss`; `(int)(reported * 1000000.0f)` and the limiter's `min_us` are
  `mulsd` by 1e6 and `cvttsd2si`; the history total is `((double)total - (double)h[i]) + (double)reported` rounded once;
  `fps = 16.0f / total` and `reported /= divisor` are `divss` (equal to the f64 division rounded, the double rounding
  of one division being innocuous); `frames / total` is `cvtsi2sd`/`divsd`; the FrameRateCap carry is
  `(float)((double)reported * 1000.0 + carry)`, truncated with `cvttss2si`, the carry `exact - (float)ms` (`subss`).
  The virtual branch reads `exp_repro_dt` again after `exp_repro_frame_done` (and computes `1.0f / dt` with `divss`).
  `frametime_wait_us` is inlined into the limiter.
- `frametime_set_limits` is `minss` / `maxss`: identical to the source's branch for NaN, equal values and signed
  zeros (checked case by case), and the bits are copied unchanged.
- `timestamp.cpp`: every add and subtract is a plain wrapping 32-bit instruction (`a - b > c` is computed as the
  wrapped difference against c, the side test from the subtraction's flags). The Rust uses `wrapping_*` throughout.
- The G1 limiter loop (found by the difftest, then read in the disassembly; Observed 2026-12-16): the source's
  `remain = target - timer_get(); if (remain <= 0) break;` compiles to `subl; jle`, the **signed compare
  `target <= t`** (clang folds the subtraction because its overflow is undefined), and `remain > 1500` to an unsigned
  compare of the wrapped difference (`cmpl $0x5dd; jb`); `frametime_wait_us` is inlined with its argument
  zero-extended. They differ from the source's reading when `target` and the clock are more than 2^31 µs apart, and
  **that is reachable** (correction, 2026-12-16 21:37, after a review): `timer_get(1000000)` passes `INT_MAX` after
  35.8 minutes of timer time (and every 71.6 minutes). With `now = 0x7FFFFD00`, `previous_done_time = now - 2000`
  and the minimum 1/120 s, `target = now + 8333 - 2000` wraps negative, the compiled `target <= t` ends the loop at
  once although the wrapped difference says about 6 ms are left; the next frames (an overflowing frame, then the
  clock's own wrap) also skip the wait. So the plain x64 exe drops the limiter for a few frames at that mark, against
  its comment "wrap-safe signed difference" (Inferred from the disassembly and this arithmetic; not run).
  **Candidate C++ fix (not applied; the lead's call, since it changes the reference of every build):** compute
  `remain` as an unsigned subtraction cast to int in FrameDone's FIXED_BUILD loop (`(int)((unsigned)target -
  (unsigned)timer_get(1000000))`), and give the Rust back its wrapping form (`target.wrapping_sub(t) <= 0`). The
  Rust follows the compiled form for now, so the check and the traces stay equal to the reference. One difference stays: for a wait argument of 2^31 µs or
  more the plain C++ build's inlined wait zero-extends it, the Rust's call of `frametime_wait_us(int)` sign-extends
  it (the same unreachable case; in the check build both sides call the recorder with the same int).
- `timer_get` is unoptimised (`#pragma optimize`, D8401, honoured by clang): `ticks * scale` is a signed 64-bit
  multiply, the quotient an unsigned 64-bit `divq` by the 32-bit frequency, truncated to 32 bits.

Undefined behaviour, settled as the compiled code does it: signed overflow in the tickers (wraps); a frequency of 0
and `SetRandomTimeout` with `max - min + 1 == 0` divide by zero (the C++ faults; the Rust panics, which aborts: both
end the game); `frametime_history_index` outside 0..15 (the Rust indexes with a raw pointer, as the C++);
`DebugError`'s text over 0x418 bytes overruns the C++'s stack buffer (the Rust cuts it and counts the event
`DebugError texts cut` in its report line).

No C++ fix: nothing behavioural was confirmed wrong. No never-written read: no settle site.

**Step 4 (dual calls against the original): struck for every function.** All are VC6 byte matches, so the C++ is the
original's code; the FIXED_BUILD branches (G1, G2, FixedFrameTime, FrameRateCap) have no Sum.exe twin. Written to
`R7\dual\requests.md` (2026-12-16 19:53).

## The scope ledger (every function of the five units)

The survey's reasons (reach-r6.md) were confirmed by `grep -w` over `src/` and `tools/` (C++, headers, Rust, C,
mjs), outside the unit itself (Observed, 2026-12-16).

Class: (a) reached by a scenario (reach-r6.md); (b) difftest only, mutant caught; (c) unverified.

| Function | Status | Check | Class |
|---|---|---|---|
| timer_close | ported | C++ first, clock replayed | a (load), b |
| timer_init | ported | C++ first, clock replayed | a (load), b |
| timer_get | ported | C++ first, clock replayed | a, b |
| read_tsc | ported | C++ first, clock replayed | a (load), b |
| timer_tsc_to_seconds | not ported: no caller in the source (grep: none) | | |
| UpdateTicker | ported | Rust first | a, b |
| IncrementPauseCounter, DecrementPauseCounter | ported | Rust first | a, b |
| GameTimer::GameTimer, RealtimeTimer::RealtimeTimer | left in C++ (constructors) | | |
| GameTimer:: reset, SetTimeout, SetRandomTimeout, invalidate, elapsed, GetRemainingTime, GetElapsedTime, valid | ported | Rust first (rand in the snapshot) | a, b |
| GameTimer::read | ported | file int read once, replayed to the Rust; C++ side `SetTimeout(int)` | b (never reached: a caller runs, the call is not made) |
| GameTimer::write | ported | Rust dry; C++ side `write_int(GetRemainingTime())` made once | b (same) |
| RealtimeTimer:: SetTimeout, elapsed, GetRemainingTime, invalidate, valid | ported | Rust first | a, b |
| RealtimeTimer:: reset, GetElapsedTime | ported | Rust first | b (a caller runs, the call is not made) |
| RealtimeTimer::SetRandomTimeout | ported | Rust first | b (callers never reached / not measured) |
| frametime_initialize | ported | Rust first | a (load), b |
| FrameDone | ported | C++ first, clock / virtual clock / waits recorded | a (virtual branch only), b (measured branch) |
| frametime_set_limits, frametime_restore_limits | ported | Rust first | a, b |
| increase_/decrease_animation_pause_counter | ported | Rust first | a, b |
| frametime_wait_us | left in C++: a Win32 wait through `GetProcAddress` with its own handle; the Rust calls it as a world call (recorded) | | |
| decrease_/increase_frametime_pause_counter, frametime_get_divisor, frametime_set_divisor, frametime_get_limits | not ported: no caller in the source (grep: none) | | |
| frametime_unlimit | not ported: no caller (grep: only a comment in experimental/display.cpp:10 saying so) | | |
| debug_error_deactivate_gr | ported | Rust dry, C++ real | b (callers never reached) |
| DebugError | ported | Rust dry; compared in the C++'s exit recorder | b (a caller runs, the call is not made) |
| stricmp_wrapper | not ported: no caller (grep: only a comment in unnamed_os_0x531bf0.cpp:8) | | |
| os_stub_ret_531c30, os_stub_ret_531c40 | not ported: no caller (grep: none) | | |
| debug_return_zero | not ported: multiplayer only (four calls in game/unnamed_netpackets_0x441820.cpp's packet send / process) | | |
| debug_noop_mp_frame | not ported: multiplayer only (game/unnamed_netsession_0x440b40.cpp) | | |
| debug_noop_frame_end | ported | Rust dry, C++ real | b (FrameEnd calls it only in multiplayer with a debug flag) |
| debug_noop_cleanup | ported | Rust dry, C++ real | a (load), b |
| debug_noop_disp_rate | ported | Rust dry, C++ real | b (the console command cmd_disp_rate) |

Counts: **36 ported**, all 36 compared in check mode (0 trace-only); **3 left in C++**; **12 not ported**
(no caller 10, multiplayer only 2). 51 functions (the survey's count; the two dynamic initialisers of frametime.cpp's
saved limits are not functions of the survey).

## The port

- **Data stays the C++'s.** Each unit defines, under `RUST_MEM_TIME`, one `extern "C"` table of pointers to its
  globals and statics (`mem_time_timer_d`, `mem_time_ts_d`, `mem_time_ft_d`), so no static becomes a global name;
  the layouts are asserted in the header and in the Rust (`size_of` 7, 3 and 21 pointers). The repeatable mode's
  `exp_repro_virtual` / `exp_repro_dt` and FrameRateCap's `exp_display_exact_ms` are in frametime's table.
- **Calls out of the unit** go through the glue's shims `mem_time_w_*`: the clock (`QueryPerformanceCounter` /
  `Frequency`, `rdtsc`), `timer_lock`'s critical-section calls, `Sleep`, `atexit(timer_close)`, the repeatable mode
  (`exp_repro_clock_on`, `exp_repro_timer_get`, `exp_repro_frame_done`), `timer_wait`, `frametime_wait_us`,
  `gr_deactivate`, the message box, `exit`, `File::read_int` / `write_int`, `rand`.
- **Internal calls stay in Rust**: the Rust `FrameDone` calls its own `timer_get` and `UpdateTicker`, `timer_init`
  its `read_tsc`, `restore_limits` its `set_limits` (through the public names the depth guard would route them to the
  C++, and `UpdateTicker` would never be compared). The C++ reference does the same: the windows rename the callees
  inside the reference bodies too (`#define timer_get cpp_timer_get` in FrameDone's window).
- Lines (`wc -l`): 909 of Rust (about 560 of port; the rest the cargo-test stand-ins and three tests), 960 of glue,
  190 of header, 239 added to the five units (windows and data tables), 356 + 211 of difftest.

## Check mode

A module lock (recursive: an SRW lock with an owner and a count, usable before static initialisers run) serialises
every public name in `--rust-check`, because `timer_get` is also called from other threads (the agent thread's key
commands reach `key_mark`, which reads the clock). The recorders also record only on the checking thread.

- **C++ first** (`timer_init`, `timer_close`, `timer_get`, `read_tsc`, `FrameDone`): the plan's "the clock read once,
  both sides given the same value". The C++ runs for real; its world calls go through the units' `#define`s to the
  recorders `mem_time_cpp_*`, which make the call and record it with its answer. The snapshot is written back; the
  Rust runs in **replay** mode: each shim takes the C++'s recorded answer for the same call at the same position and
  makes no call (no second clock read, no second wait, no second `exp_repro_frame_done`, which advances the virtual
  clock). The two lists (kind and arguments) and the states are compared, and **the C++'s state is written back**, so
  the game goes on with the C++'s results in every case.
- **Rust first** (the rest): the Rust in **dry** mode (a world call is recorded, not made; none expected except the
  GameTimer file int and DebugError's calls), the snapshot written back, the C++ for real, results, states, rand and
  the lists compared. `GameTimer::read`: the glue reads the int once and replays it to the Rust; the C++ side is
  read's body, `SetTimeout(int)`. `GameTimer::write`: the C++ side is write's body, the int from
  `GetRemainingTime()` written once. `DebugError`: the C++ never returns; its exit recorder compares the lists (text
  hash of the box, its type, the exit code, `gr_deactivate`) and logs before the real `exit`.
- Snapshots: the timer's data (not `timer_lock`, which the C++ side initialises and the Rust side must not touch),
  the tickers and pause counter, frametime's 18 values and the 16-entry history; the timer's `value`; the rand state for
  `SetRandomTimeout`.
- Replay misses: when the Rust leaves the C++'s sequence of world calls (already a difference in the lists), a clock
  read the replay has no answer for reads the real clock, so a Rust loop on the clock still ends. If the Rust runs
  past the recorder's 131,072 entries without returning (a clock loop whose end the replay cannot give, as the first
  limiter port did on an overflowing state), the glue counts the difference, logs
  `rust mem_time: FrameDone differs ... did not return ...; stopping` and calls `exit(3)` (the report is written):
  in a check run a hang would be worse.
- Hot functions: `GameTimer::valid` / `invalidate` / `elapsed` run about 650,000 times per scenario (reach-r6.md);
  each check is a few dozen bytes of snapshot. Not sampled.

## Check results

All Observed on 2026-12-16 in this worktree.
- `cargo test --release` (src/rust/pathfinding): 171 passed (the module's three: the timers' wrap, FrameDone over a
  scripted clock with the limiter, DebugError's cut text).
- **The check mode, out of the game** (`tools/rust-mem_time-difftest.mjs`, final run 21:26): the five units and the
  glue compiled with `RUST_MEM_TIME_CHECK` and the player build's flags, the Rust compiled alone; 5 runs x 30,000
  random calls of every public name over random states, and 60 `DebugError` runs (one process each, ending in
  exit(1) after the comparison): **0 differences**. Compared calls per function in that run: FrameDone 28,056,
  timer_get 9,289 direct (19.8 million Rust calls with those inside FrameDone's limiter, each replayed against a
  C++ call), every other function between 150 and 1,900; DebugError 60.
- **Mutants** (`--mutate all`): **55 of 55 caught** by the check's own report (one or more per ported function;
  FrameDone has 15: each branch, the float forms of the frame and the history sum, the limiter's two compares, the
  clamps, the history reset and wrap, the fps forms, the carry, the divisor). Run at 21:23 on the generator before its
  last two hang fixes and again on the final code at 21:30: 55 of 55 again.
- What the difftest found:
  1. the limiter's compiled compares (above, "Pre-port check"): the first Rust looped forever on a state where
     `now - previous_done_time` overflows;
  2. states where the **C++ itself** waits for minutes: a non-finite `reported_frametime` with a negative clock, or
     an overflowing frame with a negative minimum, make the original's limiter wait up to 2^31 µs (about 36 minutes).
     Not reachable in a real frame (Inferred: `reported_frametime` is always finite and the minimum positive); the
     generator now keeps every limiter wait under 5 ms;
  3. `DebugError` with a text over 0x418 bytes: the C++ overruns its buffer (one difftest case showed a different
     box text); the generator keeps the text within the buffer, and the Rust's cut is pinned by a cargo test.
- Builds (through the lock): `--config experimental --compiler clang --arch x64 --rust` and `--rust-check`:
  `unresolved 0; multiply defined 0`, each with its `.addr`; plain x64 (experimental clang) and `--config fixed` (VC6):
  `unresolved 0; multiply defined 0` (all four between 21:24 and 21:31).
- Strict sweep of the five units (`VC6_STRICT=1 ... --only "vsdk/(timer|timestamp|frametime|debug|unnamed_debug_stubs_0x531c10)\.cpp"`,
  after the windows, 19:57): 50 match, **0 lost**. (One full sweep ran outside the lock by mistake at 19:56: a
  `--help` that the tool does not know; it only read.)
- In the game: not run by this agent (the rule). Requested from the game agent (`R7\game\requests.md`).

## What the lead must run

1. The game agent's runs requested in `R7\game\requests.md` (mem_time section): plain against `--rust` on
   walk-masad, undead-rider, writer-statscreen, khosani-lab or evil_joseph-fight, inventory-shop; `--rust-check` on
   walk-masad (the 'rust mem_time:' total line: 0 differences).
2. **A free run of the `--rust` exe without FixedFrameTime** (normal game speed, fps near the cap, the 'rust
   mem_time:' counters of FrameDone and timer_get nonzero): the only test of the Rust's world shims making their calls
   for real after start-up (the critical section, the counter, the waits). The difftest runs the check build, where
   the Rust's calls are replayed or dry, and the scenarios take the virtual clock before the critical section. Read,
   not run: an open risk until this run.
3. **A free run of the `--rust-check` exe without FixedFrameTime** (a couple of minutes in a level): the only run of
   the measured FrameDone (limiter, clamps, history, fps, the FrameRateCap carry) and of timer_get's real clock in the
   game. Every scenario runs under FixedFrameTime, so the state traces never execute these paths; until such a run,
   they are class (b) only.
4. At the merge: the full sweep (only the five units changed; no shipped byte changes) and check.mjs.

## Coverage notes

- Class (a) holds only for what FixedFrameTime runs: FrameDone's virtual branch, timer_get's virtual clock, the
  timers and tickers, the pause counters, the limits after cutscenes, the start-up (timer_init, read_tsc,
  frametime_initialize, debug_noop_cleanup at exit). The measured branch is class (b).
- Class (c): DebugError's text past 0x418 bytes (undefined behaviour in the C++; the Rust cuts it and counts it);
  wait arguments of 2^31 µs or more (sign against zero extension, above); a frequency of 0 and a random range of 0
  (both sides fault / abort).
- Scenario requests: `GameTimer::read` / `write` and `RealtimeTimer::reset` / `GetElapsedTime` to the writer
  (`R7\writer\requests.md`); no scenario of this lane's own (the paths it needs are the writer's save and conversation
  scenarios, and the measured frame needs a run without FixedFrameTime, which repro-run does not do).

## Open risks

- The limiter at the clock's 35.8-minute mark (above): a C++ behaviour the Rust reproduces; candidate fix for the lead.
  **Fixed 2026-12-17** (the owner asked for it): confirmed in the 64-bit object code (`sub` + `jle`); the C++ loop
  now subtracts in unsigned arithmetic and waits at most one minimum frame, and the Rust breaks on the wrapped
  difference with the same limit (docs/sum-exe/timing-bugs.md, #3, the correction). The difftest: 0 differences.
- The `--rust` exe's real-clock path after start-up is untested until the free run (item 2 above).
- In the check exe: a full recorder counts a difference, and a Rust that runs past it stops the program
  (`exit(3)`, logged); `DebugError`'s check keeps the module lock until the exit; `GameTimer::read`'s check compares
  the Rust with `SetTimeout(int)` on the int read once (the body of `cpp_read`, not `cpp_read` itself).

## Traps

- `0.02f * 1000` is 19.99999955: a 20 ms frame gives the tickers 19 ms (the original's truncation; the cargo test
  pins it).
- `__builtin_ia32_rdtsc` can be `#define`d to a recorder (the macro is replaced before the builtin is recognised).
- A difftest that drives the limiter with a random minimum frame waits that long for real on the C++ side: keep the
  minimum short (the first run waited on a minimum of many seconds).
