# ui_window: round 8 notes (2026-12-17)

Module `ui_window` of round 8 (`round8-plan.md`, lane 1, "window and pickup"): the VSDK window (`vsdk/window.cpp`) and
the pickup screen, screen 4 (`game/new_pickup.cpp`), in Rust for the 64-bit player build.

Files: `src/rust/pathfinding/src/ui_window.rs` (the Rust), `src/decomp/modern/rust_ui_window.cpp` (the glue),
`src/decomp/include/engine/rust/ui_window_rust.h` (the reference class, layout asserts, declarations), the rename
windows in `vsdk/window.cpp` and `game/new_pickup.cpp`; `tools/rust-ui_window-difftest.mjs` with
`src/rust/pathfinding/src/ui_window/difftest.cpp` and `difftest_root.rs`; the scenario
`tools/repro/ui_window-pickup-scroll.txt`.

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (base fast-forwarded to 35732b76, Sum.exe and the address list copied) | 06:51 |
| End of the pre-port check (three non-matching functions read with both jump tables decoded; scope confirmed) | about 07:00 |
| Rename windows and header; strict sweep of the two units 57 match, 0 lost; committed (9cb08a81) | 07:05 |
| Rust and glue written; first Rust build (rustc, the difftest crate) | about 07:12 |
| Difftest 0 differences (after three fixes in the test's world); port committed (534e5dd5) | 07:18 / 07:22 |
| Mutants 36 of 38 (one equivalent, one world gap), fixed | 07:25 |
| `--rust`, `--rust-check` link builds (unresolved 0); notes; acceptance request to the game agent | 07:40-08:00 |

Code lines of the two units (non-blank, not a `//` comment or preprocessor line, at 35732b76): 1,320 + 469 = 1,789 (window.cpp's
nine parsers and load_table, not ported, are most of its 1,320).

## Pre-port check (rust-port.md "Before porting a module")

**Step 1 (Observed).** Of the 61 clang functions of the two units, 57 byte-match Sum.exe (`vc6-matches.txt`); the
strict sweep of the two units with the rename windows: 57 match, 3 differ, **0 lost** (07:05). Not byte-matching:
`ui_window::init` 0x52b100 (unsure), `ui_window::handle_arrow_key` 0x52abf0 (likely), `pickup_draw_item_list` 0x421370
(likely). `pickup_button_action` 0x420f60 is tagged likely but matches.

**Step 2, read against the disassembly (Observed, `tools/asm.mjs fn`, 2026-12-17):**
- `init`: the modal branch (next = sentinel, prev = the old last, the old last's next and the list's last = this),
  the flag fix-up (`and al, -0x41` under `test al, 0x20`, i.e. clear 0x40 when 0x20 is set), the field stores and
  both walks (each calls `get_flags` on every window and ignores it; the walk always ends at the sentinel) are the
  C++'s. Same behaviour.
- `handle_arrow_key`: both jump tables decoded from Sum.exe (0x52ae54 with a selection: 0xc8 -> nav_up(cx, sy),
  0xcb -> nav_left(sx, cy), 0xcd -> nav_right(right, cy), 0xd0 -> nav_down(cx, bottom); 0x52ae78 without: up, left,
  right, down blocks as in the C++). The up distance is computed `y - g->h - g->y + h`, the left one
  `w - g->w - g->x + x`: the same values in two's complement. Same behaviour; register allocation differs.
- `pickup_draw_item_list`: the shared 64-byte buffer, the column arithmetic, the four bitmap cases and the row step
  are the C++'s. Same behaviour.
- `pickup_button_action`: jump table 0x420fe0 (id - 2: 0 take, 2 up, 4 down, 6 close) as the C++.
- **Floats** (only in the pickup screen): `pickup_update_scrollbar`'s and `pickup_drag_scrollbar`'s
  `(int)((float)a / b * c + 0.5f)` and `pickup_load_bitmaps`' `(int)(v * scale + 0.5f)` / `(int)(v * scale)`.
  The 64-bit build's code read in `build/link-exp-clang-x64/Sum-exp-clang-x64.exe` (plain, 07:20): `cvtsi2ss`,
  `cvtss2sd` (the cast rounds to f32), `cvtsi2sd` of the count, `divsd`, `cvtsi2sd` of the track, `mulsd`, `addsd` 0.5,
  `cvttsd2si`. The Rust's `ratio_round` does the same in f64.

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust does:**
- `ui_window::process` with "+Always a selection" and no selection: the loop over the gadget list never advances; it
  hangs when the first gadget is not selectable. The Rust's loop is the same (no exit). The difftest keeps the first
  gadget selectable in that state.
- `ui_window::send_event` with no callback: `PLAIN_SOURCE` returns false (D15400); the Rust too.
- `pickup_update_buttons` reads `pickup_buttons[pressed + 1]`: in range for every pressed value
  `pickup_handle_click` can set (1, 3, 5, 7: only defs with flags & 5); 8 would read past the array. The Rust keeps the
  raw pointer arithmetic; the difftest keeps pressed below 8 there.
- `pickup_list_handle_click` writes `pickup_item_selected[pickup_hover_item]` without a bound (hover is a visible row
  of a container of at most 16 items); raw pointer in the Rust. `!b` on the byte is clang's `xor 1` (the Rust writes
  `^ 1`).
