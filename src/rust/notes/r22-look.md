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
