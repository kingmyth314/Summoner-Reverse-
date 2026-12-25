# Round 17: SummonerFix into the game, the script editor for players (plan, 2026-12-24, settled 2026-12-25)

**Started 2026-12-25** (the owner also gave the desktop for that day). The owner asked for it on 2026-12-24 and answered its three questions on 2026-12-25 (last section). Base: main 844355e5 (round 16, the switch).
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

**Step 0's answers (Observed, 2026-12-25, round 16's final exe):**
- **A clean folder plays without a settings file.** A folder with only the game's twelve original data files, the three movies and our exe: the game started at 1366x768, borderless on the whole screen, and played
  the movies; Masad loaded and ran from it in test mode. It writes its own small `summonerfix.ini` (`[Registry]`: version and install path) at the first start.
- **The game reads the editor's files back from both places.** Masad's three edited files were loaded with their edited sizes when they lay in the game folder and when they lay in `data\scripts` and
  `data\tables`; without them the packed ones were loaded (file trace). So Save may keep writing where it writes today.

## Steps

| Step | What | Done when |
|---|---|---|
| 0 | The two unknowns above, in a test folder of its own. A list of all 146 keys: kept, dropped, or only for the original game | every key has an answer; a clean folder plays or the reason is known |
| 0b (done 2026-12-25, see Log) | **The minimise fault** (found 2026-12-24 in both versions): `Mode=Exclusive` under OpenGL, minimise and restore during a movie; the window flips and can stay minimised. Fixed in the Rust and in `modern/display.cpp` | ten minimise and restore cycles, in a movie and in play: one minimise and one restore call each, never stuck (needs the owner's desktop) |
| 1 | **One file for the player:** the game starts with sensible settings when there is no ini, and writes the ini when a setting is first changed | only `Summoner-x64.exe` added to a game folder: it plays, windowed and full screen, OpenGL and Vulkan |
| 2 | **The settings window in Rust, inside the game's exe:** the six windows of `config.c` (keys, display, features, fixes, controller, cheats). `F10` opens it in play; `Summoner-x64.exe -settings` without the game | the same clicks in the C and the Rust window write byte-identical ini files, for every control; the running game takes key changes live as before |
| 3 | **Only settings that do something** in that window: no switches for fixes that are always on; the opt-in fixes stay | every control shown is read by the game (a check in `tools/check.mjs`); the window links to or names the page of always-on fixes |
| 4 | **The script editor as a setting:** `[Editor] Enabled=0` and `Key`, in the settings window. The input gate becomes this setting; the old `ScriptEditorKey` still works. The same gate in the C++ builds, and through SummonerFix for `Sum.exe` (owner, 2026-12-21: for all versions) | the 14 editor scenarios identical with agent mode off as the gate; with the setting off, nothing in the game changes |
| 5 | **Saving that a player can use:** before the first Save of a level its packed files are copied out to where the game reads them, and every Save keeps a dated copy of all three files | a level edited from a clean folder, saved, reloaded and played shows the edit; the copy restores it |
| 6 | **The editor's data-losing bugs** (table below), fixed one by one in the Rust, each confirmed in the game before it counts as fixed | per bug: the fault shown without the fix, gone with it; a save without the bug's trigger stays byte-identical |
| 7 | Retest: the 417 OpenGL, 14 editor and 30 Vulkan recordings, the unit tests, saves both ways, the sweep; the player's instructions rewritten | no unexplained difference |

### Step 6, bug by bug

What each bug does: `docs/sum-exe/game-bugs.md`. The column "Fix" is the design, nothing is written yet.

| Bug | Fix | Test |
|---|---|---|
| C220 | the three missing pointer checks: no navpoint, no death move, no cutscene script loaded | three new scenarios; the first two are crashes that lose the unsaved work |
| C221 | the copy loops stop at the end of the file; Save then refuses with a message and leaves the old file as it was | `editor-c221`, today stopped by a watcher |
| C222 | Camera mode's New refuses at 750 navpoints, as Navpoint mode does | `editor-c222` |
| G220 | Save writes the character's header whatever kind its navpoint is; if the format cannot say it, the placement is refused | new scenario, saved and loaded again |
| G221 | Save keeps every `$Ambient:` line whose name the open script does not define | new scenario from `masad_v2`: 37 lines before and after |
| G222 | Save writes only the items of the open script from memory, the others as they were in the file | new scenario in `sewer` after a level with more items |
| G223 | deleting a navpoint also moves the references of dead characters, cutscene actions and level items; "in use" looks at them too | new scenario for each of the three |
| G224 | deleting the last cutscene action removes the record from the cutscene table | `editor-cutscene-del` |
| G225 | removing a level item renumbers the later ones | new scenario: remove, then edit another |
| G226 | skills scale with the level, and level 0 uses the leader's. Not saved to a file, but wrong in the running game | new scenario, values read back |
| G227 | `+Prop:` lines are kept and written back | `sewer` opened and saved: its `+Prop:` lines unchanged |
| K220 | the door window shows the real range, volume and roll-off | `editor-door-1`: OK without a change leaves the sound lines as they were |

- **The C++ builds and `Sum.exe` keep these bugs:** the C++ is the reference the recordings come from. There the editor gets its setting (step 4) and the setting's text says what Save can lose.
- **Recordings that will differ on purpose:** `editor-c221`, `editor-c222`, `editor-cutscene-del` and the door scenarios, perhaps others that delete navpoints or open the creature window (**Inferred**
  from their headers). Before the first fix, each scenario's saved files are listed against the bugs it touches; a difference counts as explained only if that list predicted it. The old recordings stay.

### Order

1. Step 0 alone: its answers decide steps 1 and 5.
2. Side by side: settings (steps 1 to 3) and editor (4, then 5, then 6). In step 6 the bugs of one source file go to one agent.
3. Step 0b's code can be written at any time; its test, and the full-screen part of steps 1 and 2, wait for one block on the owner's desktop, which needs a new OK.
4. Step 7 last, on the merged build.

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

## The owner's answers (2026-12-25)
1. **Switches for the bug fixes:** none in the 64-bit game, always on, and documented for this version. The list: `docs/rust-game-fixes.md`; `tools/check.mjs` fails when a numbered fix has no row there.
2. **The settings window:** a normal Windows window.
3. **The editor's data-losing bugs:** fix them.

## Log
### Step 0b, the minimise fault (2026-12-25)
- **Reproduced (Observed)** with a display mode other than the desktop's (`ExclusiveWidth=1920`, `ExclusiveHeight=1080` on 2560x1440, OpenGL): round 16's exe did not stay minimised in 5 of 9 cycles. At the desktop's own mode it passed every cycle that day; the failures of 2026-12-24 there did not come back, so that they are gone is **Inferred** from the same code path.
- **Three causes:** `ShowWindow` inside the activation message sent the next message; Windows put the window back up when the desktop's size changed after the minimising (**Observed**); the OpenGL driver of the test machine (Intel Arc) takes over a window that covers the screen and takes the game's mode away again. That it is the driver is **Inferred**: a plain window without graphics kept its mode in 5 of 5, Vulkan ended right in 6 of 6, OpenGL did not.
- **The fix, both versions (`display.rs`, `display.cpp`):** the message only notes the change; a timer carries it out once and looks four times a second; minimise first, then the desktop's mode; under OpenGL at another mode the window comes back small and is then one column wider than the screen (`get_map` leaves the column out); for two seconds after a change it is checked, and repaired at most three times.
- **Result (Observed):** 60 of 60 cycles ended right: 12 Rust and 12 C++ at 1920x1080 under OpenGL, 18 Rust under Vulkan, 9 and 9 at the desktop's mode. One Vulkan cycle flipped three times before it settled. The picture had the same size before and after a return in four of four captures.
- **Not tested:** other graphics cards, two monitors (the extra column would show on a monitor to the right), Windows 10, the C++ under Vulkan with the last form.

### Steps 1 and 2 on the desktop: a real F10 (Observed, 2026-12-25)
The Rust exe in a clean folder, started as a player does; F10 sent as a key press, twice in each set-up: no ini at all, Vulkan, `Mode=Window`, and `Mode=Exclusive` at the desktop's mode, at 1920x1080 under OpenGL and at 1920x1080 under Vulkan. 12 of 12: the settings window opened in front as a second process. Closing it went back to the game by itself in the first three set-ups. In exclusive mode the game was minimised and stayed so until it was brought back from the taskbar, then at the right mode.

### Step 7, the retest (2026-12-25)
The results are in `docs/future/rust-port.md`, "Round 17". The final build is fc26d9f6. The new editor reference: `golden-2026-12-25-editor-rust`, beside the golden folder, outside the repository.
