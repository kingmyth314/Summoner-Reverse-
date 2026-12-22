# The exit destructors of the game's and the engine's units (round 13, helper_b, 2026-12-21)

Read in the source on 2026-12-21 (**Observed**: the list is every `__dtor_` function of the plain experimental x64 exe of 2026-12-20, 180 objects; each class's destructor read in its unit).
They run after `WinMain` returns (or at `exit()`), in the reverse of their registration, after every handler registered later (key_close, mouse_close, snd_close, timer_close, file_shutdown ...: those are function code, ported with their modules, not in this table).

| Object | Unit | Class | What its destructor does | Seen by a player or a file? | Decision |
|---|---|---|---|---|---|
| `cmdline_params` | vsdk/cmdline.cpp | CmdLineParam (the list head) | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `bm_name_string_pool` | vsdk/bmpman.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `ca_string_pool` | vsdk/character.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `charinfo_script_anim_pool` | game/characterinfo.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `charinfo_string_pool` | game/characterinfo.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `cmdline_param_1024` | game/summoner.cpp | CmdLineParam | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `cmdline_param_800` | game/summoner.cpp | CmdLineParam | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `cmdline_param_direct3d` | game/summoner.cpp | CmdLineParam | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `cmdline_param_directsound3d` | game/summoner.cpp | CmdLineParam | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `cmdline_param_dsinit` | game/summoner.cpp | CmdLineParam | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `cmdline_param_eax` | game/summoner.cpp | CmdLineParam | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `cmdline_param_fb2` | vsdk/gr_direct3d.cpp | CmdLineParam | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `cmdline_param_glide` | game/summoner.cpp | CmdLineParam | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `cmdline_param_nosound` | vsdk/unnamed_snd_0x5204c0.cpp | CmdLineParam | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `cmdline_param_pack` | game/summoner.cpp | CmdLineParam | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `cmdline_param_port` | game/summoner.cpp | CmdLineParam | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `cmdline_param_rz` | vsdk/gr_direct3d.cpp | CmdLineParam | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `cmdline_param_vertexfog` | vsdk/gr_direct3d.cpp | CmdLineParam | frees its argument's heap copy, unlinks itself from the parameter list | no | drop |
| `containers` | game/unnamed_containers_0x489730.cpp | container[] | `type = 0; num_items = 0` | no | drop |
| `conversation_db` | game/conversation.cpp | conversation | its NoRlsAllocPool's destructor | no | drop |
| `cutscene_alloc_pool` | game/unnamed_cutscene_0x434900.cpp | NoRlsAllocPool | `operator delete` of each block it owns (the heap) | no | drop |
| `cutscene_script_stringpool` | game/unnamed_cutscene_script_0x4ed050.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `effect_stream_file` | game/unnamed_effectstream_0x440400.cpp | File | closes the file if one is open: `fclose`, or the pack file's entry (`effect_stream_file` reads only, mode 1) | no (a read handle; the C runtime closes open files at exit anyway). FileTrace logs the close if a stream is open at exit | drop |
| `effects_string_pool` | vsdk/effect_mem.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `events_string_pool` | game/level_scripts.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `feedback_string_pool` | game/gamesound.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `file_string_pool` | vsdk/unnamed_vfile_0x5128b0.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `fx_active_list` | game/unnamed_fx_0x489c40.cpp | effect_object | empty | no | drop |
| `fx_pool` | game/unnamed_fx_0x489c40.cpp | effect_object[] | empty | no | drop |
| `game_camera` | game/gameplay.cpp | camera | if a camera sequence runs: frees it, pops the saved camera state, clears the sequence flag and game_flags 0x800 | no (memory only) | drop |
| `gameplay_help_window` | game/gameplay.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `items_alloc_pool` | game/items.cpp | NoRlsAllocPool | `operator delete` of each block it owns (the heap) | no | drop |
| `level_s3d` | game/s3d.cpp | s3d_level | its StringPool's destructor | no | drop |
| `level_script_stringpool` | game/level_scripts.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `living_entity_pool` | game/living_entity.cpp | Character[] | `type = 0` | no | drop |
| `living_list` | game/living_entity.cpp | Character | `type = 0` | no | drop |
| `living_list_inactive` | game/living_entity.cpp | Character | `type = 0` | no | drop |
| `loadgame_cancel_button` | game/unnamed_states_0x431870.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `loadgame_level_listbox` | game/unnamed_states_0x431870.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `loadgame_load_button` | game/unnamed_states_0x431870.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `loadgame_save_listbox` | game/unnamed_states_0x431870.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `loadgame_title_static` | game/unnamed_states_0x431870.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `loadgame_window` | game/unnamed_states_0x431870.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `loadgame_window_unused` | game/unnamed_states_0x431870.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `localize_string_pool` | vsdk/unnamed_localize_0x503f60.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `packfile_string_pool` | vsdk/file_packfile.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `script_editor_action_cancel_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_action_down_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_action_listbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `script_editor_action_ok_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_action_type_listbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `script_editor_action_up_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_action_window` | game/unnamed_script_editor_0x4de0b0.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `script_editor_alloc_pool` | game/unnamed_script_editor_0x4de0b0.cpp | NoRlsAllocPool | `operator delete` of each block it owns (the heap) | no | drop |
| `script_editor_ambient_cancel_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_ambient_listbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `script_editor_ambient_loop_delay_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_ambient_loop_delay_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_ambient_min_range_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_ambient_min_range_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_ambient_name_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_ambient_ok_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_ambient_rolloff_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_ambient_rolloff_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_ambient_volume_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_ambient_volume_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_ambient_window` | game/unnamed_script_editor_0x4de0b0.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `script_editor_append_action_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_change_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_choice_cancel_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_choice_listbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `script_editor_choice_ok_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_choice_window` | game/unnamed_script_editor_0x4de0b0.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `script_editor_creature_cancel_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_creature_evil_radio` | game/unnamed_script_editor_0x4de0b0.cpp | ui_radio_button | the gadget's (ui_checkbox) | no | drop |
| `script_editor_creature_friendly_radio` | game/unnamed_script_editor_0x4de0b0.cpp | ui_radio_button | the gadget's (ui_checkbox) | no | drop |
| `script_editor_creature_hostile_radio` | game/unnamed_script_editor_0x4de0b0.cpp | ui_radio_button | the gadget's (ui_checkbox) | no | drop |
| `script_editor_creature_info_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_creature_level_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_creature_level_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_creature_neutral_radio` | game/unnamed_script_editor_0x4de0b0.cpp | ui_radio_button | the gadget's (ui_checkbox) | no | drop |
| `script_editor_creature_ok_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_creature_team_container` | game/unnamed_script_editor_0x4de0b0.cpp | ui_container | unlocks its mask bitmap, then the gadget's | no | drop |
| `script_editor_creature_team_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_creature_window` | game/unnamed_script_editor_0x4de0b0.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `script_editor_cutscene_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_delete_action_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_delete_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_door_cancel_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_door_close_min_range_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_door_close_rolloff_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_door_close_sound_listbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `script_editor_door_close_volume_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_door_closing_radio` | game/unnamed_script_editor_0x4de0b0.cpp | ui_radio_button | the gadget's (ui_checkbox) | no | drop |
| `script_editor_door_key_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_door_key_listbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `script_editor_door_lock_give_checkbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_checkbox | the gadget's | no | drop |
| `script_editor_door_lock_item_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_door_lock_item_listbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `script_editor_door_lock_name_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_door_lock_ok_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_door_lock_remove_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_door_lock_unused_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_door_lock_value_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_door_lock_window` | game/unnamed_script_editor_0x4de0b0.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `script_editor_door_locked_checkbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_checkbox | the gadget's | no | drop |
| `script_editor_door_min_range_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_door_ok_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_door_open_min_range_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_door_open_rolloff_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_door_open_sound_listbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `script_editor_door_open_volume_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_door_opening_radio` | game/unnamed_script_editor_0x4de0b0.cpp | ui_radio_button | the gadget's (ui_checkbox) | no | drop |
| `script_editor_door_percent_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_door_rolloff_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_door_skill_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_door_skill_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_door_sound_container` | game/unnamed_script_editor_0x4de0b0.cpp | ui_container | unlocks its mask bitmap, then the gadget's | no | drop |
| `script_editor_door_sound_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_door_volume_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_door_window` | game/unnamed_script_editor_0x4de0b0.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `script_editor_edit_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_insert_action_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_level_item_cancel_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_level_item_count_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_level_item_count_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_level_item_listbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `script_editor_level_item_name_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_level_item_ok_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_level_item_window` | game/unnamed_script_editor_0x4de0b0.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `script_editor_load_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_load_cancel_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_load_cutscene_radio` | game/unnamed_script_editor_0x4de0b0.cpp | ui_radio_button | the gadget's (ui_checkbox) | no | drop |
| `script_editor_load_kind_container` | game/unnamed_script_editor_0x4de0b0.cpp | ui_container | unlocks its mask bitmap, then the gadget's | no | drop |
| `script_editor_load_level_radio` | game/unnamed_script_editor_0x4de0b0.cpp | ui_radio_button | the gadget's (ui_checkbox) | no | drop |
| `script_editor_load_listbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `script_editor_load_name_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_load_ok_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_load_window` | game/unnamed_script_editor_0x4de0b0.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `script_editor_mode_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_name_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_new_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_new_cancel_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_new_listbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `script_editor_new_ok_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_new_window` | game/unnamed_script_editor_0x4de0b0.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `script_editor_next_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_ori_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_param_inputboxes` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox[] | the gadget's | no | drop |
| `script_editor_param_labels` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static[] | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_params_cancel_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_params_ok_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_params_title` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_params_window` | game/unnamed_script_editor_0x4de0b0.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `script_editor_pause_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_pos_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_prev_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_save_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_save_cancel_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_save_cutscene_radio` | game/unnamed_script_editor_0x4de0b0.cpp | ui_radio_button | the gadget's (ui_checkbox) | no | drop |
| `script_editor_save_filename_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_save_filename_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_save_kind_container` | game/unnamed_script_editor_0x4de0b0.cpp | ui_container | unlocks its mask bitmap, then the gadget's | no | drop |
| `script_editor_save_level_radio` | game/unnamed_script_editor_0x4de0b0.cpp | ui_radio_button | the gadget's (ui_checkbox) | no | drop |
| `script_editor_save_name_inputbox` | game/unnamed_script_editor_0x4de0b0.cpp | ui_inputbox | the gadget's | no | drop |
| `script_editor_save_name_label` | game/unnamed_script_editor_0x4de0b0.cpp | ui_static | clears its two state bitmaps, then the gadget's | no | drop |
| `script_editor_save_ok_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_save_window` | game/unnamed_script_editor_0x4de0b0.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `script_editor_selection_panel` | game/unnamed_script_editor_0x4de0b0.cpp | ui_container | unlocks its mask bitmap, then the gadget's | no | drop |
| `script_editor_time_back_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_editor_window` | game/unnamed_script_editor_0x4de0b0.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `script_editor_y_button` | game/unnamed_script_editor_0x4de0b0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `script_filenames_string_pool` | game/level_scripts.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `spell_string_pool` | game/spells.cpp | StringPool | `delete[]` of its buffer if it allocated it (the heap), zeroes its fields | no | drop |
| `state6_button` | game/unnamed_mlayout_0x43f9d0.cpp | ui_button | clears its four state bitmaps, then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no | drop |
| `state6_listbox` | game/unnamed_mlayout_0x43f9d0.cpp | ui_listbox | frees its entries (the heap), then the gadget's | no | drop |
| `state6_window` | game/unnamed_mlayout_0x43f9d0.cpp | ui_window | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |
| `the_cutscene` | game/unnamed_cutscene_0x434900.cpp | cutscene | empty (members without destructors) | no | drop |
| `ui_character_instance` | game/unnamed_interface_0x411270.cpp | character_instance | `delete` of its four buffers if it has a character | no | drop |
| `ui_window_sentinel` | vsdk/unnamed_ui_manager_0x52f570.cpp | ui_window (the list head) | unless ui_process is running: clears its bitmaps, unlinks and frees (owned) or ends (not owned) every gadget, unlinks itself, frees its tooltips | no (memory, the bitmap lock counts) | drop |

**Totals:** 180 destructors (126 of them the script editor's): 46 ui_button, 25 ui_inputbox, 18 ui_static, 17 ui_window, 14 CmdLineParam, 14 StringPool, 14 ui_listbox, 10 ui_radio_button, 5 ui_container, 3 NoRlsAllocPool, 3 Character, 2 effect_object, 2 ui_checkbox, 1 container, 1 conversation, 1 File, 1 camera, 1 s3d_level, 1 cutscene, 1 character_instance. **Drop: 180. Register: 0.** None writes a file, the registry, the screen or a device; they free memory, unlink lists in memory, or clear fields of a process that is ending.
