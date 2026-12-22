# listbox: round 13 notes (2026-12-21)

The module `listbox`, lane "listbox" of round 13, stage 2 ([round13-plan.md](round13-plan.md), [round13-lanes.md](round13-lanes.md)): the list box
unit `src/decomp/vsdk/unnamed_listbox_0x52ca60.cpp` (`ui_listbox`, `ui_listbox_entry`, `ui_listbox_text_entry`; 56 functions windowed in
stage 1).

Rust: `src/rust/pathfinding/src/listbox.rs`. Glue: `src/decomp/modern/rust_listbox.cpp`. Header: `src/decomp/include/engine/rust/listbox_rust.h`.
Difftest: `tools/rust-listbox-difftest.mjs` with `src/rust/pathfinding/src/listbox/difftest.cpp` and `difftest_root.rs`. RETIRE row
`listbox` (bodies only) in `tools/link-build.mjs`; the unit's 56 reference bodies are under `#ifndef RUST_LISTBOX_RETIRED`.

## The design

The widget lanes' design (ui_gadget.md, "The widget glue design"; [ui_widgets.md](ui_widgets.md)), unchanged:
- C++ owns every list box and entry object and the three vtables (`ui_listbox` 0x581e34, `ui_listbox_entry`, `ui_listbox_text_entry`); the
  public member definitions in the glue are the forwarders, and clang builds the vtables from the unchanged declarations, so the slots
  (`dtor`, `process`, `draw`, both `set_text`) point at them. All public names stay, so the load screen (state 8), the debug states screen,
  the editor and the two multiplayer screens call them as before.
- The Rust reads and writes the objects through `#[repr(C)]` mirrors of the x64 layout (`ui_listbox` 0x390, entry 0x58, text entry 0x158),
  asserted in listbox.rs and by `static_assert`s in the header.
- Every call out of the unit goes through a `listbox_cb_*` shim in the glue: the virtual calls (`is_disabled`, `send_event`, an entry's
  `set_text`), the gadget base's members (`ui_gadget::is_hidden`, `process`, `draw`, `dtor`, `init`, `get_screen_x/y`, `is_mouse_over`,
  `has_hotkey`, `set_focus`, `draw_sunken`), `ui_element::set_hidden/set_visible` on the scroll bars, the slider and button members, the
  timer, `key_to_ascii`, `tolower`, `trim_whitespace`, `_stricmp`, the 2D calls (written after `experimental/ui_shift.h`, so `gr_string`,
  `gr_bitmap` and `set_clip` are the widescreen wrappers, as in the unit), and the allocation and deletion of entries and scroll bars
  (`new ui_listbox_entry` / `ui_listbox_text_entry` / `ui_slider`, the MODERN_BUILD delete as the allocated type, the destructor's delete
  as the base). Calls between the module's own functions stay in Rust.
