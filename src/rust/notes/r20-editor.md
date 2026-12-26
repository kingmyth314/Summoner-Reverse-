# Round 20, lane editor: undo and redo, and the list of levels (2026-12-26)

## Step 0: what one action changes, and how undo stores it

**What a Save can write lives in these places** (Observed in the code: `editor_files.rs` writers, `editor_world.rs`, `editor_windows.rs`):

| Part | Where | Record | Table's limit | The shipped level scripts, median / most |
|---|---|---|---|---|
| navpoints | `navpoints`, `cutscene_navpoints` | 0x30 | 750 + 512 (36 + 25 KB) | 79 / 566 (3.8 / 27 KB) |
| scripts | `script_objects`, `cutscene_script_objects` | 0x708 | 200 + 32 (352 + 56 KB) | 32 / 158 objects, 31 / 660 actions |
| texts of the actions | two string pools, 32-bit pointers in the action | | | |
| characters | the pool's records in two linked lists | 0x798 or so | | as objects |
| click objects | `lc_entries` | 0x110 | 50 (13 KB) | |
| level items | `level_items`, the item objects in the world, the item list of the saved game | 0x80 | 32 (4 KB) | |
| ambient sounds | `level_ambients`, the emitters, `editor_keep.rs`'s names | 0x10 | 128 (2 KB) | |
| doors | the door records, the lock state in the saved game | 0x98 | | 0 / 81 |
| what only the file knows | `editor_keep.rs`, `editor_values.rs` | | | |

The counts are of the 143 level scripts and 66 cutscene scripts in tables.vpp (Observed, counted 2026-12-26).

**A full byte copy per action is the wrong tool**, for its size (about half a megabyte at the limits; tens of KB in a median level) but more for
two other reasons: (1) the level goes on running between two actions (creatures walk, die and wake, a script counts its steps), and a copy of the
bytes would set all of that back too; (2) the records point at each other (an action, a creature and an item at a navpoint; a creature's number at
its script; a script's handle at its creature), a removed navpoint moves all later ones, and a creature that comes back has another handle.

**So: a picture of the savable state before and after the action, and undo applies the difference between the two to the present state.** The
picture holds no address: a navpoint is a table and a number, a creature is an id of the history's own that follows it when it is made anew.
Parts equal to the last picture are shared, so a step costs its difference and not the state. Undo and redo are the same function with its two pictures exchanged.
Every action goes through one of two places (the editor's windows get a key or click; the editor's frame looks at the mouse), so the pictures are
taken there and no single action can be forgotten; the step's text ("move navpoint "$npc012"") is read off the difference too.

## Undo and redo

**What the player sees** (Observed): a strip above the editor's "Level time" with Undo, Redo and Levels and the text of the step that Undo takes
back ("Undo: move navpoint "$npc012""; with nothing left to undo, what Redo does). Ctrl+Z and Ctrl+Y do the same. The view goes to the thing that changed.
`[Editor] Extras=0` (default 1; the editor itself stays off by default) takes the strip, the keys, the questions and the list of levels away.

**Files**: `editor_history.rs` is pure (the picture, the difference, the steps, their texts; cargo tests), `editor_undo.rs` reads the picture from the
game and writes a difference into it, `harness/editor.rs` has the agent's `editor` commands for the tests.

- **Every change goes through three places**, and each compares a picture before with one after: `on_windows` (the keys and clicks of the editor's
  windows, `input_os.rs`), `on_world` (`rs_editor_world_frame`: the mouse in the world, the name box), `on_command` (the console's remove_nav).
  A picture takes 71 to 218 microseconds (Observed); it is only taken when there is input.
- **Steps**: moves with the button held are one step; so is typing into one box. At most 200 steps or 4 MB; the oldest go first (200 mixed actions took
  about 100 KB, Observed).
- **Unsaved or not** is a number per part (level script, ambient sounds, level items, cutscene script) that each step changes and Undo puts back; a Save
  notes the number. So a Save leaves the steps alone, and after an undo past the Save the editor knows that it has unsaved changes.
- **Pointers**: a removed navpoint or creature is made anew and every reference (actions, start navpoints, items, ambient sounds) is set again by the
  editor's own `script_replace_navpoint_references` or by the ids. A creature comes back through `living_entity_create`, as the script's reader does it.
- **What undo does not turn back**: the running level (where a creature has walked to, who is dead). It only sets what a Save writes.
- **What the history does when the level goes**: the editor's Load asks first; so do closing the editor and "Cutscene Script" with the second button
  when a cutscene script has unsaved changes (closing the editor takes that script away). Closing the editor keeps the level's changes and all its
  steps. When the game itself leaves the level (an exit, a load, a new game) nothing can hold it; the next time the editor opens it says that
  the changes were not saved.

Found on the way and handled in the Rust: a freed navpoint slot kept its name, which blocked that number for a new navpoint; a Ghost Rider that is made
again brings a second set of servants (they are taken out again).

## The list of levels

**How a level is opened** (Observed in the code and run): `game_change_level(level, script)`, as the agent's `level` command does; the game goes through state 2
(new game) to 4. The levels are the 51 of `level_script_table`, the scripts their save slots: 136 rows, sorted by script name, with the title and
"(multiplayer)" or "(open now)". Double-click, Enter or Open opens one.

**Two rows cannot be opened, and say why**: `endgame` (the game has no script for it) and `Liangshan_m1`. The second stops the game:
`ls_liangshan_init` hands "Serpent Rider#1" and "Phoenix Rider#1" to `serpent_set_solo` and `phoenix_set_solo` without a look, and the multiplayer script has neither
(a read through NULL, Observed 2026-12-26 in the Rust; the C++ has the same lines, not run: Inferred).

**What the jump does to the running game, and the choice made.** It ends the running game as a new game does: the party becomes the start party, the story flags
start again. So:
- the player is asked first, with what is lost (unsaved script changes, the running game since the last save);
- **until a save is loaded or a new game starts nothing can be saved**: `savegame_location_allowed` answers 2 ("Cannot save in this area."; the save
  screen, the quick save, the autosave and the console ask it) and `savegame_write` itself writes nothing;
- while the editor is open in such a level its story rests: no trigger, no level script frame, no exit, no start cutscene, no Game Over. When the
  editor is closed the level plays on as usual (still without saving);
- a level reached from there by an exit is still such a visit.

## Evidence (all Observed 2026-12-26, Rust exe, own test folder)

EVIDENCE

## For whoever goes on

- The place where a Save puts a file is one function: `editor_backup::output_path(dir, name)`.
- `editor_levels::visiting()` is the question "is this a game that must not be saved".
