# Module `sndstream`: the sound streams in Rust (round 9, 2026-12-17)

The unit `vsdk/unnamed_sndstream_0x566560.cpp` (Sum.exe 0x566560-0x56742b, 26 functions): the streamed sounds (music,
cutscene soundtracks, console sounds) refilled every 250 ms by a multimedia timer (`snd_stream_*`, `snd_timer_proc`),
the MS-ADPCM converter through msacm32 (`acm_*`) and the RIFF wave reader through mmio (`wav_*`). Round 9's plan:
`round9-plan.md` (lane 7). Files:
- Rust: `src/rust/pathfinding/src/sndstream.rs` (the 26 functions, the mirrors of `snd_stream_slot`, `ds_buffer`,
  `ds_channel`, `MMIOINFO`, `MMCKINFO`, `WAVEFORMATEX`, `ACMSTREAMHEADER`, `ACMDRIVERDETAILSA` with size and offset
  asserts, two planted faults, two `cargo test`s);
- glue: `src/decomp/modern/rust_sndstream.cpp` (public names, world calls, the per-thread check mode, the report);
- header: `src/decomp/include/engine/rust/sndstream_rust.h` (cpp_* / rs_* / sndstream_w_* prototypes, the C++ layout
  asserts the Rust mirrors repeat);
- the unit: one rename window at the top (24 functions to `cpp_*`, the reference bodies call each other by those names)
  and two local windows around the two callbacks, plus the check build's `#define`s of the side calls (below);
- difftest: `tools/rust-sndstream-difftest.mjs`, `src/rust/pathfinding/src/sndstream/{difftest.cpp, difftest_world.h,
  difftest_root.rs}`;
- scenarios: `tools/repro/sndstream-console-end.txt`, `tools/repro/sndstream-music-loop.txt` (both run by the game agent,
  repeatable; neither reached what it aimed at, see "Coverage").

**Summary** (Observed unless tagged):
- All 26 functions ported; none left in C++, none out of scope (each has a caller in the single-player source).
- Every function is compared in `--rust-check`, in the round-7 form for stateful code: the C++ runs first with its
  device calls recorded by helper_sound's shims (`ds_shim_rec_begin` / `_end`, `src/rust/notes/ds_trace.md`) and its
  side calls by the glue; the state is put back; the Rust runs with every device call answered from the records
  (`ds_shim_replay_begin` / `_end`): no sound plays twice, no buffer, timer or ACM stream is made twice. Then results,
  state, the caller's buffers, the side calls and the device calls are compared and the C++'s state written back.
- `snd_timer_proc` is compared on the multimedia timer's own thread, under `snd_stream_lock` (the glue takes it first:
  the lock order the game already has). All check state is per thread.
- The differential test (two sides on the same world: real mmio and ACM, a fake ring buffer and timer, one injected
  failure per case): 5,000 cases, 0 differences, all 26 functions called on the Rust side; 27 of 27 mutants caught.
