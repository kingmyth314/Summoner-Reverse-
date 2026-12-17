# ui_widgets: round 7 notes (2026-12-16)

The module `ui_widgets`, lane 8 of round 7 ([round7-plan.md](round7-plan.md)): the widgets, part 2. Six units of
`src/decomp/vsdk/`:

| Unit | What | Functions (survey) |
|---|---|---|
| `unnamed_ui_element_0x542cd0.cpp` | `ui_element`, the base of windows and gadgets | 16 |
| `unnamed_ui_manager_0x52f570.cpp` | the UI manager: `ui_init`, `ui_draw`, `ui_process`, the colour sets, groups, sounds | 12 |
| `unnamed_ui_slider_0x55e040.cpp` | the bevel drawing, the gadget bevel helpers, the slider / scroll bar, the tooltip | 26 |
| `unnamed_checkbox_0x553ba0.cpp` | checkbox, radio button | 13 |
| `unnamed_inputbox_0x5521a0.cpp` | input box | 13 |
| `ui_container.cpp` | container | 10 |

Rust: `src/rust/pathfinding/src/ui_widgets.rs`. Glue: `src/decomp/modern/rust_ui_widgets.cpp`. Header:
`src/decomp/include/engine/rust/ui_widgets_rust.h`. Difftest: `tools/rust-ui_widgets-difftest.mjs` with
`src/rust/pathfinding/src/ui_widgets/difftest.cpp` and `difftest_root.rs`.

The glue follows the design ui_gadget wrote for both widget lanes (`ui_gadget.md`, "The widget glue design", with its
corrections): C++ owns every widget object and every UI global; the public member definitions in the glue are the
forwarders (clang builds the vtables from the unchanged declarations, so the slots point at them); the units' bodies
are renamed into `<class>_uw_cpp::cpp_<name>` by a window over the signature line only; every virtual call the Rust
makes, also on `this`, goes through a one-line shim.

## Times (Observed, from the clock, 2026-12-16)

- Start 19:45 (step 0: fast-forward to 20682d9, `Sum.exe` and `hybrid-addrs.txt` copied).
- Pre-port check done 19:51 (the four open functions read; the scope ledger checked); the design arrived 19:57.
- Windows in the six units, header, Rust: 20:00-20:10 (`cargo build` clean 20:09); the strict sweep of the six
  units 0 lost at 20:12.
- First link build of the Rust: 20:25 (`--rust`, unresolved 0); difftest 0 differences 21:00; mutants 21:05-21:27;
  the final builds 21:19-21:30. End 21:33 (about 1 h 50 min, a good part of it waiting for the build lock).

## Pre-port check (rust-port.md "Before porting a module")

**Open functions** (Observed: confidence tags; `vc6-matches.txt`; `tools/vc6-compare.mjs` on 2026-12-16):

| Function | Tag | Sweep | What was read | Result |
|---|---|---|---|---|
| `ui_slider::create_scrollbar` 0x55ed30 | likely | differs (same size, same 93 instructions; first difference a register choice at +0x6) | the whole disassembly: the stack slots of both branches (horizontal: x 0, h = marker size, w and y from `get_size`, y + 1; vertical: y 0, w = marker size, x and h from `get_size`, x + 1), the eleven arguments of `create`, the view and count stores | no behavioural difference |
| `ui_inputbox::set_valid_chars` 0x552870 | likely | differs (852 / 980 bytes: VC6 8966 cross-jumps the three range blocks, the binary does not; D27101) | the five jump tables (0x552ba8, 0x552bc4, 0x552be4, 0x552c04, 0x552c24) against the five `switch`es state by state; the range block (min / max by signed compare, memset at the unsigned index, count `hi - lo + 1`); the final scan and terminator | no behavioural difference |
| `ui_inputbox::set_invalid_chars` 0x552c50 | likely | differs (as above) | its tables (0x552f88 ...) have the same targets shifted by 0x3e0, and its code is line for line the valid set's but for the field offsets 0x477 / 0x478 (a normalised diff of the two listings: 69 differing lines, all table bytes or those two offsets) | no behavioural difference |
| `ui_container::draw` 0x553800 | likely | differs (same size, same 295 instructions; first difference the order of an `fstp` and a `lea`) | the float order: `sx + 10`, `sy - (th / 2) + 1`, `right = sx + w - 1`, `bottom = sy + h - 1`, the shadow string at text + 1, the colour 0 and colour 1 lines and their arguments, both gap tests, the no-label branch (`draw_bevel(colors + 1, colors, 1, 0)` then `(colors, colors + 1, 1, 1)`), the tail call of `ui_gadget::draw` | no behavioural difference; every operand is a small integer, exact in float |

