# A Bink decoder in Rust (round 15, lane "bink", 2026-12-23)

**Summary (Observed 2026-12-23).** `[Debug] MovieDecoder=rust` (Rust host, RUST_HOST_MOVIES; default `ffmpeg`) plays the game's three
Bink movies with a decoder written in Rust from public descriptions and black-box measurements of FFmpeg, without FFmpeg.
Video: every plane of all 5,139 frames and both surface types (RGB565, BGR24) identical to FFmpeg + swscale. Audio: the same
blocks; 8,197 of 15,217,920 samples (0.054 %) differ by exactly 1 (float FFT rounding), so the MovieTrace's audio hashes differ
and everything else is identical in the game (credits and intro, OpenGL and Vulkan). Three planted faults and 14 mutants caught.

Goal (owner, 2026-12-23): replace FFmpeg's Bink decoding in the movie host (`movies/bink.rs`) with a decoder written in Rust from
public format descriptions, not from FFmpeg's source, so that it stays under the repository's MIT licence. FFmpeg is used only as
a black box: its output on the game's three movies and on files crafted for an experiment is the reference.

## The clean room

- Read: the public pages listed under "Sources" (format descriptions in prose and pseudo-code). Not read: FFmpeg's source code
  (libavcodec's Bink files, its DSP, IDCT, RDFT or swscale code), any other decoder's source, any crate. Nothing was downloaded.
- Run: FFmpeg n9.0's DLLs and `ffmpeg.exe` from `FFMPEG_DIR` on the game's movies (main checkout `Summoner\data\movies`, read only)
  and on files written for an experiment, with a small probe program that calls FFmpeg's public API (scratch, not committed).
- Every detail the descriptions leave open is marked below as **settled by experiment**, with the experiment.
- Caveat for the owner (Inferred): the implementer is an AI model whose training data may include public source code such as
  FFmpeg's. In this session no source was opened; the tables and the arithmetic come from the descriptions and from measurement.

## Sources (all read on 2026-12-23)

| URL | What it gave |
|---|---|
| https://wiki.multimedia.cx/index.php/Bink_Container (raw wikitext) | the file header, the frame index, the audio part of each frame |
| https://wiki.multimedia.cx/index.php/Bink_Video (raw wikitext) | planes, the LSB-first bit reader, the tree headers, the bundle kinds, the block types |
| https://wiki.multimedia.cx/index.php/Bink_Audio (raw wikitext) | frame sizes, the 29-bit floats, the band table, the RLE table, the window |
| https://codecs.multimedia.cx/2009/07/brief-notes-about-bink/ | 16 static trees, bundles over half a frame, the 16+1 colour trees |
| https://codecs.multimedia.cx/2009/08/bink-lossy-coefficients-reading/ | the residue ("lossy") mask coding |
| https://codecs.multimedia.cx/2009/09/bink-lossless-block-coding/ | the DCT coefficient ("lossless") coding differences |
| https://codecs.multimedia.cx/2009/09/bink-a-bunch-of-peculiarities/ | scaled blocks, the 16 quantisers, the pair scan |
| https://codecs.multimedia.cx/2009/09/bink-pattern-run-blocks/ | the run blocks follow one of 16 scan patterns |
| https://codecs.multimedia.cx/2010/03/a-bit-about-old-bink/ | version differences |
| https://codecs.multimedia.cx/2023/10/bink-encoding-format-and-encoder-designs/ | container and codec overview, audio overview |
| https://codecs.multimedia.cx/2023/10/bink-bitstream-bundling/ | how bundles are refilled per row |
| https://codecs.multimedia.cx/2023/10/bink-encoder-doing-dct/ | the 1-D IDCT's matrix (to 3 decimals), 12-bit constants |
| https://codecs.multimedia.cx/2023/10/bink-encoder-coefficients-coding/ | the coefficient tree (nodes of 4 and 20) |
| https://codecs.multimedia.cx/2023/10/encoding-bink-audio/ | audio revisions, overlap |

## The three movies (Observed 2026-12-23)

`eaxlogo.bik` (175 frames, 25 fps), `vlogo.bik` (416, 30 fps), `geeks.bik` (4,548, 30 fps): all `BIKi`, 640x480, video flags 0
(no alpha, no scaling), one audio track: 44,100 Hz, flags 0xe000 (stereo, bit 12 clear = the RDFT variant), id 0. FFmpeg reports
`binkvideo` yuv420p and `binkaudio_rdft` stereo `flt`.

## Settled by experiment

Method: a frame is written into a one-video-track `.bik` (the frames before it too, for inter frames) with bits of one plane
edited; FFmpeg decodes it with frame buffers prefilled with a sentinel byte; the result is "the same", "different" or "rejected".
An edit that re-encodes a part in a different but equivalent way must give the same picture.

1. **Plane order and location** (`BIKi`): the packet starts with a 32-bit word (the byte offset of the second plane); then the Y
   plane, then the plane FFmpeg outputs as V (Cr), then U (Cb). Each plane ends aligned to 32 bits. Flipping any bit of the
   first word changes nothing: FFmpeg finds the next plane where the previous one's bits end (aligned), not by the word.
2. **Tree headers**: 4-bit tree number; if nonzero, 1 bit: 1 = explicit list: 3 bits **count minus one** (1 to 8 symbols), then
   the symbols (4 bits each), then the remaining symbols in ascending order; 0 = shuffle: 2 bits depth, then **depth + 1** merge
   levels (level i merges neighbouring runs of 2^i, one bit per step, 1 = take from the second run). Evidence: with count+1 and
   depth+1 no explicit list of 16 planes x 23 trees has a repeated symbol (every other reading has repeats in 5 to 16 of the 16
   planes); appending the next ascending symbol to a list, and re-encoding an explicit list as a depth-3 shuffle, give the same
   picture (geeks.bik frame 0).
3. **The 15 Huffman trees** (tree 0 = 4 raw bits): learned on 2026-12-23 by decoding every 9-bit prefix through each tree as the low
   nibble of a colour (the low-nibble tree with an identity order) in a crafted plane; each code is the common prefix of the
   prefixes that decode to the symbol. The table is in the decoder (`movies/bink_dec.rs`).
4. **Bundles** (crafted planes on the 320-wide chroma plane, then checked on eaxlogo.bik frame 0): each bundle chunk starts with
   a count; the 4-bit RLE kind (block types, sub-block types) and the colours have a 1-bit flag after a nonzero count (1 = one
   value for the whole chunk, 0 = the values one by one); colours are high nibble (tree of the previous high nibble) then low
   nibble (tree 16). A chunk is read before a block row only when the previous chunk is used up; **a chunk with count 0 is never
   refilled** in that plane (eaxlogo.bik frame 0's U plane reads its six unused bundles once, 62 bits, then nothing until its
   block types run out at row 26).
5. **Count widths** (bits of a chunk's count): `bitlen(bw*k + 511)` with bw = blocks per row and k = 1 (block types, sub-block
   types, motion x and y, both DCs), 64 (colours), 8 (pattern), 48 (runs): 10, 10, 12/13, 10/11, 10, 10, 10, 10, 12/13 for the
   320/640-wide planes. Checked: crafted planes, and eaxlogo.bik frame 0's planes end exactly at their 32-bit boundary.
6. **Block types so far** (crafted blocks, then pixel-exact on the first 25 block rows of vlogo.bik frame 0): 6 fill (one colour),
   8 pattern (two colours, then 8 pattern bytes, bit x of row y set = the second colour), 9 raw (64 colours, rows), 3 run (4-bit
   scan number from the bit stream; until 63 pixels are done: run = run bundle + 1, then 1 bit: 1 = one colour for the run, 0 = a
   colour each; a 64th pixel left over takes one colour), 1 scaled (16x16: a sub-block type; on the odd row of the pair the entry
   only skips). The 16 scans were read off crafted run blocks (one run of all 64 distinct colours per scan).
7. **Intra DCT (type 5)** (crafted blocks, 1,200 a frame, about 300,000 in all): the coefficients (tree coding as Kostya's 2009 and
   2023 posts describe: a 4-bit bit count, then for each bit level a pass over a list that starts (4..23 node of 20), (24..43),
   (44..63), (1), (2), (3); a coefficient's value is its top bit, then the bits below it, then a sign bit), then a 4-bit quantiser;
   the DC from the intra-DC bundle (11-bit start, then groups of 8 deltas with a 4-bit width and a sign bit per nonzero delta).
   - **The scan** of the coefficient numbers (pairs of 2x2) was read off single-coefficient blocks by their frequency.
   - **The inverse DCT** is the Arai-Agui-Nakajima flow graph (from the 1988 paper; the matrix in Kostya's 2023 post matches it)
     with 11-bit constants 2896, 3784, 2217, 5352 (`(a*c)>>11` in 32-bit arithmetic, wrapping), columns first, then rows,
     then `(x + 127) >> 8` stored as a byte **without clamping** (a value past 255 wraps; Observed with DC-only and AC blocks).
   - **Dequantisation**: `floor(c * QT[q][pos] / 2048)`; the measured QT is round(B[pos] * s(u) * s(v) * Q[q] * 4096) for 875 of
     881 measured entries (the rest one more), with B the intra matrix below, s the AAN scale factors (s(0) = s(4) = 1,
     s(k) = sqrt(2) cos(k pi/16)) and Q the 16 quantisers of Kostya's 2009 post (1, 4/3, 5/3, 2, 8/3, 7/2, 4, 5, 6, 8, 12, 17,
     22, 28, 34, 44). The decoder stores the measured table, not the formula.
8. **Inter frames**: skip (copy the previous frame's block), motion (type 2: x and y offsets from their bundles, 4-bit value then a
   sign bit when nonzero), residue (type 4: motion, then 7 bits = number of masks minus one, 3 bits = the first mask's bit, then
   passes: refine every coefficient already set, then the list (4..23), (24..43), (44..63), (0..3) as for the DCT; the values are
   added to the pixels in the DCT scan order), inter DCT (type 7: motion, coefficients, quantiser; DC from the inter-DC bundle:
   10-bit magnitude, then a sign bit when nonzero). **An RLE chunk that starts with a run repeats 0**, not the previous chunk's
   last value (geeks.bik frame 1 decodes to its end only so). All Observed on eaxlogo/vlogo/geeks frame 1: every pixel that is
   not from a DCT block equals FFmpeg's, and each frame's planes end exactly at the packet's end.

## Video result (Observed 2026-12-23 18:40)

`movies/bink_dec.rs` (with `bink_tables.rs`, generated from the measurements) decodes **all 5,139 frames** of the three movies
(eaxlogo 175, vlogo 416, geeks 4,548) to Y, U and V planes **identical byte for byte** to FFmpeg's `binkvideo` output (a scratch
driver comparing every pixel of every frame; it becomes part of `tools/rust-movies-difftest.mjs`).

## Colour conversion (Observed 2026-12-23 19:20)

The C++ host converts with swscale; `movies/bink_rgb.rs` reproduces both calls (settled by experiment on swscale as a black box,
`sws_scale` fed crafted frames):
- **RGB565, SWS_POINT**: each channel is a function of (Y, its chroma, the pixel's 2x2 position) only; with a 2x2 dither
  (R 4,0,2,6; G 3,1,0,2; B 2,6,4,0 for x even/odd on even rows, then odd rows) the 8-bit sums are separable, P[Y] + Q[C] (G:
  P[Y] + GU[U] + GV[V]), and every table entry is fixed by the 65,536 (Y, C) pairs; result = clamp((sum + dither) >> 3 (G >> 2)).
  The tables are measured values (`bink_rgb_tables.rs`), checked on a random 640x480 image: 0 of 307,200 pixels differ.
- **BGR24, SWS_BILINEAR | SWS_FULL_CHR_H_INT | SWS_ACCURATE_RND**: BT.601 limited range in 13-bit fixed point, R =
  (9539 (Y-16) + 13075 (V-128) + 4096) >> 13 and so on (fitted exactly on all 65,536 pairs: 16525 for B, -3209 and -6660 for
  G), chroma bilinear with weights 9/16, 3/16, 3/16, 1/16 toward the pixel (edges repeat), kept to 1/16 into the sum; a result
  of 512 or more wraps to 0 (Y and U near 255 give B = 0, Observed). 0 of 307,200 pixels differ on a random image.
- **All three movies** (Observed 2026-12-23 19:25): every frame converted by both sides into a buffer with a wider pitch and an
  offset (as the movie difftest does) is identical byte for byte, RGB565 and BGR24, 5,139 frames each.

## Audio (Observed 2026-12-23 19:50)

The three movies' audio is Bink audio, the RDFT variant (header flags 0xe000: stereo; bit 12 clear), 44,100 Hz. As implemented in
`movies/bink_audio.rs` (the wiki page and Kostya's 2023 posts for the structure; settled by experiment against FFmpeg's float
output, frame by frame):
- An audio part of a Bink frame is `u32 length`, then `length` bytes: a u32 (the decoded size in bytes of 16-bit stereo), then
  frames, each aligned to 32 bits, while more than 32 bits remain (this gives FFmpeg's frame count for every packet of the three
  movies).
- The two channels are interleaved into one stream: a frame is **4,096 values** (2,048 per channel) at the doubled rate; FFmpeg
  outputs 1,920 stereo samples per frame (4,096 minus the 256-value overlap). The bands: the 25 critical frequencies of the wiki
  against half the doubled rate (44,100), band i starting at `crit[i-1] * 2048 / 44100`.
- A frame: two 29-bit floats (5-bit exponent, 23-bit mantissa, sign: `m * 2^(e-23)`) as coefficients 0 and 1; 8-bit quantisers
  per band, `10^(0.066399999 min(v, 95))`; then from coefficient 2 in groups: 1 bit (1 = a run: 4 bits index into the wiki's RLE
  table, times 8 values; 0 = 8 values), 4-bit width; width 0 = zeros; else per value `width` bits and a sign bit when nonzero,
  times the band's quantiser.
- An inverse real DFT, `x[n] = c0 + (-1)^n c1 + 2 sum_k (c[2k] cos + c[2k+1] sin)(2 pi k n / 4096)`, **scaled by 2^-21**
  (measured: the ratio to FFmpeg's samples is 2,097,152 on every frame).
- The overlap with the previous frame's last 256 values: `(prev[n] (256 - n) + cur[n] n) / 256` with n the **interleaved**
  position (the per-channel position gives a relative error of 1e-4; the interleaved one 3.7e-7, float precision).
- The host turns the floats into 16-bit stereo with swresample: settled by experiment (80,010 crafted values): `lrint(x * 32768)`,
  ties to even, clamped.

**Exactness: not reached, and reported (2026-12-23).** FFmpeg computes in single precision with its own FFT; the Rust computes in
double precision (its own radix-2 FFT, sin and cos by series) and rounds to float at the end, so a sample can land on the other
side of a rounding boundary. Measured on all three movies, every sample (15,218,000 values): the block count and every block
size equal FFmpeg's; **8,197 values (0.054 %) differ, each by exactly 1** (eaxlogo 826 of 618,240, vlogo 938 of 1,224,960, geeks
6,433 of 13,374,720); none by more. A single-precision version with the same operations as FFmpeg's would need FFmpeg's FFT,
whose arrangement (and so its rounding) cannot be read off its output; the lead asks the owner whether 1-LSB audio is acceptable.

## In the host: `[Debug] MovieDecoder=rust` (2026-12-23)

The Rust movie host (`movies/bink.rs`, RUST_HOST_MOVIES, `[Debug] RustHost=1`) decodes with the Rust decoder when
`[Debug] MovieDecoder=rust` (read at the first `BinkOpen`; default `ffmpeg`, so nothing changes for anyone else). The FFmpeg path
is untouched; the Rust path is the end of `bink.rs`: the file read whole (`fread`), the header parsed, each `BinkDoFrame` gives the
frame's audio blocks to waveOut (or to the trace under MovieSilent) and decodes its picture, `BinkCopyToBuffer` converts. FFmpeg's
DLLs are not loaded. The log and the MovieTrace lines are FFmpeg's, except one log line naming the decoder and the audio hashes.
`[Debug] RustBinkFault=1..3` plants a decoder fault (1 the IDCT's rounding constant 128, 2 the run blocks' scan number + 1, 3 the
residue blocks' vertical motion negated).

## The difftests (Observed 2026-12-23 19:17-19:25, under the build lock)

- `node tools/rust-movies-difftest.mjs --planes`: 5,139 of 5,139 frames, every Y/U/V plane identical, RGB565 and BGR24 identical
  (whole buffers with a wider pitch and an offset); audio: the same 3,963 blocks of the same sizes, 8,197 of 15,217,920 samples
  off by exactly 1, none by more. "bink planes: 0 differences" (51 s).
- `--planes --bink-fault all`: 3 of 3 caught (each over 2,000 differences). `--planes --mutate all`: 14 of 14 mutants caught
  (block types, bundles, IDCT, dequantisation, inter DC, dither, chroma weights, three in the audio).
- `--decoder rust` (the C++ host on FFmpeg against the Rust host on the Rust decoder): 0 differences: every copy in both surface
  types, the handles after every call, the results, the logs (FFmpeg's load line and the wall clock left out) and the MovieTrace
  without its audio lines; the audio lines agree in number and size (3,963). Of their hashes 2,963 differ (a block of 3,840 values
  holds a 1-LSB difference three times in four).
- `--decoder rust --bink-fault all`: 3 of 3 caught. The round 14 modes (`(none)`, `--fault all`) still pass (0 differences, 3 of 3).

## In the game (Observed 2026-12-23 19:36-20:12, windowed, MovieSilent=1, one game slot at a time)

The exe of this branch (`link-build --config experimental --compiler clang --arch x64 --rust`: unresolved 0, multiply defined 0,
`.addr` written), each scenario run with `MovieTrace=1`, `MovieSilent=1`, `--pixtrace 60 --gltrace`, once with the default
(FFmpeg) and once with `MovieDecoder=rust`:

| Scenario | Renderer | MovieTrace | without the audio hashes | audio hashes differing | state, PixTrace, GlTrace |
|---|---|---|---|---|---|
| writer-states-credits-debughelp (geeks.bik, 4,548 frames, 3,483 blocks) | OpenGL | differ | identical | 2,591 | identical (the state trace's `# cost` timing comments aside) |
| the same | Vulkan | differ | identical | 2,591 | identical |
| writer-gameplay-join with `Game SkipIntroMovies=0` (vlogo.bik, 416 frames, 319 blocks) | OpenGL | differ | identical | 225 | identical |
| the same | Vulkan | differ | identical | 225 | identical |

Faults on the credits scenario (OpenGL, against the Rust run): `RustBinkFault=1` and `2` change all 4,548 F lines, `3` 4,547
(and 861 frames become S lines: the negated motion leaves the picture, so the decoder rejects those frames); the audio lines are
unchanged in all three. 3 of 3 caught.

Two harness notes (Observed): `tools/repro-run.mjs` forced `SkipIntroMovies=1`; it now keeps a scenario's own
`#ini Game SkipIntroMovies=0`. And `agent.mjs start` presses Esc while a movie is open: with the intro playing, an Esc can arrive
just as the movie ends, reach the main menu and quit the game (two intro runs with the Rust decoder ended so; the movie trace was
complete). `AGENT_NO_MOVIE_ESC=1` leaves the movies alone; with it both decoders ran the intro scenario to its end (1,800 frames).

## Sizes (2026-12-23)

`bink_dec.rs` 978 lines (container, bit reader, trees, bundles, the ten block types, coefficient and residue lists, IDCT),
`bink_tables.rs` 535 (generated: trees, scans, two 16 x 64 dequantisation tables), `bink_audio.rs` 260, `bink_rgb.rs` 80 and
`bink_rgb_tables.rs` 131 (measured), the host path about 330 lines at the end of `bink.rs`. No new crate, no allocator, no_std.

## Open

- **Audio exactness** (above): 1 LSB in 0.054 % of the samples. For the owner (through the lead).
- Only what the three movies use is implemented and tested: `BIKi`, 640x480, no alpha, Bink audio RDFT stereo 44.1 kHz (other
  audio formats are refused: the movie then plays without sound and the log says "no audio decoder"). Scaled blocks with the
  inter subtypes did not occur and are rejected.
- Not run here: the runs with movie sound (waveOut) and full screen: they belong in the lead's desk block (`R15\lead\desk3.md`).
- `MovieDecoder` defaults to `ffmpeg` until the acceptance; the switch to `rust` (and dropping FFmpeg's DLLs) is the lead's.
