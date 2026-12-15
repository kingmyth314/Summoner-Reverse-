# cutscene: round 4 notes (2026-12-15)

Module `cutscene`: the unit `src/decomp/game/unnamed_cutscene_0x434900.cpp` (Sum.exe 0x434900-0x437659), the
cutscene player: the cutscene.tbl parser and its `$VisSet` lines, the cutscene object's data path, camera files,
actors, effects and sounds, `cutscene_play` and `cutscene_cleanup` (what the game saves and puts back around a
cutscene), the shot clock, the per-frame events (shot effects, minitracks, fades, fog keys, visibility sets), the
escape cutscenes after a level load and the three console commands. 26 compiled functions (plus the compiler's
static initialisers); 19 ported, 7 left in C++.

Files: `src/rust/pathfinding/src/cutscene.rs` (the Rust, 1,120 non-comment lines with the mirrors and asserts),
`src/decomp/modern/rust_cutscene.cpp` (the glue: 80 shims, the public names, check mode, the report),
`src/decomp/include/engine/rust/cutscene_rust.h` (layout asserts, declarations, the window class), the rename
windows in the unit, the difftest (`tools/rust-cutscene-difftest.mjs`, `src/rust/pathfinding/src/cutscene/difftest.cpp`,
`difftest_root.rs`), one scenario (`tools/repro/cutscene-console.txt`, not run by the porter).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read, fast-forward to f1be97c, Sum.exe and hybrid-addrs.txt copied) | 06:34 |
| End of the pre-port check | 06:40 |
| First build of the Rust (rustc of the difftest root) | 06:47 |
| Difftest: 0 differences in 100,000 cases (first full run); mutants 17 of 19, two replaced (they crashed both sides), then 19 of 19 | 06:55-06:57 |
| `--rust` link (no wait for the lock) | 06:57-07:01 |
| `--rust-check` link | 07:01-07:05 |
| Strict sweep of the unit, plain x64, `--config fixed` | 07:05-07:10 |
| End | 07:11 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

**Open functions (Observed, 2026-12-15).** Of the unit's 26 functions in `vc6-matches.txt`, 25 match and one differs:
`cutscene_parse_table` 0x4355e0, also the only one tagged `likely`. No function is `unsure`.

**Read against the disassembly (Observed):** `node tools/vc6-compare.mjs` on the unit (VC6 SP5): the first difference
of 0x4355e0 is at +0x805, the `$Fog` count increment (`ent->num_fogs++`): the original loads the entry into eax and the
count into cx, ours into edx and ax. From there to the end the two listings (`node tools/asm.mjs fn 0x4355e0` and the
`/FAsc` listing) were read side by side: the same instructions with eax / ecx / edx rotated, the same offsets, the
same stores in the same order, the same calls (cutscene_parse_visset, the `$Fade` Accepts, ParseFloat, ParseInt, Alloc,
Expect "#End", Close, the TextFile destructor). A register rotation of the /Od code, not a behavioural difference.
The function has no float arithmetic (only ParseFloat results stored), so there is no x87 order to check. The
function's own comment ("the two short temporaries of the length expression") describes a difference before +0x805
that the byte comparison no longer shows: the comment is stale on that point (left as it is; Inferred that an
earlier round fixed it).

**The 64-bit float semantics, read in the clang x64 assembly of the unit (Observed, `-S -O2 -ffp-eval-method=double`):**
- `cutscene_sequence_update` (FIXED_BUILD G3 branch): cvtsi2ss of the zero-extended unsigned difference, `divss` by
  1000 (a float division, which equals the double one rounded), `subss` for the frame time, then `end - time_offset - t`
  as two `subsd` in double and the test `rem <= 0.0f` as a compare of the double with 7.006e-46 (half the smallest
  denormal: the double rounded to float, compared with 0). The Rust rounds the double to f32 and compares.
- `cutscene_events_frame`: the fade test `time_offset + now - start >= fade->time` is `addsd`, `subsd`, `ucomisd`, all in
  double with no rounding to float; `(int)(fade->length * 1000.0f)` is `mulsd`, `cvttsd2si`. The Rust does the same
  (`maths::fade_due`, `maths::fade_ms` with the shared `cvtt`).
