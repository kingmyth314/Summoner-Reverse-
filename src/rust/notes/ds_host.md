# ds_host: the DirectSound, ACM, mmio and timer shims' forwarding in Rust (round 14 stage 2, ds2, 2026-12-22)

Plan: [round14-plan.md](round14-plan.md), stage 2, the ds lane. The shims themselves (round 9) and the device log are in
[ds_trace.md](ds_trace.md); its section "For stage 2's ds lane" gave the order. Files: `src/rust/pathfinding/src/host_ds.rs`
(feature `host_ds`, define `RUST_HOST_DS`, both set by link-build's `--rust`, `--rust-check`, `--retire`; helper's rows),
`modern/ds_shims.cpp` (the C++ host renamed, the Rust's view of the tables and writers, `DsReadBack`), the difftest
`tools/rust-host_ds-difftest.mjs` with its driver `src/rust/pathfinding/src/host_ds/difftest.cpp` and crate root
`host_ds/difftest_root.rs`.

## What moved (Observed in the code)

The Rust defines the public names (`ds_shim_*`, host-cnames.md rule 1) of all 61 shims (the 3 creation and COM-wide calls,
the device, buffer, 3D buffer, listener and property-set methods, ACM, mmio, the timer), the proxies and their **method
tables** (`ds_rs_vt_D/B/P/L/K`, `#[repr(C)]`, slot order of `vsdk/snd/ds.h`; the proxy layout asserted on both sides: 24
bytes, `real` +8, `kind` +16, `id` +20), `QueryInterface`'s wrapping by IID (the IIDs are the same `dxguid` symbols the C++
reads), the unshimmed slots' `E_NOTIMPL`, ACM's **enumeration trampoline** (`extern "system"`; the callback and the
caller's instance go to it through acmDriverEnum's instance word, so no thread-local is needed: ACM calls back on the
calling thread before it returns), mmio (the offsets of `pchNext` / `pchEndRead` from `pchBuffer`), the timer (the unit's
callback passed through), and **every argument word** of each `DsTrace` line (`%lld`, `0x%llx`, `%lu`, `%016llx` hashes,
`%p` as 16 upper-case digits, `%.9g` by a copy of gl_trace.rs's `fmt_g`, file names, the 898-character cut of the C++'s
900-byte buffer and the 896 of file names). The proxies' ids are atomics per kind (the C++ took `ds_lock`; the handles keep
`ds_kind_count`, other kinds). Every Win32 call is declared by hand (handles as pointers); the structure offsets the Rust
reads are constants checked by `static_assert` in ds_shims.cpp against this compiler's Windows headers (`MMIOINFO` and
`ACMDRIVERDETAILSA` are packed: `pchBuffer` +32, `szShortName` +44).

**The C++ host** (`cpp_ds_shim_*`, via `DS_NAME`; host-cnames.md rule 2) runs when `[Debug] RustHost=0`, and in **check mode**
(`ds_shim_mode() != 0`): the recorder stays C++ (brief), so a recorded or replayed call is the C++ shim's whole. Under
`RUST_HOST_DS` the C++ `ds_wrap` / `ds_is_proxy` call the Rust's (`rs_ds_host_wrap`, `rs_ds_host_is_proxy`), so both hosts
hand out one family of proxies with one set of tables; the C++ tables compile out. Under `RUST_HOST_DS_RETIRED` (`--retire
host_ds`, feature `retired_host_ds`) the C++ forwarding compiles out and the Rust names no `cpp_*`.

