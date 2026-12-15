# Rust port round 3: the module vecquat (the vector and quaternion maths), 2026-12-14

The engine's vector2 / vector3 maths (`vsdk/unnamed_vector_0x523f30.cpp`, Sum.exe 0x523f80-0x525650) and quaternion /
cquat maths (`vsdk/unnamed_quaternion_0x5225b0.cpp`, 0x522930-0x523d20). Ported to `src/rust/pathfinding/src/vecquat.rs`,
glue `src/decomp/modern/rust_vecquat.cpp`, header `src/decomp/include/engine/rust/vecquat_rust.h`, differential test
`tools/rust-vecquat-difftest.mjs` (C++ side `src/rust/pathfinding/src/vecquat/difftest.cpp`), unit tests
`src/rust/pathfinding/src/vecquat/tests.rs`, one scenario `tools/repro/vecquat-worldmap.txt`.

**Summary (Observed, 2026-12-14):** 81 of the 83 functions ported, all 81 compared in check mode (sampled: the first
2,000 calls of each function, then one in 64). The pre-port check found no error in the C++: the seven functions that
do not byte-match differ from the original only in instruction scheduling (x87 order read in full). Outside the game:
**0 differences in 40.5 million comparisons** (5 seeds x 100,000 cases x 81 functions, arguments aliased in about one
case in six), **81 of 81 per-function mutants caught**, three Rust-side negative controls caught. Not run in the game.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read, base checked, Sum.exe copied) | 16:39 |
| End of the pre-port check (seven non-matching functions read against Sum.exe and the VC6 listing; clang x64 assembly of both units read) | 16:45 |
| First build of the Rust (`cargo test`, 4 module tests passing) | 17:01 |
| First difftest run with 0 differences (first run; the mutant tool needed one fix, below) | 17:11 |
| 81 of 81 mutants caught, check-wrapper test and timings | 17:16 |
| Link builds and the sweep queued through the lock | 17:16 |
| Builds and sweep done (waits for the lock: 21 and 8 minutes) | 17:52 |
| End | 17:54 |

## Pre-port check (rust-port.md, "Before porting a module")

**Step 1, open functions (Observed: tags and `src/decomp/vc6-matches.txt`).** No `unsure`. Seven `likely`, and the
same seven are the unit's only `differs` entries: `vector3::random_unit_vector` 0x524650, `random_direction` 0x5246a0,
`random_direction_in_cone` 0x5246f0, `vector3_angle_and_axis` 0x5249e0 (vector unit, 47 of 51 match);
`quaternion::multiply` 0x522930, `cquat::multiply` 0x522a40, `cquat_squad` 0x523b10 (quaternion unit, 29 of 32 match).

**Step 2, read against the disassembly (Observed: `tools/vc6-compare.mjs --score --keep` listings beside
`tools/asm.mjs fn`).** For each, every x87 instruction of the VC6 listing was paired with the original's:
- the three random functions (distance 5): the same loads, `fmul` of frand by 2pi, `1 - z*z`, `fsqrt`, `r` stored to a
  float, `fcos * r`, `fsin * r`, with `a` kept on the x87 stack in both. The difference is `fmul st(0), st(1)` plus a
  later `fstp st(0)` against the original's `fmulp`: the same value. No fix.
- `vector3_angle_and_axis` (distance 2): the same three `normalized` calls in the same order, `dot`, `_CIacos`, the
  `fcomp` against 0 of `(a x b) . na`; only the place of the `fstp angle` among the argument pushes differs. No fix.
- `quaternion::multiply` (distance 2) and `cquat::multiply` (distance 20): the same products and conversions in the
  same order (`v1`, `v2`, `w1`, `w2`, cross, `v2 * w1 + v1 * w2 + c`, `w1 * w2` spilled to a float before
  `fsubr` of the dot, then `* 16383` and `_ftol` for the cquat); integer moves scheduled differently. No fix.
- `cquat_squad` (distance 12): the three slerps, `(1 - t) * t * 2` (`fadd st(0), st` both), the four `fild * 1/16383`
  stores and the `w == 0` test; scheduling only. No fix.

