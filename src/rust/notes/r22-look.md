# Round 22, look: picture settings at once, graphics styles, a key to compare (2026-12-30)

Tags: **Observed** = read in the source or run; **Inferred** = concluded; **Unknown** = not tested.

## Step 0: what each effect makes at the start, and whether a change can make it later (written before building)

| Setting | Made at the start (Observed, source) | Later |
|---|---|---|
| `PixelLight` | the frames' vertex rings are storage buffers too; a descriptor set per frame, a layout, the pipelines | the GPU idle: new rings, then the rest as at the start |
| `Shadows=Real` | the depth picture can be read (`SAMPLED`), its format must allow that; the device feature `sampleRateShading` (for Antialiasing). Atlas, pipelines and buffers come with the first frame that needs them | the depth picture is made again with the swapchain (`live_remake`); **the feature cannot be added to a device** |
| `AmbientShade` | the readable depth picture; its pictures and pipelines at the first frame | the same |
| `AnisotropicFilter`, Vulkan | the feature `samplerAnisotropy`; the repeating sampler, **fixed in the descriptor set's layout** (immutable), on which every pipeline depends | not without making every pipeline and all 4096 texture slots again |

So `live_remake` can do it, with two changes at the start: both device features are switched on whenever the card has them, and the three samplers are written into
the set instead of being part of its layout. Neither changes what a shader reads, so the picture is the same; the calls that make the device and the set differ from before.

The key to compare must not make a new swapchain at each press. While it is held everything stays made and is only not used; the sampler alone is written again, with the GPU idle.

## What was built

| Key | Values | Off |
|---|---|---|
| `[Display] AnisotropicFilter`, `Shadows`, `PixelLight`, `AmbientShade` | as before; all four now apply when the player saves, in both renderers | `0`, `Original`, `0`, `0` |
| `[Display] CompareKey` | a key name; default none. Held in play: the original look | empty |

- **`look.rs`** has `PARTS`, the one list of the settings a graphics style sets: the setting, its original value, its value for Everything. Recommended is the
  setting's default in `settings/table.rs`, so a changed default changes the style by itself. Styles are not stored: the row reads the single settings, and shows
  "Own" when they fit no style. The player's own mixture stays one of the choices while the page is open.
- **A new setting of the picture** needs: a line in `PARTS`; a line in `live.rs` (`KEYS`, `What`, `Look`, `plan`, `now`, `look`); a value its module can change in
  play; and `look::original()` checked where it is drawn. A style steps over any other style that has the same values.
- **Display page**: a heading "Graphics style" above "Picture", with the style, the settings of `PARTS` and the compare key. Under OpenGL the line below the help says
  what cannot show there.
- **No "keep these settings?" question.** That question is for changes that can leave the player without a usable picture (the window). These cannot: what
  cannot be made is refused, the old settings are put back and nothing is written, as for `RenderScale`.
- **Vulkan, on a change** (`device.rs`, `live_remake(.., look)`): the frame begun is dropped, the GPU waited for; what is not needed any more is freed; the frames' vertex
  rings are made again if their use changes; the sampler is written again; the swapchain is made with a depth picture that can or cannot be read. Everything a new choice
  needs is made there and then, so a failure is a refusal and not a line in the log later.
- **The key** (`look.rs`, `frame_done`, called after each picture): changes only between two frames. Nothing is freed; `on()`, `mode()` and `render()` answer as for the original,
  and the sampler is written again with the GPU idle. It does nothing while a settings page is open.

## Evidence (Observed, 2026-12-30, Intel Arc 140V, window 1366x768, Masad, walking and turning, a picture every 20 frames)

| Check | Result |
|---|---|
| each of the four, and all together, Vulkan: off, on at frame 400, off at 800; and the reverse; against runs started so | filter, light, corners: 0 of 59 pictures differ in either direction. Shadows off: 0 differ. **Shadows on: small differences, below** |
| OpenGL: filter, `Shadows=Off`, all together | 0 differ |
| state traces of all these runs | the same |
| not switched, against the round 21 build: all off, the defaults, all on; both renderers | 0 of 61 pictures differ, states the same |
| the compare key held from 400 to 800, both renderers | while held 0 differ from a run with everything off; after it as before (Vulkan: shadows as below); with no key set, or with everything off, holding it changes nothing |
| validation layer: about 60 changes, 7 presses, 5 refused changes and window size changes a run; Antialiasing 4 with RenderScale 2, 0.5 and 1, and none with 1 | 0 messages |
| changed while the window was minimised, key pressed too; validation layer | 0 messages, 0 of 40 pictures differ afterwards |
| 200 changes of all four at once, Antialiasing 4, RenderScale 2 | GPU memory 362.1 MB with all, 340.8 MB with none, the same two numbers from the first change to the last; handles 389 |
| settings page by keyboard (`tools/repro/settings-style.txt`) and by posted mouse clicks; `settingspage fit` | works; 0 texts too wide. Looked at with 640x480, 1024x768, 1366x768, TextSize 150, InterfaceScale 133 |

Two planted faults, both found by the picture comparison and taken out again: the sampler not written into the set (20 of 20 pictures wrong after a change, 9 of 9 while
the key is held), and the light per pixel not looking at the key (9 of 9 while it is held).

**Shadows switched on** differ a little from a run started with them: 76 pixels by at most 2 of 255 walking, 40 frames after the change; 565 by at most 8 standing still, 40 pixels by 1 after 380 frames. The direction of
each shadow follows the light over 0.6 s from where it was first seen, and that was at another moment (Inferred).

A change costs about 0.07 s once (60 changes: 10.6 to 14.9 s, the same run without: 6.2 to 8.8 s; other builds were running, so only the size of it is known). Nothing is added to a frame but a look at the key.

Two traps for later tests: with `Antialiasing=4` two runs of the *same* exe differ in some pictures (7 to 21 of 61, the round 21 build too), so compare without it. And `Z` does something in the
game by itself (it changes the sundial's picture): use a key for `CompareKey` that does nothing in the game.

## Not tested

- A card without anisotropic filtering, without per-sample shading, or whose depth format cannot be read: the ways for them are read, not run.
- A real failure to make the rings, the sampler or a pipeline; only refused swapchains were tried (`applysetting fail`).
- The borderless window and full screen, a second screen, other graphics cards.
