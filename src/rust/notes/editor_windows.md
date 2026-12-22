# editor_windows: round 13 notes (2026-12-21)

The module `editor_windows`, lane 3 of round 13's function half ([round13-plan.md](round13-plan.md), [round13-lanes.md](round13-lanes.md),
section "editor_windows"): 42 functions, 5,683 instructions of `game/unnamed_script_editor_0x4de0b0.cpp`: `script_editor_create_ui` (2,504
instructions: every window and gadget of the editor and its 70 or so callbacks), the windows no other lane owns (ambient sound, door,
door lock / click object, creature, level item, the mode list), their 33 callbacks, the five `show_*` / `list_*` functions
`script_editor_handle_input` calls, and the two action lists.

Rust: `src/rust/pathfinding/src/editor_windows.rs`. Glue: `src/decomp/modern/rust_editor_windows.cpp`. Header (the stage 1 slot):
`src/decomp/include/engine/rust/editor_windows_rust.h`. Difftest: `tools/rust-editor_windows-difftest.mjs` with
`src/rust/pathfinding/src/editor_windows/difftest.cpp` and `difftest_root.rs`. Retire row: `editor_windows` in `tools/link-build.mjs`
(bodiesOnly; the 42 windows of the unit are inside `#ifndef RUST_EDITOR_WINDOWS_RETIRED`).

## Times (Observed, from the clock, 2026-12-21)

- Start 20:42 (base 9c0bf91c; `Sum.exe`, `hybrid-addrs.txt`, `third_party/jpeg6b` copied).
- The C++ read, the 64-bit layout probed (a throw-away program printing `offsetof` of every field the lane touches): 20:42-20:50.
- The Rust written, compiled alone with rustc: 20:58. Glue and difftest: 21:00-21:05.
- The difftest's first run (21:10) found one porting error (below). Then the test itself: its world was empty at first (COFF symbols have
  no sizes, so the size filter dropped every unit object; now the unit's whole `.bss` and `.data`), and three stand-ins answered
  non-deterministically or crashed (`trim_whitespace` left stack garbage, a selection without a text, the file list's head address).
- 22:15-22:22 the first full run, 420,000 cases, 0 differences; 22:22-23:00 the first 42 mutants (32 caught); inputs aimed per callback.
- 22:30: `%TEMP%\sw\env.sh` (the toolchain variables) was gone (not by me; `R13\lead\requests.md`); a copy of its values in the round
  folder (`R13\editor_windows\env.sh`).
- 22:50-23:30 the link builds (`--rust`, `--rust-check`, `--retire editor_windows`), the strict sweep, the second full run and mutants.
  Most of the time was the build lock's queue (three slots, eleven agents).

## The design

- **Data stays C++'s.** The Rust reaches every gadget, window and table by its plain C++ name (`extern "C" { static mut x: u8; }`, only the
  address is used) and reads or writes at the 64-bit offsets of the classes. The offsets were printed by a probe compiled with the game's
  flags and are asserted in the glue (`static_assert(__builtin_offsetof(...))`, `_WIN64` only), so a layout change stops the build.
  helper_b's editor data move (`--data editor_auto,editor_hand`) keeps the names, so the module works over either definition (Inferred).
- **Calls out of the module are the C++'s direct calls.** Members by their mangled names; the other lanes' functions and the list box
  through `editor_shared.rs`; the C runtime by its C name. Which member a call on a static object reaches was read in the compiled unit
  (llvm-objdump of `cpp_*` with relocations, 2026-12-21): a window's `set_disabled` / `set_enabled` are `ui_element`'s (ui_window is
  final), a gadget's are `ui_gadget`'s, `set_hidden` / `set_visible` are `ui_element`'s, `set_text` is the class's own (`ui_button`,
  `ui_static`, `ui_inputbox`). The one true virtual call, `obj::deinit` (slot 0) in the level item window's OK, goes through the vtable.