- The constructors' and the empty destructor's **bodies** are ported (the compiler-generated parts, the vtable stores and the members'
  constructors, stay in the glue's C++ constructor).

## Function ledger (56)

All 56 ported (Observed: the glue's 56 public names call `rs_listbox_*` in `--rust`). Check mode: **c** = compared (snapshot of the list
box, its scroll bars, every entry of its ring and the two line tables; Rust, restore, C++, compare), **t** = trace-only.

| Check | Functions |
|---|---|
| c (40) | the entry's `wrap_text` (t when a width callback is set: none is in the game), `line_top`, `line_bottom`, `line_at_y_with_spacing`, `line_at_y`, `line_at_y_or_none`, `set_font`, `set_text` (both); `layout_entry`, `get_view_width/height`, `get_content_width/height`, `is_entry_visible`, `is_entry_fully_visible`, `update_v/hscrollbar`, `recalc_content_size`, `entry_at`, `entry_above`, `entry_at_y`, `relayout_dirty`, `scroll_right/left`, `set_hscroll`, `set_vscroll`, `scroll_line_down/up`, `scroll_page_up/down`, `snap_scroll_top/bottom`, `select_entry`, `get_selected`, `clear_selection`, `set_sorted`, `select_by_data`, `select_by_text`, `find_by_text` |
| t (16) | `process`, `select_prev/next`, `select_page_up/down` (events to the window callback), `sync_scrollbars` (a button's click is read and cleared), `add_entry`, `remove_entry`, `clear`, `dtor`, `create`, the three constructors and the entry destructor (allocate, free, link), `draw` (GrTrace, GlTrace, PixTrace and the screen trace's draw hash) |

A list with more than 56 entries is trace-only for that call (the snapshot's 64 ranges); the report counts them ("long lists not compared").

## What the original does that the port keeps (no settle site)

- **F6202, more than 20 lines:** `wrap_text` writes past the two 20-element line tables. The Rust writes through the same pointers
  (`E_LINES_OVERRUN` counts it). The game's texts are short (save names, action names).
- **F6210 and the ring head:** `snap_scroll_bottom` at the end of the content, `scroll_page_up` at the last line, `remove_entry` on an empty
  list and `select_page_down` (F6208) read or select the ring head, whose `y`, `height`, `num_lines` the constructor never writes. Both
  sides read the same C++ object, so nothing differs between them and nothing is settled (`E_HEAD_READ` counts it). For the static list
  boxes the bytes are zero (`.bss`); for a heap list box they are what the allocator left (Inferred: `FillAlloc` would show it).
- **draw's 512-byte line buffer:** a line of 512 bytes or more overruns the original's stack. The Rust buffer is 1,024 bytes; a line of
  1,024 or more is clamped and counted (`E_DRAW_LINE_LONG`). Text entries hold at most 255 characters; only preallocated entries (the
  editor's? none found) could be longer (Inferred).
- A division by zero (a font height equal to `-line_spacing`) faults on both sides.

## Checks

### Difftest (class b)

`node tools/rust-listbox-difftest.mjs` (build lock). Random list box worlds: 0 to 13 entries laid out by the C++ first (so a layout again
gives the same sizes), all flag combinations, scroll bars with and without arrow buttons, a selection of none / an entry / the ring head, the
UI globals (mouse, wheel, focus); stand-ins answer from the content (font heights, string widths, `gr_font_fit_string`) or from a hash of
the case and the call's place. The world compared after each side: the list box, every entry, the scroll bars and buttons, the globals,
the line tables, the arena (allocation). Worlds where the C++ itself would dereference NULL in a page scroll (a stale content height) are
skipped, counted per function.

Results (Observed, 2026-12-21, seed 1): **112,000 cases (2,000 per function), 0 differences** (21:23, and again 21:46 after the
stand-in changes below). Skipped as unsafe for the C++: 47 to 62 of 2,000 for each of `process`, `select_page_up/down`, `scroll_page_up/down`.
Test faults found on the way, none in the port: the glue's allocation shims built the entries and scroll bars with the glue object's own
(renamed) vtables, so every allocating function differed in the vtable word (the four shims now come from the test, `-DLISTBOX_DIFFTEST`);
the gadget's screen position stand-in was unrelated to the list box, so clicks almost never landed on an entry; the colour sets were all zero,
so the text shadow was never drawn. Both fixed before the mutants' final run.

### Mutants

One or more deliberate one-line changes per function (61 in all, `--mutate all`, 11,200 cases each); each must be caught.
First run (21:36): 51 of 61 caught. Of the ten missed, five were equivalent mutants (Inferred from the code) (`line < 0` to `< 1` where line 0 returns 0 anyway;
`pos < 0` to `< 1` in set_hscroll; `y < 0` to `< 1` in select_page_up; add_entry's content-height subtraction, which remove_entry's
recalculation overwrites; clear's `set_vscroll(1)`, clamped to 0), one crashed the C++ (a `strcpy` past
find_by_text's 256 bytes), four were too rare (select_page_down's `- 1` to `- 2`, the double click on the selected entry, the shadow with zero colours, `te_set_text`'s
254-character edge). Replaced or the test widened; second run (21:46): 59 of 61 at 11,200 cases, and the last two (22:08; select_page_up's
`user_selected`, scroll_page_up's next-line top) at 112,000 cases: 1,202 and 12 differences. **61 of 61 caught.** The weakest: scroll_page_up's
`top + fh` (12 in 1,946 calls) and `is_entry_visible` (1 in 200).

### The sweep and the builds

- Strict sweep of the unit (`VC6_STRICT=1 vc6-sweep --only unnamed_listbox_0x52ca60 --check`, 21:36): 63 match, 6 differ (as before),
  **0 lost** (the unit gained only `#ifndef RUST_LISTBOX_RETIRED` lines).
- `link-build --config experimental --compiler clang --arch x64 --rust` (21:51-22:01): unresolved 0, multiply defined 0. (A first try at 21:39
  exited 1 after 18 s; its output was filtered away. Unknown why; the rerun from a clean queue linked.)

- `--rust-check` (22:21-22:27) and `--retire listbox` (23:05-23:12): unresolved 0, multiply defined 0. The retired exe keeps 2,306 bytes of the
  unit's .text (the 13 members nothing calls) and 2,948 of the glue (the shims and the one-jump forwarders); 0 aliases.

### Scenarios (class a)

The game agent's coverage (2026-12-21, `R13\game\results\listbox-COVERAGE.txt`): `ui_window-state8-nav`, `writer-2d-loadlist-fonts`,
`writer-states-loadgame`, `writer-ui-state8-widgets-v2`, `ui_gadget-loadgame` run 36 of the unit's 70 functions. No scenario reaches state 6
(`select_by_data`'s game caller). The rest are editor-only or multiplayer-only; the editor agent's scenarios run them on the `--rust` build.

## Planted faults (for the acceptance)

`[Debug] RustListboxFault=N` in the `--rust` exe (read at the first frame, logged as `rust listbox: PLANTED FAULT N`; set it only through a
scenario's `#ini` line): `1` a state fault (`recalc_content_size` adds a pixel between entries: the load screen's entries move down, the
content height and scroll positions change: state trace and draws); `2` a draw fault (the text shadow at x + 2: only the draw hash, GrTrace,
GlTrace and PixTrace see it).

## What is still C++, and why

- The four leftovers the lanes file gives this lane: `Character::Character`, `Character::~Character` (bodies `type = 0`),
  `obj::~obj` (empty) and the implicit `conversation_controller::~conversation_controller`. Not ported this round: they run as the
  start-up and exit code of the character pool and of `conversation_active`, and their windows need helper_b's start-up device and
  object_life's `OL_REF_*` device in units other modules own (living_entity.cpp: char_records; objects.cpp: objects and object_life).
  Stage 1 dropped all 180 exit destructors from the Rust plan (startup.md), so the two destructors may need no port at all (Inferred).
- The 13 members nothing calls (lanes file) and the static `listbox_delete_entry` (its Rust form is the shims `listbox_cb_delete_entry`
  / `listbox_cb_delete_base`).
- The ten small accessors of round 12: they go with the data half (lanes file).

## Times (Observed, from the clock, 2026-12-21)

- Start 20:41; reading until about 20:50; listbox.rs, the glue and the difftest 20:50-21:00.
- Difftest 0 differences 21:23 (after one test fault); first commit 9a02a796; mutants 21:36, 21:46 and 22:08; `--rust` linked 22:01 (times from the lock log). Most of the
  time went to the build lock's queue (each call waited 5 to 17 minutes).
