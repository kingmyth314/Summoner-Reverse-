---
title: Current state
nav_order: 1.6
---

# Current state (2026-12-21)

*Updated 2026-12-21:* a row for the Rust port, the fix count and "Next". The other rows are as of 2026-11-10 *(the page was dated
2026-11-10 until then)*; Observed unless marked.

What exists, what passes and what is open, one row per part. The pages linked hold the evidence and the history;
how to reproduce each line: [Reproduce and play](quickstart.md).

## Builds

| Build | Command | Output | Passes | Open |
|---|---|---|---|---|
| Byte-match reference | `node tools/vc6-sweep.mjs --check src/decomp/vc6-matches.txt` (VC6 SP5) | a report | 5,618 of 5,926 compiled functions give Sum.exe's bytes; 7,725 functions decompiled in all | the 305 that differ are listed per unit in the sweep's report ([plan](decomp-plan.md)) |
| Shipped (VC6) | `link-build --config shipped` | `Sum-rebuilt.exe` | plays the game; save and memory comparison over 28 levels | none known |
| Fixed (VC6) | `link-build --config fixed` | `Sum-fixed.exe` *Updated 2026-12-21 (Observed, `Sum-fixed.fixes`):* 61 bugs fixed in the source (timing and start-up bugs included), each with its `[Fixes]` key, and 9 feature keys *(was: 53 fixes, 46 of them game bugs, 2026-10-26)*; since 2026-11-01 also the experimental features that do not change how the game plays (widescreen, game options, controller, frame cap, vsync, hi-res interface, level reverb, dgVoodoo) | per-fix reproductions; a real controller (the controller code is driven by agent mode's `pad` since 2026-11-03) ([fixed build](fixed-build.md)) |
| Experimental (VC6) | `link-build --config experimental` | `Sum-exp.exe` | the fixed build plus autosave and the Tentacle grab | vsync and the autosave rules checked 2026-11-03 ([fixed build](fixed-build.md#checked-2026-11-03)) |
| 32-bit clang (L1, L2) | `--compiler clang` | `*-clang.exe` | plays; warning-clean except 6 known; NPC goal parity fixed | test timing only ([modern port](future/modern-port.md)) |
| **64-bit player build** (L3) | `--config experimental --compiler clang --arch x64` | `Sum-exp-clang-x64.exe` | runs without SummonerFix; movies (FFmpeg); 45 of 48 levels as the original; saves match within float rounding and load across exes; the shop, a six-minute fight, conversations, world map | a real controller (slider, monitor ramp, mouse bindings and the controller code through `pad` checked 2026-11-03, [fixed build](fixed-build.md#checked-2026-11-03)) |
| Vulkan renderer (L4, in `main` since 2026-10-27) | the player build with `VULKAN_SDK` set; `[Display] Renderer=Vulkan` | the same exe | M0-M5: the game plays under Vulkan; menus and brightness identical to OpenGL in captures; levels within OpenGL's run-to-run noise; all 48 soak levels as under OpenGL, 0 validation errors; saves unaffected; minimise, focus, resize and movies checked | RenderScale (FSR 1 below 1, supersampling above; the 48-level soak at 0.75 and 1.5 as at 1, 2026-11-01), frame-pacing measurements, 24-bit movies (2026-11-01); variable refresh did not engage over the owner's HDMI connection (Intel GPUs use DisplayPort Adaptive-Sync or HDMI 2.1 VRR), untested over DisplayPort ([Vulkan renderer](future/vulkan-renderer.md)); the save thumbnail at game widths above 1024, wrong under both renderers, fixed in the widescreen code (on a side branch from 2026-10-27, in `main` since 2026-11-03: [experimental build](experimental-build.md#the-save-thumbnail-at-a-wide-game-width-fixed-2026-10-27)) |
| **Rust port** (since 2026-12-12) | the player build's command with `--rust` (also `--rust-check`, `--retire`) | `Sum-exp-clang-x64-rust.exe` | The Rust port: rounds 1 to 13 (2026-12-13 to 22) put 103 modules, the game's and the engine's data and the test harness in Rust, 4,899 functions by the rounds' own counts (their sum, not a new count). In round 13's batch the `--rust`, `--rust-check` and rehearsal (`--retire`, 68 modules) builds played all 416 non-editor scenarios as the C++ reference does, apart from known classes, and the 14 editor scenarios wrote byte-identical files (**Observed**). Round 14 (2026-12-22 to 23) put the host in Rust: sound, OpenGL, display and brightness, keys and the controller, the movies, the Vulkan renderer, the experimental features and the JPEG writer; in its batch the `--rust`, `--rust-check` and rehearsal (`--retire`, 80 modules) builds played all 421 scenarios as the C++ reference does in every repeatable trace, apart from known classes and two `--rust-check`-only differences (**Observed**). Every module's C++ stays as the reference until one final switch (owner, 2026-12-17). **Round 15 (2026-12-23 to 24)** made the first exe with none of the game's C++ in it; it played all 461 recorded scenarios with no fault found in it, at the C++ build's speed (**Observed**). Its last test, on the owner's desktop (screen modes, movies with sound), and then the switch remain. | not the player build yet: the switch comes after round 15's last test ([full port](future/rust-full-port.md), [per round](future/rust-port.md), [round 15](future/rust-port.md#parallel-round-15-2026-12-23-to-24)) |

## Other parts

| Part | State | Page |
|---|---|---|
| SummonerFix (`dinput.dll` for the original game) | Windows 10/11, OpenGL, widescreen, key rebinding, controller, 40+ bug fixes with switches; since 2026-11-01 the config app sets the 64-bit build's Vulkan, RenderScale and FSR keys and LevelReverb, and window sizes larger than the screen are shrunk to fit | [SummonerFix](summonerfix/index.md) |
| Game documentation | 35 topic pages on Sum.exe; 357 bugs checked in the code (2026-11-10: K311, movies in windowed Direct3D, found and fixed; 2026-11-09: G312, Torvel's double, withdrawn the day it was added, the game hides him and only the test command reached him; G313, the King of Talas does not appear in Saanavarh until the late act 4 visit, found when the test command stopped reaching hidden characters, fixed: `[Fixes] TriggeredShow`) | [Sum.exe](sum-exe/index.md), [bugs](sum-exe/game-bugs.md) |
| Save editor | `SummonerSaveEditor.exe`, writes new saves only | [Save editor](save-editor.md) |
| Cheats | `[Cheats]` (2026-11-03), off by default, in SummonerFix and every rebuilt exe: an experience multiplier, a gold key, a skill-point key; set in the config app | [SummonerFix](summonerfix/index.md#cheats-cheats-2026-11-03) |
| Side quests | all 56 of `events.tbl` looked at, every one with dialogue played in the original exe (2026-11-09): 51 close with their reward (the escort too, followed from behind; The King of Talas only at the late Saanavarh visit, bug G313, fixed by `[Fixes] TriggeredShow`; The Lord Chamberlain's Men through the lanterns on 2026-11-10), 2 never close, 3 cannot appear; findings: quest items must be identified, Torva's 125,000 gold; corrected the same evening: the test command had reached hidden characters (G312 withdrawn, six quests replayed) | [Side quests](sum-exe/side-quests.md); `tools/testsaves/sidequests.mjs` |
| Test saves | `testsaves/` in the repository: 19 saves before the boss-list fights (2026-11-03; 22 since 2026-11-08 with Korel, Zane and Azha, and 12 repaired: enemies beside the party, companions below their level; 15 and 18 moved on 2026-11-10 so that a short walk starts each fight, 15 at the riders' bridge, with `testsaves.mjs place`) and 43 saves of the main story in order, Masad to the last fight (2026-11-04; 44 with pt-42b, 2026-11-08, the one save that reaches both endings; the potions the tools added had 0 charges and could not be used until 2026-11-08), made in agent mode from a new game; every one loads in the original exe | `testsaves/README.md`; [Tools](tools.md#toolstestsavestestsavesmjs-the-test-saves) |
| Texture pack | made from your own install with Real-ESRGAN, never distributed | [Texture upscaling](future/texture-upscale.md) |
| Multiplayer | documented (66 packet types); not ported to 64-bit; in the Rust port left out or pushed to the end (owner, 2026-12-15) | [Multiplayer](sum-exe/multiplayer.md) |

## Next

*Updated 2026-12-24:* the Rust port is the work now ([full port](future/rust-full-port.md)). *(Round 13 and the REA upgrade to 7.2.0 were items 1 and 2 until 2026-12-22, round 14, the host, until 2026-12-23; all are done.)*
1. Round 15's block on the owner's desktop: screen modes, brightness, movies with sound (the Rust movie decoder's listening test included), a real controller. *(The rest of the round, the glue, the harness and the stubs, was merged and tested on 2026-12-24: [round 15](future/rust-port.md#parallel-round-15-2026-12-23-to-24).)*
2. *(Done 2026-12-23: `LICENSE` names `host_jpeg` as IJG-derived, item 2.)*
3. The switch: the C++ references leave the build after a full test, and the list "Before the switch" is worked off.
4. After the switch, SummonerFix is incorporated into the game's own code (owner, 2026-12-20).

The list below is the one of 2026-11-10.


The whole list of what is left, from the review of 2026-11-10: [Roadmap](roadmap.md#what-is-left-review-of-2026-11-10).

1. A player's test of the 64-bit build; before it, a run of every rebuilt exe against the test saves (load, play a
   short stretch, compare with the original).
2. L4, the idiomatic rewrite: the Vulkan renderer, M0-M5 done, merged into `main` on 2026-10-27; since then RenderScale with FSR 1 (soaked at 0.75 and 1.5), frame-pacing measurements and 24-bit movies; variable refresh waits for a DisplayPort connection ([Vulkan renderer](future/vulkan-renderer.md)). Sound stays on DirectSound (the owner's choice, 2026-11-01); the experimental build reads each level's reverb file (`LevelReverb`, heard only with EAX) ([modern port](future/modern-port.md)).
