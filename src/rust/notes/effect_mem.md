# effect_mem (round 5, 2026-12-15)

*Merge (2026-12-15): the vfx.h constant proposed below is applied as D27230 (MODERN_BUILD only), with the same change in `length_seconds`; see DECISIONS.md.*

The module `effect_mem` of round 5 of the parallel Rust port (`docs/future/rust-port.md`; plan
`src/rust/notes/round5-plan.md`): `src/decomp/vsdk/effect_mem.cpp` (1,126 lines), the engine's effect memory: the
effect bases of `effects.arr`, their stream slots in the Effects mempool, the effect names and their node cache, and
the seven record pools of the vfx instances (`vfx_instance_create` / `vfx_instance_free`, `vfx_load`).

- Rust: `src/rust/pathfinding/src/effect_mem.rs` (37 functions, exports `rs_effect_mem_*`).
- Glue: `src/decomp/modern/rust_effect_mem.cpp` (shims `rs_effect_mem_cb_*`, the public names, check mode).
- Header: `src/decomp/include/engine/rust/effect_mem_rust.h` (the 64-bit layout asserts, `cpp_*` and `rs_*`
  prototypes, the two window classes of the members).
- Difftest: `tools/rust-effect_mem-difftest.mjs`, harness `src/rust/pathfinding/src/effect_mem/`.
- Scenario: `tools/repro/effect_mem-console.txt` (queued for the game agent, not run by the porter).
- Defines: `RUST_EFFECT_MEM` (`--rust`), `RUST_EFFECT_MEM_CHECK` (`--rust-check`).

**The data stays C++'s** (brief: only characterinfo moves data this round). The unit defines every global; the Rust
declares them `extern` under their C names (the mingw target's Itanium ABI leaves namespace-scope variables
unmangled). The records' pointer fields are PTR32 (`u32`, zero-extended); the free-list heads, `effect_base_names` and
`Mempool::destination` are 8-byte pointers in the 64-bit build (`Mempool` is 0x20 bytes there). Every offset the Rust
uses is a `static_assert` in the header. Every index into the C++ arrays is a raw pointer offset, so the C++'s
out-of-range reads and writes behave the same (no bounds checks, no counter needed for them).

## Times (from `date`)

| Step | Time |
|---|---|
| Start | 21:25 |
| End of the pre-port check | 21:32 |
| First build of the Rust (cargo) | 21:42 |
| `--rust` link build | 21:43-21:47 (unresolved 0; multiply defined 0) |
| Difftest 0 differences (20,000 cases) | 21:52 |
| End | 22:51 |

## Pre-port check (rust-port.md, "Before porting a module")

