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


## Evidence (2026-12-30, Intel Arc 140V, 1366x768 unless said)

All in repeatable runs with posted keys, wheel and buttons; "visit" = into the mode, fly 20 m away, zoom, click, take a picture, back.

- **Observed: afterwards nothing has happened.** The same scenario with and without visits has the same state trace (`trace-diff.mjs`, with the random
  number calls) *and the same picture in every single frame* (`--pixtrace 1`): the Undead Rider fight (3 visits, 5,997 pictures), the golem fight (3; 5,398), the
  palace with blizzard and summons (5; 1,699), snow with walking, a held mouse button and a paused game (3; 659), Vulkan with real shadows (2; 659).
- **Observed: the exe's whole `.data` compared before and after a visit** (74 MB, a temporary build). What still differed was drawing scratch (vertex
  buffers, polygon pools, mesh colours in the effects' memory), call counters, sound streaming, and three records that are now kept as well (the heroes' places on the
  screen, attached lights, effect records). Under Vulkan the pictures found one more: real shadows remember each character's light direction (0.02 % of the pixels
  off by at most 4 of 255 after a visit); now kept (`real_shadows::memory`). **A new feature that remembers something from frame to frame must be added to `keep.rs`.**
- **Observed: the checks can fail.** Planted and removed: nothing put back (state differs one frame after the visit), the game sees the mode's keys (same),
  the draw lists not put back (7 pictures differ, the state does not), random number not put back (nothing differs: with the clocks still, drawing draws none; kept as a precaution).
- **Observed: off is off.** Without `PhotoKey` against an exe of the base commit: same state, pictures (every frame) and OpenGL calls in the palace scenario; same
  state and pictures under Vulkan in the snow scenario.
- **Observed: sound** (`DsTrace`): a visit adds only a stop and a play, with the same loop flag, of each sounding channel; every other call is the same.
- **Observed: not available, and the key reaches the game**: world map, cutscene, conversation, inventory, character, map, the game's menu, settings pages, the question
  at a level's exit. `photo` (agent command) gives the reason.
- **Observed: pictures.** Valid PNG (checksums, inflated size). The double-size one has the plain one's mean brightness, also with a changed gamma. Vulkan validation:
  0 messages with no, 4x antialiasing, `RenderScale` 0.5 and 2, a window resized while the mode is on.
- **Fault found on the way (Vulkan).** The brightness and scale passes (`post.rs`) bind no descriptor set: they use what the last draw left. A frame without 2D drawing, or
  a command buffer begun again after a read-back, has none: validation errors, and with 4x antialiasing the device was lost. The mode binds it (`rs_vk_end_frame`).
  Whether the game itself ever ends a frame without 2D drawing after a shadow or shade pass is **Unknown**.
- **Observed: cost** with the key set but not pressed (palace, OpenGL, no cap, 5 runs each): 1.42 ms a frame without, 1.34 ms with, less than the spread (0.36 ms). Other
  agents' builds were running, so this says only that no cost was seen.
- The help fits at 640x480, 1024x768 with `TextSize=150` and `InterfaceScale=133`, 1700x720 (looked at).

## What looks wrong

- Indoors the levels have no ceilings, and beyond a room's walls or under its floor all is black: they were built for a camera above. `Home` brings the first view back.
- Rooms of other floors than the hero's are missing. The yellow line of a level's exit is part of the scene and stays in the picture.
- If the game's picture is narrower than the window, the black bars are in the saved picture too. A picture is 3 MB at 1366x768, 12 MB at twice that (not compressed).

## Not checked

- The real mouse: tests move the test's cursor; the real one (put back to the window's middle each frame) needs a person. Another window in front: agent mode keeps the
  game active, so only the code says that the picture stays.
- The refusal during a level change: from the code only (`exitto` had loaded the new level before the key came; there the mode works).
- Full screen, borderless; a card too small for the double size (falls back to the plain picture, from the code); a full disk.
