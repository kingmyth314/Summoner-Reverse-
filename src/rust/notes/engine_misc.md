# Rust port round 7: the module engine_misc (ten small engine units), 2026-12-16

The units: `vsdk/console.cpp` (the console tokenizer), `vsdk/unnamed_anim_track_0x550660.cpp` (anim_track),
`vsdk/unnamed_bezier_0x558a30.cpp` (Bezier curve, Catmull-Rom spline), `vsdk/unnamed_bitarray_0x55bd80.cpp` (BitArray),
`vsdk/unnamed_floatmath_0x542500.cpp`, `vsdk/unnamed_ix_0x53ac20.cpp` (intersection tests),
`vsdk/unnamed_lfsr_0x559db0.cpp` (the file cipher), `vsdk/unnamed_movement_0x531d20.cpp` (the debug camera's slew),
`vsdk/unnamed_perlin_0x546d00.cpp` (Perlin noise), `vsdk/unnamed_vif_0x5329f0.cpp` (the vif particle systems).

Files: Rust `src/rust/pathfinding/src/engine_misc.rs` and `engine_misc/{console,anim,math,ix,movement,vif}.rs`; glue
`src/decomp/modern/rust_engine_misc.cpp`; header `src/decomp/include/engine/rust/engine_misc_rust.h`; differential
test `tools/rust-engine_misc-difftest.mjs` with `src/rust/pathfinding/src/engine_misc/difftest.cpp`.

**Summary (Observed, 2026-12-16):** 70 of 139 functions ported (63 compared in check mode, 7 trace-only), 15 left in
C++, 54 not ported (no caller in the source, or the script editor only). No C++ fix; no settle site. Difftest 0
differences on five seeds, 70 of 70 mutants caught; `--rust` / `--rust-check` build clean. Not run in the game.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief, plan, base 20682d9, Sum.exe and hybrid-addrs.txt copied) | 19:45 |
| End of the pre-port check (13 non-matching functions; the clang x64 assembly of the ten units dumped) | 20:00 |
| Rename windows committed; sweep, plain x64 and fixed builds queued | 20:03 |
| First build of the Rust (`cargo build`) | 20:14 |
| Difftest written, first run queued | 20:27 |
| `--rust` build clean (lock waits 6-10 minutes per call) | 20:49 |
| First difftest run (0 differences but two harness errors) | 20:41 |
| `--rust-check` build clean | 21:02 |
| Five seeds 0 differences, 69 of 70 mutants | 21:18 |
| Ledger re-verified, check-wrapper test, box stand-ins; 70 of 70 mutants, both builds clean | 21:31 |

## Pre-port check (rust-port.md, "Before porting a module")

**Step 1, open functions (Observed: the Confidence tags and `src/decomp/vc6-matches.txt`).** 139 compiled functions in
the ten units; 126 byte-match. The 13 that do not are exactly the `likely` / `unsure` ones (plus two header COMDATs of
the ix unit, `vector3::operator+(float)` / `operator+=(float)`, tagged likely but not in the sweep):

| Address | Function | Tag | Sweep distance (`vc6-compare --score`) | Ported |
|---|---|---|---|---|
| 0x5506e0 | anim_track::calc_rot_tangents | likely | 2 | yes |
| 0x558f40 | spline::eval | likely | 8 | yes |
| 0x542500 / 0x542540 / 0x542590 | fast_inv_sqrt / fast_sqrt_refined / fast_sqrt | likely | 22 / 8 / 8 | no (no caller) |
| 0x542830 | float_format_buf | likely | 80 | no (no caller) |
| 0x53b130 | ix_ray_quad | likely | 4 | no (no caller) |
| 0x53bb50 | ix_sphere_polygon_edge | unsure | 126 | yes |
| 0x53c610 | ix_box_oriented_box_oriented | likely, 3 tests unsure | 32 | no (no caller) |
| 0x53d8f0 | seg2d_intersect | likely | 62 | yes |
| 0x532a20 | vif_compact_particles | likely | 269 | yes |
| 0x532f40 | vif_emitter_update | unsure | 8 | yes |
| 0x533aa0 | vif_record_get_bounds | likely | 16 | yes |

