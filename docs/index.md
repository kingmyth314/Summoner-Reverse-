---
title: Home
layout: home
nav_order: 1
---

# Summoner Reverse

**Summoner** is a role-playing game by Volition and THQ from 2000. This project makes the PC version run well on a modern computer: it has rebuilt the game's
program as a new 64-bit one, and it documents how the original (version 1.40) works. You play your own copy: same story, same levels, and the saves of the original load.

## For players

- **What the 64-bit game offers** *(2026-12-30)*: the right speed, any screen size, wide screens; [71 bugs of the original fixed](rust-game-fixes.md); all settings inside the game (`F10`); sharper surfaces, larger
  interface and text, and with Vulkan real shadows, smooth light, soft shading and a glow around fire and magic; a photo mode, health bars, names on the map and conversations to read again, [if you turn them on](rust-game-fixes.md#new-in-round-22-switches-comfort-and-picture); three quicksaves in turn, autosave if you want it, item comparison, a key that shows loot; battles against an army of the computer;
  [mods](mods.md), a [save editor](save-editor.md#in-the-64-bit-game) and the original's [script editor](sum-exe/script-editor.md#in-the-64-bit-game). Whatever changes the look or the play is a setting, and the original way stays a choice.
- **What you need:** your own copy of Summoner for PC, still sold in digital stores (no game files are given out here), and 64-bit Windows 11. Windows 10 should work but was not tested.
- **How to get it:** there is **no finished download yet**. You build one file, `Summoner-x64.exe`, with free tools and one command, and copy it into the game's folder: [Reproduce and play, step 3](quickstart.md#step-3-build-and-install-the-64-bit-game-rust).
  Then, if you like: [Moving it to another computer](quickstart.md#moving-it-to-another-computer).
- **What it does not do:** no network multiplayer; its controller support was never tried with a real controller.
- **If you prefer the original program:** [SummonerFix](summonerfix/index.md) is a patch that makes the original `Sum.exe` run well on Windows 10 and 11. It has to be built, too.

## The project

- [Current state](status.md): every build and part in one table, what passes and what is open, and what is next.
- [Roadmap](roadmap.md): the rounds to come, and the older plans with their results.
- [Reproduce and play](quickstart.md): what to supply, and the commands from a fresh clone to each result, with what you should see.
- [The Rust port](future/rust-port.md): the log of the 64-bit game, round by round, since 2026-12-12.
- [Decompilation plan](decomp-plan.md): the whole game rewritten in C++, and how 5,618 of 5,926 compiled functions came to match the original byte for byte. Beside it: [matching devices](matching-devices.md), and the
  [review](hybrid-review.md) that found the errors byte matching could not see.
- [Modern C++ port](future/modern-port.md): the same source as a 32-bit and 64-bit clang build, which the Rust game was made from.
- [Fixed and experimental builds](builds.md): the C++ builds with bug fixes and new features ([what is fixed](fixed-build.md), [what is new](experimental-build.md)).
- [Projects](future/index.md): texture upscaling, the Vulkan renderer, the Tentacle Beast's grab, and more.
- For AI agents: [`AGENTS.md`](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/AGENTS.md) at the repository root, the same facts in a compact form.

## How the original game works

- [Sum.exe overview](sum-exe/index.md): the game's program, with a page for each of its systems.
- [Bugs in the original game](sum-exe/game-bugs.md): 364 defects found in the code (2026-12-26), and [which matter most](sum-exe/bug-priorities.md).
- [Main loop](sum-exe/main-loop.md) and [timing bugs](sum-exe/timing-bugs.md): why the original runs at the wrong speed on a modern PC.
- [Timeslip's patch](patches/timeslip.md): what the older community patch changes.
- [Address map](reference/address-map.md), [Analysis tools](tools.md), [Tooling setup](setup.md) (REA and Ghidra 12.2, x64dbg), [Documentation standard](contributing.md).

*(2026-12-30: this page was reordered to begin with the player. The counts of decompilation errors that stood here are on the [Decompilation plan](decomp-plan.md) and the [review](hybrid-review.md).)*

## Key findings

| Finding | Status |
|---|---|
| The game uses a variable timestep with a 120 FPS cap (`Sleep`) and a 0.25 s clamp | Observed |
| The frame clock is QueryPerformanceCounter-based and truncates the frequency to 32 bits | Observed |
| Timeslip's ">4 GHz" fix halves the QPC frequency until it fits in 32 bits | Observed in the patch DLL |
| Timeslip's speed keys scale a virtual QPC clock (50-200 %) | Observed in the patch DLL |
| Cutscenes skip after ~24.9 days of Windows uptime | Reproduced (simulated uptime) and fixed 2026-10-14 |
| Timeslip's patch also removes the CD check (not in its readme) | Observed in the patch DLL |
| The repository's `Sum.exe` already has a separate no-CD edit in the file (`cd_find_drive`, `cd_set_root`) | Observed 2026-10-15 |
| Sum.exe reads its own video settings from `Software\Volition\Summoner`; the launcher isn't required | Observed |
| With no settings the game defaults to the Glide renderer, which needs a 3dfx `glide2x.dll` | Observed |
| Sum.exe contains a complete OpenGL renderer that its settings code never selects | Observed |
| With SummonerFix, the OpenGL renderer reaches the main menu on Windows 11 (windowed) | Observed 2026-10-12 |
| Start New Game crashes when no audio device is present (`snd_init` leaves sound half-enabled) | Observed and fixed 2026-10-14 |
| The retail game still contains Volition's level script editor, gated by `game_flags` bit `0x80` | Observed and tested 2026-10-14 |
| World map encounters: one 50% roll every 10 s while moving | Observed |

## Evidence levels

Every claim in these notes is tagged as one of:

- **Observed** - read directly from decompiled code, assembly or bytes.
- **Inferred** - a conclusion drawn from observed code but not confirmed by running the game.
- **Unknown** - open question.

Function names such as `FrameTimer` are our labels; the shipped binary has no symbols.
Ghidra's default name (for example `FUN_00501510`) is always given alongside.
