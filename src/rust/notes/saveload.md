# saveload: round 9 notes (2026-12-17)

Module `saveload` of round 9 (`round9-plan.md`, lane 1): the save and load screen (screen 8: `game/new_saveload.cpp`,
Sum.exe 0x425410-0x42723b) in Rust.

Files: `src/rust/pathfinding/src/saveload.rs` (the Rust), `src/decomp/modern/rust_saveload.cpp` (the glue),
`src/decomp/include/engine/rust/saveload_rust.h` (layout asserts, declarations), the rename windows, extern
declarations, layout asserts and the settle site in `game/new_saveload.cpp` (all under `RUST_SAVELOAD`, the settle site
also under `SETTLE_UNINIT`), `tools/rust-saveload-difftest.mjs` with `src/rust/pathfinding/src/saveload/difftest.cpp`
and `difftest_root.rs`, the scenario `tools/repro/saveload-delete-yes.txt`.

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (base 25d67f0c, briefs read) | 22:11 |
| End of the pre-port check (every function byte-matches; the settle site found) | 22:20 |
| Rust, glue, header written; first cargo build of the Rust | 22:25 / 22:26 |
| First difftest run: 0 differences in 36,000 cases | 22:33 |
| First `--mutate all`: 34 of 36 caught; the two misses were the test's world (below), both caught after the fix | 22:37 / 22:47 |
| Port committed (a56ba511); helper_trace's fixed clock merged (3f7b748f), the glue's clock shim moved to it | 22:44 / 22:45 |
| Link builds and the sweep started (one script, each step through the build lock; restarted 22:50 to put the settled exe in its own folder) | 22:45 |
| Strict sweep of the unit: 37 match, 0 lost | 22:52 |
| `--rust` / `--rust-check` / settled / plain x64 / VC6 fixed linked, each `unresolved 0; multiply defined 0` | 22:59 / 23:06 / 23:15 / 23:35 / 23:37 |
| Second `--mutate all` (after the clock change): 36 of 36 caught | 23:26 |
| Merged 70bd49b3 (repro-run's fixed repro.sav date, the DS shims); the exes above predate it (no saveload file changed) | 23:38 |

Code lines of the unit (non-blank, not a `//` comment or preprocessor line, data tables included): 883. Rust: 1,236.

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-17).** The unit has 37 addressed functions, the folded
`saveload_mouse_in_panel` (`ui_return_true`, 0x4063a0) and six compiler-generated initialisers (the month table and the
two timers, 0x425410-0x4254d0). In `src/decomp/vc6-matches.txt` **all 37 match** (lines 1846-1882); none is `likely`
or `unsure` except the month table's initialiser 0x425420 (`likely`, a static initialiser, not a function the port
takes).

**Step 2, reading against the disassembly.** Nothing to read instruction by instruction: every function byte-matches,
so its constants, branches, call targets and x87 order are the original's by construction. What the byte match does
not settle is the 64-bit build's form, and that is what the difftest checks against clang's own compile of the C++
(`-ffp-eval-method=double`): the scaled sizes (`+ 0.5f`; the scrollbar tile without it), the thumb position and height
(`(float)` cast of the scroll position, then the division in double), the drag position (`(float)y`), the level time's
hours and minutes (`level_time / 3600.0f` in double, not a multiplication by the reciprocal as VC6's x87 code; the
`hours * 3600` int product converted to double directly). Two 64-bit facts read in the headers: `time_t` is 8 bytes, so
`saveload_entry` is 0x138 bytes with the time at +0x30 (0x130 in Sum.exe), and `file_find_node` is 0x48 (time at
+0x40). Both are asserted in the unit, the header and the Rust.

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do:**
- **Settle site (new, counted: 1 site, two locals):** `saveload_scan_saves` tests `savegame::read_info`'s result as a
  bool, and `read_info` passes on `read_header`'s -1 ("no tag, wrong version or unknown level / script",
  `game/level_scripts.cpp` 0x4d29f0). On the tag and the version test `read_header` returns -1 before it writes
  `level_name` and `script_name`, so the original then calls `level_script_find` on the stack's old bytes (a `.sav`
  of another version or a file that is not a save). Zeroed in the C++ under
  `#if defined(RUST_SAVELOAD) || defined(SETTLE_UNINIT)` and in the Rust (its locals start zeroed): the empty name finds
  no level (Inferred: every `level_script_table` name is non-empty), so the file is skipped. In the original the old
  bytes almost surely find none either (Inferred); whether any such file is ever in a player's folder is Unknown.
