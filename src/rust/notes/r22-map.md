# Round 22, lane map: a map that remembers (2026-12-30)

`[Game] MapNotes=0` (default, the original) or `1`. Code: `src/rust/pathfinding/src/map_notes.rs` (tests `map_notes_tests.rs`), hooks in `automap.rs`.

## Step 0: what the level data and the save can tell

1. **The original already has the player's own notes** (**Observed** in code, `automap.md`): Ctrl + left click on an uncovered place adds a label with up to 31
   characters of the player's own text; Enter or Esc ends it, a click on its text edits it, Delete removes it. 32 per map, 128 per save. They are stored in
   the save's own label section, which `Sum.exe` v1.40 writes and reads itself.
   **Decision: no second store and no notes file.** The plan asked for a file of our own so that saves stay as they were; the original's own notes meet that
   purpose better. They belong to their playthrough without any rule, an older save shows the notes it was saved with, and there is no file to damage.
   What was missing is that nobody tells the player, that only one note's text is visible at a time, and that empty notes stay as bare markers.
2. **Exits** (**Observed** in the 638 tables and the code): a level's `$Trigger:` records name the level an exit loads, levels have display names, and the save counts
   the visits to each level. The save does not record which exit was used. Rule: an exit is named when its destination has been visited **and** the party
   has uncovered the map beside it. Limits: a second exit to a known place is named once it has been seen, even if it was never used; when the story
   replaces a level by a later version (Lenele in act 2), that version counts as not visited until the party goes there. Neither names a place the player has not been to.
3. **Traders**: the save has no dependable record of having talked to one. Rule: the shopkeepers of the running script, alive and not hidden, are named where they stand once
   the party has uncovered the map cell within 6 units of them (people talk within 5). So "met" means "been beside".
4. Levels without a map (the random encounters among them) show nothing.

## Design

- Nothing is stored and nothing is in the save that the original does not put there. All of it is worked out from game data each frame while the map is open; only the floor under an
  exit (a ray, as the scripts' navpoints find theirs) is kept until the level changes.
- Texts: three quarters of the interface font, never under 15 pixels, times `TextSize`; on a dark backdrop, own notes green, exits blue, traders orange. Priority in that order;
  a text that finds no free place beside its marker is left out, and the mouse on its marker shows it.
- The open note is still drawn by the original. A click on another note's text opens it, like a click on its marker.
- A note left without text goes away. The map closed in the middle of a note keeps what was typed.
- One line at the map's lower edge, while the mouse is over the map, says what a click would do.
