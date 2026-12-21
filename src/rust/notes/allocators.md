# allocators: the game's allocators in Rust, `[Debug] FillAlloc` and `[Debug] AllocTrace` (round 12, step 0 device 4, helper_a, 2026-12-20)

Round 7 left `vsdk/memory.cpp` and `vsdk/norlsallocpool.cpp` in C++: fresh memory held different bytes in every run, so
two builds could not be compared on what an allocator hands out ([mem_time.md](mem_time.md), "The allocator question").
Round 12 adds a fill and a log, then ports the 22 functions. Rust: `src/rust/pathfinding/src/allocators.rs`; glue
`src/decomp/modern/rust_allocators.cpp`; header `src/decomp/include/engine/rust/allocators_rust.h`; the repro code in
`src/decomp/modern/repro.cpp` (end) and `src/decomp/include/modern/repro_alloc.h`; `tools/alloc-trace-diff.mjs`; difftest
`tools/rust-file_objects-difftest.mjs` (shared with file_objects).

## `[Debug] FillAlloc=<byte>` and `[Debug] AllocTrace=1`

- Honoured only in repeatable runs (`FixedSeed` other than -1, or `FixedFrameTime`), read by the first allocation that
  reaches `modern_alloc_note` (raw Win32 and the C runtime only, so the hook can run from a static initialiser and never
  recurses into `operator new`). Independent of the harness (C++ or Rust).