- `saveload_draw_info` reads `localtime`'s result without a NULL test (the 64-bit CRT gives NULL for a time before
  1970 or after 3000): the C++ would crash. The Rust draws nothing more and counts the event
  (`RS_SAVELOAD_EV_LOCALTIME_NULL`, "localtime NULL"). Never expected: the times are file times and `time()`.
- `saveload_draw_info`'s blink cut writes `line[lengths[i] - 1]`; for an empty last line that is the byte before the
  line buffer in the C++. With the "|" appended while editing, the last line has at least one character (Inferred); the
  Rust skips the write and counts it (`RS_SAVELOAD_EV_EMPTY_LINE`).
- `saveload_draw_scrollbar` divides by `saveload_thumb_bm_h` (a loaded bitmap's height times the scale): the Rust
  draws no tiles for 0 and counts it (`RS_SAVELOAD_EV_SCROLL_DIV0`), as status's module.
- Unbounded indexes kept as raw pointer arithmetic: every layout table `[resolution_index]`, the name tables
  `[ui_hires]`, `saveload_entries[scroll + row]`, `saveload_buttons[pressed + 1]` (`saveload_update_buttons`: the
  pressed index comes from a button with flag 2 or 4, so at most 22 in the game), the month table `[tm_mon]`,
  `level_script_table[level]`, `conversation_save_table[(level * 7 + script) * 4]`. `strcpy` of a 40-byte file name
  into the 32-byte `filename` overruns into `level` as in the C++ (both write `level` after it).
- The twelve `.rdata` tables are namespace-scope `const` (internal linkage): `extern` declarations before them under
  `RUST_SAVELOAD`. `saveload_month_names` (references) is read by the Rust as twelve slot pointers (static_assert).

**Step 4 (dual calls against the original): struck.** Every one of the 37 addressed functions byte-matches the
original, so a dual call could only show what the byte match proves; no request in `R9\dual\requests.md`.

**The scope ledger:** every function of the unit has a caller in the running source (the interface manager's screen 8
cases, `open_saveload_screen`, the HUD's quicksave and `cmd_savegame` for the capture, the message box callbacks); none
is multiplayer-only or script-editor-only (read in the source, 2026-12-17). Nothing is left out for scope.

**Build branches (the 64-bit player build's):**
- `FIXED_BUILD: K5 SaveListThumbnail` (`saveload_load_thumbnail`, and its part in `saveload_draw_thumbnail`): only
  entry 0 keeps the captured picture. Compile-time only (no `[Fixes]` key is read): the Rust has the fixed form.
- `FIXED_BUILD: G4 SaveOverwriteQuestion` (`saveload_try_save`): the overwrite test reads the entry the save goes to.
  Compile-time only: ported in the fixed form.
- `FIXED_BUILD` widescreen (`saveload_capture_thumbnail`, the block around it): the clip set and read unshifted
  (`gr::set_clip`, the plain `gr_get_clip`) and `exp_ws_clip_shifted` saved and restored. The glue's two clip shims
  undo `ui_shift.h`'s names the same way; every draw shim goes through the widescreen wrappers (`ui_gr_string`,
  `ui_gr_bitmap_stretched`), as the unit's own calls.
- `FIXED_BUILD` `exp_repro_epoch()` in `saveload_load_selected` (the repeatable runs' epoch at a load): a shim.
- `EXPERIMENTAL_BUILD` `[Experimental] Autosave` in `saveload_scan_saves` (the Save screen leaves the autosave files
  out, `exp_autosave_enabled()` through a shim) and `saveload_draw_list` (the autosave rows read "(Auto) <level>").
- `MODERN_BUILD` (helper_trace, 3f7b748f): the unit's `time()` is `modern_repro_time` (the fixed clock of the repeatable
  runs, the real clock otherwise); the glue's clock shim calls the same function.

## The port

36 of the 38 functions in Rust; `saveload_save_to_slot` and `saveload_delete_save` stay C++ (a `File` local with a
destructor, the brief's rule), called by the Rust through the shims `saveload_cb_save_to_slot` and the message box
callback pointer `saveload_cb_ptr_delete_save`. The unit's data stays C++'s; no widget object.

Check mode (`--rust-check`): Rust first on a snapshot of the unit's `.bss` (every variable but the two thumbnail pixel
buffers, 0x1da3c and 0xed1e bytes, which only the trace-only capture writes), the snapshot written back, the C++,
results and bytes compared; the game keeps the C++'s; outermost call only (the depth guard). The snapshot is raised to
128 KiB (`RG_SNAP_BYTES`, defined before `rust_glue.h`) for the calls that read a save. No function of the unit draws a
random number.

**The calls that read a save** (`saveload_refresh`, `saveload_scan_saves`, `saveload_load_thumbnail`,
`saveload_hover_thumbnail`, and `saveload_frame` in mouse mode 2) are compared with the file reads done twice, Rust
then C++. Which form, and why: the reads (`file_find_files`, `savegame::read_info`, `savegame::read_thumbnail_file`)
change only heap nodes freed in the call, `savegame_state`'s buffer (the header and thumbnail part they read, 0xef16
bytes) and `savegame_file_version`; the snapshot adds both, so the second side starts from the first's state. A read
is not a sound or a buffer: it can run twice. Two consequences: FileTrace of a `--rust-check` exe shows those reads
twice (compare FileTrace on `--rust` against settled, not on the check exe), and outside repeatable runs the new row's
`time()` is read once per side: a second boundary between the two would log a difference (with the fixed clock both
read the same value).

### Function ledger

Coverage: (a) = reached by a scenario: the writer's `writer-saveload-playmenu` and `writer-saveload-mainmenu` (the game
agent's coverage runs, `R9\scen-queue\writer-saveload-*.result`, 2026-12-17 22:31-22:32, list every function below as
newly reached except `saveload_load_bitmaps` and `saveload_capture_thumbnail`, which round 6's survey already had:
load, `ai-savenow`, `ai-save-knock`). Every function also has a caught mutant in the difftest, so every one is (b)
as well.

