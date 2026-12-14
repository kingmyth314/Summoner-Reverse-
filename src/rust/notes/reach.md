# Round 2: scenario reach of the five units on the C++ build (2026-12-13)

The game agent of round 2 of the Rust port (see `README.md`, "Round 2"). What the repeatable scenarios of
`tools/repro/` run of the five units being ported (localize, party_inventory, ai_think, gametarget, phoenix), measured
on the plain C++ of the prep commit (no Rust), so each porter can put every function into class (a), (b) or (c) of
`coverage.md`. First version 22:10, this one 22:36; the porters read the working copy in the round's scratch folder,
with annotated sources (every line and branch with its count), which are not committed.

## How (Observed)

- `node tools/link-build.mjs --config experimental --compiler clang --arch x64 --profile-units
  vsdk/unnamed_localize_0x503f60.cpp,game/unnamed_party_inventory_0x46b460.cpp,game/unnamed_ai_think_0x4b5140.cpp,game/gametarget.cpp,game/unnamed_phoenix_0x497ac0.cpp`
  (the option added for this, `docs/tools.md`): clang's source-based coverage on those five units only.
- Each scenario once with `tools/repro-run.mjs` (its save from the header line, `FixedSeed` 12345, 1/60 s),
  `LLVM_PROFILE_FILE` per scenario; the exe writes the profile at the agent's `quit`. `llvm-profdata merge` and
  `llvm-cov export` per scenario and over all of them. No run reported a problem.
- **Counts are calls of the function** (its entry count) as clang -O2 compiles the 64-bit build; inlined copies count
  in their own function. "Branch outcomes": each condition counts twice (true seen, false seen); the table lists, for
  reached functions, the conditions not seen both ways as `line: true/false` (at most 24 per function).
- The list is what clang emits in each unit's file: static initialisers and thunks are entries of their own; header
  inlines are not listed.
- **Load / exit only:** two bare runs (a save loaded, stopped at frame 5: `04-undead-rider` and
  `playthrough/pt-03-lenele-arrival`) give the calls of start-up, the load and the exit. A function whose count in every
  scenario is no higher than the larger of the two is marked so. The trace compares frames from 0 on, so a difference
  made only there shows through the state it leaves (Inferred). Most of localize is in this class.
- **The instrumentation does not change the game:** every new scenario gave the identical trace on the profiled build
  and on the plain build of the same source (Observed, 7 of 7 pairs).

## New scenarios of round 2 (game agent, 2026-12-13 22:15-22:35)

All in `tools/repro/`, each run once on the profiled build and once on the plain build
(`Sum-exp-clang-x64-r2plain.exe`, the same source without instrumentation): **identical trace in every pair**
(Observed), which shows both that the scenario repeats and that the instrumentation does not change the game.

| Scenario | Save | Frames | Newly reached (calls) |
|---|---|---|---|
| `phoenix-console.txt` | 09-phoenix-rider | 14,400 | phoenix: the four `cmd_phoenix_*`, `phoenix_setup_anims`, `phoenix_setup_anims_wrapper`, `phoenix_set_solo`, `phoenix_reposition_update`, `phoenix_wander_update`, `phoenix_end_move_3a`, `phoenix_end_move_3b` |
| `phoenix-stages.txt` | 09-phoenix-rider | 9,000 | no new function; the dismount request and rebirth branches of `phoenix_check_stage` / `phoenix_stage_transition_move` (the HP stages return early because `phoenix_target_stage` is set and equal to the stage: Observed in the counts; that the level script sets it is Inferred) |
| `inventory-shop.txt` | playthrough/pt-03 | 3,600 | party_inventory: `cmd_add_gold`, `shop_inventory_find_first/next_in_category`, `party_inventory_find_first/next_in_category`, `party_inventory_remove`, `character_use_inventory_item`; gametarget `player_talk_to`; localize `localize_topic_name` |
| `screens-journal.txt` | playthrough/pt-03 | 1,800 | localize `localize_quest_name`, `localize_string_or_invalid` |
| `stealth-skills.txt` | playthrough/pt-04 | 1,600 | ai_think `goal_do_hide`, `goal_do_sneak` |
| `palace-disguise.txt` | playthrough/pt-05 | 3,600 | party_inventory `character_wearing_servant_disguise` (24,836) |
| `ikaemos-hover.txt` | 10-ikaemos-priest-king | 3,600 | gametarget `world_hover_tint_character` (369) |

A **survey** (no input, 3,600 frames, 16 boss saves and 8 playthrough saves, plus 14,000 frames of the Phoenix Rider)
reached nothing else of the never-reached list (Observed); its two finds are the last two scenarios.

**Still never reached after the 19 scenarios** (with the caller kind from the triage below):
- localize (5): `localize_set_string_raw`, `localize_stub_ret0`, `localize_get_language_name_buf`,
  `localize_get_language_code_buf`, `localize_get_string_ptr`: **no caller in the source** (class b or c).
