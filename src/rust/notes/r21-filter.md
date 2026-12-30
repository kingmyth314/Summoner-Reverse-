# Round 21: `[Display] AnisotropicFilter` (2026-12-29)

Floors and walls seen at a slant stay sharp into the distance. 0 = off (the original look), 2, 4, 8, 16 (the default since 2026-12-30); another number is lowered to the
next of these, and the driver's largest value is the limit. Without the OpenGL extension or the Vulkan feature it stays off and the log says so.

## Where

| File | What |
|---|---|
| `texture_filter.rs` | the levels, the cap, which OpenGL texture needs a call (`GlTextures`), the setting as read or changed in play |
| `gl_backend.rs` | the call: when a texture object is first bound, after a change of the setting, and where the wrap mode is set |
| `host_vk_device/device.rs` | the device feature, enabled only when the setting is on |
| `host_vk_draw/draw.rs` | the repeating sampler (0); the clamping ones (1, 2) stay plain |
| `settings/table.rs`, `settings/live.rs` | the row on the Display page ("Sharper slanted surfaces"); live under OpenGL, restart under Vulkan |

Under OpenGL the wrap mode alone is not enough: the level's faces bind their textures without setting it again, so the first version left the ground
unfiltered (found by comparing the two renderers' pictures).

## Step 0: which draws

**Observed** (2026-12-29, every texture draw of 48 levels, a walk with lightmaps, fire in the palace, the inventory):

- Interface, fonts, HUD: no mipmaps, drawn 1:1 or enlarged evenly. They repeat, so they share the filter, but it has nothing to do there: the HUD is
  the same pixel for pixel. Movies are clamped: plain.
- Clamped textures (fire, smoke, glows, snow) have no mipmaps: plain.
- Everything with mipmaps is the world and the characters, and repeats: filtered. The figure and items of the inventory are 3D models: filtered.
- Lightmaps (off by default) repeat, so they get the filter in both renderers. They are mostly enlarged. **Inferred**: no visible effect; a Vulkan
  exception would need another sampler in `gr.frag`.

Live or restart: OpenGL sets it per texture, so a change applies at Save. Vulkan has its samplers fixed in the descriptor layout, and the device
feature is asked for only when the setting is on, so that off creates the device as before: restart.
*Since round 22 (2026-12-30) it is live under Vulkan too: `r22-look.md`.*

## Checks

**Observed**, 2026-12-29, Intel Arc 140V:

- Off against the base commit: same state, pictures, renderer calls and OpenGL calls in `walk-masad`, `writer-inv-basic`,
  `writer-fxs-shadows-fire-v2`, `game-lightmaps-walk`; the first and third under Vulkan too (state, pictures, renderer calls). `bitmaps-console`:
  one `delete` call more or less in frame 1; the base differs from itself in the same way between runs.
  That off creates the Vulkan device and samplers with the same values as before is read from the code, not traced.
- On (16) against off: same state trace in every run (levels48 to frame 14080, inventory, resized windows). Validation: 0 messages, also with
  `Antialiasing=4`, `RenderScale` 0.5 and 2, and a window resized in play.
- The two renderers' pictures agree with the filter on as closely as with it off (6 levels).
- `applysetting` under OpenGL: 0, 16, 4 and 0 in one run give, frame by frame, the pictures of runs with these values fixed.
- The settings page by posted keys and a click on Save, at 1280x720: applies at once under OpenGL, asks for a restart under Vulkan. The row fits at 640x480.
- `settings-keys` and `settings-mouse` show other pictures on the Display page than the base (one more row); their state traces are the same.
- Planted faults, both caught: a call made while off (GlTrace), the sampler without the device feature (validation).
- Frame time in Liangshan at 1366x768, medians of 3 runs each, off and on (16), no build running: Vulkan 1.45 and 2.02 ms, OpenGL 1.35 and
  1.20 ms, Vulkan with `RenderScale=2` and `Antialiasing=4` 9.78 and 9.60 ms. No cost shows above the spread, but the spread was wide (2.6, 2.7 and
  1.5 ms), because other games were running at the time: a cost of some tenths of a millisecond would not have been seen. To be measured again on
  a quiet machine with `tools/frame-time.mjs`.

**Unknown**: other makers' graphics chips; a driver without the extension (only the unit tests play that).

## Textures without mipmaps

**Observed**: 636 of 1350 mesh textures in the 48 levels have no mipmaps (the game reads them from `NAME-mipN.tga` or the level's texture file), and
most are drawn smaller than they are. In the palace a floor line one texel wide breaks into dots; at `RenderScale=2` it is whole, and this
filter does not mend it. **Inferred**: such lines flicker as the camera moves (still pictures compared, not a moving one).

What a cure would take (not built): both renderers already fill in the missing smaller levels for a texture with two or more
(`gl_build_mipmaps`); a setting could do it for those with one. It must leave out the interface, fonts and movies, which are not marked as such when the
texture is made (**Inferred**: by where they are loaded, or on the first draw as a mesh), keep the holes of leaves and fences from fading in the small levels, and costs a third
more memory for these textures. It changes the look, so it needs its own key.