| Function | Address | Check mode | Coverage |
|---|---|---|---|
| saveload_load_bitmaps | 0x4254e0 | trace-only (bm_load, bm_create) | (a); (b) |
| saveload_init | 0x4256a0 | trace-only (the capture, pause) | (a); (b) |
| saveload_update_save_button | 0x425730 | compared | (a); (b) |
| saveload_refresh | 0x425790 | compared (the save reads twice) | (a); (b) |
| saveload_update_mode_buttons | 0x4257f0 | compared | (a); (b) |
| saveload_scan_saves | 0x4258c0 | compared (the save reads twice) | (a); (b) |
| saveload_update_scrollbar | 0x425b00 | compared | (a); (b) |
| saveload_load_thumbnail | 0x425c10 | compared (the thumbnail read twice) | (a); (b) |
| saveload_leave | 0x425c80 | trace-only (unpause) | (a); (b) |
| saveload_mouse_in_panel | folded (0x4063a0) | compared | (a); (b) |
| saveload_frame | 0x425c90 | compared when it cannot act (glue header) | (a); (b) |
| saveload_update_select_button | 0x425d60 | compared | (a); (b) |
| saveload_update_delete_button | 0x425d80 | compared | (a); (b) |
| saveload_handle_input | 0x425de0 | compared when it cannot act (no Esc, no double click, no press on a scroll arrow) | (a); (b) |
| saveload_page_up | 0x426260 | compared | (a) (the wheel); (b) |
| saveload_page_down | 0x426290 | compared | (a) (the wheel); (b) |
| saveload_close | 0x4262c0 | trace-only (screen) | (a); (b) |
| saveload_save_or_load | 0x4262f0 | trace-only | (a); (b) |
| saveload_try_save | 0x426320 | trace-only (message box or save) | (a); (b) |
| saveload_save_to_slot | 0x426370 | left in C++ (File local) | (a) in the C++ |
| saveload_load_selected | 0x426480 | trace-only (level change) | (a); (b) |
| saveload_confirm_overwrite | 0x426500 | trace-only (message box) | (a); (b) |
| saveload_confirm_overwrite_cb | 0x426540 | trace-only (save) | (a); (b) |
| saveload_button_action | 0x426570 | trace-only (sounds) | (a); (b) |
| saveload_scroll_up | 0x426670 | compared | (a); (b) |
| saveload_scroll_down | 0x426690 | compared | (a); (b) |
| saveload_confirm_delete | 0x4266c0 | trace-only (message box) | (a); (b) |
| saveload_delete_save | 0x426700 | left in C++ (File local) | (a) in the C++ (writer-saveload-mainmenu: the No answer) |
| saveload_update_buttons | 0x4267e0 | compared when no release or auto-repeat would act | (a); (b) |
| saveload_hover_thumbnail | 0x4268b0 | compared (the thumbnail read twice) | (a); (b) |
| saveload_drag_scrollbar | 0x426930 | compared | (a); (b) |
| saveload_draw | 0x4269c0 | trace-only (draws) | (a); (b) |
| saveload_draw_list | 0x426a20 | trace-only | (a); (b) |
| saveload_format_level_name | 0x426be0 | compared (the out string; called from the draw) | (a); (b) |
| saveload_draw_info | 0x426d10 | trace-only | (a); (b) |
| saveload_draw_thumbnail | 0x426fd0 | trace-only | (a); (b) |
| saveload_draw_scrollbar | 0x427050 | trace-only | (a); (b) |
| saveload_capture_thumbnail | 0x427100 | trace-only (renders the scene) | (a); (b) |