- The check mode run out of the game (`--check`: the real glue, helper_sound's real shims, real mmio / ACM / timers):
  400 cases, 7,054 compared calls, 0 differences, 72 of them `snd_timer_proc` on the multimedia timer's thread; the
  check-mode mutants are caught (below).
- No C++ error found; no settle site (no never-written read reaches a result).

## Times (from `date`, 2026-12-17, EST)

| Step | Time |
|---|---|
| start, step 0 (base 25d67f0c, Sum.exe and hybrid-addrs.txt copied in) | 22:12 |
| pre-port check done | 22:18 |
| first build of the Rust (`cargo build`) | 22:24 |
| glue and windows compile in both modes | 22:36 |
| `--rust` linked, unresolved 0 | 22:44 |
| helper_sound's shims (f38f86fe) merged | 22:53 |
| difftest 3,000 cases, 0 differences | 23:00 |
| `--rust-check` linked, unresolved 0 | 23:12 |
| difftest 5,000 cases; check-mode difftest 400 cases, 0 differences | 23:19 |
| all builds done (plant builds, plain x64, fixed VC6, the unit's strict sweep) | 23:27 |
| acceptance request written to `R9\game\requests.md` | 23:16 |
| advisor review; fixes (lock, scratch hashes, mutants), 70bd49b3 merged, all exes rebuilt | 23:35-23:45 |

## Pre-port check (rust-port.md, "Before porting a module")

- **Matching:** 24 of the 26 functions match byte for byte (`vc6-matches.txt`). The two that do not:
  `snd_stream_fill_silence` 0x566970 ("likely": the fill byte lives in the stream argument's slot) and `wav_open`
  0x5670a0 ("likely": the error exits). Both read against `node tools/asm.mjs fn` on 2026-12-17: the same semantics
  (fill_silence: 0x80, or 0 when the PCM format's `wBitsPerSample` (ds_buffer +0x218 -> +0xe) is 16; Lock at the write
  position; `memset` p1 always, p2 when not NULL; write position advanced by n1 + (p2 ? n2 : 0) modulo the ring size;
  Unlock; 0, or -1 after a failed Lock. wav_open: `*pcm` cleared first, `extra` kept in the dead `pcm` argument slot,
  both mallocs `extra + 0x12`, the fmt copy, the tag switch 1 / 2 / fail, the PCM fields in the binary's order, the
  block align `(bits * channels) / 8` with `cdq`, the shared failure exit freeing `*pcm`, then `*fmt` (whatever the
  caller left there, as the C++ does), closing the file and storing NULL). No C++ fix.
- **Floats:** none in the unit.
- **Undefined behaviour / never-written reads:** `wav_open`'s `ck` is a local with only `ckid` set before
  `mmioDescend(FINDCHUNK)` (the API reads only `ckid`); `acm_driver_enum_callback`'s `dd` is written by the driver or
  gets "????" names before `_stricmp` reads the short name; `fill_acm`'s `dst_used` / `src_used` are read only after a
  successful `acm_convert`. None reaches a result: no settle site. The Rust zero-initialises these locals.
- **Index checks:** none in the C++ (`snd_streams[stream]`, `ds_buffers[s->buffer]`, `ds_channels[s->channel]` with
  -1 possible after a stop). The Rust keeps the C++'s pointer arithmetic (no bounds check, no panic): the same read.
- **Step 4 (dual calls):** struck for both non-matching functions, written to `R9\dual\requests.md`:
  `snd_stream_fill_silence` locks and writes a DirectSound buffer (a device; `dualcall.c` copies no device state and
  ignores 0x2f54720+0x69450, `ds_buffers` .. `snd_streams`), and `wav_open` opens a file and mallocs and frees (heap
  and files are not covered; a freeing function must not be listed). fill_silence is also never reached in the game.
- **The scope ledger:** every function has a caller in the single-player source (grep, 2026-12-17): the ds layer
  (`ds_init`, `ds_close`, `ds_play_streamed`, `ds_stream_open`, `ds_stream_read_chunk`, `ds_load_buffer_acm`,
  `ds_wav_open`, `ds_channel_release`, `ds_unload_buffer`), the timer (`snd_timer_proc`), the driver enumeration, and
  the unit itself. Nothing is out of scope.

## Function ledger

All 26 ported, all compared in `--rust-check` (C++ first, the Rust replayed). Reach: reach-r6.md (Observed on the C++
build) and the game agent's `R9\reach-update.md` and scenario results (2026-12-17). Coverage classes (coverage.md): (a)
reached by a scenario, (b) difftest with a caught mutant, (c) unverified.

| Function | Port | Check form | Survey calls (reach-r6) | Class |
|---|---|---|---|---|
| snd_start_timer | ported | compared, C++ first | 648 | a, b |
| snd_timer_proc | ported | compared on the timer thread, under snd_stream_lock | 12,084 | a, b |
| snd_stream_kill_timer | ported | compared (lock) | 648 | a, b |
| snd_stream_get_writable | ported | compared (lock); in the game nested in snd_timer_proc | 12,084 | a, b |
| snd_stream_fill_acm | ported | compared (lock); nested in snd_timer_proc | 12,072 | a, b |
| snd_stream_fill_pcm | ported | compared (lock) | 0: no shipped PCM sound (every packed .wav is MS-ADPCM, sound.md) | b |
| snd_stream_fill_silence | ported | compared (lock) | 0: no stream reached its end in any scenario | b |
| snd_stream_stop | ported | compared (lock) | 648 | a, b |
| snd_stream_rewind | ported | compared (lock) | 0: no looping stream reached its end | b |
| snd_stream_service | ported | compared (lock); nested in snd_timer_proc | 12,084 | a, b |
| snd_stream_find_free | ported | compared (lock) | 648 | a, b |
| snd_stream_start | ported | compared (lock; all 16 slots snapshotted) | 648 | a, b |
| snd_stream_init | ported | compared (before the lock exists) | 108 (load) | a, b |
| snd_stream_close_all | ported | compared (it deletes the lock) | 108 (exit) | a, b |
| acm_driver_enum_callback | ported | nested in acm_init (each side's enumeration calls its own callback; the shims replay the callbacks) | 216 (load) | a, b |
| acm_stream_open | ported | compared | 16,131 | a, b |
| acm_stream_close | ported | compared | 15,483 | a, b |
| acm_convert | ported | compared | 28,194 | a, b |
| acm_stream_size | ported | compared | 12,720 | a, b |
| acm_stream_size_b | ported | compared | 15,483 | a, b |
| acm_init | ported | compared (LoadLibrary / FreeLibrary as side calls) | 108 (load) | a, b |
| acm_close | ported | compared | 108 (exit) | a, b |
| wav_open | ported | compared (the two format blocks: see below) | 15,943 | a, b |
| wav_descend_data | ported | compared | 16,591 | a, b |
| wav_read | ported | compared (the caller's buffer up to the clamped size) | 28,194 | a, b |
| wav_close | ported | compared | 15,943 | a, b |

Counts: **26 ported, 26 compared, 0 trace-only, 0 left in C++, 0 not ported. 23 class (a) (each also (b)); 3 class (b)
only** (fill_pcm, fill_silence, rewind, with the reasons above); none (c).

**The two scenarios of this lane** (the game agent ran each twice on plain and on the coverage build, 2026-12-17
22:56 / 22:58: repeatable, 2,400 and 15,000 frames, the ini and summoner.cfg unchanged): `sndstream-console-end`
reached snd_start_timer, snd_timer_proc, kill_timer, get_writable, fill_acm, stop, service, find_free, start and
acm_stream_size beyond load, but **not** fill_silence: the console one-shot (`play_sound
wolong_caverns_speartrap_up`) did not reach its end as a stream (why is Unknown: not run by me; the sound may not be
the one-shot stream it looks like in the source). `sndstream-music-loop` (250 s of Masad) did not reach
snd_stream_rewind: Masad's track is longer than 250 s, or does not end as expected (Unknown). Both stay as streaming
scenarios for the acceptance runs; fill_silence / rewind / fill_pcm stay class (b).

## The world calls

- **DirectSound** (GetCurrentPosition, Lock, Unlock, Stop on the channel's buffer): the Rust calls the glue's
  `sndstream_w_dsb_*`, which call the method through the interface pointer. In the 64-bit build every pointer in
  `ds_channels[].pdsb` is helper_sound's proxy, so the call reaches `ds_shim_dsb_*` (device log, record / replay), the
  same path as the C++ unit's `pdsb->Lock(...)`.
- **mmio, ACM, the multimedia timer**: the glue's `sndstream_w_<API>` call `ds_shim_<API>` (the unit reaches the same
  shims through helper_sound's rename block at its top).
- **The side calls** the shims do not see: `Enter/Leave/Initialize/DeleteCriticalSection(&snd_stream_lock)`,
  `LoadLibraryA` / `FreeLibrary` (acm_init's probe of msacm32.dll), `malloc` / `free` (wav_open's two format blocks).
  The Rust calls `sndstream_w_*`; the unit's check build routes its calls there too (`#define`s at the top of the
  unit, under `RUST_SNDSTREAM_CHECK`). The CRT pieces (`memcpy`, `memset`, `lstrcpy` of "????", `_stricmp` in the C
  locale) are written out in Rust.
- **The callbacks** passed to the OS are the public names (`snd_timer_proc`, `acm_driver_enum_callback`, the glue's),
  which the Rust reads from `sndstream_cb_timer_proc` / `sndstream_cb_enum`, as the C++ passes them.

## Check mode (RUST_SNDSTREAM_CHECK)

The order of one comparison (`sx_begin` .. `sx_finish` in the glue): the snapshot (`rg_snapshot`) of what the call can
write; the caller's buffers ("post ranges", heap copies sized at entry: `*written`, wav_read's destination up to
`min(bytes, ck->cksize)`, `*ck`, `*read`, wav_open's four out values, acm_stream_open's `*dst` and `*out`, acm_convert's
`*dst_used` / `*src_used`, `*data`, `*h`, `*s`); the C++ with `ds_shim_rec_begin` and the side recorder on; the C++'s end
state kept and the state before written back; the Rust with `ds_shim_replay_begin` and the side calls answered;
`ds_shim_replay_end` (missing, extra or differing device calls and bytes), the side lists, the results, the snapshot
and the post ranges compared; the C++'s state and bytes written back (the game always goes on with the C++'s).
- **The shared scratch buffers are not compared by hash** (corrected 23:35; the first version hashed both after each
  side): the game thread's stream opens write `ds_stream_src_buffer` while the timer thread refills another stream (a
  race the original has), so a hash could differ with no Rust error; a Rust that wrote wrong bytes there still shows
  in the replay (Convert's source hash, Unlock's bytes). And since the same fix, the game thread's `wav_read` and
  `acm_convert` comparisons take `snd_stream_lock` while it exists (between snd_stream_init's and snd_stream_close_all's
  comparisons): their buffer can be `ds_stream_src_buffer` (ds_stream_read_chunk), which a timer comparison writes and
  puts back.
- **Snapshots, narrow on purpose:** a stream function snapshots only its own `snd_streams[i]` and that buffer's
  `data_ck` (wav_read counts it down); `snd_stream_start`, `_init` and `_close_all` the 16 slots; the acm functions the
  four driver globals. The two shared scratch buffers (`ds_stream_src_buffer`, 88,300 bytes; `snd_acm_out_buf`,
  180,000) are neither snapshotted nor written back: both sides write the same bytes when they agree (the replayed
  convert writes the C++'s output), and every use refills them first.
- **Threads:** the check state (depth, mode, snapshot, side records, scratch blocks) is one heap context per thread
  (`thread_local` pointer), and the shims' recorder is per thread too. `snd_timer_proc` compares on the timer thread
  with `snd_stream_lock` held by the glue around the whole comparison (the C++ side's own Enter is recursive); every
  other function that reads or writes `snd_streams` takes the lock the same way (not init / close_all, which make and
  delete it). The order is always snd_stream_lock first, then nothing of this module: no module-wide lock, so the game
  thread's `snd_stream_stop` (called with the lock held, ds_channel_release) cannot deadlock against the timer. The
  counters are atomic. Functions without stream state (wav_*, acm_*) compare on whichever thread calls them, without
  the lock; the only state they share with the timer thread's comparisons is `acm_initialized`, whose snapshot restores
  the same value once the driver is up (Inferred: acm_init / acm_close run at load and exit, with no stream playing).
- **Nesting:** inside its own comparison a public name runs the C++ (the record side's nested calls; in practice only
  the driver enumeration's callback) or the Rust (a callback the replay calls on the Rust side). Inside another
  module's check on this thread (`ds_shim_mode() != 0`: ds_layer's functions call wav_open, acm_convert, snd_stream_stop
  ...) it runs the C++ alone, counted ("calls inside another module's check"). In that other module's **replay** the C++
  bodies' side calls that would undo what its record side did (free, Initialize/DeleteCriticalSection) are skipped and
  counted; malloc, the lock and the DLL probe are made (a replayed wav_open's two blocks leak: check builds only).
- **wav_open's blocks:** in replay the Rust's `malloc` gets a block of the glue's own (never the C++'s, which the C++
  may already have freed on a failure path); the blocks are compared by contents with the C++'s, the Rust's pointers
  are translated to the C++'s before the out values are compared, the Rust's frees are matched, not made, and the
  glue's blocks are freed after the comparison.
- **The report:** `rust sndstream: ...` lines every 5 s and at exit, the shared format (`(c)` tags, per-function Rust /
  C++ / differences, NOT CALLED per side), plus three counts: calls inside another module's check, compared calls off
  the first thread seen (the timer thread's), side calls skipped in another module's replay.

## Planted faults (acceptance)

- `--define SNDSTREAM_PLANT_FAULT`: the Rust's `snd_start_timer` asks for a timer resolution one millisecond coarser
  (250, 251). A game-thread call: DsTrace's `timeSetEvent` line differs at the same place in every run; SoundTrace and
  the state trace do not see it.
- `--define SNDSTREAM_PLANT_FAULT_ACM`: the first byte of every converted chunk the Rust copies into the ring is off by
  one (snd_stream_fill_acm, timer thread): DsTrace's data blocks (`blk` hashes, part 3 of ds-trace-diff) must differ.

## Traps

- The difftest first counted four "differences" that were its own: it logged the out fields of an injected failed
  `mmioDescend`, i.e. `wav_open`'s uninitialised `ck` (C++) against the Rust's zeroed one. The log now prints them only
  on success. Not a port difference: neither side reads them after the failure.
- The C++ itself crashes on `snd_stream_get_writable` / `fill_*` of a stopped stream (channel -1, buffer -1) and on a
  NULL channel buffer outside `snd_stream_stop`; the difftest avoids those cases (both sides would read the same
  memory before the array).

## Check results

(Observed, 2026-12-17, this worktree)
- `cargo test --release` (src/rust/pathfinding): 208 passed (the module's two: `_stricmp` and the ring arithmetic).
- Builds (through the build lock), each `unresolved 0; multiply defined 0`: experimental x64 `--rust`, `--rust-check`,
  `--rust --define SNDSTREAM_PLANT_FAULT` (build/link-exp-clang-x64-rust-plant), `--rust --define
  SNDSTREAM_PLANT_FAULT_ACM` (build/link-exp-clang-x64-rust-plantacm), plain experimental x64, `--config fixed` (VC6).
  No settle site, so no SETTLE_UNINIT build of mine.
- Strict sweep of the unit (`VC6_STRICT=1 node tools/vc6-sweep.mjs --only unnamed_sndstream --check ...`): 24 match,
  2 differ (the two above), **0 lost**.
- The difftest, two sides (`node tools/rust-sndstream-difftest.mjs --cases 5000`): 12 wave files (PCM 16 / 8 bit,
  MS-ADPCM mono and stereo made with ACM, one inside a bigger file, one cut inside a block, broken ones, a missing
  one), 5,000 cases (seed 1), **0 differences** in 19.6 s; every function called on the Rust side (snd_timer_proc
  29,195, service 29,907, fill_acm 19,270, fill_pcm 9,552, fill_silence 15,062, rewind 6,585, wav_read 35,460,
  acm_convert 13,490 ...).
- Mutants (`--mutate all`, one change per Rust function, 1,500 cases each): 24 of 26 caught on the first run (the
  acm_stream_size mutant by a crash of the mutant, the rest by differing cases, 2 to 1,061 per mutant); the other two,
  after the fixes below, caught when run alone: **26 of 26** (the full `--mutate all` was not rerun after the added
  cases; they only add cases). The two first not caught, and why: `find_free` returning -1 for slot 15 (no case had 15 busy slots: cases
  with 1, 15 and 16 busy slots added, now caught in 72 cases), and `fill_acm`'s seek back over an unconverted rest
  (`src_used < got`): the MS-ADPCM driver converted every read whole in every case, also with a data chunk cut inside a
  block, so that branch was not exercised (Unknown whether the game ever takes it).
- **Correction (23:42, after the advisor's review):** the fake converter now makes its injected event a short use
  (the last 7 source bytes left unused) instead of a failure, so the seek back runs; `fill_acm` has two mutants (the
  ENDED flag and the seek's sign), and the acm_init mutant changes acmDriverPriority's arguments instead of the version
  bound (which only one injected failure index could reach). The full `--mutate all` rerun on the final difftest:
  **27 of 27 caught** (the seek mutant in 12 cases, the enum callback's in 20, the rest 72 to 1,080; acm_stream_size's
  by a crash of the mutant). The plain run after the change: 5,000 cases, 0 differences; the check-mode run: 7,054
  compared calls, 0 differences, 72 on the timer thread.
- The check mode out of the game (`--check`, 400 cases, 36.8 s): the glue in RUST_SNDSTREAM_CHECK, the shims' record /
  replay, real mmio / ACM / timers, the fake ring behind a shim proxy: `rust sndstream: at exit: 0 differences in 7054
  compared calls; 21352 Rust calls, 7426 C++ calls; 0 calls inside another module's check (C++ only), 72 compared off
  the game thread, 0 side calls skipped`; every function compared at least once (snd_stream_init / close_all once).

## What the lead must run

- The acceptance runs (requested in `R9\game\requests.md`): walk-masad, sndstream-console-end, cutscene-console,
  writer-late_bosses-titus-level on settled vs `--rust` (state trace, SoundTrace, DsTrace identical), the same on
  `--rust-check` (no `rust sndstream: ... differs`), walk-masad with No Sound, the two planted faults.
- The full sweep and check.mjs at the merge.
- Check-mode mutants (`--check --mutate X`, 300 cases each, 2026-12-17 23:26-23:30): the glue's own `differs` count
  caught all seven tried: fill_acm (394 differences), wav_read (1,055), snd_timer_proc without its Leave (1,781),
  service (174), wav_open (226), acm_convert (88), stop (173). So the in-game check sees a wrong Rust on the game thread
  and on the timer thread, through the replay.

## Lines

`sndstream.rs` 1,047 (about 600 of port, the rest mirrors, comments, tests), glue 1,137, header 107, unit +63 (windows
and the check build's side-call defines), difftest 1,029 + 105 + 22, tool 164.

## Open risks (Inferred unless tagged)

- The game thread's wav_open / wav_descend_data / wav_close / acm_* comparisons (all but wav_read and acm_convert) run
  without the stream lock; the only state they share with a timer thread comparison is `acm_initialized` (the same
  value written back once the driver is up).
- The timer thread's comparison holds `snd_stream_lock` a little longer than the C++ alone (a 48-byte snapshot and the
  replay per tick), and the game thread's wav_read / acm_convert comparisons hold it too (a stream open's reads); the
  other side waits that long. Inside ds_layer's check (merged build) those two calls run the C++ alone, without it.
- The timer thread's compared refills and a game thread stream open can still meet in `ds_stream_src_buffer` outside
  my comparisons (ds_layer's C++, or my C++-only nested calls): the original's race, which a replay compare could see
  as a differing Convert source hash.
- In another module's replay my unit's C++ makes its mallocs again (two ~40-byte blocks per replayed wav_open leak in
  check builds only) and skips its frees and its lock init / delete (counted).
- fill_acm's seek back (`src_used < got`) runs only through the difftest's injected short use; Unknown whether the real
  MS-ADPCM driver ever leaves a rest in the game.
