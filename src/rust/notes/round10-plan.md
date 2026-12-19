# Round 10 of the Rust port: plan (draft, 2026-12-18)

Drafted on 2026-12-18 at the owner's request, after round 9 (pushed, fa060460), with the advisor. **Launched on the owner's
go the same day.**

## Summary

Rendering is 634 functions in 29 units (without Direct3D and Glide, which are not carried over). It takes two rounds,
split by **what the checks can see**, not by size:
- **Round 10: 488 functions in 24 units, the side above the renderer trace.** They decide what to draw. Their results
  reach `GrTrace`, the per-frame hash of every call into the OpenGL / Vulkan back end. Seven lanes, 10 agents.
- **Round 11: 146 functions in 5 units, the side below it.** They turn those calls into pixels: the OpenGL back end,
  the level drawing body, the texture files. No check sees them today. Round 10 builds that check.

**A correction to the earlier plans.** Rounds 8 and 9 said rendering "rests on `GrTrace`". It cannot rest on it alone:
in the test below, `GrTrace` was identical while 12% of the pixels differed.

## What was measured first (Observed, 2026-12-18)

Full-size captures at fixed frames, round 9's merged exes: the settled build twice and `--rust` once, on `walk-masad`
(Masad, beside water) and `writer-spells-summon-console` (Lenele, a summon).

| Question | Answer |
|---|---|
| Do the state and renderer traces repeat? | Yes, identical in every run (the renderer trace up to the shutdown frame) |
| Do the pixels repeat between two runs of the **same** exe? | **Not yet.** Up to 12.6% of pixels differ, by small amounts |
| Is it the capture's timing? | No. Frame N matches frame N of the other run best, and the difference is the same size on neighbouring frames |
| Where do they differ? | Only in the water, and in the summoned creature and the glow around it. Everything else is identical |
| Can pixels repeat at all? | Yes. Frame 2,400 of the walk is identical in all runs, across builds. In the summon scenario, with one clock set by hand, one settled run and the `--rust` run are identical in all five captures |

**One cause found:** animated textures pick their frame from `milliseconds_unpaused`, which counts from the program's
start, menu included (12,016 against 2,382 at frame 1 of two runs). The state trace records it minus its value at the
load (`modern/repro.cpp`), so it looked the same. `GrTrace` records an animated texture by its name, not its frame.
Setting it by hand at frame 1 cut the largest summon difference from 6.4% to 0.5%.

**Still Unknown:** the water did not become repeatable with that clock set, and the first summon run still differed from
the other two. The wave timer in `levelrender_wave_lobj` was suspected and is unlikely: that code ran 1,948 times in
the whole survey.

*Correction (2026-12-18, after the launch; the helper):* the water's cause is `milliseconds_unpaused` as well. The agent's
`poke` writes one byte, so the test above only cleared the counter's low byte. With all four bytes set, the water's
difference falls from 12% of the pixels to 45 to 94 pixels, by at most 3 levels (Observed by the helper). The cause of
those is still open.

This is the third value of this kind, after the interface pulse (round 6) and the pulse phases (round 8).

## Round 10: scope

| Lane | Units | Functions | Never reached (r6) |
|---|---|---|---|
| 1, scene | `unnamed_render_scene_0x481680` | 77 | 13 |
| 2, scene effects | `unnamed_shadows_0x4a37d0`, `unnamed_shadow_table_0x487440`, `unnamed_decals_0x4bbe80`, `unnamed_projectors_0x4c0250`, `unnamed_lamp_glow_0x4c0a40`, `unnamed_snow_0x4946a0` | 67 | 7 |
| 3, level loading | `s3d`, `unnamed_alt_textures_0x4aac10`, `unnamed_frame_0x4323e0` | 61 | 17 |
| 4, lights | `unnamed_lights_0x51e070`, `unnamed_attached_lights_0x51fb10`, `unnamed_ca_render_0x520420` | 53 | 22 |
| 5, 3D and polygons | `unnamed_gr_3d_0x50d9b0`, `unnamed_clip_0x5590b0`, `unnamed_poly_clip_0x5519c0`, `unnamed_poly_split_0x55f110`, `unnamed_gr_poly_0x5450c0` | 93 | 32 |
| 6, 2D drawing | `gr`, `gr_font` | 78 | 23 |
| 7, effects materials and lines | `unnamed_vfx_channel_0x55b440`, `unnamed_vfx_dummy_0x55fc70`, `unnamed_vfx_material_0x564d70`, `unnamed_gr_line_0x53e520` | 59 | 17 |
| **All** | 24 units | **488** | **131** |

**Lanes follow the hot calls.** These functions run billions of times over the scenarios (`lights_shade_point` 6.5
billion, `gr_check_normal_facing` 4.1 billion, `gr_code_vertex` and `gr_project_vertex` about 0.85 billion each). A call
between C++ and Rust cannot be inlined, so units that call each other per vertex stay in one lane (lane 5).

**Round 11:** `gr_opengl` (54), `bmpman` (57), `targautils` (21), `levelrender` (13), `unnamed_jpeg_write_0x5565e0` (1);
56 never reached. `gr_opengl` belongs there rather than with the host in round 12: its check is built now, and the
Vulkan renderer is compared against it.

