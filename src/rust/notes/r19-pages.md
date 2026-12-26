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
| `live.rs` | **a stand-in**; the agent "live" writes the real one. It takes nothing, so display settings go the way of the restart |

## How it works
- **Ways in:** F2 and both Options buttons (`interface_set_screen(12)` asks `instead_of_options`), and the settings key (F10), which the key thread hands to the game's thread. The key does nothing in a conversation, a cutscene, the script editor or
  under a message box. `-settings` still opens the Windows window. F10 no longer does.
- **The old Options screen** stays: `settingspage old` (agent command) or `[Debug] OldOptions=1`.
- **Input** comes from the window's messages while the pages are open: arrows, Page Up and Down, Home, End, Tab and Shift+Tab (pages), Enter, Space, Delete (standard value, or takes added keys away), Esc, the settings key; mouse: click, slider, wheel.
- **Play pauses** while the pages are open, and goes on only if the pages paused it.
- **Save** writes the ini first (only what changed). If that fails, nothing else is done. Then `summoner.cfg`. Volumes and brightness are tried at once; Cancel and Esc put them back.
- **Display settings that can hide the picture** are asked about, 15 s of real time (`GetTickCount64`). Live ones: applied, asked, written only at "Keep them". Restart ones: written with the old values in `[Pending]`, asked about after the restart.
  `Tried=1` is written before the question, so a start that finds it puts the old values back without asking.
- **Restart now** starts the same exe with the same words and `-after PID`; the new one waits (at most 30 s) until the old one has ended. In play the question says that everything since the last saved game would be lost.
  No restart is asked for when a value goes back to what the running game started with.
- **Text size:** the text is drawn at (game height / 768), so InterfaceScale does not shrink the pages; 14 rows at every size tried.

## Evidence (all Observed, 2026-12-25)
- 344 unit tests pass, 1 ignored: steps, typed values, scrolling, keys and conflicts, what Save does, `[Pending]`, the layout.
- `settingspage fit` at 640x480, 1920x1080, 3840x2160 and InterfaceScale 50 (OpenGL), 1920x1080 (Vulkan): 0 of 125 rows, list values or helps too wide. Captures of all six pages at each; I looked at a page of every size, not at all of them.
- Repeatable scenarios: `settings-mouse`, `settings-keys`, `settings-refused` (conversation), `settings-cutscene`; pictures looked at.
- Free runs: Esc writes nothing (both files byte for byte); Save; `[Pending]` written; Restart now from the menu, then "Keep them", no answer (old values back after 15 s), and a start with `Tried=1` (old values back, no question); the restart question
  in play and "Go back"; a write-protected ini (message, nothing saved); the live question with `[Debug] LiveStub=1` (yes, no, no answer).
- The Windows window's checker: 0 different. It still counted 1,132, because it only compares what both windows have; two checks for Friendly fire make it 1,134.

GOLDEN

## Scenarios that open the old Options screen
They have `#ini Debug OldOptions=1` now: `ui_core-options` and `writer-options-mainmenu` (golden), `display-window-options`, `options-ingame-nogamma`, `writer-options-playmenu`, `writer-sound-options-volume`, `writer-ui-options` (not golden).

## Not tested
- The real `live.rs` with the pages.
- A real press of F10 (posted messages and the agent's `configkey` only), a real mouse or wheel.
- "Restart now" pressed in play (only the question and "Go back"); a restart into Vulkan or exclusive full screen; a restart without `[Debug] MultiInstance`, as a player has it.
- Volumes by ear, brightness by eye, the gamma ramp, exclusive full screen, a controller, a real 4K monitor, the script editor.
- What Friendly fire does. `tools/check.mjs` reports one error until its rule is merged: written, but not read by the game.
