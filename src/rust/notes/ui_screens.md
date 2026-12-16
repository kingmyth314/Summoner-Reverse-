# ui_screens: round 6 notes (2026-12-16)

Module `ui_screens` of round 6 (`round6-plan.md`, "Interface"; the brief `R6\pilots.md`, `ui_screens`): two more
interface screens in Rust, and the screen check of round 5 (`mainmenu.md`) hardened on them before the interface is
ported in bulk.

Files: `src/rust/pathfinding/src/ui_screens.rs` (the Rust), `src/decomp/modern/rust_ui_screens.cpp` (the glue),
`src/decomp/include/engine/rust/ui_screens_rust.h` (layout asserts, declarations), the rename windows in
`game/new_playmenu.cpp` and `game/new_help.cpp`, `tools/rust-ui_screens-difftest.mjs` with
`src/rust/pathfinding/src/ui_screens/difftest.cpp` and `difftest_root.rs`; the screen trace
(`src/decomp/modern/screen_trace.cpp`, `tools/screen-trace-diff.mjs`) and its new hook in
`src/decomp/experimental/widescreen.cpp` (under `MODERN_BUILD`); the scenario `tools/repro/ui_screens-menus.txt`.

## The screens chosen, and why

| Screen | Unit | Functions | Why |
|---|---|---|---|
| 9, the play menu | `game/new_playmenu.cpp` (0x421590-0x421dd3) | 16 | Opened by the player's own key (Esc in play, `hud_key_playmenu`); its Quit / Yes is the player's path to the main menu (`game_abandon_to_menu`), which the round-5 scenario had to reach with a harness `calli`; message boxes (Save in combat, New, Quit) |
| 22, the help pages | `game/new_help.cpp` (0x40bf30-0x40cb55) | 12 | Opened by F1 both in play and from the main menu (the two branches of `help_init`); the first screen that draws **text** (about 40 `gr_string` calls a frame through the widescreen wrapper, with two colours), which the round-5 screen had none of; page state changed by keys |

Both units are all `Confidence: exact` and byte-match (27 compiled functions; `help_mouse_in_panel` is folded into
`ui_return_true`). Not chosen this round: the options screen (40 functions, sliders and gadgets: the obvious next one,
with the VSDK gadget state the hash already reads), save / load (49, list state), the journal (31). reach.md did not
exist when the screens were picked (06:50); the choice rests on the player paths above (Inferred from the code).

## Times (Observed, from the clock, 2026-12-16)

| Step | Time |
|---|---|
| Start (base e26a2fb merged, briefs read) | 06:44 |
| End of the pre-port check (27 of 27 byte-matching) | 06:52 |
| Rust, glue, difftest written; first difftest run | 06:56 |
| Difftest 0 differences (after one fix in the test's world); 28 of 28 mutants caught | 06:59 / 07:00 |
| Strict sweep of the two units (27 match, 0 lost); port committed (132ca79) | 07:01 |
| Widescreen hook, screen trace format 2, diff tool written; x64 builds started | 07:02 |
| x64 plain, `--rust`, `--rust-check` linked; exploration runs (records, cursor mapping, message boxes) | 07:08-07:25 / 07:15, 07:19 |
| First acceptance session (plain against `--rust` identical; the scenario stuck in the save screen) | 07:34 |
| Scratch fault exes; VC6 `--config fixed` | 07:41, 07:55 / 08:04 |
| Sessions: plain x2, `--rust`, check (folder-dependent save screen found), faults, mainmenu regression, final | 07:44-08:44 |
| Notes, commit | 08:50 |

About 2 h 05 min, of which about 1 h went to waiting for the game and build locks (up to 20 minutes per wait).
Code lines of the two units (non-blank, not a `//` comment or preprocessor line, data tables included): 287 + 259 = 546.

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-16).** All 27 compiled functions are tagged `Confidence: exact` and all 27
byte-match (`src/decomp/vc6-matches.txt`; the strict sweep of the two units after the rename windows: `27 match, 0
differ ... 0 lost`). No `likely`, no `unsure`. The five `init_strptrs_*` dynamic initialisers of new_help.cpp (the
key tables) are also exact; they stay C++ (static initialisers).

