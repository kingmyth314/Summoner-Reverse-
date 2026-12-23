# The movie host in Rust (round 14 stage 2, lane "movies", 2026-12-22)

Plan: [round14-plan.md](round14-plan.md), "Stage 2", row "movies". Define `RUST_HOST_MOVIES`, cargo feature `host_movies` (helper's
98ab1ea8); retire row `host_movies` (`RUST_HOST_MOVIES_RETIRED`, cargo feature `retired_host_movies`).

## What moved

| C++ (kept whole, as `cpp_*` under the define) | Rust |
|---|---|
| `modern/bink.cpp`: `BinkOpen`, `BinkClose`, `BinkCopyToBuffer`, `BinkNextFrame`, `BinkWait`, `BinkDoFrame`, `BinkOpenDirectSound`, `BinkSetSoundSystem` (FFmpeg's 26 functions by `GetProcAddress`, waveOut) | `src/rust/pathfinding/src/movies/bink.rs` (`rs_bink_*`), the public names in `movies.rs` |
| `vsdk/unnamed_movie_0x5172f0.cpp`: `movie_play` (0x5172f0), `movie_blit_frame` (0x517430) with the FIXED_BUILD paths (the OpenGL movie bitmap, the Direct3D surface type) | `movies/play.rs` (`rs_movie_play`, `rs_movie_blit_frame`); the public C++ names in the glue `modern/rust_movies.cpp` |

- **The switch.** The Rust owns the eight public Bink names (host-cnames.md rule 1); each calls `cpp_Bink*` when `[Debug] RustHost=0`.
  `movie_play` / `movie_blit_frame` keep their C++ names in the glue, which picks the side the same way. RustHost is read once in
  `modern_host_init`, so a handle is always opened and closed by one side (Inferred from host.cpp: nothing writes `host_rust_host` later).
  Under `retired_host_movies` the Rust never names a `cpp_*`.
- **FFmpeg.** helper_b's table (`host_ffi/ffmpeg.rs`, checked by `tools/host-ffi-check.mjs`): prefix structs and `AVCodecContext`'s
  fields by offset. The 26 function pointers are one `#[repr(C)]` struct filled in FF_FUNCS's order (`FF_NAMES`, with each name's DLL).
  One difference from the C++: the C++ built without FFmpeg's headers has stub Bink calls (no movies); the Rust needs no headers, so a
  `--rust` build without `FFMPEG_DIR` still plays movies when the DLLs are beside the exe (Inferred; every build here has FFMPEG_DIR).
- **Formatting.** Every log line and trace line is formatted by the C runtime's `sprintf` with the C++'s format strings (`%.2f`
  included), so the bytes are the C++'s by construction; the difftest compares the logs too.
- **Data.** `movie_bink_handle`, `movie_gl_pixels`, `movie_gl_bitmap` are Rust statics under the data groups and C++ under `--data
  none`; the Rust reaches them through accessors in the unit (`mv_bink_handle_ptr`, `mv_gl_pixels_ptr`, `mv_gl_bitmap_ptr`, under
  `RUST_HOST_MOVIES`), so both forms work. The movie bitmap's pixels come from the game's `operator new[]` (glue), as in the C++.
