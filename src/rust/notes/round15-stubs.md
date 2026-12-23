# Round 15: what a player reaches of multiplayer, Direct3D and Glide, and the stub layer (step 0, 2026-12-23)

**Summary.** In the 64-bit Rust build (main 60b12cbb's code) a click on **Multiplayer** opens the game's own "Network / Connection speed
undefined" box and nothing else, because no test folder sets `ConnectionSpeed` (**Observed**). With `[Registry] ConnectionSpeed` set to slow,
56k or fast the same click starts the C++ multiplayer screens (state 10), and WinSock is started at boot (**Inferred** from the code, not run:
it would bind a UDP port and Windows Firewall would ask on the owner's desktop). **Direct3D and Glide can be selected** (`[Display]
Renderer=Direct3D|Glide`, which SummonerFixConfig's Display window offers for every exe), but neither can start in a 64-bit process: Direct3D 7
is refused by Windows (`QueryInterface(IID_IDirect3D7)` returns `E_NOINTERFACE`) and no Glide DLL exists (**Observed**, a 64-bit probe). The
game would then stop in a modal error box (**Inferred**). The multiplayer code is **not** all multiplayer-only: 95 of its live functions are
called from outside it, and some run in every single-player game (the screens' bitmaps at start-up, loot, doors, the side panels' "stop the
player"). Those must be ported or kept exact, not stubbed.

## 1. The Multiplayer click (Observed 2026-12-23 16:27, game slot, windowed OpenGL 2560x1440)

Exe: main's `build/link-exp-clang-x64-rust/Sum-exp-clang-x64-rust.exe` (built 12:35; main's code has not changed since 4095663a, so it is the
code of 60b12cbb, Inferred), as `Sum-probe.exe`. Scenario: `testsaves/01-barbarian-fighter.sav`, back to the menu with
`gameseq_set_state(1)`, then the cursor over Multiplayer (capture 893,441), a click, Ok, then Options (positions as
`tools/repro/mainmenu-screen.txt`). The test folder's ini has no `[Registry] ConnectionSpeed`.

| Step | `info` | Seen |
|---|---|---|
| menu, Multiplayer lit | state 1 screen 14 | "MULTIPLAYER" highlighted |
| after the click (frame 420) | state 1 screen 14 | a box titled "Network": the game's text 774, "Connection speed undefined", telling the player to set the network speed in the Launcher's setup; one Ok button |
| after Ok (frame 560) | state 1 screen 14 | the menu again (`mainmenu_check_network_cb`: mouse mode 0) |
| Options (frame 720) | state 1 screen 12 | the options screen: its only network control is "Multiplayer: LAN / Internet"; no connection speed |

No line of `experimental.log` names the network. The path is the Rust's `rs_mainmenu_button_action(6)` > `rs_mainmenu_check_network`:
`nw_network_status` 0 (no `ConnectionSpeed`, read by `nw_init_networking` at boot) shows that box. Status 1 or 2 without `nw_networking_ok`
asks Ok / Cancel; otherwise, with WinSock started, `gameseq_set_state(10)`, whose handlers (`state_mp_charselect_enter`,
`state_mp_menu_frame`) are C++ of `game/unnamed_lobby_0x43ef30.cpp` and `unnamed_mpmenus_0x43eb00.cpp` (Observed in the code). The
64-bit exe answers registry reads from `summonerfix.ini` (`[Registry] ConnectionSpeed=sz:fast`, `modern/registry.cpp` and its Rust). There
is no launcher in the 64-bit build, so only a player who edits the ini gets past the box (Inferred). The LAN route of
`docs/hybrid-review.md` ("choose LAN and connection speed fast in Options") is the old launcher's setup, not the in-game Options screen.

## 2. Direct3D and Glide

**The choice (Observed in the code).** `LoadSettings` (Rust, `main_loop.rs`): the renderer is OpenGL unless the registry's `Video Card 0`
contains "3DFX" (Glide) or "Direct 3D", or the command line has `-direct3d`. The 64-bit exe answers `Video Card 0` from `[Display]
Renderer`: `Direct3D` gives "Direct 3D (SummonerFix)", `Glide` gives "3DFX Glide (SummonerFix)" (`registry.rs`, `query_config_value`).
SummonerFixConfig's Display window lists OpenGL, Vulkan, Direct3D and Glide (`src/summonerfix-config/config.c`, `k_renderers`), and only
Vulkan is marked "64-bit builds only". Not OpenGL means full screen (`gr_init` mode 201: a topmost popup the size of the screen) unless
`[Display] Windowed=1`.

**What Windows gives a 64-bit process (Observed 2026-12-23, a 64-bit probe built with llvm-mingw, no window, no cooperative level).**
`ddraw.dll` loads; `DirectDrawEnumerateA` lists "Primary Display Driver"; `DirectDrawCreateEx` succeeds; **`QueryInterface(IID_IDirect3D7)`
returns `0x80004002` (`E_NOINTERFACE`)**; `d3dim700.dll` does not load (it is in `SysWOW64` only); `glide2x.dll` and `glide3x.dll` do not load
(error 126).

**So, in the game (Inferred, not run: it ends in a modal box, and without `Windowed=1` it first covers the screen).** Direct3D:
`gr_d3d_init_device` > `d3d_enumerate_ddraw_devices` fails at that `QueryInterface` and returns no device, so `VSDK_ERROR` "No Direct3D devices
found!" (`DebugError` in a loop). Glide: `glide_load_dll` fails, so "Glide DLL not found!". Proposed as an optional run in the owner's desktop
block (`R15\lead\desk3.md`), with `Windowed=1`, if the lead wants it observed.

## 3. Who calls into multiplayer, Direct3D and Glide (Observed, the `--retire` 80 census, `retire80.tsv`)

**Multiplayer: 95 live functions are called from outside it** (callers: ui_core's glue 41, Rust data 15 (the game state table), char_harm 5,
goals_doors 4, ai 4, inventory 3, main_loop 3, and 18 more):
- **run in single player** (Observed in the callers' code or their names; the stub cannot drop them): the start-up bitmap loaders of the
  multiplayer screens, `mp_charcreate_load_bitmaps`, `gamecreate_load_bitmaps`, `gamelist_load_bitmaps`, `mp_levelselect_load_bitmaps`,
  `pxochat_load_bitmaps` (`ui_core_cb_global_init`, every start) and `itemtrade_load_bitmaps`, `chat_reset` (`ui_core_cb_load_all`): they
  take bitmap handles, so dropping them renumbers every later bitmap (Inferred; FileTrace and GrTrace would show it). `ui_screen_stop_player`
  (`game/new_multi.cpp`, from six side panels), `elevator_popup_frame`, `container_spawn_loot` (loot from the dead), `door_find_by_mesh`,
  `door_pick_by_mesh` (`multi_door.cpp`, door clicks), `nw_init_networking` and `pxo_read_config_thunk` (boot), `multi_do_frame`,
  `mp_game_frame`, `mp_level_start`, `mp_player_file_load` (called every frame or level; each tests the multiplayer state inside, Inferred
  from the names and the census's callers: to be read);
- **multiplayer only** behind the caller's own test: the packet senders (`mp_send_*`, `mp_broadcast_*`: hp, ap, xp, status, paths, walk,
  attack, boss moves, summons, equipment, trade), `mp_spell_cast_sync`, `mp_summon_*`, `mp_respawn_and_notify`;
- **the screens**: the init / frame / draw / leave / mouse_in_panel quintets of charselect, gamecreate, gamelist, levelselect, pxochat,
  itemtrade, the chat, and the game states 6 (`mlayout`), 10 to 14 in `gameseq_state_table`.

**Direct3D and Glide: 51 live functions called from outside**, almost all through gr2d's glue (`gr2d_cb_other_*`, 42: init, close, flip,
clear, bitmap, line, tmapper, fog, gamma, page-in ...), plus `levelrender_draw_list_d3d` / `_glide` (game_levelrender, the two bodies of
the plan's "still to port"), `ca_mesh_cb_d3d_set_state` / `glide_tcache_set`, `vfx_lines_cb_back_line_3d`, main_loop's depth-test pair.

## 4. The stub layer (proposal)

Rust module `mp_stubs` and `gr_legacy_stubs` in the crate, defined with `retired_multiplayer` / `retired_gr_legacy` (cargo) and
`RUST_MULTIPLAYER_RETIRED` / `RUST_GR_LEGACY_RETIRED` (C++), so `--rust` and `--rust-check` keep the C++ (the owner's rule of 2026-12-17).

| Entry point | The stub | Why |
|---|---|---|
| `nw_init_networking(port)` | reads `ConnectionSpeed` as now and sets `nw_network_status` from it, but never `WSAStartup` / `nw_init_socket`; `nw_networking_ok` 0, `nw_winsock_started` 0 | keeps the menu's three outcomes reachable; no socket, so no firewall prompt |
| `mainmenu_check_network` (Rust today) | unchanged; with WinSock never started it can only show the existing boxes | **the place for the player message later**: a fourth branch before the status test that shows a box with a new text ("Multiplayer is not available in this version"), title 773 "Network", one Ok, `mainmenu_check_network_cb` as its callback (the box machinery of `ui_message_box_show` exists). Until then: status 3 (fast, WinSock not started) shows the box with text 775, status 0 the one with text 774 |
| `gameseq_state_table` slots 6, 10 to 14 | Rust functions that log once ("multiplayer state N not available") and `gameseq_set_state(1)` (back to the menu) | unreachable once WinSock never starts; a guard, not a feature |
| the start-up bitmap loaders, `chat_reset` | **ported** (load the same files in the same order), not stubbed | bitmap handle numbering, single player |
| `ui_screen_stop_player`, `elevator_popup_frame`, `container_spawn_loot`, `door_find_by_mesh`, `door_pick_by_mesh`, `multi_do_frame`, `mp_game_frame`, `mp_level_start`, `mp_player_file_load`, `pxo_read_config_thunk` | **ported**, with their multiplayer branches reduced to the single-player result (each one read first) | reached in single player |
| the senders `mp_send_*`, `mp_broadcast_*`, `mp_spell_cast_sync`, `mp_summon_*`, `mp_respawn_and_notify` | return at once (and the value the single-player path would see: `mp_summon_try_claim` true, as the local claim) | callers test multiplayer first; a stub that is reached is logged once |
| the multiplayer screens' five functions each, the chat's frame and draw | log once, do nothing; `mouse_in_panel` 0 | unreachable without state 10 |
| the multiplayer data (352 live objects) | the few the ported functions read, in Rust (`nw_network_status`, `mp_local_type` style flags); the rest go with their code | |
| `[Display] Renderer=Direct3D` or `Glide` (in `registry.rs`'s `Video Card 0` answer) | the 64-bit build answers "OpenGL (SummonerFix)" for both and logs one line ("Direct3D / Glide are not available in the 64-bit build; OpenGL is used") | the game starts instead of stopping in a box; later the same player message route as multiplayer could show it once |
| `-direct3d` on the command line | ignored the same way (logged) | |
| `gr2d_cb_other_*`, `levelrender_draw_list_d3d` / `_glide`, `ca_mesh_cb_d3d_set_state`, `ca_mesh_cb_glide_tcache_set`, `vfx_lines_cb_back_line_3d`, `gr_d3d_invert_depth_test` / `restore` | one Rust stub each that logs once and returns (0, false, or nothing) | unreachable with the renderer fixed to OpenGL / Vulkan |

A behaviour change for the player either way (Inferred): today Direct3D or Glide stops the 64-bit game in an error box; with the stub it
runs in OpenGL. The owner decides whether the done exe may differ there from the C++ build; the golden traces are all OpenGL or Vulkan, so
they cannot see it.

## Open

- Each "ported, single-player branch" function above is to be read before the stub lane starts (Inferred from names and callers so far).
- The player message's text and its string id (a new entry after the game's table, or a hard-coded English line with the others' style):
  owner, later (2026-12-23).
- Run, if wanted, in the desktop block: `Renderer=Direct3D` and `Glide` with `Windowed=1` on the C++-side exe, to observe the error boxes.
