# console_saves: round 12 notes (2026-12-20)

Module `console_saves` of round 12 (`round12-plan.md`, lane 6): the console's machinery and the console commands that
stayed C++ in their units, the savegame file functions, the save slots and the automap labels, in Rust.

Files: `src/rust/pathfinding/src/console_saves.rs` (the Rust), `src/decomp/modern/rust_console_saves.cpp` (the glue),
`src/decomp/include/engine/rust/console_saves_rust.h` (declarations, console.cpp's statics), the rename windows in the
units (all under `RUST_CONSOLE_SAVES`), the accessor `console_saves_console_statics` at the end of `vsdk/console.cpp`,
`tools/rust-console_saves-difftest.mjs` with `src/rust/pathfinding/src/console_saves/difftest.cpp` and
`difftest_root.rs`.

## Times (Observed, from the clock, 2026-12-20)

| Step | Time |
|---|---|
| Start (base 7f28d2f8, briefs read) | 15:22 |
| End of the pre-port check (all 45 functions byte-match; step 4 struck) | 15:58 |
| Phase A (the console, 26 commands, level_create_world_effects) written, cargo check clean; committed a05464b1 | 16:00 / 16:22 |
| First difftest run without a difference (phase A, 100,000 cases) | 16:24 |
| Phase A mutants: 26 of 29 caught; the 3 misses were mutants that change nothing observable (replaced) | 16:36 |
| helper_a's devices merged (main 3f8141d0); the save functions, constructors, console_printf, cmd_print_to_file, cmd_sysinfo written | 16:38 / 16:47 |
| Strict sweep of the 16 units: 652 match, 0 lost | 17:11 |
| `--rust` link build: unresolved 0, multiply defined 0, .addr written | 17:19 |
| Full difftest (44 functions): 0 differences in 100,000 cases | 17:51 |
| `--retire console_saves` link: unresolved 0; no cpp_* of the module in the exe | 17:50 |
| All 44 mutants caught; acceptance requested (R12\game\requests.md) | 18:34 |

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

## The function ledger (45)

Coverage classes: (a) reached by a scenario (reach-r6.md / cpp-left.md "runs", or a scenario written for this round),
(b) the difftest with a per-function mutant caught, (c) unverified. "a?" = a scenario was requested from the writer
(`R12\writer\requests.md`) and its result is in the round's records, not here.

| Unit | Function | Form | Check build | Coverage |
|---|---|---|---|---|
| console | `process_command` | ported | compared (error jump compared) | a, b |
| console | `execute_command_line` | ported, split around the glue's setjmp | trace-only | a, b |
| console | `console_command::console_command` | ported (device 1, header base constructor) | trace-only (reference) | a (every start), b |
| console | `cmd_print_to_file` | ported (File, device 1) | trace-only | a, b |
| console | `console_printf` | ported (variadic, device 3) | the C++ (not counted) | a, b |
| console | `cmd_script` | ported | trace-only | a, b |
| cmdline | `CmdLineParam::CmdLineParam` | ported (device 1, header base constructor) | trace-only (reference) | a (every start), b |
| cmdline | `CmdLineParam::~CmdLineParam` | ported (device 1) | trace-only (reference) | a (exit), b |
| ai | `cmd_ai_state`, `cmd_pause_ai`, `cmd_ai_wander`, `cmd_ai_frame_update_rate`, `cmd_attack_point`, `cmd_offense_point` | ported | compared | a? (ai-console.txt), b |
| ai | `cmd_slowdown_scaler` | ported | compared | a, b |
| characterinfo | `cmd_levelchars` | ported | trace-only | a, b |
| combat | `cmd_bloodspots`, `cmd_death`, `cmd_Super_power` | ported | compared | a?, b |
| pathfinding | `cmd_precalc_vis_method` | ported | compared | a?, b |
| ai_move | `cmd_Turn_anims`, `cmd_turn_scaler` | ported | compared | a?, b |
| camera | `cmd_geom_avoid`, `cmd_mlook_sensitivity`, `cmd_zoom_limit` | ported | compared | a?, b |
| cutscene | `cmd_play_cutscene`, `cmd_play_and_load_cutscene` | ported (unused File left out) | trace-only | a, b |
| character_instance | `cmd_high_lod` | ported | compared | a?, b |
| gr_3d | `cmd_far_min`, `cmd_far_max`, `cmd_zmult`, `cmd_zmax` | ported | compared | a?, b |
| movement | `cmd_movement_vel_change` | ported | compared | a, b |
| os | `cmd_sysinfo` | ported (TextBuffer, device 1) | trace-only (the text holds the PC's speed) | a?, b |
| level_scripts | `savegame::read`, `savegame::write` | ported (File) | trace-only | a, b |
| level_scripts | `savegame::read_info`, `savegame::read_thumbnail_file` | ported (File) | compared (file read twice) | a (read_info), a? (thumbnail), b |
| level_scripts | `savegame_build_layout` | ported (TextFile) | trace-only | a, b |
| level_scripts | `savegame_alloc` | ported (unused TextFile constructed and destroyed) | trace-only | a (GameInit, every scenario); no mutant: it calls events_parse_table and level_parse_automap_table, whose loops never end on the difftest's stand-in TextFile |
| level_scripts | `savegame::savegame` | ported (device 1, FO_REF_SKIP) | trace-only (reference) | a (every start), b |
| level_scripts | `level_create_world_effects` | ported (unused File left out) | trace-only | a, b |
| new_saveload | `saveload_save_to_slot`, `saveload_delete_save` | ported (File) | trace-only | a?, b |
| worldmap_automap | `automap_labels_save` | ported (TextFile, two File) | trace-only | a?, b |

Counts: 45 ported, 0 left in C++, 0 not ported. Check build: 23 compared, 21 trace-only, 1 jumping straight to the C++
(`console_printf`).

**The scenarios that reach the 25 functions the lane listed as never reached** (Observed: the game agent's results in
`R12\scen-queue\*.result`, 2026-12-20 15:28-15:37, on the prep base 7f28d2f8, plain and settled, each repeatable): the
writer's round-12 scenarios and four older ones. So every "a?" above is class (a) once the acceptance runs them on
`--rust`:

| Scenario | Reaches |
|---|---|
| `ai-console` | cmd_ai_state, cmd_pause_ai, cmd_ai_wander, cmd_ai_frame_update_rate, cmd_attack_point, cmd_offense_point |
| `writer-console-combat` | cmd_bloodspots, cmd_death, cmd_Super_power |
| `writer-console-camera` | cmd_geom_avoid, cmd_mlook_sensitivity, cmd_zoom_limit |
| `writer-console-gr3d-args` | cmd_far_min, cmd_far_max, cmd_zmult, cmd_zmax, cmd_high_lod (and process_command's error paths) |
| `writer-console-charinst` | cmd_high_lod |
| `ai_move-turn-anims` | cmd_Turn_anims, cmd_turn_scaler |
| `visibility_states-precalc` | cmd_precalc_vis_method |
| `input_os-sysinfo` | cmd_sysinfo |
| `saveload-delete-yes` | saveload_delete_save, savegame::read_thumbnail_file |
| `writer-saveload-playmenu-v3` | saveload_save_to_slot, savegame::read_thumbnail_file |
| `writer-saves-automap-labels` | automap_labels_save |

## Check results (Observed, 2026-12-20)

- **Difftest** (`node tools/rust-console_saves-difftest.mjs`, through the build lock): **0 differences in 100,000 cases**
  over the 44 functions it calls (all but `savegame_alloc`), 17:51. Each case runs both sides on the same random world
  (the console's parse state and flags, string_buffer, every command's variable, savegame_state and the first 64 KB of
  its buffer, the save list, the automap labels, the command-line list, the objects under construction) with logging
  stand-ins for every call out (frame objects included: their constructions and destructions are logged too, so a
  missing or extra `File` shows), and compares the result, the error jump, the call log, the world and the file
  `cmd_levelchars` wrote.
- **Mutants** (`--mutate all`): one per function, 44. Phase A: 26 of 29 caught at first; the three misses changed
  nothing observable (a memmove length the next store overwrites, a line length of exactly 254, the value 30) and were
  replaced by mutants that do. Full run (8,000 cases each, 17:52-17:57): 40 of 44 caught; the four misses (cmd_script, cmd_attack_point: too rare at that count; console_command::console_command, console_printf: the mutant changed nothing observable) were replaced, and the four ran again at 30,000 cases each (18:29-18:34): **all caught** (46, 25, 410, 682 differences). So **44 of 44 caught**.
- **Strict sweep** of the 16 units (`VC6_STRICT=1 ... --only <the 16 units> --check src/decomp/vc6-matches.txt`):
  652 match, **0 lost** (17:11).
- **`cargo test --release`**: 266 passed (the module is `#![cfg(not(test))]`: it calls C names).
- **`--rust` link** (experimental clang x64): unresolved 0, multiply defined 0, `.addr` written (17:19).
- **`--retire console_saves` link**: unresolved 0, multiply defined 0; `llvm-nm` shows none of the module's `cpp_*`
  references nor its `*_cs_cpp` classes in the exe (17:50).

## Settle sites

None: no never-written read was found in the 45 functions (Inferred from reading each; the difftest's 0xAA-filled
constructor buffers show the constructors write the same bytes as the references).

## Traps found

- **llvm-objcopy --redefine-sym takes a glue object's own calls along.** The difftest renames the glue's public
  definitions so its own public names win; a shim in the same object that calls such a name (process_command,
  savegame::write) then reached the glue's renamed definition, i.e. the Rust, not the test's stand-in. Fixed by
  compiling the glue for the difftest with `CONSOLE_SAVES_DIFFTEST` (no public forwarders). Earlier difftests with
  shims calling their own module's public names may have the same blind spot (Inferred; not checked).
- `objcopy --weaken-symbol` is not supported for COFF (Observed): the stand-ins for unit functions come from compiling
  the units with the neighbour modules' defines (RUST_ENGINE_MISC, RUST_AI, RUST_CUTSCENE, RUST_LS_CORE ...), which turn
  those functions into cpp_ references and free their public names.
- A rename window cannot rename a constructor whose body declares pointers of its own class (CmdLineParam's
  `CmdLineParam *tail`): the class macro is undefined again right after the definition's head (cmdline.cpp). The strict
  sweep of the unit stays 0 lost with that form.
- The tokenizer's `token[128]` has no bound (engine_misc's get_token; the original's too), see step 3.

## What the lead must run

- The game agent's acceptance (`R12\game\requests.md`, "console_saves"): settled vs `--rust` and `--rust-check` on
  ai-console, writer-console-gr3d-args, writer-console-combat, writer-console-camera, writer-saveload-playmenu-v3 (with
  FileTrace), saveload-delete-yes (FileTrace), writer-saves-automap-labels (FileTrace), input_os-sysinfo; a save written
  by `--rust` loaded by settled and Sum-orig.exe; the two planted faults (`[Debug] RustConsoleSavesFault=1|2`).
- At the merge: `vsdk/console.h` and `vsdk/os/cmdline.h` gained a protected empty default constructor under
  `RUST_CONSOLE_SAVES` (allowed by the lead, 2026-12-20); `--retire console_saves` is a bodiesOnly row.

## Round 15 stage 2 (2026-12-23): the error exit without a longjmp

- In the retired build (`retired_console_saves`) `modern/rust_console_saves.cpp` is empty and `execute_command_line` is Rust
  (`rewire/console_saves.rs`). A longjmp over Rust frames is undefined behaviour there, so there is none: `process_command` sets
  `ARG_ERROR` where the C++ jumped and returns; the command that called it returns at once (`glue.rs`, `console_stop!();`, one after
  each `process_command` call, 66 sites in all modules); `rs_console_saves_ecl_run` then answers -1, as the setjmp branch did.
- `console_stop!()` is empty in every other build, so `--rust` and `--rust-check` keep the C runtime's setjmp and longjmp.
- **A new console command must have `console_stop!();` after each `process_command` call.** Without it the command goes on with an
  argument it did not get, where the original left the command.
- `console_error_jmp` stays as data (never written in the retired build): the globals image names it.
