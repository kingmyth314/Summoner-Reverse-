# A Bink decoder in Rust (round 15, lane "bink", 2026-12-23): work in progress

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
