# Glow round fire, spells and lamps (`[Display] Glow`)

Round 22, idea 16, 2026-12-30. `Glow=0` (default) is the original picture; `Glow=1` puts a soft light round what gives light. **Vulkan only.**
Only the picture changes: no data of the game is written. Code: `src/rust/pathfinding/src/glow.rs`, `glow/math.rs` (numbers, tested),
`glow/vk.rs`, shaders `shaders/glow*`.

## Step 0: what is a source of light?

Brightness cannot tell it: snow, marble and a white shirt are as bright as a flame. How the game *draws* a thing can.

- **Observed** (source and a trace of the textures): fire, spell and particle effects are drawn with a blend that only adds
  (`SRC_ALPHA, ONE` or `ONE, ONE`) through `tmapper`. Seen: `FireSmall01`, `firesmall03`, `FlareBlue02`, `PurpleHaze01`, `LightCorona01`,
  `glow04/05`, `StreakYel01`, `Ice01` and others.
- **Observed**: the same blend is also used by things that are no light: snowflakes (`snow_render`), sky nodes, the automap, the
  highlight of a character under the mouse, a moving light's second pass over the level's faces, and the lamps' halo sprites (a glow already).
- So the mark is *additive **and** drawn through `tmapper` between the end of the sky and the start of the snow*. The faces lit by a moving
  light and the highlighted character do not go through `tmapper`; the snow, labels, halos and interface come later; the sky before.
- **Observed**: lamps are opaque, but the game marks them: level objects with flag `8` get the halo sprite. In about 25 saves every such object
  seen was a `Lightshade.tga` lantern or a `ks-diamond.tga` crystal (Khosani stronghold). These objects are taken too, and count double because
  the crystals are dark.
- A threshold on the summed light (0.35 to 0.9 of a full channel) then drops faint haze: `Cloud.tga` (at most 3 of 255), `BlackFirePart2`.

**What does not glow**: light painted into ordinary textures (the plants of Azha's cave, lit windows, molten rock), and opaque effects.

## How it works

1. `begin` after the sky and the depth clear; until `render`, `tmapper` (`polygon`) and the level's draw list (`lamp`) hand over the
   triangles they draw. At most 56,000 corners a frame.
2. `render`, after the scene's particles and before the snow, the labels, the halos and the interface: the triangles are drawn into a picture of
   their own (RGBA16F, half the scene's size, at most 540 lines) with the game's textures, colours and fog, and tested against the scene's
   depth picture. Then the bright part, at half that size; a narrow and a wide blur (1.1 % and 3.5 % of the view's height, so the look is the same on
   every screen and in the 201x151 thumbnail of a save); then one pass over the scene, "screen" blend: it brightens, never past white.
3. A frame without light does nothing. If something cannot be made, one line in the log and the picture stays as it is.

The depth picture must be readable: `device.rs` makes it so when Glow, AmbientShade or whatever else reads it is on.

**Switching while the game runs**: since the merge with lane look (2026-12-30) as PixelLight and AmbientShade do it: `settings/live.rs` calls `glow::set_live`, then
`device::live_remake`, which makes the depth picture anew. It is one of the settings of the graphics styles, and `CompareKey` hides it (r22-look.md).
(The lane's own `glow::set`, which the evidence below names, went with that.)

## Evidence (all Observed, 2026-12-30, Intel Arc 140V, 1366x768 unless said)

- **Off is the base**: against the exe the lead built before this round, state, GrTrace, GlTrace and picture traces are identical in
  three scenarios (palace fire and Wolong under Vulkan, a snow walk under OpenGL).
- **On changes only the picture**: the state traces of off and on are equal in every pair played (about 40).
- Vulkan validation: 0 messages in 12 scenarios with the final build; also (earlier build of the day) with Antialiasing 0 and 4 times RenderScale 0.5, 1
  and 2, at 640x480, 1024x768, 2300x990 and 2300x1290, in a run that was resized four times, minimised and restored twice, in the inventory, in a
  cutscene and while saving.
- Pictures, off against on: palace fire 30 % of the pixels differ (largest 105); a sunny field with lightning and an explosion 14 % (67); the night
  lamps of Wolong 6 % (68); the blizzard spell 10 % (58); **snow walk 0.03 % (1)**; world map and Azha's cave 0; inventory open 0.
- OpenGL with `Glow=1`: 0 pixels differ.
- A save's thumbnail has the glow (looked at); saves with and without differ in the thumbnail's bytes only.
- `set()` called every 37 frames from both starting values, with Shadows Original and Real: the glow goes and comes.
- Planted faults: every blend taken for light, a wrong fan, no limit of the size, `part` ignored: cargo tests fail. Depth test left out, a covering blend
  taken for light, a lamp not drawn nearer: the pictures differ (the last loses most of the lamp).
- **Cost** on the GPU, by its own time stamps, in the palace fire (up to 2,448 corners): about 0.25 to 0.35 ms a frame; 0.6 ms at 2300x1290 with
  Antialiasing 4, 0.7 ms at RenderScale 2. A frame without light: nothing. The whole frame took about 1 ms longer (2.2 to 3.2 ms), but other builds
  were running, so that number is **not reliable**.

## Weak spots

- The Khosani stronghold's crystal lamps gain very little (largest difference 10), and the braziers of the catacombs almost nothing (4): what
  the game adds there is faint haze and sparks.
- Very large magic (the blackfire in the palace) gets a little whiter in the middle, and a lantern seen close loses some of the drawing on its glass.

## Not checked

- Any GPU but the Intel one; HDR or 10-bit screens; a level with more than 56,000 corners of light (the rest would not glow).
- `set()` with a depth picture made while nothing read it: the call returned true, but the log does not show whether it was remade.
- A quiet machine's frame time.