- `get_fog_distances` (inlined into events_frame in the C++): the near value is stored, then `data` is read again
  before the far value (the store may alias). The Rust re-reads it too.

**Undefined behaviour of the original, settled (Inferred from the code; the Rust keeps the C++'s behaviour):**
- `get_fog_distances` with no fog key reached (no `$Fog` line, or the first key's shot after the current shot) reads
  `fogs[-1]`: in the 64-bit layout the 8 bytes at entry +0xe8 (the `num_fogs` short and six padding bytes), used as a
  pointer and dereferenced. For an entry without `$Fog` that is NULL, a crash in both (NOTES.md B5). The Rust makes the
  same load (a volatile read through the plain address) and counts the event (`fogs[-1]` in the report).
- `cutscene_play` writes `cutscene_saved_actors[n]` with no bound (175 slots): the Rust uses the same address
  arithmetic and counts n >= 175.
- The handle arrays of the object (`fx_handles[10]`, `effect_handles[2]`, `minitrack_sounds[4]`) are indexed by the
  entry's counts, which the parser does not bound: the same address arithmetic, counted when outside the array.
- `set_data_path`'s `sprintf("data\\cutscenes\\%s")` into char[256]: the parser caps a name at 255 characters
  (ParseString 0x100), so the path can reach 270 bytes, an overrun in the C++. The Rust formats into 512 bytes, so the
  whole path reaches `file_add_path` (counted at 256 or more). No retail name is near that (Inferred: the names are
  short words such as "Ghost-Escape").

**C++ fixes:** none needed (no D number taken).

**Step 4 (dual calls against the original): struck, with the reasons.** Every ported function byte-matches the
original in VC6 (`vc6-matches.txt`), so a VC6 dual call of them compares the original with itself; the 64-bit build
differs from VC6 only in its float evaluation (read above) and in the FIXED_BUILD G3 clock, which a dual call against
the original cannot test (the original has the signed load). The one non-matching function, `cutscene_parse_table`,
stays C++, runs once at GameInit and reads a TextFile and fills the alloc pool, state the checker cannot copy and run
twice. No request to the lead.

## The function ledger

Classes: (a) reached by a scenario in Rust (reach.md: called beyond load, or at load in every run); (b) covered by the
difftest with a mutant caught; (c) unverified. Every ported function also has a caught mutant. Trace: what of its
effects the frame-by-frame state trace (docs/future/repeatable-runs.md) sees (Inferred from the hashed fields).

| # | Function | Ported | Coverage | Visible in the trace |
|---|---|---|---|---|
| 0 | `cutscene::bind_actors` 0x434e20 | trace-only | (a) | the effects it creates (`o`, `x`); the handles in the object are not hashed |
| 1 | `cutscene::load_sounds` 0x435000 | trace-only | (a) | `cutscene_active_count` switches the world to `cutscene_frametime` (seen through every moving thing); the soundtrack handle is not hashed |
| 2 | `cutscene::unload` 0x4351e0 | trace-only | (a) | the effects it destroys (`o`); the object's fields, the sound stop and free are not hashed |
| 3 | `cutscene::set_data_path` 0x435320 | trace-only | (a) | not hashed (the file search path); a wrong path would fail the load, and `game_flags` 0x20 would show it |
| 4 | `cutscene::clear_data_path` 0x4353b0 | trace-only | (a) | not hashed (same) |
| 5 | `cutscene::load_data` 0x4353e0 | trace-only | (a) | through its callees and `game_flags` |
| 6 | `cutscene::get_fog_distances` 0x4354a0 | check mode | (a) | **not hashed** (render state): check mode and the difftest |
| 7 | `cutscene::apply_vis_overrides` 0x435520 | trace-only | (a) | **not hashed** (the level's forced visibility sets): the difftest |
| 8 | `cutscene_parse_visset` 0x435ff0 | trace-only | (a) at load | **not hashed** (the table; it only feeds 7): the difftest |
| 9 | `cutscene_play` 0x4361d0 | trace-only | (a) | `game_flags`, the characters' flags, object flags and AI modes, the camera, the effects; the saved fog, music, actors and fog multiplier are not hashed (the actors show again at the cleanup) |
| 10 | `cutscene_start_special_cases` 0x4365e0 | trace-only | (a) | the serpent's walk animation (through its moves); `Snow_enabled` is not hashed |
| 11 | `cutscene_cleanup` 0x436620 | trace-only | (a) | `game_flags`, characters, AI, camera, effects; fog, music, vsync, fades are not hashed |
| 12 | `cutscene_end_special_cases` 0x436a60 | check mode | (a) | **not hashed** (`Snow_enabled`): check mode and the difftest |
| 13 | `cutscene_sequence_update` 0x436a90 | trace-only | (a) | the camera's sequence and view (`c`), `cutscene_frametime` (the world), the cleanup at the end; the shot index is not hashed |
| 14 | `cutscene_events_frame` 0x436c00 | trace-only | (a) | the shot effects (`o`, `x`) and their render flag; the fades, fog and visibility are not hashed |
| 15 | `cutscene_shutdown_stub` 0x437120 | check mode | (a) at exit | nothing (empty) |
| 16 | `cutscene_play_escape` 0x437130 | trace-only | (b); (a) if `cutscene-console` or the writer's `writer-cutscene-load` runs | `game_flags`, the rider's and mount's flags; the boss stage fields are not hashed (they show in the boss AI later) |
| 17 | `cutscene_change_level_for` 0x437400 | trace-only | (b); (a) as 16 | the level change, `game_flags` |
| 18 | `cmd_stop_cutscene` 0x437650 | trace-only | (b); (a) if `cutscene-console` or `writer-cutscene-play` runs | as 11 |

Left in C++ (7), with the reason: `cutscene_entry::cutscene_entry` 0x4349b0 and `cutscene::cutscene` 0x4350b0
(constructors), `cutscene::~cutscene` 0x4351c0 (destructor), `cutscene::load_files` 0x434b40 (a `File` local with a
destructor: an EH frame), `cutscene_parse_table` 0x4355e0 (a `TextFile` local with a destructor), `cmd_play_cutscene`
0x4374d0 and `cmd_play_and_load_cutscene` 0x437590 (a `File` local each, constructed and never used). The Rust calls
`cutscene::load_files` through a shim; the C++ `cutscene_parse_table` calls the public `cutscene_parse_visset`, so the
parser's `$VisSet` part runs in Rust at every GameInit; the two console commands call the public `cutscene_play` /
`cutscene_change_level_for`, both Rust.

Counts: 19 ported (3 check mode, 16 trace-only), 7 left in C++. Coverage: 16 class (a) by reach.md (the three load or
exit ones included: `cutscene_parse_visset` at GameInit, `cutscene_shutdown_stub` at exit), 3 class (b) until a
scenario that calls them has run (`cutscene_play_escape`, `cutscene_change_level_for`, `cmd_stop_cutscene`), none (c).

**Why only three in check mode.** Every other ported function changes the world through code a snapshot cannot hold:
the effect system (creating, attaching, destroying, pausing), sounds and music, the file system's search paths, the
loading screen, the level's visibility overrides, the cutscene script, the camera's sequences, the AI (goals, idle),
the characters' speed, AI activity, armour texture and item effects, the summon stash, the input lock, a level change,
a game state change, and for the parser TextFile's read position and the alloc pool. Several of those are other
modules' Rust after the merge (the camera, the AI, the characters), which the depth guard of this module would not
stop. The three compared ones call nothing.

## Check mode and counters

- `--rust`: every public name forwards to `rs_cutscene_<name>`. The report (`rust cutscene:` lines, every 5 s and at
  exit) lists the 19 functions and four event counters: `fogs[-1]` reads, saved actors past 175, a data path of 256
  bytes or more, a handle index outside the object's arrays. Each event is the original's undefined behaviour; none
  is expected in retail data (Inferred).
- `--rust-check`: the 16 trace-only functions run the C++ alone (counted as C++ calls); the three compared ones run
  the Rust first, then the C++ on the restored snapshot (the two out floats; `Snow_enabled`; nothing), and keep the
  C++'s result. The outermost entry only (the depth guard). `get_fog_distances` is compared every cutscene frame
  (called from the C++ `cutscene_events_frame`).

## Traps

- The member `cutscene::get_fog_distances` is inlined into `cutscene_events_frame` in the plain build. Under
  `RUST_CUTSCENE` the C++ body of `cutscene_events_frame` calls the public member, defined in the glue, so in the check
  build it is compared there (one call per cutscene frame).
- `fogs[-1]` must not be a Rust place projection (`addr_of!((*f).near_dist)` on an invalid pointer is undefined
  behaviour in Rust); the Rust reads through the plain address, as the C++'s load.
- The difftest compiles the unit and the glue with `-Dprintf=difftest_printf` (mingw's UCRT stdio.h only declares
  printf, so the rename is clean) so the three printf lines of the cleanup and the event frame are compared too.

## Checks (Observed, 2026-12-15)

- `cargo test --release` (src/rust/pathfinding): 100 passed (3 new: the clock, the remaining-time rounding, the fade).
- Difftest `node tools/rust-cutscene-difftest.mjs`: 0 differences in 100,000 cases (about 5,200 per function).
  `--mutate all`: 19 of 19 caught (20,000 cases each). Two first mutants (`load_data`: `data = NULL`,
  `get_fog_distances`: `<=`) crashed both sides (a NULL entry in `cutscene_play`, `fogs[-1]`) and were replaced by ones
  that do not (`cutscene_loading_finish` → `cutscene_draw_loading`; far read from the near field): 1,056 and 1,091
  differences.
- Builds (all through the lock, none waited): `--config experimental --compiler clang --arch x64` with `--rust` and with
  `--rust-check`: unresolved 0, multiply defined 0, `.addr` written beside each exe; plain x64 and `--config fixed`
  (VC6): unresolved 0, multiply defined 0.
- `VC6_STRICT=1 node tools/vc6-sweep.mjs --only unnamed_cutscene_0x434900 --check src/decomp/vc6-matches.txt`: 25 matched,
  0 lost (the windows change nothing without `RUST_CUTSCENE`).

## What the lead must run

- The round-4 scenarios on plain against `--rust` and `--rust-check` (trace-diff), especially
  `tools/repro/cutscene-console.txt` (save `testsaves/04-undead-rider.sav`: stop_cutscene mid-intro, then
  play_and_load_cutscene Ghost-Escape) and the writer's `writer-cutscene-load.txt` / `writer-cutscene-play.txt`; any
  scenario with a cutscene reaches the other 16 functions (reach.md).
- In the `--rust-check` log: `rust cutscene:` 0 differences, and the event counters 0.
- The full sweep and check.mjs at the merge (the unit gained 19 rename windows under `RUST_CUTSCENE`).

## Open risks

- The shot clock: under `[Debug] FixedFrameTime` the clock is the virtual one, so a repeatable run tests the
  arithmetic for small differences only; the 2^31 ms wrap of G3 is covered by the difftest's random start times
  (Observed: start times near 0xffffff00 in the fake worlds) and the Rust's unit test, not by a scenario.
- The fade and fog values are not hashed; a difference there would show in neither trace (only in check mode for the
  fog, in the difftest for the fades).

## Scenario result (Observed, game agent, 2026-12-15 07:04)

`tools/repro/cutscene-console.txt` ran on plain: two runs identical in all 6,000 frames, the coverage build identical
to plain. It reaches 19 of the unit's 26 functions above the load baselines, among them `cmd_stop_cutscene`,
`cmd_play_and_load_cutscene`, `cutscene_change_level_for` and `cutscene_play_escape`; the game ends in state 1 (the
main menu) as expected. So all 19 ported functions are class (a) now (none (b) only, none (c)).
