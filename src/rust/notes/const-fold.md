# const_fold: constant float expressions folded in double (round 10, helper, 2026-12-18)

An audit of the whole compiled tree. The lead's decision the same day: fix the **constant** where a whole frame, tick or index
changes (group 1), in the C++ and the Rust together; leave last-bit differences (the owner's rule of 2026-12-17). The
last column of each table says which. Line numbers are those of the tree before the fixes.

**The class.** With `-ffp-eval-method=double` clang folds `1.0f / 15.0f` in double. Sum.exe holds the float, which can be a
little larger or smaller, so a product can land on the other side of a whole number.

**How it was searched.** `node tools/const-fold-scan.mjs` (new) lists every 8-byte constant in the 64-bit objects that is not
the double of any float, with its source line and the constant Sum.exe's function reads. Run on 259 game and vsdk objects of
the plain x64 build (base e13592e0 plus my commits). "Listed" = 94 places; the false ones are at the end. Line numbers are that
tree's. Divisions that VC6 turned into a multiplication do not show there; a second search of all 31 divisions by a literal
found them.

**How the effect was measured.** Both builds' arithmetic was run outside the game (Sum.exe's x87 works at 53 bits, so double is
exact) over the values the game can produce; the scripts are not kept. "Measured" below means that, not a run of the game. Two effects mix:
the constant, and float locals that our build rounds where Sum.exe keeps the value on the x87 stack. The table says which.

## 1. Can be seen, or moves an event by a frame or a tick

| Place | Sum.exe | Measured effect | With only the constant fixed | Rust copy | State |
|---|---|---|---|---|---|
| `vsdk/unnamed_vfx_0x536950.cpp:323` vfx_instance::process, the loop length `frames * (1/15)` | float 0x581e68 | looping effects, lengths 1-300 frames, 60 s at 60 fps: another whole effect frame in 0.28% of frames. A 3-frame effect: 25% of frames | 0.15% (a 3-frame effect is then right; 2, 4 and 64 frames stay off, by rounding) | `vfx.rs:1042` | **fixed** (D27670), the constant only; the rounding part is left |
| `vsdk/unnamed_vfx_mesh_0x562a30.cpp:415` fx_rec98::update_frame, `t * (1/15)` then `(int)frame` | float 0x581e68 | mesh frame one early at whole effect frames 63, 125, 126, 127, 250 ... (rates 15 and 30; none at 5 and 10) | 0 differ | `vfx.rs:2594` | **fixed** (D27670) |
| `vsdk/character.cpp:321` and `:361` trigger times, `(int)(frame / 30 * 30 * 160)` | float 0x581d60 | whole frames 0-3000: 53 stored one tick (1/4800 s) early, first at 63. Tenths of a frame: 40% | whole frames 0; tenths 16% (rounding) | `skeleton.rs` `THIRTIETH` (52) | **fixed** (D27670) |
| `vsdk/character_instance.cpp:1041-1042` get_anim_elapsed | floats 0x581d64, 0x581d60 | "frame k reached" one tick late for 13 of k = 1-600 (63, 125, 126 ...). **Not** at the thresholds in use: 69 (Machival), 73 (Luminar, Murod); the alpha from it: 0 differ after its clamp | 0 differ | `character_instance.rs:126-127` | **fixed** (D27670) |
| `vsdk/unnamed_vfx_material_0x564d70.cpp:43` get_frame_bitmap | float 0x581e68 | frame one early, about 10% of sampled times (vfx_lines) | **fixed on main**, b8152285 | fixed, `vfx_lines.rs:189` | **fixed** (D27610) |
| `vsdk/gr.cpp:793` gamma ramp | float 0x57f030 | one ramp entry at 4 of 3,801 gammas (gr2d) | fixed in gr2d's 6d87261c, not on main at a706e760 | gr2d's | fixed by the gr2d lane (D27620), to merge |

## 2. Feeds a comparison, but only an exact tie could change it (Inferred; no case measured)

