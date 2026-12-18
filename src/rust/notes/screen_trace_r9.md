# Round 9 helper: screen trace format 4 and the fixed clock (helper_trace, 2026-12-17)

Two shared checks for the round-9 menu porters (save and load, options, the automaps, the side screens): the screen
trace's state parts for their screens (job 1), and a fixed `time()` for repeatable runs (job 2). Files:
`src/decomp/modern/screen_trace.cpp`, `tools/screen-trace-diff.mjs`; job 2 below.

## Job 1: screen trace format 4

Header `# screentrace 4`. `tools/screen-trace-diff.mjs` refuses to compare it with a format-3 trace (it compares the
header's number, as before). New parts, each hashed every frame its screen is open (`interface_cur_screen`) and
dumped as `D` lines whenever the hash changes (Observed in the code, 2026-12-17):

| Screen | D lines | Fields |
|---|---|---|
| 3, the level automap (`game/new_automap.cpp`) | `S3`, `L3 <label>`, `B3 <i>` | mouse mode, pressed button, scroll x/y and the saved scroll, layer and layer size, centred, on the player's layer, the two scales (bits), selected and hovered label, the label edit mode and the editing flag, the selected label's wrapped text and its box; every label (type, world x/z bits, layer, text, its screen position); the 9 button records |
| 8, save and load (`game/new_saveload.cpp`) | `S8`, `R8 <row>`, `B8 <i>` | save or load mode, flags, mouse mode, pressed button, scroll, selected and hovered row, the row count, editing, list pressed, the scroll bar and its thumb, whether a thumbnail exists, the input box text; each row (file name, level, script, level time bits, description); the 23 button records |
| 10, the journal (`game/new_journal.cpp`) | `S10`, `B10 <i>` | mouse mode, pressed button, the dragged scroll bar, the selected and hovered quest (as indexes into `quest_table`), the description's first line and line count and its thumb; per list the count, scroll position, scroll bar shown, thumb position and size; the 19 button records |
| 12, the options (`game/new_options.cpp`) | `S12`, `O12`, `B12 <i>` | flags, mouse mode, pressed button; every field of the edited copy `options_edit` (floats as bits); the 75 button records |
| 20, assess (`game/new_assess.cpp`) | `S20`, `B20 <i>` | paused, mouse mode, pressed button, scroll (the page), line count, the scroll bar and thumb, `assess_text` (the target's formatted text); the 7 button records |
| 21, the credits (`game/new_credits.cpp`) | `S21` | the scroll position `credits_scroll_y` (bits), the line count, the left-align flag, the fade timer's validity, the background bitmap's name |
| any: the tutorial hint (`game/new_tutorial.cpp`) | `T0` | while `tutorial_current` is set: the hint (index into `tutorial_entries`), the page, the paused flag, the box x/y/w |
| any, on the world map (`cur_level_index` 4: `unnamed_worldmap_automap_0x42f1e0.cpp`) | `WM`, `WL <location>` | the leader's screen position (bits), the markers shown flag (L key), the overlay bitmap's name; per location the flags, whether it has a navpoint, scale, angle, position and label box (bits), the name |

The fields are the brief's and the porters' requests (round folder, `lead\requests.md`, 22:14-22:20): side_screens
asked for `journal_desc_scrollbar_visible`, `journal_leave_flags`, `Ignore_tutorial` and the credits text (the first
`credits_line_count` strings of `credits_lines`, as one hash in `S21 text`); options for `Summoner_options` (the
applied copy, `C12`), `pxo_cfg.flags` and `gr_gamma` (in `S12`); automap for the drag start, the label cursor and
the console flags `Map_mask`, `Map_grid`, `Show_coordinates`; saveload for the cursor blink and the rows' times.

Clocks, by the brief's rule (never a value that counts from process start or real time):
- the blink phases `saveload_cursor_visible` and `automap_label_cursor_on` are hashed: they follow a `RealtimeTimer`,
  whose ticker `Timestamp_realtime_ticker` advances by the frame time (vsdk/timestamp.cpp), so under `FixedFrameTime`
  it is the virtual clock, and the timer is set when the screen opens (Inferred from the code, 2026-12-17). Observed
  the same day: writer-r9-journal-automap shows the label cursor on in 409 dumps, and its two runs are identical.
- the save rows' times (`saveload_entry.time`): the "new savegame" row's (`time()`, fixed under repeatable runs by
  job 2) is hashed; the file rows' (the file system's write time) only with `[Debug] ScreenTraceSaveTimes=1` (an
  `#ini` line), because they differ between the two test folders and between runs: repro-run.mjs dates `repro.sav`
  at the moment of the run. All rows' times are printed in `R8` as `t`. Dates as drawn are in the draw hash.
- timers by validity only (`credits_timer`); the HUD's `hud_pause_anim_time` (format 3) changes every paused frame
  (the automap pauses the game), so the automap writes D lines every frame. It is repeatable under `FixedFrameTime`
  (Observed 2026-12-17: the two runs below are identical).

Record kinds added to the diff tool's keys: `L3`, `R8`, `WL` (each with an index); `S3`, `S8`, `S10`, `S12`, `O12`,
`C12`, `S20`, `S21`, `T0`, `WM` key by kind.

### Repeatability (Observed 2026-12-17)

Two plain runs of each scenario in one test folder (rebuilt-test2, 23:02-23:09; the x64 player build of bc1f2d14,
renamed `Sum-helper_trace-p.exe`), with `ScreenTrace` and `ScreenTraceDraws` (writer-states-loadgame got the three
`#ini` lines in a scratch copy; it has none of its own). `tools/screen-trace-diff.mjs` and `tools/trace-diff.mjs`:

| Scenario | Screens reached (frames) | Screen trace (state and draws) | State trace |
|---|---|---|---|
| writer-r9-journal-automap | journal 867, automap 849 (labels added and removed), inventory 91, status 91 | identical, 2,401 frames | identical, 2,400 |
| writer-states-loadgame (scratch copy) | state 8 (the debug Load state, screen 0) 601 | identical, 901 frames | identical, 900 |
| writer-ui-options | options 1,030 (from play and the menu) | identical, 2,001 frames | identical, 2,000 |
| writer-r9-help-credits | credits 719 (S21 every frame: the scroll), help 500 | identical, 2,001 frames | identical, 2,000 |

The planted change: a copy of writer-ui-options with `poke 5c32ea 1` at frame 210 (`options_edit.unk_0a`, a field the
game never reads; the agent answered `poke 5C32EA: 00 -> 01`) against the plain run: 419 of 2,001 frames differ, all
in the state hash, none in the draw hash; first at frame 210, named `O12 u0a: 0 / 1` (Observed 2026-12-17). A trace
copy with its header changed to `# screentrace 3` is refused (exit 2, "different trace formats: 4 / 3").

The screen trace never reached screen 8 (save and load), 20 (assess) or the tutorial hint in these four scenarios:
screen 8 is shown under job 2 below; assess and the tutorial are Unknown (no run). Not compared across the two test
folders: the debug Load state lists the folder's own saves, so its draws would differ (Inferred).

## Job 2: the fixed clock

The save list's "new savegame" row is dated by `time()` (`saveload_scan_saves`, save mode), and the screen draws its
hour and date (`saveload_draw_info`: `localtime`). Under repeatable runs that text changed from minute to minute.

The hook (Observed in the code, 2026-12-17):
- `include/modern/repro_time.h`: `extern "C" time_t modern_repro_time(time_t *t)`, a plain function for the C++ and
  the Rust glue alike (a stand-in for out-of-game tests with `REPRO_TIME_STANDIN`).
- `modern/repro.cpp` defines it in every clang build: under `FIXED_BUILD`, when `exp_repro_clock_on()` (the
  virtual clock of `[Debug] FixedFrameTime`, experimental/repro.cpp) it returns 2026-01-01 12:00:00 UTC
  (`REPRO_TIME_FIXED_BASE`, 1767268800) plus `exp_repro_timer_get(1)`, the virtual clock's whole seconds (1 at each
  epoch, then the frame time per game frame); otherwise `time()` itself, the real clock. Each call is logged in
  summonerfix.log ("repro time: fixed N (FixedFrameTime)" or "repro time: real N"), once per opening of the save
  screen. The Rust builds' timer lanes call the same C++ `exp_repro_*` (modern/rust_mem_time.cpp), so the clock is
  one in every build (Inferred from the code).
