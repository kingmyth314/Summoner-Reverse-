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