| Place | Sum.exe | Note | Rust copy | State |
|---|---|---|---|---|
| `game/pathfinding.cpp:1061-1076` `d2 < 0.025f * 0.025f` | float 0x581b5c (0.00062500004) | ours 0.00062500002; needs a distance between the two | pathfinding module | left: only an exact tie could change it |
| `game/unnamed_evil_urath_0x4c4170.cpp:515` `peak * (1/3)`, then `b > a` | float 0x581a70 | 34% of values differ in the last bit; leap speeds | `late_bosses.rs:66` | left: only an exact tie could change it |
| `game/unnamed_lobj_raycast_0x4ae890.cpp:134, 186` face centres (1/3) | float 0x581b9c | 34% last bit; the ray's polygon test | `game_misc/lobjmath.rs:63` | left: only an exact tie could change it |
| `game/unnamed_lobj_raycast_0x4ae890.cpp:253`, `game/unnamed_projectors_0x4c0250.cpp:68` BSP planes `2/1023` | float 0x581ba4 | 64 of 1,024 values; a side test | `game_misc/lobjmath.rs:50`; projectors: scene_effects lane | left: only an exact tie could change it |
| `game/unnamed_ai_think_0x4b5140.cpp:442` follow, `ms * (1/3000)` | float 0x581bfc | 409 of 3,001 values; a predicted position, then `< near_d2` | `ai_think.rs:789` | left: only an exact tie could change it |
| `vsdk/character_instance.cpp:1024-1025, 1059-1060` time left, length | as get_anim_elapsed | 74% of lengths in the last bit, 25% with the constant fixed; compared with timers and frame times | `character_instance.rs:126-127` | **fixed** with get_anim_elapsed (D27670): the same constants |
| `vsdk/unnamed_vfx_0x536950.cpp:130, 1128` elapsed, time left | 0x581e68, 0x581a08 | last bit | `vfx.rs:803, 1728` | left: only an exact tie could change it |
| `vsdk/unnamed_vfx_emitter_0x55ff00.cpp:385-411, 583` particle time, sub-steps (also 1/30, 0x582338) | float 0x581a08 | particle age in 1/256 s: 0 of 40,000 differ; sub-step count of a whole frame the same | `vfx.rs:2015-2082, 2278-2279` | left: only an exact tie could change it |

## 3. Last bit of a float that is stored or drawn; the whole-number results were the same

