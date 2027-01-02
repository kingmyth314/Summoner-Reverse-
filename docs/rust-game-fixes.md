---
title: Bug fixes in the 64-bit game
nav_order: 1.7
---

# Bug fixes in the 64-bit game (Rust)
{: .no_toc }

The bugs of the original game that `Summoner-x64.exe` fixes. **The fixes are always on: there is no switch for them** (owner, 2026-12-25).
The `[Fixes]` keys of `summonerfix.ini` do nothing in this game, except the four under [Off unless you turn them on](#off-unless-you-turn-them-on).
They still work for the original `Sum.exe` with [SummonerFix](summonerfix/index.md#switching-original-game-fixes-off-fixes).

**What was checked (2026-12-25):**
- **Observed (read in the code):** the 61 numbered bugs that the C++ fixed build fixes in its source each have their fix in the Rust source as well: 56 are always on, 5 are off by default.
- **Observed (run):** the Rust game plays the recorded scenarios as the 64-bit C++ build, which has the same fixes
  ([round 16](future/rust-port.md#round-16-the-switch-2026-12-24)). That is a comparison of whole runs, not a test of each fix.
- **Observed one by one** in the 64-bit C++ build: C317, G8, G40, G41, K19 and K193 ([how](fixed-build.md#checked-2026-11-10-fixes-run-in-the-game)). For most of the others, no separate run with and
  without the fix in a 64-bit game is recorded.

What each bug is, with its evidence: [Bugs in the original game](sum-exe/game-bugs.md), by number. Where each fix is in the C++: [Fixed build changes](fixed-build.md#the-fixes).

1. TOC
{:toc}

## Always on

### Starting the game and crashes

| Bug | In this game |
|---|---|
| C1 | Start New Game no longer crashes on a PC without a working sound device |
| C2 | When the sound card refuses 3D sound, the game starts with plain sound, or none, instead of crashing |
| C250 | No crash when the target of the Luminar's lightning beam dies or disappears before the beam hits |
| C272 | No crash in the Masad combat tutorial, and at some level starts, while an arrow, spell area or status effect is around |
| C310 | The game starts from a folder with a long path (116 characters or more). A drive without short file names can still crash |
| C317 | No crash when a cutscene starts while the Mist Elemental is still appearing |
| K19 | The launcher's speed setting keeps its fog and model detail until you save your own options |
| K64 | Full-detail textures on a fresh install |

### Speed and time

| Bug | In this game |
|---|---|
| G1 | The game runs at its real speed, not twice as fast |
| G2 | Normal speed on PCs whose timer runs at 4.29 GHz or more |
| G3 | Cutscenes still play after Windows has been on for more than 24.9 days |

### Fighting and spells

| Bug | In this game |
|---|---|
| G12 | Spells recover in the times given in `spells.tbl`: Fireball in 20 s, not 26; some monster spells sooner, others later |
| G13 | The chance to blind, cripple or slow with an aimed attack comes from the attacker's skill, not the selected hero's |
| G100 | The leech ability (Blood Elemental, Crystal Rokhul, Joseph's Wraith) really drains health |
| G270 | Fire, blizzard and dark wall areas keep burning when the caster of an earlier area has gone |
| G300 | The Robe of Restoration heals its wearer, not the enemy that hit her |
| K20 | Brass, Steel and Iron Golems show a hit effect |
| K80 | "Knocked Down!" is shown only when your character really falls |
| K100 | A ring's higher summon is usable from a power of exactly 60,000 |

### Your party and its AI

| Bug | In this game |
|---|---|
| C210 | An AI healer counts each party member once when it chooses Bless or Protect; the double count could crash a hard fight (the same change covers G212: Protect only when three members need it) |
| G8 | When a summon goes, the hero you control stays in control |
| G32 | The party's AI knows when the Phoenix and Ghost riders are mounted |
| G210 | Summons notice enemies ahead of them, not behind them |
| G211 | A Support-style party member (Flece by default) keeps the enemy it chose |
| G229 | AI healers heal each time they decide to; enemy healers heal somewhat more often too |
| G271 | An old status effect no longer stops AI casters from choosing Fireball |

### Enemies and bosses

| Bug | In this game |
|---|---|
| G31 | The Serpent's poison and the Ghost's fear and death strikes land only when the blow is in reach |
| G213 | The mounted Serpent checks whether its new target is asleep, not another hero |
| G215 | The Phoenix Rider's Inferno hits each party member in range once. This makes the fight easier than in the original |
| G241 | Enemy mages cast Meteor Storm and Inferno only when two of your party are really in reach |
| G252 | Murod Oni turns to bite a hero behind it at most once in 5 s |
| G253 | Murod's leap and the Luminar's teleport no longer aim at a dead or dying hero |

### Story and quests

| Bug | In this game |
|---|---|
| G6 | While Zane is about (game stages 4 to 8), grassland encounters bring Zane's encounter about half the time |
| G132 | In the defence of Liangshan's shrine, General Wentao's wave waits until all three of the third wave are dead |
| G301 | "Give him 10 gold pieces." to Canis takes 10 gold, not 100 |
| G313 | The King of Talas appears in Saanavarh, so the quest can end |

### Saving and gold

| Bug | In this game |
|---|---|
| G4 | Saving on the top row of a scrolled save list asks before it overwrites |
| G40 | A gold pile left on the ground keeps its amount after loading |
| G41 | More than 32 gold piles on the ground are all still there after loading |
| K5 | With the save list scrolled, the top row shows its own save's picture |
| K193 | Print Screen always saves under a new number |

### Screens, map and mouse

| Bug | In this game |
|---|---|
| G170 | A warning such as "Cannot save in combat." leaves a game you had paused paused |
| K1 | A hot button used with its number key stays lit for 100 ms, not one frame |
| K3 | In a shop's sell list the category buttons jump to your own items |
| K4 | When you identify items, the category buttons jump to the unidentified items |
| K6 | A 33rd label on a map is refused instead of replacing the first |
| K12 | A container's scroll bar stays inside its track |
| K40 | With 128 map labels saved, changes to labels are still saved |
| K61 | Dropped loot flashes pale gold, as the game's data says, not yellow |
| K170 | Popup rows light up under the cursor. In the original only multiplayer popups show the fault, so you will not notice this one here |
| K191 | Letting go of a drag at the screen's edge does not turn the camera |
| K292 | A conversation's "more" and "end" light up only with the mouse on them |

### Sound

| Bug | In this game |
|---|---|
| K110 | Towns keep their background sounds after many visits |
| K130 | The Priest King fight plays the boss music, and Liangshan's own music returns after both riders die (K130 and K150) |
| K260 | World sounds follow the sound-effects slider evenly |
| K300 | Spell hit sounds play where the spell lands |

### Fixed in this game only (round 18)

Since 2026-12-25; `Sum.exe`, SummonerFix and the C++ builds keep these. Each was seen in the game before and after the fix, unless its row says otherwise; G7 only with a damaged file, because the game's own files all load.

| Bug | In this game |
|---|---|
| G7 | A cutscene whose data cannot be read no longer leaves you without controls, HUD and music |
| G70 | A cutscene that starts while a summon is still about to appear no longer spoils later summons of that kind |
| K171 | Picking a lock that is already open says "This door already unlocked." and plays no unlock sound |
| K190 | The boss music comes back after a dragon summon |
| G214 | The Phoenix on foot goes to the other side of two fallen party members when the first side is blocked, instead of walking off across the level |
| K293 | Characters keep their talking animation in conversations of more than 64 lines |
| K294 | A sound that ends while it fades no longer cuts off the next one, or keeps its channel for good after a cutscene |
| K210 | Snow falls evenly ahead of you, also when you walk east |
| K50 | Water in the far distance is no longer smeared |
| K8 | The credits show every line when a long one wraps (seen only with a made-up credits file; the game's own were complete) |
| K271 | A lamp glow on an effect is hidden by every object in front of it (no effect of the game has such a glow; the fix has never been seen running) |

### Fixed in this game only (round 20)

Since 2026-12-26, for every kind of save: quicksave, Save screen, autosave. Each was seen in `Sum.exe` and then in this game with the fix.

| Bug | In this game |
|---|---|
| G317 | With 32 saves in the folder a quicksave still replaces its own file |
| G318 | A save that fails leaves the old file as it was: the new one is written beside it, reaches the disk, and only then takes its place. The Save screen says when a save failed |
| G319, G320 | A save with a damaged header, or one cut short, is not listed and not loaded; quick load takes the next good quicksave |

Not tried: a disk that is really full, and a power cut while saving. Damage further inside a save of full size is still found only while loading, which ends in the main menu.

### The script editor

These are fixed in this game only (2026-12-25, each run in the game unless noted): `Sum.exe` and the C++ builds keep them. How Save works here:
[Script editor](sum-exe/script-editor.md#in-the-64-bit-game).

| Bug | In this game |
|---|---|
| C220 | Adding an action that needs a navpoint, or "die" for a creature without a death move, no longer crashes |
| C221 | A table the editor cannot read stops the Save with a message instead of filling the disk; no file is changed |
| C222 | New refuses a navpoint when the level's 750 places are full, instead of overwriting memory |
| G220 | A creature that starts on any kind of navpoint keeps its record, and so does one that comes back after its record was skipped; actions that cannot be saved are named in a message |
| G221 | Saving a sound edit leaves the other sounds of the level alone; deleting or renaming a sound's navpoint is saved too, and a new one without a sound stays silent |
| G222 | Saving an item edit leaves the items of the level's other scripts alone, once each |
| G223 | Deleting a navpoint moves everything that points at the later ones, and is refused for one still in use, the party's start places included |
| G224, G225 | Deleting a cutscene script's last action, or a level item, changes that record and no other |
| G226 | OK in the creature window changes only what you changed: no skills set to 100, no base health of 0 |
| G227 | A character's held item stays in the script |
| G314 | Save writes the script's creature levels and types, not the running game's |
| G315 | A party member's part of a cutscene script is saved after a savegame was loaded too |
| G316 | A saved file is complete at once, not only when the game ends |
| K220 | The door and ambient sound windows show the real numbers, and OK keeps them and the sounds |
| K221, K222 | The marker under the cursor is drawn right; Enter leaves the door window's sound box |

### Not numbered as bugs

- An archer whose target is gone while the arrow flies could crash the game (`living_combat::resolve_hit`, 0x467df0, asks the opponent before checking that there is one). Fixed 2026-12-25; seen once in a battle of the new battle mode, not repeated on purpose, not
  reproduced in `Sum.exe`. The C++ builds still have it.
- An enemy caster with more than ten foes in reach could crash the game while choosing a spell (`ai_choose_offensive_spell`). Fixed 2026-12-25; found in a battle of the new battle mode, not reproduced in `Sum.exe`.
- In a window, letting go of `F10` or `Alt` alone no longer stops the game until you press Esc (Windows waited in its menu loop). **Observed** 2026-12-25 with key messages, not real key presses; the C++ build does it too, and the original has the same
  line in its code (not run).
- With the script editor open, the keys it uses (letters, 1 to 6, Enter, Esc, Tab, Space, also with Ctrl) and F1 to F4 no longer reach the game. Before, some opened a game screen
  unseen behind the editor, and Ctrl+S with an editor window open wrote the game's quicksave, or crashed after an editor Load (**Observed** 2026-12-25).
- World map: the names stand at their towns, and the arrows to towns out of view on the edge of the screen, on wide screens too and with `InterfaceScale` below 100. This was a fault of our own widescreen support, not of the 2000 game,
  which only knows 4:3: a name got the shift that centres the interface on top of its place in the world ("Masad" 171 layout pixels too far right at 16:9), and the arrows kept to a border of 1024x768. **Observed** 2026-12-29 before and after at 16:9, 16:10 and 21:9;
  4:3 at 100% draws the same picture as before. The C++ builds have the same code (read, not run), so they should still show it (**Inferred**).
- Thin lines beside letters: where the window stretches the interface (1080 and 1440 pixels high, for example), faint coloured lines stood beside some letters. The game packs the letters of a font edge to edge in one picture, and stretching mixed
  a neighbour's edge in. They now have a gap of one pixel. **Observed** 2026-12-29: at 1920x1080 and 2560x1440 only pixels at the letters change; at 1366x768 and 1024x768, where nothing is stretched, no pixel does. Not with `HiResInterface`, whose
  letter pictures keep the original packing. The C++ builds pack the letters the same way (read, not run).
- Exclusive full screen (2026-12-25; the C++ builds have this fix too): the game stays minimised when you leave it, and comes back in its own size. Before, with
  a size other than the desktop's, OpenGL brought it back up by itself in 5 of 9 tries; since then 60 of 60 tries ended right, on one PC (Intel Arc, one monitor, Windows 11).

- Movies play under OpenGL; in the original they need Glide or Direct3D (`MoviesOpenGL`).
- The game starts at 1024x768 when nothing chose a size (`ResolutionDefault`), and takes sizes the original does not know (`CustomResolution`).

## A choice: friendly fire

`[Game] FriendlyFire`, on the settings page Game, since 2026-12-25. It takes effect while you play.

| Choice | What it does |
|---|---|
| `Original` (default) | as in the original: meteor storms, walls of fire, dark walls, blizzards and the fire a fireball leaves can hurt your own side; curse and inferno pass over it |
| `Off` | what your side casts does not hurt your own side |
| `On` | curse, Urath curse and inferno hurt everyone near, except the caster, townspeople and neutrals (at most the nearest six); enemies' spells hurt their own side too |

**Observed** in the story for meteor storm, wall of fire and inferno. No boss or scripted fight has been played with `Off` or `On`; from reading the scripts none can get stuck (**Inferred**).

## New since round 20: on from the start, with a switch

These are not bug fixes, and they do not make the game easier or harder (owner, 2026-12-26). In the settings, or in `summonerfix.ini` under `[Game]`:

| Setting | What it does | As the original |
|---|---|---|
| `QuicksaveSlots=3` | Quicksaves use three files in turn (1 to 10); quick load takes the newest. The Load screen marks them "(Quick)", the Save screen leaves them out | `1` |
| `ItemComparison=1` | An item's window also shows what the chosen party member wears there, and the difference | `0` |
| `LootKey=V` | While the key is held, bags, gold, chests and other containers nearby show their names, if they are in view | `none` |

Off until you turn them on: [mods](mods.md), the [save editor in the game](save-editor.md#in-the-64-bit-game) and the [script editor](sum-exe/script-editor.md#in-the-64-bit-game).

## New in round 21: graphics and text

Sharper surfaces and real shadows are on (owner, 2026-12-30), the rest is off until chosen; the last column gives the look of the original. Each can be switched on the settings' Display page, or in `summonerfix.ini` under `[Display]`. Since 2026-12-30 the first four change at once when you save the settings; the sizes of interface and text need a restart.

| Setting | What it does | As the original |
|---|---|---|
| `AnisotropicFilter=16` (2, 4, 8, 16) | Floors and walls stay sharp into the distance. **On since 2026-12-30** | `0` |
| `PixelLight=1` | Vulkan only. Spells and lamps light the ground evenly | `0` |
| `Shadows=Real` | Vulkan only. Characters cast shadows of their own shape; `Off` for none. **On since 2026-12-30**, seen only with `Renderer=Vulkan`; OpenGL keeps the round ones | `Original` |
| `AmbientShade=1` | Vulkan only. Soft shading in corners and beside walls and things; clearest indoors | `0` |
| `InterfaceScale=133` (above 100) | A larger interface while playing, as far as the screen's shape allows ([Interface scale](future/interface-scale.md#above-100--in-the-64-bit-game-2026-12-29)) | `100` |
| `TextSize=125` or `150` | Larger conversations, messages, tooltips, item texts, journal, and text over heads. Lists, buttons and the settings pages stay | `100` |

## New in round 22: switches, comfort and picture

`Mipmaps`, `ContinueButton` and `MapNotes` are on by default (owner, 2026-12-31); the others are off until chosen. Everything is in the game's settings (`F10`) and acts without a restart, except the graphics card.

**On the Display page, under "Graphics style"** (`summonerfix.ini`, `[Display]`):

| Setting | What it does | As the original |
|---|---|---|
| Graphics style | sets the six picture settings below it together: Original, Recommended (the standard values) or Everything. It says "Own" when you chose your own mixture | Original |
| `CompareKey=` a key | while you hold it in play you see the original look; let go and yours is back | `none` |
| `Mipmaps=1` | twigs, rails and patterns of clothes flicker a little less in the distance. A small effect | `0` |
| `Glow=1` | Vulkan only. Fire, spells and lamps shine softly into the picture around them. Light that is only painted on a wall does not | `0` |
| `GraphicsCard=` a name | Vulkan only. Which card draws the game, on a computer with two; `Automatic` takes the separate one. Needs a restart | `Automatic` |

**On the pages Game and Controls** (`[Game]`):

| Setting | What it does | As the original |
|---|---|---|
| `HealthBars=Hurt` or `All` | health bars over everyone who is hurt, or over everyone: red for enemies, green for your side. Bosses get one only in a fight | `Original` (under the mouse) |
| `EnemyInfo=1` | a box with the name, level, health and running effects of the enemy under the mouse or the one you attack. Numbers stay the business of the Assess skill | `0` |
| `ContinueButton=1` | "Continue" (key C) in the main menu loads the newest saved game that is not damaged, also a quicksave or autosave | `0` |
| `HistoryKey=` a key | a page with what was said since you started or loaded the game, in play and during a conversation. It keeps lines only while a key is set, and nothing of it goes into a save | `none` |
| `MapNotes=1` | the map names exits you know and traders you have found, and shows the text of all your notes | `0` |
| `PhotoKey=` a key | time stands still, the interface is hidden and the camera flies up to 20 m from your hero. Enter saves a picture into `photos\`, with Vulkan Shift+Enter one of twice the size. The game goes on as if nothing had happened | `none` |

**Notes on the map are in the original too:** hold Ctrl and click on the map, type up to 31 letters, press Enter. A click on a note's text opens it again, Delete removes it. They are part of the save (at most 32 on one map, 128 in all). The original never tells the player;
`MapNotes=1` adds a line that does.

**Repaired from round 21:** `PixelLight` draws no hard edge on sword blades any more, and `AmbientShade` no longer darkens glowing plants, lamps and crystals.

**Known weaknesses:** health bars overlap in dense crowds; many notes close together hide the map; at `TextSize=150` a long save name under "Continue" is cut; in the photo mode rooms have no ceiling and rooms of other floors are missing, because the levels were built for a camera above.
Speech over people's heads and in cutscenes is not in the history.

## New in round 23: the encyclopedia

A book in the game that fills with what your party hears, does and sees (the owner's idea, 2026-12-31). Four parts: **Quests**, **People**, **Places** and **Lore**. An entry gathers everything you were told about one subject, whoever said it, with links to the others.
Type to search all four parts at once; the search finds words from their start.
It is **on by default** (owner, 2027-01-01), because it only remembers what is said while it is on. `Encyclopedia=0`, or the switch in the settings (`F10`, Game), turns it off.

| Setting (`[Game]`) | What it does | As the original |
|---|---|---|
| `Encyclopedia=1` | a button on the journal's title line opens the book. What people say is remembered in your save from then on | `0` |
| `EncyclopediaKey=` a key | opens it in play and during a conversation. On the settings' Controls page | `none` |
| `QuestHints=0` | takes the hints out of the book. They are in by default, but each stays hidden until you ask for it | `0` |

- **Hints:** open quests have up to three steps: the direction, then the person or place, then what to do. "Where next" does the same for the main story. They follow what has really happened (events, things carried, places, talks), not the journal's text, which can stay behind when a talk was skipped.
  The hints are our own words; everything else in the book is the game's own text, read from your game files while you play.
- **Older saves** show what can be worked out for certain: open and finished quests, places, and the talks the story cannot go on without. Other talks from before are missing, because the original does not save them.
- **Saves** still load in the original and in every other build. With `Encyclopedia=0` a save is the same byte for byte ([what is stored](sum-exe/savegame.md)).

**Known weaknesses:** conversations held while the setting is off are not remembered. Side quests 24, 25 and the first step of 63 (numbers of the game's table) have a talk as their only sign, so their hint can lag in an older save. Three quests that nothing in the game starts (20, 26, 74) have no hints. Checked with the English game only; the book's own words are English in every version.
The hints of the main story were compared with 44 saves along the story; those of the side quests were checked against the game's tables and scripts, not played.

## Off unless you turn them on

These change how the game feels, or the designers' intent is not known, so the original is kept unless you set the key to 1 in `summonerfix.ini`.

| Bug | Key | What it does |
|---|---|---|
| G15 | `[Fixes] DamageDice` | Damage spells roll 1 to 6 on a six-sided die, not 0 to 5, so they hit harder |
| K30 | `[Fixes] BossHeight` | Health bars, damage numbers and speech of tall bosses sit at their real height |
| K63 | `[Fixes] ClickRadius` | A click picks a character only within its own radius |
| K272 | `[Fixes] ShadowSizes` | Each character's round shadow gets its own size |
| K261 | `[Experimental] LevelReverb` | Each level's own echo settings are read from the game's archives |

## Does not apply here

`MovieSurfaceFormat` is a Direct3D fix, and this game has no Direct3D renderer.
