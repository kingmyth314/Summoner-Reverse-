# game_sound: round 9 notes (2026-12-17)

Module `game_sound` of round 9 (`round9-plan.md`, lane 8): `game/gamesound.cpp` (one-shots, surface sounds, a table
sound's load, music, the party's voice feedback) and `vsdk/unnamed_sound_emitter_0x546150.cpp` (the sound emitters:
128 records on a list, the position update, voice stealing above 16, the repeat delay).

Files: `src/rust/pathfinding/src/game_sound.rs` (the Rust), `src/decomp/modern/rust_game_sound.cpp` (the glue: public
names, out-calls with the recorder, helpers, check, report), `src/decomp/include/engine/rust/game_sound_rust.h` (new:
declarations, layouts, the check build's renames), the two units (rename windows, the data table, one settle site),
`tools/rust-game_sound-difftest.mjs` with `src/rust/pathfinding/src/game_sound/difftest.cpp` and `difftest_root.rs`.

## Summary

- **29 functions ported**, all compared in `--rust-check` (C++ first, its sound calls recorded and replayed to the
  Rust: nothing plays twice). 2 left in C++ (the table parsers: destructor locals), 8 not ported (no game caller), 6
  compiler-generated (not ported).
- **Pre-port check:** all 39 written functions of the two units match the original byte for byte; no C++ fix.
  Step 4 struck (nothing non-matching to dual-call; `R9\dual\requests.md`).
- **One settled read** (`sound_emitter_play`'s `info`), under `#if defined(RUST_GAME_SOUND) || defined(SETTLE_UNINIT)`.
- **One trap found** (Observed): under `-ffp-eval-method=double` clang folds `1.0f / 255.0f` in double.
- **Difftest:** 0 differences in 200,000 cases (seeds 1 and 7, through the real check glue); a one-line mutant of
  each of the 29 functions caught (Observed, 2026-12-17).
- **Coverage:** 28 class (a) by round 6's reach (reach-r6.md, Observed on the C++ build; the acceptance runs on the
  Rust builds are pending, the game agent's: `R9\game\requests.md`), 1 class (b) (`sound_emitter_update_frequency`,
  unreachable in the game). The dead DirectSound3D branches of `sound_emitter_play` / `_update_position` are run on
  both sides by the difftest's `--force-3d` pass (0 differences; its negative control caught).
- **Not tested:** the `--rust` build's forwarders (compiled and linked only; the difftest runs the check build).
- **Build branches:** neither unit has a `FIXED_BUILD` or `EXPERIMENTAL_BUILD` site (Observed, grep, 2026-12-17); the
  only `MODERN_BUILD` block is the emitter unit's SoundTrace include, which keeps firing (the glue defines the
  `cpp_<name>` the trace's wrappers call).

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (step 0: base 25d67f0c, Sum.exe and hybrid-addrs.txt copied) | 22:11 |
| Pre-port check done (both units byte-match; scope confirmed) | 22:16 |
| Advisor; design; windows, header, Rust, glue written; first `cargo check` | 22:17-22:28 |
| First difftest run (60 differences: the constant trap and a stubbed `vector3::zero`) | 22:34 |
| Difftest 0 differences; mutants 26 of 29, then 29 of 29 (three mutants changed, below) | 22:37-22:50 |
| First commit a8fedca8; helper_trace's 3f7b748f merged; first link builds (a preprocessor slip in the check glue fixed) | 22:52-23:00 |
| helper_sound 1e1bf7f4 merged; all builds, difftest, sweep green | 23:00-23:42 |

## Pre-port check (rust-port.md "Before porting a module")

**Steps 1-3 (Observed, 2026-12-17):** `vc6-matches.txt` lists every written function of both units as `match`
(gamesound 0x468cd0-0x469720, 16; emitters 0x5461a0-0x546c50, 23). No `likely` / `unsure` function is left (the
comments' "Confidence: likely" on the compiler-generated initialisers 0x546150, 0x546180 and the record constructor
0x546c80 concern code that is not source). So the C++ is the original's behaviour; the port follows the C++ as the
64-bit build compiles it (read in its x64 object where a doubt arose: the constant below).

**Undefined behaviour, settled or kept:**
- **Settled:** `sound_emitter_play` ignores `snd_get_sound_info`'s result; for a handle out of range (`e->sound` of
  -1: `sound_emitter_update_position` checks the index but not `SOUND_EMITTER_USED`, so a deleted emitter whose
  update timer elapses gets there, and `snd_calc_volume_3d(-1, ...)` reads `sounds[-1]`, which can be above 0.1) the
  record stays unwritten and `info.volume` is read. Both sides now read zeros: the Rust's `info` is zeroed, the C++
  `memset`s it under `#if defined(RUST_GAME_SOUND) || defined(SETTLE_UNINIT)` (Inferred reachable; not seen in a run).
  The dead 3D path's `info` is read only when the call returned 0.
