---
title: Save editor
nav_order: 6.46
---

# Summoner Save Editor (`SummonerSaveEditor.exe`)

**Status (2026-10-21):** built and tested without the game. The engine gives the same bytes as
`tools/savedit.mjs` on 41 test saves, and the window was driven through window messages on copies of saves. A
person has not yet clicked through it, and no save it wrote has been loaded in the game yet.
*Updated 2026-12-21:* both are **Unknown** since 2026-10-21: no page records a person clicking through the app, or a save the
app itself wrote being loaded in the game, after that date. (The item test of 2026-11-08 below loaded saves with added items;
this page does not say whether they came from the app or from `tools/savedit.mjs`.) See "Still needs a person" below.

A window for players to change a save: description, party gold, each party member's level, experience, HP, AP,
skill points and skills, the party inventory, and story flags. **It always writes a new save file and never
overwrites one**: the engine opens its output with `CREATE_NEW`, and the opened save is refused as a target.

{: .warning }
**Items added before 2026-11-08 do not work.** Until then the editor wrote every item it added with 0 charges,
and the game will not use an item at 0 charges: an added Healing Elixir, for example, stays in the inventory and
heals nothing. The current editor writes items correctly. To repair a save edited with an older build, run
`saveedit.exe old.sav fixed.sav --fix-charges` (or `node tools/savedit.mjs old.sav fixed.sav --fix-charges`) and
load `fixed.sav`; nothing else in the save changes. Details under **Inventory** below. Since the fix, every one
of the game's 521 items was added to a save and loaded, and each of the 42 that can be used (potions, scrolls, books)
was used in the game successfully ([Tools](tools.md), 2026-11-08).

{: .warning }
With Windows 11's Smart App Control on, Windows may refuse to start this unsigned program (on the development PC
it blocked a fresh build on 2026-10-21; see [SummonerFix](summonerfix/index.md)).

Build: `tools/build-saveeditor.ps1` (LLVM-MinGW, as SummonerFix) into `build/saveeditor/`: `SummonerSaveEditor.exe`
(the window), `saveedit.exe` (the same command line as `tools/savedit.mjs`) and `app_test.exe`. Source:
`src/saveeditor/` (the library `saveedit.c` / `.h`, the window's model and the app; the library's API and
design are in `src/saveeditor/NOTES.md`).

## In the 64-bit game

*Added 2026-12-26.* `Summoner-x64.exe` has the save editor built in. Turn on "Save editor" on the settings page Extras (`[Game] SaveEditor=1`); the Load screen then has a button
"Edit a copy (E)". It changes the same things as the program below, shows every change before it writes, and **always writes a new save**. It needs no other file.
**Observed** (2026-12-26): edits to all 67 test saves gave the same bytes as `saveedit.exe`, and all 67 new saves were loaded in the Rust game and in `Sum.exe` with the changed values.
Saves made with a mod that changes the items can only be edited while that mod is on.

{: .warning }
**Faults of the program below, found 2026-12-26; the one in the game does not have them.** An absurdly large number for HP or maximum HP (above about 3.4 followed by 38 digits) writes a broken value.
Some damaged saves are opened as if they were good. `--add-item` for a "Tail of the Rokhul" that the party already holds writes a second entry, which the game loses on loading.

## Use