| Place | Constant | Measured | Rust copy | State |
|---|---|---|---|---|
| `include/vsdk/math/quaternion.h:96` unpack_short4 (6 units: get_rotation, forces, dummies, emitters, meshes, the effect camera) and `vsdk/unnamed_quaternion_0x5225b0.cpp:391-625` | 1/16383, float 0x581d78 | 2,048 of 32,767 components. Every animated bone: widest reach of this group | `vecquat.rs:207` (992 already has the float), `engine_misc/anim.rs:86`, `vfx.rs:2213`, `vfx_lines.rs:191`; also look at `skeleton.rs:992-995`, `evil_joseph.rs:67` | left: last bits only (owner's rule, 2026-12-17) |
| `vsdk/unnamed_quaternion_0x5225b0.cpp:507` cquat_dot | 1/16383^2, float 0x581d80 | last bit | `vecquat.rs` | left: last bits only (owner's rule, 2026-12-17) |
| `include/vsdk/ca/skeleton.h:87-98`, `vsdk/unnamed_anim_track_0x550660.cpp:236` key eases | 1/127 | 16 of 255 | `engine_misc/anim.rs:63` | left: last bits only (owner's rule, 2026-12-17) |
| `vsdk/skeleton.cpp:570-598` root velocity, rotation | 1/160, 1/30 | last bit | `skeleton.rs:51-52` | left: last bits only (owner's rule, 2026-12-17) |
| `include/vsdk/geom/vfx.h:525, 551` mesh normals | 1/127.5 | 223 of 256 | `vfx.rs:2961, 2987` | left: last bits only (owner's rule, 2026-12-17) |
| `game/combat.cpp:1210` Sacrifice's healing, `dmg * (-2/3)` | float 0x581994 | 666 of 2,000 damages in the last bit; whole hit points: 0 differ. It is game state, so a traced fight can differ | `combat.rs:1519` | left: last bits only (owner's rule, 2026-12-17) |
| `game/boss_ai.cpp` boss_threat_decay (502-506) | 1/60 | 0 of 100,000 steps at 60 fps. No constant of that value was found in Sum.exe's function: read it by hand | `boss_ai.rs:44` | left: last bits only (owner's rule, 2026-12-17) |
| `game/unnamed_luminar_0x4c8d10.cpp:782`, `game/unnamed_murod_0x4c5140.cpp:179` fade tint | 1/12, float 0x581c24 | 641 of 1,921 ticks | `late_bosses.rs:135`, `small_bosses.rs:60` | left: last bits only (owner's rule, 2026-12-17) |
| 1/255 colours and volumes: `gamesound.cpp:92`, `unnamed_interface_0x411270.cpp:886-889`, `unnamed_lights_0x51e070.cpp:590-622`, `unnamed_attached_lights_0x51fb10.cpp:51-84`, `gr_opengl.cpp:1548-1550` (fog), `unnamed_vif_0x5329f0.cpp:384`, `unnamed_vfx_emitter_0x55ff00.cpp` (fades; 810-812), `gr.cpp:1533-1534` | float 0x57f030 (0x581d6c in the lights) | 126 of 256 bytes in the last bit. To a byte again: 0 of 256; flat particle colours, all 65,536 pairs: 0; level effect alpha: 0 of 5,376 | `game_sound.rs:293`, `ui_core.rs:1108-1110`, `lights.rs:301`, `engine_misc/vif.rs:506`, `vfx.rs:2313-2406` | left: last bits only (owner's rule, 2026-12-17) |

## 4. Measured harmless

- `vsdk/unnamed_time_format_0x532660.cpp:24` (1/3600, 0x58070c): hours the same for every second up to 100 hours.
- `vsdk/unnamed_vfx_emitter_0x55ff00.cpp:252, 266` particle lifetime (1/4800, 0x581ab4; `vfx.rs:1895, 1911`), stored in 1/256 s:
  the same for 1.5 million tick values up to 20 s. Still folded, unlike `vfx.h:736`, which has the same constant.
- **Divisions Sum.exe does as a multiplication:** `game/new_saveload.cpp:1189` (`/ 3600.0f`, 0x58070c; `saveload.rs:176`): the same
  for the floats beside every whole hour to 1,000 h. `game/new_options.cpp:326` (`/ 1.5f`, 0x580204): the slider's x the same for
  200,016 gammas at each of the three widths. `gr_direct3d.cpp:2019` is not carried over.

## 5. Not for this decision

- Multiplayer: `unnamed_goals_doors_0x475180.cpp:341-343` (mp_dequantize_position; copied in `goals_doors.rs:642-644`),
  `unnamed_mp_objects_0x47f860.cpp:428`. Script editor: `unnamed_script_editor_0x4de0b0.cpp:4439-4452`. Ours, not in Sum.exe:
  `unnamed_tentacle_beast_0x4c6480.cpp:604` (2/3).
- Fixed earlier: `game/ai.cpp:2413`, `include/vsdk/geom/vfx.h:736` (1/4800), fx.cpp's 1/15.
- False hits: strings and pairs of floats in one load (`level_script_khosani_lab.cpp:713-714`, `new_assess.cpp:112`,
  `character_instance.cpp:439`, `gr_direct3d.cpp:1037`, `unnamed_vfx_material:143`), and ln 2 that clang made from a pow
  (`unnamed_ds_0x55bf90.cpp:283`; its table was not compared).

## The fixes of group 1 (D27670, to renumber)

The same arithmetic with the fixed code:

| Row | Before | After |
|---|---|---|
| effect loop, lengths 1-300, 60 s at 60 fps: frames showing another whole effect frame | 0.28% (3-frame effect: 898 of 3,600) | 0.15% (3-frame effect: 0; 2, 4 and 64 frames stay at 899, 225 and 126 of 3,600, by rounding) |
| mesh frame index, rates 15 and 30 | 53 of 15,002 times each | 0 |
| trigger times, whole frames 0-3,000 / tenths of a frame | 53 / 12,105 of 30,001 | 0 / 4,666 (rounding) |
| get_anim_elapsed, whole frames 1-600 reached late | 13 | 0 |

The Rust unit tests hold the last two rows (`skeleton.rs` trigger_ticks_and_align, `character_instance.rs` ticks_and_seconds).

**Limits.** The scan sees only what is in the objects: an expression folded into an integer, or whose value is a float anyway,
does not show. Group 2 is reasoned, not measured. Nothing here was run in the game.

**Checks of the fixes (Observed, 2026-12-18):** strict sweep of the four units 0 lost (117 matched); `cargo test` 224 passed;
the vfx, skeleton and character_instance difftests 0 differences. The state and renderer references change with them.
