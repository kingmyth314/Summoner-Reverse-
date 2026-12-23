# ds_trace: the DirectSound shims, the device log and thread-safe check glue (round 9, helper_sound, 2026-12-17)

*Round 14, stage 1 (2026-12-22): the log's writer in Rust, below in "Round 14, stage 1".*

Round 9's helper for the four sound lanes (`round9-plan.md`, sound; brief in the round folder). Two jobs:
1. the **shims**: one C function per DirectSound / DirectSound3D / IKsPropertySet method and per ACM, mmio and
   multimedia-timer call the sound units make, called by the C++ units and the Rust alike, with a **device log**
   (`[Debug] DsTrace=1`), its tool (`tools/ds-trace-diff.mjs`) and a **per-thread recorder** for check mode;
2. **check glue that is safe across threads** (`engine/rust/rust_glue.h`).

Files: `src/decomp/modern/ds_shims.cpp`, `src/decomp/include/modern/ds_shims.h` (new), a four-line block at the top of
`vsdk/unnamed_ds_0x55bf90.cpp` and `vsdk/unnamed_sndstream_0x566560.cpp` (under `MODERN_BUILD`), one call line in
`modern/sound_trace.cpp` (the frame hook flushes the device log), `tools/ds-trace-diff.mjs` (new),
`include/engine/rust/rust_glue.h` (job 2), docs/tools.md.

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (rules, brief, notes, the four units read; prep 25d67f0c fast-forwarded) | 22:11 |
| Shim list agreed in the round folder (`shims.md`; the ds_layer and sndstream porters' requests answered) | 22:24 |
| Shims, device log, recorder written; experimental x64 built (unresolved 0) | 22:32 |
| `ds-trace-diff.mjs` written; job 2's design tested out of the game | 22:37 |
| Job 1 committed (f38f86fe; the game slots were busy until 22:51) | 22:48 |
| Session 1 (7 runs): walks, settled, `--rust`, the planted fault, the rider | 22:51-22:53 |
| Follow-up 4cc2fee2 (data blocks, id renumbering); session 2 (titus, pre-shim, paced riders) | 23:08 / 23:11-23:15 |
| Job 2 committed (761ed702) | 23:17 |
| Session 3 (titus `--rust-check` showed the os_init difference) | 23:24-23:29 |
| The claim fix 94a2e722 | 23:32 |
| Session 5: walks with the ACM block fix, titus `--rust-check` 0 differences | 23:40-23:42 |

## Job 1: the shims

**How the C++ units reach them without changing a body (Observed in the build).** DirectSound is COM; `vsdk/snd/ds.h`
declares its interfaces as C++ structs with virtual methods, and the units call `buf->Lock(...)`. A rename block cannot
rename a member call, so the shims hand out **proxy objects**: `ds_shim_DirectSoundCreate` / `_EAXDirectSoundCreate`
(the only two renamed names in unnamed_ds besides the Win32 ones) wrap the device in a `ds_proxy` whose first field is
a vtable of the shim functions in ds.h's slot order; `CreateSoundBuffer`, `DuplicateSoundBuffer` and `QueryInterface`
wrap what they return (B buffer, P 3D buffer, L listener, K property set). Every interface pointer the sound data holds
(`ds_channels[].pdsb`, `ds_buffers[].pds3db`, `ds_primary_buffer`, `ds3d_listener`, `ds_eax_property_set`,
`eax_property_set` ...) is then a proxy, every method call of the ds, ds3d and EAX units goes through
`ds_shim_<kind>_<method>(self, ...)`, and the Rust calls the same functions with the same pointers. The ds3d and EAX
units need no block at all. The ACM, mmio, timer and `CoUninitialize` calls are macros for `ds_shim_<ApiName>` (the
API's exact signature) in the two units' blocks. VC6 and the 32-bit clang build see nothing: the header is empty
without `MODERN_BUILD && _WIN64` (strict sweep: below).

- The slots the units never call (the Get* of the 3D interfaces, `Compact`, `Restore` ...) log `!unshimmed` and
  return `E_NOTIMPL` (none seen; grep of the four units, 2026-12-17).
- A proxy is never freed (a few dozen bytes per buffer; a channel's duplicate is one per play). A call after the last
  `Release` goes to the released object, as the original's would.
- `static_assert`s hold the vtable sizes against ds.h's interfaces.
- The list (42 shims): `shims.md` in the round folder and `ds_shims.h`. Not shimmed (not device calls):
  `LoadLibrary` / `FreeLibrary` in `ds_init` / `acm_init`, the critical section of `snd_stream_lock`, `sprintf`.
- Owner's answer (2026-12-17): the shims move into Rust at the host round (docs/future/rust-full-port.md, "Before the
  switch").

## The device log

`[Debug] DsTrace=1` (64-bit `FIXED_BUILD` builds; off by default; `DsTraceFile` default `agent\dstrace.txt`,
`DsTraceLast` default `StateTraceLast`, `DsTraceBeforeEpoch`), one line per shim call:

    <frame> <m|t> <name> <object> <arguments> = <result> [<out values>]

- `<frame>`: `exp_repro_frame` (the state trace's frames); `E <epoch>` opens each epoch; nothing before the first epoch
  (`ds_init`, the first loads) unless `DsTraceBeforeEpoch=1`.
- `m` the game thread, `t` another thread (the stream timer's `snd_timer_proc`).
- Objects by kind and creation order, never a pointer: `D1`, `B12`, `P3`, `L1`, `K1`; handles `m4` (mmio file), `a2`
  (ACM stream), `r1` (ACM driver), `i3` (ACM driver id), `t1` (timer). Numbers count from the process start (the menu
  before the save load plays sounds too, one buffer per play), so the tool renumbers them per kind by first appearance
  in the log (`--raw-ids` keeps them), the game thread's lines first.
- Floats `%.9g`; data as FNV-1a `#hash`: what an Unlock leaves in the locked area, what mmioRead read, what
  acmStreamConvert wrote, a property's data, a wave format. File names without their folder.
- `?` names: answers of the device that depend on real time (`?dsb.get_status`, `?dsb.get_current_position`,
  `?dsb.get_frequency`).
- `<frame> b blk <handle> <n> #hash`: the n-th 64 KiB of the data that came out of an mmio file (mmioRead, mmioAdvance)
  or an ACM stream (acmStreamConvert's output), counted from the handle's opening, in order, on any thread. First
  written over the bytes unlocked into a buffer (session 1): wrong, because a stream refill unlocks the whole locked
  area but ACM fills only `dst_used` of it (`snd_stream_fill_acm`), so what an Unlock covers depends on the play cursor
  (Observed: block 0 of the music's buffer differed between two plain runs, 2026-12-17).
- Writing: one lock for the file and the tables (the timer thread writes too); flushed at every frame end
  (`modern_sound_trace_frame`). With the key off a shim tests one flag and one thread-local pointer.

**How real time is treated** (`tools/ds-trace-diff.mjs`). Three parts are compared apart:
1. the game thread's calls, in order, frame by frame. A first difference is classed `answer` (only a `?` result),
   `result` or `call`; for an answer the tool also names the first non-answer difference after it, and for a call an
   earlier answer that differed (the code branched on the device). `--no-results` drops results, out values and the
   `?` calls (as `sound-trace-diff --no-results`), and the channel ends `dsb.stop`, `release`, `add_ref` (the ds
   layer stops and releases a finished channel when `?dsb.get_status` says it no longer plays); `--no-queries` the `?`
   calls only;
2. the other threads' calls, in order, **without their frames and without the refill calls** (`?dsb.get_current_position`,
   `dsb.lock`, `dsb.unlock`, `mmio*`, `acmStream*` size / header / convert): the timer refills a stream from where the
   device has played to, so how many of those calls a refill makes, and in which frame, change with real time. What is
   left (stops, plays, volumes, timer kills) must come in the same order. `--strict-timer` compares all of them;
3. the data: each handle's `blk` hashes must agree block by block (by `n`) where both logs have the block (a stream's
   bytes are the same and in the same order, only the chunks differ; a run that went on longer in real time decoded
   more: reported, not counted). The mmio blocks are left out unless `--mmio-blocks`: a refill seeks back over the
   source bytes ACM did not convert, so what passes through mmio depends on the refill sizes (Observed, session 5).

## Check mode: the recorder (per thread)

Not run by this helper (Inferred from the code): no call of mine reaches `ds_shim_rec_*` / `ds_shim_replay_*` /
`ds_shim_suspend`; the sound lanes call them from their glue. The lead's merge list (23:50) reports the sndstream
porter's check-mode difftest through them: 7,054 calls, 0 differences, 72 on the timer thread (their notes).

`ds_shims.h`: `ds_shim_rec_begin` / `_end` (the calls in between are made and recorded: method, object, an arguments
hash and text, result, out values, and the bytes the call wrote for its caller), `ds_shim_replay_begin` /
`int ds_shim_replay_end(msg, cap)` (the calls in between are not made: each is matched to the next record by method,
object and arguments and answered from it; returns the differences: other arguments, extra calls, calls left out,
records left over, other bytes; the first is described), `ds_shim_mode()` (0 / 1 / 2 on this thread),
`ds_shim_rec_count()`, `ds_shim_suspend` / `_resume` (ds_layer's request: put the context aside for the calls it records
one level up itself; recording side only). Details the sound porters asked for (requests.md in the round folder):
- **Lock** records the area's bytes; in replay it hands out a per-thread scratch prefilled with them (room n2 +
  0x2c000 past p1: `snd_stream_fill_acm` may write more than n2 into p2); **Unlock** compares the hash of n1 + n2.
- **mmioGetInfo / mmioAdvance** record the MMIOINFO and the bytes pchNext..pchEndRead; in replay the pointers point
  into a per-thread copy at the same offsets; Advance / SetInfo compare offsets from pchBuffer, never pointers.
- **acmDriverEnum**: each callback is a record (id, support, BOOL); in replay the Rust's callback is called with the
  recorded arguments (its own shim calls replay in order) and its BOOL compared.
- Descend compares the chunk asked for and the parent; the ACM headers their sizes and flags (not pbSrc / pbDst: the
  Rust's pbDst may be the Lock scratch); replay writes back the header without the buffer pointers, Convert the bytes.
- No pointer is compared except proxies and handles (the same values on both sides).
- In `--rust-check` only the C++'s calls reach the device and the log (replayed calls are not logged), so a
  `--rust-check` device log reads as a plain build's.
- Nesting: a begin while a mode is on only counts; a compared function called with `ds_shim_mode() != 0` should run
  one side (the C++) and not compare (ds_layer, sound_lib and sndstream do).

## Job 2: check glue across threads

**The problem (Inferred from the code; the round-8 case is docs/future/rust-port.md, round 8, the correction).**
`rg_module.depth` was one int for all threads. A compared call from another thread (the harness's agent thread, the
stream timer) during the game thread's comparison saw `depth > 0`, ran the C++ alone, and changed the state between the
game thread's two sides (`gameseq_set_state`, `gameseq_state_cur` 0x9e); with `depth == 0` it began a second comparison
over the same statics (snapshot, recorders), and the game thread then saw the other thread's depth and ran its own
calls as nested.

**The fix: one thread owns a module's comparison at a time** (`rust_glue.h`, "Threads"). `rg_nested` claims the module
for the calling thread (`owner`, a CAS on the address of a thread-local byte), the `rg_end` of the owner's last begun
comparison lets it go (a `held` count kept by `rg_begin` / `rg_end`), and the depth guard is the owner's alone. A call from another thread waits for the claim, first in line (the
owner, about to claim again, lets a waiting thread go first: without that the game thread, comparing call after call,
won nearly every time and the other thread timed out, Observed in the test below), then compares itself. If the claim
does not come in `RG_WAIT_MS` (2,000; a lock-order cycle of two modules on two threads, or a claim left by a glue path
that returns between `rg_nested` and `rg_end`), the call runs the C++ alone and counts in `off_thread`. A claim whose
owner holds it with depth 0 is taken over after `RG_STALE_MS` (10) when no comparison of the owner is open, after 50
times that when one is (counted `stale`). The report then writes a `threads:` line (waits, off-thread, overlap, stale).

**A correction (Observed 2026-12-17, 23:29).** The first form (761ed702) let the claim go when the depth reached 0. The
titus run on `--rust-check` then logged `input_os: os_init differs (#1 of 1 compared calls): world call 13: rs
GetModuleHandleA cpp atexit`: `rust_input_os.cpp` sets `M.depth = 0` around a world call that calls back into the
module (os_init's CreateWindow and `os_wndproc`); the callback's `rg_end` let the claim go inside os_init's comparison,
so the nested `os_find_previous_instance` claimed afresh and was compared on its own, and its world calls went into its
own record instead of os_init's. Fixed in 94a2e722 with the `held` count; the out-of-game test has that case now.

**The out-of-game test** (`glue_threads.cpp`, source below; clang x64, linked with nothing else): (1) the game thread
calls a compared setter 200,000 times while a second thread calls it now and then (the round-8 shape); (2) another
thread takes the claim through `rg_nested` and returns without comparing; the game thread's 1,000 calls must not
stall; (3) the input_os shape above; (4) a depth set by hand without `rg_begin` (`rust_parse_strings_test_depth`): the
call must run nested. Observed: with the old header (1) differed in 9 of 9 runs (2 to 137 differences;
in 7 of them the game thread also ran 51 to 98% of its 200,000 calls as nested, because of the other thread's depth); with 761ed702 (1) and (2) passed
and (3) failed (the nested call compared: 2 compared, 0 nested); with 94a2e722 (4) failed (the call compared); with the final header all four pass (4 runs of (1), 0
differences, every call of both threads compared; (2): 1,000 calls in 15 ms, one stale claim taken over). The claim is not the depth, so glue that reads `M.depth`
directly sees what it did before. `RG_TRACE_ONLY` and the off-thread counts are atomic adds. Chosen over
`thread_local` check state because the snapshots and recorders are statics of each glue file: two threads comparing at
once would share them; serialising keeps every glue file unchanged.

Known limits (Inferred, from a scan of the glue files 2026-12-17): `rust_input_os.cpp` sets `M.depth = 0` inside a
comparison for its world-call recorder (handled by the `held` count since 94a2e722: the correction above); `rust_character_instance.cpp`,
`rust_skeleton.cpp` and `rust_spells.cpp` read `M.depth` directly (another thread's call there still runs the C++ alone
while the owner compares, as before); `rust_dialogue.cpp` and `rust_evil_joseph.cpp` end some comparisons with
`M.depth--` instead of `rg_end`, which leaves the claim with the game thread (its `held` stays 1) until its next
compared call of that module or a takeover: another thread would wait 0.5 s (50 x RG_STALE_MS), then take it over;
neither module has a caller off the game thread (Inferred from names). A test-only depth setter
(`rust_parse_strings_test_depth`) sets the depth without `rg_begin`: a fresh claim with depth > 0 counts as nested,
as before round 9.

**The stream timer (for the sndstream porter).** `snd_timer_proc` holds `snd_stream_lock` and calls
`snd_stream_service` on the multimedia-timer thread. Compare it there: its glue claims the sndstream module on that
thread (the game thread's compared sndstream calls wait for it), the ds shims' recorder is per thread, so the service's
Lock / Unlock / mmio / ACM calls record and replay on the timer thread while the game thread does its own. The lock
order must be the same everywhere: **take `snd_stream_lock` in the glue before `rg_nested` in every compared function
whose body takes it** (the critical section is recursive for the owning thread), so it is always lock, then claim;
otherwise the game thread (claim, then lock) and the timer (lock, then claim) wait 2 s on each other and the timer's
call runs the C++ alone (off_thread).

## Acceptance (Observed, 2026-12-17, slot 0 or 1 of the round's test folders, Windows 11, the machine's sound device)

Scenarios: `walk-masad` (4,800 frames; `testsaves/01-barbarian-fighter.sav`), `undead-rider` (6,000;
`04-undead-rider.sav`), `late_bosses-titus-console` (12,000; `21-titus.sav`), each with `#ini Debug DsTrace=1` and
`SoundTrace=1` added (the titus one also `ExperimentalLog=1`). Exes: the experimental x64 build of this branch (plain),
`--define SETTLE_UNINIT` (settled), `--rust`, `--rust-check`, the planted-fault build, and the game agent's plain build
of the prep commit 25d67f0c (no shims: "pre-shim").

**Real time.** An unpaced repeatable run plays 4,800 frames in about 15 s of wall time (5 times faster than the game's
clock), so sounds outlast their frames: which channel is still playing (`?dsb.get_status`), and in the Undead Rider
whether a play finds a free channel at all (`snd_play_3d` = s-1 at frame 4,474 in one run, SoundTrace), depend on the
wall clock. `repro-run --pace` plays at the game's speed (6,000 frames in 105 s).

| Comparison | Result |
|---|---|
| plain walk against plain walk (session 1), default | game thread differs at frame 1,376, class **answer** (`?dsb.get_status` 1 against 0; then the ds layer stops that channel in one run) |
| the same, `--no-results` | game thread **identical**, 5,109 calls; timer thread identical (0 calls left after the refills) |
| settled walk against `--rust` walk (session 1), `--no-results` | game thread **identical**, 5,109 calls (default: an answer at frame 906, as above) |
| plain Undead Rider, two unpaced runs, `--no-results` | differs at frame 4,474: a play that found no free channel in one run (above); SoundTrace sees the same (`s318` against `s-1`) |
| plain Undead Rider, two paced runs, `--no-results` (session 2, the job 1 exe: its data blocks were the first, wrong form) | game thread **identical**, 6,433 calls; SoundTrace identical by default, 68,295 calls; state traces identical; all three parts identical are shown only for settled against `--rust` (session 3) |
| data blocks of the session 1 and 2 logs | differed at block 0 of the music's buffer: the first block form (unlocked bytes) was wrong (see "The device log"); fixed in 4cc2fee2 |
| session 3 (4cc2fee2): settled against `--rust` walk, `--no-results` | game thread identical; data: the music's ACM stream differed at block 0, because its output before the log's window was not counted (the stream opens in the menu); fixed in 94a2e722 |
| session 3: settled against `--rust` Undead Rider, both paced, `--no-results` | **identical**: game thread 6,433 calls, data 225 blocks in 40 handles; SoundTrace identical by default (68,295 calls); state traces identical |
| session 5 (94a2e722): plain walk against plain walk, `--no-results` | **identical**: game thread 5,109 calls, timer thread, data 60 blocks of 64 KiB in 24 handles (one run decoded one block more of a stream: reported, not counted); SoundTrace and state identical |
| session 5: settled walk against `--rust` walk, `--no-results` | **identical**: game thread 5,109 calls, data 58 blocks; SoundTrace (212,402 calls) and state identical |
| session 5: plain walk against settled walk | differs at frame 817 (`dsb.set_frequency` 100000 against 100): the footstep pitch, the settled never-written read of round 6 (expected; plain is not the reference for `--rust`) |
| mmio data blocks (sessions 3 and 5) | differed once between settled and `--rust` (block 1 of a stream file, frame 2,901) and not between two plain runs: a refill seeks back over the source bytes ACM did not convert, so what passes through mmio depends on the refill sizes. The cause is Inferred (from `snd_stream_fill_acm`'s `mmioSeek(src_used - got)`), not shown call by call. Left out of
the comparison by default (`--mmio-blocks` includes them); the game thread's reads are compared in part 1 and a stream's decoded data by its ACM blocks |
| pre-shim (25d67f0c) walk against this branch's plain walk | state trace **identical** (4,800 frames), SoundTrace **identical** (212,402 calls): the shims change nothing the game does |
| planted fault (`ds_volume_to_attenuation` returns the table's value - 1; a scratch build, not committed) against plain | DsTrace: **caught at frame 1** (`dsb.set_volume B106 -3184` against `-3185`, class call), default and `--no-results`; SoundTrace: identical (212,402 calls; also `--top --no-results`); state trace: identical |

**Job 2's run** (`late_bosses-titus-console`, 12,000 frames, `--rust-check`, `ExperimentalLog=1`): with 761ed702 one
difference, `input_os: os_init` (the correction in "Job 2"); with 94a2e722 **0 differences**: no `differs` line, every
module's `at exit` line says 0 differences (70 lines), no `threads:` line (no call waited for another thread's
claim in this run); its state trace identical to the 761ed702 run's. Again with a0bcbcf2 (23:56): 0 differences, 70 `at
exit` lines with 0, no `threads:` line, state trace identical to the 94a2e722 run's.

**The out-of-game difftests with the final header** (Observed 23:50-23:52, through the build lock): `rust-mem_time-difftest`
(4 runs x 20,000 cases + 40 DebugError runs, 0 differences), `rust-input_os-difftest` (4 seeds x 60,000 cases, 0),
`rust-game_misc-difftest` (0). `rust-parse_strings-difftest` does not link: `undefined symbol: modern_ft_table_open`
(parse.cpp calls the FileTrace hook since c54f8593, 2026-12-16, and the difftest has no stand-in for it); not caused by
this round, not fixed here.

**What `--no-results` cannot see:** it drops `dsb.stop`, `release` and `add_ref`, which are the ds layer's own channel
logic (`ds_channel_release`, the free-channel search). A Rust ds layer that stops or releases the wrong channel shows
only in the `--rust-check` replay (the calls are matched there), or by default when the device answers happen to
agree: the ds_layer porter's planted fault must not sit in that logic.

Also from the logs: no `!unshimmed` slot and no `!unwrapped` interface was called; the only failing HRESULTs are
`?dsb.get_frequency` and `dsb.set_frequency` = `0x8878001e` (DSERR_CONTROLUNAVAIL), 19 each in the walk, 77 in the
rider, 50 in the titus scenario. That answers round 6's Unknown in `sound_log.md` (why `ds_get_frequency` fails on
every footstep): the buffers are created with flags `0xca` (STATIC, CTRL3D, CTRLPAN, CTRLVOLUME), without
DSBCAPS_CTRLFREQUENCY (0x20), so DirectSound refuses frequency calls (Observed in the 64-bit build; the shipped
Sum.exe makes the same CreateSoundBuffer call, so the same answer on real DirectSound is Inferred).

## Round 14, stage 1: the writer in Rust (ds, 2026-12-22)

Round 14's stage 1 moves the instruments to Rust (`round14-plan.md`). This lane: the device log's writer, `[Debug]
RustTraces=1` (the Rust writes `DsTraceFile` alone) or `2` (both: the C++ writes `agent\dstrace.txt`, the Rust
`agent\dstrace.rs.txt`, and the two must be byte-identical). Files: `src/rust/pathfinding/src/ds_trace.rs` (feature
`ds_trace`, define `RUST_DS_TRACE`, set by link-build's `--rust`, `--rust-check`, `--retire`), the hooks in
`modern/ds_shims.cpp` under `RUST_DS_TRACE`, the difftest `tools/rust-ds_trace-difftest.mjs` with its driver
`src/rust/pathfinding/src/ds_trace/difftest.cpp`.

**What moved, what stayed (Observed in the code).** The Rust does, on its own: the settings (`DsTrace`, `DsTraceFile`,
`DsTraceLast`, default `StateTraceLast`, `DsTraceBeforeEpoch`) and the file (`fopen "w"`, CRT text mode as the C++, so
the same CR LF; a 256 KiB buffer; the header line), the window, each call line's frame and thread words (its own thread
id of the game thread, taken at init), the `E <epoch>` lines, a handle table of its own (the same 512 slots, ids per kind
in creation order, a known handle keeps its id), the `b blk` (64 KiB) and `b wrt` (16 KiB) FNV-1a block hashes and
their lines (`%d`, `%u`, `%016llx` written out in Rust), each thread's refill bookkeeping (which bytes of an Unlock the
refill's acmStreamConvert produced; a table keyed by thread id instead of `thread_local`, which a `no_std` crate on
stable Rust does not have), the flush at each frame end. Also `rs_ds_fnv` (the C++ `ds_fnv`). The C++ stays the caller
of every event and keeps what the check-mode recorder shares: the proxies and their ids, the argument words of each call
line (`%lld`, `0x%llx`, `%.9g`, the hash words, the file names), the recorder and the forwarding. A call line in the
Rust file is the Rust's frame and thread words followed by the C++'s argument words.

**The C++ changed in three places, its file unchanged in form (Inferred from the code, and Observed in the difftest's
RustTraces=0 runs):** the frame and epoch count are read once per event and passed to the window, the line and the
Rust (before, the C++ read `exp_repro_frame` again for each block line: a frame the game thread changes in between
could be read twice); `dt_hblocks` takes the lock once with its window inside; a refill's Unlock takes the lock once for
both parts (before, once per part). None of these changes a line in a run whose threads do not race (the window
boundary is the only place a race could show, as before).

**Threads and the lock.** One lock, the shims' `ds_lock` (SRW, exclusive): the Rust takes none of its own. Every
`rs_ds_trace_*_locked` is called by the C++ inside the critical section of the C++ writer's part of the same event, so
the game thread's and the timer thread's lines come in the same order in both files (two locks would let the threads
interleave differently in each file). `rs_ds_trace_prefix` runs outside the lock (it reads what init wrote, and the
thread id). Nothing in the module allocates (fixed tables, stack lines; the CRT `FILE` is opened on the game thread at
init) and nothing can panic (every index is a checked `position` or bounded; Inferred from the code, no `unwrap`).
The C++ never holds `ds_lock` while it calls the device or the timer API (Observed: the log is written after the real
call), and the Rust adds no call under it except the CRT's `fwrite` and `fflush`.

**Planted faults** (`[Debug] RustDsTraceFault`, test only, Rust side): 1 the block hashes start from FNV0 ^ 1 (a wrong
seed), 2 the `blk` and `wrt` lines leave out their block number (a skipped field), 3 every call line's frame + 1.

**The difftest** (`node tools/rust-ds_trace-difftest.mjs [--runs N] [--frames F] [--seed S] [--keep]`; no game, no
download; the Rust module built alone with rustc). The driver calls the real shims, compiled with `RUST_DS_TRACE`, on this
machine's mmio, ACM (the PCM converter, 8 to 16 bits) and DirectSound (two secondary buffers, a hidden window for the
cooperative level, no Play): a multimedia-timer thread (2 ms) refills one buffer from one stream with wrapping Locks
(two parts), while the main thread reads a 900 KB file plainly and through mmioGetInfo / mmioAdvance, refills a
second buffer, sets volumes and pans, opens and closes a second mmio file and the second stream, and ends frames
(`ds_trace_frame`) over three epochs (0 = before the first save load). **Observed 2026-12-22 18:08:** 12 dual runs (400
frames per epoch, DsTraceLast 0 / 150 / 333, DsTraceBeforeEpoch 0 / 1) byte-identical, 211 to 898 KB each, with 2,470
to 10,601 timer-thread lines, 39 to 190 mmio blocks, 62 to 278 ACM blocks and 213 to 919 `wrt` blocks per run; each
fault caught at its first line (1: `blk m1 61`; 2: the same line without its number; 3: the first call line);
RustTraces=0 writes `dstrace.txt` alone, opened by the C++ (the host log says who), RustTraces=1 the same name, opened
by the Rust.

**In the game (Observed 2026-12-22 18:46-19:04, the game agent's acceptance d1 of bbf75e57, `--rust` x64 under OpenGL,
`RustTraces=2`, `DsTrace=1`; its summary in the round folder, `game/results/ds-SUMMARY.txt`):** `dstrace.txt` and
`dstrace.rs.txt` byte-identical in all 13 scenarios (`sndstream-music-loop`, `sndstream-console-end`,
`writer-sound-menu-music-loop`, `writer-sound-level-change`, `writer-sound-masad-ds`, `writer-sound-masad-eax-v2`,
`writer-sound-dialogue-azha`, `undead-rider`, `lateboss-titus`, `tentacle-fight`, `levels48`, `characters-levels`,
`writer-cutscene-play`: streamed and menu music, 3D sound with and without EAX, dialogue, level changes, the cutscene,
bosses), 0.28 to 2.5 MB each, with 1,489 to 5,327 timer-thread lines and 518 to 5,731 `wrt` blocks where counted (5 of
them, by me). Each planted fault made both of its pairs differ (`writer-sound-masad-ds`, `sndstream-music-loop`): 1
and 2 at the first `wrt` line (line 23), 3 at the first call line. Settled against `--rust` on every trace: 12 of 13
identical (`levels48` with its known tables), `undead-rider` one picture cell at 1:1140 (PixTrace; the game agent
marks it seen before; this writer does not touch the picture). Not run: `writer-sound-options-volume` (left out of
the game agent's list) and `RustTraces=1` in the game (the difftest covers it).

**Not done here:** the C++ writer's functions are not renamed `cpp_*` (helper_a's census rule): in stage 1 the C++ shims
are the callers of both writers, so the C++ half is live code, not a reference behind the switch. It becomes one in stage
2, when the shims move.

### For stage 2's ds lane: what to port, in this order (Inferred from the code, 2026-12-22)

1. **The lock and the tables:** `ds_lock` into Rust (a static SRW lock; the C++ shims, renamed `cpp_*` behind
   `RustHost=0`, keep their own), the proxy table (`ds_proxy`, `ds_wrap`, `ds_is_proxy`, `ds_kind_count`: the proxies' and
   handles' ids share one counter array per kind), then the one handle table (this module's table becomes the only one;
   `ds_handle_add` / `_remove` / `_id`).
2. **The call line's words** (`dsc`'s `put`, `obj_word`, `hword`, `ai`, `ax`, `af`, `ap`, `ah_`, `abytes`, `aguid`,
   `astr`, `res`, `resx`, `out`, `hash_word`): `%.9g` needs a formatter that prints as the CRT's `vsnprintf` (the harness
   uses `harness_fmt_ms` for that; a difftest of the float words against the CRT over random floats, denormals, infinities
   and NaN), and the 900-byte line cut (`put` stops at 898 characters with the prefix). The argument hash `ah` is the
   recorder's, so it moves with step 3, not here. After this step the C++ passes no text, and `RustTraces=2` compares
   two complete writers.
3. **The recorder** (`ds_ts`, `ds_rec`, `pre`, `rec`, `rres`, `rout`, `rblob`, `blob`, `ds_diff`, `ds_grow`,
   `rec_begin` / `_end`, `replay_begin` / `_end`, `suspend` / `resume`): per thread. A `no_std` crate on stable has no
   `thread_local`: a table keyed by thread id (as the refills here) or `TlsAlloc`; the recorder allocates (`ds_grow`:
   malloc / realloc), on the timer thread too, as the C++ does: allowed there, since the C++ does the same, but keep it
   out of the lock.
4. **The forwarding:** the COM shims (vtables in `ds.h`'s slot order, checked by a layout test; `QueryInterface`'s
   wrapping by IID; `Lock`'s replay scratch with 0x2c000 bytes of room), ACM with the enumeration trampoline
   (`t_enum_fn` is per thread), mmio (`ds_info_back` and the offsets from `pchBuffer`), the timer (`timeSetEvent`'s
   callback is the unit's: the Rust passes it through). **Never hold the lock across a device or timer call:**
   `timeKillEvent` waits for a running callback, and the callback (the stream refill) takes the lock.
5. **The `DsReadBack` hook** (plan: a Get after each Set, test only) last, once the forwarding is Rust.

The witness for each step: this module's file against the C++ file in `RustTraces=2` (steps 1 and 2), the sound lanes'
check-mode difftests and `--rust-check` runs (step 3), SoundTrace and the state trace (step 4).

## The thread test source (`glue_threads.cpp`)

Build with `clang++ --target=x86_64-w64-mingw32 -O2 -Isrc/decomp/include glue_threads.cpp`; run with no argument
(case 1), `stale` (case 2), `zero` (case 3) or `handdepth` (case 4); exit code 0 = pass. Not committed as a file: the
brief lists the files this helper may change.

```cpp
// Two threads calling one compared function (the shape of rust_game_misc.cpp's GM_COMPARE_V: the Rust first, the
// C++ second, the snapshot compared), round 9 helper_sound job 2. Built against the old and the new rust_glue.h:
//   clang++ --target=x86_64-w64-mingw32 -O2 -I<dir with engine/rust/rust_glue.h> -I<repo>/src/decomp/include glue_threads.cpp
// Exit code 0 when no comparison differed.
#define REPRO_RAND_STANDIN
#include <windows.h>
#include "engine/rust/rust_glue.h"

static const char *const names[] = { "set_state", "inner" };
extern "C" unsigned long long rs_test_counters[2];
unsigned long long rs_test_counters[2];
RG_COUNTERS(2);
RG_MODULE(M, "test", 2, names, rs_test_counters, NULL);
static rg_snapshot snap;
static int state_cur;

static void spin(int n) { for (volatile int i = 0; i < n; i++) {} }
static void cpp_set(int s) { *(volatile int *)&state_cur = s; spin(300); }
static void rs_set(int s) { spin(300); *(volatile int *)&state_cur = s; }

void set_state(int s)
{
    RG_NESTED(&M, 0, cpp_set(s));
    rg_check k;
    rg_begin(&k, &M, 0);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, state_cur);
    rg_snap_save(&snap);
    rs_set(s);
    rg_snap_mid(&snap);
    M.cpp[0]++;
    cpp_set(s);
    rg_snap_compare(&snap, &k, true);
    rg_end(&k);
}

static volatile LONG stop;
static DWORD WINAPI other(void *)
{
    // The harness's thread: a few calls now and then (the agent thread's quit, round 8).
    int n = 0;
    while (!stop) {
        set_state(0x9e);
        n++;
        Sleep(0);
    }
    return n;
}

// Case 4 (input_os, os_init): a comparison sets M.depth to 0 around a world call that calls back into the module (a
// compared function, compared there), restores it, then calls another compared function, which must run nested.
static void inner()
{
    if (rg_nested(&M, 1))
        return;
    rg_check k;
    rg_begin(&k, &M, 1);
    rg_end(&k);
}
static void outer()
{
    if (rg_nested(&M, 0))
        return;
    rg_check k;
    rg_begin(&k, &M, 0);
    int saved = M.depth;
    M.depth = 0;
    inner();            // the callback: compared
    M.depth = saved;
    inner();            // after it: nested
    rg_end(&k);
}

// Case 3: another thread takes the claim through rg_nested and returns without comparing (a glue path such as
// spells.cpp creature-spell branch): the game thread must not stall on it.
static void leaky() { if (rg_nested(&M, 0)) return; }
static DWORD WINAPI leaker(void *) { leaky(); return 0; }

int main(int argc, char **argv)
{
    if (argc > 1 && !strcmp(argv[1], "handdepth")) {
        // Case 5 (rust_parse_strings_test_depth): the depth set by hand, no rg_begin: the call runs nested.
        M.depth = 1;
        set_state(7);
        M.depth = 0;
        printf("hand-set depth: compared %llu (want 0), C++ alone %llu (want 1)\n", M.checks[0], M.cpp[0]);
        return (M.checks[0] == 0 && M.cpp[0] == 1
#ifdef RG_HAS_OFF_THREAD
                && !M.owner
#endif
                ) ? 0 : 1;
    }
    if (argc > 1 && !strcmp(argv[1], "zero")) {
        outer();
        printf("zero case: inner compared %llu (want 1), C++ alone %llu (want 1), owner after %s\n", M.checks[1], M.cpp[1],
#ifdef RG_HAS_OFF_THREAD
               M.owner ? "held" : "free"
#else
               "n/a"
#endif
        );
        return (M.checks[1] == 1 && M.cpp[1] == 1
#ifdef RG_HAS_OFF_THREAD
                && !M.owner
#endif
                ) ? 0 : 1;
    }
    if (argc > 1 && !strcmp(argv[1], "stale")) {
        HANDLE t = CreateThread(NULL, 0, leaker, NULL, 0, NULL);
        WaitForSingleObject(t, INFINITE);
        DWORD t0 = GetTickCount();
        for (int i = 0; i < 1000; i++)
            set_state(i & 0xff);
        DWORD ms = GetTickCount() - t0;
#ifdef RG_HAS_OFF_THREAD
        unsigned long long stale = M.stale, off = M.off_thread;
#else
        unsigned long long stale = 0, off = 0;
#endif
        printf("stale case: 1000 calls in %lu ms, compared %llu, differed %llu, stale claims taken over %llu, off-thread %llu\n",
               ms, M.checks[0], M.diffs[0], stale, off);
        return (ms < 500 && M.diffs[0] == 0 && M.checks[0] == 1000) ? 0 : 1;
    }
    HANDLE t = CreateThread(NULL, 0, other, NULL, 0, NULL);
    for (int i = 0; i < 200000; i++)
        set_state(i & 0xff);
    stop = 1;
    WaitForSingleObject(t, INFINITE);
    DWORD n = 0;
    GetExitCodeThread(t, &n);
#ifdef RG_HAS_OFF_THREAD
    unsigned long long off = M.off_thread;
#else
    unsigned long long off = 0;
#endif
    printf("compared %llu, differed %llu, C++ alone %llu, off-thread %llu, other thread's calls %lu\n", M.checks[0],
           M.diffs[0], M.cpp[0], off, n);
    return M.diffs[0] ? 1 : 0;
}
```
