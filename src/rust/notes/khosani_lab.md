# khosani_lab: the level script of the Khosani laboratory (round 1, 2026-12-13)

**Summary (2026-12-13):** `game/level_script_khosani_lab.cpp` (1,017 code lines, Sum.exe 0x4f77c0-0x4f9e4b) is in
Rust as `src/rust/pathfinding/src/khosani_lab.rs`, behind `--rust` / `--rust-check`. It is the first level script
ported. 45 of its 47 functions are ported; the 2 left are the timer's static initialiser pair. The pre-port check found
no behavioural error in the C++, so there is no C++ fix commit. The part with real logic, the flipper puzzle's beam
path (19 functions), is compared in check mode at its 3 entries. The other 26 functions (the hooks, rooms, triggers,
cutscenes, doors, XP) are trace-only. Outside the game (Observed):
- the check wrapper found **0 differences in 300,000 compared calls** on random boards; the f32 negative control gave
  5,608 differences in 20,000;
- a mock-based trace test of the 26 trace-only functions (C++ against Rust, every world call logged with its
  arguments) found **0 differences in 140,000 cases** (5.96 million logged calls); two hand-made mutants gave 1,063 and
  151 differences.

Nothing was run in the game: another agent had it this round.

The lead's count of 48 functions is the 45 ported and the 2 initialiser thunks, plus the separate `likely` tag on
0x4f77fa, which is the tail of 0x4f77e0, not a function.

## Times (Observed, from `date`)

| Step | Clock |
|---|---|
| Start (brief read) | 11:59:37 |
| End of the pre-port check | about 12:04 (trace_beam read against the asm; the rest byte-matches) |
| First build of the Rust (`--rust` and `--rust-check`, in parallel) | started 12:14:11, both done 12:16:07, unresolved 0 on the first try |
| Difftest: first 0-difference run (20,000 cases) | about 12:19 |
| First commit (fixed build, sweep and check.mjs green at 12:23; notes) | about 12:27 |
| Review follow-up: the dispatch read in the code, the trace test, corrected counts, builds and checks rerun | 12:28 to about 12:50 |

Builds (Observed, with the four other agents building at the same time): plain x64 1 min 59 s; `--rust` and
`--rust-check` side by side 1 min 56 s each.

## Pre-port check (rust-port.md "Before porting a module", steps 1-3 and 5)

**Open functions (Observed, 2026-12-13):**
- Tagged `likely`: 0x4f77fa (`ls_khosanilab_puzzle_update__trace`) and 0x4f7b50 (`ls_khosanilab_puzzle_trace_beam`).
  0x4f77fa is not a function of its own: it is the tail of 0x4f77e0 (Ghidra starts a function after the first `ret`).
  0x4f77e0 byte-matches (`vc6-matches.txt`), so that tail is exact.