- **Kept as the C++ does (raw pointer arithmetic in the Rust, no Rust bounds check):**
  - `sound_emitters[quietest]` with `quietest` -1 (16 voices counted but none on the list with a volume below 1000),
    including `sound_emitter_stop(-1)`'s write before the array;
  - `level_texture_bms[texture - 1]` for an untextured face (texture 0), and the unchecked `face`;
  - `surface_sound_table[surface][kind]`, `music_tracks[index]`, the feedback tables' `[species][event]` and
    `feedback_sounds[first + rand() % count]`;
  - `sound_emitter_delete`, `_reset`, `_stop`, `_play`, `_update_*` with any index (only the five public
    position / pause functions check it);
  - `sound_create_emitter` with a NULL `snd_get_sound` (the C++ passes address 0 to `snd_file_exists`; so does the
    Rust);
  - integer wrap: `sound_emitters_num_playing` +/- 1, `abs(freq - frequency_set)` (`wrapping_abs`: abs(INT_MIN)).
  None is counted as an event (none can be told apart from a valid read without changing the behaviour).

**Step 4 (dual calls): struck.** No function is non-matching or open; written to `R9\dual\requests.md`.

**The scope ledger (confirmed by a name scan of src/decomp and src/rust, 2026-12-17):**

| Function | Reason | Confirmed |
|---|---|---|
| `sound_emitter_create_segment` | no caller in the source | only the unit and modern/sound_trace.cpp's wrapper name it |
| `sound_emitter_get_frequency` | no caller | the unit only |
| `sound_emitter_set_frequency` | no caller | the unit and the trace's wrapper |
| `sound_emitter_set_pos_vel` | no caller | the unit and the trace's wrapper |
| `sound_emitters_close` | no caller | the unit only |
| `sound_emitters_delete_all` | its only caller is `sound_emitters_close` | |
| `sound_emitter_get_sound` | the script editor only | `unnamed_script_editor_0x4de0b0.cpp` 1814, 2467, 4715 |
| `sound_emitter_get_repeat_delay` | the script editor only | the same unit, 2474, 4717 |
| `sound_emitter_update_frequency` | **ported**: its caller `sound_emitter_update_position` runs (the call's condition, a non-zero velocity, held in no scenario) | |

## Design

**Data:** the C++'s. The Rust reads the globals by name (`sound_emitters`, `sound_emitter_list_head`,
`sound_emitters_num_playing`, `sound_emitters_enabled` as a byte, the music globals, `surface_sound_table`,
`music_tracks`, `num_music_tracks`) and gamesound.cpp's file statics through `game_sound_gs_d` (a table of pointers
defined in the unit under `RUST_GAME_SOUND`, so no static becomes a global name). Mirrors with x64 offsets asserted in
both languages: `sound_emitter` (0x80 bytes: pointers are 8), `snd_sound` (0x40), `sound_ref` (0x10), `music_track`
(0x10), `lobj_face` (8). `lobjs[i].faces` and `level_texture_bms` come from two helpers (the `lobj` record is not
mirrored).