A note for the lead, not a fix (Inferred from the listings and the clang assembly): in both multiplies VC6 (and the
original) round `w1 * w2` to a float before subtracting the dot product, because the dot call spills the x87 stack;
the 64-bit build keeps the product in double. So the 64-bit build can differ from Sum.exe in the last bit of `r.w`
there. The Rust follows the 64-bit build (its reference), so no Rust test can see this; a dual call of `cquat::multiply`
(below) would.

**Step 3, undefined behaviour (Observed in the C++ and the clang assembly):**
- `cquat::normalized` / `cquat::normalize` (and `cquat_log_of_delta`, which inlines `normalized`): `16383^2 / sum`
  with `sum` the four squares in `int`. The sum overflows past 2^31 for long cquats (signed overflow, undefined);
  clang sums with wrap-around and divides **unsigned** (`div`, it assumes the sum is non-negative), so a wrapped sum gives
  scale 0. A zero sum (a zero cquat, or a sum that wraps to exactly 2^32) faults with the CPU's divide error. The Rust
  does the same: wrapping sum, the `div` instruction itself (inline asm), so it faults the same way; an event counter
  (`cquat sums wrapped`, in the report's total line) counts the wrapped sums. The difftest leaves zero sums out (20 of
  8.1 million cases per seed).
- `quaternion_slerp` / `cquat_slerp` (and both squads): `while (t < 0) t += 1; while (t > 1) t -= 1;` never ends for an
  infinite `t` or one of magnitude 2^24 or more (known since round 1). The Rust loops the same way; the difftest keeps
  `t` finite and small (NaN is tested: it skips both loops).
- `bounding_sphere_from_points`: the six extreme points are set one component each (`xmin.x = 1e8`, ...); their other
  components are read uninitialised when no point beats the start value (n = 0, or every coordinate NaN or beyond
  1e8). No caller in the source. The Rust starts those components at 0; the difftest keeps n >= 1 and the coordinates
  finite and below 1e7.
- Float to short conversions out of range (cquat results): undefined in C++, so clang lowers each site its own way:
  `packssdw` saturates, `cvttsd2si` / `pshuflw` + word store keeps the low 16 bits. The Rust copies the lowering per
  site (traps, below); random full-range cquats exercise both (control 1 below).
- No unbounded index: `get_major_axis` indexes its 3x2 table with the axis it has just written (0..2).

**C++ fixes:** none needed.

**Step 4 (dual calls against the original): request to the lead.** The checker copies `.data`/`.bss` and the caller's
stack, not the heap, so a function is listed only where its outputs are stack locals or globals:

| Function | Address, kind | Why it can be checked | Test save / scenario |
|---|---|---|---|
| `vector3::random_unit_vector` | 0x524650 `v` | `this` is a caller's local (combat.cpp 2409/2416, vfx emitter, vif) or the `snow_offsets` global; draws rand (copied) | `09-phoenix-rider.sav` (phoenix-console: 97,093 calls over the 49 reach runs) |
| `vector3::random_direction` | 0x5246a0 `v` | locals in ai_move, avoidance, the boss units, matrix::set_random | `pt-03-lenele-arrival.sav` (localize-levels) or `09-phoenix-rider.sav` |
| `cquat::multiply` | 0x522a40 (hidden result: the kind `hybrid.txt` gives) | its result is a caller's temporary (anim_track 104/105, cquat_log_of_delta); this one also shows the `w1 * w2` rounding above | `09-phoenix-rider.sav` (combat-phoenix) or the khosani-lab scenario's save |
| `cquat_squad` | 0x523b10 `v` | **only if** its `out` is a stack local in `anim_track` 231 (Unknown: the caller's argument; if it is heap pose data, the second call sees the first call's write and a false difference follows) | as `cquat::multiply` |
| `vector3_angle_and_axis` | 0x5249e0 `f` | reads only, result in st0 | only reached on the world map: `pt-03-lenele-arrival.sav` with `tools/repro/vecquat-worldmap.txt`'s exit |

Struck: `vector3::random_direction_in_cone` (no caller in the source; 0 calls in the 49 reach runs) and
`quaternion::multiply` (its only caller, `quaternion_log_of_delta`, has no caller). Their reading above stands alone.

