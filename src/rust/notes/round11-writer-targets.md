# Round 11 scenario writer: targets (2026-12-19)

Written without a run (the writer never runs the game); every result below is the game agent's
(`R11\scen-queue\<name>.result`: two settled runs and one coverage run in one folder). Scenarios: `tools/repro/writer-*.txt`, made by
small generators in the writer's scratch folder (`R11\writer\a*.mjs`, `lib.mjs`, which reports a command that would run LATE).
Path: **player** = the game's own input does it; **console** = a developer console command; **harness** = a harness command does the work.

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**.

## Results

<!-- table -->
| Scenario | Save | What it reaches | Path | Result |
|---|---|---|---|---|
| writer-harm-console | 13 | char_harm, char_records: the unit's console commands in every form (the two toggles twice, so each ends as it began) | console + harness | RAN; state identical, captures none |
| writer-harm-console-health | 07 | char_harm (cmd_health, kill) | player + console | RAN; state identical, captures identical |
| writer-harm-damage-all | 13 | char_harm | harness | RAN; state identical, captures identical |
| writer-harm-dark-void | 13 | char_harm | harness | RAN; state identical, captures none |
| writer-harm-death-revive | 13 | char_harm | harness | RAN; state identical, captures identical |
| writer-harm-dragons-enemies | 13 | char_harm (the dragons' spells 0x68 to 0x6b on monsters and on the party: damage, resurrection, statuses, blessings) | harness | RAN; state identical, captures identical |
| writer-harm-ice-coffin | 13 | char_harm | harness | RAN; state identical, captures identical |
| writer-harm-ice-coffin-save | 13 | char_harm (status_set_8, status_set_1c), char_records (load_state's coffin branch) | harness | RAN; state identical, captures identical |
| writer-harm-items-enemies | 07 | char_harm, char_records | harness | NOT REPEATABLE; state identical, captures identical |
| writer-harm-joseph-dies | 13 | char_harm, char_records | harness | RAN; state identical, captures identical |
| writer-harm-monsters-fight | 13 | char_harm (monsters' specials on the heroes, regeneration and death in a real fight), char_motion (a crowd that pushes, flinches, footsteps), char_records (experience from a kill) | harness | RAN; state identical, captures identical |
| writer-harm-party-casts | 13 | char_harm (can_cast_spell, perform_spell_cast, the recovery times), char_motion (the props' fade during a cast, get_move_fade_alpha) | harness | RAN; state identical, captures identical |
| writer-harm-portrait-casts | 13 | char_harm, char_motion | player + harness | RAN; state identical, captures identical |
| writer-harm-portrait-casts-v2 | 13 | char_harm, char_motion | player | RAN; state identical, captures identical |
| writer-harm-regen-potions | 13 | char_harm | harness | RAN; state identical, captures none |
| writer-harm-status-all | 13 | char_harm | harness | RAN; state identical, captures identical |
| writer-harm-summon-abilities-a | 13 | char_harm (get_hit_by_spell with source types 1 and 2: special and reflex abilities) | harness | RAN; state identical, captures identical |
| writer-harm-summon-abilities-b | 13 | char_harm (source types 1 and 2) | harness | RAN; state identical, captures identical |
| writer-harm-worn-effects | 02 | char_harm (status_effect_add_from_item, refresh_item_status_effects, the statuses held by an item), char_records | player + harness | RAN; state identical, captures identical |
| writer-motion-dock | pt-08 | char_motion | player + harness | RAN; state identical, captures identical |
| writer-motion-join-eleh | pt-19 | char_motion (place_at_marker, find_ground), char_records (a hero created and joined in the middle of a level) | harness | RAN; state identical, captures identical |
| writer-motion-join-wolong | pt-20 | char_motion (place_at_marker, find_ground), char_records (a hero created and joined in the middle of a level) | harness | RAN; state identical, captures identical |
| writer-motion-join-wolong2 | pt-24 | char_motion (place_at_marker, find_ground), char_records (a hero created and joined in the middle of a level) | harness | RAN; state identical, captures identical |
| writer-motion-palace | pt-09 | char_motion | player + harness | RAN; state identical, captures identical |
| writer-motion-sewer | pt-04 | char_motion | player + harness | RAN; state identical, captures identical |
| writer-motion-snow | pt-33 | char_motion | player + harness | RAN; state identical, captures identical |
| writer-motion-stairs-iona | pt-06 | char_motion | player + harness | RAN; state identical, captures identical |
| writer-motion-steer-dock | pt-08 | char_motion (ai_travel_offset, walk and run blends, stops, turns, followers, footsteps), and the camera | player | RAN; state identical, captures identical |
| writer-motion-steer-dock-v2 | pt-08 | char_motion (ai_travel_offset, walk and run blends, stops, turns, followers, footsteps) | player | RAN; state identical, captures identical |
| writer-motion-steer-iona | pt-06 | char_motion (ai_travel_offset, walk and run blends, stops, turns, followers, footsteps), and the camera | player | RAN; state identical, captures identical |
| writer-motion-steer-siege | pt-24 | char_motion (ai_travel_offset, walk and run blends, stops, turns, followers, footsteps), and the camera | player | RAN; state identical, captures identical |
| writer-motion-summon-cast | 02 | char_motion (character_start_move_fade and get_move_fade_alpha: a hero's props fade while he casts a summon), char_harm (perform_spell_cast with a summon's AP cost, recovery) | player + console + harness | RAN; state identical, captures identical |
| writer-motion-summon-cast-v2 | 02 | char_motion (character_start_move_fade, get_move_fade_alpha: a hero's props fade while he casts a summon), char_harm (perform_spell_cast with a summon's AP cost, the recovery) | player + harness | RAN; state identical, captures identical |
| writer-records-armour-models | pt-35 | char_records (apply_hero_model, set_underwear_textures, hero_model_prefix), bitmaps (textures replaced at run time) | player | RAN; state identical, captures identical |
| writer-records-armour-models-v2 | pt-35 | char_records (apply_hero_model with the light and the heavy mesh), bitmaps (textures replaced at run time) | player | RAN; state identical, captures identical |
| writer-records-levelup | 13 | char_records | console + harness | RAN; state identical, captures identical |
| writer-records-levelup-v2 | 13 | char_records | console | RAN; state identical, captures identical |
| writer-records-loot-golems | 07 | char_records | harness | RAN; state identical, captures identical |
| writer-records-loot-guardian | 16 | char_records (monster_drop_loot: the Guardian of the Shrine's Ring of Forest, a unique drop by name) | harness | RAN; state identical, captures identical |
| writer-records-loot-guardian-v2 | 16 | char_records (monster_drop_loot: the Guardian of the Shrine's Ring of Forest) | harness | RAN; state identical, captures none |
| writer-records-loot-haenul | 05 | char_records (monster_drop_loot: Haenul's Eraekor Gemstone, a unique drop by name, and the experience of a strong miniboss), char_harm | harness | RAN; state identical, captures identical |
| writer-records-loot-korel-north | 05 | char_records (monster_drop_loot, unique drops by name: Lord Korel's Jarl's Sword, Haenul's Eraekor Gemstone, Mortankas' Tome Page 8) | harness | RAN; state identical, captures none |
| writer-records-loot-masad | pt-01 | char_records (monster_drop_loot: the Worn Katana that the scout $npc002 always drops in Masad, and other scouts' weapons) | harness | RAN; state identical, captures none |
| writer-records-loot-masad-v2 | pt-01 | char_records (monster_drop_loot: the Worn Katana that the scout $npc002 always drops in Masad) | harness | RAN; state identical, captures none |
| writer-records-loot-named | 13 | char_records | harness | RAN; state identical, captures identical |
| writer-records-loot-sornehan | pt-09 | char_records (monster_drop_loot: the dropped weapon, slot 5, and the dropped second weapon, slot 9) | harness | CRASHED; state DIFFERS, captures none |
| writer-records-loot-weapons | pt-20 | char_records (monster_drop_loot: the dropped weapon and shield, unlocked and locked containers, the Slave Pit Key) | harness | RAN; state identical, captures identical |
| writer-records-loot-zane-cerval | 06 | char_records (monster_drop_loot, unique drops by name: Zane's Bow, Cerval's Silk Garments) | harness | RAN; state identical, captures none |
| writer-records-save-effects | 13 | char_records (save_state, load_state), char_harm | harness | RAN; state identical, captures none |
| writer-records-summon-dismiss | 13 | char_records (create, deinit), char_harm (summon_return_lent_max_hp, cmd_kill_summon) | console + harness | RAN; state identical, captures none |
| writer-wave-console | pt-24 | levelrender (cmd_space_mult, cmd_time_mult, cmd_small_mesh_threshold, levelrender_wave_lobj) | console + harness | RAN; state identical, captures identical; NEW cmd_time_mult, cmd_space_mult, cmd_small_mesh_threshold |
| writer-wave-iona | pt-06 | levelrender (levelrender_wave_lobj) | harness | FIRST RUN OK; state none, captures none |
| writer-wave-iona-vulkan | pt-06 | levelrender (levelrender_wave_lobj), under Vulkan | harness | RAN; state identical, captures identical |
| writer-wave-wolong2-vulkan | pt-24 | levelrender, gl_backend's callers under Vulkan | harness | RAN; state identical, captures identical |
| writer-lights-fire | pt-09 | levelrender (many point lights on level geometry), gl_backend | console + harness | RAN; state identical, captures identical |
| writer-lights-fire-vulkan | pt-09 | levelrender (many point lights on level geometry: levelrender_sum_point_lights, levelrender_face_vertex_colors) under Vulkan; seven walls of fire and a blackfire elemental in a hall with lamps | console + harness | RAN; state identical, captures identical |
| writer-tint-door-hover | pt-11 | levelrender, gl_backend (the hover tint on a level object), render_scene | player | RAN; state identical, captures identical |
| writer-tint-door-rest | pt-11 | levelrender, gl_backend, render_scene (the hover tint on a level object) | player | RAN; state identical, captures identical |
| writer-tint-palace | pt-09 | levelrender (the tint branches of the level's draw lists), gl_backend (gr_opengl_apply_tint) | player + harness | RAN; state identical, captures identical |
| writer-tint-palace-vulkan | pt-09 | levelrender (the tint branches of the level's draw lists), gl_backend (gr_opengl_apply_tint), under Vulkan | player + harness | RAN; state identical, captures identical |
| writer-tex-formats | pt-08 | gl_backend (every pixel converter), bitmaps (bm_set_reduced, bm_set_reduce_textures, total sizes) | console + harness | RAN; state identical, captures identical; NEW cmd_change_texture_res, bm_set_reduced, gl_convert_888_to_rgba5551, gl_convert_8888_to_rgba4444 |
| writer-tex-packed-load | pt-03 | gl_backend (the packed converters for 4444 and 1555 pixels) | harness | NOT REPEATABLE; state identical, captures identical; NEW gl_convert_4444_to_rgba4444, gl_convert_1555_to_rgba5551, gl_convert_888_to_rgba5551, gl_convert_8888_to_rgba4444 |
| writer-tex-unpacked-load | pt-06 | gl_backend, bitmaps | console + harness | RAN; state identical, captures identical; NEW cmd_load_mipmaps |
| writer-shot-jpeg | pt-08 | bitmaps (jpeg_write_file) | player + console | RAN; state identical, captures identical; NEW tga_rle_encode_row, tga_convert_pixels, bytes_equal, jpeg_write_file |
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
- **`writer-wave-iona` does not reach `levelrender_wave_lobj`** (its first run, Observed): Iona's textured record is in none of its three views.
  `writer-wave-console`, `writer-motion-steer-siege`, `writer-motion-join-wolong2` and `writer-records-loot-korel-north` reach it.

## Loot (2026-12-19)

Seven of the nine unique drops and both container paths are reached (Observed, the game agent's coverage). Not reached:
- **The Worn Katana (Masad's scout $npc002) and the Ring of Forest (the Guardian of the Shrine):** after `npckill` both stay dying (0 HP, flag 0x8, never 0x80)
  and `monster_drop_loot` is never called (Observed). **Correction:** this file first gave "his script waits for go" as the cause. The version 2 scenarios
  send that go (`script_npc_send_go`, 0x4ce320) and nothing changes (Observed), so the cause is Unknown.
- **A dropped weapon or shield** needs a default weapon without the "no drop" flag. In the character tables read here only Carados, Evil Joseph, Galienne,
  Generic Mage, Jekhar, Medevan Soldier1, Rosalind and Sornehan have one (Observed). `npckill` of Prince Sornehan or Queen Galienne on pt-09 **crashes the
  original game too** (get_anim_length from update_head_look; Observed by the game agent): a known crash, and `writer-records-loot-sornehan` is
  therefore not in `tools/repro`. The others were not tried.
- **Haenul is no level script object,** so `npckill` and `npcgoto` do not find him; `writer-records-loot-haenul` reaches him by his handle.
- **A summon is cast as a skill** (`character_use_skill`, skill 0x24 for the golem); its place must be 3 to 13 units away on open floor.

## No path found, with the reason

- **`spell_apply_hit_effects`** (char_harm): every caller is behind the multiplayer flag (`game_flags & 2`; Observed in `spells.cpp` and the fx unit).
- **`gl_convert_888_to_rgba8888_scaled`, `gl_convert_1555_to_rgba8888_scaled`:** no caller in the source (reach-r6.md).
- **`gr_opengl_get_texture_scale`, `_set_flag_5ad7e8`, `_set_flag_2f13318`, `_set_scale_2f13360`, `_invalidate_mode`, `_setup_view`,
  `bm_load_animation`, `bm_get_total_size`, `bm_is_missing_placeholder`, `pcx_write`:** only their definitions were found in `game`, `vsdk`,
  `modern` and `experimental` (Observed, a grep of the `.cpp` files; a use through a macro or a header is not excluded).
- **The MPEG-2 and PCX readers:** they need such a file in the archives; the game ships none (Inferred, the plan says so).
- **`gr_opengl_apply_tint`:** no scenario reaches it, though the poke scenarios were written for it (Observed). Its callers draw 2D bitmaps, and the tint is
  cleared before the interface is drawn (Inferred).
- **`gl_convert_a8_to_rgba8888`:** not reached by the three texture scenarios (Observed); which texture has that format is Unknown.
- **`update_layer`:** only the console command `character` calls it (`writer-gameplay-character`, round 4).
- **Reached by older scenarios, not by these** (the ledger's survey, Observed): `status_time_left` (combat-serpent, writer-ls-worldmap-serpent-v2),
  `move_trigger_mark` (tiger-fight), `get_move_effect` (evil_joseph-fight, writer-pyrul_machival-machival-fight).
- **The level tint:** four captures looked at (two of `writer-tint-palace`, two of `writer-tint-door-rest`) show no visible tint (Observed). These scenarios ran and
  repeat, but they are no evidence for the tint branches of the draw lists; whether `writer-tint-door-hover` crossed a door is Unknown.
