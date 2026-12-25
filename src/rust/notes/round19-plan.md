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

## Not decided by the owner yet
Which of the other ideas (comfort features, sharper ground and walls, mod folders, undo in the editor) join this round.
