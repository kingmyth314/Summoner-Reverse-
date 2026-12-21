# Coverage of Rust round 1: every ported function, by class (2026-12-13)

**Summary (Observed, 2026-12-13, 20:40 to 21:22):** the 221 ported functions of the five round-1 modules each end
in one of three classes:

| Module | Ported | (a) ran in Rust in a repeatable scenario, trace identical | (b) out-of-game difftest + a mutant of that function caught | (c) unverified |
|---|---|---|---|---|
| ghost_rider | 39 | 38 | 1 (`ghost_script_hook`, an empty body) | 0 |
| combat | 58 | 55 | 3 (`send_net`, `apply_net_exchange`: multiplayer only; `update_special`: the backstab) | 0 |
| camera | 41 | 41 | 0 | 0 |
| khosani_lab | 45 | 45 | 0 | 0 |
| matrix | 38 | 13 | 25 (17 of them have no caller in the game's source) | 0 |
| **all** | **221** | **192** | **29** | **0** |

Before this work (the round's own runs): ghost_rider 29 of 39 ran in Rust, combat 48 of 58, camera 37 of 41,
khosani_lab 28 of 45, matrix 13 of 38, and ghost_rider had no out-of-game test. No class (c) is left, but read the
limits below: (a) means the function ran, not that every branch did, and the multiplayer functions in (b) were only
ever run against stand-ins.

What was added (all Observed on 2026-12-13):
- **Seven repeatable scenarios** (`tools/repro/`): `rider-stages`, `rider-console`, `combat-skills`,
  `combat-phoenix`, `combat-serpent`, `camera-modes`, `khosani-rooms`. Each ran twice on the plain 64-bit player
  build (identical), once on `--rust` (identical to the plain build) and once on `--rust-check` (identical, 0
  differences in every module). The five older scenarios were rerun the same way on this branch's builds.
- **A ghost_rider difftest** (`tools/rust-ghost_rider-difftest.mjs`): 21 of the 39 functions on stand-ins, 0
  differences in 300,000 cases (seeds 1-3), and a one-line mutant of each of the 21 caught (22 to 998 differences in
  about 950 calls each).
- **Per-function mutants for the matrix and combat difftests** (`tools/rust-mutants.mjs`): each of the 28 functions
  of those modules that no scenario reaches gets a one-line change in a copy of the C++ unit; all 28 were caught.
- `tools/repro-run.mjs`: `#ini SECTION KEY=VALUE` lines in a scenario (console-key bindings for developer commands),
  and `#` inside a word no longer starts a comment (`npckill Iron Golem#1` had become `npckill Iron Golem`).

## Method

**Builds** (this worktree, 2026-12-13): `node tools/link-build.mjs --config experimental --compiler clang --arch x64`
plain, `--rust` and `--rust-check` (unresolved 0, multiply defined 0 each), copied into the 64-bit test folder as
`Sum-exp-clang-x64-cov.exe`, `-cov-rust.exe`, `-cov-rustcheck.exe`. `[Debug] ExperimentalLog=1` for the counters.

**Class (a):** the function's Rust call counter in `experimental.log` of the `--rust` build (the `at exit` block;
in that build every ported function runs in Rust, and the counters include nested calls) is above 0 in at least one
of the twelve scenarios, and that scenario's trace was identical between the plain build and the `--rust` build
(`tools/trace-diff.mjs`). The count in the tables is the sum over the twelve scenarios.

**Class (b):** an out-of-game difftest calls the function (C++ against Rust on random inputs, 0 differences), and a
deliberate one-line change in that same function's C++ (a copy of the unit in `build/`, never the source tree) makes
the difftest report differences for it. The round's own `naive` controls change helper arithmetic in a group of
functions; the mutants here are per function.

**Class (c):** neither. None is left.

**Limits** (Inferred unless marked):
- A counter shows that a function was called, not which branches ran. Frame-polled functions count every frame
  whether their trigger fired or not (the lab's room intros, `room1_frame`, `room4_frame`, `salamanka_fight`; the
  rider's `ghost_update_stage`, `ghost_revive_minions`; the camera's `free_look_update` while slew mode is on). Where
  it mattered the scenarios fire the trigger and read its effect (below), but branch coverage was not measured
  (**Unknown** per branch).
- Several class (a) functions ran only once to three times (the four console commands, `ghost_set_solo`,
  `ghost_set_ride_anims`, `ghost_minions_deactivate`, `salamanka_*_cs_end`, `room7_doors`): one path each. The 21
  ghost_rider functions of the difftest have that test as well.
- `npchp`, `npckill`, `navgoto`, `callt`, `callstr` and console commands are harness or developer shortcuts. They
  prove the port equal to the C++ in the state they create, not that the game reaches that state the same way.
- The check build compares only its check-mode functions; the trace-only ones (world-changing, random) are tested by
  the trace comparison alone.

## The scenarios

Codes used in the tables: UR undead-rider, CR camera-rider, CG combat-golems, WM walk-masad, KL khosani-lab (the five
of the round), and the seven new ones: RS rider-stages, RC rider-console, CS combat-skills, CP combat-phoenix, SE
combat-serpent, CM camera-modes, KR khosani-rooms.

| Code | Save | Frames | What reaches the missing functions | plain x2 | plain vs `--rust` | `--rust-check`: compared calls, all with 0 differences (ghost_rider / combat / camera / matrix / khosani_lab) |
|---|---|---|---|---|---|---|
| UR | `04-undead-rider.sav` | 6,000 | (round 1) | identical | identical | 14,701 / 13,987 / 12,686 / 5,725,102 / 0 |
| CR | `04-undead-rider.sav` | 3,600 | (round 1) | identical | identical | 8,980 / 7,884 / 7,422 / 2,775,059 / 0 |
| CG | `02-iron-golem.sav` | 5,400 | (round 1) | identical | identical | 0 / 20,652 / 11,402 / 4,755,338 / 0 |
| WM | `01-barbarian-fighter.sav` | 4,800 | (round 1) | identical | identical | 6 / 4,498 / 10,050 / 1,236,040 / 0 |
| KL | `08-giant-salamanka.sav` | 13,800 | (round 1) | identical | identical | 0 / 13,105 / 28,288 / 6,218,292 / 3 |
| RS | `04-undead-rider.sav` | 4,800 | `npchp 0.6` (Ghost-Dismount: `ghost_dismount`, `ghost_set_foot_anims`), `npchp 0.25`, `npckill` (Ghost-Escape: `ghost_minions_deactivate`; `ghost_set_ride_anims` once, Inferred to be in that cutscene) | identical | identical | 7,775 / 8,121 / 10,280 / 3,589,725 / 0 |
| RC | `04-undead-rider.sav` | 3,600 | the four console commands by `[ConsoleKeys]` (`#ini` lines): `ghost_combat`, `ghost_unlink`, `ghost_stage 2`, `1`, `3` (`ghost_setup_anims`, `ghost_setup_anims_unmounted`), `ghost_solo` (`ghost_set_solo`) | identical | identical | 8,392 / 10,279 / 7,691 / 3,183,476 / 0 |
| CS | `02-iron-golem.sav` | 4,200 | Joseph's kick, trip, push (`character_use_skill` 0x429410 by `callt`, with `max_skills`): `set_38`, the skill moves | identical | identical | 0 / 23,751 / 8,960 / 3,657,478 / 0 |
| CP | `09-phoenix-rider.sav` | 6,000 | no input: the Phoenix Rider's fire arrows (`ranged_attack`, `update_ranged`, `fire_weapon_missile`, `play_special`) | identical | identical | 0 / 9,764 / 12,575 / 3,933,648 / 0 |
| SE | `11-serpent-rider.sav` | 6,000 | no input: the Serpent Rider's whip (`set_special_skill_species89`, `get_special_skill`) | identical | identical | 0 / 5,781 / 12,592 / 3,530,653 / 0 |
| CM | `playthrough/pt-03-lenele-arrival.sav` | 3,000 | F12 twice (`cycle_mode`), `slew` on and off (`free_look_update`), `exitto lenele1aa`, `navgoto $apc073` (`sync_yaw_to_target`; the market script's `cut_to_view_stub`) | identical | identical | 0 / 3,783 / 6,730 / 1,195,999 / 0 |
| KR | `playthrough/pt-11-khosani-lab-arrival.sav` | 4,200 | every room trigger by `navgoto` and `npckill`, the pylons, two runes out of order, the 32 flippers (`callstr 4f95a0`): the beam puzzle, `room1_killed`, `room4_check_done`, `room2_doors`, `room7_doors`, `reset_runes` | identical | identical | 0 / 5,050 / 9,159 / 2,959,524 / 34 |

The `--rust-check` trace was also identical to the plain trace in all twelve (its compared functions draw no random
numbers and restore their state before the C++ runs). No `differs` line appeared in any of the 24 logs of the
`--rust` and `--rust-check` runs of the twelve scenarios. Each run took 5.6 to 21 s of wall time.

What the scenarios showed besides coverage (Observed in the logs):
- **KR's triggers fired**: the flags `room1`, `room1_stepped`, `room1_killed`, `room2`, `room4`, `room4_started`,
  `room4_finished`, `room5`, `room7`, `room8` read 1 after their step. The Onyx and Steel Golems did not die
  (`room2_killed`, `room7_killed` stayed 0; Inferred: they come only after a wrong pylon push or rune and were still
  hidden), so the onyx and steel blocks of `frame` did not take their branch in the game. The lab's `--trace` difftest
  draws random `frame` cases that reach them (Inferred from its design, `src/rust/notes/khosani_lab.md`); no mutant
  targets those two blocks.
- **CM's free look acted**: the same scenario without the Ctrl and mouse lines diverges at frame 961, the frame after
  the first mouse move (camera and party parts). Whether the camera part came from `free_look_update` or from the
  cursor's other effects was not separated (**Unknown**).
- **RS: the rider stays at stage 2 after Ghost-Dismount.** `ghost_setup_anims_unmounted` was not called after
  `npchp 0.25` (Observed: 0 calls in RS). From the code (Inferred): `ghost_set_foot_anims` sets
  `ghost_target_stage = 2`, and `ghost_update_stage` then takes the forced-stage branch (stage equals target, return)
  and never looks at the HP again, so the HP-driven stage 3 is not reached once the dismount cutscene has run. Not a
  claim about the original game (not checked there, not entered in `game-bugs.md`); RC reaches stage 3 by the console.
- `ghost_script_hook` and the mount: RS calls `ghost_set_ride_anims` once (Inferred: in Ghost-Escape), but not the hook,
  which runs when the play action after a mount action completes; a 7,200-frame run did not reach it either
  (Observed). It is empty in the C++ and the Rust.
- The check build's ghost_rider module compared 7,775 to 14,701 calls per rider scenario, against 4 in the round's
  48-level soak.

## Mutant results (class (b) and the ghost_rider difftest)

`node tools/rust-ghost_rider-difftest.mjs --mutate all` (20,000 cases per mutant, seed 1): every one of the 21 caught.
Differences in the mutated function's own calls: `cmd_ghost_stage` 102 of 960, `cmd_ghost_unlink` 138 of 968,
`cmd_ghost_combat` 960 of 960, `ghost_find_rider` 489 of 982, `cmd_ghost_solo` 807 of 950, `ghost_set_stage1_anims`
956 of 956, `ghost_setup_anims_unmounted` 900 of 900, `ghost_setup_anims` 904 of 904, `ghost_init_move_ptrs` 958 of
958, `ghost_unload` 936 of 936, `ghost_script_hook` 955 of 955 (the mutant writes a flag in the empty body),
`ghost_anim_remap_in` 22 of 945, `ghost_anim_remap_out` 253 of 969, `ghost_set_foot_anims` 967 of 967,
`ghost_dismount` 327 of 928, `ghost_set_ride_anims` 998 of 998, `ghost_target_flags` 525 of 943, `ghost_is_own_move`
86 of 914, `ghost_revive_minions` 118 of 968, `ghost_set_solo` 998 of 998, `ghost_minions_deactivate` 634 of 941.

`node tools/rust-mutants.mjs combat` (20,000 cases): `send_net` 56 differences in 350 calls, `update_special` 31 in
343, `apply_net_exchange` 54 in 310. All caught.

`node tools/rust-mutants.mjs matrix` (20,000 cases each): all 25 caught. Fewest differences: `has_zero_axis` 28,
`matrix43::equals` 121, `is_valid` 152, `rows_match` 255 (threshold tests, which random matrices rarely sit on);
the other 21 between 9,948 and 20,000.

## The ledger

Generated from the twelve `--rust` logs (`at exit` counters). "difftest + mutant" in the last column: the function is
also in an out-of-game difftest whose per-function mutant was caught (the 21 ghost_rider ones; for class (b) rows the
only evidence).

### ghost_rider (39 functions: 38 class (a), 1 class (b))

| Function | Class | Rust calls, 12 scenarios | Scenarios | Also |
|---|---|---|---|---|
| `cmd_ghost_stage` | a | 3 | RC | difftest + mutant |
| `cmd_ghost_unlink` | a | 1 | RC | difftest + mutant |
| `cmd_ghost_combat` | a | 1 | RC | difftest + mutant |
| `ghost_find_rider` | a | 12,548 | UR CR RS RC | difftest + mutant |
| `cmd_ghost_solo` | a | 1 | RC | difftest + mutant |
| `ghost_find_floor_below` | a | 2 | UR RC |  |
| `ghost_rider_boss_load` | a | 5 | UR CR WM RS RC |  |
| `ghost_timer_set_random` | a | 16 | UR CR WM RS RC |  |
| `ghost_set_stage1_anims` | a | 6 | UR CR WM RS RC | difftest + mutant |
| `ghost_setup_anims_unmounted` | a | 2 | RC | difftest + mutant |
| `ghost_setup_anims` | a | 3 | RC | difftest + mutant |
| `ghost_init_move_ptrs` | a | 5 | UR CR WM RS RC | difftest + mutant |
| `ghost_unload` | a | 5 | UR CR WM RS RC | difftest + mutant |
| `ghost_script_hook` | b | 0 | - | difftest + mutant |
| `ghost_seat_rider` | a | 17,744 | UR CR WM RS RC |  |
| `ghost_ai_idle` | a | 3,317 | UR CR RS RC |  |
| `ghost_wander_update` | a | 7 | UR CR RC |  |
| `ghost_wander_start` | a | 8 | UR CR RC |  |
| `ghost_choose_attack` | a | 12,124 | UR CR RS RC |  |
| `ghost_timer2_set_random` | a | 10 | UR CR RS RC |  |
| `ghost_update_attack_points` | a | 480 | UR CR RS RC |  |
| `ghost_choose_move_target` | a | 31 | UR CR RS RC |  |
| `ghost_ai_frame` | a | 12,124 | UR CR RS RC |  |
| `ghost_update_stage` | a | 17,739 | UR CR RS RC |  |
| `ghost_anim_remap_in` | a | 8,589 | UR CR WM RS RC | difftest + mutant |
| `ghost_anim_remap_out` | a | 17,779 | UR CR WM RS RC | difftest + mutant |
| `ghost_set_foot_anims` | a | 3 | UR CR RS | difftest + mutant |
| `ghost_dismount` | a | 3 | UR CR RS | difftest + mutant |
| `ghost_set_ride_anims` | a | 1 | RS | difftest + mutant |
| `ghost_cast_special` | a | 85 | UR CR RS RC |  |
| `ghost_fire_attack` | a | 81 | UR CR RS RC |  |
| `ghost_target_flags` | a | 269 | UR CR RS RC | difftest + mutant |
| `ghost_is_own_move` | a | 139 | UR CR RS RC | difftest + mutant |
| `ghost_attack_test` | a | 10 | UR CR RS |  |
| `ghost_point_in_attack_cone` | a | 28 | UR CR RS |  |
| `ghost_resolve_hit` | a | 9 | UR CR RS |  |
| `ghost_revive_minions` | a | 17,739 | UR CR RS RC | difftest + mutant |
| `ghost_set_solo` | a | 1 | RC | difftest + mutant |
| `ghost_minions_deactivate` | a | 1 | RS | difftest + mutant |

### combat (58 functions: 55 class (a), 3 class (b))

| Function | Class | Rust calls, 12 scenarios | Scenarios | Also |
|---|---|---|---|---|
| `send_net` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `reset` | a | 2,526 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `play_attack` | a | 444 | UR CR CG WM KL RS RC CS CP SE |  |
| `play_special` | a | 44 | CP |  |
| `play_flinch_secondary` | a | 81 | UR CR CG RS RC CS CP SE |  |
| `play_flinch` | a | 101 | UR CR CG WM KL RS RC CS CP |  |
| `pick_parry` | a | 22 | UR CR CG RS RC CS |  |
| `pick_dodge` | a | 37 | UR CR CG WM RS RC CS |  |
| `queue_counter_attack` | a | 21 | UR CR CG RS RC CS |  |
| `play_defense` | a | 56 | UR CR CG WM RS RC CS |  |
| `fire_weapon_missile` | a | 9 | CP |  |
| `attack_rating` | a | 1,810 | UR CR CG WM KL RS RC CS CP SE KR |  |
| `weapon_skill` | a | 32,704 | UR CR CG WM KL RS RC CS CP SE KR |  |
| `has_weapon_skill` | a | 32,032 | UR CR CG WM KL RS RC CS CP SE KR |  |
| `speed_share` | a | 122 | UR CR CG WM RS RC CS |  |
| `ai_choose_special` | a | 524 | UR CR CG WM KL RS RC CS CP SE |  |
| `pick_attack_move` | a | 503 | UR CR CG WM KL RS RC CS CP SE |  |
| `begin_attack` | a | 524 | UR CR CG WM KL RS RC CS CP SE |  |
| `begin_attack_thunk` | a | 400 | UR CR CG WM KL RS RC CS CP SE |  |
| `ranged_attack` | a | 44 | CP |  |
| `living_combat_test_defense` | a | 106 | UR CR CG RS CS |  |
| `living_combat_resolve_hit_vs` | a | 44 | UR CR CG RS CS |  |
| `roll_defense` | a | 673 | UR CR CG WM KL RS RC CS CP SE |  |
| `play_skill_attack` | a | 21 | KL CS CP SE |  |
| `resolve_exchange` | a | 566 | UR CR CG WM KL RS RC CS CP SE |  |
| `defense_in_time` | a | 701 | UR CR CG WM RS RC CS |  |
| `combat_position_modifier` | a | 293 | UR CR CG WM KL RS RC CS CP SE |  |
| `get_protection` | a | 293 | UR CR CG WM KL RS RC CS CP SE |  |
| `melee_damage` | a | 293 | UR CR CG WM KL RS RC CS CP SE |  |
| `apply_melee_hit` | a | 290 | UR CR CG WM KL RS RC CS CP SE |  |
| `combat_get_weapon_tag_position` | a | 285 | UR CR CG WM KL RS RC CS CP SE |  |
| `character_get_bone_world_matrix` | a | 8,130 | UR CR CG WM KL RS RC CS CP SE |  |
| `combat_spawn_hit_vfx` | a | 283 | UR CR CG WM KL RS RC CS CP SE |  |
| `combat_play_weapon_hit_sound` | a | 383 | UR CR CG WM KL RS RC CS CP SE |  |
| `chain_check_window` | a | 45,036 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `update_exchange` | a | 21,094 | UR CR CG WM RS RC CS |  |
| `combat_spawn_spark_vfx` | a | 20 | UR CR CG RS RC |  |
| `update_attack` | a | 29,434 | UR CR CG WM KL RS RC CS CP SE |  |
| `update_ranged` | a | 1,865 | CP |  |
| `trigger_special_ability` | a | 287 | UR CR CG WM KL RS RC CS CP SE |  |
| `trigger_reflex_ability` | a | 313 | UR CR CG WM KL RS RC CS CP SE |  |
| `update_special` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `character_break_paralysis_on_hit` | a | 261 | UR CR CG WM KL RS RC CS CP SE |  |
| `resolve_hit` | a | 261 | UR CR CG WM KL RS RC CS CP SE |  |
| `flinch_if_idle` | a | 55 | UR CR KL RS RC CP |  |
| `set_owner` | a | 469 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `get_target` | a | 507 | UR CR CG WM KL RS RC CS CP SE |  |
| `set_target` | a | 398 | UR CR CG WM KL RS RC CS CP SE KR |  |
| `update` | a | 74,941 | UR CR CG WM KL RS RC CS CP SE |  |
| `update_boss_attack` | a | 22,548 | UR CR CG KL RS RC CS CP SE |  |
| `apply_net_exchange` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `is_busy` | a | 40,412 | UR CR CG WM KL RS RC CS CP SE |  |
| `set_38` | a | 3 | CS |  |
| `blood_splot_place` | a | 257 | UR CR CG WM KL RS RC CS CP SE |  |
| `spawn_blood` | a | 290 | UR CR CG WM KL RS RC CS CP SE |  |
| `set_special_skill_species89` | a | 8 | SE |  |
| `get_special_skill` | a | 8 | SE |  |
| `set_40` | a | 34 | UR CR CG RS CS |  |

### camera (41 functions: 41 class (a), 0 class (b))

| Function | Class | Rust calls, 12 scenarios | Scenarios | Also |
|---|---|---|---|---|
| `apply_input_deltas` | a | 47,726 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `auto_rotate_update` | a | 47,726 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `compute_eye_pos` | a | 47,858 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `get_target_offset` | a | 47,838 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `update_orientation` | a | 47,726 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `update_eye_position` | a | 47,761 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `camera_approach_value` | a | 143,283 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `add_occluder` | a | 4,483 | UR CR WM RS RC CP SE CM KR |  |
| `find_occluders` | a | 68,327 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `smooth_height` | a | 47,726 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `auto_view_update` | a | 68,372 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `get_state` | a | 71 | UR CR CG WM KL RS RC CS CP SE CM |  |
| `set_state` | a | 83 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `view_high` | a | 14 | UR CR CG WM KL RS RC CS SE CM KR |  |
| `view_low` | a | 51 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `frame` | a | 68,327 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `camera_level_reset` | a | 13 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `camera_leave_level` | a | 13 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `update_target_pos` | a | 47,858 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `snap_to_target` | a | 132 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `reset_default` | a | 24 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `set_height` | a | 132 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `set_target` | a | 96 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `copy_follow_view` | a | 47,785 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `set_input` | a | 68,327 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `free_look_update` | a | 300 | CM |  |
| `start_sequence` | a | 70 | UR CR CG WM KL RS RC CS CP SE |  |
| `cut_to_view_stub` | a | 1 | CM |  |
| `update_sequence` | a | 20,266 | UR CR CG WM KL RS RC CS CP SE |  |
| `enemy_near_leader` | a | 732 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `set_follow_flags` | a | 71 | UR CR CG WM KL RS RC CS CP SE CM |  |
| `resume_follow` | a | 31 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `push_state` | a | 71 | UR CR CG WM KL RS RC CS CP SE CM |  |
| `pop_state` | a | 71 | UR CR CG WM KL RS RC CS CP SE CM |  |
| `end_sequence` | a | 70 | UR CR CG WM KL RS RC CS CP SE |  |
| `set_view_params` | a | 65 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `set_default_view_params` | a | 12 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `sync_yaw_to_target` | a | 10 | CM KR |  |
| `set_mode` | a | 90 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `cycle_mode` | a | 2 | CM |  |
| `set_sequence_transform` | a | 21 | UR CR CG WM KL RS RC CS CP SE |  |

### khosani_lab (45 functions: 45 class (a), 0 class (b))

| Function | Class | Rust calls, 12 scenarios | Scenarios | Also |
|---|---|---|---|---|
| `puzzle_update` | a | 33 | KL KR |  |
| `flush_path` | a | 35 | KL KR |  |
| `clear_paths` | a | 35 | KL KR |  |
| `flood_connected` | a | 202 | KR |  |
| `cell_open` | a | 814 | KR |  |
| `cell_valid` | a | 814 | KR |  |
| `trace_beam` | a | 1 | KR |  |
| `turn_dirs` | a | 5 | KR |  |
| `reflect_dir` | a | 4 | KR |  |
| `corner_nn` | a | 1 | KR |  |
| `corner_np` | a | 2 | KR |  |
| `corner_pp` | a | 2 | KR |  |
| `choose_turn` | a | 2 | KR |  |
| `dir_to_side_bit` | a | 4 | KR |  |
| `emit_segment` | a | 4 | KR |  |
| `cell_to_world` | a | 76 | KL KR |  |
| `add_point` | a | 39 | KL KR |  |
| `idle_path` | a | 34 | KL KR |  |
| `init` | a | 2 | KL KR |  |
| `apply_lava_platforms` | a | 35 | KL KR |  |
| `frame` | a | 11,737 | KL KR |  |
| `room1_frame` | a | 7,705 | KL KR |  |
| `room1_killed` | a | 366 | KR |  |
| `room4_frame` | a | 9,205 | KL KR |  |
| `room4_check_done` | a | 151 | KR |  |
| `reset_runes` | a | 1 | KR |  |
| `room1_intro` | a | 11,737 | KL KR |  |
| `room2_intro` | a | 11,737 | KL KR |  |
| `room4_intro` | a | 11,737 | KL KR |  |
| `room5_intro` | a | 11,737 | KL KR |  |
| `room7_intro` | a | 11,737 | KL KR |  |
| `room8` | a | 11,737 | KL KR |  |
| `salamanka_fight` | a | 11,737 | KL KR |  |
| `salamanka_intro_cs_end` | a | 1 | KL |  |
| `salamanka_death_cs_end` | a | 1 | KL |  |
| `salamanka_trans1_cs_end` | a | 1 | KL |  |
| `salamanka_trans2_cs_end` | a | 1 | KL |  |
| `leave` | a | 2 | KL KR |  |
| `use` | a | 47 | KL KR |  |
| `pylon_use` | a | 47 | KL KR |  |
| `room2_doors` | a | 3 | KR |  |
| `puzzle_use` | a | 33 | KL KR |  |
| `build_grid` | a | 33 | KL KR |  |
| `set_flippers` | a | 132 | KL KR |  |
| `room7_doors` | a | 2 | KR |  |

### matrix (38 functions: 13 class (a), 25 class (b))

| Function | Class | Rust calls, 12 scenarios | Scenarios | Also |
|---|---|---|---|---|
| `matrix::operator*` | a | 2,109,720 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `matrix::multiply_by_transpose` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::multiply_transposed` | a | 3,836,012 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `matrix::rows_match` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::set_from_sincos` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::set_from_angles` | a | 513,331 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `matrix::set_from_axis_angle` | a | 3,819 | UR CR CG WM KL RS RC CS KR |  |
| `matrix::extract_angles` | a | 411,025 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `matrix::get_axis_angle` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::has_zero_axis` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::is_valid` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::determinant` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::orthogonalized_from_fvec` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::orthogonalized` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::transpose` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::inverse` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::orthogonalize` | a | 98,948 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `matrix::orthogonalize_b` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::transpose_in_place` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::set_random` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::invert` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::make_identity` | a | 381,942 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `matrix::set_from_forward` | a | 49,320 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `matrix::set_from_unit_forward` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::set_from_forward_up` | a | 20,336 | UR CR CG WM KL RS RC CS CP SE |  |
| `matrix::set_from_forward_right` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix::rotate_between` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix43::operator*` | a | 22,604,872 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `matrix43::equals` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix43::inverse` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix43::make_identity` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix43::set` | a | 11,651,222 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `matrix43::set_product_4x4` | a | 48,788 | UR CR CG WM KL RS RC CS CP SE |  |
| `matrix43::get_rotation` | a | 701,378 | UR CR CG WM KL RS RC CS CP SE CM KR |  |
| `matrix43::transpose_in_place` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix43_interpolate` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix43_interpolate_quat` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |
| `matrix43_set_interpolated` | b | 0 | - | difftest + mutant (rust-mutants.mjs) |

## Optional: the second module's replay mismatches under the repeatable mode

The 120 `pf_find_nearest_navigable_point` results of 2026-12-12 that differed between the replay and the game
(docs/future/rust-port.md, "Second module in the game"): recorded again with `[Debug] RustRecord=1` (an `#ini` line)
on the `--rust-check` build in repeatable runs, then `node tools/pathfinding-replay.mjs replay` (Observed):

| Recording | Calls replayed | Rust against C++ | C++ against the game |
|---|---|---|---|
| walk-masad, run 1 / run 2 | 23,805 / 23,877 | 0 / 0 | 0 / 0 |
| combat-golems | 49,778 | 0 | 0 |
| khosani-lab | 124,423 | 0 | 0 |
| khosani-rooms | 43,063 | 0 | 0 |
| camera-modes (lenele1b, then `exitto lenele1aa`), run 1 / run 2 | 24,054 / 24,233 | 0 / 0 | **110 / 110**, from call 6,988 in both |
| camera-modes without the level change | 10,966 | 0 | 0 |

The tool prints the first 10 mismatches (all `pf_find_nearest_navigable_point`); the other 100 were not listed. The
mismatches repeat exactly, so they are not an artefact of an unrepeatable run; Inferred: they come with the second
level of the process (or lenele1aa; not separated). The control without the level change also dropped the `navgoto`,
but khosani-rooms, with eight `navgoto`s, gave 0, which argues against the teleport. Cause Unknown.

## Not in the ledger

The functions each module left in C++ (constructors, static initialisers, console-command objects, header inlines;
listed in each module's notes) are not ported, so they have no class here: combat 11, ghost_rider 10, camera 14,
matrix 18, khosani_lab 2.

## For the lead (not changed: files owned by the glue refit running at the same time)

- **Merge hazard (Inferred):** `tools/rust-ghost_rider-difftest.mjs` compiles `src/rust/pathfinding/src/ghost_rider.rs`
  alone (through `ghost_rider/difftest_root.rs`) and renames every function of the compiled glue
  `modern/rust_ghost_rider.cpp` except the `rs_cb_gr_*` shims. A refit that moves shared code out of the module file
  (a counters macro in another file, shared shims with other names) will break that build; the fix is in the root file
  (include the shared file) and in the rename filter. The `--cpp-unit` lines added to `tools/rust-matrix-difftest.mjs`
  and `tools/rust-combat-difftest.mjs` are one line each and may conflict textually.
- No hook in an owned file was needed. One would help: a per-branch counter (or a coverage build of the Rust) would
  turn the limits above into numbers.

## Times (20:40, 21:09 and 21:20 read from `date`; the others about, from the order of the work)

| Step | Clock |
|---|---|
| Start (brief read) | 20:40 |
| Three builds done (plain 1 min 49 s alone; `--rust` and `--rust-check` one after the other) | about 20:47 |
| The five round-1 scenarios rerun on `--rust` and plain, coverage baseline | 20:48 |
| Seven new scenarios planned and run (four builds each) | 21:06 |
| ghost_rider difftest written, 0 differences, 21 mutants caught | 21:03 |
| matrix and combat mutants (28 caught) | 21:07 |
| khosani-rooms with every trigger fired, rerun | 21:15 |
| Optional step: the replay mismatches recorded again in repeatable runs | 21:16-21:20 |
| End (ledger, docs, checks; test folder restored) | 21:22 |

## Files

- `tools/repro/rider-stages.txt`, `rider-console.txt`, `combat-skills.txt`, `combat-phoenix.txt`,
  `combat-serpent.txt`, `camera-modes.txt`, `khosani-rooms.txt`.
- `tools/rust-ghost_rider-difftest.mjs`, `src/rust/pathfinding/src/ghost_rider/difftest.cpp`, `difftest_root.rs`.
- `tools/rust-mutants.mjs`; `--cpp-unit` in `tools/rust-matrix-difftest.mjs` and `tools/rust-combat-difftest.mjs`.
- `tools/repro-run.mjs` (`#ini` lines, `#` inside words).

## Round 2 (lead, 2026-12-13 23:27, written 2026-12-14)

Class (a): ran in Rust in at least one of the 25 scenarios on the `--rust` build (the union of the at-exit counters),
and every one of those scenarios was identical frame for frame against the plain build (and against `--rust-check`,
with 0 differences in check mode). Class (b): every ported function of the five modules has a one-line mutant caught by
its difftest, rerun on the merged tree on 2026-12-14. Class (c): none.

| Module | (a) | (b) only: never ran in Rust in a scenario |
|---|---|---|
| phoenix | 37 of 38 | phoenix_set_dive_point |
| gametarget | 19 of 23 | object_open_pickup world_pick_ground_point object_try_unlock_or_open container_examine |
| ai_think | 25 of 32 | goal_do_nothing goal_do_approach_party goal_do_cast_spell goal_do_cast_at_point goal_do_special_attack goal_do_pickup clear_target_and_idle |
| party_inventory | 25 of 30 | party_inventory_add_item character_has_equipped_type character_find_equipped_type items_same_type character_use_equipped_item |
| localize | 23 of 28 | set_string_raw stub_ret0 get_language_name_buf get_language_code_buf get_string_ptr |

Notes: localize's five class-(b) functions have no caller in the source. The world mouse's display-only state (hover,
cursor, highlight, decals) is not in the state trace: `world_mouse_frame` is class (a) for its gameplay effects and
class (b) for those writes. `tools/repro/ai_think-stealth.txt` crashes every build (plain C++ included; see
docs/future/rust-port.md, Parallel round 2), so it counts for nothing here.

## Round 3 (lead, 2026-12-14)

Class (a): ran in Rust in at least one of the 54 completed scenarios on `--rust` or `--rust-check` (the union of the
at-exit counters), and every one of those scenarios was identical frame for frame against the merged plain build,
with 0 differences in check mode (Observed). Class (b): every ported function of the fourteen modules has a one-line
mutant caught by its difftest, rerun on the merged tree on 2026-12-14 (614 mutants). Class (c): none. Two scenarios
written by porters (`items-popup`, `player-console`) crash every build, plain C++ included, and count for nothing.

| Module | (a) | (b) only: never ran in Rust in a scenario |
|---|---|---|
| ai | 66 of 80 | offset_point_sideways is_combat_sub11 can_backstab_target path_find_append add_skill_from_behind disable_31 attack_target attack_target_sub10 net_attack_target start_travel charge_target travel_to_current_dest enter_sneaking enter_hiding |
| ai_combat | 23 of 28 | chase_target_until_in_range combat_follow_and_strike combat_close_strike consider_poison consider_jade_beam |
| ai_move | 17 of 17 | |
| boss_ai | 56 of 57 | character_is_not_boss |
| serpent | 34 of 45 | serpent_deactivate_parts serpent_part_is_busy_or_asleep serpent_wander_start serpent_wander_update serpent_whip_test serpent_whip_resolve_hit boss_part_deactivate; the four illusion functions (serpent_place_parts, serpent_illusion_start / _update / _freeze_party), which nothing in the C++ or in Sum.exe can start (Inferred from the only store to `pending_submode`, 0x20) |
| tiger | 45 of 50 | tiger_set_ride_anims tiger_set_foot_anims boss_dismount (no caller in the source) tiger_dismount tiger_script_hook |
| small_bosses | 49 of 51 | murod_oni_collect_area_hits murod_oni_apply_area_hits |
| player | 21 of 23 | Player::create, party_lists_atexit_cleanup (runs after the exit report) |
| items | 25 of 29 | character_can_equip_item item_can_destroy item_has_magic_info ring_format_info |
| vecquat | 40 of 81 | 41 functions, many of them called from inside other Rust functions of the module, which do not go through the counted entry points (src/rust/notes/vecquat.md) |
| character_instance | 39 of 49 | free_buffers rewind_anim setup_matrices ca_noop_2arg get_bone_bind_inverse set_anim_speed get_anim_root_velocity ca_stub_ret30_51b380 set_pos report_memory |
| objects | 25 of 27 | container_remove_item handle_to_index (multiplayer only) |
| ai_groups | 18 of 18 | |
| characters | 4 of 4 | |

In all, 462 of 559 ported functions are class (a). Round 2's modules gained from the round's new scenarios:
ai_think 27 of 32 (left: goal_do_nothing goal_do_approach_party goal_do_special_attack goal_do_pickup
clear_target_and_idle; for the first, second and fourth no code creates their goal types, Inferred by the scenario
writer), gametarget 22 of 23 (container_examine), party_inventory 28 of 30 (character_find_equipped_type
character_use_equipped_item), phoenix unchanged (phoenix_set_dive_point).

## Round 4 (lead, 2026-12-15)

Class (a): ran in Rust in at least one of the 84 scenarios that completed on `--rust` or `--rust-check` (the union of
the at-exit counters), and every one of those scenarios was identical frame for frame against the merged plain build,
with 0 differences in check mode (Observed). Class (b): every ported function of the ten modules has a one-line mutant
caught by its difftest (577 mutants, each porter's run; the merged tree reran the difftests, 0 differences, not the
mutants). Class (c): none. `player-console` and `items-popup` crash every build, as in round 3; `ai_think-stealth`,
`writer-gameplay-character` (cmd_character passes NULL to set_name) and `avoidance-console` (a second harness `summon`)
were not run (the last two crash on plain, the game agent's runs).

| Module | (a) | (b) only: never ran in Rust in a scenario |
|---|---|---|
| avoidance | 65 of 67 | avoid_age_segments avoid_record_axis_at |
| goals_doors | 47 of 65 | the 13 multiplayer functions (mp_*, matrix3_pack/unpack_orientation), ai_service_request, mp_handle_srv_req, lobj_door_is_open, lobj_find_textured_record, lobj_get_layer |
| spells | 29 of 36 | spell_prepare_cast spell_compute_resist spell_cast_launch_effects spell_effect_pool_full spell_effect_add spell_effect_alloc spell_effect_free |
| gameplay | 41 of 42 | cmd_character (its scenario crashes on plain) |
| pyrul_machival | 46 of 52 | pyrul_get_missile_origin random_stun_duration machival_pick_random_party_member machival_teleport machival_ai_special_move machival_ai_wait_move_end |
| late_bosses | 51 of 72 | 21 of Titus's functions: no scenario starts his fight (he stays character type 4 after the intro) |
| tentacle | 19 of 24 | tentacle_begin_rise tentacle_beast_tentacle_resurface tentacle_beast_cycle_tentacles cmd_tentacles cmd_tentacle_test |
| evil_joseph | 24 of 26 | camera_blend_sequence::time_left, ::advance (never run in Sum.exe either, the porter's notes) |
| skeleton | 36 of 48 | ui_stub_ret_543030 vim_free vim_write_header vim_copy_bitmaps get_root_rotation vertex_weights_add vertex_weights_clear_b ensure_skeleton_trigger set_skeleton_trigger_time find_state_skeleton find_action_skeleton report_memory |
| cutscene | 19 of 19 | |

In all, 377 of 451 ported functions are class (a). No undefined-behaviour event counter of the ten modules was
non-zero in any scenario (Observed); the only non-zero counts are the Tentacle grab's (picks, takes, throws,
landings, drops in tentacle-fight and tentacle-grab-golems), which are game events, not faults.

## Round 5 (lead, 2026-12-16)

Class (a): ran in Rust (Rust calls, not C++ calls) in at least one of the 109 scenarios on `--rust` or `--rust-check`
(the union of the at-exit counters of both builds, merged tree, 2026-12-15/16). 101 of those scenarios were identical frame for frame against the
merged plain build (`items-popup` crashes every build); the other seven differ through two known reads of never-written values (docs/future/rust-port.md,
"Parallel round 5"). Check mode found 0 differences in all of them (Observed). Class (b): every ported function has a
one-line mutant caught by its difftest (434 mutants, each porter's run; the merged tree reran the difftests, 0
differences, not the mutants). Class (c): none.

| Module | (a) | (b) only: never ran in Rust in a scenario |
|---|---|---|
| characterinfo | 55 of 65 | multi_charinfo_slot multi_charinfo_slot_release multi_charinfo_slots_clear charinfo_get_multi_appearance (multiplayer), skill_find_by_display_name character_set_chain_skill character_learn_chain_skill chain_config_find_skill chain_skill_get_points chain_skill_set_points |
| visibility_states | 13 of 25 | sort_points_clockwise make_initial_edge_tree pathvis_add_edge_node pathvis_edge_pool_init pathvis_insert_sorted add_or_remove_edge pathvis_free_edge_node pathvis_insert_by_side do_single_vis_check determine_point_visibility pathvis_bsp_contains loadgame_load_cb (the edge-tree code runs only with precalc_vis_method; the dual calls ran four of them in Sum-orig) |
| conversation | 50 of 51 | conversation::set_topic_available |
| fx | 49 of 54 | fx_level_restart fx_create_status_effect fx_create_spell_area character_equip_item_fx fx_summon_hook_stub |
| effect_mem | 33 of 37 | vfx_preload_by_name effects_alloc_stream_slot effects_preload_slot_ptr vfx_all_resident |
| vfx | 40 of 45 | set_stopped (C++ only, in check mode) vfx_base_clear init_vis_flags page_in_particle_bitmaps mesh_stub_ret10 |
| parse_strings | 25 of 103 | 78 (SkipWhitespace ran on the C++ side only), most of them the String class (String_alloc, String_c_str, String_trim ...) and the number-to-string helpers; the game agent's survey found the String unit never reached (Observed); why the 64-bit game never calls them is Unknown |
| ca_mesh | 6 of 12 | ca_ramp_curve_eval gr_glide_render_character_mesh gr_d3d_render_character_mesh ca_render_has_mesh ca_render_set_flags ca_render_stub_ret (the Glide and Direct3D paths are not used by the 64-bit build) |
| mainmenu (pilot) | 9 of 15 | mouse_in_panel start_new_game check_network_cb2 ui_open_options quit button_action (the scenarios load saves; the pilot's screen trace ran the rest, src/rust/notes/mainmenu.md) |
| registry (pilot) | 15 of 17 | RegDeleteValueA RegDeleteKeyA |

In all, 295 of 424 ported functions are class (a). *Corrected 2026-12-16:* the first count, 297, also took functions
that only the C++ side ran in check mode (vfx `set_stopped`, `SkipWhitespace`). Across every module of rounds 1-5, check mode compared about
1,602 million calls with 0 differences (agg5.mjs over the runs' logs, not committed).

## Round 6 (lead, 2026-12-16)

Class (a): ran in Rust (Rust calls, not C++ calls) in at least one of the 176 scenarios on `--rust` or `--rust-check`
(the union of the at-exit counters of both builds, merged tree b0b36f8). The scenarios were compared against the
settled reference build (`SETTLE_UNINIT`), no longer against plain (docs/future/rust-port.md, "Parallel round 6").
Check mode found 0 differences in all of them (Observed). Class (b): every ported function has a one-line mutant
caught by its difftest (each porter's run: 504 mutants over the seven level-script modules and ui_screens; the
merged tree reran the difftests, 0 differences, not the mutants). Class (c): none.

| Module | (a) | (b) only: never ran in Rust in a scenario |
|---|---|---|
| ls_core | 91 of 113 | savegame::report_sizes report_read_sizes write_character read_character read_groups get_visit_count set_visit_count get_bit get_float find_flag_level quest_evaluate level_item_remove automap_label_add automap_label_remove automap_labels_reset_level automap_label_count hot_button_clear hot_button_set, savegame_refresh_object_flags savegame_refresh_character_flags level_table_find_id level_table_display_name |
| ls_common | 83 of 103 | cmd_dont_load_fx cmd_do_frame_callback cmd_eax_save_props cmd_No_cutscenes level_script_restart level_script_reload level_ambient_find_at lc_entry_add lc_entry_clear lc_entry_exists lc_entry_mark_used lc_find_by_name script_guard_sees_player script_avoid_spline_find_free script_avoid_spline_in_use script_alloc_avoid_spline script_build_avoid_spline filename_has_cscript_suffix script_action_do_state script_check_visit_count |
| ls_lenele | 68 of 72 | ls_masad_leaving_cs_end ls_lenele1aa_action ls_test_use ls_eleh_action |
| ls_world | 47 of 51 | f01_action h01_goto_khosani h01_action desert_init |
| ls_iona | 61 of 67 | ionaext_rosl_intro_cs_end ionaext_action ionaext02_luminar_death_cs_end ionaext02_rosalind_remark ikaemosbottomint2_jekhar_remark sewer_action |
| ls_wolong | 60 of 63 | w2_pijian_death_cs_end wc_action jt_finish |
| ls_temples | 30 of 43 | goto_credits lp2_sg_intro_cs_end lp_sneak_frame lp_guard_in_group lp_sneak_remark lsf_lpalaceint_talked_to_joe lp_king_meeting_aoqi_cs_end lp_meeting_with_yago_cs_end lp_king_audience_b_cs_end ti_tiger_dismount_cs_end ti_tiger_escape_cs_end ti_act2_outro_cs_end ti_eavesdropping_cs_end (the palace sneak scenario crashes every build, below the table) |
| ui_screens | 26 of 28 | playmenu_open_save open_saveload_screen (the save screen's list depends on the test folder, so the scenarios leave it out) |
| harness | not counted per function | both units run in every scenario; under `--rust-check` the dual trace made 8,624 expand checks with 0 differences; the agent's 13 scenarios were byte-identical under the C++ and the Rust harness (harness.md) |

In all, 466 of 540 ported functions are class (a). Most of the rest are cutscene ends and actions the scenarios do not
reach, and save-game helpers; why each is not reached is not yet worked out (Unknown; the reach survey, reach.md, has the callers). Across
every module of rounds 1-6, check mode compared about 3,125 million calls with 0 differences; about 91 million of them
are round 6's, most in ls_core (61.0 million) and ls_common (29.9 million). Most level-file functions are trace-only,
so they have no compared-call count (agg6r.mjs over the runs' logs, not committed).

## Round 7 (lead, 2026-12-17)

Class (a): ran in Rust (Rust calls) in at least one of the 185 scenarios on `--rust` or `--rust-check` (the union of
the at-exit counters, merged tree a4d46561). The scenarios were compared against the settled build: all 185 identical.
Check mode found 0 real differences (the 18 `set_parent` reports were the check's own fault, fixed and rerun; see
docs/future/rust-port.md, "Parallel round 7"). Class (b): every ported function has a one-line mutant caught by its
difftest (581 mutants over the eight modules, each porter's run). Class (c): none.

| Module | (a) | (b) only: never ran in Rust in a scenario |
|---|---|---|
| game_misc | 42 of 55 | the multiplayer level-complete, difficulty and combat messages (8), iceland01_init desertnite01_init orenia01_init hillsnite01_init obj_mark_for_delete |
| engine_misc | 60 of 70 | anim_track::calc_scale_controls factorial bezier::set_points bezier::blend bezier::eval BitArray::free cross_2d lfsr_cipher::set_key get_key crypt |
| vfile | 73 of 113 | file_make_cd_path file_path_id_valid file_shutdown file_make_dirs file_exists_on_disk file_delete file_chdrive file_chdir FileReader_seek find_at find_in_path is_absolute_path find_free_slot open_found is_open Delete make_backup; the typed reads read_String_raw read_matrix read_matrix43 read_String read_string; the typed writes write_bool .. write_string_z (15); file_read/write_vector_array, file_read/write_int16_array |
| files | 51 of 71 | packfile_release_string_pool packfile_load_cd packfile_read_whole_file packfile_find_in_packfile Crc32::get cmdline_free cmdline_take_argument cmdline_check_unknown CmdLineParam::free_arg get_arg_int os_registry_hkey_from_string cd_prompt_disc2 build_stamp_get_name; LineFile (7) |
| mem_time | 27 of 36 | timer_close GameTimer::read GameTimer::write RealtimeTimer::reset SetRandomTimeout debug_error_deactivate_gr DebugError debug_noop_frame_end debug_noop_disp_rate |
| input_os | 55 of 65 | key_numlock_off key_close key_numlock_on key_numlock_is_on key_queue_not_empty mouse_di_read mouse_close mouse_di_close timer_wait os_atexit_nop |
| ui_gadget | 39 of 66 | unlink identity find_nearest_up find_nearest_down find_nearest_right is_shown get_first_child get_next_sibling set_hotkey clear_hotkeys set_hotspot set_disabled set_enabled clear_window_refs bitmap_set bitmap_draw; button_fire_click create_in_parent set_tooltip get_flags get_text get_drag_origin press draw_arrow; static_set_tooltip set_text get_text |
| ui_widgets | 29 of 75 | ui_element set_position set_size set_disabled set_enabled; atexit_nop_52f710 ui_play_sound ui_push_group ui_pop_group; fill_inset draw_bevel; slider set_tooltip; ui_tooltip::draw; the checkbox (9), radio button (2), cb_line, input box (13) and container (10) |

In all, 376 of 551 ported functions are class (a). Most of the rest are shutdown and close paths, multiplayer
messages, the line-file unit (never used by the single-player game in a scenario), the typed save writes, and the
checkbox, input box and container widgets that no screen reached so far opens. Why the typed save writes never ran
in Rust although every `savenow` scenario writes a save is Unknown (the save code may write its blocks another way;
not checked). Across every module of rounds 1-7, check mode compared about 4,711 million calls; about 1,406 million
of them are round 7's (mem_time 593 million, game_misc 390 million, files 203 million, vfile 119 million, engine_misc
81 million, input_os 17.7 million, ui_widgets 1.4 million, ui_gadget 0.35 million; agg7.mjs over the runs' logs, not
committed).

## Round 8 (lead, 2026-12-17)

Class (a): ran in Rust (Rust calls) in at least one of the 219 scenarios on `--rust` or `--rust-check` (the
union of the at-exit counters, merged tree 54abbd15). All 218 that run alone are identical to the settled build
(`save_check-load` needs a save from another run; docs/future/rust-port.md, "Parallel round 8"). Class (b): every ported
function has a one-line mutant caught by its difftest (each porter's run). Class (c): none.

| Module | (a) | (b) only: never ran in Rust in a scenario |
|---|---|---|
| ui_window | 34 of 38 | nav_up nav_down nav_right get_flags |
| ui_core | 68 of 71 | statscreen_set_reduced_textures ui_choice_popup_wait_release cmd_show_ui |
| hud | 51 of 61 | hud_level_exit_step_back_thunk hud_level_exit_step_back hud_confirm_level_exit_cb hud_key_h_cb hud_confirm_quit hud_confirm_quit_cb death_popup hud_party_dead hud_dead_clear_popups hud_mode_reset |
| dialogue | 55 of 57 | dialogue_box::free_label conversation_topic::push_clear_important |
| inventory | 83 of 93 | inventory_can_identify inventory_use_list_item_begin inventory_use_equipped_item_begin inventory_identify_item world_use_item_on_object world_use_equipped_item_on_object world_use_item_at_point item_info_popup_scroll_up item_info_popup_scroll_down item_info_popup_drag_scrollbar |
| shops | 44 of 50 | buysell_scroll_up buysell_scroll_down buysell_goto_armor buysell_goto_jewelry buysell_goto_misc buysell_drag_scrollbar |
| status | 50 of 52 | status_page_up status_page_down |
| skill_spell | 71 of 78 | skills_page1 skills_build_summon_menu skills_build_aimed_attack_menu skills_summon_popup_frame skills_aimed_attack_popup_frame character_use_skill_on character_cast_at_point |

456 of 500. The gaps are mostly the scroll and page buttons (no scenario clicks them; the scroll wheel reaches some),
the death and quit popups, and the summon and aimed-attack menus. Across every module of rounds 1-8, check mode
compared about 5,379 million calls; about 216 million of them are round 8's (counted over the runs' logs by a scratch
script, not committed).

## Round 9 (lead, 2026-12-18)

Class (a): ran in Rust (Rust calls) in at least one of the 253 batch scenarios on `--rust` or `--rust-check` (the
union of the at-exit counters, the merged tree). 251 are identical to the settled build on both builds; the other two
are explained in docs/future/rust-port.md, "Parallel round 9". Class (b): every ported function has a one-line mutant
caught by its difftest (each porter's run; ds_layer's three through their public callers). Class (c): none.

| Module | (a) | (b) only: never ran in Rust in a batch scenario |
|---|---|---|
| saveload | 36 of 36 | |
| options | 36 of 36 | |
| automap | 63 of 64 | cmd_save_map_labels (it rewrites automap_labels.tbl in the test folder: not run on purpose) |
| side_screens | 64 of 70 | journal_list_scroll_up journal_list_scroll_down journal_desc_scroll_up journal_desc_scroll_down journal_drag_scrollbar (no test save has enough quests to scroll) credits_mouse_in_panel (the credits screen runs only in state 9, where no caller runs) |
| sound_lib | 41 of 54 | sound_emitter_calc_volume sound_emitter_calc_pan sound_emitter_calc_doppler sound_emitter_calc_doppler_segment (behind sound_emitter_stub_false) eax_set_environment eax_set_environment_by_name eax_init eax_buffer_init eax_mute_reverb eax_restore_reverb eax_save_props eax_get_listener_props eax_set_listener_props (no EAX device) |
| ds_layer | 50 of 62 | ds_create_buffer ds_fill_buffer ds_get_3d_interface ds_play_3d ds_get_num_playing_channels ds_get_primary_buffer ds_error_string ds_disable_eax ds_estimate_duration ds3d_update_buffer ds3d_release_listener ds3d_init_listener (no PCM files, no EAX, 3D off) |
| sndstream | 25 of 26 | snd_stream_fill_pcm (no shipped stream is PCM) |
| game_sound | 28 of 29 | sound_emitter_update_frequency (the game passes only a zero or NULL velocity) |

343 of 377. Across every module of rounds 1-9, check mode compared about 6,039 million calls with 0 differences; about
54 million of them are round 9's (counted over the runs' logs by a scratch script, not committed).

## Round 10 (lead, 2026-12-18)

Class (a): ran in Rust in at least one of the 289 batch scenarios on `--rust` or `--rust-check` (the union of the at-exit
counters, the merged tree). All 289 are identical to the settled build in the state trace. The counters sit at the exported
functions: one that only its own module calls can run without being counted (**Inferred** for most of vfx_lines' twelve and
for `light_set_spot_angles`, which the C++ builds reach). Every ported function has a one-line mutant caught by its difftest.

| Module | (a) | Not counted in the batch |
|---|---|---|
| render_scene | 73 of 77 | char_fog_set fog_set_level_default fog_restore_level_default (no active table line) levelrender_get_flag_22fb6f7 (its timer never starts) |
| scene_effects | 60 of 61 | lamp_glow_set |
| level_load | 60 of 61 | s3d_read_color_record (the count is 0 in every level file) |
| lights | 30 of 33 | light_set_spot_angles light_sample_projected_bitmap gr_env_map_uv |
| gr3d | 60 of 65 | gr_project_size gr_poly_split_sections_draw gr_poly_split_at_tex_line float_strictly_between gr_poly_split_edge_vertex (a texture above the back end's limit) |
| gr2d | 59 of 63 | gr_deactivate gr_get_aspect gr_get_video_memory_mb gr_set_alpha_test |
| vfx_lines | 31 of 43 | node_get_pos node_get_orient get_channel64 get_channel70 get_channel7c get_channel88 get_channel94 tex_relocate tex_load_bitmap line_3d bitmap_3d_projected oriented_quad |

373 of 403. Check mode compared about 9,580 million calls over rounds 1-10, about 2,346 million of them round 10's.

## Round 11 (lead, 2026-12-19)

Class (a): ran in at least one of the 361 batch scenarios on `--rust-check` (the union of the at-exit counters, the merged tree). All 361
are identical to the settled build in the state trace. gl_backend's start-up functions run before the counters are reset at the first
load (**Inferred** for `gr_opengl_init_context`, `gl_init_multitexture`, `gl_extension_supported`, `gr_opengl_texture_init`).

| Module | (a) | Not counted in the batch |
|---|---|---|
| gl_backend | 33 of 44 | gl_convert_a8_to_rgba8888 gr_opengl_tcache_close gr_opengl_texture_init gr_opengl_get_current_mode gl_init_multitexture gl_extension_supported gr_opengl_init_context gr_opengl_apply_tint gl_setup_multitexture_state gr_opengl_set_antialias clamp_ubyte |
| bitmaps | 51 of 60 | bm_bits_per_pixel bm_reload bm_get_data bm_lock_pcx bm_lock_m2v pcx_read_header pcx_read_bitmap m2v_read_header m2v_read_bitmap |
| levelrender | 11 of 11 | |
| char_harm | 40 of 41 | spell_apply_hit_effects (multiplayer callers only) |
| char_motion | 59 of 60 | update_layer (a console command only) |
| char_records | 29 of 29 | |

223 of 245. Check mode compared about 12,098 million calls over rounds 1-11, about 826 million of them round 11's.

## Round 12 (lead, 2026-12-21)

Counted by the game agent on a coverage build of the round's 68 units: a function is reached when a scenario calls it more often than a
load-and-exit run of the same save. 33 of the 45 functions that `lanes12.md` called never reached are reached by the new scenarios. The 12
left: `item_obj::~item_obj`, `cutscene_camera_sequence::~cutscene_camera_sequence`, `camera_sequence::~camera_sequence` (load and exit only),
`fx_summon_hook`, `skeleton::~skeleton`, `vim_reload_bitmaps` (no scenario); `RecordExceptionInfo`, `hprintf`, `modern_crash_filter` (the
planted crash, `[Debug] PlantCrash`); `frametime_wait_us`, `mem_time_frametime_wait_us` (a free run with a frame cap); `launch_updater` (never
run, by design). All **Observed**.
