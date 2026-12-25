# r17-edbug1: the script editor's save bugs C220, C221, G220, G221, G222, G227 (round 17 step 6, 2026-12-25)

## 1. What may differ from the golden files (written before the first fix)

From the files each golden scenario writes (`golden-2026-12-23/editor/*/out`) and the retail tables. Everything not named here must stay byte-identical.

| Scenario | Writes | Bugs touched | Predicted |
|---|---|---|---|
| editor-actions-1, -2, -3, editor-c222, editor-console, editor-objects | `masad_script.tbl` | none: no `+Prop:`, no creature on another kind of navpoint in Masad | identical |
| editor-masad, editor-cancel | `masad_script.tbl`, `masad.tbl`, `level_items.tbl` | G221, G222, C221 (the writers run): the script defines all 37 `$Ambient:` names, the section holds one script | identical; the file trace may differ (order of close and delete) |
| editor-door-1, -2, -3 | `khosanilab_script.tbl` | none | identical |
| editor-town | `lenele1b_script.tbl` | none (`+Prop:` only in lenele2aa) | identical |
| editor-cutscene | `barbarian-intro_cscript.tbl` | G220 widened: a party member with **no** start navpoint | **differs:** Joseph's `+No create` record, lost in the original, is written |
| editor-cutscene-del | `barbarian-intro_cscript.tbl` | the same; every action of Joseph's is deleted | **differs:** the barbarian's record comes back (he is dead, so the loader skipped it); Joseph's stays gone |
| editor-c221 (not golden) | was: a `0.int` without end | C221 | **differs:** no file but the script, an error message |

