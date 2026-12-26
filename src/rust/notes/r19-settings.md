# Round 19, settings: one table, what applies when, the design of the pages (2026-12-25)

Groundwork for "settings in the game" (`rounds-19-on.md`, Round 19 A). Tags: **Observed** = seen in the running game or a test on 2026-12-25; **Inferred** = read in the code only.

## 1. The table: `src/rust/pathfinding/src/settings/table.rs`
- One `pub static` per setting: where it is stored (`Store::Ini(key)` = summonerfix.ini, `Store::Cfg(offset, raw)` = the 0x40 bytes of summoner.cfg), kind with range, step or rows, default, page, when it
  takes effect, the Windows window's label, and the name and help for the pages in the game. 95 settings: 78 of the ini, 17 of summoner.cfg. `all()` walks them; `valid`, `row_of`, `rows`; `cfg_text`, `cfg_put`.
- Not in the table: the lists `[KeyBindings]`, `[ConsoleKeys]`, `[Registry]` (`settings/keys.rs` has the actions), `[Debug]`, and the retired keys.
- The Windows window reads labels, defaults, rows and limits from it. An empty label = not shown there (as before).
- **Observed:** round 17's checker (`tools/settings-window-test.ps1`, needs clang on `PATH`) before and after: options 138, display 315, keys 645, alone 30, fit 4 = 1,132 checks, 0 different.
  24 pictures at 96, 120, 144 and 192 dpi: the same below the title bar.

## 2. When each setting takes effect

| Setting | Effect | Evidence |
|---|---|---|
| Renderer | restart | Inferred: chosen once in `gr_init` |
| Mode, WindowWidth/Height | restart | Observed: file changed in play, nothing happens; after a restart it does |
| Exclusive* | restart | Inferred. **Lead tests** |
| GameWidth/Height, InterfaceScale | restart | Observed in play: no effect; GameWidth also seen after a restart |
| CenterMenus, CenterHud, SidePanelsOverWorld | restart | Observed in play: no effect; read once (Inferred) |
| FieldOfView, FrameRateCap | restart | Observed, both ways |
| VSync | restart; under Vulkan at the next new swapchain | Observed: in play nothing, then present mode 0 -> 2 when the window's size changed |
| Antialiasing | restart | Observed (OpenGL: 4 samples after the restart; Vulkan: still 1 after a new swapchain, 4 after a restart) |
| RenderScale, FsrSharpness | restart | In play nothing in the log changed. RenderScale after a restart: Observed (scene image 640x480 in a 1280x960 window). Sharpness: Inferred |
| Brightness (method), VulkanPresent | restart (VulkanPresent as VSync) | Brightness: no effect in play Observed; the rest Inferred |
| HiResInterface, LevelReverb | restart | Inferred: kept from the first level load |
| Soundcard | restart | Inferred: read when the sound starts |
| SkipIntroMovies, CameraZoomMax, InteractRange, ContainerRange | restart | Inferred: read at the game's start |
| Autosave* | restart | Observed for Autosave (no autosave after a level change); the others Inferred |
| XpMultiplier | restart | Inferred |
| GoldKey/Amount, SkillPointKey/Amount | at once | Observed: +777 gold, +3 points after the change |
| BossHeight, ClickRadius, DamageDice, ShadowSizes, TentacleGrab/Chance | restart | Inferred: kept from the first use |
| [Fixes] Enabled | restart | Inferred |
| KeyBindings, ConfigKey, SpeedKey, SpeedMode, SpeedFactor, SpeedBadge, [Editor] | at once (the file is watched) | Observed in the log |
| [Controller] | restart | Inferred: read once. Not tested, by the plan |
| Texture detail, fog distance, vertex lighting, character lighting | at once on Accept | Observed: 13, 5, 44 and 4 % of the picture changed (noise 3 %). Texture detail needs no level load |
| Dynamic lighting | at once | value saved Observed; effect Inferred (no such light in the test scene) |
| Main and minor characters' detail | at once | Inferred: read every frame |
| Volumes, EAX, gamma, camera speed and direction, chaining, solo question, conversation camera | at once | Inferred: read at each use. Gamma is the lead's to test |
| Old Anti-aliasing, VSync and Multiplayer of the Options screen | nothing to see in the 64-bit game | Inferred |

