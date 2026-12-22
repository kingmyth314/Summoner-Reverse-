# editor_files: round 13 notes (2026-12-21)

Module `editor_files` of round 13 (`round13-plan.md`, `round13-lanes.md` section "editor_files"): the script editor's file
writers (the level script, the level table, `level_items.tbl`), Save and Load and their windows, `remove_nav`, the dialogs that
change scripts (new action, the action window, the parameter window, `script_create`, up / down / delete, the cutscene script
button, `script_action_format`, `script_editor_store_string`) and the message boxes of `game/unnamed_editor_dialogs_0x430bc0.cpp`.
54 functions, 4,950 instructions.

Files: `src/rust/pathfinding/src/editor_files.rs` (the Rust), `src/decomp/modern/rust_editor_files.cpp` (the glue, with the
64-bit layout asserts), `src/decomp/include/engine/rust/editor_files_rust.h` (the reference bodies' and the Rust's declarations),
the rename windows in the two units (stage 1) and `RUST_EDITOR_FILES_RETIRED` around them, `tools/rust-editor_files-difftest.mjs`
with `src/rust/pathfinding/src/editor_files/difftest.cpp` and `difftest_root.rs`, the RETIRE row `editor_files` in
`tools/link-build.mjs`.

## Times (Observed, from the clock, 2026-12-21)

| Step | Time |
|---|---|
| Start (base 9c0bf91c, briefs and notes read) | 20:41 |
| The C++ read, the 64-bit offsets probed (a clang compile of the headers), the call lists of the clang object read | 21:00 |
| The 54 functions in Rust, the glue, cargo check clean; committed 6ab3117d | 21:05 |
| `--rust` link (6ab3117d): unresolved 0, multiply defined 0, `.addr` written | 21:13 |
| The difftest's first build (it crashed in the C++ side: a stand-in's input); the C++ fix of `script_editor_delete_selected_action` (de0af158) | 21:23 / 21:26 |
| The RETIRE row and the retired-body windows (fc114375); editor runs requested from the editor agent | 21:29 / 21:33 |
| Strict sweep of the two units: 113 matched, 0 lost | 21:51 |
| The difftest's stand-in and arena artefacts fixed (frame addresses, arena padding, the crash recovery) | 21:40 to 22:27 |
| `--rust-check` link: unresolved 0 | 22:15 |
| Difftest 10,800 cases: 10,218 calls, 0 differences | 22:28 |
| `--retire editor_files` link: unresolved 0; difftest 54,000 cases (seed 1) and 108,000 cases (seeds 2, 3): 0 differences | 22:32 / 22:35 |
| Mutants, first pass (100 calls each): 47 of 54 caught; the 7 misses were inputs the made-up world never produced | 23:00 |
| The world widened (the callbacks' own gadgets and events, more species, navpoint names, character types); mutants: 54 of 54 caught | 23:08 / 23:13 |
| Final difftest, seeds 1 to 3, 108,000 cases each: 0 differences | 23:16 |

## How the Rust is written

Statement for statement from the C++ bodies, with the calls the clang compile of that C++ makes in the same order. The call order was
read from the unit's object (`llvm-objdump -d -r` of `game_unnamed_script_editor_0x4de0b0.obj` of the merged round 12 `--rust`
build): every function's list of call targets and data references, which the Rust follows.

- **Calls out of the unit, and the lane's own calls of each other,** go to the public C++ names (mangled `link_name`s, or
  `crate::editor_shared` for the lanes' functions), as the C++ does: a nested call reaches the glue, so `--rust` runs the Rust and
  `--rust-check` the C++, and every stored callback (the dialog buttons' `editor_dialog_handle_event`, `file_find_files`' filter
  `script_editor_list_scripts_filter_cb`) is the same address in both builds.
