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
