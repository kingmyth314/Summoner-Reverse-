# Round 9 scenario writer: targets (2026-12-17)

**Not in tools/repro** (kept in the round folder, `R9\writer\retired\`, for the record): the runs that opened no
screen or did not repeat: writer-assess-skill, -skill-v2, -party, -wolong, -enemy, -enemy-v2, writer-recon-assess-f07
(recon), writer-saveload-playmenu-v2 (epoch 2 not repeatable). writer-automap-level (v1) is on the game agent's branch
with two LATE lines; v3 is the same input without them.

Written without a run (the writer never runs the game); every result below is the game agent's
(`R9\scen-queue\<name>.result`: two plain runs and one coverage run of the round's 15 units each). Scenarios:
`tools/repro/writer-*.txt` on the writer's branch; most are made by small generators in the writer's scratch folder
(`R9\writer\mk-*.mjs`, `gen.mjs`), so their frame numbers are regular. Kind: **player** = only the game's own input
(keys, clicks, the wheel as a window message; `info`, `capture`, `party`, `dlg`, `flag` only read); **harness** = a
developer console binding or a harness command does the work. Only player paths count for a screen's acceptance.
"NEW" = functions of the round's units never reached in reach-r6.md or round 8's reach update.

## How the positions were found (Inferred unless a run is named)

- As round 8: capture pixel `cx = 160 + 0.9375 gx`, `cy = 0.9375 gy` from the **1024 column** of each unit's button
  table, 10-15 game pixels inside a corner; slider knobs at their computed centre (slider x + value x width).
- **The registry:** no options path writes it. The only `os_registry_write*` calls in the source are at start-up
  (summoner.cpp: Version, InstallPath) and in multiplayer character select (new_charselect.cpp); options_apply_and_save
  writes summoner.cfg only (summoner_cfg_save), and gr_set_gamma writes nothing (Inferred from a grep, 2026-12-17). The
  game agent's md5 of summonerfix.ini is taken after repro-run restores it, so it shows nothing about a registry write.
- The options values both test folders start from were read from their `summoner.cfg` (64 bytes, identical in both,
  Observed 2026-12-17): effects 0.5, music 0.5, EAX 1, invert 0, combat 0, solo 0, dialogue camera 0, details 2 / 2,
  texture 2, lightmaps_off 1, cfg_21 1, detail_24 2, fog 0, antialias 0, gamma 1.0, cfg_34 1, camera 1.0, cfg_3c 1.
  The scenarios put every value back before Cancel / Accept; knobs are released where `options_drag_sliders`'
  rounding to 0.1 gives the start value back. The game agent's md5 of summoner.cfg and summonerfix.ini before and
  after every run: unchanged (Observed, every run below).
- The save list sorts newest first (`file_find_files` flag 2) and draws only the SELECTED row's file time and date
  (`saveload_draw_info`; the "<New Savegame>" row's is time()): `tools/savetest-setup.mjs setup|setup-future|restore
  <folder>` (also in `R9\writer\`) gives both slots the same `savetest\` (the folder's saves moved aside; w01..w10.sav =
  testsaves/01..10 with fixed times 2026-12-01 12:01..12:10; repro.sav, copied in by repro-run, is the newest). The
  game agent ran it around every save/load run (Observed). `setup-future` dates the w files 2030-01-01, newer than any
  run, so the -v2 scenarios select only fixed-time rows and need no fixed clock (Inferred).
- Frame mode holds a key for N frames (`postkey K N`), not N ms (modern/agent.cpp `frame_expand`).
- Only Rosalind has Assess in any test save (savinfo --json, skill 0x13: 20-100 by save, every other member 0), and
  `Character::get_skill` is the skill x 0.01: the screen opens only for a target whose level x 0.04 is below that.

## One player-path scenario per screen

| Scenario | Save | What it reaches | Path | Result |
|---|---|---|---|---|
| writer-saveload-playmenu | pt-03 | Save from the play menu: mode arrows, list arrows, wheel, thumb drag, row 1, description typed, Delete then Esc on the question, Save over repro.sav (Yes); Load from the play menu: Cancel, the X, F3 + Esc, a double click that loads (epoch 2) | player (savetest setup) | RAN 22:32; state trace repeatable (5,511 frames, 2 epochs), FileTrace: 1 file written, 3 thumbnail bytes differ between plain runs (not compared); NEW 35 of new_saveload incl. try_save, save_to_slot, confirm_overwrite(_cb), drag_scrollbar, scroll_up/down, page_up/down, load_selected |
| writer-saveload-mainmenu | pt-03 | Esc, Quit, Yes; Continue Game: list arrows, wheel, thumb, rows, Delete then No; Cancel; L; the X; Continue, row 0, Load (epoch 2) | player (savetest setup) | RAN 22:31; state trace repeatable (2 epochs); screen and GrTrace draws differ from frame 429: the auto-selected row 0 was repro.sav, whose file time is the run's start (repro-run), so its drawn time differs; NEW 31 incl. saveload_delete_save |
| writer-saveload-mainmenu-v2 | pt-03 | v1's input frame for frame, with `setup-future`: every selected row a w file; the Load loads w10.sav (10-ikaemos) | player (setup-future) | RAN 23:18; state and screen traces identical in both epochs (the drawn times now fixed); GrTrace identical in epoch 1, differs in epoch 2 from frame 2 ("kind level": the loaded level's rendering) |
| writer-saveload-playmenu-v2 | pt-03 | v1's input with `setup-future`: the Save overwrites w10.sav, the double click loads w09.sav (09-phoenix-rider) | player (setup-future) | NOT REPEATABLE 23:19: epoch 1 identical (state, screen, file traces), epoch 2 (the phoenix-rider save) differs from its frame 5 |
| writer-saveload-playmenu-v3 | pt-03 | v2's input with `setup-future3` (w09 / w10 = pt-03 copies, so the load is pt-03's level, which repeated in v1) | player (setup-future3) | RAN 23:22: state, screen and file traces identical in both epochs (FileTrace: 3 thumbnail bytes of the written w10.sav differ, not compared); GrTrace identical in epoch 1, differs in epoch 2 from frame 2 ("kind level", as mainmenu-v2) |
| writer-options-playmenu | 01 | Esc, Options: the four knobs dragged and back, every box clicked and put back, Cancel; Options, invert / dialogue camera and back, Accept; Options, Esc | player | RAN 22:31, repeatable (4,200), cfg unchanged; NEW 35 of 36 (all but options_load_bitmaps) |
| writer-options-mainmenu | 01 | Esc, Quit, Yes; Options: two knobs, invert, model detail, Accept; F2, dialogue camera, Cancel; Options, camera speed, Cancel | player | RAN 22:30, repeatable (1,890), cfg unchanged; NEW 34 |
| writer-automap-level | pt-08 | M, right drags (scroll), layer arrows, recenter, Ctrl+click label typed (Backspace), marker, Delete, a second label closed by Esc; the map's keys C I R S; the HUD's Map button, the close, Esc | player (`#ini KeyBindings S=S`) | RAN 22:29, repeatable; 26/34 new_automap; two LATE lines (a generator slip: commands after a click in one step), fixed in v2 |
| writer-automap-level-v3 | pt-08 | v1's input with no LATE line (the right drags and the map's keys C I R S are only in v1 / v3) | player | RAN 23:01, repeatable, no LATE line |
| writer-automap-label-click | pt-08 | a left click while typing a label (released on its box, and away from it), Delete | player | RAN 23:00, repeatable; automap_label_box_hover (15) |
| writer-automap-level-v2 | pt-08 | the label's box (mode 5 -> typing again), marker, Delete, a press on no marker | player | RAN 22:34, repeatable; NEW incl. automap_label_box_hover |
| writer-automap-layers-palace, -catacombs | pt-05 / pt-07 | the layer arrows, recenter | player | RAN 22:33, repeatable; the palace has layers: automap_layer_down (2), automap_layer_up (3); the catacombs' map one layer |
| writer-automap-worldmap | pt-02 | the world map: L twice, the camera a full circle in four turns, L, back, L; M on the world map | player | RAN 22:29, repeatable; worldmap_center_label and the marker functions; the world map has an automap screen (16 new_automap functions) |
| writer-journal-shop (note) | spots/shop | the journal is EMPTY on this save (Observed in every capture js-*; pt-08, which it was placed from, shows five quests in j-a): its row clicks selected nothing; rows are covered by round 8's writer-r9-journal-automap on pt-08 | | reported to the lead 23:42 |
| writer-journal-shop | spots/shop | the shop opened by the player (shop-walkup's first 1,125 frames), Q: rows, the wheel over both lists and the description, the description arrows, the top-left arrow (the shop), Q, B, Q, R, Esc, Q, I, Esc, Q, B, Q | player | RAN 22:30, repeatable; NEW journal_list_page_up / _down, journal_desc_page_up / _down, journal_goto_shop_or_status |
| writer-assess-skill (v1) | 13 | Rosalind (F7), Skills roll-out, Examination tab, Assess, a party portrait as target | player | RAN 22:29, repeatable; no screen: a portrait click is no Assess target (Joseph's tooltip; the second selected Flece). Observed in captures as-a .. as-h |
| writer-assess-skill-v2 | 13 | the same, Azha clicked at frame 480 where v1's capture shows him | player | RAN 22:33, repeatable; no screen: the click hit Azha (tinted), Rosalind walked toward him: 0.6 does not beat his level x 0.04 (Inferred from new_spell.cpp / living_entity.cpp) |
| writer-assess-party | pt-35 | Assess on party portraits | player | RAN 22:59, repeatable; no screen: F6 did not select Rosalind (the save's HUD holds two members, Rosalind first: F5), and Assess is +Offensive in spells.tbl (Observed in extracted/tables/spells.tbl), so no party member is a valid target anyway |
| writer-assess-wolong | pt-21 | Assess on the Wolong villager | player | RAN 23:00, repeatable; no screen: the current member was Flece (her roll-out showed Appraise; its release opened the inventory), and a villager is no enemy |
| writer-recon-assess-f07 | 07 | recon: F7 (Rosalind), the Examination tab, Assess armed; captures every 150 frames | player (recon) | RAN 23:16, repeatable; Observed: Rosalind current, Assess 4, the cursor armed at frame 1,140 |
| writer-assess-enemy | 07 | the recon's first 1,140 frames, then Assess on the creature at the bottom of the view | player | RAN 23:20, repeatable; no screen: that creature is no enemy; the brown one the party then fought (fire effects) is the salamanka (Observed in as7-*) |
| writer-assess-enemy-v2 | 07 | the same, the click at frame 1,200 on the brown creature (785, 212 in ra7-armed) | player | RAN 23:32, repeatable; no screen: the cursor stayed armed (the click hit its shoulder; it had moved to 815, 265; Observed in as7-c) |
| writer-assess-enemy-v3 | 07 | v2 plus two clicks while the cursor is still armed: the brown creature's body (815, 270) at frame 1,262, a small yellow figure behind it (752, 200) at 1,280; then the arrows (one held 50 frames), the wheel, the track, the close button; a second Assess, Esc | player | RAN 23:35, repeatable (state, screen, GrTrace); **the screen opened**: new_assess 17/18 incl. assess_init, assess_format_info, the scroll arrows, assess_page_up / _down, assess_drag_scrollbar. Observed in its captures: the click at frame 1,262 (as7-c2) opened it on an "Iron Golem" (the assess text: level 1, 12 lines with its resistances, so the scroll arrows act); the brown creature is that golem, not the salamanka. Its close button closed it; the second try opened nothing, so the screen's Esc was not exercised |
| writer-tutorial-newgame | pt-01 | Esc, Quit, Yes, Start New Game; the intro cutscenes; the basic-controls hint: Space, a click on the box, Esc | player | RAN 23:34, repeatable (13,520 frames; script events identical); new_tutorial 12/15 incl. tutorial_show, tutorial_close, tutorial_layout, tutorial_ok_hit_test |
| writer-credits-mainmenu | pt-03 | the credits from the main menu for 3,000 frames, Esc (the fade, geeks.bik, back), a second visit closed after 120 frames | player | RAN 23:22, repeatable in the state, screen and GrTrace (5,180 frames); nothing new beyond round 8's help-credits |
| writer-r9-help-credits (round 8) | pt-03 | the credits from the main menu, Esc after 600 frames | player | RAN in round 8 (repeatable); round 9's units not measured there |

## Sound

| Scenario | Save | What it reaches | Path | Result |
|---|---|---|---|---|
| writer-sound-masad-ds | 01 | walk-masad (level music, ambient, the boss intro, the fight, the music after) with SoundTrace and DsTrace, [Sound] DirectSound | player | RAN 22:33; SoundTrace identical in both plain runs and coverage (212,402 calls) |
| writer-sound-masad-eax | 01 | the same with `#ini Sound Soundcard=EAX` | player (a setting) | RAN 22:35; SoundTrace identical (212,402); NEW ds_eax_init, ds_get_eax_property_set, ds3d_init. ds3d_init(true) needs the EAX property set and returns -1 without it, so DirectSound3D stays off (below) |
| writer-sound-masad-eax-v2 | 01 | v1's input again, for the device log | player (a setting) | RAN 23:44; state trace and SoundTrace identical (212,402); DsTrace of two plain runs differs at frame 906, "class answer" (a device answer: dsb.get_status), 8,892 against 8,897 calls |
| writer-sound-masad-nosound | 01 | the same with `Soundcard=No Sound` | player (a setting) | RAN 22:35; SoundTrace identical (10,383 calls) |
| writer-sound-menu-music-loop | 01 | the main menu's looping Title music for 300 s of wall time (FixedFramePace=1): the stream's end | player | RAN 22:51, repeatable (state trace, SoundTrace 24,338 calls); NEW snd_stream_rewind (3), snd_stream_fill_silence (3) |
| writer-sound-options-volume | 01 | writer-options-playmenu with SoundTrace / DsTrace: the effects and music knobs while music plays, Cancel, Accept | player | RAN 23:32; SoundTrace identical (29,068 calls), DsTrace identical (26,138 game-thread calls) |
| writer-sound-dialogue-azha | 13 | writer-dialogue-azha with SoundTrace / DsTrace: a conversation's lines | player | RAN 23:21; SoundTrace identical (38,048 calls), DsTrace identical (18,184 game-thread calls, 209 data blocks) |
| writer-sound-level-change | pt-03 | writer-saveload-mainmenu-v2 with SoundTrace / DsTrace: the level music, the Title music, the music of the loaded level | player (setup-future) | RAN 23:23; SoundTrace identical (63,341 calls); its DsTrace numbers equal writer-sound-dialogue-azha's (18,184 calls, 209 blocks): possibly a stale log, reported to the game agent |

## Reach (the game agent's results, collected 23:44)

The NEW lines of the writer's .result files name 136 unit:function pairs; 44 of the 111 functions that
`R9\reach-update.md` (interim, 22:54) still lists as reached by no older scenario are among them. The 67 left are
the ones under "Never reached" below (EAX / DirectSound3D, PCM sounds, functions with no caller, the script editor,
multiplayer login, journal scrolling, credits_mouse_in_panel, save_map_labels) and state 7 (writer-states-credits-
debughelp, its result pending at 23:44: its log shows state 7 entered, a key did not leave it, state 9 entered and
left by Esc).

## Harness scenarios (class (a) with a note)

| Scenario | Save | What it reaches | Result |
|---|---|---|---|
| writer-states-credits-debughelp | pt-03 | `calli 401020 7` (state 7: the debug help text, a key back) and `calli 401020 9` (state 9: the credits state, Esc) | queued 22:37 |
| writer-console-r9 | pt-08 | [ConsoleKeys] map_grid, map_mask, show_coordinates (map open), reset_map_labels, Ignore_tutorial (each twice; true / false forms) | RAN 22:34, repeatable; NEW cmd_map_mask, cmd_map_grid, cmd_show_coordinates, cmd_reset_map_labels, automap_labels_reset_default, cmd_Ignore_tutorial |

## The input save_check-load needs

`R9\writer\save-check-pair.sh EXE_A EXE_B OUTDIR` (a recipe, not run by the writer; run it inside one game slot from the
checkout): for each writer build W it plays `save_check-saves.txt` with the file trace, extracts the frame-1,400 save
(`tools/file-trace-diff.mjs <trace>.files.txt --extract 2 x-W.sav`), loads it in both builds with
`save_check-load.txt` (file trace on), and compares the two loaders' state traces and saves, and the writers' saves.

## A correction (2026-12-17, 23:31)

The times in the VERSION lines of writer-saveload-mainmenu-v2 / -playmenu-v2 ("22:50"), -playmenu-v3 ("23:25") and
writer-assess-enemy-v2 ("23:30") were written ahead of the clock; the files were written at 22:47, 23:20 and 23:23
(their modification times in the queue). The headers are left as the game agent ran and copied them.

## Never reached, and why no scenario reaches them (Inferred from the source, 2026-12-17)

- **Assess on a party member or a villager:** Assess is +Offensive (spells.tbl), so world_mouse_hover_target accepts
  only an enemy (writer-assess-party, -wolong).
- **DirectSound3D and EAX:** `ds_init` calls `ds3d_init(true)` whenever 3D is asked for (the `-directsound3d` command
  line or Soundcard=EAX), and with `eax` true it needs the EAX reverb property set first; the 64-bit
  `EAXDirectSoundCreate` is plain DirectSound (src/link/x64_stubs.c), so there is none (Observed in
  writer-sound-masad-eax: ds3d_init ran, nothing after it). So `ds3d_init_listener`, `ds_get_primary_buffer`,
  `ds_play_3d`, `ds_get_3d_interface`, `eax_init`, `eax_buffer_init` and the rest of EAX stay class (b): no EAX device.
- **`ds3d_update_buffer`, the emitters' segment and doppler code:** the branch that calls `ds3d_update_buffer` is
  behind `sound_emitter_stub_false() == true` (always false); `sound_emitter_calc_volume` / `_calc_pan` need the
  SEGMENT flag, set only by `sound_emitter_create_segment`, which has no caller; `sound_emitter_update_frequency` runs
  only for a non-zero velocity, and every caller outside the script editor passes zero (`level_ambient_sounds_frame`)
  or NULL (fx).
- **`snd_stream_fill_pcm`, `ds_create_buffer`, `ds_fill_buffer`:** PCM streams and PCM one-shots; every sound the
  scenarios load is ADPCM (Inferred from their never being reached in round 6's 200 runs); which files, if any, are
  PCM is Unknown (the packfiles were not read).
- **The Assess screen with three or more extra resistances** (the automap / side_screens porters' request, for the
  text past 9 lines): which enemies have them is Unknown; the Fire Salamanka's text length is in writer-assess-enemy's captures.
- **A permanent (table) map label** to click: none is revealed on the dock, the palace or the catacombs maps (Observed
  in the captures aml-a, aly-a).
- **`cmd_save_map_labels`, `automap_labels_save`:** they rewrite automap_labels.tbl in the test folder: not sent.
- **`state7_*`, `state_debug_help_enter`:** game state 7, entered only through the state table (no
  `gameseq_set_state(7)` in the source); writer-states-credits-debughelp enters it with the harness. *Correction
  (23:37):* an earlier version of this line said the same of state 9; it is wrong: `goto_credits`
  (level_script_templeint2.cpp, called by the main menu's Credits) is `gameseq_set_state(9)`, and the game agent's
  reach update shows state_credits_enter / _frame reached by writer-r9-help-credits.
- **`credits_mouse_in_panel`:** the credits screen (21) is current only in state 9, and every caller of
  `interface_mouse_over_panel` is gameplay or world-pick code that runs in state 4 (gameplay.cpp, gametarget.cpp,
  unnamed_input_0x4343a0.cpp), so a mouse move over the credits calls nothing (Inferred from a source scan).
- **Journal description scrolling** (`journal_desc_scroll_*`, the description thumb): the arrows act above 10 lines
  (the stage's wrapped lines plus 2). A line holds about 56 characters at 1024 (Observed in round 9's capture j-b: "Rosalind
  believes the Khosani might know where the Ring"), so only the longest stages (441 and 414 characters, Durgan's Lucky
  Charm; 400 and 398, Pursued by Death; extracted/tables/events.tbl) can reach 10-11 lines: borderline, and no test
  save holds those quests (savinfo over all 66). Needs a made save. The list scrolling needs more than 10 active quests in one list: no test
  save has more than 5 (a save made for it, for example with tools/testsaves/sidequests.mjs, could).
