# Round 6: the reach survey, the scope ledger of everything not yet in Rust (game agent, 2026-12-16)

**What was measured.** One source-coverage build (`link-build --config experimental --compiler clang --arch x64
--profile-units ...`, plain C++, no Rust) at e26a2fb (the round-6 prep commit), **196 units instrumented in one build**:
every `src/decomp/game/*.cpp` and `src/decomp/vsdk/**/*.cpp` that carries no `RUST_` define (`grep -L RUST_`), except
`vsdk/gr_glide.cpp`, `vsdk/gr_direct3d.cpp` and `vsdk/unnamed_d3d_tcache_0x54bb30.cpp` (not carried over). Profiling all
196 in one build worked (build 2.5 min; no split needed). Only these units were measured: a function of any other unit
(the Rust-ported units, `modern/`, `experimental/`) has no count here. Functions defined in headers are not counted.

**Runs (Observed, 2026-12-16 07:03-08:43, both game slots).** 108 scenario runs counted, one each on the coverage build: `walk-masad`, levels48 (below) and every `tools/repro/*.txt` present at the start of the survey except `player-console` and `items-popup` (they crash every build); 45 load-and-exit runs (`atframe 5`), one on each save the scenarios and queue scenarios use (`_save-<save>`), including saves 04 and pt-03 (the two baselines of round 5). Not counted: `ai_think-stealth`, `avoidance-console` and `writer-gameplay-character` crashed on the coverage build as in round 5 (repro-run: "is not running (crashed?)"; each left an empty profile); nor `spells-console-v3`, whose trace is complete (2,400 frames) but whose profile was empty at exit in two runs (08:14 and 08:42; Unknown why). `phoenix-dive` also left an empty profile once and gave a full one on its rerun (08:41). The queue scenarios of this round are not in this file: `reach-r6-game.md`.

**"Beyond load".** A scenario calls a function beyond load when its count exceeds the largest of: the save-04
load-and-exit run, the pt-03 load-and-exit run, and the load-and-exit run on that scenario's own save
(`_save-<save>`, one per save the scenarios use). The "Load" column is the largest count of any load-and-exit run.
"load/exit only" = called, but never more often than a load-and-exit run. **levels48** is the 48-level run
in frame mode (the scenario of `src/rust/notes/scripts-check.md`, round 5; `tools/link-soak.mjs`'s level list): save pt-03,
`poke 2493a16 1` (`No_cutscenes`), then `level NAME NAME` for each of the 48 levels, 300 frames apart; 14,700 frames,
`level_script_init` ran 49 times (the load and the 48 changes) and the exe exited normally (Observed). It runs each level's init and frame code for 300 frames with no input and no
cutscenes, so it fires few triggers. (The wall-clock soak, `link-soak.mjs`, was not used: it force-kills the exe after a
failed level, which writes no profile.)

**Trace check (Observed, 2026-12-16 07:06).** `walk-masad` on the coverage build against the plain build of the same commit: identical, 4,800 frames (`trace-diff`, lengths checked), before any count was used. The queue scenarios also compare each coverage run with plain (their `.result` files): identical in 60 of the 65 that ran; in 5 (writer-ls-ionaext, -ionaext-lift, -khosanistrng-act1, -lenele2aa-2ab, -templeint-myth) the coverage run departs from plain at frames 471-8,167, always in camera and level_time first (Unknown why; see their .result). The 108 survey scenarios were not each compared with plain.

Areas are assigned by unit name (`reachmd.mjs`): level scripts = the 38 `level_script_*` files and the machinery
(`level_scripts.cpp`, `level_scripts_common.cpp`, `script_internal.cpp`); multiplayer = the `multi*`, network, PXO,
lobby, game-list and packet units; script editor = `unnamed_script_editor` and `unnamed_editor_dialogs`; interface,
rendering, sound, files/OS/input by name; the rest is everything else.

Columns of the per-unit tables: function (demangled), total calls over all scenario runs and levels48 (load-and-exit
runs not included), the largest count of a load-and-exit run, the scenarios that call it beyond load (at most 6 named).

## Summary per area

| Area | Units | Functions | Reached (any run) | Beyond load | Never |
|---|---|---|---|---|---|
| Level scripts | 41 | 531 | 398 | 370 | 133 |
| Multiplayer | 33 | 512 | 10 | 3 | 502 |
| Script editor | 2 | 125 | 4 | 3 | 121 |
| Interface | 39 | 1113 | 491 | 464 | 622 |
| Rendering | 29 | 634 | 447 | 411 | 187 |
| Sound | 7 | 203 | 144 | 116 | 59 |
| Files, OS, input | 26 | 421 | 248 | 180 | 173 |
| The rest | 19 | 215 | 119 | 97 | 96 |
| **All** | 196 | 3754 | 1861 | 1644 | 1893 |

## Never reached: reasons, counted (Inferred from a source scan; details in "Never reached, with a reason")

| Reason | Functions |
|---|---|
| multiplayer only | 509 |
| callers never reached | 409 |
| a caller runs, the call is not made | 344 |
| no caller in the source | 238 |
| the script editor | 141 |
| only through a table or pointer (a hook or callback), never invoked | 119 |
| callers only in code not measured here | 46 |
| callers never reached, some not measured | 39 |
| registered as a callback or pointer, never invoked | 23 |
| constructor, destructor or operator | 15 |
| console command only | 10 |

# Level scripts

| Unit | Functions | Reached | Beyond load | Never |
|---|---|---|---|---|
| game/level_script_catacombs.cpp | 15 | 11 | 9 | 4 |
| game/level_script_courtyard.cpp | 11 | 6 | 6 | 5 |
| game/level_script_eleh.cpp | 5 | 3 | 3 | 2 |
| game/level_script_ikaemosbottomint.cpp | 1 | 1 | 1 | 0 |
| game/level_script_ikaemosext.cpp | 2 | 2 | 2 | 0 |
| game/level_script_ikaemosext2.cpp | 2 | 2 | 2 | 0 |
| game/level_script_ikaemosl2.cpp | 5 | 4 | 4 | 1 |
| game/level_script_ikaemosu.cpp | 7 | 5 | 5 | 2 |
| game/level_script_iona_ext2.cpp | 5 | 4 | 4 | 1 |
| game/level_script_ionaext.cpp | 11 | 9 | 9 | 2 |
| game/level_script_jadetemple.cpp | 12 | 6 | 6 | 6 |
| game/level_script_khosanilab2.cpp | 5 | 5 | 5 | 0 |
| game/level_script_khosanistrng.cpp | 4 | 3 | 3 | 1 |
| game/level_script_lenele1aa.cpp | 6 | 4 | 4 | 2 |
| game/level_script_lenele1ab.cpp | 1 | 1 | 1 | 0 |
| game/level_script_lenele2aa.cpp | 7 | 5 | 5 | 2 |
| game/level_script_lenele2ab.cpp | 6 | 5 | 5 | 1 |
| game/level_script_lenele2d.cpp | 4 | 2 | 2 | 2 |
| game/level_script_lenele3a.cpp | 3 | 2 | 2 | 1 |
| game/level_script_lenele3d.cpp | 4 | 3 | 3 | 1 |
| game/level_script_liangshan.cpp | 20 | 16 | 16 | 4 |
| game/level_script_lpalaceint.cpp | 12 | 6 | 6 | 6 |
| game/level_script_lpalaceint02.cpp | 5 | 3 | 3 | 2 |
| game/level_script_masad.cpp | 13 | 10 | 10 | 3 |
| game/level_script_rand_desert.cpp | 1 | 1 | 1 | 0 |
| game/level_script_rand_forest01.cpp | 6 | 5 | 5 | 1 |
| game/level_script_rand_forestnite1.cpp | 5 | 5 | 5 | 0 |
| game/level_script_rand_hills01.cpp | 7 | 5 | 5 | 2 |
| game/level_script_sewers.cpp | 19 | 17 | 17 | 2 |
| game/level_script_slums.cpp | 7 | 5 | 5 | 2 |
| game/level_script_tancredhouse.cpp | 3 | 1 | 1 | 2 |
| game/level_script_temple_inside.cpp | 10 | 3 | 3 | 7 |
| game/level_script_templeint2.cpp | 16 | 12 | 12 | 4 |
| game/level_script_test.cpp | 3 | 0 | 0 | 3 |
| game/level_script_wolong_caverns.cpp | 13 | 8 | 8 | 5 |
| game/level_script_wolong.cpp | 4 | 2 | 2 | 2 |
| game/level_script_wolong2.cpp | 15 | 11 | 11 | 4 |
| game/level_script_worldmap.cpp | 23 | 12 | 12 | 11 |
| game/level_scripts_common.cpp | 78 | 60 | 59 | 18 |
| game/level_scripts.cpp | 127 | 109 | 84 | 18 |
| game/script_internal.cpp | 28 | 24 | 24 | 4 |

## game/level_script_catacombs.cpp

15 functions: 11 reached in some run, 9 beyond load, 4 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_catacombs_frame()` | 299 | 468 | levels48 |
| `ls_catacombs_init()` | 1 | 1 | levels48 |
| `ls_catacombs_sync_object_positions()` | 299 | 468 | levels48 |
| `lsf_ball1_used()` | 0 | 1 | load/exit only |
| `lsf_ball2_used()` | 0 | 1 | load/exit only |
| `lsf_carados_cutscene()` | 299 | 468 | levels48 |
| `lsf_catacombs_boss_dead()` | 299 | 468 | levels48 |
| `lsf_catacombs_flag_bones_comment()` | 299 | 468 | levels48 |
| `lsf_catacombs_flag_statues_comment()` | 299 | 468 | levels48 |
| `lsf_catacombs_flag_way_comment()` | 299 | 468 | levels48 |
| `lsf_maindoor_open()` | 299 | 468 | levels48 |
| `ls_carados_intro_cs_end()` | 0 | 0 | **never** |
| `ls_catacombs_lobj_state(char const*)` | 0 | 0 | **never** |
| `ls_catacombs_use(char const*)` | 0 | 0 | **never** |
| `lsf_catacombs_flag_iona_comment()` | 0 | 0 | **never** |

## game/level_script_courtyard.cpp

11 functions: 6 reached in some run, 6 beyond load, 5 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_lenele1c_frame()` | 299 | 0 | levels48 |
| `ls_lenele1c_init()` | 1 | 0 | levels48 |
| `ls_lenele1d_frame()` | 11399 | 320 | writer-gameplay-console, writer-statscreen, writer-gameplay-join, party_inventory-calls, writer-help-state, gametarget-bag (+1) |
| `ls_lenele1d_init()` | 8 | 1 | levels48 |
| `ls_lenele1e_init()` | 1 | 0 | levels48 |
| `lsf_lenele1c_flag_found_flece()` | 299 | 0 | levels48 |
| `ls_lenele1c_flece_intro_cs_end()` | 0 | 0 | **never** |
| `ls_lenele1c_flece_intro_p2_cs_end()` | 0 | 0 | **never** |
| `ls_lenele1c_use(char const*)` | 0 | 0 | **never** |
| `ls_lenele1d_use(char const*)` | 0 | 0 | **never** |
| `ls_lenele1e_use(char const*)` | 0 | 0 | **never** |

## game/level_script_eleh.cpp

5 functions: 3 reached in some run, 3 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_eleh_fade_place_party_frame()` | 2936 | 273 | writer-tour-eleh, levels48 |
| `ls_eleh_frame()` | 2936 | 273 | writer-tour-eleh, levels48 |
| `ls_eleh_init()` | 2 | 1 | levels48 |
| `ls_eleh_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_eleh_use(char const*)` | 0 | 0 | **never** |

## game/level_script_ikaemosbottomint.cpp

1 functions: 1 reached in some run, 1 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_ikaemosbottomint_init()` | 1 | 0 | levels48 |

## game/level_script_ikaemosext.cpp

2 functions: 2 reached in some run, 2 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_ikaemosext_frame()` | 299 | 0 | levels48 |
| `ls_ikaemosext_init()` | 1 | 0 | levels48 |

## game/level_script_ikaemosext2.cpp

2 functions: 2 reached in some run, 2 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_ikaemosext2_frame()` | 299 | 0 | levels48 |
| `ls_ikaemosext2_init()` | 1 | 0 | levels48 |

## game/level_script_ikaemosl2.cpp

5 functions: 4 reached in some run, 4 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_ikaemosbottomint2_frame()` | 45996 | 1 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, levels48 |
| `ls_ikaemosbottomint2_init()` | 6 | 1 | writer-late_bosses-titus-level, levels48, writer-late_bosses-titus-exitto |
| `ls_ikaemosbottomint2_titus_death_cs_end()` | 1 | 0 | writer-late_bosses-titus-exitto |
| `ls_ikaemosbottomint2_titus_intro_cs_end()` | 6 | 0 | writer-late_bosses-titus-level, lateboss-titus, late_bosses-titus-console, levels48, writer-late_bosses-titus-exitto |
| `ls_ikaemosbottomint2_jekhar_remark()` | 0 | 0 | **never** |

## game/level_script_ikaemosu.cpp

7 functions: 5 reached in some run, 5 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_ikaemostopint_frame()` | 4252 | 390 | ikaemos-hover, levels48 |
| `ls_ikaemostopint_init()` | 2 | 1 | levels48 |
| `ls_ikaemostopint_main_door()` | 4252 | 390 | ikaemos-hover, levels48 |
| `lsf_ikaemos_boss_killed()` | 4252 | 390 | ikaemos-hover, levels48 |
| `lsf_ikaemos_found_boss()` | 4252 | 390 | ikaemos-hover, levels48 |
| `ls_ikaemos_pking_intro_cs_end()` | 0 | 0 | **never** |
| `ls_ikaemostopint_use(char const*)` | 0 | 0 | **never** |

## game/level_script_iona_ext2.cpp

5 functions: 4 reached in some run, 4 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_ionaext02_frame()` | 34566 | 339 | late_bosses-luminar-console, lateboss-luminar, late_bosses-luminar-fight, ai_combat-luminar-grab, writer-late_bosses-titus-exitto, levels48 |
| `ls_ionaext02_init()` | 6 | 1 | levels48 |
| `ls_ionaext02_luminar_death_cs_end()` | 1 | 0 | late_bosses-luminar-fight |
| `ls_ionaext02_luminar_intro_cs_end()` | 4 | 0 | ai_combat-luminar-grab, lateboss-luminar, late_bosses-luminar-console, late_bosses-luminar-fight |
| `ls_ionaext02_rosalind_remark()` | 0 | 0 | **never** |

## game/level_script_ionaext.cpp

11 functions: 9 reached in some run, 9 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_ionaext_fade_place_party_frame()` | 5256 | 618 | writer-tour-ionaext, levels48 |
| `ls_ionaext_frame()` | 5256 | 618 | writer-tour-ionaext, levels48 |
| `ls_ionaext_init()` | 2 | 1 | levels48 |
| `ls_ionaext_nar_iona_cs_end()` | 1 | 0 | levels48 |
| `lsf_iona_ext_flag_chick_cam()` | 5256 | 618 | writer-tour-ionaext, levels48 |
| `lsf_iona_ext_flag_sweep()` | 5256 | 618 | writer-tour-ionaext, levels48 |
| `lsf_iona_ext_flag_wood_cam()` | 5256 | 618 | writer-tour-ionaext, levels48 |
| `lsf_iona_ext_found_rosalind()` | 5255 | 618 | writer-tour-ionaext, levels48 |
| `lsf_iona_ext_played_intro()` | 5256 | 618 | writer-tour-ionaext, levels48 |
| `ls_ionaext_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_ionaext_rosl_intro_cs_end()` | 0 | 0 | **never** |

## game/level_script_jadetemple.cpp

12 functions: 6 reached in some run, 6 beyond load, 6 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_jadetemple_frame()` | 9652 | 253 | small_bosses-murod-stages, small_bosses-murod, levels48 |
| `ls_jadetemple_init()` | 3 | 1 | levels48 |
| `ls_jadetemple_murod_intro_cs_end()` | 2 | 0 | small_bosses-murod-stages, small_bosses-murod |
| `ls_jadetemple_murod_trans_cs_end()` | 1 | 0 | small_bosses-murod-stages |
| `lsf_murod_intro()` | 9652 | 253 | small_bosses-murod-stages, small_bosses-murod, levels48 |
| `lsf_tg_intro()` | 9652 | 253 | small_bosses-murod-stages, small_bosses-murod, levels48 |
| `jt_lose_item(char const*, char*)` | 0 | 0 | **never** |
| `ls_jadetemple_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_jadetemple_finish()` | 0 | 0 | **never** |
| `ls_jadetemple_murod_death_cs_end()` | 0 | 0 | **never** |
| `ls_jadetemple_tiger_ghost_intro_cs_end()` | 0 | 0 | **never** |
| `lsf_tiger2_dead()` | 0 | 0 | **never** |

## game/level_script_khosanilab2.cpp

5 functions: 5 reached in some run, 5 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_khosanilab2_frame()` | 24607 | 776 | writer-pyrul_machival-pyrul-range, pyrul_machival-pyrul-console, lateboss-pyrul, writer-goals_doors-locked-gate, levels48 |
| `ls_khosanilab2_init()` | 5 | 1 | levels48 |
| `ls_khosanilab2_pyrul_death_cs_end()` | 1 | 0 | pyrul_machival-pyrul-console |
| `ls_khosanilab2_pyrul_intro_cs_end()` | 3 | 0 | lateboss-pyrul, pyrul_machival-pyrul-console, writer-pyrul_machival-pyrul-range |
| `lsf_khosanilab2_flag_pyrulstart()` | 24607 | 776 | writer-pyrul_machival-pyrul-range, pyrul_machival-pyrul-console, lateboss-pyrul, writer-goals_doors-locked-gate, levels48 |

## game/level_script_khosanistrng.cpp

4 functions: 3 reached in some run, 3 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_khosanistrng_frame()` | 2850 | 210 | writer-tour-khosanistrng, levels48 |
| `ls_khosanistrng_init()` | 2 | 1 | levels48 |
| `lsf_khosani_strng_talked_to_portal()` | 2551 | 210 | writer-tour-khosanistrng |
| `ls_khosanistrng_action(dialogue_action*)` | 0 | 0 | **never** |

## game/level_script_lenele1aa.cpp

6 functions: 4 reached in some run, 4 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_lenele1aa_frame()` | 10249 | 0 | characters-levels, localize-levels, characterinfo-chains-console, camera-modes, levels48 |
| `ls_lenele1aa_init()` | 8 | 0 | characters-levels, localize-levels, camera-modes, characterinfo-chains-console, levels48 |
| `lsf_lenele_flag_cart_played()` | 10249 | 0 | characters-levels, localize-levels, characterinfo-chains-console, camera-modes, levels48 |
| `lsf_lenele1aa_jekhar_talk()` | 10249 | 0 | characters-levels, localize-levels, characterinfo-chains-console, camera-modes, levels48 |
| `ls_lenele1aa_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_lenele1aa_use(char const*)` | 0 | 0 | **never** |

## game/level_script_lenele1ab.cpp

1 functions: 1 reached in some run, 1 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_lenele1ab_init()` | 1 | 0 | levels48 |

## game/level_script_lenele2aa.cpp

7 functions: 5 reached in some run, 5 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `empty_function()` | 710057 | 802 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto (+100) |
| `ls_lenele2aa_frame()` | 299 | 213 | levels48 |
| `ls_lenele2aa_init()` | 1 | 1 | levels48 |
| `lsf_lenele2aa_flag_vengence_done()` | 299 | 213 | levels48 |
| `lsf_lenele2aa_flag_victim_dead()` | 299 | 213 | levels48 |
| `ls_lenele2aa_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_lenele2aa_use(char const*)` | 0 | 0 | **never** |

## game/level_script_lenele2ab.cpp

6 functions: 5 reached in some run, 5 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_lenele2ab_frame()` | 299 | 0 | levels48 |
| `ls_lenele2ab_init()` | 1 | 0 | levels48 |
| `lsf_lenele2ab_flag_ask_help()` | 299 | 0 | levels48 |
| `lsf_lenele2ab_flag_escort_1()` | 299 | 0 | levels48 |
| `lsf_lenele2ab_flag_escort_complete()` | 299 | 0 | levels48 |
| `ls_lenele2ab_action(dialogue_action*)` | 0 | 0 | **never** |

## game/level_script_lenele2d.cpp

4 functions: 2 reached in some run, 2 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_lenele2d_frame()` | 299 | 121 | levels48 |
| `ls_lenele2d_init()` | 1 | 1 | levels48 |
| `ls_lenele2d_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_lenele2d_use(char const*)` | 0 | 0 | **never** |

## game/level_script_lenele3a.cpp

3 functions: 2 reached in some run, 2 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_lenele3a_init()` | 1 | 0 | levels48 |
| `ls_lenele3a_leave()` | 1 | 0 | levels48 |
| `ls_lenele3a_use(char const*)` | 0 | 0 | **never** |

## game/level_script_lenele3d.cpp

4 functions: 3 reached in some run, 3 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_ionaext02_leave()` | 7 | 1 | levels48 |
| `ls_lenele3d_frame()` | 299 | 0 | levels48 |
| `ls_lenele3d_init()` | 1 | 0 | levels48 |
| `ls_lenele3d_use(char const*)` | 0 | 0 | **never** |

## game/level_script_liangshan.cpp

20 functions: 16 reached in some run, 16 beyond load, 4 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_liangshan_frame()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `ls_liangshan_init()` | 2 | 1 | levels48 |
| `ls_liangshan_poison_check()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `lsf_li_intro()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `lsf_liangshan_flag_bones_comment()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `lsf_liangshan_flag_finished_quest()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `lsf_liangshan_flag_grave_comment()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `lsf_liangshan_flag_lair_comment()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `lsf_liangshan_flag_noise_comment()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `lsf_liangshan_flag_pit_comment()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `lsf_liangshan_flag_shrine_comment()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `lsf_liangshan_flag_stone_comment()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `lsf_liangshan_flag_village_comment()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `lsf_liangshan_flag_wave2()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `lsf_liangshan_flag_wave3()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `lsf_liangshan_flag_wave4()` | 3124 | 415 | writer-tour-liangshan, levels48 |
| `ls_liangshan_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_liangshan_serp_phnx_intro_cs_end()` | 0 | 0 | **never** |
| `ls_liangshan_start_wave1()` | 0 | 0 | **never** |
| `ls_liangshan_use(char const*)` | 0 | 0 | **never** |

## game/level_script_lpalaceint.cpp

12 functions: 6 reached in some run, 6 beyond load, 6 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_lpalaceint_frame()` | 5927 | 280 | palace-disguise, writer-cutscene-play, writer-cutscene-load, levels48 |
| `ls_lpalaceint_guard_in_group(Character*, bool)` | 132 | 0 | levels48 |
| `ls_lpalaceint_init()` | 4 | 1 | levels48 |
| `ls_lpalaceint_sneak_frame()` | 299 | 0 | levels48 |
| `ls_lpalaceint_sneak_remark()` | 299 | 0 | levels48 |
| `lsf_lpalaceint_talked_to_joe()` | 299 | 0 | levels48 |
| `ls_lpalaceint_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_lpalaceint_king_audience_b_cs_end()` | 0 | 0 | **never** |
| `ls_lpalaceint_king_meeting_aoqi_cs_end()` | 0 | 0 | **never** |
| `ls_lpalaceint_meeting_with_yago_cs_end()` | 0 | 0 | **never** |
| `ls_lpalaceint_talk_to_king()` | 0 | 0 | **never** |
| `ls_lpalaceint_use(char const*)` | 0 | 0 | **never** |

## game/level_script_lpalaceint02.cpp

5 functions: 3 reached in some run, 3 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_lpalaceint02_frame()` | 12985 | 387 | writer-avoidance-axis-age, writer-blizzard-avoid, fx-firewall-areas, writer-avoidance-axis-v2, levels48 |
| `ls_lpalaceint02_init()` | 5 | 1 | levels48 |
| `ls_lpalaceint02_leave()` | 5 | 1 | levels48 |
| `ls_lpalaceint02_sg_intro_cs_end()` | 0 | 0 | **never** |
| `ls_lpalaceint02_use(char const*)` | 0 | 0 | **never** |

## game/level_script_masad.cpp

13 functions: 10 reached in some run, 10 beyond load, 3 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_masad_action(dialogue_action*)` | 1 | 0 | gametarget-mouse |
| `ls_masad_frame()` | 22137 | 628 | character_instance-turn-anims, visibility_states-precalc, effect_mem-console, walk-masad, writer-visibility_states-precalc-walk, gametarget-mouse (+2) |
| `ls_masad_game_intro_cs_end()` | 1 | 0 | levels48 |
| `ls_masad_game_pre_intro_cs_end()` | 1 | 0 | levels48 |
| `ls_masad_init()` | 9 | 1 | levels48 |
| `ls_masad_leave()` | 9 | 1 | levels48 |
| `lsf_masad_barb()` | 22137 | 628 | character_instance-turn-anims, visibility_states-precalc, effect_mem-console, walk-masad, writer-visibility_states-precalc-walk, gametarget-mouse (+2) |
| `lsf_masad_flag_gathering()` | 22137 | 628 | character_instance-turn-anims, visibility_states-precalc, effect_mem-console, walk-masad, writer-visibility_states-precalc-walk, gametarget-mouse (+2) |
| `lsf_masad_intro()` | 22137 | 628 | character_instance-turn-anims, visibility_states-precalc, effect_mem-console, walk-masad, writer-visibility_states-precalc-walk, gametarget-mouse (+2) |
| `lsf_masad_talked_to_nath()` | 22137 | 628 | character_instance-turn-anims, visibility_states-precalc, effect_mem-console, walk-masad, writer-visibility_states-precalc-walk, gametarget-mouse (+2) |
| `ls_masad_leaving_cs_end()` | 0 | 0 | **never** |
| `ls_masad_reset_fire()` | 0 | 0 | **never** |
| `ls_masad_use(char const*)` | 0 | 0 | **never** |

## game/level_script_rand_desert.cpp

1 functions: 1 reached in some run, 1 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_rand_desert_init()` | 1 | 0 | levels48 |

## game/level_script_rand_forest01.cpp

6 functions: 5 reached in some run, 5 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_rand_forest01_frame()` | 27905 | 1 | serpent-porter-console, serpent-console, serpent-stages, combat-serpent, levels48 |
| `ls_rand_forest01_init()` | 5 | 1 | levels48 |
| `ls_rand_forest01_serpent_dismount_cs_end()` | 4 | 0 | combat-serpent, serpent-console, serpent-porter-console, serpent-stages |
| `ls_rand_forest01_serpent_escape_cs_end()` | 4 | 0 | combat-serpent, serpent-console, serpent-porter-console, serpent-stages |
| `ls_rand_forest01_serpent_intro_cs_end()` | 4 | 0 | combat-serpent, serpent-console, serpent-porter-console, serpent-stages |
| `ls_rand_forest01_action(dialogue_action*)` | 0 | 0 | **never** |

## game/level_script_rand_forestnite1.cpp

5 functions: 5 reached in some run, 5 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_rand_forestnite1_frame()` | 44279 | 1 | ai_combat-summons, undead-rider, avoidance-console-v2, ai-console, characterinfo-chain, ai_move-turn-anims (+8) |
| `ls_rand_forestnite1_ghost_dismount_cs_end()` | 11 | 0 | ai-console, ai-savenow, ai_combat-summons, ai_move-turn-anims, ai_think-cast-spell, avoidance-console-v2 (+5) |
| `ls_rand_forestnite1_ghost_escape_cs_end()` | 2 | 0 | avoidance-console-v2, rider-stages |
| `ls_rand_forestnite1_ghost_intro_cs_end()` | 13 | 0 | ai-console, ai-savenow, ai_combat-summons, ai_move-turn-anims, ai_think-cast-spell, avoidance-console-v2 (+7) |
| `ls_rand_forestnite1_init()` | 15 | 1 | cutscene-console |

## game/level_script_rand_hills01.cpp

7 functions: 5 reached in some run, 5 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_rand_hills01_frame()` | 40720 | 1 | phoenix-console, phoenix-porter-stages, phoenix-stages, phoenix-dive, combat-phoenix, phoenix-porter-console (+1) |
| `ls_rand_hills01_init()` | 7 | 1 | levels48 |
| `ls_rand_hills01_phoenix_dismount_cs_end()` | 5 | 0 | combat-phoenix, phoenix-console, phoenix-dive, phoenix-porter-stages, phoenix-stages |
| `ls_rand_hills01_phoenix_escape_cs_end()` | 5 | 0 | combat-phoenix, phoenix-console, phoenix-porter-console, phoenix-porter-stages, phoenix-stages |
| `ls_rand_hills01_phoenix_intro_cs_end()` | 6 | 0 | combat-phoenix, phoenix-console, phoenix-dive, phoenix-porter-console, phoenix-porter-stages, phoenix-stages |
| `ls_rand_hills01_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_rand_hills01_goto_khosanistrng()` | 0 | 0 | **never** |

## game/level_script_sewers.cpp

19 functions: 17 reached in some run, 17 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_sewer_create_avoid_spline()` | 5 | 0 | combat-golems, combat-skills, tentacle-fight, tentacle-grab-golems, writer-tentacle-testmode |
| `ls_sewer_frame()` | 2072 | 245 | stealth-skills, levels48 |
| `ls_sewer_init()` | 2 | 1 | levels48 |
| `ls_sewer_tb_intro_cs_end()` | 5 | 0 | combat-golems, combat-skills, tentacle-fight, tentacle-grab-golems, writer-tentacle-testmode |
| `ls_sewerboss_frame()` | 42677 | 311 | writer-tentacle-testmode, tentacle-fight, combat-golems, tentacle-grab-golems, characterinfo-chains-console, ai_groups-console (+5) |
| `ls_sewerboss_golems_dead()` | 85354 | 622 | writer-tentacle-testmode, tentacle-fight, combat-golems, tentacle-grab-golems, characterinfo-chains-console, ai_groups-console (+5) |
| `ls_sewerboss_init()` | 11 | 1 | levels48, writer-cutscene-load |
| `ls_sewerboss_leave()` | 11 | 1 | levels48, writer-cutscene-load |
| `lsf_sewer_flag_found_crate()` | 2072 | 245 | stealth-skills, levels48 |
| `lsf_sewer_flag_scene_a()` | 2072 | 245 | stealth-skills, levels48 |
| `lsf_sewer_found_tb()` | 42677 | 311 | writer-tentacle-testmode, tentacle-fight, combat-golems, tentacle-grab-golems, characterinfo-chains-console, ai_groups-console (+5) |
| `lsf_sewers_flag_crate_comment()` | 2072 | 245 | stealth-skills, levels48 |
| `lsf_sewers_flag_different_comment()` | 2072 | 245 | stealth-skills, levels48 |
| `lsf_sewers_flag_doll_comment()` | 2072 | 245 | stealth-skills, levels48 |
| `lsf_sewers_flag_passage_comment()` | 2072 | 245 | stealth-skills, levels48 |
| `lsf_sewers_flag_smell_comment()` | 2072 | 245 | stealth-skills, levels48 |
| `lsf_sewers_flag_where_comment()` | 2072 | 245 | stealth-skills, levels48 |
| `ls_sewer_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_sewer_use(char const*)` | 0 | 0 | **never** |

## game/level_script_slums.cpp

7 functions: 5 reached in some run, 5 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_lenele1b_frame()` | 29825 | 440 | characters-levels, conversation-merden, writer-spells-summon-console, ca_mesh-captures, conversation-apothecary, inventory-shop (+7) |
| `ls_lenele1b_init()` | 19 | 1 | characters-levels, levels48, localize-levels |
| `lsf_lenele_slums_flag_ken_speaks()` | 29825 | 440 | characters-levels, conversation-merden, writer-spells-summon-console, ca_mesh-captures, conversation-apothecary, inventory-shop (+7) |
| `lsf_lenele_slums_flag_prost1_speaks()` | 29825 | 440 | characters-levels, conversation-merden, writer-spells-summon-console, ca_mesh-captures, conversation-apothecary, inventory-shop (+7) |
| `lsf_lenele_slums_flag_prost2_speaks()` | 29825 | 440 | characters-levels, conversation-merden, writer-spells-summon-console, ca_mesh-captures, conversation-apothecary, inventory-shop (+7) |
| `ls_lenele1b_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_lenele1b_use(char const*)` | 0 | 0 | **never** |

## game/level_script_tancredhouse.cpp

3 functions: 1 reached in some run, 1 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_tancredhouse_init()` | 1 | 0 | levels48 |
| `ls_tancredhouse_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_test_use(char const*)` | 0 | 0 | **never** |

## game/level_script_temple_inside.cpp

10 functions: 3 reached in some run, 3 beyond load, 7 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_templeint_frame()` | 29854 | 382 | tiger-hp, tiger-console, tiger-fight, levels48 |
| `ls_templeint_init()` | 4 | 1 | levels48 |
| `ls_templeint_tiger_intro_cs_end()` | 1 | 0 | tiger-fight |
| `ls_templeint_act2_outro_cs_end()` | 0 | 0 | **never** |
| `ls_templeint_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_templeint_eavesdropping_cs_end()` | 0 | 0 | **never** |
| `ls_templeint_tiger_dismount_cs_end()` | 0 | 0 | **never** |
| `ls_templeint_tiger_escape_cs_end()` | 0 | 0 | **never** |
| `ls_templeint_urathmyth_cs_end()` | 0 | 0 | **never** |
| `ls_templeint_use(char const*)` | 0 | 0 | **never** |

## game/level_script_templeint2.cpp

16 functions: 12 reached in some run, 12 beyond load, 4 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_templeint2_act4_cs_end()` | 8 | 0 | ai-machival-cast-point, evil_joseph-fight, lateboss-evil_urath, late_bosses-urath-console, levels48, pyrul_machival-machival-teleport (+2) |
| `ls_templeint2_black_knight_revive()` | 62576 | 1 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, pyrul_machival-machival-teleport, lateboss-evil_urath, late_bosses-urath-console (+2) |
| `ls_templeint2_enter_forge()` | 62576 | 1 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, pyrul_machival-machival-teleport, lateboss-evil_urath, late_bosses-urath-console (+2) |
| `ls_templeint2_frame()` | 62576 | 1 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, pyrul_machival-machival-teleport, lateboss-evil_urath, late_bosses-urath-console (+2) |
| `ls_templeint2_init()` | 8 | 1 | levels48 |
| `ls_templeint2_machival_death_cs_end()` | 2 | 0 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight |
| `ls_templeint2_machival_intro_cs_end()` | 7 | 0 | evil_joseph-fight, lateboss-evil_urath, late_bosses-urath-console, levels48, pyrul_machival-machival-teleport, writer-pyrul_machival-machival-away (+1) |
| `ls_templeint2_machival_trans1_cs_end()` | 3 | 0 | evil_joseph-fight, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight |
| `ls_templeint2_machival_trans2_cs_end()` | 3 | 0 | evil_joseph-fight, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight |
| `lsf_joseph_killed()` | 62576 | 1 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, pyrul_machival-machival-teleport, lateboss-evil_urath, late_bosses-urath-console (+2) |
| `lsf_mach_killed()` | 62576 | 1 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, pyrul_machival-machival-teleport, lateboss-evil_urath, late_bosses-urath-console (+2) |
| `lsf_urath_killed()` | 62576 | 1 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, pyrul_machival-machival-teleport, lateboss-evil_urath, late_bosses-urath-console (+2) |
| `goto_credits()` | 0 | 0 | **never** |
| `ls_templeint2_enter_forge_cs_end()` | 0 | 0 | **never** |
| `ls_templeint2_leave_temple_cs_end()` | 0 | 0 | **never** |
| `ls_templeint2_use(char const*)` | 0 | 0 | **never** |

## game/level_script_test.cpp

3 functions: 0 reached in some run, 0 beyond load, 3 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_test_frame()` | 0 | 0 | **never** |
| `ls_test_init()` | 0 | 0 | **never** |
| `ls_test_leave()` | 0 | 0 | **never** |

## game/level_script_wolong_caverns.cpp

13 functions: 8 reached in some run, 8 beyond load, 5 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_wolongcaverns_demilich_sequence()` | 299 | 0 | levels48 |
| `ls_wolongcaverns_frame()` | 299 | 0 | levels48 |
| `ls_wolongcaverns_init()` | 1 | 0 | levels48 |
| `ls_wolongcaverns_plants_remark()` | 299 | 0 | levels48 |
| `ls_wolongcaverns_ptrap_frame()` | 299 | 0 | levels48 |
| `ls_wolongcaverns_trap1_frame()` | 299 | 0 | levels48 |
| `ls_wolongcaverns_update_triggers()` | 1 | 0 | levels48 |
| `lsf_wc_nali_used()` | 299 | 0 | levels48 |
| `ls_wolongcaverns_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_wolongcaverns_ptrap_fire()` | 0 | 0 | **never** |
| `ls_wolongcaverns_trap1_fire()` | 0 | 0 | **never** |
| `ls_wolongcaverns_trap2_fire()` | 0 | 0 | **never** |
| `ls_wolongcaverns_use(char const*)` | 0 | 0 | **never** |

## game/level_script_wolong.cpp

4 functions: 2 reached in some run, 2 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_wolong_frame()` | 2917 | 495 | writer-tour-wolong, levels48 |
| `ls_wolong_init()` | 2 | 1 | levels48 |
| `ls_wolong_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_wolong_use(char const*)` | 0 | 0 | **never** |

## game/level_script_wolong2.cpp

15 functions: 11 reached in some run, 11 beyond load, 4 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_wolong2_force_alert()` | 4444 | 245 | writer-tour-wolong2, levels48 |
| `ls_wolong2_force_recruit()` | 4444 | 245 | writer-tour-wolong2, levels48 |
| `ls_wolong2_frame()` | 4444 | 245 | writer-tour-wolong2, levels48 |
| `ls_wolong2_init()` | 2 | 1 | levels48 |
| `ls_wolong2_pijian_intro_cs_end()` | 1 | 0 | writer-tour-wolong2 |
| `ls_wolong2_reinforcements()` | 4444 | 245 | writer-tour-wolong2, levels48 |
| `lsf_wolong2_fight1_won()` | 4444 | 245 | writer-tour-wolong2, levels48 |
| `lsf_wolong2_fight2_won()` | 4444 | 245 | writer-tour-wolong2, levels48 |
| `lsf_wolong2_fight3_won()` | 4444 | 245 | writer-tour-wolong2, levels48 |
| `lsf_wolong2_fight4_won()` | 4444 | 245 | writer-tour-wolong2, levels48 |
| `lsf_wolong2_pijian_intro()` | 4444 | 245 | writer-tour-wolong2, levels48 |
| `ls_wolong2_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_wolong2_force_alert_action(dialogue_action*)` | 0 | 0 | **never** |
| `ls_wolong2_pijian_death_cs_end()` | 0 | 0 | **never** |
| `ls_wolong2_use(char const*)` | 0 | 0 | **never** |

## game/level_script_worldmap.cpp

23 functions: 12 reached in some run, 12 beyond load, 11 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_worldmap1_frame()` | 3593 | 334 | vecquat-worldmap |
| `ls_worldmap1_init()` | 1 | 1 | vecquat-worldmap |
| `ls_worldmap1_leave()` | 1 | 1 | vecquat-worldmap |
| `ls_worldmap1_roll_encounter()` | 3593 | 334 | vecquat-worldmap |
| `ls_worldmap1_setup_ikaemos()` | 1 | 1 | vecquat-worldmap |
| `ls_worldmap1_setup_iona()` | 1 | 1 | vecquat-worldmap |
| `ls_worldmap1_setup_jadetemple()` | 1 | 1 | vecquat-worldmap |
| `ls_worldmap1_setup_khosani()` | 1 | 1 | vecquat-worldmap |
| `ls_worldmap1_setup_lenele()` | 1 | 1 | vecquat-worldmap |
| `ls_worldmap1_setup_liangshan()` | 1 | 1 | vecquat-worldmap |
| `ls_worldmap1_setup_masad()` | 1 | 1 | vecquat-worldmap |
| `ls_worldmap1_setup_wolong()` | 1 | 1 | vecquat-worldmap |
| `cmd_iw()` | 0 | 0 | **never** |
| `cmd_random_encounters()` | 0 | 0 | **never** |
| `ls_worldmap1_nearest_desert_nav(float*)` | 0 | 0 | **never** |
| `ls_worldmap1_nearest_forest_nav(float*)` | 0 | 0 | **never** |
| `ls_worldmap1_nearest_grass_nav(float*)` | 0 | 0 | **never** |
| `ls_worldmap1_nearest_hills_nav(float*)` | 0 | 0 | **never** |
| `ls_worldmap1_nearest_orenian_nav(float*)` | 0 | 0 | **never** |
| `ls_worldmap1_pick_encounter_early()` | 0 | 0 | **never** |
| `ls_worldmap1_pick_encounter_stage15()` | 0 | 0 | **never** |
| `ls_worldmap1_pick_encounter_stage4()` | 0 | 0 | **never** |
| `ls_worldmap1_pick_encounter_stage9()` | 0 | 0 | **never** |

## game/level_scripts_common.cpp

78 functions: 60 reached in some run, 59 beyond load, 18 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `lc_find_by_hash(unsigned int)` | 1 | 3 | load/exit only |
| `level_ambient_add(int, vector3 const*, int)` | 3436 | 42 | levels48, characters-levels, localize-levels, characterinfo-chains-console, camera-modes, vecquat-worldmap (+1) |
| `level_ambient_remove(int)` | 3436 | 42 | levels48, characters-levels, localize-levels, characterinfo-chains-console, camera-modes, vecquat-worldmap (+1) |
| `level_ambient_sounds_frame()` | 693859 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+98) |
| `level_apply_pending_change()` | 702351 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `level_check_triggers()` | 529592 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+98) |
| `level_find_player_starts()` | 207 | 1 | levels48, khosani-rooms, characters-levels, localize-levels, camera-modes, characterinfo-chains-console (+8) |
| `level_items_parse_table()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_parse_ambient(TextFile*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_parse_shopkeeper(TextFile*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_parse_table()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_parse_trigger(TextFile*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_script_entries_frame()` | 693859 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+98) |
| `level_script_frame()` | 693859 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+98) |
| `level_script_init(bool)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_script_leave()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_script_parse_table()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_script_reparse()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_shopkeeper_find(char const*)` | 12 | 0 | conversation-apothecary, ca_mesh-captures, inventory-shop, items-shop-weapons |
| `level_trigger_point_left_of_line(s3d_named_path*, vector3 const*, vector3 const*)` | 54448 | 387 | tentacle-fight, writer-late_bosses-titus-level, writer-avoidance-axis-age, writer-blizzard-avoid, cutscene-console, writer-late_bosses-titus-exitto (+63) |
| `level_trigger_set_exit_by_refname(char const*)` | 141 | 3 | characters-levels, levels48, localize-levels, camera-modes, characterinfo-chains-console |
| `level_trigger_set_exit(char const*, char const*)` | 51 | 5 | levels48, combat-golems, tentacle-fight, tentacle-grab-golems, vecquat-worldmap, writer-cutscene-load (+11) |
| `level_trigger_set_script_use_by_refname(char const*)` | 320 | 11 | characters-levels, levels48, localize-levels, camera-modes, characterinfo-chains-console |
| `level_trigger_set_script_use(char const*, char const*)` | 102 | 19 | levels48, vecquat-worldmap, combat-golems, combat-skills, cutscene-console, tentacle-fight (+3) |
| `level_trigger_trip(obj*, int*, int*)` | 299 | 468 | levels48 |
| `party_count_item_by_name(char const*)` | 113058 | 558 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-luminar-console, lateboss-luminar, late_bosses-titus-console, lateboss-titus (+12) |
| `party_set_level(int)` | 275 | 0 | levels48, writer-late_bosses-titus-level, cutscene-console |
| `script_avoid_splines_reset()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `script_character_has_pending_goal(Character*)` | 11878513 | 46640 | characters-levels, localize-levels, conversation-merden, levels48, camera-modes, writer-spells-summon-console (+55) |
| `script_check_navpoint(int, char const*, float)` | 5341 | 245 | writer-tour-wolong2, levels48 |
| `script_cutscene_done()` | 111 | 0 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2, combat-phoenix (+52) |
| `script_eleh_strip_party_gear(bool)` | 2 | 0 | levels48, party_inventory-strip |
| `script_free_avoid_spline(int)` | 1459 | 247 | writer-tour-wolong, levels48 |
| `script_guard_sees_player(Character*, float)` | 10 | 0 | levels48 |
| `script_npc_drop_loot(char const*)` | 11 | 0 | evil_joseph-fight, small_bosses-murod-stages, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, late_bosses-luminar-fight, pyrul_machival-pyrul-console (+1) |
| `script_npc_goto_label(char const*, int)` | 66 | 0 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, combat-golems, tentacle-fight, tentacle-grab-golems, evil_joseph-fight (+7) |
| `script_npc_is_dead(char const*)` | 532691 | 2075 | tentacle-fight, writer-tentacle-testmode, writer-tour-wolong2, writer-pyrul_machival-machival-away, small_bosses-gsal-console, writer-pyrul_machival-machival-fight (+44) |
| `script_npc_near_player(char const*, float)` | 150395 | 1320 | characters-levels, conversation-merden, late_bosses-luminar-console, lateboss-luminar, late_bosses-luminar-fight, writer-spells-summon-console (+18) |
| `script_npc_send_go(char const*)` | 35 | 1 | khosani-rooms, camera-modes, late_bosses-luminar-fight, writer-late_bosses-titus-level, ai_combat-luminar-grab, character_instance-turn-anims (+13) |
| `script_npc_set_disabled(char const*, bool)` | 64 | 8 | levels48, ai-machival-cast-point, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, avoidance-console-v2, combat-phoenix (+14) |
| `script_npc_talk(char const*)` | 2 | 0 | levels48 |
| `script_object_drop_loot(int)` | 11 | 0 | evil_joseph-fight, small_bosses-murod-stages, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, late_bosses-luminar-fight, pyrul_machival-pyrul-console (+1) |
| `script_object_find_character(char const*)` | 113 | 2 | khosani-rooms, writer-pyrul_machival-pyrul-range, serpent-stages, tiger-console, tiger-hp, phoenix-dive (+20) |
| `script_object_find(char const*)` | 752162 | 4291 | tentacle-fight, writer-tour-wolong2, writer-tentacle-testmode, levels48, writer-pyrul_machival-machival-away, small_bosses-gsal-console (+55) |
| `script_object_goto_label(int, int)` | 66 | 0 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, combat-golems, tentacle-fight, tentacle-grab-golems, evil_joseph-fight (+7) |
| `script_object_is_dead(int)` | 528547 | 2075 | tentacle-fight, writer-tentacle-testmode, writer-tour-wolong2, writer-pyrul_machival-machival-away, small_bosses-gsal-console, writer-pyrul_machival-machival-fight (+43) |
| `script_object_is_type5(int)` | 21674 | 628 | character_instance-turn-anims, visibility_states-precalc, effect_mem-console, walk-masad, writer-visibility_states-precalc-walk, writer-r5-console (+2) |
| `script_object_near_player(int, float)` | 60621 | 830 | late_bosses-luminar-console, lateboss-luminar, late_bosses-luminar-fight, writer-tour-liangshan, ai_combat-luminar-grab, character_instance-turn-anims (+7) |
| `script_object_receive_go(int)` | 34 | 1 | khosani-rooms, late_bosses-luminar-fight, writer-late_bosses-titus-level, ai_combat-luminar-grab, camera-modes, character_instance-turn-anims (+13) |
| `script_object_resume(script_object*)` | 5 | 0 | conversation-apothecary, ca_mesh-captures, inventory-shop |
| `script_object_say(int, char const*, float)` | 14 | 0 | khosani-rooms, gametarget-lab-interact, writer-goals_doors-locked-door, khosani-lab, levels48 |
| `script_object_set_disabled(int, bool)` | 62 | 7 | levels48, ai-machival-cast-point, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, avoidance-console-v2, combat-phoenix (+14) |
| `script_object_talk(int)` | 2 | 0 | levels48 |
| `script_party_acquire_item(char const*, int)` | 139 | 0 | levels48, writer-late_bosses-titus-level, cutscene-console, giant_salamanka-console, khosani-lab, small_bosses-gsal-console |
| `script_party_gain_xp(int)` | 8 | 0 | gametarget-lab-interact, khosani-rooms, writer-goals_doors-locked-door |
| `script_party_remove_item(char const*)` | 8 | 0 | levels48, party_inventory-strip |
| `script_place_party_at_starts()` | 2 | 0 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight |
| `script_play_cutscene(char const*, void (*)())` | 129 | 1 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2 (+30) |
| `script_player_has_equipped(char const*)` | 5 | 0 | party_inventory-strip |
| `script_player_near_navpoint(char const*, float)` | 413929 | 5810 | small_bosses-gsal-console, khosani-lab, writer-tour-liangshan, giant_salamanka-console, goals_doors-doors-v2, writer-doors-console (+35) |
| `cmd_do_frame_callback()` | 0 | 0 | **never** |
| `cmd_dont_load_fx()` | 0 | 0 | **never** |
| `cmd_eax_save_props()` | 0 | 0 | **never** |
| `cmd_No_cutscenes()` | 0 | 0 | **never** |
| `lc_entry_add(lobj*)` | 0 | 0 | **never** |
| `lc_entry_clear(lobj*)` | 0 | 0 | **never** |
| `lc_entry_exists(lobj*)` | 0 | 0 | **never** |
| `lc_entry_mark_used(int)` | 0 | 0 | **never** |
| `lc_find_by_name(char const*)` | 0 | 0 | **never** |
| `level_ambient_find_at(vector3 const*)` | 0 | 0 | **never** |
| `level_script_reload()` | 0 | 0 | **never** |
| `level_script_restart()` | 0 | 0 | **never** |
| `script_alloc_avoid_spline(int, int)` | 0 | 0 | **never** |
| `script_avoid_spline_find_free()` | 0 | 0 | **never** |
| `script_avoid_spline_in_use(int)` | 0 | 0 | **never** |
| `script_party_member_say(char const*, char const*, float)` | 0 | 0 | **never** |
| `script_topic_toggle_by_item_inv(char const*, char const*, char const*)` | 0 | 0 | **never** |
| `script_topic_toggle_by_item(char const*, char const*, char const*)` | 0 | 0 | **never** |

## game/level_scripts.cpp

127 functions: 109 reached in some run, 84 beyond load, 18 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `cmd_door_close()` | 2 | 0 | writer-doors-console |
| `cmd_door_open()` | 2 | 0 | writer-doors-console |
| `cmd_door_toggle()` | 2 | 0 | writer-doors-console |
| `conversation_execute_action(dialogue_action*)` | 1 | 0 | gametarget-mouse |
| `conversation_slot_is_mp(char const*)` | 25322 | 838 | characters-levels, levels48, localize-levels, camera-modes |
| `events_parse_table()` | 108 | 1 | load/exit only |
| `game_stage_get()` | 8359 | 561 | palace-disguise, writer-cutscene-play, writer-cutscene-load, levels48, characters-levels, vecquat-worldmap (+2) |
| `game_stage_set(int)` | 141 | 1 | levels48, characters-levels, localize-levels, camera-modes, cutscene-console, writer-late_bosses-titus-exitto (+1) |
| `level_add_navpoint(s3d_navpoint*)` | 2095 | 36 | levels48, characters-levels, localize-levels, cutscene-console, camera-modes, vecquat-worldmap (+1) |
| `level_ambient_pause_all()` | 120 | 1 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, cutscene-console, evil_joseph-fight, khosani-lab, avoidance-console-v2 (+31) |
| `level_ambient_unpause_all()` | 114 | 0 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2, combat-phoenix (+54) |
| `level_create_world_effects()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_format_display_name(char*, int)` | 1 | 0 | writer-avoidance-console |
| `level_parse_automap_table()` | 108 | 1 | load/exit only |
| `level_script_event_flag_clear()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_script_find_index(int, char const*)` | 74429 | 1892 | character_instance-turn-anims, visibility_states-precalc, effect_mem-console, walk-masad, writer-visibility_states-precalc-walk, writer-r5-console (+12) |
| `level_script_find(char const*)` | 12842 | 124 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, vecquat-worldmap (+3) |
| `level_script_flag_hash_known(unsigned int)` | 40824 | 378 | load/exit only |
| `level_script_int_hash_known(unsigned int)` | 4968 | 46 | load/exit only |
| `level_script_load_steps(char const*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_script_select()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_script_use(char const*)` | 2 | 0 | writer-doors-console |
| `name_hash_nocase(char const*)` | 26148787 | 273738 | khosani-lab, small_bosses-gsal-console, giant_salamanka-console, khosani-rooms, levels48, goals_doors-doors-v2 (+19) |
| `navpoints_reset()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `quest_find_by_name(char const*)` | 532 | 29 | levels48, characters-levels, localize-levels, camera-modes |
| `quest_get_current_step(int)` | 206 | 0 | screens-journal |
| `quest_journal_set_entry(int, int)` | 53402 | 401 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame_alloc()` | 108 | 1 | load/exit only |
| `savegame_build_layout()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame_find_hash(unsigned int const*, int, unsigned int)` | 2845156 | 11045 | small_bosses-gsal-console, khosani-lab, palace-disguise, tiger-hp, khosani-rooms, writer-pyrul_machival-machival-fight (+98) |
| `savegame_refresh_character_flags()` | 1387 | 22 | levels48, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight (+38) |
| `savegame_refresh_object_flags()` | 1495 | 23 | levels48, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight (+38) |
| `savegame_remap_item_hash(unsigned int)` | 56268 | 521 | load/exit only |
| `savegame::chunk_stub()` | 575 | 5 | ai-save-knock, ai-savenow |
| `savegame::clear_buffer()` | 375 | 3 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::data_offset(int, int, int)` | 28026773 | 233349 | khosani-lab, small_bosses-gsal-console, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto (+100) |
| `savegame::find_flag_level(unsigned int)` | 206 | 0 | screens-journal |
| `savegame::get_flag(int, char const*)` | 2830400 | 10942 | small_bosses-gsal-console, khosani-lab, palace-disguise, tiger-hp, khosani-rooms, writer-pyrul_machival-machival-fight (+98) |
| `savegame::get_int(int, char const*)` | 873 | 0 | writer-statscreen, levels48, characterinfo-chain, gametarget-lab-interact, khosani-rooms, avoidance-console-v2 (+34) |
| `savegame::get_quest_bit(int)` | 23182 | 0 | screens-journal |
| `savegame::get_speaker_bit(int, int, char const*, int)` | 3473 | 122 | characters-levels, localize-levels |
| `savegame::get_topic_bit(int, int, char const*, char const*, int)` | 41528 | 1372 | characters-levels, localize-levels |
| `savegame::get_visit_count(int)` | 107164 | 2988 | characters-levels, levels48, localize-levels, camera-modes, vecquat-worldmap |
| `savegame::has_conversation_data(int, int)` | 24623 | 839 | characters-levels, levels48, localize-levels, camera-modes |
| `savegame::hot_button_get(int*, int*, int, int)` | 3172746 | 4656 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `savegame::hot_buttons_clear_member(int)` | 15 | 0 | characters-levels, ai_combat-summons, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, avoidance-console-v2, characterinfo-chains-console (+4) |
| `savegame::inc_visit_count(int)` | 64 | 0 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `savegame::init_buffer(unsigned char*, int)` | 108 | 1 | load/exit only |
| `savegame::init_conversation_slot(int, int, conversation_speaker*)` | 34 | 0 | levels48, camera-modes, characterinfo-chains-console, characters-levels, localize-levels, writer-cutscene-load |
| `savegame::layout_automap_labels()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::layout_camera()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::layout_conversation()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::layout_header()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::layout_hot_buttons()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::layout_inventory()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::layout_item_objects()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::layout_items()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::layout_level_data()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::layout_level_items()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::layout_living()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::layout_quest_flags()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::layout_thumbnail()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::layout_two_stage()` | 267 | 2 | levels48, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level |
| `savegame::level_item_add(char const*)` | 47656 | 369 | levels48, writer-late_bosses-titus-level, writer-cutscene-load, cutscene-console, writer-late_bosses-titus-exitto |
| `savegame::level_item_has(char const*)` | 397 | 15 | levels48, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, writer-cutscene-load |
| `savegame::load_pending()` | 108 | 1 | load/exit only |
| `savegame::pending_load_length()` | 624 | 3 | levels48, writer-late_bosses-titus-level, characters-levels, cutscene-console, writer-cutscene-load, localize-levels (+6) |
| `savegame::quest_evaluate(unsigned int)` | 1376 | 22 | levels48, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight (+38) |
| `savegame::read_automap_labels()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `savegame::read_camera()` | 108 | 1 | load/exit only |
| `savegame::read_character(int*)` | 5108 | 146 | load/exit only |
| `savegame::read_groups(int*)` | 108 | 1 | load/exit only |
| `savegame::read_header(char*, char*, int*, float*, char*, int*)` | 216 | 2 | load/exit only |
| `savegame::read_info(char const*, char*, char*, int*, float*, char*, int*)` | 108 | 1 | load/exit only |
| `savegame::read_inventory()` | 108 | 1 | load/exit only |
| `savegame::read_item_objects()` | 108 | 1 | load/exit only |
| `savegame::read_items()` | 108 | 1 | load/exit only |
| `savegame::read_level_items()` | 108 | 1 | load/exit only |
| `savegame::read_living()` | 108 | 1 | load/exit only |
| `savegame::read_party_state(int*)` | 108 | 1 | load/exit only |
| `savegame::read_two_stage()` | 108 | 1 | load/exit only |
| `savegame::read(char const*, int)` | 108 | 1 | load/exit only |
| `savegame::report_read_sizes(int*)` | 216 | 2 | load/exit only |
| `savegame::report_sizes(int*)` | 5 | 0 | ai-save-knock, ai-savenow |
| `savegame::savegame()` | 108 | 1 | load/exit only |
| `savegame::set_bit(int, int, bool)` | 25181411 | 224288 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-luminar-console, lateboss-luminar (+77) |
| `savegame::set_flag(int, char const*, bool)` | 1387 | 22 | levels48, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight (+38) |
| `savegame::set_int(int, char const*, int)` | 12496 | 96 | levels48, cutscene-console, writer-late_bosses-titus-level, writer-cutscene-load, gametarget-lab-interact, khosani-rooms (+18) |
| `savegame::set_pending_load(char const*, int)` | 108 | 1 | load/exit only |
| `savegame::set_quest_bit(int, bool)` | 54396 | 421 | levels48, writer-late_bosses-titus-level, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-exitto, late_bosses-luminar-fight (+2) |
| `savegame::set_speaker_bit(int, int, char const*, int, bool, bool)` | 4667 | 122 | levels48, characters-levels, localize-levels, camera-modes |
| `savegame::set_topic_bit(int, int, char const*, char const*, int, bool, bool)` | 57432 | 1372 | levels48, characters-levels, localize-levels, camera-modes |
| `savegame::set_visit_count(int, int)` | 64 | 0 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `savegame::two_stage_get(bool*, bool*, lobj*)` | 5181997 | 46007 | khosani-lab, small_bosses-gsal-console, giant_salamanka-console, khosani-rooms, goals_doors-doors-v2, gametarget-lab-interact (+55) |
| `savegame::two_stage_set(bool, bool, lobj*)` | 174 | 3 | khosani-rooms, goals_doors-doors-v2, levels48, writer-doors-console, khosani-lab, pyrul_machival-pyrul-console (+4) |
| `savegame::write_camera()` | 5 | 0 | ai-save-knock, ai-savenow |
| `savegame::write_character(Character*, int*)` | 61 | 0 | ai-save-knock, ai-savenow |
| `savegame::write_groups(int*)` | 5 | 0 | ai-save-knock, ai-savenow |
| `savegame::write_header(char const*)` | 5 | 0 | ai-save-knock, ai-savenow |
| `savegame::write_inventory()` | 5 | 0 | ai-save-knock, ai-savenow |
| `savegame::write_item_objects()` | 5 | 0 | ai-save-knock, ai-savenow |
| `savegame::write_items()` | 5 | 0 | ai-save-knock, ai-savenow |
| `savegame::write_living()` | 5 | 0 | ai-save-knock, ai-savenow |
| `savegame::write_party_state(int*)` | 5 | 0 | ai-save-knock, ai-savenow |
| `savegame::write_thumbnail()` | 5 | 0 | ai-save-knock, ai-savenow |
| `savegame::write(char const*, int, char const*)` | 5 | 0 | ai-save-knock, ai-savenow |
| `script_filenames_parse_table()` | 108 | 1 | load/exit only |
| `script_object_resume_index(int)` | 5 | 0 | conversation-apothecary, ca_mesh-captures, inventory-shop |
| `script_object_suspend(int)` | 8 | 0 | conversation-apothecary, levels48, ca_mesh-captures, gametarget-mouse, inventory-shop |
| `cmd_gamestage()` | 0 | 0 | **never** |
| `cmd_loadgame()` | 0 | 0 | **never** |
| `cmd_Preparse_scripts()` | 0 | 0 | **never** |
| `cmd_savegame()` | 0 | 0 | **never** |
| `level_table_display_name(int)` | 0 | 0 | **never** |
| `level_table_find_id(int)` | 0 | 0 | **never** |
| `savegame_location_allowed()` | 0 | 0 | **never** |
| `savegame::automap_label_add(int, int, automap_label*)` | 0 | 0 | **never** |
| `savegame::automap_label_count()` | 0 | 0 | **never** |
| `savegame::automap_label_remove(int, int, automap_label*)` | 0 | 0 | **never** |
| `savegame::automap_labels_reset_level(int, int)` | 0 | 0 | **never** |
| `savegame::get_bit(int, int)` | 0 | 0 | **never** |
| `savegame::get_float(int, char const*)` | 0 | 0 | **never** |
| `savegame::hot_button_clear(int, int)` | 0 | 0 | **never** |
| `savegame::hot_button_set(int, int, int, int)` | 0 | 0 | **never** |
| `savegame::level_item_remove(char const*)` | 0 | 0 | **never** |
| `savegame::read_thumbnail_file(char const*, int)` | 0 | 0 | **never** |
| `savegame::set_float(int, char const*, float)` | 0 | 0 | **never** |

## game/script_internal.cpp

28 functions: 24 reached in some run, 24 beyond load, 4 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `navpoint_find(char const*)` | 29229 | 558 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, vecquat-worldmap |
| `navpoint_get_position(char const*, vector3*, matrix*)` | 433511 | 5966 | small_bosses-gsal-console, khosani-lab, writer-tour-liangshan, giant_salamanka-console, goals_doors-doors-v2, writer-doors-console (+43) |
| `script_action_combat_mode(script_action*, script_object*, Character*)` | 31870 | 628 | character_instance-turn-anims, visibility_states-precalc, effect_mem-console, walk-masad, writer-visibility_states-precalc-walk, writer-r5-console (+51) |
| `script_action_die(Character*, script_action*)` | 2 | 0 | levels48 |
| `script_action_follow(script_object*, Character*, char const*, int)` | 26 | 0 | levels48, characters-levels, localize-levels |
| `script_action_goto(Character*, script_action*, script_object*)` | 10703 | 126 | small_bosses-murod-stages, small_bosses-murod, levels48, character_instance-turn-anims, visibility_states-precalc, effect_mem-console (+27) |
| `script_action_play_action(Character*, script_action*, bool)` | 756 | 6 | writer-cutscene-play, characters-levels, small_bosses-murod-stages, small_bosses-murod, conversation-merden, writer-spells-summon-console (+56) |
| `script_action_replace_armor(script_action*, Character*)` | 49 | 0 | writer-cutscene-play, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, small_bosses-murod-stages, ai-machival-cast-point, evil_joseph-fight (+7) |
| `script_action_replace_weapon(script_action*, Character*)` | 21 | 1 | writer-cutscene-play |
| `script_action_wait_at(Character*, script_object*)` | 1983 | 14 | levels48, characters-levels, localize-levels, character_instance-turn-anims, visibility_states-precalc, effect_mem-console (+66) |
| `script_action_walk_to(Character*, script_object*)` | 2208 | 18 | characters-levels, levels48, localize-levels, party_inventory-calls, writer-gameplay-console, writer-gameplay-join (+33) |
| `script_action_wander(Character*, script_action*, bool)` | 1309 | 13 | levels48, characters-levels, pyrul_machival-pyrul-console, writer-pyrul_machival-pyrul-range, lateboss-pyrul, localize-levels (+17) |
| `script_entry_advance(script_object*, Character*)` | 1201197 | 16983 | character_instance-turn-anims, visibility_states-precalc, effect_mem-console, walk-masad, writer-visibility_states-precalc-walk, gametarget-mouse (+17) |
| `script_entry_check_done(script_object*, Character*)` | 11098648 | 39411 | characters-levels, conversation-merden, localize-levels, khosani-lab, levels48, writer-spells-summon-console (+57) |
| `script_entry_jump_to_sequence(script_object*, Character*)` | 3345 | 12 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, lateboss-evil_urath, late_bosses-urath-console, pyrul_machival-machival-teleport (+48) |
| `script_entry_start(script_object*, Character*)` | 624621 | 8505 | character_instance-turn-anims, visibility_states-precalc, effect_mem-console, walk-masad, writer-visibility_states-precalc-walk, gametarget-mouse (+17) |
| `script_navpoint_near_player_dist(navpoint*, float)` | 1129824 | 9187 | characters-levels, localize-levels, conversation-merden, camera-modes, writer-spells-summon-console, ca_mesh-captures (+18) |
| `script_object_copy_from_template(Character*, Character*)` | 3 | 0 | levels48 |
| `script_object_near_player_dist(Character*, float)` | 261215 | 3090 | writer-tour-ionaext, stealth-skills, characters-levels, character_instance-turn-anims, visibility_states-precalc, effect_mem-console (+24) |
| `script_object_spawn_at_navpoint(int, int, navpoint*, int)` | 8239 | 145 | levels48, characters-levels, localize-levels, camera-modes |
| `script_parse_navpoint(navpoint*, TextFile*)` | 966 | 12 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-cutscene-play, cutscene-console, lateboss-evil_urath (+42) |
| `script_parse_navpoints(TextFile*)` | 26868 | 506 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap |
| `script_parse_objects(TextFile*, bool)` | 8856 | 145 | levels48, characters-levels, localize-levels, camera-modes |
| `str_copy_append_32(char*, char const*, char const*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `filename_has_cscript_suffix(char const*)` | 0 | 0 | **never** |
| `script_action_do_state(Character*, script_action*)` | 0 | 0 | **never** |
| `script_build_avoid_spline(Character*, Character*)` | 0 | 0 | **never** |
| `script_check_visit_count(int)` | 0 | 0 | **never** |

# Multiplayer

| Unit | Functions | Reached | Beyond load | Never |
|---|---|---|---|---|
| game/multi_chattracker.cpp | 20 | 0 | 0 | 20 |
| game/multi_door.cpp | 6 | 0 | 0 | 6 |
| game/multichat.cpp | 13 | 0 | 0 | 13 |
| game/multicontainer.cpp | 13 | 0 | 0 | 13 |
| game/multiendgame.cpp | 9 | 0 | 0 | 9 |
| game/multiplayerdata.cpp | 10 | 0 | 0 | 10 |
| game/multisave.cpp | 8 | 1 | 0 | 7 |
| game/multispell.cpp | 22 | 0 | 0 | 22 |
| game/multitrade.cpp | 22 | 0 | 0 | 22 |
| game/new_gamecreate.cpp | 22 | 1 | 0 | 21 |
| game/new_gamelist.cpp | 31 | 2 | 1 | 29 |
| game/new_int_multi_update.cpp | 5 | 0 | 0 | 5 |
| game/new_multi.cpp | 10 | 0 | 0 | 10 |
| game/new_multichat.cpp | 12 | 1 | 1 | 11 |
| game/new_pxo_banner.cpp | 1 | 0 | 0 | 1 |
| game/new_pxochat.cpp | 58 | 2 | 0 | 56 |
| game/unnamed_equip_packets_0x4878a0.cpp | 4 | 0 | 0 | 4 |
| game/unnamed_gamelist_0x4705b0.cpp | 14 | 0 | 0 | 14 |
| game/unnamed_gtrack_0x4ae330.cpp | 9 | 0 | 0 | 9 |
| game/unnamed_kick_0x471df0.cpp | 3 | 0 | 0 | 3 |
| game/unnamed_lobby_0x43ef30.cpp | 26 | 0 | 0 | 26 |
| game/unnamed_mlayout_0x43f9d0.cpp | 9 | 0 | 0 | 9 |
| game/unnamed_mp_join_0x4ab0f0.cpp | 17 | 0 | 0 | 17 |
| game/unnamed_mp_objects_0x47f860.cpp | 31 | 0 | 0 | 31 |
| game/unnamed_mpmenus_0x43eb00.cpp | 14 | 0 | 0 | 14 |
| game/unnamed_netpackets_0x441820.cpp | 12 | 0 | 0 | 12 |
| game/unnamed_netsession_0x440b40.cpp | 21 | 2 | 1 | 19 |
| game/unnamed_swi_0x488230.cpp | 14 | 0 | 0 | 14 |
| game/unnamed_utrack_0x48d7c0.cpp | 4 | 0 | 0 | 4 |
| vsdk/unnamed_ftp_0x559ea0.cpp | 16 | 0 | 0 | 16 |
| vsdk/unnamed_http_0x55a8e0.cpp | 15 | 0 | 0 | 15 |
| vsdk/unnamed_inetgetfile_0x51b760.cpp | 10 | 0 | 0 | 10 |
| vsdk/unnamed_net_0x517590.cpp | 31 | 1 | 0 | 30 |

## game/multi_chattracker.cpp

20 functions: 0 reached in some run, 0 beyond load, 20 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `chat_process_irc_message(char*, int)` | 0 | 0 | **never** |
| `irc_add_channel(char*, unsigned short, char*)` | 0 | 0 | **never** |
| `irc_add_user(char*)` | 0 | 0 | **never** |
| `irc_chat_reset()` | 0 | 0 | **never** |
| `irc_connect(char*, char*, char*)` | 0 | 0 | **never** |
| `irc_disconnect()` | 0 | 0 | **never** |
| `irc_flush_channel_list()` | 0 | 0 | **never** |
| `irc_flush_command_queue()` | 0 | 0 | **never** |
| `irc_get_channel_list()` | 0 | 0 | **never** |
| `irc_get_chat_command()` | 0 | 0 | **never** |
| `irc_get_chat_text()` | 0 | 0 | **never** |
| `irc_get_word(int, char const*)` | 0 | 0 | **never** |
| `irc_join_channel(char*)` | 0 | 0 | **never** |
| `irc_pop_command()` | 0 | 0 | **never** |
| `irc_process_input(char const*, int)` | 0 | 0 | **never** |
| `irc_queue_command(int, void*, int)` | 0 | 0 | **never** |
| `irc_read_line()` | 0 | 0 | **never** |
| `irc_remove_all_users()` | 0 | 0 | **never** |
| `irc_remove_user(char*)` | 0 | 0 | **never** |
| `irc_send_raw(char*, int)` | 0 | 0 | **never** |

## game/multi_door.cpp

6 functions: 0 reached in some run, 0 beyond load, 6 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `door_find_by_mesh(int, int, int)` | 0 | 0 | **never** |
| `door_pick_by_mesh(int, int)` | 0 | 0 | **never** |
| `mp_handle_door_lockpick(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_door_toggle(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_send_door_lockpick(mp_player*, int, int)` | 0 | 0 | **never** |
| `mp_send_door_toggle(int, int)` | 0 | 0 | **never** |

## game/multichat.cpp

13 functions: 0 reached in some run, 0 beyond load, 13 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `chat_build_packet(unsigned char*, unsigned short*, int, char const*)` | 0 | 0 | **never** |
| `chat_cmd_kick(char const*)` | 0 | 0 | **never** |
| `chat_cmd_list(char const*)` | 0 | 0 | **never** |
| `chat_cmd_ping(char const*)` | 0 | 0 | **never** |
| `chat_format_entry(char*, int, chat_entry*)` | 0 | 0 | **never** |
| `chat_history_clear_thunk()` | 0 | 0 | **never** |
| `chat_history_clear_thunk2()` | 0 | 0 | **never** |
| `chat_history_clear()` | 0 | 0 | **never** |
| `chat_history_pop()` | 0 | 0 | **never** |
| `chat_history_push()` | 0 | 0 | **never** |
| `chat_process_command(int, char const*)` | 0 | 0 | **never** |
| `chat_send_line(char const*)` | 0 | 0 | **never** |
| `mp_handle_chat_line(unsigned char*, void*)` | 0 | 0 | **never** |

## game/multicontainer.cpp

13 functions: 0 reached in some run, 0 beyond load, 13 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `container_lockpick(int, int)` | 0 | 0 | **never** |
| `container_request_open(int, int)` | 0 | 0 | **never** |
| `container_spawn_loot(int, item_obj**, int, float, vector3 const*)` | 0 | 0 | **never** |
| `container_take_gold_server(int, int)` | 0 | 0 | **never** |
| `mp_broadcast_container_gold(int, int)` | 0 | 0 | **never** |
| `mp_handle_container_close(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_container_lockpick(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_container_open(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_item_drop(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_item_get(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_send_container_close(int, int, int, item_obj**, bool*)` | 0 | 0 | **never** |
| `mp_send_container_open(int, int)` | 0 | 0 | **never** |
| `mp_send_lockpick_result(mp_player*, int, int)` | 0 | 0 | **never** |

## game/multiendgame.cpp

9 functions: 0 reached in some run, 0 beyond load, 9 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `cmd_Multi_path_type()` | 0 | 0 | **never** |
| `mp_disconnect_popup_cb(int)` | 0 | 0 | **never** |
| `mp_handle_game_over(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_leave_game(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_leave_game(bool)` | 0 | 0 | **never** |
| `mp_player_disconnected(int, bool)` | 0 | 0 | **never** |
| `mp_send_player_left(int)` | 0 | 0 | **never** |
| `mp_send_player_removed(int, int)` | 0 | 0 | **never** |
| `mp_show_disconnect_popup(int)` | 0 | 0 | **never** |

## game/multiplayerdata.cpp

10 functions: 0 reached in some run, 0 beyond load, 10 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `mp_add_new_player(unsigned char*, unsigned short*)` | 0 | 0 | **never** |
| `mp_announce_player_joined(mp_player*)` | 0 | 0 | **never** |
| `mp_broadcast_new_info(mp_player*)` | 0 | 0 | **never** |
| `mp_handle_net_info(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_new_info(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_player_data(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_pack_player_info(mp_player*, unsigned char*, unsigned short*)` | 0 | 0 | **never** |
| `mp_page_in_player_items(Character*)` | 0 | 0 | **never** |
| `mp_send_net_info(mp_player*)` | 0 | 0 | **never** |
| `mp_send_player_data(mp_player*)` | 0 | 0 | **never** |

## game/multisave.cpp

8 functions: 1 reached in some run, 0 beyond load, 7 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `pxo_read_config()` | 108 | 1 | load/exit only |
| `mp_player_autosave_frame()` | 0 | 0 | **never** |
| `mp_player_autosave_start()` | 0 | 0 | **never** |
| `mp_player_file_create(char const*, int, char const*)` | 0 | 0 | **never** |
| `mp_player_file_load(Character*, char const*)` | 0 | 0 | **never** |
| `mp_player_file_read_summary(void*, char const*)` | 0 | 0 | **never** |
| `mp_player_file_write(Player*)` | 0 | 0 | **never** |
| `mp_player_save_on_leave()` | 0 | 0 | **never** |

## game/multispell.cpp

22 functions: 0 reached in some run, 0 beyond load, 22 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `mp_broadcast_summon_allowed(int)` | 0 | 0 | **never** |
| `mp_broadcast_summon_handle(int)` | 0 | 0 | **never** |
| `mp_handle_cast_anim(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_release_spell(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_summon_allowed(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_summon_deny(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_summon_handle(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_summon_quick(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_summon_request(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_read_spell_target_point(spell_cast_request*, unsigned char*, int*, int)` | 0 | 0 | **never** |
| `mp_read_spell_targets(spell_cast_request*, unsigned char*, int*, int)` | 0 | 0 | **never** |
| `mp_send_cast_anim(Character*, int, bool)` | 0 | 0 | **never** |
| `mp_send_summon_deny(int)` | 0 | 0 | **never** |
| `mp_send_summon_quick(int)` | 0 | 0 | **never** |
| `mp_send_summon_request()` | 0 | 0 | **never** |
| `mp_spell_cast_sync(spell_cast_request*)` | 0 | 0 | **never** |
| `mp_summon_claim_release()` | 0 | 0 | **never** |
| `mp_summon_claim_reset()` | 0 | 0 | **never** |
| `mp_summon_map_handle(int)` | 0 | 0 | **never** |
| `mp_summon_try_claim()` | 0 | 0 | **never** |
| `mp_write_spell_target_point(spell_cast_request*, unsigned char*, unsigned short*)` | 0 | 0 | **never** |
| `mp_write_spell_targets(spell_cast_request*, unsigned char*, unsigned short*)` | 0 | 0 | **never** |

## game/multitrade.cpp

22 functions: 0 reached in some run, 0 beyond load, 22 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `mp_handle_it_acpt(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_it_addi(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_it_cncl(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_it_deny(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_it_okay(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_it_qury(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_it_rmvi(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_it_rqst(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_it_stat(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_send_it_acpt(Player*)` | 0 | 0 | **never** |
| `mp_send_it_addi(item_info*, int)` | 0 | 0 | **never** |
| `mp_send_it_deny(Player*, int)` | 0 | 0 | **never** |
| `mp_send_it_okay()` | 0 | 0 | **never** |
| `mp_send_it_qury()` | 0 | 0 | **never** |
| `mp_send_it_rmvi(ItemType*)` | 0 | 0 | **never** |
| `mp_send_it_rqst(Player*)` | 0 | 0 | **never** |
| `mp_send_it_stat()` | 0 | 0 | **never** |
| `mp_trade_cancel()` | 0 | 0 | **never** |
| `mp_trade_complete()` | 0 | 0 | **never** |
| `mp_trade_frame()` | 0 | 0 | **never** |
| `mp_trade_reset()` | 0 | 0 | **never** |
| `mp_trade_set_state(int, Player*)` | 0 | 0 | **never** |

## game/new_gamecreate.cpp

22 functions: 1 reached in some run, 0 beyond load, 21 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `gamecreate_load_bitmaps()` | 108 | 1 | load/exit only |
| `gamecreate_button_action(int)` | 0 | 0 | **never** |
| `gamecreate_cancel()` | 0 | 0 | **never** |
| `gamecreate_create_game()` | 0 | 0 | **never** |
| `gamecreate_draw_limits()` | 0 | 0 | **never** |
| `gamecreate_draw_player_count()` | 0 | 0 | **never** |
| `gamecreate_draw_text_field(int)` | 0 | 0 | **never** |
| `gamecreate_draw()` | 0 | 0 | **never** |
| `gamecreate_frame(int)` | 0 | 0 | **never** |
| `gamecreate_handle_click(int)` | 0 | 0 | **never** |
| `gamecreate_init()` | 0 | 0 | **never** |
| `gamecreate_leave()` | 0 | 0 | **never** |
| `gamecreate_levels_above_dec()` | 0 | 0 | **never** |
| `gamecreate_levels_above_inc()` | 0 | 0 | **never** |
| `gamecreate_levels_below_dec()` | 0 | 0 | **never** |
| `gamecreate_levels_below_inc()` | 0 | 0 | **never** |
| `gamecreate_mouse_in_panel(int, int)` | 0 | 0 | **never** |
| `gamecreate_players_dec()` | 0 | 0 | **never** |
| `gamecreate_players_inc()` | 0 | 0 | **never** |
| `gamecreate_set_difficulty(int)` | 0 | 0 | **never** |
| `gamecreate_update_buttons()` | 0 | 0 | **never** |
| `gamecreate_update_create_button()` | 0 | 0 | **never** |

## game/new_gamelist.cpp

31 functions: 2 reached in some run, 1 beyond load, 29 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `empty_frame_hook_40acc0()` | 704830 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `gamelist_load_bitmaps()` | 108 | 1 | load/exit only |
| `gamelist_back()` | 0 | 0 | **never** |
| `gamelist_button_action(int)` | 0 | 0 | **never** |
| `gamelist_create_game_cb(int)` | 0 | 0 | **never** |
| `gamelist_create_game()` | 0 | 0 | **never** |
| `gamelist_drag_scrollbar()` | 0 | 0 | **never** |
| `gamelist_draw_password_input()` | 0 | 0 | **never** |
| `gamelist_draw_scrollbar()` | 0 | 0 | **never** |
| `gamelist_draw()` | 0 | 0 | **never** |
| `gamelist_frame(int)` | 0 | 0 | **never** |
| `gamelist_handle_click(int)` | 0 | 0 | **never** |
| `gamelist_init()` | 0 | 0 | **never** |
| `gamelist_join_selected()` | 0 | 0 | **never** |
| `gamelist_leave()` | 0 | 0 | **never** |
| `gamelist_mouse_in_panel(int, int)` | 0 | 0 | **never** |
| `gamelist_page_down()` | 0 | 0 | **never** |
| `gamelist_page_up()` | 0 | 0 | **never** |
| `gamelist_password_input_begin()` | 0 | 0 | **never** |
| `gamelist_password_input_cancel()` | 0 | 0 | **never** |
| `gamelist_refresh_tooltip(int)` | 0 | 0 | **never** |
| `gamelist_refresh()` | 0 | 0 | **never** |
| `gamelist_scroll_down()` | 0 | 0 | **never** |
| `gamelist_scroll_up()` | 0 | 0 | **never** |
| `gamelist_show_join_error(int)` | 0 | 0 | **never** |
| `gamelist_update_buttons()` | 0 | 0 | **never** |
| `gamelist_update_join_button()` | 0 | 0 | **never** |
| `gamelist_update_scrollbar()` | 0 | 0 | **never** |
| `mp_draw_join_help()` | 0 | 0 | **never** |
| `mp_server_list_draw()` | 0 | 0 | **never** |
| `mp_server_list_get(int)` | 0 | 0 | **never** |

## game/new_int_multi_update.cpp

5 functions: 0 reached in some run, 0 beyond load, 5 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `version_check_fetch()` | 0 | 0 | **never** |
| `version_check_poll_download()` | 0 | 0 | **never** |
| `version_check_run()` | 0 | 0 | **never** |
| `version_check_set_error_text()` | 0 | 0 | **never** |
| `version_read_nfo_file(char const*)` | 0 | 0 | **never** |

## game/new_multi.cpp

10 functions: 0 reached in some run, 0 beyond load, 10 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `elevator_choose_floor()` | 0 | 0 | **never** |
| `elevator_floor_cb_a(int)` | 0 | 0 | **never** |
| `elevator_floor_cb_b(int)` | 0 | 0 | **never** |
| `elevator_floor_cb_c(int)` | 0 | 0 | **never** |
| `elevator_go_down_cb(int)` | 0 | 0 | **never** |
| `elevator_go_up_cb(int)` | 0 | 0 | **never** |
| `elevator_move_party(int)` | 0 | 0 | **never** |
| `elevator_offer_ride()` | 0 | 0 | **never** |
| `elevator_popup_frame()` | 0 | 0 | **never** |
| `ui_screen_stop_player()` | 0 | 0 | **never** |

## game/new_multichat.cpp

12 functions: 1 reached in some run, 1 beyond load, 11 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `chat_reset()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `chat_add_line(char const*, int)` | 0 | 0 | **never** |
| `chat_draw_input()` | 0 | 0 | **never** |
| `chat_draw_lines()` | 0 | 0 | **never** |
| `chat_draw()` | 0 | 0 | **never** |
| `chat_get_origin(int*, int*)` | 0 | 0 | **never** |
| `chat_input_add_char_wrap(char)` | 0 | 0 | **never** |
| `chat_input_cancel()` | 0 | 0 | **never** |
| `chat_input_frame(int)` | 0 | 0 | **never** |
| `chat_input_handle_key(int)` | 0 | 0 | **never** |
| `chat_input_key_enter(int)` | 0 | 0 | **never** |
| `chat_update_lines()` | 0 | 0 | **never** |

## game/new_pxo_banner.cpp

1 functions: 0 reached in some run, 0 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `open_url(char const*)` | 0 | 0 | **never** |

## game/new_pxochat.cpp

58 functions: 2 reached in some run, 0 beyond load, 56 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `pxochat_clear_motd()` | 108 | 1 | load/exit only |
| `pxochat_load_bitmaps()` | 108 | 1 | load/exit only |
| `pxo_find_chat_banners()` | 0 | 0 | **never** |
| `pxo_load_chat_banners()` | 0 | 0 | **never** |
| `pxo_parse_chat_banners_cfg(int)` | 0 | 0 | **never** |
| `pxochat_add_chat_line(char const*, int)` | 0 | 0 | **never** |
| `pxochat_add_typed_channel()` | 0 | 0 | **never** |
| `pxochat_append_motd(char const*)` | 0 | 0 | **never** |
| `pxochat_banner_has_url()` | 0 | 0 | **never** |
| `pxochat_build_popup_text(char const*, char const*, char*)` | 0 | 0 | **never** |
| `pxochat_button_action(int)` | 0 | 0 | **never** |
| `pxochat_checking_version_popup_frame(int)` | 0 | 0 | **never** |
| `pxochat_drag_scrollbar()` | 0 | 0 | **never** |
| `pxochat_draw_banner_highlight()` | 0 | 0 | **never** |
| `pxochat_draw_caption()` | 0 | 0 | **never** |
| `pxochat_draw_channel_input()` | 0 | 0 | **never** |
| `pxochat_draw_channel_list()` | 0 | 0 | **never** |
| `pxochat_draw_chat_input()` | 0 | 0 | **never** |
| `pxochat_draw_chat_lines()` | 0 | 0 | **never** |
| `pxochat_draw_scrollbar(int)` | 0 | 0 | **never** |
| `pxochat_draw_user_list()` | 0 | 0 | **never** |
| `pxochat_draw()` | 0 | 0 | **never** |
| `pxochat_escape_leaves(int)` | 0 | 0 | **never** |
| `pxochat_frame(int)` | 0 | 0 | **never** |
| `pxochat_goto_charselect()` | 0 | 0 | **never** |
| `pxochat_goto_gamelist()` | 0 | 0 | **never** |
| `pxochat_handle_click(int)` | 0 | 0 | **never** |
| `pxochat_init()` | 0 | 0 | **never** |
| `pxochat_input_begin()` | 0 | 0 | **never** |
| `pxochat_input_cancel()` | 0 | 0 | **never** |
| `pxochat_join_selected_channel()` | 0 | 0 | **never** |
| `pxochat_join_typed_channel()` | 0 | 0 | **never** |
| `pxochat_leave_thunk()` | 0 | 0 | **never** |
| `pxochat_leave()` | 0 | 0 | **never** |
| `pxochat_login_error_popup_frame(int)` | 0 | 0 | **never** |
| `pxochat_login_frame()` | 0 | 0 | **never** |
| `pxochat_mouse_in_panel(int, int)` | 0 | 0 | **never** |
| `pxochat_new_version_popup_frame(int)` | 0 | 0 | **never** |
| `pxochat_on_channel_joined()` | 0 | 0 | **never** |
| `pxochat_open_banner_url()` | 0 | 0 | **never** |
| `pxochat_page_down(int)` | 0 | 0 | **never** |
| `pxochat_page_up(int)` | 0 | 0 | **never** |
| `pxochat_reset_lists()` | 0 | 0 | **never** |
| `pxochat_scroll_down(int)` | 0 | 0 | **never** |
| `pxochat_scroll_up(int)` | 0 | 0 | **never** |
| `pxochat_show_motd_thunk()` | 0 | 0 | **never** |
| `pxochat_show_motd()` | 0 | 0 | **never** |
| `pxochat_sync_channel_list()` | 0 | 0 | **never** |
| `pxochat_sync_user_list()` | 0 | 0 | **never** |
| `pxochat_update_banner_cursor()` | 0 | 0 | **never** |
| `pxochat_update_banner()` | 0 | 0 | **never** |
| `pxochat_update_buttons()` | 0 | 0 | **never** |
| `pxochat_update_join_buttons()` | 0 | 0 | **never** |
| `pxochat_update_scrollbar(int)` | 0 | 0 | **never** |
| `pxochat_update_status_text()` | 0 | 0 | **never** |
| `pxochat_validating_popup_frame(int)` | 0 | 0 | **never** |
| `pxochat_version_check_frame()` | 0 | 0 | **never** |
| `pxochat_version_error_popup_frame(int)` | 0 | 0 | **never** |

## game/unnamed_equip_packets_0x4878a0.cpp

4 functions: 0 reached in some run, 0 beyond load, 4 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `mp_handle_equip_item(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_unequip_item(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_send_equip_item(Character*, int, int)` | 0 | 0 | **never** |
| `mp_send_unequip_item(Character*, int)` | 0 | 0 | **never** |

## game/unnamed_gamelist_0x4705b0.cpp

14 functions: 0 reached in some run, 0 beyond load, 14 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `mp_gamelist_free_entry(mp_gamelist_entry*)` | 0 | 0 | **never** |
| `mp_gamelist_free()` | 0 | 0 | **never** |
| `mp_gamelist_init()` | 0 | 0 | **never** |
| `mp_gamelist_net_frame()` | 0 | 0 | **never** |
| `mp_gamelist_refresh()` | 0 | 0 | **never** |
| `mp_gamelist_request_refresh()` | 0 | 0 | **never** |
| `mp_handle_acpt_jn(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_actv_gm(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_deny_jn(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_join_clear_result()` | 0 | 0 | **never** |
| `mp_join_get_result()` | 0 | 0 | **never** |
| `mp_join_reset()` | 0 | 0 | **never** |
| `mp_send_gm_qury(net_addr*)` | 0 | 0 | **never** |
| `mp_send_jn_rqst(mp_gamelist_entry*, void const*, char const*, bool)` | 0 | 0 | **never** |

## game/unnamed_gtrack_0x4ae330.cpp

9 functions: 0 reached in some run, 0 beyond load, 9 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `gtrack_get_game_list()` | 0 | 0 | **never** |
| `gtrack_init(int)` | 0 | 0 | **never** |
| `gtrack_request_filtered_list(gtrack_channel_query*)` | 0 | 0 | **never** |
| `gtrack_request_game_list()` | 0 | 0 | **never** |
| `gtrack_send_ack(unsigned int)` | 0 | 0 | **never** |
| `gtrack_send_channel_query(gtrack_channel_query*)` | 0 | 0 | **never** |
| `gtrack_send_game_over()` | 0 | 0 | **never** |
| `gtrack_send_heartbeat()` | 0 | 0 | **never** |
| `gtrack_start_game(gtrack_game_info*)` | 0 | 0 | **never** |

## game/unnamed_kick_0x471df0.cpp

3 functions: 0 reached in some run, 0 beyond load, 3 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `mp_handle_kick_pl(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_remove_player(mp_player*, int)` | 0 | 0 | **never** |
| `mp_send_removed_notice(mp_player*, int)` | 0 | 0 | **never** |

## game/unnamed_lobby_0x43ef30.cpp

26 functions: 0 reached in some run, 0 beyond load, 26 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `chat_is_emotd(char const*)` | 0 | 0 | **never** |
| `chat_is_motd(char const*)` | 0 | 0 | **never** |
| `chat_is_server_line(char const*)` | 0 | 0 | **never** |
| `lobby_add_channel(lobby_channel*)` | 0 | 0 | **never** |
| `lobby_add_user(char const*)` | 0 | 0 | **never** |
| `lobby_disconnect()` | 0 | 0 | **never** |
| `lobby_find_channel_index(char const*)` | 0 | 0 | **never** |
| `lobby_find_channel(char const*)` | 0 | 0 | **never** |
| `lobby_find_user(char const*)` | 0 | 0 | **never** |
| `lobby_handle_chat_line(char*)` | 0 | 0 | **never** |
| `lobby_handle_irc_command(irc_command*)` | 0 | 0 | **never** |
| `lobby_join_channel(char const*)` | 0 | 0 | **never** |
| `lobby_line_is_action(char const*)` | 0 | 0 | **never** |
| `lobby_line_is_system(char const*)` | 0 | 0 | **never** |
| `lobby_parse_channel_list(char const*)` | 0 | 0 | **never** |
| `lobby_poll_irc()` | 0 | 0 | **never** |
| `lobby_query_all_channels()` | 0 | 0 | **never** |
| `lobby_query_channel(int)` | 0 | 0 | **never** |
| `lobby_remove_user(int)` | 0 | 0 | **never** |
| `lobby_request_channel_list()` | 0 | 0 | **never** |
| `lobby_send_chat_input(char const*)` | 0 | 0 | **never** |
| `lobby_try_connect()` | 0 | 0 | **never** |
| `state_mp_charselect_enter()` | 0 | 0 | **never** |
| `state_mp_lobby_enter()` | 0 | 0 | **never** |
| `state_mp_lobby_frame()` | 0 | 0 | **never** |
| `state_mp_lobby_leave()` | 0 | 0 | **never** |

## game/unnamed_mlayout_0x43f9d0.cpp

9 functions: 0 reached in some run, 0 beyond load, 9 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `cmd_load_mlayout()` | 0 | 0 | **never** |
| `cmd_save_mlayout()` | 0 | 0 | **never** |
| `monster_layout_load(char const*)` | 0 | 0 | **never** |
| `monster_layout_save(char const*)` | 0 | 0 | **never** |
| `state6_button_cb(int, int)` | 0 | 0 | **never** |
| `state6_enter()` | 0 | 0 | **never** |
| `state6_frame()` | 0 | 0 | **never** |
| `state6_leave()` | 0 | 0 | **never** |
| `state6_listbox_cb(int, int)` | 0 | 0 | **never** |

## game/unnamed_mp_join_0x4ab0f0.cpp

17 functions: 0 reached in some run, 0 beyond load, 17 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `chat_history_pump()` | 0 | 0 | **never** |
| `mp_accept_join_request(mp_join_request, net_addr)` | 0 | 0 | **never** |
| `mp_build_game_info(net_addr*)` | 0 | 0 | **never** |
| `mp_change_level(int)` | 0 | 0 | **never** |
| `mp_goto_wait_state()` | 0 | 0 | **never** |
| `mp_handle_game_query(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_join_request(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_join_timer_reset()` | 0 | 0 | **never** |
| `mp_send_accept_join(mp_player*)` | 0 | 0 | **never** |
| `mp_send_deny_join(int, net_addr)` | 0 | 0 | **never** |
| `mp_unpause()` | 0 | 0 | **never** |
| `tracker_end_game()` | 0 | 0 | **never** |
| `tracker_frame()` | 0 | 0 | **never** |
| `tracker_init()` | 0 | 0 | **never** |
| `tracker_query_listed_games(gtrack_game_list*)` | 0 | 0 | **never** |
| `tracker_request_games()` | 0 | 0 | **never** |
| `tracker_start_game()` | 0 | 0 | **never** |

## game/unnamed_mp_objects_0x47f860.cpp

31 functions: 0 reached in some run, 0 beyond load, 31 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `mp_broadcast_ai_disable(Character*, int, int)` | 0 | 0 | **never** |
| `mp_broadcast_ap(Character*, short)` | 0 | 0 | **never** |
| `mp_broadcast_hp(Character*, int)` | 0 | 0 | **never** |
| `mp_broadcast_status_add(Character*, int, int, int, float, int)` | 0 | 0 | **never** |
| `mp_broadcast_status_cure(Character*, int, bool)` | 0 | 0 | **never** |
| `mp_broadcast_xp(Character*, int)` | 0 | 0 | **never** |
| `mp_handle_adjust_ap(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_adjust_hp(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_adjust_xp(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_ai_disable(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_character_skills(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_delete_entity(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_forcepr(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_new_lep(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_new_path(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_obj_hnd(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_obj_update(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_respawn(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_status_add(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_status_cure(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_net_handle_map_reset()` | 0 | 0 | **never** |
| `mp_remote_travel_update(mp_player*, vector3 const*)` | 0 | 0 | **never** |
| `mp_respawn_and_notify(int)` | 0 | 0 | **never** |
| `mp_respawn_player(int)` | 0 | 0 | **never** |
| `mp_send_character_skills(Character*)` | 0 | 0 | **never** |
| `mp_send_local_updates()` | 0 | 0 | **never** |
| `mp_send_monster_list()` | 0 | 0 | **never** |
| `mp_send_new_lep(Character*)` | 0 | 0 | **never** |
| `mp_send_new_path(Character*)` | 0 | 0 | **never** |
| `mp_send_obj_update(Character*, int)` | 0 | 0 | **never** |
| `mp_send_respawn(int)` | 0 | 0 | **never** |

## game/unnamed_mpmenus_0x43eb00.cpp

14 functions: 0 reached in some run, 0 beyond load, 14 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `cmd_all_multi_levels()` | 0 | 0 | **never** |
| `mp_host_game(char const*, char const*, int, int, int, int)` | 0 | 0 | **never** |
| `mp_level_available_to_all(int, int)` | 0 | 0 | **never** |
| `mp_levelselect_set_level(int)` | 0 | 0 | **never** |
| `mp_levelselect_start_if_ready()` | 0 | 0 | **never** |
| `mp_player_level_available(int, int, int)` | 0 | 0 | **never** |
| `state_mp_gamecreate_enter()` | 0 | 0 | **never** |
| `state_mp_gamelist_enter()` | 0 | 0 | **never** |
| `state_mp_gamelist_frame()` | 0 | 0 | **never** |
| `state_mp_gamelist_leave()` | 0 | 0 | **never** |
| `state_mp_menu_frame()` | 0 | 0 | **never** |
| `state14_enter()` | 0 | 0 | **never** |
| `state14_frame()` | 0 | 0 | **never** |
| `state14_leave()` | 0 | 0 | **never** |

## game/unnamed_netpackets_0x441820.cpp

12 functions: 0 reached in some run, 0 beyond load, 12 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `cmd_disp_rate()` | 0 | 0 | **never** |
| `mp_broadcast_packet_buffered(unsigned char*, int, bool)` | 0 | 0 | **never** |
| `mp_broadcast_packet(unsigned char*, int, bool)` | 0 | 0 | **never** |
| `mp_forward_cur_packet_buffered(void*)` | 0 | 0 | **never** |
| `mp_forward_cur_packet(void*)` | 0 | 0 | **never** |
| `mp_net_stats_update()` | 0 | 0 | **never** |
| `mp_reset_net_stats()` | 0 | 0 | **never** |
| `mp_send_tracked(unsigned char*, int, net_addr)` | 0 | 0 | **never** |
| `multi_process_incoming()` | 0 | 0 | **never** |
| `multi_process_packet(unsigned char*, int, void*, bool)` | 0 | 0 | **never** |
| `multi_send_packet_buffered(unsigned char*, int, mp_player*, bool)` | 0 | 0 | **never** |
| `multi_send_packet(unsigned char*, int, mp_player*, bool)` | 0 | 0 | **never** |

## game/unnamed_netsession_0x440b40.cpp

21 functions: 2 reached in some run, 1 beyond load, 19 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `mp_game_frame()` | 529592 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+98) |
| `pxo_read_config_thunk()` | 108 | 1 | load/exit only |
| `character_xp_death_penalty(Character*)` | 0 | 0 | **never** |
| `mp_client_check_connection()` | 0 | 0 | **never** |
| `mp_client_frame()` | 0 | 0 | **never** |
| `mp_handle_ct_stat(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_gm_stat(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_host_update_session()` | 0 | 0 | **never** |
| `mp_level_start()` | 0 | 0 | **never** |
| `mp_local_player_create()` | 0 | 0 | **never** |
| `mp_player_alloc()` | 0 | 0 | **never** |
| `mp_player_disconnect(mp_player*)` | 0 | 0 | **never** |
| `mp_server_accept_connections()` | 0 | 0 | **never** |
| `mp_server_check_clients()` | 0 | 0 | **never** |
| `mp_server_frame()` | 0 | 0 | **never** |
| `mp_session_reset()` | 0 | 0 | **never** |
| `mp_set_local_status(int)` | 0 | 0 | **never** |
| `mp_set_session_state(int)` | 0 | 0 | **never** |
| `multi_do_frame()` | 0 | 0 | **never** |
| `multi_process_client_status(mp_player*, bool)` | 0 | 0 | **never** |
| `multi_set_netgame_state(bool)` | 0 | 0 | **never** |

## game/unnamed_swi_0x488230.cpp

14 functions: 0 reached in some run, 0 beyond load, 14 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `mp_handle_swi_2dir(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_swi_attack(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_swi_boss(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_swi_hide(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_swi_ndir(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_swi_path(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_swi_sneak(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_send_character_attack(Character*)` | 0 | 0 | **never** |
| `mp_send_character_walk(Character*, bool)` | 0 | 0 | **never** |
| `mp_send_swi_2dir()` | 0 | 0 | **never** |
| `mp_send_swi_boss(Character*, int, int)` | 0 | 0 | **never** |
| `mp_send_swi_hide(Character*)` | 0 | 0 | **never** |
| `mp_send_swi_ndir()` | 0 | 0 | **never** |
| `mp_send_swi_sneak(Character*)` | 0 | 0 | **never** |

## game/unnamed_utrack_0x48d7c0.cpp

4 functions: 0 reached in some run, 0 beyond load, 4 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `pxo_login_poll()` | 0 | 0 | **never** |
| `pxo_login_request(utrack_login_request*, char*)` | 0 | 0 | **never** |
| `pxo_login_send(unsigned int)` | 0 | 0 | **never** |
| `utrack_init()` | 0 | 0 | **never** |

## vsdk/unnamed_ftp_0x559ea0.cpp

16 functions: 0 reached in some run, 0 beyond load, 16 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ftp_get::~ftp_get()` | 0 | 0 | **never** |
| `ftp_get::abort_get()` | 0 | 0 | **never** |
| `ftp_get::connect_control_socket()` | 0 | 0 | **never** |
| `ftp_get::ftp_get(char const*, char const*, char const*, char const*)` | 0 | 0 | **never** |
| `ftp_get::get_bytes_in()` | 0 | 0 | **never** |
| `ftp_get::get_file()` | 0 | 0 | **never** |
| `ftp_get::get_status()` | 0 | 0 | **never** |
| `ftp_get::get_total_bytes()` | 0 | 0 | **never** |
| `ftp_get::login_host()` | 0 | 0 | **never** |
| `ftp_get::read_control_channel()` | 0 | 0 | **never** |
| `ftp_get::read_data_channel()` | 0 | 0 | **never** |
| `ftp_get::read_server_reply()` | 0 | 0 | **never** |
| `ftp_get::send_command(char const*)` | 0 | 0 | **never** |
| `ftp_get::send_port()` | 0 | 0 | **never** |
| `ftp_get::worker_thread()` | 0 | 0 | **never** |
| `ftp_worker_thread_entry(void*)` | 0 | 0 | **never** |

## vsdk/unnamed_http_0x55a8e0.cpp

15 functions: 0 reached in some run, 0 beyond load, 15 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `http_async_gethostbyname(unsigned int*, int, char const*)` | 0 | 0 | **never** |
| `http_get::~http_get()` | 0 | 0 | **never** |
| `http_get::abort_get()` | 0 | 0 | **never** |
| `http_get::connect_socket()` | 0 | 0 | **never** |
| `http_get::get_bytes_in()` | 0 | 0 | **never** |
| `http_get::get_line()` | 0 | 0 | **never** |
| `http_get::get_status()` | 0 | 0 | **never** |
| `http_get::get_total_bytes()` | 0 | 0 | **never** |
| `http_get::http_get(char const*, char const*, char const*, unsigned short)` | 0 | 0 | **never** |
| `http_get::http_get(char const*, char const*)` | 0 | 0 | **never** |
| `http_get::init(char const*, char const*)` | 0 | 0 | **never** |
| `http_get::read_data_channel()` | 0 | 0 | **never** |
| `http_get::send_get()` | 0 | 0 | **never** |
| `http_obj_thread(void*)` | 0 | 0 | **never** |
| `http_resolve_host(void*)` | 0 | 0 | **never** |

## vsdk/unnamed_inetgetfile_0x51b760.cpp

10 functions: 0 reached in some run, 0 beyond load, 10 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `InetGetFile::~InetGetFile()` | 0 | 0 | **never** |
| `InetGetFile::AbortGet()` | 0 | 0 | **never** |
| `InetGetFile::GetBytesIn()` | 0 | 0 | **never** |
| `InetGetFile::GetErrorCode()` | 0 | 0 | **never** |
| `InetGetFile::GetTotalBytes()` | 0 | 0 | **never** |
| `InetGetFile::InetGetFile(char const*, char const*)` | 0 | 0 | **never** |
| `InetGetFile::IsConnecting()` | 0 | 0 | **never** |
| `InetGetFile::IsFileError()` | 0 | 0 | **never** |
| `InetGetFile::IsFileReceived()` | 0 | 0 | **never** |
| `InetGetFile::IsReceiving()` | 0 | 0 | **never** |

## vsdk/unnamed_net_0x517590.cpp

31 functions: 1 reached in some run, 0 beyond load, 30 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `nw_init_networking(unsigned short)` | 108 | 1 | load/exit only |
| `float_compare(void const*, void const*)` | 0 | 0 | **never** |
| `net_get_reliable_socket_ping(int)` | 0 | 0 | **never** |
| `net_get_reliable_socket_status(int)` | 0 | 0 | **never** |
| `nw_accept_reliable(net_addr*)` | 0 | 0 | **never** |
| `nw_addr_equal(void const*, void const*, bool)` | 0 | 0 | **never** |
| `nw_addr_to_string(char*, int, net_addr*)` | 0 | 0 | **never** |
| `nw_buffer_init(nw_packet_buffer*)` | 0 | 0 | **never** |
| `nw_buffer_pop(nw_packet_buffer*, unsigned char*, int*, net_addr*)` | 0 | 0 | **never** |
| `nw_buffer_push(nw_packet_buffer*, unsigned char*, int, net_addr*)` | 0 | 0 | **never** |
| `nw_buffer_receive(unsigned char*, int, int, net_addr*, int)` | 0 | 0 | **never** |
| `nw_can_write()` | 0 | 0 | **never** |
| `nw_close()` | 0 | 0 | **never** |
| `nw_ConnectToServer(int*, net_addr*)` | 0 | 0 | **never** |
| `nw_flush_receive()` | 0 | 0 | **never** |
| `nw_init_socket(unsigned short)` | 0 | 0 | **never** |
| `nw_NewCloseSocket(int*)` | 0 | 0 | **never** |
| `nw_NewReceiveReliable(int, void*, int)` | 0 | 0 | **never** |
| `nw_NewSendReliable(int, void const*, int)` | 0 | 0 | **never** |
| `nw_ras_init()` | 0 | 0 | **never** |
| `nw_receive_all()` | 0 | 0 | **never** |
| `nw_receive(unsigned char*, net_addr*)` | 0 | 0 | **never** |
| `nw_reliable_reset()` | 0 | 0 | **never** |
| `nw_reliable_slot_status(int)` | 0 | 0 | **never** |
| `nw_send_broadcast(unsigned short, void*, int)` | 0 | 0 | **never** |
| `nw_send_heartbeat(net_addr*)` | 0 | 0 | **never** |
| `nw_send_packet(void*, int, int, net_addr*, int)` | 0 | 0 | **never** |
| `nw_send_reliable_reply(net_addr*, int, int)` | 0 | 0 | **never** |
| `nw_send(net_addr*, void*, int)` | 0 | 0 | **never** |
| `nw_set_socket_options(unsigned long long)` | 0 | 0 | **never** |
| `nw_WorkReliable()` | 0 | 0 | **never** |

# Script editor

| Unit | Functions | Reached | Beyond load | Never |
|---|---|---|---|---|
| game/unnamed_editor_dialogs_0x430bc0.cpp | 5 | 2 | 1 | 3 |
| game/unnamed_script_editor_0x4de0b0.cpp | 120 | 2 | 2 | 118 |

## game/unnamed_editor_dialogs_0x430bc0.cpp

5 functions: 2 reached in some run, 1 beyond load, 3 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `editor_dialog_init()` | 108 | 1 | load/exit only |
| `editor_dialogs_free_closed()` | 746178 | 1211 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `editor_dialog_destroy(editor_dialog*)` | 0 | 0 | **never** |
| `editor_dialog_handle_event(int, int)` | 0 | 0 | **never** |
| `editor_dialog_show(int, char const*, char const*, int, bool (*)(int, int), bool (*)(int, int), bool (*)(int, int), int)` | 0 | 0 | **never** |

## game/unnamed_script_editor_0x4de0b0.cpp

120 functions: 2 reached in some run, 2 beyond load, 118 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `script_editor_close()` | 702351 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `script_editor_frame()` | 702351 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `cmd_remove_nav()` | 0 | 0 | **never** |
| `cmd_render_s3d_navpoints()` | 0 | 0 | **never** |
| `level_items_write_table(char const*)` | 0 | 0 | **never** |
| `navpoint_set_name()` | 0 | 0 | **never** |
| `qsort_cmp_strptr(void const*, void const*)` | 0 | 0 | **never** |
| `script_action_format(char*, char*, script_action*, Character*)` | 0 | 0 | **never** |
| `script_character_uses_navpoint(Character*, navpoint*)` | 0 | 0 | **never** |
| `script_create()` | 0 | 0 | **never** |
| `script_editor_action_down_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_action_type_allowed(int, Character*)` | 0 | 0 | **never** |
| `script_editor_action_up_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_action_window_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_add_action_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_add_camera_navpoint()` | 0 | 0 | **never** |
| `script_editor_add_navpoint(int)` | 0 | 0 | **never** |
| `script_editor_ambient_cancel_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_ambient_field_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_ambient_listbox_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_ambient_name_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_ambient_ok(int, int)` | 0 | 0 | **never** |
| `script_editor_apply_action_params()` | 0 | 0 | **never** |
| `script_editor_change_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_choice_cancel_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_choice_listbox_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_choice_ok_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_clear_selection()` | 0 | 0 | **never** |
| `script_editor_create_ui()` | 0 | 0 | **never** |
| `script_editor_creature_cancel_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_creature_level_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_creature_ok(int, int)` | 0 | 0 | **never** |
| `script_editor_cutscene_button_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_decimal_filter_cb(char const*, char)` | 0 | 0 | **never** |
| `script_editor_default_action_navpoint()` | 0 | 0 | **never** |
| `script_editor_delete_action_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_delete_selected_action()` | 0 | 0 | **never** |
| `script_editor_door_cancel_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_field_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_item_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_key_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_key_listbox_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_lock_give_checkbox_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_lock_item_listbox_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_lock_ok_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_lock_remove_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_lock_value_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_locked_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_ok(int, int)` | 0 | 0 | **never** |
| `script_editor_door_skill_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_sound_inputbox_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_sound_listbox_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_door_sound_radio_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_draw_marker(vector3*, float, matrix*, float, gr::Mode)` | 0 | 0 | **never** |
| `script_editor_draw_navpoints()` | 0 | 0 | **never** |
| `script_editor_edit_button_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_fill_action_list()` | 0 | 0 | **never** |
| `script_editor_fill_action_lists()` | 0 | 0 | **never** |
| `script_editor_focus_selection()` | 0 | 0 | **never** |
| `script_editor_handle_input()` | 0 | 0 | **never** |
| `script_editor_level_item_cancel_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_level_item_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_level_item_count_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_level_item_listbox_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_level_item_ok(int, int)` | 0 | 0 | **never** |
| `script_editor_list_ambient_sounds(navpoint*)` | 0 | 0 | **never** |
| `script_editor_list_door_sounds(lobj*)` | 0 | 0 | **never** |
| `script_editor_list_scripts_filter_cb(file_find_node*)` | 0 | 0 | **never** |
| `script_editor_list_scripts()` | 0 | 0 | **never** |
| `script_editor_load_cancel_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_load_kind_radio_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_load_listbox_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_load_ok_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_load_selected_script()` | 0 | 0 | **never** |
| `script_editor_mode_button_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_name_inputbox_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_navpoint_in_use()` | 0 | 0 | **never** |
| `script_editor_new_cancel_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_new_listbox_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_new_ok_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_no_window_open()` | 0 | 0 | **never** |
| `script_editor_on_delete(int, int)` | 0 | 0 | **never** |
| `script_editor_on_load(int, int)` | 0 | 0 | **never** |
| `script_editor_on_new(int, int)` | 0 | 0 | **never** |
| `script_editor_on_pause(int, int)` | 0 | 0 | **never** |
| `script_editor_on_pos_ori(int, int)` | 0 | 0 | **never** |
| `script_editor_on_prev_next(int, int)` | 0 | 0 | **never** |
| `script_editor_on_time_back(int, int)` | 0 | 0 | **never** |
| `script_editor_params_cancel_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_params_ok_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_params_window_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_pick_hover()` | 0 | 0 | **never** |
| `script_editor_place_creature()` | 0 | 0 | **never** |
| `script_editor_ray_hit_object(vector3*, matrix*, vector3*, float)` | 0 | 0 | **never** |
| `script_editor_save_button_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_save_cancel_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_save_kind_radio_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_save_name_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_save_ok_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_script_name_cb(int, int)` | 0 | 0 | **never** |
| `script_editor_select_first()` | 0 | 0 | **never** |
| `script_editor_select_next()` | 0 | 0 | **never** |
| `script_editor_select_prev()` | 0 | 0 | **never** |
| `script_editor_set_status(char const*)` | 0 | 0 | **never** |
| `script_editor_show_creature_info(Character*)` | 0 | 0 | **never** |
| `script_editor_show_door_lock(lobj*)` | 0 | 0 | **never** |
| `script_editor_show_level_item(navpoint*)` | 0 | 0 | **never** |
| `script_editor_show_script_dialog()` | 0 | 0 | **never** |
| `script_editor_show_selection_panel()` | 0 | 0 | **never** |
| `script_editor_store_string(script_action*, char const*)` | 0 | 0 | **never** |
| `script_editor_sync_cutscene_button()` | 0 | 0 | **never** |
| `script_editor_update_buttons()` | 0 | 0 | **never** |
| `script_remove_redundant_npc_navpoints()` | 0 | 0 | **never** |
| `script_replace_navpoint_references(navpoint*, navpoint*)` | 0 | 0 | **never** |
| `script_save_files()` | 0 | 0 | **never** |
| `script_save(int)` | 0 | 0 | **never** |
| `script_write_level_script(char const*, bool)` | 0 | 0 | **never** |
| `script_write_level_table(char const*, char const*)` | 0 | 0 | **never** |
| `script_write_navpoint(File*, navpoint*)` | 0 | 0 | **never** |
| `script_write_objects(File*, Character*, bool)` | 0 | 0 | **never** |

# Interface

| Unit | Functions | Reached | Beyond load | Never |
|---|---|---|---|---|
| game/item_paging.cpp | 8 | 8 | 8 | 0 |
| game/new_assess.cpp | 18 | 1 | 1 | 17 |
| game/new_automap.cpp | 34 | 2 | 2 | 32 |
| game/new_buysell.cpp | 42 | 29 | 28 | 13 |
| game/new_charselect.cpp | 34 | 1 | 0 | 33 |
| game/new_credits.cpp | 10 | 0 | 0 | 10 |
| game/new_dialogue.cpp | 6 | 6 | 6 | 0 |
| game/new_help.cpp | 12 | 1 | 1 | 11 |
| game/new_hud.cpp | 61 | 36 | 36 | 25 |
| game/new_inventory.cpp | 70 | 33 | 32 | 37 |
| game/new_itemtrade.cpp | 36 | 1 | 1 | 35 |
| game/new_journal.cpp | 28 | 17 | 17 | 11 |
| game/new_levelselect.cpp | 27 | 1 | 0 | 26 |
| game/new_options.cpp | 36 | 1 | 0 | 35 |
| game/new_pickup.cpp | 21 | 9 | 9 | 12 |
| game/new_playmenu.cpp | 16 | 1 | 1 | 15 |
| game/new_saveload.cpp | 38 | 2 | 1 | 36 |
| game/new_skill.cpp | 39 | 26 | 26 | 13 |
| game/new_spell.cpp | 39 | 20 | 20 | 19 |
| game/new_status.cpp | 53 | 29 | 28 | 24 |
| game/new_tutorial.cpp | 15 | 11 | 11 | 4 |
| game/unnamed_dialogue_box_0x4d6660.cpp | 32 | 29 | 25 | 3 |
| game/unnamed_dialogue_table_0x4feb50.cpp | 24 | 23 | 22 | 1 |
| game/unnamed_icam_0x410760.cpp | 3 | 3 | 2 | 0 |
| game/unnamed_interface_0x411270.cpp | 69 | 52 | 50 | 17 |
| game/unnamed_item_info_popup_0x418580.cpp | 23 | 2 | 2 | 21 |
| game/unnamed_worldmap_automap_0x42f1e0.cpp | 35 | 20 | 17 | 15 |
| vsdk/ui_container.cpp | 10 | 1 | 0 | 9 |
| vsdk/unnamed_checkbox_0x553ba0.cpp | 13 | 1 | 0 | 12 |
| vsdk/unnamed_gadget_0x52bfe0.cpp | 48 | 27 | 26 | 21 |
| vsdk/unnamed_inputbox_0x5521a0.cpp | 13 | 1 | 0 | 12 |
| vsdk/unnamed_listbox_0x52ca60.cpp | 70 | 34 | 33 | 36 |
| vsdk/unnamed_progress_0x503dd0.cpp | 2 | 2 | 2 | 0 |
| vsdk/unnamed_ui_button_0x526940.cpp | 24 | 9 | 9 | 15 |
| vsdk/unnamed_ui_element_0x542cd0.cpp | 16 | 11 | 11 | 5 |
| vsdk/unnamed_ui_manager_0x52f570.cpp | 12 | 5 | 4 | 7 |
| vsdk/unnamed_ui_slider_0x55e040.cpp | 26 | 17 | 17 | 9 |
| vsdk/unnamed_ui_static_0x527e20.cpp | 10 | 5 | 4 | 5 |
| vsdk/window.cpp | 40 | 14 | 12 | 26 |

## game/item_paging.cpp

8 functions: 8 reached in some run, 8 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `item_page_in_mesh(ItemType*, item_page_slot*)` | 1457 | 16 | levels48, characters-levels, localize-levels, writer-statscreen, cutscene-console, writer-cutscene-load (+4) |
| `item_page_in_stub(ItemType*, item_page_slot*)` | 539 | 6 | levels48, writer-statscreen, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, characterinfo-chains-console, characters-levels (+3) |
| `item_page_in(int, int, int)` | 4392 | 92 | levels48, characters-levels, localize-levels, camera-modes, writer-statscreen, writer-cutscene-load (+4) |
| `item_page_out_all(int)` | 3316 | 22 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+8) |
| `item_paging_find_player_slot(Character*, int*, int*)` | 8784 | 146 | levels48, characters-levels, localize-levels, camera-modes, ca_mesh-captures, inventory-shop (+1) |
| `item_type_is_paged_in(int)` | 4333 | 92 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, ca_mesh-captures (+3) |
| `item_type_page_in(int)` | 3747 | 88 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, vecquat-worldmap |
| `items_reset_paging()` | 344 | 2 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |

## game/new_assess.cpp

18 functions: 1 reached in some run, 1 beyond load, 17 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `assess_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `assess_button_action(int)` | 0 | 0 | **never** |
| `assess_drag_scrollbar()` | 0 | 0 | **never** |
| `assess_draw_scrollbar()` | 0 | 0 | **never** |
| `assess_draw_text()` | 0 | 0 | **never** |
| `assess_draw()` | 0 | 0 | **never** |
| `assess_format_info(Character*)` | 0 | 0 | **never** |
| `assess_frame(int)` | 0 | 0 | **never** |
| `assess_handle_click(int)` | 0 | 0 | **never** |
| `assess_init(Character*)` | 0 | 0 | **never** |
| `assess_leave()` | 0 | 0 | **never** |
| `assess_mouse_in_panel(int, int)` | 0 | 0 | **never** |
| `assess_page_down()` | 0 | 0 | **never** |
| `assess_page_up()` | 0 | 0 | **never** |
| `assess_scroll_down()` | 0 | 0 | **never** |
| `assess_scroll_up()` | 0 | 0 | **never** |
| `assess_update_buttons()` | 0 | 0 | **never** |
| `assess_update_scrollbar()` | 0 | 0 | **never** |

## game/new_automap.cpp

34 functions: 2 reached in some run, 2 beyond load, 32 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `automap_get_zoom()` | 142 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, vecquat-worldmap (+3) |
| `automap_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `automap_add_label_at_mouse()` | 0 | 0 | **never** |
| `automap_button_action(int)` | 0 | 0 | **never** |
| `automap_center_on_player()` | 0 | 0 | **never** |
| `automap_drag_scroll()` | 0 | 0 | **never** |
| `automap_draw_label(int)` | 0 | 0 | **never** |
| `automap_draw_map()` | 0 | 0 | **never** |
| `automap_draw_title()` | 0 | 0 | **never** |
| `automap_draw()` | 0 | 0 | **never** |
| `automap_frame(int)` | 0 | 0 | **never** |
| `automap_get_panel_width()` | 0 | 0 | **never** |
| `automap_handle_click(int)` | 0 | 0 | **never** |
| `automap_init()` | 0 | 0 | **never** |
| `automap_label_box_hover()` | 0 | 0 | **never** |
| `automap_label_text_input(int)` | 0 | 0 | **never** |
| `automap_labels_hover()` | 0 | 0 | **never** |
| `automap_labels_update_positions()` | 0 | 0 | **never** |
| `automap_layer_down()` | 0 | 0 | **never** |
| `automap_layer_up()` | 0 | 0 | **never** |
| `automap_leave()` | 0 | 0 | **never** |
| `automap_map_point_revealed(int, int, bool)` | 0 | 0 | **never** |
| `automap_map_to_world(float*, float*, int, int)` | 0 | 0 | **never** |
| `automap_mouse_in_panel(int, int)` | 0 | 0 | **never** |
| `automap_mouse_to_map_cell(int*, int*, int, int)` | 0 | 0 | **never** |
| `automap_select_label(int)` | 0 | 0 | **never** |
| `automap_set_layer(int)` | 0 | 0 | **never** |
| `automap_show_player_layer()` | 0 | 0 | **never** |
| `automap_update_buttons()` | 0 | 0 | **never** |
| `automap_update_layer_buttons()` | 0 | 0 | **never** |
| `cmd_map_grid()` | 0 | 0 | **never** |
| `cmd_map_mask()` | 0 | 0 | **never** |
| `cmd_reset_map_labels()` | 0 | 0 | **never** |
| `cmd_show_coordinates()` | 0 | 0 | **never** |

## game/new_buysell.cpp

42 functions: 29 reached in some run, 28 beyond load, 13 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `bs_cameras_parse_table()` | 108 | 1 | load/exit only |
| `buysell_button_action(int)` | 19 | 0 | ca_mesh-captures, inventory-shop, conversation-apothecary |
| `buysell_buy_item(int)` | 6 | 0 | ca_mesh-captures, inventory-shop |
| `buysell_category_first_index(int)` | 92 | 0 | ca_mesh-captures, inventory-shop, conversation-apothecary, items-shop-weapons |
| `buysell_category_tooltip(int)` | 2 | 0 | ca_mesh-captures, inventory-shop |
| `buysell_count_party_items()` | 10 | 0 | ca_mesh-captures, conversation-apothecary, inventory-shop, items-shop-weapons |
| `buysell_draw_item_list()` | 3958 | 0 | items-shop-weapons, ca_mesh-captures, inventory-shop, conversation-apothecary |
| `buysell_draw_item_model()` | 3958 | 0 | items-shop-weapons, ca_mesh-captures, inventory-shop, conversation-apothecary |
| `buysell_draw_scrollbar()` | 3958 | 0 | items-shop-weapons, ca_mesh-captures, inventory-shop, conversation-apothecary |
| `buysell_draw()` | 3958 | 0 | items-shop-weapons, ca_mesh-captures, inventory-shop, conversation-apothecary |
| `buysell_frame(int)` | 3958 | 0 | items-shop-weapons, ca_mesh-captures, inventory-shop, conversation-apothecary |
| `buysell_get_list_item(int)` | 48301 | 0 | items-shop-weapons, ca_mesh-captures, inventory-shop, conversation-apothecary |
| `buysell_goto_magic_items()` | 2 | 0 | ca_mesh-captures, inventory-shop |
| `buysell_handle_click(int)` | 3863 | 0 | items-shop-weapons, ca_mesh-captures, inventory-shop, conversation-apothecary |
| `buysell_init()` | 6 | 0 | conversation-apothecary, ca_mesh-captures, inventory-shop, items-shop-weapons |
| `buysell_leave()` | 5 | 0 | conversation-apothecary, ca_mesh-captures, inventory-shop |
| `buysell_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `buysell_model_view_begin()` | 1340 | 0 | ca_mesh-captures, inventory-shop |
| `buysell_model_view_end()` | 1340 | 0 | ca_mesh-captures, inventory-shop |
| `buysell_render_item_mesh(void*, vector3*, matrix*)` | 1340 | 0 | ca_mesh-captures, inventory-shop |
| `buysell_sell_item(int)` | 2 | 0 | ca_mesh-captures, inventory-shop |
| `buysell_set_category(int)` | 10 | 0 | ca_mesh-captures, conversation-apothecary, inventory-shop, items-shop-weapons |
| `buysell_update_button_states()` | 3958 | 0 | items-shop-weapons, ca_mesh-captures, inventory-shop, conversation-apothecary |
| `buysell_update_buttons()` | 95 | 0 | ca_mesh-captures, inventory-shop, conversation-apothecary |
| `buysell_update_category_buttons()` | 18 | 0 | ca_mesh-captures, inventory-shop, conversation-apothecary, items-shop-weapons |
| `buysell_update_scrollbar()` | 12 | 0 | ca_mesh-captures, inventory-shop, conversation-apothecary, items-shop-weapons |
| `shop_find_item_type(ItemType*)` | 780 | 0 | ca_mesh-captures, inventory-shop |
| `shop_set_shopkeeper_from_char(void*)` | 13 | 0 | writer-statscreen, conversation-apothecary, ca_mesh-captures, inventory-shop, items-shop-weapons, screens-journal |
| `ui_return_true(int, int)` | 7916 | 0 | items-shop-weapons, ca_mesh-captures, inventory-shop, conversation-apothecary |
| `buysell_drag_scrollbar()` | 0 | 0 | **never** |
| `buysell_goto_armor()` | 0 | 0 | **never** |
| `buysell_goto_inventory()` | 0 | 0 | **never** |
| `buysell_goto_jewelry()` | 0 | 0 | **never** |
| `buysell_goto_misc()` | 0 | 0 | **never** |
| `buysell_goto_status()` | 0 | 0 | **never** |
| `buysell_goto_weapons()` | 0 | 0 | **never** |
| `buysell_page_down()` | 0 | 0 | **never** |
| `buysell_page_up()` | 0 | 0 | **never** |
| `buysell_scroll_down()` | 0 | 0 | **never** |
| `buysell_scroll_up()` | 0 | 0 | **never** |
| `buysell_show_item_info()` | 0 | 0 | **never** |
| `ui_has_owner_character()` | 0 | 0 | **never** |

## game/new_charselect.cpp

34 functions: 1 reached in some run, 0 beyond load, 33 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `mp_charcreate_load_bitmaps()` | 108 | 1 | load/exit only |
| `charselect_leave()` | 0 | 0 | **never** |
| `charselect_mouse_in_panel(int, int)` | 0 | 0 | **never** |
| `mp_char_confirm_delete_cb(int)` | 0 | 0 | **never** |
| `mp_char_confirm_delete()` | 0 | 0 | **never** |
| `mp_char_create()` | 0 | 0 | **never** |
| `mp_char_delete_file()` | 0 | 0 | **never** |
| `mp_char_format_info()` | 0 | 0 | **never** |
| `mp_char_scan_files()` | 0 | 0 | **never** |
| `mp_charselect_back()` | 0 | 0 | **never** |
| `mp_charselect_button_action(int)` | 0 | 0 | **never** |
| `mp_charselect_close_info()` | 0 | 0 | **never** |
| `mp_charselect_drag_scrollbar()` | 0 | 0 | **never** |
| `mp_charselect_draw_char_info()` | 0 | 0 | **never** |
| `mp_charselect_draw_char_list()` | 0 | 0 | **never** |
| `mp_charselect_draw_name_input()` | 0 | 0 | **never** |
| `mp_charselect_draw_scrollbar(int)` | 0 | 0 | **never** |
| `mp_charselect_draw_text_input()` | 0 | 0 | **never** |
| `mp_charselect_draw()` | 0 | 0 | **never** |
| `mp_charselect_frame(int)` | 0 | 0 | **never** |
| `mp_charselect_get_selected_profile(bool)` | 0 | 0 | **never** |
| `mp_charselect_handle_click(int)` | 0 | 0 | **never** |
| `mp_charselect_init()` | 0 | 0 | **never** |
| `mp_charselect_page_down(int)` | 0 | 0 | **never** |
| `mp_charselect_page_up(int)` | 0 | 0 | **never** |
| `mp_charselect_save_choice()` | 0 | 0 | **never** |
| `mp_charselect_scroll_down(int)` | 0 | 0 | **never** |
| `mp_charselect_scroll_up(int)` | 0 | 0 | **never** |
| `mp_charselect_select_species(int)` | 0 | 0 | **never** |
| `mp_charselect_update_button_states()` | 0 | 0 | **never** |
| `mp_charselect_update_buttons()` | 0 | 0 | **never** |
| `mp_charselect_update_create_button()` | 0 | 0 | **never** |
| `mp_charselect_update_scrollbar(int)` | 0 | 0 | **never** |
| `mp_charselect_wrap_text_input()` | 0 | 0 | **never** |

## game/new_credits.cpp

10 functions: 0 reached in some run, 0 beyond load, 10 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `credits_draw_lines(int, int, char*)` | 0 | 0 | **never** |
| `credits_draw()` | 0 | 0 | **never** |
| `credits_exit()` | 0 | 0 | **never** |
| `credits_finish()` | 0 | 0 | **never** |
| `credits_frame(int)` | 0 | 0 | **never** |
| `credits_get_line_size(int*, int*, char*)` | 0 | 0 | **never** |
| `credits_init()` | 0 | 0 | **never** |
| `credits_leave()` | 0 | 0 | **never** |
| `credits_mouse_in_panel(int, int)` | 0 | 0 | **never** |
| `credits_parse_table()` | 0 | 0 | **never** |

## game/new_dialogue.cpp

6 functions: 6 reached in some run, 6 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `dialogue_draw()` | 4367 | 0 | conversation-merden, gametarget-mouse, conversation-apothecary, levels48, ca_mesh-captures, inventory-shop |
| `dialogue_frame(int)` | 4364 | 0 | conversation-merden, gametarget-mouse, conversation-apothecary, levels48, ca_mesh-captures, inventory-shop |
| `dialogue_init(char const*)` | 10 | 0 | conversation-apothecary, conversation-merden, levels48, ca_mesh-captures, gametarget-mouse, inventory-shop |
| `dialogue_leave()` | 8 | 0 | conversation-apothecary, levels48, ca_mesh-captures, conversation-merden, inventory-shop |
| `dialogue_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `dialogue_mouse_in_panel(int, int)` | 4367 | 0 | conversation-merden, gametarget-mouse, conversation-apothecary, levels48, ca_mesh-captures, inventory-shop |

## game/new_help.cpp

12 functions: 1 reached in some run, 1 beyond load, 11 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `help_reset_page()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `help_draw_page_automap()` | 0 | 0 | **never** |
| `help_draw_page_keyboard1()` | 0 | 0 | **never** |
| `help_draw_page_keyboard2()` | 0 | 0 | **never** |
| `help_draw_page_mouse()` | 0 | 0 | **never** |
| `help_draw()` | 0 | 0 | **never** |
| `help_frame(int)` | 0 | 0 | **never** |
| `help_init(bool)` | 0 | 0 | **never** |
| `help_leave()` | 0 | 0 | **never** |
| `help_mouse_in_panel(int, int)` | 0 | 0 | **never** |
| `help_next_page()` | 0 | 0 | **never** |
| `help_prev_page()` | 0 | 0 | **never** |

## game/new_hud.cpp

61 functions: 36 reached in some run, 36 beyond load, 25 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `draw_game_over()` | 532172 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `hud_button_action(int)` | 4 | 0 | screens-journal, stealth-skills |
| `hud_confirm_level_exit()` | 532254 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `hud_death_timer_frame(int)` | 4837 | 0 | combat-golems, lateboss-pyrul, ai_combat-summons, undead-rider |
| `hud_drag_icon_draw()` | 532172 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `hud_drag_icon_end()` | 191 | 1 | levels48, characters-levels, conversation-apothecary, writer-statscreen, ca_mesh-captures, inventory-shop (+10) |
| `hud_draw_animated_icons()` | 532172 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `hud_draw_camera_forced_icon()` | 532172 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `hud_draw_camera_mode()` | 532172 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `hud_draw_health_bars()` | 532172 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `hud_draw_hot_buttons()` | 528579 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `hud_draw_tooltips(int, bool)` | 6 | 0 | stealth-skills, screens-journal |
| `hud_draw()` | 532172 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `hud_frame(int)` | 532524 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `hud_get_panel_height()` | 532286 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `hud_handle_keys(int)` | 520613 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+98) |
| `hud_init()` | 191 | 1 | levels48, characters-levels, conversation-apothecary, writer-statscreen, ca_mesh-captures, inventory-shop (+10) |
| `hud_interact_nearest()` | 36 | 0 | gametarget-lab-interact, writer-goals_doors-locked-door, writer-goals_doors-locked-gate, gametarget-bag, gametarget-mouse |
| `hud_key_camera()` | 18 | 0 | writer-tour-ionaext, writer-tour-wolong2, camera-modes, writer-tour-eleh, writer-tour-khosanistrng, writer-tour-liangshan (+1) |
| `hud_key_inventory()` | 2 | 0 | ca_mesh-captures, inventory-shop |
| `hud_key_journal()` | 1 | 0 | screens-journal |
| `hud_key_skills()` | 1 | 0 | screens-journal |
| `hud_key_spells()` | 1 | 0 | screens-journal |
| `hud_key_status()` | 4 | 0 | writer-statscreen |
| `hud_leave()` | 198 | 1 | levels48, characters-levels, conversation-apothecary, writer-statscreen, ca_mesh-captures, inventory-shop (+14) |
| `hud_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `hud_mode_set_5()` | 4837 | 0 | combat-golems, lateboss-pyrul, ai_combat-summons, undead-rider |
| `hud_mouse_in_panel(int, int)` | 1562124 | 2328 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-exitto, tiger-hp, writer-late_bosses-titus-level (+99) |
| `hud_portrait_get_color(int)` | 1669021 | 3104 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, serpent-porter-console, phoenix-console (+99) |
| `hud_portrait_set_state(int, int)` | 1670064 | 3104 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, serpent-porter-console, phoenix-console (+99) |
| `hud_select_party_member(int)` | 5 | 0 | writer-statscreen, stealth-skills |
| `hud_update_anim_time()` | 532524 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `hud_update_buttons()` | 20 | 0 | screens-journal, stealth-skills |
| `hud_update_combat_buttons()` | 532524 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `hud_update_portraits()` | 532524 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `mp_draw_loading_status()` | 532172 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `death_popup()` | 0 | 0 | **never** |
| `hud_confirm_level_exit_cb(int)` | 0 | 0 | **never** |
| `hud_confirm_quit_cb(int)` | 0 | 0 | **never** |
| `hud_confirm_quit(int)` | 0 | 0 | **never** |
| `hud_dead_clear_popups()` | 0 | 0 | **never** |
| `hud_drag_icon_begin(int, int, int, int, int, int)` | 0 | 0 | **never** |
| `hud_hot_buttons_drag()` | 0 | 0 | **never** |
| `hud_hot_buttons_handle_click()` | 0 | 0 | **never** |
| `hud_key_automap()` | 0 | 0 | **never** |
| `hud_key_h_cb(int)` | 0 | 0 | **never** |
| `hud_key_help()` | 0 | 0 | **never** |
| `hud_key_pause()` | 0 | 0 | **never** |
| `hud_key_playmenu()` | 0 | 0 | **never** |
| `hud_key_save()` | 0 | 0 | **never** |
| `hud_level_exit_step_back_thunk(int)` | 0 | 0 | **never** |
| `hud_level_exit_step_back()` | 0 | 0 | **never** |
| `hud_mode_reset()` | 0 | 0 | **never** |
| `hud_party_dead()` | 0 | 0 | **never** |
| `hud_portrait_action(int)` | 0 | 0 | **never** |
| `hud_portraits_handle_click()` | 0 | 0 | **never** |
| `hud_toggle_combat_mode()` | 0 | 0 | **never** |
| `hud_toggle_solo_mode()` | 0 | 0 | **never** |
| `hud_use_hot_button(int)` | 0 | 0 | **never** |
| `quickload()` | 0 | 0 | **never** |
| `quicksave()` | 0 | 0 | **never** |

## game/new_inventory.cpp

70 functions: 33 reached in some run, 32 beyond load, 37 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `interface_close_screen()` | 9 | 0 | conversation-apothecary, ca_mesh-captures, inventory-shop, screens-journal |
| `inv_cameras_parse_table()` | 108 | 1 | load/exit only |
| `inventory_button_action(int)` | 4 | 0 | ca_mesh-captures, inventory-shop |
| `inventory_category_first_index(int)` | 22 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_count_rows()` | 4 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_draw_character()` | 938 | 0 | ca_mesh-captures, inventory-shop, writer-statscreen |
| `inventory_draw_item_model()` | 938 | 0 | ca_mesh-captures, inventory-shop, writer-statscreen |
| `inventory_draw_list_rows()` | 938 | 0 | ca_mesh-captures, inventory-shop, writer-statscreen |
| `inventory_draw_scrollbar()` | 938 | 0 | ca_mesh-captures, inventory-shop, writer-statscreen |
| `inventory_draw()` | 938 | 0 | ca_mesh-captures, inventory-shop, writer-statscreen |
| `inventory_frame(int)` | 938 | 0 | ca_mesh-captures, inventory-shop, writer-statscreen |
| `inventory_get_list_item(int)` | 7112 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_goto_category2()` | 2 | 0 | ca_mesh-captures, inventory-shop |
| `inventory_handle_click(int)` | 918 | 0 | ca_mesh-captures, inventory-shop, writer-statscreen |
| `inventory_hover_tooltips(int)` | 2 | 0 | ca_mesh-captures, inventory-shop |
| `inventory_init(bool)` | 4 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_item_view_offset(ItemType*)` | 3316 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_leave()` | 4 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `inventory_model_view_begin(int)` | 3316 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_model_view_end()` | 3316 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_mouse_in_panel(int, int)` | 1876 | 0 | ca_mesh-captures, inventory-shop, writer-statscreen |
| `inventory_page_in_equipped()` | 11 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_refresh_for_character()` | 7 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_render_character(Character*, vector3*, matrix*)` | 938 | 0 | ca_mesh-captures, inventory-shop, writer-statscreen |
| `inventory_set_row_color(int)` | 3556 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_update_buttons()` | 20 | 0 | ca_mesh-captures, inventory-shop |
| `inventory_update_category_buttons()` | 4 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_update_equip_slots()` | 11 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_update_scrollbar()` | 6 | 0 | ca_mesh-captures, inventory-shop, writer-statscreen |
| `inventory_update_species_tab()` | 11 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_update_trade_buttons()` | 4 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `ui_render_item_mesh(void*, vector3*, matrix*)` | 3316 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `inventory_can_identify()` | 0 | 0 | **never** |
| `inventory_confirm_destroy_cb(int)` | 0 | 0 | **never** |
| `inventory_confirm_destroy()` | 0 | 0 | **never** |
| `inventory_destroy_selected_item()` | 0 | 0 | **never** |
| `inventory_drag_from_equip()` | 0 | 0 | **never** |
| `inventory_drag_scrollbar()` | 0 | 0 | **never** |
| `inventory_drag_to_equip()` | 0 | 0 | **never** |
| `inventory_draw_drag_item()` | 0 | 0 | **never** |
| `inventory_draw_equipped_hover()` | 0 | 0 | **never** |
| `inventory_draw_item_preview(item_info*)` | 0 | 0 | **never** |
| `inventory_equip_index_for_button(int)` | 0 | 0 | **never** |
| `inventory_equip_item(int, party_inventory_entry*)` | 0 | 0 | **never** |
| `inventory_goto_category0()` | 0 | 0 | **never** |
| `inventory_goto_category1()` | 0 | 0 | **never** |
| `inventory_goto_category3()` | 0 | 0 | **never** |
| `inventory_goto_category4()` | 0 | 0 | **never** |
| `inventory_goto_other_screen()` | 0 | 0 | **never** |
| `inventory_goto_status()` | 0 | 0 | **never** |
| `inventory_identify_item()` | 0 | 0 | **never** |
| `inventory_next_member()` | 0 | 0 | **never** |
| `inventory_page_down()` | 0 | 0 | **never** |
| `inventory_page_up()` | 0 | 0 | **never** |
| `inventory_popup_result(int)` | 0 | 0 | **never** |
| `inventory_prev_member()` | 0 | 0 | **never** |
| `inventory_preview_view_begin(int)` | 0 | 0 | **never** |
| `inventory_scroll_down()` | 0 | 0 | **never** |
| `inventory_scroll_up()` | 0 | 0 | **never** |
| `inventory_show_item_info()` | 0 | 0 | **never** |
| `inventory_swap_rings()` | 0 | 0 | **never** |
| `inventory_unequip_item(int)` | 0 | 0 | **never** |
| `inventory_update_item_buttons(item_info*, bool)` | 0 | 0 | **never** |
| `inventory_use_equipped_item_begin(int)` | 0 | 0 | **never** |
| `inventory_use_list_item_begin(party_inventory_entry*)` | 0 | 0 | **never** |
| `inventory_use_selected_item()` | 0 | 0 | **never** |
| `world_use_equipped_item_on_object(int, Character*)` | 0 | 0 | **never** |
| `world_use_item_at_point(party_inventory_entry*, void*, int)` | 0 | 0 | **never** |
| `world_use_item_on_object(party_inventory_entry*, Character*)` | 0 | 0 | **never** |

## game/new_itemtrade.cpp

36 functions: 1 reached in some run, 1 beyond load, 35 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `itemtrade_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `itemtrade_accept()` | 0 | 0 | **never** |
| `itemtrade_begin_gold_input()` | 0 | 0 | **never** |
| `itemtrade_button_action(int)` | 0 | 0 | **never** |
| `itemtrade_cancel()` | 0 | 0 | **never** |
| `itemtrade_clear_gold_input()` | 0 | 0 | **never** |
| `itemtrade_count_party_rows()` | 0 | 0 | **never** |
| `itemtrade_drag_scrollbar()` | 0 | 0 | **never** |
| `itemtrade_draw_gold_input()` | 0 | 0 | **never** |
| `itemtrade_draw_list1()` | 0 | 0 | **never** |
| `itemtrade_draw_list2()` | 0 | 0 | **never** |
| `itemtrade_draw_party_list()` | 0 | 0 | **never** |
| `itemtrade_draw_scrollbar()` | 0 | 0 | **never** |
| `itemtrade_draw()` | 0 | 0 | **never** |
| `itemtrade_frame(int)` | 0 | 0 | **never** |
| `itemtrade_get_panel_width()` | 0 | 0 | **never** |
| `itemtrade_get_party_row(int)` | 0 | 0 | **never** |
| `itemtrade_handle_click(int)` | 0 | 0 | **never** |
| `itemtrade_init()` | 0 | 0 | **never** |
| `itemtrade_leave()` | 0 | 0 | **never** |
| `itemtrade_list1_handle_mouse()` | 0 | 0 | **never** |
| `itemtrade_list1_scroll_down()` | 0 | 0 | **never** |
| `itemtrade_list1_scroll_up()` | 0 | 0 | **never** |
| `itemtrade_list2_scroll_down()` | 0 | 0 | **never** |
| `itemtrade_list2_scroll_up()` | 0 | 0 | **never** |
| `itemtrade_mouse_in_panel(int, int)` | 0 | 0 | **never** |
| `itemtrade_party_handle_mouse()` | 0 | 0 | **never** |
| `itemtrade_party_page_down()` | 0 | 0 | **never** |
| `itemtrade_party_page_up()` | 0 | 0 | **never** |
| `itemtrade_party_scroll_down()` | 0 | 0 | **never** |
| `itemtrade_party_scroll_up()` | 0 | 0 | **never** |
| `itemtrade_submit_gold()` | 0 | 0 | **never** |
| `itemtrade_update_buttons()` | 0 | 0 | **never** |
| `itemtrade_update_scroll_buttons()` | 0 | 0 | **never** |
| `itemtrade_update_scrollbar()` | 0 | 0 | **never** |
| `itemtrade_update_trade_buttons()` | 0 | 0 | **never** |

## game/new_journal.cpp

28 functions: 17 reached in some run, 17 beyond load, 11 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `journal_button_action(int)` | 1 | 0 | screens-journal |
| `journal_draw_desc_scrollbar()` | 300 | 0 | screens-journal |
| `journal_draw_description()` | 300 | 0 | screens-journal |
| `journal_draw_list_scrollbar(int)` | 600 | 0 | screens-journal |
| `journal_draw_quest_list()` | 300 | 0 | screens-journal |
| `journal_draw()` | 300 | 0 | screens-journal |
| `journal_frame(int)` | 300 | 0 | screens-journal |
| `journal_get_quest(int, int)` | 100 | 0 | screens-journal |
| `journal_handle_click(int)` | 295 | 0 | screens-journal |
| `journal_init()` | 1 | 0 | screens-journal |
| `journal_leave()` | 1 | 0 | screens-journal |
| `journal_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `journal_mouse_in_panel(int, int)` | 600 | 0 | screens-journal |
| `journal_select_quest(quest_info*)` | 2 | 0 | screens-journal |
| `journal_update_buttons()` | 5 | 0 | screens-journal |
| `journal_update_desc_scrollbar()` | 2 | 0 | screens-journal |
| `journal_update_list_scrollbar(int)` | 2 | 0 | screens-journal |
| `journal_desc_page_down()` | 0 | 0 | **never** |
| `journal_desc_page_up()` | 0 | 0 | **never** |
| `journal_desc_scroll_down()` | 0 | 0 | **never** |
| `journal_desc_scroll_up()` | 0 | 0 | **never** |
| `journal_drag_scrollbar()` | 0 | 0 | **never** |
| `journal_goto_inventory()` | 0 | 0 | **never** |
| `journal_goto_shop_or_status()` | 0 | 0 | **never** |
| `journal_list_page_down(int)` | 0 | 0 | **never** |
| `journal_list_page_up(int)` | 0 | 0 | **never** |
| `journal_list_scroll_down(int)` | 0 | 0 | **never** |
| `journal_list_scroll_up(int)` | 0 | 0 | **never** |

## game/new_levelselect.cpp

27 functions: 1 reached in some run, 0 beyond load, 26 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `mp_levelselect_load_bitmaps()` | 108 | 1 | load/exit only |
| `levelselect_leave()` | 0 | 0 | **never** |
| `levelselect_mouse_in_panel(int, int)` | 0 | 0 | **never** |
| `mp_levelselect_add_chat_line(char const*, int)` | 0 | 0 | **never** |
| `mp_levelselect_back()` | 0 | 0 | **never** |
| `mp_levelselect_build_list()` | 0 | 0 | **never** |
| `mp_levelselect_button_action(int)` | 0 | 0 | **never** |
| `mp_levelselect_drag_scrollbar()` | 0 | 0 | **never** |
| `mp_levelselect_draw_chat_input()` | 0 | 0 | **never** |
| `mp_levelselect_draw_chat()` | 0 | 0 | **never** |
| `mp_levelselect_draw_levels()` | 0 | 0 | **never** |
| `mp_levelselect_draw_players()` | 0 | 0 | **never** |
| `mp_levelselect_draw_scrollbar(int)` | 0 | 0 | **never** |
| `mp_levelselect_draw()` | 0 | 0 | **never** |
| `mp_levelselect_frame(int)` | 0 | 0 | **never** |
| `mp_levelselect_handle_click(int)` | 0 | 0 | **never** |
| `mp_levelselect_init()` | 0 | 0 | **never** |
| `mp_levelselect_kick_selected_player()` | 0 | 0 | **never** |
| `mp_levelselect_page_down(int)` | 0 | 0 | **never** |
| `mp_levelselect_page_up(int)` | 0 | 0 | **never** |
| `mp_levelselect_scroll_down(int)` | 0 | 0 | **never** |
| `mp_levelselect_scroll_up(int)` | 0 | 0 | **never** |
| `mp_levelselect_start_thunk()` | 0 | 0 | **never** |
| `mp_levelselect_sync_selection()` | 0 | 0 | **never** |
| `mp_levelselect_update_buttons()` | 0 | 0 | **never** |
| `mp_levelselect_update_kick_button()` | 0 | 0 | **never** |
| `mp_levelselect_update_scrollbar(int)` | 0 | 0 | **never** |

## game/new_options.cpp

36 functions: 1 reached in some run, 0 beyond load, 35 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `options_load_bitmaps()` | 108 | 1 | load/exit only |
| `options_apply_and_save()` | 0 | 0 | **never** |
| `options_apply_gamma(float)` | 0 | 0 | **never** |
| `options_button_action(int)` | 0 | 0 | **never** |
| `options_close()` | 0 | 0 | **never** |
| `options_drag_sliders()` | 0 | 0 | **never** |
| `options_draw_camera_speed_slider()` | 0 | 0 | **never** |
| `options_draw_gamma_slider()` | 0 | 0 | **never** |
| `options_draw_music_slider()` | 0 | 0 | **never** |
| `options_draw_sfx_slider()` | 0 | 0 | **never** |
| `options_draw()` | 0 | 0 | **never** |
| `options_frame(int)` | 0 | 0 | **never** |
| `options_handle_click(int)` | 0 | 0 | **never** |
| `options_init(bool)` | 0 | 0 | **never** |
| `options_leave()` | 0 | 0 | **never** |
| `options_mouse_in_panel(int, int)` | 0 | 0 | **never** |
| `options_restore_volumes()` | 0 | 0 | **never** |
| `options_set_antialias(bool)` | 0 | 0 | **never** |
| `options_set_camera_speed(float)` | 0 | 0 | **never** |
| `options_set_cfg_21(bool)` | 0 | 0 | **never** |
| `options_set_cfg_34(bool)` | 0 | 0 | **never** |
| `options_set_cfg_3c(bool)` | 0 | 0 | **never** |
| `options_set_combat_flag(bool)` | 0 | 0 | **never** |
| `options_set_detail_24(int)` | 0 | 0 | **never** |
| `options_set_dialogue_camera(int)` | 0 | 0 | **never** |
| `options_set_eax(bool)` | 0 | 0 | **never** |
| `options_set_fog_quality(int)` | 0 | 0 | **never** |
| `options_set_invert_camera(bool)` | 0 | 0 | **never** |
| `options_set_lightmaps_off(bool)` | 0 | 0 | **never** |
| `options_set_model_detail(int)` | 0 | 0 | **never** |
| `options_set_music_volume(float)` | 0 | 0 | **never** |
| `options_set_party_model_detail(int)` | 0 | 0 | **never** |
| `options_set_sfx_volume(float)` | 0 | 0 | **never** |
| `options_set_solo_confirm(bool)` | 0 | 0 | **never** |
| `options_set_texture_quality(int)` | 0 | 0 | **never** |
| `options_update_buttons()` | 0 | 0 | **never** |

## game/new_pickup.cpp

21 functions: 9 reached in some run, 9 beyond load, 12 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `pickup_draw_item_list()` | 1334 | 0 | gametarget-bag |
| `pickup_draw_scrollbar()` | 1334 | 0 | gametarget-bag |
| `pickup_draw()` | 1334 | 0 | gametarget-bag |
| `pickup_frame(int)` | 1333 | 0 | gametarget-bag |
| `pickup_handle_click(int)` | 1333 | 0 | gametarget-bag |
| `pickup_init(container*)` | 1 | 0 | gametarget-bag |
| `pickup_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `pickup_mouse_in_panel(int, int)` | 2666 | 0 | gametarget-bag |
| `pickup_update_scrollbar()` | 1 | 0 | gametarget-bag |
| `pickup_button_action(int)` | 0 | 0 | **never** |
| `pickup_close()` | 0 | 0 | **never** |
| `pickup_drag_scrollbar()` | 0 | 0 | **never** |
| `pickup_leave()` | 0 | 0 | **never** |
| `pickup_list_handle_click()` | 0 | 0 | **never** |
| `pickup_page_down()` | 0 | 0 | **never** |
| `pickup_page_up()` | 0 | 0 | **never** |
| `pickup_scroll_down()` | 0 | 0 | **never** |
| `pickup_scroll_up()` | 0 | 0 | **never** |
| `pickup_take_selected()` | 0 | 0 | **never** |
| `pickup_thumb_height()` | 0 | 0 | **never** |
| `pickup_update_buttons()` | 0 | 0 | **never** |

## game/new_playmenu.cpp

16 functions: 1 reached in some run, 1 beyond load, 15 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `playmenu_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `game_abandon_to_menu()` | 0 | 0 | **never** |
| `mainmenu_confirm_new_game_cb(int)` | 0 | 0 | **never** |
| `mainmenu_confirm_quit_cb(int)` | 0 | 0 | **never** |
| `open_saveload_screen()` | 0 | 0 | **never** |
| `playmenu_button_action(int)` | 0 | 0 | **never** |
| `playmenu_confirm_new_game()` | 0 | 0 | **never** |
| `playmenu_confirm_quit()` | 0 | 0 | **never** |
| `playmenu_draw()` | 0 | 0 | **never** |
| `playmenu_frame(int)` | 0 | 0 | **never** |
| `playmenu_handle_click(int)` | 0 | 0 | **never** |
| `playmenu_init()` | 0 | 0 | **never** |
| `playmenu_leave()` | 0 | 0 | **never** |
| `playmenu_mouse_in_panel(int, int)` | 0 | 0 | **never** |
| `playmenu_open_save()` | 0 | 0 | **never** |
| `playmenu_update_buttons()` | 0 | 0 | **never** |

## game/new_saveload.cpp

38 functions: 2 reached in some run, 1 beyond load, 36 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `saveload_capture_thumbnail()` | 5 | 0 | ai-save-knock, ai-savenow |
| `saveload_load_bitmaps()` | 108 | 1 | load/exit only |
| `saveload_button_action(int)` | 0 | 0 | **never** |
| `saveload_close()` | 0 | 0 | **never** |
| `saveload_confirm_delete()` | 0 | 0 | **never** |
| `saveload_confirm_overwrite_cb(int)` | 0 | 0 | **never** |
| `saveload_confirm_overwrite()` | 0 | 0 | **never** |
| `saveload_delete_save(int)` | 0 | 0 | **never** |
| `saveload_drag_scrollbar()` | 0 | 0 | **never** |
| `saveload_draw_info()` | 0 | 0 | **never** |
| `saveload_draw_list()` | 0 | 0 | **never** |
| `saveload_draw_scrollbar()` | 0 | 0 | **never** |
| `saveload_draw_thumbnail()` | 0 | 0 | **never** |
| `saveload_draw()` | 0 | 0 | **never** |
| `saveload_format_level_name(char*, int)` | 0 | 0 | **never** |
| `saveload_frame(int)` | 0 | 0 | **never** |
| `saveload_handle_input(int)` | 0 | 0 | **never** |
| `saveload_hover_thumbnail()` | 0 | 0 | **never** |
| `saveload_init(bool, bool)` | 0 | 0 | **never** |
| `saveload_leave()` | 0 | 0 | **never** |
| `saveload_load_selected()` | 0 | 0 | **never** |
| `saveload_load_thumbnail(int)` | 0 | 0 | **never** |
| `saveload_mouse_in_panel(int, int)` | 0 | 0 | **never** |
| `saveload_page_down()` | 0 | 0 | **never** |
| `saveload_page_up()` | 0 | 0 | **never** |
| `saveload_refresh(bool)` | 0 | 0 | **never** |
| `saveload_save_or_load()` | 0 | 0 | **never** |
| `saveload_save_to_slot()` | 0 | 0 | **never** |
| `saveload_scan_saves()` | 0 | 0 | **never** |
| `saveload_scroll_down()` | 0 | 0 | **never** |
| `saveload_scroll_up()` | 0 | 0 | **never** |
| `saveload_try_save()` | 0 | 0 | **never** |
| `saveload_update_buttons()` | 0 | 0 | **never** |
| `saveload_update_delete_button()` | 0 | 0 | **never** |
| `saveload_update_mode_buttons()` | 0 | 0 | **never** |
| `saveload_update_save_button()` | 0 | 0 | **never** |
| `saveload_update_scrollbar()` | 0 | 0 | **never** |
| `saveload_update_select_button()` | 0 | 0 | **never** |

## game/new_skill.cpp

39 functions: 26 reached in some run, 26 beyond load, 13 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `character_use_skill(int, void*, Character*)` | 9 | 0 | combat-skills, gametarget-ground-point, stealth-skills |
| `skill_is_available(int, Character*)` | 8 | 0 | combat-skills, gametarget-ground-point, stealth-skills |
| `skill_is_usable(int, Character*)` | 369 | 0 | screens-journal, combat-skills, gametarget-ground-point, stealth-skills |
| `skills_button_action(int)` | 3 | 0 | screens-journal |
| `skills_category_tooltip(int)` | 2 | 0 | screens-journal |
| `skills_count_in_group(int)` | 8 | 0 | screens-journal |
| `skills_count_page()` | 1 | 0 | screens-journal |
| `skills_draw_list()` | 520 | 0 | screens-journal |
| `skills_draw()` | 520 | 0 | screens-journal |
| `skills_frame(int)` | 520 | 0 | screens-journal |
| `skills_get_panel_width()` | 520 | 0 | screens-journal |
| `skills_handle_click(int)` | 505 | 0 | screens-journal |
| `skills_init()` | 1 | 0 | screens-journal |
| `skills_leave()` | 1 | 0 | screens-journal |
| `skills_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `skills_mouse_in_panel(int, int)` | 1560 | 0 | screens-journal |
| `skills_page0()` | 1 | 0 | screens-journal |
| `skills_page5()` | 1 | 0 | screens-journal |
| `skills_row_hit_icon(int)` | 850 | 0 | screens-journal |
| `skills_row_hit_text(int)` | 850 | 0 | screens-journal |
| `skills_select_first_page()` | 1 | 0 | screens-journal |
| `skills_set_page(int)` | 3 | 0 | screens-journal |
| `skills_show_tooltip(int, bool)` | 3 | 0 | screens-journal |
| `skills_update_buttons()` | 15 | 0 | screens-journal |
| `skills_update_member_buttons()` | 520 | 0 | screens-journal |
| `skills_update_species_tab()` | 1 | 0 | screens-journal |
| `skills_aimed_attack_popup_frame(int)` | 0 | 0 | **never** |
| `skills_build_aimed_attack_menu()` | 0 | 0 | **never** |
| `skills_build_summon_menu()` | 0 | 0 | **never** |
| `skills_goto_spells()` | 0 | 0 | **never** |
| `skills_handle_mouse()` | 0 | 0 | **never** |
| `skills_page1()` | 0 | 0 | **never** |
| `skills_page2()` | 0 | 0 | **never** |
| `skills_page3()` | 0 | 0 | **never** |
| `skills_page4()` | 0 | 0 | **never** |
| `skills_refresh_for_character()` | 0 | 0 | **never** |
| `skills_release_drag()` | 0 | 0 | **never** |
| `skills_row_hit(int)` | 0 | 0 | **never** |
| `skills_summon_popup_frame(int)` | 0 | 0 | **never** |

## game/new_spell.cpp

39 functions: 20 reached in some run, 20 beyond load, 19 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `character_can_cast_now(Character*)` | 209 | 0 | screens-journal, ai_think-cast-spell |
| `character_cast_spell(int, Character*)` | 9 | 0 | ai_think-cast-spell |
| `spell_is_usable(int, Character*, bool)` | 98 | 0 | screens-journal, ai_think-cast-spell |
| `spells_count_in_group(int)` | 14 | 0 | screens-journal |
| `spells_count_page()` | 1 | 0 | screens-journal |
| `spells_draw_list()` | 200 | 0 | screens-journal |
| `spells_draw()` | 200 | 0 | screens-journal |
| `spells_frame(int)` | 200 | 0 | screens-journal |
| `spells_get_panel_width()` | 200 | 0 | screens-journal |
| `spells_handle_click(int)` | 200 | 0 | screens-journal |
| `spells_init()` | 1 | 0 | screens-journal |
| `spells_leave()` | 1 | 0 | screens-journal |
| `spells_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `spells_mouse_in_panel(int, int)` | 600 | 0 | screens-journal |
| `spells_row_hit_icon(int)` | 200 | 0 | screens-journal |
| `spells_row_hit_text(int)` | 200 | 0 | screens-journal |
| `spells_select_first_page()` | 1 | 0 | screens-journal |
| `spells_set_page(int)` | 1 | 0 | screens-journal |
| `spells_update_member_buttons()` | 200 | 0 | screens-journal |
| `spells_update_species_tab()` | 1 | 0 | screens-journal |
| `character_cast_at_point(int, vector3*, int, int, Character*)` | 0 | 0 | **never** |
| `character_use_skill_on(int, Character*, int, Character*)` | 0 | 0 | **never** |
| `spells_button_action(int)` | 0 | 0 | **never** |
| `spells_category_tooltip(int)` | 0 | 0 | **never** |
| `spells_goto_skills()` | 0 | 0 | **never** |
| `spells_handle_mouse()` | 0 | 0 | **never** |
| `spells_page0()` | 0 | 0 | **never** |
| `spells_page1()` | 0 | 0 | **never** |
| `spells_page2()` | 0 | 0 | **never** |
| `spells_page3()` | 0 | 0 | **never** |
| `spells_page4()` | 0 | 0 | **never** |
| `spells_page5()` | 0 | 0 | **never** |
| `spells_refresh_for_character()` | 0 | 0 | **never** |
| `spells_release_drag()` | 0 | 0 | **never** |
| `spells_row_hit(int)` | 0 | 0 | **never** |
| `spells_show_tooltip(int, bool)` | 0 | 0 | **never** |
| `spells_update_buttons()` | 0 | 0 | **never** |
| `ui_party_next()` | 0 | 0 | **never** |
| `ui_party_prev()` | 0 | 0 | **never** |

## game/new_status.cpp

53 functions: 29 reached in some run, 28 beyond load, 24 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `status_build_skill_list()` | 13 | 0 | writer-statscreen |
| `status_cameras_parse_table()` | 108 | 1 | load/exit only |
| `status_cancel_skill_points()` | 5 | 0 | writer-statscreen |
| `status_confirm_skills(int)` | 5 | 0 | writer-statscreen |
| `status_draw_combat_style()` | 600 | 0 | writer-statscreen |
| `status_draw_level()` | 600 | 0 | writer-statscreen |
| `status_draw_model()` | 600 | 0 | writer-statscreen |
| `status_draw_resistances()` | 600 | 0 | writer-statscreen |
| `status_draw_scrollbar()` | 600 | 0 | writer-statscreen |
| `status_draw_skill_points()` | 600 | 0 | writer-statscreen |
| `status_draw_skills()` | 600 | 0 | writer-statscreen |
| `status_draw_stats()` | 600 | 0 | writer-statscreen |
| `status_draw_status_effects()` | 600 | 0 | writer-statscreen |
| `status_draw()` | 600 | 0 | writer-statscreen |
| `status_frame(int)` | 600 | 0 | writer-statscreen |
| `status_get_skill_points(int)` | 6000 | 0 | writer-statscreen |
| `status_goto_pending_screen()` | 5 | 0 | writer-statscreen |
| `status_handle_click(int)` | 600 | 0 | writer-statscreen |
| `status_init()` | 5 | 0 | writer-statscreen |
| `status_leave()` | 5 | 0 | writer-statscreen |
| `status_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `status_model_view_begin()` | 600 | 0 | writer-statscreen |
| `status_model_view_end()` | 600 | 0 | writer-statscreen |
| `status_mouse_in_panel(int, int)` | 1200 | 0 | writer-statscreen |
| `status_refresh_for_character()` | 8 | 0 | writer-statscreen |
| `status_set_bonus_color(float)` | 12000 | 0 | writer-statscreen |
| `status_update_member_buttons()` | 5 | 0 | writer-statscreen |
| `status_update_scrollbar()` | 13 | 0 | writer-statscreen |
| `status_update_species_tab()` | 13 | 0 | writer-statscreen |
| `status_ai_popup_frame(int)` | 0 | 0 | **never** |
| `status_ai_popup_show()` | 0 | 0 | **never** |
| `status_apply_skill_points()` | 0 | 0 | **never** |
| `status_button_action(int)` | 0 | 0 | **never** |
| `status_chain_popup_frame(int)` | 0 | 0 | **never** |
| `status_confirm_close()` | 0 | 0 | **never** |
| `status_confirm_inventory()` | 0 | 0 | **never** |
| `status_confirm_skills_b_cb(int)` | 0 | 0 | **never** |
| `status_confirm_skills_b_cb2(int)` | 0 | 0 | **never** |
| `status_confirm_skills_cb(int)` | 0 | 0 | **never** |
| `status_confirm_skills_switch_member(bool)` | 0 | 0 | **never** |
| `status_drag_scrollbar()` | 0 | 0 | **never** |
| `status_goto_shop_or_inventory()` | 0 | 0 | **never** |
| `status_handle_skill_buttons()` | 0 | 0 | **never** |
| `status_page_down()` | 0 | 0 | **never** |
| `status_page_up()` | 0 | 0 | **never** |
| `status_scroll_down()` | 0 | 0 | **never** |
| `status_scroll_up()` | 0 | 0 | **never** |
| `status_show_next_member()` | 0 | 0 | **never** |
| `status_show_prev_member()` | 0 | 0 | **never** |
| `status_show_skill_tooltip(int)` | 0 | 0 | **never** |
| `status_skill_decrement(int)` | 0 | 0 | **never** |
| `status_skill_increment(int)` | 0 | 0 | **never** |
| `status_update_buttons()` | 0 | 0 | **never** |

## game/new_tutorial.cpp

15 functions: 11 reached in some run, 11 beyond load, 4 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `tutorial_cond_basic_controls()` | 21704 | 628 | character_instance-turn-anims, visibility_states-precalc, effect_mem-console, walk-masad, writer-visibility_states-precalc-walk, writer-r5-console (+2) |
| `tutorial_cond_combat_part1()` | 21703 | 628 | character_instance-turn-anims, visibility_states-precalc, effect_mem-console, walk-masad, writer-visibility_states-precalc-walk, writer-r5-console (+2) |
| `tutorial_cond_combat_part2()` | 21703 | 628 | character_instance-turn-anims, visibility_states-precalc, effect_mem-console, walk-masad, writer-visibility_states-precalc-walk, writer-r5-console (+2) |
| `tutorial_cond_ring()` | 3950 | 253 | palace-disguise |
| `tutorial_cond_sewer_flece()` | 1774 | 245 | stealth-skills |
| `tutorial_draw()` | 532172 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `tutorial_frame(int)` | 532524 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `tutorial_is_active()` | 1911250 | 2328 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, evil_joseph-fight, writer-late_bosses-titus-exitto, levels48 (+100) |
| `tutorial_mouse_in_panel(int, int)` | 810 | 0 | levels48 |
| `tutorial_reset()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `tutorial_show(int)` | 1 | 0 | levels48 |
| `cmd_Ignore_tutorial()` | 0 | 0 | **never** |
| `tutorial_close()` | 0 | 0 | **never** |
| `tutorial_layout(int*, int*, int*, int*, int*, int*)` | 0 | 0 | **never** |
| `tutorial_ok_hit_test()` | 0 | 0 | **never** |

## game/unnamed_dialogue_box_0x4d6660.cpp

32 functions: 29 reached in some run, 25 beyond load, 3 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `dialogue_box_base::~dialogue_box_base()` | 216 | 2 | load/exit only |
| `dialogue_box_base::dialogue_box_base()` | 216 | 2 | load/exit only |
| `dialogue_box_base::reset()` | 384 | 2 | levels48, conversation-merden, characters-levels, conversation-apothecary, localize-levels, ca_mesh-captures (+9) |
| `dialogue_box_base::set_rect(int, int, int, int)` | 344 | 2 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `dialogue_box::add_text(char const*, int, bool, conversation_slot*)` | 20 | 0 | conversation-merden, conversation-apothecary, levels48, ca_mesh-captures, gametarget-mouse, inventory-shop |
| `dialogue_box::dialogue_box()` | 108 | 1 | load/exit only |
| `dialogue_box::draw()` | 4367 | 0 | conversation-merden, gametarget-mouse, conversation-apothecary, levels48, ca_mesh-captures, inventory-shop |
| `dialogue_box::first_visible_line()` | 4367 | 0 | conversation-merden, gametarget-mouse, conversation-apothecary, levels48, ca_mesh-captures, inventory-shop |
| `dialogue_box::last_visible_line()` | 4367 | 0 | conversation-merden, gametarget-mouse, conversation-apothecary, levels48, ca_mesh-captures, inventory-shop |
| `dialogue_box::layout()` | 20 | 0 | conversation-merden, conversation-apothecary, levels48, ca_mesh-captures, gametarget-mouse, inventory-shop |
| `dialogue_box::line_fits(int)` | 25 | 0 | conversation-merden, conversation-apothecary, levels48, ca_mesh-captures, gametarget-mouse, inventory-shop |
| `dialogue_box::reset()` | 182 | 1 | levels48, characters-levels, conversation-apothecary, localize-levels, conversation-merden, camera-modes (+9) |
| `dialogue_line::draw(int)` | 9214 | 0 | conversation-merden, gametarget-mouse, conversation-apothecary, levels48, ca_mesh-captures, inventory-shop |
| `dialogue_line::init(char const*, int, int, conversation_slot*)` | 30 | 0 | conversation-merden, conversation-apothecary, levels48, ca_mesh-captures, gametarget-mouse, inventory-shop |
| `dialogue_line::split_quotes(int*, int*, int*, char const*, int, bool)` | 13186 | 0 | conversation-merden, gametarget-mouse, levels48, conversation-apothecary, ca_mesh-captures, inventory-shop |
| `dialogue_screen_close()` | 6 | 0 | conversation-apothecary, ca_mesh-captures, conversation-merden, inventory-shop |
| `dialogue_screen_open(char const*)` | 10 | 0 | conversation-apothecary, conversation-merden, levels48, ca_mesh-captures, gametarget-mouse, inventory-shop |
| `dialogue_show_line(char const*, int, conversation_slot*)` | 20 | 0 | conversation-merden, conversation-apothecary, levels48, ca_mesh-captures, gametarget-mouse, inventory-shop |
| `dialogue_topic_box_add_kind3(conversation_topic*)` | 30 | 0 | conversation-merden, conversation-apothecary, gametarget-mouse, ca_mesh-captures, inventory-shop, levels48 |
| `dialogue_topic_box_reset()` | 30 | 0 | conversation-merden, conversation-apothecary, levels48, ca_mesh-captures, gametarget-mouse, inventory-shop |
| `dialogue_topic_entry::draw(int)` | 9146 | 0 | conversation-merden, gametarget-mouse, conversation-apothecary, levels48, ca_mesh-captures, inventory-shop |
| `dialogue_topic_entry::init(conversation_topic*, int, int)` | 30 | 0 | conversation-merden, conversation-apothecary, gametarget-mouse, ca_mesh-captures, inventory-shop, levels48 |
| `dialogue_topic_list::add(conversation_topic*, int)` | 30 | 0 | conversation-merden, conversation-apothecary, gametarget-mouse, ca_mesh-captures, inventory-shop, levels48 |
| `dialogue_topic_list::dialogue_topic_list()` | 108 | 1 | load/exit only |
| `dialogue_topic_list::draw()` | 4087 | 0 | conversation-merden, gametarget-mouse, conversation-apothecary, levels48, ca_mesh-captures, inventory-shop |
| `dialogue_topic_list::item_visible(int)` | 17301 | 0 | conversation-merden, gametarget-mouse, conversation-apothecary, levels48, ca_mesh-captures, inventory-shop |
| `dialogue_topic_list::item_y(int)` | 9135 | 0 | conversation-merden, gametarget-mouse, conversation-apothecary, levels48, ca_mesh-captures, inventory-shop |
| `dialogue_topic_list::layout()` | 30 | 0 | conversation-merden, conversation-apothecary, gametarget-mouse, ca_mesh-captures, inventory-shop, levels48 |
| `dialogue_topic_list::reset()` | 202 | 1 | levels48, conversation-merden, characters-levels, conversation-apothecary, localize-levels, ca_mesh-captures (+9) |
| `dialogue_box::alloc_label()` | 0 | 0 | **never** |
| `dialogue_box::free_label(char*)` | 0 | 0 | **never** |
| `dialogue_box::scroll_next_page()` | 0 | 0 | **never** |

## game/unnamed_dialogue_table_0x4feb50.cpp

24 functions: 23 reached in some run, 22 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `conversation_line::append_action(dialogue_action*)` | 2451 | 108 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console |
| `conversation_line::init(char const*, int, char const*)` | 10257 | 233 | levels48, characters-levels, localize-levels, camera-modes |
| `conversation_speaker::add_topic(conversation_topic*)` | 14343 | 343 | levels48, characters-levels, localize-levels, camera-modes |
| `conversation_speaker::find_topic(char const*)` | 31396 | 813 | levels48, characters-levels, localize-levels, camera-modes |
| `conversation_speaker::init(char const*)` | 4664 | 122 | levels48, characters-levels, localize-levels, camera-modes |
| `conversation_speaker::refresh_topic_flags()` | 10 | 0 | conversation-apothecary, conversation-merden, levels48, ca_mesh-captures, gametarget-mouse, inventory-shop |
| `conversation_topic::add_line(conversation_line*)` | 10257 | 233 | levels48, characters-levels, localize-levels, camera-modes |
| `conversation_topic::init(char const*, char const*)` | 14343 | 343 | levels48, characters-levels, localize-levels, camera-modes |
| `conversation_topic::push_add_initial_topic(conversation_topic_ref*)` | 592 | 30 | characters-levels, levels48, localize-levels, camera-modes |
| `conversation_topic::push_add_topic(conversation_topic_ref*)` | 4448 | 137 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load |
| `conversation_topic::push_hide_quest(conversation_quest_ref*)` | 230 | 14 | characters-levels, levels48, localize-levels, camera-modes |
| `conversation_topic::push_hide_topic(conversation_topic_ref*)` | 272 | 11 | levels48, characters-levels, localize-levels, camera-modes |
| `conversation_topic::push_remove_initial_topic(conversation_topic_ref*)` | 626 | 33 | levels48, characters-levels, localize-levels, camera-modes |
| `conversation_topic::push_remove_topic(conversation_topic_ref*)` | 304 | 72 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console |
| `conversation_topic::push_set_hail_topic(conversation_topic_ref*)` | 35 | 14 | levels48 |
| `conversation_topic::push_set_important(conversation_speaker_ref*)` | 6 | 3 | load/exit only |
| `conversation_topic::push_unhide_quest(conversation_quest_ref*)` | 300 | 15 | levels48, characters-levels, localize-levels, camera-modes |
| `conversation_topic::push_unhide_topic(conversation_topic_ref*)` | 225 | 15 | levels48, characters-levels, localize-levels |
| `conversation::parse_cflags(TextFile*)` | 880 | 26 | levels48, characters-levels, localize-levels, camera-modes |
| `conversation::parse_table(char const*)` | 104 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, writer-cutscene-load |
| `dialogue_accept_line_kind(TextFile*, int*)` | 20455 | 462 | levels48, characters-levels, localize-levels, camera-modes |
| `dialogue_accept_ref_kind(TextFile*, int*, bool*)` | 16355 | 452 | levels48, characters-levels, localize-levels, camera-modes |
| `dialogue_action::init(char const*, int, int, int)` | 2451 | 108 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console |
| `conversation_topic::push_clear_important(conversation_speaker_ref*)` | 0 | 0 | **never** |

## game/unnamed_icam_0x410760.cpp

3 functions: 3 reached in some run, 2 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `new_icam_find(void*, char const*)` | 6194 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `new_icam_get(void*, char const*, matrix*, vector3*)` | 6194 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `new_icam_load(void*, char const*)` | 324 | 3 | load/exit only |

## game/unnamed_interface_0x411270.cpp

69 functions: 52 reached in some run, 50 beyond load, 17 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ClearFrameFlag5bd504()` | 554 | 4 | levels48, characters-levels, cutscene-console, localize-levels, writer-cutscene-load, mainmenu-screen (+7) |
| `ClearFrameFlag5bd77c()` | 553 | 4 | levels48, characters-levels, cutscene-console, localize-levels, writer-cutscene-load, writer-help-state (+7) |
| `color_pulse_scale(float*, float*, float*, float)` | 39163 | 302 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, giant_salamanka-console, small_bosses-murod, phoenix-porter-console, combat-phoenix (+27) |
| `cutscene_begin_loading(int)` | 120 | 1 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, cutscene-console, evil_joseph-fight, khosani-lab, avoidance-console-v2 (+31) |
| `cutscene_draw_loading()` | 720 | 6 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, cutscene-console, evil_joseph-fight, khosani-lab, avoidance-console-v2 (+31) |
| `cutscene_loading_finish()` | 120 | 1 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, cutscene-console, evil_joseph-fight, khosani-lab, avoidance-console-v2 (+31) |
| `game_draw_leader_marker()` | 537968 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+100) |
| `hud_draw_chain_message()` | 3714 | 0 | characterinfo-chain |
| `hud_draw_message()` | 15349 | 0 | writer-late_bosses-titus-exitto, writer-pyrul_machival-machival-away, characterinfo-chain, writer-late_bosses-titus-level, writer-pyrul_machival-machival-fight, gametarget-lab-interact (+18) |
| `hud_show_chain_message(char const*)` | 26 | 0 | characterinfo-chain |
| `hud_show_message(char const*)` | 55403 | 404 | levels48, writer-late_bosses-titus-level, cutscene-console, writer-cutscene-load, writer-pyrul_machival-machival-away, gametarget-lab-interact (+21) |
| `interface_draw()` | 744368 | 1209 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `interface_frame(int)` | 744739 | 1209 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `interface_get_screen()` | 2304381 | 3104 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, serpent-porter-console (+100) |
| `interface_init_global()` | 108 | 1 | load/exit only |
| `interface_input_ready()` | 31280071 | 46718 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp, levels48 (+97) |
| `interface_load_all()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `interface_mouse_over_panel()` | 1907536 | 2328 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, evil_joseph-fight, writer-late_bosses-titus-exitto, levels48 (+100) |
| `interface_pulse_update(float)` | 744368 | 1209 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `interface_refresh_cur_screen()` | 585 | 5 | levels48, writer-statscreen, conversation-apothecary, ca_mesh-captures, inventory-shop, writer-late_bosses-titus-level (+12) |
| `interface_reset_state()` | 108 | 1 | load/exit only |
| `interface_screen_is_fullscreen()` | 5548824 | 7236 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, levels48, writer-late_bosses-titus-exitto, evil_joseph-fight (+100) |
| `interface_set_screen(int, void*)` | 331 | 2 | levels48, conversation-apothecary, writer-statscreen, ca_mesh-captures, characters-levels, inventory-shop (+14) |
| `interface_set_view_clip()` | 702351 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `interface_start_input_delay()` | 331 | 2 | levels48, conversation-apothecary, writer-statscreen, ca_mesh-captures, characters-levels, inventory-shop (+14) |
| `point_in_rect(int, int, int, int, int, int)` | 45099313 | 70701 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48, serpent-porter-console (+100) |
| `statscreen_clone_instance(int)` | 22 | 0 | writer-statscreen, ca_mesh-captures, conversation-apothecary, inventory-shop, items-shop-weapons, screens-journal |
| `statscreen_refresh_anim(Character*)` | 225 | 1 | levels48, writer-statscreen, conversation-apothecary, ca_mesh-captures, inventory-shop, characters-levels (+11) |
| `statscreen_restore_instance()` | 225 | 1 | levels48, writer-statscreen, conversation-apothecary, ca_mesh-captures, inventory-shop, characters-levels (+11) |
| `ui_3d_begin(vector3*)` | 7252 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `ui_3d_end()` | 7252 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `ui_apply_pulse_rgb(float*, float*, float*, float)` | 24310 | 134 | small_bosses-gsal-console, small_bosses-murod-stages, small_bosses-murod, tiger-hp, ai-console, undead-rider (+39) |
| `ui_bitmap_scaled(int, int, int, gr::Mode)` | 9774069 | 14891 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+100) |
| `ui_clear_pick_overrides()` | 371 | 4 | levels48, writer-late_bosses-titus-level, ai_think-cast-spell, gametarget-ground-point, writer-statscreen, combat-skills (+8) |
| `ui_draw_text_box(int, int, int, int)` | 9348 | 1124 | vecquat-worldmap, stealth-skills, screens-journal, levels48, ca_mesh-captures, inventory-shop |
| `ui_get_pick_screen_override(float*, float*)` | 1294 | 0 | gametarget-ground-point |
| `ui_get_pick_world_override(vector3*)` | 1294 | 0 | gametarget-ground-point |
| `ui_get_scale()` | 535796 | 798 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+99) |
| `ui_input_lock()` | 122 | 1 | cutscene-console, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2 (+31) |
| `ui_input_unlock()` | 112 | 0 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2, combat-phoenix (+53) |
| `ui_load_model_lights()` | 3 | 0 | ca_mesh-captures, inventory-shop, writer-statscreen |
| `ui_message_box_draw()` | 579985 | 1209 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, levels48, writer-late_bosses-titus-level, tiger-hp, phoenix-console (+102) |
| `ui_message_box_frame(int)` | 580330 | 1209 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, levels48, writer-late_bosses-titus-level, tiger-hp, phoenix-console (+102) |
| `ui_message_box_handle_click(int)` | 1196 | 0 | writer-avoidance-console, mainmenu-screen |
| `ui_message_box_hit_test()` | 1201 | 0 | writer-avoidance-console, mainmenu-screen |
| `ui_message_box_is_active()` | 2379102 | 3354 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, levels48, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `ui_message_box_show(char const*, char const*, int, int, int, char**, void (*)(int), int)` | 2 | 0 | mainmenu-screen, writer-avoidance-console |
| `ui_message_box_update_buttons()` | 5 | 0 | mainmenu-screen |
| `ui_model_lights_reset()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `ui_tooltip_draw()` | 579985 | 1209 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, levels48, writer-late_bosses-titus-level, tiger-hp, phoenix-console (+102) |
| `ui_tooltip_hide_on_mouse_activity(int)` | 744739 | 1209 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `ui_tooltip_set(int, int, int, int, char const*)` | 13 | 0 | screens-journal, ca_mesh-captures, inventory-shop, stealth-skills |
| `cmd_show_ui()` | 0 | 0 | **never** |
| `options_draw_version()` | 0 | 0 | **never** |
| `party_cycle(int)` | 0 | 0 | **never** |
| `party_find_next_member(bool)` | 0 | 0 | **never** |
| `party_find_prev_member(bool)` | 0 | 0 | **never** |
| `statscreen_set_reduced_textures(int)` | 0 | 0 | **never** |
| `statscreen_show_next_member(bool)` | 0 | 0 | **never** |
| `statscreen_show_prev_member(bool)` | 0 | 0 | **never** |
| `ui_choice_popup_draw()` | 0 | 0 | **never** |
| `ui_choice_popup_frame(int)` | 0 | 0 | **never** |
| `ui_choice_popup_handle_click(int)` | 0 | 0 | **never** |
| `ui_choice_popup_hit_test()` | 0 | 0 | **never** |
| `ui_choice_popup_is_active()` | 0 | 0 | **never** |
| `ui_choice_popup_show(char const*, int, int, int, char**, int, int, int)` | 0 | 0 | **never** |
| `ui_choice_popup_update_buttons()` | 0 | 0 | **never** |
| `ui_choice_popup_wait_release()` | 0 | 0 | **never** |
| `ui_draw_panel_frame(int, int, int, int)` | 0 | 0 | **never** |

## game/unnamed_item_info_popup_0x418580.cpp

23 functions: 2 reached in some run, 2 beyond load, 21 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `item_info_popup_is_active()` | 9792 | 0 | items-shop-weapons, ca_mesh-captures, inventory-shop, conversation-apothecary, writer-statscreen |
| `item_info_popup_load_bitmaps()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `item_info_popup_button_action(int)` | 0 | 0 | **never** |
| `item_info_popup_close()` | 0 | 0 | **never** |
| `item_info_popup_drag_scrollbar()` | 0 | 0 | **never** |
| `item_info_popup_draw_model()` | 0 | 0 | **never** |
| `item_info_popup_draw_scrollbar()` | 0 | 0 | **never** |
| `item_info_popup_draw_text()` | 0 | 0 | **never** |
| `item_info_popup_draw_title()` | 0 | 0 | **never** |
| `item_info_popup_frame(int)` | 0 | 0 | **never** |
| `item_info_popup_handle_click(int)` | 0 | 0 | **never** |
| `item_info_popup_open_item(item_info*)` | 0 | 0 | **never** |
| `item_info_popup_open_type(int)` | 0 | 0 | **never** |
| `item_info_popup_page_down()` | 0 | 0 | **never** |
| `item_info_popup_page_up()` | 0 | 0 | **never** |
| `item_info_popup_render()` | 0 | 0 | **never** |
| `item_info_popup_scroll_down()` | 0 | 0 | **never** |
| `item_info_popup_scroll_up()` | 0 | 0 | **never** |
| `item_info_popup_setup()` | 0 | 0 | **never** |
| `item_info_popup_update_buttons()` | 0 | 0 | **never** |
| `item_info_popup_update_scrollbar()` | 0 | 0 | **never** |
| `item_info_popup_view_begin()` | 0 | 0 | **never** |
| `item_info_popup_view_end()` | 0 | 0 | **never** |

## game/unnamed_worldmap_automap_0x42f1e0.cpp

35 functions: 20 reached in some run, 17 beyond load, 15 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `automap_clear_all()` | 108 | 1 | load/exit only |
| `automap_find_map_corners()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `automap_get_world_scale(float*, float*)` | 142 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, vecquat-worldmap (+3) |
| `automap_has_map_corners()` | 537972 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+100) |
| `automap_labels_clear()` | 135 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, vecquat-worldmap (+3) |
| `automap_labels_parse_table()` | 135 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, vecquat-worldmap (+3) |
| `automap_reveal_around_party()` | 537972 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+100) |
| `automap_reveal_cell(int, int, int, int, bool)` | 22465332 | 199712 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-luminar-console, lateboss-luminar (+77) |
| `automap_world_to_reveal_cell(int*, int*, float, float)` | 1231668 | 3104 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-luminar-console, lateboss-luminar (+77) |
| `pxo_login_reset()` | 108 | 1 | load/exit only |
| `worldmap_center_label(worldmap_location*, gr_vertex const*)` | 0 | 390 | load/exit only |
| `worldmap_draw_location(worldmap_location*)` | 7186 | 1124 | vecquat-worldmap |
| `worldmap_draw_locations()` | 3593 | 334 | vecquat-worldmap |
| `worldmap_frame(int)` | 3593 | 334 | vecquat-worldmap |
| `worldmap_init_locations()` | 1 | 1 | vecquat-worldmap |
| `worldmap_load_overlay()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `worldmap_marker_clamp_to_edge(worldmap_location*)` | 7186 | 734 | vecquat-worldmap |
| `worldmap_marker_place_on_edge(worldmap_location*)` | 7186 | 734 | vecquat-worldmap |
| `worldmap_marker_scale_for_distance(float)` | 7186 | 734 | vecquat-worldmap |
| `worldmap_marker_screen_angle(gr_vertex const*)` | 7186 | 734 | vecquat-worldmap |
| `automap_is_cell_revealed(int, int, int, int)` | 0 | 0 | **never** |
| `automap_label_alloc()` | 0 | 0 | **never** |
| `automap_label_delete(int)` | 0 | 0 | **never** |
| `automap_labels_reset_default()` | 0 | 0 | **never** |
| `automap_labels_save()` | 0 | 0 | **never** |
| `automap_layer_map_index(int)` | 0 | 0 | **never** |
| `automap_world_to_map(float*, float*, float, float)` | 0 | 0 | **never** |
| `cmd_save_map_labels()` | 0 | 0 | **never** |
| `pxo_login_step()` | 0 | 0 | **never** |
| `pxo_read_login()` | 0 | 0 | **never** |
| `state_credits_enter()` | 0 | 0 | **never** |
| `state_credits_frame()` | 0 | 0 | **never** |
| `state_debug_help_enter()` | 0 | 0 | **never** |
| `state7_frame()` | 0 | 0 | **never** |
| `state7_leave()` | 0 | 0 | **never** |

## vsdk/ui_container.cpp

10 functions: 1 reached in some run, 0 beyond load, 9 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ui_container::ui_container()` | 540 | 5 | load/exit only |
| `ui_container::create(ui_element*, int, int, int, int, int, int, bool)` | 0 | 0 | **never** |
| `ui_container::draw()` | 0 | 0 | **never** |
| `ui_container::dtor()` | 0 | 0 | **never** |
| `ui_container::get_mask_pixel(int, int)` | 0 | 0 | **never** |
| `ui_container::load_mask_bitmap(char const*)` | 0 | 0 | **never** |
| `ui_container::process(int)` | 0 | 0 | **never** |
| `ui_container::set_label(char const*)` | 0 | 0 | **never** |
| `ui_container::set_mask_bitmap(int, char const*)` | 0 | 0 | **never** |
| `ui_container::set_tooltip(char const*, int, int, int, int)` | 0 | 0 | **never** |

## vsdk/unnamed_checkbox_0x553ba0.cpp

13 functions: 1 reached in some run, 0 beyond load, 12 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ui_checkbox::ui_checkbox()` | 1296 | 12 | load/exit only |
| `cb_line(float, float, float, float)` | 0 | 0 | **never** |
| `ui_checkbox::create(ui_element*, int, int, int, int, char const*, int, int, int, bool, int, bool)` | 0 | 0 | **never** |
| `ui_checkbox::draw()` | 0 | 0 | **never** |
| `ui_checkbox::dtor()` | 0 | 0 | **never** |
| `ui_checkbox::is_checked()` | 0 | 0 | **never** |
| `ui_checkbox::is_selectable()` | 0 | 0 | **never** |
| `ui_checkbox::process(int)` | 0 | 0 | **never** |
| `ui_checkbox::set_checked(bool)` | 0 | 0 | **never** |
| `ui_checkbox::set_tooltip(char const*, int, int, int)` | 0 | 0 | **never** |
| `ui_checkbox::toggle()` | 0 | 0 | **never** |
| `ui_radio_button::create(ui_gadget*, int, int, int, int, char const*, int, int, int, int, bool)` | 0 | 0 | **never** |
| `ui_radio_button::process(int)` | 0 | 0 | **never** |

## vsdk/unnamed_gadget_0x52bfe0.cpp

48 functions: 27 reached in some run, 26 beyond load, 21 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ui_gadget::~ui_gadget()` | 15666 | 145 | writer-states-loadgame |
| `ui_gadget::clear_hotkeys()` | 11 | 0 | writer-states-loadgame |
| `ui_gadget::draw()` | 5910 | 0 | writer-states-loadgame |
| `ui_gadget::dtor()` | 11 | 0 | writer-states-loadgame |
| `ui_gadget::get_screen_x(int)` | 112290 | 0 | writer-states-loadgame |
| `ui_gadget::get_screen_y(int)` | 112290 | 0 | writer-states-loadgame |
| `ui_gadget::get_type()` | 4728 | 0 | writer-states-loadgame |
| `ui_gadget::get_window()` | 2 | 0 | writer-states-loadgame |
| `ui_gadget::has_hotkey(int)` | 5910 | 0 | writer-states-loadgame |
| `ui_gadget::hit_test(int, int)` | 26004 | 0 | writer-states-loadgame |
| `ui_gadget::init(ui_element*, int, int, int, int, int, int, bool)` | 11 | 0 | writer-states-loadgame |
| `ui_gadget::is_disabled()` | 122928 | 0 | writer-states-loadgame |
| `ui_gadget::is_hidden()` | 97866 | 0 | writer-states-loadgame |
| `ui_gadget::is_mouse_over()` | 7092 | 0 | writer-states-loadgame |
| `ui_gadget::is_owned()` | 11 | 0 | writer-states-loadgame |
| `ui_gadget::is_selected()` | 9456 | 0 | writer-states-loadgame |
| `ui_gadget::process(int)` | 3546 | 0 | writer-states-loadgame |
| `ui_gadget::send_event(int, int)` | 8278 | 0 | writer-states-loadgame |
| `ui_gadget::set_focus()` | 1 | 0 | writer-states-loadgame |
| `ui_gadget::set_parent(ui_gadget*)` | 17 | 0 | writer-states-loadgame |
| `ui_gadget::ui_gadget()` | 15666 | 145 | writer-states-loadgame |
| `ui_gadget::unlink()` | 17 | 0 | writer-states-loadgame |
| `ui_state_bitmap::~ui_state_bitmap()` | 29592 | 274 | load/exit only |
| `ui_state_bitmap::clear()` | 29618 | 274 | writer-states-loadgame |
| `ui_state_bitmap::draw(int, int, int, int, int, int)` | 8274 | 0 | writer-states-loadgame |
| `ui_state_bitmap::link(ui_state_bitmap*)` | 14916 | 138 | writer-states-loadgame |
| `ui_state_bitmap::ui_state_bitmap()` | 29612 | 274 | writer-states-loadgame |
| `ui_gadget::clear_focus()` | 0 | 0 | **never** |
| `ui_gadget::clear_hotspot()` | 0 | 0 | **never** |
| `ui_gadget::clear_window_refs()` | 0 | 0 | **never** |
| `ui_gadget::find_nearest_down(int, int)` | 0 | 0 | **never** |
| `ui_gadget::find_nearest_left(int, int)` | 0 | 0 | **never** |
| `ui_gadget::find_nearest_right(int, int)` | 0 | 0 | **never** |
| `ui_gadget::find_nearest_up(int, int)` | 0 | 0 | **never** |
| `ui_gadget::get_first_child()` | 0 | 0 | **never** |
| `ui_gadget::get_hotspot()` | 0 | 0 | **never** |
| `ui_gadget::get_mask_pixel(int, int)` | 0 | 0 | **never** |
| `ui_gadget::get_next_sibling()` | 0 | 0 | **never** |
| `ui_gadget::get_parent()` | 0 | 0 | **never** |
| `ui_gadget::identity(int)` | 0 | 0 | **never** |
| `ui_gadget::is_selectable()` | 0 | 0 | **never** |
| `ui_gadget::is_shown()` | 0 | 0 | **never** |
| `ui_gadget::set_disabled(bool)` | 0 | 0 | **never** |
| `ui_gadget::set_enabled(bool)` | 0 | 0 | **never** |
| `ui_gadget::set_hotkey(int, int)` | 0 | 0 | **never** |
| `ui_gadget::set_hotspot(int)` | 0 | 0 | **never** |
| `ui_state_bitmap::get_bitmap()` | 0 | 0 | **never** |
| `ui_state_bitmap::set(int)` | 0 | 0 | **never** |

## vsdk/unnamed_inputbox_0x5521a0.cpp

13 functions: 1 reached in some run, 0 beyond load, 12 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ui_inputbox::ui_inputbox()` | 3132 | 29 | load/exit only |
| `ui_inputbox::create(ui_element*, int, int, int, int, int, int, bool)` | 0 | 0 | **never** |
| `ui_inputbox::draw()` | 0 | 0 | **never** |
| `ui_inputbox::dtor()` | 0 | 0 | **never** |
| `ui_inputbox::get_text()` | 0 | 0 | **never** |
| `ui_inputbox::is_char_allowed(char)` | 0 | 0 | **never** |
| `ui_inputbox::is_selectable()` | 0 | 0 | **never** |
| `ui_inputbox::numpad_to_ascii(int)` | 0 | 0 | **never** |
| `ui_inputbox::process(int)` | 0 | 0 | **never** |
| `ui_inputbox::set_invalid_chars(char const*)` | 0 | 0 | **never** |
| `ui_inputbox::set_text(char const*)` | 0 | 0 | **never** |
| `ui_inputbox::set_tooltip(char const*, int, int, int)` | 0 | 0 | **never** |
| `ui_inputbox::set_valid_chars(char const*)` | 0 | 0 | **never** |

## vsdk/unnamed_listbox_0x52ca60.cpp

70 functions: 34 reached in some run, 33 beyond load, 36 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `listbox_delete_entry(ui_listbox_entry*, bool)` | 4 | 0 | writer-states-loadgame |
| `ui_listbox_entry::~ui_listbox_entry()` | 1569 | 14 | writer-states-loadgame |
| `ui_listbox_entry::ui_listbox_entry()` | 1569 | 14 | writer-states-loadgame |
| `ui_listbox_entry::wrap_text(int, int, int (*)(int, int))` | 28185 | 0 | writer-states-loadgame |
| `ui_listbox_text_entry::set_text(char const*)` | 57 | 0 | writer-states-loadgame |
| `ui_listbox_text_entry::ui_listbox_text_entry()` | 57 | 0 | writer-states-loadgame |
| `ui_listbox::add_entry(char const*, int, int, int, int)` | 57 | 0 | writer-states-loadgame |
| `ui_listbox::clear()` | 3 | 0 | writer-states-loadgame |
| `ui_listbox::create(ui_element*, int, int, int, int, int, int, int, int, bool)` | 2 | 0 | writer-states-loadgame |
| `ui_listbox::draw()` | 2364 | 0 | writer-states-loadgame |
| `ui_listbox::dtor()` | 2 | 0 | writer-states-loadgame |
| `ui_listbox::entry_at(int, int, bool)` | 1 | 0 | writer-states-loadgame |
| `ui_listbox::find_by_text(char const*)` | 4 | 0 | writer-states-loadgame |
| `ui_listbox::get_content_height()` | 62 | 0 | writer-states-loadgame |
| `ui_listbox::get_selected()` | 3 | 0 | writer-states-loadgame |
| `ui_listbox::get_view_height()` | 95276 | 0 | writer-states-loadgame |
| `ui_listbox::get_view_width()` | 6 | 0 | writer-states-loadgame |
| `ui_listbox::is_entry_fully_visible(ui_listbox_entry*)` | 6 | 0 | writer-states-loadgame |
| `ui_listbox::is_entry_visible(ui_listbox_entry*)` | 62406 | 0 | writer-states-loadgame |
| `ui_listbox::layout_entry(ui_listbox_entry*, int)` | 28185 | 0 | writer-states-loadgame |
| `ui_listbox::process(int)` | 2364 | 0 | writer-states-loadgame |
| `ui_listbox::recalc_content_size()` | 57 | 0 | writer-states-loadgame |
| `ui_listbox::relayout_dirty()` | 4728 | 0 | writer-states-loadgame |
| `ui_listbox::select_by_text(char const*, bool)` | 3 | 0 | writer-states-loadgame |
| `ui_listbox::select_entry(ui_listbox_entry*, bool)` | 3 | 0 | writer-states-loadgame |
| `ui_listbox::select_next()` | 2 | 0 | writer-states-loadgame |
| `ui_listbox::select_prev()` | 1 | 0 | writer-states-loadgame |
| `ui_listbox::set_hscroll(int)` | 3 | 0 | writer-states-loadgame |
| `ui_listbox::set_vscroll(int, bool)` | 3 | 0 | writer-states-loadgame |
| `ui_listbox::snap_scroll_top(int)` | 3 | 0 | writer-states-loadgame |
| `ui_listbox::sync_scrollbars()` | 2364 | 0 | writer-states-loadgame |
| `ui_listbox::ui_listbox()` | 1512 | 14 | load/exit only |
| `ui_listbox::update_hscrollbar()` | 60 | 0 | writer-states-loadgame |
| `ui_listbox::update_vscrollbar()` | 60 | 0 | writer-states-loadgame |
| `ui_listbox_entry::line_at_y_or_none(int)` | 0 | 0 | **never** |
| `ui_listbox_entry::line_at_y_with_spacing(int)` | 0 | 0 | **never** |
| `ui_listbox_entry::line_at_y(int)` | 0 | 0 | **never** |
| `ui_listbox_entry::line_bottom(int)` | 0 | 0 | **never** |
| `ui_listbox_entry::line_top(int)` | 0 | 0 | **never** |
| `ui_listbox_entry::set_font(int)` | 0 | 0 | **never** |
| `ui_listbox_entry::set_indent(int)` | 0 | 0 | **never** |
| `ui_listbox_entry::set_line_spacing(int)` | 0 | 0 | **never** |
| `ui_listbox_entry::set_text(char const*)` | 0 | 0 | **never** |
| `ui_listbox_entry::set_wrap_indent(int)` | 0 | 0 | **never** |
| `ui_listbox::clear_selection()` | 0 | 0 | **never** |
| `ui_listbox::entry_above(int)` | 0 | 0 | **never** |
| `ui_listbox::entry_at_y(int)` | 0 | 0 | **never** |
| `ui_listbox::get_content_width()` | 0 | 0 | **never** |
| `ui_listbox::get_hscroll_fraction()` | 0 | 0 | **never** |
| `ui_listbox::get_vscroll_fraction()` | 0 | 0 | **never** |
| `ui_listbox::is_empty()` | 0 | 0 | **never** |
| `ui_listbox::is_entry_bottom_visible(ui_listbox_entry*)` | 0 | 0 | **never** |
| `ui_listbox::remove_by_text(char const*)` | 0 | 0 | **never** |
| `ui_listbox::remove_entry(ui_listbox_entry*)` | 0 | 0 | **never** |
| `ui_listbox::scroll_left()` | 0 | 0 | **never** |
| `ui_listbox::scroll_line_down()` | 0 | 0 | **never** |
| `ui_listbox::scroll_line_up()` | 0 | 0 | **never** |
| `ui_listbox::scroll_page_down()` | 0 | 0 | **never** |
| `ui_listbox::scroll_page_left()` | 0 | 0 | **never** |
| `ui_listbox::scroll_page_right()` | 0 | 0 | **never** |
| `ui_listbox::scroll_page_up()` | 0 | 0 | **never** |
| `ui_listbox::scroll_right()` | 0 | 0 | **never** |
| `ui_listbox::select_by_data(int, bool)` | 0 | 0 | **never** |
| `ui_listbox::select_page_down()` | 0 | 0 | **never** |
| `ui_listbox::select_page_up()` | 0 | 0 | **never** |
| `ui_listbox::set_hscroll_fraction(float, bool)` | 0 | 0 | **never** |
| `ui_listbox::set_sorted(bool)` | 0 | 0 | **never** |
| `ui_listbox::set_tooltip(char const*, int, int, int)` | 0 | 0 | **never** |
| `ui_listbox::set_vscroll_fraction(float, bool)` | 0 | 0 | **never** |
| `ui_listbox::snap_scroll_bottom(int)` | 0 | 0 | **never** |

## vsdk/unnamed_progress_0x503dd0.cpp

2 functions: 2 reached in some run, 2 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `progress_set_callback(void (*)(int, int), int, bool)` | 344 | 2 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `progress_update(int)` | 935510 | 9924 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, characterinfo-chains-console (+10) |

## vsdk/unnamed_ui_button_0x526940.cpp

24 functions: 9 reached in some run, 9 beyond load, 15 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ui_button::create(ui_element*, int, int, int, int, int, int, bool)` | 6 | 0 | writer-states-loadgame |
| `ui_button::draw_arrow()` | 4728 | 0 | writer-states-loadgame |
| `ui_button::draw()` | 7092 | 0 | writer-states-loadgame |
| `ui_button::dtor()` | 6 | 0 | writer-states-loadgame |
| `ui_button::is_pressed()` | 7092 | 0 | writer-states-loadgame |
| `ui_button::process(int)` | 4728 | 0 | writer-states-loadgame |
| `ui_button::set_text(char const*)` | 2 | 0 | writer-states-loadgame |
| `ui_button::ui_button()` | 4972 | 46 | writer-states-loadgame |
| `ui_button::was_clicked()` | 7092 | 0 | writer-states-loadgame |
| `ui_button::can_accept_drop()` | 0 | 0 | **never** |
| `ui_button::create_in_parent(ui_gadget*, int, int, int, int, int, int, bool)` | 0 | 0 | **never** |
| `ui_button::fire_click(int)` | 0 | 0 | **never** |
| `ui_button::get_drag_origin(int*, int*)` | 0 | 0 | **never** |
| `ui_button::get_flags()` | 0 | 0 | **never** |
| `ui_button::get_text()` | 0 | 0 | **never** |
| `ui_button::is_latched()` | 0 | 0 | **never** |
| `ui_button::is_selectable()` | 0 | 0 | **never** |
| `ui_button::press()` | 0 | 0 | **never** |
| `ui_button::set_latched(bool)` | 0 | 0 | **never** |
| `ui_button::set_repeats(bool)` | 0 | 0 | **never** |
| `ui_button::set_tooltip(char const*, int, int, int)` | 0 | 0 | **never** |
| `ui_button::toggle_latched()` | 0 | 0 | **never** |
| `ui_button::was_double_clicked()` | 0 | 0 | **never** |
| `ui_button::was_left_clicked()` | 0 | 0 | **never** |

## vsdk/unnamed_ui_element_0x542cd0.cpp

16 functions: 11 reached in some run, 11 beyond load, 5 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ui_element::~ui_element()` | 17502 | 162 | writer-states-loadgame |
| `ui_element::dtor()` | 19350 | 179 | writer-states-loadgame |
| `ui_element::get_kind()` | 1182 | 0 | writer-states-loadgame |
| `ui_element::get_position(int*, int*)` | 1182 | 0 | writer-states-loadgame |
| `ui_element::get_size(int*, int*)` | 1184 | 0 | writer-states-loadgame |
| `ui_element::init(int, int, int, int, int, int)` | 12 | 0 | writer-states-loadgame |
| `ui_element::is_disabled()` | 251766 | 0 | writer-states-loadgame |
| `ui_element::is_hidden()` | 192186 | 0 | writer-states-loadgame |
| `ui_element::set_hidden(bool)` | 2364 | 0 | writer-states-loadgame |
| `ui_element::set_visible(bool)` | 2364 | 0 | writer-states-loadgame |
| `ui_element::ui_element()` | 17502 | 162 | writer-states-loadgame |
| `ui_element::is_shown()` | 0 | 0 | **never** |
| `ui_element::set_disabled(bool)` | 0 | 0 | **never** |
| `ui_element::set_enabled(bool)` | 0 | 0 | **never** |
| `ui_element::set_position(int, int)` | 0 | 0 | **never** |
| `ui_element::set_size(int, int)` | 0 | 0 | **never** |

## vsdk/unnamed_ui_manager_0x52f570.cpp

12 functions: 5 reached in some run, 4 beyond load, 7 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `atexit_nop_52f710()` | 108 | 1 | load/exit only |
| `ui_draw(void (*)())` | 1182 | 0 | writer-states-loadgame |
| `ui_init()` | 2838 | 1 | writer-states-loadgame, writer-help-state |
| `ui_process(int, bool)` | 1547 | 0 | writer-states-loadgame, writer-help-state |
| `ui_window::get_mask_data()` | 1182 | 0 | writer-states-loadgame |
| `ui_container::get_mask_buffer()` | 0 | 0 | **never** |
| `ui_destroy_all_windows()` | 0 | 0 | **never** |
| `ui_find_gadget_by_name(char const*)` | 0 | 0 | **never** |
| `ui_get_top_modal_window()` | 0 | 0 | **never** |
| `ui_play_sound(int)` | 0 | 0 | **never** |
| `ui_pop_group()` | 0 | 0 | **never** |
| `ui_push_group()` | 0 | 0 | **never** |

## vsdk/unnamed_ui_slider_0x55e040.cpp

26 functions: 17 reached in some run, 17 beyond load, 9 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ui_draw_bevel(int, int, int, int, Color*, Color*, int, int)` | 10638 | 0 | writer-states-loadgame |
| `ui_draw_raised(int, int, int, int, Color*, int)` | 1182 | 0 | writer-states-loadgame |
| `ui_gadget::draw_raised(Color*, int)` | 7092 | 0 | writer-states-loadgame |
| `ui_gadget::draw_sunken(Color*, int)` | 2364 | 0 | writer-states-loadgame |
| `ui_slider_base::create(ui_element*, int, int, int, int, bool, int, int, int, int, bool)` | 2 | 0 | writer-states-loadgame |
| `ui_slider_base::draw()` | 2364 | 0 | writer-states-loadgame |
| `ui_slider_base::get_marker_rect(int*, int*, int*, int*)` | 3546 | 0 | writer-states-loadgame |
| `ui_slider_base::get_pos()` | 2364 | 0 | writer-states-loadgame |
| `ui_slider_base::process(int)` | 2364 | 0 | writer-states-loadgame |
| `ui_slider_base::set_marker_size(int)` | 62 | 0 | writer-states-loadgame |
| `ui_slider_base::set_page_size(int)` | 2 | 0 | writer-states-loadgame |
| `ui_slider_base::set_pos(int)` | 3 | 0 | writer-states-loadgame |
| `ui_slider_base::ui_slider_base()` | 2 | 0 | writer-states-loadgame |
| `ui_slider::create_scrollbar(ui_gadget*, bool, int, int, int, bool)` | 2 | 0 | writer-states-loadgame |
| `ui_slider::set_range(int)` | 60 | 0 | writer-states-loadgame |
| `ui_slider::update_marker()` | 62 | 0 | writer-states-loadgame |
| `ui_tooltip::~ui_tooltip()` | 17502 | 162 | writer-states-loadgame |
| `ui_draw_sunken(int, int, int, int, Color*, int)` | 0 | 0 | **never** |
| `ui_gadget::draw_bevel(Color*, Color*, int, int)` | 0 | 0 | **never** |
| `ui_gadget::fill_inset(Color, int)` | 0 | 0 | **never** |
| `ui_slider_base::get_count()` | 0 | 0 | **never** |
| `ui_slider_base::set_count(int)` | 0 | 0 | **never** |
| `ui_slider_base::set_tooltip(char const*, int, int, int)` | 0 | 0 | **never** |
| `ui_slider::get_range()` | 0 | 0 | **never** |
| `ui_slider::set_visible_count(int)` | 0 | 0 | **never** |
| `ui_tooltip::draw()` | 0 | 0 | **never** |

## vsdk/unnamed_ui_static_0x527e20.cpp

10 functions: 5 reached in some run, 4 beyond load, 5 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ui_static::create(ui_element*, int, int, int, int, int, bool)` | 1 | 0 | writer-states-loadgame |
| `ui_static::draw()` | 1182 | 0 | writer-states-loadgame |
| `ui_static::dtor()` | 1 | 0 | writer-states-loadgame |
| `ui_static::process(int)` | 1182 | 0 | writer-states-loadgame |
| `ui_static::ui_static()` | 2376 | 22 | load/exit only |
| `ui_static::get_text()` | 0 | 0 | **never** |
| `ui_static::set_justification(int, int)` | 0 | 0 | **never** |
| `ui_static::set_text_offset(int, int)` | 0 | 0 | **never** |
| `ui_static::set_text(char const*)` | 0 | 0 | **never** |
| `ui_static::set_tooltip(char const*, int, int, int)` | 0 | 0 | **never** |

## vsdk/window.cpp

40 functions: 14 reached in some run, 12 beyond load, 26 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ui_window::~ui_window()` | 1836 | 17 | load/exit only |
| `ui_window::clear_bitmaps()` | 1837 | 17 | writer-states-loadgame |
| `ui_window::contains_point(int, int)` | 2364 | 0 | writer-states-loadgame |
| `ui_window::draw()` | 1182 | 0 | writer-states-loadgame |
| `ui_window::dtor()` | 1837 | 17 | writer-states-loadgame |
| `ui_window::gadget_at(int, int)` | 2364 | 0 | writer-states-loadgame |
| `ui_window::get_mask_pixel(int, int)` | 1182 | 0 | writer-states-loadgame |
| `ui_window::handle_arrow_key(int)` | 1182 | 0 | writer-states-loadgame |
| `ui_window::init(int, int, int, int, int, int)` | 1 | 0 | writer-states-loadgame |
| `ui_window::is_disabled()` | 128838 | 0 | writer-states-loadgame |
| `ui_window::is_hidden()` | 99048 | 0 | writer-states-loadgame |
| `ui_window::process(int)` | 1182 | 0 | writer-states-loadgame |
| `ui_window::send_event(int, int)` | 8275 | 0 | writer-states-loadgame |
| `ui_window::ui_window()` | 1836 | 17 | load/exit only |
| `ui_stub_ret_52afe0()` | 0 | 0 | **never** |
| `ui_window::find_gadget_by_id(int)` | 0 | 0 | **never** |
| `ui_window::find_gadget_by_name(char const*)` | 0 | 0 | **never** |
| `ui_window::get_flags()` | 0 | 0 | **never** |
| `ui_window::get_mouse_over_gadget()` | 0 | 0 | **never** |
| `ui_window::get_selected_gadget()` | 0 | 0 | **never** |
| `ui_window::is_shown()` | 0 | 0 | **never** |
| `ui_window::load_background_bitmap(char const*)` | 0 | 0 | **never** |
| `ui_window::load_mask_bitmap(char const*)` | 0 | 0 | **never** |
| `ui_window::load_table(char const*, int)` | 0 | 0 | **never** |
| `ui_window::nav_down(int, int)` | 0 | 0 | **never** |
| `ui_window::nav_left(int, int)` | 0 | 0 | **never** |
| `ui_window::nav_right(int, int)` | 0 | 0 | **never** |
| `ui_window::nav_up(int, int)` | 0 | 0 | **never** |
| `ui_window::parse_button(TextFile*, ui_element*)` | 0 | 0 | **never** |
| `ui_window::parse_checkbox(TextFile*, ui_element*)` | 0 | 0 | **never** |
| `ui_window::parse_container(TextFile*, ui_element*)` | 0 | 0 | **never** |
| `ui_window::parse_hotkey(TextFile*)` | 0 | 0 | **never** |
| `ui_window::parse_inputbox(TextFile*, ui_element*)` | 0 | 0 | **never** |
| `ui_window::parse_listbox(TextFile*, ui_element*)` | 0 | 0 | **never** |
| `ui_window::parse_radio_button(TextFile*, ui_element*)` | 0 | 0 | **never** |
| `ui_window::parse_slider(TextFile*, ui_element*)` | 0 | 0 | **never** |
| `ui_window::parse_static(TextFile*, ui_element*)` | 0 | 0 | **never** |
| `ui_window::set_background_bitmap(int, char const*)` | 0 | 0 | **never** |
| `ui_window::set_mask_bitmap(int, char const*)` | 0 | 0 | **never** |
| `ui_window::set_tooltip(char const*, int, int, int, int)` | 0 | 0 | **never** |

# Rendering

| Unit | Functions | Reached | Beyond load | Never |
|---|---|---|---|---|
| game/levelrender.cpp | 13 | 8 | 8 | 5 |
| game/s3d.cpp | 35 | 27 | 27 | 8 |
| game/unnamed_alt_textures_0x4aac10.cpp | 4 | 4 | 0 | 0 |
| game/unnamed_decals_0x4bbe80.cpp | 15 | 14 | 13 | 1 |
| game/unnamed_frame_0x4323e0.cpp | 22 | 13 | 12 | 9 |
| game/unnamed_lamp_glow_0x4c0a40.cpp | 7 | 6 | 6 | 1 |
| game/unnamed_projectors_0x4c0250.cpp | 11 | 11 | 9 | 0 |
| game/unnamed_render_scene_0x481680.cpp | 77 | 64 | 63 | 13 |
| game/unnamed_shadow_table_0x487440.cpp | 7 | 7 | 6 | 0 |
| game/unnamed_shadows_0x4a37d0.cpp | 15 | 12 | 11 | 3 |
| game/unnamed_snow_0x4946a0.cpp | 12 | 10 | 10 | 2 |
| vsdk/bmpman.cpp | 57 | 40 | 37 | 17 |
| vsdk/gr_font.cpp | 17 | 15 | 11 | 2 |
| vsdk/gr_opengl.cpp | 54 | 37 | 28 | 17 |
| vsdk/gr.cpp | 61 | 40 | 36 | 21 |
| vsdk/targautils.cpp | 21 | 5 | 4 | 16 |
| vsdk/unnamed_attached_lights_0x51fb10.cpp | 11 | 10 | 8 | 1 |
| vsdk/unnamed_ca_render_0x520420.cpp | 1 | 1 | 1 | 0 |
| vsdk/unnamed_clip_0x5590b0.cpp | 17 | 9 | 9 | 8 |
| vsdk/unnamed_gr_3d_0x50d9b0.cpp | 39 | 24 | 24 | 15 |
| vsdk/unnamed_gr_line_0x53e520.cpp | 19 | 10 | 9 | 9 |
| vsdk/unnamed_gr_poly_0x5450c0.cpp | 24 | 24 | 23 | 0 |
| vsdk/unnamed_jpeg_write_0x5565e0.cpp | 1 | 0 | 0 | 1 |
| vsdk/unnamed_lights_0x51e070.cpp | 41 | 20 | 20 | 21 |
| vsdk/unnamed_poly_clip_0x5519c0.cpp | 8 | 4 | 4 | 4 |
| vsdk/unnamed_poly_split_0x55f110.cpp | 5 | 0 | 0 | 5 |
| vsdk/unnamed_vfx_channel_0x55b440.cpp | 19 | 17 | 17 | 2 |
| vsdk/unnamed_vfx_dummy_0x55fc70.cpp | 3 | 3 | 3 | 0 |
| vsdk/unnamed_vfx_material_0x564d70.cpp | 18 | 12 | 12 | 6 |

## game/levelrender.cpp

13 functions: 8 reached in some run, 8 beyond load, 5 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `level_lights_setup()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `levelrender_create_vertex_buffer()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `levelrender_depth(float)` | 1327220772 | 2059871 | phoenix-stages, combat-phoenix, phoenix-console, phoenix-porter-stages, phoenix-porter-console, levels48 (+97) |
| `levelrender_draw_list_opengl_gl(lobj*, int, unsigned int, attached_light**)` | 40257830 | 72834 | late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar, ai_combat-luminar-grab, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+92) |
| `levelrender_face_vertex_colors(lobj*, s3d_face*, int, float*, unsigned char*, vector3*, int*, vector3*, int)` | 149486650 | 178958 | phoenix-stages, late_bosses-luminar-fight, phoenix-console, phoenix-porter-stages, serpent-console, combat-phoenix (+98) |
| `levelrender_free_d3d_vertex_buffer()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `levelrender_sum_point_lights(vector3*, vector3 const*, vector3 const*, int, gr_light**)` | 196340832 | 872508 | khosani-lab, writer-pyrul_machival-pyrul-range, small_bosses-gsal-console, giant_salamanka-console, lateboss-pyrul, late_bosses-luminar-fight (+58) |
| `levelrender_wave_lobj(lobj*, vector3*)` | 1948 | 28 | writer-tour-wolong2, levels48 |
| `cmd_small_mesh_threshold()` | 0 | 0 | **never** |
| `cmd_space_mult()` | 0 | 0 | **never** |
| `cmd_time_mult()` | 0 | 0 | **never** |
| `levelrender_draw_list_d3d(lobj*, int, unsigned int, attached_light**)` | 0 | 0 | **never** |
| `levelrender_draw_list_glide(lobj*, int, unsigned int, attached_light**)` | 0 | 0 | **never** |

## game/s3d.cpp

35 functions: 27 reached in some run, 27 beyond load, 8 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `level_free_s3d(s3d_level*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_load_s3d(char const*, s3d_level*, int)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_page_in_textures()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `s3d_alloc_level_arrays(s3d_level*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `s3d_door_clear3(float*)` | 1157 | 81 | levels48, writer-cutscene-load, characters-levels, localize-levels |
| `s3d_level_clear(s3d_level*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `s3d_load_lightmap(s3d_level*, File*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `s3d_load_textures(s3d_level*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `s3d_mark_alpha_meshes(s3d_level*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `s3d_read_box(File*, s3d_box*)` | 1904683 | 24926 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, writer-late_bosses-titus-exitto (+2) |
| `s3d_read_boxes(File*, s3d_box*, unsigned int)` | 73805 | 1823 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap |
| `s3d_read_door(s3d_level*, File*, door_info*)` | 1157 | 81 | levels48, writer-cutscene-load, characters-levels, localize-levels |
| `s3d_read_face(File*, s3d_face*)` | 3053119 | 55411 | levels48, characters-levels, localize-levels, vecquat-worldmap, camera-modes, writer-cutscene-load (+2) |
| `s3d_read_faces(File*, s3d_face*, int)` | 58174 | 856 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, characterinfo-chains-console (+1) |
| `s3d_read_geometry(s3d_level*, s3d_geometry*, File*)` | 58174 | 856 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, characterinfo-chains-console (+1) |
| `s3d_read_header(s3d_level*, File*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `s3d_read_light(s3d_light*, File*)` | 9002 | 325 | levels48, writer-cutscene-load, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, characterinfo-chains-console, characters-levels (+2) |
| `s3d_read_mesh_ref(File*, lobj*, lobj_face*)` | 11506428 | 136805 | levels48, characters-levels, localize-levels, cutscene-console, camera-modes, vecquat-worldmap (+2) |
| `s3d_read_mesh_refs(File*, lobj*, lobj_face*, unsigned int)` | 325342 | 5641 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap |
| `s3d_read_meshes(s3d_level*, lobj*, File*)` | 325342 | 5641 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap |
| `s3d_read_named_path(s3d_level*, s3d_named_path*, File*)` | 1668 | 57 | levels48, characters-levels, writer-cutscene-load, localize-levels, camera-modes, cutscene-console (+1) |
| `s3d_read_navpoint(s3d_level*, s3d_navpoint*, File*)` | 2823 | 51 | levels48, characters-levels, localize-levels, cutscene-console, vecquat-worldmap, camera-modes (+1) |
| `s3d_read_texture_names(s3d_level*, File*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `s3d_read_textured_record(File*, s3d_textured_record*)` | 6 | 1 | levels48 |
| `s3d_read_textured_records(File*, s3d_textured_record*, unsigned int)` | 6 | 1 | levels48 |
| `s3d_read_vertex_set(s3d_level*, s3d_vertex_set*, File*)` | 24124 | 564 | levels48, characters-levels, cutscene-console, localize-levels |
| `s3d_read_vis_set(s3d_level*, s3d_vis_set*, File*)` | 9531 | 244 | levels48, characters-levels, localize-levels, writer-cutscene-load, camera-modes, writer-late_bosses-titus-exitto (+3) |
| `ccmd_lmap_off_handler()` | 0 | 0 | **never** |
| `ccmd_lmap_reset_handler()` | 0 | 0 | **never** |
| `cmd_load_lightmaps()` | 0 | 0 | **never** |
| `cmd_p3d_files()` | 0 | 0 | **never** |
| `cmd_test_meshes_on_load()` | 0 | 0 | **never** |
| `lmap_off_all()` | 0 | 0 | **never** |
| `lmap_reset_all()` | 0 | 0 | **never** |
| `s3d_read_color_record(File*, s3d_color_record*)` | 0 | 0 | **never** |

## game/unnamed_alt_textures_0x4aac10.cpp

4 functions: 4 reached in some run, 0 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `alt_textures_find_entry(char const*, char const*)` | 6804 | 63 | load/exit only |
| `alt_textures_find(char const*, int*)` | 17280 | 160 | load/exit only |
| `alt_textures_free()` | 108 | 1 | load/exit only |
| `alt_textures_parse_table()` | 108 | 1 | load/exit only |

## game/unnamed_decals_0x4bbe80.cpp

15 functions: 14 reached in some run, 13 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `decal_build_clip_planes(decal_record*, vector3 const*, vector3 const*, vector3 const*)` | 546078 | 780 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+100) |
| `decal_place(int, vector3 const*, vector3 const*, vector3 const*, int, bool, int, float)` | 546078 | 780 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+100) |
| `decal_record::decal_record()` | 3456 | 32 | load/exit only |
| `decal_record::set_frame(plane const&)` | 546078 | 780 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+100) |
| `decal_record::set_u_axis(float)` | 546078 | 780 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+100) |
| `decal_record::set_v_axis(float)` | 546078 | 780 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+100) |
| `decal_recycle(decal_record*, decal_node*)` | 5392 | 0 | items-shop-weapons, ca_mesh-captures, inventory-shop, writer-statscreen, conversation-apothecary, screens-journal |
| `decals_collect_for_lobj(lobj*, projector_record**, int*)` | 3868123 | 5539 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, late_bosses-luminar-fight, tiger-hp, small_bosses-murod-stages, tiger-console (+99) |
| `decals_draw_for_lobj(int, vector3 const*)` | 1670476 | 2810 | tiger-hp, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, tiger-console, writer-pyrul_machival-pyrul-range, small_bosses-gsal-console (+99) |
| `decals_recycle_unused()` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `decals_reset()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `s3d_geom_block::clear()` | 58174 | 856 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, characterinfo-chains-console (+1) |
| `s3d_geom_block::read(File*)` | 58174 | 856 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, characterinfo-chains-console (+1) |
| `s3d_geom_block::s3d_geom_block()` | 58174 | 856 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, characterinfo-chains-console (+1) |
| `s3d_geom_block::~s3d_geom_block()` | 0 | 0 | **never** |

## game/unnamed_frame_0x4323e0.cpp

22 functions: 13 reached in some run, 12 beyond load, 9 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `cursor_draw(int, int)` | 581168 | 1209 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, levels48, writer-late_bosses-titus-level, tiger-hp, phoenix-console (+102) |
| `cursor_set_type(int)` | 702634 | 778 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `draw_loading_icon()` | 116 | 1 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2, combat-phoenix (+29) |
| `FrameEnd()` | 746178 | 1211 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `game_is_paused()` | 3906575 | 3882 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-pyrul_machival-pyrul-range, phoenix-console, writer-late_bosses-titus-level (+100) |
| `game_pause_count_dec()` | 192 | 1 | levels48, writer-statscreen, characters-levels, conversation-apothecary, localize-levels, ca_mesh-captures (+13) |
| `game_pause_count_inc()` | 300 | 2 | levels48, writer-statscreen, characters-levels, conversation-apothecary, localize-levels, ca_mesh-captures (+13) |
| `game_pause(int, int)` | 19 | 0 | writer-statscreen, conversation-apothecary, ca_mesh-captures, inventory-shop, gametarget-bag, items-shop-weapons (+3) |
| `game_unpause()` | 128 | 1 | writer-statscreen, conversation-apothecary, ca_mesh-captures, inventory-shop, writer-avoidance-console, gametarget-bag (+3) |
| `gameplay_load_cursors()` | 108 | 1 | load/exit only |
| `input_flush()` | 284 | 2 | levels48, characters-levels, localize-levels, cutscene-console, writer-cutscene-load, camera-modes (+6) |
| `PollInputEvents()` | 746286 | 1209 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `ui_poll_and_process(void (*)(int), bool)` | 361 | 0 | writer-help-state |
| `cmd_gr_info()` | 0 | 0 | **never** |
| `cmd_net_stats()` | 0 | 0 | **never** |
| `cmd_show_framerate()` | 0 | 0 | **never** |
| `cmd_show_hud_info()` | 0 | 0 | **never** |
| `cmd_targa()` | 0 | 0 | **never** |
| `screenshot_debug_hook(char const*)` | 0 | 0 | **never** |
| `screenshot_save()` | 0 | 0 | **never** |
| `script_disable_player_input()` | 0 | 0 | **never** |
| `script_enable_player_input()` | 0 | 0 | **never** |

## game/unnamed_lamp_glow_0x4c0a40.cpp

7 functions: 6 reached in some run, 6 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `lamp_glow_add(vector3 const*, float)` | 3525 | 266 | levels48, characters-levels, localize-levels, camera-modes |
| `lamp_glow_draw(int)` | 200207 | 2625 | writer-avoidance-axis-age, writer-cutscene-play, writer-avoidance-axis-v2, late_bosses-urath-console, tiger-hp, tiger-console (+16) |
| `lamp_glow_fade_in(int, float)` | 143416 | 1821 | writer-avoidance-axis-age, tiger-hp, tiger-console, writer-avoidance-axis-v2, writer-pyrul_machival-machival-away, late_bosses-urath-console (+15) |
| `lamp_glow_fade_out(int, float)` | 326251 | 3141 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-avoidance-axis-age, evil_joseph-fight, late_bosses-urath-console, writer-cutscene-play (+17) |
| `lamp_glow_forget()` | 452 | 3 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `lamp_glow_load()` | 280 | 2 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `lamp_glow_set(int, vector3 const*, float)` | 0 | 0 | **never** |

## game/unnamed_projectors_0x4c0250.cpp

11 functions: 11 reached in some run, 9 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `lobj_face_marks_clear()` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `lobj_face_marks_init()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `lobj_project_records(int, projector_record**, unsigned int)` | 3868123 | 5539 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, late_bosses-luminar-fight, tiger-hp, small_bosses-murod-stages, tiger-console (+99) |
| `projector_collect_lobj_faces(s3d_geom_block*, geom_bsp_node*, int, projector_record*)` | 8391813 | 12058 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-pyrul_machival-pyrul-range, late_bosses-luminar-fight, small_bosses-gsal-console, late_bosses-urath-console (+99) |
| `projector_record::add_plane(plane const&)` | 17953422 | 22248 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, phoenix-console, writer-late_bosses-titus-exitto, evil_joseph-fight (+100) |
| `projector_record::clear_planes()` | 2451343 | 3138 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, phoenix-console, evil_joseph-fight, writer-late_bosses-titus-exitto (+98) |
| `projector_record::projector_record()` | 5184 | 48 | load/exit only |
| `projector_record::set(vector3 const*, float, plane const&)` | 2992237 | 3708 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, phoenix-console, writer-late_bosses-titus-exitto, evil_joseph-fight (+100) |
| `projector_record::test_bounds(lobj*)` | 18188534 | 26480 | late_bosses-luminar-fight, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-pyrul_machival-pyrul-range, small_bosses-murod-stages, writer-blizzard-avoid (+99) |
| `projector_record::to_lobj_space(lobj*)` | 11146694 | 14290 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, late_bosses-luminar-fight, writer-pyrul_machival-pyrul-range, small_bosses-gsal-console, late_bosses-urath-console (+99) |
| `shadow_record::shadow_record()` | 1728 | 16 | load/exit only |

## game/unnamed_render_scene_0x481680.cpp

77 functions: 64 reached in some run, 63 beyond load, 13 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `char_fog_disable()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `char_fog_get_far()` | 22211771 | 65337 | characters-levels, levels48, writer-pyrul_machival-pyrul-range, pyrul_machival-pyrul-console, localize-levels, conversation-merden (+85) |
| `character_draw_overhead_bitmap(Character*, int)` | 54460 | 618 | writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-machival-away, writer-cutscene-play, writer-tour-wolong, writer-tour-khosanistrng (+44) |
| `detail_apply_level_settings()` | 245 | 2 | levels48, characters-levels, localize-levels, camera-modes, cutscene-console, writer-late_bosses-titus-exitto (+1) |
| `detail_levels_parse_table()` | 108 | 1 | load/exit only |
| `fog_get_far_current()` | 2032857 | 2857 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, tiger-hp, levels48, late_bosses-luminar-console, lateboss-luminar (+99) |
| `fog_get_near_current()` | 120 | 1 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, cutscene-console, evil_joseph-fight, khosani-lab, avoidance-console-v2 (+31) |
| `fog_layer_set_snow(int, bool)` | 36 | 6 | levels48 |
| `fog_layer_snow_allowed(int)` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `fog_set_color(int, int, int)` | 460 | 2 | levels48, characters-levels, writer-pyrul_machival-machival-away, localize-levels, camera-modes, writer-late_bosses-titus-exitto (+24) |
| `fog_set_distances(float, float)` | 164381 | 497 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, lateboss-evil_urath, late_bosses-urath-console, pyrul_machival-machival-teleport (+54) |
| `fog_set_high_camera_default()` | 122 | 2 | levels48, ai_combat-summons, evil_joseph-fight, serpent-stages, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+20) |
| `fog_set_layer(int, float, float, int, int, int)` | 1033 | 19 | levels48, characters-levels, localize-levels, writer-cutscene-load, writer-late_bosses-titus-exitto, camera-modes (+2) |
| `fog_set_low_camera_default()` | 707 | 6 | levels48, characters-levels, writer-late_bosses-titus-level, combat-serpent, evil_joseph-fight, serpent-console (+54) |
| `fx_draw_flagged_particles()` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `hover_tint_active()` | 685629 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+98) |
| `hover_tint_set_character(lobj*, float, float, float)` | 705341 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `hover_tint_set_object(obj*, float, float, float)` | 714791 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `lamp_glow_update_effects()` | 94778 | 495 | tiger-hp, writer-pyrul_machival-machival-away, tiger-console, writer-pyrul_machival-machival-fight, evil_joseph-fight, late_bosses-urath-console (+17) |
| `lamp_glow_update_lobjs()` | 94778 | 495 | tiger-hp, writer-pyrul_machival-machival-away, tiger-console, writer-pyrul_machival-machival-fight, evil_joseph-fight, late_bosses-urath-console (+17) |
| `lamp_glows_draw()` | 94778 | 495 | tiger-hp, writer-pyrul_machival-machival-away, tiger-console, writer-pyrul_machival-machival-fight, evil_joseph-fight, late_bosses-urath-console (+17) |
| `level_set_current_layer(int)` | 702488 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `level_vis_force_add(char const*)` | 35 | 1 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, lateboss-evil_urath, late_bosses-luminar-fight (+7) |
| `level_vis_force_begin()` | 29 | 1 | khosani-lab, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, late_bosses-luminar-fight, writer-cutscene-play (+7) |
| `level_vis_force_end()` | 27 | 0 | khosani-lab, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, late_bosses-luminar-fight, ai_combat-luminar-grab (+9) |
| `level_vis_force_reset()` | 35 | 1 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, lateboss-evil_urath, late_bosses-luminar-fight (+7) |
| `level_vis_invalidate()` | 91 | 2 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, evil_joseph-fight, late_bosses-luminar-fight, writer-cutscene-play (+10) |
| `level_vis_load(char const*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `level_vis_parse(TextFile*)` | 133 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, vecquat-worldmap (+3) |
| `level_vis_reset()` | 39 | 1 | levels48, cutscene-console |
| `levelrender_add_bone_attachment(Character*, ItemType*, int)` | 2720143 | 2790 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, phoenix-console, serpent-porter-console, writer-late_bosses-titus-level, evil_joseph-fight (+97) |
| `levelrender_add_character(Character*)` | 3010724 | 3773 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-tentacle-testmode, tentacle-fight (+98) |
| `levelrender_add_containers(container*)` | 1446288 | 6225 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, khosani-lab, late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar (+52) |
| `levelrender_add_effect_entry(vector3, float, float, effect_object*, int, int, void*, int)` | 20982746 | 71177 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, writer-avoidance-axis-age, ikaemos-hover (+74) |
| `levelrender_add_effects(s3d_vis_set**, int)` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `levelrender_add_items(item_obj*)` | 1573842 | 6225 | writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, khosani-lab, late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar (+54) |
| `levelrender_add_lobj(lobj*, int)` | 465054095 | 1268685 | serpent-porter-console, characters-levels, levels48, writer-tour-wolong2, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away (+94) |
| `levelrender_add_lobjs(s3d_vis_set**, int)` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `levelrender_apply_lobj_detail_flag()` | 417 | 3 | levels48, characters-levels, localize-levels, camera-modes, cutscene-console, writer-late_bosses-titus-exitto (+4) |
| `levelrender_build_draw_lists()` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `levelrender_clear_draw_lists()` | 532 | 5 | levels48, writer-late_bosses-titus-level, characters-levels, cutscene-console, writer-statscreen, khosani-lab (+7) |
| `levelrender_draw_float_text(levelrender_entry*)` | 415975 | 92 | writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, late_bosses-luminar-fight (+66) |
| `levelrender_draw_health_bars(levelrender_entry*)` | 17804 | 0 | characterinfo-chain, small_bosses-murod-stages, small_bosses-murod, small_bosses-gsal-console, writer-pyrul_machival-pyrul-range, pyrul_machival-pyrul-console (+28) |
| `levelrender_draw_list(int, levelrender_entry**, bool)` | 2089680 | 2328 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `levelrender_draw_name_labels()` | 696555 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `levelrender_draw_speaker_icons()` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `levelrender_draw_speech_text(character_speech_record*)` | 11144880 | 12416 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `levelrender_effect_apply_vis(effect_object*, s3d_vis_set**, int)` | 1187 | 14 | levels48, characters-levels, writer-pyrul_machival-machival-away, khosani-lab, late_bosses-luminar-fight, ca_mesh-captures (+15) |
| `levelrender_fade_occluders(s3d_vis_set**, int)` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `levelrender_fade_reset()` | 114 | 0 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2, combat-phoenix (+54) |
| `levelrender_fog_disable()` | 1393120 | 1552 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `levelrender_fog_enable()` | 1393120 | 1552 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `levelrender_level_load()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `levelrender_level_unload()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `levelrender_lobj_collect_projections(int)` | 3868123 | 5539 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, late_bosses-luminar-fight, tiger-hp, small_bosses-murod-stages, tiger-console (+99) |
| `levelrender_push_attachment(ItemType*, Character*, vector3 const*, matrix const*, unsigned char, float)` | 2720143 | 2790 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, phoenix-console, serpent-porter-console, writer-late_bosses-titus-level, evil_joseph-fight (+97) |
| `levelrender_rank_light(lobj*, attached_light*, unsigned int*, float*, attached_light**)` | 51923697 | 208041 | writer-avoidance-axis-age, writer-avoidance-axis-v2, late_bosses-luminar-fight, characters-levels, fx-firewall-areas, writer-spells-summon-console (+42) |
| `levelrender_render_scene()` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `levelrender_setup_level_lights()` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `levelrender_sort_back_to_front(int, levelrender_entry**)` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `options_apply_detail()` | 245 | 2 | levels48, characters-levels, localize-levels, camera-modes, cutscene-console, writer-late_bosses-titus-exitto (+1) |
| `overhead_label_place(int, int, int, int*, int*)` | 15 | 0 | gametarget-lab-interact, khosani-rooms, writer-goals_doors-locked-door, camera-modes, characters-levels, levels48 |
| `overhead_label_slots_clear()` | 2 | 0 | screens-journal |
| `overhead_label_slots_expire()` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `char_fog_set(float, float)` | 0 | 0 | **never** |
| `cmd_Cull_ground_too()` | 0 | 0 | **never** |
| `cmd_Cull_ground()` | 0 | 0 | **never** |
| `cmd_lod_dist()` | 0 | 0 | **never** |
| `cmd_main_lod_dist()` | 0 | 0 | **never** |
| `cmd_render_characters()` | 0 | 0 | **never** |
| `cmd_render_effects()` | 0 | 0 | **never** |
| `cmd_render_level()` | 0 | 0 | **never** |
| `cmd_set_fog()` | 0 | 0 | **never** |
| `fog_restore_level_default()` | 0 | 0 | **never** |
| `fog_set_level_default(float, float)` | 0 | 0 | **never** |
| `levelrender_fade_out_start()` | 0 | 0 | **never** |
| `levelrender_get_flag_22fb6f7()` | 0 | 0 | **never** |

## game/unnamed_shadow_table_0x487440.cpp

7 functions: 7 reached in some run, 6 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `move_target_draw_decal()` | 537540 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+100) |
| `move_target_set_bitmap(int)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `place_ground_decal(int, vector3*, float, float, float)` | 539262 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+100) |
| `shadow_draw_character(Character*, float, vector3 const*)` | 2446339 | 3090 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, phoenix-console, evil_joseph-fight, writer-late_bosses-titus-exitto (+98) |
| `shadow_get_character_anchor(Character*, vector3*, matrix*)` | 2446159 | 3090 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, phoenix-console, evil_joseph-fight, writer-late_bosses-titus-exitto (+98) |
| `shadows_draw_characters(vector3 const*, matrix const*, int, levelrender_entry**)` | 1393120 | 1552 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `shadows_parse_table()` | 108 | 1 | load/exit only |

## game/unnamed_shadows_0x4a37d0.cpp

15 functions: 12 reached in some run, 11 beyond load, 3 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `lobj_raycast_draw_lists(lobj_ray*, lobj_hit*, int*, bool*, bool)` | 1550560 | 2252 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, levels48, tiger-hp, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto (+99) |
| `obstacles_debug_render()` | 4860 | 0 | writer-avoidance-axis-age, writer-avoidance-axis-v2, writer-gameplay-console |
| `shadow_collect_for_lobj(lobj*, shadow_record**, int*)` | 3506236 | 5539 | writer-pyrul_machival-machival-away, late_bosses-luminar-fight, writer-pyrul_machival-machival-fight, tiger-hp, tiger-console, late_bosses-luminar-console (+99) |
| `shadow_list_clear()` | 702351 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `shadow_project_face(lobj*, s3d_face*, blob_shadow*, vector3 const*, int*)` | 10129153 | 17304 | late_bosses-luminar-console, lateboss-luminar, late_bosses-luminar-fight, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto (+99) |
| `shadow_record_add(vector3 const*, matrix const*, float, float, float, int, shadow_frame const*, bool)` | 2446159 | 3090 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, phoenix-console, evil_joseph-fight, writer-late_bosses-titus-exitto (+98) |
| `shadow_render_on_face(blob_shadow*, lobj*, s3d_face*)` | 25138908 | 56192 | late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar, khosani-lab, writer-pyrul_machival-pyrul-range, writer-blizzard-avoid (+97) |
| `shadow_transform_to_lobj(blob_shadow*, lobj*)` | 2736682 | 3250 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, small_bosses-murod-stages, phoenix-console, evil_joseph-fight (+98) |
| `shadow_vertex_buffer::~shadow_vertex_buffer()` | 108 | 1 | load/exit only |
| `shadows_render()` | 696560 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `vector2::nearly_equal(vector2 const*, vector2 const*)` | 30169578 | 90743 | khosani-lab, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, late_bosses-luminar-fight, writer-pyrul_machival-pyrul-range, levels48 (+78) |
| `vector2::to_vector3() const` | 4238030 | 180 | writer-avoidance-axis-age, writer-avoidance-axis-v2, writer-gameplay-console, khosani-lab, writer-tour-wolong, late_bosses-urath-console (+32) |
| `cmd_obstacle_height_offset()` | 0 | 0 | **never** |
| `frame_sleep_when_inactive(int, int)` | 0 | 0 | **never** |
| `pf_debug_search_step(float, float, float, float, pf_vis_node*, pf_vis_node*, int, float)` | 0 | 0 | **never** |

## game/unnamed_snow_0x4946a0.cpp

12 functions: 10 reached in some run, 10 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `snow_cell_alloc()` | 1318538 | 14841 | late_bosses-luminar-console, lateboss-luminar, late_bosses-luminar-fight, ai_combat-luminar-grab, writer-late_bosses-titus-exitto, levels48 |
| `snow_cell_free(snow_flake*)` | 12056 | 91 | late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar, ai_combat-luminar-grab, levels48, writer-late_bosses-titus-exitto |
| `snow_cell::fill_count(int)` | 180806 | 1500 | late_bosses-luminar-console, lateboss-luminar, late_bosses-luminar-fight, ai_combat-luminar-grab, levels48, writer-late_bosses-titus-exitto |
| `snow_cell::fill()` | 16703 | 200 | late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar, ai_combat-luminar-grab, levels48, writer-late_bosses-titus-exitto |
| `snow_cell::reset()` | 1800 | 225 | levels48 |
| `snow_cell::update()` | 10055370 | 76605 | late_bosses-luminar-console, late_bosses-luminar-fight, lateboss-luminar, ai_combat-luminar-grab, levels48, writer-late_bosses-titus-exitto |
| `snow_render()` | 652858 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+95) |
| `snow_start()` | 8 | 1 | levels48 |
| `snow_stop()` | 8 | 1 | levels48 |
| `snow_update(float)` | 693859 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+98) |
| `cmd_snow_render()` | 0 | 0 | **never** |
| `cmd_snow()` | 0 | 0 | **never** |

## vsdk/bmpman.cpp

57 functions: 40 reached in some run, 37 beyond load, 17 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `bm_alloc_entries(int)` | 1435 | 19 | levels48, characters-levels, evil_joseph-fight, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, late_bosses-urath-console (+41) |
| `bm_alloc_entry()` | 150160 | 1126 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, writer-cutscene-load (+10) |
| `bm_bytes_per_pixel(int)` | 325874 | 2396 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, vecquat-worldmap (+42) |
| `bm_calc_num_pixels(int, int, int)` | 156195 | 1180 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, vecquat-worldmap (+18) |
| `bm_close()` | 108 | 1 | load/exit only |
| `bm_create_missing(char const*)` | 1836 | 17 | load/exit only |
| `bm_create(int, int, int, void*, void*, int)` | 9444 | 125 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+3) |
| `bm_find(char const*)` | 370404 | 2672 | levels48, characters-levels, localize-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, camera-modes (+38) |
| `bm_free_data(int, bool)` | 98203 | 803 | levels48, characters-levels, localize-levels, camera-modes, writer-pyrul_machival-machival-away, small_bosses-murod-stages (+42) |
| `bm_free_entry(int)` | 492021 | 4355 | levels48, characters-levels, localize-levels, camera-modes, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto (+36) |
| `bm_get_current_frame(int)` | 588450605 | 619344 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-avoidance-axis-age, writer-late_bosses-titus-level, late_bosses-luminar-fight, levels48 (+101) |
| `bm_get_dimensions(int, int*, int*)` | 200347196 | 186326 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-avoidance-axis-age, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-blizzard-avoid (+101) |
| `bm_get_filename(int)` | 14417 | 0 | mainmenu-screen |
| `bm_get_format(int)` | 18359466 | 136445 | levels48, characters-levels, serpent-stages, phoenix-dive, writer-avoidance-console, serpent-console (+21) |
| `bm_get_mipmap_info(int, int*, int*, int*, int*)` | 60727 | 456 | levels48, characters-levels, localize-levels, camera-modes, writer-pyrul_machival-machival-away, small_bosses-murod-stages (+42) |
| `bm_get_num_frames(int, float*)` | 114493885 | 173639 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-avoidance-axis-age, late_bosses-luminar-fight, writer-late_bosses-titus-level, writer-blizzard-avoid (+89) |
| `bm_get_type_from_ext(char const*)` | 297174 | 2272 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, vecquat-worldmap (+20) |
| `bm_handle_to_index(int)` | 703246731 | 765798 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-avoidance-axis-age, writer-late_bosses-titus-level, late_bosses-luminar-fight, writer-blizzard-avoid (+101) |
| `bm_has_alpha(int)` | 18359466 | 136445 | levels48, characters-levels, serpent-stages, phoenix-dive, writer-avoidance-console, serpent-console (+21) |
| `bm_hash_insert(bitmap_entry*)` | 151056 | 1158 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, vecquat-worldmap (+20) |
| `bm_hash_name(char const*)` | 518991 | 3808 | levels48, characters-levels, localize-levels, camera-modes, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level (+34) |
| `bm_init()` | 108 | 1 | load/exit only |
| `bm_is_valid_size(int, int)` | 4600 | 48 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, small_bosses-murod-stages, evil_joseph-fight, lateboss-evil_urath (+12) |
| `bm_load_internal(char const*, int, int)` | 221711 | 1560 | levels48, characters-levels, localize-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level (+44) |
| `bm_load(char const*, int, int)` | 221711 | 1560 | levels48, characters-levels, localize-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level (+44) |
| `bm_lock_tga(int)` | 28134 | 311 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, writer-cutscene-load (+21) |
| `bm_lock_vbm(int)` | 27042 | 144 | levels48, characters-levels, localize-levels, writer-pyrul_machival-machival-away, small_bosses-murod-stages, small_bosses-murod (+73) |
| `bm_lock(int, unsigned char**, unsigned char**)` | 60727 | 456 | levels48, characters-levels, localize-levels, camera-modes, writer-pyrul_machival-machival-away, small_bosses-murod-stages (+42) |
| `bm_prefer_vbm(char*, int*, int)` | 148587 | 1136 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, vecquat-worldmap (+20) |
| `bm_read_header(char const*, int*, int*, int*, int*, int*, int*, int*, int)` | 148587 | 1136 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, vecquat-worldmap (+20) |
| `bm_read_vbm_header(char const*, int*, int*, int*, int*, int*, int*, int)` | 1867 | 23 | levels48, characters-levels, evil_joseph-fight, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, late_bosses-urath-console (+41) |
| `bm_release_from_mark()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `bm_release(int)` | 189621 | 1555 | levels48, characters-levels, localize-levels, camera-modes, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto (+36) |
| `bm_replace_file(int, char const*, int)` | 4600 | 48 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, small_bosses-murod-stages, evil_joseph-fight, lateboss-evil_urath (+12) |
| `bm_round_texture_size(int)` | 9200 | 96 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, small_bosses-murod-stages, evil_joseph-fight, lateboss-evil_urath (+12) |
| `bm_set_mark()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `bm_set_preload_on_load(int)` | 10688 | 28 | writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-exitto, late_bosses-luminar-fight (+57) |
| `bm_set_reduce_textures(bool)` | 245 | 2 | levels48, characters-levels, localize-levels, camera-modes, cutscene-console, writer-late_bosses-titus-exitto (+1) |
| `bm_unlock(int)` | 60727 | 456 | levels48, characters-levels, localize-levels, camera-modes, writer-pyrul_machival-machival-away, small_bosses-murod-stages (+42) |
| `imin(int, int)` | 193114505 | 2206159 | levels48, characters-levels, localize-levels, cutscene-console, writer-late_bosses-titus-exitto, writer-cutscene-play (+46) |
| `bm_bits_per_pixel(int)` | 0 | 0 | **never** |
| `bm_get_data(int, void**, void**)` | 0 | 0 | **never** |
| `bm_get_total_bytes(int)` | 0 | 0 | **never** |
| `bm_get_total_size(int, int)` | 0 | 0 | **never** |
| `bm_get_type(int)` | 0 | 0 | **never** |
| `bm_is_missing_placeholder(int)` | 0 | 0 | **never** |
| `bm_is_reduced(int)` | 0 | 0 | **never** |
| `bm_load_animation_path(char const*, int*, int*, int)` | 0 | 0 | **never** |
| `bm_load_animation(char const*, int*, int*)` | 0 | 0 | **never** |
| `bm_lock_m2v(int)` | 0 | 0 | **never** |
| `bm_lock_pcx(int)` | 0 | 0 | **never** |
| `bm_malloc(int)` | 0 | 0 | **never** |
| `bm_read_pcx_header_of(int, unsigned char*)` | 0 | 0 | **never** |
| `bm_reload(int)` | 0 | 0 | **never** |
| `bm_set_reduced(int, bool)` | 0 | 0 | **never** |
| `cmd_change_texture_res()` | 0 | 0 | **never** |
| `cmd_load_mipmaps()` | 0 | 0 | **never** |

## vsdk/gr_font.cpp

17 functions: 15 reached in some run, 11 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `gr_close_fonts()` | 108 | 1 | load/exit only |
| `gr_font_center_x(char const*)` | 2166 | 0 | writer-help-state |
| `gr_font_create(char const*)` | 324 | 3 | load/exit only |
| `gr_font_fit_string(int*, char*, int, int)` | 28185 | 0 | writer-states-loadgame |
| `gr_font_french_punct(char)` | 127832 | 0 | conversation-merden, gametarget-mouse, levels48, conversation-apothecary, screens-journal, writer-avoidance-console (+11) |
| `gr_font_get_char(char, char, int*, int*)` | 28082485 | 8399 | conversation-merden, gametarget-mouse, levels48, conversation-apothecary, writer-states-loadgame, screens-journal (+90) |
| `gr_font_is_space(char)` | 896085 | 0 | conversation-merden, gametarget-mouse, levels48, conversation-apothecary, screens-journal, writer-avoidance-console (+11) |
| `gr_font_is_whitespace(char)` | 17027 | 0 | conversation-merden, gametarget-mouse, conversation-apothecary, levels48, writer-avoidance-console, screens-journal (+11) |
| `gr_font_read_file(char const*, Font*)` | 324 | 3 | load/exit only |
| `gr_get_font_height(int)` | 691993 | 776 | writer-states-loadgame, conversation-merden, levels48, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, gametarget-mouse (+101) |
| `gr_get_font_height2(int)` | 2364 | 0 | writer-states-loadgame |
| `gr_get_string_size(int*, int*, char const*, int, int)` | 1741915 | 249 | conversation-merden, gametarget-mouse, levels48, conversation-apothecary, writer-states-loadgame, writer-pyrul_machival-pyrul-range (+90) |
| `gr_load_font(char const*, int)` | 324 | 3 | load/exit only |
| `gr_split_str(int*, int*, char const*, int, int, char, int)` | 17027 | 0 | conversation-merden, gametarget-mouse, conversation-apothecary, levels48, writer-avoidance-console, screens-journal (+11) |
| `gr_string(int, int, char const*, int, gr::Mode)` | 1030782 | 1606 | writer-states-loadgame, writer-pyrul_machival-pyrul-range, items-shop-weapons, levels48, writer-late_bosses-titus-level, writer-statscreen (+90) |
| `gr_fit_string_String(String&, int, int)` | 0 | 0 | **never** |
| `gr_string_at_text_pos(char const*, int, gr::Mode)` | 0 | 0 | **never** |

## vsdk/gr_opengl.cpp

54 functions: 37 reached in some run, 28 beyond load, 17 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `gl_build_mipmaps(int, int, int, int, unsigned char*, unsigned char*)` | 10543 | 154 | levels48, characters-levels, localize-levels, writer-tour-wolong2, characterinfo-chains-console, small_bosses-murod-stages (+25) |
| `gl_convert_1555_to_rgba8888(int, int, int, int, unsigned char*, unsigned char*)` | 5517 | 87 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `gl_convert_4444_to_rgba8888(int, int, int, int, unsigned char*, unsigned char*)` | 6985 | 60 | small_bosses-murod-stages, small_bosses-murod, writer-pyrul_machival-machival-away, writer-pyrul_machival-pyrul-range, ai_move-turn-anims, phoenix-porter-stages (+67) |
| `gl_convert_565_to_rgb888(int, int, int, int, unsigned char*, unsigned char*)` | 25071 | 370 | levels48, characters-levels, writer-tour-khosanistrng, localize-levels, characterinfo-chains-console, tentacle-fight (+47) |
| `gl_convert_888_to_rgb888(int, int, int, int, unsigned char*, unsigned char*)` | 77426 | 1050 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, writer-tour-wolong2 (+24) |
| `gl_convert_8888_to_rgba8888(int, int, int, int, unsigned char*, unsigned char*)` | 20223 | 289 | levels48, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, late_bosses-urath-console (+44) |
| `gl_extension_supported(char const*, char const*)` | 108 | 1 | load/exit only |
| `gl_init_multitexture()` | 108 | 1 | load/exit only |
| `gl_setup_multitexture_state()` | 108 | 1 | load/exit only |
| `gr_opengl_bitmap_gl(int, int, int, int, int, int, int, int, int, gr::Mode)` | 16715939 | 17773 | levels48, writer-states-loadgame, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, conversation-merden (+102) |
| `gr_opengl_clear_gl()` | 708409 | 799 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+101) |
| `gr_opengl_close_gl()` | 108 | 1 | load/exit only |
| `gr_opengl_create_texture(int, gl_tcache_entry*, int, int)` | 60727 | 456 | levels48, characters-levels, localize-levels, camera-modes, writer-pyrul_machival-machival-away, small_bosses-murod-stages (+42) |
| `gr_opengl_delete_texture(gl_tcache_entry*)` | 1552057 | 10685 | levels48, characters-levels, localize-levels, camera-modes, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto (+49) |
| `gr_opengl_flip_gl()` | 751062 | 1247 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+102) |
| `gr_opengl_get_current_mode_gl()` | 460521097 | 443269 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-avoidance-axis-age, late_bosses-luminar-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto (+101) |
| `gr_opengl_init_context_gl(HWND__*)` | 108 | 1 | load/exit only |
| `gr_opengl_init_gl(HWND__*)` | 108 | 1 | load/exit only |
| `gr_opengl_line_3d_gl(gr_vertex*, gr_vertex*, gr::Mode)` | 625359 | 0 | writer-avoidance-axis-age, writer-avoidance-axis-v2, writer-gameplay-console |
| `gr_opengl_line_gl(float, float, float, float, gr::Mode)` | 136680 | 4473 | writer-states-loadgame, vecquat-worldmap, stealth-skills, screens-journal, levels48, ca_mesh-captures (+1) |
| `gr_opengl_mark_texture_dirty_gl(int)` | 4605 | 48 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, small_bosses-murod-stages, evil_joseph-fight, lateboss-evil_urath (+13) |
| `gr_opengl_page_in_gl(int, int)` | 305012104 | 381412 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-avoidance-axis-age, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-blizzard-avoid (+101) |
| `gr_opengl_read_backbuffer_gl(int, int, int, int, unsigned char*)` | 5 | 0 | ai-save-knock, ai-savenow |
| `gr_opengl_set_bitmap_gl(gr::Mode, int, int)` | 304957267 | 381272 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-avoidance-axis-age, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-blizzard-avoid (+101) |
| `gr_opengl_set_color_gl()` | 63416676 | 156554 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar, characterinfo-chains-console (+100) |
| `gr_opengl_set_fog_gl(int)` | 2786348 | 3105 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `gr_opengl_set_mode_gl(gr::Mode)` | 347328732 | 393658 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-avoidance-axis-age, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-luminar-fight (+101) |
| `gr_opengl_set_pixel_format(HDC__*)` | 108 | 1 | load/exit only |
| `gr_opengl_set_viewport_gl()` | 4752147 | 5712 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, evil_joseph-fight, writer-late_bosses-titus-exitto, levels48 (+101) |
| `gr_opengl_tcache_close_gl()` | 108 | 1 | load/exit only |
| `gr_opengl_tcache_flush_gl()` | 452 | 3 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `gr_opengl_tcache_frame_gl()` | 751062 | 1247 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+102) |
| `gr_opengl_tcache_free_gl(int)` | 226212 | 2064 | levels48, characters-levels, localize-levels, writer-late_bosses-titus-level, camera-modes, cutscene-console (+46) |
| `gr_opengl_tcache_set_gl(int, float*, float*, int)` | 383146851 | 407595 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-avoidance-axis-age, writer-late_bosses-titus-level, late_bosses-luminar-fight, writer-late_bosses-titus-exitto (+101) |
| `gr_opengl_texture_init_gl()` | 108 | 1 | load/exit only |
| `gr_opengl_tmapper_gl(int, gr_vertex**, gr::Mode)` | 115486264 | 162087 | writer-pyrul_machival-machival-fight, writer-avoidance-axis-age, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-blizzard-avoid, writer-late_bosses-titus-exitto (+100) |
| `gr_opengl_zbuffer_clear_gl()` | 1405218 | 1553 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `clamp_ubyte(unsigned char*, unsigned char, unsigned char)` | 0 | 0 | **never** |
| `gl_convert_1555_to_rgba5551(int, int, int, int, unsigned char*, unsigned char*)` | 0 | 0 | **never** |
| `gl_convert_1555_to_rgba8888_scaled(int, int, int, int, unsigned char*, unsigned char*)` | 0 | 0 | **never** |
| `gl_convert_4444_to_rgba4444(int, int, int, int, unsigned char*, unsigned char*)` | 0 | 0 | **never** |
| `gl_convert_888_to_rgba5551(int, int, int, int, unsigned char*, unsigned char*)` | 0 | 0 | **never** |
| `gl_convert_888_to_rgba8888_scaled(int, int, int, int, unsigned char*, unsigned char*)` | 0 | 0 | **never** |
| `gl_convert_8888_to_rgba4444(int, int, int, int, unsigned char*, unsigned char*)` | 0 | 0 | **never** |
| `gl_convert_a8_to_rgba8888(int, int, int, int, unsigned char*, unsigned char*)` | 0 | 0 | **never** |
| `gl_set_vertex_arrays(float*, int, unsigned char*)` | 0 | 0 | **never** |
| `gr_opengl_apply_tint_gl(unsigned char*)` | 0 | 0 | **never** |
| `gr_opengl_get_texture_scale(int, float*, float*)` | 0 | 0 | **never** |
| `gr_opengl_invalidate_mode()` | 0 | 0 | **never** |
| `gr_opengl_set_antialias_gl(bool)` | 0 | 0 | **never** |
| `gr_opengl_set_flag_2f13318(bool)` | 0 | 0 | **never** |
| `gr_opengl_set_flag_5ad7e8(bool)` | 0 | 0 | **never** |
| `gr_opengl_set_scale_2f13360(int)` | 0 | 0 | **never** |
| `gr_opengl_setup_view()` | 0 | 0 | **never** |

## vsdk/gr.cpp

61 functions: 40 reached in some run, 36 beyond load, 21 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `Color::Color(int, int, int, int)` | 1671937 | 3131 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, serpent-porter-console, phoenix-console (+99) |
| `Color::set(int, int, int, int)` | 2796068 | 3195 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `gr_bitmap_ex(int, int, int, int, int, int, int, gr::Mode)` | 5862690 | 7387 | writer-states-loadgame, conversation-merden, levels48, items-shop-weapons, gametarget-mouse, writer-pyrul_machival-pyrul-range (+90) |
| `gr_bitmap_float(int, float, float, float, float, gr::Mode)` | 7186 | 734 | vecquat-worldmap |
| `gr_bitmap_stretched(int, int, int, int, int, int, int, int, int, gr::Mode)` | 10887409 | 16568 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+100) |
| `gr_bitmap(int, int, int, gr::Mode)` | 54576 | 618 | writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-machival-away, writer-cutscene-play, writer-tour-wolong, writer-tour-khosanistrng (+54) |
| `gr_check_dual_monitors()` | 108 | 1 | load/exit only |
| `gr_clear()` | 708409 | 799 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+101) |
| `gr_close()` | 108 | 1 | load/exit only |
| `gr_draw_fade()` | 751062 | 1247 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+102) |
| `gr_fade_in(int)` | 463 | 2 | tentacle-grab-golems, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, ai_combat-summons (+54) |
| `gr_fade_out(int)` | 225 | 1 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2, combat-serpent (+54) |
| `gr_flip()` | 751062 | 1247 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+102) |
| `gr_get_clip(int*, int*, int*, int*)` | 1564182 | 1854 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-pyrul_machival-pyrul-range, levels48 (+100) |
| `gr_init(int, int, int, int, HWND__*, float, bool)` | 108 | 1 | load/exit only |
| `gr_is_mode_supported(gr::Mode*)` | 108 | 1 | load/exit only |
| `gr_line(float, float, float, float, gr::Mode)` | 136680 | 4496 | writer-states-loadgame, vecquat-worldmap, stealth-skills, screens-journal, levels48, ca_mesh-captures (+1) |
| `gr_mark_texture_dirty(int)` | 4605 | 48 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, small_bosses-murod-stages, evil_joseph-fight, lateboss-evil_urath (+13) |
| `gr_noop_507d20(int)` | 32459536 | 17322 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-pyrul_machival-pyrul-range, writer-blizzard-avoid, levels48 (+80) |
| `gr_page_in(int, int)` | 54837 | 447 | levels48, characters-levels, localize-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range (+27) |
| `gr_read_backbuffer(int, int, int, int, void*)` | 5 | 0 | ai-save-knock, ai-savenow |
| `gr_rect(int, int, int, int, gr::Mode, float)` | 3459537 | 6472 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, serpent-porter-console, phoenix-console (+100) |
| `gr_screen_height()` | 1313276 | 1562 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, evil_joseph-fight, writer-late_bosses-titus-exitto, levels48 (+100) |
| `gr_screen_width()` | 1473525 | 1562 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, khosani-lab, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, pyrul_machival-pyrul-console (+100) |
| `gr_set_antialias(bool)` | 245 | 2 | levels48, characters-levels, localize-levels, camera-modes, cutscene-console, writer-late_bosses-titus-exitto (+1) |
| `gr_set_color_ptr(Color*)` | 5360427 | 9816 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, serpent-porter-console, phoenix-console (+101) |
| `gr_set_color(int, int, int, int)` | 255164018 | 278749 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-avoidance-axis-age, late_bosses-luminar-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto (+100) |
| `gr_set_fog(bool, int, int, int, float, float)` | 2786348 | 3105 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `gr_set_gamma(float)` | 461 | 4 | levels48, characters-levels, localize-levels, camera-modes, cutscene-console, writer-late_bosses-titus-exitto (+1) |
| `gr_set_texture(int, int)` | 173785199 | 194643 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, late_bosses-luminar-fight, writer-blizzard-avoid, writer-pyrul_machival-pyrul-range (+97) |
| `gr_set_tint(bool, float, float, float)` | 44353843 | 74529 | late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, ai_combat-luminar-grab (+94) |
| `gr_set_vsync(bool)` | 234 | 1 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2, combat-phoenix (+54) |
| `gr_tcache_flush()` | 344 | 2 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `gr_tcache_free(int)` | 226212 | 2064 | levels48, characters-levels, localize-levels, writer-late_bosses-titus-level, camera-modes, cutscene-console (+46) |
| `gr_tmapper_multipass(int, gr_multipass_vertex**, int, gr_tmapper_pass*)` | 105162973 | 160935 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-blizzard-avoid, writer-late_bosses-titus-exitto (+98) |
| `gr_tmapper(int, gr_vertex**, gr::Mode)` | 3466653 | 6472 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, serpent-porter-console, phoenix-console (+100) |
| `gr_zbuffer_clear(bool)` | 1405218 | 1553 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `gr::reset_clip()` | 2920261 | 3382 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+102) |
| `gr::set_clip(int, int, int, int)` | 4752147 | 5712 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, evil_joseph-fight, writer-late_bosses-titus-exitto, levels48 (+101) |
| `rgb_to_lightened_grey(float, float, float)` | 2010 | 4 | writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, late_bosses-luminar-fight, small_bosses-gsal-console, pyrul_machival-pyrul-console (+50) |
| `cmd_alpha_fog()` | 0 | 0 | **never** |
| `cmd_antialiasing()` | 0 | 0 | **never** |
| `cmd_gr_show_stats()` | 0 | 0 | **never** |
| `cmd_level_fog()` | 0 | 0 | **never** |
| `gr_circle(int, int, int, gr::Mode)` | 0 | 0 | **never** |
| `gr_deactivate()` | 0 | 0 | **never** |
| `gr_finish()` | 0 | 0 | **never** |
| `gr_flush_pipeline()` | 0 | 0 | **never** |
| `gr_get_aspect()` | 0 | 0 | **never** |
| `gr_get_fade_level()` | 0 | 0 | **never** |
| `gr_get_video_memory_mb()` | 0 | 0 | **never** |
| `gr_init_context(HWND__*)` | 0 | 0 | **never** |
| `gr_screenshot(char const*, int, int)` | 0 | 0 | **never** |
| `gr_set_alpha_test(bool)` | 0 | 0 | **never** |
| `gr_set_alpha(int)` | 0 | 0 | **never** |
| `gr_set_aspect(float)` | 0 | 0 | **never** |
| `gr_stub_ret_507fa0()` | 0 | 0 | **never** |
| `gr_stub_ret_508080()` | 0 | 0 | **never** |
| `gr_stub_ret_false_508060()` | 0 | 0 | **never** |
| `gr_stub_ret0_508070()` | 0 | 0 | **never** |
| `gr::Mode::Mode(unsigned int)` | 0 | 0 | **never** |

## vsdk/targautils.cpp

21 functions: 5 reached in some run, 4 beyond load, 16 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `bm_image_error_string(int)` | 1836 | 17 | load/exit only |
| `copy_pixels_advance(int, unsigned char**, unsigned char**, int)` | 6885157 | 76563 | levels48, characters-levels, localize-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, small_bosses-murod (+66) |
| `tga_read_bitmap(char const*, unsigned char*, unsigned char*, int, int)` | 51594 | 549 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, characterinfo-chains-console (+30) |
| `tga_read_header(char const*, int*, int*, int*, void*, void*, int)` | 324466 | 2510 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, vecquat-worldmap (+26) |
| `tga_rle_decode(unsigned char*, unsigned char*, int, int)` | 246428 | 4732 | levels48, characters-levels, tiger-fight, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight (+49) |
| `bytes_equal(unsigned char*, unsigned char*, int)` | 0 | 0 | **never** |
| `m2v_read_bitmap(char const*, unsigned char**, int)` | 0 | 0 | **never** |
| `m2v_read_header(char const*, int*, int*, int)` | 0 | 0 | **never** |
| `m2v_read_slice_quantizer_scale(m2v_bitstream*)` | 0 | 0 | **never** |
| `m2v_skip_extension_and_user_data(m2v_bitstream*)` | 0 | 0 | **never** |
| `m2v_skip_extra_bit_information(m2v_bitstream*)` | 0 | 0 | **never** |
| `m2v_skip_macroblock_stuffing(m2v_bitstream*)` | 0 | 0 | **never** |
| `pcx_encode_byte(unsigned char, unsigned char, File*)` | 0 | 0 | **never** |
| `pcx_encode_line(unsigned char*, int, File*)` | 0 | 0 | **never** |
| `pcx_read_bitmap(char const*, unsigned char*, unsigned char*, int)` | 0 | 0 | **never** |
| `pcx_read_header(char const*, int*, int*, int*, unsigned char*, int)` | 0 | 0 | **never** |
| `pcx_write(char const*, int, int, unsigned char**, unsigned char*)` | 0 | 0 | **never** |
| `tga_convert_pixels(unsigned char*, unsigned char*, int, int, int)` | 0 | 0 | **never** |
| `tga_rle_encode_row(unsigned char*, unsigned char*, int, int, int)` | 0 | 0 | **never** |
| `tga_write_rle(char const*, unsigned char*, int, int, int, int, int)` | 0 | 0 | **never** |
| `tga_write(char const*, unsigned char*, int, int, int, int, int)` | 0 | 0 | **never** |

## vsdk/unnamed_attached_lights_0x51fb10.cpp

11 functions: 10 reached in some run, 8 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `attached_light_create(vector3 const*, float, float, float, float, float, float)` | 2162 | 5 | writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, late_bosses-luminar-fight, pyrul_machival-pyrul-console (+51) |
| `attached_light_free(int)` | 4293 | 10 | writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, late_bosses-luminar-fight, pyrul_machival-pyrul-console (+51) |
| `attached_light::reset()` | 4320 | 40 | load/exit only |
| `attached_lights_clear_slots()` | 280 | 2 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `attached_lights_init_slots()` | 108 | 1 | load/exit only |
| `vfx_light_desc::create_light(vfx_light_track*, bool)` | 2186 | 5 | writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, late_bosses-luminar-fight, pyrul_machival-pyrul-console (+52) |
| `vfx_light_desc::free_light()` | 4324 | 10 | writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, late_bosses-luminar-fight, pyrul_machival-pyrul-console (+51) |
| `vfx_light_desc::sample(void*, float)` | 990847 | 2790 | khosani-lab, small_bosses-gsal-console, writer-pyrul_machival-pyrul-range, giant_salamanka-console, writer-avoidance-axis-age, writer-pyrul_machival-machival-fight (+61) |
| `vfx_light_desc::update_light(void*, float, vector3 const*, matrix const*)` | 932831 | 2790 | khosani-lab, small_bosses-gsal-console, writer-pyrul_machival-pyrul-range, giant_salamanka-console, writer-avoidance-axis-age, writer-pyrul_machival-machival-fight (+60) |
| `vfx_light_track::relocate(char*, char*)` | 3134 | 28 | writer-pyrul_machival-pyrul-range, khosani-lab, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, late_bosses-luminar-fight (+47) |
| `attached_light_create_b(vector3 const*, float, float, float, float, float, float, float, float, bool)` | 0 | 0 | **never** |

## vsdk/unnamed_ca_render_0x520420.cpp

1 functions: 1 reached in some run, 1 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `character_instance::render(vector3*, matrix*, gr_light_desc*)` | 3316695 | 3914 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-tentacle-testmode, tentacle-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto (+99) |

## vsdk/unnamed_clip_0x5590b0.cpp

17 functions: 9 reached in some run, 9 beyond load, 8 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `bbox_corner_indices_from_normal(vector3 const*, int*, int*)` | 20260730 | 22509 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `bbox_expand_by_vector(vector3*, vector3*, vector3 const*)` | 1869675 | 2250 | writer-avoidance-axis-age, fx-firewall-areas, writer-avoidance-axis-v2, small_bosses-murod, levels48, writer-blizzard-avoid (+55) |
| `bbox_from_points(vector3*, vector3*, vector3 const*, vector3 const*)` | 1869675 | 2250 | writer-avoidance-axis-age, fx-firewall-areas, writer-avoidance-axis-v2, small_bosses-murod, levels48, writer-blizzard-avoid (+55) |
| `bbox_get_corner(vector3*, int, vector3 const*, vector3 const*)` | 303680934 | 748413 | late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar, ai_combat-luminar-grab, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+94) |
| `gr_clip_alloc_temp_vertex()` | 331302820 | 382840 | phoenix-stages, late_bosses-luminar-fight, phoenix-console, phoenix-porter-stages, serpent-console, combat-phoenix (+98) |
| `gr_clip_edge(int, gr_vertex*, gr_vertex*)` | 331302820 | 382840 | phoenix-stages, late_bosses-luminar-fight, phoenix-console, phoenix-porter-stages, serpent-console, combat-phoenix (+98) |
| `gr_clip_line(gr_vertex**, gr_vertex**, unsigned char)` | 53536 | 0 | writer-avoidance-axis-age, writer-avoidance-axis-v2, writer-gameplay-console |
| `gr_clip_plane(int, gr_vertex**, gr_vertex**, int*, unsigned char*)` | 165622484 | 191420 | phoenix-stages, late_bosses-luminar-fight, phoenix-console, phoenix-porter-stages, serpent-console, combat-phoenix (+98) |
| `gr_clip_polygon(gr_vertex**, gr_vertex**, int*, unsigned char*)` | 149486650 | 178958 | phoenix-stages, late_bosses-luminar-fight, phoenix-console, phoenix-porter-stages, serpent-console, combat-phoenix (+98) |
| `bbox_add_point(vector3*, vector3*, vector3 const*)` | 0 | 0 | **never** |
| `bbox_from_segment(vector3*, vector3*, ix_ray const*, float)` | 0 | 0 | **never** |
| `bbox_overlap(vector3 const*, vector3 const*, vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `bbox_silhouette_corners(vector3*, vector3 const*, vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `bbox_straddles_plane(vector3 const*, vector3 const*, plane*)` | 0 | 0 | **never** |
| `bbox_transform(matrix*, vector3 const*, vector3*, vector3*, vector3*, vector3*)` | 0 | 0 | **never** |
| `bbox_union(vector3*, vector3*, vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `gr_classify_sphere_view(vector3 const*, float)` | 0 | 0 | **never** |

## vsdk/unnamed_gr_3d_0x50d9b0.cpp

39 functions: 24 reached in some run, 24 beyond load, 15 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `float_key_less(gr_sort_entry const*, gr_sort_entry const*)` | 388897347 | 1475162 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, khosani-lab, writer-late_bosses-titus-exitto (+86) |
| `gr_check_normal_facing(vector3 const*, vector3 const*)` | 4121033417 | 5389226 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, late_bosses-luminar-fight, levels48, late_bosses-luminar-console, lateboss-luminar (+99) |
| `gr_code_vertex(gr_vertex*)` | 868872376 | 937467 | writer-avoidance-axis-age, writer-pyrul_machival-machival-away, late_bosses-luminar-fight, writer-pyrul_machival-machival-fight, levels48, writer-late_bosses-titus-level (+99) |
| `gr_cull_bounding_box(vector3*, vector3*)` | 58814931 | 157384 | late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar, ai_combat-luminar-grab, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+94) |
| `gr_cull_sphere(vector3 const*, float, bool)` | 501491348 | 1301842 | serpent-porter-console, characters-levels, levels48, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-tour-wolong2 (+96) |
| `gr_fov_to_vertical(float)` | 538084 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+100) |
| `gr_get_eye(vector3*, matrix*)` | 7857424 | 34406 | writer-avoidance-axis-age, small_bosses-murod-stages, small_bosses-murod, writer-blizzard-avoid, characters-levels, writer-avoidance-axis-v2 (+30) |
| `gr_get_view_fov(float*, float*)` | 742561 | 777 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, late_bosses-luminar-console, late_bosses-luminar-fight, lateboss-luminar, evil_joseph-fight (+99) |
| `gr_light_desc::gr_light_desc()` | 2864501 | 3104 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, khosani-lab (+99) |
| `gr_light_desc::reset()` | 11453755 | 11511 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, evil_joseph-fight, phoenix-console, writer-late_bosses-titus-exitto (+99) |
| `gr_offset_point_depth(gr_vertex*, float)` | 40466317 | 98131 | late_bosses-luminar-fight, writer-pyrul_machival-pyrul-range, late_bosses-luminar-console, lateboss-luminar, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away (+99) |
| `gr_project_vertex(gr_vertex*)` | 849121167 | 739391 | late_bosses-luminar-fight, phoenix-stages, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-avoidance-axis-age, phoenix-console (+99) |
| `gr_rotate_vertex(gr_vertex*, vector3 const*)` | 113812170 | 184951 | writer-avoidance-axis-age, late_bosses-luminar-fight, writer-avoidance-axis-v2, late_bosses-luminar-console, writer-pyrul_machival-machival-away, lateboss-luminar (+85) |
| `gr_rotate_vertices(gr_vertex*, vector3 const*, int)` | 9685038 | 29620 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range (+99) |
| `gr_scale_by_far_clip(float)` | 74677875 | 116674 | writer-pyrul_machival-machival-away, writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, levels48, late_bosses-luminar-fight, writer-blizzard-avoid (+89) |
| `gr_screen_to_world_ray(ix_ray*, float, float)` | 519513 | 776 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, levels48, writer-late_bosses-titus-exitto, tiger-hp, serpent-porter-console (+99) |
| `gr_set_far_clip(float)` | 2786240 | 3104 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `gr_setup_3d(matrix*, vector3*, float, bool, int)` | 708658 | 777 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `gr_setup_frustum()` | 3494898 | 3881 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `gr_start_instance(vector3 const*, matrix const*, int)` | 58727740 | 86631 | late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console (+97) |
| `gr_stop_instance()` | 58727740 | 86631 | late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console (+97) |
| `gr_vector_scaled_z(gr_vertex const*)` | 40466317 | 98131 | late_bosses-luminar-fight, writer-pyrul_machival-pyrul-range, late_bosses-luminar-console, lateboss-luminar, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away (+99) |
| `matrix43_compose(matrix const*, vector3 const*, matrix*, vector3*)` | 308 | 0 | writer-pyrul_machival-machival-away, writer-late_bosses-titus-exitto, writer-pyrul_machival-machival-fight, late_bosses-luminar-fight, writer-pyrul_machival-pyrul-range, writer-blizzard-avoid (+38) |
| `sort_by_float_key(gr_sort_entry*, int)` | 5098123 | 29620 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+95) |
| `cmd_far_max()` | 0 | 0 | **never** |
| `cmd_far_min()` | 0 | 0 | **never** |
| `cmd_zmax()` | 0 | 0 | **never** |
| `cmd_zmult()` | 0 | 0 | **never** |
| `gr_code_point(vector3 const*)` | 0 | 0 | **never** |
| `gr_cull_bounding_box_transformed(vector3 const*, matrix const*, vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `gr_get_frustum_planes(plane*, unsigned char*)` | 0 | 0 | **never** |
| `gr_get_normal_facing_dot(vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `gr_light_record::read(File*)` | 0 | 0 | **never** |
| `gr_light_record::reset()` | 0 | 0 | **never** |
| `gr_plane_faces_viewer(plane*)` | 0 | 0 | **never** |
| `gr_project_size(gr_vertex const*, float const*)` | 0 | 0 | **never** |
| `gr_restore_3d_state()` | 0 | 0 | **never** |
| `gr_rotate_delta_vec(vector3*, vector3 const*)` | 0 | 0 | **never** |
| `gr_save_3d_state()` | 0 | 0 | **never** |

## vsdk/unnamed_gr_line_0x53e520.cpp

19 functions: 10 reached in some run, 9 beyond load, 9 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `gr_bitmap_3d_oriented_quad(gr_vertex*, float, float, float, gr::Mode)` | 2633299 | 147 | writer-avoidance-axis-age, fx-firewall-areas, writer-avoidance-axis-v2, writer-pyrul_machival-pyrul-range, tiger-fight, combat-golems (+56) |
| `gr_bitmap_3d_oriented(vector3 const*, float, float, float, gr::Mode)` | 2638081 | 147 | writer-avoidance-axis-age, fx-firewall-areas, writer-avoidance-axis-v2, writer-pyrul_machival-pyrul-range, tiger-fight, combat-golems (+56) |
| `gr_bitmap_3d_projected(gr_vertex*, float, float, gr::Mode)` | 48341252 | 89484 | writer-avoidance-axis-age, levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, late_bosses-luminar-fight, writer-pyrul_machival-pyrul-range (+80) |
| `gr_bitmap_3d(vector3*, float, float, gr::Mode)` | 56611892 | 174063 | late_bosses-luminar-fight, writer-avoidance-axis-age, writer-pyrul_machival-machival-away, levels48, writer-pyrul_machival-machival-fight, late_bosses-luminar-console (+77) |
| `gr_clip_and_project_poly(int, gr_vertex**)` | 149486650 | 178958 | phoenix-stages, late_bosses-luminar-fight, phoenix-console, phoenix-porter-stages, serpent-console, combat-phoenix (+98) |
| `gr_line_3d_world(vector3 const*, vector3 const*, gr::Mode)` | 2305292 | 0 | writer-avoidance-axis-age, writer-avoidance-axis-v2, writer-gameplay-console |
| `gr_line_3d(gr_vertex*, gr_vertex*, gr::Mode)` | 2305292 | 0 | writer-avoidance-axis-age, writer-avoidance-axis-v2, writer-gameplay-console |
| `gr_line_quad_3d(vector3 const*, vector3 const*, float, gr::Mode)` | 498433 | 0 | phoenix-console, small_bosses-gsal-console, phoenix-dive, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, giant_salamanka-console (+40) |
| `gr_poly(int, gr_vertex**, gr::Mode, bool, float)` | 46535927 | 36683 | writer-avoidance-axis-age, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-blizzard-avoid, writer-avoidance-axis-v2 (+76) |
| `gr_set_use_buffered_alpha_polys(bool)` | 108 | 1 | load/exit only |
| `cmd_use_buffered_alpha_polys()` | 0 | 0 | **never** |
| `gr_bitmap_3d_oriented_quad_facing(vector3 const*, matrix const*, float, gr::Mode)` | 0 | 0 | **never** |
| `gr_draw_arrow_3d_between(float, float, float, float, float, float, int, int, int)` | 0 | 0 | **never** |
| `gr_draw_arrow_3d_points(float, float, float, float, float, float, int, int, int)` | 0 | 0 | **never** |
| `gr_draw_arrow_3d(vector3 const*, matrix const*, vector3 const*, gr::Mode)` | 0 | 0 | **never** |
| `gr_draw_axes_3d(vector3 const*, matrix const*, float)` | 0 | 0 | **never** |
| `gr_draw_sphere(vector3 const*, float, gr::Mode)` | 0 | 0 | **never** |
| `gr_line_3d_points(float, float, float, float, float, float, int, int, int)` | 0 | 0 | **never** |
| `gr_poly_project_to_screen(int, gr_vertex**, vector2*)` | 0 | 0 | **never** |

## vsdk/unnamed_gr_poly_0x5450c0.cpp

24 functions: 24 reached in some run, 23 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `gr_poly_alpha(unsigned char)` | 239874390 | 489165 | writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-machival-away, small_bosses-murod, writer-avoidance-axis-age, small_bosses-murod-stages (+77) |
| `gr_poly_begin(bool, float, int, bool, float)` | 156912903 | 164353 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-blizzard-avoid (+85) |
| `gr_poly_buffer_flush()` | 7253013 | 19393 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, late_bosses-luminar-fight, pyrul_machival-pyrul-console, writer-blizzard-avoid (+100) |
| `gr_poly_buffer_get_byte()` | 1091969472 | 1221407 | writer-avoidance-axis-age, small_bosses-murod-stages, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, small_bosses-murod (+77) |
| `gr_poly_buffer_get_data(void*, int)` | 45435133 | 36683 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, small_bosses-murod-stages, small_bosses-murod (+76) |
| `gr_poly_buffer_get_float()` | 405820141 | 254780 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, writer-blizzard-avoid, levels48 (+93) |
| `gr_poly_buffer_get_int()` | 45435133 | 36683 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, small_bosses-murod-stages, small_bosses-murod (+76) |
| `gr_poly_buffer_get_vector(vector3*)` | 175306198 | 112766 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, writer-blizzard-avoid, small_bosses-murod-stages (+80) |
| `gr_poly_buffer_put_byte(unsigned char)` | 1091969472 | 1221407 | writer-avoidance-axis-age, small_bosses-murod-stages, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, small_bosses-murod (+77) |
| `gr_poly_buffer_put_data(void const*, int)` | 45435133 | 36683 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, small_bosses-murod-stages, small_bosses-murod (+76) |
| `gr_poly_buffer_put_float(float)` | 405820141 | 254780 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, writer-blizzard-avoid, levels48 (+93) |
| `gr_poly_buffer_put_int(int)` | 45435133 | 36683 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, small_bosses-murod-stages, small_bosses-murod (+76) |
| `gr_poly_buffer_put_vector(vector3 const*)` | 175306198 | 112766 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, writer-blizzard-avoid, small_bosses-murod-stages (+80) |
| `gr_poly_buffer_skip(int)` | 984593756 | 723600 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, small_bosses-murod-stages, writer-blizzard-avoid (+78) |
| `gr_poly_clip_and_draw(unsigned char*, gr_multipass_vertex**, gr_multipass_vertex**)` | 105448472 | 161081 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-blizzard-avoid, writer-late_bosses-titus-exitto (+97) |
| `gr_poly_clip_edge(int, gr_multipass_vertex*, gr_multipass_vertex*)` | 47774186 | 73088 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-avoidance-axis-v2, khosani-lab (+90) |
| `gr_poly_clip_plane(int, gr_multipass_vertex**, gr_multipass_vertex**, int*, unsigned char*)` | 23887093 | 36544 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-avoidance-axis-v2, khosani-lab (+90) |
| `gr_poly_clip_planes(gr_multipass_vertex**, gr_multipass_vertex**, int*, unsigned char*)` | 19171698 | 29512 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, khosani-lab, writer-avoidance-axis-v2 (+92) |
| `gr_poly_end()` | 156912903 | 164353 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-blizzard-avoid (+85) |
| `gr_poly_reset_clip_verts()` | 108 | 1 | load/exit only |
| `gr_poly_rgb(unsigned char, unsigned char, unsigned char)` | 267680641 | 482061 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, small_bosses-murod, writer-late_bosses-titus-level, writer-blizzard-avoid, writer-avoidance-axis-age (+77) |
| `gr_poly_set_texture(gr::Mode, int, unsigned char, unsigned char, unsigned char, unsigned char, int)` | 163770080 | 164353 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-blizzard-avoid, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range (+85) |
| `gr_poly_uv(float, float)` | 541030000 | 511077 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-level, writer-blizzard-avoid (+99) |
| `gr_poly_vertex(gr_vertex*)` | 554534326 | 511077 | writer-avoidance-axis-age, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-level, writer-blizzard-avoid (+89) |

## vsdk/unnamed_jpeg_write_0x5565e0.cpp

1 functions: 0 reached in some run, 0 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `jpeg_write_file(char const*, unsigned char*, int, int)` | 0 | 0 | **never** |

## vsdk/unnamed_lights_0x51e070.cpp

41 functions: 20 reached in some run, 20 beyond load, 21 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `light_alloc()` | 1047495 | 2879 | khosani-lab, small_bosses-gsal-console, writer-pyrul_machival-pyrul-range, giant_salamanka-console, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away (+61) |
| `light_compare_brightness(void const*, void const*)` | 129483949 | 276717 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, pyrul_machival-machival-teleport, late_bosses-urath-console, writer-late_bosses-titus-exitto (+77) |
| `light_create_point(vector3 const*, float, float, float, float, float, float, bool)` | 1046219 | 2824 | khosani-lab, small_bosses-gsal-console, writer-pyrul_machival-pyrul-range, giant_salamanka-console, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away (+61) |
| `light_create_spot(vector3 const*, vector3 const*, float, float, float, float, float, float, float, float, bool, int, quaternion const*)` | 1276 | 60 | levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto |
| `light_delete(int)` | 1038301 | 2785 | khosani-lab, small_bosses-gsal-console, writer-pyrul_machival-pyrul-range, giant_salamanka-console, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away (+61) |
| `light_get(int)` | 2087072 | 5719 | khosani-lab, small_bosses-gsal-console, writer-pyrul_machival-pyrul-range, giant_salamanka-console, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away (+61) |
| `light_reset_all()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `light_set_all_enabled(bool)` | 14504 | 0 | writer-statscreen, ca_mesh-captures, inventory-shop |
| `light_set_ambient(float, float, float)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `light_set_spot_angles(int, float, float)` | 1276 | 60 | levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto |
| `light_transform_to_instance(light*)` | 43544191 | 142317 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+98) |
| `lights_collect_enabled()` | 17208058 | 63226 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away (+99) |
| `lights_pop_selection()` | 11932299 | 33605 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away (+99) |
| `lights_select_nearest(int, vector3 const*, float)` | 11932299 | 33605 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away (+99) |
| `lights_set_detail_flag(bool)` | 245 | 2 | levels48, characters-levels, localize-levels, camera-modes, cutscene-console, writer-late_bosses-titus-exitto (+1) |
| `lights_set_dynamic_enabled(bool)` | 245 | 2 | levels48, characters-levels, localize-levels, camera-modes, cutscene-console, writer-late_bosses-titus-exitto (+1) |
| `lights_set_max_per_object(int)` | 14749 | 2 | writer-statscreen, ca_mesh-captures, inventory-shop, levels48, characters-levels, localize-levels (+4) |
| `lights_shade_point(light*, vector3*, vector3 const*, vector3 const*, bool)` | 6518078393 | 8039443 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, pyrul_machival-machival-teleport (+97) |
| `lights_shade_vertices(unsigned char*, unsigned char*, unsigned char*, vector3 const*, vector3 const*, bool, bool, int)` | 1671695580 | 1911944 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, evil_joseph-fight, late_bosses-titus-console (+99) |
| `lights_transform_selection()` | 11270337 | 33605 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+99) |
| `gr_env_map_uv(float*, float*, vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `light_get_ambient(float*, float*, float*)` | 0 | 0 | **never** |
| `light_get_color(int, float*, float*, float*, float*)` | 0 | 0 | **never** |
| `light_get_pos(int, vector3*)` | 0 | 0 | **never** |
| `light_get_radius(int, float*, float*)` | 0 | 0 | **never** |
| `light_get_spot_angles(int, float*, float*)` | 0 | 0 | **never** |
| `light_get_spot_dir(int, vector3*)` | 0 | 0 | **never** |
| `light_is_dynamic(int)` | 0 | 0 | **never** |
| `light_is_enabled(int)` | 0 | 0 | **never** |
| `light_sample_projected_bitmap(float, float, int)` | 0 | 0 | **never** |
| `light_set_color(int, float, float, float, float)` | 0 | 0 | **never** |
| `light_set_dynamic(int, bool)` | 0 | 0 | **never** |
| `light_set_enabled(int, bool)` | 0 | 0 | **never** |
| `light_set_pos(int, vector3 const*)` | 0 | 0 | **never** |
| `light_set_radius(int, float, float)` | 0 | 0 | **never** |
| `light_set_spot_dir(int, vector3 const*)` | 0 | 0 | **never** |
| `lights_calc_point_specular_color(vector3 const*, vector3 const*, unsigned char*, unsigned char*, unsigned char*, float, float, bool)` | 0 | 0 | **never** |
| `lights_debug_draw()` | 0 | 0 | **never** |
| `lights_get_selected_info(int, vector3*, float*, float*, float*, float*, float*, bool*)` | 0 | 0 | **never** |
| `lights_get_selected(int)` | 0 | 0 | **never** |
| `lights_get_selection_count()` | 0 | 0 | **never** |

## vsdk/unnamed_poly_clip_0x5519c0.cpp

8 functions: 4 reached in some run, 4 beyond load, 4 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `plane_classify_point(plane const*, vector3 const*, float)` | 2456813008 | 4307309 | small_bosses-murod-stages, small_bosses-murod, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-fight, phoenix-console, late_bosses-luminar-fight (+98) |
| `polygon_clip_to_plane(int, vector3 const*, vector3*, plane const*)` | 85879447 | 185424 | late_bosses-luminar-fight, writer-pyrul_machival-pyrul-range, late_bosses-luminar-console, lateboss-luminar, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away (+99) |
| `polygon_clip_to_planes(int, vector3 const*, vector3*, plane const*, int)` | 16933076 | 33197 | late_bosses-luminar-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, late_bosses-luminar-console, lateboss-luminar (+99) |
| `polygon_touches_planes(int, vector3 const*, plane const*, int, float)` | 417764615 | 951094 | small_bosses-murod-stages, small_bosses-murod, phoenix-console, writer-cutscene-play, writer-blizzard-avoid, writer-pyrul_machival-pyrul-range (+96) |
| `polygon_any_point_in_front(int, vector3 const*, plane const*)` | 0 | 0 | **never** |
| `polygon_clip_2d(int, vector2 const*, int, vector2*, vector2*, vector2**)` | 0 | 0 | **never** |
| `sphere_inside_plane_volume(vector3 const*, float, plane*, int, float)` | 0 | 0 | **never** |
| `sphere_intersects_plane_volume(vector3 const*, float, plane*, int, float)` | 0 | 0 | **never** |

## vsdk/unnamed_poly_split_0x55f110.cpp

5 functions: 0 reached in some run, 0 beyond load, 5 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `float_strictly_between(float, float, float)` | 0 | 0 | **never** |
| `gr_poly_get_section(int, gr_multipass_vertex**, int, int, float*, float*, float*, float*)` | 0 | 0 | **never** |
| `gr_poly_split_at_tex_line(gr_poly_split_rec*, gr_poly_split_rec*, gr_poly_split_rec*, int, gr_tmapper_pass*, int, int, float)` | 0 | 0 | **never** |
| `gr_poly_split_edge_vertex(gr_multipass_vertex*, gr_multipass_vertex*, float, int, gr_tmapper_pass*)` | 0 | 0 | **never** |
| `gr_poly_split_sections_draw(int, gr_multipass_vertex**, int, gr_tmapper_pass*)` | 0 | 0 | **never** |

## vsdk/unnamed_vfx_channel_0x55b440.cpp

19 functions: 17 reached in some run, 17 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `fx_rec4c::clear()` | 2427 | 98 | levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-pyrul_machival-machival-away, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-fight (+46) |
| `fx_rec4c::get_transform(vfx_force_desc*, vfx_force_params*, float)` | 6710842 | 47642 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, ikaemos-hover, levels48 (+47) |
| `fx_rec4c::update(vfx_force_desc*, float)` | 5349933 | 38376 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, ikaemos-hover, levels48 (+47) |
| `vfx_channel::eval(int)` | 862667027 | 2925071 | khosani-lab, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, small_bosses-gsal-console, late_bosses-titus-console, lateboss-titus (+75) |
| `vfx_force_desc::get_channel64(int)` | 13421684 | 95284 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, ikaemos-hover, levels48 (+47) |
| `vfx_force_desc::get_channel70(int)` | 13421684 | 95284 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, ikaemos-hover, levels48 (+47) |
| `vfx_force_desc::get_channel7c(int)` | 13421684 | 95284 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, ikaemos-hover, levels48 (+47) |
| `vfx_force_desc::get_channel88(int)` | 13421684 | 95284 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, ikaemos-hover, levels48 (+47) |
| `vfx_force_desc::get_channel94(int)` | 13421684 | 95284 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, ikaemos-hover, levels48 (+47) |
| `vfx_force_desc::relocate(char*, char*)` | 1840 | 98 | levels48, writer-late_bosses-titus-level, ikaemos-hover, writer-late_bosses-titus-exitto, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away (+47) |
| `vfx_node_header::relocate(char*, char*)` | 35338 | 586 | levels48, writer-late_bosses-titus-level, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, writer-late_bosses-titus-exitto (+55) |
| `vfx_node::get_orient(int)` | 11258470 | 76752 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, ikaemos-hover, levels48 (+57) |
| `vfx_node::get_pos(int)` | 10699866 | 76752 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, ikaemos-hover, levels48 (+47) |
| `vfx_quat_channel::eval(int)` | 26117722 | 157248 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, ikaemos-hover, levels48 (+64) |
| `vfx_quat_channel::relocate(char*)` | 12048 | 213 | levels48, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, khosani-lab (+45) |
| `vfx_vec_channel::eval(int)` | 121763866 | 961992 | khosani-lab, small_bosses-gsal-console, giant_salamanka-console, serpent-porter-console, writer-late_bosses-titus-exitto, writer-pyrul_machival-machival-away (+61) |
| `vfx_vec_channel::relocate(char*)` | 135138 | 1442 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, khosani-lab, evil_joseph-fight, writer-pyrul_machival-pyrul-range, levels48 (+55) |
| `vfx_channel::clear()` | 0 | 0 | **never** |
| `vfx_channel::vfx_channel()` | 0 | 0 | **never** |

## vsdk/unnamed_vfx_dummy_0x55fc70.cpp

3 functions: 3 reached in some run, 3 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `fx_rec2c::reset()` | 1532 | 3 | writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, fx-firewall-areas, writer-avoidance-axis-age, writer-avoidance-axis-v2 (+51) |
| `fx_rec2c::update(vfx_dummy_desc*, float)` | 735256 | 1491 | fx-firewall-areas, writer-avoidance-axis-age, writer-avoidance-axis-v2, writer-pyrul_machival-pyrul-range, small_bosses-murod, tiger-fight (+51) |
| `vfx_dummy_desc::relocate(char*, char*)` | 1054 | 9 | writer-pyrul_machival-pyrul-range, khosani-lab, lateboss-pyrul, writer-pyrul_machival-machival-fight, phoenix-dive, phoenix-console (+50) |

## vsdk/unnamed_vfx_material_0x564d70.cpp

18 functions: 12 reached in some run, 12 beyond load, 6 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `vfx_base_tag::relocate(char*, char*)` | 2391 | 104 | levels48, characters-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, localize-levels, camera-modes |
| `vfx_camera_desc::get_transform(float, vector3*, quaternion*)` | 34008 | 0 | writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-exitto, fx-firewall-areas, phoenix-dive (+17) |
| `vfx_camera_desc::relocate(char*, char*)` | 66 | 1 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-pyrul_machival-machival-away, khosani-lab, writer-pyrul_machival-machival-fight, ai-machival-cast-point (+17) |
| `vfx_material::eval_curve34(float)` | 6932670 | 60 | serpent-stages, phoenix-dive, writer-avoidance-console, tiger-fight, fx-firewall-areas, serpent-console (+46) |
| `vfx_material::eval_curve44(float)` | 111726504 | 173637 | writer-avoidance-axis-age, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, late_bosses-luminar-fight, writer-late_bosses-titus-level, writer-blizzard-avoid (+82) |
| `vfx_material::eval_curve48(float)` | 68807474 | 189404 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, late_bosses-titus-console (+87) |
| `vfx_material::load_bitmaps(int)` | 19181 | 114 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto, khosani-lab (+49) |
| `vfx_material::relocate(char*, char*)` | 13365 | 115 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, small_bosses-murod-stages, evil_joseph-fight (+54) |
| `vfx_tex_layer::get_frame_bitmap_frac(float)` | 44929448 | 133600 | late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar, ai_combat-luminar-grab, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+52) |
| `vfx_tex_layer::get_frame_bitmap(float)` | 115590117 | 346780 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-avoidance-axis-age, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-blizzard-avoid (+88) |
| `vfx_tex_layer::load_bitmap(int)` | 38362 | 228 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto, khosani-lab (+49) |
| `vfx_tex_layer::relocate(char*)` | 26730 | 230 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, small_bosses-murod-stages, evil_joseph-fight (+54) |
| `vfx_material::reset()` | 0 | 0 | **never** |
| `vfx_material::vfx_material()` | 0 | 0 | **never** |
| `vfx_ptr_pair::vfx_ptr_pair()` | 0 | 0 | **never** |
| `vfx_stub_564f10()` | 0 | 0 | **never** |
| `vfx_stub_5653f0()` | 0 | 0 | **never** |
| `vfx_zero_record18::vfx_zero_record18()` | 0 | 0 | **never** |

# Sound

| Unit | Functions | Reached | Beyond load | Never |
|---|---|---|---|---|
| game/gamesound.cpp | 16 | 16 | 13 | 0 |
| vsdk/unnamed_ds_0x55bf90.cpp | 60 | 45 | 36 | 15 |
| vsdk/unnamed_ds3d_0x55ddb0.cpp | 6 | 2 | 1 | 4 |
| vsdk/unnamed_eax_0x521e40.cpp | 14 | 2 | 1 | 12 |
| vsdk/unnamed_snd_0x5204c0.cpp | 58 | 42 | 34 | 16 |
| vsdk/unnamed_sndstream_0x566560.cpp | 26 | 23 | 18 | 3 |
| vsdk/unnamed_sound_emitter_0x546150.cpp | 23 | 14 | 13 | 9 |

## game/gamesound.cpp

16 functions: 16 reached in some run, 13 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `feedback_play(int, int, vector3 const*)` | 2186 | 0 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-away, small_bosses-gsal-console (+53) |
| `game_play_sound(int, float, float, int, int)` | 547 | 3 | tentacle-grab-golems, levels48, gametarget-lab-interact, writer-goals_doors-locked-door, writer-statscreen, ca_mesh-captures (+31) |
| `lobj_face_get_surface(int, int)` | 10890 | 64 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, characters-levels, levels48, pyrul_machival-pyrul-console, writer-pyrul_machival-pyrul-range (+75) |
| `music_feedback_parse_tables()` | 108 | 1 | load/exit only |
| `music_find_by_name(char const*)` | 513 | 4 | levels48, characters-levels, cutscene-console, writer-late_bosses-titus-level, late_bosses-luminar-fight, localize-levels (+59) |
| `music_get_current()` | 120 | 1 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, cutscene-console, evil_joseph-fight, khosani-lab, avoidance-console-v2 (+31) |
| `music_is_playing()` | 1121 | 8 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, cutscene-console, khosani-lab, evil_joseph-fight (+61) |
| `music_play(int, bool)` | 639 | 5 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, characters-levels, cutscene-console, khosani-lab (+61) |
| `music_set_volume(float)` | 108 | 1 | load/exit only |
| `music_stop(int)` | 362 | 3 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, cutscene-console, khosani-lab, avoidance-console-v2 (+55) |
| `sound_play_2d(int, float)` | 65 | 0 | characterinfo-chain, conversation-merden, ca_mesh-captures, conversation-apothecary, inventory-shop, writer-goals_doors-locked-door (+2) |
| `sound_play_3d_at(int, vector3 const*)` | 23721 | 88 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, small_bosses-gsal-console, writer-late_bosses-titus-exitto (+78) |
| `sound_ref_load(sound_ref*, bool)` | 35402 | 407 | levels48, characters-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+47) |
| `surface_play_sound(int, int, vector3 const*)` | 3079 | 6 | writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-exitto, late_bosses-luminar-fight (+51) |
| `surface_sound_table_reset()` | 108 | 1 | load/exit only |
| `surfaces_parse_table(char const*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |

## vsdk/unnamed_ds_0x55bf90.cpp

60 functions: 45 reached in some run, 36 beyond load, 15 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ds_channel_init(int)` | 36190 | 162 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto (+74) |
| `ds_channel_is_playing(int)` | 960252 | 703 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, serpent-porter-console, writer-late_bosses-titus-level, phoenix-console (+88) |
| `ds_channel_release(int)` | 33190 | 130 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto (+74) |
| `ds_channel_unpause(int)` | 67 | 0 | ca_mesh-captures, inventory-shop, conversation-apothecary, writer-statscreen, screens-journal |
| `ds_channel_update_fade(int)` | 773920 | 18 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, serpent-porter-console, phoenix-console, writer-late_bosses-titus-level (+62) |
| `ds_close_buffers()` | 108 | 1 | load/exit only |
| `ds_close_channels()` | 108 | 1 | load/exit only |
| `ds_close()` | 216 | 2 | load/exit only |
| `ds_do_frame()` | 750338 | 1246 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+102) |
| `ds_duplicate_buffer(IDirectSoundBuffer*, int)` | 22984 | 91 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto, pyrul_machival-pyrul-console (+87) |
| `ds_find_buffer(char const*)` | 18061 | 199 | levels48, characters-levels, writer-late_bosses-titus-level, localize-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+51) |
| `ds_find_free_buffer(char const*)` | 34004 | 387 | levels48, characters-levels, writer-late_bosses-titus-level, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, small_bosses-murod-stages (+50) |
| `ds_find_free_channel(int)` | 24042 | 93 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto, levels48 (+87) |
| `ds_get_channel(int)` | 428887 | 1556 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-pyrul_machival-pyrul-range, ikaemos-hover, writer-tentacle-testmode, tentacle-fight (+84) |
| `ds_get_format(int, int*, int*, int*)` | 3476 | 42 | levels48, characters-levels, localize-levels, characterinfo-chains-console, camera-modes, vecquat-worldmap (+4) |
| `ds_get_frequency(int, unsigned int*)` | 10695 | 64 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, characters-levels, levels48, pyrul_machival-pyrul-console, writer-pyrul_machival-pyrul-range (+75) |
| `ds_init_buffers()` | 108 | 1 | load/exit only |
| `ds_init_channels()` | 108 | 1 | load/exit only |
| `ds_init_volume_table()` | 108 | 1 | load/exit only |
| `ds_init(HWND__*, int, int, int, bool, bool, bool)` | 108 | 1 | load/exit only |
| `ds_is_3d_buffer(IDirectSoundBuffer*)` | 22984 | 91 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto, pyrul_machival-pyrul-console (+87) |
| `ds_is_ds3d_enabled()` | 21734 | 84 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto, pyrul_machival-pyrul-console (+78) |
| `ds_is_eax_enabled()` | 108 | 1 | load/exit only |
| `ds_is_playing(int)` | 191365 | 740 | writer-pyrul_machival-pyrul-range, pyrul_machival-pyrul-console, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-tentacle-testmode, tentacle-fight (+82) |
| `ds_load_buffer_acm(int)` | 15483 | 186 | levels48, writer-late_bosses-titus-level, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, pyrul_machival-machival-teleport (+44) |
| `ds_load_buffer_data(int, bool)` | 15943 | 188 | levels48, writer-late_bosses-titus-level, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, pyrul_machival-machival-teleport (+49) |
| `ds_load_buffer(char const*, char const*, int, int, bool)` | 18061 | 199 | levels48, characters-levels, writer-late_bosses-titus-level, localize-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+51) |
| `ds_pause_all(int)` | 19 | 0 | writer-statscreen, conversation-apothecary, ca_mesh-captures, inventory-shop, gametarget-bag, items-shop-weapons (+3) |
| `ds_play_streamed(int, float, float, bool, float)` | 648 | 4 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, cutscene-console, evil_joseph-fight (+61) |
| `ds_play(int, float, float, int, int)` | 23394 | 91 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto, pyrul_machival-pyrul-console (+87) |
| `ds_set_eax_environment(char const*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `ds_set_frequency(int, unsigned int)` | 10695 | 64 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, characters-levels, levels48, pyrul_machival-pyrul-console, writer-pyrul_machival-pyrul-range (+75) |
| `ds_set_group_volume(int, float)` | 216 | 2 | load/exit only |
| `ds_set_pan(int, float)` | 43660 | 252 | ikaemos-hover, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, levels48 (+74) |
| `ds_set_volume(int, float)` | 166069 | 581 | writer-late_bosses-titus-level, writer-tentacle-testmode, writer-late_bosses-titus-exitto, tentacle-fight, ikaemos-hover, writer-pyrul_machival-pyrul-range (+80) |
| `ds_sound_release(int)` | 33221 | 280 | levels48, writer-late_bosses-titus-level, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, pyrul_machival-machival-teleport (+58) |
| `ds_stop_all()` | 292 | 2 | levels48, characters-levels, cutscene-console, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight (+34) |
| `ds_stop_fade(int, int)` | 5282 | 11 | writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-exitto, undead-rider (+62) |
| `ds_stop(int)` | 1121 | 15 | levels48, ikaemos-hover, writer-blizzard-avoid, writer-avoidance-axis-age, writer-avoidance-axis-v2, fx-firewall-areas (+76) |
| `ds_stream_open(int, int)` | 648 | 4 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, cutscene-console, evil_joseph-fight (+61) |
| `ds_stream_read_chunk(HMMIO__*, _MMCKINFO*, HACMSTREAM__*, IDirectSoundBuffer*, unsigned int)` | 648 | 4 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, cutscene-console, evil_joseph-fight (+61) |
| `ds_unload_buffer(int)` | 6487 | 40 | levels48, characters-levels, writer-late_bosses-titus-level, localize-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+57) |
| `ds_unpause_all()` | 19 | 0 | writer-statscreen, conversation-apothecary, ca_mesh-captures, inventory-shop, gametarget-bag, items-shop-weapons (+3) |
| `ds_volume_to_attenuation(float)` | 190098 | 635 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-tentacle-testmode, tentacle-fight, writer-pyrul_machival-pyrul-range, ikaemos-hover (+87) |
| `ds_wav_open(int)` | 15943 | 188 | levels48, writer-late_bosses-titus-level, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, pyrul_machival-machival-teleport (+49) |
| `ds_create_buffer(int)` | 0 | 0 | **never** |
| `ds_disable_3d_eax()` | 0 | 0 | **never** |
| `ds_disable_eax()` | 0 | 0 | **never** |
| `ds_eax_init()` | 0 | 0 | **never** |
| `ds_error_string(long)` | 0 | 0 | **never** |
| `ds_estimate_duration(int)` | 0 | 0 | **never** |
| `ds_fill_buffer(HMMIO__*, _MMCKINFO*, IDirectSoundBuffer*, unsigned int)` | 0 | 0 | **never** |
| `ds_get_3d_interface(IDirectSoundBuffer*, IDirectSound3DBuffer**)` | 0 | 0 | **never** |
| `ds_get_direct_sound()` | 0 | 0 | **never** |
| `ds_get_eax_property_set()` | 0 | 0 | **never** |
| `ds_get_num_playing_channels()` | 0 | 0 | **never** |
| `ds_get_primary_buffer()` | 0 | 0 | **never** |
| `ds_pause(int)` | 0 | 0 | **never** |
| `ds_play_3d(int, vector3 const*, vector3 const*, float, float, float, bool, int)` | 0 | 0 | **never** |
| `ds_unpause(int)` | 0 | 0 | **never** |

## vsdk/unnamed_ds3d_0x55ddb0.cpp

6 functions: 2 reached in some run, 1 beyond load, 4 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ds3d_close()` | 108 | 1 | load/exit only |
| `ds3d_update_listener(vector3 const*, vector3 const*, matrix const*)` | 702351 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `ds3d_init_listener()` | 0 | 0 | **never** |
| `ds3d_init(bool)` | 0 | 0 | **never** |
| `ds3d_release_listener()` | 0 | 0 | **never** |
| `ds3d_update_buffer(int, float, float, vector3 const*, vector3 const*)` | 0 | 0 | **never** |

## vsdk/unnamed_eax_0x521e40.cpp

14 functions: 2 reached in some run, 1 beyond load, 12 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `eax_close()` | 108 | 1 | load/exit only |
| `eax_load_props(char const*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `eax_buffer_init(IUnknown*)` | 0 | 0 | **never** |
| `eax_get_listener_props(EAXLISTENERPROPERTIES*)` | 0 | 0 | **never** |
| `eax_init()` | 0 | 0 | **never** |
| `eax_is_reverb_muted()` | 0 | 0 | **never** |
| `eax_mute_reverb()` | 0 | 0 | **never** |
| `eax_restore_reverb()` | 0 | 0 | **never** |
| `eax_save_props(char const*)` | 0 | 0 | **never** |
| `eax_set_decay_time(float)` | 0 | 0 | **never** |
| `eax_set_environment_by_name(char const*)` | 0 | 0 | **never** |
| `eax_set_environment(int)` | 0 | 0 | **never** |
| `eax_set_listener_props(EAXLISTENERPROPERTIES*)` | 0 | 0 | **never** |
| `eax_stub_ret_m1()` | 0 | 0 | **never** |

## vsdk/unnamed_snd_0x5204c0.cpp

58 functions: 42 reached in some run, 34 beyond load, 16 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `snd_calc_pan(vector3 const*)` | 188843 | 635 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-tentacle-testmode, tentacle-fight, writer-pyrul_machival-pyrul-range, ikaemos-hover (+87) |
| `snd_calc_rolloff(float, float, float)` | 21387 | 211 | levels48, characters-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, localize-levels, small_bosses-murod (+57) |
| `snd_calc_volume_3d(int, vector3 const*, float)` | 1487132 | 3885 | characters-levels, writer-tentacle-testmode, tentacle-fight, levels48, characterinfo-chains-console, writer-late_bosses-titus-level (+75) |
| `snd_change_listener(vector3*, vector3*, matrix*)` | 702351 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `snd_close()` | 216 | 2 | load/exit only |
| `snd_do_frame()` | 750338 | 1246 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+102) |
| `snd_file_exists(char const*)` | 20570 | 215 | levels48, characters-levels, localize-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, characterinfo-chains-console (+59) |
| `snd_free(int)` | 6601 | 40 | levels48, characters-levels, writer-late_bosses-titus-level, localize-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+57) |
| `snd_get_format(int, int*, int*, int*)` | 3476 | 42 | levels48, characters-levels, localize-levels, characterinfo-chains-console, camera-modes, vecquat-worldmap (+4) |
| `snd_get_frequency(int, unsigned int*)` | 10695 | 64 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, characters-levels, levels48, pyrul_machival-pyrul-console, writer-pyrul_machival-pyrul-range (+75) |
| `snd_get_handle(char const*, float, float, float, int, bool)` | 190200 | 1778 | levels48, characters-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, localize-levels, writer-pyrul_machival-machival-away (+64) |
| `snd_get_sound_info(int, snd_sound*)` | 1049 | 15 | levels48, ikaemos-hover, writer-avoidance-axis-age, writer-blizzard-avoid, writer-pyrul_machival-pyrul-range, writer-avoidance-axis-v2 (+77) |
| `snd_get_sound(int)` | 3476 | 42 | levels48, characters-levels, localize-levels, characterinfo-chains-console, camera-modes, vecquat-worldmap (+4) |
| `snd_get_volume(int, float)` | 24042 | 93 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto, levels48 (+87) |
| `snd_init_group_volumes()` | 108 | 1 | load/exit only |
| `snd_init_sounds()` | 216 | 2 | load/exit only |
| `snd_init(HWND__*, int, int, int, bool, bool, bool, bool)` | 108 | 1 | load/exit only |
| `snd_is_ds3d_enabled()` | 21734 | 84 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto, pyrul_machival-pyrul-console (+78) |
| `snd_is_eax_enabled()` | 108 | 1 | load/exit only |
| `snd_is_playing(int)` | 191365 | 740 | writer-pyrul_machival-pyrul-range, pyrul_machival-pyrul-console, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, writer-tentacle-testmode, tentacle-fight (+82) |
| `snd_level_page_in()` | 292 | 2 | levels48, characters-levels, cutscene-console, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight (+34) |
| `snd_level_release()` | 286 | 1 | levels48, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab (+60) |
| `snd_load(int, bool)` | 147552 | 1622 | levels48, characters-levels, localize-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, camera-modes (+15) |
| `snd_params_equal(snd_sound*, float, float, float)` | 180170 | 1713 | levels48, characters-levels, localize-levels, characterinfo-chains-console, camera-modes, party_inventory-strip (+42) |
| `snd_pause_all(int, int)` | 19 | 0 | writer-statscreen, conversation-apothecary, ca_mesh-captures, inventory-shop, gametarget-bag, items-shop-weapons (+3) |
| `snd_play_3d(int, vector3 const*, bool, int, int)` | 21738 | 84 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto, pyrul_machival-pyrul-console (+78) |
| `snd_play_looping(int, float, float, int, int)` | 911 | 15 | levels48, ikaemos-hover, writer-avoidance-axis-age, writer-blizzard-avoid, writer-avoidance-axis-v2, fx-firewall-areas (+74) |
| `snd_play_streamed_looping(int, float, float)` | 530 | 4 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, characters-levels, cutscene-console, khosani-lab (+61) |
| `snd_play_streamed(int, float, float)` | 118 | 1 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2, combat-phoenix (+30) |
| `snd_play(int, float, float, int, int)` | 22483 | 89 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto, pyrul_machival-pyrul-console (+82) |
| `snd_set_eax_environment(char const*)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `snd_set_frequency(int, int)` | 10695 | 64 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, characters-levels, levels48, pyrul_machival-pyrul-console, writer-pyrul_machival-pyrul-range (+75) |
| `snd_set_group_volume(int, float)` | 216 | 2 | load/exit only |
| `snd_set_pan(int, float)` | 43660 | 252 | ikaemos-hover, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, levels48 (+74) |
| `snd_set_volume(int, float)` | 166069 | 581 | writer-late_bosses-titus-level, writer-tentacle-testmode, writer-late_bosses-titus-exitto, tentacle-fight, ikaemos-hover, writer-pyrul_machival-pyrul-range (+80) |
| `snd_stop_all()` | 292 | 2 | levels48, characters-levels, cutscene-console, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight (+34) |
| `snd_stop_fade(int, int)` | 5282 | 11 | writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-exitto, undead-rider (+62) |
| `snd_stop(int)` | 1121 | 15 | levels48, ikaemos-hover, writer-blizzard-avoid, writer-avoidance-axis-age, writer-avoidance-axis-v2, fx-firewall-areas (+76) |
| `snd_unload(int)` | 6601 | 40 | levels48, characters-levels, writer-late_bosses-titus-level, localize-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+57) |
| `snd_unpause_all()` | 19 | 0 | writer-statscreen, conversation-apothecary, ca_mesh-captures, inventory-shop, gametarget-bag, items-shop-weapons (+3) |
| `sounds_parse_entry(TextFile*, int)` | 4752 | 44 | load/exit only |
| `sounds_parse_table()` | 108 | 1 | load/exit only |
| `snd_calc_duration(int)` | 0 | 0 | **never** |
| `snd_estimate_file_duration(int)` | 0 | 0 | **never** |
| `snd_get_duration(int)` | 0 | 0 | **never** |
| `snd_get_group_volume(int)` | 0 | 0 | **never** |
| `snd_get_num_playing_channels()` | 0 | 0 | **never** |
| `snd_get_rolloff(int)` | 0 | 0 | **never** |
| `snd_is_reverb_muted()` | 0 | 0 | **never** |
| `snd_mute_reverb()` | 0 | 0 | **never** |
| `snd_restore_reverb()` | 0 | 0 | **never** |
| `snd_set_group(int, int)` | 0 | 0 | **never** |
| `snd_set_volume_in_group(int, int, float)` | 0 | 0 | **never** |
| `snd_unload_all()` | 0 | 0 | **never** |
| `sound_emitter_calc_doppler_segment(int, vector3 const*, vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `sound_emitter_calc_doppler(int, vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `sound_emitter_calc_pan(vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `sound_emitter_calc_volume(int, vector3 const*, vector3 const*, float)` | 0 | 0 | **never** |

## vsdk/unnamed_sndstream_0x566560.cpp

26 functions: 23 reached in some run, 18 beyond load, 3 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `acm_close()` | 108 | 1 | load/exit only |
| `acm_convert(HACMSTREAM__*, void*, unsigned long, void*, unsigned long, unsigned long*, unsigned long*)` | 28194 | 209 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, evil_joseph-fight, writer-late_bosses-titus-exitto (+80) |
| `acm_driver_enum_callback(HACMDRIVERID__*, unsigned long long, unsigned long)` | 216 | 2 | load/exit only |
| `acm_init()` | 108 | 1 | load/exit only |
| `acm_stream_close(HACMSTREAM__*)` | 15483 | 186 | levels48, writer-late_bosses-titus-level, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, pyrul_machival-machival-teleport (+44) |
| `acm_stream_open(tWAVEFORMATEX*, tWAVEFORMATEX*, HACMSTREAM__**, int)` | 16131 | 188 | levels48, writer-late_bosses-titus-level, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight (+50) |
| `acm_stream_size_b(HACMSTREAM__*, unsigned long)` | 15483 | 186 | levels48, writer-late_bosses-titus-level, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, pyrul_machival-machival-teleport (+44) |
| `acm_stream_size(HACMSTREAM__*, unsigned long)` | 12720 | 30 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, phoenix-console (+101) |
| `snd_start_timer(int, int)` | 648 | 4 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, cutscene-console, evil_joseph-fight (+61) |
| `snd_stream_close_all()` | 108 | 1 | load/exit only |
| `snd_stream_fill_acm(int, unsigned int, unsigned int*)` | 12072 | 28 | writer-pyrul_machival-machival-away, levels48, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto (+101) |
| `snd_stream_find_free()` | 648 | 4 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, cutscene-console, evil_joseph-fight (+61) |
| `snd_stream_get_writable(int)` | 12084 | 29 | writer-pyrul_machival-machival-away, levels48, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, phoenix-console (+102) |
| `snd_stream_init()` | 108 | 1 | load/exit only |
| `snd_stream_kill_timer(snd_stream_slot*)` | 648 | 4 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, cutscene-console, evil_joseph-fight (+61) |
| `snd_stream_service(int)` | 12084 | 29 | writer-pyrul_machival-machival-away, levels48, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, phoenix-console (+102) |
| `snd_stream_start(int, int, bool)` | 648 | 4 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, cutscene-console, evil_joseph-fight (+61) |
| `snd_stream_stop(int)` | 648 | 4 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, cutscene-console, evil_joseph-fight (+61) |
| `snd_timer_proc(unsigned int, unsigned int, unsigned long long, unsigned long long, unsigned long long)` | 12084 | 29 | writer-pyrul_machival-machival-away, levels48, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, phoenix-console (+102) |
| `wav_close(HMMIO__**)` | 15943 | 188 | levels48, writer-late_bosses-titus-level, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, pyrul_machival-machival-teleport (+49) |
| `wav_descend_data(HMMIO__**, _MMCKINFO*, _MMCKINFO*)` | 16591 | 190 | levels48, writer-late_bosses-titus-level, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight (+50) |
| `wav_open(char const*, int, HMMIO__**, tWAVEFORMATEX**, tWAVEFORMATEX**, _MMCKINFO*)` | 15943 | 188 | levels48, writer-late_bosses-titus-level, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, pyrul_machival-machival-teleport (+49) |
| `wav_read(HMMIO__*, unsigned int, unsigned char*, _MMCKINFO*, unsigned int*)` | 28194 | 209 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, evil_joseph-fight, writer-late_bosses-titus-exitto (+80) |
| `snd_stream_fill_pcm(int, unsigned int, unsigned int*)` | 0 | 0 | **never** |
| `snd_stream_fill_silence(int, unsigned int)` | 0 | 0 | **never** |
| `snd_stream_rewind(int)` | 0 | 0 | **never** |

## vsdk/unnamed_sound_emitter_0x546150.cpp

23 functions: 14 reached in some run, 13 beyond load, 9 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `sound_create_emitter(int, int, int)` | 3476 | 42 | levels48, characters-levels, localize-levels, characterinfo-chains-console, camera-modes, vecquat-worldmap (+4) |
| `sound_emitter_delete(int, int)` | 3472 | 42 | levels48, characters-levels, localize-levels, characterinfo-chains-console, camera-modes, vecquat-worldmap (+4) |
| `sound_emitter_find_free()` | 3476 | 42 | levels48, characters-levels, localize-levels, characterinfo-chains-console, camera-modes, vecquat-worldmap (+4) |
| `sound_emitter_find_quietest()` | 1332 | 0 | writer-pyrul_machival-pyrul-range, pyrul_machival-pyrul-console |
| `sound_emitter_pause(int)` | 1447 | 19 | writer-cutscene-load, combat-phoenix, phoenix-console, phoenix-porter-stages, phoenix-stages, combat-golems (+38) |
| `sound_emitter_play(int)` | 2360 | 15 | writer-pyrul_machival-pyrul-range, pyrul_machival-pyrul-console, levels48, ikaemos-hover, writer-avoidance-axis-age, writer-blizzard-avoid (+77) |
| `sound_emitter_reset(int)` | 20772 | 212 | levels48, characters-levels, localize-levels, characterinfo-chains-console, camera-modes, vecquat-worldmap (+4) |
| `sound_emitter_stop(int, int)` | 1301909 | 3607 | characters-levels, writer-tentacle-testmode, tentacle-fight, characterinfo-chains-console, levels48, writer-late_bosses-titus-level (+68) |
| `sound_emitter_stub_false()` | 1466447 | 3888 | characters-levels, writer-tentacle-testmode, tentacle-fight, levels48, characterinfo-chains-console, writer-late_bosses-titus-level (+75) |
| `sound_emitter_unpause(int)` | 1373 | 0 | combat-phoenix, phoenix-console, phoenix-porter-stages, phoenix-stages, combat-golems, combat-skills (+52) |
| `sound_emitter_update_pan(int)` | 167109 | 596 | writer-late_bosses-titus-level, writer-tentacle-testmode, writer-late_bosses-titus-exitto, tentacle-fight, ikaemos-hover, writer-pyrul_machival-pyrul-range (+81) |
| `sound_emitter_update_position(int, vector3 const*, vector3 const*, float)` | 10668444 | 23236 | writer-tentacle-testmode, tentacle-fight, writer-late_bosses-titus-level, characters-levels, writer-late_bosses-titus-exitto, levels48 (+82) |
| `sound_emitter_update_volume(int, float)` | 1465398 | 3885 | characters-levels, writer-tentacle-testmode, tentacle-fight, levels48, characterinfo-chains-console, writer-late_bosses-titus-level (+75) |
| `sound_emitters_init()` | 108 | 1 | load/exit only |
| `sound_emitter_create_segment(int, vector3 const*, vector3 const*, int, int)` | 0 | 0 | **never** |
| `sound_emitter_get_frequency(int)` | 0 | 0 | **never** |
| `sound_emitter_get_repeat_delay(int)` | 0 | 0 | **never** |
| `sound_emitter_get_sound(int)` | 0 | 0 | **never** |
| `sound_emitter_set_frequency(int, int)` | 0 | 0 | **never** |
| `sound_emitter_set_pos_vel(int, vector3 const*, vector3 const*, vector3 const*, float)` | 0 | 0 | **never** |
| `sound_emitter_update_frequency(int)` | 0 | 0 | **never** |
| `sound_emitters_close()` | 0 | 0 | **never** |
| `sound_emitters_delete_all()` | 0 | 0 | **never** |

# Files, OS, input

| Unit | Functions | Reached | Beyond load | Never |
|---|---|---|---|---|
| game/summoner_cd.cpp | 6 | 5 | 1 | 1 |
| game/unnamed_input_0x4343a0.cpp | 10 | 10 | 10 | 0 |
| vsdk/cmdline.cpp | 16 | 9 | 0 | 7 |
| vsdk/debug.cpp | 2 | 0 | 0 | 2 |
| vsdk/file_packfile.cpp | 20 | 15 | 7 | 5 |
| vsdk/frametime.cpp | 13 | 6 | 5 | 7 |
| vsdk/memory.cpp | 19 | 13 | 12 | 6 |
| vsdk/norlsallocpool.cpp | 14 | 9 | 7 | 5 |
| vsdk/registry.cpp | 14 | 9 | 0 | 5 |
| vsdk/stringpool.cpp | 16 | 14 | 7 | 2 |
| vsdk/timer.cpp | 5 | 4 | 1 | 1 |
| vsdk/timestamp.cpp | 23 | 18 | 18 | 5 |
| vsdk/unnamed_build_stamp_0x52f450.cpp | 3 | 1 | 0 | 2 |
| vsdk/unnamed_crc32_0x5520d0.cpp | 4 | 3 | 2 | 1 |
| vsdk/unnamed_debug_stubs_0x531c10.cpp | 8 | 1 | 0 | 7 |
| vsdk/unnamed_exceptionhandler_0x5419a0.cpp | 8 | 0 | 0 | 8 |
| vsdk/unnamed_key_0x5093a0.cpp | 26 | 13 | 10 | 13 |
| vsdk/unnamed_linefile_0x558340.cpp | 14 | 0 | 0 | 14 |
| vsdk/unnamed_mouse_0x500a30.cpp | 28 | 18 | 12 | 10 |
| vsdk/unnamed_movie_0x5172f0.cpp | 4 | 0 | 0 | 4 |
| vsdk/unnamed_os_0x530b90.cpp | 23 | 14 | 6 | 9 |
| vsdk/unnamed_os_0x531bf0.cpp | 2 | 0 | 0 | 2 |
| vsdk/unnamed_time_format_0x532660.cpp | 1 | 0 | 0 | 1 |
| vsdk/unnamed_vfile_0x5128b0.cpp | 82 | 54 | 51 | 28 |
| vsdk/unnamed_vfile_array_0x544e50.cpp | 9 | 5 | 5 | 4 |
| vsdk/unnamed_vfile_rw_0x525720.cpp | 51 | 27 | 26 | 24 |

## game/summoner_cd.cpp

6 functions: 5 reached in some run, 1 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `cd_find_drive(char const*)` | 216 | 2 | load/exit only |
| `cd_has_level_data()` | 280 | 2 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `cd_select_drive()` | 108 | 1 | load/exit only |
| `cd_set_root(int)` | 216 | 2 | load/exit only |
| `CdCheck()` | 108 | 1 | load/exit only |
| `cd_prompt_disc2()` | 0 | 0 | **never** |

## game/unnamed_input_0x4343a0.cpp

10 functions: 10 reached in some run, 10 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `camera_key_extra_axis()` | 690472 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, serpent-porter-console (+99) |
| `camera_key_yaw()` | 690472 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, serpent-porter-console (+99) |
| `camera_key_zoom()` | 686879 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, serpent-porter-console (+99) |
| `camera_process_input(unsigned int*)` | 696555 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `cmd_slew()` | 2 | 0 | camera-modes |
| `input_drain_events()` | 702351 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `player_input_frame()` | 702351 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+100) |
| `player_read_mouse_input(unsigned int*)` | 696555 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+99) |
| `slew_mode_on()` | 4 | 0 | camera-modes |
| `slew_set_enabled(int)` | 2 | 0 | camera-modes |

## vsdk/cmdline.cpp

16 functions: 9 reached in some run, 0 beyond load, 7 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `cmdline_free()` | 108 | 1 | load/exit only |
| `cmdline_init(bool, int)` | 108 | 1 | load/exit only |
| `cmdline_match_params()` | 108 | 1 | load/exit only |
| `cmdline_parse(char*, bool, bool)` | 108 | 1 | load/exit only |
| `cmdline_split(char*, bool)` | 108 | 1 | load/exit only |
| `CmdLineParam::~CmdLineParam()` | 1512 | 14 | load/exit only |
| `CmdLineParam::CmdLineParam(char const*, char const*, bool)` | 1512 | 14 | load/exit only |
| `CmdLineParam::found()` | 972 | 9 | load/exit only |
| `CmdLineParam::free_arg()` | 2916 | 27 | load/exit only |
| `cmdline_check_unknown(char*)` | 0 | 0 | **never** |
| `cmdline_get_unclaimed_arg(int)` | 0 | 0 | **never** |
| `cmdline_reparse(char*, bool)` | 0 | 0 | **never** |
| `cmdline_take_argument(CmdLineParam*, int)` | 0 | 0 | **never** |
| `CmdLineParam::get_arg_float()` | 0 | 0 | **never** |
| `CmdLineParam::get_arg_int()` | 0 | 0 | **never** |
| `CmdLineParam::get_arg()` | 0 | 0 | **never** |

## vsdk/debug.cpp

2 functions: 0 reached in some run, 0 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `debug_error_deactivate_gr()` | 0 | 0 | **never** |
| `DebugError(char const*, int, char const*)` | 0 | 0 | **never** |

## vsdk/file_packfile.cpp

20 functions: 15 reached in some run, 7 beyond load, 5 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `packfile_add(char const*)` | 1380 | 11 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `packfile_alloc_directory(Packfile*)` | 1188 | 11 | load/exit only |
| `packfile_assign_offsets(Packfile*, int)` | 1188 | 11 | load/exit only |
| `packfile_check_header(Packfile*, packfile_header*)` | 1188 | 11 | load/exit only |
| `packfile_fclose(PackfileEntry*)` | 304829 | 2646 | levels48, characters-levels, localize-levels, camera-modes, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level (+57) |
| `packfile_find(char const*)` | 638012 | 5106 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, writer-late_bosses-titus-level (+42) |
| `packfile_fopen(PackfileEntry*)` | 304829 | 2646 | levels48, characters-levels, localize-levels, camera-modes, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level (+57) |
| `packfile_fread(void*, int, int, PackfileEntry*, int)` | 356678 | 3038 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, writer-cutscene-load (+40) |
| `packfile_fseek(PackfileEntry*, int, int)` | 2261 | 30 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, small_bosses-murod-stages, khosani-lab (+56) |
| `packfile_hash(char const*)` | 2013068 | 17838 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, writer-late_bosses-titus-level (+42) |
| `packfile_init()` | 108 | 1 | load/exit only |
| `packfile_load_hdd(Packfile*)` | 1188 | 11 | load/exit only |
| `packfile_lookup_insert(PackfileEntry*)` | 1375056 | 12732 | load/exit only |
| `packfile_read_directory(Packfile*, unsigned char*, int, int*)` | 43524 | 403 | load/exit only |
| `packfile_release_string_pool()` | 108 | 1 | load/exit only |
| `packfile_find_in_packfile(char const*, char const*, int*, int*)` | 0 | 0 | **never** |
| `packfile_find_packfile(char const*)` | 0 | 0 | **never** |
| `packfile_fstatus(PackfileEntry*)` | 0 | 0 | **never** |
| `packfile_load_cd(Packfile*)` | 0 | 0 | **never** |
| `packfile_read_whole_file(char*, int, char const*)` | 0 | 0 | **never** |

## vsdk/frametime.cpp

13 functions: 6 reached in some run, 5 beyond load, 7 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `decrease_animation_pause_counter()` | 19 | 0 | writer-statscreen, conversation-apothecary, ca_mesh-captures, inventory-shop, gametarget-bag, items-shop-weapons (+3) |
| `FrameDone()` | 750338 | 1246 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+102) |
| `frametime_initialize()` | 108 | 1 | load/exit only |
| `frametime_restore_limits()` | 114 | 0 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2, combat-phoenix (+54) |
| `frametime_set_limits(float, float)` | 114 | 0 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2, combat-phoenix (+54) |
| `increase_animation_pause_counter()` | 19 | 0 | writer-statscreen, conversation-apothecary, ca_mesh-captures, inventory-shop, gametarget-bag, items-shop-weapons (+3) |
| `decrease_frametime_pause_counter()` | 0 | 0 | **never** |
| `frametime_get_divisor()` | 0 | 0 | **never** |
| `frametime_get_limits(float*, float*)` | 0 | 0 | **never** |
| `frametime_set_divisor(float)` | 0 | 0 | **never** |
| `frametime_unlimit()` | 0 | 0 | **never** |
| `frametime_wait_us(int)` | 0 | 0 | **never** |
| `increase_frametime_pause_counter()` | 0 | 0 | **never** |

## vsdk/memory.cpp

19 functions: 13 reached in some run, 12 beyond load, 6 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `allocate_in_commonblock(int)` | 26901 | 244 | levels48, characters-levels, localize-levels, writer-cutscene-load, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level (+42) |
| `atexit_nop_512590()` | 108 | 1 | load/exit only |
| `deallocate_from_commonblock(void*)` | 26901 | 244 | levels48, characters-levels, localize-levels, writer-cutscene-load, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level (+42) |
| `get_current_mempool()` | 64164 | 461 | levels48, characters-levels, localize-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, camera-modes (+46) |
| `is_mempool_active()` | 6516 | 64 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, writer-cutscene-load (+22) |
| `Mempool::allocate_in_mempool(unsigned int)` | 533425 | 5731 | levels48, characters-levels, localize-levels, writer-cutscene-play, camera-modes, vecquat-worldmap (+7) |
| `Mempool::Copy(char*, int, char const*)` | 4559 | 42 | levels48, characters-levels, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, localize-levels, cutscene-console (+7) |
| `operator delete(void*)` | 113254 | 1092 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, characterinfo-chains-console (+31) |
| `operator delete[](void*)` | 81171 | 804 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, characterinfo-chains-console (+30) |
| `operator new(unsigned long long, char const*, int)` | 429567 | 3704 | levels48, characters-levels, localize-levels, writer-cutscene-play, camera-modes, small_bosses-murod-stages (+32) |
| `operator new(unsigned long long)` | 402666 | 3460 | levels48, characters-levels, localize-levels, writer-cutscene-play, camera-modes, small_bosses-murod-stages (+32) |
| `operator new[](unsigned long long, char const*, int)` | 26901 | 244 | levels48, characters-levels, localize-levels, writer-cutscene-load, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level (+42) |
| `set_current_mempool(Mempool*)` | 160519 | 1242 | levels48, characters-levels, localize-levels, camera-modes, writer-pyrul_machival-machival-away, small_bosses-murod-stages (+23) |
| `mem_report_close()` | 0 | 0 | **never** |
| `mem_report_indent()` | 0 | 0 | **never** |
| `mem_report_is_verbose()` | 0 | 0 | **never** |
| `mem_report_line(char const*, char const*, ...)` | 0 | 0 | **never** |
| `mem_report_open(char const*)` | 0 | 0 | **never** |
| `mem_report_unindent()` | 0 | 0 | **never** |

## vsdk/norlsallocpool.cpp

14 functions: 9 reached in some run, 7 beyond load, 5 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `NoRlsAllocPool::~NoRlsAllocPool()` | 744 | 7 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, writer-cutscene-load |
| `NoRlsAllocPool::AddBlock()` | 108 | 1 | load/exit only |
| `NoRlsAllocPool::Align()` | 409615 | 4986 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap |
| `NoRlsAllocPool::Alloc(int)` | 403927 | 4903 | levels48, characters-levels, localize-levels, camera-modes |
| `NoRlsAllocPool::Init(void*, int)` | 528 | 5 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, writer-cutscene-load |
| `NoRlsAllocPool::InitBlocks(int, bool)` | 108 | 1 | load/exit only |
| `NoRlsAllocPool::NoRlsAllocPool()` | 744 | 7 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, writer-cutscene-load |
| `NoRlsAllocPool::Release()` | 852 | 8 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, writer-cutscene-load |
| `NoRlsAllocPool::Reset()` | 5796 | 132 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap |
| `NoRlsAllocPool::AllocZeroed(int)` | 0 | 0 | **never** |
| `NoRlsAllocPool::GetUsed_thunk()` | 0 | 0 | **never** |
| `NoRlsAllocPool::GetUsed()` | 0 | 0 | **never** |
| `NoRlsAllocPool::Grow(void*, int)` | 0 | 0 | **never** |
| `NoRlsAllocPool::SetOffset(int)` | 0 | 0 | **never** |

## vsdk/registry.cpp

14 functions: 9 reached in some run, 0 beyond load, 5 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `os_registry_read_dword(char const*, char const*, unsigned long*, unsigned long)` | 540 | 5 | load/exit only |
| `os_registry_read_string_nodefault(char const*, char const*, char*)` | 108 | 1 | load/exit only |
| `os_registry_read_string(char const*, char const*, char*, char const*)` | 324 | 3 | load/exit only |
| `os_registry_read(char const*, char const*, void*, unsigned long)` | 972 | 9 | load/exit only |
| `os_registry_resolve_key(char*, char const*)` | 1404 | 13 | load/exit only |
| `os_registry_set_app_key(char const*, char const*)` | 108 | 1 | load/exit only |
| `os_registry_write_dword(char const*, char const*, unsigned long)` | 324 | 3 | load/exit only |
| `os_registry_write_string(char const*, char const*, char const*)` | 108 | 1 | load/exit only |
| `os_registry_write(char const*, char const*, unsigned long, void const*, unsigned long)` | 432 | 4 | load/exit only |
| `os_registry_delete(char const*, char const*)` | 0 | 0 | **never** |
| `os_registry_hkey_from_string(char const*)` | 0 | 0 | **never** |
| `os_registry_read_int(char const*, char const*, int*, int)` | 0 | 0 | **never** |
| `os_registry_read_String(char const*, char const*, String*)` | 0 | 0 | **never** |
| `os_registry_write_binary_int(char const*, char const*, int)` | 0 | 0 | **never** |

## vsdk/stringpool.cpp

16 functions: 14 reached in some run, 7 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `StringPool::~StringPool()` | 1620 | 15 | load/exit only |
| `StringPool::Add(char const*)` | 2587422 | 26259 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, characterinfo-chains-console (+5) |
| `StringPool::AddQuoted(TextFile*)` | 39204 | 363 | load/exit only |
| `StringPool::AddUnique(char const*)` | 1087105 | 10137 | levels48, characters-levels, localize-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, writer-pyrul_machival-machival-away (+45) |
| `StringPool::AddUniqueQuoted(TextFile*)` | 410184 | 3798 | load/exit only |
| `StringPool::Allocate(int)` | 604 | 5 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `StringPool::GetLength()` | 457 | 3 | levels48, characters-levels, cutscene-console, localize-levels, khosani-lab, writer-cutscene-load (+33) |
| `StringPool::Init(char*, int, bool)` | 1080 | 10 | load/exit only |
| `StringPool::Release()` | 2116 | 19 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `StringPool::Reset()` | 952 | 6 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2 (+57) |
| `StringPool::SetLength(unsigned int)` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `StringPool::StringPool()` | 432 | 4 | load/exit only |
| `StringPool::StringPool(char*, int, bool)` | 972 | 9 | load/exit only |
| `StringPool::StringPool(int)` | 216 | 2 | load/exit only |
| `StringPool::GetBuffer()` | 0 | 0 | **never** |
| `StringPool::GetRemaining()` | 0 | 0 | **never** |

## vsdk/timer.cpp

5 functions: 4 reached in some run, 1 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `read_tsc()` | 324 | 3 | load/exit only |
| `timer_close()` | 108 | 1 | load/exit only |
| `timer_get(int)` | 39754927 | 81837 | characters-levels, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-pyrul_machival-pyrul-range, pyrul_machival-pyrul-console (+98) |
| `timer_init()` | 108 | 1 | load/exit only |
| `timer_tsc_to_seconds(int)` | 0 | 0 | **never** |

## vsdk/timestamp.cpp

23 functions: 18 reached in some run, 18 beyond load, 5 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `DecrementPauseCounter()` | 192 | 1 | levels48, writer-statscreen, characters-levels, conversation-apothecary, localize-levels, ca_mesh-captures (+13) |
| `GameTimer::elapsed()` | 45630387 | 121560 | writer-pyrul_machival-pyrul-range, characters-levels, pyrul_machival-pyrul-console, levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+97) |
| `GameTimer::GameTimer()` | 8689873 | 80691 | khosani-lab, small_bosses-gsal-console, khosani-rooms, giant_salamanka-console, goals_doors-doors-v2, gametarget-lab-interact (+53) |
| `GameTimer::GetElapsedTime()` | 9573915 | 22071 | writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-fight, late_bosses-luminar-fight, writer-pyrul_machival-machival-away, small_bosses-gsal-console, giant_salamanka-console (+99) |
| `GameTimer::GetRemainingTime()` | 11787936 | 25958 | writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, late_bosses-luminar-fight, small_bosses-gsal-console, giant_salamanka-console (+99) |
| `GameTimer::invalidate()` | 68638086 | 278860 | pyrul_machival-pyrul-console, writer-pyrul_machival-pyrul-range, levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, late_bosses-luminar-fight (+98) |
| `GameTimer::reset()` | 68759 | 740 | levels48, characters-levels, localize-levels, pyrul_machival-pyrul-console, khosani-lab, camera-modes (+17) |
| `GameTimer::SetRandomTimeout(int, int)` | 792276 | 2103 | characters-levels, levels48, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-fight, pyrul_machival-pyrul-console, writer-pyrul_machival-machival-away (+93) |
| `GameTimer::SetTimeout(int)` | 4116905 | 9888 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range, writer-late_bosses-titus-exitto (+93) |
| `GameTimer::valid()` | 70338600 | 185504 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-pyrul_machival-pyrul-range, pyrul_machival-pyrul-console, levels48, evil_joseph-fight (+98) |
| `IncrementPauseCounter()` | 300 | 2 | levels48, writer-statscreen, characters-levels, conversation-apothecary, localize-levels, ca_mesh-captures (+13) |
| `RealtimeTimer::elapsed()` | 42647191 | 61275 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48, phoenix-console (+98) |
| `RealtimeTimer::GetRemainingTime()` | 546 | 0 | gametarget-mouse, tiger-fight, character_instance-turn-anims, khosani-lab, small_bosses-gsal-console, ai-save-knock (+18) |
| `RealtimeTimer::invalidate()` | 24 | 0 | ca_mesh-captures, inventory-shop, conversation-apothecary, screens-journal |
| `RealtimeTimer::RealtimeTimer()` | 34246 | 317 | writer-states-loadgame |
| `RealtimeTimer::SetTimeout(int)` | 1820872 | 3967 | writer-tentacle-testmode, tentacle-fight, writer-late_bosses-titus-level, characters-levels, writer-late_bosses-titus-exitto, levels48 (+82) |
| `RealtimeTimer::valid()` | 1440157 | 1679 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+102) |
| `UpdateTicker(int)` | 746178 | 1211 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `GameTimer::read(File*)` | 0 | 0 | **never** |
| `GameTimer::write(File*)` | 0 | 0 | **never** |
| `RealtimeTimer::GetElapsedTime()` | 0 | 0 | **never** |
| `RealtimeTimer::reset()` | 0 | 0 | **never** |
| `RealtimeTimer::SetRandomTimeout(int, int)` | 0 | 0 | **never** |

## vsdk/unnamed_build_stamp_0x52f450.cpp

3 functions: 1 reached in some run, 0 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `build_stamp_check()` | 108 | 1 | load/exit only |
| `build_stamp_get_name_String(String*)` | 0 | 0 | **never** |
| `build_stamp_get_name(char*, int)` | 0 | 0 | **never** |

## vsdk/unnamed_crc32_0x5520d0.cpp

4 functions: 3 reached in some run, 2 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `Crc32::init_table()` | 108 | 1 | load/exit only |
| `Crc32::init()` | 26166499 | 273902 | khosani-lab, small_bosses-gsal-console, giant_salamanka-console, khosani-rooms, levels48, goals_doors-doors-v2 (+19) |
| `Crc32::update(void const*, int)` | 26166499 | 273902 | khosani-lab, small_bosses-gsal-console, giant_salamanka-console, khosani-rooms, levels48, goals_doors-doors-v2 (+19) |
| `Crc32::get()` | 0 | 0 | **never** |

## vsdk/unnamed_debug_stubs_0x531c10.cpp

8 functions: 1 reached in some run, 0 beyond load, 7 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `debug_noop_cleanup()` | 108 | 1 | load/exit only |
| `debug_noop_disp_rate(int, char const*, unsigned char)` | 0 | 0 | **never** |
| `debug_noop_frame_end(int, int, int)` | 0 | 0 | **never** |
| `debug_noop_mp_frame()` | 0 | 0 | **never** |
| `debug_return_zero(int, char const*, int, unsigned char)` | 0 | 0 | **never** |
| `os_stub_ret_531c30()` | 0 | 0 | **never** |
| `os_stub_ret_531c40()` | 0 | 0 | **never** |
| `stricmp_wrapper(char const*, char const*)` | 0 | 0 | **never** |

## vsdk/unnamed_exceptionhandler_0x5419a0.cpp

8 functions: 0 reached in some run, 0 beyond load, 8 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `GetExceptionDescription(unsigned long)` | 0 | 0 | **never** |
| `GetFilePart(char*)` | 0 | 0 | **never** |
| `hprintf(void*, char const*, ...)` | 0 | 0 | **never** |
| `PrintTime(char*, _FILETIME)` | 0 | 0 | **never** |
| `RecordExceptionInfo(_EXCEPTION_POINTERS*, char const*)` | 0 | 0 | **never** |
| `RecordModuleList(void*)` | 0 | 0 | **never** |
| `RecordSystemInformation(void*)` | 0 | 0 | **never** |
| `ShowModuleInfo(void*, HINSTANCE__*)` | 0 | 0 | **never** |

## vsdk/unnamed_key_0x5093a0.cpp

26 functions: 13 reached in some run, 10 beyond load, 13 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `key_close()` | 108 | 1 | load/exit only |
| `key_down_time(int)` | 2758302 | 3104 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, serpent-porter-console (+99) |
| `key_flush()` | 511 | 4 | levels48, characters-levels, localize-levels, cutscene-console, undead-rider, writer-cutscene-load (+16) |
| `key_get_press_count(int)` | 746286 | 1209 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `key_init(int, bool)` | 108 | 1 | load/exit only |
| `key_inkey()` | 746286 | 1209 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `key_is_down(int)` | 2739836 | 3104 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, serpent-porter-console (+99) |
| `key_mark(int, int, int)` | 832 | 0 | characterinfo-chain, gametarget-lab-interact, writer-goals_doors-locked-door, writer-statscreen, writer-r5-console, writer-tour-ionaext (+68) |
| `key_msg_handler(unsigned int, unsigned long long, long long)` | 4015 | 34 | writer-pyrul_machival-machival-away, evil_joseph-fight, undead-rider, late_bosses-titus-console, writer-late_bosses-titus-exitto, ai-console (+91) |
| `key_numlock_fix()` | 108 | 1 | load/exit only |
| `key_on_keydown(int, int, int)` | 308 | 0 | writer-statscreen, writer-r5-console, writer-avoidance-console, avoidance-console-v2, writer-gameplay-console, gametarget-lab-interact (+64) |
| `key_on_keyup(int, int, int)` | 308 | 0 | writer-statscreen, writer-r5-console, writer-avoidance-console, avoidance-console-v2, writer-gameplay-console, gametarget-lab-interact (+64) |
| `key_remap_layout(int)` | 832 | 0 | characterinfo-chain, gametarget-lab-interact, writer-goals_doors-locked-door, writer-statscreen, writer-r5-console, writer-tour-ionaext (+68) |
| `key_clear(int)` | 0 | 0 | **never** |
| `key_disable_debug_modifier()` | 0 | 0 | **never** |
| `key_enable_debug_modifier()` | 0 | 0 | **never** |
| `key_get_release_count(int)` | 0 | 0 | **never** |
| `key_get_shift_status()` | 0 | 0 | **never** |
| `key_getch()` | 0 | 0 | **never** |
| `key_is_modifier(int)` | 0 | 0 | **never** |
| `key_numlock_is_on()` | 0 | 0 | **never** |
| `key_numlock_off()` | 0 | 0 | **never** |
| `key_numlock_on()` | 0 | 0 | **never** |
| `key_putkey(int)` | 0 | 0 | **never** |
| `key_queue_not_empty()` | 0 | 0 | **never** |
| `key_to_ascii(int)` | 0 | 0 | **never** |

## vsdk/unnamed_linefile_0x558340.cpp

14 functions: 0 reached in some run, 0 beyond load, 14 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `LineFile_create(char const*, bool, int)` | 0 | 0 | **never** |
| `LineFile_open(char const*, int)` | 0 | 0 | **never** |
| `LineFile_printf(LineFile*, char const*, ...)` | 0 | 0 | **never** |
| `LineFile::~LineFile()` | 0 | 0 | **never** |
| `LineFile::close()` | 0 | 0 | **never** |
| `LineFile::detect_eol()` | 0 | 0 | **never** |
| `LineFile::fill_buffer()` | 0 | 0 | **never** |
| `LineFile::flush()` | 0 | 0 | **never** |
| `LineFile::LineFile()` | 0 | 0 | **never** |
| `LineFile::open_read(char const*, int)` | 0 | 0 | **never** |
| `LineFile::open_write(char const*, bool, int)` | 0 | 0 | **never** |
| `LineFile::putc(char)` | 0 | 0 | **never** |
| `LineFile::read_line(char*, int)` | 0 | 0 | **never** |
| `LineFile::write(char const*)` | 0 | 0 | **never** |

## vsdk/unnamed_mouse_0x500a30.cpp

28 functions: 18 reached in some run, 12 beyond load, 10 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `clamp_int(int*, int, int)` | 1493596 | 2432 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `mouse_close()` | 108 | 1 | load/exit only |
| `mouse_di_close()` | 108 | 1 | load/exit only |
| `mouse_di_init()` | 108 | 1 | load/exit only |
| `mouse_flush()` | 512 | 4 | levels48, characters-levels, writer-statscreen, conversation-apothecary, localize-levels, ca_mesh-captures (+11) |
| `mouse_get_delta(int*, int*, int*)` | 1443606 | 1677 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `mouse_get_pos(int*, int*, int*)` | 1493903 | 2422 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `mouse_init(int, int)` | 108 | 1 | load/exit only |
| `mouse_is_down(int)` | 2562825 | 3352 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `mouse_mark_button(int, bool)` | 468 | 0 | characterinfo-chain, ca_mesh-captures, inventory-shop, screens-journal, small_bosses-murod-stages, small_bosses-murod (+23) |
| `mouse_move_to(int, int)` | 108 | 1 | load/exit only |
| `mouse_msg_handler(unsigned int, unsigned long long, long long)` | 4015 | 34 | writer-pyrul_machival-machival-away, evil_joseph-fight, undead-rider, late_bosses-titus-console, writer-late_bosses-titus-exitto, ai-console (+91) |
| `mouse_set_pos(int, int)` | 213 | 2 | load/exit only |
| `mouse_time_since_press(int)` | 546 | 0 | gametarget-mouse, tiger-fight, character_instance-turn-anims, khosani-lab, small_bosses-gsal-console, ai-save-knock (+18) |
| `mouse_update()` | 746798 | 1216 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `mouse_was_double_clicked(int)` | 1075 | 0 | conversation-apothecary, ca_mesh-captures, inventory-shop |
| `mouse_was_pressed(int)` | 1898068 | 2328 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, evil_joseph-fight, writer-late_bosses-titus-exitto, levels48 (+100) |
| `mouse_was_released(int)` | 685234 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, serpent-porter-console (+99) |
| `mouse_clear_clicks()` | 0 | 0 | **never** |
| `mouse_di_read()` | 0 | 0 | **never** |
| `mouse_get_press_count(int)` | 0 | 0 | **never** |
| `mouse_get_release_count(int)` | 0 | 0 | **never** |
| `mouse_is_hidden()` | 0 | 0 | **never** |
| `mouse_keep_centered_disable()` | 0 | 0 | **never** |
| `mouse_keep_centered_enable()` | 0 | 0 | **never** |
| `mouse_set_hidden(bool)` | 0 | 0 | **never** |
| `mouse_set_pos_xyz(int, int, int)` | 0 | 0 | **never** |
| `mouse_set_visible(bool)` | 0 | 0 | **never** |

## vsdk/unnamed_movie_0x5172f0.cpp

4 functions: 0 reached in some run, 0 beyond load, 4 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `movie_blit_frame(BINK*)` | 0 | 0 | **never** |
| `movie_d3d_surface_type(DDPIXELFORMAT const*)` | 0 | 0 | **never** |
| `movie_gl_release()` | 0 | 0 | **never** |
| `movie_play(char const*)` | 0 | 0 | **never** |

## vsdk/unnamed_os_0x530b90.cpp

23 functions: 14 reached in some run, 6 beyond load, 9 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `os_add_msg_handler(void (*)(unsigned int, unsigned long long, long long))` | 432 | 4 | load/exit only |
| `os_atexit_nop()` | 108 | 1 | load/exit only |
| `os_close_main_window()` | 108 | 1 | load/exit only |
| `os_create_window()` | 108 | 1 | load/exit only |
| `os_find_previous_instance()` | 108 | 1 | load/exit only |
| `os_find_window_callback(HWND__*, long long)` | 23524 | 218 | goals_doors-doors-v2 |
| `os_foreground()` | 746499 | 1211 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `os_get_main_wnd()` | 934363 | 1721 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, levels48, writer-late_bosses-titus-exitto (+102) |
| `os_init_window(int)` | 108 | 1 | load/exit only |
| `os_init(char const*, char const*)` | 108 | 1 | load/exit only |
| `os_poll()` | 746286 | 1212 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `os_pump_messages(int)` | 746286 | 1212 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `os_seed_random(int)` | 216 | 2 | load/exit only |
| `os_wndproc(HWND__*, unsigned int, unsigned long long, long long)` | 5959 | 52 | writer-pyrul_machival-machival-away, evil_joseph-fight, undead-rider, late_bosses-titus-console, writer-late_bosses-titus-exitto, ai-console (+91) |
| `cmd_sysinfo()` | 0 | 0 | **never** |
| `cpu_identify(int*, int*, int*, int*, int*, char*, int*)` | 0 | 0 | **never** |
| `cpu_read_tsc()` | 0 | 0 | **never** |
| `os_clipboard_get_text(char*, int)` | 0 | 0 | **never** |
| `os_set_window_title(char const*)` | 0 | 0 | **never** |
| `os_stub_ret_530c40()` | 0 | 0 | **never** |
| `os_stub_ret_530c50()` | 0 | 0 | **never** |
| `PrintSystemInfo(TextBuffer*, int, bool)` | 0 | 0 | **never** |
| `timer_wait(int)` | 0 | 0 | **never** |

## vsdk/unnamed_os_0x531bf0.cpp

2 functions: 0 reached in some run, 0 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `os_stub_ret_m1_531bf0()` | 0 | 0 | **never** |
| `os_stub_ret_m1_531c00()` | 0 | 0 | **never** |

## vsdk/unnamed_time_format_0x532660.cpp

1 functions: 0 reached in some run, 0 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `time_format_hms(int, char*)` | 0 | 0 | **never** |

## vsdk/unnamed_vfile_0x5128b0.cpp

82 functions: 54 reached in some run, 51 beyond load, 28 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `file_add_path(char const*, char const*)` | 21288 | 197 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, cutscene-console, evil_joseph-fight, khosani-lab, avoidance-console-v2 (+31) |
| `file_change_ext(char*, char const*, char const*)` | 5175 | 48 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, writer-cutscene-load (+24) |
| `file_find_files(file_find_list*, int, char const*, int, void*)` | 1 | 0 | writer-states-loadgame |
| `file_get_ext(char const*)` | 455687 | 3716 | levels48, characters-levels, localize-levels, camera-modes, writer-late_bosses-titus-exitto, writer-cutscene-load (+50) |
| `file_get_filename(char*, char const*)` | 638012 | 5106 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, writer-late_bosses-titus-level (+42) |
| `file_get_full_dir(int, char*)` | 291 | 2 | levels48, ai-save-knock, characters-levels, ai-savenow, localize-levels, camera-modes (+7) |
| `file_init(char const*, int)` | 108 | 1 | load/exit only |
| `file_make_dirs(char const*)` | 60 | 0 | ai-save-knock, ai-savenow |
| `file_make_path_dirs(int)` | 10 | 0 | ai-save-knock, ai-savenow |
| `file_make_path(int, char const*, char*)` | 8183341 | 73781 | levels48, characters-levels, localize-levels, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, cutscene-console (+65) |
| `file_path_id_valid(int)` | 312375185 | 2432024 | levels48, characters-levels, localize-levels, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, camera-modes (+47) |
| `file_remove_path(int)` | 115 | 0 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2, combat-phoenix (+54) |
| `file_set_cd_root(char const*)` | 216 | 2 | load/exit only |
| `file_shutdown()` | 108 | 1 | load/exit only |
| `file_strip_ext(char*, char const*)` | 14111 | 132 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, writer-cutscene-load (+22) |
| `File::~File()` | 694921 | 5465 | levels48, characters-levels, localize-levels, camera-modes, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level (+45) |
| `File::check_flags(int)` | 88901255 | 1014400 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, cutscene-console (+16) |
| `File::check_version(int)` | 192616225 | 2202362 | levels48, characters-levels, localize-levels, cutscene-console, writer-late_bosses-titus-exitto, writer-cutscene-play (+45) |
| `File::close()` | 305266 | 2650 | levels48, characters-levels, localize-levels, camera-modes, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level (+57) |
| `File::eof()` | 36716 | 406 | levels48, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, small_bosses-murod-stages (+41) |
| `File::error()` | 204415403 | 2362001 | levels48, characters-levels, localize-levels, cutscene-console, writer-late_bosses-titus-exitto, writer-cutscene-play (+39) |
| `File::File()` | 694921 | 5465 | levels48, characters-levels, localize-levels, camera-modes, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level (+45) |
| `File::find_at(char const*, PackfileEntry**, bool)` | 7888850 | 71789 | levels48, characters-levels, localize-levels, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, cutscene-console (+65) |
| `File::find_free_slot()` | 305266 | 2650 | levels48, characters-levels, localize-levels, camera-modes, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level (+57) |
| `File::find_in_path(char const*, int, PackfileEntry**, bool)` | 7888850 | 71789 | levels48, characters-levels, localize-levels, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, cutscene-console (+65) |
| `File::find(char const*, int)` | 638621 | 5111 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, writer-late_bosses-titus-level (+42) |
| `File::get_async_status()` | 1183 | 17 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, evil_joseph-fight, small_bosses-murod-stages (+41) |
| `File::get_full_path()` | 18061 | 199 | levels48, characters-levels, writer-late_bosses-titus-level, localize-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+51) |
| `File::get_packfile_path(char*, int*, int)` | 18061 | 199 | levels48, characters-levels, writer-late_bosses-titus-level, localize-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+51) |
| `File::get_version()` | 23012856 | 273610 | levels48, characters-levels, localize-levels, cutscene-console, camera-modes, vecquat-worldmap (+2) |
| `File::is_absolute_path(char const*)` | 638621 | 5111 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, writer-late_bosses-titus-level (+42) |
| `File::open_found(int)` | 452138 | 3710 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, writer-late_bosses-titus-exitto (+46) |
| `File::open(char const*, int, int)` | 452138 | 3710 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, writer-late_bosses-titus-exitto (+46) |
| `File::seek(int, int)` | 28246 | 267 | levels48, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, localize-levels, evil_joseph-fight (+50) |
| `File::set_version(int)` | 475 | 3 | levels48, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, cutscene-console, khosani-lab (+37) |
| `File::size(char const*, int)` | 80248 | 793 | levels48, characters-levels, localize-levels, camera-modes, small_bosses-murod-stages, small_bosses-murod (+30) |
| `File::tell()` | 51594 | 549 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, characterinfo-chains-console (+30) |
| `FileReader::attach_file(File*)` | 21027 | 254 | levels48, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+42) |
| `FileReader::attach_memory(void*, int)` | 13396 | 134 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+8) |
| `FileReader::eof()` | 29592 | 339 | levels48, characters-levels, localize-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, small_bosses-murod (+43) |
| `FileReader::error()` | 2746531 | 31690 | levels48, characters-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, khosani-lab, cutscene-console (+40) |
| `FileReader::FileReader()` | 35606 | 391 | levels48, characters-levels, localize-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, writer-pyrul_machival-machival-away (+49) |
| `FileReader::read_float()` | 614122 | 2780 | writer-cutscene-play, small_bosses-murod-stages, small_bosses-murod, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight (+24) |
| `FileReader::read_int()` | 11140810 | 129724 | levels48, characters-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, khosani-lab, cutscene-console (+39) |
| `FileReader::read_int16()` | 71793579 | 834744 | levels48, writer-late_bosses-titus-exitto, characters-levels, writer-late_bosses-titus-level, khosani-lab, small_bosses-murod-stages (+39) |
| `FileReader::read_int8()` | 11927782 | 139124 | levels48, writer-late_bosses-titus-exitto, characters-levels, writer-late_bosses-titus-level, khosani-lab, writer-pyrul_machival-machival-away (+39) |
| `FileReader::read_quaternion(quaternion*)` | 29592 | 339 | levels48, characters-levels, localize-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, small_bosses-murod (+43) |
| `FileReader::read_string(char*, int)` | 19435 | 223 | levels48, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, small_bosses-murod-stages, small_bosses-murod (+27) |
| `FileReader::read_uint16()` | 201538 | 2245 | levels48, characters-levels, localize-levels, small_bosses-murod-stages, small_bosses-murod, writer-cutscene-load (+19) |
| `FileReader::read_uint8()` | 954303 | 11613 | levels48, characters-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, small_bosses-murod, cutscene-console (+42) |
| `FileReader::read_vector(vector3*)` | 8274016 | 95446 | levels48, characters-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, khosani-lab, cutscene-console (+40) |
| `FileReader::read(void*, int)` | 152791 | 1730 | levels48, characters-levels, localize-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, small_bosses-murod (+43) |
| `vfile_lower_access_level()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `vfile_raise_access_level()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `file_chdir(char const*)` | 0 | 0 | **never** |
| `file_chdrive(int)` | 0 | 0 | **never** |
| `file_delete_all(int)` | 0 | 0 | **never** |
| `file_delete_small_files(char const*, int)` | 0 | 0 | **never** |
| `file_delete(char const*, int)` | 0 | 0 | **never** |
| `file_dir_exists(char const*)` | 0 | 0 | **never** |
| `file_exists_on_disk(char const*, int)` | 0 | 0 | **never** |
| `file_get_dir_string(int)` | 0 | 0 | **never** |
| `file_get_dir(int, char*)` | 0 | 0 | **never** |
| `file_get_path_string(int)` | 0 | 0 | **never** |
| `file_getcwd(char*, int)` | 0 | 0 | **never** |
| `file_list_files(file_find_list*, char const*)` | 0 | 0 | **never** |
| `file_make_cd_path(int, char const*, char*)` | 0 | 0 | **never** |
| `File::calc_crc32(unsigned int*, char const*, int)` | 0 | 0 | **never** |
| `File::check_stream_error()` | 0 | 0 | **never** |
| `File::clear_attributes(int, char const*, int)` | 0 | 0 | **never** |
| `File::Delete(char const*, int)` | 0 | 0 | **never** |
| `File::find_on_cd(char const*, int, bool)` | 0 | 0 | **never** |
| `File::get_attributes(char const*, int)` | 0 | 0 | **never** |
| `File::get_filename()` | 0 | 0 | **never** |
| `File::get_path_id()` | 0 | 0 | **never** |
| `File::is_in_packfile()` | 0 | 0 | **never** |
| `File::is_open()` | 0 | 0 | **never** |
| `File::make_backup(char const*, char const*, int)` | 0 | 0 | **never** |
| `File::set_attributes(int, char const*, int)` | 0 | 0 | **never** |
| `File::set_cipher_key(unsigned int)` | 0 | 0 | **never** |
| `FileReader::seek(int, int)` | 0 | 0 | **never** |
| `FileReader::tell()` | 0 | 0 | **never** |

## vsdk/unnamed_vfile_array_0x544e50.cpp

9 functions: 5 reached in some run, 5 beyond load, 4 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `file_read_int16_array(File*, short*, int)` | 58174 | 856 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, characterinfo-chains-console (+1) |
| `file_read_vector_array(File*, vector3*, int, int, vector3 const*)` | 142140 | 1921 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, characterinfo-chains-console (+1) |
| `file_sync_float_pair_array(File*, vector2*, int, int, vector2 const*)` | 58174 | 856 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, characterinfo-chains-console (+1) |
| `file_sync_int16_array(File*, short*, int)` | 58174 | 856 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, characterinfo-chains-console (+1) |
| `file_sync_vector_array(File*, vector3*, int, int, vector3 const*)` | 142140 | 1921 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, characterinfo-chains-console (+1) |
| `file_read_int_array(File*, int*, int)` | 0 | 0 | **never** |
| `file_write_int_array(File*, int const*, int)` | 0 | 0 | **never** |
| `file_write_int16_array(File*, short const*, int)` | 0 | 0 | **never** |
| `file_write_vector_array(File*, vector3 const*, int)` | 0 | 0 | **never** |

## vsdk/unnamed_vfile_rw_0x525720.cpp

51 functions: 27 reached in some run, 26 beyond load, 24 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `File::read_bool(int, bool)` | 389189 | 8631 | levels48, characters-levels, localize-levels, cutscene-console, camera-modes |
| `File::read_float(int, float)` | 25606484 | 318018 | levels48, characters-levels, localize-levels, writer-cutscene-play, camera-modes, vecquat-worldmap (+21) |
| `File::read_int(int, int)` | 34925951 | 539273 | levels48, characters-levels, localize-levels, cutscene-console, camera-modes, serpent-console (+15) |
| `File::read_int16(int, short)` | 66204591 | 698293 | levels48, characters-levels, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, cutscene-console, khosani-lab (+53) |
| `File::read_int8(int, char)` | 11705298 | 132406 | levels48, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, khosani-lab, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+53) |
| `File::read_line(char*, int, int)` | 24840 | 230 | load/exit only |
| `File::read_matrix(matrix*, int, matrix const*)` | 325342 | 5641 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap |
| `File::read_quaternion(quaternion*, int, quaternion const*)` | 32550 | 467 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-cutscene-play, writer-late_bosses-titus-level, writer-cutscene-load (+48) |
| `File::read_string_buf(char*, int, int, char const*)` | 722886 | 12027 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap |
| `File::read_string(char*, int, int, char const*)` | 19435 | 223 | levels48, characters-levels, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, small_bosses-murod-stages, small_bosses-murod (+27) |
| `File::read_uint(int, unsigned int)` | 174916 | 2571 | levels48, characters-levels, localize-levels, camera-modes, writer-cutscene-load, characterinfo-chains-console (+1) |
| `File::read_uint16(int, unsigned short)` | 29871482 | 374455 | levels48, characters-levels, localize-levels, vecquat-worldmap, camera-modes, cutscene-console (+5) |
| `File::read_uint8(int, unsigned char)` | 680852 | 8210 | levels48, writer-late_bosses-titus-exitto, writer-late_bosses-titus-level, cutscene-console, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight (+35) |
| `File::read_vector(vector3*, int, vector3 const*)` | 21607067 | 272490 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, characterinfo-chains-console (+32) |
| `File::read(void*, int, int, int)` | 192259931 | 2199481 | levels48, characters-levels, localize-levels, cutscene-console, writer-late_bosses-titus-exitto, writer-cutscene-play (+46) |
| `File::sync_bytes(void*, int, int)` | 383688 | 6275 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap |
| `File::sync_float(float*, int, float)` | 22294588 | 261183 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, writer-cutscene-load (+2) |
| `File::sync_int(int*, int, int)` | 12481547 | 144256 | levels48, characters-levels, localize-levels, cutscene-console, camera-modes, vecquat-worldmap (+2) |
| `File::sync_int16(short*, int, short)` | 11506428 | 136805 | levels48, characters-levels, localize-levels, cutscene-console, camera-modes, vecquat-worldmap (+2) |
| `File::sync_matrix(matrix*, int, matrix const*)` | 325342 | 5641 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap |
| `File::sync_quaternion(quaternion*, int, quaternion const*)` | 9002 | 325 | levels48, writer-cutscene-load, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, characterinfo-chains-console, characters-levels (+2) |
| `File::sync_string_buf(char*, int, int, char const*)` | 722880 | 12027 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap |
| `File::sync_uint(unsigned int*, int, unsigned int)` | 6 | 1 | levels48 |
| `File::sync_uint16(unsigned short*, int, unsigned short)` | 23718904 | 277851 | levels48, characters-levels, localize-levels, vecquat-worldmap, camera-modes, writer-cutscene-load (+2) |
| `File::sync_uint8(unsigned char*, int, unsigned char)` | 96496 | 2256 | levels48, characters-levels, cutscene-console, localize-levels |
| `File::sync_vector(vector3*, int, vector3 const*)` | 4424486 | 56157 | levels48, characters-levels, localize-levels, vecquat-worldmap, camera-modes, characterinfo-chains-console (+1) |
| `File::write(void const*, int)` | 5 | 0 | ai-save-knock, ai-savenow |
| `File::read_line_String(String*, int)` | 0 | 0 | **never** |
| `File::read_matrix43(matrix43*, int, matrix43 const*)` | 0 | 0 | **never** |
| `File::read_String_raw(File*, String*)` | 0 | 0 | **never** |
| `File::read_String(String*, int, char const*)` | 0 | 0 | **never** |
| `File::read_String8(String*, int, char const*)` | 0 | 0 | **never** |
| `File::sync_bool(bool*, int, bool)` | 0 | 0 | **never** |
| `File::sync_int8(char*, int, char)` | 0 | 0 | **never** |
| `File::sync_matrix43(matrix43*, int, matrix43 const*)` | 0 | 0 | **never** |
| `File::sync_String(String*, int, char const*)` | 0 | 0 | **never** |
| `File::write_bool(bool)` | 0 | 0 | **never** |
| `File::write_float(float)` | 0 | 0 | **never** |
| `File::write_int(int)` | 0 | 0 | **never** |
| `File::write_int16(short)` | 0 | 0 | **never** |
| `File::write_int8(char)` | 0 | 0 | **never** |
| `File::write_line(char const*, int)` | 0 | 0 | **never** |
| `File::write_matrix(matrix const*)` | 0 | 0 | **never** |
| `File::write_matrix43(matrix43 const*)` | 0 | 0 | **never** |
| `File::write_quaternion(quaternion const*)` | 0 | 0 | **never** |
| `File::write_string_z(char const*)` | 0 | 0 | **never** |
| `File::write_string(char const*, int)` | 0 | 0 | **never** |
| `File::write_uint(unsigned int)` | 0 | 0 | **never** |
| `File::write_uint16(unsigned short)` | 0 | 0 | **never** |
| `File::write_uint8(unsigned char)` | 0 | 0 | **never** |
| `File::write_vector(vector3 const*)` | 0 | 0 | **never** |

# The rest

| Unit | Functions | Reached | Beyond load | Never |
|---|---|---|---|---|
| game/summoner.cpp | 16 | 9 | 0 | 7 |
| game/unnamed_containers_0x489730.cpp | 4 | 3 | 3 | 1 |
| game/unnamed_cutscene_script_0x4ed050.cpp | 6 | 5 | 5 | 1 |
| game/unnamed_effectstream_0x440400.cpp | 14 | 14 | 12 | 0 |
| game/unnamed_gameseq_0x401000.cpp | 7 | 7 | 6 | 0 |
| game/unnamed_handleslots_0x4a3640.cpp | 4 | 4 | 2 | 0 |
| game/unnamed_level_complete_0x4b0960.cpp | 10 | 0 | 0 | 10 |
| game/unnamed_lobj_raycast_0x4ae890.cpp | 7 | 7 | 7 | 0 |
| game/unnamed_rand_levels_0x4ee840.cpp | 8 | 7 | 7 | 1 |
| vsdk/console.cpp | 18 | 14 | 10 | 4 |
| vsdk/unnamed_anim_track_0x550660.cpp | 13 | 12 | 12 | 1 |
| vsdk/unnamed_bezier_0x558a30.cpp | 15 | 3 | 3 | 12 |
| vsdk/unnamed_bitarray_0x55bd80.cpp | 10 | 1 | 1 | 9 |
| vsdk/unnamed_floatmath_0x542500.cpp | 20 | 3 | 3 | 17 |
| vsdk/unnamed_ix_0x53ac20.cpp | 35 | 10 | 10 | 25 |
| vsdk/unnamed_lfsr_0x559db0.cpp | 3 | 0 | 0 | 3 |
| vsdk/unnamed_movement_0x531d20.cpp | 4 | 3 | 3 | 1 |
| vsdk/unnamed_perlin_0x546d00.cpp | 6 | 4 | 1 | 2 |
| vsdk/unnamed_vif_0x5329f0.cpp | 15 | 13 | 12 | 2 |

## game/summoner.cpp

16 functions: 9 reached in some run, 0 beyond load, 7 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `cmdline_read_params()` | 108 | 1 | load/exit only |
| `game_cleanup()` | 108 | 1 | load/exit only |
| `game_shutdown_systems()` | 108 | 1 | load/exit only |
| `GameInit()` | 108 | 1 | load/exit only |
| `LoadSettings()` | 108 | 1 | load/exit only |
| `MainLoop()` | 108 | 1 | load/exit only |
| `setup_data_paths()` | 108 | 1 | load/exit only |
| `summoner_cfg_load()` | 108 | 1 | load/exit only |
| `WinMain` | 108 | 1 | load/exit only |
| `cmd_gamma()` | 0 | 0 | **never** |
| `cmd_play_sound()` | 0 | 0 | **never** |
| `cmd_stop_sound()` | 0 | 0 | **never** |
| `console_sound_stop()` | 0 | 0 | **never** |
| `launch_updater()` | 0 | 0 | **never** |
| `modern_crash_filter(_EXCEPTION_POINTERS*)` | 0 | 0 | **never** |
| `summoner_cfg_save()` | 0 | 0 | **never** |

## game/unnamed_containers_0x489730.cpp

4 functions: 3 reached in some run, 3 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `container_obj_create(vector3 const*, float)` | 416 | 22 | levels48, fx-firewall-areas, writer-late_bosses-titus-exitto, writer-avoidance-axis-age, writer-late_bosses-titus-level, khosani-rooms (+11) |
| `containers_free_all()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `containers_reset()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `obj_mark_for_delete(void*)` | 0 | 0 | **never** |

## game/unnamed_cutscene_script_0x4ed050.cpp

6 functions: 5 reached in some run, 5 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `cutscene_script_entries_frame()` | 693859 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, levels48 (+98) |
| `cutscene_script_is_active()` | 1005982 | 1580 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, evil_joseph-fight, writer-late_bosses-titus-exitto, late_bosses-luminar-fight (+98) |
| `cutscene_script_load(char const*)` | 120 | 1 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, cutscene-console, evil_joseph-fight, khosani-lab, avoidance-console-v2 (+31) |
| `cutscene_script_table()` | 548213 | 776 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, levels48, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tiger-hp (+98) |
| `cutscene_script_unload()` | 234 | 1 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, khosani-lab, avoidance-console-v2, combat-phoenix (+54) |
| `cutscene_script_rewind_actors()` | 0 | 0 | **never** |

## game/unnamed_effectstream_0x440400.cpp

14 functions: 14 reached in some run, 12 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `effect_stream_finish_entry()` | 1183 | 17 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, evil_joseph-fight, small_bosses-murod-stages (+41) |
| `effect_stream_flush()` | 281 | 2 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+5) |
| `effect_stream_init()` | 108 | 1 | load/exit only |
| `effect_stream_next()` | 2366 | 34 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, evil_joseph-fight, small_bosses-murod-stages (+41) |
| `effect_stream_open_current()` | 1183 | 17 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, evil_joseph-fight, small_bosses-murod-stages (+41) |
| `effect_stream_pop_mempool()` | 2366 | 34 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, evil_joseph-fight, small_bosses-murod-stages (+41) |
| `effect_stream_push_mempool(Mempool*)` | 2366 | 34 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, evil_joseph-fight, small_bosses-murod-stages (+41) |
| `effect_stream_queue_add(char const*, Mempool*, void*)` | 1183 | 17 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, evil_joseph-fight, small_bosses-murod-stages (+41) |
| `effect_stream_queue_contains(char const*)` | 1183 | 17 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, evil_joseph-fight, small_bosses-murod-stages (+41) |
| `effect_stream_reset()` | 1464 | 19 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, evil_joseph-fight, small_bosses-murod-stages (+42) |
| `effect_stream_start()` | 1183 | 17 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, evil_joseph-fight, small_bosses-murod-stages (+41) |
| `effect_stream_update()` | 2647 | 36 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, evil_joseph-fight, small_bosses-murod-stages (+42) |
| `effects_read_all_bases()` | 108 | 1 | load/exit only |
| `file_type_from_ext(char const*)` | 3549 | 51 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, evil_joseph-fight, small_bosses-murod-stages (+41) |

## game/unnamed_gameseq_0x401000.cpp

7 functions: 7 reached in some run, 6 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `gameseq_get_next_state()` | 173 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+5) |
| `gameseq_get_prev_state()` | 616 | 4 | levels48, characters-levels, localize-levels, cutscene-console, writer-cutscene-load, writer-late_bosses-titus-level (+6) |
| `gameseq_get_state()` | 746337 | 1212 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |
| `gameseq_init()` | 108 | 1 | load/exit only |
| `gameseq_set_state(int)` | 553 | 4 | levels48, characters-levels, cutscene-console, localize-levels, writer-cutscene-load, writer-help-state (+7) |
| `GameStateSwap()` | 553 | 4 | levels48, characters-levels, cutscene-console, localize-levels, writer-cutscene-load, writer-help-state (+7) |
| `GameTick()` | 746178 | 1211 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, phoenix-console (+102) |

## game/unnamed_handleslots_0x4a3640.cpp

4 functions: 4 reached in some run, 2 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `handle_slot_release(int)` | 79198 | 318 | tiger-hp, tiger-console, evil_joseph-fight, levels48, late_bosses-luminar-fight, tentacle-fight (+31) |
| `handle_slot::handle_slot()` | 864 | 8 | load/exit only |
| `handle_slots_reset_thunk()` | 108 | 1 | load/exit only |
| `handle_slots_reset()` | 281 | 2 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+5) |

## game/unnamed_level_complete_0x4b0960.cpp

10 functions: 0 reached in some run, 0 beyond load, 10 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `mp_handle_combat_sequence(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_difficulty_complete(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_handle_level_complete(unsigned char*, void*)` | 0 | 0 | **never** |
| `mp_level_complete_check()` | 0 | 0 | **never** |
| `mp_level_find_boss()` | 0 | 0 | **never** |
| `mp_mark_difficulty_complete(int)` | 0 | 0 | **never** |
| `mp_mark_level_complete(int)` | 0 | 0 | **never** |
| `mp_send_difficulty_complete(int)` | 0 | 0 | **never** |
| `mp_send_level_complete(int)` | 0 | 0 | **never** |
| `mp_send_living_combat(int, int, unsigned char, move_info*, unsigned char, unsigned char, bool)` | 0 | 0 | **never** |

## game/unnamed_lobj_raycast_0x4ae890.cpp

7 functions: 7 reached in some run, 7 beyond load, 0 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `lighting_sample_stub(int, int, float const*, unsigned char*, unsigned char*, unsigned char*)` | 3339157 | 2920 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, tentacle-fight (+95) |
| `lobj_ray_test_faces(s3d_face*, s3d_geometry*, int, lobj_ray*, lobj_hit*)` | 359754007 | 2037756 | levels48, writer-avoidance-axis-age, writer-avoidance-axis-v2, characters-levels, tiger-hp, writer-blizzard-avoid (+78) |
| `lobj_ray_test_geometry(s3d_face*, s3d_geometry*, int, lobj_ray*, lobj_hit*)` | 360632423 | 2037756 | levels48, writer-avoidance-axis-age, writer-avoidance-axis-v2, characters-levels, tiger-hp, writer-blizzard-avoid (+78) |
| `lobj_raycast_all(lobj_ray*, lobj_hit*)` | 27265 | 468 | levels48, characters-levels, localize-levels, camera-modes, vecquat-worldmap, ca_mesh-captures (+1) |
| `lobj_raycast_bsp(s3d_geom_block*, void*, s3d_geometry*, int, lobj_ray*, lobj_hit*)` | 59705552 | 354856 | levels48, writer-avoidance-axis-age, characters-levels, writer-avoidance-axis-v2, late_bosses-luminar-fight, tiger-hp (+45) |
| `lobj_raycast(int, lobj_ray*, lobj_hit*, bool)` | 182763315 | 2818357 | levels48, characters-levels, localize-levels, late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar (+14) |
| `lobj_sphere_test_faces(s3d_face*, s3d_geometry*, int, lobj_ray*, lobj_hit*)` | 878416 | 2640 | writer-avoidance-axis-age, fx-firewall-areas, writer-avoidance-axis-v2, writer-blizzard-avoid, levels48, small_bosses-murod (+55) |

## game/unnamed_rand_levels_0x4ee840.cpp

8 functions: 7 reached in some run, 7 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ls_rand_desertnite01_init()` | 1 | 0 | levels48 |
| `ls_rand_grassland01_init()` | 1 | 1 | levels48 |
| `ls_rand_grasslandnite01_init()` | 1 | 0 | levels48 |
| `ls_rand_hillsnite01_init()` | 1 | 0 | levels48 |
| `ls_rand_iceland01_init()` | 2 | 0 | levels48 |
| `ls_rand_orenia01_init()` | 1 | 0 | levels48 |
| `ls_rand_orenianite01_init()` | 1 | 0 | levels48 |
| `ls_rand_grassland01_action(dialogue_action*)` | 0 | 0 | **never** |

## vsdk/console.cpp

18 functions: 14 reached in some run, 10 beyond load, 4 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `build_char_types()` | 108 | 1 | load/exit only |
| `console_command::console_command(char const*, char const*, void (*)())` | 16092 | 149 | load/exit only |
| `console_printf(char const*, ...)` | 1 | 0 | writer-spells-summon-console |
| `console_set_font(int)` | 108 | 1 | load/exit only |
| `execute_command_line(char const*)` | 211 | 0 | writer-r5-console, writer-avoidance-console, avoidance-console-v2, writer-gameplay-console, ai-console, phoenix-console (+52) |
| `get_next_char()` | 3161 | 0 | writer-r5-console, writer-avoidance-console, avoidance-console-v2, writer-gameplay-console, writer-doors-console, ai-console (+52) |
| `get_token()` | 590 | 0 | writer-r5-console, writer-avoidance-console, avoidance-console-v2, writer-gameplay-console, ai-console, phoenix-console (+52) |
| `init_char_types(int)` | 108 | 1 | load/exit only |
| `make_lowercase_token()` | 590 | 0 | writer-r5-console, writer-avoidance-console, avoidance-console-v2, writer-gameplay-console, ai-console, phoenix-console (+52) |
| `print_to_console(char const*, int)` | 169 | 2 | writer-avoidance-console, avoidance-console-v2, writer-r5-console, ai-console, writer-gameplay-console, visibility_states-precalc (+46) |
| `process_command(int)` | 590 | 0 | writer-r5-console, writer-avoidance-console, avoidance-console-v2, writer-gameplay-console, ai-console, phoenix-console (+52) |
| `read_word()` | 318 | 0 | avoidance-console-v2, writer-avoidance-console, writer-r5-console, ai-console, writer-doors-console, writer-gameplay-console (+52) |
| `set_command_line(char*)` | 211 | 0 | writer-r5-console, writer-avoidance-console, avoidance-console-v2, writer-gameplay-console, ai-console, phoenix-console (+52) |
| `skip_whitespace()` | 590 | 0 | writer-r5-console, writer-avoidance-console, avoidance-console-v2, writer-gameplay-console, ai-console, phoenix-console (+52) |
| `cmd_print_to_file()` | 0 | 0 | **never** |
| `cmd_script()` | 0 | 0 | **never** |
| `load_script(char const*)` | 0 | 0 | **never** |
| `read_quoted_string()` | 0 | 0 | **never** |

## vsdk/unnamed_anim_track_0x550660.cpp

13 functions: 12 reached in some run, 12 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `anim_track_eval_pos_bezier(anim_track*, vector3*, int, int, float)` | 108656828 | 142627 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, evil_joseph-fight, phoenix-console (+97) |
| `anim_track_interp_rotation(anim_track*, quaternion*, int, int, float, bool)` | 120228931 | 157958 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, evil_joseph-fight, phoenix-console (+97) |
| `anim_track::calc_pos_controls(int)` | 1814 | 22 | writer-cutscene-play, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, writer-cutscene-load, khosani-lab (+48) |
| `anim_track::calc_rot_tangents(int, bool)` | 2215 | 20 | writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, ai-machival-cast-point, writer-cutscene-play, evil_joseph-fight, khosani-lab (+48) |
| `anim_track::eval_scale_bezier(vector3*, int, int, float)` | 1059324 | 401 | writer-avoidance-axis-v2, writer-avoidance-axis-age, fx-firewall-areas, tiger-fight, writer-pyrul_machival-pyrul-range, combat-golems (+25) |
| `anim_track::get_position(int)` | 120228931 | 157958 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, evil_joseph-fight, phoenix-console (+97) |
| `anim_track::get_rot_time_range(int*, int*)` | 1310 | 20 | writer-cutscene-play, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, small_bosses-murod-stages, lateboss-evil_urath (+47) |
| `anim_track::get_rotation(int, bool)` | 120228931 | 157958 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, evil_joseph-fight, phoenix-console (+97) |
| `anim_track::get_scale(int)` | 6865466 | 29620 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, writer-avoidance-axis-age, fx-firewall-areas (+95) |
| `anim_track::init_tangents(bool)` | 699 | 10 | writer-cutscene-play, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, evil_joseph-fight, small_bosses-murod-stages, lateboss-evil_urath (+47) |
| `anim_track::relocate(char*)` | 10402 | 298 | levels48, writer-late_bosses-titus-level, fx-firewall-areas, writer-avoidance-axis-age, writer-avoidance-axis-v2, writer-late_bosses-titus-exitto (+50) |
| `tcb_ease(float, float, float)` | 115126328 | 142325 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, evil_joseph-fight, phoenix-console (+97) |
| `anim_track::calc_scale_controls(int)` | 0 | 0 | **never** |

## vsdk/unnamed_bezier_0x558a30.cpp

15 functions: 3 reached in some run, 3 beyond load, 12 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `spline::eval(vector3*, float)` | 443 | 0 | ai_combat-summons |
| `spline::set_points(int, vector3 const*)` | 443 | 0 | ai_combat-summons |
| `spline::spline(int, vector3 const*)` | 443 | 0 | ai_combat-summons |
| `bezier_bernstein3(int, float)` | 0 | 0 | **never** |
| `bezier::bezier()` | 0 | 0 | **never** |
| `bezier::bezier(int, vector3**)` | 0 | 0 | **never** |
| `bezier::blend(int, int, float)` | 0 | 0 | **never** |
| `bezier::eval(vector3*, float)` | 0 | 0 | **never** |
| `bezier::set_points_array(int, vector3 const*)` | 0 | 0 | **never** |
| `bezier::set_points(int, vector3**)` | 0 | 0 | **never** |
| `bezier4::bezier4()` | 0 | 0 | **never** |
| `bezier4::bezier4(vector3 const*, vector3 const*, vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `bezier4::eval(vector3*, float)` | 0 | 0 | **never** |
| `factorial(int)` | 0 | 0 | **never** |
| `spline::spline()` | 0 | 0 | **never** |

## vsdk/unnamed_bitarray_0x55bd80.cpp

10 functions: 1 reached in some run, 1 beyond load, 9 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `BitArray::get(int)` | 9402859 | 29620 | writer-late_bosses-titus-level, writer-late_bosses-titus-exitto, late_bosses-titus-console, lateboss-titus, writer-avoidance-axis-age, fx-firewall-areas (+91) |
| `BitArray::~BitArray()` | 0 | 0 | **never** |
| `BitArray::all_equal(unsigned int, bool)` | 0 | 0 | **never** |
| `BitArray::alloc_from_pool(NoRlsAllocPool*, int)` | 0 | 0 | **never** |
| `BitArray::alloc(int, bool)` | 0 | 0 | **never** |
| `BitArray::attach(void*, int)` | 0 | 0 | **never** |
| `BitArray::BitArray()` | 0 | 0 | **never** |
| `BitArray::fill(bool)` | 0 | 0 | **never** |
| `BitArray::free()` | 0 | 0 | **never** |
| `BitArray::set(int, int)` | 0 | 0 | **never** |

## vsdk/unnamed_floatmath_0x542500.cpp

20 functions: 3 reached in some run, 3 beyond load, 17 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `atan2_fast(float, float)` | 11441264 | 14877 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, evil_joseph-fight, writer-late_bosses-titus-level, khosani-lab, writer-late_bosses-titus-exitto (+98) |
| `frand_range(float, float)` | 5948075 | 18654 | late_bosses-luminar-fight, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range, late_bosses-luminar-console, lateboss-luminar (+74) |
| `frand()` | 7108453 | 22343 | late_bosses-luminar-fight, late_bosses-luminar-console, lateboss-luminar, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, writer-pyrul_machival-pyrul-range (+75) |
| `cross_2d(float, float, float, float)` | 0 | 0 | **never** |
| `fast_inv_sqrt(float)` | 0 | 0 | **never** |
| `fast_sqrt_refined(float)` | 0 | 0 | **never** |
| `fast_sqrt_tables_init()` | 0 | 0 | **never** |
| `fast_sqrt(float)` | 0 | 0 | **never** |
| `float_format_buf(char*, float, int)` | 0 | 0 | **never** |
| `float_near_ptr_value(float, float const*)` | 0 | 0 | **never** |
| `float_ptr_near_value(float const*, float)` | 0 | 0 | **never** |
| `float_ptr_not_near_equal_val(float const*, float)` | 0 | 0 | **never** |
| `float_ptrs_near_equal(float const*, float const*)` | 0 | 0 | **never** |
| `float_ptrs_not_near_equal(float const*, float const*)` | 0 | 0 | **never** |
| `float_to_int_round(float)` | 0 | 0 | **never** |
| `float_val_not_near_equal_ptr(float, float const*)` | 0 | 0 | **never** |
| `float_wrapper::get()` | 0 | 0 | **never** |
| `float_wrapper::set(float)` | 0 | 0 | **never** |
| `frand_chance_in_n_tries(float, float)` | 0 | 0 | **never** |
| `sqrt_abs(float)` | 0 | 0 | **never** |

## vsdk/unnamed_ix_0x53ac20.cpp

35 functions: 10 reached in some run, 10 beyond load, 25 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `ix_linesegment_boundingbox(vector3 const*, vector3 const*, vector3 const*, vector3 const*, vector3*)` | 1869675 | 2250 | writer-avoidance-axis-age, fx-firewall-areas, writer-avoidance-axis-v2, small_bosses-murod, levels48, writer-blizzard-avoid (+55) |
| `ix_point_in_polygon(vector3 const*, int, vector3**, plane*)` | 260509508 | 1189516 | levels48, writer-avoidance-axis-age, characters-levels, phoenix-stages, phoenix-console, pyrul_machival-pyrul-console (+72) |
| `ix_point_linesegment(vector3 const*, vector3 const*, vector3 const*, vector3*)` | 2230352 | 3143 | writer-pyrul_machival-machival-fight, writer-pyrul_machival-machival-away, tentacle-fight, writer-tentacle-testmode, writer-late_bosses-titus-exitto, phoenix-console (+96) |
| `ix_ray_plane(ix_ray*, plane*, vector3*)` | 187 | 0 | gametarget-mouse |
| `ix_ray_polygon(ix_hit*, vector3 const*, vector3 const*, vector3 const*, vector3 const*)` | 264253115 | 1201872 | levels48, writer-avoidance-axis-age, characters-levels, phoenix-stages, phoenix-console, pyrul_machival-pyrul-console (+73) |
| `ix_slab_clip(vector3 const*, vector3 const*, vector3 const*)` | 3729222 | 4446 | writer-avoidance-axis-age, fx-firewall-areas, writer-avoidance-axis-v2, small_bosses-murod, levels48, writer-blizzard-avoid (+55) |
| `ix_sphere_polygon_edge(vector3*, vector3 const*, vector3 const*, float, vector3 const*, vector3 const*, float*, float)` | 23178 | 148 | writer-blizzard-avoid, levels48, fx-firewall-areas, writer-pyrul_machival-pyrul-range, small_bosses-murod, writer-pyrul_machival-machival-fight (+36) |
| `ix_sphere_polygon_plane(vector3*, vector3 const*, vector3 const*, float, vector3 const*, vector3 const*, float*, float*)` | 660663 | 761 | writer-avoidance-axis-age, fx-firewall-areas, writer-avoidance-axis-v2, small_bosses-murod, writer-blizzard-avoid, levels48 (+55) |
| `ix_sphere_polygon(vector3*, vector3 const*, vector3 const*, float, int, vector3**, float*)` | 623225 | 750 | writer-avoidance-axis-age, fx-firewall-areas, writer-avoidance-axis-v2, small_bosses-murod, levels48, writer-blizzard-avoid (+55) |
| `seg2d_intersect(vector2 const*, vector2 const*, vector2, vector2)` | 823 | 0 | writer-pyrul_machival-pyrul-range, pyrul_machival-pyrul-console, writer-blizzard-avoid, fx-firewall-areas, undead-rider, ai_move-turn-anims (+2) |
| `ix_boundingbox_boundingbox(vector3 const*, vector3 const*, vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `ix_box_oriented_box_oriented(float const (*) [4], vector3 const*, vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `ix_line_line(plane const*, plane const*, ix_ray*)` | 0 | 0 | **never** |
| `ix_linesegment_box_oriented(vector3 const*, matrix const*, vector3 const*, vector3 const*, vector3 const*, vector3*)` | 0 | 0 | **never** |
| `ix_linesegment_plane_front_t(vector3 const*, vector3 const*, plane*, float*)` | 0 | 0 | **never** |
| `ix_linesegment_plane_t(ix_hit*, vector3 const*, vector3 const*, plane*)` | 0 | 0 | **never** |
| `ix_linesegment_sphere_chord_length(vector3 const*, vector3 const*, vector3 const*, float)` | 0 | 0 | **never** |
| `ix_linesegment_sphere(vector3*, vector3 const*, vector3 const*, vector3 const*, float)` | 0 | 0 | **never** |
| `ix_linesegment_triangle_front(ix_ray*, vector3**, plane*, vector3*, float*)` | 0 | 0 | **never** |
| `ix_point_boundingbox(vector3 const*, vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `ix_point_box_oriented(vector3 const*, vector3 const*, matrix const*, vector3 const*)` | 0 | 0 | **never** |
| `ix_point_sphere_tangent(vector3 const*, vector3 const*, float, float*, float*, float*)` | 0 | 0 | **never** |
| `ix_ray_boundingbox(vector3 const*, vector3 const*, vector3 const*, vector3 const*, vector3*)` | 0 | 0 | **never** |
| `ix_ray_box_oriented(ix_ray*, vector3 const*, matrix const*, vector3 const*, vector3*)` | 0 | 0 | **never** |
| `ix_ray_closest_point_t(vector3 const*, ix_ray*, vector3*)` | 0 | 0 | **never** |
| `ix_ray_parallelogram(ix_ray*, ix_ray*, vector3 const*, vector3*, float*)` | 0 | 0 | **never** |
| `ix_ray_plane_point_b(ix_ray*, plane*, vector3*)` | 0 | 0 | **never** |
| `ix_ray_plane_point(ix_ray*, vector3**, plane*, vector3*, float*)` | 0 | 0 | **never** |
| `ix_ray_plane_t(ix_ray*, plane*, float*)` | 0 | 0 | **never** |
| `ix_ray_quad(ix_ray*, vector3*, vector3*, vector3*, vector3*, vector3*, float*)` | 0 | 0 | **never** |
| `ix_ray_sphere(vector3*, float*, ix_ray*, float, vector3 const*, float)` | 0 | 0 | **never** |
| `ix_sphere_boundingbox(vector3 const*, float, vector3 const*, vector3 const*)` | 0 | 0 | **never** |
| `ix_sphere_box_oriented(vector3 const*, float, vector3 const*, matrix const*, vector3 const*)` | 0 | 0 | **never** |
| `ix_sphere_plane_front(vector3 const*, vector3 const*, float, plane*, float*, vector3*)` | 0 | 0 | **never** |
| `ix_sphere_sphere(vector3 const*, vector3 const*, float, float)` | 0 | 0 | **never** |

## vsdk/unnamed_lfsr_0x559db0.cpp

3 functions: 0 reached in some run, 0 beyond load, 3 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `lfsr_cipher::crypt(void*, int)` | 0 | 0 | **never** |
| `lfsr_cipher::get_key(unsigned int*)` | 0 | 0 | **never** |
| `lfsr_cipher::set_key(unsigned int const*)` | 0 | 0 | **never** |

## vsdk/unnamed_movement_0x531d20.cpp

4 functions: 3 reached in some run, 3 beyond load, 1 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `movement_init(float, float, float, float)` | 1 | 0 | camera-modes |
| `movement_read_controls(vector3*, matrix*, float)` | 300 | 0 | camera-modes |
| `smooth_approach_exp(float, float, float, float, float*, float*)` | 1800 | 0 | camera-modes |
| `cmd_movement_vel_change()` | 0 | 0 | **never** |

## vsdk/unnamed_perlin_0x546d00.cpp

6 functions: 4 reached in some run, 1 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `perlin_init()` | 28 | 1 | load/exit only |
| `perlin_noise3(vector3)` | 20225837 | 646488 | stealth-skills, characters-levels, conversation-merden, characterinfo-chains-console, levels48, writer-spells-summon-console (+14) |
| `perlin_normalize2(float*)` | 7168 | 256 | load/exit only |
| `perlin_normalize3(float*)` | 7168 | 256 | load/exit only |
| `perlin_noise1(float)` | 0 | 0 | **never** |
| `perlin_noise2(vector2)` | 0 | 0 | **never** |

## vsdk/unnamed_vif_0x5329f0.cpp

15 functions: 13 reached in some run, 12 beyond load, 2 never.

| Function | Calls (scenarios) | Load (max of the load-and-exit runs) | Beyond load in |
|---|---|---|---|
| `reloc_ptr(void*, char*)` | 137121 | 1598 | levels48, writer-pyrul_machival-machival-away, writer-pyrul_machival-machival-fight, khosani-lab, writer-late_bosses-titus-level, writer-pyrul_machival-pyrul-range (+54) |
| `vfx_desc21c::load_bitmap(int)` | 1325 | 59 | levels48, khosani-lab, phoenix-console, writer-pyrul_machival-pyrul-range, phoenix-dive, giant_salamanka-console (+35) |
| `vfx_desc21c::relocate(char*)` | 1145 | 59 | levels48, writer-pyrul_machival-pyrul-range, writer-pyrul_machival-machival-fight, khosani-lab, writer-pyrul_machival-machival-away, lateboss-pyrul (+24) |
| `vif_compact_particles()` | 6 | 0 | phoenix-console, giant_salamanka-console, khosani-lab, phoenix-dive, small_bosses-gsal-console |
| `vif_curve__evaluate(vif_curve const*, float, bool)` | 501734 | 375 | writer-pyrul_machival-pyrul-range, phoenix-console, lateboss-pyrul, phoenix-dive, small_bosses-gsal-console, pyrul_machival-pyrul-console (+53) |
| `vif_draw_particles(vfx_inst21c*, vfx_desc21c*)` | 400997 | 375 | writer-pyrul_machival-pyrul-range, lateboss-pyrul, phoenix-console, pyrul_machival-pyrul-console, phoenix-dive, writer-spells-summon-console (+53) |
| `vif_emitter_spawn_point(vector3*, vif_spawn_path const*, float)` | 2060 | 0 | ai_combat-summons, phoenix-dive, phoenix-porter-stages |
| `vif_emitter_update(vfx_inst21c*, vfx_desc21c*, int, vector3 const*, matrix const*, int)` | 398868 | 375 | writer-pyrul_machival-pyrul-range, lateboss-pyrul, phoenix-console, pyrul_machival-pyrul-console, phoenix-dive, writer-spells-summon-console (+53) |
| `vif_instantiate_level(vfx_desc21c*, bool)` | 1159 | 59 | levels48, phoenix-console, writer-pyrul_machival-pyrul-range, giant_salamanka-console, small_bosses-gsal-console, phoenix-dive (+43) |
| `vif_record_get_bounds(vfx_desc21c*, vector3*, float*)` | 1107994 | 3110 | tentacle-fight, writer-tentacle-testmode, writer-pyrul_machival-pyrul-range, combat-golems, tentacle-grab-golems, combat-skills (+54) |
| `vif_record_release(vfx_inst21c*, vfx_desc21c*)` | 1159 | 59 | levels48, phoenix-console, writer-pyrul_machival-pyrul-range, giant_salamanka-console, small_bosses-gsal-console, phoenix-dive (+43) |
| `vif_records_reset()` | 108 | 1 | load/exit only |
| `vif_reset_all()` | 172 | 1 | levels48, characters-levels, localize-levels, camera-modes, characterinfo-chains-console, cutscene-console (+4) |
| `vif_min_nonzero_float(vif_curve const*)` | 0 | 0 | **never** |
| `vif_stub_ret_533c60()` | 0 | 0 | **never** |

# Never reached, with a reason

Per never-reached function, the reason found by scanning `src/decomp` and `src/rust/pathfinding/src` for its name (comments and prototypes skipped) and placing each reference in the function that contains it (llvm-cov's line ranges of the measured units). **Inferred**: a name match is not proof of a call (member names in particular can belong to another class), and "not measured" callers are in units outside this build's list (the Rust-ported units, `modern/`, `experimental/`).

## Level scripts (133)

| Unit | Function | Reason | Detail |
|---|---|---|---|
| level_script_catacombs.cpp | `ls_carados_intro_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (lsf_carados_cutscene); the event or trigger never came |
| level_script_catacombs.cpp | `ls_catacombs_lobj_state(char const*)` | callers never reached | every caller is itself never reached: ls_catacombs_use |
| level_script_catacombs.cpp | `ls_catacombs_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3096 |
| level_script_catacombs.cpp | `lsf_catacombs_flag_iona_comment()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: lsf_maindoor_open |
| level_script_courtyard.cpp | `ls_lenele1c_flece_intro_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (lsf_lenele1c_flag_found_flece); the event or trigger never came |
| level_script_courtyard.cpp | `ls_lenele1c_flece_intro_p2_cs_end()` | callers never reached | every caller is itself never reached: ls_lenele1c_flece_intro_cs_end |
| level_script_courtyard.cpp | `ls_lenele1c_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3101 |
| level_script_courtyard.cpp | `ls_lenele1d_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3102 |
| level_script_courtyard.cpp | `ls_lenele1e_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3103 |
| level_script_eleh.cpp | `ls_eleh_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3124 |
| level_script_eleh.cpp | `ls_eleh_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3124 |
| level_script_ikaemosl2.cpp | `ls_ikaemosbottomint2_jekhar_remark()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_ikaemosbottomint2_frame |
| level_script_ikaemosu.cpp | `ls_ikaemos_pking_intro_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (lsf_ikaemos_found_boss); the event or trigger never came |
| level_script_ikaemosu.cpp | `ls_ikaemostopint_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3107 |
| level_script_iona_ext2.cpp | `ls_ionaext02_rosalind_remark()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_ionaext02_frame |
| level_script_ionaext.cpp | `ls_ionaext_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3110 |
| level_script_ionaext.cpp | `ls_ionaext_rosl_intro_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (lsf_iona_ext_found_rosalind); the event or trigger never came |
| level_script_jadetemple.cpp | `jt_lose_item(char const*, char*)` | callers never reached | every caller is itself never reached: ls_jadetemple_action |
| level_script_jadetemple.cpp | `ls_jadetemple_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3129 |
| level_script_jadetemple.cpp | `ls_jadetemple_finish()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_jadetemple_frame |
| level_script_jadetemple.cpp | `ls_jadetemple_murod_death_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (lsf_murod_intro); the event or trigger never came |
| level_script_jadetemple.cpp | `ls_jadetemple_tiger_ghost_intro_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (lsf_tg_intro); the event or trigger never came |
| level_script_jadetemple.cpp | `lsf_tiger2_dead()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_jadetemple_frame |
| level_script_khosanistrng.cpp | `ls_khosanistrng_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3118 |
| level_script_lenele1aa.cpp | `ls_lenele1aa_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3130 |
| level_script_lenele1aa.cpp | `ls_lenele1aa_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3130 |
| level_script_lenele2aa.cpp | `ls_lenele2aa_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3125 |
| level_script_lenele2aa.cpp | `ls_lenele2aa_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3125 |
| level_script_lenele2ab.cpp | `ls_lenele2ab_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3126 |
| level_script_lenele2d.cpp | `ls_lenele2d_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3144 |
| level_script_lenele2d.cpp | `ls_lenele2d_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3144 |
| level_script_lenele3a.cpp | `ls_lenele3a_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3127 |
| level_script_lenele3d.cpp | `ls_lenele3d_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3128 |
| level_script_liangshan.cpp | `ls_liangshan_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3115 |
| level_script_liangshan.cpp | `ls_liangshan_serp_phnx_intro_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (ls_liangshan_frame); the event or trigger never came |
| level_script_liangshan.cpp | `ls_liangshan_start_wave1()` | callers never reached | every caller is itself never reached: ls_liangshan_action |
| level_script_liangshan.cpp | `ls_liangshan_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3115 |
| level_script_lpalaceint.cpp | `ls_lpalaceint_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3119 |
| level_script_lpalaceint.cpp | `ls_lpalaceint_king_audience_b_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (ls_lpalaceint_frame); the event or trigger never came |
| level_script_lpalaceint.cpp | `ls_lpalaceint_king_meeting_aoqi_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (ls_lpalaceint_frame); the event or trigger never came |
| level_script_lpalaceint.cpp | `ls_lpalaceint_meeting_with_yago_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (ls_lpalaceint_frame); the event or trigger never came |
| level_script_lpalaceint.cpp | `ls_lpalaceint_talk_to_king()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_lpalaceint_frame |
| level_script_lpalaceint.cpp | `ls_lpalaceint_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3119 |
| level_script_lpalaceint02.cpp | `ls_lpalaceint02_sg_intro_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (ls_lpalaceint02_frame); the event or trigger never came |
| level_script_lpalaceint02.cpp | `ls_lpalaceint02_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3121 |
| level_script_masad.cpp | `ls_masad_leaving_cs_end()` | callers never reached | every caller is itself never reached: ls_masad_use |
| level_script_masad.cpp | `ls_masad_reset_fire()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_masad_init |
| level_script_masad.cpp | `ls_masad_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3098 |
| level_script_rand_forest01.cpp | `ls_rand_forest01_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3113 |
| level_script_rand_hills01.cpp | `ls_rand_hills01_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3105 |
| level_script_rand_hills01.cpp | `ls_rand_hills01_goto_khosanistrng()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_rand_hills01_frame |
| level_script_sewers.cpp | `ls_sewer_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3104, game/level_scripts.cpp:3145 |
| level_script_sewers.cpp | `ls_sewer_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3104, game/level_scripts.cpp:3145 |
| level_script_slums.cpp | `ls_lenele1b_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3100 |
| level_script_slums.cpp | `ls_lenele1b_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3100 |
| level_script_tancredhouse.cpp | `ls_tancredhouse_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3120 |
| level_script_tancredhouse.cpp | `ls_test_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3097, game/level_scripts.cpp:3106 |
| level_script_temple_inside.cpp | `ls_templeint_act2_outro_cs_end()` | callers never reached | every caller is itself never reached: ls_templeint_tiger_escape_cs_end |
| level_script_temple_inside.cpp | `ls_templeint_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3112 |
| level_script_temple_inside.cpp | `ls_templeint_eavesdropping_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (ls_templeint_frame); the event or trigger never came |
| level_script_temple_inside.cpp | `ls_templeint_tiger_dismount_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (ls_templeint_frame); the event or trigger never came |
| level_script_temple_inside.cpp | `ls_templeint_tiger_escape_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (ls_templeint_frame); the event or trigger never came |
| level_script_temple_inside.cpp | `ls_templeint_urathmyth_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (ls_templeint_frame); the event or trigger never came |
| level_script_temple_inside.cpp | `ls_templeint_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3112 |
| level_script_templeint2.cpp | `goto_credits()` | callers never reached, some not measured | ls_templeint2_enter_forge_cs_end, ls_templeint2_leave_temple_cs_end, game/new_mainmenu.cpp, modern/rust_mainmenu.cpp |
| level_script_templeint2.cpp | `ls_templeint2_enter_forge_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (ls_templeint2_enter_forge); the event or trigger never came |
| level_script_templeint2.cpp | `ls_templeint2_leave_temple_cs_end()` | callers never reached | every caller is itself never reached: ls_templeint2_use |
| level_script_templeint2.cpp | `ls_templeint2_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3132 |
| level_script_test.cpp | `ls_test_frame()` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3097 |
| level_script_test.cpp | `ls_test_init()` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3097 |
| level_script_test.cpp | `ls_test_leave()` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3097 |
| level_script_wolong_caverns.cpp | `ls_wolongcaverns_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3111 |
| level_script_wolong_caverns.cpp | `ls_wolongcaverns_ptrap_fire()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_wolongcaverns_ptrap_frame |
| level_script_wolong_caverns.cpp | `ls_wolongcaverns_trap1_fire()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_wolongcaverns_trap1_frame |
| level_script_wolong_caverns.cpp | `ls_wolongcaverns_trap2_fire()` | callers never reached | every caller is itself never reached: ls_wolongcaverns_use |
| level_script_wolong_caverns.cpp | `ls_wolongcaverns_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3111 |
| level_script_wolong.cpp | `ls_wolong_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3095 |
| level_script_wolong.cpp | `ls_wolong_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3095 |
| level_script_wolong2.cpp | `ls_wolong2_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3123 |
| level_script_wolong2.cpp | `ls_wolong2_force_alert_action(dialogue_action*)` | callers never reached | every caller is itself never reached: ls_wolong2_action |
| level_script_wolong2.cpp | `ls_wolong2_pijian_death_cs_end()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (lsf_wolong2_pijian_intro); the event or trigger never came |
| level_script_wolong2.cpp | `ls_wolong2_use(char const*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3123 |
| level_script_worldmap.cpp | `cmd_iw()` | only through a table or pointer (a hook or callback), never invoked | game/level_script_worldmap.cpp:826 |
| level_script_worldmap.cpp | `cmd_random_encounters()` | only through a table or pointer (a hook or callback), never invoked | game/level_script_worldmap.cpp:837 |
| level_script_worldmap.cpp | `ls_worldmap1_nearest_desert_nav(float*)` | callers never reached | every caller is itself never reached: ls_worldmap1_pick_encounter_stage9 |
| level_script_worldmap.cpp | `ls_worldmap1_nearest_forest_nav(float*)` | callers never reached | every caller is itself never reached: ls_worldmap1_pick_encounter_early, ls_worldmap1_pick_encounter_stage4, ls_worldmap1_pick_encounter_stage15 |
| level_script_worldmap.cpp | `ls_worldmap1_nearest_grass_nav(float*)` | callers never reached | every caller is itself never reached: ls_worldmap1_pick_encounter_early, ls_worldmap1_pick_encounter_stage4, ls_worldmap1_pick_encounter_stage15 |
| level_script_worldmap.cpp | `ls_worldmap1_nearest_hills_nav(float*)` | callers never reached | every caller is itself never reached: ls_worldmap1_pick_encounter_early, ls_worldmap1_pick_encounter_stage4, ls_worldmap1_pick_encounter_stage15 |
| level_script_worldmap.cpp | `ls_worldmap1_nearest_orenian_nav(float*)` | callers never reached | every caller is itself never reached: ls_worldmap1_pick_encounter_stage9 |
| level_script_worldmap.cpp | `ls_worldmap1_pick_encounter_early()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_worldmap1_frame |
| level_script_worldmap.cpp | `ls_worldmap1_pick_encounter_stage15()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_worldmap1_frame |
| level_script_worldmap.cpp | `ls_worldmap1_pick_encounter_stage4()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_worldmap1_frame |
| level_script_worldmap.cpp | `ls_worldmap1_pick_encounter_stage9()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_worldmap1_frame |
| level_scripts_common.cpp | `cmd_do_frame_callback()` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts_common.cpp:149 |
| level_scripts_common.cpp | `cmd_dont_load_fx()` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts_common.cpp:120 |
| level_scripts_common.cpp | `cmd_eax_save_props()` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts_common.cpp:177 |
| level_scripts_common.cpp | `cmd_No_cutscenes()` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts_common.cpp:1139 |
| level_scripts_common.cpp | `lc_entry_add(lobj*)` | the script editor | every caller is in the editor: script_editor_handle_input |
| level_scripts_common.cpp | `lc_entry_clear(lobj*)` | the script editor | every caller is in the editor: script_editor_door_lock_remove_cb |
| level_scripts_common.cpp | `lc_entry_exists(lobj*)` | the script editor | every caller is in the editor: script_editor_handle_input |
| level_scripts_common.cpp | `lc_entry_mark_used(int)` | callers only in code not measured here | game/gametarget.cpp, modern/rust_gametarget.cpp, src/rust/pathfinding/src/gametarget/difftest.cpp |
| level_scripts_common.cpp | `lc_find_by_name(char const*)` | callers only in code not measured here | game/gametarget.cpp, modern/rust_gametarget.cpp, src/rust/pathfinding/src/gametarget/difftest.cpp |
| level_scripts_common.cpp | `level_ambient_find_at(vector3 const*)` | the script editor | every caller is in the editor: script_editor_draw_navpoints, script_editor_handle_input, script_editor_list_ambient_sounds, script_editor_on_delete |
| level_scripts_common.cpp | `level_script_reload()` | the script editor | every caller is in the editor: script_editor_load_selected_script |
| level_scripts_common.cpp | `level_script_restart()` | the script editor | every caller is in the editor: script_editor_on_time_back |
| level_scripts_common.cpp | `script_alloc_avoid_spline(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_lpalaceint_sneak_frame, script_entry_start |
| level_scripts_common.cpp | `script_avoid_spline_find_free()` | callers never reached | every caller is itself never reached: script_alloc_avoid_spline |
| level_scripts_common.cpp | `script_avoid_spline_in_use(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_lpalaceint_sneak_frame |
| level_scripts_common.cpp | `script_party_member_say(char const*, char const*, float)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: lsf_catacombs_flag_statues_comment, lsf_catacombs_flag_bones_comment, ls_ikaemostopint_frame, lsf_liangshan_flag_pit_comment |
| level_scripts_common.cpp | `script_topic_toggle_by_item_inv(char const*, char const*, char const*)` | callers never reached | every caller is itself never reached: ls_lenele1b_action |
| level_scripts_common.cpp | `script_topic_toggle_by_item(char const*, char const*, char const*)` | callers never reached | every caller is itself never reached: ls_lenele1b_action |
| level_scripts.cpp | `cmd_gamestage()` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:2941 |
| level_scripts.cpp | `cmd_loadgame()` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3018 |
| level_scripts.cpp | `cmd_Preparse_scripts()` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:154 |
| level_scripts.cpp | `cmd_savegame()` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:2961 |
| level_scripts.cpp | `level_table_display_name(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_confirm_level_exit |
| level_scripts.cpp | `level_table_find_id(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: level_apply_pending_change, hud_confirm_level_exit |
| level_scripts.cpp | `savegame_location_allowed()` | callers never reached, some not measured | cmd_savegame, hud_key_save, quicksave, experimental/autosave.cpp |
| level_scripts.cpp | `savegame::automap_label_add(int, int, automap_label*)` | callers never reached | every caller is itself never reached: automap_add_label_at_mouse, automap_label_text_input |
| level_scripts.cpp | `savegame::automap_label_count()` | callers never reached | every caller is itself never reached: automap_add_label_at_mouse |
| level_scripts.cpp | `savegame::automap_label_remove(int, int, automap_label*)` | callers never reached | every caller is itself never reached: automap_handle_click, automap_label_text_input |
| level_scripts.cpp | `savegame::automap_labels_reset_level(int, int)` | console command only | callers: cmd_reset_map_labels |
| level_scripts.cpp | `savegame::get_bit(int, int)` | callers never reached | every caller is itself never reached: automap_is_cell_revealed |
| level_scripts.cpp | `savegame::get_float(int, char const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_worldmap1_init |
| level_scripts.cpp | `savegame::hot_button_clear(int, int)` | callers never reached | every caller is itself never reached: savegame::hot_button_set, hud_hot_buttons_drag |
| level_scripts.cpp | `savegame::hot_button_set(int, int, int, int)` | callers never reached | every caller is itself never reached: mp_player_file_load, hud_hot_buttons_drag |
| level_scripts.cpp | `savegame::level_item_remove(char const*)` | callers never reached, some not measured | script_editor_level_item_ok, game/unnamed_party_inventory_0x46b460.cpp, modern/rust_party_inventory.cpp |
| level_scripts.cpp | `savegame::read_thumbnail_file(char const*, int)` | callers never reached | every caller is itself never reached: saveload_load_thumbnail |
| level_scripts.cpp | `savegame::set_float(int, char const*, float)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_worldmap1_frame |
| script_internal.cpp | `filename_has_cscript_suffix(char const*)` | the script editor | every caller is in the editor: script_editor_list_scripts_filter_cb |
| script_internal.cpp | `script_action_do_state(Character*, script_action*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: script_entry_start |
| script_internal.cpp | `script_build_avoid_spline(Character*, Character*)` | callers never reached | every caller is itself never reached: script_alloc_avoid_spline |
| script_internal.cpp | `script_check_visit_count(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: script_entry_check_done |

## Multiplayer (502)

| Unit | Function | Reason | Detail |
|---|---|---|---|
| multi_chattracker.cpp | `chat_process_irc_message(char*, int)` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_add_channel(char*, unsigned short, char*)` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_add_user(char*)` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_chat_reset()` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_connect(char*, char*, char*)` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_disconnect()` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_flush_channel_list()` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_flush_command_queue()` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_get_channel_list()` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_get_chat_command()` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_get_chat_text()` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_get_word(int, char const*)` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_join_channel(char*)` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_pop_command()` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_process_input(char const*, int)` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_queue_command(int, void*, int)` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_read_line()` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_remove_all_users()` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_remove_user(char*)` | multiplayer only | the unit is multiplayer code |
| multi_chattracker.cpp | `irc_send_raw(char*, int)` | multiplayer only | the unit is multiplayer code |
| multi_door.cpp | `door_find_by_mesh(int, int, int)` | multiplayer only | the unit is multiplayer code |
| multi_door.cpp | `door_pick_by_mesh(int, int)` | multiplayer only | the unit is multiplayer code |
| multi_door.cpp | `mp_handle_door_lockpick(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multi_door.cpp | `mp_handle_door_toggle(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multi_door.cpp | `mp_send_door_lockpick(mp_player*, int, int)` | multiplayer only | the unit is multiplayer code |
| multi_door.cpp | `mp_send_door_toggle(int, int)` | multiplayer only | the unit is multiplayer code |
| multichat.cpp | `chat_build_packet(unsigned char*, unsigned short*, int, char const*)` | multiplayer only | the unit is multiplayer code |
| multichat.cpp | `chat_cmd_kick(char const*)` | multiplayer only | the unit is multiplayer code |
| multichat.cpp | `chat_cmd_list(char const*)` | multiplayer only | the unit is multiplayer code |
| multichat.cpp | `chat_cmd_ping(char const*)` | multiplayer only | the unit is multiplayer code |
| multichat.cpp | `chat_format_entry(char*, int, chat_entry*)` | multiplayer only | the unit is multiplayer code |
| multichat.cpp | `chat_history_clear_thunk()` | multiplayer only | the unit is multiplayer code |
| multichat.cpp | `chat_history_clear_thunk2()` | multiplayer only | the unit is multiplayer code |
| multichat.cpp | `chat_history_clear()` | multiplayer only | the unit is multiplayer code |
| multichat.cpp | `chat_history_pop()` | multiplayer only | the unit is multiplayer code |
| multichat.cpp | `chat_history_push()` | multiplayer only | the unit is multiplayer code |
| multichat.cpp | `chat_process_command(int, char const*)` | multiplayer only | the unit is multiplayer code |
| multichat.cpp | `chat_send_line(char const*)` | multiplayer only | the unit is multiplayer code |
| multichat.cpp | `mp_handle_chat_line(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multicontainer.cpp | `container_lockpick(int, int)` | multiplayer only | the unit is multiplayer code |
| multicontainer.cpp | `container_request_open(int, int)` | multiplayer only | the unit is multiplayer code |
| multicontainer.cpp | `container_spawn_loot(int, item_obj**, int, float, vector3 const*)` | multiplayer only | the unit is multiplayer code |
| multicontainer.cpp | `container_take_gold_server(int, int)` | multiplayer only | the unit is multiplayer code |
| multicontainer.cpp | `mp_broadcast_container_gold(int, int)` | multiplayer only | the unit is multiplayer code |
| multicontainer.cpp | `mp_handle_container_close(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multicontainer.cpp | `mp_handle_container_lockpick(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multicontainer.cpp | `mp_handle_container_open(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multicontainer.cpp | `mp_handle_item_drop(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multicontainer.cpp | `mp_handle_item_get(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multicontainer.cpp | `mp_send_container_close(int, int, int, item_obj**, bool*)` | multiplayer only | the unit is multiplayer code |
| multicontainer.cpp | `mp_send_container_open(int, int)` | multiplayer only | the unit is multiplayer code |
| multicontainer.cpp | `mp_send_lockpick_result(mp_player*, int, int)` | multiplayer only | the unit is multiplayer code |
| multiendgame.cpp | `cmd_Multi_path_type()` | multiplayer only | the unit is multiplayer code |
| multiendgame.cpp | `mp_disconnect_popup_cb(int)` | multiplayer only | the unit is multiplayer code |
| multiendgame.cpp | `mp_handle_game_over(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multiendgame.cpp | `mp_handle_leave_game(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multiendgame.cpp | `mp_leave_game(bool)` | multiplayer only | the unit is multiplayer code |
| multiendgame.cpp | `mp_player_disconnected(int, bool)` | multiplayer only | the unit is multiplayer code |
| multiendgame.cpp | `mp_send_player_left(int)` | multiplayer only | the unit is multiplayer code |
| multiendgame.cpp | `mp_send_player_removed(int, int)` | multiplayer only | the unit is multiplayer code |
| multiendgame.cpp | `mp_show_disconnect_popup(int)` | multiplayer only | the unit is multiplayer code |
| multiplayerdata.cpp | `mp_add_new_player(unsigned char*, unsigned short*)` | multiplayer only | the unit is multiplayer code |
| multiplayerdata.cpp | `mp_announce_player_joined(mp_player*)` | multiplayer only | the unit is multiplayer code |
| multiplayerdata.cpp | `mp_broadcast_new_info(mp_player*)` | multiplayer only | the unit is multiplayer code |
| multiplayerdata.cpp | `mp_handle_net_info(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multiplayerdata.cpp | `mp_handle_new_info(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multiplayerdata.cpp | `mp_handle_player_data(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multiplayerdata.cpp | `mp_pack_player_info(mp_player*, unsigned char*, unsigned short*)` | multiplayer only | the unit is multiplayer code |
| multiplayerdata.cpp | `mp_page_in_player_items(Character*)` | multiplayer only | the unit is multiplayer code |
| multiplayerdata.cpp | `mp_send_net_info(mp_player*)` | multiplayer only | the unit is multiplayer code |
| multiplayerdata.cpp | `mp_send_player_data(mp_player*)` | multiplayer only | the unit is multiplayer code |
| multisave.cpp | `mp_player_autosave_frame()` | multiplayer only | the unit is multiplayer code |
| multisave.cpp | `mp_player_autosave_start()` | multiplayer only | the unit is multiplayer code |
| multisave.cpp | `mp_player_file_create(char const*, int, char const*)` | multiplayer only | the unit is multiplayer code |
| multisave.cpp | `mp_player_file_load(Character*, char const*)` | multiplayer only | the unit is multiplayer code |
| multisave.cpp | `mp_player_file_read_summary(void*, char const*)` | multiplayer only | the unit is multiplayer code |
| multisave.cpp | `mp_player_file_write(Player*)` | multiplayer only | the unit is multiplayer code |
| multisave.cpp | `mp_player_save_on_leave()` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_broadcast_summon_allowed(int)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_broadcast_summon_handle(int)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_handle_cast_anim(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_handle_release_spell(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_handle_summon_allowed(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_handle_summon_deny(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_handle_summon_handle(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_handle_summon_quick(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_handle_summon_request(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_read_spell_target_point(spell_cast_request*, unsigned char*, int*, int)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_read_spell_targets(spell_cast_request*, unsigned char*, int*, int)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_send_cast_anim(Character*, int, bool)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_send_summon_deny(int)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_send_summon_quick(int)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_send_summon_request()` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_spell_cast_sync(spell_cast_request*)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_summon_claim_release()` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_summon_claim_reset()` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_summon_map_handle(int)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_summon_try_claim()` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_write_spell_target_point(spell_cast_request*, unsigned char*, unsigned short*)` | multiplayer only | the unit is multiplayer code |
| multispell.cpp | `mp_write_spell_targets(spell_cast_request*, unsigned char*, unsigned short*)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_handle_it_acpt(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_handle_it_addi(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_handle_it_cncl(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_handle_it_deny(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_handle_it_okay(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_handle_it_qury(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_handle_it_rmvi(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_handle_it_rqst(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_handle_it_stat(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_send_it_acpt(Player*)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_send_it_addi(item_info*, int)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_send_it_deny(Player*, int)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_send_it_okay()` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_send_it_qury()` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_send_it_rmvi(ItemType*)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_send_it_rqst(Player*)` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_send_it_stat()` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_trade_cancel()` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_trade_complete()` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_trade_frame()` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_trade_reset()` | multiplayer only | the unit is multiplayer code |
| multitrade.cpp | `mp_trade_set_state(int, Player*)` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_button_action(int)` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_cancel()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_create_game()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_draw_limits()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_draw_player_count()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_draw_text_field(int)` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_draw()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_frame(int)` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_handle_click(int)` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_init()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_leave()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_levels_above_dec()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_levels_above_inc()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_levels_below_dec()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_levels_below_inc()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_mouse_in_panel(int, int)` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_players_dec()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_players_inc()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_set_difficulty(int)` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_update_buttons()` | multiplayer only | the unit is multiplayer code |
| new_gamecreate.cpp | `gamecreate_update_create_button()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_back()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_button_action(int)` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_create_game_cb(int)` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_create_game()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_drag_scrollbar()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_draw_password_input()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_draw_scrollbar()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_draw()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_frame(int)` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_handle_click(int)` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_init()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_join_selected()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_leave()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_mouse_in_panel(int, int)` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_page_down()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_page_up()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_password_input_begin()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_password_input_cancel()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_refresh_tooltip(int)` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_refresh()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_scroll_down()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_scroll_up()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_show_join_error(int)` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_update_buttons()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_update_join_button()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `gamelist_update_scrollbar()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `mp_draw_join_help()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `mp_server_list_draw()` | multiplayer only | the unit is multiplayer code |
| new_gamelist.cpp | `mp_server_list_get(int)` | multiplayer only | the unit is multiplayer code |
| new_int_multi_update.cpp | `version_check_fetch()` | multiplayer only | the unit is multiplayer code |
| new_int_multi_update.cpp | `version_check_poll_download()` | multiplayer only | the unit is multiplayer code |
| new_int_multi_update.cpp | `version_check_run()` | multiplayer only | the unit is multiplayer code |
| new_int_multi_update.cpp | `version_check_set_error_text()` | multiplayer only | the unit is multiplayer code |
| new_int_multi_update.cpp | `version_read_nfo_file(char const*)` | multiplayer only | the unit is multiplayer code |
| new_multi.cpp | `elevator_choose_floor()` | multiplayer only | the unit is multiplayer code |
| new_multi.cpp | `elevator_floor_cb_a(int)` | multiplayer only | the unit is multiplayer code |
| new_multi.cpp | `elevator_floor_cb_b(int)` | multiplayer only | the unit is multiplayer code |
| new_multi.cpp | `elevator_floor_cb_c(int)` | multiplayer only | the unit is multiplayer code |
| new_multi.cpp | `elevator_go_down_cb(int)` | multiplayer only | the unit is multiplayer code |
| new_multi.cpp | `elevator_go_up_cb(int)` | multiplayer only | the unit is multiplayer code |
| new_multi.cpp | `elevator_move_party(int)` | multiplayer only | the unit is multiplayer code |
| new_multi.cpp | `elevator_offer_ride()` | multiplayer only | the unit is multiplayer code |
| new_multi.cpp | `elevator_popup_frame()` | multiplayer only | the unit is multiplayer code |
| new_multi.cpp | `ui_screen_stop_player()` | multiplayer only | the unit is multiplayer code |
| new_multichat.cpp | `chat_add_line(char const*, int)` | multiplayer only | the unit is multiplayer code |
| new_multichat.cpp | `chat_draw_input()` | multiplayer only | the unit is multiplayer code |
| new_multichat.cpp | `chat_draw_lines()` | multiplayer only | the unit is multiplayer code |
| new_multichat.cpp | `chat_draw()` | multiplayer only | the unit is multiplayer code |
| new_multichat.cpp | `chat_get_origin(int*, int*)` | multiplayer only | the unit is multiplayer code |
| new_multichat.cpp | `chat_input_add_char_wrap(char)` | multiplayer only | the unit is multiplayer code |
| new_multichat.cpp | `chat_input_cancel()` | multiplayer only | the unit is multiplayer code |
| new_multichat.cpp | `chat_input_frame(int)` | multiplayer only | the unit is multiplayer code |
| new_multichat.cpp | `chat_input_handle_key(int)` | multiplayer only | the unit is multiplayer code |
| new_multichat.cpp | `chat_input_key_enter(int)` | multiplayer only | the unit is multiplayer code |
| new_multichat.cpp | `chat_update_lines()` | multiplayer only | the unit is multiplayer code |
| new_pxo_banner.cpp | `open_url(char const*)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxo_find_chat_banners()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxo_load_chat_banners()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxo_parse_chat_banners_cfg(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_add_chat_line(char const*, int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_add_typed_channel()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_append_motd(char const*)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_banner_has_url()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_build_popup_text(char const*, char const*, char*)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_button_action(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_checking_version_popup_frame(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_drag_scrollbar()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_draw_banner_highlight()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_draw_caption()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_draw_channel_input()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_draw_channel_list()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_draw_chat_input()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_draw_chat_lines()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_draw_scrollbar(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_draw_user_list()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_draw()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_escape_leaves(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_frame(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_goto_charselect()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_goto_gamelist()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_handle_click(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_init()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_input_begin()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_input_cancel()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_join_selected_channel()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_join_typed_channel()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_leave_thunk()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_leave()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_login_error_popup_frame(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_login_frame()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_mouse_in_panel(int, int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_new_version_popup_frame(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_on_channel_joined()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_open_banner_url()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_page_down(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_page_up(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_reset_lists()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_scroll_down(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_scroll_up(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_show_motd_thunk()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_show_motd()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_sync_channel_list()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_sync_user_list()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_update_banner_cursor()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_update_banner()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_update_buttons()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_update_join_buttons()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_update_scrollbar(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_update_status_text()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_validating_popup_frame(int)` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_version_check_frame()` | multiplayer only | the unit is multiplayer code |
| new_pxochat.cpp | `pxochat_version_error_popup_frame(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_equip_packets_0x4878a0.cpp | `mp_handle_equip_item(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_equip_packets_0x4878a0.cpp | `mp_handle_unequip_item(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_equip_packets_0x4878a0.cpp | `mp_send_equip_item(Character*, int, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_equip_packets_0x4878a0.cpp | `mp_send_unequip_item(Character*, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_gamelist_free_entry(mp_gamelist_entry*)` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_gamelist_free()` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_gamelist_init()` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_gamelist_net_frame()` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_gamelist_refresh()` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_gamelist_request_refresh()` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_handle_acpt_jn(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_handle_actv_gm(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_handle_deny_jn(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_join_clear_result()` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_join_get_result()` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_join_reset()` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_send_gm_qury(net_addr*)` | multiplayer only | the unit is multiplayer code |
| unnamed_gamelist_0x4705b0.cpp | `mp_send_jn_rqst(mp_gamelist_entry*, void const*, char const*, bool)` | multiplayer only | the unit is multiplayer code |
| unnamed_gtrack_0x4ae330.cpp | `gtrack_get_game_list()` | multiplayer only | the unit is multiplayer code |
| unnamed_gtrack_0x4ae330.cpp | `gtrack_init(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_gtrack_0x4ae330.cpp | `gtrack_request_filtered_list(gtrack_channel_query*)` | multiplayer only | the unit is multiplayer code |
| unnamed_gtrack_0x4ae330.cpp | `gtrack_request_game_list()` | multiplayer only | the unit is multiplayer code |
| unnamed_gtrack_0x4ae330.cpp | `gtrack_send_ack(unsigned int)` | multiplayer only | the unit is multiplayer code |
| unnamed_gtrack_0x4ae330.cpp | `gtrack_send_channel_query(gtrack_channel_query*)` | multiplayer only | the unit is multiplayer code |
| unnamed_gtrack_0x4ae330.cpp | `gtrack_send_game_over()` | multiplayer only | the unit is multiplayer code |
| unnamed_gtrack_0x4ae330.cpp | `gtrack_send_heartbeat()` | multiplayer only | the unit is multiplayer code |
| unnamed_gtrack_0x4ae330.cpp | `gtrack_start_game(gtrack_game_info*)` | multiplayer only | the unit is multiplayer code |
| unnamed_kick_0x471df0.cpp | `mp_handle_kick_pl(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_kick_0x471df0.cpp | `mp_remove_player(mp_player*, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_kick_0x471df0.cpp | `mp_send_removed_notice(mp_player*, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `chat_is_emotd(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `chat_is_motd(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `chat_is_server_line(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_add_channel(lobby_channel*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_add_user(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_disconnect()` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_find_channel_index(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_find_channel(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_find_user(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_handle_chat_line(char*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_handle_irc_command(irc_command*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_join_channel(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_line_is_action(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_line_is_system(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_parse_channel_list(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_poll_irc()` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_query_all_channels()` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_query_channel(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_remove_user(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_request_channel_list()` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_send_chat_input(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `lobby_try_connect()` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `state_mp_charselect_enter()` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `state_mp_lobby_enter()` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `state_mp_lobby_frame()` | multiplayer only | the unit is multiplayer code |
| unnamed_lobby_0x43ef30.cpp | `state_mp_lobby_leave()` | multiplayer only | the unit is multiplayer code |
| unnamed_mlayout_0x43f9d0.cpp | `cmd_load_mlayout()` | multiplayer only | the unit is multiplayer code |
| unnamed_mlayout_0x43f9d0.cpp | `cmd_save_mlayout()` | multiplayer only | the unit is multiplayer code |
| unnamed_mlayout_0x43f9d0.cpp | `monster_layout_load(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mlayout_0x43f9d0.cpp | `monster_layout_save(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mlayout_0x43f9d0.cpp | `state6_button_cb(int, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mlayout_0x43f9d0.cpp | `state6_enter()` | multiplayer only | the unit is multiplayer code |
| unnamed_mlayout_0x43f9d0.cpp | `state6_frame()` | multiplayer only | the unit is multiplayer code |
| unnamed_mlayout_0x43f9d0.cpp | `state6_leave()` | multiplayer only | the unit is multiplayer code |
| unnamed_mlayout_0x43f9d0.cpp | `state6_listbox_cb(int, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `chat_history_pump()` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `mp_accept_join_request(mp_join_request, net_addr)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `mp_build_game_info(net_addr*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `mp_change_level(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `mp_goto_wait_state()` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `mp_handle_game_query(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `mp_handle_join_request(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `mp_join_timer_reset()` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `mp_send_accept_join(mp_player*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `mp_send_deny_join(int, net_addr)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `mp_unpause()` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `tracker_end_game()` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `tracker_frame()` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `tracker_init()` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `tracker_query_listed_games(gtrack_game_list*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `tracker_request_games()` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_join_0x4ab0f0.cpp | `tracker_start_game()` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_broadcast_ai_disable(Character*, int, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_broadcast_ap(Character*, short)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_broadcast_hp(Character*, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_broadcast_status_add(Character*, int, int, int, float, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_broadcast_status_cure(Character*, int, bool)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_broadcast_xp(Character*, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_adjust_ap(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_adjust_hp(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_adjust_xp(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_ai_disable(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_character_skills(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_delete_entity(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_forcepr(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_new_lep(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_new_path(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_obj_hnd(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_obj_update(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_respawn(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_status_add(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_handle_status_cure(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_net_handle_map_reset()` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_remote_travel_update(mp_player*, vector3 const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_respawn_and_notify(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_respawn_player(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_send_character_skills(Character*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_send_local_updates()` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_send_monster_list()` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_send_new_lep(Character*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_send_new_path(Character*)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_send_obj_update(Character*, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mp_objects_0x47f860.cpp | `mp_send_respawn(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `cmd_all_multi_levels()` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `mp_host_game(char const*, char const*, int, int, int, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `mp_level_available_to_all(int, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `mp_levelselect_set_level(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `mp_levelselect_start_if_ready()` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `mp_player_level_available(int, int, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `state_mp_gamecreate_enter()` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `state_mp_gamelist_enter()` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `state_mp_gamelist_frame()` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `state_mp_gamelist_leave()` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `state_mp_menu_frame()` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `state14_enter()` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `state14_frame()` | multiplayer only | the unit is multiplayer code |
| unnamed_mpmenus_0x43eb00.cpp | `state14_leave()` | multiplayer only | the unit is multiplayer code |
| unnamed_netpackets_0x441820.cpp | `cmd_disp_rate()` | multiplayer only | the unit is multiplayer code |
| unnamed_netpackets_0x441820.cpp | `mp_broadcast_packet_buffered(unsigned char*, int, bool)` | multiplayer only | the unit is multiplayer code |
| unnamed_netpackets_0x441820.cpp | `mp_broadcast_packet(unsigned char*, int, bool)` | multiplayer only | the unit is multiplayer code |
| unnamed_netpackets_0x441820.cpp | `mp_forward_cur_packet_buffered(void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_netpackets_0x441820.cpp | `mp_forward_cur_packet(void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_netpackets_0x441820.cpp | `mp_net_stats_update()` | multiplayer only | the unit is multiplayer code |
| unnamed_netpackets_0x441820.cpp | `mp_reset_net_stats()` | multiplayer only | the unit is multiplayer code |
| unnamed_netpackets_0x441820.cpp | `mp_send_tracked(unsigned char*, int, net_addr)` | multiplayer only | the unit is multiplayer code |
| unnamed_netpackets_0x441820.cpp | `multi_process_incoming()` | multiplayer only | the unit is multiplayer code |
| unnamed_netpackets_0x441820.cpp | `multi_process_packet(unsigned char*, int, void*, bool)` | multiplayer only | the unit is multiplayer code |
| unnamed_netpackets_0x441820.cpp | `multi_send_packet_buffered(unsigned char*, int, mp_player*, bool)` | multiplayer only | the unit is multiplayer code |
| unnamed_netpackets_0x441820.cpp | `multi_send_packet(unsigned char*, int, mp_player*, bool)` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `character_xp_death_penalty(Character*)` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_client_check_connection()` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_client_frame()` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_handle_ct_stat(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_handle_gm_stat(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_host_update_session()` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_level_start()` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_local_player_create()` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_player_alloc()` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_player_disconnect(mp_player*)` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_server_accept_connections()` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_server_check_clients()` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_server_frame()` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_session_reset()` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_set_local_status(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `mp_set_session_state(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `multi_do_frame()` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `multi_process_client_status(mp_player*, bool)` | multiplayer only | the unit is multiplayer code |
| unnamed_netsession_0x440b40.cpp | `multi_set_netgame_state(bool)` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_handle_swi_2dir(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_handle_swi_attack(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_handle_swi_boss(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_handle_swi_hide(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_handle_swi_ndir(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_handle_swi_path(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_handle_swi_sneak(unsigned char*, void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_send_character_attack(Character*)` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_send_character_walk(Character*, bool)` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_send_swi_2dir()` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_send_swi_boss(Character*, int, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_send_swi_hide(Character*)` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_send_swi_ndir()` | multiplayer only | the unit is multiplayer code |
| unnamed_swi_0x488230.cpp | `mp_send_swi_sneak(Character*)` | multiplayer only | the unit is multiplayer code |
| unnamed_utrack_0x48d7c0.cpp | `pxo_login_poll()` | multiplayer only | the unit is multiplayer code |
| unnamed_utrack_0x48d7c0.cpp | `pxo_login_request(utrack_login_request*, char*)` | multiplayer only | the unit is multiplayer code |
| unnamed_utrack_0x48d7c0.cpp | `pxo_login_send(unsigned int)` | multiplayer only | the unit is multiplayer code |
| unnamed_utrack_0x48d7c0.cpp | `utrack_init()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::~ftp_get()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::abort_get()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::connect_control_socket()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::ftp_get(char const*, char const*, char const*, char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::get_bytes_in()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::get_file()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::get_status()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::get_total_bytes()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::login_host()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::read_control_channel()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::read_data_channel()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::read_server_reply()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::send_command(char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::send_port()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_get::worker_thread()` | multiplayer only | the unit is multiplayer code |
| unnamed_ftp_0x559ea0.cpp | `ftp_worker_thread_entry(void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_async_gethostbyname(unsigned int*, int, char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_get::~http_get()` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_get::abort_get()` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_get::connect_socket()` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_get::get_bytes_in()` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_get::get_line()` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_get::get_status()` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_get::get_total_bytes()` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_get::http_get(char const*, char const*, char const*, unsigned short)` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_get::http_get(char const*, char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_get::init(char const*, char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_get::read_data_channel()` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_get::send_get()` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_obj_thread(void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_http_0x55a8e0.cpp | `http_resolve_host(void*)` | multiplayer only | the unit is multiplayer code |
| unnamed_inetgetfile_0x51b760.cpp | `InetGetFile::~InetGetFile()` | multiplayer only | the unit is multiplayer code |
| unnamed_inetgetfile_0x51b760.cpp | `InetGetFile::AbortGet()` | multiplayer only | the unit is multiplayer code |
| unnamed_inetgetfile_0x51b760.cpp | `InetGetFile::GetBytesIn()` | multiplayer only | the unit is multiplayer code |
| unnamed_inetgetfile_0x51b760.cpp | `InetGetFile::GetErrorCode()` | multiplayer only | the unit is multiplayer code |
| unnamed_inetgetfile_0x51b760.cpp | `InetGetFile::GetTotalBytes()` | multiplayer only | the unit is multiplayer code |
| unnamed_inetgetfile_0x51b760.cpp | `InetGetFile::InetGetFile(char const*, char const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_inetgetfile_0x51b760.cpp | `InetGetFile::IsConnecting()` | multiplayer only | the unit is multiplayer code |
| unnamed_inetgetfile_0x51b760.cpp | `InetGetFile::IsFileError()` | multiplayer only | the unit is multiplayer code |
| unnamed_inetgetfile_0x51b760.cpp | `InetGetFile::IsFileReceived()` | multiplayer only | the unit is multiplayer code |
| unnamed_inetgetfile_0x51b760.cpp | `InetGetFile::IsReceiving()` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `float_compare(void const*, void const*)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `net_get_reliable_socket_ping(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `net_get_reliable_socket_status(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_accept_reliable(net_addr*)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_addr_equal(void const*, void const*, bool)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_addr_to_string(char*, int, net_addr*)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_buffer_init(nw_packet_buffer*)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_buffer_pop(nw_packet_buffer*, unsigned char*, int*, net_addr*)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_buffer_push(nw_packet_buffer*, unsigned char*, int, net_addr*)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_buffer_receive(unsigned char*, int, int, net_addr*, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_can_write()` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_close()` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_ConnectToServer(int*, net_addr*)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_flush_receive()` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_init_socket(unsigned short)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_NewCloseSocket(int*)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_NewReceiveReliable(int, void*, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_NewSendReliable(int, void const*, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_ras_init()` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_receive_all()` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_receive(unsigned char*, net_addr*)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_reliable_reset()` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_reliable_slot_status(int)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_send_broadcast(unsigned short, void*, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_send_heartbeat(net_addr*)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_send_packet(void*, int, int, net_addr*, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_send_reliable_reply(net_addr*, int, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_send(net_addr*, void*, int)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_set_socket_options(unsigned long long)` | multiplayer only | the unit is multiplayer code |
| unnamed_net_0x517590.cpp | `nw_WorkReliable()` | multiplayer only | the unit is multiplayer code |

## Script editor (121)

| Unit | Function | Reason | Detail |
|---|---|---|---|
| unnamed_editor_dialogs_0x430bc0.cpp | `editor_dialog_destroy(editor_dialog*)` | the script editor | the editor is not opened by any scenario |
| unnamed_editor_dialogs_0x430bc0.cpp | `editor_dialog_handle_event(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_editor_dialogs_0x430bc0.cpp | `editor_dialog_show(int, char const*, char const*, int, bool (*)(int, int), bool (*)(int, int), bool (*)(int, int), int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `cmd_remove_nav()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `cmd_render_s3d_navpoints()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `level_items_write_table(char const*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `navpoint_set_name()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `qsort_cmp_strptr(void const*, void const*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_action_format(char*, char*, script_action*, Character*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_character_uses_navpoint(Character*, navpoint*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_create()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_action_down_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_action_type_allowed(int, Character*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_action_up_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_action_window_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_add_action_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_add_camera_navpoint()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_add_navpoint(int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_ambient_cancel_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_ambient_field_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_ambient_listbox_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_ambient_name_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_ambient_ok(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_apply_action_params()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_change_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_choice_cancel_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_choice_listbox_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_choice_ok_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_clear_selection()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_create_ui()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_creature_cancel_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_creature_level_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_creature_ok(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_cutscene_button_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_decimal_filter_cb(char const*, char)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_default_action_navpoint()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_delete_action_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_delete_selected_action()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_cancel_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_field_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_item_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_key_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_key_listbox_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_lock_give_checkbox_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_lock_item_listbox_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_lock_ok_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_lock_remove_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_lock_value_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_locked_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_ok(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_skill_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_sound_inputbox_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_sound_listbox_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_door_sound_radio_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_draw_marker(vector3*, float, matrix*, float, gr::Mode)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_draw_navpoints()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_edit_button_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_fill_action_list()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_fill_action_lists()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_focus_selection()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_handle_input()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_level_item_cancel_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_level_item_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_level_item_count_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_level_item_listbox_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_level_item_ok(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_list_ambient_sounds(navpoint*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_list_door_sounds(lobj*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_list_scripts_filter_cb(file_find_node*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_list_scripts()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_load_cancel_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_load_kind_radio_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_load_listbox_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_load_ok_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_load_selected_script()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_mode_button_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_name_inputbox_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_navpoint_in_use()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_new_cancel_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_new_listbox_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_new_ok_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_no_window_open()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_on_delete(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_on_load(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_on_new(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_on_pause(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_on_pos_ori(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_on_prev_next(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_on_time_back(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_params_cancel_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_params_ok_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_params_window_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_pick_hover()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_place_creature()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_ray_hit_object(vector3*, matrix*, vector3*, float)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_save_button_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_save_cancel_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_save_kind_radio_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_save_name_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_save_ok_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_script_name_cb(int, int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_select_first()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_select_next()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_select_prev()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_set_status(char const*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_show_creature_info(Character*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_show_door_lock(lobj*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_show_level_item(navpoint*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_show_script_dialog()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_show_selection_panel()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_store_string(script_action*, char const*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_sync_cutscene_button()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_editor_update_buttons()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_remove_redundant_npc_navpoints()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_replace_navpoint_references(navpoint*, navpoint*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_save_files()` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_save(int)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_write_level_script(char const*, bool)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_write_level_table(char const*, char const*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_write_navpoint(File*, navpoint*)` | the script editor | the editor is not opened by any scenario |
| unnamed_script_editor_0x4de0b0.cpp | `script_write_objects(File*, Character*, bool)` | the script editor | the editor is not opened by any scenario |

## Interface (622)

| Unit | Function | Reason | Detail |
|---|---|---|---|
| new_assess.cpp | `assess_button_action(int)` | callers never reached | every caller is itself never reached: assess_handle_click, assess_update_buttons |
| new_assess.cpp | `assess_drag_scrollbar()` | callers never reached | every caller is itself never reached: assess_frame |
| new_assess.cpp | `assess_draw_scrollbar()` | callers never reached | every caller is itself never reached: assess_draw |
| new_assess.cpp | `assess_draw_text()` | callers never reached | every caller is itself never reached: assess_draw |
| new_assess.cpp | `assess_draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_draw |
| new_assess.cpp | `assess_format_info(Character*)` | callers never reached | every caller is itself never reached: assess_init |
| new_assess.cpp | `assess_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_frame |
| new_assess.cpp | `assess_handle_click(int)` | callers never reached | every caller is itself never reached: assess_frame |
| new_assess.cpp | `assess_init(Character*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_assess.cpp | `assess_leave()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_assess.cpp | `assess_mouse_in_panel(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_mouse_over_panel |
| new_assess.cpp | `assess_page_down()` | callers never reached | every caller is itself never reached: assess_handle_click |
| new_assess.cpp | `assess_page_up()` | callers never reached | every caller is itself never reached: assess_handle_click |
| new_assess.cpp | `assess_scroll_down()` | callers never reached | every caller is itself never reached: assess_button_action |
| new_assess.cpp | `assess_scroll_up()` | callers never reached | every caller is itself never reached: assess_button_action |
| new_assess.cpp | `assess_update_buttons()` | callers never reached | every caller is itself never reached: assess_frame |
| new_assess.cpp | `assess_update_scrollbar()` | callers never reached | every caller is itself never reached: assess_init, assess_page_up, assess_page_down, assess_scroll_up (+2) |
| new_automap.cpp | `automap_add_label_at_mouse()` | callers never reached | every caller is itself never reached: automap_frame |
| new_automap.cpp | `automap_button_action(int)` | callers never reached | every caller is itself never reached: automap_update_buttons |
| new_automap.cpp | `automap_center_on_player()` | callers never reached | every caller is itself never reached: automap_init, automap_frame |
| new_automap.cpp | `automap_drag_scroll()` | callers never reached | every caller is itself never reached: automap_frame |
| new_automap.cpp | `automap_draw_label(int)` | callers never reached | every caller is itself never reached: automap_draw_map |
| new_automap.cpp | `automap_draw_map()` | callers never reached | every caller is itself never reached: automap_draw |
| new_automap.cpp | `automap_draw_title()` | callers never reached | every caller is itself never reached: automap_draw |
| new_automap.cpp | `automap_draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_draw |
| new_automap.cpp | `automap_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_frame |
| new_automap.cpp | `automap_get_panel_width()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_view_clip |
| new_automap.cpp | `automap_handle_click(int)` | callers never reached | every caller is itself never reached: automap_frame |
| new_automap.cpp | `automap_init()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_automap.cpp | `automap_label_box_hover()` | callers never reached | every caller is itself never reached: automap_frame |
| new_automap.cpp | `automap_label_text_input(int)` | callers never reached | every caller is itself never reached: automap_frame |
| new_automap.cpp | `automap_labels_hover()` | callers never reached | every caller is itself never reached: automap_frame |
| new_automap.cpp | `automap_labels_update_positions()` | callers never reached | every caller is itself never reached: automap_init, automap_set_layer, automap_handle_click, automap_add_label_at_mouse (+1) |
| new_automap.cpp | `automap_layer_down()` | callers never reached | every caller is itself never reached: automap_button_action |
| new_automap.cpp | `automap_layer_up()` | callers never reached | every caller is itself never reached: automap_button_action |
| new_automap.cpp | `automap_leave()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_automap.cpp | `automap_map_point_revealed(int, int, bool)` | callers never reached | every caller is itself never reached: automap_handle_click, automap_add_label_at_mouse, automap_draw_map |
| new_automap.cpp | `automap_map_to_world(float*, float*, int, int)` | callers never reached | every caller is itself never reached: automap_add_label_at_mouse |
| new_automap.cpp | `automap_mouse_in_panel(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_mouse_over_panel |
| new_automap.cpp | `automap_mouse_to_map_cell(int*, int*, int, int)` | callers never reached | every caller is itself never reached: automap_add_label_at_mouse |
| new_automap.cpp | `automap_select_label(int)` | callers never reached | every caller is itself never reached: automap_init, automap_set_layer, automap_handle_click, automap_add_label_at_mouse (+4) |
| new_automap.cpp | `automap_set_layer(int)` | callers never reached | every caller is itself never reached: automap_show_player_layer, automap_frame, automap_layer_down, automap_layer_up |
| new_automap.cpp | `automap_show_player_layer()` | callers never reached | every caller is itself never reached: automap_init, automap_button_action |
| new_automap.cpp | `automap_update_buttons()` | callers never reached | every caller is itself never reached: automap_frame |
| new_automap.cpp | `automap_update_layer_buttons()` | callers never reached | every caller is itself never reached: automap_set_layer |
| new_automap.cpp | `cmd_map_grid()` | only through a table or pointer (a hook or callback), never invoked | game/new_automap.cpp:112 |
| new_automap.cpp | `cmd_map_mask()` | only through a table or pointer (a hook or callback), never invoked | game/new_automap.cpp:155 |
| new_automap.cpp | `cmd_reset_map_labels()` | only through a table or pointer (a hook or callback), never invoked | game/new_automap.cpp:146 |
| new_automap.cpp | `cmd_show_coordinates()` | only through a table or pointer (a hook or callback), never invoked | game/new_automap.cpp:127 |
| new_buysell.cpp | `buysell_drag_scrollbar()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_frame |
| new_buysell.cpp | `buysell_goto_armor()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_button_action |
| new_buysell.cpp | `buysell_goto_inventory()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_button_action |
| new_buysell.cpp | `buysell_goto_jewelry()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_button_action |
| new_buysell.cpp | `buysell_goto_misc()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_button_action |
| new_buysell.cpp | `buysell_goto_status()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_button_action |
| new_buysell.cpp | `buysell_goto_weapons()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_button_action |
| new_buysell.cpp | `buysell_page_down()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_handle_click |
| new_buysell.cpp | `buysell_page_up()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_handle_click |
| new_buysell.cpp | `buysell_scroll_down()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_button_action |
| new_buysell.cpp | `buysell_scroll_up()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_button_action |
| new_buysell.cpp | `buysell_show_item_info()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_button_action |
| new_buysell.cpp | `ui_has_owner_character()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_handle_click, journal_handle_click, status_handle_click |
| new_charselect.cpp | `charselect_leave()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_charselect.cpp | `charselect_mouse_in_panel(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_mouse_over_panel |
| new_charselect.cpp | `mp_char_confirm_delete_cb(int)` | callers never reached | every caller is itself never reached: mp_char_confirm_delete |
| new_charselect.cpp | `mp_char_confirm_delete()` | callers never reached | every caller is itself never reached: mp_charselect_button_action |
| new_charselect.cpp | `mp_char_create()` | callers never reached | every caller is itself never reached: mp_charselect_button_action |
| new_charselect.cpp | `mp_char_delete_file()` | callers never reached | every caller is itself never reached: mp_char_confirm_delete_cb |
| new_charselect.cpp | `mp_char_format_info()` | callers never reached | every caller is itself never reached: mp_charselect_button_action |
| new_charselect.cpp | `mp_char_scan_files()` | callers never reached | every caller is itself never reached: mp_charselect_init, mp_char_create, mp_char_delete_file |
| new_charselect.cpp | `mp_charselect_back()` | callers never reached | every caller is itself never reached: mp_charselect_handle_click, mp_charselect_button_action |
| new_charselect.cpp | `mp_charselect_button_action(int)` | callers never reached | every caller is itself never reached: mp_charselect_handle_click, mp_charselect_update_buttons |
| new_charselect.cpp | `mp_charselect_close_info()` | callers never reached | every caller is itself never reached: mp_charselect_handle_click, mp_charselect_button_action |
| new_charselect.cpp | `mp_charselect_drag_scrollbar()` | callers never reached | every caller is itself never reached: mp_charselect_frame |
| new_charselect.cpp | `mp_charselect_draw_char_info()` | callers never reached | every caller is itself never reached: mp_charselect_draw |
| new_charselect.cpp | `mp_charselect_draw_char_list()` | callers never reached | every caller is itself never reached: mp_charselect_draw |
| new_charselect.cpp | `mp_charselect_draw_name_input()` | callers never reached | every caller is itself never reached: mp_charselect_draw |
| new_charselect.cpp | `mp_charselect_draw_scrollbar(int)` | callers never reached | every caller is itself never reached: mp_charselect_draw |
| new_charselect.cpp | `mp_charselect_draw_text_input()` | callers never reached | every caller is itself never reached: mp_charselect_draw |
| new_charselect.cpp | `mp_charselect_draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_draw |
| new_charselect.cpp | `mp_charselect_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_frame |
| new_charselect.cpp | `mp_charselect_get_selected_profile(bool)` | callers never reached | every caller is itself never reached: mp_char_format_info, gamecreate_init, gamelist_join_selected, mp_server_list_draw (+3) |
| new_charselect.cpp | `mp_charselect_handle_click(int)` | callers never reached | every caller is itself never reached: mp_charselect_frame |
| new_charselect.cpp | `mp_charselect_init()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_charselect.cpp | `mp_charselect_page_down(int)` | callers never reached | every caller is itself never reached: mp_charselect_handle_click |
| new_charselect.cpp | `mp_charselect_page_up(int)` | callers never reached | every caller is itself never reached: mp_charselect_handle_click |
| new_charselect.cpp | `mp_charselect_save_choice()` | callers never reached | every caller is itself never reached: mp_charselect_handle_click, mp_charselect_button_action |
| new_charselect.cpp | `mp_charselect_scroll_down(int)` | callers never reached | every caller is itself never reached: mp_charselect_button_action |
| new_charselect.cpp | `mp_charselect_scroll_up(int)` | callers never reached | every caller is itself never reached: mp_charselect_button_action |
| new_charselect.cpp | `mp_charselect_select_species(int)` | callers never reached | every caller is itself never reached: mp_charselect_init, mp_charselect_button_action, mp_char_create |
| new_charselect.cpp | `mp_charselect_update_button_states()` | callers never reached | every caller is itself never reached: mp_charselect_frame |
| new_charselect.cpp | `mp_charselect_update_buttons()` | callers never reached | every caller is itself never reached: mp_charselect_frame |
| new_charselect.cpp | `mp_charselect_update_create_button()` | callers never reached | every caller is itself never reached: mp_charselect_frame |
| new_charselect.cpp | `mp_charselect_update_scrollbar(int)` | callers never reached | every caller is itself never reached: mp_charselect_init, mp_charselect_wrap_text_input, mp_charselect_page_up, mp_charselect_page_down (+6) |
| new_charselect.cpp | `mp_charselect_wrap_text_input()` | callers never reached | every caller is itself never reached: mp_charselect_handle_click |
| new_credits.cpp | `credits_draw_lines(int, int, char*)` | callers never reached | every caller is itself never reached: credits_draw |
| new_credits.cpp | `credits_draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_draw |
| new_credits.cpp | `credits_exit()` | callers never reached | every caller is itself never reached: credits_parse_table, credits_frame |
| new_credits.cpp | `credits_finish()` | callers never reached | every caller is itself never reached: credits_frame, credits_draw |
| new_credits.cpp | `credits_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_frame |
| new_credits.cpp | `credits_get_line_size(int*, int*, char*)` | callers never reached | every caller is itself never reached: credits_parse_table, credits_draw |
| new_credits.cpp | `credits_init()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_credits.cpp | `credits_leave()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_credits.cpp | `credits_mouse_in_panel(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_mouse_over_panel |
| new_credits.cpp | `credits_parse_table()` | callers never reached | every caller is itself never reached: credits_init |
| new_help.cpp | `help_draw_page_automap()` | only through a table or pointer (a hook or callback), never invoked | game/new_help.cpp:226 |
| new_help.cpp | `help_draw_page_keyboard1()` | only through a table or pointer (a hook or callback), never invoked | game/new_help.cpp:224 |
| new_help.cpp | `help_draw_page_keyboard2()` | only through a table or pointer (a hook or callback), never invoked | game/new_help.cpp:225 |
| new_help.cpp | `help_draw_page_mouse()` | only through a table or pointer (a hook or callback), never invoked | game/new_help.cpp:223 |
| new_help.cpp | `help_draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_draw |
| new_help.cpp | `help_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_frame |
| new_help.cpp | `help_init(bool)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_help.cpp | `help_leave()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_help.cpp | `help_mouse_in_panel(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_mouse_over_panel |
| new_help.cpp | `help_next_page()` | callers never reached | every caller is itself never reached: help_frame |
| new_help.cpp | `help_prev_page()` | callers never reached | every caller is itself never reached: help_frame |
| new_hud.cpp | `death_popup()` | callers never reached | every caller is itself never reached: hud_confirm_quit_cb, hud_party_dead |
| new_hud.cpp | `hud_confirm_level_exit_cb(int)` | registered as a callback or pointer, never invoked | its address is taken in code that runs (hud_confirm_level_exit); the event or trigger never came |
| new_hud.cpp | `hud_confirm_quit_cb(int)` | callers never reached | every caller is itself never reached: hud_confirm_quit |
| new_hud.cpp | `hud_confirm_quit(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_frame |
| new_hud.cpp | `hud_dead_clear_popups()` | callers only in code not measured here | game/spells.cpp, modern/rust_spells.cpp, src/rust/pathfinding/src/spells/difftest.cpp |
| new_hud.cpp | `hud_drag_icon_begin(int, int, int, int, int, int)` | callers never reached | every caller is itself never reached: skills_handle_mouse, spells_handle_mouse, ui_choice_popup_update_buttons |
| new_hud.cpp | `hud_hot_buttons_drag()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_frame |
| new_hud.cpp | `hud_hot_buttons_handle_click()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_frame |
| new_hud.cpp | `hud_key_automap()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_handle_keys, hud_button_action |
| new_hud.cpp | `hud_key_h_cb(int)` | callers never reached | every caller is itself never reached: hud_toggle_solo_mode |
| new_hud.cpp | `hud_key_help()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_handle_keys |
| new_hud.cpp | `hud_key_pause()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_handle_keys, hud_button_action |
| new_hud.cpp | `hud_key_playmenu()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_handle_keys, hud_button_action |
| new_hud.cpp | `hud_key_save()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_handle_keys |
| new_hud.cpp | `hud_level_exit_step_back_thunk(int)` | registered as a callback or pointer, never invoked | its address is taken in code that runs (hud_confirm_level_exit); the event or trigger never came |
| new_hud.cpp | `hud_level_exit_step_back()` | callers never reached | every caller is itself never reached: hud_level_exit_step_back_thunk, hud_confirm_level_exit_cb |
| new_hud.cpp | `hud_mode_reset()` | callers never reached, some not measured | mp_respawn_player, game/living_entity.cpp |
| new_hud.cpp | `hud_party_dead()` | callers only in code not measured here | game/gameplay.cpp, modern/rust_gameplay.cpp, src/rust/pathfinding/src/gameplay/difftest.cpp |
| new_hud.cpp | `hud_portrait_action(int)` | callers never reached | every caller is itself never reached: hud_portraits_handle_click |
| new_hud.cpp | `hud_portraits_handle_click()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_frame |
| new_hud.cpp | `hud_toggle_combat_mode()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_handle_keys, hud_button_action |
| new_hud.cpp | `hud_toggle_solo_mode()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_handle_keys, hud_button_action |
| new_hud.cpp | `hud_use_hot_button(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_handle_keys |
| new_hud.cpp | `quickload()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_handle_keys |
| new_hud.cpp | `quicksave()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_handle_keys |
| new_inventory.cpp | `inventory_can_identify()` | callers never reached | every caller is itself never reached: inventory_update_item_buttons |
| new_inventory.cpp | `inventory_confirm_destroy_cb(int)` | callers never reached | every caller is itself never reached: inventory_confirm_destroy |
| new_inventory.cpp | `inventory_confirm_destroy()` | callers never reached | every caller is itself never reached: inventory_popup_result |
| new_inventory.cpp | `inventory_destroy_selected_item()` | callers never reached | every caller is itself never reached: inventory_confirm_destroy_cb |
| new_inventory.cpp | `inventory_drag_from_equip()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_frame |
| new_inventory.cpp | `inventory_drag_scrollbar()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_frame |
| new_inventory.cpp | `inventory_drag_to_equip()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_frame |
| new_inventory.cpp | `inventory_draw_drag_item()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_draw |
| new_inventory.cpp | `inventory_draw_equipped_hover()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_draw |
| new_inventory.cpp | `inventory_draw_item_preview(item_info*)` | callers never reached | every caller is itself never reached: inventory_draw_drag_item, inventory_draw_equipped_hover |
| new_inventory.cpp | `inventory_equip_index_for_button(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_handle_click |
| new_inventory.cpp | `inventory_equip_item(int, party_inventory_entry*)` | callers never reached | every caller is itself never reached: inventory_drag_to_equip |
| new_inventory.cpp | `inventory_goto_category0()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_button_action |
| new_inventory.cpp | `inventory_goto_category1()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_button_action |
| new_inventory.cpp | `inventory_goto_category3()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_button_action |
| new_inventory.cpp | `inventory_goto_category4()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_button_action |
| new_inventory.cpp | `inventory_goto_other_screen()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_button_action |
| new_inventory.cpp | `inventory_goto_status()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_button_action |
| new_inventory.cpp | `inventory_identify_item()` | callers never reached | every caller is itself never reached: inventory_popup_result |
| new_inventory.cpp | `inventory_next_member()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_button_action |
| new_inventory.cpp | `inventory_page_down()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_handle_click |
| new_inventory.cpp | `inventory_page_up()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_handle_click |
| new_inventory.cpp | `inventory_popup_result(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_frame |
| new_inventory.cpp | `inventory_prev_member()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_button_action |
| new_inventory.cpp | `inventory_preview_view_begin(int)` | callers never reached | every caller is itself never reached: inventory_draw_item_preview |
| new_inventory.cpp | `inventory_scroll_down()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_button_action |
| new_inventory.cpp | `inventory_scroll_up()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_button_action |
| new_inventory.cpp | `inventory_show_item_info()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_handle_click |
| new_inventory.cpp | `inventory_swap_rings()` | callers never reached | every caller is itself never reached: inventory_drag_from_equip |
| new_inventory.cpp | `inventory_unequip_item(int)` | callers never reached | every caller is itself never reached: inventory_drag_from_equip |
| new_inventory.cpp | `inventory_update_item_buttons(item_info*, bool)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_handle_click |
| new_inventory.cpp | `inventory_use_equipped_item_begin(int)` | callers never reached | every caller is itself never reached: inventory_use_selected_item |
| new_inventory.cpp | `inventory_use_list_item_begin(party_inventory_entry*)` | callers never reached | every caller is itself never reached: inventory_use_selected_item |
| new_inventory.cpp | `inventory_use_selected_item()` | callers never reached | every caller is itself never reached: inventory_popup_result |
| new_inventory.cpp | `world_use_equipped_item_on_object(int, Character*)` | callers only in code not measured here | game/gametarget.cpp, modern/rust_gametarget.cpp, src/rust/pathfinding/src/gametarget/difftest.cpp |
| new_inventory.cpp | `world_use_item_at_point(party_inventory_entry*, void*, int)` | callers only in code not measured here | game/gametarget.cpp, modern/rust_gametarget.cpp, src/rust/pathfinding/src/gametarget/difftest.cpp |
| new_inventory.cpp | `world_use_item_on_object(party_inventory_entry*, Character*)` | callers only in code not measured here | game/gametarget.cpp, modern/rust_gametarget.cpp, src/rust/pathfinding/src/gametarget/difftest.cpp |
| new_itemtrade.cpp | `itemtrade_accept()` | callers never reached | every caller is itself never reached: itemtrade_button_action |
| new_itemtrade.cpp | `itemtrade_begin_gold_input()` | callers never reached | every caller is itself never reached: itemtrade_party_handle_mouse |
| new_itemtrade.cpp | `itemtrade_button_action(int)` | callers never reached | every caller is itself never reached: itemtrade_handle_click, itemtrade_update_buttons |
| new_itemtrade.cpp | `itemtrade_cancel()` | callers never reached | every caller is itself never reached: itemtrade_handle_click, itemtrade_button_action |
| new_itemtrade.cpp | `itemtrade_clear_gold_input()` | callers never reached | every caller is itself never reached: itemtrade_handle_click, itemtrade_button_action |
| new_itemtrade.cpp | `itemtrade_count_party_rows()` | callers never reached | every caller is itself never reached: itemtrade_init |
| new_itemtrade.cpp | `itemtrade_drag_scrollbar()` | callers never reached | every caller is itself never reached: itemtrade_frame |
| new_itemtrade.cpp | `itemtrade_draw_gold_input()` | callers never reached | every caller is itself never reached: itemtrade_draw |
| new_itemtrade.cpp | `itemtrade_draw_list1()` | callers never reached | every caller is itself never reached: itemtrade_draw |
| new_itemtrade.cpp | `itemtrade_draw_list2()` | callers never reached | every caller is itself never reached: itemtrade_draw |
| new_itemtrade.cpp | `itemtrade_draw_party_list()` | callers never reached | every caller is itself never reached: itemtrade_draw |
| new_itemtrade.cpp | `itemtrade_draw_scrollbar()` | callers never reached | every caller is itself never reached: itemtrade_draw |
| new_itemtrade.cpp | `itemtrade_draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_draw |
| new_itemtrade.cpp | `itemtrade_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_frame |
| new_itemtrade.cpp | `itemtrade_get_panel_width()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_view_clip |
| new_itemtrade.cpp | `itemtrade_get_party_row(int)` | callers never reached | every caller is itself never reached: itemtrade_party_handle_mouse, itemtrade_draw_party_list |
| new_itemtrade.cpp | `itemtrade_handle_click(int)` | callers never reached | every caller is itself never reached: itemtrade_frame |
| new_itemtrade.cpp | `itemtrade_init()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_itemtrade.cpp | `itemtrade_leave()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_itemtrade.cpp | `itemtrade_list1_handle_mouse()` | callers never reached | every caller is itself never reached: itemtrade_frame |
| new_itemtrade.cpp | `itemtrade_list1_scroll_down()` | callers never reached | every caller is itself never reached: itemtrade_button_action |
| new_itemtrade.cpp | `itemtrade_list1_scroll_up()` | callers never reached | every caller is itself never reached: itemtrade_button_action |
| new_itemtrade.cpp | `itemtrade_list2_scroll_down()` | callers never reached | every caller is itself never reached: itemtrade_button_action |
| new_itemtrade.cpp | `itemtrade_list2_scroll_up()` | callers never reached | every caller is itself never reached: itemtrade_button_action |
| new_itemtrade.cpp | `itemtrade_mouse_in_panel(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_mouse_over_panel |
| new_itemtrade.cpp | `itemtrade_party_handle_mouse()` | callers never reached | every caller is itself never reached: itemtrade_frame |
| new_itemtrade.cpp | `itemtrade_party_page_down()` | callers never reached | every caller is itself never reached: itemtrade_handle_click |
| new_itemtrade.cpp | `itemtrade_party_page_up()` | callers never reached | every caller is itself never reached: itemtrade_handle_click |
| new_itemtrade.cpp | `itemtrade_party_scroll_down()` | callers never reached | every caller is itself never reached: itemtrade_button_action |
| new_itemtrade.cpp | `itemtrade_party_scroll_up()` | callers never reached | every caller is itself never reached: itemtrade_button_action |
| new_itemtrade.cpp | `itemtrade_submit_gold()` | callers never reached | every caller is itself never reached: itemtrade_handle_click, itemtrade_button_action |
| new_itemtrade.cpp | `itemtrade_update_buttons()` | callers never reached | every caller is itself never reached: itemtrade_frame |
| new_itemtrade.cpp | `itemtrade_update_scroll_buttons()` | callers never reached | every caller is itself never reached: itemtrade_frame |
| new_itemtrade.cpp | `itemtrade_update_scrollbar()` | callers never reached | every caller is itself never reached: itemtrade_init, itemtrade_party_page_up, itemtrade_party_page_down, itemtrade_list1_scroll_up (+6) |
| new_itemtrade.cpp | `itemtrade_update_trade_buttons()` | callers never reached | every caller is itself never reached: itemtrade_frame |
| new_journal.cpp | `journal_desc_page_down()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: journal_handle_click |
| new_journal.cpp | `journal_desc_page_up()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: journal_handle_click |
| new_journal.cpp | `journal_desc_scroll_down()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: journal_button_action |
| new_journal.cpp | `journal_desc_scroll_up()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: journal_button_action |
| new_journal.cpp | `journal_drag_scrollbar()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: journal_frame |
| new_journal.cpp | `journal_goto_inventory()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: journal_button_action |
| new_journal.cpp | `journal_goto_shop_or_status()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: journal_button_action |
| new_journal.cpp | `journal_list_page_down(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: journal_handle_click |
| new_journal.cpp | `journal_list_page_up(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: journal_handle_click |
| new_journal.cpp | `journal_list_scroll_down(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: journal_button_action |
| new_journal.cpp | `journal_list_scroll_up(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: journal_button_action |
| new_levelselect.cpp | `levelselect_leave()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_levelselect.cpp | `levelselect_mouse_in_panel(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_mouse_over_panel |
| new_levelselect.cpp | `mp_levelselect_add_chat_line(char const*, int)` | multiplayer only | every caller is in a multiplayer unit: chat_history_pump |
| new_levelselect.cpp | `mp_levelselect_back()` | callers never reached | every caller is itself never reached: mp_levelselect_handle_click, mp_levelselect_button_action |
| new_levelselect.cpp | `mp_levelselect_build_list()` | callers never reached | every caller is itself never reached: mp_levelselect_init |
| new_levelselect.cpp | `mp_levelselect_button_action(int)` | callers never reached | every caller is itself never reached: mp_levelselect_handle_click, mp_levelselect_update_buttons |
| new_levelselect.cpp | `mp_levelselect_drag_scrollbar()` | callers never reached | every caller is itself never reached: mp_levelselect_frame |
| new_levelselect.cpp | `mp_levelselect_draw_chat_input()` | callers never reached | every caller is itself never reached: mp_levelselect_draw |
| new_levelselect.cpp | `mp_levelselect_draw_chat()` | callers never reached | every caller is itself never reached: mp_levelselect_draw |
| new_levelselect.cpp | `mp_levelselect_draw_levels()` | callers never reached | every caller is itself never reached: mp_levelselect_draw |
| new_levelselect.cpp | `mp_levelselect_draw_players()` | callers never reached | every caller is itself never reached: mp_levelselect_draw |
| new_levelselect.cpp | `mp_levelselect_draw_scrollbar(int)` | callers never reached | every caller is itself never reached: mp_levelselect_draw |
| new_levelselect.cpp | `mp_levelselect_draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_draw |
| new_levelselect.cpp | `mp_levelselect_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_frame |
| new_levelselect.cpp | `mp_levelselect_handle_click(int)` | callers never reached | every caller is itself never reached: mp_levelselect_frame |
| new_levelselect.cpp | `mp_levelselect_init()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_levelselect.cpp | `mp_levelselect_kick_selected_player()` | callers never reached | every caller is itself never reached: mp_levelselect_button_action |
| new_levelselect.cpp | `mp_levelselect_page_down(int)` | callers never reached | every caller is itself never reached: mp_levelselect_handle_click |
| new_levelselect.cpp | `mp_levelselect_page_up(int)` | callers never reached | every caller is itself never reached: mp_levelselect_handle_click |
| new_levelselect.cpp | `mp_levelselect_scroll_down(int)` | callers never reached | every caller is itself never reached: mp_levelselect_button_action |
| new_levelselect.cpp | `mp_levelselect_scroll_up(int)` | callers never reached | every caller is itself never reached: mp_levelselect_button_action |
| new_levelselect.cpp | `mp_levelselect_start_thunk()` | callers never reached | every caller is itself never reached: mp_levelselect_handle_click, mp_levelselect_button_action |
| new_levelselect.cpp | `mp_levelselect_sync_selection()` | callers never reached | every caller is itself never reached: mp_levelselect_frame |
| new_levelselect.cpp | `mp_levelselect_update_buttons()` | callers never reached | every caller is itself never reached: mp_levelselect_frame |
| new_levelselect.cpp | `mp_levelselect_update_kick_button()` | callers never reached | every caller is itself never reached: mp_levelselect_frame |
| new_levelselect.cpp | `mp_levelselect_update_scrollbar(int)` | callers never reached | every caller is itself never reached: mp_levelselect_init, mp_levelselect_build_list, mp_levelselect_page_up, mp_levelselect_page_down (+4) |
| new_options.cpp | `options_apply_and_save()` | callers never reached | every caller is itself never reached: options_leave |
| new_options.cpp | `options_apply_gamma(float)` | callers never reached | every caller is itself never reached: options_init, options_drag_sliders |
| new_options.cpp | `options_button_action(int)` | callers never reached | every caller is itself never reached: options_update_buttons |
| new_options.cpp | `options_close()` | callers never reached | every caller is itself never reached: options_handle_click, options_button_action |
| new_options.cpp | `options_drag_sliders()` | callers never reached | every caller is itself never reached: options_frame |
| new_options.cpp | `options_draw_camera_speed_slider()` | callers never reached | every caller is itself never reached: options_draw |
| new_options.cpp | `options_draw_gamma_slider()` | callers never reached | every caller is itself never reached: options_draw |
| new_options.cpp | `options_draw_music_slider()` | callers never reached | every caller is itself never reached: options_draw |
| new_options.cpp | `options_draw_sfx_slider()` | callers never reached | every caller is itself never reached: options_draw |
| new_options.cpp | `options_draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_draw |
| new_options.cpp | `options_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_frame |
| new_options.cpp | `options_handle_click(int)` | callers never reached | every caller is itself never reached: options_frame |
| new_options.cpp | `options_init(bool)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_options.cpp | `options_leave()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_options.cpp | `options_mouse_in_panel(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_mouse_over_panel |
| new_options.cpp | `options_restore_volumes()` | callers never reached | every caller is itself never reached: options_leave |
| new_options.cpp | `options_set_antialias(bool)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_camera_speed(float)` | callers never reached | every caller is itself never reached: options_init, options_drag_sliders |
| new_options.cpp | `options_set_cfg_21(bool)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_cfg_34(bool)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_cfg_3c(bool)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_combat_flag(bool)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_detail_24(int)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_dialogue_camera(int)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_eax(bool)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_fog_quality(int)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_invert_camera(bool)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_lightmaps_off(bool)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_model_detail(int)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_music_volume(float)` | callers never reached | every caller is itself never reached: options_init, options_drag_sliders |
| new_options.cpp | `options_set_party_model_detail(int)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_sfx_volume(float)` | callers never reached | every caller is itself never reached: options_init, options_drag_sliders |
| new_options.cpp | `options_set_solo_confirm(bool)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_set_texture_quality(int)` | callers never reached | every caller is itself never reached: options_init, options_button_action |
| new_options.cpp | `options_update_buttons()` | callers never reached | every caller is itself never reached: options_frame |
| new_pickup.cpp | `pickup_button_action(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: pickup_handle_click |
| new_pickup.cpp | `pickup_close()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: pickup_handle_click |
| new_pickup.cpp | `pickup_drag_scrollbar()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: pickup_frame |
| new_pickup.cpp | `pickup_leave()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_pickup.cpp | `pickup_list_handle_click()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: pickup_frame |
| new_pickup.cpp | `pickup_page_down()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: pickup_handle_click |
| new_pickup.cpp | `pickup_page_up()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: pickup_handle_click |
| new_pickup.cpp | `pickup_scroll_down()` | callers never reached | every caller is itself never reached: pickup_button_action |
| new_pickup.cpp | `pickup_scroll_up()` | callers never reached | every caller is itself never reached: pickup_button_action |
| new_pickup.cpp | `pickup_take_selected()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: pickup_handle_click |
| new_pickup.cpp | `pickup_thumb_height()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: pickup_update_scrollbar |
| new_pickup.cpp | `pickup_update_buttons()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: pickup_frame |
| new_playmenu.cpp | `game_abandon_to_menu()` | callers never reached | every caller is itself never reached: mainmenu_confirm_quit_cb |
| new_playmenu.cpp | `mainmenu_confirm_new_game_cb(int)` | callers never reached | every caller is itself never reached: playmenu_confirm_new_game |
| new_playmenu.cpp | `mainmenu_confirm_quit_cb(int)` | callers never reached | every caller is itself never reached: playmenu_confirm_quit |
| new_playmenu.cpp | `open_saveload_screen()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_handle_keys |
| new_playmenu.cpp | `playmenu_button_action(int)` | callers never reached | every caller is itself never reached: playmenu_update_buttons |
| new_playmenu.cpp | `playmenu_confirm_new_game()` | callers never reached | every caller is itself never reached: playmenu_button_action |
| new_playmenu.cpp | `playmenu_confirm_quit()` | callers never reached | every caller is itself never reached: playmenu_button_action |
| new_playmenu.cpp | `playmenu_draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_draw |
| new_playmenu.cpp | `playmenu_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_frame |
| new_playmenu.cpp | `playmenu_handle_click(int)` | callers never reached | every caller is itself never reached: playmenu_frame |
| new_playmenu.cpp | `playmenu_init()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_playmenu.cpp | `playmenu_leave()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_playmenu.cpp | `playmenu_mouse_in_panel(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_mouse_over_panel |
| new_playmenu.cpp | `playmenu_open_save()` | callers never reached | every caller is itself never reached: playmenu_button_action |
| new_playmenu.cpp | `playmenu_update_buttons()` | callers never reached | every caller is itself never reached: playmenu_frame |
| new_saveload.cpp | `saveload_button_action(int)` | callers never reached | every caller is itself never reached: saveload_handle_input, saveload_update_buttons |
| new_saveload.cpp | `saveload_close()` | callers never reached | every caller is itself never reached: saveload_handle_input, saveload_save_or_load, saveload_confirm_overwrite_cb, saveload_button_action |
| new_saveload.cpp | `saveload_confirm_delete()` | callers never reached | every caller is itself never reached: saveload_button_action |
| new_saveload.cpp | `saveload_confirm_overwrite_cb(int)` | callers never reached | every caller is itself never reached: saveload_confirm_overwrite |
| new_saveload.cpp | `saveload_confirm_overwrite()` | callers never reached | every caller is itself never reached: saveload_try_save |
| new_saveload.cpp | `saveload_delete_save(int)` | callers never reached | every caller is itself never reached: saveload_confirm_delete |
| new_saveload.cpp | `saveload_drag_scrollbar()` | callers never reached | every caller is itself never reached: saveload_frame |
| new_saveload.cpp | `saveload_draw_info()` | callers never reached | every caller is itself never reached: saveload_draw |
| new_saveload.cpp | `saveload_draw_list()` | callers never reached | every caller is itself never reached: saveload_draw |
| new_saveload.cpp | `saveload_draw_scrollbar()` | callers never reached | every caller is itself never reached: saveload_draw |
| new_saveload.cpp | `saveload_draw_thumbnail()` | callers never reached | every caller is itself never reached: saveload_draw_info |
| new_saveload.cpp | `saveload_draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_draw |
| new_saveload.cpp | `saveload_format_level_name(char*, int)` | callers never reached | every caller is itself never reached: saveload_draw_list |
| new_saveload.cpp | `saveload_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_frame |
| new_saveload.cpp | `saveload_handle_input(int)` | callers never reached | every caller is itself never reached: saveload_frame |
| new_saveload.cpp | `saveload_hover_thumbnail()` | callers never reached | every caller is itself never reached: saveload_frame |
| new_saveload.cpp | `saveload_init(bool, bool)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_saveload.cpp | `saveload_leave()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_set_screen |
| new_saveload.cpp | `saveload_load_selected()` | callers never reached | every caller is itself never reached: saveload_save_or_load |
| new_saveload.cpp | `saveload_load_thumbnail(int)` | callers never reached | every caller is itself never reached: saveload_refresh, saveload_hover_thumbnail |
| new_saveload.cpp | `saveload_mouse_in_panel(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: interface_mouse_over_panel |
| new_saveload.cpp | `saveload_page_down()` | callers never reached | every caller is itself never reached: saveload_handle_input |
| new_saveload.cpp | `saveload_page_up()` | callers never reached | every caller is itself never reached: saveload_handle_input |
| new_saveload.cpp | `saveload_refresh(bool)` | callers never reached | every caller is itself never reached: saveload_init, saveload_button_action, saveload_delete_save |
| new_saveload.cpp | `saveload_save_or_load()` | callers never reached | every caller is itself never reached: saveload_handle_input, saveload_button_action |
| new_saveload.cpp | `saveload_save_to_slot()` | callers never reached | every caller is itself never reached: saveload_try_save, saveload_confirm_overwrite_cb |
| new_saveload.cpp | `saveload_scan_saves()` | callers never reached | every caller is itself never reached: saveload_refresh |
| new_saveload.cpp | `saveload_scroll_down()` | callers never reached | every caller is itself never reached: saveload_button_action |
| new_saveload.cpp | `saveload_scroll_up()` | callers never reached | every caller is itself never reached: saveload_button_action |
| new_saveload.cpp | `saveload_try_save()` | callers never reached | every caller is itself never reached: saveload_save_or_load |
| new_saveload.cpp | `saveload_update_buttons()` | callers never reached | every caller is itself never reached: saveload_frame |
| new_saveload.cpp | `saveload_update_delete_button()` | callers never reached | every caller is itself never reached: saveload_frame |
| new_saveload.cpp | `saveload_update_mode_buttons()` | callers never reached | every caller is itself never reached: saveload_refresh |
| new_saveload.cpp | `saveload_update_save_button()` | callers never reached | every caller is itself never reached: saveload_init |
| new_saveload.cpp | `saveload_update_scrollbar()` | callers never reached | every caller is itself never reached: saveload_refresh, saveload_page_up, saveload_page_down, saveload_scroll_up (+2) |
| new_saveload.cpp | `saveload_update_select_button()` | callers never reached | every caller is itself never reached: saveload_frame |
| new_skill.cpp | `skills_aimed_attack_popup_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: skills_frame |
| new_skill.cpp | `skills_build_aimed_attack_menu()` | callers never reached | every caller is itself never reached: skills_handle_mouse |
| new_skill.cpp | `skills_build_summon_menu()` | callers never reached | every caller is itself never reached: skills_handle_mouse |
| new_skill.cpp | `skills_goto_spells()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: skills_button_action |
| new_skill.cpp | `skills_handle_mouse()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: skills_frame |
| new_skill.cpp | `skills_page1()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: skills_button_action |
| new_skill.cpp | `skills_page2()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: skills_button_action |
| new_skill.cpp | `skills_page3()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: skills_button_action |
| new_skill.cpp | `skills_page4()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: skills_button_action |
| new_skill.cpp | `skills_refresh_for_character()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_interface_0x411270.cpp:112 |
| new_skill.cpp | `skills_release_drag()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: skills_frame |
| new_skill.cpp | `skills_row_hit(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: skills_draw_list |
| new_skill.cpp | `skills_summon_popup_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: skills_frame |
| new_spell.cpp | `character_cast_at_point(int, vector3*, int, int, Character*)` | callers only in code not measured here | game/gametarget.cpp, modern/rust_gametarget.cpp, src/rust/pathfinding/src/gametarget/difftest.cpp |
| new_spell.cpp | `character_use_skill_on(int, Character*, int, Character*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: character_use_skill |
| new_spell.cpp | `spells_button_action(int)` | callers never reached | every caller is itself never reached: spells_update_buttons |
| new_spell.cpp | `spells_category_tooltip(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: spells_handle_click |
| new_spell.cpp | `spells_goto_skills()` | callers never reached | every caller is itself never reached: spells_button_action |
| new_spell.cpp | `spells_handle_mouse()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: spells_frame |
| new_spell.cpp | `spells_page0()` | callers never reached | every caller is itself never reached: spells_button_action |
| new_spell.cpp | `spells_page1()` | callers never reached | every caller is itself never reached: spells_button_action |
| new_spell.cpp | `spells_page2()` | callers never reached | every caller is itself never reached: spells_button_action |
| new_spell.cpp | `spells_page3()` | callers never reached | every caller is itself never reached: spells_button_action |
| new_spell.cpp | `spells_page4()` | callers never reached | every caller is itself never reached: spells_button_action |
| new_spell.cpp | `spells_page5()` | callers never reached | every caller is itself never reached: spells_button_action |
| new_spell.cpp | `spells_refresh_for_character()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_interface_0x411270.cpp:112 |
| new_spell.cpp | `spells_release_drag()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: spells_frame |
| new_spell.cpp | `spells_row_hit(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: spells_draw_list |
| new_spell.cpp | `spells_show_tooltip(int, bool)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: spells_handle_click |
| new_spell.cpp | `spells_update_buttons()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: spells_frame |
| new_spell.cpp | `ui_party_next()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: skills_button_action |
| new_spell.cpp | `ui_party_prev()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: skills_button_action |
| new_status.cpp | `status_ai_popup_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: status_frame |
| new_status.cpp | `status_ai_popup_show()` | callers never reached | every caller is itself never reached: status_button_action |
| new_status.cpp | `status_apply_skill_points()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: status_leave |
| new_status.cpp | `status_button_action(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: status_handle_click |
| new_status.cpp | `status_chain_popup_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: status_frame |
| new_status.cpp | `status_confirm_close()` | callers never reached | every caller is itself never reached: status_button_action |
| new_status.cpp | `status_confirm_inventory()` | callers never reached | every caller is itself never reached: status_button_action |
| new_status.cpp | `status_confirm_skills_b_cb(int)` | callers never reached | every caller is itself never reached: status_confirm_skills_switch_member |
| new_status.cpp | `status_confirm_skills_b_cb2(int)` | callers never reached | every caller is itself never reached: status_confirm_skills_switch_member |
| new_status.cpp | `status_confirm_skills_cb(int)` | registered as a callback or pointer, never invoked | its address is taken in code that runs (status_confirm_skills); the event or trigger never came |
| new_status.cpp | `status_confirm_skills_switch_member(bool)` | callers never reached | every caller is itself never reached: status_button_action |
| new_status.cpp | `status_drag_scrollbar()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: status_frame |
| new_status.cpp | `status_goto_shop_or_inventory()` | callers never reached | every caller is itself never reached: status_button_action |
| new_status.cpp | `status_handle_skill_buttons()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: status_frame |
| new_status.cpp | `status_page_down()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: status_handle_click |
| new_status.cpp | `status_page_up()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: status_handle_click |
| new_status.cpp | `status_scroll_down()` | callers never reached | every caller is itself never reached: status_button_action |
| new_status.cpp | `status_scroll_up()` | callers never reached | every caller is itself never reached: status_button_action |
| new_status.cpp | `status_show_next_member()` | callers never reached | every caller is itself never reached: status_confirm_skills_switch_member, status_confirm_skills_b_cb2 |
| new_status.cpp | `status_show_prev_member()` | callers never reached | every caller is itself never reached: status_confirm_skills_switch_member, status_confirm_skills_b_cb |
| new_status.cpp | `status_show_skill_tooltip(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: status_handle_click |
| new_status.cpp | `status_skill_decrement(int)` | callers never reached | every caller is itself never reached: status_handle_skill_buttons |
| new_status.cpp | `status_skill_increment(int)` | callers never reached | every caller is itself never reached: status_handle_skill_buttons |
| new_status.cpp | `status_update_buttons()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: status_frame |
| new_tutorial.cpp | `cmd_Ignore_tutorial()` | only through a table or pointer (a hook or callback), never invoked | game/new_tutorial.cpp:69 |
| new_tutorial.cpp | `tutorial_close()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: tutorial_frame |
| new_tutorial.cpp | `tutorial_layout(int*, int*, int*, int*, int*, int*)` | callers never reached | every caller is itself never reached: tutorial_ok_hit_test |
| new_tutorial.cpp | `tutorial_ok_hit_test()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: tutorial_frame |
| unnamed_dialogue_box_0x4d6660.cpp | `dialogue_box::alloc_label()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: dialogue_box::add_text |
| unnamed_dialogue_box_0x4d6660.cpp | `dialogue_box::free_label(char*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: dialogue_box::add_text |
| unnamed_dialogue_box_0x4d6660.cpp | `dialogue_box::scroll_next_page()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: dialogue_frame |
| unnamed_dialogue_table_0x4feb50.cpp | `conversation_topic::push_clear_important(conversation_speaker_ref*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: conversation::parse_table |
| unnamed_interface_0x411270.cpp | `cmd_show_ui()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_interface_0x411270.cpp:2030 |
| unnamed_interface_0x411270.cpp | `options_draw_version()` | callers never reached | every caller is itself never reached: options_draw |
| unnamed_interface_0x411270.cpp | `party_cycle(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: hud_handle_keys |
| unnamed_interface_0x411270.cpp | `party_find_next_member(bool)` | callers never reached | every caller is itself never reached: statscreen_show_next_member |
| unnamed_interface_0x411270.cpp | `party_find_prev_member(bool)` | callers never reached | every caller is itself never reached: statscreen_show_prev_member |
| unnamed_interface_0x411270.cpp | `statscreen_set_reduced_textures(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: statscreen_refresh_anim |
| unnamed_interface_0x411270.cpp | `statscreen_show_next_member(bool)` | callers never reached | every caller is itself never reached: inventory_next_member, status_show_next_member |
| unnamed_interface_0x411270.cpp | `statscreen_show_prev_member(bool)` | callers never reached | every caller is itself never reached: inventory_prev_member, status_show_prev_member |
| unnamed_interface_0x411270.cpp | `ui_choice_popup_draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: mp_draw_loading_status, inventory_draw, skills_draw, status_draw |
| unnamed_interface_0x411270.cpp | `ui_choice_popup_frame(int)` | callers never reached | every caller is itself never reached: hud_confirm_quit, inventory_popup_result, pxochat_checking_version_popup_frame, pxochat_version_error_popup_frame (+7) |
| unnamed_interface_0x411270.cpp | `ui_choice_popup_handle_click(int)` | callers never reached | every caller is itself never reached: ui_choice_popup_frame |
| unnamed_interface_0x411270.cpp | `ui_choice_popup_hit_test()` | callers never reached | every caller is itself never reached: ui_choice_popup_handle_click, ui_choice_popup_update_buttons |
| unnamed_interface_0x411270.cpp | `ui_choice_popup_is_active()` | callers never reached | every caller is itself never reached: hud_confirm_quit, options_update_buttons |
| unnamed_interface_0x411270.cpp | `ui_choice_popup_show(char const*, int, int, int, char**, int, int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: inventory_handle_click, status_handle_click |
| unnamed_interface_0x411270.cpp | `ui_choice_popup_update_buttons()` | callers never reached | every caller is itself never reached: ui_choice_popup_frame |
| unnamed_interface_0x411270.cpp | `ui_choice_popup_wait_release()` | callers never reached | every caller is itself never reached: ui_choice_popup_frame |
| unnamed_interface_0x411270.cpp | `ui_draw_panel_frame(int, int, int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: mp_draw_loading_status |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_button_action(int)` | callers never reached | every caller is itself never reached: item_info_popup_handle_click, item_info_popup_update_buttons |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_close()` | callers never reached | every caller is itself never reached: item_info_popup_handle_click, item_info_popup_button_action |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_drag_scrollbar()` | callers never reached | every caller is itself never reached: item_info_popup_frame |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_draw_model()` | callers never reached | every caller is itself never reached: item_info_popup_render |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_draw_scrollbar()` | callers never reached | every caller is itself never reached: item_info_popup_render |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_draw_text()` | callers never reached | every caller is itself never reached: item_info_popup_render |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_draw_title()` | callers never reached | every caller is itself never reached: item_info_popup_render |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_frame(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_frame, inventory_frame |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_handle_click(int)` | callers never reached | every caller is itself never reached: item_info_popup_frame |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_open_item(item_info*)` | callers never reached | every caller is itself never reached: inventory_show_item_info, inventory_identify_item |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_open_type(int)` | callers never reached | every caller is itself never reached: buysell_show_item_info |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_page_down()` | callers never reached | every caller is itself never reached: item_info_popup_handle_click |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_page_up()` | callers never reached | every caller is itself never reached: item_info_popup_handle_click |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_render()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: buysell_draw, inventory_draw |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_scroll_down()` | callers never reached | every caller is itself never reached: item_info_popup_button_action |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_scroll_up()` | callers never reached | every caller is itself never reached: item_info_popup_button_action |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_setup()` | callers never reached | every caller is itself never reached: item_info_popup_open_item, item_info_popup_open_type |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_update_buttons()` | callers never reached | every caller is itself never reached: item_info_popup_frame |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_update_scrollbar()` | callers never reached | every caller is itself never reached: item_info_popup_setup, item_info_popup_page_up, item_info_popup_page_down, item_info_popup_scroll_up (+2) |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_view_begin()` | callers never reached | every caller is itself never reached: item_info_popup_draw_model |
| unnamed_item_info_popup_0x418580.cpp | `item_info_popup_view_end()` | callers never reached | every caller is itself never reached: item_info_popup_draw_model |
| unnamed_worldmap_automap_0x42f1e0.cpp | `automap_is_cell_revealed(int, int, int, int)` | callers never reached | every caller is itself never reached: automap_map_point_revealed, automap_draw_map |
| unnamed_worldmap_automap_0x42f1e0.cpp | `automap_label_alloc()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: savegame::read_automap_labels, automap_labels_parse_table |
| unnamed_worldmap_automap_0x42f1e0.cpp | `automap_label_delete(int)` | callers never reached | every caller is itself never reached: automap_handle_click |
| unnamed_worldmap_automap_0x42f1e0.cpp | `automap_labels_reset_default()` | console command only | callers: cmd_reset_map_labels |
| unnamed_worldmap_automap_0x42f1e0.cpp | `automap_labels_save()` | console command only | callers: cmd_save_map_labels |
| unnamed_worldmap_automap_0x42f1e0.cpp | `automap_layer_map_index(int)` | callers never reached | every caller is itself never reached: automap_show_player_layer, automap_frame |
| unnamed_worldmap_automap_0x42f1e0.cpp | `automap_world_to_map(float*, float*, float, float)` | callers never reached | every caller is itself never reached: automap_center_on_player, automap_labels_update_positions, automap_handle_click, automap_draw_map |
| unnamed_worldmap_automap_0x42f1e0.cpp | `cmd_save_map_labels()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_worldmap_automap_0x42f1e0.cpp:719 |
| unnamed_worldmap_automap_0x42f1e0.cpp | `pxo_login_step()` | multiplayer only | every caller is in a multiplayer unit: pxochat_login_frame |
| unnamed_worldmap_automap_0x42f1e0.cpp | `pxo_read_login()` | callers never reached | every caller is itself never reached: pxo_login_step |
| unnamed_worldmap_automap_0x42f1e0.cpp | `state_credits_enter()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_gameseq_0x401000.cpp:43 |
| unnamed_worldmap_automap_0x42f1e0.cpp | `state_credits_frame()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_gameseq_0x401000.cpp:43 |
| unnamed_worldmap_automap_0x42f1e0.cpp | `state_debug_help_enter()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_gameseq_0x401000.cpp:41 |
| unnamed_worldmap_automap_0x42f1e0.cpp | `state7_frame()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_gameseq_0x401000.cpp:41 |
| unnamed_worldmap_automap_0x42f1e0.cpp | `state7_leave()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_gameseq_0x401000.cpp:41 |
| ui_container.cpp | `ui_container::create(ui_element*, int, int, int, int, int, int, bool)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_slider_base::create, ui_slider::create_scrollbar |
| ui_container.cpp | `ui_container::draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: dialogue_draw, dialogue_box::draw, dialogue_topic_list::draw, ui_gadget::draw |
| ui_container.cpp | `ui_container::dtor()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: script_editor_close, ui_gadget::dtor, ui_listbox::dtor, ui_button::dtor |
| ui_container.cpp | `ui_container::get_mask_pixel(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_gadget::hit_test, ui_draw, ui_process |
| ui_container.cpp | `ui_container::load_mask_bitmap(char const*)` | callers never reached, some not measured | ui_window::parse_container, ui_window::load_table, vsdk/window.cpp:1342 |
| ui_container.cpp | `ui_container::process(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_templeint2_black_knight_revive, inventory_draw_character, status_draw_model, script_entry_start |
| ui_container.cpp | `ui_container::set_label(char const*)` | callers never reached | every caller is itself never reached: ui_window::parse_container |
| ui_container.cpp | `ui_container::set_mask_bitmap(int, char const*)` | callers never reached, some not measured | ui_container::load_mask_bitmap, ui_window::load_mask_bitmap, vsdk/window.cpp:1354 |
| ui_container.cpp | `ui_container::set_tooltip(char const*, int, int, int, int)` | callers never reached, some not measured | ui_window::parse_button, ui_window::parse_checkbox, ui_window::parse_container, vsdk/unnamed_checkbox_0x553ba0.cpp:105 |
| unnamed_checkbox_0x553ba0.cpp | `cb_line(float, float, float, float)` | callers never reached | every caller is itself never reached: ui_checkbox::draw |
| unnamed_checkbox_0x553ba0.cpp | `ui_checkbox::create(ui_element*, int, int, int, int, char const*, int, int, int, bool, int, bool)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_slider_base::create, ui_slider::create_scrollbar |
| unnamed_checkbox_0x553ba0.cpp | `ui_checkbox::draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: dialogue_draw, dialogue_box::draw, dialogue_topic_list::draw, ui_gadget::draw |
| unnamed_checkbox_0x553ba0.cpp | `ui_checkbox::dtor()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: script_editor_close, ui_gadget::dtor, ui_listbox::dtor, ui_button::dtor |
| unnamed_checkbox_0x553ba0.cpp | `ui_checkbox::is_checked()` | callers never reached | every caller is itself never reached: script_editor_list_scripts_filter_cb, script_editor_save_name_cb, script_save_files, script_editor_save_kind_radio_cb (+8) |
| unnamed_checkbox_0x553ba0.cpp | `ui_checkbox::is_selectable()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_window::process |
| unnamed_checkbox_0x553ba0.cpp | `ui_checkbox::process(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_templeint2_black_knight_revive, inventory_draw_character, status_draw_model, script_entry_start |
| unnamed_checkbox_0x553ba0.cpp | `ui_checkbox::set_checked(bool)` | callers never reached | every caller is itself never reached: script_editor_show_creature_info, script_editor_list_door_sounds, script_editor_show_door_lock, script_editor_show_script_dialog (+1) |
| unnamed_checkbox_0x553ba0.cpp | `ui_checkbox::set_tooltip(char const*, int, int, int)` | callers never reached, some not measured | ui_window::parse_button, ui_window::parse_checkbox, ui_window::parse_container, vsdk/ui_container.cpp:68 |
| unnamed_checkbox_0x553ba0.cpp | `ui_checkbox::toggle()` | callers never reached, some not measured | ui_checkbox::process, ui_radio_button::process, modern/keys.cpp |
| unnamed_checkbox_0x553ba0.cpp | `ui_radio_button::create(ui_gadget*, int, int, int, int, char const*, int, int, int, int, bool)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_slider_base::create, ui_slider::create_scrollbar |
| unnamed_checkbox_0x553ba0.cpp | `ui_radio_button::process(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_templeint2_black_knight_revive, inventory_draw_character, status_draw_model, script_entry_start |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::clear_focus()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_window::process |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::clear_hotspot()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::clear_window_refs()` | callers never reached | every caller is itself never reached: ui_gadget::set_disabled, ui_gadget::set_enabled |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::find_nearest_down(int, int)` | callers never reached | every caller is itself never reached: ui_window::nav_down |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::find_nearest_left(int, int)` | callers never reached | every caller is itself never reached: ui_window::nav_left |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::find_nearest_right(int, int)` | callers never reached | every caller is itself never reached: ui_window::nav_right |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::find_nearest_up(int, int)` | callers never reached | every caller is itself never reached: ui_window::nav_up |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::get_first_child()` | callers never reached | every caller is itself never reached: ui_radio_button::process, ui_radio_button::create |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::get_hotspot()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::get_mask_pixel(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_gadget::hit_test, ui_draw, ui_process |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::get_next_sibling()` | callers never reached | every caller is itself never reached: ui_radio_button::process |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::get_parent()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::identity(int)` | callers only in code not measured here | game/unnamed_luminar_0x4c8d10.cpp, game/unnamed_tentacle_beast_0x4c6480.cpp, src/rust/pathfinding/src/late_bosses/difftest.cpp (member name match; may be another class's) |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::is_selectable()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_window::process |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::is_shown()` | callers never reached, some not measured | script_editor_script_name_cb, script_editor_door_field_cb, ui_checkbox::is_selectable, vsdk/unnamed_ui_element_0x542cd0.cpp:164 |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::set_disabled(bool)` | callers never reached, some not measured | state6_button_cb, state6_listbox_cb, state6_enter, game/unnamed_script_editor_0x4de0b0.cpp:5270 |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::set_enabled(bool)` | callers never reached, some not measured | state6_button_cb, state6_listbox_cb, script_editor_handle_input, vsdk/unnamed_ui_element_0x542cd0.cpp:142 |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::set_hotkey(int, int)` | callers never reached | every caller is itself never reached: state6_enter, script_editor_create_ui, ui_window::parse_button, ui_window::parse_checkbox (+1) |
| unnamed_gadget_0x52bfe0.cpp | `ui_gadget::set_hotspot(int)` | callers never reached | every caller is itself never reached: ui_window::parse_button |
| unnamed_gadget_0x52bfe0.cpp | `ui_state_bitmap::get_bitmap()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_gadget_0x52bfe0.cpp | `ui_state_bitmap::set(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: LoadSettings, decal_record::set_frame, editor_dialog_init, shadow_record_add |
| unnamed_inputbox_0x5521a0.cpp | `ui_inputbox::create(ui_element*, int, int, int, int, int, int, bool)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_slider_base::create, ui_slider::create_scrollbar |
| unnamed_inputbox_0x5521a0.cpp | `ui_inputbox::draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: dialogue_draw, dialogue_box::draw, dialogue_topic_list::draw, ui_gadget::draw |
| unnamed_inputbox_0x5521a0.cpp | `ui_inputbox::dtor()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: script_editor_close, ui_gadget::dtor, ui_listbox::dtor, ui_button::dtor |
| unnamed_inputbox_0x5521a0.cpp | `ui_inputbox::get_text()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_draw |
| unnamed_inputbox_0x5521a0.cpp | `ui_inputbox::is_char_allowed(char)` | callers never reached | every caller is itself never reached: ui_inputbox::process |
| unnamed_inputbox_0x5521a0.cpp | `ui_inputbox::is_selectable()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_window::process |
| unnamed_inputbox_0x5521a0.cpp | `ui_inputbox::numpad_to_ascii(int)` | callers never reached | every caller is itself never reached: ui_inputbox::process |
| unnamed_inputbox_0x5521a0.cpp | `ui_inputbox::process(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_templeint2_black_knight_revive, inventory_draw_character, status_draw_model, script_entry_start |
| unnamed_inputbox_0x5521a0.cpp | `ui_inputbox::set_invalid_chars(char const*)` | callers never reached | every caller is itself never reached: ui_window::parse_inputbox |
| unnamed_inputbox_0x5521a0.cpp | `ui_inputbox::set_text(char const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::add_entry |
| unnamed_inputbox_0x5521a0.cpp | `ui_inputbox::set_tooltip(char const*, int, int, int)` | callers never reached, some not measured | ui_window::parse_button, ui_window::parse_checkbox, ui_window::parse_container, vsdk/ui_container.cpp:68 |
| unnamed_inputbox_0x5521a0.cpp | `ui_inputbox::set_valid_chars(char const*)` | callers never reached | every caller is itself never reached: script_editor_create_ui, ui_window::parse_inputbox |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox_entry::line_at_y_or_none(int)` | callers never reached | every caller is itself never reached: ui_listbox::scroll_page_up, ui_listbox::scroll_page_down, ui_listbox::set_vscroll_fraction |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox_entry::line_at_y_with_spacing(int)` | callers never reached | every caller is itself never reached: ui_listbox::scroll_line_up, ui_listbox::scroll_line_down |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox_entry::line_at_y(int)` | callers never reached | every caller is itself never reached: ui_listbox::scroll_line_up |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox_entry::line_bottom(int)` | callers never reached | every caller is itself never reached: ui_listbox::scroll_line_up, ui_listbox::scroll_line_down, ui_listbox::snap_scroll_bottom |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox_entry::line_top(int)` | callers never reached | every caller is itself never reached: ui_listbox::scroll_line_up |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox_entry::set_font(int)` | the script editor | every caller is in the editor: script_editor_create_ui, script_editor_fill_action_list, script_editor_list_ambient_sounds, script_editor_list_door_sounds |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox_entry::set_indent(int)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox_entry::set_line_spacing(int)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox_entry::set_text(char const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::add_entry |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox_entry::set_wrap_indent(int)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::clear_selection()` | callers never reached, some not measured | script_editor_show_level_item, script_editor_list_door_sounds, game/unnamed_script_editor_0x4de0b0.cpp:4982 |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::entry_above(int)` | callers never reached | every caller is itself never reached: ui_listbox::scroll_line_up |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::entry_at_y(int)` | callers never reached | every caller is itself never reached: ui_listbox::scroll_line_up, ui_listbox::scroll_line_down |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::get_content_width()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::update_hscrollbar, ui_slider::create_scrollbar |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::get_hscroll_fraction()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::get_vscroll_fraction()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::is_empty()` | callers only in code not measured here | src/rust/pathfinding/src/khosani_lab/tests.rs, src/rust/pathfinding/src/registry.rs (member name match; may be another class's) |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::is_entry_bottom_visible(ui_listbox_entry*)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::remove_by_text(char const*)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::remove_entry(ui_listbox_entry*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::add_entry |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::scroll_left()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::sync_scrollbars, ui_listbox::process |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::scroll_line_down()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::sync_scrollbars, ui_listbox::process, ui_listbox::select_next |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::scroll_line_up()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::sync_scrollbars, ui_listbox::process, ui_listbox::select_prev |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::scroll_page_down()` | callers never reached | every caller is itself never reached: ui_listbox::select_page_down |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::scroll_page_left()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::scroll_page_right()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::scroll_page_up()` | callers never reached | every caller is itself never reached: ui_listbox::select_page_up |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::scroll_right()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::sync_scrollbars, ui_listbox::process |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::select_by_data(int, bool)` | callers never reached | every caller is itself never reached: state6_button_cb, script_editor_create_ui, script_editor_fill_action_list, script_editor_fill_action_lists (+2) |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::select_page_down()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::process |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::select_page_up()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::process |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::set_hscroll_fraction(float, bool)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::set_sorted(bool)` | the script editor | every caller is in the editor: script_editor_fill_action_lists, script_editor_apply_action_params |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::set_tooltip(char const*, int, int, int)` | callers never reached, some not measured | ui_window::parse_button, ui_window::parse_checkbox, ui_window::parse_container, vsdk/ui_container.cpp:68 |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::set_vscroll_fraction(float, bool)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_listbox_0x52ca60.cpp | `ui_listbox::snap_scroll_bottom(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::set_vscroll |
| unnamed_ui_button_0x526940.cpp | `ui_button::can_accept_drop()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_button::process |
| unnamed_ui_button_0x526940.cpp | `ui_button::create_in_parent(ui_gadget*, int, int, int, int, int, int, bool)` | callers never reached, some not measured | ui_window::parse_button, include/vsdk/ui/ui_gadgets.h |
| unnamed_ui_button_0x526940.cpp | `ui_button::fire_click(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_button::process |
| unnamed_ui_button_0x526940.cpp | `ui_button::get_drag_origin(int*, int*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_draw |
| unnamed_ui_button_0x526940.cpp | `ui_button::get_flags()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_draw, ui_window::init |
| unnamed_ui_button_0x526940.cpp | `ui_button::get_text()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_draw |
| unnamed_ui_button_0x526940.cpp | `ui_button::is_latched()` | the script editor | every caller is in the editor: script_editor_frame, script_editor_handle_input, script_editor_store_string, script_editor_show_selection_panel |
| unnamed_ui_button_0x526940.cpp | `ui_button::is_selectable()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_window::process |
| unnamed_ui_button_0x526940.cpp | `ui_button::press()` | registered as a callback or pointer, never invoked | its address is taken in code that runs (CdCheck); the event or trigger never came |
| unnamed_ui_button_0x526940.cpp | `ui_button::set_latched(bool)` | the script editor | every caller is in the editor: script_editor_handle_input, script_editor_place_creature, script_editor_add_navpoint, script_editor_update_buttons |
| unnamed_ui_button_0x526940.cpp | `ui_button::set_repeats(bool)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_ui_button_0x526940.cpp | `ui_button::set_tooltip(char const*, int, int, int)` | callers never reached, some not measured | ui_window::parse_button, ui_window::parse_checkbox, ui_window::parse_container, vsdk/ui_container.cpp:68 |
| unnamed_ui_button_0x526940.cpp | `ui_button::toggle_latched()` | the script editor | every caller is in the editor: script_editor_on_pos_ori, script_editor_on_new, script_editor_cutscene_button_cb |
| unnamed_ui_button_0x526940.cpp | `ui_button::was_double_clicked()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_ui_button_0x526940.cpp | `ui_button::was_left_clicked()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_ui_element_0x542cd0.cpp | `ui_element::is_shown()` | callers never reached, some not measured | script_editor_script_name_cb, script_editor_door_field_cb, ui_checkbox::is_selectable, vsdk/unnamed_gadget_0x52bfe0.cpp:265 |
| unnamed_ui_element_0x542cd0.cpp | `ui_element::set_disabled(bool)` | callers never reached, some not measured | state6_button_cb, state6_listbox_cb, state6_enter, game/unnamed_script_editor_0x4de0b0.cpp:5270 |
| unnamed_ui_element_0x542cd0.cpp | `ui_element::set_enabled(bool)` | callers never reached, some not measured | state6_button_cb, state6_listbox_cb, script_editor_handle_input, vsdk/unnamed_gadget_0x52bfe0.cpp:489 |
| unnamed_ui_element_0x542cd0.cpp | `ui_element::set_position(int, int)` | callers only in code not measured here | include/vsdk/math/matrix.h, vsdk/character_instance.cpp, vsdk/matrix.cpp (member name match; may be another class's) |
| unnamed_ui_element_0x542cd0.cpp | `ui_element::set_size(int, int)` | callers never reached, some not measured | state6_button_cb, state6_listbox_cb, include/vsdk/geom/effect_mem.h, vsdk/unnamed_vfx_emitter_0x55ff00.cpp |
| unnamed_ui_manager_0x52f570.cpp | `ui_container::get_mask_buffer()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_draw |
| unnamed_ui_manager_0x52f570.cpp | `ui_destroy_all_windows()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ui_manager_0x52f570.cpp | `ui_find_gadget_by_name(char const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ui_manager_0x52f570.cpp | `ui_get_top_modal_window()` | the script editor | every caller is in the editor: script_editor_handle_input |
| unnamed_ui_manager_0x52f570.cpp | `ui_play_sound(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::process, ui_button::process, ui_slider_base::process |
| unnamed_ui_manager_0x52f570.cpp | `ui_pop_group()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: script_editor_close |
| unnamed_ui_manager_0x52f570.cpp | `ui_push_group()` | callers never reached | every caller is itself never reached: state6_enter, script_editor_create_ui |
| unnamed_ui_slider_0x55e040.cpp | `ui_draw_sunken(int, int, int, int, Color*, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ui_slider_0x55e040.cpp | `ui_gadget::draw_bevel(Color*, Color*, int, int)` | callers never reached | every caller is itself never reached: ui_container::draw |
| unnamed_ui_slider_0x55e040.cpp | `ui_gadget::fill_inset(Color, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_button::draw |
| unnamed_ui_slider_0x55e040.cpp | `ui_slider_base::get_count()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_ui_slider_0x55e040.cpp | `ui_slider_base::set_count(int)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_ui_slider_0x55e040.cpp | `ui_slider_base::set_tooltip(char const*, int, int, int)` | callers never reached, some not measured | ui_window::parse_button, ui_window::parse_checkbox, ui_window::parse_container, vsdk/ui_container.cpp:68 |
| unnamed_ui_slider_0x55e040.cpp | `ui_slider::get_range()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_ui_slider_0x55e040.cpp | `ui_slider::set_visible_count(int)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_ui_slider_0x55e040.cpp | `ui_tooltip::draw()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: dialogue_draw, dialogue_box::draw, dialogue_topic_list::draw, ui_gadget::draw |
| unnamed_ui_static_0x527e20.cpp | `ui_static::get_text()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_draw |
| unnamed_ui_static_0x527e20.cpp | `ui_static::set_justification(int, int)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_ui_static_0x527e20.cpp | `ui_static::set_text_offset(int, int)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_ui_static_0x527e20.cpp | `ui_static::set_text(char const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::add_entry |
| unnamed_ui_static_0x527e20.cpp | `ui_static::set_tooltip(char const*, int, int, int)` | callers never reached, some not measured | ui_window::parse_button, ui_window::parse_checkbox, ui_window::parse_container, vsdk/ui_container.cpp:68 |
| window.cpp | `ui_stub_ret_52afe0()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| window.cpp | `ui_window::find_gadget_by_id(int)` | the script editor | every caller is in the editor: editor_dialog_handle_event, script_editor_on_pos_ori, script_editor_ambient_field_cb, script_editor_door_field_cb |
| window.cpp | `ui_window::find_gadget_by_name(char const*)` | callers never reached | every caller is itself never reached: ui_find_gadget_by_name |
| window.cpp | `ui_window::get_flags()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_draw, ui_window::init |
| window.cpp | `ui_window::get_mouse_over_gadget()` | no caller in the source | member function; its name appears nowhere else |
| window.cpp | `ui_window::get_selected_gadget()` | no caller in the source | member function; its name appears nowhere else |
| window.cpp | `ui_window::is_shown()` | callers never reached, some not measured | script_editor_script_name_cb, script_editor_door_field_cb, ui_checkbox::is_selectable, vsdk/unnamed_gadget_0x52bfe0.cpp:265 |
| window.cpp | `ui_window::load_background_bitmap(char const*)` | callers never reached | every caller is itself never reached: ui_window::load_table |
| window.cpp | `ui_window::load_mask_bitmap(char const*)` | callers never reached, some not measured | ui_window::parse_container, ui_window::load_table, vsdk/ui_container.cpp:93 |
| window.cpp | `ui_window::load_table(char const*, int)` | no caller in the source | member function; its name appears nowhere else |
| window.cpp | `ui_window::nav_down(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_window::handle_arrow_key |
| window.cpp | `ui_window::nav_left(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_window::handle_arrow_key |
| window.cpp | `ui_window::nav_right(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_window::handle_arrow_key |
| window.cpp | `ui_window::nav_up(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_window::handle_arrow_key |
| window.cpp | `ui_window::parse_button(TextFile*, ui_element*)` | callers never reached | every caller is itself never reached: ui_window::parse_container, ui_window::parse_slider, ui_window::load_table |
| window.cpp | `ui_window::parse_checkbox(TextFile*, ui_element*)` | callers never reached | every caller is itself never reached: ui_window::parse_container, ui_window::load_table |
| window.cpp | `ui_window::parse_container(TextFile*, ui_element*)` | callers never reached | every caller is itself never reached: ui_window::load_table |
| window.cpp | `ui_window::parse_hotkey(TextFile*)` | callers never reached | every caller is itself never reached: ui_window::parse_button, ui_window::parse_checkbox, ui_window::parse_radio_button |
| window.cpp | `ui_window::parse_inputbox(TextFile*, ui_element*)` | callers never reached | every caller is itself never reached: ui_window::parse_container, ui_window::load_table |
| window.cpp | `ui_window::parse_listbox(TextFile*, ui_element*)` | callers never reached | every caller is itself never reached: ui_window::parse_container, ui_window::load_table |
| window.cpp | `ui_window::parse_radio_button(TextFile*, ui_element*)` | callers never reached | every caller is itself never reached: ui_window::parse_container |
| window.cpp | `ui_window::parse_slider(TextFile*, ui_element*)` | callers never reached | every caller is itself never reached: ui_window::parse_container, ui_window::parse_listbox, ui_window::load_table |
| window.cpp | `ui_window::parse_static(TextFile*, ui_element*)` | callers never reached | every caller is itself never reached: ui_window::parse_container, ui_window::load_table |
| window.cpp | `ui_window::set_background_bitmap(int, char const*)` | callers never reached | every caller is itself never reached: ui_window::load_background_bitmap |
| window.cpp | `ui_window::set_mask_bitmap(int, char const*)` | callers never reached, some not measured | ui_container::load_mask_bitmap, ui_window::load_mask_bitmap, vsdk/ui_container.cpp:108 |
| window.cpp | `ui_window::set_tooltip(char const*, int, int, int, int)` | callers never reached, some not measured | ui_window::parse_button, ui_window::parse_checkbox, ui_window::parse_container, vsdk/ui_container.cpp:68 |

## Rendering (187)

| Unit | Function | Reason | Detail |
|---|---|---|---|
| levelrender.cpp | `cmd_small_mesh_threshold()` | only through a table or pointer (a hook or callback), never invoked | game/levelrender.cpp:153 |
| levelrender.cpp | `cmd_space_mult()` | only through a table or pointer (a hook or callback), never invoked | game/levelrender.cpp:131 |
| levelrender.cpp | `cmd_time_mult()` | only through a table or pointer (a hook or callback), never invoked | game/levelrender.cpp:110 |
| levelrender.cpp | `levelrender_draw_list_d3d(lobj*, int, unsigned int, attached_light**)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: levelrender_draw_list |
| levelrender.cpp | `levelrender_draw_list_glide(lobj*, int, unsigned int, attached_light**)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: levelrender_draw_list |
| s3d.cpp | `ccmd_lmap_off_handler()` | only through a table or pointer (a hook or callback), never invoked | game/s3d.cpp:216 |
| s3d.cpp | `ccmd_lmap_reset_handler()` | only through a table or pointer (a hook or callback), never invoked | game/s3d.cpp:197 |
| s3d.cpp | `cmd_load_lightmaps()` | only through a table or pointer (a hook or callback), never invoked | game/s3d.cpp:132 |
| s3d.cpp | `cmd_p3d_files()` | only through a table or pointer (a hook or callback), never invoked | game/s3d.cpp:159 |
| s3d.cpp | `cmd_test_meshes_on_load()` | only through a table or pointer (a hook or callback), never invoked | game/s3d.cpp:104 |
| s3d.cpp | `lmap_off_all()` | callers never reached | every caller is itself never reached: ccmd_lmap_off_handler |
| s3d.cpp | `lmap_reset_all()` | callers never reached | every caller is itself never reached: ccmd_lmap_reset_handler |
| s3d.cpp | `s3d_read_color_record(File*, s3d_color_record*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: level_load_s3d |
| unnamed_decals_0x4bbe80.cpp | `s3d_geom_block::~s3d_geom_block()` | constructor, destructor or operator |  |
| unnamed_frame_0x4323e0.cpp | `cmd_gr_info()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_frame_0x4323e0.cpp:550 |
| unnamed_frame_0x4323e0.cpp | `cmd_net_stats()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_frame_0x4323e0.cpp:523 |
| unnamed_frame_0x4323e0.cpp | `cmd_show_framerate()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_frame_0x4323e0.cpp:89 |
| unnamed_frame_0x4323e0.cpp | `cmd_show_hud_info()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_frame_0x4323e0.cpp:469 |
| unnamed_frame_0x4323e0.cpp | `cmd_targa()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_frame_0x4323e0.cpp:496 |
| unnamed_frame_0x4323e0.cpp | `screenshot_debug_hook(char const*)` | callers never reached | every caller is itself never reached: screenshot_save |
| unnamed_frame_0x4323e0.cpp | `screenshot_save()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: FrameEnd |
| unnamed_frame_0x4323e0.cpp | `script_disable_player_input()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_eleh_fade_place_party_frame, ls_ionaext_fade_place_party_frame, ls_lpalaceint_sneak_frame, ls_wolongcaverns_demilich_sequence |
| unnamed_frame_0x4323e0.cpp | `script_enable_player_input()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_eleh_fade_place_party_frame, ls_ionaext_fade_place_party_frame, ls_lpalaceint_sneak_frame, ls_wolongcaverns_demilich_sequence |
| unnamed_lamp_glow_0x4c0a40.cpp | `lamp_glow_set(int, vector3 const*, float)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: levelrender_add_effects |
| unnamed_render_scene_0x481680.cpp | `char_fog_set(float, float)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: level_parse_table |
| unnamed_render_scene_0x481680.cpp | `cmd_Cull_ground_too()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_render_scene_0x481680.cpp:406 |
| unnamed_render_scene_0x481680.cpp | `cmd_Cull_ground()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_render_scene_0x481680.cpp:396 |
| unnamed_render_scene_0x481680.cpp | `cmd_lod_dist()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_render_scene_0x481680.cpp:208 |
| unnamed_render_scene_0x481680.cpp | `cmd_main_lod_dist()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_render_scene_0x481680.cpp:230 |
| unnamed_render_scene_0x481680.cpp | `cmd_render_characters()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_render_scene_0x481680.cpp:284 |
| unnamed_render_scene_0x481680.cpp | `cmd_render_effects()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_render_scene_0x481680.cpp:294 |
| unnamed_render_scene_0x481680.cpp | `cmd_render_level()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_render_scene_0x481680.cpp:273 |
| unnamed_render_scene_0x481680.cpp | `cmd_set_fog()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_render_scene_0x481680.cpp:304 |
| unnamed_render_scene_0x481680.cpp | `fog_restore_level_default()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: level_parse_table |
| unnamed_render_scene_0x481680.cpp | `fog_set_level_default(float, float)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: level_parse_table |
| unnamed_render_scene_0x481680.cpp | `levelrender_fade_out_start()` | callers only in code not measured here | game/spells.cpp, modern/rust_spells.cpp, src/rust/pathfinding/src/spells/difftest.cpp |
| unnamed_render_scene_0x481680.cpp | `levelrender_get_flag_22fb6f7()` | callers only in code not measured here | game/gameplay.cpp |
| unnamed_shadows_0x4a37d0.cpp | `cmd_obstacle_height_offset()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_shadows_0x4a37d0.cpp:189 |
| unnamed_shadows_0x4a37d0.cpp | `frame_sleep_when_inactive(int, int)` | callers only in code not measured here | game/gameplay.cpp |
| unnamed_shadows_0x4a37d0.cpp | `pf_debug_search_step(float, float, float, float, pf_vis_node*, pf_vis_node*, int, float)` | callers only in code not measured here | game/pathfinding.cpp, include/engine/ai/pathfinding.h, modern/rust_pathfinding.cpp |
| unnamed_snow_0x4946a0.cpp | `cmd_snow_render()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_snow_0x4946a0.cpp:384 |
| unnamed_snow_0x4946a0.cpp | `cmd_snow()` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_snow_0x4946a0.cpp:357 |
| bmpman.cpp | `bm_bits_per_pixel(int)` | callers only in code not measured here | vsdk/gr_glide.cpp, vsdk/unnamed_d3d_tcache_0x54bb30.cpp |
| bmpman.cpp | `bm_get_data(int, void**, void**)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: level_free_s3d, light_delete |
| bmpman.cpp | `bm_get_total_bytes(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| bmpman.cpp | `bm_get_total_size(int, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| bmpman.cpp | `bm_get_type(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| bmpman.cpp | `bm_is_missing_placeholder(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| bmpman.cpp | `bm_is_reduced(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| bmpman.cpp | `bm_load_animation_path(char const*, int*, int*, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| bmpman.cpp | `bm_load_animation(char const*, int*, int*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| bmpman.cpp | `bm_lock_m2v(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: bm_lock |
| bmpman.cpp | `bm_lock_pcx(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: bm_lock |
| bmpman.cpp | `bm_malloc(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| bmpman.cpp | `bm_read_pcx_header_of(int, unsigned char*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| bmpman.cpp | `bm_reload(int)` | callers only in code not measured here | game/characterinfo.cpp |
| bmpman.cpp | `bm_set_reduced(int, bool)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: bm_set_reduce_textures |
| bmpman.cpp | `cmd_change_texture_res()` | only through a table or pointer (a hook or callback), never invoked | vsdk/bmpman.cpp:99 |
| bmpman.cpp | `cmd_load_mipmaps()` | only through a table or pointer (a hook or callback), never invoked | vsdk/bmpman.cpp:61 |
| gr_font.cpp | `gr_fit_string_String(String&, int, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr_font.cpp | `gr_string_at_text_pos(char const*, int, gr::Mode)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr_opengl.cpp | `clamp_ubyte(unsigned char*, unsigned char, unsigned char)` | callers never reached | every caller is itself never reached: gr_opengl_apply_tint_gl |
| gr_opengl.cpp | `gl_convert_1555_to_rgba5551(int, int, int, int, unsigned char*, unsigned char*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: gr_opengl_create_texture |
| gr_opengl.cpp | `gl_convert_1555_to_rgba8888_scaled(int, int, int, int, unsigned char*, unsigned char*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr_opengl.cpp | `gl_convert_4444_to_rgba4444(int, int, int, int, unsigned char*, unsigned char*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: gr_opengl_create_texture |
| gr_opengl.cpp | `gl_convert_888_to_rgba5551(int, int, int, int, unsigned char*, unsigned char*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: gr_opengl_create_texture |
| gr_opengl.cpp | `gl_convert_888_to_rgba8888_scaled(int, int, int, int, unsigned char*, unsigned char*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr_opengl.cpp | `gl_convert_8888_to_rgba4444(int, int, int, int, unsigned char*, unsigned char*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: gr_opengl_create_texture |
| gr_opengl.cpp | `gl_convert_a8_to_rgba8888(int, int, int, int, unsigned char*, unsigned char*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: gr_opengl_create_texture |
| gr_opengl.cpp | `gl_set_vertex_arrays(float*, int, unsigned char*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr_opengl.cpp | `gr_opengl_apply_tint_gl(unsigned char*)` | callers only in code not measured here | modern/vk_draw.cpp |
| gr_opengl.cpp | `gr_opengl_get_texture_scale(int, float*, float*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr_opengl.cpp | `gr_opengl_invalidate_mode()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr_opengl.cpp | `gr_opengl_set_antialias_gl(bool)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr_opengl.cpp | `gr_opengl_set_flag_2f13318(bool)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr_opengl.cpp | `gr_opengl_set_flag_5ad7e8(bool)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr_opengl.cpp | `gr_opengl_set_scale_2f13360(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr_opengl.cpp | `gr_opengl_setup_view()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr.cpp | `cmd_alpha_fog()` | only through a table or pointer (a hook or callback), never invoked | vsdk/gr.cpp:173 |
| gr.cpp | `cmd_antialiasing()` | only through a table or pointer (a hook or callback), never invoked | vsdk/gr.cpp:223 |
| gr.cpp | `cmd_gr_show_stats()` | only through a table or pointer (a hook or callback), never invoked | vsdk/gr.cpp:195 |
| gr.cpp | `cmd_level_fog()` | only through a table or pointer (a hook or callback), never invoked | vsdk/gr.cpp:151 |
| gr.cpp | `gr_circle(int, int, int, gr::Mode)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr.cpp | `gr_deactivate()` | callers never reached | every caller is itself never reached: debug_error_deactivate_gr |
| gr.cpp | `gr_finish()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr.cpp | `gr_flush_pipeline()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr.cpp | `gr_get_aspect()` | callers never reached | every caller is itself never reached: gr_opengl_setup_view |
| gr.cpp | `gr_get_fade_level()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ls_eleh_fade_place_party_frame, ls_ionaext_fade_place_party_frame, ls_lpalaceint_sneak_frame, ls_wolongcaverns_demilich_sequence |
| gr.cpp | `gr_get_video_memory_mb()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: summoner_cfg_load |
| gr.cpp | `gr_init_context(HWND__*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr.cpp | `gr_screenshot(char const*, int, int)` | callers never reached | every caller is itself never reached: screenshot_save |
| gr.cpp | `gr_set_alpha_test(bool)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: status_draw_model, PollInputEvents |
| gr.cpp | `gr_set_alpha(int)` | callers never reached | every caller is itself never reached: credits_draw_lines |
| gr.cpp | `gr_set_aspect(float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr.cpp | `gr_stub_ret_507fa0()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr.cpp | `gr_stub_ret_508080()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr.cpp | `gr_stub_ret_false_508060()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr.cpp | `gr_stub_ret0_508070()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| gr.cpp | `gr::Mode::Mode(unsigned int)` | constructor, destructor or operator |  |
| targautils.cpp | `bytes_equal(unsigned char*, unsigned char*, int)` | callers never reached | every caller is itself never reached: tga_rle_encode_row |
| targautils.cpp | `m2v_read_bitmap(char const*, unsigned char**, int)` | callers never reached | every caller is itself never reached: bm_lock_m2v |
| targautils.cpp | `m2v_read_header(char const*, int*, int*, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: bm_read_header |
| targautils.cpp | `m2v_read_slice_quantizer_scale(m2v_bitstream*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| targautils.cpp | `m2v_skip_extension_and_user_data(m2v_bitstream*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| targautils.cpp | `m2v_skip_extra_bit_information(m2v_bitstream*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| targautils.cpp | `m2v_skip_macroblock_stuffing(m2v_bitstream*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| targautils.cpp | `pcx_encode_byte(unsigned char, unsigned char, File*)` | callers never reached | every caller is itself never reached: pcx_encode_line |
| targautils.cpp | `pcx_encode_line(unsigned char*, int, File*)` | callers never reached | every caller is itself never reached: pcx_write |
| targautils.cpp | `pcx_read_bitmap(char const*, unsigned char*, unsigned char*, int)` | callers never reached | every caller is itself never reached: bm_lock_pcx |
| targautils.cpp | `pcx_read_header(char const*, int*, int*, int*, unsigned char*, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: bm_read_header |
| targautils.cpp | `pcx_write(char const*, int, int, unsigned char**, unsigned char*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| targautils.cpp | `tga_convert_pixels(unsigned char*, unsigned char*, int, int, int)` | callers never reached | every caller is itself never reached: tga_rle_encode_row |
| targautils.cpp | `tga_rle_encode_row(unsigned char*, unsigned char*, int, int, int)` | callers never reached | every caller is itself never reached: gr_screenshot, tga_write_rle |
| targautils.cpp | `tga_write_rle(char const*, unsigned char*, int, int, int, int, int)` | callers only in code not measured here | include/vsdk/bmpman/targautils.h |
| targautils.cpp | `tga_write(char const*, unsigned char*, int, int, int, int, int)` | callers only in code not measured here | include/vsdk/bmpman/targautils.h |
| unnamed_attached_lights_0x51fb10.cpp | `attached_light_create_b(vector3 const*, float, float, float, float, float, float, float, float, bool)` | callers only in code not measured here | include/vsdk/geom/vfx.h |
| unnamed_clip_0x5590b0.cpp | `bbox_add_point(vector3*, vector3*, vector3 const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_clip_0x5590b0.cpp | `bbox_from_segment(vector3*, vector3*, ix_ray const*, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_clip_0x5590b0.cpp | `bbox_overlap(vector3 const*, vector3 const*, vector3 const*, vector3 const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_clip_0x5590b0.cpp | `bbox_silhouette_corners(vector3*, vector3 const*, vector3 const*, vector3 const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_clip_0x5590b0.cpp | `bbox_straddles_plane(vector3 const*, vector3 const*, plane*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_clip_0x5590b0.cpp | `bbox_transform(matrix*, vector3 const*, vector3*, vector3*, vector3*, vector3*)` | callers only in code not measured here | include/vsdk/gr/unnamed_clip_0x5590b0.h |
| unnamed_clip_0x5590b0.cpp | `bbox_union(vector3*, vector3*, vector3 const*, vector3 const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_clip_0x5590b0.cpp | `gr_classify_sphere_view(vector3 const*, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_gr_3d_0x50d9b0.cpp | `cmd_far_max()` | only through a table or pointer (a hook or callback), never invoked | vsdk/unnamed_gr_3d_0x50d9b0.cpp:89 |
| unnamed_gr_3d_0x50d9b0.cpp | `cmd_far_min()` | only through a table or pointer (a hook or callback), never invoked | vsdk/unnamed_gr_3d_0x50d9b0.cpp:68 |
| unnamed_gr_3d_0x50d9b0.cpp | `cmd_zmax()` | only through a table or pointer (a hook or callback), never invoked | vsdk/unnamed_gr_3d_0x50d9b0.cpp:134 |
| unnamed_gr_3d_0x50d9b0.cpp | `cmd_zmult()` | only through a table or pointer (a hook or callback), never invoked | vsdk/unnamed_gr_3d_0x50d9b0.cpp:113 |
| unnamed_gr_3d_0x50d9b0.cpp | `gr_code_point(vector3 const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_gr_3d_0x50d9b0.cpp | `gr_cull_bounding_box_transformed(vector3 const*, matrix const*, vector3 const*, vector3 const*)` | callers only in code not measured here | include/vsdk/gr/unnamed_gr_3d_0x50d9b0.h |
| unnamed_gr_3d_0x50d9b0.cpp | `gr_get_frustum_planes(plane*, unsigned char*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_gr_3d_0x50d9b0.cpp | `gr_get_normal_facing_dot(vector3 const*, vector3 const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_gr_3d_0x50d9b0.cpp | `gr_light_record::read(File*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: savegame::read, savegame::read_info, savegame::load_pending, level_load_s3d |
| unnamed_gr_3d_0x50d9b0.cpp | `gr_light_record::reset()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: savegame::read_living, dialogue_frame, cutscene_script_unload, dialogue_box_base::set_rect |
| unnamed_gr_3d_0x50d9b0.cpp | `gr_plane_faces_viewer(plane*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_gr_3d_0x50d9b0.cpp | `gr_project_size(gr_vertex const*, float const*)` | callers never reached | every caller is itself never reached: gr_draw_sphere |
| unnamed_gr_3d_0x50d9b0.cpp | `gr_restore_3d_state()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_gr_3d_0x50d9b0.cpp | `gr_rotate_delta_vec(vector3*, vector3 const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_gr_3d_0x50d9b0.cpp | `gr_save_3d_state()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_gr_line_0x53e520.cpp | `cmd_use_buffered_alpha_polys()` | only through a table or pointer (a hook or callback), never invoked | vsdk/unnamed_gr_line_0x53e520.cpp:106 |
| unnamed_gr_line_0x53e520.cpp | `gr_bitmap_3d_oriented_quad_facing(vector3 const*, matrix const*, float, gr::Mode)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_gr_line_0x53e520.cpp | `gr_draw_arrow_3d_between(float, float, float, float, float, float, int, int, int)` | callers never reached | every caller is itself never reached: gr_draw_axes_3d |
| unnamed_gr_line_0x53e520.cpp | `gr_draw_arrow_3d_points(float, float, float, float, float, float, int, int, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_gr_line_0x53e520.cpp | `gr_draw_arrow_3d(vector3 const*, matrix const*, vector3 const*, gr::Mode)` | the script editor | every caller is in the editor: script_editor_frame |
| unnamed_gr_line_0x53e520.cpp | `gr_draw_axes_3d(vector3 const*, matrix const*, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_gr_line_0x53e520.cpp | `gr_draw_sphere(vector3 const*, float, gr::Mode)` | callers never reached | every caller is itself never reached: script_editor_draw_navpoints, lights_debug_draw |
| unnamed_gr_line_0x53e520.cpp | `gr_line_3d_points(float, float, float, float, float, float, int, int, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_gr_line_0x53e520.cpp | `gr_poly_project_to_screen(int, gr_vertex**, vector2*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_jpeg_write_0x5565e0.cpp | `jpeg_write_file(char const*, unsigned char*, int, int)` | callers never reached | every caller is itself never reached: gr_screenshot |
| unnamed_lights_0x51e070.cpp | `gr_env_map_uv(float*, float*, vector3 const*, vector3 const*)` | callers only in code not measured here | modern/rust_vfx.cpp, vsdk/unnamed_vfx_mesh_0x562a30.cpp, src/rust/pathfinding/src/vfx/difftest.cpp |
| unnamed_lights_0x51e070.cpp | `light_get_ambient(float*, float*, float*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `light_get_color(int, float*, float*, float*, float*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `light_get_pos(int, vector3*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `light_get_radius(int, float*, float*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `light_get_spot_angles(int, float*, float*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `light_get_spot_dir(int, vector3*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `light_is_dynamic(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `light_is_enabled(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `light_sample_projected_bitmap(float, float, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: lights_shade_point |
| unnamed_lights_0x51e070.cpp | `light_set_color(int, float, float, float, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `light_set_dynamic(int, bool)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `light_set_enabled(int, bool)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `light_set_pos(int, vector3 const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `light_set_radius(int, float, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `light_set_spot_dir(int, vector3 const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `lights_calc_point_specular_color(vector3 const*, vector3 const*, unsigned char*, unsigned char*, unsigned char*, float, float, bool)` | callers only in code not measured here | include/vsdk/gr/unnamed_lights_0x51e070.h |
| unnamed_lights_0x51e070.cpp | `lights_debug_draw()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `lights_get_selected_info(int, vector3*, float*, float*, float*, float*, float*, bool*)` | callers only in code not measured here | include/vsdk/gr/unnamed_lights_0x51e070.h |
| unnamed_lights_0x51e070.cpp | `lights_get_selected(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lights_0x51e070.cpp | `lights_get_selection_count()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_poly_clip_0x5519c0.cpp | `polygon_any_point_in_front(int, vector3 const*, plane const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_poly_clip_0x5519c0.cpp | `polygon_clip_2d(int, vector2 const*, int, vector2*, vector2*, vector2**)` | callers only in code not measured here | include/vsdk/math/ix.h |
| unnamed_poly_clip_0x5519c0.cpp | `sphere_inside_plane_volume(vector3 const*, float, plane*, int, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_poly_clip_0x5519c0.cpp | `sphere_intersects_plane_volume(vector3 const*, float, plane*, int, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_poly_split_0x55f110.cpp | `float_strictly_between(float, float, float)` | callers never reached | every caller is itself never reached: gr_poly_split_at_tex_line |
| unnamed_poly_split_0x55f110.cpp | `gr_poly_get_section(int, gr_multipass_vertex**, int, int, float*, float*, float*, float*)` | callers only in code not measured here | include/vsdk/gr/gr.h, vsdk/gr_direct3d.cpp, vsdk/gr_glide.cpp |
| unnamed_poly_split_0x55f110.cpp | `gr_poly_split_at_tex_line(gr_poly_split_rec*, gr_poly_split_rec*, gr_poly_split_rec*, int, gr_tmapper_pass*, int, int, float)` | callers never reached, some not measured | gr_poly_split_sections_draw, include/vsdk/gr/unnamed_poly_split_0x55f110.h |
| unnamed_poly_split_0x55f110.cpp | `gr_poly_split_edge_vertex(gr_multipass_vertex*, gr_multipass_vertex*, float, int, gr_tmapper_pass*)` | callers never reached, some not measured | gr_poly_split_at_tex_line, include/vsdk/gr/unnamed_poly_split_0x55f110.h |
| unnamed_poly_split_0x55f110.cpp | `gr_poly_split_sections_draw(int, gr_multipass_vertex**, int, gr_tmapper_pass*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: gr_poly_clip_and_draw |
| unnamed_vfx_channel_0x55b440.cpp | `vfx_channel::clear()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: s3d_geom_block::s3d_geom_block, dialogue_box::reset, ui_state_bitmap::~ui_state_bitmap, ui_button::dtor |
| unnamed_vfx_channel_0x55b440.cpp | `vfx_channel::vfx_channel()` | constructor, destructor or operator |  |
| unnamed_vfx_material_0x564d70.cpp | `vfx_material::reset()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: savegame::read_living, dialogue_frame, cutscene_script_unload, dialogue_box_base::set_rect |
| unnamed_vfx_material_0x564d70.cpp | `vfx_material::vfx_material()` | constructor, destructor or operator |  |
| unnamed_vfx_material_0x564d70.cpp | `vfx_ptr_pair::vfx_ptr_pair()` | constructor, destructor or operator |  |
| unnamed_vfx_material_0x564d70.cpp | `vfx_stub_564f10()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vfx_material_0x564d70.cpp | `vfx_stub_5653f0()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vfx_material_0x564d70.cpp | `vfx_zero_record18::vfx_zero_record18()` | constructor, destructor or operator |  |

## Sound (59)

| Unit | Function | Reason | Detail |
|---|---|---|---|
| unnamed_ds_0x55bf90.cpp | `ds_create_buffer(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ds_load_buffer_data |
| unnamed_ds_0x55bf90.cpp | `ds_disable_3d_eax()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ds_0x55bf90.cpp | `ds_disable_eax()` | callers never reached | every caller is itself never reached: eax_init |
| unnamed_ds_0x55bf90.cpp | `ds_eax_init()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ds_init |
| unnamed_ds_0x55bf90.cpp | `ds_error_string(long)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ds_duplicate_buffer, ds_init, ds_channel_release, ds_sound_release |
| unnamed_ds_0x55bf90.cpp | `ds_estimate_duration(int)` | callers never reached | every caller is itself never reached: snd_get_duration |
| unnamed_ds_0x55bf90.cpp | `ds_fill_buffer(HMMIO__*, _MMCKINFO*, IDirectSoundBuffer*, unsigned int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ds_stream_open |
| unnamed_ds_0x55bf90.cpp | `ds_get_3d_interface(IDirectSoundBuffer*, IDirectSound3DBuffer**)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ds_play |
| unnamed_ds_0x55bf90.cpp | `ds_get_direct_sound()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ds_0x55bf90.cpp | `ds_get_eax_property_set()` | callers never reached | every caller is itself never reached: ds3d_init, eax_init |
| unnamed_ds_0x55bf90.cpp | `ds_get_num_playing_channels()` | callers never reached | every caller is itself never reached: snd_get_num_playing_channels |
| unnamed_ds_0x55bf90.cpp | `ds_get_primary_buffer()` | callers never reached | every caller is itself never reached: ds3d_init_listener |
| unnamed_ds_0x55bf90.cpp | `ds_pause(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ds_0x55bf90.cpp | `ds_play_3d(int, vector3 const*, vector3 const*, float, float, float, bool, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: snd_play_3d |
| unnamed_ds_0x55bf90.cpp | `ds_unpause(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ds3d_0x55ddb0.cpp | `ds3d_init_listener()` | callers never reached | every caller is itself never reached: ds3d_init |
| unnamed_ds3d_0x55ddb0.cpp | `ds3d_init(bool)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ds_init |
| unnamed_ds3d_0x55ddb0.cpp | `ds3d_release_listener()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ds3d_close |
| unnamed_ds3d_0x55ddb0.cpp | `ds3d_update_buffer(int, float, float, vector3 const*, vector3 const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: sound_emitter_update_position |
| unnamed_eax_0x521e40.cpp | `eax_buffer_init(IUnknown*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ds_play |
| unnamed_eax_0x521e40.cpp | `eax_get_listener_props(EAXLISTENERPROPERTIES*)` | callers never reached | every caller is itself never reached: eax_save_props |
| unnamed_eax_0x521e40.cpp | `eax_init()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ds_init |
| unnamed_eax_0x521e40.cpp | `eax_is_reverb_muted()` | callers never reached | every caller is itself never reached: snd_is_reverb_muted |
| unnamed_eax_0x521e40.cpp | `eax_mute_reverb()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: summoner_cfg_load |
| unnamed_eax_0x521e40.cpp | `eax_restore_reverb()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: summoner_cfg_load |
| unnamed_eax_0x521e40.cpp | `eax_save_props(char const*)` | console command only | callers: cmd_eax_save_props |
| unnamed_eax_0x521e40.cpp | `eax_set_decay_time(float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_eax_0x521e40.cpp | `eax_set_environment_by_name(char const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ds_set_eax_environment |
| unnamed_eax_0x521e40.cpp | `eax_set_environment(int)` | callers never reached | every caller is itself never reached: eax_set_environment_by_name, eax_init |
| unnamed_eax_0x521e40.cpp | `eax_set_listener_props(EAXLISTENERPROPERTIES*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: eax_load_props |
| unnamed_eax_0x521e40.cpp | `eax_stub_ret_m1()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_snd_0x5204c0.cpp | `snd_calc_duration(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_snd_0x5204c0.cpp | `snd_estimate_file_duration(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_snd_0x5204c0.cpp | `snd_get_duration(int)` | callers never reached | every caller is itself never reached: snd_calc_duration, snd_estimate_file_duration |
| unnamed_snd_0x5204c0.cpp | `snd_get_group_volume(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_snd_0x5204c0.cpp | `snd_get_num_playing_channels()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_snd_0x5204c0.cpp | `snd_get_rolloff(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_snd_0x5204c0.cpp | `snd_is_reverb_muted()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_snd_0x5204c0.cpp | `snd_mute_reverb()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_snd_0x5204c0.cpp | `snd_restore_reverb()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_snd_0x5204c0.cpp | `snd_set_group(int, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_snd_0x5204c0.cpp | `snd_set_volume_in_group(int, int, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_snd_0x5204c0.cpp | `snd_unload_all()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_snd_0x5204c0.cpp | `sound_emitter_calc_doppler_segment(int, vector3 const*, vector3 const*, vector3 const*)` | callers never reached | every caller is itself never reached: sound_emitter_update_frequency |
| unnamed_snd_0x5204c0.cpp | `sound_emitter_calc_doppler(int, vector3 const*, vector3 const*)` | callers never reached | every caller is itself never reached: sound_emitter_update_frequency |
| unnamed_snd_0x5204c0.cpp | `sound_emitter_calc_pan(vector3 const*, vector3 const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: sound_emitter_update_pan |
| unnamed_snd_0x5204c0.cpp | `sound_emitter_calc_volume(int, vector3 const*, vector3 const*, float)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: sound_emitter_update_volume, sound_emitter_update_position |
| unnamed_sndstream_0x566560.cpp | `snd_stream_fill_pcm(int, unsigned int, unsigned int*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: snd_stream_service |
| unnamed_sndstream_0x566560.cpp | `snd_stream_fill_silence(int, unsigned int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: snd_stream_service |
| unnamed_sndstream_0x566560.cpp | `snd_stream_rewind(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: snd_stream_service |
| unnamed_sound_emitter_0x546150.cpp | `sound_emitter_create_segment(int, vector3 const*, vector3 const*, int, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_sound_emitter_0x546150.cpp | `sound_emitter_get_frequency(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_sound_emitter_0x546150.cpp | `sound_emitter_get_repeat_delay(int)` | the script editor | every caller is in the editor: script_editor_list_ambient_sounds, script_write_level_table |
| unnamed_sound_emitter_0x546150.cpp | `sound_emitter_get_sound(int)` | the script editor | every caller is in the editor: script_editor_draw_navpoints, script_editor_list_ambient_sounds, script_write_level_table |
| unnamed_sound_emitter_0x546150.cpp | `sound_emitter_set_frequency(int, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_sound_emitter_0x546150.cpp | `sound_emitter_set_pos_vel(int, vector3 const*, vector3 const*, vector3 const*, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_sound_emitter_0x546150.cpp | `sound_emitter_update_frequency(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: sound_emitter_update_position |
| unnamed_sound_emitter_0x546150.cpp | `sound_emitters_close()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_sound_emitter_0x546150.cpp | `sound_emitters_delete_all()` | callers never reached | every caller is itself never reached: sound_emitters_close |

## Files, OS, input (173)

| Unit | Function | Reason | Detail |
|---|---|---|---|
| summoner_cd.cpp | `cd_prompt_disc2()` | callers only in code not measured here | game/gameplay.cpp, src/rust/pathfinding/src/gameplay/difftest.cpp |
| cmdline.cpp | `cmdline_check_unknown(char*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: cmdline_parse |
| cmdline.cpp | `cmdline_get_unclaimed_arg(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| cmdline.cpp | `cmdline_reparse(char*, bool)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| cmdline.cpp | `cmdline_take_argument(CmdLineParam*, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: cmdline_match_params |
| cmdline.cpp | `CmdLineParam::get_arg_float()` | no caller in the source | member function; its name appears nowhere else |
| cmdline.cpp | `CmdLineParam::get_arg_int()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: cmdline_read_params |
| cmdline.cpp | `CmdLineParam::get_arg()` | no caller in the source | member function; its name appears nowhere else |
| debug.cpp | `debug_error_deactivate_gr()` | callers never reached | every caller is itself never reached: DebugError |
| debug.cpp | `DebugError(char const*, int, char const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: music_feedback_parse_tables, item_paging_find_player_slot, tga_read_bitmap |
| file_packfile.cpp | `packfile_find_in_packfile(char const*, char const*, int*, int*)` | callers only in code not measured here | vsdk/parse.cpp, src/rust/pathfinding/src/characterinfo/difftest.cpp, src/rust/pathfinding/src/parse_strings/difftest.cpp |
| file_packfile.cpp | `packfile_find_packfile(char const*)` | callers never reached | every caller is itself never reached: packfile_read_whole_file, packfile_find_in_packfile |
| file_packfile.cpp | `packfile_fstatus(PackfileEntry*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: File::get_async_status |
| file_packfile.cpp | `packfile_load_cd(Packfile*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: packfile_add |
| file_packfile.cpp | `packfile_read_whole_file(char*, int, char const*)` | callers only in code not measured here | modern/rust_parse_strings.cpp, vsdk/parse.cpp, src/rust/pathfinding/src/parse_strings/difftest.cpp |
| frametime.cpp | `decrease_frametime_pause_counter()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| frametime.cpp | `frametime_get_divisor()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| frametime.cpp | `frametime_get_limits(float*, float*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| frametime.cpp | `frametime_set_divisor(float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| frametime.cpp | `frametime_unlimit()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| frametime.cpp | `frametime_wait_us(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: FrameDone |
| frametime.cpp | `increase_frametime_pause_counter()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| memory.cpp | `mem_report_close()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| memory.cpp | `mem_report_indent()` | callers only in code not measured here | modern/rust_character_instance.cpp, modern/rust_skeleton.cpp, vsdk/character.cpp |
| memory.cpp | `mem_report_is_verbose()` | callers only in code not measured here | modern/rust_character_instance.cpp, vsdk/character_instance.cpp, src/rust/pathfinding/src/character_instance/difftest.cpp |
| memory.cpp | `mem_report_line(char const*, char const*, ...)` | callers only in code not measured here | modern/rust_character_instance.cpp, modern/rust_skeleton.cpp, vsdk/character.cpp |
| memory.cpp | `mem_report_open(char const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| memory.cpp | `mem_report_unindent()` | callers only in code not measured here | modern/rust_character_instance.cpp, modern/rust_skeleton.cpp, vsdk/character.cpp |
| norlsallocpool.cpp | `NoRlsAllocPool::AllocZeroed(int)` | no caller in the source | member function; its name appears nowhere else |
| norlsallocpool.cpp | `NoRlsAllocPool::GetUsed_thunk()` | no caller in the source | member function; its name appears nowhere else |
| norlsallocpool.cpp | `NoRlsAllocPool::GetUsed()` | callers never reached | every caller is itself never reached: NoRlsAllocPool::GetUsed_thunk |
| norlsallocpool.cpp | `NoRlsAllocPool::Grow(void*, int)` | no caller in the source | member function; its name appears nowhere else |
| norlsallocpool.cpp | `NoRlsAllocPool::SetOffset(int)` | no caller in the source | member function; its name appears nowhere else |
| registry.cpp | `os_registry_delete(char const*, char const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| registry.cpp | `os_registry_hkey_from_string(char const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: os_registry_resolve_key |
| registry.cpp | `os_registry_read_int(char const*, char const*, int*, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| registry.cpp | `os_registry_read_String(char const*, char const*, String*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| registry.cpp | `os_registry_write_binary_int(char const*, char const*, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| stringpool.cpp | `StringPool::GetBuffer()` | no caller in the source | member function; its name appears nowhere else |
| stringpool.cpp | `StringPool::GetRemaining()` | no caller in the source | member function; its name appears nowhere else |
| timer.cpp | `timer_tsc_to_seconds(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| timestamp.cpp | `GameTimer::read(File*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: savegame::read, savegame::read_info, savegame::load_pending, level_load_s3d |
| timestamp.cpp | `GameTimer::write(File*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: savegame::write, File::sync_bytes |
| timestamp.cpp | `RealtimeTimer::GetElapsedTime()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: levelrender_wave_lobj, decal_place, decals_draw_for_lobj, dialogue_box::draw |
| timestamp.cpp | `RealtimeTimer::reset()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: savegame::read_living, dialogue_frame, cutscene_script_unload, dialogue_box_base::set_rect |
| timestamp.cpp | `RealtimeTimer::SetRandomTimeout(int, int)` | callers never reached, some not measured | vsdk/timestamp.cpp:78, game/ai.cpp, game/boss_ai.cpp |
| unnamed_build_stamp_0x52f450.cpp | `build_stamp_get_name_String(String*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_build_stamp_0x52f450.cpp | `build_stamp_get_name(char*, int)` | callers only in code not measured here | game/unnamed_states_0x431870.cpp, modern/rust_visibility_states.cpp, src/rust/pathfinding/src/visibility_states/difftest.cpp |
| unnamed_crc32_0x5520d0.cpp | `Crc32::get()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: vfx_light_desc::sample |
| unnamed_debug_stubs_0x531c10.cpp | `debug_noop_disp_rate(int, char const*, unsigned char)` | console command only | callers: cmd_disp_rate |
| unnamed_debug_stubs_0x531c10.cpp | `debug_noop_frame_end(int, int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: FrameEnd |
| unnamed_debug_stubs_0x531c10.cpp | `debug_noop_mp_frame()` | multiplayer only | every caller is in a multiplayer unit: mp_game_frame |
| unnamed_debug_stubs_0x531c10.cpp | `debug_return_zero(int, char const*, int, unsigned char)` | multiplayer only | every caller is in a multiplayer unit: multi_process_packet, mp_send_tracked, multi_send_packet_buffered, multi_send_packet |
| unnamed_debug_stubs_0x531c10.cpp | `os_stub_ret_531c30()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_debug_stubs_0x531c10.cpp | `os_stub_ret_531c40()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_debug_stubs_0x531c10.cpp | `stricmp_wrapper(char const*, char const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_exceptionhandler_0x5419a0.cpp | `GetExceptionDescription(unsigned long)` | callers never reached, some not measured | RecordExceptionInfo, vsdk/unnamed_exceptionhandler_0x5419a0.cpp:59 |
| unnamed_exceptionhandler_0x5419a0.cpp | `GetFilePart(char*)` | callers never reached | every caller is itself never reached: RecordExceptionInfo |
| unnamed_exceptionhandler_0x5419a0.cpp | `hprintf(void*, char const*, ...)` | callers never reached | every caller is itself never reached: RecordExceptionInfo, RecordModuleList, ShowModuleInfo, RecordSystemInformation |
| unnamed_exceptionhandler_0x5419a0.cpp | `PrintTime(char*, _FILETIME)` | callers never reached | every caller is itself never reached: ShowModuleInfo, RecordSystemInformation |
| unnamed_exceptionhandler_0x5419a0.cpp | `RecordExceptionInfo(_EXCEPTION_POINTERS*, char const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: WinMain |
| unnamed_exceptionhandler_0x5419a0.cpp | `RecordModuleList(void*)` | callers never reached | every caller is itself never reached: RecordExceptionInfo |
| unnamed_exceptionhandler_0x5419a0.cpp | `RecordSystemInformation(void*)` | callers never reached | every caller is itself never reached: RecordExceptionInfo |
| unnamed_exceptionhandler_0x5419a0.cpp | `ShowModuleInfo(void*, HINSTANCE__*)` | callers never reached | every caller is itself never reached: RecordModuleList |
| unnamed_key_0x5093a0.cpp | `key_clear(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_key_0x5093a0.cpp | `key_disable_debug_modifier()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_key_0x5093a0.cpp | `key_enable_debug_modifier()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_key_0x5093a0.cpp | `key_get_release_count(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_key_0x5093a0.cpp | `key_get_shift_status()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_key_0x5093a0.cpp | `key_getch()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_key_0x5093a0.cpp | `key_is_modifier(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_key_0x5093a0.cpp | `key_numlock_is_on()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: key_numlock_fix |
| unnamed_key_0x5093a0.cpp | `key_numlock_off()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: key_mark, key_numlock_fix |
| unnamed_key_0x5093a0.cpp | `key_numlock_on()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: key_close |
| unnamed_key_0x5093a0.cpp | `key_putkey(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_key_0x5093a0.cpp | `key_queue_not_empty()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: progress_update |
| unnamed_key_0x5093a0.cpp | `key_to_ascii(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_listbox::process |
| unnamed_linefile_0x558340.cpp | `LineFile_create(char const*, bool, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_linefile_0x558340.cpp | `LineFile_open(char const*, int)` | console command only | callers: load_script |
| unnamed_linefile_0x558340.cpp | `LineFile_printf(LineFile*, char const*, ...)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_linefile_0x558340.cpp | `LineFile::~LineFile()` | constructor, destructor or operator |  |
| unnamed_linefile_0x558340.cpp | `LineFile::close()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: savegame::write, savegame::read, savegame::read_info, level_load_s3d |
| unnamed_linefile_0x558340.cpp | `LineFile::detect_eol()` | callers never reached | every caller is itself never reached: LineFile::open_read |
| unnamed_linefile_0x558340.cpp | `LineFile::fill_buffer()` | callers never reached | every caller is itself never reached: LineFile::detect_eol, LineFile::read_line |
| unnamed_linefile_0x558340.cpp | `LineFile::flush()` | callers never reached, some not measured | mp_broadcast_packet_buffered, multi_send_packet_buffered, multi_send_packet, game/unnamed_netpackets_0x441820.cpp:184, include/summoner/multi/unnamed_netpackets_0x441820.h, modern/rust_goals_doors.cpp |
| unnamed_linefile_0x558340.cpp | `LineFile::LineFile()` | constructor, destructor or operator |  |
| unnamed_linefile_0x558340.cpp | `LineFile::open_read(char const*, int)` | callers never reached | every caller is itself never reached: LineFile_open |
| unnamed_linefile_0x558340.cpp | `LineFile::open_write(char const*, bool, int)` | callers never reached | every caller is itself never reached: LineFile_create |
| unnamed_linefile_0x558340.cpp | `LineFile::putc(char)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_linefile_0x558340.cpp | `LineFile::read_line(char*, int)` | console command only | callers: load_script |
| unnamed_linefile_0x558340.cpp | `LineFile::write(char const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: savegame::write, File::sync_bytes |
| unnamed_mouse_0x500a30.cpp | `mouse_clear_clicks()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: ui_process |
| unnamed_mouse_0x500a30.cpp | `mouse_di_read()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: mouse_update |
| unnamed_mouse_0x500a30.cpp | `mouse_get_press_count(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_mouse_0x500a30.cpp | `mouse_get_release_count(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_mouse_0x500a30.cpp | `mouse_is_hidden()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_mouse_0x500a30.cpp | `mouse_keep_centered_disable()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_mouse_0x500a30.cpp | `mouse_keep_centered_enable()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_mouse_0x500a30.cpp | `mouse_set_hidden(bool)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_mouse_0x500a30.cpp | `mouse_set_pos_xyz(int, int, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_mouse_0x500a30.cpp | `mouse_set_visible(bool)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_movie_0x5172f0.cpp | `movie_blit_frame(BINK*)` | callers never reached | every caller is itself never reached: movie_play |
| unnamed_movie_0x5172f0.cpp | `movie_d3d_surface_type(DDPIXELFORMAT const*)` | callers never reached | every caller is itself never reached: movie_blit_frame |
| unnamed_movie_0x5172f0.cpp | `movie_gl_release()` | callers never reached | every caller is itself never reached: movie_play |
| unnamed_movie_0x5172f0.cpp | `movie_play(char const*)` | callers never reached, some not measured | credits_frame, game/new_mainmenu.cpp, modern/rust_mainmenu.cpp |
| unnamed_os_0x530b90.cpp | `cmd_sysinfo()` | only through a table or pointer (a hook or callback), never invoked | vsdk/unnamed_os_0x530b90.cpp:667 |
| unnamed_os_0x530b90.cpp | `cpu_identify(int*, int*, int*, int*, int*, char*, int*)` | callers never reached | every caller is itself never reached: PrintSystemInfo |
| unnamed_os_0x530b90.cpp | `cpu_read_tsc()` | callers never reached | every caller is itself never reached: cpu_identify |
| unnamed_os_0x530b90.cpp | `os_clipboard_get_text(char*, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_os_0x530b90.cpp | `os_set_window_title(char const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_os_0x530b90.cpp | `os_stub_ret_530c40()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_os_0x530b90.cpp | `os_stub_ret_530c50()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_os_0x530b90.cpp | `PrintSystemInfo(TextBuffer*, int, bool)` | console command only | callers: cmd_sysinfo |
| unnamed_os_0x530b90.cpp | `timer_wait(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: PollInputEvents, FrameDone |
| unnamed_os_0x531bf0.cpp | `os_stub_ret_m1_531bf0()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_os_0x531bf0.cpp | `os_stub_ret_m1_531c00()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_time_format_0x532660.cpp | `time_format_hms(int, char*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vfile_0x5128b0.cpp | `file_chdir(char const*)` | callers never reached | every caller is itself never reached: file_dir_exists |
| unnamed_vfile_0x5128b0.cpp | `file_chdrive(int)` | callers never reached | every caller is itself never reached: file_chdir |
| unnamed_vfile_0x5128b0.cpp | `file_delete_all(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vfile_0x5128b0.cpp | `file_delete_small_files(char const*, int)` | multiplayer only | every caller is in a multiplayer unit: pxo_find_chat_banners |
| unnamed_vfile_0x5128b0.cpp | `file_delete(char const*, int)` | callers never reached | every caller is itself never reached: pxo_parse_chat_banners_cfg, file_delete_small_files |
| unnamed_vfile_0x5128b0.cpp | `file_dir_exists(char const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vfile_0x5128b0.cpp | `file_exists_on_disk(char const*, int)` | callers never reached | every caller is itself never reached: pxo_load_chat_banners, pxo_parse_chat_banners_cfg, file_delete |
| unnamed_vfile_0x5128b0.cpp | `file_get_dir_string(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vfile_0x5128b0.cpp | `file_get_dir(int, char*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vfile_0x5128b0.cpp | `file_get_path_string(int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vfile_0x5128b0.cpp | `file_getcwd(char*, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vfile_0x5128b0.cpp | `file_list_files(file_find_list*, char const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vfile_0x5128b0.cpp | `file_make_cd_path(int, char const*, char*)` | callers never reached | every caller is itself never reached: File::find_on_cd |
| unnamed_vfile_0x5128b0.cpp | `File::calc_crc32(unsigned int*, char const*, int)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_0x5128b0.cpp | `File::check_stream_error()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_0x5128b0.cpp | `File::clear_attributes(int, char const*, int)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_0x5128b0.cpp | `File::Delete(char const*, int)` | callers never reached, some not measured | mp_char_delete_file, saveload_delete_save, script_write_level_script, game/new_help.cpp:115, experimental/controller.cpp |
| unnamed_vfile_0x5128b0.cpp | `File::find_on_cd(char const*, int, bool)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_0x5128b0.cpp | `File::get_attributes(char const*, int)` | the script editor | every caller is in the editor: script_save_files |
| unnamed_vfile_0x5128b0.cpp | `File::get_filename()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_0x5128b0.cpp | `File::get_path_id()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_0x5128b0.cpp | `File::is_in_packfile()` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_0x5128b0.cpp | `File::is_open()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: effect_stream_open_current |
| unnamed_vfile_0x5128b0.cpp | `File::make_backup(char const*, char const*, int)` | callers never reached | every caller is itself never reached: script_write_level_script, script_write_level_table, level_items_write_table, automap_labels_save |
| unnamed_vfile_0x5128b0.cpp | `File::set_attributes(int, char const*, int)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_0x5128b0.cpp | `File::set_cipher_key(unsigned int)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_0x5128b0.cpp | `FileReader::seek(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: s3d_load_lightmap, effect_stream_open_current, bm_lock_vbm, tga_read_bitmap |
| unnamed_vfile_0x5128b0.cpp | `FileReader::tell()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: tga_read_bitmap |
| unnamed_vfile_array_0x544e50.cpp | `file_read_int_array(File*, int*, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vfile_array_0x544e50.cpp | `file_write_int_array(File*, int const*, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vfile_array_0x544e50.cpp | `file_write_int16_array(File*, short const*, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: file_sync_int16_array |
| unnamed_vfile_array_0x544e50.cpp | `file_write_vector_array(File*, vector3 const*, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: file_sync_vector_array |
| unnamed_vfile_rw_0x525720.cpp | `File::read_line_String(String*, int)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_rw_0x525720.cpp | `File::read_matrix43(matrix43*, int, matrix43 const*)` | callers never reached | every caller is itself never reached: File::sync_matrix43 |
| unnamed_vfile_rw_0x525720.cpp | `File::read_String_raw(File*, String*)` | callers never reached | every caller is itself never reached: File::read_String |
| unnamed_vfile_rw_0x525720.cpp | `File::read_String(String*, int, char const*)` | callers never reached | every caller is itself never reached: File::sync_String |
| unnamed_vfile_rw_0x525720.cpp | `File::read_String8(String*, int, char const*)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_rw_0x525720.cpp | `File::sync_bool(bool*, int, bool)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_rw_0x525720.cpp | `File::sync_int8(char*, int, char)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_rw_0x525720.cpp | `File::sync_matrix43(matrix43*, int, matrix43 const*)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_rw_0x525720.cpp | `File::sync_String(String*, int, char const*)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_vfile_rw_0x525720.cpp | `File::write_bool(bool)` | callers never reached | every caller is itself never reached: File::sync_bool |
| unnamed_vfile_rw_0x525720.cpp | `File::write_float(float)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: File::sync_float |
| unnamed_vfile_rw_0x525720.cpp | `File::write_int(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: s3d_read_meshes, s3d_read_vis_set, File::sync_int |
| unnamed_vfile_rw_0x525720.cpp | `File::write_int16(short)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: File::sync_int16 |
| unnamed_vfile_rw_0x525720.cpp | `File::write_int8(char)` | callers never reached | every caller is itself never reached: File::sync_int8 |
| unnamed_vfile_rw_0x525720.cpp | `File::write_line(char const*, int)` | callers never reached, some not measured | script_write_level_script, script_write_navpoint, script_write_objects, modern/rust_parse_strings.cpp, vsdk/parse.cpp |
| unnamed_vfile_rw_0x525720.cpp | `File::write_matrix(matrix const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: File::sync_matrix |
| unnamed_vfile_rw_0x525720.cpp | `File::write_matrix43(matrix43 const*)` | callers never reached | every caller is itself never reached: File::sync_matrix43 |
| unnamed_vfile_rw_0x525720.cpp | `File::write_quaternion(quaternion const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: s3d_read_navpoint, File::sync_quaternion |
| unnamed_vfile_rw_0x525720.cpp | `File::write_string_z(char const*)` | callers never reached, some not measured | mp_player_file_create, mp_player_file_write, modern/rust_skeleton.cpp, vsdk/skeleton.cpp |
| unnamed_vfile_rw_0x525720.cpp | `File::write_string(char const*, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: s3d_read_textured_record, File::sync_string_buf |
| unnamed_vfile_rw_0x525720.cpp | `File::write_uint(unsigned int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: File::sync_uint |
| unnamed_vfile_rw_0x525720.cpp | `File::write_uint16(unsigned short)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: File::sync_uint16 |
| unnamed_vfile_rw_0x525720.cpp | `File::write_uint8(unsigned char)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: File::sync_uint8 |
| unnamed_vfile_rw_0x525720.cpp | `File::write_vector(vector3 const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: File::sync_vector |

## The rest (96)

| Unit | Function | Reason | Detail |
|---|---|---|---|
| summoner.cpp | `cmd_gamma()` | only through a table or pointer (a hook or callback), never invoked | game/summoner.cpp:232 |
| summoner.cpp | `cmd_play_sound()` | only through a table or pointer (a hook or callback), never invoked | game/summoner.cpp:255 |
| summoner.cpp | `cmd_stop_sound()` | only through a table or pointer (a hook or callback), never invoked | game/summoner.cpp:295 |
| summoner.cpp | `console_sound_stop()` | console command only | callers: cmd_play_sound, cmd_stop_sound |
| summoner.cpp | `launch_updater()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: game_cleanup |
| summoner.cpp | `modern_crash_filter(_EXCEPTION_POINTERS*)` | registered as a callback or pointer, never invoked | its address is taken in code that runs (WinMain); the event or trigger never came |
| summoner.cpp | `summoner_cfg_save()` | callers never reached | every caller is itself never reached: options_apply_and_save |
| unnamed_containers_0x489730.cpp | `obj_mark_for_delete(void*)` | callers never reached | every caller is itself never reached: mp_handle_container_close, pickup_take_selected |
| unnamed_cutscene_script_0x4ed050.cpp | `cutscene_script_rewind_actors()` | the script editor | every caller is in the editor: script_editor_on_time_back |
| unnamed_level_complete_0x4b0960.cpp | `mp_handle_combat_sequence(unsigned char*, void*)` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_netpackets_0x441820.cpp:69 |
| unnamed_level_complete_0x4b0960.cpp | `mp_handle_difficulty_complete(unsigned char*, void*)` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_netpackets_0x441820.cpp:96 |
| unnamed_level_complete_0x4b0960.cpp | `mp_handle_level_complete(unsigned char*, void*)` | only through a table or pointer (a hook or callback), never invoked | game/unnamed_netpackets_0x441820.cpp:95 |
| unnamed_level_complete_0x4b0960.cpp | `mp_level_complete_check()` | multiplayer only | every caller is in a multiplayer unit: mp_game_frame |
| unnamed_level_complete_0x4b0960.cpp | `mp_level_find_boss()` | multiplayer only | every caller is in a multiplayer unit: mp_level_start |
| unnamed_level_complete_0x4b0960.cpp | `mp_mark_difficulty_complete(int)` | callers never reached | every caller is itself never reached: mp_handle_difficulty_complete, mp_level_complete_check |
| unnamed_level_complete_0x4b0960.cpp | `mp_mark_level_complete(int)` | callers never reached | every caller is itself never reached: mp_handle_level_complete, mp_level_find_boss, mp_level_complete_check |
| unnamed_level_complete_0x4b0960.cpp | `mp_send_difficulty_complete(int)` | callers never reached | every caller is itself never reached: mp_mark_difficulty_complete |
| unnamed_level_complete_0x4b0960.cpp | `mp_send_level_complete(int)` | callers never reached | every caller is itself never reached: mp_mark_level_complete |
| unnamed_level_complete_0x4b0960.cpp | `mp_send_living_combat(int, int, unsigned char, move_info*, unsigned char, unsigned char, bool)` | callers only in code not measured here | game/combat.cpp, include/summoner/multi/unnamed_level_complete_0x4b0960.h, modern/rust_combat.cpp |
| unnamed_rand_levels_0x4ee840.cpp | `ls_rand_grassland01_action(dialogue_action*)` | only through a table or pointer (a hook or callback), never invoked | game/level_scripts.cpp:3137 |
| console.cpp | `cmd_print_to_file()` | only through a table or pointer (a hook or callback), never invoked | vsdk/console.cpp:68 |
| console.cpp | `cmd_script()` | only through a table or pointer (a hook or callback), never invoked | vsdk/console.cpp:487 |
| console.cpp | `load_script(char const*)` | console command only | callers: cmd_script |
| console.cpp | `read_quoted_string()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: get_token |
| unnamed_anim_track_0x550660.cpp | `anim_track::calc_scale_controls(int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: anim_track::init_tangents |
| unnamed_bezier_0x558a30.cpp | `bezier_bernstein3(int, float)` | callers never reached | every caller is itself never reached: bezier4::eval |
| unnamed_bezier_0x558a30.cpp | `bezier::bezier()` | constructor, destructor or operator |  |
| unnamed_bezier_0x558a30.cpp | `bezier::bezier(int, vector3**)` | constructor, destructor or operator |  |
| unnamed_bezier_0x558a30.cpp | `bezier::blend(int, int, float)` | callers never reached, some not measured | bezier::eval, vfx_material::reset, game/conversationctl.cpp, game/living_entity.cpp |
| unnamed_bezier_0x558a30.cpp | `bezier::eval(vector3*, float)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: vfx_node::get_pos, vfx_vec_channel::eval, vfx_node::get_orient, vfx_quat_channel::eval |
| unnamed_bezier_0x558a30.cpp | `bezier::set_points_array(int, vector3 const*)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_bezier_0x558a30.cpp | `bezier::set_points(int, vector3**)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: spline::spline |
| unnamed_bezier_0x558a30.cpp | `bezier4::bezier4()` | constructor, destructor or operator |  |
| unnamed_bezier_0x558a30.cpp | `bezier4::bezier4(vector3 const*, vector3 const*, vector3 const*, vector3 const*)` | constructor, destructor or operator |  |
| unnamed_bezier_0x558a30.cpp | `bezier4::eval(vector3*, float)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: vfx_node::get_pos, vfx_vec_channel::eval, vfx_node::get_orient, vfx_quat_channel::eval |
| unnamed_bezier_0x558a30.cpp | `factorial(int)` | callers never reached | every caller is itself never reached: bezier::blend |
| unnamed_bezier_0x558a30.cpp | `spline::spline()` | constructor, destructor or operator |  |
| unnamed_bitarray_0x55bd80.cpp | `BitArray::~BitArray()` | constructor, destructor or operator |  |
| unnamed_bitarray_0x55bd80.cpp | `BitArray::all_equal(unsigned int, bool)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_bitarray_0x55bd80.cpp | `BitArray::alloc_from_pool(NoRlsAllocPool*, int)` | no caller in the source | member function; its name appears nowhere else |
| unnamed_bitarray_0x55bd80.cpp | `BitArray::alloc(int, bool)` | registered as a callback or pointer, never invoked | its address is taken in code that runs (packfile_init); the event or trigger never came |
| unnamed_bitarray_0x55bd80.cpp | `BitArray::attach(void*, int)` | callers only in code not measured here | experimental/display.cpp, include/vsdk/gr/directx/d3d_min.h, src/rust/pathfinding/src/cutscene/difftest.cpp (member name match; may be another class's) |
| unnamed_bitarray_0x55bd80.cpp | `BitArray::BitArray()` | constructor, destructor or operator |  |
| unnamed_bitarray_0x55bd80.cpp | `BitArray::fill(bool)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: snow_update |
| unnamed_bitarray_0x55bd80.cpp | `BitArray::free()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: game_cleanup, operator delete, ds_sound_release, ds_load_buffer_acm |
| unnamed_bitarray_0x55bd80.cpp | `BitArray::set(int, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: LoadSettings, decal_record::set_frame, editor_dialog_init, shadow_record_add |
| unnamed_floatmath_0x542500.cpp | `cross_2d(float, float, float, float)` | callers only in code not measured here | modern/rust_matrix.cpp, vsdk/matrix.cpp |
| unnamed_floatmath_0x542500.cpp | `fast_inv_sqrt(float)` | callers only in code not measured here | include/vsdk/math/unnamed_floatmath_0x542500.h |
| unnamed_floatmath_0x542500.cpp | `fast_sqrt_refined(float)` | callers only in code not measured here | include/vsdk/math/unnamed_floatmath_0x542500.h |
| unnamed_floatmath_0x542500.cpp | `fast_sqrt_tables_init()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_floatmath_0x542500.cpp | `fast_sqrt(float)` | callers only in code not measured here | include/vsdk/math/unnamed_floatmath_0x542500.h |
| unnamed_floatmath_0x542500.cpp | `float_format_buf(char*, float, int)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_floatmath_0x542500.cpp | `float_near_ptr_value(float, float const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_floatmath_0x542500.cpp | `float_ptr_near_value(float const*, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_floatmath_0x542500.cpp | `float_ptr_not_near_equal_val(float const*, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_floatmath_0x542500.cpp | `float_ptrs_near_equal(float const*, float const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_floatmath_0x542500.cpp | `float_ptrs_not_near_equal(float const*, float const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_floatmath_0x542500.cpp | `float_to_int_round(float)` | callers only in code not measured here | include/vsdk/math/unnamed_floatmath_0x542500.h |
| unnamed_floatmath_0x542500.cpp | `float_val_not_near_equal_ptr(float, float const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_floatmath_0x542500.cpp | `float_wrapper::get()` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: vfx_light_desc::sample |
| unnamed_floatmath_0x542500.cpp | `float_wrapper::set(float)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: LoadSettings, decal_record::set_frame, editor_dialog_init, shadow_record_add |
| unnamed_floatmath_0x542500.cpp | `frand_chance_in_n_tries(float, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_floatmath_0x542500.cpp | `sqrt_abs(float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_boundingbox_boundingbox(vector3 const*, vector3 const*, vector3 const*, vector3 const*)` | callers only in code not measured here | include/vsdk/math/ix.h |
| unnamed_ix_0x53ac20.cpp | `ix_box_oriented_box_oriented(float const (*) [4], vector3 const*, vector3 const*, vector3 const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_line_line(plane const*, plane const*, ix_ray*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_linesegment_box_oriented(vector3 const*, matrix const*, vector3 const*, vector3 const*, vector3 const*, vector3*)` | callers only in code not measured here | include/vsdk/math/ix.h |
| unnamed_ix_0x53ac20.cpp | `ix_linesegment_plane_front_t(vector3 const*, vector3 const*, plane*, float*)` | callers never reached | every caller is itself never reached: ix_linesegment_triangle_front, ix_sphere_plane_front |
| unnamed_ix_0x53ac20.cpp | `ix_linesegment_plane_t(ix_hit*, vector3 const*, vector3 const*, plane*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_linesegment_sphere_chord_length(vector3 const*, vector3 const*, vector3 const*, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_linesegment_sphere(vector3*, vector3 const*, vector3 const*, vector3 const*, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_linesegment_triangle_front(ix_ray*, vector3**, plane*, vector3*, float*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_point_boundingbox(vector3 const*, vector3 const*, vector3 const*)` | callers never reached | every caller is itself never reached: ix_point_box_oriented, ix_sphere_box_oriented |
| unnamed_ix_0x53ac20.cpp | `ix_point_box_oriented(vector3 const*, vector3 const*, matrix const*, vector3 const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_point_sphere_tangent(vector3 const*, vector3 const*, float, float*, float*, float*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_ray_boundingbox(vector3 const*, vector3 const*, vector3 const*, vector3 const*, vector3*)` | callers never reached, some not measured | ix_ray_box_oriented, include/vsdk/math/ix.h |
| unnamed_ix_0x53ac20.cpp | `ix_ray_box_oriented(ix_ray*, vector3 const*, matrix const*, vector3 const*, vector3*)` | callers never reached, some not measured | script_editor_ray_hit_object, include/vsdk/math/ix.h |
| unnamed_ix_0x53ac20.cpp | `ix_ray_closest_point_t(vector3 const*, ix_ray*, vector3*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_ray_parallelogram(ix_ray*, ix_ray*, vector3 const*, vector3*, float*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_ray_plane_point_b(ix_ray*, plane*, vector3*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_ray_plane_point(ix_ray*, vector3**, plane*, vector3*, float*)` | callers never reached | every caller is itself never reached: ix_ray_quad |
| unnamed_ix_0x53ac20.cpp | `ix_ray_plane_t(ix_ray*, plane*, float*)` | callers never reached | every caller is itself never reached: ix_ray_plane_point, ix_ray_parallelogram |
| unnamed_ix_0x53ac20.cpp | `ix_ray_quad(ix_ray*, vector3*, vector3*, vector3*, vector3*, vector3*, float*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_ray_sphere(vector3*, float*, ix_ray*, float, vector3 const*, float)` | the script editor | every caller is in the editor: script_editor_ray_hit_object |
| unnamed_ix_0x53ac20.cpp | `ix_sphere_boundingbox(vector3 const*, float, vector3 const*, vector3 const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_sphere_box_oriented(vector3 const*, float, vector3 const*, matrix const*, vector3 const*)` | callers only in code not measured here | include/vsdk/math/ix.h |
| unnamed_ix_0x53ac20.cpp | `ix_sphere_plane_front(vector3 const*, vector3 const*, float, plane*, float*, vector3*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_ix_0x53ac20.cpp | `ix_sphere_sphere(vector3 const*, vector3 const*, float, float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_lfsr_0x559db0.cpp | `lfsr_cipher::crypt(void*, int)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: File::read, File::write |
| unnamed_lfsr_0x559db0.cpp | `lfsr_cipher::get_key(unsigned int*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: File::write |
| unnamed_lfsr_0x559db0.cpp | `lfsr_cipher::set_key(unsigned int const*)` | a caller runs, the call is not made | the call's condition held in no scenario; callers that run: File::write |
| unnamed_movement_0x531d20.cpp | `cmd_movement_vel_change()` | only through a table or pointer (a hook or callback), never invoked | vsdk/unnamed_movement_0x531d20.cpp:54 |
| unnamed_perlin_0x546d00.cpp | `perlin_noise1(float)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_perlin_0x546d00.cpp | `perlin_noise2(vector2)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vif_0x5329f0.cpp | `vif_min_nonzero_float(vif_curve const*)` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
| unnamed_vif_0x5329f0.cpp | `vif_stub_ret_533c60()` | no caller in the source | its name appears nowhere else in src/decomp or the Rust |
