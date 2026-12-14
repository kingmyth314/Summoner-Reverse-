# Rust port round 1: the module matrix (vsdk/matrix.cpp), 2026-12-13

The engine's matrix maths (Sum.exe 0x50f9d0-0x511d73): `matrix` (3x3, rows right / up / forward), `matrix43` (rotation
rows plus a position row) and three interpolation functions. Ported to `src/rust/pathfinding/src/matrix.rs`, glue in
`src/decomp/modern/rust_matrix.cpp`, header `src/decomp/include/engine/rust/matrix_rust.h`, differential test
`tools/rust-matrix-difftest.mjs` (C++ side `src/rust/pathfinding/src/matrix/difftest.cpp`).

**Summary (Observed, 2026-12-13):** 38 of the unit's functions ported, all 38 compared in check mode except
`matrix::set_random` (trace-only: it draws `rand()`). The pre-port check found no error in the C++ (45 of the 46 swept
functions byte-match, the one that does not is the `unsure` `matrix43::transpose_in_place`, and its data movement
agrees with the disassembly). Outside the game: **0 differences in 19 million comparisons** (5 seeds x 100,000 cases x
38 functions); the negative control (every operation rounded to f32) gives 153,405 differences in 760,000. The check
wrapper itself was tested outside the game in both directions. Not yet run in the game.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read) | 11:59:37 |
| End of the pre-port check (unsure / likely functions read against the disassembly; clang x64 assembly of the unit read) | about 12:05 |
| First build of the Rust (`cargo test`, 22 tests passing) | 12:13 |
| First run of the differential test with 0 differences (after two harness fixes, below) | about 12:22 |
| Builds started (four configurations, run one after the other in the background) | 12:23 |
| Builds done (x64 plain 217 s, `--rust` 203 s, `--rust-check` 122 s, `--config fixed` 46 s, one after the other while the other agents built too) | 12:34 |
| Strict sweep (90 s), `check.mjs`, replay-tool build check | 12:36 |
| End (notes corrected, second commit) | about 12:40 |

Agent wall time: about 41 minutes for about 560 lines of ported C++ code (Observed / Inferred split as above).

## Pre-port check (rust-port.md, "Before porting a module", steps 1-3 and 5)

**Open functions (Observed, 2026-12-13, by the tags and `src/decomp/vc6-matches.txt`):**
- `unsure`: `matrix43::transpose_in_place` (0x511bb0), the only one of the unit's swept functions that does not
  byte-match (`differs`). No caller.
- `likely`: the two dynamic initialisers of `identity_matrix` / `identity_matrix43` (0x50f9e0 / 0x50fa40, with their
  thunks 0x50f9d0 / 0x50fa30): not swept (generated code).
- Every other swept function of the unit byte-matches: 46 entries for the unit (the 8 constructors and the 38
  ported functions), 45 `match` and the one `differs` above.

**Read against the disassembly (Observed, `node tools/asm.mjs fn`):**
- 0x511bb0: traced every load and store of the x87 / integer moves. The result is m11 = o01, m01 = o10, m10 = o30,
  m30 = o12, m12 = o11, m22 = o02, m02 = o20, m20 = o21, m21 = o31, m31 = o22 (o = the old values), which is exactly
  what the C++'s two rotations do. The tag is about the source's shape (a temporary written four times and never read),
  not its behaviour. One difference that cannot matter: the original moves 8 of the floats through the x87 stack, which
  would quiet a signalling NaN; the 64-bit build moves bits. No fix.
- 0x50f9e0: `identity_matrix = matrix(vector3(1,0,0), vector3(0,1,0), vector3(0,0,1))` through the out-of-line
  constructors, as written. 0x50fa40: `identity_matrix43 = matrix43(vector3(1,0,0), vector3(0,1,0), vector3(0,0,1),
  vector3(0,0,0))` through 0x5113f0, as written. No fix.

**Undefined behaviour (Observed in the C++):** none in the unit. Every local matrix (`invert`'s adjugate, the products'
results, `orthogonalized_from_fvec`'s copy, `matrix43_interpolate`'s result, filled by `quaternion::to_matrix`'s 48
bytes) is fully written before it is read; no index is unbounded (fixed 3 / 4 loops); the only loop-like code is
`get_axis_angle`'s `VSDK_ERROR` default case, which cannot be reached (the index is 0, 1 or 2). Divisions by zero
give inf / NaN on both sides (SSE exceptions are masked). One loop that cannot end was found next door, in the
quaternion unit (not ported): `quaternion_slerp` wraps `t` with `while (t < 0) t += 1; while (t > 1) t -= 1;`, which
never ends for an infinite `t` or one of magnitude 2^24 or more (Observed: the first difftest run hung there). The
game passes animation fractions; Unknown whether any caller can pass such a `t`.

