# ds_layer: round 9 notes (2026-12-17)

Round 9 of the Rust port ([round9-plan.md](round9-plan.md), lane 6): the DirectSound layer under the sound library,
`vsdk/unnamed_ds_0x55bf90.cpp` (the 256 buffers loaded from wave files, the 32 channels, the streamed plays, the fades,
the EAX helper buffer) and `vsdk/unnamed_ds3d_0x55ddb0.cpp` (the 3D listener and buffer updates), as the 64-bit
experimental build compiles them.

Files: `src/rust/pathfinding/src/ds_layer.rs` (the Rust), `src/decomp/modern/rust_ds_layer.cpp` (the glue: the public
names, the world recorder, check mode, report), `src/decomp/include/engine/rust/ds_layer_rust.h` (the reference bodies,
the exports, the world calls, the rename window, the x64 layouts), a six-line block in each unit,
`tools/rust-ds_layer-difftest.mjs` with `src/rust/pathfinding/src/ds_layer/difftest.cpp` and `difftest_root.rs`.
The device is reached through helper_sound's shims (`modern/ds_shims.cpp`, `include/modern/ds_shims.h`;
[ds_trace.md](ds_trace.md)).

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start, step 0 (base 25d67f0c, Sum.exe and hybrid-addrs.txt copied) | 22:12 |
| Shim list sent to helper_sound | 22:16 |
| End of the pre-port check | 22:19 |
| The Rust written, first cargo build | 22:27 |
| Header, rename windows, glue, difftest written; first difftest run (against helper_sound's draft shims) | 22:39 |
| Difftest 0 differences (12 runs x 4,000 cases) | 22:50 |
| Commit 76205ec8; helper_sound f38f86fe merged; --rust linked | 22:58 / 23:10 |
| --rust-check and the planted-fault exe linked; acceptance request to the game agent | 23:20 / 23:35 |
| Strict sweep of both units, plain x64 and fixed (VC6) linked | 23:40 |
| Lead base 70bd49b3 merged, exes rebuilt; all 62 mutants caught | 23:54 / 23:58 |
| Main bdc2540a merged (job 2: the per-thread claim), the glue moved onto it, exes rebuilt | 00:05 / 00:20 |

## Pre-port check (rust-port.md, "Before porting a module")

**Step 1, the open functions (Observed: vc6-matches.txt and the confidence tags, 2026-12-17).** 66 written functions
(60 + 6); 64 byte-match. Open: `ds_load_buffer_acm` 0x55cbe0 (`differs`, "likely": the cleanup order) and
`ds_stream_open` 0x55d400 (`differs`, "likely": the three `or eax, -1` returns). No "unsure".

**Step 2, read against the disassembly (`tools/asm.mjs fn`; Observed).**
- `ds_load_buffer_acm`: the buffer flags are the `dec / neg / sbb / and 0xfffdfff8 / add 0x200d2` of `ds3d_enabled ==
  true ? 0x200d2 : 0xca`; malloc(data_ck.cksize), wav_read into it, acm_stream_open(format, &pcm, &stream, 16),
  acm_stream_size_b, CreateSoundBuffer, Lock(0, dst_size), acm_convert(stream, src, size, p1, dst_size, &dst_used,
  &src_used); a failed Lock or convert releases the buffer (and leaves `b->pdsb` dangling, as the C++), then -1;
  success unlocks, closes the stream and returns the `rc` local (0). The cleanup frees src and closes a stream left
  open. Same as the C++.
- `ds_stream_open`: flags 0xc8 (CTRLVOLUME | CTRLPAN | LOCSOFTWARE), bytes `nAvgBytesPerSec << 1`, the CreateSoundBuffer
  failure or NULL buffer -1, wav_descend_data, the ADPCM test `cmp word [format], 2`, acm_stream_open(format,
  pcm_format, &acm_stream, pcm_format->wBitsPerSample) then ds_stream_read_chunk(hmmio, &data_ck, acm_stream, pdsb,
  bytes), else ds_fill_buffer(hmmio, &data_ck, pdsb, bytes). Same as the C++; the difference is only the three returns.
- No float operation in either. No C++ fix.

**Step 3, undefined behaviour (Observed in the source; settled as the C++ does, no settle site).**
- `ds_set_frequency` does not check the channel: for a signature with no channel it reads `ds_channels[-1].pdsb` (in
  the x64 build, the 56 bytes before `ds_channels`). Its only caller, `snd_set_frequency`, checks only `snd_disabled`
  and clamps the frequency (Observed). The 10,695 calls of reach-r6 did not crash, so every one had a live signature
  (Inferred). The Rust reads the same address (a wrapping pointer offset) and counts the case (`E_SETFREQ_NO_CHANNEL`,
  the report's "set_frequency without a channel").
- `ds_get_format` (the buffer index), `ds_channel_is_playing` (internal callers only) and `ds3d_update_buffer` (a
  channel whose `pds3db` may be NULL when 3D is off; its caller `sound_emitter_update_position` checks the channel only)
  index and dereference unchecked: the Rust does the same, so the same crash where the C++ would crash.
- `ds_stream_read_chunk` returns -1 with the buffer still locked when the conversion fails: kept.
- The Release retry loops compare the ULONG as an HRESULT (`0x80000000` and up retry, ten tries): kept.
- Not undefined but noted: `ds_create_buffer` asks a buffer that CreateSoundBuffer did not make (NULL) for its 3D
  interface when 3D is on (`ds_get_3d_interface(NULL)`, a crash). Never reached in the game (no PCM sound file:
  `ds_create_buffer` 0 calls in reach-r6; Observed) and not checked in the game (Inferred, not a bug entry).
- No never-written read: no settle site.

**Step 4, dual calls: struck** (R9\dual\requests.md): both open functions create, lock and fill DirectSound buffers,
read files through mmio / ACM and malloc / free; dualcall.c copies no device, file or heap state.

**`FIXED_BUILD` sites (Observed: grep of both units, ds.h and experimental/): two**, both in the ds unit, both ported:
C1 `NoSoundGuard` (`ds_channel_release`: the stream only once `ds_initialized`) and C2 `PrimarySoundBuffer` (`ds_init`:
the retry without 3D on the same object). The brief's "4" counts their `#ifdef` and comment lines. No
`EXPERIMENTAL_BUILD` site, no runtime `[Fixes]` key in these units (both fixes are always on).

**Scope (Observed: callers by grep of src/decomp and the Rust, 2026-12-17).** Not ported, no caller in the source:
`ds_pause` 0x55d7b0, `ds_unpause` 0x55d850, `ds_disable_3d_eax` 0x55dc90, `ds_get_direct_sound` 0x55db60. Left in C++
(compiler-generated): the static initialiser 0x55bf90 / 0x55bfa0 and `ds_channel`'s implicit constructor 0x55dda0.
reach-r6's other never-reached reasons were read and hold: `ds_disable_eax` and `ds_get_eax_property_set` (callers
`eax_init`, `ds3d_init`: only with EAX), `ds_get_num_playing_channels` (caller `snd_get_num_playing_channels`, itself
never reached), `ds_estimate_duration` (`snd_get_duration`), `ds_get_primary_buffer` (`ds3d_init_listener`); all are
ported (they have callers).

## How it is built

- **The data stays the C++'s**: `ds_buffers`, `ds_channels`, the volume table and the device pointers are the units'
  globals; the Rust declares them `extern` with `#[repr(C)]` mirrors (`DsBuffer` 624 bytes, `DsChannel` 56,
  `WaveFormatEx` 18 packed, `DsBufferDesc` 40, `Mmckinfo` 20), asserted in both languages.
- **The device**: helper_sound's proxies. Every interface pointer in the data is a proxy, so the Rust passes it as `self`
  to the same `ds_shim_*` functions the C++'s method calls reach through the proxy vtables. DsTrace logs either side
  the same.
- **The world outside the module** (`ds_layer_w_*` in the glue): sndstream's `wav_*`, `acm_stream_*` / `acm_convert` /
  `acm_close`, `snd_stream_*`, the EAX unit's `eax_*`, `malloc` / `free`, `LoadLibrary` / `FreeLibrary`. In `--rust`
  they are plain calls. `ds_layer_lock` / `_unlock` (the stream lock), `ds_layer_rt_*` (the fade timer, a
  `RealtimeTimer`: a pure function of `Timestamp_realtime_ticker`, so the same on both sides) and the CRT's `log` and
  `_stricmp` are not world calls.
- **The units**: under `RUST_DS_LAYER` a six-line block after the last include defines `DS_LAYER_UNIT` and includes the
  header, which renames the 62 ported functions to `cpp_*` (so the units' own calls go straight to the C++ bodies) and,
  under `RUST_DS_LAYER_CHECK`, #defines the units' calls out of the module to the glue's recorders. The VC6 build sees
  nothing.

## Check mode (C++ first; the Rust replays)

A sound must never play twice and a buffer never be created twice, so every compared call runs the C++ first and the
Rust replays its calls (round 7's files / mem_time form):
1. `snd_stream_lock` is held for the whole comparison when `ds_initialized` (the stream timer thread reads
   `ds_channels` and `ds_buffers` under it in `snd_stream_service`; without the lock it could read the state the
   snapshot puts back for the Rust). Not across `ds_init` and `ds_close`: they create and delete the lock (no timer
   runs before `ds_init`; `ds_close` stops every stream first). In replay the Rust's own lock calls are skipped.
2. The snapshot: `ds_channels`, the scalars, the volume table; per function the one `ds_buffers` record it can write
   (`ds_load_buffer`: the record `ds_find_buffer` picks), the buffer's `*pcm_format`, the stream source buffer, the
   caller's out values (`*ck`, `*out`, `*freq`, the format ints); everything (160 KB of buffers, 88 KB source buffer)
   for `ds_init`, `ds_close`, `ds_init_buffers`, `ds_close_buffers`. `snd_streams` (sndstream's) is put back for the
   Rust and not compared.
3. The C++ runs with both recorders on: helper_sound's for the device (`ds_shim_rec_begin`), ours for the calls out of
   the module. Inside one of ours the shims are suspended (`ds_shim_suspend`), so what wav_read or snd_stream_stop do
   on the device is the callee's own (sndstream's check may run there).
4. The C++'s end state is kept, the snapshot written back, the Rust runs in replay: no device call and no call out of
   the module is made; each is matched to the next record (kind and arguments) and answered with the C++'s result
   and out values (wav_read's bytes into the Rust's buffer, acm_convert's into helper_sound's Lock scratch, the
   `snd_streams` slots after each stream call, our flags after `eax_init`, which calls back into the module).
   `malloc` in replay gives the Rust a block of its own (the C++'s is freed by then), mapped back to the C++'s pointer
   for the comparison and freed for real; a `free` of a C++ block is compared and skipped.
5. Compared: the result, the snapshot, the device calls (`ds_shim_replay_end`: missing, extra, differing arguments or
   bytes), our calls (none missing or extra, same arguments; input buffers by FNV-1a hash). Then the C++'s state is
   written back: the game always goes on with the C++.

Threads (since the merge of helper_sound's job 2, main bdc2540a, 2026-12-18 00:05): the depth guard is rust_glue.h's
`rg_nested` with the per-thread claim. A call from another thread (the harness's agent thread; none of these functions
runs on the stream timer thread: no caller there, Observed by grep) waits for the module's claim and then compares on
its own thread (the shims' recorder is per thread; the glue's statics belong to the claim's owner); without the claim
within RG_WAIT_MS it runs the C++ alone (`off-thread` in the events). A call while the shims record or replay for another
module (`foreign`, `ds_shim_mode() != 0`) runs the C++ alone too. (Before the merge the glue compared on the first
thread only and let other threads run the C++ unguarded: the round 8 race; replaced.)

Every one of the 62 functions is compared; none is trace-only.

## The function ledger

All 62 ported functions: ported + check mode. Coverage class: (a) = reached by a scenario (reach-r6.md, Observed on the
C++ build), (b) = the difftest with a mutant caught. Every function has a mutant (the difftest's table).

| Function | Address | Class |
|---|---|---|
| ds_is_3d_buffer, ds_duplicate_buffer, ds_init, ds_init_buffers, ds_init_channels, ds_channel_init, ds_init_volume_table, ds_close, ds_close_channels, ds_channel_release, ds_close_buffers, ds_sound_release, ds_load_buffer, ds_load_buffer_data, ds_load_buffer_acm, ds_wav_open, ds_find_free_buffer, ds_find_buffer, ds_unload_buffer, ds_volume_to_attenuation, ds_find_free_channel, ds_play, ds_play_streamed, ds_stream_open, ds_stream_read_chunk, ds_stop, ds_stop_fade, ds_do_frame, ds_channel_update_fade, ds_channel_is_playing, ds_pause_all, ds_channel_unpause, ds_unpause_all, ds_stop_all, ds_set_volume, ds_set_pan, ds_set_frequency, ds_is_playing, ds_get_format, ds_get_frequency, ds_get_channel, ds_is_ds3d_enabled, ds_is_eax_enabled, ds_set_group_volume, ds_set_eax_environment, ds3d_update_listener, ds3d_close | see the units | (a) and (b) |
| ds_create_buffer, ds_eax_init, ds_error_string, ds_estimate_duration, ds_fill_buffer, ds_get_3d_interface, ds_get_eax_property_set, ds_get_num_playing_channels, ds_get_primary_buffer, ds_play_3d, ds_disable_eax, ds3d_update_buffer, ds3d_init, ds3d_init_listener, ds3d_release_listener | | (b): never reached in the game (no PCM file, no EAX, 3D off: reach-r6's reasons, read) |
| ds_pause, ds_unpause, ds_disable_3d_eax, ds_get_direct_sound | 0x55d7b0, 0x55d850, 0x55dc90, 0x55db60 | not ported: no caller |
| the static initialiser, ds_channel__ctor | 0x55bf90, 0x55bfa0, 0x55dda0 | left in C++: compiler-generated |

## Traps

- `ds_find_free_buffer` XORs the signed char: `h.rotate_left(6) ^ (c as i8 as i32 as u32)` (the difftest's names have
  bytes of 0x80 and up; the mutant `as u8` is caught).
- `ds_play`'s `int looping` is tested as a byte twice (`(char)looping == 1` for the flag, `(char)looping` for the play
  flags; 0x100 is neither), `ds_pause_all`'s `int all` once.
- `ds_play_streamed` passes the float priority's bits to `ds_find_free_channel` (which does not read them).
- The volume table: `log(i * 0.01f) / log(2.0) * 1000.0`, the product in double, the CRT's `log` called from the Rust
  (no_std has no `ln`); all 101 entries are in the compared snapshot of `ds_init` and `ds_init_volume_table`.
- `ds_estimate_duration`: the unsigned cksize, the WORD and the DWORD go straight to double; the difftest's sizes pass
  2^24 (the mutant converting through f32 is caught).
- x64 sizes: `sizeof(DSBUFFERDESC)` is 40 (the 32-bit comment's 0x24 is the 32-bit size); `WAVEFORMATEX` is packed to 18.
- Pointer arithmetic outside the arrays (`ds_channels[-1]`) uses `wrapping_offset`.

## Found on the way (Inferred, not in game-bugs.md)

- The original `ds_create_buffer` crashes (`ds_get_3d_interface(NULL)`) if CreateSoundBuffer fails for a PCM sound
  with 3D on. Never reached in the game (all sound files are ADPCM; ds3d off). The difftest's fake device never fails
  that call for that reason.
- `ds_load_buffer_acm` dereferences the buffer after a CreateSoundBuffer that reports success with no buffer (only a
  broken driver would); `ds_create_buffer` and `ds_stream_open` test for it.
- `ds_unpause_all` can call through NULL: a channel that is paused and fading is handed out by `ds_find_free_channel`
  (its `ds_channel_release` returns at once for a fading channel), and when the new sound's DuplicateSoundBuffer then
  fails, `ds_duplicate_buffer` clears the buffer but not the flags; the next `ds_unpause_all` plays a NULL buffer.
  Observed in the difftest (the C++ side, under the fake device's failures, 2026-12-17); in the game it needs a failing
  DuplicateSoundBuffer (Inferred: rare). The same root as the known fade-inheritance bug (the unit's comment at
  `ds_channel_update_fade`). The driver does not unpause in that state.

## Check results (Observed, 2026-12-17/18)

- `cargo test --release`: 206 passed (the module is out of the test binary: `#![cfg(not(test))]`, all C globals).
- Link builds, each `unresolved 0; multiply defined 0`: x64 experimental `--rust`, `--rust-check`, `--rust --define
  DS_LAYER_PLANT_FAULT`, plain x64 experimental, `--config fixed` (VC6).
- Strict sweep `--only unnamed_ds`: 64 match, 2 differ (the two "likely"), **0 lost**.
- Difftest (`node tools/rust-ds_layer-difftest.mjs`): 24 runs x 4,000 cases, **0 differences** (about 3,400 compared
  outermost calls and 14,000 Rust calls per run; every one of the 62 functions compared; events all 0).
- Mutants: **62 of 62 caught** (`--mutate 0-31`, `31-62`, and the three whose row is their public caller:
  `ds_channel_update_fade|ds_do_frame`, `ds3d_close|ds_close`, `ds3d_init|ds_init`). Two first versions were
  equivalent (a NULL the device or the earlier state already wrote) and were replaced; four needed the driver's
  boundary cases (the 75 ms steps, a fade ending on 0.0, a failing primary buffer with EAX asked).
- The driver avoids three crashes of the original's C++ under the fake device ("Found on the way").
- Game runs: requested in R9\game\requests.md (writer-sound-masad-ds, -nosound, the music loops, level change,
  dialogue, options volume, a pause screen; settled vs `--rust` on state trace, SoundTrace, DsTrace; `--rust-check`;
  the planted fault on DsTrace). Results: (the game agent's, R9\game\results\ds_layer-*.txt).

## Code ported

1,153 C++ code lines (1,058 + 95, comments and blank lines left out) into 1,485 lines of Rust; the glue is 1,558 lines
(the world recorder about 450, the 62 check wrappers about 870).

## What the lead must run

- The difftest: `node tools/rust-ds_layer-difftest.mjs` (0 differences) and `--mutate all` (62 caught; about 15 min).
- The sound acceptance (with the other sound lanes): settled vs `--rust`: state trace, SoundTrace, DsTrace identical;
  `--rust-check` with no `rust ds_layer: ... differs` and the events line all 0; the planted fault
  (`--define DS_LAYER_PLANT_FAULT`): DsTrace differs, SoundTrace identical. No Sound runs compared too.
- No settle site: the settled build needs nothing of this module.

## Open

- Check mode holds `snd_stream_lock` for each compared call when sound is on, so the stream timer waits while a
  long call (a sound load: file read and ADPCM conversion) is compared: a music refill can come late in the check build
  only (Inferred; the check build is a test build).
- `ds_close` and `ds_init` are compared without the stream lock (they delete and create it). A stream timer refill
  that runs between the two sides of `ds_close` writes the stream's `ds_buffers[].data_ck` (wav_read): a lone
  `ds_close differs` on a `ds_buffers` offset of `data_ck` (+0x240 in a record) at exit is that flake; rerun before
  believing it (Inferred; not seen). The stream source buffer is out of their snapshot (none of the four whole-module
  functions writes it).
- Lock order with sndstream: a compared call holds `snd_stream_lock` and then calls sndstream's public functions,
  which take sndstream's claim; if the timer thread holds that claim before taking the lock, the call waits up to
  RG_WAIT_MS and runs sndstream's C++ alone (counted in sndstream's off-thread). Read both modules' events lines
  (ours: off-thread, foreign, overlap, stale, world extra / missing / differing; overlap means a difference may be false).
- The order of verification: the mutant runs (62 caught), the plain x64 / fixed builds and the sweep predate the merge
  of bdc2540a; after it, the base difftest (24 x 4,000, 0 differences), the three exes and a mutant rerun of the five
  thinnest catches were redone.
- The Rust's world calls are compared in order within each of the two record streams (the shims' and ours), not
  across them (Inferred: a Rust that swapped a device call with a call out of the module would not be seen).
