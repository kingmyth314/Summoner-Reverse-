# Round 22, photo: the photo mode (2026-12-30)

`[Game] PhotoKey` (default empty: off). In play the key stops time, hides the interface and lets the camera fly; the same key or Esc goes back. Enter saves
a picture. Code: `src/rust/pathfinding/src/photo.rs` and `photo/` (`fly.rs` the camera, `keys.rs` whose key it is, `png.rs` the file, `keep.rs` what is kept
and put back, `game.rs` the mode).

## Step 0: how can the game stand still? (from the code)

- **Observed (code).** The settings pages call `game_pause`. It stops the timers and the sounds, but the game's frame goes on: the camera, the AI's timers
  that read the clock, the cursor's target, the interface, the frame counter. A free camera inside such a frame would have to be hidden from all of these.
- So the mode does not use it. `rs_game_misc_game_tick` (one frame of the game) begins with `photo::tick()`; while the mode is on this draws one picture
  and the game's frame does not run at all. The frame counter, the state trace, the clocks, the random numbers stand still by themselves.
- **Observed (code).** What remains is what *drawing* changes. `keep.rs` lists it: the draw lists of the last frame (the next frame's camera and cursor still
  read them), "was drawn" flags of objects and walls, the walls' fading states, lamp glows, lights, decals, falling snow (it follows the camera and draws
  random numbers), the view of `gr_3d`, the random number. All is copied at the start and put back at the end.
- **What breaks when the camera leaves its places.** The parts of a level that are drawn are chosen by the chosen hero's *floor*, not by the camera
  (`level_current_layer`), so rooms of other floors are missing. Walls that stood in the game camera's way are half transparent, and with the clocks still
  they would stay so: in the mode every wall is solid (`solid_walls`). People and things are left out by their distance from the hero and the fog's end.

## Design

| Question | Answer |
|---|---|
| Keys | W A S D or arrows; E, Q or Page Up, Page Down; Shift faster, Ctrl slower; mouse; wheel; Home the first view; H the help; Enter the picture, Shift+Enter twice the size (Vulkan); the key itself or Esc leaves |
| Whose key | The window's messages are looked at before the game's handlers (`os_wndproc`). Pressed in the mode: never seen by the game, not even its release after the mode. Held since before: the game hears the release. Alt+F4 still closes |
| Hotkeys | F10 and the fast mode key are asleep in the mode; the fast mode badge is hidden |
| Not available (the key does nothing and reaches the game) | cutscenes, conversations, any open screen or message box, tutorial, settings pages, battle menu, script editor, world map, loading, level change, a fade, the party dead, multiplayer |
| Already paused | works; the game is still paused afterwards |
| Sound | all channels stop (as the game's own pause, music too); only those are started again |
| Limit | a ball of 20 m round the chosen hero (or the camera's distance at the start, if more). Walls do not stop the camera |
| Another window in front | the last picture stays, the keys count as released |
| Picture | `photos\photo-0001.png` beside the exe, the next free number, never over a file; 24 bits, not compressed; what the window shows, with the brightness, without the help |
| Twice the size | Vulkan: the swapchain's drawing size is made again with `RenderScale` 2 for one frame (`live_remake`, as the settings page does) and read before it is scaled down |

