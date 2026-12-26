# Round 19, "skirmish": the battle mode's core and the friendly fire rule (2026-12-25)

The player fights in person, with up to three of the other heroes and computer friends, against an enemy army. No network, no setup screen yet: a battle is started with the agent command `skirmish` or by calling `skirmish::start`.
Marks: **Observed** (run), **Inferred** (read in the code, not run), **Unknown**.

## Files
| File (`src/rust/pathfinding/src/`) | What |
|---|---|
| `skirmish.rs` | the hooks the game calls (each a single line, marked `// round 19`), the agent command |
| `skirmish/setup.rs` | the setup as data: text form, limits and messages, battlefields, kinds, the heroes' outfits, skills and rings, the four built-in setups. No game in it, unit tested |
| `skirmish/files.rs` | the player's setups: `skirmish\NAME.txt` beside the ini, names checked |
| `skirmish/battle.rs` | the battle: start, placing, ready pause, both sides looking for each other, the count, the end, tidying up |
| `skirmish/result.rs` | the result panel (Again, Change setup, Main menu; mouse and keys) |
| `skirmish/trial.rs` | tests only, behind the agent command: a test player (`play 1`), casting, the friendly fire table |
| `friendly_fire.rs` | the one friendly fire rule, for the story and for battles |

## How a battle runs
- `start` works from the main menu (or from a running battle: "Again"). It is a new game in memory on the battle's level. The level's own creatures are taken away and its scripts do not run.
- Phases: Loading, Ready (nobody is anybody's enemy, `ready` seconds, 4 by default), Fighting, Ending (3 s), Result (paused).
- `running()` is the one switch. While it is true: no save of any kind, no autosave, no experience, no loot, no level exits, no level scripts, no Game Over screen.
- When the leader dies, the game hands the lead to the next living hero, as in the story. The battle is lost when the whole party is dead, even if friends still stand.
- Giving up: the game's own menu, Quit.

## A setup file
```
name = Border raid
level = Rand-Grassland01
hero = Joseph
hero_level = 8
companions = Flece
friendly_fire = Off
ready = 4
friend = 5 x Medevan Knight1, level 5
enemy = 10 x Orenian Soldier1, level 6
```
Limits: 40 a side, 100 in all, 5 groups a side, levels 1 to 30, 15 character slots stay free for summons. `ready` is how "a time of the game's own choice for the rest" in the task was read.

## Friendly fire
`[Game] FriendlyFire=Original|Off|On` for the story (read again at most once a second, so it takes effect while playing); the setup's `friendly_fire` for a battle (default Off), which wins while the battle runs.

| What hurts | Original | Off (cast by the party's side) | On |
|---|---|---|---|
| Curse 0x17, Urath curse 0x58, inferno 0x1e | the caster's enemies only, six at most | same | everybody in range but the caster, townspeople and neutrals; the nearest six when more stand there |
| Meteor storms 0x1c, 0x4f, 0x64 | four random targets, **the own side can be among them** | own side spared | as Original |
| Wall of fire 0x1d, dark wall 0x1f, blizzard 0x23, the fire a fireball leaves (0x1a, 0x4e) | everybody inside but townspeople, the caster too | own side spared, the caster too | as Original |
| Laharah's scream 0x66 | everybody within 10 m but the caster | own side spared | as Original |
| Axe spin, earthshaker (weapon skills) | everybody within 5 m but the party's heroes, so friends too | friends spared | as Original |
| The four dragons 0x68-0x6b | enemies and friends, never the heroes | friends spared | as Original (not extended to the heroes) |
| Single-target spells | their target | same | same |
| Healing, protection | untouched | untouched | untouched |
| Bosses' own moves (tiger's roar, Luminar, Titus, tentacle, Phoenix) | untouched | untouched | untouched |

- "Off" is about the party's side only: enemies' walls and meteors still hurt enemies, as in the original.
- Somebody in an ice coffin can still be hit by their own side under Off, or nobody could free them.
- Whoever is hit does not change sides (Inferred: `retaliate_on_hit` asks `is_enemy`).
- **Observed in a battle**, each choice, cast by the hero and by an enemy: curse, inferno, Urath curse, both meteor storms, wall of fire, dark wall, fireball, blizzard, heal, protection. All as in the table. In the wall and fireball runs the story's ini said something else than the setup, and the setup won.
- **Observed in the story** (`testsaves/18-murod.sav`), the ini changed while the game ran: meteor storm and wall of fire hurt the party under Original and not under Off; inferno hurt it only under On. The same through the settings page.
- **Not shown by a run:** the scream (nobody was hurt in any run, so the test did not reach it), axe spin, earthshaker and the dragons on friends (Inferred), and an enemy's inferno on its own side in the story (the one enemy mage tried hit nobody; in a battle it does).
- **Can "On" block the story?** Inferred, from the scripts: they ask whether somebody is dead, never who did it, and experience goes by nearness. No boss fight was found that can stop. One place to know: in Wolong the
  Jade Temple soldiers fight for the party and can now die of its inferno. If their lieutenant dies before the forced talk, that talk does not start. An enemy or a wall of fire can already cause this in the original. Whether the priest can
  still be asked by hand is Unknown. No scripted fight was played through with On.

## A crash of the original, fixed for everybody
`rs_ac_choose_offensive_spell` (`ai_combat.rs`) keeps ten candidates. With more than ten foes in reach and the current target not among them it returned no target, and the next function read through NULL. Observed in "The great field" (lldb).
The target now takes the last slot. The same code runs in the story, so more than ten foes near a casting monster could crash it (Inferred). Candidate for `game-bugs.md`; not reproduced in `Sum.exe`.

## Nothing is left behind
- **Saves:** the files of `savetest\` were the same, byte for byte, after battles with every HUD button, the save keys and `savenow`.
- **A story game after a battle.** The first test failed: a save loaded after a battle did not play as one loaded from the menu. A new character keeps some fields of the last one in its record (where it wanted to go, its timers). The original
  does this between any two levels, but a battle fills some fifty records. The free records are now put back as they were before the battle (`level_unloaded`). After that `writer-harm-monsters-fight` drew the same random numbers in all 3,300 frames.
- `fx-firewall-areas` still differs from frame 1000 (a knight a few centimetres off). Waypoint heights that the original never writes keep the last level's value. The round's base exe does the same with no battle: after the Undead Rider's
  fight the scenario differs from frame 682; after the Iron Golem's it does not. Left alone.
- "Again" five times: 187 to 190 MB, 416 to 420 handles, always 25 character slots, 0 in the menu afterwards.

## Evidence
Whole battles with the final built-in setups, real time, the test player leading (it casts the best spell all the time and never walks, so a person will need longer), 1280x960, median 120 fps (the frame cap):

| Setup | Fighters | OpenGL | Vulkan |
|---|---|---|---|
| Border raid | 10 against 15 | 230, 159, 164, 228 s, won | 182, 231 s, won |
| Night of bones | 15 against 29 | 48, 79, 104 s, won; 90, 244 s, lost | 46, 101 s, won |
| The great field | 28 against 40 | 116, 148 s, won | 116, 103 s, won |
| Alone in the desert | 1 against 10 | 76, 80, 66 s, won | 86, 48 s, won |

- The aim was 2 to 5 minutes. Only Border raid is inside it with this player, The great field is close, Night of bones ran from 46 s to 4 minutes, the desert is shorter. Slightly larger versions were lost (night: 33 enemies, twice; desert: 13 enemies, twice), so the balance is narrow.
- The lowest frame rate read in the final series was 83 (once a second, so a short stutter can be missed); in earlier versions of the setups single readings of 48 to 74 were seen.
- Defeat, the leader dead with a companion alive (the lead passes on, the battle goes on), giving up, "Again" with Enter five times, back to the menu: played by script, the panel looked at.
- Summons in The great field: Red Minotaur, Golem, Blue Imp, Poison Elemental and the four dragons appear. The Jade and Forest dragons' scenes were played to their end; the battle's clock stands still during them.
- Giving up during a dragon's scene (only the agent command can) left the next battle black and without interface. Fixed: the result waits for the end of the scene.
- Real clicks (agent mouse) on enemies: three kills in 39 s in one run, none in 32 s in another.
- 16 golden scenarios (combat, AI, bosses, spells, saves, menus). None is reported OK by `golden-diff`: the file trace differs in one block in all of them, and startup, globals, host and capture traces were not collected. 12 differ in nothing else.
  The other four (`mainmenu-screen`, `save_check-saves`, `late_bosses-luminar-fight`, `writer-spells-heroes-02`) also differ in state, pictures, screens or OpenGL calls. Those four and `ai-console` were run with the base exe too:
  state, pictures, OpenGL calls, tables and files are equal between the two exes; the screens differ only after the scenario's last frame.
- The golden runs were made before `level_unloaded`. Three of them (`ls_core-save-load`, `combat-serpent`, `hud-hotbutton`) were repeated with the final exe: the same state, pictures and OpenGL calls.
- Unit tests 366 passed, 1 ignored; `extern-check` 0 real; `check.mjs --no-sweep` 0 errors (after the merge of the settings pages).
- Settings pages in a battle: F2 and the agent's `configkey` (what F10 does) open them, the clock stands still, and the battle goes on afterwards. A posted F10 does not open them, because a key thread reads the real key; no real press was made.
- Esc opens the game's menu, which pauses. Map, Solo, inventory, status, skills, spells, journal and options open in a battle; map and journal are empty.

## Known weak points
- Archers never shot, because fighters had no weapon models. Found and fixed: [r19-setup.md](r19-setup.md). The balance table above is from before that.
- The map screen is black: battlefields have no map.
- In a battle the game's menu still shows New, Save and Load. Save is refused.

## Not tested
- A person playing; a real mouse, keyboard or controller; a real press of F10; sound by ear.
- `Change setup` hands the setup to `take_setup_request`, which nothing calls yet.
- A story played on with `FriendlyFire=On` or `Off` for longer than single spells; any boss fight with On.
- Battles with 80 to 100 fighters in this mode (the trial, `r19-battle.md`, ran up to 160); 4K.
- The crash with more than ten foes in `Sum.exe` itself.
