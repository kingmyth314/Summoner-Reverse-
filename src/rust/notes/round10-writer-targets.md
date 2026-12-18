# Round 10 scenario writer: targets (2026-12-18)

Written without a run (the writer never runs the game); every result below is the game agent's
(`R10\scen-queue\<name>.result`: two plain runs and one coverage run of the round's 24 units, with `GrTrace` and full-size
captures). Scenarios: `tools/repro/writer-*.txt` on the writer's branch, made by small generators in the writer's scratch folder
(`R10\writer\b*.mjs`, `lib.mjs`, which refuses a command that would run LATE). Kind: **player** = only the game's own input;
**console** = a developer console command a player could type; **harness** = a harness command does the work. For rendering all
count; the kind is stated for each.

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**.

## Results

<!-- table -->
| Scenario | Save | What it draws or reaches | Path | Result |
|---|---|---|---|---|
| writer-scene-dragon-forest | pt-08 | levelrender_fade_out_start (render_scene, never reached): summon_create calls it only for the four dragons (skill_table flag 0x10: spells 0x32-0x35), with the dragon's cutscene; then the level fades out (levelrender_fade_alpha 254 to 0, level objects drawn with alpha, then the ground culled) and back (levelrender_fade_reset) | harness | RAN 17:21; state identical, GrTrace identical, captures 1 of 9 differ; NEW levelrender_fade_out_start |
| writer-scene-dragon-jade | pt-35 | levelrender_fade_out_start (render_scene, never reached): summon_create calls it only for the four dragons (skill_table flag 0x10: spells 0x32-0x35), with the dragon's cutscene; then the level fades out (levelrender_fade_alpha 254 to 0, level objects drawn with alpha, then the ground culled) and back (levelrender_fade_reset) | harness | RAN 17:22; state identical, GrTrace identical, captures 9 identical; NEW levelrender_fade_out_start |
| writer-scene-eleh-lift-fade | pt-20 | render_scene (the floor and its vis sets change), gr2d (gr_fade_out, gr_get_fade_level, gr_fade_in), level_load (script_disable_player_input, script_enable_player_input) | player + harness | RAN 17:22; state identical, GrTrace identical, captures 9 identical; NEW script_disable_player_input, script_enable_player_input, gr_get_fade_level |
| writer-scene-golem-fight | 02 | render_scene (the fight, the numbers over the characters, the hover tint), lights and vfx_lines (walls of fire) | player + harness | RAN 17:23; state identical, GrTrace identical, captures 6 identical; NEW none |
| writer-scene-iona-lift-fade | pt-06 | render_scene, gr2d (the fade pair and gr_get_fade_level), level_load (Iona is one of the four levels with textured records; script_disable / _enable_player_input) | player + harness | RAN 17:23; state identical, GrTrace identical, captures 8 identical; NEW script_disable_player_input, script_enable_player_input, gr_get_fade_level |
| writer-scene-lab-doors | pt-11 | render_scene (level objects that move: doors opening and closing), level_load (81 door records), lights (light_create_spot 55 times at the load) | harness | RAN 17:24; state identical, GrTrace identical, captures 5 identical; NEW none |
| writer-fxs-palace-lamps | pt-05 | scene_effects (lamp_glow_add, the glows fading as the lamps leave the view), lights (28 spots), level_load (22 doors) | player | RAN 17:12; state identical, GrTrace identical, captures 1 of 8 differ; NEW none |
| writer-fxs-shadows-fire | pt-35 | scene_effects (shadows of five characters under several lights, projected lights, ground decals), lights (attached lights of the walls of fire) | harness | NOT REPEATABLE 17:13; state DIFFERS, GrTrace DIFFERS, captures 3 of 6 differ; NEW none |
| writer-fxs-shadows-fire-v2 | pt-09 | scene_effects (shadows of the party and a golem under several lights, projected lights, ground decals), lights (attached lights of the walls of fire) | harness | RAN 17:16; state identical, GrTrace identical, captures 7 identical; NEW none |
| writer-fxs-snow-luminar | 20 | scene_effects (snow: snow_start, the cells, the flakes; the party's shadows) | player | RAN 17:13; state identical, GrTrace identical, captures 1 of 6 differ; NEW none |
| writer-fxs-snow-street | pt-34 | scene_effects (snow drawn: snow_render's flakes, the grid moving with the eye), render_scene | console + harness | RAN 17:33; state identical, GrTrace identical, captures none; NEW cmd_snow_render |
| writer-load-catacombs | pt-07 | level_load (doors, vis sets), lights (a dark level; attached lights at the load), scene_effects (37 lamp glows) | player + console | RAN 17:17; state identical, GrTrace identical, captures 7 identical; NEW none |
| writer-load-hops | pt-03 | level_load | harness | RAN 17:19; state identical, GrTrace identical, captures 14 identical; NEW none |
| writer-load-wolong2 | pt-24 | level_load (s3d_read_textured_records on a plain load; 4,800 frames of writer-tour-wolong2 repeated) | player | RAN 17:18; state identical, GrTrace identical, captures 4 identical; NEW none |
| writer-lights-lab-fight | 08 | lights (spot lights at the load, the most lights_shade_point calls of any load but Pyrul's), gr3d (157,492 polygon clips at the load) | player + harness | RAN 17:15; state identical, GrTrace identical, captures 6 identical; NEW none |
| writer-lights-titus | 21 | lights (spot lights; light_create_spot beyond the load in the Titus runs) | player | RAN 17:17; state identical, GrTrace identical, captures 6 identical; NEW none |
| writer-3d-camera-close | pt-08 | gr3d (near objects cut at the screen edges with the camera zoomed right in, then turned through a full circle; the far view after zooming out) | player | RAN 17:00; state identical, GrTrace identical, captures 3 of 6 differ; NEW none |
| writer-3d-slew-walls | pt-03 | gr3d (polygons cut at the screen edge and the near plane: the camera flies through the walls), render_scene | console | RAN 17:01; state identical, GrTrace identical, captures 1 of 6 differ; NEW none |
| writer-3d-slew-walls-v2 | pt-03 | gr3d (polygons cut at the near plane and the screen edges: the camera flies through the houses), render_scene | console | RAN 17:03; state identical, GrTrace identical, captures 4 of 12 differ; NEW none |
| writer-2d-credits-fades | pt-03 | gr2d (gr_fade_out / _in of the credits, gr_font_center_x if its lines use it, the menu's and the credits' fonts) | player | RAN 17:07; state identical, GrTrace identical, captures 8 identical; NEW gr_set_alpha |
| writer-2d-help-fonts | pt-08 | gr2d (gr_font_center_x, the help screen's three fonts and full-screen pictures) | harness | RAN 16:59; state identical, GrTrace identical, captures 5 identical; NEW none |
| writer-2d-loadlist-fonts | pt-03 | gr2d (gr_font_fit_string and gr_get_font_height2, reached by nothing else in round 6's survey) | harness | RAN 16:59; state identical, GrTrace identical, captures 3 identical; NEW none |
| writer-2d-worldmap | pt-02 | gr2d (gr_bitmap_float: the location labels and the leader's marker), render_scene (the map's camera) |  | RAN 17:00; state identical, GrTrace identical, captures 7 identical; NEW none |
| writer-vfx-blizzard | pt-35 | vfx_lines (the blizzard's effect channels, a summon), scene_effects | harness | RAN 17:24; state identical, GrTrace identical, captures 6 identical; NEW none |
| writer-vfx-murod | 18 | vfx_lines (40 of its functions in round 6's survey; gr_bitmap_3d oriented quads already at the load), lights | player + harness | RAN 17:26; state identical, GrTrace identical, captures 6 identical; NEW none |
| writer-vfx-obstacle-lines | pt-35 | vfx_lines (gr_line_3d, gr_line_3d_world), gr3d (gr_clip_line), scene_effects (obstacles_debug_render) | console + harness | RAN 17:27; state identical, GrTrace identical, captures 2 of 6 differ; NEW none |
| writer-vfx-phoenix-dive | 09 | vfx_lines (trails and fire), lights | harness | RAN 17:28; state identical, GrTrace identical, captures 6 identical; NEW none |
| writer-console-3d | pt-08 | cmd_far_min, cmd_far_max, cmd_zmult, cmd_zmax (status and help forms, which change nothing) and the never-reached commands of s3d.cpp: the lightmaps off and on again | console | RAN 17:01; state identical, GrTrace identical, captures 7 of 11 differ; NEW cmd_test_meshes_on_load, cmd_load_lightmaps, cmd_p3d_files, ccmd_lmap_reset_handler, lmap_reset_all, ccmd_lmap_off_handler, lmap_off_all, cmd_far_min, cmd_far_max, cmd_zmult, cmd_zmax |
| writer-console-frame | pt-08 | the never-reached commands of the frame unit | console | RAN 17:02; state identical, GrTrace identical, captures 5 of 6 differ; NEW cmd_show_framerate, cmd_show_hud_info, cmd_targa, cmd_net_stats, cmd_gr_info |
| writer-console-scene | pt-03 | the never-reached console commands of render_scene | console | RAN 17:03; state identical, GrTrace identical, captures 10 of 12 differ; NEW cmd_lod_dist, cmd_main_lod_dist, cmd_render_level, cmd_render_characters, cmd_render_effects, cmd_set_fog, cmd_Cull_ground, cmd_Cull_ground_too |
| writer-console-snow | pt-33 | cmd_snow, cmd_snow_render, cmd_obstacle_height_offset, the fog commands of gr.cpp and cmd_gr_show_stats | console | RAN 17:04; state identical, GrTrace identical, captures 11 identical; NEW cmd_obstacle_height_offset, cmd_snow, cmd_snow_render, cmd_level_fog, cmd_alpha_fog, cmd_gr_show_stats, cmd_antialiasing, cmd_use_buffered_alpha_polys |
| writer-frame-printscreen | pt-08 | screenshot_save, screenshot_debug_hook (level_load's frame unit), gr_screenshot (gr2d), gr_read_backbuffer, the Targa writer; cmd_targa | player + console | RAN 17:11; state identical, GrTrace identical, captures 3 of 3 differ; NEW screenshot_debug_hook, screenshot_save, cmd_targa, gr_screenshot |
| writer-debug-flags | pt-08 | frame_sleep_when_inactive and pf_debug_search_step (scene_effects), behind two debug variables no code of the game writes: gameplay_no_render_60a630 = 1 (state_game_frame then sleeps 10 ms a frame and draws nothing) and pf_debug_mode = 7 (pf_graph_search calls an empty hook per step) | harness | RAN 17:10; state identical, GrTrace identical, captures 2 of 2 differ; NEW frame_sleep_when_inactive, pf_debug_search_step |
| writer-files-saveload-screens | pt-03 | the Save and Load screens | player | RAN 17:15; state identical, GrTrace identical, captures 6 of 9 differ; NEW none |
<!-- /table -->

## Notes on the results (Observed, 2026-12-18, unless tagged)

- **Captures:** the results marked "differ" ran before the helper's clock fix (f95c5180) and font atlas fix (4d8f97b4), or on the
  plain build, whose atlas is not cleared. Compare captures settled against `--rust`, from 4d8f97b4 on.
- **writer-fxs-shadows-fire (v1) did not repeat on plain:** one of three runs differs from frame 736, in the AI part only; at the next
  dump a hostile Lich's path state differs. Two runs of the settled build are identical, so a never-written read that the settled build
  already sets is the likely cause (Inferred). Use v2 (act 2, no hostile AI) for the lane.
- **writer-vfx-phoenix-dive:** two plain runs are identical, but the coverage build differs from frame 3 (one mesh record) and
  the state from frame 4, as 09-phoenix-rider did in round 9. Use writer-vfx-murod, -blizzard and -obstacle-lines for the lane.
- **writer-load-catacombs:** the coverage build's GrTrace has one frame that differs from plain (1,381); the state trace does not. Cause Unknown.
- **writer-2d-worldmap:** the coverage build's GrTrace differs from plain from frame 2 (tmapper): probably `gr_bitmap_float`'s unset z,
  which SETTLE_UNINIT sets (Inferred). Compare settled against `--rust`.
- **writer-fxs-snow-luminar, writer-console-snow:** the party stands indoors, so the snow runs but no flake is in view in the captures.
- **writer-files-saveload-screens:** version 3 was run without the folder setup it needed and overwrote three old test saves in one test
  folder (two were restored by the game agent; the third had no copy). Version 4 writes repro.sav only, with or without the setup.
- **Print Screen:** only the Targa branch runs. The test window is 1,440 lines high and a JPEG above 1,024 lines is bug C290, so
  `jpeg_write_file` (round 11) needs a smaller window.

## Never reached, and why no scenario reaches them (2026-12-18)

The game agent's `R10\reach-update.md`: none of the 131 functions is reached by any older scenario (Observed).

- **`s3d_read_color_record`:** its count (`num_color_records`) is 0 in every v65554 level file (Observed: the headers of all
  `.s3d` files of levele / levelm / levelt.vpp, read on 2026-12-18 with `s3d_read_header`'s field order). The few older files
  (v65551-65552: E3-Ionaext02, endgame, nohand, PCMS-*) have another header layout and are no levels of the game (Inferred).
- **`char_fog_set`:** the four level tables that name `+CharFog:` have the line commented out (Observed: Lenele1aa, Lenele1ab,
  lenele1d, Liangshan.tbl). **`fog_set_level_default`, `fog_restore_level_default`:** no level table holds `+Fog Near:` or
  `+Fog Far:` (Observed, the extracted tables).
- **`levelrender_get_flag_22fb6f7`:** behind `fog_text_timer` in `game_render_frame`, which nothing starts: its only
  `SetTimeout` is inside the test that needs it running (Observed in the code).
- **`gr_poly_split_sections_draw` and the four functions under it:** they need a texture larger than the driver's largest
  (`gr_screen.max_bitmap_w`, `gr_poly_set_texture`; Observed in the code); no game texture is (Inferred). So unnamed_poly_split
  does have a caller in the source, `gr_poly_draw`'s `gr_poly_multitexture` branch, against the plan's note.
- **`lamp_glow_set`:** needs an effect mesh that is both shown (vis_flags 0x600) and a lamp glow (flag 0x40) and passes
  `levelrender_add_effect_entry`; Unknown which effect, if any, is.
- **`light_sample_projected_bitmap`:** needs a spot light with a texture (`s3d_light.texture` not -1) that lights a point; not
  called in the 48-level run or any scenario (Observed, round 6's survey), so probably no level has one (Inferred).
- **`gr_env_map_uv`:** needs an effect mesh whose material has its own bitmap, drawn with per-vertex light; Unknown which
  effect, if any, has one.
- **`gr_get_video_memory_mb`:** only when `summoner.cfg` is missing or short; the test folders' file is not to be touched.
- **`gr_set_alpha_test`:** after the window was in the background (the repeatable mode counts it as in front), or with
  `gr_byte_25d921d`, which only the Direct3D code sets.
- **`gr_deactivate`:** only from the fatal error box. **`gr_get_aspect`:** only from `gr_opengl_setup_view`, itself never reached.
- **No caller in the source** (reach-r6.md's reason): the light getters and setters, the `bbox_*` helpers, `gr_circle` and the
  other unused entry points: not looked at again here, except that `bbox_transform`, `gr_cull_bounding_box_transformed`,
  `polygon_clip_2d`, `lights_calc_point_specular_color`, `lights_get_selected_info` and `attached_light_create_b`, listed there
  with "callers only in code not measured", have only their prototypes as references: they have no caller either (Observed, a
  grep over `src/decomp` and the Rust crate).