![The save editor's Party page](assets/screens/save-editor.png)
*SummonerSaveEditor.exe on a test save, the Party page, 2026-11-03.*

Copy `SummonerSaveEditor.exe` into the game folder, next to `Sum.exe`. It uses:

- `savegame\` in its folder: the Saves page lists every `*.sav` there, newest first (file, description,
  level, date). Double-click or **Open**; **Open other file...** for a save anywhere else.
- `tables.vpp` in its folder: names of items and story flags. Without it the Saves page says so; description,
  gold and the party can still be edited, item counts cannot (an item is named for the library by its name),
  and story flags are not offered (the library needs `events.tbl` to place them).

Command line (optional, mainly for tests): `--game-dir DIR` (instead of the program's folder), `--tables
FILE.vpp` (instead of `tables.vpp` in the game folder), `--open FILE.SAV`.

Pages:

- **Description and gold**: the description shown on the Save/Load screens (up to 255 Latin-1 characters;
  others are refused with a note in the status line) and the party gold.
- **Party**: one entry per party member (type-7 record, named Joseph, Flece, Jekhar or Rosalind when the hash
  matches). Level, XP, HP, max HP, AP, max AP, skill points (disabled when the record has no skill-point
  dword) and the 36 saved skill bytes. The skill names are strings of `Sum.exe`, not of the tables, so the editor
  reads them from the game's exe in its folder at start-up: `Sum.exe`, else `Sum-orig.exe` or another `Sum*.exe`
  there (a test folder keeps the original under another name), each checked against v1.40's `skill_names` table at
  `0x595b64` (the count 84 and the first name). A row shows the name as the game spells it ("Sword weapons"), the
  saved value, and the value as the Character screen shows it: hundredths, so 10 is level 1.0, and Speed as a
  percentage (11 = 110%). Without the exe the rows are "Skill 3" and so on. Pick one, type 0-255, **Set**.
  `app_test --sum-exe Sum.exe` checks the names; the UI test copies the game's exe in as `Sum-orig.exe`.
  (Changed 2026-10-21 after the user's click-through: the rows had shown ids such as `skill 0x03`.)
- **Inventory**: one row per item type held (counts of repeated entries added up), with **Set count** and
  **Remove**; **Add** takes a name from the save's own item types (the ITEM chunk; the combo box can be typed
  into, the name must match one of the list). Rows show "added", "changed" or "removed". Items without a name
  in the tables are shown by hash and cannot be changed. **Correction (2026-11-08):** an item added or newly set
  here before 2026-11-08 was written with 0 charges, and the game will not use an item at 0 charges: such a potion
  stayed in the inventory and healed nothing (**Observed**). The editor now writes the item's full charges, and an
  item of more than one charge (a Cleansing Elixir) is set to 1, since the game never stacks it. A save edited
  before can be repaired with `saveedit.exe --fix-charges` or `node tools/savedit.mjs ... --fix-charges`.
- **Story flags**: the levels that have flags (the save's level is selected first) and their flags with
  check boxes, named as in `events.tbl` (`flag N` when a name is empty). A flag whose name is empty, has
  leading or trailing blanks, or repeats an earlier flag's name in its level cannot be named for the library
  and is marked "cannot be changed". Setting a flag that is a quest's `+Invalidate:` flag also removes that
  quest from the journal (the library does it, as the game does).

Status line: the number of changes not saved yet. **Undo all changes** goes back to the save's values.
Closing or opening another save with unsaved changes asks first.

Saving:

- **Save as summonerN.sav**: the first `summonerN.sav` (N = 0, 1, 2 ...) that does not exist in the folder of
  the opened save. The game names its slots `summoner%d.sav` plus `quicksave.sav`
  (`docs/sum-exe/savegame.md`, "Saving and loading").
- **Save As...**: any new name. An existing file, or the opened file, is refused (never overwritten).
- Every change becomes one edit of the library's list, in this order: `desc`, `gold`, then for each changed
  member `member I` and its fields and `skill ID=VALUE`, then `set-item-count Name=N` for each item type whose
  total changed (the save's rows in order, then new rows), then `flag LEVELINDEX:NAME=0|1`. A field is sent
  as the text typed, so the library's checks and messages apply (`--gold needs a whole number ...`).
  `se_apply` applies the list all or nothing on a copy; on a refusal the message box shows the library's
  message and nothing is written. On success the message box shows where the file went and the library's
  change log, and the editor opens the new save (so the next save goes to the next slot).

## Tests

All three run without the game, on a folder of **copies** of saves (never a game's `savegame` folder):

1. `node tools/saveedit-test.mjs --corpus DIR`: (a) a round trip, load and write with no edit, must give a
   byte-identical file for every save; (b) a differential test: 76 cases (71 before 2026-11-08) (description, gold, items, flags by name
   and by index, every member field, skills, combined edits, the table options, and refusals) run with the Node
   engine and with `saveedit.exe` on every save, and the outputs must be byte-identical. Results on 41 test saves:
   41/41 round trips, 2,813 runs, 0 failures.
2. `build/saveeditor/app_test.exe --tables Summoner/tables.vpp --out DIR SAVES...`: the window's own "changes to
   edit list" code against `tools/savedit.mjs` with the same edits: 398 pass, 0 fail.
3. `tools/saveeditor-uitest.ps1 -Corpus DIR`: starts the built window on copies and drives it with window messages
   (no mouse): seven changes across four pages, saved to the offered slot and compared with `savedit.mjs`; a
   refused value writes nothing; it closes cleanly. It passed on 2026-10-21 from the first build; from the
   repository's build Smart App Control refused to start the program, so it waits for that decision.

## Still needs a person


- Real mouse and keyboard use: clicking check boxes (the test sets the state image by message), typing in the
  item combo box, Tab order, Enter in the edit boxes, scrolling the long lists.
- The two file dialogs (Save As..., Open other file...) and the Save As refusals (existing file, the opened
  file); the Undo button's question; switching party members in the list box and editing a second member's
  fields by hand; Remove on the Inventory page.
- High DPI: the app is not DPI-aware, so Windows scales it (blurry at 150 %, but laid out right).
- Loading a save written by the app in the game (back up the savegame folder first; the new file goes next to the opened save): the bytes are
  those of `savedit.mjs` for the same edits, but the app's own files have not been loaded in the game.