**C++ fixes:** none needed.

**Step 4 (dual calls in the game against the 32-bit original):** not done this round (brief).

## The function ledger

The unit has 56 functions in the binary's range by this count: 38 ported, 8 constructors, 4 initialiser functions
(2 thunks, 2 bodies) and 6 header inlines emitted out of line. (The lead's table says 53; the difference is in what
counts as a function of the unit: thunks and the header inlines.)

**Ported + check mode (37):** `matrix::` `operator*`, `multiply_by_transpose`, `multiply_transposed`, `rows_match`,
`set_from_sincos`, `set_from_angles`, `set_from_axis_angle`, `extract_angles`, `get_axis_angle`, `has_zero_axis`,
`is_valid`, `determinant`, `orthogonalized_from_fvec`, `orthogonalized`, `transpose`, `inverse`, `orthogonalize`,
`orthogonalize_b`, `transpose_in_place`, `invert`, `make_identity`, `set_from_forward`, `set_from_unit_forward`,
`set_from_forward_up`, `set_from_forward_right`, `rotate_between`; `matrix43::` `operator*`, `equals`, `inverse`,
`make_identity`, `set`, `set_product_4x4`, `get_rotation`, `transpose_in_place`; `matrix43_interpolate`,
`matrix43_interpolate_quat`, `matrix43_set_interpolated`.

**Ported, trace-only (1):** `matrix::set_random` (draws `rand()` through `vector3::random_direction`; the check mode
runs the C++ only, so `rand` is never drawn twice; see "rand" below).

**Left in C++ (18):**
- the 8 constructors (`matrix` copy, rows, sin/cos, angles, axis-angle; `matrix43` from a rotation, from four rows,
  from a position and a rotation): constructors stay C++ (brief). They call the public `set_from_*` (or inline them),
  so in the Rust builds part of their work is the Rust's;
- the 2 dynamic initialisers and their 2 thunks: static construction of `identity_matrix` / `identity_matrix43`;
- the 6 header inlines emitted at the end of the object (`vector3::set`, `vector3::operator==`,
  `matrix43::transform` / `set_position` / `get_position` / `set_rotation`): defined in `vector.h` / `matrix.h`, so
  they stay C++; clang inlines them into the ported bodies, and the Rust repeats their arithmetic there.

## How the C++ side is wired (a new device)

All but three of the unit's functions are members, and a member cannot be renamed with the pilot's `#define name
cpp_name` without declaring the new name in the class, in the shared `vsdk/math/matrix.h`. Instead the unit renames the
**class** around each ported function: with `RUST_MATRIX`, five windows in `vsdk/matrix.cpp` `#define matrix
cpp_matrix_ref::matrix` (and `matrix43` likewise), so each unchanged body becomes a member of an empty derived class
declared in `matrix_rust.h` (`struct matrix : ::matrix { using ::matrix::matrix; ... }`, same layout, no virtuals).
The constructors between the windows keep the real class. The free functions use the pilot's rename. The glue calls a
reference body by casting `this` to the derived class (`cpp_matrix_ref::ref(this)->orthogonalize()`). Without the define
the preprocessed text is unchanged; the windows sit above the `// 0xADDR` comments, as the sweep needs.

ABI (Observed in the build): `this` is the first argument of every Rust export, and a result returned by value in C++
comes back through an out pointer, the last argument (no struct return crosses the C ABI). The public operators keep
their C++ mangled names because the glue defines them in C++.

## Traps found

