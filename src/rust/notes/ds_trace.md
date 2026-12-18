# ds_trace: the DirectSound shims, the device log and thread-safe check glue (round 9, helper_sound, 2026-12-17)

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
   more: reported, not counted).

## Check mode: the recorder (per thread)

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
for the calling thread (`owner`, a CAS on the address of a thread-local byte), `rg_end` lets it go when the depth comes
back to 0, and the depth guard is the owner's alone. A call from another thread waits for the claim, first in line (the
owner, about to claim again, lets a waiting thread go first: without that the game thread, comparing call after call,
won nearly every time and the other thread timed out, Observed in the test below), then compares itself. If the claim
does not come in `RG_WAIT_MS` (2,000; a lock-order cycle of two modules on two threads, or a claim left by a glue path
that returns between `rg_nested` and `rg_end`), the call runs the C++ alone and counts in `off_thread`; the report
then writes a `threads:` line (waits, off-thread, overlap). The claim is not the depth, so glue that reads `M.depth`
directly sees what it did before. `RG_TRACE_ONLY` and the off-thread counts are atomic adds. Chosen over
`thread_local` check state because the snapshots and recorders are statics of each glue file: two threads comparing at
once would share them; serialising keeps every glue file unchanged.

Known limits (Inferred, from a scan of the glue files 2026-12-17): `rust_input_os.cpp` sets `M.depth = 0` inside a
comparison for its world-call recorder (only the owner's view changes: harmless now); `rust_character_instance.cpp`,
`rust_skeleton.cpp` and `rust_spells.cpp` read `M.depth` directly (another thread's call there still runs the C++ alone
while the owner compares, as before); `rust_dialogue.cpp` and `rust_evil_joseph.cpp` end some comparisons with
`M.depth--` instead of `rg_end`, which leaves the claim with the game thread until its next compared call of that
module (another thread would wait up to 2 s, then run the C++ alone; neither module has a caller off the game thread,
Inferred from names).

**The stream timer (for the sndstream porter).** `snd_timer_proc` holds `snd_stream_lock` and calls
`snd_stream_service` on the multimedia-timer thread. Compare it there: its glue claims the sndstream module on that
thread (the game thread's compared sndstream calls wait for it), the ds shims' recorder is per thread, so the service's
Lock / Unlock / mmio / ACM calls record and replay on the timer thread while the game thread does its own. The lock
order must be the same everywhere: **take `snd_stream_lock` in the glue before `rg_nested` in every compared function
whose body takes it** (the critical section is recursive for the owning thread), so it is always lock, then claim;
otherwise the game thread (claim, then lock) and the timer (lock, then claim) wait 2 s on each other and the timer's
call runs the C++ alone (off_thread).

## Acceptance

(see below; filled in as the runs come)
