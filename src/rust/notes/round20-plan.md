# Round 20: comfort and modding (plan, 2026-12-26)

Ideas 2, 7, 8 and 9 of `ideas-2026-12-25.md`. The owner asked for all ideas on 2026-12-25 and for this plan on 2026-12-26, and started the round the same day. Rust game only; the C++ and `Sum.exe` stay as they are.
Not in this round: anything for the controller (last of all), the bigger interface (21), how fighters behave (22).

## What the code says today (Observed in the code, 2026-12-26; nothing run for this)
- **Quicksave** (`hud.rs`, `rs_hud_quicksave`) always writes `quicksave.sav`, and refuses when the save folder holds 32 files or more, before it looks whether it would only replace its own file. The Load screen lists the newest 32 (`rs_saveload_scan_saves`).
  Rotating files exist for the autosave (`features/pure.rs`, `autosave_pick`: the first missing, else the oldest).
- **Item text** (`items.rs`, `rs_ring_format_info`): value, damage or protection, speed, skills, resistances, stats. Nothing there compares two items.
- **Files** (`vfile.rs`): a table of 512 search paths, looked through by extension in the order they were added, the packed files beside them. Some code asks the packed files directly (`parse_strings.rs`, `rs_files_packfile_read_whole_file`).
- **Script editor:** a Save makes backups, and all changes can be undone from the settings (round 17). Inside the editor there is no undo, and it edits only the level the game is in.
- **Save editor:** a C program, 3,993 lines with its tests; engine (`saveedit.c`) and window are apart. It never overwrites a file.

## Lanes, stage 1 (five agents, each in its own worktree and test folder)
| Lane | Builds | First question to answer (step 0) |
|---|---|---|
| **saves** | `QuicksaveSlots` (1 = the original): `quicksave.sav`, then `quicksave2.sav` ...; quick load takes the newest. A quicksave that only replaces a file no longer fails on the 32 limit | Does `Sum.exe` refuse in the same case (then it is a bug for `game-bugs.md`)? Does it load the extra files? |
| **items** | A. In inventory and shop: the item beside what the chosen member wears, each value with its difference. B. A key that shows the names of chests and dropped items nearby while held | Which slot counts for rings and two-handed weapons? Which keys are free in the standard layout? |
| **mods** | `mods\<name>\` with loose files or `.vpp` and a small `mod.txt` (name, author, text); on, off and order; a list of files that two mods both change | Every way the game opens a file, and which of them pass the search paths by |
| **editor** | Undo and redo inside the editor; a list of all levels to open | What one action changes (tables, script, objects), and whether a copy per action is small enough |
| **savecore** | The save editor's engine in Rust, no screen yet | none: the C engine is the reference |

## Stage 2 (after the merge of stage 1)
- **Screens:** the page Mods, and the save editor as a screen of the game, from the parts of the settings pages. Reached from the Load screen.
- **Editor with mods:** the editor saves into the folder of the mod that the level came from, or into a mod the player names. Without this, a save into the game folder would be hidden behind the mod.

## Rules for the design
1. No game file is ever changed or moved by a mod. Taking the folder away gives the original back.
2. A mod holds data only; the game never runs a program from it. Names in `mod.txt` cannot lead out of the mod's folder.
3. A broken mod must not keep the game from starting: it is left out, and the page says why. Start with all mods off: a command line switch.
4. The save editor always writes a new save and never changes the one that was opened.
5. The loot key shows only what the player could already see or click: nothing hidden by the story, nothing behind a closed door.
6. New settings go into the one table (`settings/table.rs`). New screens work with mouse and keyboard, at 640x480 up to 4K.
7. Lane borders: `table.rs` and `game_page*.rs` get entries only; a change to `vfile.rs` belongs to **mods**, to `inventory.rs` and `shops.rs` to **items**, to `hud.rs`'s two quicksave functions to **saves**.

## Checks
- With the new features off, the game must play as before: the 421 OpenGL and 30 Vulkan scenarios, compared with round 19's results. The scenarios switch the new features off by name.
- **saves:** full folder, folder without any quicksave, the files loaded in `Sum.exe`; saves both ways as in round 19.
- **items:** every item type of the tables through the comparison (no text may overflow; the original's buffer is 256 bytes), all languages' longest words.
- **mods:** a mod for each kind of file (table, script, texture, sound, level); two mods with the same file; a cut-off `.vpp`; a missing `mod.txt`; a save made with a mod and loaded without it.
- **editor:** the 14 scenarios; undo back to the start gives files byte for byte as before; redo the same.
- **savecore:** the Rust and the C engine write the same bytes for the same edits on every test save.

## Order if something slips
savecore and its screen can move to a later round without holding up anything else. mods comes before the editor's second half.

## Decided by the owner (2026-12-26)
The comparison and three quicksaves are on from the start; both can be switched off. Mods and the script editor stay off until the player turns them on.

## Result (2026-12-26)
All five lanes and stage 2 done. Checks and what was not tested: docs/future/rust-port.md, Round 20.