- **The callbacks `create_ui` stores are the public names** (the glue's), as the C++ stores them under `RUST_EDITOR_WINDOWS`
  (the unit's relocations point at the public names). Compared as addresses by the difftest's world (every byte of the gadgets).
- **`create_ui` keeps the C++'s order of stores** (callback, font, filter, justification), even where it makes no difference, so the
  difftest's world can be compared as bytes after each call. The C++ inlines `script_editor_clear_selection` and
  `script_editor_sync_cutscene_button`; the Rust calls them (the same calls, the same order).
- **The floating point** follows `-ffp-eval-method=double`: `scale = (float)level / info->level` divides by the int converted straight to
  double (as the compiled C++); the stats `(int)(max * scale + 0.5)` in double; the skill product rounded to float; the ambient delay
  `ms * (double)0.001f`; `d->lock = skill * (double)0.01f`; `(int)(lock * (double)100.0f)`. Truncations through `glue::cvtt` (x86's
  integer indefinite for NaN and out of range).
- **K220 (`%.1f` of a sound byte)** on x64: the byte goes zero-extended in a register, and `printf` reads those eight bytes as a double, a
  denormal, so the boxes show "0.0" (the 32-bit game showed garbage from the next stack slot). The Rust passes the same eight bytes
  (`byte as u64`); the difftest compares the strings.
- **`ui_checkbox::is_checked` returns the byte as it is** (D6601). The Rust tests the byte (`!= 0`) and, where the C++ passes the result on
  (`door_locked_cb`, `door_lock_give_checkbox_cb`: `set_visible(locked)`), passes the byte on unchanged.

## Pre-port check

- Every function is "exact" but `script_editor_fill_action_lists` ("likely"). Its jump tables in Sum.exe (0x4e6890 targets, 0x4e68b4 the
  byte map, read 2026-12-21) were compared with the C++'s `switch`: types 0-5, 0x12, 0x14, 0x18 latch Change with pick filter 2; 0x15,
  0x19 filter 1; 6 the locomotion anims (kind 2); 7 the category 8 moves (kind 3); 8 / 9 the `.mvf` / `.vfx` files (kinds 4, 5); 0xd the
  death move or the category 8 moves (kind 9); 0x1d, 0x1f the item types (kind 10); every other type only the focus. The same as the C++
  (Observed). No C++ change.
- **Undefined behaviour kept from the C++ (none settled, none new):** `show_level_item`'s 8-byte buffer for "%d" of a count (the Rust's
  buffer has room; a count of eight digits or more writes past the C++'s); `show_door_lock` and `door_lock_ok_cb` read the record at NULL for
  an object without an `lc_entries` record (script_editor_handle_input adds one first); `list_door_sounds` with a door sound name without a
  backslash passes the pointer 1 (`strchr(...) + 1`); the list box callbacks read the selection without a NULL test. The Rust does the same
  arithmetic in each case.
- **No never-written read** in the lane (the locals are all written before use; Inferred from the code).

## Checks

### The difftest (Observed)

`node tools/rust-editor_windows-difftest.mjs`: the C++ body and the Rust on the same random world, every call into other C++ logged with
its arguments and string contents, the world compared byte for byte afterwards: the unit's whole `.bss` and `.data` (every gadget, window,
list box and table of the editor), the other units' data the lane reads (defined in the test), and the fakes and pools the stand-ins answer
from. The stand-ins answer from a hash of the case and the call's place. Result: see "Results" below.

Found by it:
- **A porting error, fixed before any game run:** the main bar's name box is the only input box created with flags 2
  (`script_editor_name_inputbox.create(..., 0xa, 2, false)`); the Rust's helper passed 0 (case 1, the log's 271st word).

### --rust-check

Only `script_editor_decimal_filter_cb` is compared there (it reads only its arguments). The other 41 build windows (ui_window::init links
the window into the window list: a second run links it twice), change gadgets, the level's tables or a character, or call C++ that does,
so neither side can run twice on one state: in the check build they run the C++ alone, counted (`RG_TRACE_ONLY`). They are checked by the
difftest and by the editor scenarios on the `--rust` build.

### Scenarios

Only the editor agent runs the editor (`editor-test`). Requested: every editor scenario on this lane's commit, settled against `--rust`
(`R13\editor\requests.md`). Every editor scenario opens the main bar and calls `create_ui`; the door, door lock, creature, level item,
ambient and mode windows and their callbacks are opened by editor-door-1..3, editor-objects, editor-masad, editor-actions-1..3,
editor-cancel (the Cancel buttons, the type-ahead boxes).

## Results (Observed, 2026-12-21)

| Check | Result |
|---|---|
| difftest, 420,000 cases (10,000 per function), seed 1 | 0 differences (twice: before and after the inputs were aimed) |
| mutants, one per function (42,000 cases each) | 42 of 42 caught: 40 in the full run; two of the first table were equivalent mutants (`n > 999` for `n > 1000` and `level < 1` for `level < 0` give the same result), replaced by `n = 1001` and `level = 1`: caught, 1 and 5 of 1,000 calls (23:40) |
| `--rust` link build | unresolved 0, multiply defined 0 (`.addr` written) |
| `--rust-check` link build | unresolved 0, multiply defined 0 |
| `--retire editor_windows` link build | unresolved 0, multiply defined 0; `llvm-nm`: no `cpp_*` symbol of the lane (the four left are editor_world's and editor_files') |
| strict sweep of the unit (`VC6_STRICT=1 --only game/unnamed_script_editor_0x4de0b0`) | 109 match, 109 in vc6-matches.txt, 0 lost |

The weakest mutants (fewest of 1,000 calls caught) after the inputs were aimed: `door_skill_cb` 1 (only a typed number above 1000), `door_item_cb` 4 (Tab with event 0x14),
`creature_ok` 7, `level_item_count_cb` 7, `level_item_ok` 8, `door_sound_inputbox_cb` 9, `ambient_field_cb` 10.

## What is still C++

Nothing of the lane: all 42 functions run the Rust under `--rust`. The C++ bodies stay as the reference (`cpp_*`, the owner's rule of
2026-12-17). The data the lane uses is C++'s (helper_b moves the editor's objects).

## Planted faults (acceptance only)

`[Debug] RustEditorWindowsFault` (read by the glue at the first frame into `rs_editor_windows_fault`; 0 in every normal run; the C++ has
none):
- **1 (easy):** `create_ui` labels the ambient window's OK button "Ok" instead of "OK". Seen by the screen trace's draw hash once the
  ambient window is open (editor-masad opens it; Inferred).
- **2 (hard):** the door window's roll-off boxes keep at least 0.2 instead of 0.1. Seen only when a roll-off below 0.2 is typed into a door
  window and saved (the level table's door sound byte; the boxes' text in the screen trace). No scenario of stage 1 types one (Inferred):
  the editor agent was asked for one.

## What the lead must run

- `node tools/rust-editor_windows-difftest.mjs` and `--mutate all` (through the build lock; about 4 minutes, and about 35 with the mutants).
- The editor scenarios on this commit, settled against `--rust` (requested from the editor agent), and the game agent's acceptance.
- Merge note: the RETIRE row `editor_windows` is appended after `console_saves` in `tools/link-build.mjs` (helper_a owns the file: a one-line
  row, as the round 12 porters added theirs); the unit's 42 windows are wrapped in `#ifndef RUST_EDITOR_WINDOWS_RETIRED`, next to helper_a's
  data guards in the same file (different lines).