## How the C++ side is wired

The README's window device, one window per unit: with `RUST_VECQUAT` each unit includes `engine/rust/vecquat_rust.h`
and `#define`s `vector2` / `vector3` (vector unit) or `quaternion` / `cquat` (quaternion unit) to the data-less derived
classes `vq_vector2_cpp` / `vq_vector3_cpp` / `vq_quaternion_cpp` / `vq_cquat_cpp`, and each ported free function to
`cpp_vq_<name>`, from just above the first ported function's address comment to just after the last one. The
constructors `quaternion(const matrix &)` / `quaternion(const matrix *)` and the four static initialisers stay outside
and keep the public classes. The derived classes inherit the constructors and `operator=` and convert from the base, so
the unchanged bodies compile (Observed: the clang x64 code of each reference body equals the plain build's but for
names and scheduling, compared instruction by instruction; six bodies call a public name instead of inlining, see the
next point). Without the define the preprocessed text is unchanged (the sweep below).

**A trap of the device (Observed in the assembly):** a reference body that calls a member on a temporary of the
*public* type calls the public name, because the header's operators return the public class: `(*a - *b).length_quick()`
in `distance_quick`, `(*to - *from).normalized()` in `direction_dot`, `.len()` / `.len_sq()` in `vector2_distance`,
`vector2_distance_squared` and `vector2_closest_point_on_segment`. In check mode such a call is nested, so the depth
guard sends it to the C++ body (correct). The difftest therefore compares the Rust against the **plain** units (no
windows), not against the reference bodies, so the reference is exactly the plain 64-bit build's code.

## The function ledger

