# editor-trial: the script editor played and its files compared (round 12, 2026-12-20)

*Updated 2026-12-25:* the owner decided: every version has the editor as a setting (`[Editor] Enabled`), and it gets the input then, not only in agent mode. See `r17-edsave.md`.

The script editor (game_flags `0x80`, `game/unnamed_script_editor_0x4de0b0.cpp`, [docs](../../../docs/sum-exe/script-editor.md))
is ported in round 13 (owner, 2026-12-20). This trial ported nothing: it made the editor testable and compared the
files our C++ editor writes with the files Sum.exe writes.

**Summary (Observed, 2026-12-20).** The editor's buttons never answered clicks, **in Sum.exe as in ours**: in v1.40 nothing in
game state 4 calls `ui_process`, so the editor's windows were drawn but got no input. With the input passed to them (our C++
under `MODERN_BUILD`; Sum.exe patched in memory the same way), one editing session (a level navpoint with a level item, an
ambient sound, a new creature with team and level, Save) on `Sum-orig.exe` and on the settled 64-bit build wrote all three
files **byte-identical** (`masad_script.tbl`, `masad.tbl`, `level_items.tbl`; Sum.exe's second run against ours). The only
number that ever differed, the clicked navpoint's x (`-212.54` / `-212.53`), varies from run to run in **both** exes. On the
way the 64-bit Save crashed (a decompilation error, fixed) and wrote 127 negative zeros (a C runtime difference, fixed).
The steps are also a repeatable scenario for the 64-bit build, `tools/repro/editor-masad.txt` (two runs: same files, same
trace).

## 1. Why the clicks did not reach the editor

- **The cause (Observed, code and game).** `ui_process` (`0x530330`), which gives the mouse and the keys to the `ui_window`
  list, has two callers in Sum.exe: `state_loadgame_frame` (`0x4323b1`) and `ui_poll_and_process` (`0x432879`), whose callers
  are the help, loading and automap states (`node tools/asm.mjs callers ui_process`; no other reference to `0x530330`). The game
  state (4) reads keys through `input_drain_events` (`0x434440`) into `interface_frame`, and the interface screens and the
  HUD have their own buttons. The editor's windows are `ui_window`s, so in state 4 they are drawn (`ui_draw` in
  `script_editor_frame`) and never processed. A click on a button falls through to `script_editor_handle_input`, which
  reads the mouse itself: on `Sum-orig.exe` (SummonerFix agent mode) a click on the mode button selected Joseph behind it
  instead of opening the mode list (capture, 2026-12-20). So the 2026-10-25 result (docs/future/modern-port.md) was not the
  test tool's fault: Volition's own build must have called `ui_process` somewhere that v1.40 does not have (Inferred).
- **The fix (commit `3ae92037`).** Under `MODERN_BUILD`, `input_drain_events` passes each key through `ui_process(key, 1)`
  before `interface_frame` while game_flags `0x80` is set. Outside the editor nothing changes; the editor's own code is
  untouched. Keys reach the input boxes and the hot keys too (a typed sound name and a creature level were written).
  Observed: the mode list opens, every window used below answers.
  - It makes the editor usable by a player of the 64-bit build who turns it on (`[Debug] ScriptEditorKey`), which Sum.exe's
    editor never was. If the owner wants the player's editor as deaf as the original's, the alternative is to gate the two
    lines on agent mode. Open question.
  - **Done, round 13 (2026-12-21):** `input_os.rs` has the same lines with the same agent-mode gate. They call `ui_process` through the glue
    (`input_os_c_ui_process`), which is `rs_ui_widgets_ui_process` under `--rust` and the compared pair under `--rust-check`. Observed in the
    difftest only (agent mode on and off, both ways of losing the lines caught); the editor itself is the editor agent's test.
  - Only the C++ `input_drain_events` had it until then. Under `--rust` the Rust `input_os` module owns that function, so **round 13
    adds the same two lines to the Rust** (`src/rust/pathfinding/src/input_os.rs`), or the Rust editor gets no input.
