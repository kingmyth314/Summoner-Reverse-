# harness_r15: the rest of the harness and the instruments in Rust (round 15 stage 1, harness, 2026-12-23)

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**. Plan: [round15-plan.md](round15-plan.md),
stage 1. Why: an exe without C++ can only be tested through a Rust harness. Round 14's census ([host-census-r14.md](host-census-r14.md))
listed what the instruments kept in C++; this lane ports it, and takes the check-mode recorders out of the `--retire` exe.

## What moved

| C++ (kept whole, `cpp_*`) | Rust | Side picked by |
|---|---|---|
| `modern/sound_trace.cpp`: the hooks around the sound library (51 names; the census counted 43 live) | `traces_b/hooks.rs` | `RustTraces` |
| `modern/repro.cpp`: `rand`, `srand`, `repro_rand_get`, `repro_rand_set`, the log of callers | `repro_host/rand.rs` | `RustHarness` |
| `modern_repro_time`, `modern_repro_stamp` | `repro_host/clock.rs` | `RustHarness` |
| `modern_plant_crash_init`, its frame hook | `repro_host/crash.rs` | `RustHarness` (2: the C++, a crash happens once) |
| `modern_alloc_note` (`FillAlloc`, `AllocTrace`) | `repro_host/alloc.rs` | `RustTraces`, read from the ini by the first allocation |
| `modern/host_trace.cpp` (`modern_host_trace_init`, `_on`, the lines, the hash) | `repro_host/host_trace.rs` | `RustTraces` |
| `modern/ds_shims.cpp`: `ds_host_*`, `ds_trace_frame`, the handle table, `ds_lock` | `host_ds/state.rs` (table and writer: `ds_trace.rs`) | `RustTraces` |
| `modern/gl_shims.cpp`: the feed of the Rust GlTrace writer, `gl_trace_frame` | `host_gl.rs` | `RustTraces` |
| `src/link/clang_support.cpp`: `operator new[]` | `repro_host.rs`, only under `retired_harness` | none |