- **The C runtime** (`sprintf`, `strcpy`, `strcat`, `strcmp`, `_stricmp`, `_strnicmp`, `strstr`, `atoi`, `qsort`) is called
  directly, as the C++ does: every number is formatted by the same `printf` core. Float arguments are passed as the C++ passes
  them under `-ffp-eval-method=double`: the door sound volume `params[0] * (1.0f / 255.0f)` and the ambient delay `delay * 0.001f`
  as double products of the widened float constant (checked against clang's output: a `cvtsi2sd` and a `mulsd` of the widened
  constant, and a test program printing both forms with `%a`).
- **The data** is the C++'s, reached by plain names (the editor's globals, the script and navpoint tables, the level's tables).
  The 64-bit offsets come from a probe compiled with the game's headers and flags, and are asserted in the glue (`EF_OFF`,
  `EF_SIZE`); two fields are 32-bit pointers (`script_action::text`, `door_info::key`: `PTR32`).
- **Frame objects** (`File`, `TextFile`, a `file_find_list`) are constructed and destroyed through their public constructors
  and destructors (devices.md, device 1), in the C++'s order on every return path (`script_save_files`: three `File`s and the
  level block's fourth).
- **`new` and `delete`:** `operator new` and the public constructors directly (`new ui_window`, `new ui_static`, `new ui_button`,
  `new editor_dialog`); the three deletes whose destructors are inline in the dialogs' unit (`delete window / static / button`)
  through the glue's shims `editor_files_cb_delete_*`. `ui_listbox_entry::set_text` is virtual (slot 0): the Rust calls it through
  the entry's table, as the C++ does.
- **The original's bugs are kept** (each has its comment in the Rust): the third dialog button calls `callbacks[1]`;
  `script_editor_default_action_navpoint` reads the type through a NULL pointer when a cutscene script has no navpoint and the level
  has one (an access violation in both); `script_editor_show_script_dialog` writes through `strstr`'s NULL for a cutscene table
  name without `_cscript.tbl`; `script_editor_apply_action_params` kind 9 dereferences a NULL move; `script_write_level_script`
  counts inactive serpent parts that its second pass skips (the last name slot keeps what the pool held: the same bytes in both
  builds, since the Rust uses the same pool); C221's endless copy loop of `script_write_level_table`; the `+Trigger:` line's own
  `"\n"`; the deleted emptied cutscene script that removes nothing and still lowers `script_object_count`.
- **The round 12 fixes are in the Rust:** the qsort element is a pointer (8 bytes), and `script_write_navpoint` adds `0.0f` to the
  position and the nine orientation values before they are formatted (`-0.000000`).

## Never-written reads (settled under `RUST_EDITOR_FILES || SETTLE_UNINIT`, counted in the Rust's event slots)

1. `editor_dialog_show`: with an empty text `gr_split_str` gives no line and `buf` is measured and shown unwritten. Settled to "".
   No caller passes an empty text (Inferred: every text is a `sprintf` of a non-empty format).
