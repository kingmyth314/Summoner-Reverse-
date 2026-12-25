# Round 17: the script editor's own bugs, windows and world editing (edbug2)

C222, G223, G224, G225, G226, K220, K221, K222, in the Rust only (the C++ keeps them: it is the reference). Each fix is marked
`// EDITOR_FIX: <id> <short>` in `editor_world.rs`, `editor_windows.rs`, `editor_files.rs` (one function); the logic that needs no game is in
`editor_logic.rs`, with tests.

## The golden scenarios my bugs touch (written 2026-12-25, before the first fix)

Read from the 14 scenarios and the files they write (golden set of 2026-12-23). A difference not predicted here is a fault of mine.

| Scenario | Bug | Predicted difference in the written files |
|---|---|---|
| `editor-c222` | C222 | none in the files (the 751st record has no name yet when the table is written: to be seen); the count stays 750 |
| `editor-objects` | G223 | `masad_script.tbl`: today the deleted `$npc037` was the start of the dead Barbarian Fighter, who is written at `$npc038`; now the delete is refused, `$npc037` stays and he keeps it. All later navpoints sit one index higher, so the scenario's pokes at fixed addresses reach the neighbour: positions and names of the scenario's own new navpoints differ too |
| `editor-door-1`, `-2`, `-3` | K220 | `khosanilab_script.tbl`: `prisonlid01` keeps its `+Open sound` / `+Close sound` lines (today OK drops both, as the folder has no loose door sounds); in `-2`, which types numbers, with the typed numbers |
| `editor-cutscene-del` | G224 | none in the files (the save is of the cutscene; the level table's lost record shows only when the level is saved) |
| `editor-masad` | G226 | none in the files (`+Level: 3`, the team and type as today); the rat's running stats differ |
| `editor-cancel` | G225, G226 | none (the creature window is cancelled, no item is removed) |
| `editor-actions-1`, `-2`, `-3`, `editor-console`, `editor-cutscene`, `editor-town` | - | none |

K221 and K222 change the picture and the focus only.