**Step 2, reading against the disassembly.** Byte-identical code has the same constants, compares, branches, call
targets and x87 order by construction. One float expression: `(int)(b->w * scale + 0.5f)` in
`playmenu_load_bitmaps`, the same as mainmenu's (int and float to double, `mulsd`, `addsd`, `cvttsd2si`); the Rust
uses the same `scaled_size`.

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do:**
- `playmenu_update_buttons` reads record `pressed + 1` when the pressed entry's table flags have bit 4. Only entry 7
  (the close hot spot) has it, so record 8 (in range). The Rust keeps the raw pointer arithmetic; the difftest never
  sets bit 4 on entry 8 (that would read one past the array, whose 64-bit neighbour is not the original's).
- `playmenu_open_save` passes `bool save[4]` with only `save[0]` written (D7200); `interface_set_screen` reads only
  `save[0]`. The Rust zero-fills the other three bytes.
- `playmenu_open_save` case 2 uses the translated text 658 as a `sprintf` format in the original; `MODERN_BUILD`
  passes it through `"%s"` (the unit's existing modern form), and the Rust does the same (the 64-bit build is the one
  ported). The formatting itself stays in C (`ui_screens_cb_sprintf_str`, `_sprintf_2i`): the Rust does not
  reimplement `sprintf`.
- `game_abandon_to_menu` reads `mp_local_player->object->handle` when the leader is dead without testing
  `mp_local_player`; in single player it is set (Inferred). The Rust reads it through the same shim (no test either);
  the difftest keeps the pointer set whenever the dead flag is.
- `help_draw` calls `help_page_draw_table[help_page]` without a NULL test; the Rust reads the slot as
  `Option<fn>` and skips a NULL one (the C++ would crash: never reached, the table is constant data).
- `help_origin`, `help_size` (namespace-scope `const`, internal linkage in C++) get `extern` declarations under
  `RUST_UI_SCREENS` so the Rust can read them; the four page drawers lose `static` under the define (the drawer table
  then holds the public names, defined by the glue). Without the define the units are unchanged (the sweep).
- Unbounded indexes kept as in the C++: `ui_bitmap_suffix_tga[ui_hires]`, `pos[resolution_index]`,
  `help_origin` / `help_size[resolution_index]`, `help_bkgrnd_names[ui_hires]`.

**Step 4 (dual calls against the original): struck.** Every function byte-matches, so a dual call can only show what
the byte match proves.

## The port

### Function ledger

Check mode (`--rust-check`): Rust first on a snapshot of the two units' .bss (the 9 play menu records, its mouse
mode, pressed button and flags; the help page, pause flags and background bitmap), the snapshot written back, the
C++, results and bytes compared, the game keeps the C++'s; outermost call only. No function of the units draws a
random number. The "cannot act" predictions use only the pure queries the functions call themselves
(`point_in_rect`, `mouse_is_down`, `mouse_get_delta`, `ui_message_box_is_active`; read in the source, 2026-12-16:
none writes).

