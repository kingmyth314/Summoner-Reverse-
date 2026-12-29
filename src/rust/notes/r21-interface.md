# Round 21, lane interface: an interface larger than 100 % on wide screens (2026-12-29)

## Step 0: can play use a smaller coordinate space?

**The question.** The game resolution is only a coordinate space; the output map scales it into the window. Can play use, say, 1024x576 while the full
panels, side panels and menus keep their 1024x768?

**The answer: not with one fixed resolution; yes, if the space changes with the screen.** (Observed in the code.)

- `gr_set_clip` cuts every clip to `gr_screen.max_w` x `max_h`. In a fixed 1024x576 game no call can draw lines 576 to 767 of a panel, so a second
  transform behind the clip would be needed for every 2D call, every read-back (thumbnails) and the models in the panels.
- What reads the size: `gr2d.rs` (clips, fades, `gr_screen_width/height`), the back ends' viewport and clip projection, `host_display` (`compute_map`, the
  mouse, captures), the 3D view (`interface_set_view_clip`), and the interface through the wrappers in `features/widescreen.rs`. All read it when they draw,
  except: `gr_screen.aspect` (set once; the shape does not change here), the shift of `widescreen.rs` (computed once), the loading bar's corners (computed
  at the start) and the mouse (positions of the frame before).
- Both renderers turn a viewport into window pixels when they draw, so the picture keeps the window's resolution in any space.

**Chosen:** the game keeps its own space (1366x768 at 16:9), and `features/play_space.rs` changes `gr_screen.max_w/max_h` to a smaller space of the same
shape while play shows only the HUD, a conversation, the pickup, assess or play menu box (screens 0, 13, 4, 20, 9). Everything else gets the game's own space:
menus, full and side panels, settings pages, cutscenes, the script editor, loading, movies.

