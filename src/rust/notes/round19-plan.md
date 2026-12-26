# Round 19: the battle simulator, hero version (draft, 2026-12-25)

**The owner's decisions, 2026-12-25:** it is a hero version (the player fights in the battle, not a commander above it), and it is on the list for the next round. No network play. What the game has for it, and what is unknown: idea 13 in
`ideas-2026-12-25.md`. Starts after round 18 is merged and tested.

## Step 0, the trial (alone; its answers decide the rest)
Two teams (2 and 3, enemies by default) in one open level with the hero among them: 2 against 2, then 20, 50 and 100 fighters.
1. Do they fight each other, also with the hero far away?
2. Whom do they attack when the hero belongs to one side, and can the hero's side be made not to attack the hero?
3. Frame time at each size, on OpenGL and Vulkan; which limit comes first (characters, loaded kinds, paths, sounds, effects).
4. Does a `_m1` level load and play with no network game?
5. What happens to the hero on death, to experience, loot and story flags: a battle must never touch the player's story saves.

## Step 1, skirmish (if step 0 allows it)
- A menu entry in the place of Multiplayer: choose the hero, the level, each side's kinds, number and strength.
- The battle: the hero on one side with computer companions, the usual controls. An end (one side gone, or the hero dead) and a result screen.
- Setups stored in files of their own, apart from the savegames.

## Later rounds
The 28 multiplayer levels offline; smarter fighters (healers, archers, focus, retreat, formation; for the story game as a setting, off by default); waves; sharing setups.

## Beside it
The settings in the game (owner, 2026-12-25): `rounds-19-on.md`, round 19 A. The other ideas have rounds of their own there.

## After the trial (2026-12-25, `r19-battle.md`): step 1 is on
Battles work with the game's own AI; 84 characters in view cost 3 to 4 ms a frame. Lane **skirmish** builds the mode without its setup screen: start, sides, isolation, end, result, setups in files. The setup screen follows when the settings pages are merged, with their list, slider and tabs.
Lead's choices until the owner says otherwise: friends are not hurt by the hero's area spells, with a switch "friendly fire" in the setup; no experience and no loot in a battle.

## Step 1, second half: the setup screen (2026-12-25)
The core is merged (`r19-skirmish.md`). Lane **setup**: the menu entry "Battle" in the place of Multiplayer, the setup screen from the parts of the settings pages, the game's menu during a battle, and the balance of the four built-in battles (2 to 5 minutes, winnable, not always).

## First full comparison (r19a, commit a2aa0af8, 2026-12-25; all Observed)
- OpenGL: 421 of 421 ran, 106 differ (round 18: 108). Vulkan: 30 of 30, the same 5 as in round 18.
- 7 differ that were equal in round 18. Three are one stray picture cell (known). `walk-masad`, `camera-rider`, `writer-3d-slew-walls-v2` were equal in two replays; `writer-motion-steer-siege`, which differed in more than before, was back to round 18's difference in both. A held key lost with the focus fits (Inferred).
- `features-widescreen-keys` (and `writer-shot-jpeg` in the replay) differs in two window calls at the start and in the menu button under the mouse. Round 18's exe, played the same evening, differs in the same way: the desktop, not round 19. In the replays its quicksave was refused, because two test folders hold 32 saves.
- Still to do after the setup screen is merged: the same again, the editor's 14 scenarios, the saves both ways.

## Final comparison (r19b, everything merged, 2026-12-26; all Observed)
- OpenGL: 421 of 421 ran, 104 differ (round 18: 108). Vulkan: 30 of 30 ran, 6 differ (round 18: 5).
- Six differ that were equal in round 18; each was played three times more.
  `input_os-sysinfo`, `writer-tour-liangshan` and `writer-wave-iona-vulkan` were equal in all three; a held or lost key with the focus fits the first two (Inferred), the cause of the third is Unknown.
  `writer-hud-keys` had its quicksave refused in a folder with 33 saves (the game's limit is 32); in a folder with room it saved.
  `gametarget-lab-interact` had one stray picture cell (known). `features-widescreen-keys`: the same as in the first comparison.
- In the replays `gametarget-lab-interact` and `writer-hud-keys` had one OpenGL call more in frame 1. Round 18's exe, played right before, wrote the same OpenGL trace, line for line, in both: not round 19. The pointer over the menu fits (Inferred).
- Editor: 14 of 14 scenarios; state traces and start-up lists identical to the golden set. 208 written files compared, 5 differ, each only in the length of the run's own log. The screen trace differs only after each script's last command, and in the known frame 3769 of `editor-actions-1`.
- Saves: town, dungeon and late game, each written by the Rust game, the C++ build and the original, then loaded and saved again by the others: 33 saves; for the same source file the Rust game and the C++ build always write the same bytes.
- `cargo test`: 380 passed, 1 ignored. `check.mjs --no-sweep`: 0 errors. The byte-match sweep was not run (no C++ changed).
