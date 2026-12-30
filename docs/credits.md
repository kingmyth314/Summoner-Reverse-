---
title: Credits and third-party notices
nav_order: 6.6
---

# Credits and third-party notices

The repository's own licence is in `LICENSE` at its root. This page lists the third-party work that is in the
repository or in the programs built from it, and what each licence asks for.

## libjpeg 6b (the Independent JPEG Group)

**This software is based in part on the work of the Independent JPEG Group.**

Sum.exe links libjpeg release 6b (27-Mar-1998) for its JPEG screenshots (Observed: the version string at 0x5aecbc,
[sources](reference/sources.md)). The builds made from this repository use it in two ways:

- **The C library**, compiled by `tools/link-build.mjs` from the IJG source in `third_party/jpeg6b/jpeg-6b`
  (git-ignored: the source is not in the repository; where to get it: [sources](reference/sources.md)).
- **The Rust port of its compression path** (round 14, 2026-12-22): `src/rust/pathfinding/src/host_jpeg.rs` and
  `src/rust/pathfinding/src/host_jpeg/`. This is source derived from the IJG code, so it is in the repository under the
  IJG's terms: the IJG's README (with its copyright and no-warranty notice, unaltered) is beside it as
  `src/rust/pathfinding/src/host_jpeg/IJG-README`, and the changes are listed below. It is not covered by the MIT licence
  of the rest of the repository. The IJG's copyright: "copyright (C) 1991-1998, Thomas G. Lane".

The IJG's README asks three things (Observed, its "LEGAL ISSUES" section, read 2026-12-22): that a distribution of any part
of the source includes that README unaltered and documents its changes; that a distribution of only executable code states
that the software is based in part on the work of the Independent JPEG Group (the line in bold above); and that the authors'
names are not used in advertising. It grants use, copying, modification and distribution for any purpose without fee.

### What the Rust port changed (2026-12-22)

The Rust is a translation of these files of release 6b; each Rust file names the C files it comes from:

| Rust | IJG files |
|---|---|
| `host_jpeg/types.rs` | jpeglib.h's public structures (the 64-bit layout with an `int` boolean), jutils.c's `jpeg_natural_order` |
| `host_jpeg/err.rs`, `host_jpeg/messages.rs` | jerror.c, jerror.h's message table (generated from jerror.h and jversion.h, unchanged) |
| `host_jpeg/mem.rs` | jmemmgr.c and jmemnobs.c |
| `host_jpeg/api.rs` | jcapimin.c, jcapistd.c, jcomapi.c, jcparam.c, jdatadst.c |
| `host_jpeg/master.rs` | jcmaster.c, jcinit.c, jutils.c's `jdiv_round_up` and `jround_up` |
| `host_jpeg/marker.rs` | jcmarker.c |
| `host_jpeg/prep.rs` | jccolor.c, jcsample.c, jcprepct.c, jcmainct.c, jutils.c's `jcopy_sample_rows` |
| `host_jpeg/coef.rs` | jccoefct.c |
| `host_jpeg/dct.rs` | jcdctmgr.c, jfdctint.c, jfdctfst.c, jfdctflt.c |
| `host_jpeg/huff.rs` | jchuff.c |

Changes against the C, besides the language:

- **Left out:** progressive JPEG (jcphuff.c and jcparam.c's `jpeg_simple_progression`), transcoding (jctrans.c), the
  arithmetic-coding marker (the C has no arithmetic coder either), the decompression half, the memory manager's backing
  store and its size limit. A progressive scan script ends with the error "Requested feature was omitted at compile time".
- **One object for the modules:** the C keeps one object per module (`cinfo->master`, `->main`, `->prep` ...); the Rust keeps
  all their state in one object behind `cinfo->master` and leaves the other links NULL.
- **Errors:** as the C (the message on stderr, then `exit(1)`), except that an `error_exit` of the caller's that returns ends
  the process with `abort()`; the C would run on past the error.
- **Test-only faults:** `[Debug] RustJpegFault=1..3` changes the output on purpose (src/rust/notes/jpeg.md); 0 by default.
- The output is byte-identical to the C library as the game's build compiles it (Observed: `tools/rust-jpeg-difftest.mjs`, removed with the other comparison tools on 2026-12-24 and kept at the tag `rust-beside-cpp-2026-12-24`;
  src/rust/notes/jpeg.md).

## AMD FidelityFX Super Resolution 1

The shader headers in `src/decomp/modern/shaders/fsr/` are AMD's, under the MIT licence, whose text is in
`src/decomp/modern/shaders/fsr/license.txt` (Observed, 2026-12-22).

The 64-bit game in Rust carries the same shaders in compiled form (`src/rust/pathfinding/src/host_ffi/`), so the notice applies to it too *(added 2026-12-30)*.

## Rust crates

*Added 2026-12-30.* The 64-bit game is built with three crates from crates.io, which are not in the repository (**Observed**, `src/rust/game/Cargo.lock` and each crate's `Cargo.toml`). All three are offered under the MIT or the Apache 2.0 licence:

| Crate | Version | For |
|---|---|---|
| `windows-sys`, `windows-link` | 0.61.2, 0.2.1 | the declarations of Windows' functions |
| `ash` | 0.38.0 | the declarations of Vulkan's functions |

The Bink movie decoder is the project's own, written from public descriptions of the format and compared with FFmpeg's output; no source of FFmpeg was read for it ([its note](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/bink_decoder.md)).
