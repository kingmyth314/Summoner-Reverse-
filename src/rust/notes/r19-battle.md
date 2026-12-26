# Round 19, the battle trial (2026-12-25)

Step 0 of `round19-plan.md`: can the game hold a battle of two groups with the hero in it? **Yes, with the game's own AI and up to about 100 fighters without
trouble.** Everything marked Observed was run on 2026-12-25 in the Rust game, in repeatable (frame) mode, one frame = 1/60 s.
The tool is the agent's new `battle` command (`harness/battle.rs`, `battle_plan.rs`); the runs are `tools/repro/battle-*.txt`.

## The answers in short

| Question | Answer |
|---|---|
| Do teams 2 and 3 fight each other? | Yes, also 40 m from the hero and out of the picture. They must be within about 15 m of each other; farther apart they stand still for ever |
| Can the hero have a side? | Yes: ordinary creatures (type 5) put on **team 0**. They fight the enemy, leave the party alone, and the player cannot order an attack on them |
| How many? | 100 fighters: 5-7 ms a frame. 160: 9-15 ms, with single frames of 25-37 ms |
| First limit | sounds (32 at once, reached with 20 fighters), then effects (48, reached at 160), then character slots (175). Memory is no limit |
| Do `_m1` levels work? | The three that were tried load and run without a network game |
| Is a story save safe? | Not by itself: **autosave wrote `autosave1.sav` in the middle of a battle level**; experience, map and loot change. See Isolation |

## 1. Two groups

- **Observed** (`battle-two-groups.txt`): 2 against 2, about 15 m from the hero and out of the picture, fight to the end; nobody attacks the hero while an enemy is nearer.
- **Observed**: 3 against 3, 40 m from the hero and 10 m apart, are in contact within 2 to 12 s, at two places and with the camera in two directions. They are
  marked asleep (ai flag `0x40`) most of the time and still fight.
- **Observed**: 26 m apart nothing happens in 20 s, awake or not. With `battle hunt` (an idle fighter walks to the nearest enemy) they meet and fight.
- The code that decides the sleep (**Observed**, read): `ai_update_perception` `0x472e80`. A creature that is drawn, in combat, in the party or a boss always
  runs. Another one is looked at every 500-750 ms, and skipped while it has flag `0x40` and a sphere of 5 times its size is out of the view.
  `levelrender_build_draw_lists` `0x482e20` sets the flag for what is out of the view and more than 34.6 m from the hero.
  Why the flag was cleared at times for groups behind the camera is **Unknown**. `battle awake` clears it every frame: contact is a few seconds earlier.
- What decides a target (**Observed**, read): `ai_score_target`: an enemy team, within the kind's sight (`fov_range`, mostly 13-15 m), in front or within the near range
  (4-7 m), at most 3 m higher or lower, a free line of sight; and not more than two attackers already on it (`pick_attack_target(2)`).
- **Observed**: after the battle the winners go for the hero if the hero is their enemy and `hunt` is on.

## 2. The hero's side

