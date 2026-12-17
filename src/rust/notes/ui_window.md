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
| End of the pre-port check (three non-matching functions read with both jump tables decoded; scope confirmed) | 06:55 |
| Rename windows and header; strict sweep of the two units 57 match, 0 lost; committed 9cb08a81 | 07:02 |
| Requests to the lead (screen trace) and the dual agent (step 4 struck) | 07:03 |
| Rust and glue written; first Rust build (rustc, the difftest crate) | about 07:10 |
| Difftest 0 differences (38,000 cases, after three fixes in the test's world) | 07:20 |
| Port committed (534e5dd5); plain x64 and `--config fixed` linked | 07:22 |
| Mutants 36 of 38, the two fixed (46f0b049, 07:30); 380,000-case difftest 0 differences | 07:30-07:40 |
| `--rust` linked (07:44), `--rust-check` linked (07:52); fault 4 moved (f25ede98, 07:45); both relinked and staged | 08:05 |
| Acceptance requested from the game agent; ui_window-state8-nav queued | 07:44-08:10 |
| End | see the final report |

(From `date`, `git log` and `R8\ui_window\progress.txt`; the lock log is in UTC.)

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
| Final sources (f25ede98 and later): difftest 380,000 cases; `--mutate draw`, `--mutate process` | **0 differences**; caught (608 and 1,607 differences) |
| `--rust` link (x64 experimental clang) | 259 units, unresolved 0, multiply defined 0, `.addr` written |
| `--rust-check` link | 259 units, unresolved 0, multiply defined 0 |

## Acceptance runs (Observed, game agent, 2026-12-17 08:10-08:11; R8\game\results\ui_window-*.txt)

Exes Sum-uiwin-rust2 / -rustcheck2 (f25ede98) against the game agent's settled (set) and plain (pl) references.

| Scenario | rs vs set: state trace / ScreenTrace (state + draws) / GrTrace | rc vs set | rc experimental.log |
|---|---|---|---|
| writer-pickup-bag (1,800 frames) | identical / identical / identical | state and screen identical; GrTrace frame 1 only | 0 differs; pickup_frame 443 compared of 458, handle_click 439 / 443, list_handle_click 4 / 5, update_scrollbar 3, mouse_in_panel 1,820 |
| ui_window-pickup-scroll (1,200) | identical / identical / identical | the same | 0 differs; thumb_height 70, update_scrollbar 70, frame 559 / 669, handle_click 499 / 504, page_up 1, page_down 1, scroll_up 2, scroll_down 14, drag_scrollbar 60, mouse_in_panel 2,672 |
| writer-states-loadgame (900) | identical / identical / identical | the same | 0 differs (the window's compared functions called on both sides; Rust calls in rs: draw 964, process 964, get_mask_pixel 964, is_hidden 80,736, is_disabled 105,076) |
| writer-window-arrows, -v2 (1,500) | identical / identical / identical | the same | 0 differs |
| writer-ui-state8-widgets-v2 (1,200) | identical / identical / identical | the same | 0 differs |
| ui_gadget-loadgame (1,200), ui_screens-menus | identical / identical / identical | the same | 0 differs |

The rc GrTrace difference is frame 1 alone in every scenario (the save's load: the check exe loads slower and draws a
different number of loading-screen frames; every later frame identical; the game agent's note, Inferred). Not called
in any run: `nav_up` .. `nav_right`, `get_flags` (as expected). **ui_window-state8-nav ran** (08:11, repeatable on two plain
runs, coverage vs plain identical) but reached no `nav_*` either: handle_arrow_key ran, so the arrows never got there
with a selection (Inferred: the focused list box's process eats them first, or no arrow reaches ui_process in state 8;
not investigated further). The four `nav_*` and `get_flags` stay class (b). **Planted faults (Observed, same results folder): all four caught** against the settled build:
- 1 (state, pickup), writer-pickup-bag copy: draw hash from frame 240 (569 frames), GrTrace frame 240, state trace from
  frame 470 (a different item taken); the screen state hash did not see it (no S4 part in these exes);
- 2 (state, window mouse_over), state8-widgets-v2 copy: state hash (the focused gadget part) in 312 frames, draw hash
  in 417, from frame 784; GrTrace 784; state trace from 891;
- 3 (draw, pickup): draw hash from frame 240 (458 frames), GrTrace 240; state hash and state trace identical;
- 4 (draw, window): draw hash from frame 300 (590 frames), GrTrace 300; state hash and state trace identical.

## Planted faults (for the acceptance runs)

A runtime key, not build defines (the brief's form): the precedent is ui_widgets' `[Debug] RustUiWidgetsFault`; one
`--rust` exe serves all four faults and no extra link is needed.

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

**Owed:** faults 1 and 2 are seen, until the lead applies the screen-trace change, only by the draw hash and the
state trace (fault 1) or the draw hash (fault 2: the hover highlight). The proof that the S4 and WN extensions see a
state fault is owed after the change is in an exe (Unknown until then).

## Requests

- **The lead (shared file `modern/screen_trace.cpp`)**: screen 4 in `st_screen_hash` / `st_screen_dump`, and a part for
  the VSDK window list (every window's flags, group, rectangle, hidden / disabled / refresh, bitmaps, and `selected` /
  `mouse_over` as list indexes), exact code in `R8\ui_window\screen_trace-request.txt` (line in `R8\lead\requests.md`).
- **The game agent**: the acceptance runs in `R8\game\requests.md`; the scenarios `ui_window-pickup-scroll` (ran 07:23, repeatable) and
  `ui_window-state8-nav` (queued 08:10: the mouse rests on a gadget so that `selected` is set, then the arrows: for the
  four `nav_*`; written without a run, `tools/repro/ui_window-state8-nav.txt`).
- **For the lead, not edited by me (shared files):** `docs/tools.md`: `[Debug] RustUiWindowFault=1..4`, the difftest
  `tools/rust-ui_window-difftest.mjs`, the scenarios `ui_window-pickup-scroll` and `ui_window-state8-nav`.
  `tools/check.mjs`' setting-name cross-check reads `exp_ini_int("Debug", "RustUiWindowFault")` as a read key like
  `RustUiWidgetsFault` (Inferred: that key is documented only in docs/tools.md).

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
- Check mode ran (above, 0 differs); expect `nav_up` ..
  `nav_right` and `get_flags` in the NOT CALLED part of the check report unless ui_window-state8-nav runs (get_flags
  needs a second window when one is created; no scenario has one).

## Appendix: the requested screen-trace change (R8\ui_window\screen_trace-request.txt)

```
ui_window (round 8, 2026-12-17): the exact change to src/decomp/modern/screen_trace.cpp (shared file; the lead applies it).

1. Includes and externs (near the other externs):
    #include "vsdk/ui/window.h"
    #include "summoner/interface/new_pickup.h"
    #include "summoner/interface/interface.h"      // ui_button_state (already included)
    #include "engine/objects/objects.h"           // container::num_items
    extern bool pickup_item_selected[16];
    extern int pickup_mouse_mode, pickup_pressed_button, pickup_hover_item, pickup_scroll_pos;
    extern int pickup_thumb_x, pickup_thumb_y, pickup_thumb_w, pickup_thumb_h;
    extern unsigned int pickup_flags;
    extern bool pickup_list_pressed, pickup_scrollbar_visible;
    extern ui_button_state pickup_buttons[9];          // screen_button is a typedef of ui_button_state
    extern container *pickup_container;

2. Helpers above st_screen_hash (the VSDK window list: every screen, non-empty only in the debug states screen 8):
    static int st_gadget_index(ui_window *w, ui_gadget *g)
    {
        if (!g) return -1;
        int i = 0;
        for (ui_gadget *p = w->gadgets.window_next; p && p != &w->gadgets && i < 512; p = p->window_next, i++)
            if (p == g) return i;
        return -2;   // not in the list
    }
    static void st_hash_windows(st_hasher &x)
    {
        int n = 0;
        for (ui_window *w = ui_window_sentinel.next; w && w != &ui_window_sentinel && n < 16; w = w->next, n++) {
            x.i(w->flags); x.i(w->group); x.i(w->x); x.i(w->y); x.i(w->w); x.i(w->h);
            x.i(w->hidden ? 1 : 0); x.i(w->disabled ? 1 : 0); x.i(w->refresh ? 1 : 0);
            x.i(w->mask_bm); x.i(w->background_bm);
            x.i(st_gadget_index(w, w->selected)); x.i(st_gadget_index(w, w->mouse_over));
        }
        x.i(n);
    }
    static void st_dump_windows(FILE *f, int frame)
    {
        int n = 0;
        for (ui_window *w = ui_window_sentinel.next; w && w != &ui_window_sentinel && n < 16; w = w->next, n++)
            fprintf(f, "D %d WN %d flags %x group %d rect %d,%d,%d,%d hid %d dis %d refresh %d mask %d bg %d sel %d over %d\n",
                    frame, n, w->flags, w->group, w->x, w->y, w->w, w->h, w->hidden ? 1 : 0, w->disabled ? 1 : 0,
                    w->refresh ? 1 : 0, w->mask_bm, w->background_bm, st_gadget_index(w, w->selected),
                    st_gadget_index(w, w->mouse_over));
    }
   Call st_hash_windows(x) at the end of st_hash() (after st_screen_hash(x)) and st_dump_windows(f, frame) at the end of
   st_dump(). (ui_window_sentinel is only valid after ui_init; before it, its next is NULL or itself: the loop's
   `w &&` test covers a zeroed sentinel.) Key names for screen-trace-diff: WN <i>.

3. In st_screen_hash:
    case 4:
        x.i(pickup_mouse_mode); x.i(pickup_pressed_button); x.i((int)pickup_flags); x.i(pickup_scroll_pos);
        x.i(pickup_hover_item); x.i(pickup_list_pressed ? 1 : 0); x.i(pickup_scrollbar_visible ? 1 : 0);
        x.i(pickup_thumb_x); x.i(pickup_thumb_y); x.i(pickup_thumb_w); x.i(pickup_thumb_h);
        x.i(pickup_container ? pickup_container->num_items : -1);
        x.bytes(pickup_item_selected, 16);
        st_hash_buttons(x, pickup_buttons, 9);
        break;
   In st_screen_dump:
    case 4: {
        char sel[17];
        for (int k = 0; k < 16; k++) sel[k] = pickup_item_selected[k] ? '1' : '0';
        sel[16] = 0;
        fprintf(f, "D %d S4 mode %d pressed %d flags %x scroll %d hover %d listp %d sb %d thumb %d,%d,%d,%d items %d sel %s\n",
                frame, pickup_mouse_mode, pickup_pressed_button, pickup_flags, pickup_scroll_pos, pickup_hover_item,
                pickup_list_pressed ? 1 : 0, pickup_scrollbar_visible ? 1 : 0, pickup_thumb_x, pickup_thumb_y,
                pickup_thumb_w, pickup_thumb_h, pickup_container ? pickup_container->num_items : -1, sel);
        st_dump_buttons(f, frame, 4, pickup_buttons, 9);
        break;
    }
   Left out on purpose: the container pointer itself and pickup_button_timer (a clock reading).```