- **The File.** `movie_play` constructs a `File` it never uses (the original's EH frame). The Rust keeps it: placement construction in a
  64 KiB, 16-aligned stack buffer (glue `mv_file_construct` / `mv_file_destruct`; a static_assert checks the size).
- **Threads, callbacks:** none. waveOut runs with `CALLBACK_NULL`; everything is on the game thread.

## The witness: `[Debug] MovieTrace` (both hosts)

New in this lane, written by the C++ host (bink.cpp, in every 64-bit build) and by the Rust host (bink.rs) with the same lines
(docs/tools.md, "Round 14, the movie host in Rust"): each frame `BinkCopyToBuffer` writes (FNV-1a 64 of the rows written), each audio
block given to `waveOut`, each drop, open and close. No times. `[Debug] MovieSilent=1` (both hosts) decodes and converts the audio
without `waveOut`, so the audio half can be compared with no sound: every in-game run of this lane uses it; the runs with sound are in
the lead's desk block (`R14\lead\desk2.md`).

## Out of the game: `tools/rust-movies-difftest.mjs` (Observed 2026-12-22)

The C++ (bink.cpp compiled with `RUST_HOST_MOVIES`) and the Rust (bink.rs, rustc alone) in one exe, on the three movies of the main
checkout's `Summoner\data\movies` (read only): **0 differences** on 5,139 frames (eaxlogo 175, geeks 4,548, vlogo 416), each copied by
both in RGB565 and 24-bit BGR (10,278 copies, whole buffers with a wider pitch and an offset), the handles after every call, and the
two MovieTrace files (14,249 lines, 3,963 audio blocks) and logs byte for byte; 29 s.
- **Faults** (`--fault all`, 500 frames a movie): 1 (channels swapped) caught by the trace's A lines; 2 (last row) by the pixels; 3 (frame
  skipped) by the handles. **Mutants** (`--mutate all`, 500 frames a movie): 11 of 11 caught (78 s). Two more were tried and left out because they change nothing on
  these movies (Observed): `SWS_BILINEAR` for `SWS_POINT` in the RGB565 copy (no scaling) and no decoder drain (Bink video has no delay).
- Not covered by the difftest: the waveOut path itself (busy buffers, drops, `waveOutGetPosition`): it plays sound, so it is in the desk
  block; and `movie_play` / `movie_blit_frame` (game calls: the in-game runs cover them).

## Builds (Observed 2026-12-22)

- `--rust` (commit 2f69544a, with helper's 98ab1ea8): `unresolved 0; multiply defined 0`, `.addr` written.
- `--retire host_movies`: `unresolved 0; multiply defined 0`; link-build: ".text kept modern/bink.cpp 0, vsdk/unnamed_movie_0x5172f0.cpp 40"
  (the 40 bytes are the three data accessors).

## In the game (game2's acceptance, 2026-12-22 23:47, Observed)

27 windowed runs of the exes of 2f69544a (settled `SETTLE_UNINIT`, `--rust`, `--rust` with `RustHost=0` = "h0", `--retire host_movies`),
every one with `MovieTrace=1` and `MovieSilent=1` (every O line says "silent"): **passed**.
- **OpenGL**, writer-states-credits-debughelp, writer-credits-mainmenu (geeks.bik twice), writer-r9-help-credits, writer-2d-credits-fades: the
  movie trace byte-identical set = rust = h0 = ret (geeks.bik: 4,548 F lines, 3,483 audio blocks, 0 dropped); the judge's 16 comparisons
  (state, Pix, Gl, Gr, tables, files, globals, start-up, screen, sound, captures) all identical.
- **Vulkan**, writer-states-credits-debughelp: the same, 4 of 4.
- **The intro** (writer-gameplay-join with `SkipIntroMovies=0`, the desk's tools that do not press Esc): vlogo.bik, 416 frames, 319 audio
  blocks, set = rust = h0, 3 of 3. eaxlogo.bik did not play (as in the desk block; Unknown why, probably EAX off).
- **Faults**, each against rust: 1 (channels) only A lines differ, every other trace identical (the forwarding alone); 2 (last row) F lines
  and GlTrace at frame 1048 (the movie bitmap's upload); 3 (frame skipped) one F line fewer, GlTrace and GrTrace at frame 1048. The
  state trace identical in all three.
- Host traces identical except writer-credits-mainmenu set against the others: the focus lines only (parallel runs; game2's note to the lead).

Not run here (movie sound): the desk block's runs in `R14\lead\desk2.md` (the waveOut path, drops under focus loss, fault 1 heard).

## Round 15: the Rust Bink decoder (2026-12-23)

`[Debug] MovieDecoder=rust` (default `ffmpeg`) makes the Rust host decode the movies itself and load no FFmpeg DLL: notes
[bink_decoder.md](bink_decoder.md). The FFmpeg path above is unchanged; the Rust path is the trailing part of `bink.rs` (the handle
gets a `rs` pointer, null on FFmpeg) and the three decoder files `bink_dec.rs`, `bink_audio.rs`, `bink_rgb.rs`.