**Step 2, read against the disassembly (Observed: `tools/asm.mjs fn` beside the VC6 listings of
`tools/vc6-compare.mjs --score --keep`).**
- `ix_sphere_polygon_edge` (distance 126, the largest of the ported): read instruction by instruction. The same
  dot products into the same locals, `qa`, `qb`, the discriminant in the same term order, the swap, the -0.05 .. 0
  window to 1e-6, the `t0 < best` test, `u` against 0 and 1 falling through to the vertex case, the vertex case's
  `t0 > t1` choice and range tests, `near_pt = *a`, and the shared tail. The distance is the block layout the comment
  names. One difference that is not layout: for a NaN `t0` the original takes the `t0 < -0.05` branch (x87 unordered
  sets C0) and may fall through to the vertex case, where the C++ returns false at `!(t0 < best)`. NaN arises only from
  inf - inf; no fix (Inferred: unreachable with finite level geometry). No C++ change.
- `seg2d_intersect` (62): the original works in the argument slots and keeps `ex`, `ey` and `den` on the x87 stack (it
  divides `s` by the unrounded `den`, then tests the stored float `den` against 0 a second time); VC6 makes a frame.
  The same expressions and branch order. **A rounding divergence of the 64-bit build (Inferred):** the C++ stores
  `den` to a float before the division, so the 64-bit build divides by the rounded value where the original divides by
  the x87 value. Not fixed (the 64-bit build is the port's reference); left to the dual call requested below.
- Likewise in `ix_sphere_polygon_edge` the original keeps `disc` and `s` (and the vertex case's `t1`) on the x87
  stack, where the C++ rounds them to float: a 64-bit rounding divergence (Inferred), for the dual call.
- `vif_compact_particles` (269): read in full. The live/free sentinels at +0x10 / +0x40 of the record, the particle
  links at +0x1c / +0x20, the signed division by 48 (`imul 0x2aaaaaab`, `sar 3`), `- shift`, `* 48 + new_base`,
  `first` stored as a dword masked to 16 bits, `particles = top + offset`. The same semantics; the distance is
  register allocation. No fix.
- `calc_rot_tangents` (2: one `movsx` moved), `spline::eval` (8: the two pops), `vif_emitter_update` (8: `fsubr` the
  comment names), `vif_record_get_bounds` (16: an argument-slot choice): scheduling only, as their comments say; the
  float order of each was compared at the differing offsets. No fix.
- Not ported, not read beyond the sweep's report: the fast_sqrt family, float_format_buf, ix_ray_quad,
  ix_box_oriented_box_oriented (no caller in the source, below).

**C++ fixes: none.**

**Step 3, undefined behaviour (Observed in the C++ and the clang x64 assembly):**
- `anim_track::get_rotation` before the first key of a one-key track reads key 1, past the array (known, NOTES.md);
  `vif_curve__evaluate` on a curve with count 0 reads `values[-1]`; `spline::set_points` with n = 0 reads
  `points[-1]`; `ix_point_in_polygon` always reads `verts[2]` (its callers pass n = 3). The Rust reads the same memory
  (raw pointer arithmetic on the C++'s objects), so it behaves as the C++ does. Not settled; no never-written read.
- `make_lowercase_token` lowers bytes past the NUL up to the next NUL, and `read_word` / `read_quoted_string` have no
  length limit (a word of more than 127 characters runs past `token[128]` into the next statics; execute_command_line
  limits a line to 254). The Rust writes through the same pointers: the same bytes change.
- Integer overflow: `factorial` (n > 12), the key time differences of anim_track: wrapping in the Rust, as clang
  compiles the C++ (`imul`, `sub`).
- Float to integer: `(short)` in calc_rot_tangents is `cvttpd2dq` + `packssdw` (saturating, Observed in the
  assembly); `(int)` elsewhere is `cvttss2si` / `cvttsd2si` (int indefinite out of range): `crate::glue::cvtt`.
- Checked candidates that are **not** never-written reads: `attract` in vif_emitter_update (written and read under
  the same two flags), `log_prev` in calc_rot_tangents (read only when key >= 0, and every caller passes 0 .. n-1),
  `te` and `hit_pt` in ix_sphere_polygon (written by the callee before every read), the ix function-local
  `static vector3` temporaries (written before read on every path; the Rust uses locals).
- **No settle site added** (no `SETTLE_UNINIT` build needed for this module).

**Step 4 (dual calls against the original): requested** in `R7\dual\requests.md` (2026-12-16): the non-matching
spline::eval, seg2d_intersect, ix_sphere_polygon_edge, vif_record_get_bounds, vif_compact_particles,
vif_emitter_update (static records only), and the float functions tcb_ease, the three anim_track getters,
atan2_fast, frand_range, frand, perlin_noise3, smooth_approach_exp, each with its test save. Struck: calc_rot_tangents
(writes the track's heap arrays), init_tangents, relocate, vif_instantiate_level / vif_record_release (heap or level
records), and the never-reached non-matching functions (no caller in the source).

## The scope ledger (round7-plan.md; reach-r6.md's reasons checked by reading the callers)

**70 ported against the plan's 106.** The plan counted 33 not ported for this lane. Reading the callers by receiver
type (the survey's reasons are a name scan) moves 21 more functions to "no caller in the source"; the ledger below has 54
not ported. Observed with untruncated greps over every .cpp, .h and .rs of src/decomp and src/rust (2026-12-16, 21:30;
an earlier pass had cut its output short): the only references to the 21 are their own definitions and declarations,
plus the script editor for ix_ray_box_oriented; for BitArray, the receivers (`frames_data` through frame_bit, the
lights' `on.get` and `on.relocate`) call only get and relocate:
- **BitArray** `alloc`, `attach`, `fill`, `set`: the survey's callers (packfile_init, snow_update, LoadSettings, the
  decals, the shadows, `ds_*`) call members of other classes with these names; nothing in the source calls them on a
  BitArray (the effect files are relocated in place, the only uses are `get` through vfx_mesh::frame_bit and the
  lights' `on`, and `relocate`, inline). `all_equal`, `alloc_from_pool`: no caller (survey).
- **floatmath** `fast_inv_sqrt`, `fast_sqrt_refined`, `fast_sqrt`, `float_to_int_round`: declared in the unit's header,
  called nowhere; `float_wrapper::set` / `get`: the type is used nowhere (the survey's callers are other classes'
  `set` / `get`). The ten of the survey: no caller.
- **bezier** `bezier4::eval`, `bezier_bernstein3`: bezier4 is constructed nowhere (the survey's callers are the vfx
  channel `eval`s of other classes); `set_points_array`: no caller (survey).
- **ix** `ix_ray_box_oriented` and `ix_ray_boundingbox` (only the script editor's `script_editor_ray_hit_object`, through
  the first); `ix_boundingbox_boundingbox`, `ix_linesegment_box_oriented`, `ix_sphere_box_oriented` (declared in ix.h,
  called nowhere); `ix_point_boundingbox`, `ix_ray_plane_point`, `ix_ray_plane_t`, `ix_linesegment_plane_front_t`
  (called only by functions that have no caller: ix_point_box_oriented / ix_sphere_box_oriented, ix_ray_quad,
  ix_ray_parallelogram, ix_linesegment_triangle_front / ix_sphere_plane_front). The 16 of the survey: 15 with no
  caller and `ix_ray_sphere` (script editor only).
- **perlin** `perlin_noise1`, `perlin_noise2`; **vif** `vif_min_nonzero_float`, `vif_stub_ret_533c60`: no caller (survey).

The survey's other reasons hold (Observed by reading the callers): `cmd_print_to_file`, `cmd_script`,
`cmd_movement_vel_change` only through their console_command objects; `load_script` only from cmd_script;
`read_quoted_string` from get_token on a quote; `calc_scale_controls` from init_tangents (skeleton and cutscene
camera tracks have no scale keys, Inferred: unreachable in the game); `lfsr_cipher` from File::read / File::write on
an encrypted slot; `bezier::eval` / `blend` / `set_points` / `factorial` from the character mesh's curve
(`unnamed_ca_mesh_0x50af80.cpp`, through ca_mesh's shims).

## The function ledger

139 functions: **70 ported** (63 compared in check mode, 7 trace-only), **15 left in C++**, **54 not ported**.

Coverage classes (coverage.md): (a) reached by a scenario of reach-r6.md (the lead runs it plain vs `--rust`);
(b) covered by the difftest with a caught per-function mutant; (c) unverified. Every function in (a) also has a
mutant in the difftest.

| Unit | Function | Ported | Check mode | Class |
|---|---|---|---|---|
| console | set_command_line | yes | compared | a, b |
| console | get_next_char, skip_whitespace, make_lowercase_token, read_word, read_quoted_string | yes (Rust-internal) | through get_token | a, b |
| console | get_token | yes | compared | a, b |
| console | print_to_console | yes | compared (empty) | a, b |
| console | init_char_types, build_char_types (internal) | yes | compared | a, b |
| console | console_set_font | yes | compared | a, b |
| console | load_script | yes | trace-only (files, runs commands) | a (missing-file path only), b |
| console | console_command::console_command | left in C++ | constructor | |
| console | execute_command_line | left in C++ | setjmp | |
| console | process_command | left in C++ | longjmp to execute_command_line's frame | |
| console | console_printf | left in C++ | variadic | |
| console | cmd_print_to_file | left in C++ | a File local (destructor) | |
| console | cmd_script | left in C++ | calls process_command, which can longjmp across its frame | |
| anim_track | calc_pos_controls, calc_rot_tangents, get_rot_time_range, init_tangents, relocate | yes | compared | a, b |
| anim_track | get_position, get_rotation, get_scale, eval_scale_bezier, tcb_ease | yes | compared (sampled) | a, b |
| anim_track | anim_track_eval_pos_bezier, anim_track_interp_rotation | yes (Rust-internal; static in the C++) | through get_position / get_rotation | a, b |
| anim_track | calc_scale_controls | yes | compared | b |
| bezier | spline::set_points, spline::eval | yes | compared | a, b |
| bezier | bezier::set_points, bezier::blend, bezier::eval, factorial | yes | compared | b |
| bezier | bezier4(), bezier4(a, b, c, d), bezier(), bezier(n, pts), spline(), spline(n, pts) | left in C++ | constructors | |
| bezier | bezier4::eval, bezier_bernstein3, bezier::set_points_array | not ported | no caller | |
| bitarray | get | yes | compared (sampled) | a, b |
| bitarray | free | yes | trace-only (operator delete) | b |
| bitarray | BitArray(), ~BitArray() | left in C++ | constructor / destructor | |
| bitarray | alloc, attach, fill, set, all_equal, alloc_from_pool | not ported | no caller | |
| floatmath | frand, frand_range, atan2_fast | yes | compared (sampled; frand / frand_range with the rand state) | a, b |
| floatmath | cross_2d | yes | compared | b (matrix3::invert, never reached) |
| floatmath | the other 16 | not ported | no caller | |
| ix | ix_ray_polygon, ix_point_in_polygon, ix_sphere_polygon_plane, ix_sphere_polygon_edge, ix_sphere_polygon, ix_ray_plane, ix_linesegment_boundingbox, ix_slab_clip, seg2d_intersect, ix_point_linesegment | yes | compared (sampled) | a, b |
| ix | the other 25 | not ported | no caller (24) / script editor (ix_ray_sphere) | |
| lfsr | set_key, get_key, crypt | yes | compared | b (only on an encrypted file slot; no scenario known) |
| movement | movement_init, smooth_approach_exp | yes | compared | a, b |
| movement | movement_read_controls | yes | trace-only (key_down_time keeps per-key timer state) | a, b |
| movement | cmd_movement_vel_change | left in C++ | calls process_command (longjmp) | |
| perlin | perlin_init, perlin_normalize2, perlin_normalize3, perlin_noise3 | yes | compared (noise3 sampled; init with the rand state) | a, b |
| perlin | perlin_noise1, perlin_noise2 | not ported | no caller | |
| vif | vif_compact_particles, vif_emitter_spawn_point, vif_records_reset, vif_reset_all, vif_emitter_update, vif_record_release, vif_record_get_bounds, vfx_desc21c::relocate, vif_curve__evaluate, reloc_ptr | yes | compared | a, b |
| vif | vif_draw_particles | yes | trace-only (gr) | a, b |
| vif | vif_instantiate_level | yes | trace-only (operator new, printf) | a, b |
| vif | vfx_desc21c::load_bitmap | yes | trace-only (bm_load) | a, b |
| vif | vif_min_nonzero_float, vif_stub_ret_533c60 | not ported | no caller | |

## How the C++ side is wired

- The README's window device. Member functions: the class name is `#define`d to a data-less derived class
  (`anim_track_em_cpp`, `bezier_em_cpp`, `spline_em_cpp`, `BitArray_em_cpp`, `lfsr_cipher_em_cpp`,
  `vfx_desc21c_em_cpp`) around the ported members only (the constructors keep the public class). Free functions:
  `#define name cpp_name` around the definition.
- **console.cpp's statics (no precedent; the narrowest change found):** set_command_line and get_token are `static`
  and are called by C++ that stays C++ (execute_command_line, process_command). Under the define their forward
  declarations are replaced by `#define set_command_line engine_misc_set_command_line` (and get_token), the glue's
  public functions, and their bodies become `cpp_engine_misc_*` with a `#define static` window around each
  definition (no static local inside). The other tokenizer statics (get_next_char ... read_quoted_string,
  build_char_types) are untouched C++, reached only from those two bodies; the Rust has its own copies. The
  tokenizer's file statics (`token`, `token_write_ptr`, `char_types`, ...) stay console.cpp's: one function under the
  define, `engine_misc_console_statics`, hands their addresses to the glue and the Rust. The sweep of the unit stays
  0 lost (below), so the shipped bytes do not change.
- The shims are `engine_misc_cb_*` (extern "C", in the glue); the Rust exports are `rs_engine_misc_*`.
- Data stays C++'s: vif's pools and records, perlin's tables, movement's globals, console's statics are the C++
  globals, read through extern statics (or the accessor).

## Check mode

Rust first, then the C++ on the restored snapshot (rust_glue.h), the C++'s result returned. Snapshots: each
function's outputs (the out pointers, the written members), and for the state functions the globals they write: the
tokenizer statics (get_token, set_command_line), `char_types`, perlin's tables (with the rand state), the vif pools
and records (`vif_reset_all`, `vif_compact_particles`: 311 KB, so `RG_SNAP_BYTES` is 0x50000 in this glue), a
record and its particle range (vif_emitter_update, with the rand state), the record ring (vif_record_release).
init_tangents and lfsr_cipher::crypt fall back to the C++ alone when their arrays exceed half the snapshot.
**The report's NOT CALLED line (C++ side) always lists the eight Rust-internal helpers** (get_next_char,
skip_whitespace, make_lowercase_token, read_word, read_quoted_string, build_char_types, anim_track_eval_pos_bezier,
anim_track_interp_rotation): they have no public C++ name, so the glue never counts a C++ call of them. Expected.
vif_emitter_update and vif_record_release fall back to the C++ alone when a record's particles exceed half the
snapshot, as init_tangents does.
**Sampling:** every compared function runs both sides on its first 2,000 calls, then one in 64 (the hot ones run
millions of times a run: reach-r6.md); `EM_CHECK_FIRST` / `EM_CHECK_EVERY` in the environment change it.
**Nested modules:** the Rust calls the vecquat, matrix and character_instance modules through their public C names;
their own check modes run nested. compute_bone_matrix fills character_instance's bone cache, which the snapshot does
not cover; the second side then reads the cached matrix, the same value it would compute (Inferred from
build_bone_matrices: the cache is keyed by frame).

## Traps found (Observed in the clang x64 assembly, 2026-12-16)

- **Constant expressions of float literals are folded in double**: `1.0f / 127.0f` (the anim key accessors),
  `1.0f / 16383.0f` (unpack_short4), `1.0f / 255.0f` (the vif fog) are the double quotients, and the product is
  rounded to float. A Rust `1.0f32 / 127.0` would differ in the last bit.
- **`(short)` in calc_rot_tangents saturates** (`cvttpd2dq` + `packssdw`): out-of-range tangents give +-32767/-32768,
  not the low 16 bits.
- **`(double)(1.0f - t)` keeps the double** (bezier::blend's pow argument is not rounded to float first);
  `atan(y / x)` in atan2_fast takes the unrounded double quotient; `(int)(remaining / interval)` in vif_emitter_update
  truncates the unrounded double quotient.
- **A sum compared unrounded**: `b + alpha <= 1.0f` in ix_point_in_polygon is `addsd` + `ucomisd` against 1.0 (the
  sum is not rounded to float), and `1.0f - ease_to > t` in tcb_ease likewise. clang folds the other float compares
  of rounded values into constants (`beta > 1.0f` against 1 + half an ulp; `alpha >= 0` against minus half the
  smallest denormal), which equals comparing the rounded float: the Rust compares the float.
- **`floor(t)` of a float is `floorf`** (C++ overload), spline::eval; `t - i` is an int converted to float, then a
  float subtraction (`cvtdq2ps`, `subss`), also in perlin's `r0`.
- A module loaded with `#[path]` (the difftest's crate root) looks for its `mod x;` files beside itself: engine_misc.rs
  names each submodule's path (`#[path = "engine_misc/x.rs"]`), which works for cargo and for the stand-alone crate.
- The difftest's first run showed two harness errors (struct padding compared in the movement state; the level
  record's particle links measured against copies of the record), not port errors.

## Check results (Observed, 2026-12-16)

- **Difftest** (`node tools/rust-engine_misc-difftest.mjs --cases 20000 --seed S`): **0 differences** on seeds 1-5, every
  row (62 rows; the Rust-internal helpers are compared through their callers). The cases mix sane values with
  specials (0, -0, NaN, infinity, 1e-20, 3e30). The vif rows build random pool states through the C++ (reset,
  instantiate static and heap records, updates, releases) and compare the whole pools, the records, the counters, the
  rand state and the gr call log.
- **Mutants** (`--mutate all`): **70 of 70 caught** (21:30; the ix_sphere_polygon mutant differs in 257 of 1,000 cases). A correction: the first runs counted 69 of 70 and then 70 with a
  mutant that flips every case; the ix_sphere_polygon row never reached a hit, because the clip unit's `bbox_from_points`
  / `bbox_expand_by_vector` were link stubs in the test (the swept box stayed empty). The test now has stand-ins for
  both, and the mutant (`best = te * 1.5f`) changes only calls with a hit.
- **Check-wrapper test** (`--check-wrapper`: the units with RUST_ENGINE_MISC_CHECK, the full glue, every call compared,
  the glue's own difference count printed): **0 differences** in about 137,000 compared calls on each of seeds 1-3, and 0 in the rows. Its first run found 6 differences in 4,000 ix_ray_polygon calls
  that were NaN payloads in the snapshot compare (the Rust's and the C++'s NaNs differ in sign or payload; the results
  are equal as floats). The glue now compares snapshot words NaN-equal (`em_snap_compare`), as rg_feq does for results.
- **Builds** (through the lock): `--rust` and `--rust-check`: 259 units, `unresolved 0; multiply defined 0`, `.addr`
  written. C++ changed (the windows): plain x64 built; `--config fixed` (VC6) `unresolved 0; multiply defined 0`;
  the strict sweep of the ten units: 126 matched, **0 lost**.
- `cargo test --release`: 169 passed (the module is left out of the test build; see the header).
- The difftest tool kills a hung run after 120 s (reported as HUNG), so it cannot hold the build lock.
- Harness errors found and fixed on the way (not port errors): struct padding compared (movement), the heap record's
  links measured against copies, and releasing an unused record (no lists: the C++ and the Rust both loop) in the
  release row.

Code lines (non-blank, not `//`): the Rust about 1,450, the glue about 700, the difftest about 1,150 (Inferred
from the file sizes).

## What the lead must run

- Builds: `--config experimental --compiler clang --arch x64` with `--rust` and with `--rust-check` (no `SETTLE_UNINIT`
  site in this module).
- Scenarios (class a) on plain vs `--rust`, and the check build: the console scenarios (writer-r5-console,
  avoidance-console-v2, ...), camera-modes (movement), phoenix-console / phoenix-dive (vif), evil_joseph-fight and the
  cutscene scenarios (anim_track), stealth-skills (perlin), levels48 (ix, anim_track::relocate, vif), ai_combat-summons
  (spline).
- The writer's `writer-console-engine` (written on this porter's request, ran repeatably on plain on 2026-12-16 20:07,
  game agent): reaches read_quoted_string, load_script (the missing-file path), cmd_script, cmd_print_to_file and
  cmd_movement_vel_change for the first time. Run it plain vs `--rust` and `--rust-check`.
