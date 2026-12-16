# mainmenu: round 5 pilot notes (2026-12-15)

Pilot `mainmenu` of round 5 (`round5-plan.md`, "The pilots"): the first interface screen in Rust, and the first
check of the interface's state. Two parts:
1. **The port** of `src/decomp/game/new_mainmenu.cpp` (Sum.exe 0x41d740-0x41ddde, screen 14, the main menu): 254
   code lines (non-blank, not a `//` comment), 13 compiled functions with an address plus the two the original's
   linker folded into shared copies (`mainmenu_leave` into `empty_function`, `mainmenu_mouse_in_panel` into
   `ui_return_true`).
2. **The screen trace** (`[Debug] ScreenTrace=1`, `ScreenTraceDraws=1`): a per-frame hash of the interface's state
   and a second one of its 2D draws, in their own file, with readable dumps and a diff tool, plus the agent's
   `capture` at fixed frames.

Files: `src/rust/pathfinding/src/mainmenu.rs` (the Rust), `src/decomp/modern/rust_mainmenu.cpp` (the glue),
`src/decomp/include/engine/rust/mainmenu_rust.h` (layout asserts, declarations), the rename windows in the unit,
`tools/rust-mainmenu-difftest.mjs` with `src/rust/pathfinding/src/mainmenu/difftest.cpp` and `difftest_root.rs`;
`src/decomp/modern/screen_trace.cpp`, one call line in `experimental/exp_hooks.cpp` (`exp_frame_end`, under
`MODERN_BUILD`), `tools/screen-trace-diff.mjs`, the scenario `tools/repro/mainmenu-screen.txt`.

## Times (Observed, from the clock, 2026-12-15)

| Step | Time |
|---|---|
| Start (briefs read, base 3dfb832 already in the branch) | 21:26 |
| End of the pre-port check (13 of 13 exact and byte-matching) | 21:31 |
| First build of the Rust (the difftest's rustc) | 21:40 |
| Difftest 0 differences after one glue fix; 15 of 15 mutants caught | 21:41 / 21:42 |
| `--rust` x64 linked (a first try failed on an undeclared `game_mouse_z` in screen_trace.cpp) | 21:53 |
| Exploration run in the game (button rectangles, cursor mapping, the network box) | 21:56 |
| Strict sweep of the unit (13 match, 0 lost), plain x64, VC6 `--config fixed`, `--rust-check` | 21:59-22:11 |
| First acceptance session (plain repeatable, mutants caught; the `--rust` exe crashed) | 22:25 |
| Cause of the crash found (a link-build step that failed silently, below) and a clean `--rust` exe | 22:50 |
| Final acceptance session: plain against `--rust` identical | 22:51 |
| Notes, commit | 22:53 |

About 1 h 30 min. The port itself took about 15 minutes; the rest went to the screen trace, the scenario, waiting for
the build and game locks (up to 10 minutes per wait, with fifteen agents) and the crash.

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-15).** All 13 compiled functions are tagged `Confidence: exact` and all
13 byte-match (`src/decomp/vc6-matches.txt`, and the strict sweep of the unit after the rename windows:
`13 match, 0 differ ... 0 lost`). No `likely`, no `unsure`. The two folded functions have no code of their own in
Sum.exe (an empty function and `return true`).

