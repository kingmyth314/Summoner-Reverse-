# Round 19, live display settings: what changes without a restart, and how (2026-12-25)

Tags: **Observed** = seen in the running game or a test on 2026-12-25 (Intel Arc 140V, one 2560x1440 monitor at 144 Hz); **Inferred** = read in the code only; **Unknown** = not tested.

## 1. The interface: `src/rust/pathfinding/src/settings/live.rs`
- `can_apply(key) -> bool`: `Display.Mode`, `Display.WindowWidth`, `Display.WindowHeight`, `Display.FieldOfView`, `Display.RenderScale`, `Display.FsrSharpness`, `Experimental.VSync`,
  `Experimental.FrameRateCap`; every other key false. The three window keys are false while the game is in exclusive full screen.
- `can_apply_value(key, value)`: the same, and false for `Mode=Exclusive`, which needs a restart. The pages should prefer it.
- `apply(&[(key, value)]) -> Result<(), String>`: values as in summonerfix.ini, an empty value is the default. All or nothing: when one change fails, the ones before it are put back. The error is a
  sentence a player can read. It never writes the ini. Call it on the game's thread between frames, as the agent's commands are.
- Agent: `applysetting [KEY VALUE ...]` (up to 5 pairs, `-` = empty; alone it prints the state), `applysetting fail N` makes the next N swapchains fail.

## 2. How each one works
| Setting | How |
|---|---|
| FrameRateCap, FieldOfView | the game's minimum frame time and vertical angle, from its own values kept before the first change |
| VSync | OpenGL: swap interval 1 or 0; Vulkan: a new swapchain with the other present mode. No effect under Vulkan when `VulkanPresent` is not Auto (Inferred) |
| Window size, window or borderless | style and place, without activation or a change of the window order; the same centring and fitting as at the start. Minimised: the new size waits for the restore |
| RenderScale, FsrSharpness | Vulkan: new scene images; a value of the sharpening pass. Under OpenGL they are accepted and do nothing, as at a start |

Two traps, both **Observed**:
- **OpenGL, VSync off is interval 0, not "what the driver had".** The driver reports 1 before anything is set, yet a start with `VSync=0` runs at 240 fps with a cap of 240. Putting the reported 1 back kept the
  game at 144. A comparison of reported states does not show this; the frame rate does.
- **OpenGL, borderless.** A window that covers exactly the screen is taken over by the driver at the next SwapBuffers, and the running game lost the keyboard to the program behind it (13 of 16 changes). The
  live borderless window is therefore one column wider than the screen, the column outside the picture. A start in borderless does not lose the focus and is unchanged.

A refused swapchain: Vulkan retires the old one with the attempt, so it is made again with the old values.

## 3. Evidence
All **Observed**, 64-bit Rust build.
- Each setting 20 times there and back at the main menu, in play and during a movie (`geeks.bik`), on OpenGL and Vulkan: every change took, the state at the end equals the start, validation layer 0 errors.
  Captures before, during and after looked at: shape right, movies and interface right. The OpenGL menu, play and movie runs were made before the VSync fix of section 2; after it only VSync was run again there.
- Handles rise by 6 to 16 in a run and stay; private memory does not climb. USER objects under Vulkan rise in uneven steps as swapchains are remade (30 to 97 in the worst run, about 280 swapchains). The exe
  from before this work does it too when its window is resized from outside (29 to 34 in 300), so it is not from these changes; whether driver or Windows: Unknown.
- Frames per second, counted from the game's frame counter: cap 30 -> 30, 60 -> 59 to 60, 240 -> 237 to 243; cap 240 with VSync on -> 143 to 145, off again -> 238 to 241, both renderers. With the window behind
  others VSync now and then gives fewer (32 once), the exe from before too.
- Window 5000x1200 asked for -> 2544x611 on the screen, shape kept. The Map button hit by its place at 1280x960, 1600x900, 640x480 and 1920x1080. Changed while minimised, then restored: the new size.
- OpenGL borderless there and back 24 times: focus kept.
- Refusals: simulated ones return the error and the old picture goes on (5 cases). A real one: 4 samples with RenderScale 2 in borderless (scene 5120x2880) was refused now and then (3 of 10, 1 of 48: "the depth
  buffer could not be made"); the old settings came back each time, and GPU memory returned to 233 MB after each of 6 x 8 rounds.
- The ini is the same before and after 60 changes.
- Nothing applied, nothing changed: 12 golden scenarios on OpenGL and 11 on Vulkan (state, pictures, OpenGL calls, screens, sound, files, tables, globals). Only `mainmenu-screen` differs, from frame 600, and it is
  the same as the exe from before this work on both renderers. HostTrace and the captures were not recorded, so golden-diff prints them as missing.
- Unit tests 337 passed; `check.mjs --no-sweep` 0 errors; `extern-check.mjs` 0 real.
- Seen on the way, not from this work: while the window is minimised the game reads the mouse at 0,0 and turns the camera (the exe from before does the same).

## 4. Not tested
- vkCreateSwapchainKHR itself refused by a real driver (only simulated; the real refusal seen was the depth buffer), other GPUs, several monitors, a monitor scaling other than this one's, a monitor change while the game runs.
- With the column outside the screen, a second monitor on the right would show one black column of the game (Inferred).
- Exclusive full screen, display modes and the gamma ramp: the lead's.
- The settings pages calling these functions: agent "pages".
