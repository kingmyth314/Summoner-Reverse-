# Round 22, "report": the graphics card, a report about the computer, a speed test, clean starts (2026-12-30)

Marks: **Observed** (run), **Inferred** (read in the code, not run), **Unknown**. Made for a second computer with a graphics card of its own.

## Files (`src/rust/pathfinding/src/`)
| File | What |
|---|---|
| `src/rust/game/src/main.rs`, `build.rs` | exports `NvOptimusEnablement` and `AmdPowerXpressRequestHighPerformance`; asks `report::main` before the game |
| `graphics_cards.rs` | the choice of the card, the rows of the setting, the list of cards from Windows (dxgi) |
| `report.rs` | the command line, the names of this process's settings file and log, the look at the game's files, errors into the log |
| `report/program.rs` | the report, its windows, the messages about OpenGL and Vulkan |
| `report/clean.rs` | takes names and paths out |
| `report/system.rs`, `files.rs`, `different.rs` | the computer; the game's files; the settings that differ |
| `report/child.rs`, `probe.rs` | this exe again as a child with a time limit; starts OpenGL or Vulkan in a hidden window |
| `report/speed.rs`, `times.rs` | the speed test's game, its numbers |

## The graphics card
- **Exports.** Both names are data, value 1. `tools/rust-game.mjs` checks each exe for them beside its old header checks, and fails when a name is missing, has another value or lies in code.
  What the drivers do with them is Unknown here: this computer has one chip.
- `-Wl,` cannot pass the option (it splits at the comma of `NAME,DATA`); build.rs uses `-Xlinker` twice for each.
- **`[Display] GraphicsCard`**, default `Automatic`: the first separate card with Vulkan 1.3, else the first card, as before. Vulkan only. A name is compared without case, blanks, (R) and (TM).
  An unknown name, or a card that cannot run the game, gives a line in the log and Automatic. The settings pages offer the names Windows gives; a name that is not there now is kept until the player changes it.

## `-report`
- Writes `summoner-report.txt` beside the exe, says so in a window, and offers to open it in Notepad. Nothing is sent; the program has no network code.
- OpenGL and Vulkan are started in children (`-report-try opengl|vulkan`, 20 seconds each), so a driver that crashes or hangs is a line in the report. A child writes `summoner-report-try.log`, which is deleted.
- Vulkan goes the game's own way to a device (`device.rs`, `probe`), so its reasons are the game's own.
- **Names and paths.** Every line of the file goes through `clean.rs` last. The game's folder becomes `<game>`; any other path is cut to `<path>` up to its closing quote or the end of the line; the names of the
  player, the player's folder and the computer become `<name>`, whole words only, also each part of a name of three letters or more. A setting's value is printed only when the setting can have it; key bindings and
  mods are counted, not listed. So a word of the report that is also a part of the player's name is replaced too.
- Not in it: the serial numbers of anything, the network, other programs, the saves.

## `-speedtest`
- Asks first, then plays the battle "Host against host" (84 fighters) once with OpenGL and once with Vulkan, and adds the result to a report.
- The child (`-speedtest-run`) is the game with `summoner-speedtest.ini`, a copy of the player's settings without `[Debug]` and `[Pending]`, with VSync, frame cap, autosave and mods off, a fixed frame time of 1/60 s
  and a fixed seed, so every computer plays the same fight. Exclusive full screen becomes borderless, the gamma ramp becomes the shader. No sound.
- It measures 1,200 frames or 15 seconds after the first 60 frames of the fight, and ends the process at once: the game's own closing, which writes summoner.cfg, does not run.
- Limits: the child ends itself after 40 seconds, the parent ends it after 45. An error box of the game, or Vulkan not starting, is a line of the report and no window. The test goes on when its window is not in front.

## Clean starts
What the exe did before (Observed, by renaming one file at a time), and does now:

| Missing | Before | Now |
|---|---|---|
| `tables.vpp` | crash, 0xC0000005, no word | names the file, does not start |
| `summoner.vpp` | "Unable to open cursor-walk.vbm" with a path of 2000 | the same |
| another `.vpp` | the menu comes; what is missing shows later | names the files, asks "Start the game anyway?" (No is the default) |
| all | crash | "This program needs an installed Summoner: copy it into the game's folder" |
| a `.vpp` copied in part | as missing or worse | found by its length: each `.vpp` says in its first 16 bytes how long it is |

- A game with loose files in `data` is not asked about `tables.vpp` and the level files.
- OpenGL without a picture format ended without a word, without a context or without multitexture it called functions that are not there (Inferred). Now a window says so and what helps.
- Vulkan asked for and not there: the game went on with OpenGL and said so in the log only. Now also in a window, at each start until the renderer is changed.
- The text of the game's "critical error" window goes into summonerfix.log too.

## Evidence (2026-12-30, one computer: Windows 11, Intel Arc 140V, one screen)
- Exports: read back from the finished exe; the check fails on a copy without an export table, with another name, and with the export section moved into code.
- Base exe against this one: a walk with OpenGL (state, picture every 60 frames, OpenGL calls, renderer calls, files opened) and one with Vulkan (state, picture, renderer calls): 900 frames, all equal.
  Vulkan with the validation layer: 0 messages.
- `GraphicsCard`: the card by name without its (R) and (TM) is taken; "NVIDIA GeForce RTX 4070", which is not here, gives the line and Automatic. In the game's settings page: changed by mouse, saved, in the file.
- `-report` in a folder whose path holds the player's name: the name, `Users` and the computer's name are nowhere in the file, 8 lines of the log had the path. Values such as `Renderer=C:\Users\...` are not printed.
- `-speedtest`: 40 to 45 seconds with both renderers. All other files of the folder (settings, summoner.cfg, saves, the log) had the same MD5 before and after, in every run, also the failed ones.
- Faults made on purpose: the OpenGL child frozen (ended after 45 s, the report says so), the Vulkan child ended with a crash's code (said so), Vulkan without a driver (`VK_DRIVER_FILES` to nowhere), the parent killed
  (the child ended by itself; its log and settings copy stay until the next test), a write-protected report file.
- Files: each `.vpp` missing in turn with the old exe; with the new one tables.vpp missing, all missing, one missing and one cut (Yes starts, No does not).
- OpenGL messages: `SetPixelFormat` and `wglCreateContext` made to fail with a debugger; the window comes and the game ends.

The speed numbers here are not a comparison of the renderers: other programs used the computer at the same time (OpenGL gave 136, 145 and 190 frames a second in three runs, Vulkan 163 and 144).

## Not checked
- A computer with two graphics cards: neither the exports nor the choice between two real cards. The choice is unit tested with made-up lists.
- NVIDIA and AMD drivers; Windows 10; a driver without Vulkan 1.3; a driver without multitexture (that message was read, not seen).
- The speed test in borderless full screen: the test folder plays in a window. More than one screen.
- Whether Windows holds back a window's frame rate under Vulkan: Unknown.
