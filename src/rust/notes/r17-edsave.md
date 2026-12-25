# Round 17, "edsave": the script editor as a setting, and a Save a player can use (2026-12-25)

Steps 4 and 5 of `round17-plan.md`. Code: `src/rust/pathfinding/src/editor_backup.rs` (new), its hooks in `editor_files.rs`
(`rs_editor_files_script_save_files`, `rs_editor_files_script_save`, `rs_editor_files_script_editor_list_scripts`), the key in `host_keys.rs`
and `input_os.rs`; the C++ `modern/keys.cpp` and `game/unnamed_input_0x4343a0.cpp`; SummonerFix `keys.c`; `summonerfix.ini`.

## The setting

`[Editor] Enabled=0`, `Key=ScrollLock`. With 1 the key opens and closes the editor in play and its windows get the mouse and the keys.
ScrollLock: neither the game's bindings nor the editor use it, and nobody types with it. `[Debug] ScriptEditorKey` works as before and now also
gives the input. The key that opened the editor closes it even when the setting was turned off in between. Agent mode still passes the input.

| Build | Input goes through | When |
|---|---|---|
| Rust | `rs_input_os_input_drain_events` | flag 0x80 set, and agent mode, the setting or the old key |
| C++, clang and VC6 `fixed` / `experimental` | `script_editor_gets_input`, asked by `input_drain_events` | the same, read when the editor opens |
| Sum.exe with SummonerFix | the CALL at 0x434440 goes to `EditorPollInput` (PollInputEvents, then `ui_process`) | written at the first press of the editor key, over the known bytes only |

The shipped configuration is unchanged (full strict sweep 2026-12-25: 5,618 match, 0 lost).

## Save

The original writes over the old files, refuses files still in a `.vpp`, and backs up only the script. Here, for each Save:

1. **Copies.** Every file it will change goes to `data\editor-backups\<date>_<time>\<level>\...` (one new folder per Save, `_2` within the same second);
   a packed one is taken out of the archive into `packed\`. `about.txt` there says how to put them back by hand.
2. **New files, aside.** The script is written under an unused `N.int` name and moved to `data\editor-backups\working\`. The two table writers are unchanged:
   while they run, `path_tables` and `path_tables_levels` point at the working folder, which holds a copy of the table. Each new file must be
   there, not empty and end in `#End` (the tables if the old one did).
3. **Exchange**, by renames only, undone in reverse if one fails. A Save that fails takes its copies away and leaves every file as it was; the editor's window says which file and why.

The results lie where the original puts them: new files in the game folder, the old script beside its place as `.bak`, old loose tables gone.
Reason to keep the place: `find_in_path` reads `data\...`, then the game folder, then the archives, and Save clears the first (Observed in code and in play).

A write-protected loose file is still refused with the original's message. A packed file is recognised by `File::get_attributes` = 3.
The dirty flags of the two tables are cleared only after the whole Save.

**Inferred, from the code:** writing a new file under a name that exists in an archive leaves the C file open (`File::close` takes the packfile's
branch), so the original's way would leave the script's last buffer unwritten until the exe ends. The temporary name avoids it. Not tried by itself.

`data\editor-backups\editor-files.txt` lists what the editor wrote or took away, with size, hash and the copy of what was there before its first Save.

## Undo (for the settings window)

- `int rs_editor_backup_count(const char *game_dir)`: how many files there are to undo; 0 = none. NULL = the exe's folder.
- `int rs_editor_backup_undo(const char *game_dir, char *text, int size)`: 0 = done, 1 = something could not be moved (try again). `text` gets a sentence.

The editor's files move to `<date>_undone\`; the files from before the editor are copied back. A file changed since by something else (other size or
hash) is left alone. Nothing is deleted.

## Load

The list now also shows the packed `_script.tbl` and `_cscript.tbl` files, after the loose ones, without repeating a name.

## Evidence (Observed, 2026-12-25)

- Unit tests of `editor_backup.rs` (7): packed and loose files, two Saves in one second, a locked file, an incomplete file, a stopped Save, undo with foreign and locked files.
- The 14 golden editor scenarios with the golden runs' settings (`[Fixes] Enabled=0`): every file and the list of changed files as in the golden set. (With the fixes on,
  `editor-masad` places two navpoints up to half a metre elsewhere; that run differs in the settings, the cause was not traced.) Run before the last edit, which touches undo only.
- `tools/repro/editor-clean.txt` (nothing loose): the three files are byte for byte the golden `editor-masad` ones, the second Save's script equals the first, and
  after the level is loaded again the new creature stands there with the level and type of the script.