No setting waits for the next level, so the table knows two cases, `Now` and `Restart`.

### Making the others live (nothing of this is built)

| Setting | What it needs | Risk |
|---|---|---|
| FrameRateCap | set `min_reported_frametime`. Observed: 1/60 written there gives 60 fps at once | low |
| FieldOfView | set `interface_view_fov`; Observed: at once in both renderers when written | low |
| VSync | OpenGL: the swap interval; Vulkan: ask for a new swapchain (`vkc.extent.width = 0`) | low |
| FsrSharpness, RenderScale | read again, then a new swapchain and `rs_vk_post_resize` | low to medium |
| Window size, window and borderless | style and `SetWindowPos` from the game, and the globals `WINDOW_W`, `WINDOW_H`, `BORDERLESS` that are used on activation. Observed: size and style changed from outside (1280x960, 1600x900, borderless 2560x1440, back), both renderers follow at once, right shape, 120 fps, no error | low to medium |
| Antialiasing, Vulkan | `rs_vk_draw_set_samples`, `rs_vk_post_set_samples` exist; wait for the device first | medium |
| Antialiasing, OpenGL | a new window and context (the pixel format is fixed per window), so every texture again | high: restart |
| Interface layout and size | `resolution_table[2]`, `gr_screen`, fonts, `ui_scale`, mouse area, view, remembered shifts, bitmaps of open screens | medium to high: restart first, later perhaps from the main menu only |
| Renderer | shut one down, start the other, load every texture, new window | high: restart |
| Exclusive | the display mode | **lead tests**; restart |

Advice: make the first five rows live, keep the rest at restart with a "Restart now" button.

## 3. Design of the pages

**The old Options screen cannot take them.** Its texts are painted into its background pictures, with 75 fixed buttons in three layouts (640, 800, 1024). The pages are drawn from the panel, the text box, the font and the game's colours.

| Part | State |
|---|---|
| Panel, text box, text, wrapped text, clipping, tooltip, sounds, "point in rectangle" | exist (`ui_core.rs`, `gr2d.rs`) |
| Question box (title, text, buttons), drop-down list (`ui_choice_popup_*`) | exist |
| Row with switch, `<` list `>`, slider with number, Save and Cancel, help and "when" line, arrow keys | new in the proof, `settings/game_page.rs` |
| Tab row, scrolling, "press a key" row, text field, countdown in the question box | missing |
| VSDK's buttons, sliders, lists | exist, but in the script editor's look: not used |

**Pages** (from the table's `page`): Game (autosave, chaining, solo question, conversation camera, logo movies, zoom, ranges); Display and graphics (window, layout, renderer, frame rate, picture, detail); Sound; Controls (fast mode, camera, then the
list of actions with their keys); Controller (today's settings, changed with mouse and keyboard; steering pages with a controller waits for the end of the project); Extras (optional fixes, Tentacle Beast, script editor, cheats).

**Size.** Everything is a multiple of the font's height; the panel is at most 40 x 28 of them, centred. **Observed** (`settingspage fit`): all names, list rows and helps of the table fit at 640x480, 800x600 and the 1024x768 layout, with 12 or 13
rows; a longer page scrolls. A list row too wide for its place loses its remark in brackets. The pages use the interface's own drawing functions, so on wide screens and at a smaller InterfaceScale they sit and shrink with the rest of the interface.
At 50 % on a small window they are as small as the HUD; the page that sets the scale should perhaps ignore it (open).

**Ways in.** Options (main menu, play menu) and F2 open screen 12: that is where the pages open. F10 today starts the Windows window from the key thread (`host_keys.rs open_config_app`); it must hand over to the game's thread instead, and only in
states 2 (menu) and 4 (play) without a cutscene or conversation. The Windows window stays with `-settings`.

**Save.** The page keeps "shown" and "now" per setting, as the window does. Save: `ini::save_changed` for the ini (only what changed; width and height together), then summoner.cfg through the Options screen's own way (the options in memory,
`rs_render_scene_options_apply_detail`, `rs_main_loop_summoner_cfg_save`). If the ini cannot be written, nothing else is done and the page stays open. Cancel and Esc put back what was tried live (volume, gamma).