The split above is by unit. **Step 0 checks it function by function** (does this function's result reach a `GrTrace`
record?), hottest first, and moves the exceptions. One known doubt: the character mesh record holds the light's
description, not the shaded colours, so the part of `unnamed_lights` the mesh drawing uses may be unseen.

## Step 0: before and alongside the porters

1. **Make the pixels repeat (helper, first).** Under the repeatable-run keys only, either set every counter that runs
   from the program's start back to a fixed value at the load, or make the time before the load repeatable too.
   Passes when:
   - two settled runs of `walk-masad` give byte-identical captures at frames 1,200, 3,600 and 4,500, which settles the
     water's cause;
   - the summon scenario's do too, including the first run after an exe is copied in;
   - five existing scenarios, one of them with a reload, still play identically on the settled and `--rust` builds;
   - without the keys, the game reads its clocks as before.
2. **The back-end log (the same helper; needed by round 11, useful now).** `[Debug] GlTrace=1` hashes what reaches
   OpenGL: the vertex arrays and indexes of each draw, each texture upload, the state changes. The OpenGL calls of
   `gr_opengl`, `levelrender` and the character mesh (about 48 entry points) go through small C++ functions, as
   DirectSound's did in round 9. `GrTrace` also gets the animated texture's current frame.
3. **A pixel gate.** Scenarios take captures at fixed frames, compared byte for byte, settled against `--rust`.
4. **A speed baseline.** Frame times of the plain and `--rust` builds on three heavy scenes, uncapped, one game at a
   time with nothing else running. Repeated at the merge.
5. **Left from round 9 (the lead):**
   - run `tools/save-check-pair.sh`, the input `save_check-load` has lacked since round 6;
   - rewrite `writer-files-saveload-screens`, which depends on what is in the test folder;
   - make `DsTrace` hash exactly the bytes a stream refill writes;
   - move the `gr_bitmap_float` depth fix from `RUST_AUTOMAP` to lane 6's define, and check the six other functions
     that build vertices on the stack (`gr_rect`, four in `unnamed_gr_line`, `gr_poly_buffer_flush`) for the same gap.

## The agents (10)

- **Seven porters**, in worktrees, with round 9's rules.
- **The helper** (step 0, items 1 to 3).
- **The scenario writer:** scenes that reach what no scenario draws yet (131 functions), and captures for each lane.
- **The game agent:** the reach update, acceptance runs, planted faults, dual calls.

## How each lane is checked

- **`GrTrace`, the state trace and the pixel gate** identical between the settled and `--rust` builds.
- **Check mode** where a function can run twice. The hottest functions are compared one call in N, with N in the notes.
  Functions that draw are trace-only.
- **Planted faults:** each lane plants one in a function whose result only its own check can see, and shows which check
  catches it. Round 9's missed converter fault is why this is per layer.
- **Float order:** 67 functions of these units are marked `likely` or `unsure`. Each is read against the disassembly
  before it is ported, and the order of its float operations is checked.
- **Speed:** the `--rust` build may not be slower than plain by more than 5% on the three scenes. If it is, the lane
  that causes it is found before the merge.
- **Vulkan:** at the merge, a set of about ten scenarios also runs with `[Display] Renderer=Vulkan`, settled against
  `--rust`. The batch has only run OpenGL so far.

## Expected time (Inferred, from rounds 8 and 9)

About 7 hours from launch to verified: the agents about 3 hours, the merge 30 minutes, the batch and the rehearsal about
4 hours (the game, not the porting, sets the pace).

## Questions for the owner

1. **The go for round 10**, with 10 agents.
2. **The split:** round 10 above the trace, round 11 below it once its check exists. Agreed?
3. **OpenGL through small C++ functions until the host round**, as DirectSound is, on the same "Before the switch" list.
   No new download. Agreed?

## After round 10

Round 11: the 146 functions below the trace. Round 12: the script editor and listbox, `summoner.cpp`, the allocators and
the host, with the Vulkan renderer. Then the switch.

## The owner's answers (2026-12-18)

1. Go for round 10.
2. The two-round split is fine.
3. OpenGL through small C++ functions until the host round: yes; on the list "Before the switch"
   (docs/future/rust-full-port.md).

## Results (Observed, 2026-12-18)

The full account is on [Parallel round 10](../../../docs/future/rust-port.md#parallel-round-10-2026-12-18). Against this plan:
- **Ported: 403 functions of the 488.** The rest have no caller, belong to Direct3D, Glide or the editor, or stay C++
  (constructors, console commands); each module's notes say which.
- **Step 0:** pixels repeat (both causes found), `GlTrace` and the `DsTrace` refill hash are built, the save pair ran,
  `writer-files-saveload-screens` is rewritten. The speed baseline was too noisy, so old and new exes were measured in turn
  at the end.
- **Checks:** 289 scenarios identical on three exes, 823 captures (two differ by a save's date), Vulkan on 11 scenarios,
  every planted fault caught, `--rust` at most 2.2% slower.
- **Not foreseen:** the build queue was the limit for an hour; a scenario overwrote three old test saves (one is lost).
- **Time:** about 6 hours 40 minutes, not 7.
- **For round 11:** `gr_opengl`, `bmpman`, `targautils`, `levelrender`, the JPEG writer (146 functions). `GlTrace` does not see
  `gamma.cpp`, `display.cpp`, read-backs or Vulkan (gl_trace.md). `vk_scene_level` and `vk_scene_mesh` copy two of the bodies.
