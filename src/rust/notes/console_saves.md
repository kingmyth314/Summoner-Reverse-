# console_saves: round 12 notes (2026-12-20)

Module `console_saves` of round 12 (`round12-plan.md`, lane 6): the console's machinery and the console commands that
stayed C++ in their units, the savegame file functions, the save slots and the automap labels, in Rust.

Files: `src/rust/pathfinding/src/console_saves.rs` (the Rust), `src/decomp/modern/rust_console_saves.cpp` (the glue),
`src/decomp/include/engine/rust/console_saves_rust.h` (declarations, console.cpp's statics), the rename windows in the
units (all under `RUST_CONSOLE_SAVES`), the accessor `console_saves_console_statics` at the end of `vsdk/console.cpp`,
`tools/rust-console_saves-difftest.mjs` with `src/rust/pathfinding/src/console_saves/difftest.cpp` and
`difftest_root.rs`.

STATUS: in progress (see the ledger).

## Times (Observed, from the clock, 2026-12-20)

| Step | Time |
|---|---|
| Start (base 7f28d2f8, briefs read) | 15:22 |
| End of the pre-port check (all 45 functions byte-match; step 4 struck) | 15:58 |
| Phase A (the console, 26 commands, level_create_world_effects) written, cargo check clean; committed a05464b1 | 16:00 / 16:22 |
| First difftest run that completed | 16:55 |

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-20).** The lane (`R12\lanes12.md`, "console_saves") lists 45 functions in 16
units (the lane's header said 46; the table has 45 rows). In `src/decomp/vc6-matches.txt` **all 45 match** (checked by
address, including `console_command::console_command` 0x50a180, `savegame::savegame` 0x4cfb80 and the two
`CmdLineParam` members 0x53e3e0 / 0x53e450). None is `likely` or `unsure`.

**Step 2, reading against the disassembly.** Every function byte-matches, so its constants, branches, call targets
and x87 order are the original's by construction. What the byte match does not settle is the 64-bit build's form,
which the difftest checks against clang's own compile of the C++: `process_command`'s `MODERN_BUILD` branch (the debug
trace prints the int with `%d`, not the original's `%f`), the float status lines (`%f` / `%.3f` of a float widened to
double), `(float)atof(...)`. Float operations: only `process_command` (atof, a store), the float commands (a store),
`cmd_zoom_limit` (a compare with 1.0f) and `automap_labels_save` (`%f` of two floats); no order question.

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour:**
- `get_token` (engine_misc's, round 7) has no bound on `token[128]`: a word or a quoted string of 128 characters or more
  overruns it, in the original too (a console line may be 254 characters). The difftest keeps its lines below that
  (Observed: its first runs crashed there in the C++ side). Not this module's code; not a game bug claim (no console in
  the PC build: only `.vcs` scripts and `[ConsoleKeys]` reach it).
- `execute_command_line` calls `Console_commands[i]->callback` without a NULL test: every registered command has one
  (the constructor stores the pointer it is given; the four "" descriptions are not callbacks). The Rust skips a NULL
  callback instead of crashing (never reached; Inferred from the 149 static instances, none with a NULL function).
- `cmd_levelchars` indexes its 0xe2 counters by species without a test (no species is larger; Inferred from
  `species_table`); the Rust does the same unchecked index.

**Step 4 (dual calls against the original): struck.** Every function of the module byte-matches Sum.exe, so the C++
reference is the original's code; a dual call would compare the original with itself. Nothing was sent to
`R12\dual\requests.md`.

**The scope ledger:** the lane's 45 functions are all "to port"; none is out of scope.

## Devices

- `execute_command_line`'s `setjmp` stays in the glue (Rust cannot return twice): `rs_console_saves_ecl_begin` is the
  part before it, the glue's `setjmp(console_error_jmp)`, `rs_console_saves_ecl_run` the rest. `process_command`'s
  error exit calls the glue's `console_saves_cb_error_jump` (the CRT `longjmp`), which unwinds Rust frames that own
  nothing to drop (the same as the Rust commands of earlier rounds calling `process_command`, since round 3).
- console.cpp's file statics (the tokenizer state and `console_error_jmp`) stay there; `console_saves_console_statics`
  (under the define, at the end of the unit) hands their addresses to the glue and the Rust, as engine_misc's
  accessor of round 7 does. `console_saves_get_token` / `console_saves_set_command_line` call the tokenizer under C
  names (engine_misc's public names with `RUST_ENGINE_MISC`, the unit's statics without).
- The unused `File` locals of `cmd_play_cutscene`, `cmd_play_and_load_cutscene` and `level_create_world_effects` are
  left out of the Rust: `File::File` only clears the object's own fields and `~File` closes nothing when `slot` is -1
  (Observed in `vsdk/unnamed_vfile_0x5128b0.cpp`), so they have no effect outside the frame.
- helper_a's frame objects (device 1: `file_objects_File_ctor` ...) and variadic jump (device 3): the save functions,
  `cmd_print_to_file`, `cmd_sysinfo`, `console_printf` (pending the device on main).

## Check mode

- compared (Rust first on a snapshot, written back, then the C++; the game keeps the C++'s): `process_command` and the
  20 commands that write only the console's parse state and their own variable. Each side runs under its own `setjmp`
  in `console_error_jmp` (saved and written back), so an argument error compares too: whether each side jumped is
  compared, and when the C++ jumped the glue repeats the jump to the caller's `setjmp`.
- trace-only: `execute_command_line` (it runs any command), `cmd_script` (runs a script), `cmd_levelchars` (appends to a
  file), the two cutscene commands, `level_create_world_effects` (creates effects).
