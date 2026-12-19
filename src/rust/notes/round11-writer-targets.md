# Round 11 scenario writer: targets (2026-12-19)

Written without a run (the writer never runs the game); every result below is the game agent's
(`R11\scen-queue\<name>.result`: two settled runs and one coverage run in one folder). Scenarios: `tools/repro/writer-*.txt`, made by
small generators in the writer's scratch folder (`R11\writer\a*.mjs`, `lib.mjs`, which reports a command that would run LATE).
Path: **player** = the game's own input does it; **console** = a developer console command; **harness** = a harness command does the work.

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**.

## Results

<!-- table -->
| Scenario | Save | What it draws or reaches | Path | Result |
|---|---|---|---|---|
| writer-harm-damage-all | 13 | char_harm | harness | no result yet |
| writer-harm-death-revive | 13 | char_harm | harness | no result yet |
| writer-harm-dragons-enemies | 13 | char_harm (the dragons' spells 0x68 to 0x6b on monsters and on the party: damage, resurrection, statuses, blessings) | harness | no result yet |
| writer-harm-items-enemies | 07 | char_harm, char_records | harness | no result yet |
| writer-harm-joseph-dies | 13 | char_harm, char_records | harness | no result yet |
| writer-harm-monsters-fight | 13 | char_harm (monsters' specials on the heroes, regeneration and death in a real fight), char_motion (a crowd that pushes, flinches, footsteps), char_records (experience from a kill) | harness | no result yet |
| writer-harm-party-casts | 13 | char_harm (can_cast_spell, perform_spell_cast, the recovery times), char_motion (the props' fade during a cast, get_move_fade_alpha) | harness | no result yet |
| writer-harm-portrait-casts | 13 | char_harm, char_motion | harness | no result yet |
| writer-harm-regen-potions | 13 | char_harm | harness | no result yet |
| writer-harm-status-all | 13 | char_harm | harness | no result yet |
| writer-harm-summon-abilities-a | 13 | char_harm (get_hit_by_spell with source types 1 and 2: special and reflex abilities) | harness | no result yet |
| writer-harm-summon-abilities-b | 13 | char_harm (source types 1 and 2) | harness | no result yet |
| writer-harm-worn-effects | 02 | char_harm (status_effect_add_from_item, refresh_item_status_effects, the statuses held by an item), char_records | harness | no result yet |
| writer-motion-dock | pt-08 | char_motion | harness | no result yet |
| writer-motion-palace | pt-09 | char_motion | harness | no result yet |
| writer-motion-sewer | pt-04 | char_motion | harness | no result yet |
| writer-motion-snow | pt-33 | char_motion | harness | no result yet |
| writer-motion-stairs-iona | pt-06 | char_motion | harness | no result yet |
| writer-records-armour-models | pt-35 | char_records (apply_hero_model, set_underwear_textures, hero_model_prefix), bitmaps (textures replaced at run time) | player | no result yet |
| writer-records-levelup | 13 | char_records | console + harness | no result yet |
| writer-records-loot-golems | 07 | char_records | harness | no result yet |
| writer-records-loot-named | 13 | char_records | harness | no result yet |
| writer-records-save-effects | 13 | char_records (save_state, load_state), char_harm | harness | no result yet |
| writer-records-summon-dismiss | 13 | char_records (create, deinit), char_harm (summon_return_lent_max_hp, cmd_kill_summon) | harness | no result yet |
| writer-wave-iona | pt-06 | levelrender (levelrender_wave_lobj) | harness | no result yet |
| writer-wave-iona-vulkan | pt-06 | levelrender (levelrender_wave_lobj), under Vulkan | harness | no result yet |
| writer-wave-wolong2-vulkan | pt-24 | levelrender, gl_backend's callers under Vulkan | harness | no result yet |
| writer-lights-fire | pt-09 | levelrender (many point lights on level geometry), gl_backend | harness | no result yet |
| writer-lights-fire-vulkan | pt-09 | levelrender (many point lights on level geometry: levelrender_sum_point_lights, levelrender_face_vertex_colors) under Vulkan; seven walls of fire and a blackfire elemental in a hall with lamps | harness | no result yet |
| writer-tint-door-hover | pt-11 | levelrender, gl_backend (the hover tint on a level object), render_scene | player | no result yet |
| writer-tint-palace | pt-09 | levelrender (the tint branches of the level's draw lists), gl_backend (gr_opengl_apply_tint) | harness | no result yet |
| writer-tint-palace-vulkan | pt-09 | levelrender (the tint branches of the level's draw lists), gl_backend (gr_opengl_apply_tint), under Vulkan | harness | no result yet |
| writer-tex-formats | pt-08 | gl_backend (every pixel converter), bitmaps (bm_set_reduced, bm_set_reduce_textures, total sizes) | console + harness | no result yet |
| writer-tex-unpacked-load | pt-06 | gl_backend, bitmaps | console + harness | no result yet |
| writer-shot-jpeg | pt-08 | bitmaps (jpeg_write_file) | player + console | no result yet |
<!-- /table -->

## How the character scenarios reach their functions

- **Any spell on any character (Observed in the code):** `callt 48cab0 SPELL CASTER TARGET MS 0 0` calls `fx_create_spell_effect_at`, whose
  arguments are all integers (handles, not pointers). Its effect runs `get_hit_by_spell` on the target when MS is over, with source type 0.
  It needs a spell with a hit effect, and not a missile (those need a position). `spellhit` and `callt` with a Character
  pointer are not used: the address may differ between builds. Handles come from round 10's traces of the same save.
- **Items:** `callt 46b980 TYPE COUNT -1 1` is `party_inventory_add_type` with all four arguments set. `callstr 46bb00` passes only three of
  four, so its `sort` argument is whatever the register holds (Observed in the code).
- **`npckill` gives no experience:** its damage has no source, so `hit_by_party` is 0 (Observed in the code). Kills that must give
  experience use an item's spell or the party's own fight.
- **The screen tint** has a player path: the level object under the cursor is tinted (`hover_tint_char`, render_scene).
- **The joins** (Joseph in Eleh, Rosalind in Wolong, Jekhar in Wolong2): the level script's frame waits for one flag that the conversation's
  last topic sets; the scenarios poke it (`ls_eleh_join_joseph` 0x257e9ef, `ls_wolong_place_pending` 0x257ed7c, `ls_wolong2_alert_pending`
  0x257e9f4), so the join is the game's own code and the conversation is skipped (Observed in the code).
- **The crash of summon 47** (the jade golem) is not save 04's alone: `writer-harm-summon-abilities-a` version 1 ended in two settled runs and
  the coverage run on the frame of that summon on save 13, after three other summons had worked (Observed, 2026-12-19). Cause Unknown.
  Version 2 leaves it out; do not use summon 47 in a scenario.

## What the first runs corrected (Observed, 2026-12-19, traces and captures)

- **Save 13's leader is Flece, not Joseph.** Experience from the console goes to the current character, so `writer-records-levelup` gave the rings
  nothing; version 2 presses F5 first.
- **pt-35:** F5 is Rosalind, F6 is Jekhar. `writer-records-armour-models` undressed the wrong hero for most of its run; version 2 uses F6.
- **`max_skills` does not raise a hero's skill levels:** a spell above them is refused, and the click on a portrait then selects that member.
  `writer-harm-portrait-casts-v2` raises Rosalind with `xpto` first.
- **pt-08:** the party stands at the bridge's railing; walking up the first view goes nowhere. The way is to the right.
- **`change_texture_res` uploads only textures with mipmaps again** (`bm_set_reduced` skips the others), so the packed converters for 4444 and 1555 need
  the flag set before a level is loaded (`writer-tex-packed-load`).
- **The harness's `summon` uses the current character as the caster,** so in save 13 Flece, not Joseph, paid for each summon: `summon_create` takes the
  skill's share of the caster's max HP and caps the HP (Observed in spells.cpp and in the traces). `summon_return_lent_max_hp` gives it back to Joseph only.

## No path found, with the reason

- **`spell_apply_hit_effects`** (char_harm): every caller is behind the multiplayer flag (`game_flags & 2`; Observed in `spells.cpp` and the fx unit).
- **`gl_convert_888_to_rgba8888_scaled`, `gl_convert_1555_to_rgba8888_scaled`:** no caller in the source (reach-r6.md).
- **`gr_opengl_get_texture_scale`, `_set_flag_5ad7e8`, `_set_flag_2f13318`, `_set_scale_2f13360`, `_invalidate_mode`, `_setup_view`,
  `bm_load_animation`, `bm_get_total_size`, `bm_is_missing_placeholder`, `pcx_write`:** only their definitions were found in `game`, `vsdk`,
  `modern` and `experimental` (Observed, a grep of the `.cpp` files; a use through a macro or a header is not excluded).
- **The MPEG-2 and PCX readers:** they need such a file in the archives; the game ships none (Inferred, the plan says so).