- Not byte-matching: only 0x4f7b50 `trace_beam` (`differs`; 44 of the unit's 45 sweep entries match).
- `unsure`: none.

**trace_beam read against the disassembly (`tools/asm.mjs fn 0x4f7b50`, Observed):** every call's arguments were
mapped to their stack slots: a = +0x50, b = +0x30, c = +0x48, fb = +0x40, fc = +0x38, cur = +0x10, next = +0x18,
to = +0x20, from = +0x28, dir = argument slot +0x60, back_dir = start's argument slot +0x5c, start in EDI, state in
ESI, start_dir in EBP, first in BL. Read that way, the order of the four cases is the same as the C++'s, and so are
the cell sums, choose_turn's kinds 0-3, the corner function of each case, the emit_segment pairs, reflect_dir's inputs
(a, c, c for back_dir, -b) and the three exit tests. One more check: the dead end goes back to the loop head without
`cur = next`, and the two turns go through `turn_dirs; from = to; cur = next`, in the C++ and in the binary alike. The
remaining difference is DECISIONS.md D14107 / D26903's: which copy of the shared tail the compiler keeps. That is
register allocation and code layout, not behaviour. **No behavioural difference, so no C++ fix.**

**Undefined behaviour of the original (Observed in the code), and what the Rust builds do:**
1. `ls_khosanilab_use`: when `sscanf(name, "puzzle-flippers%02d", &flipper)` converts nothing (a name that passes the
   14-character case-insensitive prefix test but has no number after "puzzle-flippers"), `flipper` is uninitialised.
   Under `RUST_KHOSANI_LAB` both sides start it at -1, so `puzzle_use` returns at once (counted: C_SSCANF_FAILED).
   The shipped and plain builds are unchanged. Unknown: whether any object of the level has such a name.
2. `ls_khosanilab_puzzle_use`: when `navpoint_get_position("$badplace")` fails, `pos` stays uninitialised and the
   distance test reads it. Under `RUST_KHOSANI_LAB` both sides start at (0, 0, 0) (counted: C_NAVPOINT_MISSING).
3. Unchecked indexes. Both sides keep them, as raw pointer arithmetic on the same C++ globals, so they touch the same
   addresses in the same build. Each is counted on the Rust side:
   - `choose_turn` writes the neighbour cells `cell - b`, `cell + a` and so on without checking the grid (C_OOB_GRID_WRITE);
   - `flush_path` stores into `path_splines[count++]` without checking 10 (C_OOB_SPLINE_SLOT). In the clang layout
     slot 10 is `ls_khosanilab_path_spline_count` itself (Observed with llvm-nm in the difftest object), as in the
     original's .bss (0x257ec84 + 40 = 0x257ecac);
   - `set_flippers` reads `flipper_ids[row][col]` for row -1..10 and col -1..7 (C_OOB_BOARD). Within the 10 x 7 board
     the zero border makes an edge flipper's outer neighbours no-ops. Only flipper number 0, which no object should
     have, ends the search on row 9 and reads row 10.

   On the boards the game can make, the difftest saw **0** off-grid writes and **0** spline slots past 10 in 300,000
   builds (Observed; see below).
4. **An endless loop exists in the original's beam** (Observed in the difftest, 2026-12-13): with `--mode all` (every
   one of the 40 grid cells may be open), case 0 of seeds 1 and 2 ran past the 5 s watchdog, inside the C++ (the
   wrapper runs the C++ first, and no Rust call had happened yet). Only that much is Observed. The watchdog's board
   dump also showed spline ids written into `ls_khosanilab_flippers`, so the spline slot overflow had happened by
   then (Observed). The cause is Inferred: either the wall-follower comes back to the start cell but never with the
   start direction, or the overflow overwrote `path_spline_count` and the state it depends on. The trace test met the
   same boards (random flippers on all 70 cells) as an endless C++ run that exhausted memory; it now draws board
   cells only. Those boards need open cells in grid rows 0 and
   7 other than cell 2. The board has no flipper there (`flipper_ids` rows 1 and 8 hold only column 3), so the game
   cannot make them (Inferred from the tables). The Rust is a transliteration and would loop the same way (Inferred;
   not run, the C++ never finished). Neither side gets a bound: a bound would be a behaviour change.