- **Sum.exe, the same lines in memory.** For the comparison the original got the same input path, written over
  `input_drain_events` with the SummonerFix agent's `pokecode`: first `pokecode 434440 c3` (a `ret`, so no frame runs the half
  written code), 300 ms, the 34 bytes below from `0x434445`, then `pokecode 434440 e8` (36 commands, about a second):
  ```
  434440: E8 CB E2 FF FF          call PollInputEvents      (the original's first instruction, kept)
  434445: F6 05 D8 BF 5F 00 80    test byte [game_flags], 0x80
  43444C: 74 0B                   je 434459
  43444E: 6A 01 50                push 1; push eax
  434451: E8 DA BE 0F 00          call ui_process
  434456: 83 C4 08                add esp, 8
  434459: 50                      push eax
  43445A: E8 41 D5 FD FF          call interface_frame
  43445F: 83 C4 04 85 C0          add esp, 4; test eax, eax
  434464: 75 DA C3                jne 434440; ret
  ```
  It drops the original's single-player / multiplayer test before `interface_frame` (always true in single player:
  game_flags was `0x201`).

## 2. The session and the comparison

**Setup (Observed).** A test folder of its own beside the four shared ones (`editor-test`), a copy of `rebuilt-test` without
`savegame\`, `agent\`, `queue\`, `checkpoints\` and the old exes (1.6 GB; 181 GB were free). Its ini: `InstallPath` pointed at
the folder itself, `[Fixes] Enabled=0` (for SummonerFix's patches of Sum.exe; the 64-bit build's 78 source fixes are compiled
in and ignore it, docs/fixed-build.md; none is in the editor), no `[KeyBindings]` (the copied bindings turn A, S, D, W, E
into arrows and would garble typing). Exes `Sum-orig-editor.exe` (`Sum-orig.exe` with SummonerFix) and
`Sum-exp-editor-settled.exe` (`link-build --config experimental --compiler clang --arch x64 --define SETTLE_UNINIT`). Save
`testsaves/playthrough/pt-01-masad-after-barbarian.sav` (Masad). Each run under a 5-minute limit and a watcher that stops
the exe if the folder (without `agent\`) grows by more than 50 MB; growth per run was 36 to 39 KB.

**Save refuses packed files (Observed).** The first Save on Sum.exe answered "Unable to save because the script file
masad_script.tbl is read-only. Make sure you have the file checked out." `script_save_files` refuses a file whose
attributes have bit 2, and a file found in a `.vpp` has it. So each run started from loose retail copies
(`tools/vpp.mjs extract`): `data\scripts\masad_script.tbl`, `data\tables\levels\masad.tbl`, `data\tables\level_items.tbl`.
C221's lines were checked before each run (`#Ambient Sounds` with CRLF ends; `#Level: "masad"` and `#End`).

**Where Save writes (Observed, both exes).** The new `masad_script.tbl`, `masad.tbl` and `level_items.tbl` appeared in the
**game folder itself**, not in `data\scripts` / `data\tables`: the old script file became `data\scripts\masad_script.tbl.bak`,
and the two old tables were deleted from `data\tables\levels` and `data\tables`. Why `File::open(name, 0x80000002, path)`
puts a new file there, and whether the game would read it back from there, is Unknown (not read).