**Step 1, the open functions** (Observed: the unit's tags and `src/decomp/vc6-matches.txt`): 39 compiled functions
(plus the static initialisers and COMDATs listed at the end of the unit). 4 do not byte-match, all tagged `likely`:
`rfx_preload` (0x51bfd0), `effects_parse_arr_line` (0x51ca60), `effects_load_bases` (0x51cf60),
`vfx_instance_create` (0x51d250). One more `likely`: `init_effects_mempool` (a static initialiser, not ported). No
`unsure`.

**Step 2, read against the disassembly** (`tools/asm.mjs fn`, 2026-12-15; Observed):
- `rfx_preload`: the category tests (mask 0x38000000 against 0x8000000 / 0x18000000, `shr 27` for the pool choice),
  the level / cutscene / big-slot bit stores (0xff7fffff, 0xfbffffff, 0x2000000, 0x4000000), the unsigned size
  compares (`jbe` / `ja` against 0x4c4c0, 0x7a140, 0x3d0c0), the saved-slot loops, the mempool stores (+0 destination,
  +4 size, +8 offset) and the `DebugError` loop (`jmp` back to the push) are the C++'s. No difference.
- `effects_parse_arr_line`: the three `strtok` calls, the `strcpy` of the first token before the category tests, the
  category values (preload 1, cutscene 3, level 0, spell 2, character 5, summon 4), the line counter per line read,
  the 41-byte name stride and the `cmp edx, 0x20; jae` before each increment (so a 33rd name is written to names[32])
  are the C++'s. No difference.
- `effects_load_bases` (stays C++): the new-base store `and 0x47ffffff` clears the category and the resident bit and
  keeps `streamed`, as the C++'s two bit-field stores do; `and 0xfe7fffff` clears level and bitmaps_pending; the inner
  `_stricmp` loop runs j < i. No difference.
- `vfx_instance_create`: the seven loops (each tests its pool before the count, the count re-read per pass as `movsx`
  of the base's shorts), `node->level` as bit 28 of +0x1c, `clear()` before the unlink, the emitter stride 0xe8,
  `num_particles` as a signed 16-bit field (`shl 16 / sar 16`), `num_links & 0x7fffffff`, the link index as a signed
  division by 160 (`imul 0x66666667; sar 6`), the level test on the base's +0x1c and the arguments of `init_nodes`
  (base, the raw `a`, level) are the C++'s. No difference.
- **The x87 order** (the D27200 lesson): the unit's only float expression is the inline
  `vfx_emitter_desc::get_length_seconds` (vfx.h, COMDAT 0x51e020): `fld rate; fadd 1.0f; fimul frames; fmul [float
  1/4800]`, then `float_max` on the two rounded floats. The C++ has the same order. **But the 64-bit build folds the
  constant `1.0f / 4800.0f` in double** under `-ffp-eval-method=double` (Observed in clang's output: `mulsd` by
  0x3f2b4e81b4e81b4f, where the original multiplies by the float 0x3a5a740e, as a double 0x3f2b4e81c0000000). Over
  182,912 (rate, frames) pairs (frames 1-20,000, rate 0-2) the rounded result differs in 53,269 (29%) by one unit in
  the last place (Observed with a small C program, 2026-12-15). So the 64-bit build's `vfx_instance::length` differs
  from the original in about a third of the emitters (Inferred: the original's x87 runs at 53-bit precision, VC6's
  default; whether Direct3D or the game lowers it to 24 bits is Unknown). **Not fixed here**: the expression is in
  `vsdk/geom/vfx.h`, which this module may not edit. **Request to the lead**: a D number (round 5, effect_mem, to
  renumber at merge) for `(rate + 1.0f) * frames * (float)(1.0f / 4800.0f)` (or a named float constant) in vfx.h; VC6
  folds both forms to the same float constant (Inferred; the sweep of every unit that inlines it would show it), the
  64-bit build then multiplies by the float. The Rust copies the 64-bit build as it is now (`length_seconds` in
  effect_mem.rs), so the fix needs the same one-line change there (the double constant `1.0f64 / 4800.0` becomes
  `(1.0f32 / 4800.0) as f64`).
- **A read order that differs between the builds** (Observed): `effect_get_base` loads the node pointer before the
  range tests in the original (0x51c7c7, before `cmp eax, edi` at 0x51c7d2) and in the C++ source, but the 64-bit
  build reads it after them (clang's `cmpw` / `jbe` first, Observed in its output). The Rust follows the 64-bit build.
  It matters only when the read would fault (a node table shorter than the cached slot): the first difftest run
  crashed the Rust there on a NULL table that the C++ never read.

**Step 3, undefined behaviour** (settled; none changes either build):
- `effects_parse_arr_line` writes `names[32]` (one past the caller's 32-name array) for a line with 33 or more names,
  and `strcpy` writes a token longer than 40 characters (43 for the base name) into the next slot or past the buffer.
  The buffers are the C++ caller's (`effects_load_bases` stays C++), and the Rust's `strcpy` writes the same bytes, so
  both builds do the same. Counted: events `parse 33 names` and `parse long token` in the report line.
- `vfx_all_resident` indexes `effect_bases` with the name index (up to 439, past the 192 bases) and
  `effect_is_cutscene_base` reads `effect_base_record_index[name_index]` unchecked: raw pointer reads, the same
  memory in both builds. `vfx_all_resident` has no caller.
- `effect_get_base`'s node read before the range tests: above.
- No uninitialised reads: `rfx_preload`'s four header outputs are only written by `effect_base_read`, never read.

**Step 4, dual calls against the original** (request to the lead / dual-call agent):
- `vfx_instance_create` (0x51d250, kind `i`): the one non-matching function whose state is all `.bss` (the seven
  pools and their heads). Its callee `vfx_instance::init_nodes` (the vfx unit) creates lights and may allocate from
  the level mempool; whether it touches heap memory is Unknown, so a first run with `[Debug] TraceDual=1` is advised.
  Test save: `testsaves/01-barbarian-fighter.sav` with `walk-masad.txt` (the intro cutscene and the fight make and free
  instances).
- Struck: `rfx_preload` (queues and reads effect files: the stream), `effects_parse_arr_line` (reads `effects.arr`
  through a File), `effects_load_bases` (stays C++; opens a file and fills the string pool). The other 33 ported
  functions byte-match.

**C++ fixes:** none in the unit (the one error found is in vfx.h, above).

## The function ledger

Check mode column: **c** = always compared; **c/t** = compared unless the call would load or stream an effect file
(then the C++ runs alone and the call counts as a C++ call); **t** = trace-only. Coverage: (b) = the difftest calls it
and its mutant is caught (`--mutate`); the scenario classes (a) come from the game agent's `reach.md` and the lead's
plain-vs-`--rust` runs (not available to the porter when this was written: see "Coverage").

| # | Function | Address | Check mode | When the C++ runs alone, or why trace-only | Coverage |
|---|---|---|---|---|---|
| 0 | cmd_show_effect_mem | 0x51bd90 | c | | (b); scenario effect_mem-console |
| 1 | effect_base_alloc_stream_buffer | 0x51bda0 | c/t | allocates (`new[]`: data NULL) | (b) |
| 2 | align_up_64 | 0x51be80 | c | | (b) |
| 3 | effect_base_finish_stream | 0x51bea0 | c/t | relocates the loaded data | (b) |
| 4 | vfx_preload_by_name | 0x51bf20 | c/t | rfx_preload (not resident or streamed) | (b) |
| 5 | vfx_find_name | 0x51bf70 | c | | (b) |
| 6 | rfx_preload | 0x51bfd0 | c/t | not resident (reads the header, queues) | (b) |
| 7 | effect_base_release | 0x51c370 | c/t | the cutscene cascade (preload count to 0 reloads the saved bases) | (b) |
| 8 | effect_base_load | 0x51c490 | c/t | not resident | (b) |
| 9 | effects_alloc_stream_slot | 0x51c520 | c/t | preload count 1 and a cutscene base in a slot | (b) |
| 10 | effects_find_stream_slot | 0x51c5c0 | c/t | the same | (b) |
| 11 | effects_preload_slot_ptr | 0x51c660 | c | | (b) |
| 12 | effects_stream_slot_ptr | 0x51c680 | c | | (b) |
| 13 | effect_base_queue_stream | 0x51c6a0 | c/t | queues (`queue` and a valid index) | (b) |
| 14 | effect_get_base | 0x51c720 | c/t | would load (not resident, not the early NULL) | (b) |
| 15 | effects_get_num_bases | 0x51c800 | c | | (b) |
| 16 | effects_find_base | 0x51c810 | c | | (b); scenario |
| 17 | effect_base_set_info | 0x51c860 | c | | (b); scenario (no caller in the source) |
| 18 | vfx_preload | 0x51c9c0 | c/t | would load | (b) |
| 19 | effect_base::relocate | 0x51c9f0 | t | rewrites loaded data in place; calls the vfx unit's relocate_node | (b) |
| 20 | vfx_node_entry::relocate | 0x51ca30 | t | the same | (b) |
| 21 | effects_parse_arr_line | 0x51ca60 | t | advances the File and strtok's state | (b) |
| 22 | effects_reset_level | 0x51ccd0 | c/t | the cascade (resident cutscene bases >= preload count > 0) | (b) |
| 23 | effects_init_pools | 0x51cd40 | c | (snapshot of the seven pools, about 340 KB) | (b) |
| 24 | effects_show_memory_usage | 0x51d240 | c | | (b); scenario |
| 25 | vfx_instance_create | 0x51d250 | t | init_nodes (vfx unit), lights, the level mempool | (b) |
| 26 | vfx_instance_free | 0x51d7b0 | t | release_nodes, free_light, may release a base | (b) |
| 27 | effects_hash_name | 0x51db50 | c | | (b) |
| 28 | effects_load_preload_rfx | 0x51dbb0 | c/t | a non-resident "preload.rfx" base (loads it) | (b) |
| 29 | effects_release_level_memory | 0x51dc20 | c/t | the cascade over the released range | (b) |
| 30 | effects_release_range | 0x51dc50 | c/t | the cascade over the range | (b) |
| 31 | effects_stub_ret1 | 0x51dca0 | c | | (b); scenario (no caller) |
| 32 | vfx_all_resident | 0x51dcb0 | c | | (b) only: no caller, and a harness call cannot pass its 25 names (Inferred) |
| 33 | vfx_load | 0x51dd00 | t | loads the base's bitmaps, creates an instance | (b) |
| 34 | effects_base_is_resident | 0x51de90 | c | | (b); scenario |
| 35 | effect_is_cutscene_base | 0x51dec0 | c | | (b) |
| 36 | effects_release_cutscene_memory | 0x51def0 | c/t | the cascade | (b) |

Totals: 37 ported: 15 always compared, 16 compared per call, 6 trace-only. Left in C++ (2 functions):
`effect_base_read` (0x51c8b0) and `effects_load_bases` (0x51cf60), each with a `File` local whose destructor runs on
every exit (an EH frame in the original). Not ported either: the static initialisers 0x51bb70-0x51bd70 (no source
text: the definitions' constructors) and the COMDATs 0x51df10-0x51e06a (header inlines: the record constructors, the
Mempool members, `get_length_seconds`, `fixed8::set`, `float_to_fixed8`; the Rust has its own copies of the last three
where `vfx_instance_create` inlines them).

Code lines ported: 754 (the 37 bodies' non-blank, non-comment lines; Observed with awk over the windows).

## Check mode

- **Per call, before either side runs**, the glue decides with a read-only test whether the call could reach an
  effect file (the stream queue and reads, `effect_base_read`, the bitmaps), the vfx unit (init_nodes, relocate_node)
  or the heap (`new[]`). Those calls run the C++ alone. The others run the Rust, then the C++ over the restored
  snapshot, and return the C++ result.
- The cascade test: `effect_base_release` reloads the saved stream bases and the pending bitmaps only when it takes
  `effects_preload_count` from 1 to 0, which needs a cutscene-category base. A release of n such bases takes the
  count c to max(c - n, 0), so the range functions are trace-only for the call exactly when n >= c > 0.
- `effect_get_base`'s one write outside the snapshot is the returned node's `category`, written just before it is
  returned, with the base record's category: both sides write the same value to the same node when they return the
  same pointer. The returned pointers and the category after each side are compared instead of restoring it.
- **Nested calls of other modules:** none of the compared calls reaches another module (their callees are all in
  this unit; the outside calls are only on the trace-only paths). The vfx and fx porters' units call into this one by
  the C names; a call that arrives while one of their comparisons runs is compared here as an outermost call of this
  module (the depth guard is per module), over its own snapshot, which is complete for it.
- **Hot functions:** `effect_get_base` is the hottest (every instance's `get_base`), with a 440-byte snapshot; no
  sampling (Inferred cheap enough; the game agent's numbers will tell). `effects_init_pools` and
  `effects_reset_level` copy about 340 KB three times per call, but run at level changes only.
- `RG_SNAP_BYTES` is 0x58000 in this glue (the pools), so its static snapshot is about 720 KB.

## Traps

- **Mempool is 0x20 bytes in the 64-bit build** (an 8-byte destination); `LAYOUT_CHECK_32` only checks 32-bit.
- **`get_length_seconds`'s constant**: above.
- **`new char[b->size + b->table_size]`**: the 23-bit unsigned field promotes to int, so the count is an int; the shim
  takes an int and writes the same `new char[n]`.
- **`effects_release_range`'s offset** is a 64-bit pointer difference (the PTR32 data zero-extended) truncated to int.
- **A difftest that links the unit's data needs image base 0x400000 and no large-address awareness** (the PTR32
  fields), as evil_joseph's does.
- **The mocked world must stay consistent** (resident or streamed bases have data, preload headers stay under
  `EFFECTS_PRELOAD_SIZE`, node counts small, a finished load leaves the base a table): otherwise both sides crash in
  the C++'s own reads, or the C++ loops for ever in `DebugError` (rfx_preload's "Preload.rfx is too big").

## Difftest

`node tools/rust-effect_mem-difftest.mjs [--cases N] [--seed S] [--mutate NAME|all]`. One instance of the C++ data
(the unit compiled with `RUST_EFFECT_MEM` defines it); the test's public names call the C++ bodies, the Rust export
runs on the same globals after the state is restored. The world evolves from case to case (a new world every 500
cases): 192 effect bases with random names (28, mixed case, paths, prefixes nar- / mi- / worl, one non-ASCII),
categories, sizes in the four slot classes, flags and node tables (absolute, or relative for streamed bases, with
copies of fake vfx bases after them), the name tables and node cache, users, stream slots and saved slots, the preload
count, the mempool, and live instances (a quarter of the cases create or free one). Mocks with scripts: the stream
queue, contains / add / start / update / reset, the current mempool, `File::open` / `read` (for the real
`effect_base_read`) and `read_line` (random effects.arr lines: comments, bad categories, 28-35 names, long tokens),
`init_nodes`, `release_nodes`, `free_light`, `fx_rec4c::clear`, `load_bitmaps`, `relocate_node`, `operator new[]` (an
arena), and printf's output (stdout redirected to a file, compared per side). Compared per case: the result, every
byte of the unit's data, the seven pools, the arena, the heap, the call log, the printf output and the call's own
outputs.

Results (Observed, 2026-12-15): see "Results" below.

## Coverage

Every ported function is class (b) (the difftest calls it; its mutant is caught: Results). For class (a), the game
agent's **preliminary** `reach.md` (2026-12-15 22:15, 40 of the 86 scenarios, C++ build; Observed) shows 29 of the 37
ported functions called (`effect_get_base` 11,104,811 times; the loaders at every level load): candidates for class (a)
once the lead runs those scenarios plain against `--rust` (it is not class (a) before that run). Never called there:
`cmd_show_effect_mem`, `effects_show_memory_usage`, `effects_stub_ret1`, `effect_base_set_info` (all four in
`effect_mem-console.txt`, queued), `effects_alloc_stream_slot` and `effects_preload_slot_ptr` (the big stream slots:
a streamed base between 250,048 and 500,032 bytes, or a stream slot not free), `vfx_all_resident` and
`vfx_preload_by_name` (no caller in the source). The last four stay class (b) unless a later scenario reaches them.
None is class (c).

## What the lead must run

1. `node tools/rust-effect_mem-difftest.mjs` (0 differences) and `--mutate all` (37 caught).
2. The builds: `--rust`, `--rust-check` (done by the porter, below), plain x64 and `--config fixed` (the unit changed
   only inside `#ifdef RUST_EFFECT_MEM`).
3. The strict sweep `--only vsdk/effect_mem` (0 lost; below).
4. The scenarios plain against `--rust` and `--rust-check`, with `effect_mem-console.txt` once the game agent has
   run it twice on plain; then the check build's `rust effect_mem:` lines: 0 differences, and the per-function counts
   of compared against C++-alone calls.
5. The vfx.h constant (above): a decision and a D number.

## Results

All Observed, 2026-12-15 (the porter's worktree):

| Check | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 130 passed (effect_mem.rs is `#![cfg(not(test))]`: its externs need the game and the glue) |
| Difftest, 100,000 cases (seed 1) | **0 differences** (53.9 s); every function called (effect_get_base 3,530, vfx_instance_create 14,466, the others 1,800-2,100 each); events: parse 33 names 25, parse long token 501. Seeds 2-9 at 20,000 cases: 0 differences |
| Mutants (`--mutate all`, 20,000 cases each) | 37 of 37 caught (35 in the full run; the two weak ones, effects_release_range and vfx_all_resident, replaced by stronger one-line changes and run alone: see below) |
| `--rust` link build | unresolved 0; multiply defined 0; `.addr` written (8,830 symbols) |
| `--rust-check` link build | unresolved 0; multiply defined 0; `.addr` written (8,828 symbols) |
| Strict sweep `--only vsdk/effect_mem` (`VC6_STRICT=1`) | 35 match, 4 differ (the four above), **0 lost** |
| Plain x64 and `--config fixed` (VC6) | unresolved 0; multiply defined 0 each |

**What the difftest found in the Rust** (fixed before the results above): (1) `effect_get_base` read the node before
the range tests (the C++ source's order; the 64-bit build reads after: see the pre-port check); (2) **PTR32
arithmetic**: in the 64-bit build a PTR32 pointer plus an int (and an index into a PTR32 array) is computed in 32 bits
and then zero-extended (Observed in clang's output: `addl`, `imull`), while a difference of two PTR32 pointers is
64-bit. The Rust first added in 64 bits (`effects_mempool.destination` in `effect_base_alloc_stream_buffer` differed
in its high half when `size + table_size` was negative); it now wraps in 32 bits there, in `effect_base_finish_stream`'s
relocation end and in `vfx_instance_create`'s emitter index. No other module is known to have this trap; any module
that adds to a PTR32 field has it (Inferred).

Times: end 22:51. Mutants of effects_release_range and vfx_all_resident alone: 77 and 424 differences, caught.