- The allocator calls `modern_alloc_note(kind, size, pool, offset, p)` for every block it hands out, at the same point in
  the C++ (`memory.cpp`, under `MODERN_BUILD && FIXED_BUILD`; the sweep's VC6 build has no hook) and in the Rust:
  `operator new`'s `malloc` block (kind 0) and `Mempool::allocate_in_mempool`'s block (kind 1, its rounded size).
- **FillAlloc** fills the block's size with the byte, on every thread. Not covered: `malloc` / `calloc` called directly
  outside the allocator, the stack, blocks handed out before the first note reads the ini, and `NoRlsAllocPool`
  sub-allocations (their blocks come from `operator new` and are filled once at birth; reuse after `Reset` / `Init` holds
  what the game wrote, which is the same in both builds).
- **AllocTrace** writes `agent\alloctrace.txt` (or `[Debug] AllocTraceFile`): `<ordinal> h <size>` or
  `<ordinal> m <size> <pool name> <offset>` per block of the main thread (the thread of the first note), `E <n>` when the
  epoch changes, `#` comments (other threads' counts). No heap address is written. Flushed every 256 lines and at each
  epoch (a crash loses at most 255 lines).
- `node tools/alloc-trace-diff.mjs A B [--from-epoch N]`: identical, or the first differing line with context and the
  block counts per epoch.
- "Before the switch" (requested in `R12\lead\requests.md`): both keys stay test-only; the switch must decide whether the
  Rust game keeps them.

## Pre-port check (Observed 2026-12-20)

- All 22 functions are `exact` and byte-match under VC6; the strict sweep of both units stays 0 lost with the windows
  (see Results). Read against the source and the x64 layout (`Mempool` 0x20, `NoRlsAllocPool` 0x30 with its two bit-fields
  in the word at 0x28; asserted in the header).
- The original's out-of-range writes are kept: `allocate_in_commonblock` never checks index 2 (a third lock writes past
  the array; the Rust does the same through a raw pointer); `Mempool::allocate_in_mempool`'s 32-bit `offset + size` wraps
  for sizes near 4 GB, as the C++ (the difftest's sizes 0xfffffff0-0xffffffff).
- `operator new(size, file, line)` prints the size with `%d` from a `size_t` (64-bit build): the shim passes the same
  `size_t` to the same `sprintf`.
- No behavioural C++ error; no C++ fix; no never-written read.
- **Step 4 (dual calls): struck.** The allocators' results are addresses; the dual-call checker compares state copied
  between two exes, where heap addresses never agree. The allocation log (settled against `--rust`) is the in-game check.

## The C++ reference of the global operators

`operator new` cannot be renamed by a `#define` of its name. Under `RUST_ALLOCATORS` memory.cpp's window defines the
keyword `operator` as `allocators_cpp::operator` (clang's `-Wkeyword-macro` silenced in the window), so the five global
operators compile as static members of `allocators_cpp` (allocators_rust.h), and `::operator new(...)` in their bodies
reaches the reference too. The new-expression in `allocate_in_commonblock` (`new(file, line) char[size]`) keeps calling the
public `operator new[]` (the Rust) in the reference: a class-scope operator does not apply to `char[]` (Inferred:
harmless, the two are the same function in the C++ build).

## Function ledger

| Function | Check mode | Coverage |
|---|---|---|
| `operator new(size, file, line)`, `operator new[](size, file, line)`, `operator new(size)` | trace-only (heap) | (a) all; (b); the log |
| `operator delete`, `operator delete[]` | trace-only | (a); (b) |
| `atexit_nop_512590` | trace-only (empty) | (a) MainLoop registers it; (b) |
| `Mempool::Copy` | compared (the object) | (a); (b) |
| `Mempool::allocate_in_mempool` | trace-only (the hook fills / logs) | (a); (b); the log |
| `set_current_mempool`, `get_current_mempool`, `is_mempool_active` | compared (`Pool`) | (a); (b) |
| `allocate_in_commonblock`, `deallocate_from_commonblock` | trace-only (heap) | (a) every table open; (b) incl. the locked error |
| `NoRlsAllocPool::NoRlsAllocPool` | compared | (a); (b) |
| `~NoRlsAllocPool`, `Release`, `AddBlock`, `InitBlocks` | trace-only (heap) | (a); (b) |
| `Init`, `Reset`, `Align` | compared | (a); (b) |
| `Alloc` | compared when the block has room; else trace-only (AddBlock) | (a); (b) |

Not ported (cpp-left.md "dead", no live caller in either build; confirmed 2026-12-20): `mem_report_open`, `_close`,
`_indent`, `_unindent`, `_is_verbose`, `_line` (their one caller, `ca_character::report_memory`, is dead itself and the report
file is never opened), `NoRlsAllocPool::AllocZeroed`, `GetUsed`, `Grow`, `GetUsed_thunk`, `SetOffset` (no caller).

Counts: 22 ported; 9 compared in check mode (Alloc partly), 13 trace-only; 0 left in C++.

## Speed (for the lead)

`operator new` is hot (every `new` of the game). `--rust` adds one forwarding call and, when `modern_alloc_hooks` is
nonzero, the note; off (`0`, the normal case after the first call) it is one load and a branch in both builds. Scenarios
for the lead's measurement: the 48-level run (level loads allocate most) and one long combat scenario.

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
- **In game** (game agent, 2026-12-20 17:30, builds of 006a5185 on main): baseline settled twice: identical logs (6,678 blocks).
  Settled vs `--rust` on six scenarios (levels48, ls_core-save-load, screens-journal, writer-cutscene-play, writer-journal-shop,
  combat-phoenix): state trace, GrTrace, GlTrace, PixTrace identical; the allocation logs identical (levels48: 131,810 blocks) once two
  things are filtered: (1) `--rust` has no blocks of localize's `loc:` pools (Inferred: round 2's Rust owns those tables and does not
  allocate them from the Mempool; not an allocator difference); (2) settled's first heap block, 43,008 bytes, is missing in `--rust`
  (**Unknown**: Inferred to be a static initialiser's `new` before WinMain in a unit whose data a Rust module owns; open).
  FillAlloc=205 settled vs `--rust` (screens-journal): identical. `--rust-check` and the two planted faults: pending (commit 2e84b65b).
- **The odd pixels of round 11** (settled, two scenarios, twice without and twice with FillAlloc=205): writer-harm-items-enemies showed no
  odd cell in any run; writer-spells-summons-b had one odd cell in one run **with** the fill (frame 5400). So the fill does not remove them:
  no evidence that fresh `operator new` / Mempool memory causes them (Observed); reads of `malloc`ed or stack memory are not ruled out.