- `tools/editor-player.mjs` (agent mode's own editor input off): `off`, `input`, `oldkey` on the Rust game, the C++ 64-bit build and Sum.exe with SummonerFix; `save`, `locked`, `cutscene` on
  the Rust game. The input check there compares pictures, in which other things move too; the pictures of the C++ build and Sum.exe were looked at (the object list is open).
- A new start with the editor off loads the edited script and has the creature; after undo the packed files are loaded and it is gone (file trace, state trace).
- The locked file's message fits its window.

## Not checked

- A real full disk (the incomplete file is tested with a short file). A loss of power in the middle of the renames: the old files then lie in `working\`, and
  the next Save keeps them as `<stamp>_unfinished\`; nothing puts them back by itself.
- The VC6 `fixed` build: built (unresolved 0), not run. The Save of the C++ builds and Sum.exe is the original's and was not run here.
- The two exported functions through the settings window (their Rust core was run on a real folder: `undo_in_folder`, an ignored test).
- A game folder that needs administrator rights.

The Save window proposes the level's name for a cutscene script too, also after another one was loaded (`masad_cscript.tbl` after `barbarian-intro`): not changed.

## Follow-up (2026-12-25): the two navpoints that moved, and what Save does to numbers

**The navpoints: the click, not Save (Observed).** It is no `[Fixes]` key: without the `[Fixes]` section the golden settings give the golden positions. It is
`[Display] GameWidth` / `GameHeight`: 1024x768 in the golden settings, Auto (the screen's shape) without them. The 4:3 picture stands in the middle of a wide screen, the
automatic one fills it, so the scenario's fixed pixel shows another piece of ground. The camera is the same bit for bit before both clicks, and in the automatic size the
new point stands under the cursor (picture). Nothing changed. Compare the editor scenarios with the golden files at `GameWidth=1024`, `GameHeight=768` only.

**Positions survive Save and load (Observed).** Masad with the edits, automatic size: all 114 navpoints read from memory before Save, from the file and from memory after the level is
loaded again: at most 0.005 apart, the file's two decimals; heading, layer, type and item the same. Without edits on nine more levels (1,466 navpoints: IonaExt02, Wolong2, lenele1aa,
sewer, Catacombs, rand-hills01, KhosaniLab2, Liangshan, jadetemple): every position as in the packed file, orientations within 0.000001.

**Save writes the running game's values: a new bug of the original, fixed in the Rust (`EDITOR_FIX: (new)`, `editor_values.rs`).** `script_write_objects` (0x4e9ce0) takes
a character's type and level from the living character. On entering a level `level_script_init` (0x4cc7e0) gives every creature not above the leader 0.8 to 1.2 times the leader's
level, and the script action "turn hostile" and a death change the type. A Save without an edit so wrote other `+Level:` numbers and added or dropped `+Monster`:
sewer 7 levels, other ones again at the next Save; Liangshan 15 levels, 16 to 19 became 20, and General Wentao's `+Monster`; Catacombs Carados'; Masad the barbarian's.
Now the parser notes both values, the creature window's OK forgets the ones the player changed, and Save writes the noted ones. The writer itself is unchanged: its caller
puts the values into the character for the time of the call. In the window the level box still shows the running game's level; OK without changing it keeps the file's.
The C++ builds and Sum.exe keep the bug (from the code; not run there).

Scenario `tools/repro/editor-values.txt`, checked by `tools/editor-values.mjs` against `tables.vpp`.

**Runs (Observed 2026-12-25, the 64-bit Rust game).** The three levels of the scenario and the nine-level runs: every `+Level:`, `+Monster`, `+Boss`, `+Team:` and `+Hidden` as packed,
the second Save the same bytes. The one difference left there is sewer's four `+Prop: "Dagger"` lines (G227, not fixed on this branch).
`tools/repro/editor-level.txt`: a creature from the file set to level 9 in the window: only its `+Level:` changes, 3 to 9.
The 14 golden scenarios: `editor-actions-1` to `-3`, `editor-masad` and `editor-console` differ from the golden files in one line, the barbarian's false `+Monster`, now gone;
`editor-objects` and `editor-c222` in that line and in what r17-edbug2.md predicts; `editor-door-1` to `-3` only in what it predicts; the other four are the same.
Unit tests 310 pass. Not run: a type (team) changed in the window on a creature from the file (unit test only), and a cutscene script whose creatures changed.