**The steps (both exes alike; capture pixels of a 2560x1440 screen):** load the save (main menu Load, first save);
`poke 5fbfd8 81` (bit `0x80`); on Sum.exe the patch above; mode Navpoint, New, click the ground (900, 560): navpoint
`$npc070`; right click it: level item window, "Aesik's Sword", OK; mode Ambient sound, New, click (1000, 470):
`$ambient038`; right click it: ambient window, type `masad-no-people.wav`, OK; mode Creature, New, "Rat", OK, click
`$npc070`: a rat; right click it: creature window, Hostile, level 3, OK; Save, Save. Driven with `agent.mjs run` (wall clock).
The same steps are `tools/repro/editor-masad.txt` for `repro-run.mjs --game <own folder>` (frame mode; its header names the
prepared folder it needs). Its two runs gave the same three files and identical traces (4,000 frames). Its clicked positions
are not those of a wall-clock run (the camera moves by frame, `-212.62` against `-212.53`), so Sum.exe is compared only with
the wall-clock runs.

**Results (`cmp`).**

| Run | `masad.tbl` | `level_items.tbl` | `masad_script.tbl` |
|---|---|---|---|
| Sum.exe (orig1) | +1 ambient line, 3657 to 3728 bytes | the new record, item names re-cased (`Cloth Gloves`) | +2 navpoints, the rat, `+Monster` on the barbarian, the names list; 36,292 bytes |
| settled, first (set1, set2) | - | - | **crash** in Save (section 3.1) |
| settled with the qsort fix (set3) | identical | identical | 127 lines differ: `-0.000000` (section 3.2) |
| settled with both fixes (set4, set5) | identical | identical | one line differs from orig1: `$npc070`'s x, `-212.54` against `-212.53` |
| Sum.exe again (orig2) | identical to set5 | identical to set5 | **identical to set5**; against orig1 the same one line |
| settled, the zero fix in its final place (set6) | identical to orig2 | identical to orig2 | the same one line, now `-212.54` against orig2's `-212.53` |

The first try of orig2 could not start: another agent's 32-bit exe was running, and Sum.exe is single-instance (exit
code 1 in `summonerfix.log`); it ran once that exe had ended.

## 3. The differences, read in the code

1. **Save crashed in the 64-bit build: a decompilation error (fixed, commit `4bda3212`).** `script_write_level_script` sorts
   the creature name pointers with `qsort(names, count, 4, ...)`; in the 64-bit build the element is 8 bytes, so qsort moved
   half pointers and `strcmp` read `0xffffffffffffffff` (errorlog: access violation in `ucrtbase.dll`, RAX held the text
   "Mulik"). Now `sizeof(const char *)`, which is 4 under VC6: strict sweep of the unit 118 matched, 0 lost.
2. **Negative zeros: a C runtime difference (fixed).** `script_write_navpoint` rebuilds each orientation with
   `set_from_angles(0, 0, heading)`, whose `fvec.y = -sin(0)` is `-0` in both exes (`fchs` at `0x5100ae`). Sum.exe's file
   has no `-0.000000`; ours had 127: VC6's CRT prints a negative zero without the sign, the UCRT with it. Under
   `MODERN_BUILD` `script_write_navpoint` now adds `0.0f` to the position and the nine orientation values before it formats
   them. The fix is in the editor's unit and not in `vector3_to_cstr` / `matrix3_to_cstr` (vsdk/parse.cpp), because `--rust`
   takes those two from the Rust `parse_strings` module (round 5), whose `{:.*}` prints `-0.000000` too; so the Rust build
   gets the fix as well, and the `parse_strings` reference stays as it was. Strict sweep of the unit: 0 lost.
   - The same CRT difference can reach any other `%f` of a value that can be `-0`. Whether one reaches a file or the screen
     in play is Unknown (not searched).
3. **`-212.54` against `-212.53`: not a difference between the exes.** The navpoint placed by the click (peek of
   `navpoints[112]`, Observed): x = -212.534973 (Sum.exe, orig2), -212.534882 (set5), -212.535004 (set6); Sum.exe's first run
   printed `-212.54`. The point where the mouse ray meets the ground moves by about 0.0001 unit between runs of the same exe,
   across the rounding boundary of `%.2f` (Inferred cause: the camera follows Joseph by frame time, and the clicks are timed
   by the wall clock). A comparison that must be exact should place nothing by the mouse, or run each exe several times.