**Step 2, reading against the disassembly.** Byte-identical code has the same constants, compares, branches, call
targets and x87 order by construction; nothing to read beyond the match. One float expression in the unit
(`(int)(b->w * scale + 0.5f)` in `mainmenu_load_bitmaps`): the 64-bit build evaluates it as int to double, float to
double, `mulsd`, `addsd`, `cvttsd2si` (clang's code, read 2026-12-15); the Rust does the same (`scaled_size`).

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do:**
- `mainmenu_update_buttons` tests `pressed + 1` for `0 <= pressed < 13`, so a pressed index of 12 would read and
  `|= 2` record 13, one past `mainmenu_buttons` (in Sum.exe the bytes at 0x5c30d0: `mainmenu_mouse_mode`).
  `mainmenu_handle_click` only stores -1 or an index whose table entry has flag 1 (the HiLites 1, 3, ... 11), so it
  is not reached (Inferred from the code). The Rust keeps the raw pointer arithmetic (no checked index, no panic);
  the difftest draws pressed from -1..11 only, because the 64-bit layout after the array is not the original's.
- `mainmenu_check_network` passes `buttons[1]` uninitialised to a one-button box; `ui_message_box_show` reads only
  `num_buttons` labels. Harmless; the Rust zero-fills the array.
- `ui_bitmap_suffix_tga[ui_hires]`, `pos[resolution_index]`: unbounded indexes of the original (0..1, 0..2 in every
  run). The Rust indexes by raw pointer the same way.
- `conversation_save_table[84]`: the original passes the dword at 0x2538a10 (D709: its real meaning unknown); the
  64-bit table is `void *[]`, so element 84 is a different byte offset there. Both 64-bit sides read the same
  element, so the port does not change it (the existing 64-bit difference from Sum.exe stays, Unknown in effect).

**Step 4 (dual calls against the original): struck.** The dual-call checker is for functions that do not match or are
open; here every function byte-matches, so a dual call can only show what the byte match already proves.

## The port

### Function ledger

Check mode (`--rust-check`): Rust first on a snapshot of the unit's .bss (the 13 button records, the mouse mode, the
pressed button), the snapshot written back, the C++, results and bytes compared, the game keeps the C++'s; outermost
call only. No function of the unit draws a random number.

| Function | Address | Port | Check mode | Coverage |
|---|---|---|---|---|
| mainmenu_load_bitmaps | 0x41d740 | ported | trace-only (bm_load) | (a) every start; (b) mutant caught |
| mainmenu_init | 0x41d8b0 | ported | trace-only (movies, music) | (a) every start and the scenario's return to the menu; (b) |
| mainmenu_leave | folded | ported | compared | (a) leaving the menu for the load (1 call); (b) |
| mainmenu_mouse_in_panel | folded | ported | compared | (b) only: 0 calls in the scenario (the check run) |
| mainmenu_frame | 0x41d910 | ported | compared with key 0 and no release predicted, else trace-only | (a); (b) |
| mainmenu_handle_click | 0x41d960 | ported | compared with key 0, else trace-only | (a); (b) |
| mainmenu_start_new_game | 0x41dac0 | ported | trace-only (changes the level) | (b) only: no scenario starts a new game |
| mainmenu_check_network | 0x41dae0 | ported | trace-only (message box) | (a) the scenario's M; (b) |
| mainmenu_check_network_cb | 0x41dbc0 | ported | compared | (a) the scenario's Ok; (b) |
| mainmenu_check_network_cb2 | 0x41dbd0 | ported | compared with button 1, else trace-only (state 10) | (b) only: the two-button box needs a network status of 1 or 2 |
| ui_open_options | 0x41dbf0 | ported | trace-only (screen change) | (b) only in this pilot (also the play menu's Options) |
| mainmenu_quit | 0x41dc00 | ported | trace-only (quits) | (b) only: a scenario cannot quit |
| mainmenu_update_buttons | 0x41dc10 | ported | compared when no release is predicted, else trace-only | (a) the scenario's press and drag off; (b) |
| mainmenu_button_action | 0x41dca0 | ported | trace-only (acts) | (b) only: the scenario releases off the button |
| mainmenu_draw | 0x41dd90 | ported | trace-only (draws) | (a) every main menu frame; (b) |

15 ported (3 always compared, 4 compared for the calls that cannot act, 8 trace-only); 0 left in C++.

The "cannot act" prediction (glue, `release_would_act`) uses only the pure queries the functions call themselves:
`mouse_is_down(0)` and `point_in_rect` (neither writes). A release acts iff the pressed index is in range, the button
is up, and the Press record is lit or under the cursor. For `mainmenu_frame` this is conservative (the frame clears
the lit bits first), so some calls that would not act are trace-only; none that would act is compared.

### Traps

- **A namespace-scope `const` has internal linkage in C++**, also inside `extern "C" { }` braces (only the braceless
  `extern "C" T x = ...;` form counts as `extern`): the glue's two callback pointers (`rs_mainmenu_cb_network_cb`, the address the Rust
  passes to `ui_message_box_show`) were not exported, and the Rust read a zeroed stub. The difftest caught it at the
  first run (2,257 differences in `mainmenu_check_network`: the difftest links stubs for missing data); the game's link
  would have stopped on the unresolved symbol. Fixed with an explicit `extern` declaration (2026-12-15).
