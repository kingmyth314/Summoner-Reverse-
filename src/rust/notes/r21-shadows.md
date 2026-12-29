# Round 21, shadows: `[Display] Shadows` = `Original` | `Off` | `Real`

Agent *shadows*, 2026-12-29. Claims are **Observed** (read in the source or run), **Inferred** or **Unknown**.

## Step 0: the answer, written before building (2026-12-29)

### How the original's round shadows work (Observed, source)

- `render_scene.rs` builds three draw lists: *attach* (ordinary level objects, weapons, items), *opaque* (level objects with flag 0x10, characters
  whose instance alpha is 0xff) and *sort* (level objects that fade, transparent things, characters that fade).
- `shadows_draw_characters` walks *opaque* and *sort*: a character of type 4, 5 or 7, at most 20 units away, whose mesh is not in the no-shadow list gets a
  record (`shadow_record_add`, 16 at most): a projector 2 units above the root bone, looking straight down, near 1, far 5, `Shadow01.tga`.
- While the level objects are drawn, `shadow_collect_for_lobj` marks their faces inside the projector's six planes (7 objects at most, K250).
- `shadows_render`, after *attach* and *opaque* and before *sort*, clips each marked face to the planes, moves it 0.07 towards the viewer and draws it
  with `gr_mode_shadow`; the alpha falls with the depth below the projector. There is no occlusion test: every marked face gets the shadow.
- K272: the sizes per character of `shadows.tbl` are read and not used (`[Fixes] ShadowSizes=1` uses them). `Original` leaves that as it is.

### The light a character stands in

- `lights.rs` keeps up to 400 lights: point (type 2) and spot (3), static ones made at level load from the `.s3d` records, and dynamic ones of spells
  (bit 15). There is no directional light (Observed). Records without flag 2 get a range of 20000 (Observed), so they do not get weaker with
  distance: these stand in for the sun (Inferred). The lightmaps are baked and carry no direction.
