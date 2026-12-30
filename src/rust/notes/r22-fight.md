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

**Where:** just above the head's bone, the same point the game's own marker over a head uses. The original's bar stands 0.75 above the full height at the character's *position*. The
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
