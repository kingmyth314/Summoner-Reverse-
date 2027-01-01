---
title: Current state
nav_order: 1.6
---

# Current state (2026-12-31)

What exists, what passes and what is open, one row per part. **Observed** unless marked. The pages linked hold the evidence and the history;
how to reproduce each line: [Reproduce and play](quickstart.md).

*(Rewritten 2026-12-30 from the page of 2026-12-21; the rows of the C++ builds, SummonerFix and the test saves are as of 2026-11-10 unless they give another date.)*

## In short

- **The game to play is `Summoner-x64.exe`**, all in Rust since 2026-12-24. It plays the recorded scenarios as the C++ reference does, and saves go both ways between it and the original.
- **Since then** (rounds 17 to 23, 2026-12-25 to 2026-12-31): settings inside the game, the script editor for players, more bug fixes, battles against the computer, three quicksaves in turn, item comparison, mods,
  a save editor in the game, sharper surfaces, larger interface and text, light and shadows; health bars, notes on the map, a photo mode, a conversation history, a glow,
  and picture settings that act at once ([round 22](rust-game-fixes.md#new-in-round-22-switches-comfort-and-picture)); and an encyclopedia that fills itself with what the party hears and does, with hints for quests ([round 23](rust-game-fixes.md#new-in-round-23-the-encyclopedia)).
- **There is no release:** whoever wants to play builds it ([step 3](quickstart.md#step-3-build-and-install-the-64-bit-game-rust)).
- **Not tested:** a real controller, Windows 10, other graphics chips than the test computer's Intel Arc, a person playing the story from start to end in this version.

## Builds

| Build | Command | Output | Passes | Open |
|---|---|---|---|---|
| **The 64-bit game (Rust)**, the player build | `node tools/rust-game.mjs` | `Summoner-x64.exe` | no C++, no extra DLLs, no SummonerFix; OpenGL and Vulkan; 71 bugs of the original always fixed, and the script editor's 17 ([list](rust-game-fixes.md)); 421 recorded scenarios on OpenGL and 30 on Vulkan against the C++ reference, the differences explained ([round 21](future/rust-port.md#round-21-graphics-and-text-2026-12-29)), and since round 22 against the exe of round 21 ([round 22](future/rust-port.md#round-22-switches-comfort-and-picture-2026-12-30)); 570 unit tests (2026-12-30) | the list "Not tested" above; network multiplayer is not part of it |
| Byte-match reference | `node tools/vc6-sweep.mjs --check src/decomp/vc6-matches.txt` (VC6 SP5) | a report | 5,618 of 5,926 compiled functions give Sum.exe's bytes; 7,725 functions decompiled in all | the 305 that differ are listed per unit in the sweep's report ([plan](decomp-plan.md)) |
| Shipped (VC6) | `link-build --config shipped` | `Sum-rebuilt.exe` | plays the game; save and memory comparison over 28 levels | none known |
| Fixed (VC6) | `link-build --config fixed` | `Sum-fixed.exe` | 61 bugs fixed in the source, each with its `[Fixes]` key, and 9 feature keys (2026-12-21, `Sum-fixed.fixes`) | separate runs with and without most fixes; a real controller ([fixed build](fixed-build.md)) |
| Experimental (VC6) | `link-build --config experimental` | `Sum-exp.exe` | the fixed build plus autosave and the Tentacle Beast's grab; vsync and the autosave rules checked 2026-11-03 ([fixed build](fixed-build.md#checked-2026-11-03)) | a real controller |
| 32-bit clang | `--compiler clang` | `*-clang.exe` | plays; warning-clean except 6 known | test timing only ([modern port](future/modern-port.md)) |
| 64-bit C++ (the player build until 2026-12-24) | `--config experimental --compiler clang --arch x64` | `Sum-exp-clang-x64.exe` | the reference of the Rust game; runs without SummonerFix; movies through FFmpeg; 45 of 48 levels as the original (the same 3 fail there); saves match within float rounding | a real controller |

**The Vulkan renderer** (`[Display] Renderer=Vulkan`) is in both 64-bit builds; in the C++ one it needs `VULKAN_SDK` at build time. In the C++ build all 48 levels of the long test run as under OpenGL, with 0 validation errors (2026-10-27); the Rust game plays 30 recorded scenarios under it (2026-12-30).
Open: variable refresh did not engage over HDMI on the test computer and is untested over DisplayPort ([Vulkan renderer](future/vulkan-renderer.md)).

## Other parts

| Part | State | Page |
|---|---|---|
| SummonerFix (`dinput.dll` for the original game) | Windows 10 and 11, OpenGL, widescreen, key rebinding, controller, 40+ bug fixes with switches; kept as the patch for the original `Sum.exe` | [SummonerFix](summonerfix/index.md) |
| Game documentation | 36 topic pages on Sum.exe; 364 bugs checked in the code (counted 2026-12-30; the last four were added 2026-12-26) | [Sum.exe](sum-exe/index.md), [bugs](sum-exe/game-bugs.md) |
| Script editor | a setting in every version since 2026-12-25; the Rust game fixes the faults of its Save and adds undo, a list of levels and saving into a mod | [Script editor](sum-exe/script-editor.md#in-the-64-bit-game) |
| Mods | the Rust game only, off until turned on (2026-12-26); a mod never changes a file of the game | [Mods](mods.md) |
| Save editor | `SummonerSaveEditor.exe`, and since 2026-12-26 the same in the Rust game's Load screen; both write new saves only | [Save editor](save-editor.md) |
| Battles | the Rust game only, in the place of Multiplayer (2026-12-25) | [Round 19](future/rust-port.md#round-19-settings-in-the-game-and-battles-2026-12-25) |
| Cheats | `[Cheats]`, off by default, in SummonerFix and every rebuilt exe (2026-11-03): an experience multiplier, a gold key, a skill-point key | [SummonerFix](summonerfix/index.md#cheats-cheats-2026-11-03) |
| Side quests | all 56 looked at, every one with dialogue played in the original exe (2026-11-09): 51 close with their reward, 2 never close, 3 cannot appear | [Side quests](sum-exe/side-quests.md) |
| Test saves | 67 in `testsaves/`: 22 before fights, 44 along the main story, 1 for a special spot; all made in agent mode from a new game | [`testsaves/README.md`](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/testsaves/README.md), [Tools](tools.md#toolstestsavestestsavesmjs-the-test-saves) |
| Texture pack | made from your own install with Real-ESRGAN, never distributed | [Texture upscaling](future/texture-upscale.md) |
| Multiplayer | documented (66 packet types); not in any 64-bit build (owner, 2026-12-24) | [Multiplayer](sum-exe/multiplayer.md) |

## Next

1. **Round 24, planned:** how the game plays: smarter fighters, the multiplayer levels offline, a difficulty setting, queued orders.
2. **After it:** sound (25), Linux and Steam Deck (26); last, all controller work, signing and the first release. The table: [Roadmap](roadmap.md#what-comes-next-2026-12-30).

Done from the older lists: SummonerFix's fixes and settings are part of the 64-bit game, and the script editor is a setting (both 2026-12-25); the settings are pages in the game (2026-12-25).
The older list itself, the review of 2026-11-10: [Roadmap](roadmap.md#what-is-left-review-of-2026-11-10).