No C++ error found, so no C++ fix and no D number.

**Undefined behaviour and never-written reads, and what the Rust builds do:**

- **`ui_inputbox::draw`, settled (new site, counted):** with less than no room (`avail < 0`, a box narrower than about
  8 pixels) the tail loop does not run, and `s = &buf[len + 1]` starts one past the terminator, reading `buf`'s
  unwritten bytes. The Rust's buffer is zeroed; the C++ zeroes `buf` under
  `#if defined(RUST_UI_WIDGETS) || defined(SETTLE_UNINIT)` (same commit). Rust event counter `E_DRAW_TAIL_PAST`.
  Reached only by the script editor's boxes (Inferred).
- **`ui_container::create` reads the member `owned`** (the eighth argument is never read; `init` gets `this->owned`).
  For a fresh heap container (`ui_window::parse_container`, `new ui_container`) nothing has written it: a
  never-written read in the original. **Not settled, for reachability:** that container comes only from
  `parse_container`, reached only from `ui_window::load_table`, which has no caller in the source; the script editor's
  static containers are zero (`.bss`). (The two sides would differ on a garbage byte: the Rust passes it on as a 0 / 1
  `bool`, the C++ passes the byte as it is.)
- **`set_valid_chars` / `set_invalid_chars`:** the 128-byte table is indexed by `(unsigned char)`, so a set character
  >= 128 writes past it on the original's stack. The Rust table is 256 bytes; such a mark is counted
  (`E_SET_INDEX_HIGH`) and has no effect on the result (only the 95 charset characters are read back). The callers
  pass ASCII literals. The character classes go through shims to the C runtime's `isdigit` / `isupper` / `islower`
  with the sign-extended `char`, as the C++.
- **256-byte text fields:** `strcpy` into `label`, `text`, a tooltip's text, and `set_text` with `max_length` > 255
  overflow in the original. The Rust copies through raw pointers into the C++ object as the C++ does (the same bytes
  past the field) and counts it (`E_TEXT_OVERFLOW`); its local buffers (`process`'s, `ui_draw`'s) are 1,024 bytes.
- **`ui_slider_base::get_marker_rect` with count 1** divides 0 by 0 (NaN); `update_marker` with
  `count + visible - 1 == 0` divides by zero. clang's `(int)` of NaN or out of range is INT_MIN (`cvttsd2si`); the Rust
  uses `glue::cvtt`, evaluates in f64 and rounds `f` to f32 where the C++ stores it. In `update_marker` the clamps
  are false for NaN, so the size is 7 (both sides).
- **`ui_tooltip::draw`:** an owner of another kind left `px` / `py` unset in the binary; `MODERN_BUILD` already sets 0,
  and so does the Rust.
- **`ui_container::load_mask_bitmap`:** a missing bitmap loops on `DebugError` for ever; the Rust calls a shim that
  does the same (`ui_widgets_cb_mask_load_error`). `set_mask_bitmap` formats a message nobody reads: the Rust does
  not (it writes only the C++'s stack).
- **The bitmap name in `load_mask_bitmap` / `set_mask_bitmap`** goes into a 256-byte `sprintf` buffer: a name
  longer than about 220 characters overflows the original's stack (Observed: the difftest's first long run crashed in
  the C++ `cpp_set_mask_bitmap` on a 280-character name; the test now keeps names under 100). The Rust formats nothing
  in `set_mask_bitmap`; `load_mask_bitmap`'s error shim formats as the C++ does. Callers pass table file names.
