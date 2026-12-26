# Round 20, "saves": several quicksaves in turn (2026-12-26)

`[Game] QuicksaveSlots`, 1 to 10, default 3, read at each use (a change acts at once). Rust game only. Off = `QuicksaveSlots=1`.

## Step 0: the original
- **Observed** (code, `new_hud.cpp` `quicksave`, 0x40e7c0): the `*.sav` files are counted and 32 or more refuse, before the name `quicksave.sav` is even made. `quickload` (0x40e740) reads `quicksave.sav` only.
- **Observed** (`Sum.exe` with SummonerFix, 2026-12-26): 32 saves, `quicksave.sav` one of them, Ctrl+S: "No more savegame slots.", no file changed. With 31 the same key replaces `quicksave.sav`. So the original has this fault.
- **Observed** (`Sum.exe`): `quicksave2.sav` and `quicksave3.sav` are listed (newest first, by level and description like every save) and load. Ctrl+L still loads `quicksave.sav` when they are newer.
- **Observed** (`Sum.exe` and the Rust game of the base, the same): a write that fails halfway loses the old quicksave. `savegame::write` opens the file with "wb", which empties it, then writes. With bytes 100,000 and up locked by another program the
  game says "Error during quick save." and `quicksave.sav` is left with 0 bytes. The Save screen and the autosave write the same way (run in the second step, below).

## What it does now (`features/quicksave.rs`)
- **Files:** `quicksave.sav`, `quicksave2.sav` ... `quicksave10.sav`. `quicksave1.sav`, `quicksave02.sav` and the like are not the game's and are left alone.
- **Quicksave** takes the first missing file, else the oldest. With a full folder (32) and a new file needed: the oldest quicksave there is, else "No more savegame slots." as before. One that only replaces a file never asks for room (always on, also with 1).
- **Quick load** takes the newest. It passes over a file that is not a whole save (second step, below). With 1 only `quicksave.sav`.
- **Slots lowered:** the files above the number stay and are not written again (only a full folder with a missing file may take one), but quick load still counts them, as long as the number is 2 or more. With 1 the game is the original: an older `quicksave.sav`
  is loaded even if `quicksave3.sav` is newer. The others are in the Load list.
- **Times:** `GetFileAttributesEx`, 100 ns, so two quicksaves in one second have an order. Equal times (copied files): the turn 1, 2, 3, 1 decides; if all are equal, 1 counts as the oldest and the last as the newest.
- **A failed write keeps the old file**, for every save: second step, below.
- **Load screen:** the rows read "(Quick) Level", as the autosaves' "(Auto) Level"; the description is "Quick save", "Quick save 2", "Quick save 3". With 1 there is no mark.
- **Save screen** (2 or more): the quicksaves are left out, as the autosaves are, since the next quicksaves would replace a save the player puts there. They still count for the 32: no "<New Savegame>" row in a full folder.
- **Settings:** page Game, heading "Quicksave"; the Windows window's page Features.

`savenow` (agent command) still writes `quicksave.sav`. No Continue button exists.

## Evidence (all Observed, 2026-12-26, real keys posted to the window unless said otherwise)
Exe of this branch, 1600x1200 window, copies of `testsaves/`:
- **The turn:** folder without a quicksave and no key in the ini: files 1, 2, 3, 1, 2, 3, 1 in seven quicksaves; a deleted file 2 is written next; two quicksaves in one second go to two files.
- **Quick load:** the newest of three (world map, then Masad); with three equal times file 3, and the next quicksave took file 1; an empty newest file is passed over for the next.
- **3, then 1, then 3, then 2 while the game runs:** 1 writes and loads only `quicksave.sav` although `quicksave2.sav` is newer; back at 3 the oldest is taken; 2 leaves file 3 alone.
- **Full folder:** all three there: the oldest is replaced; only file 1 there: it is replaced; no quicksave: "No more savegame slots."; with 1 and 34 files: its own file is replaced, and with only `quicksave2.sav` there it refuses. No other save changed in any step
  (hash and time of every file compared).