## 4. What round 13 needs

- The input: the two lines of section 1 in the Rust `input_drain_events`, else the Rust editor is deaf. The Rust
  `ui_process` (`rs_ui_widgets_ui_process`, round 7) is what they call. And the owner's answer to the open question there.
- A folder of its own for every editor run (Save writes `.tbl` files into the game folder and deletes the loose tables it
  replaces), the loose retail tables first (Save refuses packed files), C221's lines checked, a size watcher.
- The reference: Sum.exe needs the same input path for any comparison; the `pokecode` patch of section 1 does it.
- **Not tried (Unknown):** the door window (Masad's three doors are invisible doors; at Lenele, `pt-03`, the nearest door
  was 38 units away and no try found it on screen), the click-object window (the fifth mode needs the choice list
  scrolled, and `key Down` did not move its selection), camera navpoints, cutscene scripts, Load, Pos / Ori drags, the
  action lists (Change, Edit, Add), Del, and towns (`#Town`). K220, G226, C222 and C221 itself were not reproduced.
  - K220 is the likeliest place for the two exes to write different text: the door window formats sound bytes with
    `%.1f` through varargs, which reads an int as a double; the 32-bit and 64-bit calling conventions give that read different
    bytes (Inferred, not run).
- The ambient sound list is empty in a retail install: `file_find_files` in `data\sounds\ambient` finds no packed sounds,
  so a name has to be typed (Observed: the list box stayed empty).

## 5. Round 13, stage 1: everything else, on both exes (2026-12-21)

**Summary (Observed, 2026-12-21).** Ten new scenarios cover what round 12 left out: the action lists (every level action type
with Change, Edit and the list windows; Insert, Up, Down, Del and the hot keys), Load (level and cutscene script), placing,
renaming, dragging and deleting each kind of object, camera navpoints, the door window, the click-object window, cutscene
scripts, a town and the bugs C221, C222 and K220. **Every file Sum-orig.exe wrote was byte-identical to the settled build's**, with two
exceptions that come from the mouse, not from the code: a navpoint moved with a Pos drag (each exe's drag follows its own
camera: `-214.76, -13.08, 68.07` against `-214.97, -13.02, 68.19`), and a camera navpoint, which takes the camera's eye position (C222
run). No decompilation error was found, so the C++ is unchanged. With round 12's `editor-masad`, 101 of the unit's 121 bodies ran
(coverage build, below). The C++ editor can be the porters' reference for everything in the table.

**How it is run (new tool, `tools/editor-run.mjs`).** One scenario file drives both exes. The 64-bit build runs it through
`repro-run.mjs` (frame mode). Sum.exe gets the same commands by wall clock, after the input patch of section 1, which the tool
pokes in at the scenario's `poke 5fbfd8 81`. The tool works only in a folder whose name says "editor". It also:
- puts the tables named by `#loose` in place, extracted from `tables.vpp`;
- checks C221's lines;
- stops its own exe, by name, at a time limit (300 s) or when the game and table folders grow by more than 50 MB;
- collects every new or changed `.tbl`, `.bak` and `.int` file;
- deletes the files the editor left (only those, one by one).

The cameras of the two exes never agree: Sum.exe's starts turned by a different angle after the load. So a click that must hit something
ends in `# @at X Y Z`, a world position. `--orig` reads the eye (`gr_eye_matrix`, `gr_eye_pos`) just before the click and works
out the pixel. `--fill` does the same in a 64-bit run and writes the pixels into the scenario file. The mapping is a linear fit
of the editor's mouse ray at five points, the same in both exes: x/z = (cx − 640) · 0.001582, y/z = (311.24 − cy) · 0.0015811,
for a 1280×720 capture. Positions placed by a click are poked to fixed values afterwards (`poke` of `navpoints[i].pos`).