36 ported functions: 19 compared (3 of them only for the calls that cannot act), 17 trace-only; 2 left in C++
(destructor locals); 0 not ported (the six initialisers are static initialisers, not functions the port takes).
Coverage: 36 in (a), 36 in (b), 0 in (c).

### Traps

- **The glue includes `experimental/ui_shift.h` last**, as the unit does, so the draw shims draw through the widescreen
  wrappers; the capture's two clip shims sit in a block that undoes the wrappers' names, as the unit's block before
  `saveload_capture_thumbnail` does.
- **The unit's `time()` is a macro** under `MODERN_BUILD` since helper_trace's 3f7b748f (`#define time(p)
  modern_repro_time(p)`): the glue calls `modern_repro_time` itself. A difftest that links the glue defines
  `REPRO_TIME_STANDIN`.
- **The CRT's clock in the difftest:** mingw's `time` and `localtime` are declared with asm names (`_time64`,
  `_localtime64`, not dllimport), so the test's stand-ins take those symbol names (`__asm__("_time64")`); the import
  library's members are then never pulled.
- **The difftest's world must keep the game's preconditions:** the first `--mutate all` missed two mutants. The
  overwrite question's Yes (`saveload_confirm_overwrite_cb`) saves to `selected + scroll` without a test; with a
  random negative selection the C++ copied an entry before the list as a file name and crashed (a mutant that took
  the path more often); in the game the box opens only after `saveload_try_save` found a selected row. And the save
  path of the "<New Savegame>" row (`saveload_save_or_load`'s message) needs scroll 0 and row 0, which a uniform world
  almost never drew. Both fixed in the test's world; both mutants caught.

### Difftest (Observed, 2026-12-17)

`node tools/rust-saveload-difftest.mjs` (build lock): 360,000 cases (10,000 per function), **0 differences**. The
random state: every record of the unit (the 23 buttons, the 32 rows with file names of 0..39 characters, levels,
scripts, level times 0 / negative / 1e9 / any, times, descriptions of 0..255 characters, the new row in save mode),
the modes -1..4, pressed -1..22, hover and selection -2..9 (0 often), scroll 0..22 (negative for the scrolling
functions), the flags, both timers valid or not, the input text 0..255 characters, the three resolutions, both
suffixes, game_flags, the clip shift flag, the camera's fov, the cursor on a button / the thumb / the list / the
description box / anywhere, every key the screen takes and others; the stand-ins' answers (the file list empty or up
to 40 nodes with autosave names, `read_info` 0 / -1 without names / -1 / 1, levels and slots -2..50, scales, bitmap
sizes, the message box up or not, `key_to_ascii` letters or none, the backbuffer's formats 3, 7, 0, 6 with its bytes,
`localtime`'s fields, text split into 0..9 lines up to 2 bytes past the end, "INVALID" names, display names with digits
and '#'). **36 of 36 mutants caught** (34 in the first `--mutate all`, 36,000 cases each; the other two after the world
fix above, 360,000 cases each); rerun after the clock change (23:15-23:26): 0 differences in 360,000 cases and 36 of
36 mutants caught in one `--mutate all`.

