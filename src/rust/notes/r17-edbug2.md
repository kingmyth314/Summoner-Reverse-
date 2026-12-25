# Round 17: the script editor's own bugs, windows and world editing (edbug2)

C222, G223, G224, G225, G226, K220, K221, K222, in the Rust only (the C++ keeps them: it is the reference). Each fix is marked
`// EDITOR_FIX: <id> <short>` in `editor_world.rs`, `editor_windows.rs`, `editor_files.rs` (one function); the logic that needs no game is in
`editor_logic.rs`, with tests.

## The golden scenarios my bugs touch (written 2026-12-25, before the first fix)

Read from the 14 scenarios and the files they write (golden set of 2026-12-23). A difference not predicted here is a fault of mine.

| Scenario | Bug | Predicted difference in the written files |
|---|---|---|
| `editor-c222` | C222 | `masad_script.tbl`: the golden file holds the 751st navpoint, `$camera001`; it goes. The count stays 750 |
| `editor-objects` | G223 | `masad_script.tbl`: today the deleted `$npc037` was the start of the dead Barbarian Fighter, who is written at `$npc038`; now the delete is refused, `$npc037` stays and he keeps it. All later navpoints sit one index higher, so the scenario's pokes at fixed addresses reach the neighbour: positions and names of the scenario's own new navpoints differ too |
| `editor-door-1`, `-2`, `-3` | K220 | `khosanilab_script.tbl`: `prisonlid01` keeps its `+Open sound` / `+Close sound` lines (today OK drops both, as the folder has no loose door sounds); in `-2`, which types numbers, with the typed numbers |
| `editor-cutscene-del` | G224 | none in the files (the save is of the cutscene; the level table's lost record shows only when the level is saved) |
| `editor-masad` | G226 | none in the files (`+Level: 3`, the team and type as today); the rat's running stats differ |
| `editor-cancel` | G225, G226 | none (the creature window is cancelled, no item is removed) |
| `editor-actions-1`, `-2`, `-3`, `editor-console`, `editor-cutscene`, `editor-town` | - | none |

K221 and K222 change the picture and the focus only.

## The fixes

- **C222.** `add_camera_navpoint` refuses at 750 with the other modes' message.
- **G223.** "In use" also asks the dead characters, the cutscene script (records whose character still exists: the others are never saved) and the
  level items of the open script; the shift moves the same three. Only the open script's items: the table reader looks a navpoint up for those
  alone, so the others' pointers are stale (G222). Every other holder of a navpoint pointer, searched in the whole crate on 2026-12-25
  (**Observed** in the code): `level_info.player_starts`, Machival's seven and Evil Joseph's five teleport points, Evil Urath's ten, the world
  map's eight places. They are of the running game and never saved, so they are moved with the records but do not refuse a Del. Doors, respawns,
  summons, AI goals and the level scripts keep positions or names only.
- **G224.** The emptied script leaves the table it is in, and `cutscene_object` / `script_object` of the living and dead characters follow the
  records down (the original left the numbers stale in both tables; the game indexes the records with them).
- **G225.** The navpoints' and the item objects' record numbers are lowered after a removal.
- **G226.** OK calls the loader's `scale_stats_to_level`. Level 0 is the leader's level, at most the script's `+Levelcap`, as the loader has it.
  More than the plan: a team that was not changed leaves the type alone (OK turned a boss into a monster and a hostile villager into one, and
  Save wrote it); a boss stays a boss when its team changes; a party member keeps type, experience and stats.
- **K220.** The boxes show min range, volume (0.0 to 1.0) and roll-off. On OK a byte stays while its box shows it (0.8 stands for bytes 201 to
  206), a typed number is held to 0..255, the name stays when the same file is chosen, and the sound is loaded again only after a change. Not in
  the plan: the list holds loose files only, so with the game's packed sounds OK dropped both sounds of every door; the door's own sound is now
  added to the list. The pick skill has the same rule (0.29 shows as 28).
- **K221, K222.** As in the bug list.

## Evidence (2026-12-25, one test folder, `Sumeditor-edbug2-base` = the code before the fixes, `Sumeditor-edbug2` = after)

All **Observed**, from the files written, the records read with `peek`, and the captures.

| Bug | Scenario | Before | After |
|---|---|---|---|
| C222 | `editor-c222` | the 751st navpoint, `$camera001`, is written | refused; 750 stay |
| G223 | `editor-g223` | Masad's gloves and pants saved at `$ambient001`, `$ambient002`; the item navpoint `$npc041` could be deleted, its item moved to `$npc043` | the three items keep their navpoints; Del says "used by level item masad-000" |
| G223 | `editor-g223-cut` | the Barbarian's cutscene actions saved with the name `""` | saved with `$s1-BARB-01` |
| G224 | `editor-g224` | the level table loses a record (0x35 to 0x34), the cutscene's count stays 2; the last scout loses "turn hostile" | the cutscene's count goes 2 to 1, the level's stays 0x35; the scout keeps it |
| G225 | `editor-g225` | after a removal the next navpoint still has record 4; typing count 7 there leaves 2 in the file | record 3; 7 is saved |
| G226 | `editor-g226` | see below | see below |
| K220 | `editor-k220` | OK drops both sounds of `LAB-Rm1-SDoor01` | both stay; only the typed volume changed (0.5) |
| K221, K222 | `editor-k220` (captures) | no white marker on the hovered object; X after Enter goes into the box | marker; the box is left |

G226, the Rat (the party is level 3). Level 0: before, base HP 0, HP 1, AP 0; after, HP 45, AP 52, level 3. Level 9: before, AP 90 and 83 of its skills 100; after, AP 270 and only skill 2 (10). The saved level loaded again gives the second set,
value for value (type, base HP, HP, AP, level, XP, skills).
The team was changed from friendly to hostile in the same window.

**The golden scenarios.** All 14 were run. Nine write files identical to the golden set. The five that differ are the five predicted, and the
differences read line by line are the predicted ones: `editor-c222`, `editor-door-1`, `-2`, `-3`, `editor-objects`. `editor-cancel` was run twice:
in the first run its files were missing, because I had started a second batch in the same test folder, whose set-up deleted them; the second run, alone, is identical.

**The saved levels again.** The files saved by g223, g224, g225, g226 and k220 were each put in the game folder and the level
loaded in a new process: no error box, state 4, the party placed, 1,500 frames played. Nothing was fought or talked to there.
The cutscene of g223-cut is not read by a level load, so it was loaded again with the editor's own Load in a new process: one record, two navpoints, no error box.
The cutscene was not played. g224 was checked through its level script.

**Tests.** `rust-game.mjs --test`: 292 passed (4 new in `editor_logic.rs`). `link-build --rust` (clang, x64): unresolved 0, multiply defined 0; that exe was not run.

## Not checked

- The pointers of the running game that G223 now moves (Machival, Evil Joseph, Evil Urath, the world map, the player starts): from the code only.
- G226's level cap, a boss and a party member in the creature window: from the code and the unit test of the type rule only.
- G223's shift for a dead character: `editor-objects` shows the refusal, not the shift.
- The original exe was not run for these scenarios; "before" is the Rust.

## Found on the way, not fixed

- **Save, then Load (or `level`) in the same session, reads a cut file** (**Observed** in the base exe; gone since Save
  writes under a temporary name): `file_close` in `vfile.rs` never closes a
  file opened for writing whose name is also in a .vpp, because `packentry` stays set; the last buffer reaches the disk when the game exits. The
  load stops in a parse error box. My scenarios therefore do not load again in the same session.
- A roll-off of 0.05 typed in the door window is saved as 0.0 (the byte holds whole numbers); as before.
- The ambient window shows one decimal and always replaces the sound on OK. (Fixed later the same day, second part.)
- A fresh load scales creatures by 0.8 to 1.2 of the leader's level and Save writes that level (**Inferred**, code). (Confirmed and fixed
  later the same day, second part.)