- **Observed** (`battle-hero-side.txt`): knights of type 5 on team 0 fight team 3 and never the party. `party_order_attack` (the player's click) on one is refused
  (`is_enemy` is false). Enemies attack both the knights and the party.
- **Observed**: the other way works too: the party's mask set to team 2 only, team 3's mask without the party (`battle party 0 4`, `battle mask 3 4`). Team 0 is simpler; use it.
- Type 4 (friendly) is no way: it is never an enemy and never hurt, so it cannot be fought (**Observed**, read).
- **Observed: the hero can hurt the own side.** Walls of fire burn everyone inside: two knights lost 22 each, the hero lost 24. `fx_frame` asks no team there
  (it leaves out type 4 only). They do not turn on the hero. Spells that pick targets ask `is_enemy` (**Observed**, read), so those pass over friends.
- **Observed**: bodies block. The hero, closed in by eight knights, stood about 3 s, until they made way or went to fight. Same-team bodies count with 0.75 of their width.
- **Observed**: companions stay with the leader. Ten enemies 15 m away did not make them move until the leader attacked; then all four fought.

## 3. Size and frame time

Rand-hills01, window 1280 x 960, the battle in the picture, half melee, a quarter archers, a quarter mages, level 20, four heroes beside it (not fighting), no frame cap, state
trace off. Two runs of each; the table has the higher value of the two. Milliseconds. "Later" is second 8 to 23 of the battle.
Other agents used the machine at the same time.

| Fighters | OpenGL first 8 s: mean / 99 % | OpenGL later: mean / 99 % / worst | Vulkan first 8 s: mean / 99 % | Vulkan later: mean / 99 % / worst | most effects | sounds | path searches, 53 s |
|---|---|---|---|---|---|---|---|
| 0 | 1.4 / 1.9 | 1.3 / 1.9 / 2.1 | 1.6 / 3.7 | 1.7 / 4.1 / 4.6 | 2 | 12 | 0 |
| 4 | 1.7 / 3.5 | 1.7 / 3.4 / 4.5 | 1.3 / 2.6 | 1.4 / 2.6 / 3.6 | 4 | 24 | 11 |
| 20 | 3.7 / 6.3 | 2.2 / 5.6 / 9.9 | 1.6 / 4.4 | 1.4 / 2.7 / 5.2 | 15 | 32 (full) | 72 |
| 50 | 3.9 / 9.2 | 3.1 / 7.3 / 9.7 | 3.1 / 8.2 | 2.6 / 6.3 / 7.2 | 25 | 32 | 212 |
| 100 | 7.3 / 21.5 | 6.1 / 14.1 / 16.9 | 6.8 / 20.8 | 5.4 / 12.7 / 13.7 | 47 | 32 | 658 |
| 160 | 14.6 / 33.4 | 11.9 / 27.5 / 36.7 | 13.3 / 31.2 | 10.5 / 24.8 / 27.1 | 48 (full) | 32 | 1716 |

- The worst frame of the first 8 s is left out: it holds the test's own picture (`capture`; 50-77 ms on OpenGL, also with 0 fighters).
- 100 fighters stay under 16.7 ms on average by a factor of two; at the first clash about one frame in a hundred takes 21 ms. At 160 the slow frames show.
- **Correction by the lead, 2026-12-25:** the Vulkan columns are not reliable. In the capture of the Vulkan run with 100 fighters the camera looks away from the battle (no fighter in the picture); in the OpenGL one the battle is in view.
  Measured again with `battle-grassland-80.txt`, 84 characters, captures at three points of each run, two of the three looked at: the battle in view on both. OpenGL: first 750 frames mean 3.1 / 99 % 5.9 / worst 14.2 ms, next 2,800 frames 3.7 / 5.3 / 55.9 (a capture falls into it).
  Vulkan: 2.8 / 5.4 / 11.8 and 3.3 / 5.1 / 10.2. For 100 and 160 fighters only the OpenGL figures count until they are measured again.
- The two renderers differ little at 100 and more, so the time is the game's own (**Inferred**). Path searches are not the slow frames: 26 in 890 frames
  while the 99 % value was 13 ms. What is slow there was not profiled (**Unknown**).
- **Observed** (`battle-grassland-80.txt`): 40 against 40 with the four heroes in the middle: mean 3.4-4.6 ms, 99 % under 10 ms; all 40 enemies were dead before 2.5 minutes, 38 of 40 friends stood.
- Limits: 175 slots, of which corpses keep theirs for a while; `battle spawn` refuses above that, the game's own creation stops with an error box (**Observed**, read).
  A new kind costs 3-460 KB (Evil Joseph 740) of 50,000 KB level memory; a battle of six kinds took 1.4 MB.
  When the 48 effects are used up, further ones do not appear; whether a spell then loses its damage is **Unknown**.
- Making 50 fighters takes 10-20 ms, once.

## 4. The `_m1` levels

- **Observed**: `masad_m1` (32 creatures), `catacombs_m1` (95) and `wolong_m1` (31) loaded from a single player game with a party of four and ran for about 20 s. In `masad_m1`
  the party killed creatures and got experience and loot (`battle-m1-masad.txt`).
- Creature levels come from the level's table (masad 4, catacombs 10, wolong 24), not from the party.
- **Unknown**: whether they can be finished (no script end was reached); the other 25. **Inferred** from the code: no conversation or story block is kept for an `_m1` script
  (`savegame_layout_conversation`), and the "You have died" window with Restart is for network games only: offline a dead party gets Game Over.
- One cause for `load_mlayout` making everything with kind -1 is known (C203); it was not tried again. The scripts do not need it.

## 5. What a battle changes

`battle story` compares the story buffer, part by part, with the last time.

| | Observed |
|---|---|
| Hero dies, no companion left | the game's "Game Over. Press any key to continue"; a key leads to the main menu (read; the key was not shown to work in the run). The state stays 4 until then |
| Leader dies, others alive | the next one takes over (read, `party_check_all_dead`; not run) |
| Experience | only for victims last hit by the party, shared among members within 20 m: +176 each in the first part of `battle-hero-side`. Kills by friends give none |
| Loot | every dead creature drops gold and items, also when no hero was near |
| Story flags, conversations, quests, doors, level items | no byte changed |
| Map | 8-16 bytes of the level block, as the hero uncovers the map (**Inferred**: the only thing that moved) |
| Autosave | `autosave1.sav` was written in `rand-hills01` during a battle test |

- **Observed, and useful**: `game_change_level` (the agent's `level`) starts a **new game**: a level 1 Joseph, 30 gold, all story flags reset, in memory only. A level exit
  (`exitto`) keeps the party and the story.

## Levels

`battle room` floods the walkable ground from the start point on the hero's layer. The 48 levels were measured (**Observed**); the best for a battle:

| Level | Reachable m2 | Widest free square | Own creatures |
|---|---|---|---|
| `Rand-Grassland01` | 7,000 | **39 m** | 24 |
| `Rand-Desert` | 8,700 | 34 m | 15 |
| `rand-hills01` | 4,800 | 22 m | 13 |
| `rand-forest01` | 21,000 | 22 m | 19 |
| `Rand-Orenia01` | 5,000 | 18 m | 31 |
| `jadetemple` | 4,400 | 24 m | 31 |
| `masad` / `Wolong` | over 40,000 / 37,000 | 49 m / 45 m, far from the start | 57 / 45 |
| `lenele1ab` | over 16,000 | 47 m, far from the start | 60 |

The night versions are the same size. Too narrow: `tancredhouse`, `Catacombs`, `TempleInt`, `IonaExt02`, `KhosaniStrng`. Only two were fought in: `rand-hills01` and `Rand-Grassland01`.

## Kinds

Of 223 kinds 102 have no attack (townspeople, children, monks, horses, dogs, all dragons, Murod in human form): not usable. The other **121 were each put against a Medevan Knight3
for 9 s, outside their own level: no crash.** (**Observed**, one run each, level 20.)

- **Fight**: 102 kinds (all were in combat when looked at, but one, Generic Fighter, whose opponent was; not each had landed a blow yet). All soldiers, knights, guards, samurai, Khosani warriors, bone creatures, golems, bacites, minotaurs, rokhuls, gargoyles, onis, imps, elementals,
  Mummy, Wraith, Lich, Archlich, Ice Witch, Forest Hag, Carados, Galienne, Pijian, Kothudin, the Ikaemos Priest King, both archers and the mages; also Joseph, Jekhar, Flece and Rosalind as creatures.
- **Do not fight**: Village Man3, Medevan Thief, Medevan Beggar, Medevan Servant1, Slave Male, Chicken (they are attacked and stand there).
- **Bosses (type 9)**: Luminar fought, Giant Salamanka did a little (30 damage in 9 s) and Pyrul did damage without a target. Tiger, Phoenix, Serpent and Ghost Rider
  and Evil Joseph stood still and were not attacked; the Tentacle Beast, Evil Urath, Murod Oni, Titus and Machival had no target. **Inferred**: their fights hang on their level scripts. Leave bosses out at first.

## Recommended first version

1. **Level**: `Rand-Grassland01`, with `rand-hills01` and `Rand-Desert` as second choices. Take its own creatures out (`Character::deinit`, not a C++ `delete`: that crashed).
2. **Start** from the main menu through `game_change_level`: the story in memory is a new game and no save is read or written. Then set the hero's level and equipment from the setup.
   A hero from a story save means reading the save, leaving by a level exit, and going back to the main menu afterwards; do that later.
3. **Sides**: the hero and friends team 0, friends type 5; enemies team 3. Up to 40 a side, 100 in all; keep 15 slots free for summons.
4. **Spawning**: rows of ten, 1.5 m apart, the sides 15-18 m from each other, `hunt` and `awake` on. Look for the ground: `find_ground` looks 10 m up and down only, and the start of
   `Rand-Grassland01` is about 10 m above its wide place; without the second try 80 fighters fought in the air.
5. **End**: a side has nobody alive, counted from handles; or no hero is alive. The mode must catch the latter before `hud_mode_set_5` (Game Over). Then the result screen, then the main menu.
6. **Isolation**: one "battle running" switch that turns off autosave, quicksave and the save screen, loot (`monster_drop_loot`) and experience, and the level's exits.
   The new-game start makes flags, quests and map harmless.
7. To decide: whether the hero's fire hurts friends (the game's rule, or a switch in the battle only).

## The commands

`battle spawn N KIND TEAM DX DZ [LEVEL] [SPACING] [LOOKDX LOOKDZ]` (`~` for a space), `mask TEAM HEX`, `party TEAM [HEX]`, `hunt 1|0`, `awake 1|0`, `order NAME`, `status`, `list [TEAM|all]`, `kinds [FIRST]`,
`room`, `story`, `empty` (the level's own creatures), `clear` (the fighters), `perf on|off`. Every line also goes to `agent\battle.txt` with the frame, because one agent answer holds
16 KB. They exist in agent mode only; `hunt`, `awake` and `perf` need frame mode (`[Debug] FixedFrameTime`). Without a `battle` command the frame hook returns at once.

## Surprises

- 160 fighters at once, and nothing broke.
- A fight is slow: ten against eight equal soldiers of level 20 take more than 90 s. A battle setup may want lower levels.
- The agent's `level` throws the whole story away. **Inferred**: older scenarios that use it after loading a late save play with a level 1 Joseph.
- A long scenario is cut without a word: the kinds run stopped taking commands after 81 kinds (**Inferred**: the script buffer). It was run in two parts.

## Checks

- Unit tests: 331 passed, 1 ignored. `tools/check.mjs --no-sweep`: 0 errors. `tools/extern-check.mjs`: 0 real.
- Three of the four scenarios played twice give the same state trace in every frame; `battle-grassland-80` has its trace off, and its result lines were the same apart from times.
- Twelve golden scenarios (`ai_combat-summons`, `ai-console`, `ai_groups-console`, `ai_move-turn-anims`, `ai_think-cast-spell`, `char_harm-kill-summon`, `characters-levels`, `combat-golems`,
  `combat-phoenix`, `combat-serpent`, `combat-skills`, `evil_joseph-fight`): state, screen, sound, renderer, file and table traces equal to the golden ones. `combat-golems`, `combat-skills` and
  `ai_groups-console` differ in the OpenGL trace (the first two also in 3 pictures), and the exe built before this work differs in the same bytes.
- Start-up lists, globals image, host trace and captures were not compared.

## Not tested

Real time (outside frame mode) and full screen; a real mouse click on a fighter (`battle order` calls what the click calls); the hero's area spells other than the wall of fire; summons in a battle; saving by hand in a
battle and loading it; the other 25 `_m1` levels; battles in `Rand-Desert` and the other levels; kinds in groups; a leader's death with companions alive.
