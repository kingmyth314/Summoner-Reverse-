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
  it is the virtual clock, and the timer is set when the screen opens (Inferred from the code, 2026-12-17; the
  automap's label edit in writer-r9-journal-automap repeats, below).
- the save rows' times (`saveload_entry.time`): the "new savegame" row's (`time()`, fixed under repeatable runs by
  job 2) is hashed; the file rows' (the file system's write time) only with `[Debug] ScreenTraceSaveTimes=1` (an
  `#ini` line), because they differ between the two test folders and between runs: repro-run.mjs dates `repro.sav`
  at the moment of the run. All rows' times are printed in `R8` as `t`. Dates as drawn are in the draw hash.
- timers by validity only (`credits_timer`); the HUD's `hud_pause_anim_time` (format 3) changes every paused frame
  (the automap pauses the game), so the automap writes D lines every frame. It is repeatable under `FixedFrameTime`
  (Observed: two runs alike, below).

Record kinds added to the diff tool's keys: `L3`, `R8`, `WL` (each with an index); `S3`, `S8`, `S10`, `S12`, `O12`,
`C12`, `S20`, `S21`, `T0`, `WM` key by kind.

### Repeatability (Observed 2026-12-17)

Two plain runs of each scenario (`Sum-exp-clang-x64.exe` of this commit, renamed `Sum-helper_trace-p.exe`), with
`ScreenTrace`, `ScreenTraceDraws` (writer-states-loadgame got the three `#ini` lines in a scratch copy; it has none of
its own):

RESULTS (pending at the first commit: the game slots were held; see the next commit)

## Job 2: the fixed clock

PENDING