The two units have 83 functions with a body in the source (51 + 32), plus four static initialisers and 14 header
COMDATs. **Ported + check mode (81):** every vector2 / vector3 member and free function of the vector unit (51), and
every quaternion / cquat member and free function of the quaternion unit except the two constructors (30). Names:
`VQ_FUNCTIONS` in `vecquat_rust.h`. **Ported, trace-only: none** (the four random functions are compared through the rand
accessor). **Left in C++:** `quaternion::quaternion(const matrix &)` 0x522610 and `quaternion(const matrix *)` 0x522790
(constructors, brief; they call the public `quaternion::normalize`, so its Rust runs from them); the static initialisers
of `vector3_zero`, `vector2_zero`, `cquat_identity`, `quaternion_identity` (data stays C++'s); the header inlines
(`vector.h`, `quaternion.h`: operators, `cross`, `dot`, `len`, ...), whose arithmetic the Rust repeats where the bodies use
them.

**Inlining in callers (Observed):** link-build compiles without LTO (`clangFlags` in `tools/link-build.mjs`: no `-flto`),
and every ported function is defined in its unit, not in a header, so no other unit has an inlined copy; every caller
calls the public symbol, which the glue defines. In the plain build clang inlines some of the units' functions into each
other (e.g. `normalize_length` into `vector3_normalized_dir`, `cquat::normalized` / `log` into `cquat_log_of_delta`); the
difftest's reference is that plain code.

**Coverage classes** (reach.md, the 49 runs on the C++ build; class (a) is pending the lead's plain against `--rust`
runs):
- (a), 42: vector unit 27 (`distance`, `distance_squared`, `project_onto_plane`, `vector2_closest_point_on_segment`,
  `vector2_segment_circle_intersect`, `vector2::len` / `len_sq` / `negate` / `normalize`, `vector3_normalized_dir`,
  `vector3_perp`, `vector3_rotate_about_axis`, `vector3::is_valid` / `is_zero` / `length_quick` / `normalize_length` /
  `normalize_safe_length` / `normalize_safe` / `normalize` / `normalized` / `random_direction` / `random_unit_vector` /
  `rotate` / `rotated` / `unrotate` / `unrotated` / `zero`); quaternion unit 15 (`cquat_dot`, `cquat_log_of_delta`,
  `cquat_slerp`, `cquat_squad`, `cquat::conjugate` / `exp` / `log` / `multiply` / `normalized`, `quaternion_dot`,
  `quaternion_slerp`, `quaternion::make_identity` / `normalize` / `to_matrix_b` / `to_matrix`). Note: `cquat::conjugate`,
  `cquat::normalized` and `cquat::log` were reached only inside `cquat_log_of_delta`; in the Rust that function runs the
  same Rust helpers (`cq_conjugate`, `cq_normalized`, `cq_log`), so their code runs, but their own export counters will
  show 0 (the export wrappers are class (b)).
- (b), 39: the other 39, each with its mutant caught. 37 have no caller in the source (grep of game, vsdk, modern,
  experimental, 2026-12-14); `vector3_angle_and_axis` and `vector3_project_onto_normal` have callers (the summon
  cutscene in spells.cpp 2165; the world map's marker and labels in unnamed_worldmap_automap 312 / 352) that no reach
  run hit; `tools/repro/vecquat-worldmap.txt` is written to reach the two automap calls (not run).
- (c): none.

## Check mode

- Both sides run on the caller's real objects: the bytes the call can write (`this`, the out-parameters; up to four
  ranges of up to 48 bytes) are saved on the stack, the Rust runs, its bytes are kept and the saved ones written back,
  the C++ runs, then results and bytes are compared (floats NaN-equal, shorts and ints exactly), and the rand state for
  the four random functions (`rg_rand_*`, modern/repro_rand.h). An output that is also an input is the same on both
  sides. Not `rg_snapshot`: it is a 64 KB static (not per thread), and the module record is `thread_local` as matrix's
  (the sound unit calls `vector3_normalized_dir`).
- What nested calls can write: the Rust side calls the matrix unit (`set_from_forward`, `set_from_unit_forward`, the
  angles constructor) through the shims on frame-local matrices, and `frand` (the rand state, restored). Matrix's own
  check mode, nested inside, restores what it changes. No other unit's code runs inside a comparison.
- **Sampling** (`[Debug] RustVecquatCheckEvery=N`, default 64; `RustVecquatCheckFirst=K`, default 2000): each function
  compares its first K outermost calls, then every Nth; the others run the C++ alone and count as C++ calls.
  Measured outside the game (Observed, `--bench` / `--check-wrapper --bench`, 2 million calls each, on the shared
  machine, so noisy): plain C++ against Rust per call: `vector3::rotate` 4.2 / 4.4 ns, `normalize` 12.7 / 14.7,
  `distance` 2.5 / 2.6, `cquat_slerp` 43 / 52, `to_matrix` 8.1 / 10.9. A compared call: rotate 13 ns, normalize 33,
  distance 6, cquat_slerp 115, to_matrix 44 (about 2.5 to 3 times the plain call). With N = 64: rotate 5.4, normalize 16,
  distance 4.3, cquat_slerp 64, to_matrix 19. Inferred cost in the game: reach.md counts about 2.3 billion calls of the
  module in 49 runs, about 47 million per 3,600-frame run (rotate 21 million, normalize 11 million); at N = 1 that is
  about 0.5 to 1 s of extra work per run, at N = 64 about 0.1 s. N = 1 is affordable for a dedicated check run; 64 keeps
  the check build close to plain speed and still compares about 700,000 calls per scenario.

## Traps found (Observed in the clang x64 assembly, each confirmed by the difftest or a control)

- **`CQUAT_TO_FLOAT` is a double.** `(1.0f / 16383.0f)` is folded in double under `-ffp-eval-method=double`:
  0x3f10004001000400, not the float 1/16383 widened (0x3f10004000000000). Same for `cquat_dot`'s `1.0f / (16383.0f *
  16383.0f)` (0x3e30008003001000). The control with the float constant gives 4,608 differences in 7 functions.
- **Float to short, per site:** saturating (`cvttpd2dq` + `packssdw`) in `cquat::multiply`, `normalized`, `normalize`,
  `exp` (and the `normalized` inlined in `cquat_log_of_delta`); wrapping (`cvttsd2si` or `pshuflw` + a word store) in
  `cquat::log`, `log_in_place`, `exp_in_place`, `cquat_slerp`, `set`. The control with the two swapped gives 18,156
  differences in 7 functions (`exp`, `normalized`, `normalize` never leave the short range, so they cannot tell).
- **The unsigned division** of `cquat::normalized` (above). The control with a signed division: 24 differences.
- **Math calls follow the argument's type:** `atan2` (double) in `cquat::log` / `log_in_place` (its second argument
  `w * CQUAT_TO_FLOAT` is a double expression) but `atan2f` in `quaternion::log`; `sin` (double) of `(1 - t) * omega` in
  the slerps but `sinf(omega)`; `sqrtss` for `sqrt(float variable)` (bounding sphere, segment-circle, cquat scale),
  `sqrtsd` for the sums of squares. The Rust calls the CRT's `sinf`, `cosf`, `acosf`, `atan2f`, `atan2`, `sin`.
- **Folded compares:** `a > 1.0e-10f` on the rounded float is compiled as the unrounded double against
  0x3ddb7cdfefffffff (the float constant plus just under half an ulp); the same result, so the Rust compares the float.
- **Near-twins differ:** `rotated` sums left to right, `unrotated` sums the last two products first (D15200); the Rust
  has a function for each.
- **The mutant tool's first run missed 4 of 81** because the definition offset was counted with LF line ends in a CRLF
  file, so the change landed in the previous function; fixed (the definition is found by text), then 81 of 81.

## Check results (Observed, 2026-12-14)

| Check | Result |
|---|---|
| `node tools/rust-vecquat-difftest.mjs --cases 100000 --seed 1..5` (plain units against the Rust, 81 functions) | **0 differences** in 8,099,977 to 8,099,984 cases per seed (16 to 23 left out per seed: zero cquat sums); 22,519 to 23,089 wrapped cquat sums per seed, all equal |
| `--mutate all` (one mutant per function, 20,000 cases each) | **81 of 81 caught** (84 to 20,000 differences each) |
| Rust-side controls (temporary edits, restored): shorts saturate/wrap swapped; `CQUAT_TO_FLOAT` as the float; signed division | 18,156 / 4,608 / 24 differences |
| `--check-wrapper --cases 5000` (units with the windows, glue in check mode, every call compared) | every public call returned the reference's result (0 of 405,000); the glue logged 0 differences |
| the same with the swap control | still 0 wrong results; the glue logged 4,574 differences (`rust vecquat: cquat::multiply differs ...`) |
| `cargo test --release` (src/rust/pathfinding) | 61 passed (4 of them this module's) |
| `link-build --config experimental --compiler clang --arch x64`: `--rust` / `--rust-check` / plain (through the lock, 17:37-17:44) | unresolved 0; multiply defined 0 each; clang warnings 192 (as before) |
| `link-build --config fixed` (VC6) | unresolved 0; multiply defined 0 |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --only "unnamed_[vq][a-z]*_0x52" --check src/decomp/vc6-matches.txt` (the two units) | 76 match, 7 differ (the seven above), **0 lost** (a first try with `a\|b` in the regex failed: the lock's shell took the `\|` as a pipe) |
| `llvm-nm` of the `--rust` objects | `vector3::rotate`, `distance`, `cquat_slerp` defined only in `modern_rust_vecquat.obj`, not in the units' objects |

## Code lines (non-blank lines that are not `//` comments; Observed)

| Item | Code / total lines |
|---|---|
| The two C++ units before the windows | 1,010 (510 + 500); about 920 of them in the ported functions (Inferred: the rest are the two constructors, data, includes) |
| The Rust (`vecquat.rs`) | 1,280 / 1,427 |
| Rust unit tests (`vecquat/tests.rs`) | 117 / 132 |
| Glue (`modern/rust_vecquat.cpp`) | 623 / 688 |
| Header (`engine/rust/vecquat_rust.h`) | 304 / 339 |
| Rename windows in the units | 89 lines added |
| Differential test (`vecquat/difftest.cpp`, `tools/rust-vecquat-difftest.mjs`) | 912 / 1,006 |

## What the lead must run

1. Merge, then `node tools/link-build.mjs --config experimental --compiler clang --arch x64 --rust` and `--rust-check`;
   copy each exe with its `.addr` (and `.fixes`, `.map`) into the test folder.
2. Every scenario, plain against `--rust` (`tools/repro-run.mjs`, `tools/trace-diff.mjs`): every position and
   orientation goes through this module, so a first differing frame would show quickly. Add
   `tools/repro/vecquat-worldmap.txt` (save `pt-03-lenele-arrival.sav`) for the world map's two functions.
3. `--rust-check` with `[Debug] ExperimentalLog=1`: `rust vecquat: ... differs` lines (expected none) and the `5 s`
   lines. Optionally `RustVecquatCheckEvery=1` for one full run. Expected NOT CALLED: the 37 functions with no caller,
   plus the export counters of `cquat::conjugate` / `normalized` / `log` (run inside `cquat_log_of_delta`).
4. The step-4 dual calls above, if the 45-minute budget allows.
5. After each merge batch: `node tools/rust-vecquat-difftest.mjs` and `--mutate all` (2.3 s and about 60 s), and the
   matrix difftest (it links these units as plain C++; unchanged by this module, Inferred).

## Shared changes for the lead (not made: files outside this slot)

- `docs/tools.md` should get `tools/rust-vecquat-difftest.mjs`.
- `[Debug] RustVecquatCheckEvery` / `RustVecquatCheckFirst` are new Debug keys.
- `tools/rust-mutants.mjs` has no vecquat table; the difftest carries its own (`--mutate`), as ghost_rider's does.

## Open risks

- Not run in the game (Unknown: the real call rates and the check build's frame-rate cost; the estimate above is
  Inferred from reach.md and out-of-game timings).
- The `--rust` build adds one call (the public C++ name, then the Rust export) to each of about 47 million calls per
  scenario; out of the game the Rust costs 0 to 3 ns more per call than the C++ (Observed, noisy).
- NaN payloads count as equal (harmless unless the game tests a NaN's sign bit; none seen, Inferred).
- Threads: the depth guard is per thread; the counters are shared and not atomic (a lost count is harmless).
- A divide fault in `cquat::normalized` ends the game in both builds; the Rust's comes from the same instruction, but
  inside Rust code (a crash report names a different place).

## Round 4 step 0 (2026-12-15): cquat::multiply against the original, D27204

Round 3 left one item open (pre-port check above): does the 64-bit build's `cquat::multiply` 0x522a40 differ from
Sum.exe, whose VC6 path matched in 60 dual calls? **It does, in three places, and D27204 fixes it in the 64-bit build
and in the Rust.**

**The test (Observed).** Out of the game, in the round's scratch folder (not committed): a small `main` that reads
pairs of cquats from a file and writes `a.multiply(b)`, linked once with the unit compiled by VC6 8966 with the
unit's own flags (`/Ox /Ob0 /GX /MT /Ow`, run at the 53-bit precision the game uses) and once with the unit compiled
by clang for x64 with link-build's flags (`-ffp-eval-method=double -O2`, `MODERN_BUILD`). Inputs, 1,000,000 pairs per
seed, four kinds in turn: two random unit quaternions scaled to 16383 (as animation keys), a small rotation (up to 0.2
per component) times a unit key, two near-identity deltas (0.02), and random shorts over the whole range. In-game
inputs: see the recording below. The VC6 build is
the reference because it matched the original in round 3's dual calls; the listing reading below says why.

| Inputs (5 seeds x 250,000 each) | x64 before D27204: products with a different short | x64 with D27204 |
|---|---|---|
| unit x unit | 593 (x 122, y 124, z 105, w 242), always by one | 0 |
| rotation 0.2 x unit | 424, by one | 0 |
| delta 0.02 x delta 0.02 | 63, all in w | 0 |
| full-range shorts | about 3,100 per seed; about 2,950 of them by more than one (out-of-range results: saturated against wrapped) | 0 |

So about one product of unit cquats in 2,100 came out one off. **Why (Observed):** a JavaScript model of the
product in eight forms (the constant as a float or a double; `w1 * w2` rounded or not; the dot rounded or not)
matches the VC6 build in all 750,000 unit cases of seed 1 only as *float constant, `w1 * w2` rounded to a float, dot
unrounded*, and the x64 build only as *double constant, `w1 * w2` in double, dot rounded to a float*. The binary
agrees with the VC6 form: `fmul dword [0x581d78]` (0x38800200, the float 1/16383) for all eight components, `fstp` of
`w1 * w2` to a float local before the call of vector3::dot (0x522b7b), and dot (0x4b24f0) returns its z + y + x
sum in st0 without a store. The x64 build's three differences: `CQUAT_TO_FLOAT` is folded in double (the trap
listed above), the product stays in double, and the inlined `dot` rounds its float return. The x, y, z differences
come from the constant alone.

**The fix (D27204, DECISIONS.md).** Under `MODERN_BUILD` only, in `cquat::multiply`: the multiplier is
`(float)CQUAT_TO_FLOAT`, `w1 * w2` goes through a float local, the dot is written out (z, y, x), and the four
conversions are `(short)(int)`, the low 16 bits as the original's `_ftol` and word store. The last part was needed
because the first form of the fix moved clang's lowering of the undefined out-of-range `(short)` in the copy of
multiply that clang inlines into `cquat_log_of_delta` (x and y no longer narrowed to 16 bits at all, z and w wrapped;
the standalone multiply saturated): the difftest showed about 3,000 differences per seed there, all from full-range
inputs. With the conversions through `int` the behaviour is defined and the same everywhere. Unit cquats never leave
the range, so this part changes nothing in the game (Inferred). The Rust `cq_multiply` has its own constant
`CQ_MULTIPLY` (the float widened), the float product, the written-out dot and `trunc16`; the other functions keep
`CQ`.

**Checks (Observed, 2026-12-15):**

| Check | Result |
|---|---|
| out-of-game test above, the final C++ | 0 differences in 5,000,000 products (5 seeds), all four kinds |
| `node tools/rust-vecquat-difftest.mjs --cases 100000 --seed 1..5` | 0 differences in every row (81 functions), each seed |
| `--mutate all` | 81 of 81 caught (the multiply mutant's text updated to the new `(short)(int)` line) |
| `--check-wrapper` | 0 differences |
| `cargo test --release` (src/rust/pathfinding) | 97 passed |
| `VC6_STRICT=1 node tools/vc6-sweep.mjs --check src/decomp/vc6-matches.txt` | 5,618 match, **0 lost** |
| `link-build --config experimental --compiler clang --arch x64`, plain and `--rust-check` | unresolved 0; multiply defined 0 each (clang warnings 192 and 196, none in the quaternion unit) |

**In-game inputs (Observed, 2026-12-15).** A recorder build of 0x522a40 (scratch copy, VC6 hybrid DLL in Sum-orig.exe,
never committed) wrote the inputs of every call to a file; with it, the dual call of the first 60 calls gave 60 same.
In 09-phoenix-rider (the intro and two minutes of the fight, no input) the function ran only about 60 times, all in
the first half minute; 56 calls were recorded (33 distinct pairs, all unit cquats, many a key times its conjugate or
the identity). Through the test programs: **2 of the 56 differ before D27204, 0 after.** Both are a key times the
identity (0, 0, 0, 16383): the original gives (-12479, -2473, -1832, 10156) for the key (-12480, -2474, -1833,
10156), the old x64 build (-12479, -2474, -1833, 10156). Products by the identity and by a conjugate land on exact
integers, where the smallest rounding difference changes the truncated short, so the game hits the difference far
more often than random unit cquats (1 in 2,100) suggest (Inferred from these 56 calls; the rate over a whole game is
Unknown).

**Left open:** the other cquat functions of the 64-bit build (`cquat_slerp`, `cquat::log` / `exp` / `normalized`,
the header's cquat-to-quaternion conversion, `cquat_dot`'s constant, the skeleton unit's uses) still multiply by the
double-folded constant, where the original multiplies by the float at 0x581d78 (Inferred from the header: the same
macro; not tested, so whether each one differs is Unknown). `quaternion::multiply` 0x522930 has the same
`w1 * w2` / dot pattern, but its only caller has no caller (struck above), so it was not changed.