- `pickup_take_selected`'s `items[16]`: a container has at most 16 items (MAX_CONTAINER_ITEMS, container_add_item
  compares with 0x10), so the C++ never writes past it in a game. The Rust cannot keep an out-of-range stack write: it
  stops storing and counts the event (`C_TAKE_OVERFLOW`, reported as "take_selected past 16 items" in the counter
  line). Never seen.
- Integer division by zero: `pickup_draw_scrollbar` divides by the thumb bitmap's height (0 when the scroll bar bitmap
  failed to load): the C++'s divide fault, the Rust's panic -> abort. `pickup_thumb_height` divides by the item count
  only when it is above the page size.
- `bm_get_dimensions` always writes both sizes (0 for a bad handle, vsdk/bmpman.cpp), so `ui_window::draw`'s `bw` /
  `bh` are always written. `ui_window::refresh` is not written by the constructor or `init` (both builds read the same
  memory). **No never-written read found: no settle site added.**
- `ui_element::is_hidden` / `is_disabled` return the bool byte as it is (D6601); the Rust takes the shim's byte as
  `u8` and tests `!= 0` (a byte other than 0 / 1 would make the C++ return it and the Rust return 1; not seen: every
  writer stores a bool).

**Step 4 (dual calls): struck** for all 38 (line in `R8\dual\requests.md`): 35 byte-match; `init` links the window
into the global list and calls `ui_init` (a second run would link it twice), `handle_arrow_key` is reached only in
the debug states screen and differs only in registers, `pickup_draw_item_list` draws (a second run draws twice; its
draws are checked by the draw hash and GrTrace). No float arithmetic in the three.

**The scope ledger (confirmed by a name scan of src/decomp, 2026-12-17):** 21 functions of `window.cpp` not ported:
- no caller in the source (4): `ui_window::load_table` (its name appears only in comments; window.h, parse.h, ui.h),
  `get_selected_gadget`, `get_mouse_over_gadget`, `ui_stub_ret_52afe0`;
