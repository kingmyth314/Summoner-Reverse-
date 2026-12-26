# Round 19, "pages": the settings pages in the game (2026-12-25)

Six pages (Game, Display and graphics, Sound, Controls, Controller, Extras) with every setting of `settings/table.rs` except the three dead boxes of the old Options screen, which keep their bytes in `summoner.cfg`. Also `[Game] FriendlyFire` in the
table (Original, Off, On; the rule itself is another agent's). Design it follows: `r19-settings.md` part 3 and the lead's decisions in `rounds-19-on.md`.

## Files (`src/rust/pathfinding/src/settings/`)
| File | What |
|---|---|
| `game_page.rs` | opening and closing, the pause, input, Save, the questions; not compiled for the unit tests (it needs the game) |
| `game_page_model.rs` | what is shown and what was read, rows, texts, steps, typed values, keys and conflicts, what Save has to do; no game in it |
| `game_page_layout.rs` | where everything is for any picture and text size |
| `game_page_draw.rs` | the picture: the marble of the game's message box, bronze lines, its green, its font |
| `pending.rs` | `[Pending]`: the old values of settings that wait for a restart |
| `live.rs` | the agent "live"'s (`r19-live.md`): `can_apply_value` decides between now and a restart, `apply` changes and puts back |

## How it works
- **Ways in:** F2 and both Options buttons (`interface_set_screen(12)` asks `instead_of_options`), and the settings key (F10), which the key thread hands to the game's thread. The key does nothing in a conversation, a cutscene, the script editor or
  under a message box. `-settings` still opens the Windows window. F10 no longer does.
- **The old Options screen** stays: `settingspage old` (agent command) or `[Debug] OldOptions=1`.
- **Input** comes from the window's messages while the pages are open: arrows, Page Up and Down, Home, End, Tab and Shift+Tab (pages), Enter, Space, Delete (standard value, or takes added keys away), Esc, the settings key; mouse: click, slider, wheel.
- **Play pauses** while the pages are open, and goes on only if the pages paused it.
- **Save** writes the ini first (only what changed). If that fails, nothing else is done. Then `summoner.cfg`. Volumes and brightness are tried at once; Cancel and Esc put them back.
- **Display settings that can hide the picture** are asked about, 15 s of real time (`GetTickCount64`). Live ones: applied, asked, written only at "Keep them"; the frame cap, the view, the render scale and sharpness are not asked about. Restart ones: written with the old values in `[Pending]`, asked about after the restart.
  `Tried=1` is written before the question, so a start that finds it puts the old values back without asking.
- **What the game refuses is not saved:** the page says why ("Vulkan could not make the picture for these settings") and shows the old value. Render scale and sharpness say that they do nothing while OpenGL runs.
- **Restart now** starts the same exe with the same words and `-after PID`; the new one waits (at most 30 s) until the old one has ended. In play the question says that everything since the last saved game would be lost.
  A value that goes back to what the game is running with is only written: no question, no restart, and it leaves `[Pending]`.
- **Text size:** the text is drawn at (game height / 768), so InterfaceScale does not shrink the pages; 14 rows at every size tried.

## Evidence (all Observed, 2026-12-25)
- After the merge with the live settings 351 unit tests pass (344 before), 1 ignored: steps, typed values, scrolling, keys and conflicts, what Save does, `[Pending]`, the layout.
- `settingspage fit` at 640x480, 1920x1080, 3840x2160 and InterfaceScale 50 (OpenGL), 1920x1080 (Vulkan): 0 of 125 rows, list values or helps too wide. Captures of all six pages at each, looked at. 3840x2160 was a borderless window larger than the 2560x1440 desktop.
- Repeatable scenarios: `settings-mouse`, `settings-keys`, `settings-refused` (conversation), `settings-cutscene`; pictures looked at.
- Free runs: Esc writes nothing (both files byte for byte); Save; `[Pending]` written; Restart now from the menu, then "Keep them", no answer (old values back after 15 s), and a start with `Tried=1` (old values back, no question); the restart question
  in play and "Go back"; a write-protected ini (message, nothing saved); Restart now from play into Vulkan without `[Debug] MultiInstance`.
- With the real `live.rs`, on OpenGL and Vulkan, in the main menu and in play: window size changed and Esc, changed and kept, VSync with no answer for 15 s, field of view; on Vulkan a refused window size and a refused
  render scale (`applysetting fail 1`): message readable, old value back in the game and the file. Exclusive full screen saved for the next start (not started) and taken back. The pages keep the game's shape after the size change.
- The Windows window's checker: 0 different. It still counted 1,132, because it only compares what both windows have; two checks for Friendly fire make it 1,134.

- 16 golden scenarios before the merge (mainmenu-screen, ui_core-options, ui_screens-menus, writer-options-mainmenu, features-options-level, writer-help-state, writer-states-credits-debughelp, writer-2d-help-fonts, keys-bindings-mouse,
  display-badge, features-widescreen-keys, hud-hotbutton, writer-hud-buttons, writer-hud-keys, writer-saveload-playmenu, keys-speed-badge): 12 differ from the golden traces in nothing that was compared. The other four (mainmenu-screen,
  features-widescreen-keys, writer-hud-keys, writer-saveload-playmenu) do, and there state, pictures, OpenGL calls, screens, tables, files and sound calls equal those of an exe of the round's base commit in the same folder.
  Eight of the 16 again after the merge: the same result. Host and movie traces and the captures were not collected.

## F10 or Alt alone stopped the game (fixed)
`DefWindowProc` answers the release of F10 or of Alt alone with `SC_KEYMENU`: Windows waits in its menu loop. **Observed**, with the messages posted as Windows sends them: in a window with a title bar (`Mode=Window`) the frame counter stood still until Esc;
Shift did not free it. Borderless ran on. The same in the round's base exe and in the C++ exe of the golden set (2026-12-23), so it is not from this round. The original's window procedure has the same line
(`vsdk/unnamed_os_0x530b90.cpp`); that `Sum.exe` itself does it is **Inferred**, not run. It matters now because F10 opens the pages, and Alt is the key of chain attack slot 3. `input_os.rs` drops `SC_KEYMENU` when no letter comes with it; Alt+Space
has one (not tested). The C++ is unchanged.

## Scenarios that open the old Options screen
They have `#ini Debug OldOptions=1` now: `ui_core-options` and `writer-options-mainmenu` (golden), `display-window-options`, `options-ingame-nogamma`, `writer-options-playmenu`, `writer-sound-options-volume`, `writer-ui-options` (not golden).

## Not tested
- A real press of F10 (posted messages and the agent's `configkey` only), a real mouse or wheel.
- A start in exclusive full screen; borderless chosen on the page (the agent "live" tested the change itself); both refusals at once with other settings that need a restart.
- Volumes by ear, brightness by eye, the gamma ramp, exclusive full screen, a controller, a real 4K monitor, the script editor.
- What Friendly fire does. `tools/check.mjs` reports one error until its rule is merged: written, but not read by the game.