5. `turn_dirs` leaves `a`, `b` and `c` unset for a direction other than 0-3. The direction is always 0-3 here (the
   initial 1 and 2, and reflect_dir's outputs). The Rust starts them at zero.

**Step 4 (dual calls in the original) was not done this round** (brief).

## How the unit is registered and dispatched (Observed in the code, 2026-12-13)

- **The table.** `level_script_table[14]` (`game/level_scripts.cpp`, `level_script_info` in
  `levelscripts/level_scripts.h`) is the row `{ "KhosaniLab", ls_khosanilab_init, ls_khosanilab_frame,
  ls_khosanilab_leave, ls_khosanilab_use, 0, LS_EMPTY_ACTION, 3050, "KhosaniLab" }`. The fields after the four hooks:
  - `unused14` 0 (copied to `level_script_unk14_fn`, never called);
  - the action hook, `empty_function`;
  - `load_steps` 3050, the loading screen's progress total;
  - `music` "KhosaniLab", used only in multiplayer; in single player the init hook sets `level_music` itself.
- **Selection.** `level_script_select` (0x4d5570) clears the six hook pointers. Then, when the level file has a row,
  that row has an init and the game is not multiplayer, it copies the row's pointers into `level_script_init_fn`,
  `_frame_fn`, `_leave_fn`, `_use_fn`, `_unk14_fn` and `_action_fn`.
- **init** runs from `level_script_init` (0x4cc7e0), which `gameplay.cpp` calls on every level start, a loaded
  save included (`level_script_init(!loaded_save)`: the argument only decides the monster level scaling). It also
  runs from `level_script_restart` (0x4cb060), right after leave.
- **frame** runs from `level_script_frame` (0x4ccab0) only while no cutscene plays: `game_flags` bit 0x20 clear,
  an empty cutscene script table and `Do_frame_callback`. Before the hook it runs `level_check_triggers`.
  `script_play_cutscene` parks the hook during a cutscene: it saves `level_script_frame_fn` in
  `cutscene_saved_frame_fn` and installs `script_cutscene_done`, which puts it back and calls the continuation
  (the `cs_end` function) when the cutscene ends. It does nothing when no party member is alive and not a summon. In
  multiplayer, or with `No_cutscenes`, it calls the continuation at once.
- **leave** runs from `level_script_leave` (0x4ccc70), at the end of the game screen (`gameplay.cpp`).
  It also runs from `level_script_reload` and `level_script_restart`. `level_script_leave` first frees the
  script's own avoidance splines (`script_avoid_splines`), then calls the hook.
- **use** (`level_script_use` 0x4d5e20) is called with:
  - the name of a used door (`multi_door.cpp`): the flipper doors `puzzle-flippersNN` and the runes
    `Lab-Rm7-RunenumberNN` are doors (Inferred from the names and `door_apply_saved_state` / `door_is_open_by_name`
    on them);
  - the name of a used level object (`gametarget.cpp`);
  - a level trigger's `ref_name` (`level_check_triggers`, triggers with `LEVEL_TRIGGER_SCRIPT_USE`): type 0 when
    the current character's step crosses the trigger's line, type 1 within its radius of a navpoint. Inferred: the
    `Left/RightPylonTrigger-NN` names are such triggers or objects; which one is not checked.
- **Hook pointers are only called, never compared** (grep of the game for comparisons with the `_fn` pointers or
  the table's hooks: none; the only saved copy is `cutscene_saved_frame_fn`, which is put back as it was). So the
  table pointing at the glue changes nothing else.
- Nothing outside the unit calls its other functions or reads its globals (the unit's header note, D1400).
- The Rust slots in under the same C++ names. `modern/rust_khosani_lab.cpp` defines the four hooks, so the table
  points at the glue, which forwards to `rs_ls_khosanilab_*`. The three cutscene ends and the two `cs_end` callbacks
  the Rust passes to `script_play_cutscene` are the Rust's own `extern "C"` functions (the same ABI as `void (*)()`).
- The rename window (in the unit, under `RUST_KHOSANI_LAB` only):
  - every function is `#define`d to `cpp_<name>` after the includes;
  - before the hooks, `#undef` of `ls_khosanilab_puzzle_idle_path` / `_clear_paths` / `_build_grid`, so the C++ hooks
    call the puzzle through the glue (that is where check mode compares);
  - `build_grid`'s own definition sits in a small window that renames it again;
  - in the check build, the unit's `avoid_spline_create` / `avoid_spline_free` become the glue's recording
    `kl_cpp_*` wrappers.

  As in the pilot, every `#ifdef` stands above the `// 0xADDR` comment, so the sweep still finds each function.

## The function ledger (47 functions: 45 ported, 2 left in C++)

Ported + check mode (compared through the entries build_grid, idle_path and clear_paths; 19):
0x4f77e0 puzzle_update (with its tail 0x4f77fa), 0x4f78a0 flush_path, 0x4f78e0 clear_paths (entry),
0x4f7930 flood_connected, 0x4f7ad0 cell_open, 0x4f7b20 cell_valid, 0x4f7b50 trace_beam, 0x4f7ed0 turn_dirs,
0x4f7fb0 reflect_dir, 0x4f7fe0 corner_nn, 0x4f8070 corner_np, 0x4f8100 corner_pp, 0x4f8190 choose_turn,
0x4f83d0 dir_to_side_bit, 0x4f8400 emit_segment, 0x4f8810 cell_to_world, 0x4f8850 add_point, 0x4f88c0 idle_path (entry),
0x4f9c40 build_grid (entry).

Ported, trace-only (26; checked outside the game by the trace test): 0x4f8920 init, 0x4f89c0 apply_lava_platforms, 0x4f8a30 frame, 0x4f8c60 room1_frame,
0x4f8d00 lsf_room1_killed, 0x4f8d70 room4_frame, 0x4f8eb0 room4_check_done, 0x4f8f30 reset_runes, 0x4f8f80 room1_intro,
0x4f8ff0 room2_intro, 0x4f90a0 room4_intro, 0x4f9130 room5_intro, 0x4f91a0 room7_intro, 0x4f9210 lsf_room8,
0x4f92a0 salamanka_fight, 0x4f9520 / 0x4f9540 / 0x4f9560 / 0x4f9570 the four cutscene ends, 0x4f9580 leave,
0x4f95a0 use, 0x4f96f0 pylon_use, 0x4f99e0 room2_doors, 0x4f9b10 puzzle_use, 0x4f9ca0 set_flippers,
0x4f9d10 room7_doors. They open doors, send monsters, play lines and cutscenes, grant XP and items, play music,
show and hide level objects, move the party: none can run twice.

Left in C++ (2): 0x4f77c0 `static_init_ls_khosanilab_timer` and 0x4f77d0 `init_ls_khosanilab_timer`: a static
initialiser and the `GameTimer` constructor (a constructor, and run before anything else). The `GameTimer` methods the
script calls (`invalidate`, `elapsed`, `SetTimeout`) are reached through shims on the C++ object. All data stays C++'s
(the two 10 x 7 tables, the grid, the flippers, the path buffer, the timer).

## Traps found (Observed)

- **The floats are almost all single operations.** The corners (centre +- s * d), the border tests
  (`fabsf(p0->x - 0.2f) < 0.001f`: clang warns that the argument is double under `-ffp-eval-method=double`, then
  rounds it to float, the same as an f32 subtraction) and the constant points round the same in f32. The exceptions
  are written in f64:
  - `cell_to_world`: clang turns `out->x = -136.284f; out->x -= cell->x * 2.348f;` into one double expression
    (`cvtss2sd; mulsd -2.348; addsd -136.284; cvtsd2ss`);
  - the centre `cell->x + 0.5f` (`cvtdq2pd; addpd`);
  - puzzle_use's squared distance, compared with 81 in double.

  The negative control (`--naive`: cell_to_world in f32) gives 5,608 differences in 20,000 calls, so the test sees
  this.
- **flood_connected is exponential.** It marks cells VISITED but tests only FLOOD, so it explores every simple path:
  about 3,600 calls per build_grid on random boards, 361 million in 100,000 builds (Observed). The Rust keeps it.
- **bool globals:** the flippers and the done flags are C++ `bool`; the Rust reads them as `u8` and compares `== 1`
  where the C++ writes `== true`, `!= 0` elsewhere. They only ever hold 0 or 1 (toggled by `!`).
- **sprintf / sscanf / _stricmp / _strnicmp** are reimplemented in Rust, for this unit's formats only:
  - `"%02d"` zero-pads to two characters, the sign included;
  - `"puzzle-flippers%02d"` matches the literal case-sensitively, then skips white space and reads at most 2
    characters (sign and digits);
  - the compares fold ASCII case (the C locale; Inferred: the game never sets another locale).
- **Spline ids in check mode.** The two sides cannot both create avoidance splines (the pool is the world). So the C++
  runs first, for real, and the Rust replays the C++'s returned ids. This is the opposite order to the earlier
  modules (see the glue's header). The game still keeps only the C++'s effects.

## Check results

| Run | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 22 passed (5 new: formats and scans, the idle path, a lone open cell, puzzle_use's toggles, corners and world) |
| `node tools/rust-khosani_lab-difftest.mjs --cases 100000 --seed 1/2/3` (board) | **0 differences** in 100,000 compared calls each (about 94,000 build_grid, 47,000 with the start cell open, the rest idle_path / clear_paths); about 167,000 splines created per seed; 0 off-grid writes, 0 spline slots past 10 |
| the same with `--naive` (cell_to_world in f32), 20,000 cases | **5,608 differences**, every call still returned the C++ result; the `differs` lines name `spline#0` / `path` |
| `--mode all` (unreachable boards) | the original's endless beam, see the pre-port check, item 4 |
| `node tools/rust-khosani_lab-difftest.mjs --trace`, seeds 1, 2 (20,000 cases) and 3 (100,000) | **0 differences** in 140,000 cases, 5.96 million logged world calls; the puzzle entries the C++ hooks called were compared on the way, 40,596 calls, 0 differences |
| the trace test against two hand-made mutants of the Rust (not committed) | room4_intro's 1200 XP made 1201: 1,063 differences; LeftPylonTrigger-04's direction flipped: 151 |

**The trace test** (`src/rust/pathfinding/src/khosani_lab/tracetest.cpp`):
- Every game function the hooks call is a mock that logs the call with its arguments (floats in hex) and answers from
  a seeded generator: the flags, the doors, the deaths, "player near", the timer, the item count, the spline ids
  (with a -1 now and then) and `$badplace`.
- Per case: a random start state (the unit's globals, the boss fields, `game_flags` with or without the cutscene
  bit, `level_music`, three fake party members), then one hook on the C++, the state put back, the same hook on the
  Rust with the same seed.
- The hooks drawn: frame 45 %, use with any of 32 names (the pylons, the runes, malformed flipper names, case
  variants) 20 %, use with `puzzle-flippers01..32` 15 %, init, leave and the four cutscene ends.
- Compared: the call logs, `use`'s return value and the end states (the unit's globals, `level_music`,
  `level_script_event_active`, the five boss fields, `level_entry_point`, the end modes of script objects 0-3).

  It tests the port against the C++ on an invented world, not the game. A world the mocks cannot produce, such as a
  flag that stays set once set, is not covered (Inferred).

Coverage (Observed in the difftest): all 19 compared-scope functions ran on the Rust side. The difftest does not
exercise a full spline pool (0 times -1 in the board runs). The wrapper handles it by replaying the C++'s -1.

In the game the counters do not show coverage for the frame-polled functions: every intro, the room blocks and
salamanka_fight are counted each frame whether their trigger fired or not (Observed in the code). Only the trigger's
consequences show that it fired: the flags, the doors, the dialogue.

## Code lines (non-blank, not a `//` comment; Observed)

| Item | Code / total lines |
|---|---|
| The C++ unit | 1,017 / 1,223 |
| `khosani_lab.rs` (the port, without its test environment) | about 1,150 / 1,345 |
| `khosani_lab/tests.rs` | 99 / 116 |
| Glue `modern/rust_khosani_lab.cpp` (shims, forwarders, the check mode, the counters) | 342 / 407 |
| `engine/rust/khosani_lab_rust.h` | 37 / 64 |
| The rename window in the unit | about 65 lines, all under `RUST_KHOSANI_LAB` |
| The out-of-game tests (`tools/rust-khosani_lab-difftest.mjs`, `difftest.cpp`, `tracetest.cpp`, `difftest_root.rs`) | about 470 |

## What the lead must run in the game

**Builds:** `--rust-check` and `--rust` from the main checkout, as for the earlier modules. **Log:**
`[Debug] ExperimentalLog=1`, then look for the `rust khosani_lab:` lines:
- `differs` lines: expected none;
- the `5 s:` totals and the per-function lines (Rust calls / C++ entry calls / differences);
- `NOT CALLED`.

In the check build, only build_grid, idle_path and clear_paths compare. The hooks run C++ only (their C++ entry calls
count), and the trace-only functions show 0 Rust calls there by design.

**What fires, and how a scenario reaches it** (Observed in the code; the saves from `testsaves/README.md`):

| Function | When it fires | How to reach it |
|---|---|---|
| init (+ apply_lava_platforms, idle_path **compared**) | every level start in KhosaniLab, a loaded save included (`level_script_init`); again after leave on a level restart | load `pt-11`, `pt-12` or `08-giant-salamanka.sav` |
| frame | every frame without a cutscene (parked during cutscenes) | any of the three |
| room1_intro | flag `room1` unset, player within 3 of `$rm1` | `pt-11` (the first room of the labyrinth), walk in |
| room1_frame / lsf_room1_killed | `$symbol` within 5: Gate-Room2 shuts, 4 Iron Golems; their deaths reopen it | step on the symbol in room 1, kill the four golems |
| room2_intro | `room2` unset, Gate-Room2 open, `$rm2` within 3; +1000 XP if the symbol was not stepped on | walk on from room 1 |
| pylon_use / room2_doors | the use hook with `Left/RightPylonTrigger-01..06` (room 3); a push the wrong way opens the next Onyx Golem door | use the pylon triggers |
| the onyx block of frame | all four Onyx Golems dead: the six pylon doors open | kill the four (each comes only after a wrong push) |
| room4_intro / room4_frame / room4_check_done | `$rm4` within 3 (+1200 XP unless `room2_door4`); `$platform` within 3: 8 lids, 4 prisoners; their deaths: 1000 XP, LAB-Rm4-door01 | walk to room 4 and onto the platform |
| room5_intro, room7_intro | `$rm5`, `$rm7` within 3 | walk there |
| use + puzzle_use + set_flippers + build_grid (**compared**) + apply_lava_platforms | the use hook with `puzzle-flippersNN` (the flipper doors, 01-32) | click a flipper (the player's input path), or `callstr 4f95a0 puzzle-flippers31` (docs/tools.md; Inferred that the in-source host maps 0x4f95a0 to the public `ls_khosanilab_use`, so in the Rust builds it reaches the glue). Each use is one compared build_grid. Party members within 9 of `$badplace` go back to player start 3 |
| use + room7_doors / reset_runes | `Lab-Rm7-Runenumber02..06` used out of order: a 2 s timer and the next Steel Golem; runes reset 2 s later. Rune 6 after rune 5: LAB-Rm4-Door04 | use the runes in room 7, once out of order |
| the steel block of frame, lsf_room8 | all four Steel Golems dead; `$rm8` within 3 (+2000 XP unless `room7_killed`) | |
| salamanka_fight (+ the 4 cutscene ends) | `$salstart` within 4: BOSS-GateA shuts, intro cutscene (its end: combat on, Ring of Fire); the stage 2 / 3 cutscenes when the boss reports them; boss music; death cutscene; ring and death: Red Minotaur message, BOSS-GateB opens | `08-giant-salamanka.sav`: walk 8 units forward off the ledge; then fight. `pt-12` runs the "already done" branches (level music back on the first frame without a cutscene) |
| leave (+ clear_paths **compared**) | the end of the game screen (`level_script_leave`: a level change, back to the menu), a script reload or restart | any exit, or `level` to another level once out of a cutscene |

**Suggested order:**
1. `--rust-check`: load `08` (one idle_path), walk into the intro, then `level` away (one clear_paths). Then reach
   the flipper room and use a dozen flippers (a dozen build_grid). Expected: 0 differences, with C++ entry calls for
   init / frame / use / leave.
2. `--rust` against the plain build with the repeatable mode (`tools/repro-run.mjs`, `tools/trace-diff.mjs`): the same
   scripts, the frame traces identical.

## Open risks

- **Not run in the game** (Observed: the brief forbade it this round). Every claim about the game above is Inferred.
- The 26 trace-only functions are compared only on mocks (the trace test), not in the game. The lead's frame trace
  leaves out story flags (repeatable-runs.md), so in the game a wrong flag would show only as a different story state.
- The flipper room's reachability from the saves is not worked out here (which doors stand between `pt-11` and the
  puzzle). `callstr` on the use hook skips the real input path, so it proves the port, not the game.
- Shared changes requested: a docs/tools.md row for `tools/rust-khosani_lab-difftest.mjs` (new tools go there; docs/* is the lead's this round).