- reached only from `load_table` (13): the nine parsers `parse_hotkey`, `parse_button`, `parse_checkbox`,
  `parse_container`, `parse_inputbox`, `parse_listbox`, `parse_radio_button`, `parse_slider`, `parse_static` (their
  only callers are each other and load_table), `load_background_bitmap`, `set_background_bitmap`, the window's
  `load_mask_bitmap`, `set_mask_bitmap` and `set_tooltip` (the names at `ui_container.cpp:68/93/108` that the survey
  listed are ui_container's own members, a different class);
- the script editor only (2): `find_gadget_by_id` (editor dialogs and the script editor), `is_shown` (the window's:
  `ui_get_top_modal_window`, called only by the script editor, and the editor itself; `ui_checkbox::is_selectable`'s
  `is_shown` is the gadget's);
- no caller that runs (1): `find_gadget_by_name`, called only by `ui_find_gadget_by_name`, which has no caller;
- `get_flags` (the survey: "a caller runs, the call is not made") is called by `init`'s walks: **ported**.
- `new_pickup.cpp`: all 21 ported (the timer's static initialiser pair stays C++).

## The port

**The window keeps its C++-callable interface** (new_assess and new_itemtrade, round 9, still call it): the public
members are the glue's forwarders with the unchanged declarations. ui_window is `MODERN_FINAL`; under `RUST_UI_WINDOW`
the module header empties it for window.cpp and the glue (the device of ui_widgets_rust.h and ui_gadget_rust.h; the
same shared change at the merge: drop `MODERN_FINAL` from `ui_window` in `vsdk/ui/window.h`, or make it empty under
`RUST_UI_WINDOW` there).

**Calls out of the module (all through `ui_window_cb_*` shims in the glue):** the gadgets' virtual methods (process,
send_event, draw, is_selectable, dtor: the vtable decides: C++, ui_gadget's or ui_widgets' forwarder); ui_gadget's
members (is_owned, hit_test, get_screen_x / y, find_nearest_*, clear_focus, the non-virtual ~ui_gadget plus operator
delete of window.cpp's MODERN_BUILD form) and ui_element's (get_size, init, dtor, is_hidden, is_disabled: qualified
calls), ui_init; the 2D calls through the same widescreen wrappers as the units (`experimental/ui_shift.h` is the
glue's last include: `gr_bitmap_stretched`, `gr_rect`, `gr_string` are `ui_gr_*`), ui_draw_bevel, ui_bitmap_scaled;
the mouse, the pickup timer (`RealtimeTimer` methods on its int), sounds; the container and its items (num_items,
get_item, remove_item, is_gold, count, the display name), item_obj_pickup, party_inventory_sort, obj_mark_for_delete,
pause, ui_screen_stop_player, mp_send_container_close, interface_set_screen(0, 0). The two "items picked up" texts
stay C (`ui_window_cb_message_one` / `_many`: text 701 is a format; 700 goes through "%s", the unit's MODERN_BUILD
form); the count column's `"%d"` is formatted by the Rust (`format_int`, the same bytes; the draw hash compares text
as drawn). The window's own virtual self-calls (is_disabled, send_event, dtor) are direct Rust calls: ui_window is
final in the game, so clang devirtualises them. No call into another module's Rust.

**Build branches carried (the 64-bit player build):** FIXED_BUILD K12 `PickupScrollbar` (3 sites in
`new_pickup.cpp`: `pickup_thumb_height` and its two uses in `pickup_update_scrollbar`); the widescreen wrappers of
`experimental/ui_shift.h` in both units (the 2D calls, see above); MODERN_BUILD: `ui_window::dtor`'s
`~ui_gadget` + `operator delete` form, `pickup_take_selected`'s "%s" for text 700; PLAIN_SOURCE: `send_event`'s
`return false`. No EXPERIMENTAL_BUILD site.

**Data:** all of it stays C++'s (window.cpp's three globals, the UI manager's globals, new_pickup.cpp's tables and
.bss). Two namespace-scope const tables of new_pickup.cpp (`pickup_button_defs`, `pickup_list_origin`) get `extern`
declarations under `RUST_UI_WINDOW` (internal linkage otherwise); `pickup_thumb_height` is not `static` under the
define (its public name is the glue's).

### The function ledger (38 ported: 24 compared, 14 trace-only; 2 left in C++; 21 not ported)

Left in C++ (constructor / destructor): `ui_window::ui_window`, `~ui_window` (calls the forwarded `dtor`). Also C++:
the pickup timer's compiler-generated static initialiser.

Check mode: c = compared (snapshot, Rust first, snapshot written back, C++, results and bytes compared, the C++'s kept;
outermost only); c* = compared only when the call cannot act (else the C++ alone, counted as a C++ call); t =
trace-only. Coverage: (a) reached by a scenario, (b) difftest only. Every function has a caught mutant in the
difftest.

| Function | Mode | Class |
|---|---|---|
| ui_window::clear_bitmaps, handle_arrow_key, contains_point, gadget_at, get_mask_pixel, is_hidden, is_disabled | c | (a) harness entry: the debug states screen 8 (writer-states-loadgame, writer-window-arrows; reach-r6, R8 queue) |
| ui_window::send_event, init, dtor, draw, process | t | (a) the same note |
| ui_window::nav_up, nav_down, nav_left, nav_right, get_flags | c | (b) (writer-window-arrows reached handle_arrow_key but no arrow reached a selection; get_flags needs a second window at init) |
| pickup_load_bitmaps | t | (a) (every load: levels48 and others) |
| pickup_init, take_selected, close, button_action, update_buttons, draw, draw_scrollbar, draw_item_list | t | (a) writer-pickup-bag (mixed path: the agent's bag, then the player's X and clicks) |
| pickup_update_scrollbar, mouse_in_panel | c | (a) writer-pickup-bag |
| pickup_frame, handle_click, list_handle_click, leave | c* | (a) writer-pickup-bag |
| pickup_thumb_height, page_up, page_down, scroll_up, scroll_down, drag_scrollbar | c | (a) ui_window-pickup-scroll (the same mixed path; the posted mouse wheel reached page_up / page_down) |

Counts: (a) 33, (b) 5, (c) 0 (Observed for the (a) reach in the game agent's queue results of 2026-12-17, 07:10, 07:18
and 07:23: ui_window-pickup-scroll ran, two plain runs identical in the state trace, the screen trace and GrTrace, and
reached 18 of the 21 pickup functions, among them all six above; with writer-pickup-bag and the load, all 21).

**The "can act" predictions** (check mode, pure queries only): `pickup_handle_click` acts on Enter, Esc or a mouse
press (`mouse_was_pressed(0)`); `pickup_frame` by its mouse mode (0: as handle_click; 1 always: update_buttons fires
buttons and reads the clock; 2 on release: the row toggles and a sound plays; 3 never: the drag moves the thumb only)
and not at all while `player_input[0] & 0x10`; `pickup_list_handle_click` on release; `pickup_leave` when it would
unpause or send the multiplayer close. **Snapshots:** the window object (`sizeof(ui_window)`), plus
`ui_nav_best_gadget` / `_distance` for the navigation; new_pickup.cpp's whole .bss for every pickup function (22
variables, the timer included: no compared call writes it). Nested calls into other modules (ui_gadget's
find_nearest_* and hit_test, ui_widgets' get_size, input_os' mouse) run their own checks; the ones that write
(find_nearest_*: the two nav globals) are inside the snapshot.

### Traps

- **A member named like a test global**: `container::get_item`'s stand-in in the difftest read the class member
  `items` instead of the test's array (`::items`); the first runs crashed in the C++ side on a NULL item.
- **The stand-in `~ui_gadget` resets the vptr** (a destructor does): the difftest rewrites every object's vptr per case.
- **`CMPIF` and the depth guard**: the "C++ alone when it can act" test must look at `M.depth`, not call `rg_nested`
  (which counts a C++ call itself and would count it twice).

## Checks (Observed, 2026-12-17)

| Check | Result |
|---|---|
| Strict sweep of window.cpp and new_pickup.cpp with the windows (`--only "window\.cpp\|new_pickup"`) | 57 match, 3 differ, **0 lost** |
| plain x64 (`--config experimental --compiler clang --arch x64`) with the windows | 259 units, unresolved 0, multiply defined 0 |
| `--config fixed` (VC6) with the windows | 259 units, unresolved 0, multiply defined 0 |
| `cargo test --release` | 182 passed |
| `node tools/rust-ui_window-difftest.mjs` (38,000 cases) | **0 differences** (07:18) |
| `node tools/rust-ui_window-difftest.mjs` (380,000 cases, 10,000 per function) | **0 differences** (6.0 s) |
| `--mutate all` (38,000 cases each) | 36 of 38 first; `is_disabled` (the world had no group below the current one: fixed) and `pickup_page_up` (`(pos <= 0) - 1` -> `(pos < 0) - 1` is equivalent: at 0 both clear; replaced by `> 0` -> `> 1`); both re-run with 380,000 cases: caught (1,550 and 749 differences). **38 of 38 caught** |
| `--rust` link (x64 experimental clang) | 259 units, unresolved 0, multiply defined 0, `.addr` written |
| `--rust-check` link | 259 units, unresolved 0, multiply defined 0 |

## Planted faults (for the acceptance runs)

`[Debug] RustUiWindowFault=N` (read once by the glue at the first frame; the Rust alone has them, so plain and the
check build's C++ side are unchanged; set it with an `#ini Debug RustUiWindowFault=N` line in a copy of the scenario,
run on the `--rust` exe, compare with the settled build):
- 1, state, pickup (`rs_ui_window_pickup_init`): the list opens with its first item unchecked. Seen by the screen
  state hash's S4 `sel` (after the lead's extension), the draw hash (the crossbox instead of the checkbox) and the state
  trace (one item fewer picked up) on writer-pickup-bag.
- 2, state, window (`rs_ui_window_process`): the window never records the gadget under the mouse (`mouse_over`). Seen by
  the WN part (after the extension) and every hover highlight in the draw hash, on writer-states-loadgame /
  writer-ui-state8-widgets-v2.
- 3, draw, pickup (`rs_ui_window_pickup_draw_item_list`): the count column one pixel right. Draw hash only, on
  writer-pickup-bag.
- 4, draw, window (`rs_ui_window_draw`): the window does not draw its first top-level gadget (the state-8 window has
  no background and no border, flags 8: a border fault would draw nothing; moved 2026-12-17 07:58). Draw hash only, on
  writer-states-loadgame / writer-ui-state8-widgets-v2.

## Requests

- **The lead (shared file `modern/screen_trace.cpp`)**: screen 4 in `st_screen_hash` / `st_screen_dump`, and a part for
  the VSDK window list (every window's flags, group, rectangle, hidden / disabled / refresh, bitmaps, and `selected` /
  `mouse_over` as list indexes), exact code in `R8\ui_window\screen_trace-request.txt` (line in `R8\lead\requests.md`).
- **The game agent**: the acceptance runs in `R8\game\requests.md`; the scenario `ui_window-pickup-scroll` in the queue.

## What the lead must run

- `node tools/rust-ui_window-difftest.mjs` and `--mutate all` (build lock).
- Builds: `--rust`, `--rust-check` (x64 experimental clang); plain x64 and `--config fixed` (the units' windows), and
  the strict sweep of the two units.
- Scenarios, the settled build against `--rust` and `--rust-check`, `ScreenTrace` + `ScreenTraceDraws`, `GrTrace`, the
  state trace: writer-pickup-bag, ui_window-pickup-scroll (if it ran), writer-states-loadgame, writer-window-arrows,
  writer-ui-state8-widgets-v2, ui_gadget-loadgame, ui_screens-menus; the four planted faults above.
- At the merge: the `MODERN_FINAL` shared change for `ui_window` (above).

## Open risks

- The window half is reached only through the debug states screen (state 8, a harness entry): no player path exists in
  the game for a VSDK window this round (new_assess / new_itemtrade are round 9).
- The pickup screen's scenarios open a harness-made bag (`bag N`), then follows the player's path.
- Check mode has not run in the game yet (Unknown until the game agent's `--rust-check` runs).
