# Summoner Reverse

**Summoner** is a role-playing game by Volition and THQ from 2000. This project makes the PC version run well on a modern computer: it has rebuilt the
game's program as a new 64-bit one, and it documents how the original works. You play your own copy: same story, same levels, and the saves of the original load.

## Play it

`Summoner-x64.exe` is one file that goes into your Summoner folder. It needs no launcher, no patch and no extra DLLs. What it offers *(2026-12-30)*:

- **It runs as it should:** right speed, any screen size, wide screens, full screen or window. 71 bugs of the original are fixed, crashes among them ([list](docs/rust-game-fixes.md)).
- **All settings inside the game** (`F10`): display, sound, keys and mouse buttons, extras. A display change you do not confirm goes back by itself.
- **A better picture, if you want it:** sharper floors and walls, anti-aliasing, a larger interface and larger text. With the Vulkan renderer also real character shadows, smooth light, soft shading and a glow
  around fire and magic. Each is a setting that acts at once, one row sets them all, and a key shows the original look while you hold it.
- **Comfort:** three quicksaves in turn, autosave if you want it, item comparison, a key that shows loot nearby, a fast mode for long walks. If you turn them on: "Continue" in the main menu, health bars over everyone, names on the map, conversations to read again, and a photo mode.
- **An encyclopedia** *(2026-12-31)*: quests, people, places and lore, filled with what your party has heard and done, with hints that stay hidden until you ask ([how it works](docs/rust-game-fixes.md#new-in-round-23-the-encyclopedia)).
- **Battles:** your heroes against an army of the computer, outside the story. Six are ready made, or you put your own together.
- **For tinkerers:** [mods](docs/mods.md) that never change a game file, a [save editor](docs/save-editor.md) in the Load screen, and Volition's own [script editor](docs/sum-exe/script-editor.md#in-the-64-bit-game). All three are off until you turn them on.

**What you need:** your own copy of Summoner for PC (it is still sold in digital stores; this repository contains no game files) and 64-bit Windows 11. Windows 10 should work but was not tested.
The real shadows and the other Vulkan extras need a graphics driver with Vulkan 1.3; everything else also runs with OpenGL, which is the default.

**How to get it:** there is **no finished download yet**. For now you build it yourself, with free tools and one command: [Reproduce and play, step 3](docs/quickstart.md#step-3-build-and-install-the-64-bit-game-rust).
Then copy the exe into the game's folder and start it. To take a finished setup to a second computer: [Moving it to another computer](docs/quickstart.md#moving-it-to-another-computer).

**What it does not do:** network multiplayer is not in it. Controller support is there, but in this version it was never tried with a real controller. It was tested mostly on one computer.

**If you prefer the original program:** [SummonerFix](docs/summonerfix/index.md) is a small patch (`dinput.dll`) that makes the original `Sum.exe` run well on Windows 10 and 11. It has to be built, too.

## What is in this repository

| Part | What it is | Read more |
|---|---|---|
| The 64-bit game (`src/rust`) | the whole game in Rust, with no C++ in it; written from the C++ below in rounds 1 to 16 (2026-12-12 to 2026-12-24), new features since | [Current state](docs/status.md), [the log of the rounds](docs/future/rust-port.md) |
| The matching decompilation (`src/decomp`) | the whole game rewritten in C++: 5,618 of its 5,926 compiled functions give the original machine code byte for byte. It also builds 32-bit and 64-bit exes, which stay as the reference | [Decompilation plan](docs/decomp-plan.md), [Modern C++ port](docs/future/modern-port.md) |
| SummonerFix (`src/summonerfix`) | the patch for the original `Sum.exe`, with over 40 bug fixes, each with its own switch | [SummonerFix](docs/summonerfix/index.md) |
| Save editor (`src/saveeditor`) | a window that changes a save's gold, party, inventory and story flags, and always writes a new save | [Save editor](docs/save-editor.md) |
| Documentation (`docs/`) | how the game works, its file formats, and 364 bugs found in it (count of 2026-12-26). Also [a website](https://kingmyth314.github.io/Summoner-Reverse-/) | [Start page](docs/index.md) |

**To build or test:** [Reproduce and play](docs/quickstart.md) has the commands from a fresh clone to every result, with what you should see. For AI agents,
[`AGENTS.md`](AGENTS.md) gives the facts in a compact form, with the invariants and pitfalls.

The analysis used [Ghidra](https://github.com/NationalSecurityAgency/ghidra) through
[REA](https://github.com/morluto/rea), LLVM's `llvm-objdump`, and the game's own compiler for byte matching. The
documentation and the notes are also a working log, so they mention work rounds, numbered decisions
(`src/decomp/include/DECISIONS.md`) and "the user" or "the owner" (the project's owner, who played the tests).

*(2026-12-30: this page was rewritten for players. It described the Rust game as of 2026-12-24 and gave two different bug counts, 360 and 364; 364 is right.)*

## Building

The full steps are in [Reproduce and play](docs/quickstart.md); what each part needs:

- **The 64-bit game (Rust), the one to play:** `node tools/rust-game.mjs` builds `build/rust/Summoner-x64.exe`. It needs Node.js, Rust (rustup, stable, target
  `x86_64-pc-windows-gnullvm`) and llvm-mingw for the linker (`CLANG_DIR`).
- **SummonerFix:** LLVM-MinGW (`i686-w64-mingw32-gcc`), `tools/build-summonerfix.ps1`. Put the resulting
  `dinput.dll` next to `Sum.exe`. See [Setup](docs/setup.md). With Windows 11's **Smart App Control** on, Windows
  silently refuses to load the unsigned DLL and the game starts without it, and it may refuse to start freshly
  built or downloaded programs such as the save editor ([SummonerFix](docs/summonerfix/index.md)).
- **The save editor:** `tools/build-saveeditor.ps1` builds `SummonerSaveEditor.exe`, a window that changes a save's
  gold, party, inventory and story flags and always writes a new save ([Save editor](docs/save-editor.md)).
- **The fixed build:** `node tools/link-build.mjs --config fixed` builds `Sum-fixed.exe`, the decompiled game with
  61 bugs fixed in the source (2026-12-21, `Sum-fixed.fixes`; *was 53 fixes, 46 of them game bugs*), among them the 4 timing and start-up bugs a modern PC hits (correct speed, the >4 GHz
  timer, the cutscene timer, no crash without an audio device), plus feature keys: any resolution, movies under OpenGL and the experimental features that do not change how the game plays. See
  [Fixed build changes](docs/fixed-build.md). Its checks against the original
  pass; six of the fixes were also run one by one, with and without the fix (2026-11-10).
- **The experimental build:** `node tools/link-build.mjs --config experimental` builds `Sum-exp.exe`, the fixed build
  plus autosave and the Tentacle Beast's grab, each off by default
  ([Experimental build](docs/experimental-build.md)).
- **Test saves:** `testsaves/` holds saves made for testing from a new game in agent mode: 22 placed just before
  the boss fights, with gear and levels for each, 44 that follow the main story in order, from Masad to the last fight, and one for a special spot (`spots/`). They load in the original exe and the rebuilt ones ([testsaves/README.md](testsaves/README.md)).
- **Higher-resolution textures:** `tools/texture-upscale.mjs` makes a loose-file texture pack from your own install with
  Real-ESRGAN: 5,261 textures, the 100 animated VBMs and the 7 fonts, at 2x or 4x, each checked against its original.
  `tools/texture-pack-original.mjs` makes the version the original `Sum.exe` can use (no interface art). The pack is
  derived from the game's art, so it is never part of this repository ([Texture upscaling](docs/future/texture-upscale.md)).
- **The decompilation:** Microsoft Visual C++ 6.0 with Service Pack 5 (compiler build 8966, the one Sum.exe was built
  with), which you have to supply yourself; set `VC6_DIR` to its `VC98` folder. `tools/vc6-sweep.mjs` compares every
  function with your `Sum.exe`; `tools/link-build.mjs` links the standalone executable (it also needs libjpeg 6b
  from the IJG source in `third_party/`). See [Setup](docs/setup.md) and [Tools](docs/tools.md).
- **The clang and 64-bit builds:** `--compiler clang` (llvm-mingw, `CLANG_DIR`) builds the same configurations with
  clang; `--arch x64` makes a 64-bit C++ exe; `--config experimental --compiler clang --arch x64` was the player build until the Rust game replaced it
  (FFmpeg's headers through `FFMPEG_DIR`, its DLLs beside the exe). See [Reproduce and play](docs/quickstart.md).
- The scripts in `tools/` run with Node.js 26 from the repository folder. Before a push, `node tools/docs-check.mjs`
  checks the documentation's links and front matter.

## Findings so far

| Topic | Summary | Page |
|---|---|---|
| SummonerFix | Our own `dinput.dll` patch: runs on Windows 11 without the launcher (hidden OpenGL renderer), fixes 2x game speed, the >4 GHz timer and the 24.9-day cutscene skip, black save thumbnails; widescreen, with the game resolution fitted to the screen (`GameWidth=Auto`) or picked in the config app; key and mouse rebinding with a config app; fast-mode key with an on-screen badge; console-command keys; optional zoom, interaction-range and intro-skip settings; fixes the crash on Start New Game without an audio device, the low textures on a fresh OpenGL install, the brightness slider under OpenGL and world sounds at the sfx volume squared; 42 more fixes for bugs in the original game (crashes, AI slips, UI errors), almost all reproduced before they were fixed (in game, by a direct function call or with a faked failure), each with its own switch in the config app; a key for the hidden script editor | [SummonerFix](docs/summonerfix/index.md) |
| Main loop | Variable timestep, capped at 120 FPS, clamped at 0.25 s per frame, driven by a 15-entry game-state table | [Main loop and frame timer](docs/sum-exe/main-loop.md) |
| Game bugs | 364 defects in v1.40 checked in the code (count of 2026-12-26): crashes and hangs (most latent), gameplay slips such as a save overwrite without a prompt, cosmetic UI errors; which ones SummonerFix fixes | [Bugs in the original game](docs/sum-exe/game-bugs.md) |
| Timing bugs | QPC frequency truncated to 32 bits (>4 GHz); frame limiter double-counts its sleep (2x speed); cutscene timer breaks after ~24.9 days of uptime (reproduced and fixed) | [Timing bugs](docs/sum-exe/timing-bugs.md) |
| Characters | Character object, player record, 84 skills, status effects, experience table, resistances | [Characters](docs/sum-exe/characters.md) |
| AI | 13 AI states, goals, attacker slots, paths | [AI](docs/sum-exe/ai.md) |
| Bosses | 14 boss AIs: HP-based stages, dispatchers, mechanics, the cutscenes that gate them, console stage commands | [Bosses](docs/sum-exe/bosses.md) |
| World map | Exits per game stage; a 50% encounter roll every 10 s while moving; the full encounter table | [World map and encounters](docs/sum-exe/worldmap.md) |
| Script editor | Volition's level script editor is still in the retail game; it opens when one debug flag bit is set (tested) | [Script editor](docs/sum-exe/script-editor.md) |
| Sound | DirectSound/EAX layers, channels and streams, music selection; why a missing audio device crashes a new game | [Sound and music](docs/sum-exe/sound.md) |
| Cutscenes | All story scenes run in the engine (Bink only plays the logos and credits): `cutscene.tbl`, `.csc` camera shots, what is saved and restored, Esc skip and `+NoAbort` | [Cutscenes](docs/sum-exe/cutscenes.md) |
| Effects and lights | Effect objects, `.vfx` files and key tracks, vif particles, decals, lamp glows, the 400-entry light table | [Effects and lights](docs/sum-exe/effects.md) |
| Summons | Rings unlock the summons and gain power from experience; the creature's level comes from ring power; one summon at a time, max HP lent; dragons cost HP | [Summons](docs/sum-exe/summons.md) |
| Shops and loot | Fixed prices (sell 70%, 10% in multiplayer), free identification, gold and item drop rolls, boss key items | [Shops, loot and money](docs/sum-exe/shops-loot.md) |
| Party | Five Player records, leader and selection, solo mode is a hold order, formation and follow rules, XP split between members within 20 units | [Party](docs/sum-exe/party.md) |
| Camera | Orbit camera with low, high and automatic presets; arrows and wheel zoom (no tilt, tested); occluders fade instead of collision | [Camera](docs/sum-exe/camera.md) |
| Savegame | File format, read-only inspector and an editor that writes new files | [Savegame format](docs/sum-exe/savegame.md) |
| Multiplayer | All 66 packet types and their handlers | [Multiplayer packets](docs/sum-exe/multiplayer.md) |
| Combat | Melee and spell damage formulas | [Combat](docs/sum-exe/combat.md) |
| Game data | items, materials, spells (all 108), character info tables in memory | [Game data tables](docs/sum-exe/game-tables.md) |
| Level scripts | Per-level story logic through a 51-entry handler table | [Level scripts](docs/sum-exe/level-scripts.md) |
| Interface | All 23 interface screens and their functions; UI widget classes | [Interface](docs/sum-exe/interface.md), [UI](docs/sum-exe/vsdk-ui.md) |
| Decompilation | About 11,500 symbols in `symbols/sum.symbols`: every function (8,642, including about 2,300 that Ghidra misses and the whole C runtime) and 2,840 data globals; under 2% are still marked inferred | [Decompilation plan](docs/decomp-plan.md) |
| Matching decompilation | `src/decomp`: 7,725 functions rewritten in C++ (all game and engine code); Sum.exe was built with Visual C++ 6.0 Service Pack 5 (`c2.dll` build 8966, identified 2026-10-16), and with that compiler 5,618 of the 5,926 compiled functions give the original bytes exactly, with every checkable call and data reference pointing at the same place | [Decompilation plan](docs/decomp-plan.md) |
| Hybrid game | The whole decompiled source (5,922 functions) compiled with VC6 into a DLL that SummonerFix loads in place of the original functions: the game starts, loads a save and plays the same, so each decompiled function can be tested in the real game on its own. Comparing quicksaves with the original (18 levels, inventory, a trader) and running decompiled functions against the original on the game's own calls in the boss fights found five decompilation errors that byte matching could not see; reading the functions no test had run and then running them in the game found eight more (thirteen in all, all fixed; 628 of the 890 functions that do not match byte for byte have now run in a checked scenario) | [Decompilation plan](docs/decomp-plan.md) |
| Standalone rebuild | The decompiled source links into its own executable with Visual C++ 6.0 SP5 and its libraries, nothing from the original Sum.exe (`tools/link-build.mjs`); with libjpeg 6b built from the IJG source, a new game reaches Masad and plays; comparing its data with the original's found three more errors (D9811, D9813, D9814), and a play-test through the start of Act 1 one more (D9815, the prologue cinematic), and a review of the functions it first ran three more (D9816, D9817); later play-tests and a save and memory comparison over 28 levels found no further difference (2026-10-19) | [Decompilation plan](docs/decomp-plan.md) |
| The 64-bit game in Rust | The whole game, its engine and the layer around Windows rewritten in Rust in 16 rounds (2026-12-12 to 2026-12-24), each part compared with the C++ in recorded, repeatable runs; its own Bink movie decoder; since then settings in the game, battles, mods, a save editor and graphics | [Rust port](docs/future/rust-port.md) |
| Modern port | The fixed and experimental builds also build with clang (warning-clean) and as a 64-bit exe that runs without SummonerFix: pointer fields of the relocated file formats kept 4 bytes (`PTR32`, linked below 2 GB), float expressions evaluated in double as on the x87, Bink movies through FFmpeg, SummonerFix's layers in an in-source host. 45 of 48 levels play as in the original (the same 3 fail in both); saves match within float rounding | [Modern C++ port](docs/future/modern-port.md) |
| Timeslip's patch (v3) | Hooks QPC/QPF through the import table, adds a virtual-clock speed control and removes the CD check | [Timeslip's patch](docs/patches/timeslip.md) |

## Repository layout

```
docs/            GitHub Pages site (Markdown, Jekyll "Just the Docs" theme)
AGENTS.md        The repository in brief for AI agents: commands, invariants, pitfalls
src/decomp/      The C++ decompilation of Sum.exe (game/, vsdk/, include/; see its NOTICE.md); experimental/ holds
                 the experimental build's features, modern/ the clang builds' in-source host
src/rust/        The 64-bit game in Rust: the crate with every module (pathfinding/), the exe (game/), notes/
src/link/        Import stubs and small C files the standalone link needs (no original code)
src/saveeditor/  SummonerSaveEditor.exe and the saveedit command-line tool (C)
src/summonerfix/ SummonerFix source (C, built with LLVM-MinGW)
src/summonerfix-config/ SummonerFixConfig.exe (key bindings and options)
symbols/         Symbol file and structure layouts for Sum.exe
testsaves/       Purpose-made test saves: before each boss fight, and the main story in order (playthrough/)
tools/           Build, test and analysis helper scripts
Summoner/        Local game install - NOT committed (see .gitignore)
```

## Credits

- [Summoner 2 decompilation](https://github.com/mikegoforth/summoner-2-decomp) (PlayStation 2): a source of names
  for the engine Summoner shares with its sequel. Names only; no code was taken.
- [Dash Faction](https://github.com/rafalh/dash-faction) (Red Faction, the same engine family): a source of names
  for engine structures. Names only; no code was taken.
- The Independent JPEG Group's libjpeg 6b, which the C++ executables link and the Rust game has in part as a port (this software is based in part
  on the work of the Independent JPEG Group).
- AMD's FidelityFX Super Resolution 1 (MIT), in the Vulkan renderer. All notices: [Credits](docs/credits.md).

## Legal

This repository contains documentation, our own helper scripts, the SummonerFix source, a C++
reconstruction of `Sum.exe` (`src/decomp`, written from the disassembly of a retail copy) and the game in Rust that was written from it (`src/rust`). It does not contain
game files, game executables, extracted game data, compilers or third-party patch binaries.

- The MIT licence in [`LICENSE`](LICENSE) covers our own work: the tools, SummonerFix, the documentation and the
  symbol files. It does **not** cover `src/decomp`; see [`src/decomp/NOTICE.md`](src/decomp/NOTICE.md).
- This project is not affiliated with, endorsed by or connected to THQ Nordic, Volition or any other rights holder.
  "Summoner" is a trademark of its owner. If you hold rights in Summoner and want something changed or removed,
  please open an issue.
