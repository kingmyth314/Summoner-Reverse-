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
- The difftest's first run (21:10) found one porting error (below); the build lock was the wait for the rest.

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

## Results

(filled in at the end)

## What is still C++

Nothing of the lane: all 42 functions run the Rust under `--rust`. The C++ bodies stay as the reference (`cpp_*`, the owner's rule of
2026-12-17). The data the lane uses is C++'s (helper_b moves the editor's objects).