New define `RUST_REPRO_HOST` with the cargo feature `repro_host` (`rust-build.mjs` `INSTRUMENTS`; every `--rust`, `--rust-check` and
`--retire` build). `host_api.rs`: the host's ini, folder and log bound straight to `modern.h`'s names (under `retired_host_display` to
the Rust host's exports), so an instrument needs no C++ wrapper of its own.

`RustTraces` and `RustHarness` keep their meaning and defaults (0, and 1 under `--rust` / 2 under `--rust-check`). So since this lane
`rand` in a normal `--rust` build is the Rust's.

## How each pair is proved

- **The sound hooks under 2:** the Rust hook logs around a call of the **C++ hook**, which logs by itself around the body. Each side takes
  its own arguments, depth and result, so a dropped or swapped argument shows in the twin. (Until now one C++ hook fed both writers.)
- **rand under 2:** both generators run on every call, the C++'s answer is used, differences are counted; `repro_rand_get` compares the states.
  The two harnesses' traces use each their own log of callers (`StateTraceRand`).
- **Before the side is known** (static initialisers, WinMain's start, any thread) both generators run, so whichever is picked goes on from
  the same per-thread state.
- **The handle table under 1 and 2:** both tables are fed, and each id asked for is compared (`ds trace: handle ids differ`, logged once).
- **HostTrace, AllocTrace under 2:** both writers write inside one hold of one lock.

## Threads

- `rs_ds_lock` (an SRW lock, `host_ds/state.rs`) is **the** lock of the DirectSound shims in both languages: `ds_lock` in ds_shims.cpp is a
  macro for it. As before it is taken after the device call, never across one, and one hold covers both writers of an event.
- The per-thread `rand` state is one Win32 TLS slot holding the value itself (calls in the high half, `holdrand ^ 1` in the low, so a new
  thread's 0 means state 1). Stable Rust without std has no `thread_local`. `TlsGetValue` sets the last error; it is put back.
- HostTrace's own lock is taken before the C++ writer's critical section, always in that order.

## What stays C++, and why

- The check-mode recorders (`gls_*`, `gl_shim_pre_*` / `post_*`; ds_shims.cpp's `ds_ts`, `dsc`) and all replay: they serve `--rust-check`
  only. Under `--retire ds_trace` / `gl_trace` both files compile to nothing; `ds_shim_mode()` and `gl_shim_mode()` are then inline 0.
- `modern_host_trace(fmt, ...)`: stable Rust cannot define a C variadic function. It is a front for the C++ hosts' lines and leaves when
  `host_display`, `host_keys` and `host_vk_device` are retired too.
- Data, for stage 2's data lane: `script_vars` and its two pointers (`repro.cpp`, the level scripts' variables for the state trace),
  `rs_harness_fields` (`rust_harness.cpp`), `tb_layout` (`rust_traces_b.cpp`), `exp_repro_*` (`experimental/repro.cpp`).
- `rust_harness.cpp`'s and `rust_traces_b.cpp`'s shims: glue, stage 2.

## The `--retire` rows

`harness`, `traces_b`, `ds_trace`, `gl_trace` (own block at the end of `RETIRE`), each with a cargo feature `retired_<name>`. `ds_trace` needs
`host_ds` in the list and `gl_trace` needs `host_gl`: an `#error` says so. `clang_support.cpp` now gets `RUST_HARNESS_RETIRED`.
Eight sound hooks have no caller in either language, and their bodies leave with `sound_lib` and `game_sound` (retire_c), so the hooks are left
out under those defines and features, and always under `retired_traces_b`: `snd_set_volume_in_group`, `snd_set_group`,
`snd_get_num_playing_channels`, `snd_restore_reverb`, `snd_mute_reverb`, `sound_emitter_create_segment`, `sound_emitter_set_pos_vel`,
`sound_emitter_set_frequency`.

## What the rewiring may bind to (round15-rewire-design.md, rule 2)

The callbacks that waited for this lane. Each binds to the instrument's Rust entry, never to the bare export behind it (that would drop the
trace lines). The condition is the caller's `retired_<m>` **and** the feature named here.

| Callback's target (public name) | Bind to | With |
|---|---|---|
| `snd_*`, `sound_*emitter*`, `eax_*` that `sound_trace.h` wraps | the same public name (`_Z8snd_playiffii`, ...): since now a Rust definition, so binding to it is safe **in every build** | the caller's feature only |
| the bodies `cpp_snd_*`, `cpp_sound_*`, `cpp_eax_*`, called by `hooks.rs` | `rs_sound_lib_<name>`, `rs_game_sound_<name>` | `retired_traces_b` and `retired_sound_lib` / `retired_game_sound` |
| `rand`, `srand`, `repro_rand_get`, `modern_repro_time`, `modern_repro_stamp`, `modern_alloc_note` | the same C name (Rust) | the caller's feature only |
| `rs_main_loop_cb_modern_plant_crash_init` | `_Z23modern_plant_crash_initv` | the caller's feature only |
| `dh_host_trace`, `host_keys_c_trace`, `vkh_host_trace_line` | `rs_host_trace_line` (one C string) | the caller's feature only |
| `dh_host_trace_on`, `host_keys_c_trace_on`, `vkh_host_trace_on` | `_Z20modern_host_trace_onv` (returns a `bool`, the callbacks an `int`: declare the Rust side `bool`) | the caller's feature only |
| `dh_host_trace_init` | `_Z22modern_host_trace_initv` | the caller's feature only |
| `ds_host_*`, `ds_trace_frame`, `gl_trace_frame`, `gl_shim_*`, `ds_shim_*` | the same C name (Rust) | the caller's feature only |
| `harness_get_rand` | `repro_rand_get` through a small function (it splits the structure) | `retired_harness` |
| `modern_agent_init`, `modern_agent_frame`, `modern_repro_init`, `modern_repro_flush` | `rs_harness_agent_init`, `rs_harness_agent_frame`, `rs_harness_repro_init(0)`, `rs_harness_repro_flush` | `retired_harness` (else `RustHarness` picks the side in `rust_harness.cpp`) |
| `exp_repro_epoch` and the other six of `experimental/repro.cpp` | `rs_tb_rp_*` with `drive` 1 | `retired_traces_b` |
| `modern_ft_*`, `modern_file_trace_frame`, `modern_sound_trace_frame` | `rs_tb_ft_*`; for the sound frame `ds_trace_frame` then `rs_tb_snd_frame` | `retired_traces_b` (`modern_ft_file_close` also stamps the file's date: keep that) |

`rc_divert` (combat's hook, `modern/rust_combat.cpp`) is not an instrument: outside `--rust-check` it is `return true` (**Observed**, read), so
under `retired_combat` its callbacks may bind to the Rust behind it.

## Planted faults

`[Debug] RustHarnessFault=1..6` and `RustDsTraceFault=4` (docs/tools.md, "Round 15, the rest of the harness in Rust").

## Results

**Out of the game (Observed 2026-12-23, 18:14), `tools/rust-harness_r15-difftest.mjs`, 4 seeds of 4,000:** the C++ (side 0), the Rust (1), both (2)
and the `--retire` form (no C++ instrument linked) write the same files: `rand` on five threads before and after the side is known (44,299
to 44,485 calls compared, 0 differences; the last error untouched), 256 of 256 entries of the two logs of callers equal, the clock and a file's
date, AllocTrace (90 KB) and the filled blocks, HostTrace (50 KB, other threads' lines among them), the handle table (12,000 operations, up to its
512 slots and past them), the 51 sound hooks (740 KB of SoundTrace, the bodies' own record of what they received, nested and other-thread calls).
The three twins of side 2 are byte-identical. Six faults caught: `RustHarnessFault` 1 to 5 and `RustDsTraceFault=4`. Two mistakes of the
test itself, found on the way: a file of the driver's hid `hosttrace.txt` from the comparison (now an error), and the handle fault was read too late.

**Other difftests on this code (Observed 2026-12-23):** `rust-host_ds-difftest`, `rust-ds_trace-difftest`,
`rust-gl_trace-difftest` and `rust-host_gl-difftest` (6 seeds; the writers under `RustTraces` 0, 1, 2 and the retired form identical, pixels too; 3 faults) all passed.

**Links (Observed 2026-12-23):** `--retire` with 83 modules (round 14's 80, `traces_b` among them, and `harness`, `ds_trace`, `gl_trace`),
`--rust` and `--rust-check`: unresolved 0, multiply defined 0. In the retired exe no code is left of `agent`, `repro`, `host_trace`, `sound_trace`,
`ds_shims`, `gl_shims` and `rust_gl_trace`.

**In the game (Observed 2026-12-23):**

| Exe, settings | Scenario | Result |
|---|---|---|
| retired, `RustTraces=1` | `writer-sound-masad-ds` against golden | state, OpenGL, picture and file traces identical; SoundTrace's 212,402 calls identical by `sound-trace-diff` (raw bytes differ in the real-time channel numbers); DsTrace identical without results; HostTrace the same but for golden's line of a lost focus |
| `--rust`, both keys 0, then 1, then 2 | `writer-sound-masad-ds` | state, OpenGL, picture and file traces identical among the three and with the retired exe; AllocTrace identical and the 212,402 sound calls identical between 0 and 1; the seven twins of 2 (the state trace's too) byte-identical |
| `--rust-check`, both harnesses, `RustTraces=2` | `writer-sound-masad-ds`, `writer-files-save-reload`, the Save screen opened | the twins of SoundTrace, DsTrace, HostTrace, AllocTrace, GlTrace and FileTrace byte-identical; up to 214,525 `rand` calls compared in a run, 0 differences; the clock compared twice (Save screen with setup-future3), 0 differences |

The clock is read only when the Save screen has room for its "<New Savegame>" row: with 32 saves in `savetest\` it is never called, and
`clock compared 0` then means not tested, not equal.

The `--rust-check` exe's own FileTrace shows some tables read twice, and its GlTrace has 5 calls fewer in frame 1, than `--rust`. The GlTrace is
identical to that of the check exe linked on 2026-12-22, before this lane: a property of the check build, not of the writers.

**Faults planted in the game (same exe, each run's other twins identical):** 1 (`srand`, under `RustHarness=1`) changed the state trace from frame 1; 3, 5, 6 and `RustDsTraceFault=4` each made exactly its own twin differ (AllocTrace, SoundTrace, GlTrace, DsTrace); 4 logged
`clock differs` for both reads. Fault 2 (HostTrace's frame) did **not** show in the game: every
line of that run was written at start-up, before the first frame, and has no number to change. Only the difftest catches it.

**Open:** `PlantCrash` in the game (it can end in an error box) and the wider list of scenarios are asked of the game agent. A retired exe with
`RustTraces=2` writes no PixTrace file under its plain name, so `repro-run --pixtrace` exits 1: use `RustTraces=1` there. The cause was not looked for (**Unknown**).
