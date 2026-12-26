---
title: Home
layout: home
nav_order: 1
---

# Summoner Reverse

Reverse-engineering notes for **Summoner** (Volition / THQ, 2000), PC version 1.40,
produced with [REA](https://github.com/morluto/rea) and Ghidra 12.1.4.

## Start here

- [Reproduce and play](quickstart.md) - what to supply, and the commands from a fresh clone to each result: the
  byte-match check, the 32-bit builds, the 64-bit player build, the tests, each with what you should see.
- [Current state](status.md) - every build and part in one table: what passes, what is open.
- [The Rust port](future/rust-port.md) - the 64-bit game rewritten in Rust, round by round (2026-12-12 to 2026-12-24); [the plan](future/rust-full-port.md).
- For AI agents: [`AGENTS.md`](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/AGENTS.md) at the
  repository root, the same facts in a compact form with the commands, invariants and pitfalls.
- [Tooling setup](setup.md) - the analysis environment (REA, Ghidra, x64dbg), needed only to repeat the reverse
  engineering.
- [Sum.exe overview](sum-exe/index.md) - identity, layout and imports of the game executable.
- [Main loop and frame timer](sum-exe/main-loop.md) - how the game advances time each frame.
- [Timing bugs](sum-exe/timing-bugs.md) - the ">4 GHz" bug and the cutscene uptime bug.
- [Bugs in the original game](sum-exe/game-bugs.md) - 364 defects found in the code *(357 until 2026-12-25, 360 until 2026-12-26)*, and which ones SummonerFix fixes.
- [Bug fix priorities](sum-exe/bug-priorities.md) - the unfixed bugs ranked by gameplay impact and how easily we can reproduce them.
- [Tentacle Beast grab and throw](future/tentacle-grab.md) - the grab the developers switched off, how it was made to work, and how it plays in the experimental build (seen in game 2026-10-25).
- [Timeslip's patch](patches/timeslip.md) - what the community patch actually changes.
- [SummonerFix](summonerfix/index.md) - our replacement patch: runs the game on Windows 11 via OpenGL.
- [Decompilation plan](decomp-plan.md) - the symbol file, the C++ rewrite in `src/decomp`, and the byte matching: Sum.exe was built with Visual C++ 6.0 SP5 (build 8966), and 5,618 of 5,926 compiled functions match byte for byte, calls and data references included. The whole decompiled source also runs inside the game as a hybrid (5,922 functions in a DLL that replaces the originals); save comparisons and checks against the original on live calls found five decompilation errors byte matching could not see, and a read-through of the functions no test had run, followed by in-game checks, found eight more ([review](hybrid-review.md)). It also links into a standalone executable, in which a new game reaches Masad and plays; comparing its data with the original's found three more errors, and a play-test through the start of Act 1 one more. *(These counts come from different checks, each counted on its own page; how
far they overlap was not recounted on 2026-12-21, **Unknown**. The review page's own count is in its summary.)*
- [Matching devices](matching-devices.md) - the ways of writing C++ that make VC6 reproduce Sum.exe's bytes, gathered from every byte-match round with their decisions, including the name hash that orders unoptimised locals.
- [Fixed and experimental builds](builds.md) - the plan (built since 2026-10-21) for a bug-fixed build of the decompiled game and an experimental one with new features.
- [Fixed build changes](fixed-build.md) - every change the fixed build makes, with its bug number.
- [Bug fixes in the 64-bit game](rust-game-fixes.md) - what the Rust game fixes, in a player's words: always on, no switches.
- [Mods](mods.md) - using and making mods for the 64-bit game (since 2026-12-26).
- [Experimental build](experimental-build.md) - new features in the source (controller, autosave, frame-rate cap, the Tentacle Beast grab, upscaled interface and fonts), each off by default, plus every SummonerFix feature of the original game (widescreen interface, any resolution, game options).
- [Texture upscaling](future/texture-upscale.md) - a loose-file pack of AI-upscaled textures, VBM animations and fonts made from your own install, how the game finds them, the checks, and the version for the original game.
- [Modern C++ port](future/modern-port.md) - how far the decompiled source is from modern C++ (257 of 259 units parse with clang), and the ladder from a clang build to 64-bit and an idiomatic rewrite; the first two rungs (the clang build, warning-clean) are done, and the third (64-bit) plays the same game as the original within float rounding; built from the experimental configuration it is the player build, which needs no SummonerFix.
- [Save editor](save-editor.md) - `SummonerSaveEditor.exe`, a window that edits a copy of a save.
- [Roadmap](roadmap.md) - done and planned work: key bindings, the speed control and widescreen (in SummonerFix), the decompilation, and the future projects.
- [Address map](reference/address-map.md) - every address and label used in these notes.
- [Documentation standard](contributing.md) - how new findings are written up.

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
