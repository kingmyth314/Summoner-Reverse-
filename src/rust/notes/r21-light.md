# Light per pixel (`[Display] PixelLight`), round 21

2026-12-29. Vulkan only, default 0 (the original's light per vertex). `PixelLight=1` works the game's own lights (ambient, point, spot, range,
falloff) out for every pixel, on characters, items and level faces.

## Step 0: the questions

Answered from the code and from captures of the base exe (palace, sewer, forest at night; walls of fire, a golem's spell) before the drawing was
written; this text was written down after the first build.

**Where does light per vertex show?** (Observed)
- On floors, not on characters. Where a light's range is smaller than a face, the light between the corners is lost: under the golem's spell in the sewer
  the floor is up to 70 levels darker than its light says, and the picture's mean is 69 instead of 78.
- On faces cut by the screen's edge. The original lights the face's corners, then interpolates to the new corners in space, then the card interpolates in
  the picture, so a floor's light changes by up to 50 levels depending on where the screen cuts it. It moves as the camera turns.
- On characters it is small: the meshes are fine (0.1 to 0.3 % of the pixels differ by more than 8 levels). Largest on weapons, shoulders, faces close up.

**Which draws carry which lights?**
- Characters and items (`scene_mesh.rs`): the nearest 2, 4 or 6 (the option "Character lighting"), 10 in the 3D views, plus ambient. In the mesh's instance space.
- Level objects (`scene_level.rs`): only attached (moving) lights, up to 16, in the object's space. The level's own lights are baked into `vertex_rgb` or the
  lightmap and are not touched. An object without an attached light is drawn as before, by the same calls.
- Not covered, still per vertex: decals (blood) and effect meshes, which are shaded through `tmapper`.
- No level of the game has a light that projects a picture (docs/sum-exe/effects.md, K263). A character near such a light keeps the light per vertex.

**Can a shader give the same colour?** Yes (Observed). `[Debug] PixelLight=1` with `[Display] PixelLight=1` evaluates the shader's light at the vertices. Against the
original at 10 frames of three scenes, with the cut faces left out of both runs (a temporary build): at most 21 of 1,049,088 pixels differ, each by 1 level.
With the cut faces the level differs by up to 50 levels, for the reason above: the check mode lights the new corners, the original interpolates.

**Order of clamping.** Character: ambient plus all lights, then clamp to 0..1, then bytes, then the grey picture's tint. Level: each light's channel capped
at 1, the sum capped at 1, bytes, added to the vertex colour, capped. The shaders keep that order; bytes are cut only in the check mode (bands per pixel otherwise).

**What more does a frame need?** The place and normal of each vertex, and the lights. See below.

## How it works

- `host_vk_draw/light_pure.rs`: the block of a draw, which faces a light can reach, where a new corner lies in its triangle. Unit tests.
- `host_vk_draw/pixel_light.rs`: the setting, vertex (52 bytes), layout, pipelines, descriptor sets. If any of it fails, one line in the log and the original's light.
- `shaders/pixel_light.vert`, `.frag`, `light_block.glsl`. `gr.vert`, `gr.frag` and the 48-byte vertex are as they were.
- `draw::draw_with` is `draw` with a vertex size and a block; `draw` calls it with 48 and none.
- Positions come to the card already projected (`w` = 1), so place and normal go along times 1/z and the fragment shader divides. The normal is made as long
  as the corners' normals between them, not blindly 1: the original does not normalise the level's.
- Cut faces: a new corner's place and normal come from its weights in the triangle in view space (`weights`, `blend`).
- Several passes over one face must meet at the same depth, so all passes of a lit object use the new vertex shader (`Kind::Plain`: no light), also the
  environment pass and the pass of texture and lightmap.
- The additive pass over a lightmap is drawn when a light's range touches a face's box, not only when it reaches a corner.
- A level object in the grey picture (`tint_enabled`) keeps the old path: the original leaves the lights out there.

### The light block, for shadows (stage 2)

Set 1, binding 0, a storage buffer visible to both stages: **the frame's vertex ring itself**, as `vec4[]`. Each lit draw writes its block behind its vertices and
passes its index as `firstInstance` (`gl_InstanceIndex`; flat `v_block` in the fragment shader). The ring gets the storage usage only when the setting is on.

| vec4 | contents |
|---|---|
| 0 | ambient; w (bits): kind, number of lights << 8, check mode << 16 |
| 1 | tint, 1 if on |
| 2-4 | object space to world space, three rows (x, y, z, translation) |
| 5 + 4i | light i: position (object space), inner radius |
| 6 + 4i | colour times intensity, outer radius (1e18 / 2e18: no range) |
| 7 + 4i | spot direction (target to light), 1 = spot |
| 8 + 4i | cos_a, cos_b, **shadow number (-1 now; nothing reads it)**, 0 |

A shadow map needs: the number set in `Block::push`; the world place `dot(row, vec4(place, 1))` in the fragment shader; a factor on `lit * colour.rgb` (character) and
on the term in `level_light`. The map itself can be a third binding of set 1 or a set 2; set 0 and the push constants (56 bytes) are shared with `gr` and stay.

## Results (Observed, 2026-12-29, Intel Arc 140V)

- **Off is the base.** Against the base commit's exe, eight scenarios (walls of fire with and without lightmaps, the grey picture, a walk with lightmaps, Iona's waves,
  Titus with spot lights, the sewer, the forest): every compared frame's picture identical, state traces equal.
- **On changes no state.** State traces equal in every pair below.
- **Check mode** (`[Debug] PixelLight=1`, light at the vertices): characters, items, inventory, shop, cutscenes, waves, spot lights, a sneaking (half transparent) hero, spells:
  at most 22 pixels differ, each by 1 level, except where a cut level face is lit (above).
- **Validation layer:** 0 messages in every run, also with `Antialiasing=4`, `RenderScale` 0.5 and 2, a 900x700 window, `GameWidth`x`GameHeight` 640x480, 1024x768 and 2560x1080.
- **Mean brightness** (0-255, above the HUD, off / on): palace 104.2 / 104.1, forest 37.7 / 37.7, Iona 52.4 / 52.4, Titus 27.4 / 27.6, laboratory 46.2 / 47.4. Under the golem's
  spell in the sewer 69.0 / 78.3: the floor gets the light its corners missed.
- **OpenGL:** the key does nothing; pictures identical.
- **Frame time** (2560x1440 window, no cap, VSync off, 3 runs each, other agents' games running beside it): sewer with the golem's spell 4.6 ms off (4.2 to 5.2), 6.9 ms on
  (5.8 to 7.5). Palace with two walls of fire 3.5 and 3.9 ms, within the spread, and a shader compiler ran meanwhile: not reliable. To be measured again on a quiet machine.
- **Planted faults:** one per unit test, each test failed. In the check mode, 0.70 for the level light's 0.75: 234,189 pixels differ instead of 126,507 (palace, frame 400).
- **Weakness:** a sword blade's corners have normals to opposite sides, so per pixel it gets a light and a dark side with a clear edge (up to 156 levels on a few pixels).
- Not proven: the save screen's small picture (the one looked at is probably the test save's own). A change of the number of samples while the game runs was not tried.

### The bones' translation in the normals

The original adds each bone's translation to the skinned normal (`scene_mesh.rs`). A temporary build without it: people hardly change (inventory: 2 % of the pixels by more than
8 levels), but Titus gets much darker underneath, and so does his whole scene. It is the right light by the book and not the game's look; nothing was changed. If it is ever
wanted, it needs its own key.

### The additive pass's colour (D5804)

With lightmaps on, the original takes the light's red for all three parts on a whole triangle, and the real colours on a cut one, so a purple light is grey in the middle of the screen and
purple at its edge. Kept as it is (`GREY`). With lightmaps off (the plain path) the colours are right.
