# jpeg: libjpeg 6b's compression path in Rust (round 14 stage 2, 2026-12-22)

Plan: [round14-plan.md](round14-plan.md), "libjpeg: three options for the owner" (the owner picked A, the port, on 2026-12-22) and the
stage 2 table. The IJG notice and the list of changes: [docs/credits.md](../../../docs/credits.md).

## What moved

Sum.exe's screenshot writer `jpeg_write_file` (0x5565e0; C++ `vsdk/unnamed_jpeg_write_0x5565e0.cpp`, Rust `bitmaps/port.rs` since round
11) calls eight libjpeg entry points: `jpeg_std_error`, `jpeg_CreateCompress`, `jpeg_stdio_dest`, `jpeg_set_defaults`,
`jpeg_start_compress`, `jpeg_write_scanlines`, `jpeg_finish_compress`, `jpeg_destroy_compress` (Observed, the C++ and port.rs). Behind
them, 24 C files of release 6b (link-build's `jpegObjs`). The Rust module `src/rust/pathfinding/src/host_jpeg.rs` with `host_jpeg/`
is a translation of 22 of them (the file table in docs/credits.md); jcphuff.c (progressive) and jctrans.c (transcoding) are left out,
since nothing in the game reaches them (Observed: the writer sets no scan script and calls no jpeg_write_coefficients).

| Rust | C |
|---|---|
| `host_jpeg.rs` | the public names, `[Debug] RustHost`, the faults, the layout table's export |
| `host_jpeg/types.rs` | jpeglib.h's structures, 64-bit, `int` boolean, `long` 32 bits; size and offset asserts |
| `host_jpeg/err.rs`, `messages.rs` | jerror.c, jerror.h (the 124 messages generated from jerror.h, unchanged) |
| `host_jpeg/mem.rs` | jmemmgr.c + jmemnobs.c: two pools, malloc, nothing zeroed |
| `host_jpeg/api.rs` | jcapimin, jcapistd, jcomapi, jcparam, jdatadst |
| `host_jpeg/master.rs` | jcmaster, jcinit; the encoder's state `Enc` |
| `host_jpeg/marker.rs`, `prep.rs`, `coef.rs`, `dct.rs`, `huff.rs` | jcmarker; jccolor, jcsample, jcprepct, jcmainct; jccoefct; jcdctmgr and the three DCTs; jchuff |

About 3,900 lines of Rust (comments and the layout table included) for 8,337 of C (the 22 files, comments included).

How it is built: the C library's module objects (`cinfo->master`, `->main` ...) become one Rust object `Enc` behind `cinfo->master`
(the other links stay NULL: no caller reads them). The C's method pointers inside the library become Rust `match`es; the pointers a
caller can replace stay pointers (the error manager's five, the destination's three, the progress monitor), and the library calls
through them as the C does. Sample arrays are row-pointer arrays from the same allocator as in the C, so the smoothing context buffer's
wrapped rows alias the same memory, and expand_right_edge writes into the same padding.

### The float DCT and the game's compiler flags

The game's build compiles libjpeg with clang `-ffp-eval-method=double` (link-build.mjs, for x64; FLT_EVAL_METHOD 1, as the original's
x87 code). A C expression of floats is evaluated in double and rounded once, where it is stored: `z2 = 0.5411961f * tmp10 + z5` is a
double product and sum, and the quantiser's `(int)(temp + 16384.5f)` adds in double and truncates (Observed in jcdctmgr.obj:
`mulss; cvtss2sd; addsd; cvttsd2si`, 2026-12-22). A single float add, subtract or multiply rounds the same either way (double holds more
than twice float's precision), so those stay f32 in the Rust; the four multiply-adds of jfdctflt.c and the quantiser's sum are f64.
Both are measured (Observed, Results): mutant 18 (the quantiser's sum in f32) changes files at the second case; mutant 17 (one of the
DCT's multiply-adds in f32) changed no file in 1,500 cases (a last-bit difference of one value seldom moves a quantised coefficient), so
the difftest also compares the three DCTs block by block, bit for bit, on 300,000 blocks each, which catches it.

### The switch and the C library

- **Public names:** the Rust defines the eight (rule 1 of [host-cnames.md](host-cnames.md)). Under `[Debug] RustHost=0` each forwards to
  `cpp_<name>`: link-build (helper, 9e96e175) compiles the 24 C objects with `-D<name>=cpp_<name>` for the eight into `out/jpeg-cpp` when
  `RUST_HOST_JPEG` is set and this module exists. The switch is read at every call; it does not change during a run.
- **`--retire host_jpeg`** (`RUST_HOST_JPEG_RETIRED`, cargo `retired_host_jpeg`): neither libjpeg nor `jpeg_stub.c` is linked; the Rust
  has no `cpp_*` reference.
- **Glue:** `modern/rust_host_jpeg.cpp`, only `host_jpeg_ini_int` (the fault key).
- **The struct size:** the C compares `jpeg_CreateCompress`'s whole `size_t`; both game callers declare it `unsigned int` (jpeg_min.h,
  port.rs), so on x64 only its low 32 bits are defined. The Rust compares those (Inferred harmless: both callers pass 0x208).

### Planted faults (`[Debug] RustJpegFault`, test only)

| | where | what |
|---|---|---|
| 1 | jcparam (`add_quant_table`) | the luminance table's DC step one larger: a different DQT and different coefficients |
| 2 | jchuff (`emit_bits`) | the 0x00 stuffed after a 0xFF data byte left out |
| 3 | jdatadst (`term_destination`) | the file's last byte (the EOI marker's D9) not written: the forwarding to the C runtime alone |

