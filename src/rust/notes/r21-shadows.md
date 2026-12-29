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