- **cargo test links the module**: the game code (externs into the C++) sits in `#[cfg(not(test))] mod game`, as
  gametarget does; the test checks the scaled-size rounding against an f32 evaluation.
- The Rust calls its own functions directly (`rs_mainmenu_quit` from `rs_mainmenu_handle_click`), while the C++ bodies
  call the public names; in `--rust` both are the Rust, in the check build the C++ side's nested calls run the C++
  (the depth guard).

### Difftest (Observed, 2026-12-15)

`node tools/rust-mainmenu-difftest.mjs`: 150,000 cases (10,000 per function), **0 differences**. The random menu state
covers names with and without '.', empty names, every table flag, positions, the three resolutions, both suffixes,
the cursor on and off the buttons, mouse modes -1..4, keys (the eight handled and others), the network status -1..3;
the scales include five where an f32 evaluation of the size truncates differently (502 of 20,490 size/scale pairs).
`--mutate all`: **15 of 15 mutants caught** (30,000 cases each; 120 to 2,000 differences in 2,000 calls of the mutated
function).

## The screen trace

### What it records (Observed in the code, 2026-12-15)

`src/decomp/modern/screen_trace.cpp`, called once per frame from `exp_frame_end` (after the state's frame, so after
the interface drew; before `FrameEnd`). The frame number is `exp_repro_frame` of experimental/repro.cpp (the same
numbers as the StateTrace of modern/repro.cpp, which this pilot did not edit). Lines only after the first epoch (a
save load), because the frames before it depend on load times.
- `S <frame> st <state> scr <screen> m <x>,<y> h <state hash> [d <draw hash> n <draws>]` every frame.
- The state hash, by member (never a pointer or a clock): game state and pending flag, `interface_cur_screen`, the
  mouse; the focused VSDK gadget (`ui_current_gadget`: kind, rectangle, hidden, disabled); the message box (flags,
  mouse mode, title, text, position, labels, hovered button), the choice popup (flags, mouse mode), the tooltip flag,
  `ui_input_locked`; and the current screen's own state, so far only screen 14 (mouse mode, pressed button, the 13
  button records with the bitmap by file name). "List positions" exist on other screens (save/load, shops); each
  screen port adds its part to `st_hash` / `st_dump`.
- `[Debug] ScreenTraceDraws=1`: the draw hash over every call of the interface's four 2D wrappers in the frame
  (`ui_gr_string`, `ui_gr_bitmap`, `ui_gr_bitmap_ex`, `ui_gr_bitmap_stretched`, experimental/widescreen.cpp, which
  every interface unit calls through experimental/ui_shift.h): kind, position, sizes, mode, the string or the bitmap's
  file name. So the "strings drawn" are the strings the interface hands to `gr_string`.
- `D <frame> G|P|M|S14|B14 k|W i ...` readable lines whenever a hash changed, so `tools/screen-trace-diff.mjs` can name
  the field: the state of a frame is that of the last D lines at or before it.

