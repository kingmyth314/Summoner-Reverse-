# Round 20, lane editor: undo and redo, the list of levels, saving into a mod (2026-12-26)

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
- **What the history does when the level goes**: the editor's Load asks first; so do closing the editor and a double-click with the right button on "Cutscene
  Script" when a cutscene script has unsaved changes (closing the editor takes that script away). Closing the editor keeps the level's changes and all its
  steps. When the game itself leaves the level (an exit, a load, a new game) nothing can hold it; the next time the editor opens it says that
  the changes were not saved.

Found on the way and handled in the Rust: a navpoint slot behind the end of the table can still hold an old name, which blocks that number for a new
navpoint (see "Three faults of the original?"); a Ghost Rider that is made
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

## Saving into a mod

**What the player sees** (Observed): the Save window is a little taller and has the line "Save into:" with the place and a button "Change"; a small
line below says what is special about it. The button opens the list of places: the game's folder, each mod (with "(on)", "(off)" or why it cannot be used), a new mod whose name is typed.

- **Without a choice**: the game's folder, as before. If a running mod has one of the files that this Save writes (looked at in the order script, sounds,
  items), that mod is the place, and the line says "Suggested: masad_script.tbl comes from this mod.". A choice holds until the game ends.
- **All files of one Save go to one place.** `editor_backup::output_path(root, place, dir, name)` is the one function that knows where: `Shelf::place` for a mod
  (a loose file it has already, in a subfolder too, else a new one in the mod's folder). A new mod is made only when everything else is ready.
- **What a table is made from**: `masad.tbl` and `level_items.tbl` are changed in place, not written anew. For a mod that is the mod's own loose
  file, else the one in its archive, else what the game reads now; for the game's folder the game's own file, **not** the one of a running mod (else a mod's
  changes to other levels would slip into the game's folder).
- **In data\ nothing is left** but the copies in `data\editor-backups\<time>\<level>\mod\`: every file of the mod that was replaced. A mod gets no `.bak` and is not
  in the list of "undo all changes" (`editor-files.txt`): that function works on the game's folder only, as before, and says nothing about mods. `about.txt`
  beside the copies names the mod.
- **After the Save** the game reads the running mods again (`mods::reread`), so Load and the next entry of the level show the files. The Load list also shows
  the scripts of running mods.
- **Messages**: another file wins (a later mod, or any running mod when the game's folder was chosen): said in the window before and in a
  message after. The mod is off or new: "Turn it on?"; Yes writes `[Mods] Enabled` and `Active` and works from the next start (the running set never
  changes). The place has a script of this name that is not the open one: asked before it is replaced. Load after a Save that
  the running game does not read: asked, since the older script comes back.
- **Refused, nothing written, the changes stay unsaved**: a mod that is left out as broken, a write-protected file, a folder without the right to write, a path over 250
  letters, a name that is no folder's name. A folder that lets files go but takes no new one is noticed before anything moves (`takes_a_file`): before, the old script was moved
  out and could not be put back (Observed in the test for a mod; the same code path writes the game's folder, where the check now is too).

`[Editor] Extras=0`: no line, no list, always the game's folder.
**Files**: `editor_place.rs` (the choice; pure functions with cargo tests, and the two windows), `editor_backup.rs` (`Place`, `Save`). No file of the mods lane was changed.

## Three faults of the original?

Settled in the C++ (which is byte-exact in all functions named here) on 2026-12-26; none was run in Sum.exe.

1. **Liangshan_m1 stops the game: in Sum.exe too, and its own editor can bring it about.** `ls_liangshan_init` (0x4f4930) looks for "Serpent Rider#1" and "Phoenix Rider#1" with
   `script_object_find_character` (0x4cde70; NULL when there is none) and hands the answer on without a look: `serpent_set_solo` (0x497a40), `phoenix_set_solo` (0x499dd0),
   `rider_unlink_mount` (0x4a33b0), `rider->get_mount()` (0x462d20) reads through NULL. Observed in the code. It runs on every entry of the level (`level_script_init`, 0x4cc7e0).
   Sum.exe's editor cannot open the multiplayer script in this level (its Load list has the level's own script only), but a player who deletes one of
   the two riders there, saves and enters again gets there as well (Inferred).
2. **A new navpoint skips a number: in Sum.exe too, reachable in its own editor, harmless.** `script_editor_add_navpoint` (0x4e5b10) counts the new record before `navpoint_find`
   (0x4dc570) looks for a free "$npcNNN", so the search sees the old name in the record itself. Deleting a navpoint (`script_editor_on_delete`, 0x4e6ad0)
   shifts the later ones down and copies the record behind the end into the last place, so a plain delete does **not** leave the name there; it stands there
   when a level with more navpoints was open before, since `navpoints_reset` (0x4d58e0) sets only the count to 0. Observed in the code.
   (Correction: this note said first that a freed slot keeps its name.) The Rust clears the name of the slot.
3. **The editor's Load leaves changed ambient sounds in memory: in Sum.exe too, reachable in its own editor.** `level_script_reparse` (0x4cb3a0) sets
   `script_ambients_dirty` to 0, but the level's table and the ambients' reset are skipped while `level_script_restarting` stands (`level_parse_table`, 0x4cb7b0),
   which the editor's Load sets (`level_script_reload`, 0x4cb350). So the changed sounds go on playing, and the next Save does not write
   them unless a sound is changed again. Observed in the code.

## Evidence (all Observed 2026-12-26, Rust exe, own test folder)

| Check | Result |
|---|---|
| the 14 editor scenarios against the golden set, `Extras` on, and again with `Extras=0` | the same files and state traces, 28 of 28 runs |
| `Extras=0` against the base exe (editor-masad, editor-door-2) | the same files opened in the same order, the same pictures |
| `tools/editor-undo.mjs`, each kind of action alone (Save, do, undo, redo, each saved) | Masad 19 good (it has no text action to change), Lenele's slums 20 good, none wrong |
| the same tool, random sequences of 200 actions, undos and redos (seeds 11 and 12 on those two levels; earlier builds: seeds 1 to 3, also Khosani) | no state different; the same files as the actions left standing alone; everything undone = Save alone |
| real Ctrl+Z / Ctrl+Y in nine of the scenarios (all undone; all undone and redone; then Save) | undone = Save alone where the two runs wrote the same set of files; redone = the golden files, except `editor-cutscene` (1 position) and `editor-objects` (3): those scenarios poke positions into memory, which is no action and cannot be undone or redone |
| `tools/editor-levels.mjs`: all 134 levels that can be opened: one action with undo and redo, a random sequence, everything undone, Save | the same bytes as a Save before the first action, 134 of 134 |
| `tools/repro/editor-undo-buttons.txt`, `editor-levels-visit.txt` (mouse and keys) | buttons, Undo past a Save, the questions; no file written in a visit by Ctrl+S, the console or the timed autosave; Ctrl+S works again after a load |
| `tools/editor-mods.mjs`: a new mod with mouse and keys (name typed, turned on), the running mod's files, files in the mod's archive only, the game's folder while a mod runs, two mods, a mod that is off (No and Yes), names that do not work, a broken mod, a write-protected file, a folder without the right to write | all right: the mod's files have the bytes of the same Save into the game's folder, nothing lies in the game's folder, a refused Save leaves the mod as it was and the changes unsaved |
| `tools/repro/editor-questions.txt`: the questions before a cutscene script goes (Load of another, double-click with the right button, closing the editor), the message after the game left a level with unsaved changes | each comes; No keeps script and changes, Yes on closing takes them away |
| a save loaded and saved again at once, after a plain level and after two visits with an edit | the two files are the same bytes |

**Planted faults** (taken out again): undone steps dropped when the editor closes (cargo test and the button scenario), saving allowed in a visit (five files
appear), the heading of a navpoint not set back (kinds and the level check), the Ghost Rider's servants left standing (jadetemple_v2).
Second step: a navpoint's height above the ground (`ground`) not set back (caught by the new kind `ground`, which looks at the memory since no file has
the value), the question before a script is replaced left out, the question before the cutscene script goes left out, the mods not read again after the Save, a
mod's table made from the game's: all caught.

**A fault that the second step's runs found** (the new kind of action changed the random sequences): some shipped tables list an ambient sound twice (`$ambient014` in
`IonaExt02.tbl`). When one of the two equal sounds was changed, undo saw the other one and did not bring the first back. Undo now counts them (`editor_history::exchange`, cargo test).

**The editor's picture** differs with `Extras` on by the strip only (looked at with GameWidth 640, 1024, 1600 and 2560). The strip has the scale of the editor's own bar: small at
2560, as that is. The list, the places and the questions were looked at with 640, 1024 and 2560. **Found there and changed**: every dialog of the editor, the old "Error!" box too,
stood in the lower right corner of a wide screen, because `editor_dialog_show` takes the middle of the whole screen and the widescreen layout moves the window again. With `Extras` on it
stands in the middle; the C++ and `Extras=0` are unchanged (Inferred for the C++: same lines, not run).

**Against the packed files**: a Save without any action still changes something in 40-odd scripts (positions the game puts on the ground at load, navpoint layers, some
records). That is round 17's subject and the same without this round's work (Inferred: a Save before the first action does it too).

**Not checked**: a player's own long session, the Vulkan renderer, a start with the mod that "Turn it on?" has turned on (seen: the two keys in the settings), a cutscene script saved into a
mod in the game, a path of more than 250 letters in the game (the refusal is the shelf's, tested there). State traces after a visit cannot be compared: the random numbers' count
carries over from any earlier level, visited or played (Observed).

## For whoever goes on

- The place where a Save puts a file is one function: `editor_backup::output_path(root, place, dir, name)`; the choice is `editor_place::place()`.
- `editor_levels::visiting()` is the question "is this a game that must not be saved".