## Checks

- `tools/rust-jpeg-difftest.mjs` (docs/tools.md): see Results.
- `writer-shot-jpeg` (tools/repro): three Print Screens of a 1280x960 window; the game agent compares the JPEG files byte for byte between
  settled and `--rust`, and `RustHost=0` against 1 in one exe, plus the three faults.

## Results

| Check | Result (Observed 2026-12-22) |
|---|---|
| layout | 122 field offsets and sizes of the five public structures: the C header's `offsetof` = the Rust's `offset_of!` |
| difftest, seed 1 | 3,000 cases (990 with the game's calls, half of those through the public names under each `RustHost`), 137 MB of JPEG: 0 differences (files, computed parameters, warnings) |
| faults | 1, 2 and 3 each caught at the first case (1: from byte 25, the DQT; 2: 3 bytes short; 3: 1 byte short) |
| difftest, seeds 2, 3, 4, 6 (2,500 / 2,500 / 2,500 / 3,000 cases) | 0 differences |
| the DCTs alone | float, islow, ifast: 300,000 blocks each, bit for bit: 0 differ |
| the game's own C objects (`--objs build/link-exp-clang-x64-rust/jpeg-cpp`, seed 5) | 2,000 cases: 0 differences |
| mutants (1,500 cases each) | **29 of 29 caught**: 27 by the files (one, 8, by the test ending), 1 by the quality_scaling check (0), 1 by the DCT block test (17). Two needed a second try: mutant 1 was equivalent (the clamp's test `> 32767` against `> 32766`: both then store 32767; it now changes the stored value) and mutant 5 (`> 255` against `> 256` in the DQT's precision test) needs a table whose largest step is exactly 256, which no case had (cases with `set_linear_quality(259)` added: the chrominance table's 99 becomes 256) |
| difftest after those changes, seeds 7 and 8 | 3,000 cases each: 0 differences; faults 3/3 again |
| `--rust` link (2a251593's code) | unresolved 0; multiply defined 0; the map has the Rust `jpeg_*` and the C `cpp_jpeg_*` (out/jpeg-cpp) |
| `--retire host_jpeg` link | unresolved 0; multiply defined 0; no libjpeg object in the map (only the C++ writer's `cpp_jpeg_write_file`) |
| game, `writer-shot-jpeg` (game2, R14/game2/results/jpeg-SUMMARY.txt) | four JPEGs and two TGAs md5-identical in settled, `--rust` and `--rust` with `RustHost=0`; every judged trace identical; faults 1, 2, 3 each change all four JPEGs (1 from byte 26, 2 300 to 1,500 bytes shorter, 3 one byte shorter), the TGAs and every trace unchanged. FileTrace has no JPEG line (the writer opens the file with the C runtime's fopen, not through File) |

The first runs reported "differences" in the parameter snapshots only, never in a file: the snapshot hashed bytes neither library writes
(the Huffman tables' `huffval` past the symbol count; the MCU fields of components not in the current scan), which are malloc's leftovers
on both sides. The snapshot now leaves them out.

## Times

Start 21:56 (2026-12-22); port written 22:20; first difftest 22:28; 0 differences 22:51; game acceptance 23:26; every mutant caught 00:52
(2026-12-23). Most of the time after the port was waiting for a build slot (7 to 16 minutes a call).
