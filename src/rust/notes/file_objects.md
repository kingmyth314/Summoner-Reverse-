# file_objects: the objects that live in a frame (round 12, step 0, helper_a, 2026-12-20)

The module of device 1 ([devices.md](devices.md)): the constructors and destructors of `TextFile`, `File`, `FileReader`,
`LineFile`, `StringPool`, `TextBuffer`, `GameTimer` and `RealtimeTimer`, `TextFile::Open` and `TextFile::Checksum`, and the
variadic `TextBuffer_printf` (device 3). Rust: `src/rust/pathfinding/src/file_objects.rs`; glue
`src/decomp/modern/rust_file_objects.cpp`; header `src/decomp/include/engine/rust/file_objects_rust.h`; difftest
`tools/rust-file_objects-difftest.mjs` (with the module allocators). Units (rename windows only): `vsdk/parse.cpp`,
`vsdk/stringpool.cpp`, `vsdk/timestamp.cpp`, `vsdk/unnamed_linefile_0x558340.cpp`, `vsdk/unnamed_string_0x5566e0.cpp`
(also two accessors of its statics), `vsdk/unnamed_vfile_0x5128b0.cpp`; and `vsdk/os/vstring.h` (an empty protected
constructor of `TextBuffer` under `RUST_FILE_OBJECTS`, for the reference class: devices.md).

## Pre-port check (Observed 2026-12-20)

- All 18 functions are `exact` in their units and 17 byte-match under VC6 (the strict sweep of the six units: 251 of 251
  kept after the windows). Each was read against its source and the x64 layout (offsets measured with clang, then
  asserted in the header).
- Never-written reads: `LineFile::LineFile` leaves `flags` unwritten in the original; round 7 settled it
  (`RUST_FILES || SETTLE_UNINIT`), and every Rust build defines `RUST_FILES`, so the Rust writes 0 always. The difftest
  compiles the reference with `SETTLE_UNINIT`. `TextBuffer_printf`'s 1 KB buffer is not initialised in the C++ (the Rust's
  is zeroed): only the bytes after the text differ, and `strcat` copies whole words, so the bytes after the terminator in
  the TextBuffer differ too; nothing reads them except append's line drop (below). Not settled (no reader in a
  scenario; Inferred).
- No behavioural C++ error found; no C++ fix.
- **Step 4 (dual calls): struck.** Constructors and destructors write only their object or call another unit's public
  function; the Rust is compared against the reference in check mode (7 constructors) and in the difftest (all 18). The
  dual-call checker would add nothing the reference comparison does not see.

## Function ledger

| Function | Rust | Check mode | Coverage |
|---|---|---|---|
| `TextFile::TextFile()` | ported | compared (FO_CHECK_CTOR) | (a) every table open; (b) |
| `TextFile::~TextFile` | ported | trace-only (frees the common block) | (a); (b) |
| `TextFile::Open` | ported (its local `File` built and destroyed in Rust) | trace-only (file, common block) | (a) every table; (b) blast path only |
| `TextFile::Checksum` | ported | compared (result) | (a) (save tables' CRC); (b) |
| `StringPool::StringPool()` | ported | compared | (a); (b) |
| `StringPool::StringPool(char*, int, bool)` | ported | trace-only | (a); (b) |
| `StringPool::StringPool(int)` | ported | trace-only (allocates) | (a); (b) |
| `StringPool::~StringPool` | ported | trace-only | (a); (b) |
| `GameTimer::GameTimer`, `RealtimeTimer::RealtimeTimer` | ported | compared | (a); (b) |
| `LineFile::LineFile` | ported | compared | (a); (b) |
| `LineFile::~LineFile` | ported | trace-only (fclose, common block) | (a); (b) (no open FILE in the test) |
| `TextBuffer::TextBuffer`, `~TextBuffer` | ported | trace-only (heap) | (b) only: reached by `cmd_sysinfo` alone (round12-plan.md) |
| `TextBuffer_printf` | ported (Rust variadic, naked jump) | trace-only (variadic) | (b) only (same) |
| `File::File` | ported | compared | (a); (b) |
| `File::~File` | ported | trace-only (closes) | (a); (b) (slot -1 only in the test) |
| `FileReader::FileReader` | ported | compared | (a); (b) |

Not ported, in these units, outside the lane (cpp-left.md "dead", confirmed by a name scan 2026-12-20):
`TextFile::TextFile(const char *, int)` (no caller). The units' other functions belong to earlier modules (parse_strings,
vfile, files, mem_time).

Counts: 18 ported; 8 compared in check mode, 10 trace-only; 0 left in C++.

## Traps

- A block-scope function declaration inside an `extern "C"` function gets C linkage: `modern_ft_table_open` declared
  inside the shim became an unmangled, unresolved name (found by the difftest's crash, 2026-12-20; the difftest links
  with `-force:unresolved`, so such a name links and jumps to nowhere).
- `__builtin_longjmp` restores neither xmm6-15 nor the callee-saved GPRs of the frame with the `__builtin_setjmp`:
  nothing of that frame may be used after the jump (the difftest's `jump_call`; round 10 had found the xmm half).
- `TextBuffer::append`'s line drop copies with an overlapping `strcpy` (UB); with the UCRT's word-wise copy the result
  depends on the bytes after the terminator. The difftest keeps `max_lines` 0 for `TextBuffer_printf`.

## Results (Observed 2026-12-20)

- **Strict sweep** of the eight units (both modules), `VC6_STRICT=1`: 284 matched before, 284 now, **0 lost** (16:2x).
- **`--rust` link** (commit 3ac66223 + the cfg(test) fix): 259 units, unresolved 0, multiply defined 0, `.addr` written (8,726 rows).
- **`--retire file_objects,allocators`** link: unresolved 0, multiply defined 0; `llvm-nm -C`: 58 reference symbols of the two
  modules (`*_fo_cpp::`, `*_al_cpp::`, `allocators_cpp::`, the `cpp_` free functions) in `--rust`, **0** in the retired exe.
- **cargo test --release**: 266 passed (the two modules are `#![cfg(not(test))]`: game side only).
- **Difftest** (`tools/rust-file_objects-difftest.mjs`, 3 runs x 3,000 cases): **0 differences in 42 rows** (40 functions, device 2,
  device 3's `wvsprintfA`); the glue's own check mode ran beside it (no `differs` line).
- **Mutants**: first pass 36 of 41 caught; the five misses were weak tests or equivalent mutants (an equal-size boundary in the
  TextBuffer constructor; a `delete` the test's no-op `free` did not see; the pool's exact-fit boundary; two File mutants that crash
  the run through `File::close` on a fake slot). Fixed (the frees are part of the compared world, an exact-fit case, a crash under a
  mutant counts as caught and is printed as such); second pass on the five: 7 of 7 caught (two of them by a crash of the run). **All 41 mutants caught.**
- **In game**: the game agent's acceptance (`R12\game\requests.md`, helper_a): the allocation log settled against `--rust`
  on six scenarios incl. levels48 and a reload, `--rust-check`, two planted faults, the FillAlloc pixel question. Pending at the
  time of writing.