- party_inventory (7): `item_obj_pickup` (a click on a loose item / the pickup screen; I could not place the gold pile
  on screen), `party_inventory_add_item` (rewards, multiplayer trade; the shop's buy does not call it, Observed),
  `character_has_equipped_type` (level scripts), `party_inventory_find_type_index` (**multiplayer** trade only),
  `character_find_equipped_type`, `items_same_type`, `character_use_equipped_item` (inventory drag and use; a drag in
  the inventory screen did not unequip in a wall-clock test).
- ai_think (7): `goal_do_nothing` (run-away goal), `goal_do_approach_party` (protect goal), `goal_do_cast_spell` (a
  self spell without a target), `goal_do_cast_at_point` (a spell at a point), `goal_do_special_attack` (backstab),
  `goal_do_pickup`, `clear_target_and_idle`.
- gametarget (9): `world_pick_set_skill_filter`, `object_open_pickup`, `world_pick_under_mouse`, `pick_min`,
  `pick_max`, `world_pick_ground_point`, `object_try_unlock_or_open`, `container_examine`, `object_use_container`
  (the click paths on containers, doors and the ground with a pending skill or spell).
- phoenix (1): `phoenix_set_dive_point` (stage 1 after a reposition; not reached in 14,400 frames).

## Reach over all 19 scenarios

| Unit | Functions reached | Code regions covered | Branch outcomes covered |
|---|---|---|---|
| game/gametarget.cpp (gametarget) | 16 / 25 (0 load/exit only) | 298 / 831 | 173 / 588 |
| game/unnamed_ai_think_0x4b5140.cpp (ai_think) | 27 / 34 (1 load/exit only) | 652 / 855 | 390 / 610 |
| game/unnamed_party_inventory_0x46b460.cpp (party_inventory) | 23 / 30 (3 load/exit only) | 304 / 515 | 183 / 360 |
| game/unnamed_phoenix_0x497ac0.cpp (phoenix) | 37 / 38 (0 load/exit only) | 638 / 763 | 291 / 420 |
| vsdk/unnamed_localize_0x503f60.cpp (localize) | 23 / 28 (8 load/exit only) | 215 / 323 | 106 / 262 |

### game/gametarget.cpp (gametarget)

Functions reached: 16 of 25; code regions 298 / 831; branch outcomes 173 / 588.

| Line | Function | Calls (all) | Scenarios (calls) | Regions | Branch outcomes | Branches not taken both ways (line: T/F counts) |
|---|---|---|---|---|---|---|
| 101 | `world_pick_set_skill_filter(int)` | 0 | none | 0/3 | 0/2 |  |
| 109 | `world_pick_clear_filter()` | 50 | camera-modes 1, camera-rider 3, combat-golems 1, combat-phoenix 4, combat-serpent 4, combat-skills 2, ikaemos-hover 4, inventory-shop 1, khosani-lab 5, khosani-rooms 4, palace-disguise 2, phoenix-console 4, phoenix-stages 4, rider-console 3, rider-stages 3, screens-journal 1, stealth-skills 2, undead-rider 1, walk-masad 1 | 2/2 | 0/0 |  |
| 116 | `party_order_attack(Character*)` | 2 | combat-golems 1, combat-skills 1 | 21/26 | 9/16 | 117: 2/0; 120: 0/4; 122: 0/4; 122: 0/0; 124: 2/0; 124: 2/0 |
| 141 | `character_can_talk_to(Character*)` | 537 | camera-modes 64, camera-rider 95, combat-golems 9, combat-skills 9, inventory-shop 360 | 22/43 | 12/32 | 142: 0/537; 144: 0/537; 147: 0/537; 148: 0/0; 149: 0/0; 149: 0/0; 149: 0/0; 150: 0/0; 151: 0/0; 171: 0/477; 171: 0/477; 173: 477/0; 177: 0/0 |
| 189 | `world_tint_gold_object()` | 82533 | camera-modes 3345, camera-rider 2607, combat-golems 2398, combat-phoenix 4236, combat-serpent 4063, combat-skills 3257, ikaemos-hover 4019, inventory-shop 4001, khosani-lab 7353, khosani-rooms 4561, palace-disguise 3866, phoenix-console 12870, phoenix-stages 7198, rider-console 3249, rider-stages 3215, screens-journal 2251, stealth-skills 2205, undead-rider 4240, walk-masad 3599 | 7/7 | 5/6 | 192: 1681/0 |
| 204 | `world_hover_tint_object(obj*, float, float, float)` | 2407 | camera-modes 64, camera-rider 87, combat-golems 67, combat-skills 367, ikaemos-hover 312, inventory-shop 360, khosani-lab 66, khosani-rooms 1081, phoenix-console 3 | 1/1 | 0/0 |  |
| 218 | `object_open_pickup(obj*)` | 0 | none | 0/14 | 0/12 |  |
| 240 | `world_pick_lobj(vector3*, vector3*, vector3*, int*)` | 26145 | camera-modes 1116, camera-rider 869, combat-golems 800, combat-phoenix 1412, combat-serpent 1355, combat-skills 1086, ikaemos-hover 1340, inventory-shop 916, khosani-lab 2451, khosani-rooms 1521, palace-disguise 1289, phoenix-console 4290, phoenix-stages 2400, rider-console 1083, rider-stages 1072, screens-journal 431, stealth-skills 100, undead-rider 1414, walk-masad 1200 | 12/12 | 9/10 | 256: 33378/0 |
| 269 | `world_pick_reset()` | 20 | camera-modes 2, camera-rider 1, combat-golems 1, combat-phoenix 1, combat-serpent 1, combat-skills 1, ikaemos-hover 1, inventory-shop 1, khosani-lab 1, khosani-rooms 1, palace-disguise 1, phoenix-console 1, phoenix-stages 1, rider-console 1, rider-stages 1, screens-journal 1, stealth-skills 1, undead-rider 1, walk-masad 1 | 2/2 | 0/0 |  |
| 280 | `world_pick_debug_hook(lobj*, int)` | 70358 | camera-modes 2991, camera-rider 2601, combat-golems 2350, combat-phoenix 3003, combat-serpent 2908, combat-skills 3209, ikaemos-hover 4013, inventory-shop 2489, khosani-lab 7320, khosani-rooms 4288, palace-disguise 3705, phoenix-console 11577, phoenix-stages 5065, rider-console 3246, rider-stages 3212, screens-journal 978, stealth-skills 299, undead-rider 4234, walk-masad 2870 | 1/1 | 0/0 |  |
| 291 | `world_mouse_frame(unsigned int*, vector3*)` | 85491 | camera-modes 3345, camera-rider 2607, combat-golems 4533, combat-phoenix 4236, combat-serpent 4063, combat-skills 3258, ikaemos-hover 4019, inventory-shop 4001, khosani-lab 7353, khosani-rooms 4561, palace-disguise 3866, phoenix-console 12870, phoenix-stages 7198, rider-console 3249, rider-stages 3215, screens-journal 2251, stealth-skills 2205, undead-rider 5062, walk-masad 3599 | 112/228 | 65/162 | 307: 0/85491; 307: 0/0; 311: 0/82533; 324: 0/82533; 324: 0/0; 324: 0/0; 328: 82533/0; 330: 0/78415; 331: 0/0; 335: 0/0; 354: 70358/0; 357: 878/0; 357: 0/0; 359: 98/0; 361: 0/780; 361: 0/0; 364: 0/780; 368: 780/0; 369: 0/741; 375: 69480/0; 375: 69480/0; 377: 0/81; 384: 0/237957; 386: 0/237957; ... (65 in all) |
| 517 | `world_hover_tint_character(lobj*, float, float, float)` | 369 | ikaemos-hover 369 | 1/1 | 0/0 |  |
| 534 | `world_pick_under_mouse(vector3*, vector3*, vector3*, unsigned int*)` | 0 | none | 0/16 | 0/14 |  |
| 599 | `world_mouse_hover_target(unsigned int*, lobj*, lobj*, int, vector3*, obj*, Character*, bool*)` | 846 | camera-modes 64, camera-rider 182, combat-golems 76, combat-skills 76, ikaemos-hover 12, inventory-shop 362, khosani-lab 69, phoenix-console 3, walk-masad 2 | 40/139 | 29/102 | 600: 0/846; 605: 846/0; 606: 846/0; 609: 839/0; 611: 0/98; 611: 0/98; 611: 0/98; 614: 0/98; 616: 0/0; 616: 0/0; 619: 98/0; 624: 0/0; 625: 0/0; 637: 424/0; 642: 0/204; 642: 0/0; 647: 0/839; 648: 0/839; 650: 0/0; 658: 0/7; 664: 0/846; 665: 0/0; 669: 0/0; 671: 0/0; ... (45 in all) |
| 732 | `gametarget.cpp:pick_min(float, float)` | 0 | none | 0/4 | 0/2 |  |
| 733 | `gametarget.cpp:pick_max(float, float)` | 0 | none | 0/4 | 0/2 |  |
| 741 | `world_pick_ground_point(int, int, lobj*, int, vector3*, bool)` | 0 | none | 0/36 | 0/30 |  |
| 804 | `world_click_move(unsigned int*, vector3*, lobj*)` | 846 | camera-modes 64, camera-rider 182, combat-golems 76, combat-skills 76, ikaemos-hover 12, inventory-shop 362, khosani-lab 69, phoenix-console 3, walk-masad 2 | 21/31 | 9/20 | 805: 0/9; 807: 0/9; 807: 0/0; 814: 0/9; 816: 0/9; 821: 0/0; 824: 0/9; 828: 0/9; 832: 9/0 |
| 845 | `object_try_unlock_or_open(lobj*)` | 0 | none | 0/79 | 0/48 |  |
| 941 | `container_examine(lobj*)` | 0 | none | 0/25 | 0/10 |  |
| 974 | `player_talk_to(Character*)` | 1 | inventory-shop 1 | 9/12 | 4/8 | 975: 1/0; 977: 0/1; 977: 0/1; 979: 1/0 |
| 998 | `pick_test_character(vector3*)` | 70358 | camera-modes 2991, camera-rider 2601, combat-golems 2350, combat-phoenix 3003, combat-serpent 2908, combat-skills 3209, ikaemos-hover 4013, inventory-shop 2489, khosani-lab 7320, khosani-rooms 4288, palace-disguise 3705, phoenix-console 11577, phoenix-stages 5065, rider-console 3246, rider-stages 3212, screens-journal 978, stealth-skills 299, undead-rider 4234, walk-masad 2870 | 37/38 | 27/30 | 1050: 0/1525; 1053: 881/0; 1054: 3/0 |
| 1070 | `chain_attack_select(unsigned int*)` | 82533 | camera-modes 3345, camera-rider 2607, combat-golems 2398, combat-phoenix 4236, combat-serpent 4063, combat-skills 3257, ikaemos-hover 4019, inventory-shop 4001, khosani-lab 7353, khosani-rooms 4561, palace-disguise 3866, phoenix-console 12870, phoenix-stages 7198, rider-console 3249, rider-stages 3215, screens-journal 2251, stealth-skills 2205, undead-rider 4240, walk-masad 3599 | 7/70 | 3/50 | 1074: 0/82533; 1074: 0/0; 1074: 0/0; 1077: 0/0; 1077: 0/0; 1079: 0/0; 1079: 0/0; 1081: 0/0; 1081: 0/0; 1083: 0/0; 1090: 0/0; 1093: 0/0; 1101: 0/0; 1101: 0/0; 1104: 0/0; 1108: 0/0; 1108: 0/0; 1108: 0/0; 1108: 0/0; 1108: 0/0; 1108: 0/0; 1110: 0/0; 1110: 0/0; 1110: 0/0 |
| 1121 | `object_use_container()` | 0 | none | 0/34 | 0/30 |  |
| 1169 | `hud_set_timed_highlight(int)` | 8 | combat-golems 1, combat-skills 1, ikaemos-hover 1, khosani-rooms 5 | 3/3 | 1/2 | 1170: 8/0 |

**Never reached (9):** `world_pick_set_skill_filter`, `object_open_pickup`, `world_pick_under_mouse`, `gametarget.cpp:pick_min`, `gametarget.cpp:pick_max`, `world_pick_ground_point`, `object_try_unlock_or_open`, `container_examine`, `object_use_container`

**Reached only as often as in a bare load to frame 5 (load / exit only, 0):** none

### game/unnamed_ai_think_0x4b5140.cpp (ai_think)

Functions reached: 27 of 34; code regions 652 / 855; branch outcomes 390 / 610.

| Line | Function | Calls (all) | Scenarios (calls) | Regions | Branch outcomes | Branches not taken both ways (line: T/F counts) |
|---|---|---|---|---|---|---|
| 95 | `ai_state::group_assign_formation()` | 20410 | camera-modes 672, camera-rider 770, combat-golems 726, combat-phoenix 1269, combat-serpent 1261, combat-skills 901, ikaemos-hover 814, inventory-shop 561, khosani-lab 2007, khosani-rooms 918, palace-disguise 782, phoenix-console 3006, phoenix-stages 1861, rider-console 796, rider-stages 1060, screens-journal 397, stealth-skills 442, undead-rider 1103, walk-masad 1064 | 31/31 | 22/22 |  |
| 139 | `ai_state::formation_slot_position(vector3*, vector3 const*, vector3 const*, int)` | 44928 | camera-rider 1548, combat-golems 845, combat-phoenix 3834, combat-serpent 3783, combat-skills 874, ikaemos-hover 2442, khosani-lab 7318, khosani-rooms 2754, palace-disguise 782, phoenix-console 9023, phoenix-stages 5610, rider-console 1595, rider-stages 2125, stealth-skills 442, undead-rider 1953 | 8/10 | 12/14 | 150: 0/44928; 151: 0/44928 |
| 167 | `ai_score_target(ai_target_query*, bool)` | 239709 | camera-rider 2749, combat-golems 55422, combat-phoenix 3020, combat-serpent 744, combat-skills 37392, ikaemos-hover 68925, khosani-lab 45889, khosani-rooms 2338, phoenix-console 3346, phoenix-stages 3010, rider-console 3208, rider-stages 5767, stealth-skills 2574, undead-rider 4107, walk-masad 1218 | 88/110 | 58/82 | 182: 0/92052; 191: 0/19852; 192: 0/0; 194: 0/0; 202: 0/3540; 202: 0/0; 204: 0/3540; 205: 0/0; 207: 0/0; 210: 0/3540; 210: 0/3540; 211: 0/0; 213: 980/0; 222: 0/2517; 228: 0/2047; 232: 0/2047; 232: 0/1557; 237: 0/599 |
| 252 | `ai_state::retaliate_on_hit(int)` | 56215 | camera-rider 6269, combat-golems 4054, combat-phoenix 1400, combat-serpent 727, combat-skills 7145, ikaemos-hover 1306, khosani-lab 3234, phoenix-console 2321, phoenix-stages 1295, rider-console 8835, rider-stages 5887, undead-rider 10279, walk-masad 3463 | 50/62 | 25/46 | 258: 0/1937; 258: 0/0; 258: 0/0; 259: 0/0; 264: 0/0; 269: 910/0; 274: 0/7076; 97: 0/56180; 97: 0/0; 97: 0/0; 96: 0/56180; 96: 0/0; 96: 0/0 |
| 294 | `ai_state::pick_attack_target(int)` | 38003 | camera-rider 2103, combat-golems 8841, combat-phoenix 1589, combat-serpent 382, combat-skills 7655, ikaemos-hover 2191, khosani-lab 2398, khosani-rooms 106, phoenix-console 2152, phoenix-stages 1520, rider-console 2542, rider-stages 2161, stealth-skills 39, undead-rider 3557, walk-masad 767 | 37/38 | 24/28 | 301: 0/38003; 306: 0/23769; 323: 15143/0; 335: 81/0 |
| 344 | `ai_state::follow_repath(Character*, Character*)` | 112 | combat-phoenix 16, khosani-lab 80, phoenix-stages 16 | 17/20 | 7/14 | 349: 104/0; 349: 104/0; 350: 104/0; 357: 0/8; 359: 0/8; 359: 0/0 |
| 370 | `ai_state::follow_character(Character*)` | 4190 | camera-rider 17, combat-golems 30, combat-phoenix 236, combat-serpent 382, combat-skills 32, ikaemos-hover 363, khosani-lab 964, khosani-rooms 462, palace-disguise 131, phoenix-console 866, phoenix-stages 549, rider-console 10, rider-stages 83, stealth-skills 37, undead-rider 28 | 55/66 | 31/48 | 378: 0/4190; 378: 0/4190; 381: 0/4190; 383: 4190/0; 383: 4190/0; 383: 4190/0; 388: 4017/0; 404: 176/0; 409: 176/0; 418: 0/4; 431: 0/63; 433: 0/63; 433: 0/0; 441: 0/112; 443: 112/0; 443: 0/112 |
| 453 | `ai_state::goal_do_attack(int, unsigned int)` | 493 | camera-rider 29, combat-golems 18, combat-phoenix 63, combat-serpent 11, combat-skills 19, ikaemos-hover 12, khosani-lab 87, khosani-rooms 4, phoenix-console 87, phoenix-stages 60, rider-console 33, rider-stages 26, undead-rider 41, walk-masad 3 | 51/70 | 31/54 | 457: 0/493; 459: 0/493; 462: 0/493; 462: 0/493; 465: 0/61; 467: 0/0; 468: 0/0; 470: 0/0; 473: 0/493; 474: 0/0; 476: 0/0; 479: 503/0; 488: 345/0; 492: 7/0; 502: 0/204; 506: 0/219; 506: 0/0 |
| 515 | `ai_state::goal_do_follow(int)` | 113 | camera-rider 5, combat-golems 3, combat-phoenix 16, combat-serpent 9, combat-skills 3, ikaemos-hover 6, khosani-lab 15, khosani-rooms 3, palace-disguise 1, phoenix-console 17, phoenix-stages 17, rider-console 3, rider-stages 4, stealth-skills 3, undead-rider 8 | 11/13 | 5/10 | 518: 0/113; 520: 113/0; 520: 113/0; 520: 0/113; 520: 0/113 |
| 528 | `ai_state::goal_do_travel(vector3*, int, int, unsigned int)` | 13 | combat-golems 1, combat-skills 1, ikaemos-hover 1, inventory-shop 3, khosani-lab 3, undead-rider 2, walk-masad 2 | 10/21 | 5/16 | 532: 0/13; 535: 0/0; 538: 0/0; 538: 0/0; 553: 13/0; 555: 0/13; 555: 0/0 |
| 563 | `ai_state::goal_do_nothing()` | 0 | none | 0/1 | 0/0 |  |
| 569 | `ai_state::goal_do_approach_party(int)` | 0 | none | 0/8 | 0/4 |  |
| 581 | `ai_state::goal_do_combat_mode()` | 85 | camera-rider 4, combat-golems 11, combat-phoenix 8, combat-serpent 6, combat-skills 5, ikaemos-hover 5, khosani-lab 5, khosani-rooms 9, phoenix-console 8, phoenix-stages 8, rider-console 2, rider-stages 6, stealth-skills 2, undead-rider 4, walk-masad 2 | 10/13 | 5/8 | 583: 0/62; 585: 0/62; 590: 0/23 |
| 603 | `ai_state::goal_do_cast_spell(int)` | 0 | none | 0/2 | 0/0 |  |
| 614 | `ai_state::goal_do_cast_at_target(int, int)` | 102 | camera-rider 11, combat-phoenix 10, combat-serpent 2, ikaemos-hover 1, khosani-lab 3, phoenix-console 11, phoenix-stages 9, rider-console 20, rider-stages 12, undead-rider 23 | 4/5 | 1/2 | 615: 0/102 |
| 628 | `ai_state::goal_do_cast_at_point(int, vector3*, int)` | 0 | none | 0/2 | 0/0 |  |
| 641 | `ai_state::goal_do_move_to(vector3*, int, bool, ai_path*)` | 102 | camera-modes 16, combat-golems 9, combat-phoenix 2, combat-serpent 3, combat-skills 9, ikaemos-hover 3, inventory-shop 15, khosani-lab 4, khosani-rooms 9, palace-disguise 10, phoenix-console 2, phoenix-stages 2, rider-stages 2, screens-journal 11, stealth-skills 4, walk-masad 1 | 10/12 | 5/8 | 653: 0/102; 653: 0/0 |
| 660 | `ai_state::goal_do_move_to_timed(vector3*, int, float, bool)` | 70 | camera-modes 14, combat-golems 1, combat-skills 1, ikaemos-hover 4, inventory-shop 24, rider-console 1, screens-journal 15, stealth-skills 10 | 5/5 | 2/2 |  |
| 674 | `ai_state::goal_do_hide()` | 3 | stealth-skills 3 | 13/16 | 7/10 | 676: 1/0; 684: 0/2; 691: 0/1 |
| 698 | `ai_state::goal_do_sneak()` | 1 | stealth-skills 1 | 8/15 | 3/8 | 699: 0/1; 700: 0/0; 709: 0/1; 715: 0/1 |
| 721 | `ai_state::goal_do_special_attack(int)` | 0 | none | 0/14 | 0/8 |  |
| 743 | `ai_state::goal_do_pickup(int)` | 0 | none | 0/9 | 0/8 |  |
| 758 | `ai_state::party_follow_think()` | 4077 | camera-rider 12, combat-golems 27, combat-phoenix 220, combat-serpent 373, combat-skills 29, ikaemos-hover 357, khosani-lab 949, khosani-rooms 459, palace-disguise 130, phoenix-console 849, phoenix-stages 532, rider-console 7, rider-stages 79, stealth-skills 34, undead-rider 20 | 19/34 | 8/22 | 763: 0/4077; 763: 0/0; 765: 0/4077; 768: 4077/0; 768: 4077/0; 769: 0/4077; 769: 0/4077; 771: 0/0; 772: 0/0; 776: 0/4077; 778: 4077/0 |
| 786 | `ai_state::clear_target_and_idle()` | 0 | none | 0/1 | 0/0 |  |
| 795 | `unnamed_ai_think_0x4b5140.cpp:qsort_cmp_float_field4(void const*, void const*)` | 50 | combat-golems 4, combat-phoenix 6, combat-skills 7, phoenix-console 28, phoenix-stages 5 | 4/4 | 2/2 |  |
| 810 | `ai_choose_attack_slot(Character*, Character*)` | 194 | camera-rider 10, combat-golems 17, combat-phoenix 15, combat-skills 28, phoenix-console 49, phoenix-stages 13, rider-console 20, rider-stages 14, undead-rider 18, walk-masad 10 | 13/14 | 9/10 | 838: 0/194 |
| 849 | `spread_timer::~spread_timer()` | 19 | **load/exit only** (baseline 1): camera-modes 1, camera-rider 1, combat-golems 1, combat-phoenix 1, combat-serpent 1, combat-skills 1, ikaemos-hover 1, inventory-shop 1, khosani-lab 1, khosani-rooms 1, palace-disguise 1, phoenix-console 1, phoenix-stages 1, rider-console 1, rider-stages 1, screens-journal 1, stealth-skills 1, undead-rider 1, walk-masad 1 | 1/1 | 0/0 |  |
| 859 | `ai_state::party_spread_attackers()` | 46041 | camera-modes 672, camera-rider 2287, combat-golems 1419, combat-phoenix 4023, combat-serpent 3164, combat-skills 1622, ikaemos-hover 1481, inventory-shop 561, khosani-lab 5525, khosani-rooms 1377, palace-disguise 912, phoenix-console 7817, phoenix-stages 4842, rider-console 2375, rider-stages 2789, screens-journal 397, stealth-skills 726, undead-rider 2988, walk-masad 1064 | 78/109 | 48/76 | 870: 0/846; 877: 0/2698; 889: 0/286; 900: 0/445; 906: 0/151; 924: 0/21; 927: 0/0; 929: 0/0; 934: 0/0; 939: 0/0; 940: 0/0; 942: 0/0; 944: 0/0; 949: 0/0; 968: 0/6; 972: 0/6; 976: 0/6; 979: 0/6; 988: 0/6; 990: 0/6 |
| 1004 | `ai_state::think_party_update()` | 95136 | camera-modes 1410, camera-rider 4557, combat-golems 10878, combat-phoenix 5839, combat-serpent 3672, combat-skills 9798, ikaemos-hover 3798, inventory-shop 1788, khosani-lab 7939, khosani-rooms 1931, palace-disguise 5374, phoenix-console 10444, phoenix-stages 6581, rider-console 5016, rider-stages 5119, screens-journal 886, stealth-skills 859, undead-rider 6816, walk-masad 2431 | 69/82 | 49/66 | 1009: 0/84044; 1021: 0/2753; 1029: 0/1367728; 1029: 0/0; 1032: 0/0; 1032: 0/0; 1033: 0/0; 1053: 555/0; 1053: 0/0; 1056: 0/555; 1057: 0/0 |
| 1071 | `ai_state::think_idle()` | 37062 | camera-modes 1179, camera-rider 918, combat-golems 1075, combat-phoenix 2688, combat-serpent 2659, combat-skills 901, ikaemos-hover 2411, inventory-shop 1244, khosani-lab 4569, khosani-rooms 1109, palace-disguise 5093, phoenix-console 4244, phoenix-stages 3272, rider-console 556, rider-stages 1681, screens-journal 683, stealth-skills 656, undead-rider 1148, walk-masad 976 | 1/1 | 0/0 |  |
| 1072 | `ai_state::think_travel_wait()` | 183 | combat-golems 26, combat-skills 26, ikaemos-hover 2, inventory-shop 65, khosani-lab 25, undead-rider 8, walk-masad 31 | 1/1 | 0/0 |  |
| 1073 | `ai_state::think_travel_escort()` | 1755 | camera-modes 120, combat-golems 432, combat-phoenix 22, combat-serpent 30, combat-skills 432, ikaemos-hover 35, inventory-shop 109, khosani-lab 220, khosani-rooms 21, palace-disguise 147, phoenix-console 24, phoenix-stages 20, rider-stages 18, screens-journal 84, stealth-skills 6, walk-masad 35 | 1/1 | 0/0 |  |
| 1074 | `ai_state::think_combat()` | 46421 | camera-rider 3133, combat-golems 9313, combat-phoenix 2479, combat-serpent 555, combat-skills 8405, ikaemos-hover 548, khosani-lab 1939, khosani-rooms 342, phoenix-console 4637, phoenix-stages 2328, rider-console 3773, rider-stages 2912, stealth-skills 49, undead-rider 4894, walk-masad 1114 | 1/1 | 0/0 |  |
| 1080 | `ai_state::think()` | 609079 | camera-modes 10986, camera-rider 23687, combat-golems 45716, combat-phoenix 34807, combat-serpent 30607, combat-skills 40320, ikaemos-hover 22806, inventory-shop 17541, khosani-lab 75067, khosani-rooms 20989, palace-disguise 50575, phoenix-console 76739, phoenix-stages 46433, rider-console 23912, rider-stages 28496, screens-journal 3039, stealth-skills 6369, undead-rider 38951, walk-masad 12039 | 56/63 | 31/42 | 1102: 0/0; 1116: 0/2875; 1118: 0/1120; 1120: 0/1120; 1130: 0/95136; 97: 0/95136; 97: 0/0; 97: 0/0 |

**Never reached (7):** `ai_state::goal_do_nothing`, `ai_state::goal_do_approach_party`, `ai_state::goal_do_cast_spell`, `ai_state::goal_do_cast_at_point`, `ai_state::goal_do_special_attack`, `ai_state::goal_do_pickup`, `ai_state::clear_target_and_idle`

**Reached only as often as in a bare load to frame 5 (load / exit only, 1):** `spread_timer::~spread_timer`

### game/unnamed_party_inventory_0x46b460.cpp (party_inventory)

Functions reached: 23 of 30; code regions 304 / 515; branch outcomes 183 / 360.

| Line | Function | Calls (all) | Scenarios (calls) | Regions | Branch outcomes | Branches not taken both ways (line: T/F counts) |
|---|---|---|---|---|---|---|
| 77 | `party_inventory_find_next_in_category(int, int, party_inventory_entry*, int)` | 6 | inventory-shop 6 | 7/7 | 4/4 |  |
| 87 | `shop_inventory_find_next_in_category(int, int, shop_item*, int)` | 26 | inventory-shop 26 | 7/7 | 4/4 |  |
| 98 | `party_inventory_compare(void const*, void const*)` | 546 | camera-rider 35, combat-golems 1, combat-phoenix 35, combat-serpent 84, combat-skills 1, ikaemos-hover 35, inventory-shop 14, khosani-lab 56, khosani-rooms 107, palace-disguise 1, phoenix-console 35, phoenix-stages 35, rider-console 35, rider-stages 35, stealth-skills 1, undead-rider 35, walk-masad 1 | 10/10 | 6/6 |  |
| 111 | `shop_inventory_compare(void const*, void const*)` | 9414 | camera-modes 5778, combat-serpent 270, inventory-shop 1683, screens-journal 1683 | 10/10 | 6/6 |  |
| 124 | `party_inventory_find_first_in_category(int, party_inventory_entry*, int)` | 6 | inventory-shop 6 | 1/1 | 0/0 |  |
| 130 | `shop_inventory_find_first_in_category(int, shop_item*, int)` | 26 | inventory-shop 26 | 1/1 | 0/0 |  |
| 136 | `item_type_shop_category(int)` | 20884 | camera-modes 11556, camera-rider 70, combat-golems 2, combat-phoenix 70, combat-serpent 708, combat-skills 2, ikaemos-hover 70, inventory-shop 4358, khosani-lab 112, khosani-rooms 214, palace-disguise 2, phoenix-console 70, phoenix-stages 70, rider-console 70, rider-stages 70, screens-journal 3366, stealth-skills 2, undead-rider 70, walk-masad 2 | 20/21 | 10/12 | 137: 0/20884; 137: 0/20884 |
| 151 | `party_inventory_sort(party_inventory_entry*, int)` | 90 | camera-modes 1, camera-rider 6, combat-golems 2, combat-phoenix 6, combat-serpent 8, combat-skills 2, ikaemos-hover 6, inventory-shop 6, khosani-lab 7, khosani-rooms 9, palace-disguise 2, phoenix-console 6, phoenix-stages 6, rider-console 6, rider-stages 6, screens-journal 1, stealth-skills 2, undead-rider 6, walk-masad 2 | 1/1 | 0/0 |  |
| 157 | `shop_inventory_sort(shop_item*, int)` | 64 | camera-modes 34, combat-serpent 6, inventory-shop 12, screens-journal 12 | 1/1 | 0/0 |  |
| 163 | `party_inventory_reset()` | 19 | **load/exit only** (baseline 1): camera-modes 1, camera-rider 1, combat-golems 1, combat-phoenix 1, combat-serpent 1, combat-skills 1, ikaemos-hover 1, inventory-shop 1, khosani-lab 1, khosani-rooms 1, palace-disguise 1, phoenix-console 1, phoenix-stages 1, rider-console 1, rider-stages 1, screens-journal 1, stealth-skills 1, undead-rider 1, walk-masad 1 | 1/1 | 0/0 |  |
| 170 | `party_inventory_zero_count()` | 19 | **load/exit only** (baseline 1): camera-modes 1, camera-rider 1, combat-golems 1, combat-phoenix 1, combat-serpent 1, combat-skills 1, ikaemos-hover 1, inventory-shop 1, khosani-lab 1, khosani-rooms 1, palace-disguise 1, phoenix-console 1, phoenix-stages 1, rider-console 1, rider-stages 1, screens-journal 1, stealth-skills 1, undead-rider 1, walk-masad 1 | 1/1 | 0/0 |  |
| 179 | `item_obj_pickup(item_obj*, int)` | 0 | none | 0/35 | 0/22 |  |
| 227 | `party_inventory_add_item(item_info*, int, int)` | 0 | none | 0/27 | 0/18 |  |
| 261 | `party_inventory_add_type(int, int, int, int)` | 91 | camera-modes 1, camera-rider 6, combat-golems 2, combat-phoenix 6, combat-serpent 8, combat-skills 2, ikaemos-hover 6, inventory-shop 4, khosani-lab 7, khosani-rooms 10, palace-disguise 3, phoenix-console 6, phoenix-stages 6, rider-console 6, rider-stages 6, screens-journal 1, stealth-skills 3, undead-rider 6, walk-masad 2 | 35/51 | 20/34 | 264: 0/91; 264: 0/91; 267: 0/91; 274: 3/0; 280: 0/0; 282: 0/0; 290: 0/88; 293: 0/88; 307: 88/0; 116: 0/0; 116: 0/61 |
| 313 | `party_inventory_add_by_name(char const*, int, int, int)` | 1 | khosani-lab 1 | 3/3 | 1/2 | 315: 1/0 |
| 321 | `party_inventory_remove(int, bool, int)` | 2 | inventory-shop 2 | 7/7 | 3/6 | 322: 2/0; 324: 2/0; 328: 2/0 |
| 334 | `party_inventory_clear()` | 57 | **load/exit only** (baseline 3): camera-modes 3, camera-rider 3, combat-golems 3, combat-phoenix 3, combat-serpent 3, combat-skills 3, ikaemos-hover 3, inventory-shop 3, khosani-lab 3, khosani-rooms 3, palace-disguise 3, phoenix-console 3, phoenix-stages 3, rider-console 3, rider-stages 3, screens-journal 3, stealth-skills 3, undead-rider 3, walk-masad 3 | 2/4 | 1/2 | 335: 0/57 |
| 347 | `character_use_inventory_item(Character*, party_inventory_entry*, int, void*, int)` | 2 | inventory-shop 2 | 14/26 | 6/18 | 348: 0/2; 348: 0/2; 350: 0/2; 357: 2/0; 358: 2/0; 359: 0/2; 363: 0/0; 367: 0/0; 369: 0/0 |
| 383 | `party_inventory_find_type(ItemType*)` | 9776 | inventory-shop 43, khosani-lab 5172, khosani-rooms 4561 | 7/7 | 4/4 |  |
| 393 | `character_has_equipped_type(Character*, ItemType*)` | 0 | none | 0/9 | 0/6 |  |
| 403 | `party_inventory_find_type_index(int)` | 0 | none | 0/7 | 0/4 |  |
| 413 | `equipment_clear(item_info**)` | 2808 | camera-modes 768, camera-rider 33, combat-golems 42, combat-phoenix 18, combat-serpent 24, combat-skills 42, ikaemos-hover 105, inventory-shop 438, khosani-lab 93, khosani-rooms 90, palace-disguise 207, phoenix-console 21, phoenix-stages 18, rider-console 33, rider-stages 33, screens-journal 438, stealth-skills 198, undead-rider 33, walk-masad 174 | 3/3 | 1/2 | 414: 2808/0 |
| 420 | `equipment_free(item_info**)` | 936 | camera-modes 256, camera-rider 11, combat-golems 14, combat-phoenix 6, combat-serpent 8, combat-skills 14, ikaemos-hover 35, inventory-shop 146, khosani-lab 31, khosani-rooms 30, palace-disguise 69, phoenix-console 7, phoenix-stages 6, rider-console 11, rider-stages 11, screens-journal 146, stealth-skills 66, undead-rider 11, walk-masad 58 | 9/10 | 5/6 | 421: 0/936 |
| 442 | `character_equip_item(item_info**, item_info**, Character*, int, item_info*)` | 696 | camera-modes 55, camera-rider 35, combat-golems 13, combat-phoenix 35, combat-serpent 36, combat-skills 13, ikaemos-hover 57, inventory-shop 32, khosani-lab 45, khosani-rooms 43, palace-disguise 47, phoenix-console 35, phoenix-stages 35, rider-console 35, rider-stages 35, screens-journal 32, stealth-skills 35, undead-rider 35, walk-masad 43 | 133/164 | 95/124 | 448: 0/696; 450: 0/403; 450: 0/403; 461: 8/0; 489: 23/0; 489: 0/23; 490: 0/0; 506: 37/0; 506: 0/37; 507: 0/0; 535: 0/696; 545: 9/0; 546: 0/9; 549: 9/0; 552: 0/9; 555: 0/9; 564: 0/195; 573: 0/195; 588: 0/49; 589: 0/0; 604: 696/0; 604: 696/0; 609: 0/9; 618: 0/696; ... (25 in all) |
| 628 | `character_unequip_slot(Character*, int, bool)` | 1040 | camera-modes 111, camera-rider 44, combat-golems 20, combat-phoenix 48, combat-serpent 47, combat-skills 20, ikaemos-hover 73, inventory-shop 68, khosani-lab 58, khosani-rooms 54, palace-disguise 72, phoenix-console 48, phoenix-stages 48, rider-console 44, rider-stages 44, screens-journal 68, stealth-skills 47, undead-rider 44, walk-masad 82 | 16/50 | 9/44 | 634: 0/4; 635: 0/0; 636: 0/0; 641: 0/0; 644: 0/0; 647: 0/0; 650: 0/0; 651: 0/0; 652: 0/0; 655: 0/0; 658: 0/0; 661: 0/0; 671: 0/136; 672: 0/0; 673: 0/0; 675: 0/0; 679: 0/0; 681: 0/0; 689: 0/68 |
| 698 | `character_find_equipped_type(Character*, ItemType*)` | 0 | none | 0/9 | 0/6 |  |
| 708 | `items_same_type(item_info*, item_info*)` | 0 | none | 0/6 | 0/4 |  |
| 717 | `character_use_equipped_item(Character*, int, int, void*, int)` | 0 | none | 0/19 | 0/14 |  |
| 740 | `character_wearing_servant_disguise(Character*)` | 24836 | palace-disguise 24836 | 10/11 | 6/8 | 741: 99344/0; 744: 7732/0 |
| 760 | `cmd_add_gold()` | 1 | inventory-shop 1 | 5/6 | 2/4 | 761: 1/0; 767: 0/1 |

**Never reached (7):** `item_obj_pickup`, `party_inventory_add_item`, `character_has_equipped_type`, `party_inventory_find_type_index`, `character_find_equipped_type`, `items_same_type`, `character_use_equipped_item`

**Reached only as often as in a bare load to frame 5 (load / exit only, 3):** `party_inventory_reset`, `party_inventory_zero_count`, `party_inventory_clear`

### game/unnamed_phoenix_0x497ac0.cpp (phoenix)

Functions reached: 37 of 38; code regions 638 / 763; branch outcomes 291 / 420.

| Line | Function | Calls (all) | Scenarios (calls) | Regions | Branch outcomes | Branches not taken both ways (line: T/F counts) |
|---|---|---|---|---|---|---|
| 79 | `cmd_phoenix_stage()` | 4 | phoenix-console 4 | 10/10 | 3/6 | 81: 4/0; 81: 4/0; 81: 4/0 |
| 91 | `cmd_phoenix_unlink()` | 1 | phoenix-console 1 | 13/16 | 5/8 | 93: 2/0; 95: 0/1; 98: 1/0 |
| 114 | `phoenix_find_rider()` | 13936 | combat-phoenix 4148, phoenix-console 5842, phoenix-stages 3946 | 8/8 | 4/4 |  |
| 128 | `cmd_phoenix_solo()` | 1 | phoenix-console 1 | 3/3 | 1/2 | 130: 1/0 |
| 141 | `cmd_phoenix_combat()` | 1 | phoenix-console 1 | 2/2 | 0/0 |  |
| 149 | `ai_state::phoenix_set_dive_point()` | 0 | none | 0/3 | 0/0 |  |
| 163 | `ai_state::phoenix_reposition_update()` | 1 | phoenix-console 1 | 30/52 | 12/30 | 167: 1/0; 167: 1/0; 174: 4/0; 174: 0/4; 177: 0/1; 185: 0/0; 189: 0/0; 193: 0/1; 199: 0/1; 205: 0/0; 223: 1/0; 224: 1/0; 226: 1/0; 235: 0/0 |
| 242 | `ai_state::phoenix_wander_update()` | 59 | phoenix-console 59 | 6/6 | 3/4 | 243: 0/58 |
| 251 | `phoenix_timer_c4_set_random(int, int)` | 5 | combat-phoenix 1, phoenix-console 3, phoenix-stages 1 | 2/2 | 0/0 |  |
| 257 | `ai_state::phoenix_end_move_3a()` | 1 | phoenix-console 1 | 5/5 | 0/0 |  |
| 267 | `ai_state::phoenix_end_move_3b()` | 1 | phoenix-console 1 | 6/6 | 0/0 |  |
| 279 | `ai_state::phoenix_seat_rider()` | 19728 | combat-phoenix 6025, phoenix-console 7879, phoenix-stages 5823, walk-masad 1 | 11/12 | 6/8 | 284: 6334/0; 290: 6334/0 |
| 311 | `ai_state::phoenix_boss_load()` | 4 | combat-phoenix 1, phoenix-console 1, phoenix-stages 1, walk-masad 1 | 52/58 | 15/24 | 315: 0/4; 318: 0/4; 318: 0/4; 335: 0/4; 335: 0/4; 372: 4/0; 374: 0/4; 380: 4/0; 380: 4/0 |
| 387 | `phoenix_rider_set_flinch(move_info*)` | 4 | combat-phoenix 1, phoenix-console 1, phoenix-stages 1, walk-masad 1 | 17/17 | 9/10 | 393: 0/36 |
| 413 | `phoenix_set_stage1_anims(Character*)` | 5 | combat-phoenix 1, phoenix-console 2, phoenix-stages 1, walk-masad 1 | 8/8 | 3/6 | 420: 5/0; 427: 5/0; 434: 5/0 |
| 444 | `phoenix_setup_anims_wrapper(Character*)` | 1 | phoenix-console 1 | 1/1 | 0/0 |  |
| 450 | `phoenix_setup_anims(Character*)` | 2 | phoenix-console 2 | 7/7 | 3/6 | 454: 2/0; 461: 2/0; 468: 2/0 |
| 480 | `phoenix_unload()` | 4 | combat-phoenix 1, phoenix-console 1, phoenix-stages 1, walk-masad 1 | 1/1 | 0/0 |  |
| 488 | `ai_state::phoenix_ai_idle()` | 1830 | combat-phoenix 610, phoenix-console 610, phoenix-stages 610 | 13/13 | 6/6 |  |
| 507 | `ai_state::phoenix_choose_attack()` | 11353 | combat-phoenix 3287, phoenix-console 4981, phoenix-stages 3085 | 166/209 | 73/108 | 514: 0/11353; 523: 0/3; 533: 0/61; 544: 0/13; 546: 0/13; 551: 0/13; 553: 3/0; 558: 0/13; 561: 13/0; 563: 0/12; 577: 0/7; 582: 3/0; 582: 4/0; 590: 0/5; 595: 9/0; 601: 0/16; 625: 3/0; 653: 12/0; 654: 9/0; 662: 0/0; 667: 12/0; 673: 0/30; 676: 0/30; 677: 0/0; ... (29 in all) |
| 721 | `phoenix_timer_c0_set_random(int, int)` | 27 | combat-phoenix 7, phoenix-console 13, phoenix-stages 7 | 2/2 | 0/0 |  |
| 730 | `phoenix_pick_weighted_move(boss_target*, int, int, bool, bool)` | 24 | combat-phoenix 6, phoenix-console 12, phoenix-stages 6 | 45/49 | 27/36 | 736: 96/0; 745: 96/0; 749: 0/96; 749: 0/0; 749: 0/0; 772: 73/0; 778: 24/0 |
| 785 | `phoenix_threat_find(int)` | 192 | combat-phoenix 48, phoenix-console 96, phoenix-stages 48 | 9/9 | 4/4 |  |
| 796 | `ai_state::phoenix_ai_frame()` | 13604 | combat-phoenix 3984, phoenix-console 5838, phoenix-stages 3782 | 41/47 | 38/46 | 800: 0/11344; 804: 0/11353; 810: 0/1; 814: 1/0; 827: 0/11353; 827: 0/11353; 833: 11353/0; 853: 0/11353 |
| 862 | `ai_state::phoenix_stage_transition_move()` | 2257 | combat-phoenix 699, phoenix-console 859, phoenix-stages 699 | 20/21 | 6/8 | 865: 0/3; 874: 2254/0 |
| 886 | `ai_state::phoenix_check_stage()` | 19724 | combat-phoenix 6024, phoenix-console 7878, phoenix-stages 5822 | 45/59 | 25/34 | 900: 0/2; 903: 0/2; 917: 0/4221; 917: 0/4221; 918: 0/0; 925: 0/6; 938: 0/4215; 75: 0/3 |
| 947 | `phoenix_get_attack_range(Character*, float*)` | 15776 | combat-phoenix 4873, phoenix-console 6331, phoenix-stages 4572 | 9/9 | 6/6 |  |
| 959 | `phoenix_cast_special(Character*, int)` | 28 | combat-phoenix 7, phoenix-console 15, phoenix-stages 6 | 11/11 | 4/4 |  |
| 975 | `phoenix_special_strike(Character*, Character*)` | 27 | combat-phoenix 6, phoenix-console 15, phoenix-stages 6 | 22/41 | 12/22 | 976: 0/27; 979: 0/27; 981: 0/0; 983: 0/0; 989: 0/0; 1015: 34/0; 1016: 10/0 |
| 1029 | `phoenix_select_ranged_move(Character*)` | 173 | combat-phoenix 44, phoenix-console 85, phoenix-stages 44 | 5/5 | 2/2 |  |
| 1039 | `phoenix_anim_remap_in(Character*, int*)` | 7410 | combat-phoenix 1923, phoenix-console 3562, phoenix-stages 1923, walk-masad 2 | 21/23 | 10/14 | 1042: 0/7410; 1046: 7410/0; 1052: 6731/0; 1062: 679/0 |
| 1072 | `phoenix_anim_remap_out(Character*, int*)` | 17526 | combat-phoenix 5340, phoenix-console 7046, phoenix-stages 5138, walk-masad 2 | 9/9 | 4/4 |  |
| 1086 | `phoenix_set_foot_anims(Character*)` | 3 | combat-phoenix 1, phoenix-console 1, phoenix-stages 1 | 10/10 | 3/6 | 1091: 3/0; 1099: 3/0; 1106: 3/0 |
| 1122 | `phoenix_script_hook(Character*)` | 3 | combat-phoenix 1, phoenix-console 1, phoenix-stages 1 | 1/1 | 0/0 |  |
| 1129 | `phoenix_dismount(Character*)` | 3 | combat-phoenix 1, phoenix-console 1, phoenix-stages 1 | 5/6 | 1/2 | 1131: 0/3 |
| 1144 | `phoenix_set_ride_anims(Character*)` | 3 | combat-phoenix 1, phoenix-console 1, phoenix-stages 1 | 11/11 | 3/6 | 1150: 3/0; 1157: 3/0; 1164: 3/0 |
| 1181 | `phoenix_set_solo(Character*)` | 1 | phoenix-console 1 | 5/5 | 0/0 |  |
| 1194 | `phoenix_evaluate_target(Character*, boss_target*)` | 244 | combat-phoenix 68, phoenix-console 112, phoenix-stages 64 | 6/6 | 3/4 | 1195: 244/0 |

**Never reached (1):** `ai_state::phoenix_set_dive_point`

**Reached only as often as in a bare load to frame 5 (load / exit only, 0):** none

### vsdk/unnamed_localize_0x503f60.cpp (localize)

Functions reached: 23 of 28; code regions 215 / 323; branch outcomes 106 / 262.

| Line | Function | Calls (all) | Scenarios (calls) | Regions | Branch outcomes | Branches not taken both ways (line: T/F counts) |
|---|---|---|---|---|---|---|
| 90 | `localize_unescape(char*)` | 43031 | camera-modes 2751, camera-rider 2181, combat-golems 2197, combat-phoenix 2181, combat-serpent 2181, combat-skills 2197, ikaemos-hover 2209, inventory-shop 2493, khosani-lab 2191, khosani-rooms 2191, palace-disguise 2377, phoenix-console 2181, phoenix-stages 2181, rider-console 2181, rider-stages 2181, screens-journal 2493, stealth-skills 2241, undead-rider 2181, walk-masad 2243 | 14/18 | 9/12 | 102: 304/0; 104: 0/0 |
| 122 | `localize_strdup(char const*)` | 12505 | camera-modes 915, camera-rider 616, combat-golems 623, combat-phoenix 616, combat-serpent 616, combat-skills 623, ikaemos-hover 629, inventory-shop 771, khosani-lab 621, khosani-rooms 621, palace-disguise 712, phoenix-console 616, phoenix-stages 616, rider-console 616, rider-stages 616, screens-journal 771, stealth-skills 644, undead-rider 616, walk-masad 647 | 7/8 | 3/4 | 123: 0/12505 |
| 135 | `localize_table_add(char const*, int, localize_node**)` | 12505 | camera-modes 915, camera-rider 616, combat-golems 623, combat-phoenix 616, combat-serpent 616, combat-skills 623, ikaemos-hover 629, inventory-shop 771, khosani-lab 621, khosani-rooms 621, palace-disguise 712, phoenix-console 616, phoenix-stages 616, rider-console 616, rider-stages 616, screens-journal 771, stealth-skills 644, undead-rider 616, walk-masad 647 | 22/28 | 8/16 | 136: 0/12505; 139: 0/12505; 151: 0/5891; 151: 0/0; 155: 0/4875; 155: 0/0 |
| 163 | `localize_set_string_raw(char const*, int)` | 0 | none | 0/1 | 0/0 |  |
| 169 | `localize_table_lookup(char const*, localize_node**)` | 12353 | camera-modes 660, inventory-shop 9835, khosani-lab 1, khosani-rooms 1350, screens-journal 505, stealth-skills 2 | 14/16 | 5/8 | 170: 0/12353; 174: 13844/0; 178: 0/12353 |
| 185 | `localize_hash(char const*)` | 24870 | camera-modes 1578, camera-rider 616, combat-golems 624, combat-phoenix 616, combat-serpent 616, combat-skills 624, ikaemos-hover 630, inventory-shop 10607, khosani-lab 622, khosani-rooms 1971, palace-disguise 714, phoenix-console 616, phoenix-stages 616, rider-console 616, rider-stages 616, screens-journal 1277, stealth-skills 648, undead-rider 616, walk-masad 647 | 7/8 | 3/4 | 186: 0/24870 |
| 197 | `localize_load_strings()` | 19 | **load/exit only** (baseline 1): camera-modes 1, camera-rider 1, combat-golems 1, combat-phoenix 1, combat-serpent 1, combat-skills 1, ikaemos-hover 1, inventory-shop 1, khosani-lab 1, khosani-rooms 1, palace-disguise 1, phoenix-console 1, phoenix-stages 1, rider-console 1, rider-stages 1, screens-journal 1, stealth-skills 1, undead-rider 1, walk-masad 1 | 11/11 | 6/6 |  |
| 234 | `localize_set_string(char*, int)` | 18677 | **load/exit only** (baseline 983): camera-modes 983, camera-rider 983, combat-golems 983, combat-phoenix 983, combat-serpent 983, combat-skills 983, ikaemos-hover 983, inventory-shop 983, khosani-lab 983, khosani-rooms 983, palace-disguise 983, phoenix-console 983, phoenix-stages 983, rider-console 983, rider-stages 983, screens-journal 983, stealth-skills 983, undead-rider 983, walk-masad 983 | 12/14 | 12/14 | 236: 18677/0; 240: 0/18677 |
| 261 | `localize_parse_string_line(TextFile*)` | 18658 | **load/exit only** (baseline 982): camera-modes 982, camera-rider 982, combat-golems 982, combat-phoenix 982, combat-serpent 982, combat-skills 982, ikaemos-hover 982, inventory-shop 982, khosani-lab 982, khosani-rooms 982, palace-disguise 982, phoenix-console 982, phoenix-stages 982, rider-console 982, rider-stages 982, screens-journal 982, stealth-skills 982, undead-rider 982, walk-masad 982 | 1/1 | 0/0 |  |
| 273 | `localize_load_names(int)` | 38 | **load/exit only** (baseline 2): camera-modes 2, camera-rider 2, combat-golems 2, combat-phoenix 2, combat-serpent 2, combat-skills 2, ikaemos-hover 2, inventory-shop 2, khosani-lab 2, khosani-rooms 2, palace-disguise 2, phoenix-console 2, phoenix-stages 2, rider-console 2, rider-stages 2, screens-journal 2, stealth-skills 2, undead-rider 2, walk-masad 2 | 13/14 | 11/12 | 290: 0/38 |
| 328 | `localize_load_non_level()` | 19 | **load/exit only** (baseline 1): camera-modes 1, camera-rider 1, combat-golems 1, combat-phoenix 1, combat-serpent 1, combat-skills 1, ikaemos-hover 1, inventory-shop 1, khosani-lab 1, khosani-rooms 1, palace-disguise 1, phoenix-console 1, phoenix-stages 1, rider-console 1, rider-stages 1, screens-journal 1, stealth-skills 1, undead-rider 1, walk-masad 1 | 1/1 | 0/0 |  |
| 340 | `localize_add_if_missing(localize_node**, int*, char const*, char const*)` | 340 | camera-modes 34, camera-rider 17, combat-golems 17, combat-phoenix 17, combat-serpent 17, combat-skills 17, ikaemos-hover 17, inventory-shop 17, khosani-lab 17, khosani-rooms 17, palace-disguise 17, phoenix-console 17, phoenix-stages 17, rider-console 17, rider-stages 17, screens-journal 17, stealth-skills 17, undead-rider 17, walk-masad 17 | 7/7 | 4/4 |  |
| 358 | `localize_load_level_table(char const*, int)` | 40 | camera-modes 4, camera-rider 2, combat-golems 2, combat-phoenix 2, combat-serpent 2, combat-skills 2, ikaemos-hover 2, inventory-shop 2, khosani-lab 2, khosani-rooms 2, palace-disguise 2, phoenix-console 2, phoenix-stages 2, rider-console 2, rider-stages 2, screens-journal 2, stealth-skills 2, undead-rider 2, walk-masad 2 | 79/93 | 35/50 | 374: 20/0; 425: 0/436; 439: 20/0; 29: 0/20; 29: 0/20; 29: 0/20; 29: 0/20; 29: 0/20; 29: 0/20; 29: 0/20; 29: 0/20; 29: 0/20; 29: 0/20; 29: 0/20; 29: 0/20 |
| 463 | `localize_clear_level()` | 20 | camera-modes 2, camera-rider 1, combat-golems 1, combat-phoenix 1, combat-serpent 1, combat-skills 1, ikaemos-hover 1, inventory-shop 1, khosani-lab 1, khosani-rooms 1, palace-disguise 1, phoenix-console 1, phoenix-stages 1, rider-console 1, rider-stages 1, screens-journal 1, stealth-skills 1, undead-rider 1, walk-masad 1 | 1/1 | 0/0 |  |
| 474 | `localize_level_init(char const*)` | 20 | camera-modes 2, camera-rider 1, combat-golems 1, combat-phoenix 1, combat-serpent 1, combat-skills 1, ikaemos-hover 1, inventory-shop 1, khosani-lab 1, khosani-rooms 1, palace-disguise 1, phoenix-console 1, phoenix-stages 1, rider-console 1, rider-stages 1, screens-journal 1, stealth-skills 1, undead-rider 1, walk-masad 1 | 4/4 | 0/0 |  |
| 486 | `localize_init()` | 19 | **load/exit only** (baseline 1): camera-modes 1, camera-rider 1, combat-golems 1, combat-phoenix 1, combat-serpent 1, combat-skills 1, ikaemos-hover 1, inventory-shop 1, khosani-lab 1, khosani-rooms 1, palace-disguise 1, phoenix-console 1, phoenix-stages 1, rider-console 1, rider-stages 1, screens-journal 1, stealth-skills 1, undead-rider 1, walk-masad 1 | 4/4 | 1/2 | 488: 19/0 |
| 508 | `localize_topic_name(char const*)` | 36 | inventory-shop 36 | 1/1 | 0/0 |  |
| 514 | `localize_item_name(char const*)` | 9799 | inventory-shop 9798, khosani-lab 1 | 1/1 | 0/0 |  |
| 520 | `localize_stub_ret0()` | 0 | none | 0/1 | 0/0 |  |
| 526 | `localize_quest_name(char const*)` | 505 | screens-journal 505 | 1/1 | 0/0 |  |
| 532 | `localize_script_name(char const*)` | 2013 | camera-modes 660, inventory-shop 1, khosani-rooms 1350, stealth-skills 2 | 1/1 | 0/0 |  |
| 538 | `localize_set_language(int)` | 19 | **load/exit only** (baseline 1): camera-modes 1, camera-rider 1, combat-golems 1, combat-phoenix 1, combat-serpent 1, combat-skills 1, ikaemos-hover 1, inventory-shop 1, khosani-lab 1, khosani-rooms 1, palace-disguise 1, phoenix-console 1, phoenix-stages 1, rider-console 1, rider-stages 1, screens-journal 1, stealth-skills 1, undead-rider 1, walk-masad 1 | 3/7 | 4/8 | 544: 19/0; 545: 19/0; 548: 0/19; 551: 0/19 |
| 559 | `localize_get_language_name_buf(char*)` | 0 | none | 0/1 | 0/0 |  |
| 565 | `localize_get_language_code_buf(char*)` | 0 | none | 0/1 | 0/0 |  |
| 576 | `localize_remap_charset(char*, int)` | 56628 | camera-modes 3916, camera-rider 2825, combat-golems 2846, combat-phoenix 2825, combat-serpent 2825, combat-skills 2846, ikaemos-hover 2864, inventory-shop 3396, khosani-lab 2841, khosani-rooms 2841, palace-disguise 3213, phoenix-console 2825, phoenix-stages 2825, rider-console 2825, rider-stages 2825, screens-journal 3396, stealth-skills 2935, undead-rider 2825, walk-masad 2934 | 2/69 | 3/118 | 579: 0/56628; 580: 0/56628; 581: 0/0; 582: 0/0; 583: 0/0; 584: 0/0; 585: 0/0; 586: 0/0; 587: 0/0; 588: 0/0; 589: 0/0; 590: 0/0; 591: 0/0; 592: 0/0; 593: 0/0; 594: 0/0; 595: 0/0; 596: 0/0; 597: 0/0; 598: 0/0; 599: 0/0; 600: 0/0; 601: 0/0; 602: 0/0; ... (59 in all) |
| 654 | `localize_get_string_ptr(int)` | 0 | none | 0/1 | 0/0 |  |
| 660 | `localize_string_or_invalid(char**)` | 1284 | screens-journal 1284 | 8/9 | 2/4 | 661: 1284/0; 661: 1284/0 |
| 668 | `localize_get_language_name()` | 38 | **load/exit only** (baseline 2): camera-modes 2, camera-rider 2, combat-golems 2, combat-phoenix 2, combat-serpent 2, combat-skills 2, ikaemos-hover 2, inventory-shop 2, khosani-lab 2, khosani-rooms 2, palace-disguise 2, phoenix-console 2, phoenix-stages 2, rider-console 2, rider-stages 2, screens-journal 2, stealth-skills 2, undead-rider 2, walk-masad 2 | 1/1 | 0/0 |  |

**Never reached (5):** `localize_set_string_raw`, `localize_stub_ret0`, `localize_get_language_name_buf`, `localize_get_language_code_buf`, `localize_get_string_ptr`

**Reached only as often as in a bare load to frame 5 (load / exit only, 8):** `localize_load_strings`, `localize_set_string`, `localize_parse_string_line`, `localize_load_names`, `localize_load_non_level`, `localize_init`, `localize_set_language`, `localize_get_language_name`


## Triage of the 55 functions the first 12 scenarios missed, by caller (Observed by grep of src/decomp, 2026-12-13 22:20; some are reached since, see above)

| Unit | Function | Callers (files) | Kind | Plan |
|---|---|---|---|---|
| localize | `localize_set_string_raw`, `localize_stub_ret0`, `localize_get_language_name_buf`, `localize_get_language_code_buf`, `localize_get_string_ptr` | none outside the unit (and no call inside) | **no caller** in the source | class (b) or (c) |
| localize | `localize_topic_name` | dialogue_box | conversation topics | a talk scenario |
| localize | `localize_quest_name` | new_journal | journal screen (UI) | UI; maybe (b) |
| localize | `localize_string_or_invalid` | 18 files: HUD, inventory, skills, spells, help, save/load, combat's skill names, gametarget's chain-attack tooltip | UI text | a scenario with a screen / tooltip |
| party_inventory | `party_inventory_find_next_in_category`, `party_inventory_find_first_in_category` | objects, new_inventory | inventory screen paging | UI |
| party_inventory | `shop_inventory_find_next_in_category`, `shop_inventory_find_first_in_category` | new_buysell | shop screen | `shop NAME` scenario |
| party_inventory | `item_obj_pickup` | gametarget, items, multicontainer, new_pickup, ai_think | pickup (click on an item, the pickup screen, AI pickup goal) | goldpile + click / bag |
| party_inventory | `party_inventory_add_item`, `party_inventory_remove` | gameplay, level scripts, new_inventory, new_buysell, multitrade | gameplay (rewards, buy/sell, scripts) | shop / script |
| party_inventory | `character_use_inventory_item` | new_inventory, agent `useitem` | inventory "Use" | `useitem` |
| party_inventory | `character_has_equipped_type` | level_scripts_common | level scripts | script-dependent |
| party_inventory | `party_inventory_find_type_index` | multitrade | **multiplayer** trade | (b)/(c) |
| party_inventory | `character_find_equipped_type` | gametarget, fx | equipped-item checks | find path |
| party_inventory | `items_same_type`, `character_use_equipped_item` | new_inventory | inventory screen | UI |
| party_inventory | `character_wearing_servant_disguise` | lpalaceint script, new_inventory, render_scene | palace disguise (LPalaceInt; fails in every build's soak) | (c)? |
| party_inventory | `cmd_add_gold` | console `add_gold` | console command | `#ini ConsoleKeys` |
| ai_think | `goal_do_nothing`, `goal_do_approach_party`, `goal_do_cast_spell`, `goal_do_cast_at_point`, `goal_do_hide`, `goal_do_sneak`, `goal_do_special_attack`, `goal_do_pickup` | goals_doors (the goal dispatch) | AI goals of other monster types | survey of other fights |
| ai_think | `clear_target_and_idle` | ai_think's think | gameplay | survey |
| gametarget | `world_pick_set_skill_filter` | new_inventory, new_skill, new_spell | skill / spell targeting cursor | UI + click |
| gametarget | `object_open_pickup`, `object_try_unlock_or_open`, `object_use_container`, `container_examine` | gametarget, new_skill, multi_door, level_scripts | click on a container / door | click scenario |
| gametarget | `player_talk_to` | gametarget, agent `talkto` | click on an NPC | `talkto` / click |
| gametarget | `world_hover_tint_character`, `world_pick_under_mouse`, `world_pick_ground_point`, `pick_min`, `pick_max` | gametarget only | mouse picking paths | mouse moves / clicks |
| phoenix | `cmd_phoenix_stage`, `cmd_phoenix_unlink`, `cmd_phoenix_solo`, `cmd_phoenix_combat` | console | developer console commands | `tools/repro/phoenix-console.txt` |
| phoenix | `phoenix_set_dive_point`, `phoenix_reposition_update`, `phoenix_wander_update`, `phoenix_end_move_3a`, `phoenix_end_move_3b` | the phoenix AI (sub-modes 0x20, 0x3a, 0x3b) | the fight's later moves | longer fight / stages |
| phoenix | `phoenix_setup_anims`, `phoenix_setup_anims_wrapper` | `phoenix_check_stage` (stages 2, 3), seat rider | stage changes | `tools/repro/phoenix-stages.txt` |
| phoenix | `phoenix_set_solo` | jadetemple, liangshan scripts, `cmd_phoenix_solo` | level scripts | console / jade temple |

## The post-refit Rust-only soak (Observed, 2026-12-13, 22:35 to 22:52)

`node tools/link-soak.mjs OUT --exe Sum-exp-clang-x64-r2rust.exe`: the `--rust` build of the prep commit (round 1's
modules after the shared-helpers refit; the round-2 slots empty), 48 levels from the newest test save (then
`10-ikaemos-priest-king`), `[Debug] ExperimentalLog=1`.

- **44 of 48**: the known three failures (IonaExt, LPalaceInt, tancredhouse) and, new, **lenele1b**. All four crashed
  at the same place, an access violation reading 0x64 in `character_instance::get_anim_length` (the crash address
  minus the exe's load base, looked up in the map), with the same return addresses on the stack (`errorlog.txt`):
  `Character::update_head_look` called from `Character::on_death`. The earlier soaks' crashes of this day have the
  same low address bits (Inferred: the same function).
- lenele1b did **not** fail again: `--only masad,lenele1b` and `--only Wolong,Catacombs,masad,lenele1b` (the soak's
  first four levels), each on the `--rust` build and on the plain build of the same source, all passed (4 runs).
  It failed once and was not reproduced in four short reruns, at the site and on the call path of the known failures
  (Observed); four reruns cannot separate the builds for an intermittent crash, so whether the refit plays a part is
  **Unknown**.
- Frame rate: mean of the per-level lowest fps 108.0 over 43 levels with a reading (round 1's Rust-only soak:
  111.8), 67.4 to 120. Five other agents were building on the machine during the run.

## Step 4 of the pre-port check: dual calls against the original (Observed, 2026-12-13, 22:59 to 23:05)

`tools/hybrid-build.mjs` on the four units with `--only` the eleven open functions (tagged likely / unsure or not
byte-matching), `Sum-orig.exe` with SummonerFix, `[Hybrid] Dll=` that DLL, `Dual=` a list, `DualSamples=10`; the
Phoenix Rider save loaded from the Load screen, 60 s of the fight, `npcgoto` to the rider, 60 s more (runs A and B);
the Undead Rider save for 90 s (run C); run D (23:09 to 23:12) as A with `DualSamples=300` for three of them and 90 s after `npcgoto`. Functions that call each other were put in different runs.

| Function | Address | Result |
|---|---|---|
| `ai_state::pick_attack_target` | 0x4b5900 | run: 10 calls, all **same** |
| `ai_state::goal_do_travel` | 0x4b62a0 | run: 1 call (run C; not called in A, B), **same** |
| `ai_choose_attack_slot` | 0x4b6a90 | run: runs A and D, 32 same, **4 differ** in st0 only (no memory, eax the same): e.g. 0.115006863 with mantissa ...D800 against ...D000, 0.0596205772 ...B000 against ...A800. Both values are already rounded to 53 bits, so they differ by one unit in the last place at the precision the game runs at: a different x87 operation order or intermediate store than the binary. **A step-2 item for the ai_think porter** (`node tools/asm.mjs fn 0x4b6a90`). Its caller `party_spread_attackers` stores the result in a `float` (`list[n].slot`), which hides the difference unless the value sits on a float rounding boundary (Inferred). *Note 2026-12-14: found and fixed, D27200 ([ai_think.md](ai_think.md), "The slot fraction's multiply order"): our VC6 code multiplied by the sign (`fimul`) before the constant, the binary after; `fimul` rounds `fpatan`'s 64-bit asin result to 53 bits first (10.4% of random inputs differ, Observed in a test program). The source now gives the binary's order; the 64-bit build is unchanged. Whether all 4 are explained: Inferred until the dual calls are rerun.* |
| `ai_state::party_spread_attackers` | 0x4b6c10 | run: 10 calls (run B) and 300 (run D, 150 s including the time after `npcgoto`), all **same** |
| `world_mouse_frame` | 0x43a960 | **not possible**: SummonerFix patches it (at 0x43ad38), so the loader keeps the original |
| `world_pick_under_mouse` | 0x43b260 | not run: no caller reached in any scenario (never reached in the 64-bit build either) |
| `pick_test_character` | 0x43c620 | run: 10 calls, all **same** |
| `ai_state::phoenix_reposition_update` | 0x497da0 | run: 1 call, **same** |
| `ai_state::phoenix_choose_attack` | 0x498a20 | run: 10 calls (A) and 300 (D), all **same**; but 9 of the 10 and 297 of the 300 returned 5, the early exit while an attack plays, so only **4 calls compared the choice itself** (returned 3). Tagged unsure: effectively barely compared |
| `phoenix_anim_remap_in` | 0x499ad0 | run: 10 calls, all **same** |
| `localize_load_names` | 0x504520 | **not possible**: it loads a file and allocates (the checker copies no heap and must not be given loaders) |
| the tagged-open stubs with no body: ai_think's `init_empty_4b5150` (0x4b5150), `atexit_nop_4b71b0` and the per-mode think hooks folded into `empty_function`; gametarget's empty frame hook (D1507); phoenix's `boss_script_hook_stub` case (folded into `empty_function`) and `boss_dismount_dispatch` case (folded into `boss_dismount`) | | **not possible / nothing to compare**: empty or folded into a function of another unit; the folds are address facts, not code |

Only the first 10 (or 300) calls of each were compared, early in the fights; the phoenix's stage 2 and 3 branches were
not compared (Unknown).