- Deleting a `$playerNN` start is not refused (now it is, second part); `remove_nav` in the console has its own, narrower test of use.
- The cutscene Save drops a party member's script whose start navpoint is unset after a savegame load.

## Second part: what a Save without an edit changes (2026-12-25)

**Predicted before the first run of the fixed exe.** The golden scenarios load a savegame in which the fight at the start of Masad was played: the
Barbarian Fighter at `$npc037` turned hostile, and the original's Save wrote `+Monster` for him, which the script does not have. With the fix his
line goes in `editor-actions-1`, `-2`, `-3`, `editor-c222`, `editor-console`, `editor-masad` and `editor-objects`; nothing else changes in any
golden scenario beside the five differences above. No golden scenario deletes a start place of the party or opens an ambient's window and leaves it as it is.

**The faults, and the fixes.** All in the game, `Sumeditor-edbug2-m` = the code before, `-r` = after, with edsave's follow-up merged. **Observed** unless tagged.

- **Levels (G314): true, every Save changed data.** The sewer entered with the party near level 4 and saved without an edit: seven creatures with
  `+Level: 4` were written with 3 (seed 12345) or by chance 4 (seed 777); the file with 3, loaded with seed 12346, was written with 4. One factor
  for the whole load; only creatures not above the leader. edsave found and fixed the same (`editor_values.rs`, r17-edsave.md); I took my own fix out.
