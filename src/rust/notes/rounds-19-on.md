# The rounds after 18 (plan of 2026-12-25)

**The owner, 2026-12-25:** "Let's go through all of your suggestions and also let's get all the settings and graphics in the game versus the original which had a separate launcher program that did it."
All ideas of `ideas-2026-12-25.md` are therefore on the list, one round after the other, and the settings move into the game's own screens. Rule for all: a change to how the game plays or looks is a setting; the original way stays available.

| Round | What | Ideas |
|---|---|---|
| 19 | A. Settings in the game. B. The battle simulator, hero version: the trial, then skirmish (`round19-plan.md`) | 13 |
| 20 (done 2026-12-26) | Comfort and modding: quicksaves in turn, the loot key, item comparison, mod folders, undo and a level list in the editor, the save editor built in (round20-plan.md) | 2, 7, 8, 9 |
| 21 (done 2026-12-29) | Graphics: anisotropic filtering, interface above 100 %, larger text; then light per pixel and real shadows (Vulkan) | 1, 5, 6 |
| 22 (done 2026-12-30) | Switches, comfort and picture: the new ideas of `ideas-2026-12-30.md` (`round22-plan.md`) | 14-22 |
| 23 (added 2026-12-31) | The encyclopedia: what the party heard and did, with hints for quests (`round23-plan.md`) | 27 |
| 24 (was 23, 22) | How it plays: smarter fighters, the 28 multiplayer levels offline, waves; a difficulty setting; queued orders and "hold back" for the party | 3, 11, 13 |
| 25 (was 24, 23) | Sound: our own mixer with echo and headphone sound | 4 |
| 26 (was 25, 24) | Reach: Linux and Steam Deck | 10 |
| last | everything for the controller together: the test with the owner, then the comfort features and its page in the settings; signing, the first release | 12 |

**Answered by the owner, 2026-12-25:** the new sound (round 23) is fine, with the old DirectSound way kept as a setting. All controller work goes to the end, together with the controller test.

## Round 19 A, settings in the game

**What the original had (Observed: launcher_help.txt, docs/sum-exe/video-settings.md):** the launcher's Setup tabs Video (card, resolution), Audio, Joystick, Speed (default detail), Network and DirectX. The game's own Options screen (12, F2) has
sound and music volume, EAX, camera speed and direction, conversation camera, solo question, gamma, and the detail options (models, textures, light maps, lights, fog, anti-aliasing).
**What we have since round 17:** the launcher's part in a Windows window (`-settings`, F10).

**Goal:** a player never has to leave the game. The Options screen gets pages, drawn by the game in its own style, for mouse and keyboard: Game, Display and graphics, Sound, Controls (key bindings), Controller, Extras (features, cheats, script editor). The Controller page takes over the present
   settings as they are; steering the pages with a controller waits for the controller work at the end.
1. One table of settings (name, kind, range, text, when it takes effect) read by both the new pages and the Windows window, so the two cannot disagree. Today the window's pages hold them.
2. What can change at once and what needs a restart: to measure per setting (renderer, resolution and window mode are the hard ones). A display change asks "keep these settings?" and goes back by itself after 15 s.
3. The pages: the game's own fonts, buttons, sliders. Text must fit at 640x480 up to 4K and at every interface scale.
4. The old Options screen's settings stay in `summoner.cfg`, ours in `summonerfix.ini`; one Save writes both.
5. A first start without an ini: the desktop's size, Vulkan or OpenGL chosen by a test, no question asked.
6. The Windows window stays as the way in when the display settings keep the game from starting (`-settings`). F10 opens the pages in the game.

A and B both need new screens and controls: the shared parts (a list, a slider, a choice, a text box in the game's style) come first, then the two run side by side.

## To check with round 24 (how enemies fight; it was round 22, then 23)
- `ai_consider_blind_or_silence` (`0x4bee40`) sets `*out` to its pick before it knows whether blindness or silence fits. When neither fits it returns -1 and `*out` keeps the pick, and `ai_choose_offensive_spell` hands `*out` to the tests after it
  (power leech, death). **Observed** in the code (round 18, fights); whether a spell then really goes to the wrong character is **Unknown**. Into `game-bugs.md` only once seen in the game.
- G242 and K251 were left as they are on purpose, G240 has no effect: `r18-fights.md`.

## Round 19 A, stage 2: decided by the lead, 2026-12-25 (the owner can change any of it)
Groundwork: `r19-settings.md` (95 settings in one table, when each applies, the design, a proof page).
1. **Live:** frame cap, field of view, VSync, render scale and sharpness, window size, window or borderless. **Restart** ("Restart now" button): renderer, anti-aliasing, game resolution and interface size, exclusive full screen, the rest.
2. F10, F2 and both Options buttons open the pages; the Windows window stays for `-settings`.
3. The old boxes for anti-aliasing, VSync and multiplayer do nothing in this game and are not on the pages; `summoner.cfg` keeps their bytes.
4. Play pauses while the pages are open, as the old Options screen does (`options_init` calls `game_pause`).
5. The pages get the look of the game's own screens (frame, buttons), not a plain black box. The old Options screen's code stays, reachable by the agent, for the golden scenarios.
Lanes: **pages** (`settings/game_page*.rs`, `ui_core.rs`, the ways in) and **live** (applying display settings while running, the function "apply these, and put them back" that the pages call).

## Friendly fire, for the story game and the battles (the owner, 2026-12-25)
"Can we add friendly fire as an option for not just the multiplayer but also the regular game?" What the game does today (**Observed** in the code; walls of fire also in the game): spells that pick their targets in a range ask `is_enemy` and pass over the own side; walls of fire burn
everyone who stands in them, the caster and the party too (all but type 4, the friendly townspeople).
One setting, `[Game] FriendlyFire`, in the table and on the page Game, default Original:
- **Original**: as above. The story game plays exactly as before.
- **Off**: nothing the party or its allies cast hurts their own side, walls of fire included.
- **On**: area spells hit everyone in their range, whoever casts them, enemies' spells their own side too. Type 4 stays unhurt, so that no story character can die of it; healing and helping spells are not touched; whoever is hit does not change sides.
**Correction, 2026-12-25:** walls of fire are not the only ones today: meteor storms, blizzard, dark wall and the fire a fireball leaves hurt the own side too, and in the code a scream and two weapon skills. The full table: `r19-skirmish.md`, "Friendly fire".
A battle has the same three choices in its setup, default Off. One function decides for both. Lane: skirmish (the rule), pages (the entry).

## Open from the lane live (2026-12-25)
- Under Vulkan the number of Windows USER objects rises as swapchains are remade: 30 to 97 over about 280 in the worst run, 29 to 34 over 300 on the exe before (**Observed**, cause **Unknown**). Windows allows 10,000 per program, so a player does not reach it; look again when the pages are joined.
- For the lead's block on the desktop: exclusive full screen with the pages, several monitors (OpenGL borderless is one column wider than the screen when switched live).