**"Keep these settings?"** for renderer, mode, sizes, layout, anti-aliasing, VSync:
- Live ones: apply, ask with 15 s; no answer, Esc or "No" puts the old values back; only "Yes" writes the file.
- Restart ones: Save writes the new values and the old ones into a section `[Pending]`, and offers "Restart now". The next start asks with the 15 s. "Yes" removes the section. No answer, or a start that finds `[Pending]` already tried once
  (the game crashed or was ended), puts the old values back. So a renderer that shows nothing heals itself.
- The countdown must run on real time, not game time.

## 4. The proof (`settings/game_page.rs`)
Agent command only: `settingspage 1` opens, `0` closes, `fit` measures the table's texts into summonerfix.log. No key or button reaches it. One switch (fast mode sign), one list (toggle or hold), one slider (speed), all from the table.
In `ui_core.rs` two hooks, each one test of a bool while it is closed: `interface_frame` (the page takes all input) and `interface_draw`.
- **Observed:** pictures at 640x480, 1920x1080, 3840x2160 (a borderless window larger than the 2560x1440 desktop, OpenGL and Vulkan) and InterfaceScale 50. Mouse: click, list, slider drag, Save; the game followed the file at once.
  Keyboard: Down, Left, Enter saves; Esc writes nothing; the game gets no key while the page is open.
- The game does not pause behind the page. Not tried: the main menu, over other screens, wide menus, the editor.

## 5. Checks
- 333 unit tests pass, 1 ignored. `tools/check.mjs --no-sweep`: 0 errors, 0 warnings. `extern-check`: 0 real. The window checker again with the last exe: 1,132 checks, 0 different.
- 12 golden scenarios on this exe and on one built from the round's base commit, in one folder (mainmenu-screen, ui_core-options, ui_screens-menus, writer-options-mainmenu, features-options-level, writer-help-state,
  writer-states-credits-debughelp, writer-2d-help-fonts, keys-bindings-mouse, display-badge, ui_gadget-loadgame, features-widescreen-keys). **Observed:**
  - 9 differ from the golden traces in nothing that was compared. mainmenu-screen (from frame 600) and features-widescreen-keys (from frame 2180, a save) do, the same way with the base exe, so not through this work.
  - New against base: state, pictures, OpenGL calls, tables and files equal in 11.
  - features-options-level: the first run of the new exe differed from frame 282 (the camera's zoom). Run again: 3 of 3 with the new and 4 of 4 with the base exe are equal to each other, and the base equals the golden one. The scenario holds
    the zoom key for 2,500 ms of real time, which fits (Inferred).
  - Not compared: host traces, movie traces and captures (not collected).
- One crash seen, with both exes: a second `level IonaEXT02 IonaEXT02_v2` while the first load's cutscene flag was still set; the known case of AGENTS.md (Inferred, not looked into).
- **Not tested:** exclusive full screen, the gamma ramp and gamma by eye, volumes by ear, EAX, the controller, window mode changed by the game itself (only from outside), a real 4K monitor.

## 6. Open for the owner
1. Which hard settings should be live? Advice above.
2. Does F10 open the pages (plan, point 6)? Then the window is reached with `-settings` only.
3. Drop the three old boxes (Anti-aliasing, VSync, Multiplayer) from the pages? They do nothing in the 64-bit game, and two have the names of settings that work.
4. Should play pause while the pages are open? (The old Options screen: see `docs/sum-exe/interface.md`.)