- **The creature window with edsave's hook**: `editor-window-none`, `-level`, `-team`. A Rat of the script (hostile, level 3) with its living level poked
  to 5. OK without a change: the file is the same, byte for byte. Only the level, 9: only `+Level:` changes, 3 to 9. Only the team, friendly: only
  `+Monster` and `+Team:` go, `+Level: 3` stays. The box first
  showed the living level, so the number the creature happened to have could not be given to it. Now it shows the script's (3 here, with
  5 living), and `editor-window-same` types that 5: `+Level: 5` is saved. A creature without a value from the file shows the living one.
- **K220, the ambient window** (`editor-k220-ambient`). OK without a change replaced the emitter and marked the level table; now neither. With the
  volume at 0.75 (box: 0.8) and only the min range typed, the new sound got 0.8; now 0.75 (its record, 0x2cb7ad8). The writer prints one decimal, so
  that edited line is still saved as 0.8; a line nobody edited is not touched. All numbers of the game's own tables have one decimal.
- **G223, the party's start places** (`editor-g223-start`). `$player1-01` could be deleted; now "used as the party's start place". Refused are only the
  four of the entry by which the level was entered, while they have their names. The starts of the other entries (`$player2-01` ...) are used
  only by the exits of other levels, which the open level does not know: they can still be deleted.

**The no-edit check** (`tools/editor-unchanged.mjs`, and `editor-unchanged-cut` for a cutscene): load, Save without an edit, load the saved files in
a new process, Save again; both tables are marked by poke so that they are written too. Seven levels and one cutscene. Every value that differs
from the packed source, or between the two Saves, with the merged code (edbug1's writers were not in it yet):

| Level | Difference | What it is |
|---|---|---|
| `wolong`, `masad`, `jadetemple`, `Lenele3d` | none (`masad`: the case of two texts) | |
| `sewer` | `+Prop: "Dagger"` gone at four creatures | changed data: G227 (edbug1) |
| `sewer`, `IonaExt02` | `level_items.tbl`: the level's own items twice after a Save (`IonaExt02` the first, `sewer` the second), more each time | changed data: the table's writer (edbug1, G222) |
| `TempleInt`, `IonaExt02` | two and five `$Ambient:` lines gone | changed data: the table's writer (edbug1, G221) |
| `IonaExt02_v2` | `+Plane:` of 48 navpoints | harmless: the loader takes the layer from the floor below and never uses the file's number (code); the second Save equals the first |
| `IonaExt02_v2` | one number rounded, the case of two texts | harmless |
| cutscene `barbarian-intro` | Joseph's record gone (loaded from a savegame) | changed data: the cutscene writer (edbug1, G220) |

No navpoint moved in any of them. White space, comments and the order of records are not compared.

**The golden scenarios**, all 14 again with the merged code: as predicted. `editor-actions-1`, `-2`, `-3`, `-c222`, `-console`, `-masad` and `-objects`
lose the fighter's `+Monster` and nothing else beside the first part's differences; the doors are as in the first part; the other four are identical.
One thing for `editor_keep.rs` (edbug1), found when my own table lost the dead fighter: `living_from_handle` is null for a dead creature, so what is
kept of the dead goes when another record is read. `obj_from_handle` finds them.

**Not checked:** a boss or a party member in the window; the check with edbug1's writers.