**Weighed and not taken:** a second transform for 2D only (every wrapper, the clips, the models and the text sizes would need it); a fixed smaller
resolution with panels drawn smaller (above); larger HUD pictures (each screen's layout and hit tests are numbers in the code).

**Consequence.** The smaller space has fewer than 768 lines, so one shift for the whole layout no longer does: the conversation starts at line 6, the HUD
ends at line 768. Each part has a place (`Place`): bottom, top, middle. A side panel needs the 768 lines, so the HUD is at 100 % while one is open.

## How it works

| File (`src/rust/pathfinding/src/`) | What |
|---|---|
| `features/play_space.rs` | the space of play, the places, the largest size (`most_percent`), five unit tests |
| `features/widescreen.rs` | the interface's shift, clip, mouse and 3D view in that space |
| `ui_core.rs`, `hud.rs`, `automap.rs` | `placed(...)` around the parts with a place of their own |
| `main_loop.rs`, `game_misc/gameseq.rs`, `movies/play.rs` | where the space is chosen, and left before a level load, a state change or a movie |
| `settings/table.rs`, `display.rs`, `game_page_model.rs` | the sizes 110, 120, 125, 133 and 150; both settings pages leave out what does not fit |

- **The largest size** is the game's width / 1024, at most 150 %, and only in a game 768 lines high: 133 % at 16:9, 120 % at 16:10, 150 % at 21:9, 100 % at
  4:3. A larger value in the ini is cut, with a line in the log ("a game of 1024 x 768 has room for 100%").
- `CenterHud=0` leaves the interface at 100 %.
- **100 and below:** nothing of this runs. `InterfaceScale=100` switches it off; it stays the default. A change needs a restart, as before.
- The pickup, assess and play menu boxes go up when the middle of the screen would put them over the HUD (21:9 at 150 %).

## Evidence (all Observed, 2026-12-29)

- **Off is the same as before.** The round's base exe against this one, same scenario: the state trace is identical (`trace-diff`), OpenGL calls, `GrTrace` and pictures (every 10th frame) are
  byte-identical. 100 %: HUD, panels, boxes, conversation, pickup, world map, the Undead Rider's fight (6,000 frames), `CenterHud=0` with `CenterMenus=0`.
  75 %: panels, world map. 50 %: conversation. 4:3 with 133 in the ini: the state trace is identical to 100 % in six scenarios.
- **On is not the same state trace** as off: the larger HUD changes the 3D view, so the camera differs from frame 2, and with it what depends on being seen.
  The base exe has the same between 100 % and 75 %. The Undead Rider's fight gave the same log at 133 % and 100 %.
- **Looked at beside 100 %, with posted clicks:** HUD icons, portraits, tooltips, solo, pause, hot buttons (skill dragged there, tooltip, click, key),
  play menu, "Are you sure?", conversation, pickup with its message, assess box, tutorial, loot names, world map labels, chain message, Game Over text,
  character, journal, inventory, shop, item information with the comparison, skills, map, load screen with its picture, settings page, cutscene bars, level load.
  The assess box, the chain message and Game Over were forced with agent commands, not reached by playing.
- **Shapes:** 16:9 (133), 16:10 (120), 21:9 (150), 4:3 (cut to 100); windows 640x360, 900x506, 1366x768, 1280x800, 1280x540, 1920x1080 (125), 2560x1080;
  maximised to 2560x1369 and back while playing, OpenGL and Vulkan.
- **Vulkan:** 12 runs with the validation layer, 0 errors, 0 warnings: plain, `Antialiasing=4` with `RenderScale=0.5`, and with `RenderScale=2`.
- **Battle mode** at 133 %: the battle, its pause menu, the result panel, a click on "Change setup", the setup screen.
- **Settings:** clicked up from 100: 110, 120, 125, 133, then 50 (150 is not offered at 16:9); saved, the ini held 133. At 4:3 the step up from 100 is 50.
- **Unit tests:** 463 passed. Four planted faults (a larger limit, no room kept above the HUD, a side panel in the smaller space, too many sizes offered)
  each failed its own test and were taken out.
- **Frame time**, Undead Rider, 1920x1080, Intel Arc 140V: not measurable here. The runs jump between about 1.5 and 5.5 ms with the setting on and off alike, and
  other work ran on the machine. OpenGL, 3 runs each: off 2.15 ms (1.97 to 2.67), on 2.06 ms (1.52 to 2.43). Vulkan, 7 runs each: off 2.58 ms (1.41 to 5.30), on
  3.00 ms (1.50 to 4.58); a build ran at the end of that series.

## Weak points

- A side panel (map, skills, spells) needs the 768 lines, so the HUD goes back to 100 % while one is open. The icon just clicked is then no longer under the
  cursor, and a second click there can hit a hot button.
- Menus and full panels do not grow; they already fill the height.
- ~~At 100 % and below on a wide screen the world map's labels stand beside their towns. Left as it is.~~ **Corrected the same day**, see below.

## Not tested

- A real mouse, keyboard or controller, exclusive full screen, a real 21:9 monitor, 4K.
- The choice popup in play (the call tried opened none in either build), the script editor and movies at more than 100 %.
- The item trade screen, the speed badge.
- The Win32 settings window: its list is covered by the unit test only.

## Follow-up: the world map's labels at 100 % and below (2026-12-29)

**Cause (Observed in the code and in the game).** `worldmap_frame` takes a label's place from `gr_project_vertex`, so it is a place on the screen.
`worldmap_draw_location` draws it with the interface's calls (`ui_gr_string`, `ui_gr_bitmap_float`, the text box), and those add the shift that centres the
1024x768 layout: (w - 1024) / 2 to the right, and h - 768 down below 100 %. The arrows to towns out of view had a second fault: their border is a table for
1024x768, so on a wide screen they stopped short of the right edge.

**Fix, always on.** `placed(Place::World, ...)` now also works in the game's own space: `widescreen::unshifted` draws without the shift. The border reaches as
far as the screen does (`past_layout`; its unit test caught a planted fault). At 4:3 and 100 % both are zero.

**Same path?** Only the world map's labels and arrows go through it. Loot names, speech labels and health bars use the unshifted calls already (read in the code).
The labels cannot be clicked or hovered; the only input is the L key, which hides them.

**Evidence (Observed),** the merged exe without the fix against the one with it:
- 16:9, 16:10 and 21:9 at 100 % and in the taller space of 75 %, the camera turned through four directions, OpenGL: names on their towns, arrows on the border; the
  state traces are identical. For 16:10 and 21:9 the taller space was set as the game size (1637x1024, 2427x1024): `InterfaceScale` below 100 does nothing when the
  ini names a game size.
- Only the labels move: with L pressed the pictures are the same, byte for byte (16:9 at 100 and 75 %, 21:9 at 100 %), and with the labels on, at 16:9, only the places around
  them differ. 21:9 at 133 %: the same pictures as before the fix.
- 4:3 at 100 %: state trace identical, pictures, OpenGL calls and GrTrace byte-identical (world map, panels). The same for the panels at 16:9, 100 and 75 %.
- Vulkan, 16:9, `Antialiasing=4`: 0 errors, 0 warnings.
- One run (16:10, 75 %) differed in the camera from frame 418 on. Two repeats with each exe were identical; the scenario holds a key for 90 ms of real time (Inferred cause).

**The dark strips beside the battle's result panel** were made by the test, not by the game: the battle's menu listens to window messages, the agent's `key Esc`
is not one, so the menu stayed open under the panel when `skirmish end` came. A player's "Give up" closes the menu first. `skirmish end` now closes it too.