- **The double overload of math functions (Observed, clang x64 assembly).** With `-ffp-eval-method=double` a float
  expression has type double, so `sqrt(rvec.x + 1.0f)` in `get_axis_angle` is `sqrt` of the unrounded double sum, not
  `sqrtf` of a rounded float, while `sin(p)` on a float variable is `sinf`. The Rust calls the CRT's own `sinf`,
  `cosf`, `acosf` and `sqrt` (and SSE2's `sqrtsd` where clang emits it without the errno path, in `vector3::len`).
- **`(1.0f - t)` stays double** inside the interpolation lerps (Observed: `subsd` from 1.0 and no rounding before the
  multiply); `matrix43_interpolate_quat` instead keeps each product in a float local (D13900) and adds in float.
- **Folded compares (Observed):** clang compares `c > 0.9999999f` and `len() <= 0.0f` on the unrounded double against
  an adjusted constant. The Rust compares the rounded float; the difftest covers both sides of both thresholds of
  `get_axis_angle` (seed 6: angle 0 16,004 cases, angle in (0, 1e-3) 1,555, in (pi - 1e-3, pi) 1,085, pi 22,680).
- **Aliased arguments (Inferred from the callers, then tested):** callers pass a row of `this`
  (`rm.set_product_4x4(world, rm)` in the vfx units; `set_from_forward(m.fvec)` is legal). The Rust follows the C++'s
  order of reads and writes through raw pointers; the difftest passes an argument inside `this` in one case in eight,
  and the check mode moves such an argument into the Rust's copy of `this` (otherwise the check would report a false
  difference, as the pilot's notes warn).
- **An extern array's alignment (Observed: a crash in the first difftest run).** clang assumes an `extern` array of
  16 bytes or more is 16-byte aligned (`movdqa` when it sums `rs_matrix_counters`), Rust aligns `[u64; 38]` to 8. Fixed
  with a `#[repr(C, align(16))]` wrapper. **For the lead:** `rs_pathfinding_counters` (`[u64; 26]`, search.rs) has the
  same latent problem; it has not crashed, presumably because nothing loads it with an aligned vector instruction yet or
  it happens to land 16-aligned (Inferred). Not changed (not this module's file).
- **`quaternion_slerp`'s endless loop** (above): the difftest keeps `t` finite and small.
- **rand (trace-only):** with the UCRT the `rand` state is per thread and not reachable to save and restore as
  `src/summonerfix/dualcall.c` does for msvcrt; so instead of saving it, the one function that draws (`set_random`) is
  trace-only. No other ported function or shim draws `rand`.
  **Update 2026-12-13 (helpers.md):** set_random is compared since: the glue saves the rand state before the Rust side, writes it back before the C++ and compares the end states (modern/repro_rand.h). All 38 functions are compared now.
- NaN payloads: as in the pilot, values that are NaN on both sides can differ in their bits (sign / payload), because
  an SSE operation keeps its first NaN operand and LLVM may swap the operands of a commutative operation. They count
  as equal (12,157-12,608 NaN values per 3.8 million cases). Most come from `normalized()` of a zero vector.

## Check results (Observed, 2026-12-13)

| Check | Result |
|---|---|
| `node tools/rust-matrix-difftest.mjs`, seeds 1-5, 100,000 cases x 38 functions each (3.8 s per seed) | **0 differences** |
| the same with `--naive` (control: cross products, 3-term sums and lerps rounded per operation), 20,000 cases | 153,405 differences in 15 functions (e.g. `operator*` 17,271, `rotate_between` 15,453, `matrix43_interpolate` 10,753); the 23 functions that do not use those helpers stay at 0, as expected |
| `--check-wrapper` (the glue in check mode, public names called as the game does), 2,000 rounds of 13 calls | every call returned the C++ result; the wrapper logged 0 differences |
| `--check-wrapper --naive` | every call still returned the C++ result; the wrapper logged 5,673 differences (`rust matrix: ... differs` lines with inputs, rate-limited as designed) |
| `cargo test --release` (src/rust/pathfinding) | 22 passed (5 of them this module's) |
| `link-build --config experimental --compiler clang --arch x64`, plain / `--rust` / `--rust-check` | unresolved 0; multiply defined 0 each; clang warnings 192 in all three (the glue adds none) |
| `link-build --config fixed` (VC6) | unresolved 0; multiply defined 0 |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --check src/decomp/vc6-matches.txt` | 5,618 matched, 0 lost (the rename windows leave the shipped text unchanged) |
| `node tools/check.mjs` | 0 errors, 0 warnings |
| `node tools/pathfinding-replay.mjs --no-run` (links the default-feature library, which now contains this module) | builds: its automatic stubs cover `Homogeneous_column` and the `rs_cb_matrix_*` shims (91 stubs), which it never reaches |

Coverage of the test: random matrices of six kinds (random values with inf / NaN / denormals, rotations with and
without noise, near the identity, near a half turn, zero rows or columns, equal rows, vertical forward vectors), random
quaternions, vectors and interpolation parameters; the shims go to the real vector, floatmath and quaternion units.

## Call rate and the check mode's cost (Inferred, 2026-12-13; not measured in the game)

The hot callers are the skeleton's: `character_instance::build_bone_matrices` calls `matrix43::operator*` once per
bone with a parent and `matrix43::set` (through `blend_bone_keys`) once per bone, and `setup_matrices_b` another
`operator*` per bone, for every visible character every frame; the vfx units add `set_product_4x4` /
`get_rotation` per effect, `gr_start_instance` one `multiply_transposed` per instance, and the AI and scripts
`set_from_angles` / `extract_angles` / `set_from_forward` per character. With about 30 bones and 5 to 20 visible
characters that is roughly **500 to 3,000 calls per frame**, so 50,000 to 300,000 per second at 100 fps. A compared call
costs both bodies plus copies and compares (Inferred: well under a microsecond), so the check mode should cost a few
per cent of frame time; the `5 s` counter lines give the real numbers. If it costs too much, `[Debug]
RustMatrixCheckEvery=N` compares only every Nth call of each function (the others run the C++ alone and count as C++
calls).

## Code lines (Observed, non-blank lines that are not `//` comments)

| Item | Code / total lines |
|---|---|
| The C++ unit (before the windows) | 616 code lines; about 560 of them in the ported functions (Inferred: the rest are constructors, data, includes) |
| The Rust (`matrix.rs`, layout mirrors and asserts, shims' declarations, exports) | 824 / 1,023 |
| Rust unit tests (`matrix/tests.rs`) | 147 / 166 |
| Glue (`modern/rust_matrix.cpp`) | 699 / 783 |
| Header (`engine/rust/matrix_rust.h`) | 108 / 147 |
| Rename windows in the unit | 41 lines added |
| Differential test (`matrix/difftest.cpp`, `tools/rust-matrix-difftest.mjs`) | 440 / 511 |

## What the lead must run in the game

1. Build in the main checkout with this branch merged: `node tools/link-build.mjs --config experimental --compiler clang
   --arch x64 --rust-check` (and `--rust`), copy the exe with its `.addr`, `.fixes` and `.map` into the 64-bit test
   folder.
2. `[Debug] ExperimentalLog=1` in the first `[Debug]` section. Optional: `RustMatrixCheckEvery=N` if the frame rate
   drops too far (default 1, every call compared).
3. Any run that shows characters animating exercises the hot functions: the walking script, the 48-level soak, a fight
   from `testsaves/` (summons and spells for the vfx's `set_product_4x4` / `get_rotation`).
4. In `experimental.log`: `rust matrix: ... differs` lines (expected none) and the `rust matrix: 5 s:` lines (per
   function Rust calls / C++ calls / differences, and the `NOT CALLED` lines). A grep of game, vsdk, modern and
   experimental for each name outside matrix.cpp found no caller of (Observed, 2026-12-13; a call through an unusual
   spelling would escape it): `multiply_by_transpose`, `rows_match`, `set_from_sincos` (the sin/cos constructor
   inlines it), `has_zero_axis`, `determinant`, `orthogonalized_from_fvec`, `orthogonalized`, `transpose`,
   `orthogonalize_b`, both `transpose_in_place`, `invert`, `set_from_forward_right`, `rotate_between`,
   `matrix43::equals` and the three interpolation functions. A `NOT CALLED` line listing those is expected; they are
   covered only by the differential test. `matrix::set_random` always shows 0 Rust calls in the check mode (it is
   trace-only), so it is on the Rust side's `NOT CALLED` line by design.
5. The `--rust` build against the plain one through `tools/repro-run.mjs` and `tools/trace-diff.mjs` (the repeatable
   runs): `set_random` is only tested there, and every animated frame depends on this module, so a first differing
   frame would point here quickly.

## Shared changes for the lead (not made: files outside this module's slot)

- `docs/tools.md` should get `tools/rust-matrix-difftest.mjs` (AGENTS.md: new tools go there).
- `[Debug] RustMatrixCheckEvery` is a new Debug key (Debug keys need no summonerfix.ini entry; check.mjs accepts it).
- `rs_pathfinding_counters` alignment (see Traps).
- Tools that link the whole crate (`pathfinding-replay.mjs`) now also see this module's C++ references; the replay
  tool's automatic stubs handle that (Observed). A per-module cargo feature would be cleaner once all five modules
  are merged.

## Open risks

- The game has not run any of it yet (Unknown: the real call rate, the frame-rate cost of the check mode, the
  functions the game actually calls).
- NaN bits: compared as equal. Harmless unless the game tests a NaN's sign bit somewhere downstream (Inferred: no
  such code seen).
- Threads: the depth guard is thread-local and the counters are not atomic. If the game calls matrix functions from a
  second thread, counts could be lost (harmless) but no comparison would be corrupted (Inferred).
- The aliasing rebase handles an argument that lies inside `this` (or inside `out` for
  `matrix43_set_interpolated`); two out-parameters of `extract_angles` / `get_axis_angle` pointing at the same float
  would show a false difference in the check mode (no caller does that, Inferred from the grep of the callers).
