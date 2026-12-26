# Round 20, savecore stage 2: the save editor in the game (2026-12-26)

With `[Game] SaveEditor=1` (settings page Extras, "Saves"; default 0) the Load screen has a button "Edit a copy (E)" under the description. It opens the chosen
save in a screen of its own and writes the changes as a **new** save. The opened save is never written to. With 0 the Load screen is the original.
The engine is [r20-savecore.md](r20-savecore.md).

| File in `src/rust/pathfinding/src/save_screen/` | Contents |
|---|---|
| `edit.rs`, `edit_tests.rs` | `Editor`: what is on each page, keys, mouse, questions, the choice lists. No calls into the game, so `cargo test` covers it |
| `screen.rs` | opens and refuses, the tables from the game's memory, a frame, the drawing, the writing; the agent's `saveedit` |
| `load_button.rs` | the button on the Load screen |

Entries elsewhere: `saveload.rs` (list read, frame, draw), `settings/page_host.rs` (`Who::SaveEdit`), `settings/table.rs`, `settings/game_page_model.rs`,
`harness/agent.rs`. `settings/game_page_draw.rs` now draws a text's letters as Latin-1 bytes, which the names in a save need; texts of plain ASCII are as before.

## The pages

- **General**: description, gold. **Party** and **Skills**: one member at a time. **Items**: the party's things by name with their counts; "Add" opens the list of all
  items, typing searches it; Delete takes one out. An item the game shows under two names has its real one here ("Horn of Vadagar", not "Hunting Horn").
- **Story**: the story flags of one level, in orange, with one question before the first change.
- **Changes**: every change as "before -> after"; Enter goes there, Delete takes it back. "Save new" shows this page and asks, then names the new file.
- Tab changes the page, Left and Right change a value by 1 (with Shift by 10), a digit starts a new number, Esc goes back and asks if there are changes.

What is worn and dead members cannot be changed.

## Refused, with a sentence

A damaged save; a save whose item list is not the game's (made with a mod, or a mod is on now); a folder with 32 saves, at the opening and again at the saving
(the Load screen shows no more than 32).

## The agent's command

`saveedit rows`: the open page as text, with the question if there is one. `saveedit fit`: the texts of the open save that are too wide for their place.

## Evidence (all Observed, 2026-12-26)

- **Edits through the screen**: all 67 test saves (`testsaves/`, `playthrough/`, `spots/`), each with 10 or 11 changes by posted keys, typed text and clicks: description,
  gold, a member's level, XP, maximum HP and skill points, a skill, a count, an item out, an item in, a story flag. Every new file is byte for byte the one the C tool
  (`saveedit.exe`) writes for the same edits, and the opened save's hash did not change. One gold piece more in the C tool's edits is seen as a difference.
- **In the games**: each of the 67 new saves was loaded in the Rust game and in the original `Sum.exe` (with SummonerFix), which then wrote a save of its own; gold, all items and
  the changed values were compared. All are there in both. Exception: 10 story flags that had been cleared were set again; the same flag in both games, so
  the level's own script does it on arrival (**Inferred**; the scripts were not read). The description was not compared, because the game's own save has a new one.
- **Refused in the game**: a changed item list, a file cut short, a destroyed part, 32 saves at the opening, a 32nd that came while the editor was open. With a mod that gives one
  item another name: a plain save is refused with the mod on, the mod's save opens with it on and is refused with it off.
- **Looked at** in 640x480, 1024x768, 1920x1080 and 3840x2160; from the main menu and in play. `saveedit fit` finds no text too wide in any of them.
  It leaves out what may be cut: a flag's name and a level's name on the Story page (the help line has them whole) and the description.
- **Feature off** against an exe of the commit before: state, picture, OpenGL, renderer and file traces the same in seven scenarios (five of the Save and Load screens,
  `settings-refused`, `writer-options-mainmenu`), and the order of opened files in the three where it was logged. `settings-keys` differs only in the 120 frames in which the Extras page is
  open: it has the new row. With the feature on, the comparison shows 14 of 50 pictures different.
- **Planted faults**, each caught by a unit test: a full folder written to, any item list accepted, an older item name not known, a failed write taken for a save.

Not run: other languages than English, the Vulkan renderer, a controller.
