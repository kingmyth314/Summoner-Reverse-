# editor-trial: the script editor played and its files compared (round 12, 2026-12-20)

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
