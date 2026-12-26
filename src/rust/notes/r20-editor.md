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
