# pix_trace: the finished picture in every scenario (round 11, helper, 2026-12-19)

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**.

In round 10 only 103 of the 289 scenarios took a capture; the others compared the game state alone. `[Debug] PixTrace=N`
hashes the finished picture every N frames of any repeatable run, so a scenario needs no `capture` line to be compared.
How to use it: docs/tools.md, "The picture hash".

## What was built

| File | What |
|---|---|
| `src/decomp/modern/pix_trace.cpp` (new) | the keys, the frames, the hash, the file, OpenGL's read-back, the planted pixel |
| `modern/display.cpp`, `modern/vk_device.cpp` | one test and one call each, directly after a capture is taken |
| `tools/pix-trace-diff.mjs` (new) | names the first picture and its cells |
| `tools/repro-run.mjs` | `--pixtrace N`, `--gltrace`, `--grtrace` |
| `modern/repro.cpp`, `modern/repro_time.h`, `modern/file_trace.cpp` | the date of the files a run writes |

- The picture is the window's, at full size, after the bars, the brightness and the badge: what a capture sees, which keeps
  every second pixel. Blue, green and red count; the fourth byte is not shown.
- One hash for each cell of a 16 x 9 grid, rows from the top in both back ends, and one over the cells.
- The loading screen is left out, and so is the rest of a frame that showed it: how often it draws depends on real time, and the
  frame of a level load shows what it left in the window's buffers. **Observed** (the game agent): the picture of `bitmaps-console` at
  frame 600, where it loads a level, came out in two versions, with the OpenGL and renderer traces identical. 
- **Correction, the same day:** that picture is not the loading screen's. **Observed** in `writer-tex-packed-load`: frame 600, which
  orders the load, makes 277 OpenGL calls, one draw and no clear, against 4,473 calls and 2 clears the frame before; the load
  itself runs in frame 601. So the frame draws the interface over whatever older picture the swapped buffer holds (which one, the
  driver decides: Inferred). Under OpenGL a frame in which the game clears nothing is now left out. Vulkan clears every frame. Nothing is written before the first save load.
- Frame 0 is left out too. It is the rest of the frame that asked for the load, so it shows the main menu, whose animation runs on
  real time. **Observed:** the first version wrote it, and one of six runs differed there, in two cells.
- The pixels lie in one `malloc` buffer. The game's `operator new` takes memory from its current pool, so a buffer from `new`
  would move the game's own blocks, every N frames. The Vulkan capture did that at each capture; it uses `malloc` now.
- OpenGL is called directly, not through the shims, so `GlTrace` shows nothing of it.

## The date of a save

The save screen draws the date of the selected save, so two runs of a scenario that saves drew different text. In a repeatable
run of the 64-bit build a file written through `File` now gets the fixed clock's date when it is closed. In normal play
nothing changes (the owner's condition): `modern_repro_stamp` returns at once unless `FixedFrameTime` is set.

The list is sorted by date. The clock's old base, 2026-01-01, would have put a save just written behind all others, and
scenarios that click a row would have loaded another save. The base is now 2026-12-31 12:00 UTC: after the saves in the test
folders and before `repro.sav` (2027-01-01).

## Acceptance (Observed, 2026-12-19)

Settled twice and `--rust` once, in one folder, 2560 x 1440. "All four": the state, picture, OpenGL and renderer traces.

| Scenario | Result |
|---|---|
| `walk-masad`, every 60 frames | all four identical, 80 pictures |
| `combat-golems` | state, pictures (91) and OpenGL identical |
| `writer-saveload-playmenu` (saves, shows the save's date, loads) | all four identical, 91 pictures over two epochs |
| `writer-saveload-playmenu-v3` (the same, loads another level) | state, pictures (93) and OpenGL identical |
| `walk-masad` under Vulkan, every 20 frames, settled and `--rust` three times each | state, renderer and 240 pictures identical |
| `walk-masad` with and without `PixTrace` | state, OpenGL and renderer traces identical: the hash changes nothing |
| `PixTracePlant=1200 1000 900`: the red of one pixel one level off | caught at frame 1,200, in cell 6,5 only; state and OpenGL traces identical |

The save the run wrote was dated 2026-12-31 12:00:27 UTC in the settled and in the Rust run.

## One pixel that does not repeat (Observed, 2026-12-19)

Now and then one cell of one picture differs between two runs of the same exe. It is one pixel. In `lateboss-titus`, whose runs
were repeated most: frame 200, pixel 1216,688 was 74,74,74 in one run of thirteen and 0,0,0 otherwise; frame 2,040, pixel 1088,527
was 64,65,63 in one run and 18,16,9 in two others. Every other pixel, and the state, OpenGL and renderer traces of every
frame, were identical. Both x are multiples of 64, and both y lie at a multiple of 16 (two cases, no more). A single cell also
differed under OpenGL in `goals_doors-doors-v2` (frame 900, cell 9,4) and under Vulkan in 2 of 15 runs of `walk-masad` (frames 2,940 and
3,480); no picture of those was saved. The GPU was an Intel Arc 140V, driver 32.0.101.8331.
The cause is **Unknown**. `GlTrace` does not see what `modern/` draws itself (the bars, the brightness), and whether the pixel is in
the window's buffer or only in the reading was not tested: `--pixref` reads such a picture twice and writes the result as a `#`
line in the trace, but no run has used that yet.

**For the batch:** a picture that differs in one cell is looked at, not waved through. Run the second exe again with
`--pixref` (the first run's `.pix.txt`): a real difference comes back at the same frame, and `node tools/pix-trace-diff.mjs A.bmp
B.bmp` shows its pixels.

## What it costs (Observed, 2026-12-19; a rough figure, the machine was shared with nine agents)

Wall time of a whole run in seconds, load included, each measured twice:

| | off | N = 120 | N = 60 | N = 30 | `GlTrace=1` |
|---|---|---|---|---|---|
| `walk-masad`, 4,800 frames | 13.3 / 18.2 | 11.4 / 16.2 | 11.9 / 18.2 | 17.2 / 18.0 | 13.9 / 15.9 |
| `combat-golems`, 5,400 frames | 18.3 / 18.5 | 20.0 / 21.4 | 20.3 / 22.2 | 20.9 / 19.7 | 21.4 / 23.4 |

The same run varies by 5 s, more than any of the options adds. On the fight each option added 1 to 5 s. **Recommended for the
batch: `--pixtrace 60 --gltrace`.**
