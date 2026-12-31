# Round 22, lane map: a map that remembers (2026-12-30)

`[Game] MapNotes=0` (the original; the default until 2026-12-31) or `1` (the default since). Code: `src/rust/pathfinding/src/map_notes.rs` (tests `map_notes_tests.rs`), hooks in `automap.rs`.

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
- A note left without text goes away when its typing ends.
- The mouse is taken from the map's input (`frame`): in a wide window the game shifts it for the panel only then, not while it draws.
- One line at the map's lower edge, while the mouse is over the map, says what a click would do.

## Evidence (2026-12-30, OpenGL unless named; keys and clicks through posted messages)

- **Off is the base** (**Observed**): six older map scenarios (level map, label click, saved labels, catacombs layers, palace layers, world map; click positions
  converted to a 1366x768 window) on the base commit's exe and on this one: state, picture, OpenGL calls, renderer calls and files the same.
- **On changes only the drawing** (**Observed**): the same six give the same state trace and the same files as the base.
- **Saves** (**Observed**): the same two notes typed on the base exe and with `MapNotes=1`: the two saves are the same, byte for byte. With an empty note, one
  byte differs: the number of labels (the base keeps the bare marker). A save with notes loads and shows them. That `Sum.exe` itself loads such a save was not run;
  it is **Inferred** from the equal bytes.
- **Exits stand where the game has them** (**Observed**): the party walked over the Lenele dock's exit until the game asked "Exit to World Map?"; on the map it then stood on
  the line through the exit's marker. The yellow strip in the original's own map picture is a little beside that line.
- Unvisited destinations stay without a name (**Observed**: the old city's two bridges on arrival in Lenele, with the whole map uncovered by the test).
- Looked at: 640x480, 1024x768, 1366x768, 1920x1080, `TextSize=150` at 640x480, 1024x768 and 1366x768 with `InterfaceScale=133`, 32 notes on one map (the hint says there is no room,
  the mouse shows the texts that have no place), the world map, Khosani, Eleh, Iona. Vulkan with the validation layer: 0 messages at `Antialiasing=4` with `RenderScale` 2 and 0.5, and with the
  1024x768 game in a 1300x900 window.
- Six faults planted in the pure functions; each was caught by its test.

## Known limits

- The open note is the original's box: `TextSize` does not enlarge it, and it can cover a name while it is open.
- Many notes close together hide the map under their markers, as in the original.
- Leaving the level in the middle of typing loses the text, on the base as well (**Observed** with a level change; the save keeps the note without it).
- Ctrl + click works on cells the save counts as uncovered; the picture's soft edge reaches a little further. The hint tells while Ctrl is held.
- The label removal of the save compares level, script and place, not the layer (code reading only, not tried).
- Not measured: the cost per frame (builds ran all the time). The work is done only while the map is open. Not tried: a window resized while the map is open; multiplayer.