**What stays C++** (ds_shims.cpp): the recorder; the handle table with its ids (`ds_host_handle_add/remove/id`, which also
feed the Rust writer's own table, as before); `ds_lock`; the two writers' halves. The Rust shim begins a line with
`ds_host_line_begin` (the writers' frame and thread words, which writers log, `DsReadBack`) and ends it with
`ds_host_line_end` (`dt_write`: the C++ writer gets prefix + body, the Rust writer ds_trace.rs its own prefix + the same body,
under one lock, as the C++ `dsc` destructor did); the block hashes and the refill bookkeeping are `ds_host_hblocks` and
`ds_host_refill_*`. A line is written when the Rust `Line` is dropped, at the end of the shim, as the C++ destructor: the
`b blk` / `b wrt` lines of an mmioRead, a Convert or an Unlock come before their call line in both hosts.

**Threads and the lock (Inferred from the code, Observed in the difftest's timer runs):** the Rust takes no lock and keeps no
state but the id atomics and two settings read once (atomics). `ds_lock` is taken only inside the `ds_host_*` calls, after
the device call (never across one: `timeKillEvent` waits for a running callback, which takes the lock). Nothing allocates
except a proxy (`calloc`, never freed, as the C++), nothing panics (bounded buffer writes, no unwrap; `panic = "abort"`
would end the game on the timer thread with no message).

## `[Debug] DsReadBack=1` (test only; both hosts)

After each Set call the matching Get, written on the Set's line after its result: ` rb 0x<hr>` and, if the Get succeeded,
the values. `dsb.set_volume` / `set_pan` / `set_frequency` (`%lld`), `dsb.set_format` (the bytes written and their hash),
the 3D buffer's distances, mode, position, velocity, the listener's factors, orientation (6 floats), position, velocity
(`%.9g`), `ksps.set` (the property read back into a buffer of the same size: returned length and hash). Only on a logged
line outside check mode (the recorder's calls are never extended). With it the log shows what the **device** holds, not
only what the game asked for: a forwarding fault that leaves the arguments alone (a wrong volume) is seen.

## Planted faults `[Debug] RustDsFault=1..3` (test only, the Rust host only)

1 `SetVolume` gets the volume 100 off (the forwarding only: the line shows the game's value, the `rb` word the device's);
2 the value word of `dsb.set_pan` left out of the line (until 23:30 the z word of `ds3db.set_position`: the game scenarios never call the 3D interfaces, see below); 3 `mmioSeek` from the start lands 2 bytes further (the forwarding
only: the seek's result and every read hash after it differ).

## The difftest (Observed 2026-12-22, 22:40)

`node tools/rust-host_ds-difftest.mjs [--runs N (8)] [--frames F (300)] [--seed S] [--fmt N (200000)] [--no-run] [--keep]`:
one exe with both hosts (ds_shims.cpp with `RUST_HOST_DS`, the Rust built alone with rustc), out of the game, on this machine's
mmio, ACM (the MS-ADPCM driver found by the enumeration, as acm_init; the PCM converter) and DirectSound (the primary buffer
with its listener, a 3D buffer and its property set, a duplicate, two stream buffers, an EAX device; nothing played), a WAV
file's RIFF chunks, an unshimmed slot (`Restore`), an unwrapped interface (`IUnknown`), frames and three epochs. Results of the
first run (`--runs 4`):
- the method tables against ds.h by method name: 44 named slots in place; the number words against the C runtime's
  `snprintf`: 200,000 values (`%.9g` of any float, NaN, infinities, denormals; `%lld`, `0x%llx`, `%p`, `%016llx`), 0 differences;
- **deterministic runs** (one thread, the timer set and killed but idle): `RustHost=0` and `1` byte-identical in 4 of 4 (127 to 138 KB,
  about 2,400 lines, every one of the 61 names, 230 to 248 `rb` words where DsReadBack was on); each host's `RustTraces=2` pair identical;
- the faults: 1 caught at its first `rb` word (`-362` / `-462`), and not seen without DsReadBack (as designed); 2 at the first
  `ds3db.set_position`; 3 at the first seek from the start (`= 412816` / `= 412818`);
- **with the timer thread** (real time, about 1,000 timer lines a run): each host's `RustTraces=2` pair identical, 4 of 4;
- the rehearsal form (`RUST_HOST_DS_RETIRED` + `retired_host_ds`, the Rust alone) byte-identical to `RustHost=1`, 2 of 2.

After fault 2 moved to the pan word (23:30) the difftest passed again, the same parts (fault 2 caught at the first `dsb.set_pan`).

## In the game (Observed 2026-12-22, 22:49 to 23:40; game2's acceptance d2 of 982d019b, unpaced, OpenGL)

`R14\game2\results\ds2-SUMMARY.txt`. Stage 1's 13 sound scenarios (streamed and menu music, level changes, dialogue, the cutscene,
bosses, 48 levels), each as settled, `--rust` with `RustHost=0` (h0) and `--rust` (RustHost=1), with `DsTrace=1`, `DsReadBack=1` and
`RustTraces=2`:
- game2's judge (every trace but DsTrace, which it lists only in unpaced runs): set:rust, h0:rust, set:h0 39 of 39 OK (levels48 its
  known tables); the host traces identical; **dual mode 130 of 130 twins identical**, the dstrace pair among them in all 13;
- DsTrace h0 against rust by me with `ds-trace-diff.mjs`: identical with `--no-results` where the runs did not branch on real time; in
  `levels48` the first difference is a channel's `?dsb.get_status` answer (playing in one run, done in the other at frame 5995), after
  which the ds layer updates one channel fewer: real time, as stage 1's baselines (paced runs asked of game2). In every run of both
  hosts each `dsb.set_volume`'s `rb` word equals its argument (0 mismatches): the device holds what the game asked for;
- faults on `writer-sound-masad-ds`, `-eax-v2`, `sndstream-music-loop`: **1** caught by DsTrace at frame 1 (class `result`: `rb 0x0
  -3184` / `-3284`) in all three, and by nothing else (game2's judge: SoundTrace, state, Pix, Gl, globals identical: the forwarding
  only); **3** caught at frame 1 in all three (the WAVE chunk is not found at the shifted offset; SoundTrace and the globals then differ
  too); **2** (then the z word of `ds3db.set_position`) **not caught: no scenario calls the 3D interfaces** (0 `ds3db`, `ds3dl` and
  `ksps` lines in all 13: 3D sound and EAX are off in the test folders, Inferred from the logs), so it moved to the pan word (12,054
  `dsb.set_pan` lines in the 13); its in-game run is asked again.
- The 3D buffer, the listener and the property set are therefore proved only by the difftest (Observed there, both hosts).

## The rest of the acceptance (Observed 2026-12-23, 00:11 to 00:33; game2, the same summary file)

- **Fault 2 (the pan word), 36b722c8:** caught by DsTrace at frame 1 (class `call`, the first `dsb.set_pan`) in all three scenarios;
  every other trace identical (game2's judge 3 of 3 OK: the fault is in the log's words only).
- **Paced** (`--pace`, h0:rust): the three fault scenarios on 982d019b, and `writer-sound-level-change`, DsTrace identical by
  `ds-trace-diff` in its default mode (the device's answers included); `writer-sound-dialogue-azha` differs at frame 746 at an
  answer (class `answer`: real time even paced). Every other trace identical in all.
- **`--rust-check` and `--retire host_ds`** (game2's builds of 982d019b) on `writer-sound-masad-ds` and `sndstream-music-loop`: set:check,
  rust:ret, set:ret identical (8 of 8); DsTrace rust:ret identical (game thread, other threads, data); check log 0 differences.

## Not done here

- Linked by me (Observed 2026-12-22): `--rust`, `--retire host_ds` (no `cpp_ds_shim_*` in the exe: llvm-nm, against 61 in `--rust`) and
  `--rust-check`, each `unresolved 0; multiply defined 0`.
- The recorder in Rust (ds_trace.md's step 3): not in this brief (the recorder stays C++ until the switch).
- The handle table and `ds_lock` stay C++: they are the writers' (the instrument's) state, shared with the recorder.
