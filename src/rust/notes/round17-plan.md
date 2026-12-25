# Round 17: SummonerFix into the game, the script editor for players (plan, 2026-12-24)

**Draft: waits for the owner's answers (last section).** The owner asked for it on 2026-12-24. Base: main 844355e5 (round 16, the switch).
The controller check with the owner stays last and is not part of this round's bar.

## What is there today (read in the code 2026-12-24, nothing run)

**Observed:**
- **Most of SummonerFix is in the Rust game already:** display modes, widescreen, brightness, key bindings, console keys, fast mode, field of view, game options, controller, cheats, autosave,
  the tentacle grab. No DLL is involved.
- **`summonerfix.ini` has 146 keys; the Rust game reads 80.** Of the 66 others 54 are switches of single bug fixes; the rest are `[Hybrid]` (7, decompilation work on `Sum.exe`), `Diagnostics`,
  `CaptureEvery`, `FakeUptimeDays` (tests of the original), `MaxFPS` and `MaxTextureSize`.
- **The fixes are always on in the Rust game** (and in every fixed build): `[Fixes] Enabled=0` and the single switches change nothing there, except the opt-in ones (`BossHeight`, `ClickRadius`,
  `DamageDice`, `ShadowSizes`). The settings app still shows all of them as check boxes.
- **The settings app is a separate C program** (`src/summonerfix-config/config.c`, 1,709 lines, 6 windows). `F10` in the Rust game starts `SummonerFixConfig.exe` from the game's folder; without that file
  only the log says so.
- **The script editor opens for a player** (`[Debug] ScriptEditorKey`), **but its windows get no mouse or keys**: `input_os.rs` passes them on only with `[Debug] Agent=1`.
- **Its Save refuses files that are still packed** in a `.vpp` ("read-only"), puts the new files into the game folder itself, and backs up only the script file, not the two tables (`editor-trial.md`).
- **Its Save can lose data** (bugs C220-C222, G220-G227, K220 of the original; `docs/sum-exe/script-editor.md`, "What Save can break").

**Unknown, and answered first (step 0):** whether the game starts and plays from a clean folder with no `summonerfix.ini`; whether it reads back a file the editor saved into the game folder.

## Steps

| Step | What | Done when |
|---|---|---|
| 0 | The two unknowns above, in a test folder of its own. A list of all 146 keys: kept, dropped, or only for the original game | every key has an answer; a clean folder plays or the reason is known |
| 0b | **The minimise fault** (found 2026-12-24 in both versions): `Mode=Exclusive` under OpenGL, minimise and restore during a movie; the window flips and can stay minimised. Fixed in the Rust and in `modern/display.cpp` | ten minimise and restore cycles, in a movie and in play: one minimise and one restore call each, never stuck (needs the owner's desktop) |
| 1 | **One file for the player:** the game starts with sensible settings when there is no ini, and writes the ini when a setting is first changed | only `Summoner-x64.exe` added to a game folder: it plays, windowed and full screen, OpenGL and Vulkan |
| 2 | **The settings window in Rust, inside the game's exe:** the six windows of `config.c` (keys, display, features, fixes, controller, cheats). `F10` opens it in play; `Summoner-x64.exe -settings` without the game | the same clicks in the C and the Rust window write byte-identical ini files, for every control; the running game takes key changes live as before |
| 3 | **Only settings that do something** in that window: no switches for fixes that are always on; the opt-in fixes stay | every control shown is read by the game (a check in `tools/check.mjs`) |
| 4 | **The script editor as a setting:** `[Editor] Enabled=0` and `Key`, in the settings window. The input gate becomes this setting; the old `ScriptEditorKey` still works. The same gate in the C++ builds, and through SummonerFix for `Sum.exe` (owner, 2026-12-21: for all versions) | the 14 editor scenarios identical with agent mode off as the gate; with the setting off, nothing in the game changes |
| 5 | **Saving that a player can use:** before the first Save of a level its packed files are copied out to where the game reads them, and every Save keeps a dated copy of all three files | a level edited from a clean folder, saved, reloaded and played shows the edit; the copy restores it |
| 6 | **The editor's data-losing bugs**, only if the owner says yes: fixed one by one in the Rust, each confirmed in the game before it counts as fixed | per bug: the fault shown without the fix, gone with it; a save without the bug's trigger stays byte-identical |
| 7 | Retest: the 417 OpenGL, 14 editor and 30 Vulkan recordings, the unit tests, saves both ways, the sweep; the player's instructions rewritten | no unexplained difference |

Steps 1 to 3 (settings) and 4 to 6 (editor) touch different files and can run side by side. They meet in the settings window (step 4's two controls).

## What does not change
- `src/summonerfix/` stays in the repository and buildable: it is what makes the original `Sum.exe` and the VC6 builds run on Windows 11, and the save exchange tests need it. It gets only step 4's editor input.
- The settings file keeps its name and keys, so a player's present settings go on working, and the C++ builds share it.
- Test keys (`[Debug]`) stay in the game, off by default (owner, 2026-12-24), and are not shown in the settings window.
- No new crate: the window uses `windows-sys`, which is approved; the features it needs (`Win32_UI_Controls`, `Win32_UI_Shell`) are in the copy already on the disk (**Observed**), so nothing is downloaded.

## Risks
- **The settings window and the game in one exe:** the game allows one instance. `-settings` must not count as one, and `F10` from full screen must behave as today (the game minimises in exclusive mode).
- **Copying files out of the archives** puts game data into the player's own folder, which is what the editor needs; nothing of it may reach the repository.
- **A loose file hides the packed one** for every exe in that folder, the original too. The settings window must be able to undo all of the editor's files.
- **Testing the settings window** needs clicks on a window of its own: messages are sent to its controls, never the real mouse, so it can run beside other tests.

## Questions for the owner
1. **Switches for the bug fixes** in the 64-bit game? Recommended: no, always fixed, as today. Switches would need the original's code kept beside each of the fixes.
2. **The settings window:** a normal Windows window as now (recommended for this round), or a screen inside the game in its own style? The second is a larger piece of work and could follow later.
3. **The editor's own bugs:** fix those that lose data (recommended), or leave the editor as Volition made it, with only the safety copies?
