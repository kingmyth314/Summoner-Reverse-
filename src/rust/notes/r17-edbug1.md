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