Two more lines were added after the fact, when the branches were merged: `editor-c221` now leaves the script unwritten too (edsave's Save is all or nothing); and
`editor-c222`, `editor-door-1`, `-2`, `-3`, `editor-objects` differ by edbug2's fixes (`r17-edbug2.md`), not by mine.

## 2. The fixes

Marked `// EDITOR_FIX: <id>` in `editor_files.rs`, `ls_common/common.rs`, `ls_common/internal.rs`, `path_assets.rs`, `vfile.rs`. New files: `editor_tables.rs` (the two tables rewritten as text, no
game needed, 8 tests) and `editor_keep.rs` (the side table, 2 tests). The C++ keeps every bug.

- **C220.** (1) Adding an action that needs a navpoint while the cutscene script has none: it starts with the level's last
  navpoint; without any navpoint it is refused with a line in the status bar. (2) "Die" for a creature without a death move (the cat): the chosen move is stored. (3) The Save window with Cutscene Script pressed and no script loaded: checked,
  but a player cannot reach it: a hidden button does not count as pressed (`is_latched`). What did happen: the button stayed pressed for the next cutscene script. It now comes up.
- **C221.** The table is read whole, the new text made in memory, and nothing is written if the section is missing or a record in it cannot be read. The result is the original's
  "Error occurred while writing". The old file is deleted only after the new one is written and closed (the original deleted it first).
- **G221.** *Not as planned* (the plan: write the foreign lines after the script's own). The lines are changed in place: a line stays byte for byte unless the open script defines its navpoint and its
  sound changed or went; new ones go to the end of the section. A new ambient navpoint takes the first name free in the open script, which can be another script's (`$ambient001` in `masad_v2`); such a
  navpoint with a sound gets a name free in the table as well. The level's own sound objects keep what they were.
- **G222.** The pointer is stale because the table parser looks a navpoint up only for the open script's items; the others keep what an earlier level left in the slot. The writer takes only the open
  script's items from memory; the rest of the section, comments included, is copied. An own item whose type or navpoint the game did not find keeps its text. Two fields are written as the game has them: the
  item name's case (`cloth gloves` becomes `Cloth Gloves`) and the script name's; as in the original.
- **G220.** *Not as planned* (the plan: by the navpoint's type). Whose record a character is depends on the table its start navpoint stands in: any navpoint of the level table, ambient ones too, gives a level
  record. An actor of the cutscene script with level actions cannot be named in the level script: nothing is written and a warning says whose actions are lost.
  A slot's old "hidden" is cleared when a new script object takes it.
- **G220, the cutscene side** (also found by edbug2). A party member's start is unset after a savegame load, and the original then wrote the record's actions without a header or
  dropped them. They are written as `+No create` with the start the file had, or `$player1-01`. `+No create` records whose character was not there when the script was loaded are kept as text and
  written back.
- **G227.** `+Prop:` is kept by character handle (`editor_keep.rs`). A handle is never used twice; an entry goes when its character is gone or its record is read again, so adding, deleting and
  reloading need no call. The same table keeps `+Hidden` and `+Trigger:` of characters without actions, which the original lost too (`wolong2_v2`).
- **New: a saved file stays open** (`vfile.rs`, `open_found`; edbug2 found it separately). Opening a file for writing whose name is also in a `.vpp` left the archive entry set, so
  `File::close` closed the entry and never the file: until the exe ended it was cut at a multiple of 4,096 bytes, and Load, or the level, stopped in a parse error box. The entry is now cleared. edsave's temporary
  names avoid it as well; both stand.

### Who still opens a file for writing by a packed name
From the code (every `File_open` with a write mode in the crate, 2026-12-25): the editor writes `N.int` (script) and `0.int` (tables) only, and the tables only while `Redirect` points at the working
folder, so no write goes round edsave's copies. Outside the editor: `console_commands.txt`, `automap_labels_temp.tbl` (the console) and the save games; none of these names is in `tables.vpp`, `summoner.vpp` or
`cutscene.vpp`.

## 3. Evidence (Observed, 2026-12-25)

"Before" is the Rust at `d5d48707` (it kept the original's bugs); "after" is the merged tree (this branch with `r17-settings-editor`: edsave, edbug2, setwin). The original exe was not run.

| Bug | Scenario | Before | After |
|---|---|---|---|
| C220 (1) | `editor-c220-navpoint` | access violation, read of 0x28 | the action is added, saved |
| C220 (2) | `editor-c220-die` | access violation in the action window, read of 0x1c | `+Action: "die" 1` for the cat |
| C220 (3) | `editor-c220-unload` | no fault: the Save window is the level script's | the same; the button is up |
| C221 | `editor-c221` | an endless file, stopped by the run's guard at 12.5 MB | "Error occurred while writing "masad.tbl". The old files are unchanged."; no file written |
| G220 | `editor-g220` | the rat's action without a record, which joins the character before | the rat's record at `$ambient038`; the level loads again and plays |
| G220 | `editor-g220-cutscene` | the fault not shown (that run added no level action) | the warning; the actor in the cutscene script, read back by Load in the same session |
| G220, party | `editor-cutscene`, `editor-save-load` | Joseph's record missing (golden file too) | written with `+No create`, `$player1-01`; read back, and equal in a second Save |
| G221 | `editor-g221-g222` | 37 `$Ambient:` lines of `masad.tbl` lost | all stay, one line added |
| G222 | the same | masad's three items a second time, at wrong navpoints | untouched, one item added; four items after a new load |
| G227 | `editor-g227` | `+Prop:` lost | stays |
| G227, the dead | `editor-g227-dead` | (this branch before the last fix) `IonaEXT`'s killed aspirant loses `+Prop:` once a cutscene script is read | both `+Prop:` lines stay |
| ambient numbers | `editor-k220-ambient` | a volume of 0.75 written as 0.8 (edbug2) | `25.0 0.75 2.0 0.0`; no other line of `masad.tbl` changed |
| open file | `editor-save-load` | after Save the cutscene script has 0 bytes on disk and the level script 34,171 of 35,723; `level` stops in an error box | whole files; Load and `level` work, a second Save writes the same bytes |

**Undo.** The Save of `editor-g221-g222`, then the settings window's undo button (by window messages) with the game running: the script and both tables are byte for byte the retail ones, the level loads
again and plays.

**Unedited Saves.** All single-player retail scripts (105, five to a run, each loaded and saved with both tables marked as changed; `mkall` lists them by the `.vpp`) and 11 scripts one by one, on the merged tree before the last merge (its Save
of type and level came after). No `$Ambient:`, `$Name:` item record, `+Prop:`, `+Trigger:` or action is lost. What still changes:
- order: `$player..` navpoints come first, doors in the level's order; spacing; the case of names; comments and commented-out blocks go (`IkaemosTopInt` 93 lines);
- numbers: the last digit of a few matrices, a navpoint's height set to the ground (up to 1.4 m, `Rand-Iceland01`), `+Plane:` renumbered as the game found it;
- `$npc007` of `lenele1b_v2` and `_v3`, defined twice, is written once; `+Team:` equal to the creature's own goes; a stray `$Num Navpoints: 60` goes;
- a `#Level:` heading is added to `level_items.tbl` for a level that has none (no records: harmless);
- `+Level:` and `+Monster` of the running game: fixed by edsave (G314).

**The no-edit check of edbug2** (`tools/editor-unchanged.mjs`, last merged tree): `sewer`, `IonaExt02`, `TempleInt`, `masad`, `wolong`, `jadetemple`, `Lenele3d`: 0 changed values in all three files, first and second Save;
`IonaExt02_v2` only its 48 `+Plane:` numbers. `editor-values`: sewer, Liangshan, Catacombs as packed.

**The golden scenarios**, all 14 on the last merged tree: `editor-cancel` and `editor-town` identical; `editor-cutscene` and `-cutscene-del` differ as predicted in section 1; `editor-masad`, `-actions-1` to `-3` and `-console` only by
the barbarian's `+Monster` (G314); `-c222`, `-door-1` to `-3` and `-objects` by edbug2's fixes. One difference I had not predicted, a blank line after a new level item, was a fault of mine and is fixed.

**The tree these results are from**: merged with `r17-settings-editor` at 0fb64413 (exe m7). Its 127 saved files are byte-identical to those of the build before that merge. One Save and then the settings window's undo, Observed: the script and
the two tables equal the packed files again.

## 4. Not checked
- The cutscenes saved were loaded in the editor, not played. Nothing was fought in the saved levels.
- C220 (1) with no navpoint at all; an own item whose type is unknown; two sounds at one navpoint: unit tests or code only.
- A skipped `+No create` record whose character comes back and gets new actions could be written twice (**Inferred**).
- The C++ and Sum.exe: from the code only, they keep all of this.
- The unedited Saves of all retail scripts were not repeated after the last merge.

## 4a. Two later fixes
- What is kept of a creature went when `living_from_handle` no longer knew it, which is so for the dead, whom Save still writes; now `obj_from_handle` (found by edbug2).
- `$Ambient:` numbers of an edited line have as many decimals as the loader needs to read the same number again (one, as before, if that is enough); a delay the same way in milliseconds.

## 5. The last small set (2026-12-25)
Before = the exe of the merged tree without these changes, after = with them; both in agent mode. Scenarios in `tools/repro/`.
- **Ctrl+S and the game's keys.** *Correction:* this note said that each Ctrl+S Save in the editor writes a quicksave too. That was wrong: with only the bar open the Save button takes the key. The game got it
  when an editor window was open (for example Ctrl+S pressed twice), and then wrote the quicksave (**Observed**, before); after an editor Load that crashed (exit 1), because `write_groups` read the name of a
  group leader who was gone. Now `hud_handle_keys` leaves the editor's keys alone while the editor is open and gets input (`script_editor_takes_input`, game flag 0x80), and `write_groups` skips a group without
  its leader and leaves out members who are gone. **Observed** (`editor-ctrl-s`): no quicksave while open, no crash; with the editor closed again Ctrl+S writes the quicksave.
- **The other game keys.** The editor uses, or a text box takes: 1 to 6, Q, R, I, S, H, L, X, C, M, Tab, Enter, Esc, Space (also with Ctrl or Shift): blocked. Before, `editor-hud-keys` opened the inventory,
  the journal and the status screen, undrawn, behind the editor; now the screen stays 0, and I opens the inventory once the editor is closed (**Observed**). Left to the game, because the editor does not know
  them: F1 to F9, F12, Num Lock, the camera's arrows and the middle mouse button. F1 to F4 can therefore still open a screen that is not drawn (**Inferred**, code).
- **G221, an ambient navpoint deleted or renamed.** Confirmed: the level table was not marked, not written, and the sound was missing after the next Load (**Observed**). Now it is marked; a renamed navpoint
  takes its sound along (`editor-ambient-rename`), and the old name's line goes only when no other script of the level (`<level>_*script.tbl`, loose or packed) defines that name, because nearly all retail
  lines are shared (`editor-ambient-rename-shared`).
- **G220, a `+No create` record written twice.** Confirmed: a cutscene script loaded while a character is not there, who then is back and gets an action. Two records were written, and after the next Load and
  Save the seven old actions were gone (**Observed**, `editor-no-create-back`). Now one record has the old actions, then the new.

**Not checked:** a real keyboard (the keys were sent as window messages); the player's way of opening the editor (`[Editor] Enabled=1`), the same function by the code; loading a save made while a group had
lost a member or its leader.

**Found, not changed (Inferred, code):** a new ambient navpoint without a sound that takes a name another script's line uses gets that sound at the next load.

**The last exe:** all of the scenarios of this note again. The 14 golden ones wrote the same files as before this set, except `editor-objects`: it deletes `$ambient006`, so `masad.tbl` is now written too, with
the same content as the game's (other scripts of the level have the name). Ordinary play, `writer-hud-keys` (Ctrl+S and Ctrl+L included), `hud-hotbutton`, `keys-editor-console`: state, pictures, OpenGL calls,
renderer calls, screens, tables and files identical before and after, and identical to the golden set's own exe played in the same test folder (**Observed**). They differ from the stored golden traces in this
folder, and so does the golden exe: the folder, not the game.
