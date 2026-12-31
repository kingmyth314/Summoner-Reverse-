# Round 22, lane picture: smaller copies of textures, a soft edge on blades, things that shine by themselves

2026-12-30, branch `r22-picture`, idea 15 of [round22-plan.md](round22-plan.md). **Observed** = read or run, **Inferred** = concluded, not run.

| What | Where | Off |
|---|---|---|
| `[Display] Mipmaps=1`: textures without smaller copies get them, both renderers, at once when saved | `mipmaps.rs`, a few lines in `gl_backend.rs` and `host_vk_draw/tcache.rs` | `0`; `1` is the default since 2026-12-31 |
| the hard light/dark edge on blades with `PixelLight=1` | `shaders/pixel_light.vert`, `.frag` | with `PixelLight=0` (default) nothing |
| plants, lamps, crystals and water keep their brightness with `AmbientShade=1` | `render_scene.rs` (`shines`), `ambient_shade.rs` | with `AmbientShade=0` (default) nothing |

## 1. Mipmaps

### How a mesh texture is known (step 0)

By who loads it (Observed): the renderer sees only a number, but textures of meshes come in at four places, which call `mipmaps::mesh`:
the level's own (`level_load/port.rs`), character and item models (`skeleton.rs`), their alternate skins (`char_records/game.rs`) and the models of
effect files (`vfx_lines.rs`, a material's two layers: shop signs, the sky, the water wheel, but also flames made as models). `rs_bitmaps_reload`'s copy takes the mark
along, a freed entry loses it. Interface, fonts, cursors, movies, lightmaps, the loading screen, particles and glows come in elsewhere and are never marked.
A census of every texture drawn (2026-12-30, a turn of the camera in all 44 playthrough saves) found no level or character draw with an unmarked one.

A marked texture gets the copies when it has one picture only, holds colours (565, 4444, 1555, 888, 8888) and fills its texture (no power of two is
skipped). A texture with copies in its file keeps the file's.

### How the copies are made

- Each from the one before by the mean of 2x2 texels, from the picture in bytes RGBA, so both renderers show the same (Observed: the same number of differing pixels in a
  forest scene under OpenGL and Vulkan, 2450 above 8 levels in both).
- Colour is weighted by alpha: the colour hidden in clear texels gives no dark rim.
- Holes (leaves, fences, hair: some texels clear, less than a quarter in between): the alpha of the small copies gets twice the contrast around the point that keeps the mean alpha
  of the full picture. So a fence covers as much from afar as close up (test: within 1.2 % on every level), and does not fade away. Glass keeps the plain mean.
- `AnisotropicFilter` now works on these textures too: it needs smaller copies.

### What it does to the picture

Observed, Vulkan, 1366x768, AnisotropicFilter=16, all 44 playthrough saves, two frames each, state traces equal in all 44:

- **It is a small effect.** Mostly 0.03 to 4 % of the pixels change, at most 0.5 % by more than 8 levels: large floors and walls bring their own copies. Seen best: the
  bushes of Liangshan (thin twigs are whole lines, not loose dots), crystals and rocks in Khosani, the palace.
- Moving picture, nine consecutive frames of a camera turn. "Back and forth": how much a pixel's brightness goes up and down again within three frames, counted
  where off and on differ by 3 levels or more:

| Scene | such pixels a frame | off | on |
|---|---|---|---|
| Liangshan | 7687 | 10.51 | 9.22 |
| palace | 760 | 9.18 | 7.45 |
| Lenele, arrival | 230 | 19.29 | 17.40 |
| Ikaemos | 1712 | 20.44 | 19.87 |
| Masad | 0 | - | - |

  Over the whole picture the number does not move (7.44 to 7.42 in Liangshan): most of the change from frame to frame is the turn itself and the edges of the polygons, which
  Antialiasing, not this, smooths.
- With RenderScale=2 there is less left to do (126 pixels above 8 instead of 2450), with 0.5 more (11,584).

### Cost

Observed over the 44 saves: 18 to 187 textures a level, 0.1 to 4.2 MB more (mean 1.6 MB), 0 to 12 ms once a level load (mean 4 ms). The log says it: `Mipmaps=1: smaller copies for ...`.

### Checks

- Everything at the original value, against the base exe (77955024): state, pictures (every 20th frame), `GrTrace` and, under OpenGL, `GlTrace` are the same in six scenarios
  under OpenGL and six under Vulkan (a walk in Masad, the inventory, a fire ring, Azha's cave, camera turns in Liangshan and Khosani). An earlier run of an earlier exe had one differing picture in Azha's cave under
  OpenGL; its traces were gone before the frame was looked up. Eight pairs of runs since then (base against base, new against new, base against new) were all equal. The cause is **Unknown**.
- Frame time (Vulkan, Intel Arc 140V, 3 runs each, no frame cap): Khosani 1.995 ms off, 1.998 on; Liangshan 1.21 off, 1.33 on, less than the spread of the runs (0.28).
  Builds of other lanes ran at the same time, so these numbers are **not reliable**; a quiet measurement is still to be done.

- Live: switched on by command at frame 100 against on from the start, and the same for off: 0 pixels differ at three later frames, both renderers. By keys on the settings page
  (F2, Tab, Down, Right, Save): the setting is in use at once. The row fits at 640x480.
- Vulkan validation: 0 messages with Antialiasing=4, RenderScale 0.5 and 2, a 900x700 window, 640x480, 1024x768 and 2560x1080.
- Inventory: only the item models change, no frame, letter or icon.
- Planted and caught by the tests: clear texels' colour counted, the cover not kept, the second row left out, glass treated as holes, a mark not cleared. A planted fault in the last
  copy (one texel) was not caught, because the step did nothing there: it was removed.

## 2. PixelLight: the edge on blades

A blade's two edges have normals to opposite sides. The direction halfway turns from one to the other at once, so the light did too: up to 156 levels between the picture with light per pixel
before and after this change. The first try, a shorter normal in the middle, left a dark band along the lower edge: the original clamps the light at the corners and
then blends, a pixel's own light is clamped after.

Now a character's or item's corner carries the original's light at that corner along (`v_color`, unused before). Where the corners' normals disagree (their mean is shorter than 0.9) the pixel
goes over to it, and below 0.5 it has the corners' light alone, as the original. Corners up to 50 degrees apart keep the pixel's own light, and so do level faces.

Observed, against the base exe with `PixelLight=1`: in the sword scene the largest difference to the original's light per corner fell from 155 to 39. In nine frames of five scenes 0.05 to 0.84 % of
the pixels changed, on characters and items only; people look the same. The check mode (`[Debug] PixelLight=1`) gives 0 differing pixels.

## 3. AmbientShade: what shines by itself

r21-shadows.md says the glowing plants of Azha's cave are painted on the rock. **That was wrong** (Observed): they are level objects of their own (`wc-LICHEN-1`, `wc-plant01a`), laid over it. And the
game marks them: flag 1 of a level object means its corners are fully bright and no light is added (`draw_lobj` skips the lights for it). In Azha's cave and the 44 playthrough saves
the drawn objects with the flag are: lichen, plants and water of the Wolong caverns, lamp shades and a lamp (Lenele, the palace, Eleh, Wolong, the temples), the crystals of the Khosani
stronghold, one lava rock, one door of the palace and one black face in the laboratory.

With the setting on, these objects are drawn right after the shading pass instead of before it, still before the shadows. So they do not get darker, and cast no shading themselves (a
lichen lying a little above the rock gave hard patches before).

Observed, Azha's cave, 1490 glowing pixels, mean brightness: 107.5 without the setting, 99.8 with it before, 104.6 now. What is left is the blue ring under the hero, which counts as part of the ground and is shaded with it; the plants are
unchanged. Validation: 0 messages, with Antialiasing=4 and RenderScale=0.5 too. Together with `Shadows=Real` tested on the
Wolong docks (also RenderScale=2): only the lamps differ from the base exe, the shadows are the same, 0 messages.

Not recognised: glow painted into a lit texture, if there is any (none was seen).