| Function | Address | Check mode | Coverage |
|---|---|---|---|
| playmenu_load_bitmaps | 0x421590 | trace-only (bm_load, progress) | (a); (b) |
| playmenu_init | 0x4216f0 | trace-only (pauses) | (a); (b) |
| playmenu_leave | 0x4217b0 | compared unless it unpauses | (a); (b) |
| playmenu_frame | 0x4217c0 | compared unless Esc (mode 0) or a release would act (mode 1) | (a); (b) |
| playmenu_handle_click | 0x421820 | compared unless Esc | (a); (b) |
| playmenu_update_buttons | 0x421900 | compared unless a release would act | (a); (b) |
| playmenu_button_action | 0x4219c0 | trace-only | (a); (b) |
| playmenu_confirm_new_game | 0x421aa0 | trace-only (message box) | (a); (b) |
| mainmenu_confirm_new_game_cb | 0x421ae0 | compared unless button 0 (new game) | (a); (b) |
| playmenu_open_save | 0x421b00 | trace-only | (b) only: no scenario (Save opens the folder-dependent save screen; open_saveload_screen is the Load button and the HUD's) |
| open_saveload_screen | 0x421c80 | trace-only (screen 8) | (b) only: no scenario (Save opens the folder-dependent save screen; open_saveload_screen is the Load button and the HUD's) |
| playmenu_confirm_quit | 0x421ca0 | trace-only (message box) | (a); (b) |
| mainmenu_confirm_quit_cb | 0x421ce0 | compared unless button 0 (quits to the menu) | (a); (b) |
| playmenu_draw | 0x421cf0 | trace-only (draws) | (a); (b) |
| playmenu_mouse_in_panel | 0x421d40 | compared | (a); (b) |
| game_abandon_to_menu | 0x421d70 | trace-only (state 1) | (a); (b) |
| help_draw_page_mouse | 0x40c2b0 | trace-only (draws) | (a); (b) |
| help_draw_page_keyboard1 | 0x40c4a0 | trace-only | (a); (b) |
| help_draw_page_keyboard2 | 0x40c5b0 | trace-only | (a); (b) |
| help_draw_page_automap | 0x40c6c0 | trace-only | (a); (b) |
| help_reset_page | 0x40c7d0 | compared | (a); (b) |
| help_init | 0x40c7e0 | trace-only (pauses, bm_load) | (a); (b) |
| help_leave | 0x40c850 | compared unless it unpauses | (a); (b) |
| help_mouse_in_panel | folded (0x4063a0) | compared | (a); (b) |
| help_frame | 0x40c860 | compared unless Esc, a page key or wheel movement | (a); (b) |
| help_prev_page | 0x40ca10 | compared | (a); (b) |
| help_next_page | 0x40ca30 | compared | (a); (b) |
| help_draw | 0x40ca50 | trace-only (draws) | (a); (b) |

28 ported (13 compared, some only for the calls that cannot act; 15 trace-only); 0 left in C++ (the five
`init_strptrs_*` static initialisers of new_help.cpp are not functions the port takes: they stay C++).

### Traps

- **The drawer table.** `help_draw` calls the page through `help_page_draw_table`, which held the `static` C++
  drawers. A Rust `help_draw` reading the table would have run C++ pages in `--rust`. Under `RUST_UI_SCREENS` the
  drawers are not static and the table holds the public names (the glue's), so the Rust and the table agree, and the
  table stays C++'s data.
- **The widescreen wrapper.** new_help.cpp includes `experimental/ui_shift.h` last, so its `gr_string` is
  `ui_gr_string` (the shift and, now, the draw hook). The glue's string shim calls `ui_gr_string` explicitly under
  `FIXED_BUILD`; a shim calling `gr_string` would have drawn unshifted and been invisible to the draw hash.
- **The "save" byte pointer.** `interface_set_screen(8, save)` passes a stack address; the difftest logs the byte it
  points to, not the address (as the mainmenu test logged `arg`, every case would differ).
- `const` at namespace scope has internal linkage (mainmenu.md): the two callback pointers of the glue are declared
  `extern`, and so are `help_origin` / `help_size` in the unit.

### Difftest (Observed, 2026-12-16)

`node tools/rust-ui_screens-difftest.mjs`: 280,000 cases (10,000 per function), **0 differences**. The first run
crashed in the test's own world (a NULL `mp_local_player` with the dead-leader flag, which the original would crash on
too); the test now keeps the pointer whenever the flag is set. The random state covers every table flag (bit 4 not on
entry 8), names with and without '.', positions, the three resolutions, both suffixes, the cursor on and off the
records, mouse modes -1..3, pressed -1..9, every key the two screens handle and others, the input lock, the message
box, the save location answers 0..5, "unknown" display names, formats with and without `%s` / `%d`, NULL key-table
slots ("INVALID"), help pages -2..5, wheel movement, colours by identity. `--mutate all`: **28 of 28 mutants caught**
(28,000 cases each; 22 to 1,000 differences in 1,000 calls of the mutated function).

## The screen check, hardened (format 2)

### What changed (Observed in the code, 2026-12-16)

- **The hook replaces the code patch.** `experimental/widescreen.cpp` gets one hook pointer, `exp_ui_draw_hook`,
  NULL by default, called first in each of the eight interface wrappers (`ui_gr_string`, `ui_gr_bitmap`,
  `ui_gr_bitmap_ex`, `ui_gr_bitmap_stretched`, and new: `ui_gr_bitmap_float`, `ui_gr_rect`, `ui_gr_line`,
  `gr::ui_set_clip`), all under `MODERN_BUILD`. `modern/screen_trace.cpp` defines it and sets it under
  `[Debug] ScreenTraceDraws=1`; the round-5 `st_patch_*` code (VirtualProtect, `mov rax; jmp rax`, restoring the
  bytes around each call) is gone. This is the shared-file request of `mainmenu.md` ("Requests to the lead" 1), done
  here because the pilot brief asked for it; widescreen.cpp is not compiled in the shipped configuration, and the
  hook is compiled out of VC6 `--config fixed` (no `MODERN_BUILD`).
- **More in each draw record:** the current colour (`gr_color`, `rgba` in the D lines), the shift the wrapper adds
  (`sh`), float arguments (`f`); kinds `float`, `rect`, `line`, `clip`. Help's headings differ from its rows only by
  colour, which format 1 could not see.
- **Screens 9 and 22 in the state hash** (`S9 mode pressed flags`, `B9 <i> ...`; `S22 page paused bm`), through
  `st_screen_hash` / `st_screen_dump`, one `case` per screen.
- **The load frames:** the first `ScreenTraceDrawsSkip` frames of each epoch (default 2) print `d - n -`: their draw
  lists include the loading screen's last draw, which depends on load time (`mainmenu.md`, "Frame 1 of the check
  build"). The state hash is still written for them.
- **`tools/screen-trace-diff.mjs`:** refuses to compare two formats (`# screentrace 2`, exit 2) and traces with no S
  line (exit 2: before, two empty traces were "identical: 0 frames"); keys every screen's records (`B9 3`, `B14 3`;
  the round-5 tool keyed only `B14`, so B9 records would have overwritten each other).

### Acceptance (Observed, 2026-12-16; `tools/repro/ui_screens-menus.txt`, test save 01, 1,800 frames)

The scenario visits screen 9 three times, screen 22 in play (pages 0, 1, 2, 3, 0, 3, 2) and from the main menu, and
ends on the main menu through Quit / Yes (screens by frame in the plain trace: 60 play menu, 709 play, 760 help, 1060
play, 1120 / 1220 play menu, 1330 main menu, 1440 help, 1540 main menu). The screen trace has 1,801 S lines.

| Comparison | Screen trace (state / draw hash) | State trace (repro.cpp) |
|---|---|---|
| plain against plain (two exes, one folder, 08:36) | identical, 1,801 frames | identical, 1,800 frames |
| plain against `--rust` (same session) | **identical, 1,801 frames** | identical, 1,800 frames |
| plain against `--rust-check` (08:44) | identical, 1,801 frames (the load frames' draws are skipped: round 5's frame-1 difference does not recur) | identical, 1,800 frames |
| state faults (`--rust` scratch exe: play menu record x + 2 in `rs_ui_screens_playmenu_load_bitmaps`; help page wrap at 3 in `rs_ui_screens_help_next_page`) | **caught at frame 60** (`B9 0 rect: 384,218,... / 386,218,...`, state and draw hash); the help fault **at frame 900** (`S22 page`: PageDown from page 2 wraps to 0); 1,059 of 1,801 frames differ | identical, 1,800 frames (the module's state is not in the state trace) |
| draw faults (`--rust` scratch exe: play menu bitmap drawn at x + 2 in `rs_ui_screens_playmenu_draw` only; help headings white instead of green in pages 1-3) | **state hash unchanged; draw hash caught at frame 60** (`W 25 args: 384,... / 386,...`); the colour fault **at frame 820, by `rgba` alone** (`ff0be20b / ffffffff` on `Keyboard_Controls`): in frames 760-1060 the state hash is equal in every frame and the draw hash differs in 200; in the whole run the state hash differs in 0 frames and the draw hash in 1,099 | identical, 1,800 frames |
| the round-5 scenario `mainmenu-screen.txt` in format 2, plain against `--rust` | identical, 901 frames | identical, 900 frames |

The fault exes ran the final scenario in the folder `rebuilt-test2` (08:17) and are compared with the plain run of the
same scenario in the same folder (08:36). They were built by `faults.sh` (scratch, not committed); a first copy of
it, started with a shell `&` that did not survive, kept its build-lock ticket, so two builds of the state-fault exe
ran in the same folder at once (lock log, 12:41:22 UTC). The fault exes behaved as planted, and the `--rust` exe
rebuilt after the restore differs from the accepted one in 4 bytes (the PE time stamp and checksum). The colour fault is the gap of format 1 shown directly:
format 1 hashed kind, integers, mode and text, not the colour (Inferred from the round-5 code, not run with a format-1
exe).

**Two findings about the environment (Observed):**
- **The save screen depends on the game folder.** The first version of the scenario pressed Save; in this save it
  opens the save screen (8), whose list is the folder's own `savetest\` saves and a time field. The check run (other
  folder) differed from plain in 51 draw-hash frames there (`W 7 text: Random_Enc._--_Forest... /
  Lenele_Palace_Aqueduct`, `W 8 text: 00:01 / 00:02`), with the state hash and the state trace identical. Save was
  removed from the scenario (f458b71). A later save / load port needs a fixed `savetest\` content per folder.
- **Captures of text are not byte-repeatable in play.** Plain against plain (one folder): the main menu capture is
  byte-identical, but every in-play capture differs in 8 to 372 pixels, always where text is drawn (8 pixels at the
  HUD's top-right string; 109 to 301 pixels in the help text; the same count for the same help page in play and over
  the main menu). The draw lists of those frames are identical. Inferred: glyph rendering of the 64-bit renderer is
  not deterministic at the pixel level (round 5 compared only main-menu captures, which have no text). For interface
  checks the draw hash is the instrument; captures need a tolerance or a mask.

**Check mode** (`--rust-check`, the same scenario, `[Debug] ExperimentalLog=1`): **0 differences in 4,362 compared
calls** (5,028 Rust calls, 6,661 C++ calls): playmenu_frame 794, playmenu_handle_click 604, playmenu_update_buttons
62, playmenu_mouse_in_panel 2,267, help_mouse_in_panel 900, help_frame 391, help_next_page 5, help_prev_page 2,
help_reset_page 1, help_leave 1, mainmenu_confirm_new_game_cb 1. Never compared in this run: playmenu_leave (it
unpauses every time here) and mainmenu_confirm_quit_cb (button 0 only).

**Coverage** (the check run's C++ counters; every function called there is compared plain against `--rust` by the
traces above): class (a) 26 of 28; class (b) only: playmenu_open_save and open_saveload_screen (each with a caught
mutant); class (c): none. Every class-(a) function also has a caught mutant in the difftest.

**Builds (Observed, 2026-12-16):** x64 experimental plain, `--rust`, `--rust-check`: `unresolved 0; multiply defined
0` (07:08, 07:16, 07:25); VC6 `--config fixed`: the same (08:04); strict sweep of new_playmenu / new_help: 27 match,
0 lost; `cargo test --release`: 156 passed. Not run: the settled reference build (`SETTLE_UNINIT`): plain and
`--rust` are identical on the module's scenario, so there was no drift to settle.

## For the lead

- Run `node tools/rust-ui_screens-difftest.mjs` and `--mutate all` (build lock), and
  `node tools/repro-run.mjs --save testsaves/01-barbarian-fighter.sav --script tools/repro/ui_screens-menus.txt ...`
  on plain and `--rust`, then `node tools/screen-trace-diff.mjs` on the two `agent\screentrace.txt` (copy each after
  its run) and `trace-diff` on the state traces. Re-run `mainmenu-screen.txt` the same way (format 2).
- **Shared edits made by this module:** `experimental/widescreen.cpp` (the hook, under `MODERN_BUILD`), the two
  units (rename windows, `HELP_PAGE_STATIC`, the `extern` declarations: all under `RUST_UI_SCREENS`).
- `docs/tools.md` (not edited): `[Debug] ScreenTraceDrawsSkip` (new, default 2), format 2 of the screen trace, the
  difftest, the scenario. The `.bmp` names of `mainmenu-screen.txt` are not moved by session scripts that move only
  `ui-*.bmp`.

## What the later rounds should do differently (Inferred from this round)

- **Port a screen together with its trace part.** Each port adds one `case` to `st_screen_hash` / `st_screen_dump`
  (its records by name and value); without it the state hash only sees the popups and the gadget.
- **The draw hash is the interface's main check; the state hash catches less.** Both state faults were also draw
  faults, but neither draw fault was a state fault. Colour is part of a draw (help's headings).
- **Scenarios must not show folder-dependent screens** (the save / load list, anything with real time) unless the
  test folders are made identical; the save / load port needs that first.
- **Captures are not byte-exact once text is on screen**; compare them with a tolerance, or rely on the draw hash.
- **Player paths exist for the menus:** Esc / Quit / Yes reaches the main menu (no `calli 401020 1` needed), F1 the
  help in both places. A one-hold exploration run that dumps the screen's records gives the click positions.
- Next screens by the same method: options (gadgets and sliders: the hash's gadget part gets its first real test),
  then the journal and the status screen (list and scroll state).
