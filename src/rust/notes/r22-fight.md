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