**Where the interface draws text (the pilot's question).** `gr_string` (vsdk/gr_font.cpp) draws a string glyph by glyph
with `gr_bitmap_ex`; the interface never calls it directly but through `ui_gr_string`, the widescreen wrapper (shift
by the centring offset). Bitmaps likewise (`ui_bitmap_scaled` -> `ui_gr_bitmap_stretched`). The 64-bit renderer then
gets textured quads (`vk_gr_opengl_bitmap`), where the strings are no longer visible as text.

**The workaround (a negative result in part).** The pilot could edit only its new file and one line of exp_hooks.cpp,
so it could not put a hook into `widescreen.cpp`. With `ScreenTraceDraws=1` the trace patches the four wrappers' first
12 bytes at start (`mov rax, imm64; jmp rax` to a recorder, which restores the bytes around each call of the
original). It works on the game thread only and is off by default. **Request to the lead (shared change):** one hook
pointer per wrapper in `experimental/widescreen.cpp` (e.g. `void (*exp_ui_draw_hook)(char kind, const int *v, int n,
gr::Mode mode, const char *text)`, called first thing in each of the four, NULL by default), then screen_trace.cpp sets
it instead of patching code. Text drawn by `gr_string` outside the wrappers (the console, the loading screens) is
not seen either way.

### Acceptance (Observed, 2026-12-15, `tools/repro/mainmenu-screen.txt`, test save 01, 900 frames)

The scenario: `calli 401020 1` (back to the menu) at frame 120, the cursor over the six entries, a press on Options
dragged off and released, M (the network box: "Connection speed undefined"), a click on its Ok, six captures (frames
240, 300, 440, 500, 660, 780). The screen trace has 901 S lines (frames 0-900) and 469 D lines (98 KB).

| Comparison | Screen trace (state hash / draw hash) | State trace (repro.cpp) | Captures a-f |
|---|---|---|---|
| plain against plain (two sessions, 22:33 and 22:51) | identical, 901 frames | identical, 900 frames | 6 of 6 identical |
| plain against `--rust` (two runs) | **identical, 901 frames** | identical, 900 frames | **6 of 6 identical** |
| plain against `--rust-check` | state hash identical; draw hash differs at frame 1 only (below) | identical | 6 of 6 identical |
| mutant pos (`(*b).x = (*pos)[0] + 2` in `rs_mainmenu_load_bitmaps`) | **caught at frame 0**: `B14 0 rect: 0,0,1024,768 / 2,0,...`; 782 frames differ | identical | 6 of 6 differ |
| mutant str (`xstr(775)` for 774 in `rs_mainmenu_check_network`) | **caught at frame 600**: `M text` and `W 3 text`; 109 frames differ (until the box closes) | identical | e differs (the box) |
| mutant draw (`(*b).x + 2` in the `rs_mainmenu_draw` call only) | **state hash identical in all 901 frames; draw hash caught at frame 120** (`W 0 at: 0,0 / 2,0`), 781 frames | identical | 6 of 6 differ |

So the state hash catches the position and string mutants and cannot see the draw-only one; the draw hash and the
captures catch all three; the state trace of modern/repro.cpp catches none of them (it does not read the
interface). Check mode (`--rust-check`, same scenario): **0 differences in 1,372 compared calls** (frame 1,370,
handle_click, update_buttons 60, leave 1, check_network_cb 1 ...).

**Frame 1 of the check build (open, not blocking):** the draw list of the first frame after the load differs between
the plain and the check exe (plain draws `Loading-Bkgrnd1024.tga` once more, 44 against 43 draws); the state hash and
the state trace are identical there, and plain against `--rust` matches. Inferred: the loading screen's last draw
depends on how long the load takes (the check build is slower); a later screen check should leave out the frame of an
epoch, or the load's draws.

**Coverage from the check run's counters:** class (a) (reached by the scenario, compared plain against `--rust`):
load_bitmaps (at start; its records are in the hash from frame 0), init, leave, frame, handle_click, check_network,
check_network_cb, update_buttons, draw: 9. Class (b) only (the difftest, a caught mutant each): mouse_in_panel (0
calls: `interface_mouse_over_panel` did not ask screen 14 in this scenario), start_new_game, check_network_cb2,
ui_open_options, quit, button_action: 6. Class (c): none.

### The `--rust` crash: a link-build step that failed silently (Observed)

The first two `--rust` exes of the acceptance sessions crashed in 7 of 7 runs at the save load (Access Violation in
`_stricmp` from `rs_skeleton_find_mesh_tag`, a PTR32 name read as `0x7af5b752`, `0x66d506b2` ...), with any exe name,
with and without the screen trace; three `--rust` exes that differ from it by one constant ran 5 of 5. The difference
was the PE header: the crashing exe still had `IMAGE_FILE_LARGE_ADDRESS_AWARE` and `HIGH_ENTROPY_VA`, so the heap lay
above 4 GB and the 32-bit pointer fields of the relocated file formats were cut. `tools/link-build.mjs` clears both
flags after the link (around line 330) with `writeFileSync`; that call failed with **EBUSY** (the fresh exe was still
held open, Inferred: a virus scan), the tool threw before the `.addr` step, and the session script's `grep` hid the
error. A rerun of the same build wrote the header (verified with `llvm-readobj --file-headers`), and that exe is the one
the acceptance used. Not a fault of the skeleton module, the port or the screen trace. **For the lead:** let
link-build retry the header write (and report failure loudly); every session script should check the two flags
(`llvm-readobj --file-headers <exe> | grep -E "LARGE_ADDRESS_AWARE|HIGH_ENTROPY_VA"` must print nothing). The spike
pilot's cargo-built exe needs the same two flags cleared.

## What the later phases should do differently (Inferred from this pilot)

- **Interface screens can be checked frame by frame**, but only after a save load (the frames before the first epoch
  do not line up), so a screen scenario loads a save and goes to the screen (here `gameseq_set_state(1)`).
- **A state hash alone misses draw-only errors.** The draw list (or captures) is needed; the 33,000 interface lines
  are mostly drawing. Give the draw hook a proper home (the request below) before porting draw code.
- Captures are byte-identical between runs of the 64-bit build (BMP, 2.7 MB each), so `cmp` is enough; they need no
  tolerance.
- Each screen port adds its own state to `st_hash` / `st_dump` (list positions, selection, scroll); keep the readable
  D lines in name / value pairs so the diff tool can name the field.
- Coordinates: an exploration run that records the button records and sweeps the cursor costs one short game hold and
  saves guessing (here the first guess for Ok was 20 pixels off).

## Requests to the lead (shared files this pilot could not edit)

1. `experimental/widescreen.cpp`: one hook pointer called first in `ui_gr_string`, `ui_gr_bitmap`, `ui_gr_bitmap_ex`,
   `ui_gr_bitmap_stretched` (NULL by default), so screen_trace.cpp stops patching code (`st_draws_install`).
2. `tools/link-build.mjs`: retry the PE header write on EBUSY and fail loudly (above).
3. `docs/tools.md`: the new keys `[Debug] ScreenTrace`, `ScreenTraceDraws`, `ScreenTraceFile`, `ScreenTraceEvery`,
   `ScreenTraceDumpFrom` / `To`, `ScreenTraceLast`, `ScreenTraceBeforeEpoch`; the tools `tools/screen-trace-diff.mjs`
   and `tools/rust-mainmenu-difftest.mjs`; the scenario `tools/repro/mainmenu-screen.txt` (queued in the round's
   scen-queue). The setting-name cross-check of check.mjs may want the keys listed.
4. The scenario uses the harness call `calli 401020 1`; a player path (Esc, Quit, Yes on the play menu) would need
   the play menu's button positions.

## What the lead must run

- `node tools/rust-mainmenu-difftest.mjs` and `--mutate all` (build lock).
- `node tools/repro-run.mjs --save testsaves/01-barbarian-fighter.sav --script tools/repro/mainmenu-screen.txt ...`
  on plain and `--rust`, then `node tools/screen-trace-diff.mjs` on the two `agent\screentrace.txt` files (copy each
  after its run; repro-run does not) and `cmp` the six `agent\mainmenu-*.bmp`.
- The full strict sweep and check.mjs at the merge (the unit's own sweep: 13 match, 0 lost).
