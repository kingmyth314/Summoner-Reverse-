# Round 19, "setup": the battle setup screen, the battle's own menu, the balance (2026-12-25/26)

Marks: **Observed** (run), **Inferred** (read in the code, not run), **Unknown**. The battle mode itself: [r19-skirmish.md](r19-skirmish.md).

## Files (`src/rust/pathfinding/src/`)
| File | What |
|---|---|
| `skirmish/edit.rs`, `edit_tests.rs` | the setup screen as a model: tabs, rows, chooser with search, totals, questions, files. No game in it, unit tested |
| `skirmish/setup_screen.rs` | the same on the screen, with the settings pages' parts |
| `settings/page_parts.rs`, `settings/page_host.rs` | the parts both share: tabs, rows, sliders, number fields, lists, buttons, message boxes; input and pausing |
| `skirmish/pause_menu.rs` | the menu of a battle: Give up, Settings, Go on |
| `skirmish/menu_word.rs` | the word "Battle" on the main menu's button |

## The menu's button
- The button's text is part of a picture of the game. The word is put together while the game runs, from letters of the player's own pictures: A, T, T, L, E from MULTIPLAYER and B from the D of LOAD SAVED GAME, half as high, twice.
  The repository holds only the places of the letters, nothing of the pictures. Looked at at rest, under the mouse and pressed, in the pictures for 640 and for 1024.
- `[Debug] OldMultiplayer=1` keeps the old picture and the old message. 21 scenarios in `tools/repro/` that show the main menu carry it; only `mainmenu-screen` really presses the button.

## The screen
- Four tabs: Battles (the game's, then the player's), Party, Your side, The enemy. Start, Save as, Delete (asks), Back. The bottom line always shows the totals and what `check()` has to say.
- The 88 kinds are a list under headings; typing searches it. "Change setup" after a battle opens the screen with that battle.
- Files that cannot be read stay in the list as "Damaged", with the reason. Names with other characters get a file name of allowed ones.
- In a battle the menu key and Menu open the battle's menu, which pauses; the map key says that there is no map; the quick load key says that there is no loading.
- The settings page's Friendly fire row, opened in a battle, is about the story; the battle has its own rule in its setup. The result panel keeps its older look.
- Found while the settings page's parts were taken out, and changed there too: Left on the page's bottom row of buttons did nothing.

## Why fights with weapons were slow: archers never shot
**Observed:** ten archers against ten, 61 s, nobody lost a hit point; their hands were empty. The game loads the models of weapons once, when a level is loaded, for the creatures the level has. The fighters come later. Without a model an
archer's shot is dropped (`combat_fire_weapon_missile` looks for the arrow's place in it). `battle.rs`, `arm`, now loads what every kind holds. No rule of fighting was changed. This replaces "the archers' fights are slow" in r19-skirmish.md.

## A crash of the original
**Observed** (once, in a battle on the great field): `living_combat::resolve_hit` (`0x467df0`) hands the hit to the opponent's AI before it asks whether there is an opponent. An archer whose foe is gone while the arrow flies reads through NULL.
Fixed in `combat.rs` with a check that changes nothing else; the C++ (`combat.cpp`) still has it. That it can happen in the story is Inferred. Not reproduced on purpose, so the fix is shown only by some 130 battles after it without a crash.

## The built-in battles
V won, D lost; seconds of the battle's own clock. "Caster" casts the best spell and never walks; "weapons" goes for the weakest foe near and walks away when hurt. Four runs each at about 4.5 times the speed, fixed frame time.

| Battle | Sides | Caster | Weapons |
|---|---|---|---|
| First fight | 5 against 36 | V127 V107 V96 V103 | V100 V106 V100 V102 |
| Border raid | 9 against 32 | D616 V92 V140 V112 | V123 V129 V127 V102 |
| Night of bones | 12 against 40 | V99 V479 D111 V74 | V110 V77 V94 V96 |
| The great field | 25 against 40 | V130 V129 V204 V113 | D215 V124 V171 V118 |
| Lost in the desert | 3 against 23 | V203 V113 V218 V787 | D301 D93 V170 D119 |
| Host against host | 44 against 40 | V284 D228 D126 V150 | V172 D126 D170 D116 |

- The aim was 2 to 5 minutes. The medians lie between 98 and 187 s: First fight, Night of bones are under two minutes with these players. The very long ones are the caster alone against the rest without spell points.
- A battle tips early: the side that loses a few fighters first usually loses all. So most results are clear, and small changes of a setup turn it (Night of bones with 8 knights: 3 of 8 won; with 9: 7 of 8).
- Real time, 1920x1080, OpenGL, one run each: median 120 fps (the cap) in all six. Lowest reading, once a second: Host against host 105 (84 fighters; an earlier version with one minotaur less), The great field 83, the others 116 or more. Short stutters can be missed.
- 40 a side and four heroes make 84 the most there can be. The limit of 100 cannot be reached.

## Evidence
- Unit tests 380 passed, 1 ignored; `extern-check` 0 real; `check.mjs --no-sweep` 0 errors.
- Mouse and keys, looked at: 640x480, 1280x960, 1920x1080, a game size of 3840x2160 in a window that Windows cut to 2421x1392, and Vulkan at 1920x1080.
- Start, give up, change, start again, back to the menu. "Again" five times: 189 to 192 MB, 420 to 424 handles; the files of `savetest\` the same afterwards.
- A damaged file; a name with quotes, & and %; a write-protected file, which could not be deleted or replaced, and said so.
- The settings pages: no pixel different from before on six pages at 1280x960, and all four `settings-*` scenarios equal.
- 24 golden scenarios (menus, HUD, settings, combat), the round's base exe against this one, every trace: equal to the last frame, but for the sound channel numbers. In `writer-skill-more-v2` and `ai_combat-summons` the sound trace drifts; the base exe drifts against itself there too.
- `writer-harm-monsters-fight` after a battle: the same random numbers in all 3,300 frames as without one.

## Not tested
- A person playing, a real mouse or keyboard, a controller, sound by ear.
- A real 4K screen, exclusive full screen.
- A folder without the right to write (only a write-protected file; a full folder and a file in the folder's place only in unit tests).
- The menu's word with the pictures of a translated version of the game: the letters' places would be wrong there (Inferred).