- **Failed writes:** the new file locked from byte 100,000, and the old file held open by another program: "Error during quick save.", the old quicksave unchanged; the next quicksave works and no `.tmp` is left.
- **`Sum.exe`:** the Rust game's `quicksave2.sav` and `quicksave3.sav` are listed ("Quick save 2", "Quick save 3") and load; its own quicksave loads in the Rust game with Ctrl+L.
- **Pictures looked at:** the Load and Save screen and the settings page at 640x480, 1024x768 and 1920x1080; the Windows window's page. A long level name with "(Quick)" ends in "...".
- **With `QuicksaveSlots=1` against the base's exe** (state, files, picture every 60 frames, OpenGL calls), 13 scenarios identical: `writer-hud-keys`, `ai-savenow`, `features-widescreen-keys`, `save_check-saves`, `writer-files-save-reload` and `-console`,
  `writer-harm-ice-coffin-save`, `writer-records-save-effects`, `saveload-delete-yes`, `writer-files-saveload-screens-v2`, `writer-saveload-newslot`, `-playmenu-v3`, `-mainmenu-v2`.
- **New scenario** `tools/repro/quicksave-slots.txt` (three slots): two runs are identical; the base's exe differs from it in the files, 3 of 21 pictures and 160 frames of OpenGL calls, so the comparison sees the feature.
- **Tests:** six in `features/quicksave.rs`; nine faults planted in the choices one at a time, each caught.

## Second step (2026-12-26): every save, and damaged files
Both are always on, without a setting; `console_saves.rs`.

- **Writing.** `rs_console_saves_savegame_write` (0x4d1c40) is now itself the safe writer, so all its callers have it: quicksave, Save screen (new and over an old one), autosave, the console's `savegame`, the agent's `savenow`. The file is written as
  `<name>.sav.tmp` and gets its name when it is complete (`MoveFileEx`, tried for up to a quarter of a second). On failure the `.tmp` is deleted. One left by a crash is no `*.sav`, is never listed, and the next save of that name writes over it.
  `FileTrace` names the file without `.tmp`, so traces compare with older ones. No other code writes over a save (**Observed**: every use of `path_savegame`); the save editor's engine only makes new files. The battle mode does not save.
- **Messages** are the original's: "Error during quick save.", "Autosave failed.". The Save screen has none: after a failed write it just stays open (**Observed** in `Sum.exe` too).
- **Reading.** `read_info` (0x4d2800: Load and Save list, quick load, `loadgame`) and `read` (0x4d25b0) refuse a file shorter than this game's saves (270,755 bytes with the retail tables); both refuse one without a valid header (`read` returned -1, which its caller took for a loaded save).
  Such a file is not listed, is never loaded, and keeps its name (a new save never takes it); quick load goes on to the next. The size is the open file's, so a whole save causes no other file access than before.

What each kind of damaged file does (**Observed**, 2026-12-26; the files lay between whole saves; "before" = the exe of round 19):

| File | `Sum.exe` | Rust, before | Rust, now |
|---|---|---|---|
| 0 or 100 bytes | not listed | not listed | not listed |
| full size, header overwritten | listed with the level, hours and description of the save before it; loading it crashed at `0x4fb643` (world map) | not listed, but Ctrl+L left the game for the main menu | not listed, Ctrl+L does nothing |
| whole header, cut off behind it (100,000 or 512 bytes) | listed like a whole save; loading it ends in the main menu, the running game is lost | the same | not listed, Ctrl+L does nothing |

**Correction:** the first version of this note said that the game reads a "header" from an empty file, the one it read last. That is wrong: the short read is an error that `File::close` returns, and `read_info` returns 0 (`0x4d2887`). The previous save's data does
appear, but for a full-size file with a bad header, and from the stack, not from the file buffer.

