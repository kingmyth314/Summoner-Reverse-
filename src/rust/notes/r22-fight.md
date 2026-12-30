# Round 22, lane fight: health bars and a box about the enemy (2026-12-30)

`[Game] HealthBars` = `Original` (default), `Hurt`, `All`; `[Game] EnemyInfo` = 0 (default), 1. Both are read once a second, so a change acts at once. Off = these two defaults.

## Step 0: what does the game show now?

**One bar** (Observed in the code: `levelrender_draw_health_bars`, `draw_character`, `world_mouse_frame`, `pick_test_character`). It is drawn over the character under the mouse
(`world_hover_object`), 32 x 5 units in every resolution, red on dark red, if all of this holds:

- a creature (type 5) that is not on team 0, a member of the party or a summon (7), or a boss (9); never townspeople (4), never a dead one;
- drawn in this frame, at most 50 units away and 4 higher or lower than the leader; no cutscene.

**Walls** (Observed in the code): the cursor's line ends at the first solid object, so nobody behind a wall has a bar. Walls that fade before the camera do not count.

**What the cursor leaves out:** somebody still being summoned, and mounts. It turns red (attack) over types 5 and 9 on teams 2 and 3.

**Texts for effects:** `strings.tbl` has the words that fly up ("+Poison", 326 to 337) for 12 of the 18 effects. There are no pictures. Light, invisible, wall of fire, blizzard, ice coffin and dark wall have no word.

**What the game keeps from the player:** the Assess skill opens a window with name, level, hit points as numbers, damage, protection, magic resistance and resistances (`assess_format_info`).

## Decisions

**Who has a bar** (`has_bar`, tested without the game). `Hurt`: every wounded enemy, member of the party and summon in the picture. `All`: the unhurt ones too. The one under the
mouse has its bar also with `Hurt`, as in the original. Limits as in the original: drawn in this frame, at most 50 units away and 4 higher or lower than the leader, no cutscene.

- **Nobody the player should not notice:** no bar and no box for the invisible, for those who hide or sneak, fade (less than half opaque), are dead, dying or hidden by a script, and for mounts.
- **Bosses** (type 9) only once the game is in combat or the boss is wounded. Many bosses are townspeople (type 4) to the game until their fight begins, and those never have one.
- **Friends of the story** (creatures on team 0) have none, as in the original. In the battle mode the own army has.
- **Colours:** the original's reds for enemies, green for the own side. The green is also clearly brighter, for those who cannot tell the two apart. A black line around each.

**Where:** just above the head's bone. The original's bar stands 0.75 above the full height at the character's *position*. The
camera looks down at a slant and fighters lunge, so that bar was 56 pixels beside and 66 above its owner in the test (1366 x 768). One bar can bear that, twenty cannot. With `Hurt` and
`All` the one under the mouse is therefore drawn by the new code and the original's left out; with `Original` nothing changes.

**The box** shows name, level, health as a bar, and the running effects with their time. It leaves out what the Assess skill is for: hit points as numbers, damage, protection,
magic resistance and resistances. The level is the one thing it gives away of Assess' list, because the plan asks for it.

- Effects have the game's own words where it has them ("+Poison" without its sign), and an English word for the six without one.
- An effect an item or a script holds has no time. Neither has one of the three walls (fire, blizzard, dark): the game gives 100 s when somebody steps in and ends it when they
  step out, so its clock says nothing.
- Place: top left, under the message line and the fast mode's sign. It goes to the right while somebody speaks there, and is not drawn when both sides are taken.
- Not drawn with a screen, the settings, a message box, a tutorial, a result, a cutscene, the world map or the editor.

**Walls:** the line from the camera to 0.6 and to 0.95 of the height, by the test the cursor uses. Each character is looked at again every eighth frame, in turns.

**Maybe a fault of the original** (Inferred from the code, not shown in the game): `character_draw_overhead_bitmap` (0x481680's unit), which hangs the chain marker over a head, turns the head
bone's place with `rotate`, while `get_bone_world_transform` uses `unrotate`. The same mistake here first put the bars up to 60 pixels beside their owners. The marker is left as it is.

## The code

`src/rust/pathfinding/src/fight_info.rs`: the rules and the layout without the game (six tests in `fight_info_tests.rs`), and `game` with `draw_bars` (called at the end of
`levelrender_render_scene`), `replaces` (is the original's hover bar left out?) and `draw_box` (called in `interface_draw`, under the HUD). `skirmish::shows_result` is new.
Scenario: `tools/repro/fight-info.txt`.

## Evidence (all Observed, 2026-12-30)

- **Off = the base.** The base exe is the build of 5e29dc31, whose code is that of 77955024. `fight-info` with the cursor on an enemy (1,500 frames) and `gametarget-mouse` (2,400): state, OpenGL calls, 2D
  calls, pictures and opened files identical. (One earlier run had one more texture deletion in frame 1, from the main menu before the load; a second run had not.)
- **On = the same fight.** State traces identical with `All` and the box on against off: both scenarios, and the effects scenario at 640 x 480 with `TextSize=150` and at 1366 x 768 with `TextSize=150` and
  `InterfaceScale=133`.
- **Looked at:** 640 x 480, 1024 x 768, 1366 x 768; 26 and about 50 fighters; effects with their times; a cutscene (nothing drawn); the inventory (nothing); a boss in combat (Undead Rider: bar and box);
  the Iron Golem before its fight (none); an enemy made invisible (none); enemies behind a pillar in Iona (none); the settings page; both keys changed in the file during a battle, on and off again.
- **Mouse:** in a battle, button messages posted to the window made the leader attack, and the box showed that enemy. The game reads the cursor's place from Windows, so the place came from the agent's cursor.
- **Planted faults, all caught and taken out:** walls ignored (Iona: three bars on the pillar), a random number taken while drawing (state trace, frame 2), a point drawn with both keys off (1,500 of
  1,501 frames), a fading enemy noticed, an empty bar for somebody nearly dead, minutes without their zero (one unit test each).
- The tests also found a real one: a full line cut "Slow 12 s" to "Slow 1...". Now a whole effect is left out.

- **Vulkan:** 0 validation messages and the same state trace plain, with `Antialiasing=4`, `RenderScale` 0.5 and 2; an earlier exe also in a window resized twice during a battle.
- **Cost:** 60 fighters, OpenGL, no VSync, Intel Arc 140V: 2.98 ms a frame off, 3.16 with `All`, 3.18 with the box too (500 frames in ten blocks, the best of six runs for each block, because other builds ran beside it).

## Weak points

- In a dense crowd bars cover each other, and the bars of far fighters stand close together. The box covers fighters in the top left corner, most of all at 640 x 480 with `TextSize=150`.
- Bars are 32 x 5 units at every size, as in the original: small on a large screen without `InterfaceScale`.
- After the party's death the bars stay behind the words "Game over".

## Not checked

- The box beside somebody's speech and over the chain message: only the unit tests, no picture. 21:9 was not looked at.
- A fading or sneaking enemy in the game: only the unit tests.