**What made Sum.exe runs fail, and is not a difference (Observed).** A wall-clock run sometimes loses a click (part 1 of the
actions on its first try; a later objects run lost several Next clicks), and once the original exited at start-up
(`ExitProcess(0)`). Each was run again, and the result is the one in the table. Frame-mode runs of the 64-bit build never varied.

| Function group (bodies) | Tried | Same as Sum.exe | Scenario |
|---|---|---|---|
| frame, picking, ray tests, markers, update_buttons, handle_input (`script_editor_frame`, `pick_hover`, `ray_hit_object`, `draw_navpoints`, `draw_marker`, `update_buttons`, `handle_input`, `no_window_open`, `decimal_filter_cb`) | yes | yes | all |
| UI build and close (`create_ui`, `close`, `sync_cutscene_button`, `clear_selection`, `set_status`) | yes | yes | all |
| selection panel and action list (`show_selection_panel`, `fill_action_list`, `script_action_format`, `store_string`) | yes | yes | editor-actions-1..3 |
| add / insert / delete / up / down / Change / Edit (`add_action_cb`, `action_type_allowed`, `delete_action_cb`, `delete_selected_action`, `action_up_cb`, `action_down_cb`, `change_cb`, `edit_button_cb`, `fill_action_lists`, `action_window_cb`, `apply_action_params`, `script_create`, `default_action_navpoint`, `params_window_cb`, `params_ok_cb`) | yes | yes | editor-actions-1..3, editor-cutscene |
| mode, Pos / Ori / Y, New, Del, Prev / Next, name box (`mode_button_cb`, `choice_ok_cb`, `choice_listbox_cb`, `on_pos_ori`, `on_new`, `add_navpoint`, `add_camera_navpoint`, `on_delete`, `navpoint_in_use`, `script_replace_navpoint_references`, `on_prev_next`, `select_prev`, `select_next`, `select_first`, `focus_selection`, `name_inputbox_cb`, `navpoint_set_name`) | yes | yes, except the dragged position (mouse) | editor-objects, editor-c222 |
| Pause, < Time (`on_pause`, `on_time_back`) | yes | yes | editor-objects |
| creature: New list, placing, creature window (`new_ok_cb`, `new_listbox_cb`, `place_creature`, `show_creature_info`, `creature_level_cb`, `creature_ok`) | yes | yes (round 12) | editor-masad |
| level item and ambient windows (`show_level_item`, `level_item_listbox_cb`, `level_item_ok`, `list_ambient_sounds`, `ambient_name_cb`, `ambient_listbox_cb`, `ambient_ok`) | yes | yes (round 12; C221 run) | editor-masad, editor-c221 |
| door window (`list_door_sounds`, `door_sound_radio_cb`, `door_sound_listbox_cb`, `door_field_cb`, `door_locked_cb`, `door_skill_cb`, `door_key_listbox_cb`, `door_ok`, `door_cancel_cb`) | yes | yes | editor-door-1, editor-door-2 |
| click-object window (`show_door_lock`, `door_item_cb`, `door_lock_item_listbox_cb`, `door_lock_give_checkbox_cb`, `door_lock_value_cb`, `door_lock_ok_cb`) | yes | yes | editor-door-2 |
| Save (`save_button_cb`, `show_script_dialog`, `save_ok_cb`, `save_name_cb`, `script_save_files`, `script_write_level_script`, `script_write_navpoint`, `script_write_objects`, `qsort_cmp_strptr`, `script_save`) | yes | yes | all |
| table writers (`script_write_level_table`, `level_items_write_table`) | yes | yes; C221 in both | editor-masad, editor-c221 |
| Load (`on_load`, `list_scripts`, `list_scripts_filter_cb`, `load_listbox_cb`, `load_kind_radio_cb`, `load_ok_cb`, `load_selected_script`) | yes | yes | editor-cutscene |
| cutscene script (`cutscene_button_cb`) | yes | yes | editor-cutscene |
| **not run:** the Cancel buttons (`new_cancel_cb`, `save_cancel_cb`, `load_cancel_cb`, `ambient_cancel_cb`, `params_cancel_cb`, `choice_cancel_cb`, `creature_cancel_cb`, `level_item_cancel_cb`), `door_lock_remove_cb`, the type-ahead boxes (`script_name_cb`, `ambient_field_cb`, `door_sound_inputbox_cb`, `door_key_cb`, `level_item_cb`, `level_item_count_cb`), `save_kind_radio_cb`, the console commands `remove_nav` and `render_s3d_navpoints` with `script_remove_redundant_npc_navpoints` and `script_character_uses_navpoint` | no | Unknown | (none) |