- Direction chosen: the sum over the enabled static lights of the unit vector to the light times the square of its brightness at the character (the
  game's own formula, without the normal), plus a small constant part from above, so it has no jump when two lights swap places; then the
  elevation is held at 40 degrees or more (no endless shadows) and the result blended over time per character. Dynamic lights are left out: they flicker.
- The list is only read. `lights_select_nearest` is not called: it writes the selection, the sort keys and the counters.

### Which way: (a) onto the level's faces, or (b) a screen pass from the depth picture

| | (a) faces, as the blobs | (b) screen pass |
|---|---|---|
| through floors | every face in the volume, unless a depth limit cuts it | the same limit; only surfaces the player sees cost anything |
| through walls | the wall's back and the floor behind it are marked too | the same; surfaces turned away from the light are left out with the normal from the depth |
| anti-aliasing | works by itself | the depth has several samples: the pass runs per sample |
| render scale | works by itself | the pass uses the target's pixels |
| characters on characters | no: characters have no faces in the lists | yes: they are in the depth by then |
| transparent faces | would have to be left out | drawn later (*sort*), so untouched |
| z-fighting | needs the 0.07 offset and shows it on steps | none |
| 20 characters | 7 objects and 16 records at most, all on the CPU; a slanted, longer volume marks many more faces | one box per character, the GPU's work only |
| writes to game data | the marks and records | none |

**(b) is built.** The depth holds `(1 - z') / 2` with `z' = gr_depth_scale * Gr_3d_zmult / z` (`pure::vertex_depth`, `gr.vert`), so
the view's z and the world position follow from it (Observed, source). With 24 bits and a far plane of 200, one step at 20 units is about 1 cm (Inferred).

### Design

- One tile of a shadow atlas per character, each with its own light direction, fitted to the character. It stores the **farthest** surface from the light,
  not the nearest: a point is in shadow only when it lies behind the whole character. So a character never darkens itself and there is no acne.
- The skinned vertices come from one hook in `scene_mesh.rs`. A character in the *sort* list is skinned after the pass: its vertices of the frame before are used.
- The pass draws each character's box and multiplies what is there (blend `ONE, SRC_ALPHA`), adding the fog's part back, so far shadows fade into the fog.
- Where shadows of several characters overlap only the strongest counts.

## As built (2026-12-29)

| File | What |
|---|---|
| `src/real_shadows.rs` | the setting (read once), a frame's meshes and characters, the choice of the 24 nearest |
| `src/real_shadows/math.rs` | the light's direction and darkness, camera, tile and box of a character; pure, with cargo tests |
| `src/real_shadows/light.rs` | the read-only walk over the light list; the direction per character, blended with a pace of 0.6 s |
| `src/real_shadows/vk.rs` | atlas (3072x2048, D16, 6x4 tiles of 512), two pipelines, buffers per frame in flight, the two passes |
| `shaders/shadow_*` | `shadow_map.vert`; `shadow_box.vert`; `shadow_receive*.frag` (one sample, multisampled) |

Changes in shared files: `scene_mesh.rs` one call after the first `mesh_draw` (`real_shadows::mesh`); `render_scene.rs` `drawing(c)` / `drawing(null)` around the
two mesh draws; `scene_effects.rs` in the list clear, `shadows_draw_characters` and `shadows_render`; `device.rs` (only when `Shadows=Real`: the depth
picture gets `SAMPLED`, its format must allow that, `sampleRateShading` is enabled; `close` and `frame_done` calls); `host_vk_draw.rs` `active()` and `state()`.

- **Descriptor sets:** the passes have a pipeline layout of their own: set 0 with bindings 0 to 3 (atlas, depth, sampler, storage buffer), 48 bytes of push constants
  (vertex). The game's sets 0 and 1 are not touched, so set 1 binding 0 of the light block (r21-light) is free of it. `vk_draw_frame_start` binds the game's state again.
- Softness: 12 taps look for what stands between the point and the light, 32 gathers over a disc that grows with that distance. Under Antialiasing
  each sample takes its share of the taps with its own turn, and the resolve puts them together.
- The normal comes from the depth: on one surface z' is linear across the screen, so on each axis the side whose two next pixels point at this pixel's z' is
  the same surface. Before that (nearest neighbour only) ground pixels beside a boot had a bright rim (Observed).
- A shadow fades from 0.25 to 0.7 of the character's height below its lowest point (at least 0.6 and 1.8 units), so the storey below stays clean.
- If something cannot be made, one line goes to the log and the round shadows stay.
- Where no light reaches, the light comes from nearly above; darkness 0.35 to 0.65 by the lights' share against the ambient light.

## Evidence (Observed, 2026-12-29, Intel Arc 140V)

- **`Original` is the base.** The base exe (aaf747be) against this one: state, `GrTrace`, `GlTrace` and pictures every 30 frames identical, file for file:
  OpenGL `writer-cutscenes-palace`, `writer-motion-stairs-iona`; Vulkan `writer-cutscenes-palace`, `conversation-merden`, a 26-character battle.
- **`Real` under OpenGL** = `Original`: 0 pixels differ. **`Off`**: only the round shadows are gone, in both renderers.
- **`Real` does not touch the game:** the state traces are equal in every pair (about 30 runs).
- **Validation: 0 messages** with Antialiasing 0, 4 and 8, RenderScale 0.5 and 2 (with 4 samples), 640x480, 1024x768, 1366x768, 2300x990, a level
  change with a crowd, four window sizes one after another, minimised and restored.
- Looked at: Masad, Lenele, Iona (two storeys, stairs), the palace, Wolong, the Khosani lab, Liangshan, Eleh, Ikaemos, the Fire Salamanka (large), a cutscene, a conversation. The
  inventory's model has no shadow (0 pixels differ). An invisible hero casts none, the one beside him does.
- By mouse in the settings page: Real chosen, saved, the restart offered.
- Cargo tests: 12 of this module. Planted and caught: a turned corner in `shadow_box.vert`, a jump in the light's weight, a fade reaching the storey
  below. The box test found a real fault: the near sides were drawn, and with the viewer inside a box (conversations) the shadow was lost.

## Cost (Observed, 2026-12-29, Intel Arc 140V)

Frame time, no cap, VSync off, 3 runs each, 1366x768 (other lanes' games were running; both differences are within the spread of the runs, and a build was
seen beside the palace's runs):

| Scene | Original | Real |
|---|---|---|
| palace, 9 to 10 casters | 1.31 ms (1.27 to 1.45) | 1.43 ms (1.32 to 1.47) |
| battle with 26 characters, 11 to 14 casters | 2.07 ms (1.96 to 2.14) | 2.31 ms (2.10 to 2.35) |

GPU timestamps around the two passes (a temporary build; means of 300 frames), final shaders. They are larger than the frame's difference, perhaps because the GPU clocks down
in the short runs (Unknown), so read them against each other:

| Setup | tiles | picture |
|---|---|---|
| palace, 2300x1290 | 0.15 ms | 0.5 ms |
| palace, 2300x1290, Antialiasing 4 | 0.17 ms | 0.9 ms |
| palace, 1366x768, RenderScale 2, Antialiasing 4 | 0.1 ms | 2.9 to 3.5 ms |
| battle, 1366x768 | 0.2 ms | 1.6 to 1.9 ms |
| battle, 2300x1290, Antialiasing 4 | 0.2 ms | 3.2 ms |
| ambient occlusion trial, per sample: 2300x1290 | | 2.8 ms |
| the same with Antialiasing 4 | | 8.5 ms |
| the same, 1366x768, RenderScale 2, Antialiasing 4 | | 82 ms |

## Known weaknesses

- At the palace's balustrade the shadow climbs the wall and the lower floor behind it stays clean (Observed). A thin wall with ground at the same height behind it would not stop a shadow (Inferred; not seen).
- What an invisible character holds still writes depth in the original's draw, so it cuts a small hole into another's shadow (Observed; the round ones are
  tested against the same depth).
- Where a sole sinks into the ground a rim one pixel wide stays light: that ground is not behind the character. A bias against it would let thin cloth darken itself.
- The selection ring lies under the shadow and is darkened by it, as by the round one (Observed).
- A character outside the picture casts no shadow into it (as in the original). One whose alpha is below 255 uses the shape of the frame before.
- At most 24 casters, none beyond 32 units (fading before that). Spells' lights do not turn the shadows.
- That the far-reaching static lights are the sun is Inferred from the source, not counted per level.

## For stage 2: ambient occlusion from the same depth picture

Trial (not committed): the box pass replaced by one triangle over the view, 16 samples in 0.6 units around the point, normals and fog as above. It ran with one sample, with
Antialiasing 4 and with RenderScale 0.5, and marked the feet of walls, stairs, pillars and furniture and left flat floors alone (Observed). It needs a blur: the
grain of 16 taps shows. **Yes, it can be done, but once per pixel, not per sample:** see the times. Recommended: read sample 0, at half size, a blur that keeps to
the depth, then one multiply in the place where the shadows are drawn (before *sort*, so nothing transparent is darkened). The lightmaps already hold some of this
darkening, so keep it weak.