- `game/new_saveload.cpp`, under `#ifdef MODERN_BUILD` after its includes and outside every function (the saveload
  porter's rename windows go around the functions): `#include "modern/repro_time.h"` and
  `#define time(p) modern_repro_time(p)`. The macro is function-like, so the row's `time` field and `e->time` are
  untouched. The VC6 build never sees it: the strict sweep of the unit gives 37 matched, 0 lost (Observed).
- The Rust saveload port calls `modern_repro_time` where the C++ calls `time()` (answered in the round's requests
  file, 22:30).

Outside repeatable runs everything reads the real clock: without `FixedFrameTime` the function is `time()`. That is
the case in the player build (the key is a `[Debug]` key of the test folders only) and in the 32-bit clang build
(no virtual clock is set). The item is listed in docs/future/rust-full-port.md, "Before the switch" (the lead's row,
2026-12-17): it goes with the harness at the project's end.

The save files' own dates are the file system's: the list shows every save in the folder's `savetest\` with its
write time, and repro-run.mjs dates `repro.sav` "now" when it copies it in (`utimesSync(dst, now, now)`). So:
- the state hash leaves the file rows' times out unless `#ini Debug ScreenTraceSaveTimes=1` (job 1);
- for the same drawn dates in both slots and every run, a scenario needs the same saves in `savetest\` of both
  folders with fixed dates. The simplest form: repro-run.mjs dates `repro.sav` with a fixed time instead of
  `now` (e.g. `new Date(Date.UTC(2026, 0, 1, 12))`, the hook's base), and a save-screen scenario shows only
  `repro.sav` (the folders hold different other saves: writer-files-saveload-screens-v2's notes) or the run copies
  its own set of saves in and sets their dates (`utimesSync`) before the load. repro-run.mjs is not in my files: the
  lead decides (proposed, not done).
- until then compare save-screen runs in one folder: the rows are hashed by file name, level and description, and
  those are a folder's own.
- a scenario that saves (writer-files-saveload-screens-v2 overwrites `repro.sav`) gives that file a real date at
  the moment of the save, so dating the saves before the load does not cover a Load screen after it; such a
  scenario's later draws differ until the file date is set after the save too (or the save's write is dated by the
  hook as well, which the file system does not allow without a `utime` call: not done).

### Runs (Observed 2026-12-17, rebuilt-test2)

- writer-files-saveload-screens-v2 twice with the job-2 exe (build of 3f7b748f; `Sum-helper_trace-c.exe`):
  summonerfix.log has `repro time: fixed 1767268803 (FixedFrameTime)` in both runs (the epoch's 1 s plus 2 s of
  virtual time at frame 120); the new row is `R8 0 ... t 1767268803` in both. The state trace is identical in all
  three epochs (929, 1,749 and 2,400 frames). The screen trace's state hash is the same in every common frame; the
  draw hash differs in 269 frames, all where the Load screen draws `repro.sav`'s file date, which the scenario's
  own save wrote at the real time (`11:09 pm` / `11:10 pm`, `R8 0 t` 1797566985 / 1797567005), and run 1's screen
  trace has 20 more frames after the scenario's end (ScreenTraceLast is not set by that scenario; the process was
  stopped later). The new row was never selected in this scenario (`sel -1` until a file row is clicked), so its
  drawn date was not seen.
- a plain agent session with the same exe and the test folder's own ini (no `FixedFrameTime`; `loadsave`, F3):
  summonerfix.log has `repro time: real 1797567028`, which is 2026-12-17 23:10:28 EST, the moment of the run: the
  real clock.
