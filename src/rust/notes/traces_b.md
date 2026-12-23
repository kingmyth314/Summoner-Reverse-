# traces_b: five instruments in Rust (round 14, stage 1, 2026-12-22)

Round 14's plan ([round14-plan.md](round14-plan.md), "Stage 1"): the harness's instruments move to Rust before what they
measure. This lane: the sound trace, the file trace, the globals image, the start-up lists and the repeatable runs' clock
(`experimental/repro.cpp`), 1,608 C++ lines. Define `RUST_TRACES_B`, cargo feature `traces_b` (both set by `link-build --rust`,
`--rust-check`, `--retire` since helper_a's 01af225a). Host code: no Sum.exe original; the reference is the C++ writer, which
stays compiled whole (owner, 2026-12-17).

| C++ (kept) | Rust | Key | File (C++ / Rust under `RustTraces=2`) |
|---|---|---|---|
| `modern/sound_trace.cpp` | `traces_b/sound.rs` | `[Debug] SoundTrace` | `agent\soundtrace.txt` / `agent\soundtrace.rs.txt` |
| `modern/file_trace.cpp` | `traces_b/file.rs` | `[Debug] FileTrace` | `agent\filetrace.txt` / `.rs.txt` (repro-run: `agent\repro-filetrace.txt`) |
| `modern/globals_image.cpp` | `traces_b/globals.rs` | `[Debug] GlobalsImage` | `agent\globalsimage.bin` / `.rs.bin` |
| `modern/startup_lists.cpp` | `traces_b/startup.rs` | `[Debug] StartupLists` | `agent\startuplists.txt` / `.rs.txt` |
| `experimental/repro.cpp` | `traces_b/repro.rs` | `FixedSeed`, `FixedFrameTime`, `FixedFramePace`, `StateTrace` | none; under 2 `agent\reprocheck.rs.txt` (the check) |

Also: `traces_b/fmt.rs` (the number printing), `traces_b/layout.rs` (the layout table's rows), `traces_b/sys.rs` (the calls out);
the glue `src/decomp/modern/rust_traces_b.cpp`.

## How the events reach both writers

The hooks did not move: the C++ entry points the game calls (from both languages: the Rust file layer reaches
`modern_ft_file_*` through `modern/rust_vfile.cpp`) hand each event to the C++ writer and, under `[Debug] RustTraces` 1 or 2
(helper_a's switch, read once in `modern_host_init`), to the Rust one:
- **Sound trace:** each wrapper's `sl_call` also calls `rs_tb_snd_begin(name)`, then `rs_tb_snd_arg(kind, ...)` per argument,
  `rs_tb_snd_result(kind, ...)` and `rs_tb_snd_end()`. The raw values go over (the handle, the vector's pointer, the string, the
  block to hash), not text. The Rust side decides by itself whether it writes the call (its own `SoundTrace` key, its own game
  thread test with its own other-thread count, the epoch and `SoundTraceLast` limits), keeps its own depth and open-line state,
  reads `sounds[]` for the handle's file name and asks `ds_get_channel` for a play's channel.
- **File trace:** `modern_ft_file_open / _write / _close`, `modern_ft_table_open` and `modern_file_trace_frame` call
  `rs_tb_ft_*` first. The Rust keeps its own slots, buffers and last-hash table, and reads the tables (items, materials, spells,
  experience, characters with their move lists, music, strings, level scripts) and `savegame_state` itself.
- **Start-up lists:** `modern_startup_lists_winmain` calls `rs_tb_startup_lists()`.
- **Globals image:** see below.
- Under 1 the C++ writers open no file (their init returns after reading their key); under 2 both write.

The structures are read through `tb_layout[]`, a table the glue fills with the compiler's `offsetof` / `sizeof` and the data's
addresses (the round 6 harness's device): 153 rows in nine groups, each closed by a mark (`0x7b000000 + group`) that the Rust
checks at start, with the row count; a mismatch turns the Rust writers off with a log line. *(Before the switch: these rows
become Rust constants, checked against the table in the last C++ build.)* **Done in stage 2 (helper, 2026-12-22, Observed):**
`tools/traces-b-layout.mjs` reads the table from the glue's object and writes `traces_b/layout_values.rs`: 129 rows are constants
(offsets, sizes, counts, the marks), 24 are addresses and stay table reads until the data's C++ goes; `layout::at` returns the
constant, and `layout::check()` also compares every constant with the table at start (a difference turns the writers off, logged).

## The globals image under RustTraces=2

Both pictures must be of the same memory, and each writer's own state is in the image it takes (its `FILE *`, its state flag)
and in the heap (its 1 MB stdio buffer, its region list). So under 2 the order is: the C++ opens its file and sets its state,
the Rust opens its file and sets its state, the C++ takes its picture, the Rust takes its picture, and only then the two
"KB" log lines; at the second point both states are set first and both files closed after both pictures. The Rust's region
list grows by `realloc` from 1,024 entries of 24 bytes, as the C++'s, so the heap gives it the block the C++ just freed.
`gi_take` returns its KB count (it was logged inside) so that nothing in the image changes between the two pictures.

**Observed in the smoke of 68a98356 (2026-12-22 19:23, the game agent, two scenarios):** the pairs differed. At WinMain the Rust
picture had 4 more regions (modules loaded and a heap grown by other threads between the two pictures: three of the new regions are
module images) and its own `FAULT` static read for the first time inside its picture; at the init point the agent thread's
buffers, the keys thread's state and `rs_input_os_counters` had moved between the pictures. So under 2 the glue now stops the
process's other threads for both pictures (`tb_freeze` in `modern/rust_traces_b.cpp`: the process heap is locked first, so that
no stopped thread holds it, then every other thread is suspended; both pictures allocate only from that heap and call only
`GetModuleHandleA(NULL)`, `VirtualQuery` and the files' own writes), and the Rust reads its fault key when it opens its file.
Under 0 and 1 nothing is stopped (one picture, as before).

## The repeatable runs' clock

`experimental/repro.cpp` writes no trace, so its check is another kind. Under `RUST_TRACES_B` its seven public functions are
`cpp_exp_repro_*` (a rename at the top of the file) and the glue defines the public names:
- `RustTraces=1`: the Rust drives (the seed, the virtual clock, the frame counter, the epoch with its resets, the key flush, the
  hooks, the pacing, the two `repro:` log lines). The proof is a scenario run under 0 and under 1 giving the same state trace and
  the same other traces.
- `RustTraces=2`: the C++ drives; after each call the glue hands the Rust the same call and the C++'s result. For the tick and
  the epoch the Rust moves its state *before* the C++ call and compares after it: the C++ calls the agent's hook inside both, and
  the hook can start an epoch (`loadsave`) or read the clock, which the Rust must answer as the C++ does (the smoke of 68a98356
  found the Rust's frame one ahead after every in-hook epoch, 3,599 differences, and one clock read inside the epoch). The Rust runs its
  own state beside it without side effects and compares the results, `*ms` of `frame_done`, and the public values (frame,
  epochs, virtual, dt, the bases, the interface pulse, the animation clock). Counts and the first 20 differences go to
  `agent\reprocheck.rs.txt` ([Debug] `ReproCheckFile`), rewritten at every epoch and every 600 ticks; the last line is
  `T epochs E frame F differences N`. `time_ms` is compared only with the virtual clock on (the wall clock differs between the
  two calls).
The public data (`exp_repro_frame`, `_epochs`, `_virtual`, `_dt`, the three bases, the two hooks) stay defined in C++ and are
written by whichever side drives.

## The number printing (fmt.rs)

No C runtime formatting: `%d`, `%u`, `%lld`, `%x`, `%016llx`, `%.6f` and `%.9g` are Rust's. `%.9g` takes the nine digits and the
exponent from core's `{:.8e}` (exact, ties to even) and lays them out as C99's `%g`; infinities and NaNs as UCRT prints them
(`inf`, `nan`, `-nan(ind)`, `nan(snan)`). `%.6f` is core's `{:.6}`. FNV-1a and the two "word" sanitisers are in the same file.

`node tools/rust-traces_b-difftest.mjs` compares them with the C runtime's printf as the 64-bit game build calls it (llvm-mingw,
the same flags). **Observed 2026-12-22:** 43,134,013 `%.9g` and 42,534,013 `%.6f` values (every float of [2^20, 2^24), where the
9-digit ties are, and of the `%e`/`%f` switches near 1e-4 and 1e9, the denormals' low end, NaN and infinity patterns, random
floats and doubles), 300,016 of each integer format, 15,000 hashes and 60,000 words: 0 differences; 300,000 lines through
`fprintf` to a text-mode file against the Rust bytes through `fwrite`: byte-identical. One difference found on the way: core
already prints `-0.000000` for negative zero, and a special case of mine doubled the sign (removed).

## Planted faults

`[Debug] RustTracesBFault=1..3` (test only; logged when set) plants a fault in the Rust side only:

| Fault | Sound trace | File trace | Globals image | Start-up lists | Repro |
|---|---|---|---|---|---|
| 1 (a wrong seed) | FNV seed + 1 (`eax_set_listener_props` only) | FNV seed + 1: every F, O, T hash | the regions' kind written 0 | the callbacks' rva + 1 | FixedSeed + 1 |
| 2 (a skipped field) | the float arguments of `snd_play*` left out | a save's M lines and each item's `description` P line left out | the last region left out | the cmdline lines' `found` left out | the epoch's real-time ticker base not taken *(was: the millisecond carry not reset at the epoch, which the game agent found caught nothing on 2026-12-22: the carry was 0 at the scenario's epochs)* |
| 3 (off by one) | the frame + 1 on every line | the epoch + 1 on E lines | the image size + 1 | the element numbers + 1 | the frame counter 1 at the epoch |

## Results (Observed, the game agent, 2026-12-22; R14 game/results/traces_b-SUMMARY.txt)

- **Smoke of 68a98356** (two scenarios): sound, files, start-up lists identical; the globals image and the repro check not (above:
  fixed in 664d5bfd).
- **664d5bfd (main 6e4f41c9 merged), dual (`RustTraces=2`), the game agent's 30 baseline scenarios** (streamed music, 3D sound and
  EAX, emitters, cutscenes, level changes, saves and loads, the menus; OpenGL): sound, files, globals image and start-up lists
  byte-identical (`cmp`) with their C++ twins in all 30 (120 pairs), and `reprocheck.rs.txt` ends `differences 0` in all 30
  (frames up to 15,269, one or two epochs).
- **Planted faults** on writer-files-save-reload: 1: files, globals, start-up pairs differ, reprocheck 1 difference (the seed);
  the sound pair was equal (`eax_set_listener_props`, the sound trace's only hash, is not called in it nor in
  writer-sound-masad-eax-v2, where fault 1 also left the sound pair equal). 2: all four pairs differ; the repro check found nothing
  (its fault 2 was then the millisecond carry, 0 at those epochs: changed to the real-time base in the next commit, see the faults
  table). 3: all four pairs differ, reprocheck 3,555 differences.
- **RustTraces=1 against 0, the same exe** (writer-files-save-reload, sndstream-music-loop, writer-cutscene-play; under 1 the Rust also
  drives the repeatable runs' clock): the state traces identical (but for `# cost` lines), the file traces and start-up lists
  identical, the sound traces the same calls by `sound-trace-diff.mjs` (their bytes differ only in the real-time answers, as between
  any two runs), the globals images different only in the objects that differ between any two runs (the mouse at init, the input
  counters, `acm_dll`); the log names the four Rust writers.
- `--retire traces_b` (2ddd21b2): unresolved 0; .text kept: sound_trace.cpp 8,412 bytes (the wrappers, the hooks; none of the C++
  writer's lines), the other four 0, the glue 1,130.
- **5c78c321 (main 072edfe1 merged), the last check:** dual on writer-files-save-reload, sndstream-music-loop,
  writer-saveload-playmenu-v3: the four pairs identical, reprocheck 0; the new fault 2: all four pairs differ and the repro check
  reports 2 differences. The rehearsal exe (`--retire traces_b`) against the `--rust` exe under 0 on two scenarios: the state
  traces identical, the file traces identical, the sound traces the same calls (200,159 and 703,903), the globals images differ only
  in the expected objects, the start-up lists only in the callbacks' rvas (two exes).
- **The out-of-game difftest** (`tools/rust-traces_b-difftest.mjs`, 2,000,000 random cases plus the whole ranges): 0 differences;
  its 13 mutants are all caught.