**The units' windows** (README, "Shared helpers"): each ported body is named `cpp_<name>`, except the five emitter
functions modern/sound_trace.cpp wraps (`sound_create_emitter`, `sound_emitter_delete`,
`sound_emitter_update_position`, `sound_emitter_pause`, `sound_emitter_unpause`). For those the trace's wrapper keeps
the public name and calls `cpp_<name>`; the glue defines `cpp_<name>` (so the trace logs the same lines whichever side
runs), and the unit's body is `gs_cpp_<name>` (the window `#undef`s the trace's rename and restores it after the
body, so the not-ported `create_segment`, `set_pos_vel` and `delete_all` still call through the glue). Calls between
the module's functions stay inside the Rust; the C++ bodies call the public names.

**Calls out of the module:**
- *out-calls* `game_sound_w_*` (26): every `snd_*` call of the two units, `sound_emitter_calc_volume / _pan /
  _doppler / _doppler_segment`, `ds_get_channel`, `ds3d_update_buffer`. They call the public names (SoundTrace's
  wrappers), so the sound log is the same. Under `RUST_GAME_SOUND_CHECK` the units' own calls are `#define`d to them
  (`game_sound_rust.h`, included after the units' headers).
- *helpers* `game_sound_c_*`: the `RealtimeTimer` / `GameTimer` members (the timers live in the emitter records),
  `frand`, `rand`, `species_is_hero`, `_stricmp`, `game_flags`, the two `sprintf` texts into `string_buffer`, the
  level geometry reads. Plain calls on both sides of a check.
- `vector3::zero` / `is_zero` / `operator!=` / `operator=` are written inline in the Rust (three float stores or
  compares; the C++'s out-of-line calls change nothing else).

**Float semantics:** `sound_ref_load`'s volume (the trap below); `sound_emitter_play`'s `e->volume / info.volume` in
f64, rounded to f32 as the argument; `sound_emitter_update_pan`'s `(float)fabs(e->pan - pan) > 0.1f` (the
difference in f64, then rounded); `feedback_play`'s `(ubyte)(int)(frand() * 100.0f)` (f64 product, `cvtt`, low byte);
the dead 3D path's `info.volume * volume` in f64. The compares (`<= 0.1f`, `< min_volume`, `!= scale`) are the same in
f32 and f64.

## Check mode (`--rust-check`): C++ first, the sound calls replayed

All 29 functions are compared, one form for all (the snd_* calls play, stop and set sounds, and `snd_is_playing`
answers from the device and real time, so neither side may make them twice):
1. the snapshot is saved: `string_buffer` (0x200) always; the emitter group (`sound_emitters`, the list head,
   `sound_emitters_num_playing`, `sound_emitters_enabled`: about 16.5 KB) for the 15 emitter functions; the music
   globals for the five `music_*` functions; `surface_sound_table` for its reset; the caller's `sound_ref` for
   `sound_ref_load`; the rand state for `feedback_play`;
2. the C++ runs with its out-calls made and recorded (kind, arguments: vectors by value, strings as length + FNV-1a,
   NULLs marked; the result; out-bytes: `snd_get_sound_info`'s record, `snd_get_format`'s ints; and a copy of
   `string_buffer` when the call changed it: `snd_get_handle`'s "Sound filename %s too long");
3. its end state is kept, the saved state written back; the Rust runs with each out-call replayed from the next
   record (a different kind or argument is noted; nothing is called);
4. the result, the snapshot and the two call counts are compared; the C++'s end state (and rand state) is written back.

Nested calls of the module's public names inside the C++ side run their C++ (the depth guard); other modules' checks
nested inside the C++ side's out-calls run once (they are recorded as one call). A call on another thread than the
game's (the first caller; `rust_game_sound_frame` confirms it) runs the C++ alone and is counted (`off-thread calls`
in the report); none is expected (the stream thread calls no function of this module: Inferred from the callers).
Out-calls on another thread during a check are made, not recorded. A call that arrives while another sound module's
record or replay is on for this thread (`ds_shim_mode() != 0`, helper_sound's `modern/ds_shims.h`; the sound lanes'
common rule, ds_layer's proposal of 2026-12-17) runs the C++ alone too and is counted (`inside another module's
record`): sound_lib's `snd_init` calls `sound_emitters_init` (Inferred: from inside its C++ side). The report adds
`replay mismatches` (out-calls of the Rust that did not match the C++'s).

**Speed (Inferred from reach-r6's counts):** `sound_emitter_update_position` is the hot one (about 10.7 million calls
over the 90 scenarios of round 6, about 120,000 in a long one); each compared call copies the 16.5 KB snapshot three
times: about 0.5 s of copying per long scenario. No sampling.

## The planted fault (acceptance)

`[Debug] RustGameSoundFault=1` (read at the first frame; a `#ini Debug RustGameSoundFault=1` line in the scenario), or a build with `--define GS_PLANT_FAULT`, both in `--rust` and `--rust-check`: the glue sets `rs_game_sound_fault` and logs `rust game_sound: PLANTED FAULT 1`, and the Rust's
`sound_emitter_update_volume` then hands `snd_set_volume` the volume times 255/256. Expected: SoundTrace differs at
the first emitter volume update (`.snd_set_volume` under `sound_emitter_update_position`, every level with ambients:
walk-masad), and `--rust-check` logs `sound_emitter_update_position differs` (the outermost compared call: an
out-call argument of its nested volume update).

## The function ledger

Classes (coverage.md): (a) reached by a scenario (reach-r6.md, Observed on the C++ build), the game agent runs it on
plain / settled vs `--rust`; (b) difftest only, with its mutant caught. Every function also has a difftest mutant.

| # | Function | Form | Class |
|---|---|---|---|
| 0 | `sound_ref_load` | ported, compared | (a) levels48 and 52 more |
| 1 | `game_play_sound` | ported, compared | (a) |
| 2 | `sound_play_2d` | ported, compared | (a) conversation-merden, inventory-shop ... |
| 3 | `sound_play_3d_at` | ported, compared | (a) |
| 4 | `surface_play_sound` | ported, compared | (a) |
| 5 | `lobj_face_get_surface` | ported, compared | (a) |
| 6 | `music_play` | ported, compared | (a) |
| 7 | `music_is_playing` | ported, compared | (a) |
| 8 | `music_get_current` | ported, compared | (a) |
| 9 | `music_stop` | ported, compared | (a) |
| 10 | `music_set_volume` | ported, compared | (a) load |
| 11 | `surface_sound_table_reset` | ported, compared | (a) load |
| 12 | `music_find_by_name` | ported, compared | (a) |
| 13 | `feedback_play` | ported, compared | (a) titus, machival, gsal ... |
| 14 | `sound_emitter_reset` | ported, compared | (a) |
| 15 | `sound_emitter_find_free` | ported, compared | (a) |
| 16 | `sound_emitter_find_quietest` | ported, compared | (a) writer-pyrul_machival-pyrul-range, pyrul_machival-pyrul-console |
| 17 | `sound_emitter_stop` | ported, compared | (a) |
| 18 | `sound_emitter_play` | ported, compared | (a) |
| 19 | `sound_emitter_stub_false` | ported, compared | (a) |
| 20 | `sound_emitter_update_volume` | ported, compared | (a) |
| 21 | `sound_emitter_update_pan` | ported, compared | (a) |
| 22 | `sound_emitter_update_frequency` | ported, compared | **(b)**: unreachable in the game (Observed in the callers, 2026-12-17: `level_ambient_sounds_frame` passes a zero velocity, the effects pass NULL; only the script editor passes a moving one) |
| 23 | `sound_emitters_init` | ported, compared | (a) load |
| 24 | `sound_create_emitter` | ported, compared | (a) |
| 25 | `sound_emitter_delete` | ported, compared | (a) |
| 26 | `sound_emitter_update_position` | ported, compared | (a); its dead DirectSound3D branch by the difftest's `--force-3d` pass only (both sides; a mutant in it caught) |
| 27 | `sound_emitter_pause` | ported, compared | (a) |
| 28 | `sound_emitter_unpause` | ported, compared | (a) |
| - | `surfaces_parse_table`, `music_feedback_parse_tables` | left in C++: File / TextFile locals with destructors (EH frames) | - |
| - | the 8 of the scope ledger | not ported (scope) | - |
| - | `sinit/init/register_dtor/dtor_stringpool_941740`, `init_sound_emitters`, `init_sound_emitter_list_head`, `sound_emitter::sound_emitter`, `vector3::operator!=` (0x546cc0) | compiler-generated / header inlines, not ported | - |

Counts: 29 ported (29 compared, 0 trace-only), 2 left in C++, 8 not ported (scope), 7 compiler-generated or header
COMDATs. Classes: 28 (a), 1 (b), 0 (c).

## Traps found

- **`1.0f / 255.0f` is folded in double** (Observed in the x64 object, 2026-12-17: `mulsd` with
  0x3f70101010101010): under `-ffp-eval-method=double` the constant expression of two float literals is evaluated
  in double too, so the 64-bit build's `sound_ref_load` volume is `(double)p * (1.0 / 255.0)` rounded to float, not
  `p * 0x3b808081` as the VC6 binary has. The first Rust (`w(p) * w(1.0f32 / 255.0f32)`) differed by one ulp in
  about a quarter of the cases. Every module with a float constant quotient (`a * (1.0f / N)`) should check this.
- **A difftest stub that returns** (`vector3::zero` was a `retq` stub): the C++ side kept the old position and the
  Rust zeroed it (693 differences in `sound_emitter_reset`). The difftest defines `vector3::zero` / `is_zero` now.
- **Equivalent and unreachable mutants:** `surface_play_sound`'s `!= -1` to `> 0` is equivalent (sound 0 plays
  nothing in `sound_play_3d_at` either); `update_pan`'s `> 0.1f` to `>= 0.1f` needs an exact tie; `stop`'s fade 0
  was never drawn. Changed to the table index swap, the negated pan, and fades of -100 / 0 / 100.

## Check results (Observed, 2026-12-17)

- `cargo test --release`: 206 passed (the module is left out of the test build: its externs are the game's).
- Difftest (`node tools/rust-game_sound-difftest.mjs`): 200,000 cases, 0 differences (seeds 1 and 7); the glue's own
  report: 0 differences in 200,000 compared calls, 378,625 Rust and C++ calls, 0 replay mismatches.
- `--force-3d` (both sides' `sound_emitter_stub_false` true: the Rust with `--cfg gs_force_3d`, the C++ from a copy):
  200,000 cases, 0 differences; `--force-3d --mutate-3d` (a change in the C++ 3D branch): 285 differences, caught.
- Mutants (`--mutate all`, 40,000 cases each): 29 of 29 caught (3 to 1,000+ differences in about 1,350 calls each;
  `sound_emitter_update_frequency` the weakest, 3).
- Link builds (through the lock, 2026-12-17, after merging helper_trace 3f7b748f and helper_sound 1e1bf7f4):
  `--rust`, `--rust-check`, settled (`--define SETTLE_UNINIT`), plain x64 and `--config fixed` (VC6): each
  `unresolved 0; multiply defined 0`; each x64 exe has its `.addr`.
- Strict sweep of the two units (`VC6_STRICT=1 vc6-sweep --only gamesound|unnamed_sound_emitter_0x546150`): 39 match,
  0 lost.
- Game runs: the game agent's (`R9\game\results\game_sound-*.txt`); not run by the porter.

## What the lead must run

- The acceptance runs (requests in `R9\game\requests.md`): settled vs `--rust` with the state trace, `SoundTrace`
  and `DsTrace` on `walk-masad` (emitters every frame), `writer-pyrul_machival-pyrul-range` (voice stealing, feedback)
  and `writer-late_bosses-titus-level` (music changes, surface sounds), one of them with `[Sound]` off; the same on
  `--rust-check` with no `differs` line; the planted fault (`#ini Debug RustGameSoundFault=1`) on walk-masad.
- At the merge: the full sweep (the units changed only under `RUST_GAME_SOUND` / `SETTLE_UNINIT`).

## Code lines

Rust 871 lines (game_sound.rs), glue 757, header 212, difftest 380 + 160 (Observed, `wc -l`, 2026-12-17).
