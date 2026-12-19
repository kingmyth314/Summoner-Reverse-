# char_motion: round 11 notes (2026-12-19)

Module `char_motion` (`RUST_CHAR_MOTION`, `RUST_CHAR_MOTION_CHECK`): the movement, ground, head, move and per-frame
functions of `game/living_entity.cpp` (Sum.exe 0x44f020-0x462ebf). **60 functions, all ported** (59 of Sum.exe and our
`shown_height`), 1,372 code lines of C++. Two other modules share the C++ file: `char_records` and `char_harm`.

**Summary (Observed, 2026-12-19, out of the game):**
- One function does not match Sum.exe's bytes, `clip_move_to_navmesh`. Read whole against the disassembly: no error.
  Dual calls against the original: the result and the move are the same in all 2,000 calls. No C++ fix, no new settle site.
- Difftest: 3,000,000 cases, 0 differences; 88 of 88 planted changes caught.
- 48 functions are compared in `--rust-check`, 12 are trace-only.
- **Not run in the game by me** (the game agent does it).

Files: `src/rust/pathfinding/src/char_motion.rs`, `char_motion/layout.rs` (char_records' shared layout, copied),
`src/decomp/modern/rust_char_motion.cpp`, `src/decomp/include/engine/rust/char_motion_rust.h`,
`char_layout_rust.h` (char_records', the same bytes), 60 rename windows in `living_entity.cpp`,
`tools/rust-char_motion-difftest.mjs`, `char_motion/difftest.cpp`, `char_motion/difftest_root.rs`.

## Times (from `date`, EST)

| Step | Time |
|---|---|
| Start | 15:47 |
| End of the pre-port check | 15:49 |
| Windows in, the unit compiles | 15:57 |
| First compile of the Rust | 16:05 |
| Port and glue committed | 16:10 |
| Difftest at 0 differences | 16:15 |
| All planted changes caught | 16:17 |
| Link build linked (about 9 minutes in the queue) | 16:31 |
| End | 16:33 |

## Pre-port check

**Steps 1 and 2 (Observed).** By `vc6-matches.txt` 58 of the 59 original functions match byte for byte. The one that
differs is `clip_move_to_navmesh` 0x45ab00 ("likely for the flow, unsure for the temporaries"). Its 0xb71 bytes were
read instruction by instruction (`tools/asm.mjs fn 0x45ab00`): the flag tests (0x1000; char_info flag 4 and a head
bone), which orientation each bone call gets (`last_orient` first, `orient` second), every sum and difference with its
operand order and its rounding to float, the branches and the call arguments are the C++'s. What differs is where the
temporaries live.

**Step 4, dual calls.** Asked for `clip_move_to_navmesh`. The game agent ran 1,000 calls on each of two saves (04-undead-rider,
pt-08; 2026-12-19, 16:13): **the returned value and the move are the same in all 2,000**. Four calls were logged as different,
only in bytes of `mouse_buttons_live` (0x257efe8-0x257eff5), which the window's message handler writes when a click arrives; that
each was one of the run's own clicks is Inferred. Whether a call took the branch for a head bone is Unknown (not logged).
**Struck for the other 58**: their code is the original's, byte for byte, so a dual call
would compare a function with itself.

**Scope.** Every function has a live caller in the game's source (grep over `src/decomp`, 2026-12-19). None is left out.
`update_layer`'s only caller is the console command `character`, which crashes every build (`gameplay.md`).

**Step 3, undefined behaviour:**
- **`move_play_serial++` past 2,147,483,647** (`play_move`). Sum.exe wraps to a negative number and sets 0. clang may
  assume that a signed sum does not overflow, and the x64 C++ leaves -2,147,483,648 (Observed in the difftest). The Rust
  does what Sum.exe does. It takes two billion moves in one session, so no settle site was made; the difftest leaves the
  value out.
- **`play_footstep`'s frequency** is already settled to 0 (round 6, `sound_log.md`); the Rust starts it at 0 too.
- `pick_talk_move`, `play_move`: a move pointer travels as an `int`. Kept (the exe's data lies below 2 GB).
- Indexes into the level objects, the layer lists, the size tables and `target_points` are unchecked in the C++. The Rust
  computes the same addresses, so no index check can stop it where the C++ goes on.

## The design

- **Windows.** `Character` is `final` in the clang build, and several bodies declare `Character *` locals, so the usual
  derived class needed two additions. `char_motion_rust.h` must be the first include (it empties `MODERN_FINAL`). Each
  window maps `Character` to `cm_cls`: at namespace scope that is the derived class, inside the class it is a typedef of the
  real one. The other two lanes use the same device. **At the merge:** three include blocks stand above
  `#include <stdio.h>`; keep all three.
- **`profile_label`** has an empty inline constructor and destructor in this build, and the unit's x64 code has no call to
  either (Observed). So the five functions with such a local are ported; the rule about destructor locals does not apply.
- **Calls** between the module's functions are Rust calls. Everything else goes through 82 shims, `char_motion_cb_*`.

## Check mode

**48 compared**, the Rust first, over a snapshot: the whole record (2,088 bytes), the out-parameters, and where it applies the
animation instance with its times and weights, its bone matrices, `move_fades` and the rand state. Not put back, on purpose:
- `pf_search_id` and the marks the navigation mesh makes with it. A second search with the same number would find the first
  one's marks.
- The riders' remap arrays (`tiger.remap_*` and the others). The second side fills them again from the same input.

**12 trace-only**, with the reason:

| Functions | Reason |
|---|---|
| `ai_move_frame`, `move_frame`, `update_head_look`, `place_at_party_start`, `place_at_marker` | advance the animation's clock and triggers; the first two run every status effect, which can kill or cast |
| `ai_travel_offset`, `walk_to_point`, `ai_add_goal9`, `set_ai_active` | make or free AI goals and paths on the heap |
| `play_footstep`, `update_footsteps`, `play_move` | sounds and effects |

The compared functions inside them still compare. For the arithmetic of the 12 themselves there are the difftest and the state
trace, which holds every character's position, orientation and flags in every frame.

Twelve small functions called up to 24 million times over the survey's runs are sampled: the first 2,000 calls, then 1 in 64.

## Traps found

- **Folded roundings.** clang compares an unrounded sum with an odd double: 0.1000000052 for `len() > 0.1f`, 0.0999999978 for
  `len_sq() < 0.1f`, 0.0100000002 for `> 0.01f`, 0.99999997 for the fade's `t >= 1.0f`. Each is the rounding of the returned
  float, folded into the constant. The Rust rounds and compares. The difftest makes vectors of just these lengths.
- **A module included by path** (the difftest's crate root) looks for its submodules elsewhere than `lib.rs` does: the path of
  `layout.rs` is spelled out.
- **Stubs that return 0 hide faults.** The first difftest run had `vector3::zero`, `lobj::get_layer_n` and the size table as
  link stubs. The first two showed as differences; the third only as a planted change that was not caught.

## Ledger

Reach: calls over the ledger agent's 49 runs on the C++ build (`R11\ledger\reach-tables.md`, 2026-12-19). Class (a) is
Inferred until the game agent's comparison. Every function is also in the difftest with at least one planted change caught (b).

| Functions | Ported | Class |
|---|---|---|
| `is_in_view`, `has_line_of_sight_to_point`, `has_line_of_sight_to`, `size_radius`, `size_height`, `shown_height`, `distance_between_edges`, `find_ground`, `character_probe_lobj_ground`, `find_overlap`, `anim_speed_at_blend`, `get_698`, `get_forward_velocity`, `get_speed`, `set_6ac`, `boss_anim_remap_in`, `boss_anim_remap_out`, `update_locomotion_anim`, `set_locomotion_speed`, `stopping_distance`, `distance_to_reach_blend`, `distance_to_reach_speed`, `clip_move_to_navmesh`, `character_update_render_flag`, `find_foot_bones`, `get_attack_range`, `find_move`, `find_move_alt`, `move_progress`, `move_playing`, `move_finished`, `get_current_move`, `pick_talk_move`, `move_has_trigger`, `move_trigger_time_left`, `move_trigger_mark`, `move_trigger_fired`, `get_move_effect`, `set_speed_scale`, `get_move_fade_alpha`, `get_mount`, `get_rider`, `is_mount`, `is_rider`, `ai_suspended`, `is_moving` (46) | check mode | (a) + (b) |
| `update_layer`, `character_start_move_fade` (2) | check mode | (b); the second is (a) if a scenario below reaches it |
| `place_at_party_start`, `update_head_look`, `ai_travel_offset`, `walk_to_point`, `ai_add_goal9`, `ai_move_frame`, `move_frame`, `play_footstep`, `update_footsteps`, `play_move`, `set_ai_active` (11) | trace-only | (a) + (b) |
| `place_at_marker` (1) | trace-only | (a) + (b): `writer-motion-join-eleh` reaches it on the C++ build (game agent, 16:26) |

Left in C++: 0. Not ported: 0. Class (c): none as a function. **One path is unverified:** `update_layer`'s error, the endless
error box for an object without a layer. The test's worlds do not go there.

The writer's scenarios for what was not reached: `writer-motion-join-eleh`, `-join-wolong`, `-join-wolong2`
(`place_at_marker`), `writer-motion-summon-cast` (`character_start_move_fade`).

## Check results (Observed, 2026-12-19)

| Run | Result |
|---|---|
| `cargo test --release` | 248 passed (4 of them this module's) |
| Difftest, 3,000,000 cases, seed 1 (53 s) | **0 differences** |
| `--mutants` | **88 of 88 caught**, every function at least one |
| `--check-glue` (the `--rust-check` wrappers), 300,000 cases | 0 differences, none counted by the wrappers |
| `--check-glue --mutants` | 63 of 63 counted by the wrappers (the other 25 are in trace-only functions) |
| `--naive` (wide arithmetic in f32), 600,000 cases | 32,256 differences in 18 functions: the test sees a last bit |
| Strict sweep of `living_entity` | 130 matched, **0 lost** |
| The plain x64 assembly of the unit, before and after the windows | identical |

Each case: six characters close together, seven level objects, one call. Every other function is a mock whose answer is a hash of
the case and its arguments. Limits: the mocks are not the game. They do not change a character behind a call, apart from its hit
points in `update_regen_and_status`.

## Builds

One `--rust` link build (`--config experimental --compiler clang --arch x64`, 2026-12-19, 16:31, with the helper's picture trace
76dda9e7 merged): 259 units, 0 failed, **unresolved 0; multiply defined 0**; `.addr` written. No `--rust-check` link build was
made (brief): the unit and the glue compile with `RUST_CHAR_MOTION_CHECK`, and the difftest links the glue in that mode.

## What the lead must run

On the settled build, `--rust` and `--rust-check`; state trace, `GrTrace`, `PixTrace`, captures:
1. `writer-motion-steer-dock` (the player's own clicks), `writer-motion-stairs-iona` (slopes, layers),
   `writer-ls-worldmap-serpent-v2` (a rider, its mount, the remaps, render flags), `combat-golems` (deaths, corpses, falls),
   `writer-motion-join-eleh`, `writer-motion-summon-cast`.
2. `SoundTrace` on one of them (footsteps).
3. Planted faults, in the normal `--rust` exe: `#ini Debug RustCharMotionFault=N`.

| N | Fault | Must be caught by |
|---|---|---|
| 1 | the locomotion blend 2% low (easy) | the state trace at the first walk; in `--rust-check`, `set_locomotion_speed differs` |
| 2 | a corpse leans the other way | the state trace (orientation) and `GrTrace`, after the first death in `combat-golems` |
| 3 | the footsteps' lowest pitch 0.8 for 0.9 (hard) | only `SoundTrace`: the number of random draws is the same |

## Open risks

- The 12 trace-only functions have no comparison inside the game except the traces.
- `find_overlap`, `clip_move_to_navmesh`, `update_locomotion_anim` run for every character in every frame. Their calls go C++ ->
  Rust -> C++ shim. The cost is not measured (only the lead measures speed).
- The check build runs the pathfinding module's own comparison inside both sides of `clip_move_to_navmesh`. Inferred to be safe:
  that module has its own guard and snapshot.
- Shared changes needed: none. `docs/tools.md` needs a line for the difftest, and the key `[Debug] RustCharMotionFault`.