The coverage numbers come from `link-build --profile-units game/unnamed_script_editor_0x4de0b0.cpp` (settled defines). Nine scenarios plus
`editor-masad` were merged with `llvm-profdata`. In all, 101 of the unit's 121 bodies ran, counting the static initialiser
`script_action_defaults`. The 20 that did not are the last row.

**Findings (Observed in both exes, 2026-12-21, unless marked).**
- **Load lists loose files only.** The cutscene script list stayed empty until `barbarian-intro_cscript.tbl` was put loose; the
  level script list shows `masad_script.tbl` only because the tool puts it loose. This is the same as the ambient and door sound lists
  (round 12). Neither radio button looked checked after a click on "Cutscene scripts", in both exes.
- **K220 (door window).** Both exes show the door sounds' min range, volume and roll-off as `.0`. The trial expected the 32-bit and
  64-bit varargs to show different text here, and they do not. The sound list is empty (packed sounds), so OK stores no sound
  at all: after OK, `LAB-Rm1-SDoor01` lost both of its sound lines in the saved script, in both exes (worse than K220's "values 0").
- **Deleting a navpoint whose only user is dead is not refused.** `navpoint_in_use` checks living characters only. Del removed
  `$npc037`, the dead barbarian's start; the saved barbarian then starts at a neighbouring navpoint (`$npc038`, or `$npc039` after a second
  deletion). This is the game-bugs entry "deleting a navpoint" (dead characters), now seen in the game.
- **C222.** With `navpoint_count` poked to 750, Navpoint-mode New is refused and Camera-mode New is not: the count became 751.
  In Sum.exe `navpoints[750]` overwrote `ccmd_door_toggle` (peek of `0x24ed5f0` showed `$camera001`); the 64-bit build wrote
  the record over whatever follows its table. Neither crashed in the run. Save then wrote one empty line for each of the 638 unused records.
- **C221.** The level table lost its `#Ambient Sounds` line after the level had loaded, then an ambient sound was changed and Save
  pressed. In both exes Save wrote the script, then a `0.int` **in the game folder** grew without end (16 to 64 MB before the 5 MB
  watcher stopped the exe). First try (my mistake, 2026-12-21): with the line removed *before* the load, the level load stops
  with a modal "Expected "#Ambient Sounds"" box (parse.cpp line 582), which stayed on the desktop until the exe was killed.
  The tool now removes the line after a named capture (`#strip-after`).
