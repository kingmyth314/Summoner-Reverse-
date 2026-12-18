# Round 10 scenario writer: targets (2026-12-18)

Written without a run (the writer never runs the game); every result below is the game agent's
(`R10\scen-queue\<name>.result`: two plain runs and one coverage run of the round's 24 units, with `GrTrace` and full-size
captures). Scenarios: `tools/repro/writer-*.txt` on the writer's branch, made by small generators in the writer's scratch folder
(`R10\writer\b*.mjs`, `lib.mjs`, which refuses a command that would run LATE). Kind: **player** = only the game's own input;
**console** = a developer console command a player could type; **harness** = a harness command does the work. For rendering all
count; the kind is stated for each.

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**.

## Results

RESULTS_TABLE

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
