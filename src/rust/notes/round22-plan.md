# Round 22: switches, comfort and picture (plan, 2026-12-30)

Ideas 14 to 22 of `ideas-2026-12-30.md`. The owner asked for new ideas and to start on them (2026-12-30), so the rounds planned before move one place back (`rounds-19-on.md`). Rust game only; the C++ and `Sum.exe` stay as they are. Nothing for the controller, no network.

## Lanes (each in its own worktree and test folder)
| Lane | Builds | First question to answer (step 0) | Main files |
|---|---|---|---|
| **look** | `PixelLight`, `Shadows`, `AmbientShade` and, under Vulkan, `AnisotropicFilter` change at once. On the Display page a row "Graphics style": Original, Recommended (the defaults), Everything; it shows "Own" when the single settings fit none. `[Display] CompareKey` (default none): while held, the original look | What does each effect make at the start that must exist before it can be switched on, and can the swapchain's remake (live.rs) do it? | `settings/`, `real_shadows*`, `ambient_shade*`, `pixel_light.rs`, `device.rs` |
| **picture** | `[Display] Mipmaps` = 0, 1: smaller copies for the mesh textures without any, in both renderers. Then round 21's weak points: the hard edge on sword blades with `PixelLight`, glowing plants darkened by `AmbientShade` | How is a mesh texture told from interface, fonts and movies; what happens to leaves and fences with holes? | `bitmaps*`, `gl_backend.rs`, `tcache.rs`, `light_pure.rs`, the two shaders |
| **glow** | `[Display] Glow` = 0, 1 (Vulkan): a soft glow around what is really bright (spells, fire, lamps), never on the interface, snow, sky or white cloth | How is a source of light told from a bright wall in an 8-bit picture? By brightness alone, or by the draws that add light? | new `glow*`, one hook in `render_scene.rs`, `post.rs` |
| **story** | `[Game] ContinueButton`: "Continue" in the main menu loads the newest save (own, quick or automatic; under it the save's name and place). `[Game] HistoryKey`: the conversation lines of this session, in play and during a conversation | Where does the main menu have room at every size, and which saves can be damaged or from another version? | `mainmenu.rs`, `dialogue.rs`, new modules |
| **fight** | `[Game] HealthBars` = `Original` (under the mouse), `Hurt`, `All`; `[Game] EnemyInfo`: name, level and running effects with their time, of the enemy under the mouse and the one attacked | What does the game show now, which texts and pictures for effects exist? How does it stay readable with 20 fighters? | `render_scene.rs` (bars), `hud.rs`, new module |
| **photo** | `[Game] PhotoKey` (default none): play stands still, the camera flies freely, no interface; a key writes a PNG in the size of the window or, under Vulkan, twice that | How does the pause of the settings pages work, and what breaks when the camera leaves its usual places (fading walls, visible rooms)? | `camera.rs`, new module |
| **map** | `[Game] MapNotes`: own notes on the area map, kept beside the save and never in it; names of exits that were used and of traders who were met | What does the level data say about exits and traders? Where do notes live so that several saves do not mix? | `automap.rs`, new module |
| **report** | the exports that make drivers choose the strong chip under OpenGL; `[Display] GraphicsCard` (Vulkan: Automatic or a name from the list); `Summoner-x64.exe -report` writes `summoner-report.txt`: Windows, graphics card and driver, both renderers tried, settings that differ, the end of the log, no user names or paths; `-speedtest` plays a fixed scene with each renderer and writes the times into the same report | Can an exe that lld links export data; what in the log names the user? | `game/`, `device.rs` (choice only), new module |
| **docs** | an audit of README, the documentation site and the notes against the source; no code | | `docs/`, `README.md` |

## Rules
1. Every new setting has the original as one of its values, is on the settings pages with a text a player understands, and starts on the original. The owner chooses the defaults at the end from pictures.
2. With the new settings on the original value the game sends the same calls to the GPU and computes the same as before; no setting of the picture changes a state trace.
3. No file format of the original changes: saves load in `Sum.exe` as before. Own data goes into own files.
4. Lane borders: the files in the table. `settings/table.rs`, `lib.rs`: entries only. `device.rs`: **look** owns it, **report** changes only `vk_pick_gpu`, **glow** only adds its own calls.
5. Texts fit at 640x480, at 1366x768 and with `TextSize=150`, `InterfaceScale=133`.
6. Shaders: `src/rust/pathfinding/shaders/` and `tools/rust-shaders.mjs`. The validation layer stays silent.

## After the merge
**look**'s "Everything" takes in Mipmaps and Glow. Then the checks of round 21: unit tests, `check.mjs`, the recorded scenarios with everything on the original value, saves, editor, frame times, pictures.

## Result (2026-12-30)
All eight lanes and the audit are merged, every new setting starts on the original. Checks, cost and what was not tested: `docs/future/rust-port.md`, "Round 22". The owner chooses the defaults from pictures.