Runs (**Observed**, posted keys and clicks, copies of test saves, every file's hash and time compared):

| Bytes 100,000 and up locked by another program | `Sum.exe` | Rust, before | Rust, now |
|---|---|---|---|
| Save screen, over an old save | old save 270,755 -> 0 bytes | the same | old save unchanged |
| Save screen, new save | a 0-byte file stays | the same | no `.sav` |
| Autosave | - | old autosave -> 0 bytes | unchanged |
| `savegame summoner0` (console) | not run | -> 0 bytes | unchanged |
| `savenow` | - | not run | unchanged |

Also now: old file read-only, or held open without the right to replace it: unchanged, as before the change. A 300,000-byte `.tmp` lying there: not listed, replaced, gone after the save. Saving works again after each failure.
(In the locked runs an empty `.tmp` stayed, because the test program itself held it open.)

Against the exe of round 19 with `QuicksaveSlots=1` (state, files, pictures, OpenGL calls), 14 scenarios identical: the 13 above and `ls_core-save-load`. After a last one-line change (`read` returns 0 for a bad header) `writer-files-save-reload`,
`writer-saveload-mainmenu-v2` and `ls_core-save-load` were repeated, identical; `quicksave-slots` twice, identical. `writer-saveload-newslot`, `-playmenu-v3` and `-mainmenu-v2` write **no** save in either exe (`FileTrace`: 0 files), so they do not test the Save screen's
writing; the runs above did. `tools/repro` has no scenario that writes from the Save screen.

## For game-bugs.md (faults of the original, ready to copy)
1. **A full save folder refuses the quicksave that would only replace its own file.** `quicksave` `0x40e7c0`: the `*.sav` files are counted, `cmp esi, 0x20` at `0x40e849`, before the name is made at `0x40e891`. **Observed** code; **Observed** in `Sum.exe` (2026-12-26): 32 files, `quicksave.sav` one
   of them, Ctrl+S: "No more savegame slots.", no file changed; with 31 it is replaced. Fixed in the Rust game (`features/quicksave.rs`).
2. **A save that fails halfway destroys the old one.** `savegame::write` `0x4d1c40`: `File::open` with mode 2 (`push 2` `0x4d1d64`, call `0x4d1d76`; "wb" empties the file), the write at `0x4d1da2`, the error seen only at `File::close` `0x4d1dab`. **Observed** code; **Observed** in `Sum.exe` (2026-12-26): bytes 100,000 and
   up locked by another program, Ctrl+S: "Error during quick save.", `quicksave.sav` 270,755 -> 0 bytes; the Save screen over `summoner0.sav`: 270,755 -> 0 bytes and **no message**, the screen just stays open. *Inferred*: the same with a full disk. Fixed in the Rust game (`console_saves.rs`); the missing message is not.
3. **A save with a bad header is listed as the save before it, and loading it can crash.** `read_header` `0x4d29f0` returns -1 without writing the names when the tag or the version is wrong (`0x4d2a12`, `0x4d2a2b`, `0x4d2a31`); `read_info` `0x4d2800` passes it on; `saveload_scan_saves` tests only for 0 (`0x42593e`) and looks up its
   uninitialised locals, which hold the names of the save before; `quickload` does the same (`0x40e78a`). While loading, `savegame::read` `0x4d25b0` returns the -1 too, and `state_game_enter` tests `!load_pending()`, so the level starts as if the save had been read, without a party. **Observed** code; **Observed** in `Sum.exe` (2026-12-26, twice): a full-size file with its first 512 bytes overwritten, listed after a World Map save as "World Map 00:37" with that save's description; loading it: access violation at
   `0x4fb643` in `ls_worldmap1_init` (`cur_character` `0x5fcc88` is NULL). Ctrl+L with such a `quicksave.sav`: the running game ends in the main menu. An **empty** file is not affected. Fixed in the Rust game.
4. **A cut-off save is listed as whole; loading it ends the running game.** `read_info` reads the header only (`0x4d2879`); `savegame::read` `0x4d25b0` finds the short file after the level has been changed, and the game goes to the main menu. **Observed** code; **Observed** in `Sum.exe` (2026-12-26): files of 100,000 and of 512 bytes from the list, and
   100,000 bytes with Ctrl+L. Fixed in the Rust game.

## Not checked
- A disk that is really full, a crash or a power cut during the write. The failed writes above were made with a lock and with a file held open. The new file is flushed to the disk before it is renamed (added by the lead at the merge, 2026-12-26); a power cut itself was not tried.
- Damage behind the header in a file of full size is found only while loading, as in the original (main menu).
- Another program that holds `quicksave.sav` open and allows writing but not renaming: the quicksave now fails with the game's message and the old file stays, where the original wrote over it (Observed with a test program).
- Vulkan; the languages other than English ("(Quick)" is not translated, as "(Auto)").

For testers: while another window is in front the game stands still, takes no keys and `capture` times out, the base's exe too. Look at `foreground=` in `info` before believing a step that did nothing.

## Added by the lead at the merge (2026-12-26)
The Save screen now says when a save failed ("The game could not be saved. Your earlier saved games are unchanged."), for a new save and for one over an old save (`saveload.rs`, `save_or_say`). **Observed** in the game with the bytes from 100,000 on locked by another program: both cases show the message, the old
file keeps its content, the next save over it works. The original says nothing.