## The screen check

**The screen state (helper_trace's format 4, bc1f2d14, merged with 3f7b748f):** screen 8's part `S8` / `R8` / `B8`
hashes the mode, flags, mouse mode, pressed button, scroll, selection, hover, count, editing, list pressed, the
scrollbar and thumb, the input text, each row (file name, level, script, level time bits, description) and the 23
button records (`src/rust/notes/screen_trace_r9.md`). My request (`R9\lead\requests.md`, 22:14) asked for those fields.

**Planted faults** (`[Debug] RustSaveloadFault=N` in the normal `--rust` exe, read by the glue at the first frame and
logged as `rust saveload: PLANTED FAULT N`; 0 or absent in every normal run; set it only through a scenario's `#ini`
line; the same device as status's `RustStatusFault`):
- `1`, a **state** fault: `saveload_scan_saves` stores each save's level time one minute longer. The `R8` rows (level
  time bits) and the drawn time see it.
- `2`, a **draw** fault: `saveload_draw_info` draws the file time one pixel to the right; no state changes: only the
  draw hash and `GrTrace` can see it.

### Acceptance

Requested from the game agent (`R9\game\requests.md`, 23:00) with this branch's own settled exe
(`build/link-exp-clang-x64-settled`: the settle site is in this branch only); results pending at the time of writing.
The scenario `saveload-delete-yes` **ran** on plain (the game agent, 22:54, `R9\scen-queue\saveload-delete-yes.result`):
two plain runs identical (state trace, ScreenTrace with draws, GrTrace, FileTrace; 1,500 frames), the coverage build
identical to plain, and it newly reached `saveload_confirm_delete` and `saveload_delete_save` (Observed).

## For the lead

- Difftest: `node tools/rust-saveload-difftest.mjs` and `--mutate all` (build lock).
- Builds: `--config experimental --compiler clang --arch x64` with `--rust`, `--rust-check`, `--define SETTLE_UNINIT`
  (the settle site) and plain; VC6 `--config fixed`; `VC6_STRICT=1 node tools/vc6-sweep.mjs --only new_saveload --check
  src/decomp/vc6-matches.txt`.
- Acceptance: `writer-saveload-playmenu`, `writer-saveload-mainmenu` and this module's `saveload-delete-yes` (all three
  with `R9\writer\savetest-setup.mjs` around the run in both slots, and helper_trace's fixed clock) on the settled
  build against `--rust` (screen trace with draws, `GrTrace`, state trace, FileTrace) and `--rust-check` (no `rust
  saveload: ... differs` line); the planted faults on the `--rust` exe with `#ini Debug RustSaveloadFault=1` / `=2`.
