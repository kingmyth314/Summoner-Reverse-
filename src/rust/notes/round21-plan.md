# Round 21: graphics (plan, 2026-12-29)

Ideas 1, 5 and 6 of `ideas-2026-12-25.md`. The owner started the round on 2026-12-29. Rust game only; the C++ and `Sum.exe` stay as they are. Not in this round: anything for the controller, how fighters behave (22).

## What the code says today (Observed in the code, 2026-12-29; nothing run for this)
- **Texture filter:** both renderers use linear filtering between mipmaps already (`gl_backend.rs`: `GL_LINEAR_MIPMAP_LINEAR`; `host_vk_draw/draw.rs`: one repeat and one clamp sampler). Neither sets anisotropy. All texture coordinates are projective, so the hardware's slopes are right.
- **Light:** everything is lit on the CPU, per vertex: characters in `scene_mesh.rs` (`lights_shade_vertices`), level faces in `scene_level.rs` (a lightmap, and with point lights on an object a second, additive pass from `levelrender_sum_point_lights`). The shader (`gr.frag`) only
  multiplies textures and adds fog. A vertex reaches the GPU as screen position, colour and two texture coordinates (48 bytes); neither its place in the world nor its normal goes along.
- **Shadows:** one round blob per character, laid on the level's faces (`scene_effects.rs`, `shadow_*`); `shadows.tbl`'s sizes are never used (K272).
- **Interface:** a 1024x768 layout at absolute positions. `InterfaceScale` 50 to 100 gives the game a taller coordinate space (interface-scale.md). Above 100 % the menus and full panels cannot grow: they fill the height already. The HUD can: it is 1024 wide on a 1366 wide screen.
- **Text:** fonts of fixed sizes; `gr::string_scaled` exists; texts in 4x exist for the hi-res interface.

## Lanes, stage 1 (five agents, each in its own worktree and test folder)
| Lane | Builds | First question to answer (step 0) |
|---|---|---|
| **filter** | `[Display] AnisotropicFilter` (0 off, 2, 4, 8, 16) in OpenGL and Vulkan. Then two tools for everybody: one that plays a scenario with a setting off and on and puts the same frame side by side, and one that measures the frame time of both | Which draws must stay without it (interface, fonts, lightmaps, movies)? What does it cost? |
| **interface** | `InterfaceScale` above 100, up to what the screen's shape allows: the HUD, conversations and the boxes in play grow; menus and full panels stay as large as they fit | Can play and full panels have different scales in one run, from one fixed game resolution, with the mouse right in both? |
| **text** | `[Display] TextSize` (100, 125, 150): conversations and their answers, messages, tooltips, item texts, journal. Boxes grow or lines wrap; nothing is cut off | Which texts sit in boxes that can grow, which cannot? What does the longest text of each kind need? |
| **light** | `[Display] PixelLight` (Vulkan): the game's own lights worked out per pixel on characters and level faces | Where does per-vertex light show (big faces, spells near the ground)? How much more data does a frame need, and what does it cost? |
| **shadows** | `[Display] Shadows` = `Original`, `Off`, `Real` (Vulkan): the shadow of the character's own shape, from the strongest light near it, on ground and walls, soft at the edge | From which light, and how do shadows avoid falling through floors and onto what the lightmap has in shadow already? Read the depth, or draw on the faces as the blobs do? |

## Stage 2 (after the merge of stage 1)
- **light + shadows together:** shadows in the per-pixel light; soft shading in corners (`[Display] AmbientShade`, Vulkan) from the depth picture, if stage 1 shows that the depth can be read with antialiasing and render scale on.
- **interface + text together:** both at once at every size; the settings pages at every combination.
- **The look:** a set of pictures, before and after, for the owner to choose the defaults from.

## Rules for the design
1. Every default is the original look. With everything off the game sends the same calls and the same data to the GPU as before (GrTrace, GlTrace, pictures).
2. Light and shadows are Vulkan only; under OpenGL the settings page says so, and nothing changes.
3. The game's own numbers decide: the lights' colours, distances and falloff are the game's. No invented lights, no new art, no change to game files.
4. Every feature must work with antialiasing, render scale, fog, night levels, cutscenes, the grey picture (`tint_enabled`), invisible and fading characters, the 3D models in the inventory, thumbnails, and at every window size.
5. The validation layer stays silent (`repro-run --vkvalidate`).
6. A graphics card or driver that lacks something gets the original look and a line in the log, never an error.
7. Nothing may change what the game computes: state traces with the features on equal those with them off.
8. Lane borders: `gr.vert`/`gr.frag` stay as they are (the C++ uses them). New shaders go to `src/rust/pathfinding/shaders/` (tools/rust-shaders.mjs). `scene_level.rs`, `scene_mesh.rs` belong to **light**; `scene_effects.rs` and the depth picture in `device.rs` to **shadows**;
   samplers to **filter**; `widescreen.rs`, `registry.rs`, `host_display/` to **interface**; `dialogue.rs`, `gr2d.rs`, tooltips and message boxes to **text**. `table.rs`: entries only.

## Checks
- With the new features off: the 421 OpenGL and 30 Vulkan scenarios, 14 editor scenarios and the saves, against round 20's results.
- With them on: state traces equal to off; no validation error; pictures looked at by a person's standard, not only counted; frame times off and on in the heaviest scenes.

## Order if something slips
Soft shading in corners can wait. Filter, interface and text do not depend on light and shadows.

## Result (2026-12-29)
All six parts are built, soft shading in corners included. Checks, cost and what was not tested: [the log](../../../docs/future/rust-port.md), "Round 21". Defaults (owner, 2026-12-30): `AnisotropicFilter=16` and `Shadows=Real` on, the rest on the original look.