2. `script_action_format`: a type above 0x20 leaves `buf` unwritten (`default: break`). Settled to "". No parser stores such a type
   (the C++'s comment, Inferred).

## A decompilation-level difference of the 64-bit build, fixed in the C++ (de0af158, made layout-independent in a2eb5a69)

`script_editor_delete_selected_action` computes the index of an emptied script as `script_editor_cur_script - script_objects + 1`.
For a `cutscene_script_objects` record that is a pointer difference across two arrays.
- **Sum.exe** divides the byte difference with truncation (`imul 0x60606061; sar 9` at 0x4e7d59, **Observed** in the disassembly). Its layout puts
  `cutscene_script_objects` (0x2573f68) 0x7dd38 bytes (378.9 records of 0x550) above `script_objects` (0x24f6230), so a cutscene record k gets
  index 378 + k and the loop starts at 379 + k, past any `script_object_count` (at most 200): **nothing moves**, the count still drops (the
  documented game bug). **Inferred** from the addresses and the code; not run.
- **Clang** (64-bit) makes the pointer difference an exact division (`sar 3; imul 0x0fedcba987654321`, **Observed** in the unit's object): for
  a record that is no whole number of records away it gives a wild index, and the loop then moved records from wild addresses.
- **The fix, first form (de0af158):** Sum.exe's truncating division. It gave Sum.exe's outcome only while `cutscene_script_objects` lay above
  `script_objects`, which round 13's data step changes (both move to Rust; the lead, 2026-12-21 23:25).
- **The fix, final form (a2eb5a69), MODERN_BUILD only (the VC6 source is unchanged):** the outcome is coded. A record inside `script_objects`
  (`script_objects <= p < script_objects + 200`) is removed as in the original; any other record moves nothing. The Rust does the same. The
  difftest now empties a script half the time in the delete cases, a `script_objects` record or a cutscene record; a mutant that narrows the
  inside test is caught.
- **Checked (Observed, 2026-12-21, 23:55):** this branch merged with helper_a's 5ef9a51a (all 12 data groups on by default: 24 `RUST_DATA_*`
  defines, the editor's and the levels' included) links with `--rust`: unresolved 0, multiply defined 0. On that merge: strict sweep of the two
  units 113 matched, 0 lost; difftest 108,000 cases, 102,078 calls, 0 differences; both mutants of the function caught (71 and 12 differences in
  119 calls). (A first try at 23:35 failed: the disk was full, rustc "No space left on device"; reported to the lead.)

## The lost `#Objects` records of a saved cutscene script (editor-trial.md, stage 1)

Read in the code (**Inferred**), and the one value it rests on **Observed** by the editor agent (2026-12-21, R13\editor\progress.txt): on
Sum-orig.exe after `pt-01` was loaded from the main menu, Joseph's `start_navpoint` (Character +0x34) is 0.
- `script_write_objects` writes nothing for a character whose `start_navpoint` is NULL (`if (np == NULL) return false;` before
  any line), even when a cutscene script object belongs to it.
- A party member's `start_navpoint` is set only by `Character::place_at_party_start` (living_entity.cpp), which `gameplay.cpp`
  calls on a level entry **without** a loaded save (`if (!loaded_save) ... place_at_party_start(slot)`) and
  `script_place_party_at_starts`; the `Character` constructor clears it (objects.cpp) and no savegame code writes it (searched:
  every `start_navpoint =` in the source). So after loading a save Joseph has no start navpoint (**Observed**, above), and Save drops
  his `+No create` record with all its actions. That is the stage 1 run (`pt-01-masad-after-barbarian.sav`, loaded from the main
  menu): Joseph's record and the actions added to him were missing in both exes.
- The barbarian's record: `script_parse_objects`' `+No create` binds only a character found in `living_list` (alive) or the
  party; a record whose character is dead is skipped at Load (no cutscene script object, so `script_write_objects` returns false
  for it). In the stage 1 file of `editor-cutscene` (R13\editor\o\editor-cutscene-s-180021) the barbarian's record was written,
  so it was alive there.
- Not a decompilation error: the same code in Sum.exe (both exes lost the records alike). No C++ change.

## Check mode

- compared (Rust, then the C++; results compared): `qsort_cmp_strptr` (the sign), `script_character_uses_navpoint`,
  `script_editor_default_action_navpoint` (the pointer), `script_editor_action_type_allowed` (not for play .mvf / play effect,
  which list a folder: `file_find_files` allocates nodes), `script_action_format` (the two strings; the Rust writes into buffers of
  the glue's). They read only the world and call pure queries.
- trace-only (the C++ runs, counted): the other 49. They write files, build or destroy windows, change the scripts and the action
  list, or call modules that do. They are checked by the difftest and the editor scenarios.

## The difftest (tools/rust-editor_files-difftest.mjs)

The script editor's unit is compiled with `RUST_EDITOR_FILES`, `RUST_EDITOR_WINDOWS` and `RUST_EDITOR_WORLD`, so every lane's body
is `cpp_<name>` and every public name the lane calls is a stand-in of the test (the other lanes' functions, the gadgets' members,
`File`, `TextFile`, `operator new` ...). A stand-in logs its call and arguments (strings by content, pointers by what they point at:
the world arena, the allocation arena, a frame object's construction index, or a global) and answers from a hash of the case and
the call's place. `File::write_line` logs every line, so the written files are compared line by line. The world (characters,
script objects, navpoints, doors, clicks, ambients, level items, the list boxes' entry rings, the dialog list) is built in an arena
below 4 GB; the allocation arena is reset before each side, so both sides get the same addresses. After each side the log, the
result and the world ranges are kept and compared. Inputs that make the original crash (above) are kept out.

## Results (Observed, 2026-12-21)

- **Links:** `--rust`, `--rust-check` and `--retire editor_files`: unresolved 0, multiply defined 0, each with its `.addr`. The retired exe has
  no `cpp_` body of the module and 61 `rs_editor_files_*` symbols (`llvm-nm`).
- **Strict sweep** (`VC6_STRICT=1 vc6-sweep --only` the two units): 113 matched, 0 lost (the settle sites, the MODERN_BUILD fix and the retire windows
  change no VC6 byte).
- **Difftest** (the final world, 23:16): seeds 1, 2, 3, 108,000 cases each: 102,078, 102,181 and 102,122 calls, 0 differences. Each function
  gets about 2,000 calls (the action dialogs that need a selected action line 900 to 1,000). Cases where both sides crash (the original's NULL
  move of `apply_action_params` kinds 3 / 9 and its line update without a selected line, reached through `script_editor_action_window_cb`, whose
  own gadget and events the world now prefers): about 300 per seed, counted apart, never a difference. The earlier world (before 23:08) gave the
  same: 54,000 + 2 x 108,000 cases, 0 differences.
- **Mutants** (`--mutate all`, one deliberate change per function in the C++ reference, 54): all 54 caught, 53 at 200 calls each and
  `script_editor_action_type_allowed` (mount anim at species 0x5a) at 1,000. The first pass (100 calls each, the first world) missed 7, each an input
  the world never made (a callback's own button id, species 0x5a, a `$npx` name, a type 6 character, a parameter type for Edit); none was a Rust
  difference.
- **The editor scenarios** (the editor agent, fc114375, 2026-12-21 23:04 to 23:17, R13\editor\results\editor_files-fc114375.txt): the 13
  editor scenarios on settled and `--rust`: **every file byte-identical** (4 or 5 per scenario: the script, the level table, level_items.tbl, the
  .bak, the cutscene script). Traces: editor-town and editor-console identical; in the other 11 only GrTrace differs, and it differs settled
  against settled too (a line vertex's flags never written, editor_world's draw_marker: the editor agent's 21:50 note), plus one pixel cell of
  editor-door-2 marked AGAIN (to be run again). `--rust-check` and the planted faults were queued then.
- **What the difftest does not show:** the C++ functions of other modules behind the stand-ins (the real list box, `File`, `TextFile`, the
  gadgets) and the files as the game writes them: the editor scenarios do (requested, R13\editor\requests.md "editor_files fc114375"). The
  commits after fc114375 change only the difftest, notes and docs.

## What is still C++

Nothing of the lane: all 54 functions are Rust under `--rust`. The editor's data (the gadgets, the script editor's globals, the dialog list and
colours) is still defined in C++ (the data step of the same lanes; helper_b's start-up device `RUST_INIT_SCRIPT_EDITOR` and helper_a's data group
`editor`). The three `delete`s of the dialogs (`editor_files_cb_delete_*`) are C++ shims because the destructors of `ui_static` and `ui_button`
are inline in the dialogs' unit (round 15: the glue).
