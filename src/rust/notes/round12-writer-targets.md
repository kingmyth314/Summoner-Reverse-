# Round 12 scenario writer: targets (2026-12-20)

Written without a run (the writer never runs the game); every result below is the game agent's
(`R12\scen-queue\<name>.result`: two settled runs and one coverage run in one folder, base 7f28d2f8). Scenarios: `tools/repro/writer-*.txt`
and the existing ones re-queued for the coverage run; small generators in the writer's scratch folder (`R12\writer\gen\*.mjs`).
Path: **player** = the game's own input does it; **console** = a developer console command (a `[ConsoleKeys]` key); **harness** = a
harness command does the work (`calli`, `callt`, `exitto`, `xpto`).

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**.

## Why "never reached" (Observed, 2026-12-20)

lanes12.md / cpp-left.md mark a function "never reached in a scenario" from round 11's coverage run, which played 60 scenarios. Several
scenarios that reach those functions existed and ran in round 11's batch but were not among the 60 (for example `ai-console`,
4,800 frames in all four builds). Re-queued here for a coverage run, they reach them.

## Results

<!-- table -->
| Scenario | Save | What it reaches (never-reached functions by name) | Path | Result |
|---|---|---|---|---|
| writer-console-combat | 04 | cmd_bloodspots, cmd_death, cmd_Super_power (toggle, true, false, `?`, help) | console | RAN 15:28; state, Gr, Gl, Pix identical |
| writer-console-camera | pt-08 | cmd_zoom_limit, cmd_geom_avoid, cmd_mlook_sensitivity | console + player (camera keys) | RAN 15:28; identical, captures identical |
| writer-console-charinst | pt-08 | cmd_high_lod | console + player | RAN 15:28; identical, captures identical |
| writer-console-gr3d-args | pt-08 | cmd_far_min, cmd_far_max, cmd_zmult, cmd_zmax (set forms, start values), process_command's errors ("invalid type", "Not enough parameters"), `debug` prefix with float, int, hex, an unknown command, a quoted argument; cmd_high_lod | console | RAN 15:28; identical, captures identical |
| writer-console-summoner | 01 | cmd_gamma, cmd_play_sound, cmd_stop_sound, console_sound_stop (both branches) | console | RAN 15:28; identical |
| ai-console (round 3, re-queued) | 04 | cmd_ai_state, cmd_pause_ai, cmd_ai_wander, cmd_ai_frame_update_rate, cmd_attack_point, cmd_offense_point | console | RAN 15:34; identical |
| ai_move-turn-anims (re-queued) | 04 | cmd_Turn_anims, cmd_turn_scaler | console | RAN 15:34; identical |
| visibility_states-precalc (re-queued) | 01 | cmd_precalc_vis_method | console | RAN 15:36; identical |
| input_os-sysinfo (re-queued) | 01 | cmd_sysinfo, TextBuffer::TextBuffer, TextBuffer::~TextBuffer, TextBuffer_printf | console | RAN 15:35; identical |
| sndstream-console-end (re-queued) | 01 | cmd_play_sound's "Unable to locate sound" branch, console_sound_stop | console | RAN 15:37; identical |
| saveload-delete-yes (round 9, re-queued) | pt-03 | saveload_delete_save, savegame::read_thumbnail_file | player (tools/savetest-setup.mjs) | RAN 15:36; state, screen, File, Gr, Gl, Pix identical |
| writer-saveload-playmenu-v3 (re-queued) | pt-03 | saveload_save_to_slot (overwrite, Yes), savegame::read_thumbnail_file | player (tools/savetest-setup.mjs setup-future3) | RAN 15:37; identical in both epochs |
| writer-shot-jpeg (round 11, re-queued) | pt-08 | gr_screenshot (Print Screen: JPEG and Targa) | player + console (`targa`) | RAN 15:37; identical, files written identical |
| writer-saveload-newslot | pt-03 | saveload_save_to_slot's new-save path (the "<New Savegame>" row: summoner0.sav written, the folder having no summonerN.sav; FileTrace), savegame::read_thumbnail_file | player (tools/savetest-setup.mjs setup-future3) | RAN 19:02; state, screen, File, Gr, Gl, Pix identical; captures identical |
| writer-saves-automap-labels | pt-08 | automap_labels_save (console `save_map_labels`) | console | RAN 15:37; identical; automap_labels_save called twice, but it wrote nothing: no automap_labels file in any of the four test folders afterwards (Observed by a `find`, about 15:50), so it took an early return (which one is Unknown; Inferred: 4, the temporary table not writable in the tables path). Its body past the returns needs a loose automap_labels.tbl placed in a test folder by the game agent: not done |
| writer-assets-heavy-model-level | pt-35 | probe for vim_reload_bitmaps: Jekhar's heavy mesh (reload_mesh) then a level change | player + harness (`exitto`) | RAN 15:40; identical; vim_reload_bitmaps NOT reached |
| writer-spells-recon-02, -07 | 02, 07 | recon only (peeks of hud_target_mode after character_cast_spell): which targeted spells each hero can cast at level 40 | harness | RAN 15:44; not for tools/repro. Armed: save 02 Joseph heal, cure, blind, silence, bless, fire arrow, fireball; Flece blind. Save 07 the same for Joseph plus regenerate; Flece blind, silence; Rosalind bless, fire arrow, fireball, icicle, icy sleep; Jekhar heal. No location spell (black cloud, recall, wall of fire, blizzard) armed for anyone |
| writer-spells-heroes-02 | 02 | spell_cast_execute: heal, cure, bless on portraits; the untargeted spells each hero can cast | harness + player (clicks) | RAN 15:50; identical. Which of the untargeted spells were really cast is Unknown: both gates of character_cast_spell (the hero's school skill >= the spell's skill, and the cast move) refuse silently, and the recon showed the skill gate refusing freeze and blizzard to Rosalind although she has both moves. Its five golem clicks at the end do nothing (the golems are no enemies before their trigger) |
| writer-spells-summon-mist, -samurai | 02 | summon_create / spell_spawn_creature for the Mist Elemental, the Celestial Samurai (alone) | harness + player | RAN 15:50; identical; the creature came (party lines) |
| writer-spells-summon-ring | pt-07 | the Blackfire Elemental WITHOUT All_summons | harness + player | RAN 15:50; the cast armed (the ring allows it) but the click hit a wall (red mark): no summon. Kept out of tools/repro; replaced by -ring-v2 |
| writer-levels-rand-a, -b, -c | pt-15 | path graph and level tables of the six random levels no scenario loaded (Rand-Desert, -DesertNite01, -HillsNite01, -GrasslandNite01, -Orenia01, -OreniaNite01), each with its three scripts | harness (`exitto`) | RAN 15:48-15:49; identical; every entry loaded (the party's position changed each time) |
| writer-cutscenes-palace, -temple, -eleh, -liangshan | pt-09, pt-18, pt-19, pt-26 | cutscene::load_files, cutscene_script_load, new_icam_load on King-Audience-A, Meeting-With-Yago, Eavesdropping, Nar-Eleh-Intro, Liangshan-Narrative | console | RAN 15:52-15:53; identical; 3 to 5 path_assets functions above the load-and-exit run |
| writer-spells-summons-a-v4 | 02 | summon_create / spell_spawn_creature: Golem, Red Minotaur, Blade of Urath, Blue Imp, Blood and Poison Elementals (All_summons) | harness + player | RAN 15:58; identical; all six came (party lines) |
| writer-spells-summons-b-v4 | 02 | the same: Wraith, Jade Golem, Spirit of Laharah | harness + player | RAN 15:58; identical; all three came |
| writer-spells-summon-ring-v2 | pt-07 | the Blackfire Elemental WITHOUT All_summons (the ring-power level branch) | harness + player | RAN 15:57; identical; it came (Joseph's HP 364 of 456: the lent share) |
| writer-spells-summon-dragon-jade, -water, -winds, -forest | 02 | the dragon branch of summon_create (cutscene, freeze, the dragon's spell 0x68 to 0x6b) | harness + player | RAN 15:56-15:57; identical; the dragons came (Observed: Jade_Dragon#1 and Water_Dragon#1 in the state traces; Joseph's HP cut to 91 / 228 / 228 of 456 for jade, winds, forest; the Water Dragon's HP share is 0, summons.md) |
| writer-cutscenes-urathmyth | pt-16 | the eight UrathMyth cutscenes (TempleInt) | harness (`exitto`) + console | RAN 15:55; identical (13,620 frames); path_assets 15/23 above load-and-exit |
| writer-spells-hit-* (save 02, five) | 02 | meant: blind, silence, fire arrow, fireball on a golem | harness + player | RAN 15:54-15:55 but cast nothing: the golems are no enemies before their trigger (red tint, the target refused; capture wsx-1a-joseph-a). Removed from tools/repro; replaced by writer-spells-hit04-* |
| writer-spells-recon-04, writer-spells-hit04-* (v1, v2: five each) | 04 | meant: blind, silence, fire arrow, fireball (Joseph), blind (Flece) on an enemy of the Undead Rider fight, the click placed from the recon's capture at the same frame (runs repeat) | harness + player | RAN 16:02 / 16:05 but the clicks were refused (hud_target_mode still 0 after them): v1 aimed at the rider, where a hero stands in front of him (capture wh4-19-joseph); v2 at a standing Bone Servant: the target mark sat on it and it was tinted red, the refused-target tint (Observed in capture wh4-1a-joseph), so world_mouse_hover_target refused it (is_enemy, a status or the distance: Unknown). Removed from tools/repro (kept in R12\writer\kept\) |
| writer-cutscenes-wolong | pt-21 | WolongFlythrough | console | RAN 15:54; identical, but path_assets 0/23 above load-and-exit: the cutscene did not load (cause Unknown: cutscene_play matches the table's level "wolong" against level_filename). Reaches nothing new: the game agent may drop it |

## Summons: a repeatable crash (Observed, 2026-12-20)

Sixteen summons in two scenarios on save 02 (`callt` of character_use_skill 0x429410 with each summon skill, a floor click, kill_summon
between them, All_summons, max_skills, Spell_ap off, immortal):
- version 1 cast nothing: the click (960, 400) was on a wall (red target mark in its captures). Removed from tools/repro.
- version 2 (click 480, 300) **crashed the settled build** at the same frame in both settled runs and the coverage run: the 7th summon of
  part a (Mist Elemental) and the 4th of part b (Celestial Samurai), after six and three summons that came and went.
- version 3, without those two, crashed at the 7th (Blackfire Elemental) and the 4th (Jade Dragon) again. Alone, the Mist Elemental and the
  Samurai come without a crash. So the crash follows the summons before it in the level, not the creature (Inferred). Whether the original
  Sum.exe crashes the same way is Unknown (reported to the lead, `R12\lead\requests.md`). Versions 2 and 3 are kept in the writer's
  scratch folder (`R12\writer\kept\`), not in tools/repro.
- version 4 keeps the six and the three summons that came before the crash; the rest have one scenario each from a fresh load (Mist,
  Samurai, Blackfire through the ring, the four dragons).
- **Settled 2026-12-21 (Observed):** `kill_summon` is the cause. The same chains ended through `summon_dismiss` (0x47f270) survive. Scenarios that
  summon more than once end each creature with `calli 47f270 0`.

## Not reached by these scenarios

- **Offensive spells aimed at a character** (blind, silence, death, lightning, power leech, destroy undead, wrath, fire arrow,
  fireball, icicle, icy sleep, freeze, ice coffin): four tries placed the click on an enemy and were refused (rows above). spell_cast_execute's
  offensive branches still run when monsters cast (the AI's spells, boss scenarios). No location spell (black cloud, recall, wall of fire,
  blizzard) was armed for any hero of saves 02 and 07 at level 40 (recon). The gate is the school skill (Character::can_cast_spell /
  spell_is_usable: get_skill(spell_group_skill[group]) >= the spell's skill; max_skills only skips cooldowns), and xpto does not raise it
  enough (Rosalind armed icicle, 10, and icy sleep, 30, not freeze, 50, or blizzard, 70). A scenario that spends skill points on a school
  through the skills screen first would arm them; not written. `firewall` (harness) places wall of fire without a cast.

## No path found

- **vim_reload_bitmaps** (Inferred from the code): character_load calls it only for a character already loaded whose current mesh has a
  texture handle <= 0. Handles come only from vim_read's `bm_load` and from helpers that copy handles (vim_copy_bitmaps, vim_save /
  restore_bitmaps around reload_mesh), so it needs a texture whose bm_load failed when the character was first loaded, and then a second
  load of that character. Level releases leave the old (positive) handles. No missing character texture is known; the heavy-mesh probe
  above did not reach it (Observed). A FileTrace of the 48-level run filtered for failed texture opens would find a candidate.
- **skeleton::~skeleton** (Inferred from the code): every skeleton delete (free_skeletons, free_skeleton, unlock_skeleton_count,
  character_unload) is guarded by `!(flags & CA_IN_MEMPOOL)`, and character_create_base sets CA_IN_MEMPOOL whenever a mempool is current:
  the heroes load with their own pools, every other character inside charinfo_create_character_instance after
  set_current_mempool(charinfo_select_mempool(...)), which never returns NULL. So no game path deletes a skeleton: a difftest only.
- **gr_screenshot**: reached (Print Screen, `writer-shot-jpeg`, `writer-frame-printscreen`).
- **frametime_wait_us**: repeatable runs skip it (FixedFrameTime); the game agent's free run covers it (main_loop's own note).