- **Saving a loaded cutscene script dropped its object records.** After Load of `barbarian-intro_cscript.tbl` and Save, the file
  kept its navpoints (and the new `$cut001`), but `#Objects` was empty: Joseph's and the barbarian's `+No create` records, and the
  actions added to Joseph, were gone. The same in both exes. Cause Unknown (not read; Inferred: `script_write_objects` finds the
  records by the characters' handles, which a loaded but unplayed cutscene script may not have).
- **Typed names.** `$` and capitals need Shift (`keydown LShift`). Only the 64-bit build's `key K N` holds for N frames, where Sum.exe's holds for N ms.
  The scenarios therefore turn the camera with `keydown`, `wait`, `keyup`.
- **The 16 KB answer.** An agent answer is cut at 16 KB (modern/agent.cpp), so a long scenario's `LATE` lines can be lost.
  The scenarios are split to stay under it, and the tool warns when an answer reaches the limit.

**Scenarios** (`tools/repro/`, all for `tools/editor-run.mjs`): `editor-actions-1`, `-2`, `-3`, `editor-objects`, `editor-door-1`,
`editor-door-2`, `editor-cutscene`, `editor-town`, `editor-c222`, `editor-c221` (only with `--grow 5`).

**On `--rust` (Observed, 2026-12-21; main 3ef9368b, with helper_b's editor input in `input_os.rs`).** The editor itself is still C++ there.
`editor-actions-2`, `editor-door-2` and `editor-objects` wrote files byte-identical to the settled build's.
A first `--rust` run of `editor-actions-2` differed in two navpoints. The cause was my scenario file, not the build: it had been
regenerated without its filled pixels (`640 500`). Filled again, the scenario gave the same file on all three builds (Sum.exe, settled, `--rust`).

## 6. Round 13, stage 2: the 20 bodies, the editor's runs for the porters (2026-12-21)

**Summary (Observed, 2026-12-21, unless marked).** Three new scenarios run the 20 bodies of section 5's last row; with them all 121 bodies
of the unit have run in some scenario (coverage build, below). `Sum-orig.exe` and the settled build wrote byte-identical files in
`editor-door-3` and `editor-console`. On base 9c0bf91c, settled against `--rust` (the editor still C++ in both), all 13 scenarios wrote
the same files, and every trace but `GrTrace` was identical. `GrTrace` also differs between two runs of the *settled* build: an editor line's
vertex flags are never written (below), so it does not count until that is settled.

**The new scenarios** (`tools/repro/`, for `tools/editor-run.mjs`):
- `editor-cancel` (Masad): the mode window's, the creature list's, the creature window's, the level item window's, the ambient window's,
  the parameter window's, the load window's and the save window's Cancel; the level item window's name (type-ahead: `Amethyst`, then
  `Aeros Medallion`) and count boxes with Tab; the ambient window's four number boxes with Tab (2.25 is written back as `2.2`, a roll-off of
  0.05 as `0.1`); the load window's name box typed exactly (`masad_script.tbl`: selected, Enter loads it) and as a prefix (no selection, Load
  hidden); the save window's Cutscene and Level radios. Each window is cancelled once and then used with OK, so the saved files show what
  Cancel left alone.