- **`ui_play_sound(index)`** reads `ui_sounds[index]` unbounded; the Rust reads through the pointer, as the C++.
  Callers pass 2 to 6.

**Step 4 (dual calls against the original): struck for all four open functions.** The dual-call checker copies
Sum.exe's `.data` / `.bss` but not the heap, and must not be given functions that allocate (docs/tools.md):
- `create_scrollbar` is reached only from `ui_listbox::create` with flags 1, so it always takes the `new ui_button`
  path (two arrow buttons): it allocates, and its slider and list box are heap objects;
- `set_valid_chars` / `set_invalid_chars` write into heap input boxes and are called only by the script editor, which
  the game agent cannot reach through the player's input;
- `ui_container::draw` has no result but its draw calls (GrTrace and the screen trace's draw hash cover those) and is
  called only for the script editor's containers.
Nothing was added to `R7\dual\requests.md`.

**The scope ledger** (round7-plan.md; reach-r6.md's reasons are a name scan): the eight not-ported functions, each
confirmed on 2026-12-16 by a whole-tree `grep -w` (src/, tools/), without filtering address-comment lines:

| Function | Reason | Confirmed |
|---|---|---|
| `ui_destroy_all_windows` 0x5308e0 | no caller in the source | only its definition, the NOTES table and reach-r6.md |
| `ui_find_gadget_by_name` 0x530930 | no caller | the same |
| `ui_get_top_modal_window` 0x530970 | the script editor only | one caller, `script_editor_handle_input` (game/unnamed_script_editor_0x4de0b0.cpp:1918) |
| `ui_draw_sunken` 0x55e210 | no caller | the same (the gadget member `draw_sunken` is another function) |
| `ui_slider_base::get_count` 0x55eb20 | no caller | the same |
| `ui_slider_base::set_count` 0x55eb40 | no caller | the same |
| `ui_slider::get_range` 0x55ee50 | no caller | the same |
| `ui_slider::set_visible_count` 0x55ee70 | no caller | the same |

**Who creates the checkbox, radio button, input box and container** (the scenario writer's Inferred report, confirmed
here on 2026-12-16 by `grep`, Observed in the source): in game code only `game/unnamed_script_editor_0x4de0b0.cpp`
names these classes (its static objects and their `create` calls); the only other creators are
`ui_window::parse_checkbox` / `parse_inputbox` / `parse_container` / `parse_radio_button`, reached only from
`ui_window::load_table`, which has no caller in the source (reach-r6.md: never). So in the game these 34 functions
(checkbox 12 ported, input box 12, container 9, plus `cb_line`) run only in the script editor, and they end in class
(b), the difftest, with that reason. Multiplayer's chat has its own code (no `ui_inputbox`).

reach-r6.md's checkbox table also lists six gadget-unit functions (`ui_gadget::set_disabled` ...,
`ui_state_bitmap::get_bitmap`, `set`): they are ui_gadget's, not this module's, and the unit count (13) leaves them out.

## The port

### What differs from the design

Nothing in the decision; three details the design did not need:
- **`ui_window` is final**, and the manager unit's `ui_window::get_mask_data` needs a reference class: the module
  header is included first in the units and the glue and empties `MODERN_FINAL` (ui_gadget's device for `ui_button`).
- **`ui_current_gadget == this`** in the reference bodies of `ui_element::set_hidden` .. `set_enabled` compares a
  `ui_gadget *` with a `ui_element_uw_cpp *` (sibling classes): the unit defines `ui_current_gadget` as
  `(*(ui_element **)&ui_current_gadget)` around those four bodies (under `RUST_UI_WIDGETS` only).
- **`atexit_nop_52f710`** has no declaration in a header: the module header declares the public name.
- **The manager's five file statics** (`ui_last_mouse_x` / `_y`, `ui_inited`, the two double-click flags) are extern
  under `RUST_UI_WIDGETS` (`UW_STATIC`), so the Rust reads them.

### Function ledger (90 functions)

Ported: **75** (74 public names forwarded, plus `cb_line`, the checkbox draw's `static inline` helper, which runs
inside the Rust draw). Left in C++: **7** constructors and destructors (`ui_element()`, `~ui_element`,
`ui_slider_base()`, `~ui_tooltip`, `ui_checkbox()`, `ui_inputbox()`, `ui_container()`). Not ported: **8** (above).

Check mode: **c** = compared (snapshot, Rust, restore, C++, compare), **c?** = compared on the calls named, trace-only
on the others, **t** = trace-only (C++ alone in the check build). Coverage: **a** = reached by a scenario
(reach-r6.md), **b** = difftest with a mutant caught, **c** = unverified.

| Function | Check | Coverage | | Function | Check | Coverage |
|---|---|---|---|---|---|---|
| ui_element::dtor | t (frees) | a, b | | ui_slider_base::draw | t (draw) | a, b |
| ui_element::init | c (+ `ui_next_auto_id`) | a, b | | ui_slider::create_scrollbar | t (allocates) | a, b |
| ui_element::get_kind | c | a, b | | ui_slider::set_range | c | a, b |
| ui_element::set_position | c | b | | ui_slider::update_marker | c | a, b |
| ui_element::get_position | c | a, b | | ui_tooltip::draw | t (draw) | b |
| ui_element::set_size | c | b | | ui_checkbox::process | t (events, sound) | b |
| ui_element::get_size | c | a, b | | ui_checkbox::dtor | t (frees) | b |
| ui_element::set_hidden | c? (focus stays) | a, b | | ui_checkbox::create | t (links) | b |
| ui_element::set_visible | c? (focus stays) | a, b | | ui_checkbox::set_tooltip | t (allocates) | b |
| ui_element::set_disabled | c? (no change) | b | | ui_checkbox::toggle | c | b |
| ui_element::set_enabled | c? (no change) | b | | ui_checkbox::set_checked | c | b |
| ui_element::is_hidden | c | a, b | | ui_checkbox::is_checked | c | b |
| ui_element::is_shown | c | b | | ui_checkbox::draw (+ cb_line) | t (draw) | b |
| ui_element::is_disabled | c | a, b | | ui_checkbox::is_selectable | c | b |
| atexit_nop_52f710 | c | a, b | | ui_radio_button::process | t | b |
| ui_play_sound | t (sound) | b | | ui_radio_button::create | t | b |
| ui_init | c? (initialised) | a, b | | ui_inputbox::numpad_to_ascii | c | b |
| ui_draw | t | a, b | | ui_inputbox::is_char_allowed | c? (no filter) | b |
| ui_process | t | a, b | | ui_inputbox::process | t | b |
| ui_push_group | c | b | | ui_inputbox::dtor | t | b |
| ui_pop_group | c | b | | ui_inputbox::create | t | b |
| ui_container::get_mask_buffer | c | b | | ui_inputbox::set_tooltip | t | b |
| ui_window::get_mask_data | c | a, b | | ui_inputbox::set_valid_chars | c | b |
| ui_draw_bevel | t (draw) | a, b | | ui_inputbox::set_invalid_chars | c | b |
| ui_draw_raised | t (draw) | a, b | | ui_inputbox::set_text | c | b |
| ui_gadget::fill_inset | t (draw) | b | | ui_inputbox::get_text | c | b |
| ui_gadget::draw_bevel | t (draw) | b | | ui_inputbox::draw | t | b |
| ui_gadget::draw_raised | t (draw) | a, b | | ui_inputbox::is_selectable | c | b |
| ui_gadget::draw_sunken | t (draw) | a, b | | ui_container::process | t | b |
| ui_slider_base::get_marker_rect | c | a, b | | ui_container::dtor | t | b |
| ui_slider_base::process | t | a, b | | ui_container::create | t | b |
| ui_slider_base::create | t (allocates) | a, b | | ui_container::set_tooltip | t | b |
| ui_slider_base::set_tooltip | t (allocates) | b | | ui_container::set_label | c | b |
| ui_slider_base::get_pos | c | a, b | | ui_container::load_mask_bitmap | t (file) | b |
| ui_slider_base::set_pos | c | a, b | | ui_container::set_mask_bitmap | t (bitmap lock) | b |
| ui_slider_base::set_marker_size | c | a, b | | ui_container::get_mask_pixel | c | b |
| ui_slider_base::set_page_size | c | a, b | | ui_container::draw | t (draw) | b |

Counts (the glue's `fn_checked`): 75 ported; compared **39** (of them 6 compared on some calls only: set_hidden,
set_visible, set_disabled, set_enabled, ui_init, is_char_allowed), trace-only **36** (cb_line counted trace-only: it
has no public name, so in the check build both sides of its counters stay at 0 and the report lists it NOT CALLED). Class (a) 31 by reach-r6.md (the survey's "reached" column); every ported function has a mutant in the
difftest (class b). Class (c): none, once the difftest's mutants are all caught (see "Check results").

### Traps

- **Virtual calls on `this`.** `is_disabled()` in the slider, checkbox and input box bodies, `send_event` in
  `ui_element`'s setters and in the gadgets' process, `get_mask_pixel` on the tooltip container in `ui_draw`: all go
  through `ui_widgets_cb_v_*` shims. The difftest runs `ui_element`'s functions on a window object too (its
  `send_event` / `is_disabled` override the gadget's), and the mutant of `set_disabled` that makes the call static is
  a negative control for it.
- **Name lookup in the bodies:** `is_hidden()` on a gadget is `ui_gadget::is_hidden` (it hides `ui_element`'s), so
  the Rust calls the gadget lane's shim; `ui_element::is_hidden` is this module's and is called directly only on
  windows and elements.
- **The widescreen wrappers:** the units include `experimental/ui_shift.h` last, so `gr_rect` / `gr_line` /
  `gr_string` / `gr_bitmap` / `gr::set_clip` / `gr_screen_width` / `mouse_get_pos` are the `ui_*` wrappers; the glue's
  shims are written after including `ui_shift.h`, so they call the same. `gr::reset_clip`, `gr_set_color*`,
  `gr_get_string_size` and the font heights are not wrapped.
- **Key constants:** `KEY_ALTED` is 0x2000 and `KEY_CTRLED` 0x4000 (vsdk/os/key.h); the first draft had them one bit
  low, found by reading the header before the first build.
- **`ui_checkbox::create`'s measuring slip** (`gr_get_string_size(.., label, font, -1)`: the font as the length) is
  kept.

## Check results

All Observed on 2026-12-16 in this worktree (ui_gadget's units still C++ here).

- **Builds** (final, at commit 8083dfa's sources, 21:19-21:30), each `unresolved 0; multiply defined 0`: x64
  experimental `--rust`, `--rust-check`, `--define SETTLE_UNINIT`, plain x64, and VC6 `--config fixed`. (The settled
  and the plain x64 builds write the same output folder, so only the plain exe is left in it.) `cargo test
  --release`: 171 passed.
- **Strict sweep of the six units** (`VC6_STRICT=1 vc6-sweep --only ...`): 85 match, 4 differ (the four open
  functions, which were not in `vc6-matches.txt` before), **0 lost**.
- **Difftest** (`tools/rust-ui_widgets-difftest.mjs`): 150,000 cases (2,000 per function), **0 differences** (21:00).
  Two test faults found on the way, neither in the port: the stand-ins logged before the log existed (the objects'
  constructors at start-up), and a 280-character bitmap name overflowed the C++ `set_mask_bitmap`'s 256-byte `sprintf`
  buffer (the original's, listed above).
- **Mutants** (`--mutate all`, 15,000 cases each, 21:05): 72 of 75 caught at the first run, among them the
  "self-call made static" control (`ui_element::set_disabled`'s event 9 sent to `ui_gadget::send_event` statically:
  13 differences in 200 calls, on window targets). Not caught: `sl_update_marker` (`size < 7` to `< 8`: only a size
  of exactly 7 shows it), `tt_draw` (`py < 2` to `< 3`: only py exactly 2), `ib_process` (sound 5 to 4: only Backspace
  on an empty focused box). Their mutants were made stronger (the clamp value, the x clamp, the character removed)
  and the test now aims the focus and tooltip globals at the tested widget. Rerun (21:10-21:18): the difftest again
  150,000 cases, **0 differences**; the three mutants caught (44, 17 and 3 differences in 200 calls): **75 of 75
  mutants caught**.

## Planted faults (for the acceptance)

`[Debug] RustUiWidgetsFault=N` in the `--rust` exe (read by the glue at the first frame and logged as `rust ui_widgets:
PLANTED FAULT N`; 0 or absent in every normal run; set it through a scenario's `#ini` line, never by hand):
- `1`, a **state** fault: the Rust `ui_element::init` stores `y + 1`, so every gadget created (load game screen,
  state 8) sits a pixel lower. The draws see it; the screen trace's state part records only `ui_current_gadget`, so
  the state hash sees it only if a scenario focuses a gadget (Inferred: not checked which scenario does). The game
  agent is asked to report which hash caught each fault;
- `2`, a **draw** fault: the Rust `ui_draw_bevel` swaps the light and dark edges (no state changes): only the draw
  hash and GrTrace can see it.

### Limits of the checks

- **The difftest does not test the glue.** It renames the glue's public names away and calls the Rust exports
  directly, so class (b) verifies the Rust bodies and the shims, not the `--rust` forwarder lines. For the 44
  functions no scenario reaches, each forwarder line is checked only by the compiler and by reading.
- Class (a) is round 6's survey; `R7\reach-update.md` (round 6's queue scenarios) reaches none of the module's 46
  never-reached functions (Observed in that file, 2026-12-16).
- Some branches were compared only a few times per 200 calls (the mutants of `ui_draw`, `rb_process`,
  `ib_numpad_to_ascii`, `ib_set_text`, `ib_process` were caught in 1 to 3); `ui_process` and `ui_draw` have one
  mutant each at first; three more were added at 21:25 (the drop onto another button, the double-click flag, the
  dragged button's text shadow) and caught (3, 70 and 59 differences in 200 calls): **78 of 78 mutants caught**. The
  first mutants of `ui_draw` and of the drop are still caught only 1 to 18 times in 200 calls (open risk, small).

## For the lead

- `docs/tools.md` (not edited): the difftest `tools/rust-ui_widgets-difftest.mjs` and the debug key
  `[Debug] RustUiWidgetsFault` (0 by default; it ships in the normal `--rust` exe and only plants faults when set).
- Shared-change requests: none beyond ui_gadget's (`MODERN_FINAL` on `ui_window`: the module header empties it in
  the TUs that include it first, as ui_gadget does for `ui_button` / `ui_static`).
- Code: 1,916 lines of C++ code (no comments or blank lines) in the six units; the Rust module is 2,535 lines with
  comments, the glue 564.

## What the lead must run

- `node tools/rust-ui_widgets-difftest.mjs` and `--mutate all` (build lock).
- The scenarios of the acceptance, changed by the lead on 2026-12-16 (about 20:30; the game agent Observed that the
  writer's options scenario reaches no widget unit: the options screen draws its own button table):
  `writer-states-loadgame`, `writer-ui-state8-widgets-v2` (compared up to frame 1200 only: its screen trace differs
  after frame 1672, past its last command) and `ui_screens-menus`; state trace, screen trace (state and draw hash) and
  GrTrace, plain against `--rust` and `--define SETTLE_UNINIT` against `--rust`, and once on `--rust-check` (its
  `rust ui_widgets:` lines must show 0 differences). Requested in `R7\game\requests.md`.
- The strict sweep of the six units (done here: 0 lost) and the full sweep at the merge.
