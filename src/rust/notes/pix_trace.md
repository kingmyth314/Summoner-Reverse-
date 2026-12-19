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
- The loading screen is left out: how often it draws depends on real time. Nothing is written before the first save load.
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