- `editor-door-3` (Khosani laboratory): the door window's sound box (typed `door`, Tab to Min range) and key box (type-ahead `Amethyst`,
  Tab to the sound box), Cancel, the key typed again and OK (`+Key: "Aeros Medallion"`); the click-object window: a record made with OK,
  then Remove (`lc_entry_clear` empties the record's object; the saved script still lists the door object at the end).
- `editor-console` (Masad): `render_s3d_navpoints` (on, off) and `remove_nav` through `[ConsoleKeys]` (`#ini ConsoleKeys Numpad1=remove_nav`)
  and `postkey`. The retail game has no console (docs/sum-exe/console.md), so this is the only way a player reaches the two commands;
  `editor-run.mjs --orig` now sets `#ini` lines for Sum.exe too. `remove_nav` emptied the name of every `$npc` navpoint no character
  uses, and Save then left those navpoints out of `masad_script.tbl` (50 lines fewer); the same in both exes.

**Coverage** (`link-build --profile-units game/unnamed_script_editor_0x4de0b0.cpp`, settled defines, the three scenarios merged): all 20 bodies
ran (regions run / regions: `script_character_uses_navpoint` 31/35, `script_remove_redundant_npc_navpoints` 19/19, `cmd_remove_nav` 1/1,
`cmd_render_s3d_navpoints` 21/24, the eight Cancel callbacks all regions, `door_lock_remove_cb` 7/7, `script_name_cb` 34/35, `ambient_field_cb`
26/28, `door_sound_inputbox_cb` 28/47, `door_key_cb` 34/37, `level_item_cb` 34/37, `level_item_count_cb` 13/15, `save_kind_radio_cb` 13/15).

**Running Sum.exe beside the 64-bit build (Observed).**
- Sum.exe's camera moves for seconds after a level script reload (Load) and after a creature is right-clicked, so a world click aimed
  then lands elsewhere; `editor-cancel` therefore does those last. Its Sum.exe runs did not reach a comparison today: one ended at
  start-up (the known `ExitProcess(0)`), one never reached the level from the menu, two missed `$npc037` while the camera turned.
- Two exes must never run in the test folder at once (docs/tools.md, `editor-run.mjs`); a settled run beside a Sum.exe run gave a cut
  `khosanilab_script.tbl` and a camera that differed from frame 2. Run one after the other, the 64-bit runs repeat frame for frame.

**`GrTrace` in the editor (Observed on the settled build run twice, `editor-actions-1`, `editor-door-1`).** State, pictures, OpenGL, screen,
sound, table image and files repeat; `GrTrace` differs from the frame the editor first draws its markers (frame 429, 778) in about 90% of
frames. The first differing call (`GrTraceDumpFrom`) is a `line_3d` whose second vertex's flags field (`gr_vertex::_unk1a`) holds stale bytes
(`f8f` in one run, `fef` in the other). editor_world traced it to `script_editor_draw_marker`, `gr_draw_sphere` and `gr_draw_arrow_3d`
(their vertices' flags are never written, in Sum.exe too) and settles it to 0 (`gr_line_3d_world`'s value) in its lane.

**Item 3, the lost `#Objects` records:** editor_files read the cause in the code (a loaded save leaves a party member's `start_navpoint`
NULL, and `script_write_objects` returns early for it). Confirmed on Sum.exe: after the menu's Load of `pt-01`, `cur_character`
(0x5fcc88) = 0x009086c8 and its `start_navpoint` (+0x34) = 0. So the records are lost in the original too; not a decompilation error.

**The porters' runs (Observed, 2026-12-21/22; each commit built as settled and `--rust`, every editor scenario on both, files and traces
judged by the lead's `judge13.mjs`; results in the round folder, `editor/results/`).**

| Commit | Build | Files | Traces | Planted faults, check |
|---|---|---|---|---|
| helper_b 437f9751 | `--rust --data editor_auto,editor_hand` | 13/13 identical | identical but GrTrace (stale flags, below) | |
| editor_files fc114375 | `--rust` | 13/13 identical | identical but GrTrace; one picture cell did not come back | `RustEditorFilesFault` 1 and 2 changed `masad_script.tbl`; `--rust-check`: 0 differences |
| editor_world 112ef94e | `--rust-check` on editor-objects, editor-door-1 | identical | identical | 0 differences in 43,783 and 87,821 compared calls |
| listbox 0da98226 | `--rust` | 13/13 identical | identical but GrTrace | |
| **main 4cdb55e8** (all of stage 2) | `--rust` | **14/14 identical** | **identical, GrTrace included** (editor_world's settle); editor-door-1 one picture cell, run again | see below |

- `editor-cutscene-del` (new, for editor_files a2eb5a69): a loaded cutscene script's character loses every action. `Sum-orig.exe`, the base's
  settled build and 4cdb55e8's settled and `--rust` builds wrote the same files byte for byte.
- `editor-cancel` on Sum.exe was not compared: `$npc037` is off screen in Sum.exe's camera, and after a right click Sum.exe's camera keeps
  turning while the wall-clock run goes on, so its later aimed clicks miss. The 64-bit builds repeat it frame for frame.
- Incidents (my own, 2026-12-21/22): the screen traces with draws are about 300 MB a run; three requests filled drive C: at 23:41
  (deleted once judged since); a second copy of one queue ran beside the first for 25 minutes (its runs were redone).
