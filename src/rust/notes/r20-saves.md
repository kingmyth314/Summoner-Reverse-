# Round 20, "saves": several quicksaves in turn (2026-12-26)

`[Game] QuicksaveSlots`, 1 to 10, default 3, read at each use (a change acts at once). Rust game only. Off = `QuicksaveSlots=1`.

## Step 0: the original
- **Observed** (code, `new_hud.cpp` `quicksave`, 0x40e7c0): the `*.sav` files are counted and 32 or more refuse, before the name `quicksave.sav` is even made. `quickload` (0x40e740) reads `quicksave.sav` only.
- **Observed** (`Sum.exe` with SummonerFix, 2026-12-26): 32 saves, `quicksave.sav` one of them, Ctrl+S: "No more savegame slots.", no file changed. With 31 the same key replaces `quicksave.sav`. So the original has this fault.
- **Observed** (`Sum.exe`): `quicksave2.sav` and `quicksave3.sav` are listed (newest first, by level and description like every save) and load. Ctrl+L still loads `quicksave.sav` when they are newer.
- **Observed** (`Sum.exe` and the Rust game of the base, the same): a write that fails halfway loses the old quicksave. `savegame::write` opens the file with "wb", which empties it, then writes. With bytes 100,000 and up locked by another program the
  game says "Error during quick save." and `quicksave.sav` is left with 0 bytes. The Save screen and the autosave write the same way (**Observed** in the code, not run).

## What it does now (`features/quicksave.rs`)
- **Files:** `quicksave.sav`, `quicksave2.sav` ... `quicksave10.sav`. `quicksave1.sav`, `quicksave02.sav` and the like are not the game's and are left alone.
- **Quicksave** takes the first missing file, else the oldest. With a full folder (32) and a new file needed: the oldest quicksave there is, else "No more savegame slots." as before. One that only replaces a file never asks for room (always on, also with 1).
- **Quick load** takes the newest. A file shorter than this game's saves (cut short by a failed write of `Sum.exe` or an older version) comes after the whole ones: the size decides, because the
  game reads a "header" from an empty file too, the one it read last. With 1 only `quicksave.sav`.
- **Slots lowered:** the files above the number stay and are not written again (only a full folder with a missing file may take one), but quick load still counts them, as long as the number is 2 or more. With 1 the game is the original: an older `quicksave.sav`
  is loaded even if `quicksave3.sav` is newer. The others are in the Load list.
- **Times:** `GetFileAttributesEx`, 100 ns, so two quicksaves in one second have an order. Equal times (copied files): the turn 1, 2, 3, 1 decides; if all are equal, 1 counts as the oldest and the last as the newest.
- **A failed write keeps the old file** (always on): the save is written as `quicksave.sav.tmp` and gets its name when it is complete (`MoveFileEx`, tried for up to a quarter of a second). On failure the `.tmp` is deleted; one left by a crash is no
  `*.sav`, is never listed, and the next quicksave writes over it. `FileTrace` names the file without `.tmp`, so traces compare with older ones.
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

## Not checked
- A disk that is really full, a crash or a power cut during the write. The failed writes above were made with a lock and with a file held open.
- Another program that holds `quicksave.sav` open and allows writing but not renaming: the quicksave now fails with the game's message and the old file stays, where the original wrote over it (Observed with a test program).
- The Save screen's and the autosave's own writes still empty the old file first; not changed.
- Vulkan; the languages other than English ("(Quick)" is not translated, as "(Auto)").
- The 13 scenarios ran before the rule for files cut short was added (it is only used with 2 slots or more); `writer-hud-keys` and `writer-saveload-playmenu-v3` were repeated after it.

For testers: while another window is in front the game stands still, takes no keys and `capture` times out, the base's exe too. Look at `foreground=` in `info` before believing a step that did nothing.
