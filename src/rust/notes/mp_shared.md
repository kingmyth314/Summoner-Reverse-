# mp_shared, mp_stub, gr_stub: what single-player keeps of multiplayer, and the placeholders (round 15, 2026-12-23)

Lane mp_shared of round 15, stage 1 ([plan](round15-plan.md), [survey](round15-stubs.md)). Three things:
- **`mp_shared`** (`RUST_MP_SHARED`, on with `--rust` and `--rust-check`): the functions of the multiplayer units that do something in a
  single-player game, ported: 14 functions.
- **`mp_stub`** (only with `--retire mp_stub`, cargo feature `retired_mp_stub`, define `RUST_MP_STUB_RETIRED`): the 36 multiplayer units
  compile to nothing; the Rust gives the names the rest of the game still refers to, as placeholders.
- **`gr_stub`** (only with `--retire gr_stub`): the same for Direct3D 7 and Glide, which the 64-bit game no longer offers (owner,
  2026-12-23).

`--rust` and `--rust-check` keep all the C++ of these units (the owner's rule of 2026-12-17).

Files: `src/rust/pathfinding/src/mp_shared.rs` (+ `mp_shared/types.rs`), `mp_stub.rs` + `mp_stub/data.rs`, `gr_stub.rs`, `startup/mp_stub.rs`;
`src/decomp/modern/rust_mp_shared.cpp` (glue of the first two), `src/decomp/include/engine/rust/mp_shared_rust.h`;
`tools/rust-mp_shared-difftest.mjs`; `tools/repro/mp_shared-console.txt`.

## The survey's list was short

`R15\probe\entries.txt` lists 95 functions called from outside multiplayer. **There are 114** (Observed, `llvm-nm` over the 416 objects
of main's `--retire` 80 exe of 2026-12-23: every symbol a multiplayer object defines and another object leaves undefined). The script that made
the list split the census's caller column at `", "`, but `--list` joins it with `","`, so only a function's first caller was tested, and
nineteen whose first caller is multiplayer code were missed: `mp_broadcast_container_gold`, `mp_send_container_open`,
`mp_player_disconnected`, `mp_send_summon_quick`, `empty_frame_hook_40acc0`, `mp_remove_player`, `mp_change_level`, `mp_send_obj_update`,
`mp_broadcast_packet`, `mp_broadcast_packet_buffered`, `mp_forward_cur_packet_buffered`, `multi_send_packet`, `multi_send_packet_buffered`,
`character_xp_death_penalty`, `mp_set_local_status`, `multi_process_client_status`, `multi_set_netgame_state`, `mp_send_swi_ndir`,
`nw_addr_equal`. Thirteen data objects are used from outside too: `pxo_cfg`, `mp_trade_state`, `itemtrade_gold_input_active`,
`pxo_run_updater_on_exit`, `mp_net_handle_map`, `mp_local_player`, `mp_net_port`, `mp_netgame`, `mp_player_list`, `nw_network_status`,
`nw_networking_ok`, `nw_winsock_started`, `mp_packet_table`.

Two more finds (Observed):
- **Five console commands** live in multiplayer units and are reached from the console, through data the caller lists do not show:
  `load_mlayout`, `save_mlayout`, `all_multi_levels`, `Multi_path_type`, `disp_rate`.
- **The census counts two game units as multiplayer**: its pattern's `mp_` matches `unnamed_lamp_glow_0x4c0a40` and
  `unnamed_build_stamp_0x52f450`. Neither is multiplayer; neither is stubbed here (their data already has Rust users).

## Why the network branches cannot run in a single-player game (class b, the proof)

Every gate below is one of `game_flags & GF_MULTIPLAYER` (bit 2) and `mp_local_player != NULL` (`MP_IS_HOST()` tests both and the host bit).
Observed in the code:
1. **Who sets bit 2.** Two places assign it: `mp_local_player_create` (`game_flags = GF_MULTIPLAYER`), and `state_title_enter`
   (`prev == 14 ? GF_MULTIPLAYER : GF_SINGLE_PLAYER`). Every other write of `game_flags` ors, clears or toggles other named bits (`|=` with
   `GF_PAUSED`, `GF_CUTSCENE`, `0x100`, `0x8000`, `0x20000` ...; `^= GF_SOLO_MODE`, `^= 0x80`; autosave's `GF_NO_FLIP`). No save file holds it.
2. **Who sets `mp_local_player`** to anything but NULL: `mp_local_player_create` only.
3. **Who calls it:** `state_mp_lobby_enter` (state 11) and `state_mp_gamelist_enter` (state 12).
4. **Who sets those states:** 11 and 12 from the character select screen, `mp_leave_game`, the game list, the level select and the PXO chat;
   13 from the game list; 14 from game creation, the join answer and the join unit. All are multiplayer code reached from state 10. State 6 is set nowhere.
5. **Who sets state 10** from outside: `mainmenu_check_network` when `nw_winsock_started` is set, and the Ok of its "not connected" box
   (`mainmenu_check_network_cb2`, connection speed slow or 56k). With `mp_stub` WinSock never starts, and state 10's enter function goes
   back to the menu, so the chain ends there.
6. The receive path (`mp_packet_table`'s handlers, `mp_handle_srv_req`) runs from `multi_do_frame` and `mp_game_frame` only, both behind 1.

The test harness can break this (`calli`, `poke`); a player cannot (Inferred from 1 to 6).

## The 114 functions

Class **a**: does something in a single-player game: ported (mp_shared), or kept exact. **b**: behind a network test, or returns at its first
one. **c**: a multiplayer screen or game state. Line numbers are of main b612cf92. Every row was read (Observed).

| Functions | Called from | Gate | Class, and what `mp_stub` does |
|---|---|---|---|
| `mp_charcreate_load_bitmaps`, `gamecreate_load_bitmaps`, `gamelist_load_bitmaps`, `mp_levelselect_load_bitmaps`, `pxochat_load_bitmaps` | `interface_init_global` (every start) | none | **a**: ported |
| `itemtrade_load_bitmaps`, `chat_reset` | `interface_load_all` (every level) | none | **a**: ported |
| `pxo_read_config_thunk` | `GameInit` | none | **a**: `pxo_read_config` ported: defaults, then multi.cfg if there is one. The server names have no reader left; the flags word is read by the options screen and the main loop, and the file is still looked for (FileTrace) |
| `nw_init_networking` | `LoadSettings` | none | **a**, reduced: reads `ConnectionSpeed`, sets `nw_connection_speed` and `nw_network_status` as before. With "none" (or no value) the C++ stops there too, so the result is identical. With a speed set: no dial-up test, no `WSAStartup`, no socket; one log line |
| `empty_frame_hook_40acc0` | gameplay, sewers, Wolong caverns, automap, main menu | none | an empty function: empty |
| `mp_game_frame` | `state_game_frame`, every frame, **no test before the call** | its own first line: `!(game_flags & 2) \|\| !mp_local_player` returns | **b**: empty, no log line |
| `multi_do_frame` | `GameTick`, `LoadingScreenDraw` | `game_flags & 2` | **b**. Itself: returns without `mp_local_player`, else tracker, receive, statuses 6 and 8, host or client frame |
| `mp_level_start` | `state_game_enter` (gameplay.cpp:671) | `game_flags & 2` | **b**. Itself: trade, autosave timer and summon claim reset, the host's boss search |
| `mp_player_file_load` | `level_spawn_party` (gameplay.cpp:923) | after `if (game_flags & GF_SINGLE_PLAYER) { ... return; }`, in the loop over `mp_player_list` | **b** |
| `mp_set_local_status`, `multi_process_client_status` | `state_game_enter` (683-686) | `game_flags & 2` | **b** |
| `multi_set_netgame_state` | `game_pause`, `game_unpause` | bit 2, `mp_local_player`, host, status | **b** |
| `mp_player_disconnected` | `state_game_enter`:596, `hud_confirm_quit_cb`, `game_abandon_to_menu`:477, Shift+Esc (frame:327) | `game_flags & 2`; the HUD one from the death popup, which `party_check_all_dead` opens only when the single-player flag is off | **b** |
| `mp_respawn_and_notify` | `hud_confirm_quit` | the same death popup | **b** |
| `character_xp_death_penalty` | `game_abandon_to_menu`:474 | a dead leader; its argument is read through `mp_local_player`, so without a session the caller faults before the call | **b** |
| `mp_remove_player` | the HUD's F key (new_hud.cpp:474) | `game_flags & 2`, host | **b** |
| `elevator_popup_frame`, `chat_input_frame`, `chat_draw` | `interface_frame`:601, `interface_draw`:729 | bit 2 and state 4 | **b**; `chat_input_frame` hands the key back |
| `ui_screen_stop_player` | eight side panels, the message box (2018) | the `else` of the single-player test; its own first line tests bit 2 | **b** |
| `door_find_by_mesh` | `object_try_unlock_or_open` (gametarget.cpp:1062); service request | `MP_IS_HOST()`; packet handler | **b** |
| `door_pick_by_mesh`, `container_take_gold_server`, `container_request_open`, `container_lockpick` | `mp_handle_srv_req` | packet handler | **b** |
| `container_spawn_loot` | `Character::monster_drop_loot` (living_entity.cpp:1404) | `MP_IS_HOST()` | **b**. The name misleads: it only builds the ITM_DRP packet. The loot itself is made by the caller |
| `mp_broadcast_container_gold`, `mp_send_container_open` | gametarget.cpp:562, 1293, 294 | `MP_IS_HOST()` | **b** |
| `mp_send_container_close` | new_pickup.cpp:303, 490, 532 | `game_flags & 2` (490: inside the network branch) | **b** |
| `mp_send_it_rqst` | a click on another player's character (gametarget.cpp:592) | the click kind needs `game_flags & 2` (723) | **b** |
| `mp_send_equip_item`, `mp_send_unequip_item`, `mp_send_character_skills` | inventory (2027, 2104), status (608) | `game_flags & 2` | **b** |
| `mp_spell_cast_sync` | combat.cpp:1131, 1308, 1936; `spell_cast_execute` (spells.cpp:1242) | `game_flags & 2` | **b** |
| `mp_send_cast_anim`, `mp_summon_try_claim` | `cast_spell_update` | `game_flags & 2` | **b**; the claim answers 1 (ours) |
| `mp_broadcast_summon_handle`, `mp_summon_map_handle`, `mp_summon_claim_release`, `mp_send_summon_quick` | `summon_create`, `summon_dismiss`, `Character::on_death`, `think_party_update` | `game_flags & 2` | **b** |
| `mp_broadcast_hp`, `_ap`, `_status_add`, `_status_cure` | `Character::add_hp`, `add_ap`, `status_effect_add`, `status_effect_cure` | `MP_IS_HOST()` | **b** |
| `mp_broadcast_xp` | `Character::add_xp` (living_entity.cpp:848) | the same test, written out | **b** |
| `mp_broadcast_ai_disable`, `mp_send_new_path`, `mp_send_swi_hide`, `mp_send_swi_sneak` | ai.cpp, the AI goals | `game_flags & 2` | **b** |
| `mp_send_swi_2dir`, `mp_send_swi_ndir`, `mp_send_obj_update` | `ai_frame` (699-716), the bosses | `game_flags & 2`; `MP_IS_HOST()` | **b** |
| `mp_send_character_walk`, `mp_send_character_attack` | the AI's move goals (ten places) | `game_flags & 2` and `character_is_locally_controlled` | **b** |
| `mp_send_swi_boss` | Luminar, Machival, the Tentacle Beast | `MP_IS_HOST()` | **b** |
| `mp_change_level` | `level_apply_pending_change` (level_scripts_common.cpp:1318) | `MP_IS_HOST()` | **b** |
| `mp_broadcast_packet`, `mp_broadcast_packet_buffered`, `multi_send_packet`, `multi_send_packet_buffered`, `mp_forward_cur_packet_buffered` | the packet functions that lie in goals_doors and the level-complete unit | their callers' tests, as above | **b** |
| `nw_addr_equal` | `mp_player_find_by_addr` | packets | **b**, kept exact (three lines) |
| the init, frame, draw and leave functions of the screens 11 and 15 to 19 (charselect, gamecreate, gamelist, itemtrade, levelselect, pxochat: 24) | the interface core's switches on `interface_cur_screen` | only the states 10 to 14 and the trade packets open these screens | **c**: log once; a frame function hands the key back |
| their `mouse_in_panel` (6) | `interface_mouse_over_panel` | the same | **c**: the five constant ones keep their `true`; `itemtrade_mouse_in_panel` false |
| `itemtrade_get_panel_width` | the interface core's view clip, screen 19 | the same | **c**, kept exact (one field) |
| `state6_*`, `state_mp_charselect_enter`, `state_mp_lobby_*`, `state_mp_gamelist_*`, `state_mp_gamecreate_enter`, `state_mp_menu_frame`, `state14_*` (15) | `gameseq_state_table` | the proof's points 3 to 5 | **c**: enter logs once and sets state 1; frame and leave do nothing |
| `pxo_login_request` | `pxo_read_login`, `pxo_login_step` (in the world map unit) | the PXO chat screen | **c**: its two callers are left out with it |

Also left out with `mp_stub`, in game units: `mp_level_find_boss`, `mp_level_complete_check` (level-complete unit), `mp_handle_new_mon`
(goals_doors). Not touched, and unreachable afterwards (Inferred from the census's callers): `debug_return_zero`, `debug_noop_mp_frame`
(debug stubs), `file_delete_small_files` (vfile), `living_combat::apply_net_exchange` (combat).

**`disp_rate`** refuses everything in a single-player game, its own help included: `mp_stub` prints the same line. The other four commands work
in a single-player game and are ported.

## The player message for the Multiplayer menu

One place: `mp_stub::multiplayer_menu_message()` in `mp_stub.rs`. `mainmenu.rs` calls it first when the player picks Multiplayer
(`--retire mp_stub` only); it returns false today. Its comment says what to add. The owner wants the message, not now (2026-12-23).

## Direct3D and Glide (owner, 2026-12-23: out of the 64-bit game, no port)

**The choice, in both hosts** (so the C++ reference and the Rust stay equal): `[Display] Renderer=Direct3D` or `Glide` answers the game's
"Video Card 0" with OpenGL (`modern/registry.cpp` under `_WIN64`; `registry.rs`), and `-direct3d` no longer sets the renderer
(`LoadSettings` in `game/summoner.cpp` under `MODERN_BUILD` and `_WIN64`; `main_loop.rs`). Each writes one line to `summonerfix.log`. The renderer is
then OpenGL before `gr_init`, so the window is OpenGL's (mode 200). The shipped, fixed and 32-bit builds are unchanged. `-glide` was never read.

**`--retire gr_stub`** leaves out `vsdk/gr_direct3d.cpp`, `vsdk/gr_glide.cpp`, `vsdk/unnamed_d3d_tcache_0x54bb30.cpp` and
`levelrender_draw_list_glide` / `_d3d`. The rest refers to 58 of their functions and 16 of their data objects (Observed, `llvm-nm`). 56 and
the two draw lists log once and return 0. Two run under every renderer, whenever a full-screen screen is up: `gr_d3d_invert_depth_test` and
`gr_d3d_restore_depth_test`; they act only when `d3d_s3_depth` is set, which the Direct3D start alone does, so they are empty and silent.

## Checks

**The census** (Observed 2026-12-23, `tools/cpp-census.mjs --plain --rest` on `--retire` 82 = the survey's 80 plus `mp_stub` and `gr_stub`; unresolved 0,
multiply defined 0):

| Live in the exe | `--retire` 80 | `--retire` 82 |
|---|---|---|
| multiplayer functions | 619 (36,058 instructions) | **0** |
| multiplayer data, variables | 352 (564,121 bytes) | **0** (the 6 objects, 7,296 bytes, still listed are the lamp glow's and the build stamp's: game units, above) |
| Direct3D and Glide functions | 117 (13,473 instructions) | **0** |
| game functions still in C++ | 108 (4,113 instructions) | 96 (548 instructions) |

**In the game, against the golden traces of the settled C++ build** (Observed 2026-12-23, the `--retire` 82 exe, `tools/golden-diff.mjs`):
`ls_core-save-load` (saves), `writer-ls-ionaext-lift` (the lift), `writer-ls-masad-newgame` (a new game), `writer-ls-grassland-korel`,
`writer-saveload-mainmenu-v2`: state, picture, OpenGL calls, renderer calls, files, tables, screen and sound all equal. **One real difference was
found and fixed:** the start-up list lacked `-fb2`, `-vertexfog`, `-rz` and the console command `whee`, which the Direct3D and Glide units
register; `startup/gr_stub.rs` now does, from slots at the units' own places. The objects and commands carry the C++ names, because the start-up list and the globals image compare by name. No placeholder was reached in the five runs (no log line).

**The console commands** (`tools/repro/mp_shared-console.txt`): the golden settled exe and the `--retire` 82 exe are identical in state (1,200
frames), pictures and files, and wrote the same `.mlo` byte for byte. **`load_mlayout` of a file that exists crashes the game**, in the settled
C++ build as in the Rust one, with identical traces up to the crash; also with a layout that holds only Joseph, so the crash is not in making the
new characters (Observed). Why is Unknown (Inferred: the deletion of the level's NPCs outside a level change). Not in `game-bugs.md`: a developer command.

**Direct3D, Glide and `-direct3d`** (Observed 2026-12-23: the `--retire` 82 exe, the settled C++ build and `--rust`, windowed, a 480-frame walk;
`-direct3d` also on `--retire all`): each logs its line, starts OpenGL and is identical to the plain
OpenGL run in state and picture. No scenario in `tools/repro` or `testsaves` sets those renderers (searched). For `-direct3d` the test needed
`SUMMONER_ARGS` in `tools/agent.mjs`: the game splits its command line at spaces before it looks at quotes, so a quoted exe path with spaces in it
swallows every switch after it. That is the original's `cmdline_split`, the same in both hosts (Observed); no player has reported it, and it is
left as it is.

**What check mode compares:** the six loaders (the C++ for real, then the Rust with the C++'s handles) and `chat_reset`; the other seven are
trace-only and covered by the difftest.

**Planted faults** (`[Debug] RustMpSharedFault`): 1 the game list's scroll bar bitmap is not loaded; 2 multi.cfg is not looked for; 3 `save_mlayout`
leaves out the horses (type 9). Caught in the game on the `--rust` exe (Observed 2026-12-23): 2 by the file trace, 3 by the file trace and the
`.mlo` itself. **1 is not seen by the file trace, the renderer trace or the pictures** (the screen is never drawn in a single-player game); the
globals image (`--globalsimage`) shows it: `gamelist_scrollbar_bm` and its two sizes. A check of the start-up loads needs that instrument.

**The difftest** (Observed 2026-12-23, `tools/rust-mp_shared-difftest.mjs`): 280,000 cases over the 14 functions, 0 differences; the data of `mp_stub`
against the C++ tables, 0 differences; all 14 mutants caught.

**On the merged tree** (main 9393cf7b with stage 1's other lanes; Observed 2026-12-23): `--retire all` and `--rust` link with unresolved 0 and multiply
defined 0, `tools/align-check.mjs` finds nothing on either exe, the strict sweep ends with 0 lost (5,618). The `--retire all` exe plays the console
scenario as the golden settled exe does (state, pictures, files, the `.mlo`), and `goals_doors-doors-v2` and `ls_core-save-load` equal golden in every
instrument that was on (HostTrace was not), the start-up list and the globals image included. The settled build (`SETTLE_UNINIT`) also linked
with unresolved 0, before the merge.
`--rust-check` links as well (unresolved 0); in the console scenario its mp_shared line reads 0 differences in 7 compared calls (each loader and
`chat_reset` once; the other seven are trace-only).
