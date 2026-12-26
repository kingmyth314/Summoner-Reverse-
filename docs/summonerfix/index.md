---
title: SummonerFix
nav_order: 4.5
has_children: false
---

# SummonerFix
{: .no_toc }

1. TOC
{:toc}

**Summary:** SummonerFix is our own open-source replacement for Timeslip's patch: a
`dinput.dll` proxy plus `summonerfix.ini` placed next to `Sum.exe`. It makes the game start
on Windows 11 without the original launcher, using the game's built-in but never-enabled
OpenGL renderer. The game keeps its native 1024x768 layout, and the image is scaled to fill a
borderless fullscreen window (4:3, centred), with the 3D world rasterised at the monitor's
native resolution. **Status (2026-10-14):** user-tested on Windows 11 at 2560x1440: key and mouse rebinding, the config app, Alt+Tab,
widescreen (`GameWidth=1366`), shops, looting, and the optional zoom and range settings all work. Fast mode (toggle,
"FAST x3" badge), the cutscene-uptime fix and the save-thumbnail fix were verified in agent mode. Earlier play-tests
confirmed 120 FPS at 1:1 game speed.

{: .important }
*Updated 2026-12-21:* SummonerFix stays the patch for the original `Sum.exe`. The 64-bit player build has its features in its own
source, and the owner decided on 2026-12-20 that after the Rust port's switch SummonerFix is incorporated directly into the game's own code
([The full Rust port](../future/rust-full-port.md)). Whether a separate DLL for the original exe is still kept then is **Unknown**.

![The HUD at the left of a 1366-wide game](../assets/screens/widescreen-hud-off.jpg)
*The original `Sum.exe` with SummonerFix at a game width of 1366, `CenterHud=0`: the interface stays in the left
1024 pixels. 2026-11-03, OpenGL, a test save.*

![The same scene with the HUD centred](../assets/screens/widescreen-hud-on.jpg)
*The same with `CenterHud=1` (the default): the HUD centred, the 3D world full width. 2026-11-03.*

**Windows 11 Smart App Control.** When Smart App Control is on (Windows Security, App & browser control), Windows refuses to load unsigned DLLs such as SummonerFix's `dinput.dll`, and may refuse to start freshly built or downloaded programs such as the [save editor](../save-editor.md) (a fresh build was refused on 2026-10-21, while the config app ran). The DLL is refused **silently**: the game starts, but without SummonerFix (original speed, no OpenGL fix, no fixes). The Code Integrity event log shows the block (event 3077, error 4551 for `LoadLibrary`). Seen on the development PC on 2026-10-21, when Smart App Control left its evaluation mode by itself. The choices are the player's: turn Smart App Control off (Windows cannot turn it back on without a reset) or play without SummonerFix. A release signed with a code-signing certificate from a trusted authority would avoid it (a self-signed one does not). Since 2026-10-21 `SummonerFixConfig.exe` checks for it at start-up (`HKLM\SYSTEM\CurrentControlSet\Control\CI\Policy`, `VerifiedAndReputablePolicyState` = 1) and says so in a warning, tested on a PC where it was on.

**Signing options (researched 2026-11-01, undecided).** Only a signature that chains to a trusted certificate
authority gets past Smart App Control; a self-signed certificate does not. The candidates, for SummonerFix's own files
only (`dinput.dll`, `SummonerFixConfig.exe`, the save editor; never the rebuilt game exes, see
[Public release](../public-release.md)):
- **SignPath Foundation:** free for open-source projects with an OSI licence and a public repository. The releases
  must be built by CI (GitHub Actions) so the signed file can be traced to a commit; the publisher shown is SignPath
  Foundation.
- **Azure Artifact Signing** (formerly Trusted Signing): about $10 a month; individuals only in the US and Canada, and
  onboarding was restricted at times in 2026 (**Unknown**: the current price; Microsoft's pages disagree).
- **A traditional code-signing certificate** from a certificate authority: a few hundred dollars a year, on a hardware
  key or a cloud service.

Even when signed, SmartScreen may warn on downloads for a few weeks while the files gain a reputation.

Source: `src/summonerfix/`. Build: `tools/build-summonerfix.ps1 [-Install]` (LLVM-MinGW,
`i686-w64-mingw32-gcc`). Test harness: `tools/test-run.ps1`.

## How it works

Sum.exe imports `DINPUT.dll!DirectInputCreateA`, so Windows loads `dinput.dll` from the game
folder before any game code runs. `DllMain`:

1. Reads `summonerfix.ini` and starts `summonerfix.log`.
2. Checks the v1.40 signature (`0x8B52106A` at `0x53983f`). On another build, it applies no
   fixes and only forwards DirectInput.
3. Hooks Sum.exe imports and applies guarded byte patches. Each patch verifies the
   original bytes first and logs a skip if they differ.

`DirectInputCreateA` forwards to the system `dinput.dll` (`SysWOW64`). Sum.exe v1.40 never calls it: the mouse
always runs in cursor mode ([Mouse](../sum-exe/vsdk-gr.md#mouse-0x500a30-0x501468)), so the import only serves
to get the proxy loaded.

## Fixes

| Fix | Mechanism | Why |
|---|---|---|
| No launcher needed | IAT hooks on `RegOpenKeyExA`, `RegCreateKeyExA`, `RegQueryValueExA`, `RegSetValueExA`, `RegDeleteValueA`, `RegDeleteKeyA`, `RegCloseKey` | The launcher can't detect modern cards, so the registry key stays empty. Display and sound values now come from the ini, and values the game writes are kept in ini `[Registry]`. Other keys pass through. See [Video settings](../sum-exe/video-settings.md). |
| Game resolution | `GameWidth`/`GameHeight` (default `Auto` since 2026-10-24: 768 high at the screen's shape; before, 1024x768); other sizes are written into resolution-table slot 2 (`0x580e48`, `0x580e4c`) | `LoadSettings` only accepts sizes in the table. Keep 1024x768: UI, clip rectangles and menus are laid out for it |
| OpenGL renderer | `0x43da64`: `BF 67` -> `BF 68` (`MOV EDI, 0x68`) | The default renderer is Glide; the OpenGL renderer `0x68` is never selected by the game |
| Windowed mode | `0x43db45`: `68 C9` -> `68 C8` (`PUSH 200`), always for OpenGL | `gr_opengl.cpp` refuses fullscreen mode 201 |
| Fullscreen output and scaling | Hooks on `SetWindowLongA`/`SetWindowPos` (only calls from `GrInit`), `glViewport`, `SwapBuffers` | See [Display scaling](#display-scaling) |
| Mouse mapping | Hooks on `ScreenToClient` (game poll at `0x500b50` in [`mouse_update`](../sum-exe/vsdk-gr.md#mouse-0x500a30-0x501468)) and `ClientToScreen` (cursor warp at `0x500ca7`) | Converts window pixels to game pixels and back |
| Correct 3D aspect | Hook on `GetSystemMetrics` for calls from `GrInit` | Windowed `GrInit` takes the aspect from the desktop (16:9) instead of the game's 4:3 |
| 2x game speed | `CALL SleepMs` at `0x5015bc` -> `FrameSleep` | See [Frame limiter](#frame-limiter-2x-speed) |
| Cutscenes skip after ~24.9 days of uptime | IAT hooks on `timeGetTime` and `GetMessageTime` return time since start-up (both rebased by the same amount, because `0x509880` subtracts one from the other for key timing) | `cutscene_sequence_update` subtracts its start time as a signed 32-bit value; see [Timing bugs](../sum-exe/timing-bugs.md#2-cutscene-timer-sign-bug-249-day-uptime). Tested 2026-10-14 in agent mode: with `[Debug] FakeUptimeDays=30` the new-game intro is skipped within 2 s (the reported bug), and with the fix it plays normally |
| Crash on Start New Game without sound (`bugfix.c`) | `mov eax, [esi+0xc]; test eax, eax` at `0x55c5db` in `ds_channel_release` -> `CALL` to a stub that returns -1 (no stream) unless `ds_init` finished (flag byte `0x2f8f73c` = 1) | When DirectSound cannot start (`DirectSoundCreate` fails, e.g. no audio output device connected), `ds_init` returns before `ds_init_channels` and `snd_stream_init`. The channel records stay zero and the stream lock (`0x2fbd998`) is never initialised. The level start then calls `ds_channel_release`, takes stream index 0 as valid and enters the zeroed lock: Access Violation in ntdll (write to `0x14`). Found 2026-10-14 in agent mode with every audio endpoint disconnected: the crash happened on every try, at 1024 and 1366. With the fix the intro cutscene plays. With sound working nothing changes. With `Soundcard=No Sound` a new game also starts (tested). That setting never had the bug: it sets `snd_disabled`, so no `ds_*` code runs. The bug is that `snd_init` skips setting `snd_disabled` when `ds_init` fails; see [Sound and music](../sum-exe/sound.md#start-up) |
| Low textures on a fresh install with OpenGL (`bugfix.c`) | `mov eax, 8` at `0x507a03` in `gr_get_video_memory_mb` -> `mov eax, 64` | The OpenGL back end reports a constant 8 MB of video memory. Its only caller, `summoner_cfg_load`, turns on reduced textures when `summoner.cfg` is missing or shorter than 64 bytes and the value is 8 or less, so a first start under SummonerFix chose low-resolution textures until the player saved the options. The patch applies (log, 2026-10-15); the texture choice was not tested, because that needs a missing `summoner.cfg`. See [Bugs in the original game](../sum-exe/game-bugs.md) K64 |
| World sounds at the sfx volume squared (`bugfix.c`) | `fld` / `fdiv [esi+0x28]` / `fstp` at `0x52156e` in `snd_play_3d` -> `CALL` to a stub that divides out the sound's group volume too | Without DirectSound3D (the default `Soundcard=DirectSound`) the game removed only the sound's own volume before `snd_play` multiplied group * sound volume in again, so footsteps, hits, spells and doors played at the sound-effects slider squared (0.5 gave 0.25). Now the slider is linear, as with DirectSound3D ([K260](../sum-exe/game-bugs.md)) |
| Brightness under OpenGL (`gamma.c`) | `SwapBuffers` hook: copy the frame to a texture and draw it back through `pow(c, 1/gr_gamma)` with a GLSL shader; fallback `SetDeviceGammaRamp` from `gr_gamma_ramp` (`0x25d8e0c`), restored when the window is not in front and at exit | The options screen's brightness slider and the `gamma` command did nothing under OpenGL ([K90](../sum-exe/game-bugs.md)). Nothing runs at gamma 1.0. `[Display] Brightness=Auto` (default), `Shader`, `Ramp` or `Off` |
| Flickering strip right of centred menus (`display.c`) | `Hook_SwapBuffers` clears the game area right of the 1024-wide layout on menu screens | With a wide `GameWidth` the menus are centred and that strip is part of the picture; the game never clears it, so old frames of the last level flickered there after a cutscene ([K280](../sum-exe/game-bugs.md)) |
| Print Screen above 1024 rows (`gameopts.c`) | With `GameHeight` above 1024, `Print_screen_as_targa` (`0x5fc022`) is set at start-up | `jpeg_write_file` keeps one row pointer per line in a 1024-entry stack table, so a taller JPEG screenshot overwrites its return address ([C290](../sum-exe/game-bugs.md)); the Targa writer goes row by row. Not tested in game |
| Robe of Restoration heals the attacker (`bugfix.c`) | `mov ecx, [ebp]` at `0x467b0f` in `combat_trigger_reflex_ability` -> `mov ecx, eax; nop` | In single player an armour's beneficial triggered spell targeted the attacker, so the robe healed the enemy that hit Rosalind ([G300](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Save over a save without the question (`bugfix.c`) | `mov eax, [saveload_selected_row]` at `0x426340` in `saveload_try_save` -> `CALL` to a stub returning `selected_row + saveload_scroll_pos` | With the save list scrolled, saving on the top row overwrote an existing save without "Overwrite existing savegame?"; the other rows asked about the wrong entry ([G4](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Phoenix Inferno hits its target once per member (`bugfix.c`, `[Fixes] PhoenixInferno`) | `phoenix_special_strike`: `esi` (the target) -> `ebx` (the loop member) in the three distance loads (`0x499900`, `0x499906`, `0x49990c`), the effect target (`0x499933`) and the hit (`0x499951`) | The Inferno compared the target's distance once per party member, hit the target that many times and knocked the whole party down ([G215](../sum-exe/game-bugs.md)). Reproduced and checked in game with `[Debug] TracePhoenixInferno` |
| No hit effect on metal characters (`bugfix.c`) | `cmp edi, 1; jne` at `0x466a0c` -> `cmp edi, 2; ja`; the stone / ice test at `0x466a2f` -> `jmp 0x466a39` | Hits on the Brass, Broken Brass, Steel and Iron Golems showed nothing, because only flesh, stone and ice spawned an effect. Now every skin that the game names an effect for shows one: blood for flesh and leather, sparks for stone, ice and the metals ([K20](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Choice popup rows 5 px above their text (`bugfix.c`) | `mov esi, [4*edx + 0x57ef70]; add esi, ecx` at `0x4139b3` -> `CALL` to a stub that also adds the title gap (`0x57ef7c`) | In the multiplayer "You have died." popup and the two PXO popups, the bottom of each entry selected the next one ([K170](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Luminar beam crash on a target that is gone (`bugfix.c`, `[Fixes] LuminarBeamTarget`) | The `character_add_hp` call at `0x4ca502` in `luminar_beam_hit` -> `CALL` to a stub that returns 0 when ECX (the target) is NULL | When the beam's target died or disappeared before the impact, the hit called `character_add_hp` on a NULL pointer and the game crashed ([C250](../sum-exe/game-bugs.md)). Reproduced and checked in game with `[Debug] LuminarBeamTargetGone` |
| Mist Elemental crash when a cutscene starts (`bugfix.c`, `[Fixes] SummonStashNoMove`) | `mov esi, [eax+0x6d0]` at `0x448072` in `summon_stash_for_cutscene` -> `CALL` to a stub that, when the summon has no current move, resumes at `0x4480cc` (after the emerge fast-forward and its trigger loop) | Before a cutscene the game finishes a summon that has not emerged yet through its emerge move; the Mist Elemental has none, so the fast-forward read the move through NULL and the game crashed ([C317](../sum-exe/game-bugs.md)). Added 2026-10-21; built and reviewed, **not yet run in game** (Smart App Control, below). *Run 2026-11-10 (Observed):* the original exe in the Khosani stronghold (`pt-31`), `summon 45` and one second later `callstr 4361d0 Nar-KhosaniStronghold`: with `[Fixes] Enabled=0` the access violation at `0x44807e` as before; with the fix on the cutscene plays and the game goes on. The 64-bit player build (`FIXED_BUILD`) plays the same cutscene without a crash |
| Control jumps to the first member when a summon goes (`bugfix.c`, `[Fixes] SummonKeepsLeader`) | `mov edi, [party_list]` at `0x4335d9` in `party_remove_player` -> `CALL` to a stub that returns the list head (loop skipped) in single player while another record leads | Removing any party record handed control to the first living member, so a summon that died or was banished took control away from the hero the player had selected ([G8](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Spell cooldowns are the record number (`bugfix.c`, `[Fixes] SpellRecoveryTimes`) | `mov [esi-N], bp` -> `mov [esi-N], ax` at `0x47a49c`, `0x47a4c1`, `0x47a50b` in `spells_parse_table` | The parser stored the spell's record number instead of `+Recovery time:`, `+AI Recovery time:` and `+Loop Time:`, so fireball recovered in 26 s instead of 20 ([G12](../sum-exe/game-bugs.md)). The parsed values were checked in game, fix off and on; changes the balance |
| Loose gold pile holds 1 gold after a load (`bugfix.c`, `[Fixes] GoldPileAmount`) | `lea ecx, [esp+0x50]; push 1` at `0x4d33be` in `savegame_read_item_objects` -> `CALL` to a stub that pushes the pile's saved amount | The loader skipped the amount it had saved and created every loose pile with 1 gold ([G40](../sum-exe/game-bugs.md)). Reproduced and checked in game (`goldpile`, save, load, pick up) |
| A warning box resumes a paused game (`bugfix.c`, `[Fixes] MessageBoxPause`) | The `game_pause` call at `0x413f96` in `ui_message_box_show` and the `game_unpause` call at `0x414034` in `ClearFrameFlag5bd504` -> `CALL`s to stubs that unpause only when the box itself paused | A "Cannot save..." warning shown while the player had paused the game resumed it when closed ([G170](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Canis takes 100 gold for "10 gold pieces" (`bugfix.c`, `[Fixes] CanisTenGold`) | `sub eax, 0x64` -> `sub eax, 0x0a` at `0x4f124d` in `ls_lenele2ab_action` | The payoff topic in occupied Lenele offered 10 gold and took 100 ([G301](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| The King of Talas does not appear in Saanavarh until late in act 4 (`bugfix.c`, `[Fixes] TriggeredShow`) | the show/hide case at `0x4dd470` in `script_entry_start` -> `JMP` to a stub | In the v4 and v5 scripts his script hides him when the level loads and his trigger flag only switches the AI, so the quest could not end before the v6 stage ([G313](../sum-exe/game-bugs.md)). A hide for a character whose trigger flag is set now shows him. Reproduced and checked in game (2026-11-09) |
| AI healer's Bless candidates counted twice (`bugfix.c`, `[Fixes] AiBlessCount`) | The first `inc ebx` at `0x49395c` in `ai_group_think_caster` -> `nop` | Each unblessed member counted twice, so an AI healer cast Protect as soon as two members needed it, and with four needy members the count ran past its six-entry stack list into saved registers and the return address ([C210, G212](../sum-exe/game-bugs.md)). The doubled count was seen in game (5 for 4 members) and was 1 with the fix; the crash itself was not reached |
| A burning area whose caster is gone switches off the rest (`bugfix.c`, `[Fixes] AreaCasterGone`) | `je 0x48b5a1` -> `je 0x48b581` at `0x48b40a` in `fx_frame` | When the caster of one fire / blizzard / dark wall area was removed (a summon that left), the loop over the areas ended there, so every later area stopped burning and its status was cured ([G270](../sum-exe/game-bugs.md)). Reproduced and checked in game (`firewall`, `kill_summon`) |
| Support AI drops the target it picked (`bugfix.c`, `[Fixes] SupportAiTarget`) | `add esp, 0x10` -> `jmp 0x493564` at `0x49354a` in `ai_group_think_style1` | After ordering an attack on the enemy it chose, a Support member (Flece by default) fell through to the "first enemy" order, which replaced it with a random enemy ([G211](../sum-exe/game-bugs.md)). Seen and checked in game with `[Debug] TraceGroupAttack` |
| Detection cone the wrong way round (`bugfix.c`, `[Fixes] DetectionCone`) | `jne` -> `je` at `0x493c5c` in `ai_group_collect_enemies` | Beyond detection range, party AI members (in practice summons with a wide field of view) noticed enemies outside the 45-degree cone ahead and not those inside it ([G210](../sum-exe/game-bugs.md)). Reproduced and checked in game with `[Debug] TraceDetectCone` |
| Leech does nothing in single player (`bugfix.c`, `[Fixes] LeechDrain`) | `fstp [ebp-0x24]; jmp 0x45fe7b` at `0x45f47d` (case `0x3e` of `living_entity_get_hit_by_spell`) -> `jmp` to a stub that drains the amount from the target into the source and resumes at `0x45fed8` | The leech special ability (Blood Elemental, Crystal Rokhul, Joseph's Wraith) computed `power x 0.05 x level` and then lost it to a dice roll of 0 dice ([G100](../sum-exe/game-bugs.md)). Leech now drains that much HP from the creature hit into the attacker. Reproduced and checked in game (`spellhit`) |
| Conversation "more" / "end" lit far from the mouse (`bugfix.c`, `[Fixes] ConversationHover`) | `mov edx, [esp+h]; add ecx, edx; cmp eax, ecx` -> `add ecx, [esp+h]; cmp [esp+y], ecx` at `0x4d6fe8` and `0x4d707c` in `dialogue_topic_entry__draw` | The hover test compared the mouse x with the entry's bottom edge, so "more" and "end" lit up anywhere below them ([K292](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Scrolled save list shows the scene for its top row (`bugfix.c`, `[Fixes] SaveListThumbnail`) | `test al, al; je; test ebx, ebx; jle` at `0x425c61` in `saveload_load_thumbnail` -> `CALL` to a stub that tests the entry (0 = `<New Savegame>`) + `jle`; `mov eax, [saveload_selected_row]` at `0x426fda` in `saveload_draw_thumbnail` -> the G4 stub (row + scroll) | In save mode both used the visible row, so with the list scrolled the top row's save showed the current scene ([K5](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Zane's encounter overwritten (`bugfix.c`, `[Fixes] ZaneEncounter`) | `mov ecx, edx; and ecx, 3; rep movsb` at `0x4fca1b` in `ls_worldmap1_pick_encounter_stage4` -> `jmp` to a stub that finishes the copy and returns through `0x4fcae1` | At game stages 4-8 on grassland, Zane's 50 % encounter roll had no return and the general rolls replaced it ([G6](../sum-exe/game-bugs.md)). Reproduced and checked in game (`call0`, 40 picks: 4 before, 19 after) |
| Mounted-rider test reads the wrong stage (`bugfix.c`, `[Fixes] MountedRiders`) | `boss_species_mounted_stage` (`0x4a2480`) -> `jmp` to a replacement that reads `phoenix_stage` for the Phoenix and the Ghost's stage (`0x2480310`) | The party AI's "target is a mounted rider" test read the Serpent's stage for the Phoenix and never saw the Ghost as mounted ([G32](../sum-exe/game-bugs.md)). Checked by calling the function in game, fix off and on |
| Boss music never switched (`bugfix.c`, `[Fixes] BossMusic`) | `mov byte [ls_liangshan_phoenix_dead_done], 1` at `0x4f49be` and the two `mov byte [..._done], bl` at `0x4f9f2e` -> `CALL`s that preset the bytes from the saved flags | The Ikaemos upper hall never started the Boss music for the Priest King or put its own track back after him, and Liangshan kept the Boss music after both riders died ([K130, K150](../sum-exe/game-bugs.md)). Reproduced and checked in game with `[Debug] TraceMusic` |
| Testing: music (`trace.c`) | `[Debug] TraceMusic=1` moves `music_play`'s prologue (`0x469080`) into a stub that logs the track index and its `music.tbl` name | Used for K130 / K150; off by default |
| Ring power of exactly 60,000 (`bugfix.c`, `[Fixes] RingSixtyThousand`) | `jle` -> `jl` at `0x447390` (`character_can_use_summon`) and `0x45023a` (`ring_check_summon_unlock`) | A ring that reached exactly 60,000 never announced its new summon, and its pop-up listed the summon one gain before it could be cast ([K100](../sum-exe/game-bugs.md)). Reproduced and checked in game (the unlock message) |
| The 33rd map label overwrites the first (`bugfix.c`, `[Fixes] MapLabelLimit`) | `xor eax, eax; ret` -> `or eax, -1; ret` at `0x430245` in `automap_label_alloc` | With all 32 labels used, the allocator returned label 0 instead of "none", so a new label replaced the first one ([K6](../sum-exe/game-bugs.md)). Checked by calling the allocator in game |
| Shop category buttons in sell mode (`bugfix.c`, `[Fixes] ShopCategoryButtons`) | `mov eax, [buysell_list_count]` at `0x404f98` (sell branch of `buysell_category_first_index`) -> `jmp` to a stub that returns the first shown row of the category | In sell mode the category buttons used the shop's buy list: they jumped to the wrong row and stayed enabled for categories the party had nothing in ([K3](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Inventory category buttons in identify mode (`bugfix.c`, `[Fixes] InventoryCategoryButtons`) | `mov eax, esi` at `0x41543e` (identify branch of `inventory_category_first_index`) -> `jmp` to a stub that turns the party-inventory index into its row among the unidentified items | In identify mode the category buttons used the party-inventory index as a row of the shorter unidentified list, so they jumped too far down ([K4](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Ambient sounds on level changes (`bugfix.c`, `[Fixes] AmbientSounds`) | `inc esi` at `0x4cccc9` in `level_script_leave` -> `nop` | The ambient-sound removal loop removed by an index into a table that shrinks, so every level leave freed only half the emitters; after a few town visits the 128 `sound_emitters` were full and levels lost ambient sounds ([K110](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Container scrollbar (`bugfix.c`, `[Fixes] PickupScrollbar`) | `mov [pickup_thumb_h], reg` at `0x4208f8` and `0x420943` -> `call` a stub that stores track x page / items | The pickup screen's thumb was always as tall as the track, so a scrolled container list drew it past the bottom ([K12](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Edge turn after a drag (`bugfix.c`, `[Fixes] EdgeTurnAfterDrag`) | `mov [0x5fccb7], al` at `0x4346f1` -> `call` a stub that swaps the held-drag byte and returns last frame's bit; `mov al, [0x5fccb7]` at `0x43470a` -> reads that copy | The block that should hold the edge camera turn back after a drag released at the screen edge tested the bit it had just stored and never engaged ([K191](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Loot highlight colour (`bugfix.c`, `[Fixes] LootHighlightColour`) | `mov ecx, [0x594430]` at `0x43a62e` -> `[0x59442c]` | The 5-second highlight of dropped loot read its blue from the string "gold" next to the colour, which the renderers turn into 0, so it flashed yellow instead of pale gold ([K61](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Knock-down message (`bugfix.c`, `[Fixes] KnockDownMessage`) | `mov eax, [esi+0x4c] ; mov ecx, [cur_character]` at `0x47431b` in `ai_knock_down_local` -> `call` a stub that makes the current-character test fail when `ai_set_mode` refused | "Knocked Down!" showed for a character who kept casting and stayed up ([K80](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Long game folder path (`bugfix.c`, `[Fixes] LongInstallPath`) | `mov ecx, file_zero_vector` at `0x512e0b` in `file_init` -> `call` a stub that replaces an `install_path` of 64+ characters with its 8.3 short form | The game joins its folder path and file names in 128-byte buffers, so a folder path of 116+ characters crashed it at start-up ([C310](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Effect slot spell (`bugfix.c`, `[Fixes] EffectSlotSpell`) | `fx_new`'s tail at `0x48c461` -> also `mov [eax+0xa8], edx` (-1) before the `ret`, in its padding | A status holder or item effect that reused the object of a burnt-out fireball or wall of fire kept that spell, so the party AI (and Pyrul and Murod) saw a fire burning and did not choose fireball ([G271](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Enemy area-spell distances (`bugfix.c`, `[Fixes] AreaSpellDistances`) | `mov ecx, [esp+0x10] ; mov [ebp], eax` at `0x4bfdbd` in `ai_combat_cast_frame` -> `call` a stub that also stores `distance(caster, target)` at `+4` | Enemy casters chose meteor storm and inferno by a distance field that was never written ([G241](../sum-exe/game-bugs.md)). Reproduced (traced) and checked in game |
| Testing: enemy area spells (`trace.c`) | `[Debug] TraceAreaSpell=1` moves `ai_consider_area_spell`'s prologue (`0x4befe0`) into a stub that logs, for casters outside the party, the spell, its range and each candidate's distance field next to the real distance | Used for G241; off by default |
| Spell hit sound position (`bugfix.c`, `[Fixes] SpellHitSoundPosition`) | `mov ebx, [esp+0x150]` at `0x47c74c` in `spell_cast_execute` -> `call` a stub that first sets the hit-sound position to the target character, the target point or the caster | Curse, wrath of god, the meteor storms, banish summon and other spells played their hit sound at a leftover stack position ([K300](../sum-exe/game-bugs.md)). Reproduced (traced) and checked in game |
| Testing: spell hit sounds (`trace.c`) | `[Debug] TraceHitSound=1` moves `spell_play_hit_sound`'s prologue (`0x47e020`) into a stub that logs the spell, the sound's position and the current character's position | Used for K300; off by default |
| Map labels at 128 (`bugfix.c`, `[Fixes] MapLabelsFull`) | `jge` at `0x4d13ca` (`savegame_automap_label_remove`) and `0x4d1526` (`savegame_automap_labels_reset_level`) -> `nop` | With 128 labels saved over all levels, removing a label returned at once, so deletes and edits were not saved ([K40](../sum-exe/game-bugs.md)). Checked by function call |
| AI support pick (`bugfix.c`, `[Fixes] SupportSpellPick`) | `xor ecx, ecx ; test esi, esi ; jle` at `0x4beb46` in `ai_choose_support_spell` -> `jmp` a stub that picks by running sum and continues at `0x4beb6e` | AI healers compared one random number with each candidate's own share, so with two hurt members they cast nothing about half the time ([G229](../sum-exe/game-bugs.md)). Reproduced and checked in game. Party healers always pick; enemy healers keep the game's pick and, when it picks nobody, get the running-sum pick half of the time |
| Primary sound buffer (`bugfix.c`, `[Fixes] PrimarySoundBuffer`) | `ds_init`'s failure branch at `0x55c2d5` -> `jmp` a stub that retries the primary buffer without 3D on the same DirectSound object, or releases it and returns -1 | When the primary buffer could not be created, `ds_init` released DirectSound and called through the NULL pointer (3D) or set the format of a missing buffer: a crash at start-up ([C2](../sum-exe/game-bugs.md)). Reproduced with `[Debug] FakePrimaryBufferFailure` and checked |
| Timer frequency (`bugfix.c`, `[Fixes] QpcFrequency`) | The game's `QueryPerformanceFrequency` / `QueryPerformanceCounter` imports -> hooks that shift both values right until the frequency is below 2^31 (only on PCs that report 2^31 Hz or more) | `timer_init` keeps the low 32 bits of the frequency, so a 4.29 GHz or faster timer made the game run many times too fast ([G2](../sum-exe/game-bugs.md)). Reproduced with `[Debug] FakeQpcFrequency` and checked |
| Screenshot numbers (`bugfix.c`, `[Fixes] ScreenshotNumbers`) | `mov eax, [esp] ; lea ecx, [esp+0x258]` at `0x4325ad` in `screenshot_save` -> `call` a stub that returns 1 + the largest `screenN` in the game folder | The number came from the name that sorts last, so from `screen1000` on, or with a file such as `screenshot.jpg`, each screenshot overwrote the previous one ([K193](../sum-exe/game-bugs.md)). Reproduced and checked in game |
| Effect search guard (`bugfix.c`, `[Fixes] EffectSearchGuard`) | `mov eax, [esi+0xa0] ; mov ecx, [eax+8]` at `0x48d674` in `fx_disable_by_effect_name` -> `call` a stub that skips objects without an instance; `je` at `0x48d691` -> the next object | The search read through the NULL instance of arrows, spell areas, status holders and item effects, so the Masad combat tutorial's part 2 could crash ([C272](../sum-exe/game-bugs.md)). Reproduced by function call and checked |
| Boss anchors alive (`bugfix.c`, `[Fixes] BossAnchorsAlive`) | `mov [edi], eax ; inc ebx ; add edi, 4` at `0x4c51db` (`murod_start_leap`) and `0x4c9dd0` (`luminar_teleport_out`) -> `call` a stub that skips characters flagged `0x88` | Murod's leap could land beside a dead hero ([G253](../sum-exe/game-bugs.md)). Reproduced and checked in game; `[Debug] TraceDeadAnchors` logs dead candidates |
| Murod Oni back-bite timer (`bugfix.c`, `[Fixes] MurodBackBiteTimer`) | `mov [murod_oni_current_move], edx` at `0x4c5f27` -> `call` a stub that also arms `murod_oni_timer_b` for 5 s | The timer for the backward bite was armed once, so after the first 5 s Murod Oni could switch on any think ([G252](../sum-exe/game-bugs.md)). Reproduced and checked in game; `[Debug] TraceMurodOni` logs the switches |
| Boss spell in range (`bugfix.c`, `[Fixes] BossSpellInRange`) | The `boss_counter_hit_dispatch` call at `0x467e93` -> a wrapper that skips it for a boss whose move fails `boss_move_in_range_dispatch` | The Serpent's poison and the Ghost's fear and death strikes landed although the blow was dropped as out of range ([G31](../sum-exe/game-bugs.md)). Reproduced and checked in game; `[Debug] TraceBossPlusSpell` logs each dispatch |
| Experimental: Tentacle Beast grab (`tentacle.c`, `[Experimental] TentacleGrab`, off by default) | Entry jumps into replacements of `tentacle_beast_ai_select_action`, `_ai_grab`, `_ai_release`, `tentacle_begin_sink`, `tentacle_beast_frame_hook`; the hold tick's +3.0 becomes -3.0; the G251 hit bound | The grab, hold and throw the developers switched off, made to work with its slips fixed ([Tentacle Beast grab and throw](../future/tentacle-grab.md)). Tested in game; `TentacleGrabChance` sets the percent per decision, `[Debug] TraceTentacle` logs every step |
| Decompilation work: the hybrid game (`hybrid.c`, `[Hybrid] Dll`, empty by default) | Loads a DLL made by `tools/hybrid-build.mjs` and writes a `jmp` at each function it exports (`f_<address>_<size>`); functions that SummonerFix patches, or whose callers its hooks check, stay original. `Skip` lists addresses to leave original, `Only` a file of the only addresses to replace, `Coverage=1` counts each replaced function's calls (agent command `hybridcov`), `Dual` names a file of functions checked against the original on the game's own calls (`dualcall.c`, `DualSamples`, `DualIgnore`, `[Debug] TraceDual`) | Runs the decompiled source in the real game, function by function ([Decompilation plan](../decomp-plan.md), "The hybrid game"; [Tools](../tools.md)). For development only |
| Hot button lit for one frame (`bugfix.c`, `[Fixes] HotButtonHighlight`) | `jne 0x40cf74` -> `je 0x40cf88` at `0x40cf64` in `hud_frame` | The light that a number key gives a hot button for 100 ms was cleared on the next frame, because the test cleared it while the timer was valid ([K1](../sum-exe/game-bugs.md)). Now only an elapsed timer clears it. Not yet seen in game (2026-11-10) |
| Launcher Speed tab without effect (`bugfix.c`, `[Fixes] ComputerSpeedDefault`) | `mov [config_sfx_volume], 1.0` at `0x43e295` in `summoner_cfg_load` -> `jmp 0x43e327` (past the default stores) | The registry's `ComputerSpeed` presets were overwritten by a second set of defaults before `summoner.cfg` was read ([K19](../sum-exe/game-bugs.md)). They now stay when there is no `summoner.cfg`. Under SummonerFix the value is `[Registry] ComputerSpeed=dword:0000000N` in this ini (the emulated key), not the launcher's. Not yet seen in game (2026-11-10) |
| Damage dice one short, **opt-in** (`bugfix.c`, `[Fixes] DamageDice`, off by default) | `fild [ebp+0x14] ; dec eax ; fstp [esp+8]` at `0x47f513` and `mov al, [No_resist]` at `0x47f553` in `spell_roll_amount` -> `JMP`s to stubs that roll with the die's size and negate the sum for a damage die | Damage dice rolled 0 to die-1 ([G15](../sum-exe/game-bugs.md)); with the key on they roll 1 to die, as healing does. Off by default: the designers' intent is not known. Not yet run in game (2026-11-10) |
| Blob shadow sizes, **opt-in trial** (`bugfix.c`, `[Fixes] ShadowSizes`, off by default) | the `shadow_record_add` call at `0x48769f` in `shadow_draw_character` -> a stub that changes the projector's angle and far plane | `shadows.tbl`'s sizes were loaded and never used ([K272](../sum-exe/game-bugs.md)); with the key on a character the table names gets a shadow of half width `$Radius` x `$Scale`. Not yet compared in game (2026-11-10) |
| Serpent sleep test (`bugfix.c`, `[Fixes] SerpentSleepTest`) | `mov eax, [esp+0x2c] ; and eax, 0xff ; push eax` at `0x49667f` -> `push esi` + nops | After a re-pick the mounted Serpent tested candidate 0 or 1 for sleep instead of its new target ([G213](../sum-exe/game-bugs.md)). Reproduced and checked in game; `[Debug] TraceSerpentAsleep` logs the test |
| Liangshan's fourth wave (`bugfix.c`, `[Fixes] LiangshanWave4`) | `call script_npc_is_dead` ("Orenian Samurai#w3b") at `0x4f529e` in `lsf_liangshan_flag_wave4` -> a stub that also needs `#w3a` dead (or missing from the script) | General Wentao's wave started with one samurai of the third wave still alive ([G132](../sum-exe/game-bugs.md)). Added 2026-11-10; built and reviewed, **not yet run in game** |
| Aimed attack skill (`bugfix.c`, `[Fixes] AimedAttackSkill`) | `mov ecx, [0x5fcc88]` at `0x4663c0`, `0x466468`, `0x466510` in `combat_apply_melee_hit` -> `mov ecx, [esi]` + nops | The blind / cripple / slow chance read the selected character's aimed attack skill, not the attacker's ([G13](../sum-exe/game-bugs.md)). Added 2026-11-10, **not yet run in game** |
| Gold piles saved (`bugfix.c`, `[Fixes] GoldPilesSaved`) | `cmp ebp, 0x20 ; jge` at `0x4d24e3` in `savegame_write_item_objects` -> `call` a stub that leaves the loop only when the `CONT` chunk has no room for another 16-byte pile | Piles 33 and later were not saved ([G41](../sum-exe/game-bugs.md)); the chunk holds 32 piles only with 40 full containers. Added 2026-11-10, **not yet run in game** |
| Tall bosses' height, opt-in (`bugfix.c`, `[Fixes] BossHeight`, **off by default**) | The `character_size_height` calls at `0x48496d` (health bar), `0x484bc5` (speech), `0x485476`, `0x485617`, `0x48572b` (float texts) and `0x43c6f3` (picking) -> a stub that returns `charinfo_boss_height` for type 9 | The Luminar's, Evil Urath's or the Tentacle Beast's bar and texts sat at the size-class height and the upper body could not be clicked ([K30](../sum-exe/game-bugs.md)); kept by the owner's decision (2026-10-17), so off unless turned on. Line of sight and overlap keep the original height. Added 2026-11-10, **not yet run in game** |
| Click radius, opt-in (`bugfix.c`, `[Fixes] ClickRadius`, **off by default**) | `fld [esp+0x14] ; fadd st, st(1) ; fcomp [esp+0x48]` at `0x43c7ad` in `pick_test_character` -> `call` a stub that compares the square root | The horizontal pick test compared a squared distance with the radius ([K63](../sum-exe/game-bugs.md)); kept by the owner's decision (2026-10-18): with the fix normal characters need closer clicks. Added 2026-11-10, **not yet run in game** |
| Movie frames in the Direct3D surface's format (`bugfix.c`, `[Fixes] MovieSurfaceFormat`) | The game's `binkw32.dll!_BinkCopyToBuffer@28` import -> a wrapper that, under Direct3D (`gr_screen.mode` `0x25d8d3c` = `0x66`) and for the game's RGB565 type, asks `d3d_back_surface` (`0x2dc6c44`) for its pixel format (`GetPixelFormat`) and passes the matching Bink surface type (32-bit 3 or 4, 24-bit 1 or 2, 555 9, 565 unchanged). The log names the format once: `movie frame: Direct3D back buffer ...` | `movie_blit_frame` (`0x517430`) writes every movie frame as RGB565 (`push 0x8000000a` at `0x5174f1`) into the locked back buffer. Fullscreen Direct3D asks for a 16-bit mode, so it agrees; the game's window mode (`[Display] Windowed=1`) renders into a surface in the desktop's format, 32-bit today, and the logo and credits movies come out as garbage (*Inferred* from the code; this is the case Timeslip's "Bink corruption in 32-bit mode" fixed, by forcing a 32-bit fullscreen mode instead: [Timeslip's patch](../patches/timeslip.md#the-32-bit-fix)). Glide and OpenGL never reach the substitution. Added 2026-11-10; **not yet run in game** |
| Testing: Giant Salamanka reach (`trace.c`) | `[Debug] TraceBossReach=1` wraps the `giant_salamanka_target_in_reach` call at `0x4a0f8c` and logs the current move's offense point and the answer | Used to check G30 (withdrawn: the points are right); off by default |
| Testing: detection cone (`trace.c`) | `[Debug] TraceDetectCone=1` turns `fcomp [0x581ae0]` at `0x493c51` into a call that logs the dot product and whether the enemy is accepted | Used for G210; off by default |
| Testing: AI support spell picks (`trace.c`) | `[Debug] TraceSupportPick=1` turns the `frand` call at `0x4beb3d` in `ai_choose_support_spell` into a call that draws the number itself and logs the shares, the number, the game's pick and a running-sum pick | For G229; off by default |
| Testing: style-1 attack orders (`trace.c`) | `[Debug] TraceGroupAttack=1` turns the two `ai_group_order_attack` calls at `0x493545` and `0x49355f` into calls that log the member and the target | Used for G211; off by default |
| Testing: AI Bless count (`trace.c`) | `[Debug] TraceBlessCount=1` turns `mov eax, [esp+0x2c]; test eax, eax` at `0x4939bd` into a call that logs the candidate count and the member count; `[Debug] BlessPassAlways=1` points the 3x attack-rating compare at `0x4938cf` at 0.0 so the pass runs in any fight | Used for C210; off by default |
| Testing: Luminar beam target gone (`trace.c`) | `[Debug] LuminarBeamTargetGone=1` turns the `living_from_handle` call at `0x4c95fc` in `luminar_ai_frame` into a call to a stub that returns NULL while the AI mode is `0x32` (the beam), and counts those frames (address in the log) | Used to reproduce C250; off by default |
| Testing: trace Phoenix Inferno hits (`trace.c`) | `[Debug] TracePhoenixInferno=1` turns the `living_entity_get_hit_by_spell` call at `0x499962` into a call to a stub that logs the character hit and the party member the loop is on | Used to reproduce G215; off by default |
| Testing: trace hit effects (`trace.c`) | `[Debug] TraceHitVfx=1` turns the entry of `combat_spawn_hit_vfx` (`0x4669c0`) and its two `fx_attach_to_character` calls into jumps to stubs that log the target, its skin material and the effect spawned | Used to reproduce K20; off by default |
| Testing: trace armour spells (`trace.c`) | `[Debug] TraceArmourSpells=1` redirects the calls at `0x467c86` and to `combat_trigger_reflex_ability` to stubs that log who hit whom and which spell an armour cast on whom | Used to reproduce G300; off by default |
| Testing: count the K310 colour path (`trace.c`) | `[Debug] TraceGlLights=1` turns the first colour load at `0x491f9e` into a call that counts the faces on the unclipped lightmap path and those with a coloured light (agent command `k310`) | Showed that this path did not run in the Ikaemos tests ([K310](../sum-exe/game-bugs.md)); off by default |
| Optional gameplay settings (`gameopts.c`) | `CameraZoomMax` writes `camera_zoom_max` (`0x59b800`, game 1.0). `SkipIntroMovies` clears `play_intro_movies` (`0x5930bd`). `InteractRange` and `ContainerRange` point the distance operands at `0x40e696` (`hud_interact_nearest`, 5.0) and `0x43ad38` (`world_mouse_frame`, 25.0 = 5 squared) at our own floats, because those constants are shared with many other sites | Timeslip's camera zoom, movie skip and interaction-range options, reimplemented from our own analysis. All are off by default. Checked 2026-10-14 in agent mode: the values are patched, and with `SkipIntroMovies=1` the main menu shows at once instead of the logo movies. User-tested 2026-10-14: zoom, talk/use range and container range all work |
| Console-command keys | `[ConsoleKeys] Key=command`: our window-message handler (registered with `os_add_msg_handler`, so it runs on the game thread) calls `execute_command_line` (`0x50a210`) on a key press. Live reload like the bindings | Timeslip's `[console] k###=command`. Tested 2026-10-14 in agent mode with a real posted `WM_KEYDOWN`: `F9=add_gold 1000` raised the party's gold from 61 to 1061. Keys pressed while the game is still starting (game state 0) are ignored: running a command then crashed the game (2026-10-16) |
| Savegame thumbnails | Hook on `glReadPixels` (only caller: `gr_opengl_read_backbuffer`, `0x5502c0`): reads the game-space rectangle mapped to the scaled output and box-filters it to the requested size | `saveload_capture_thumbnail` (`0x427100`) renders the scene into a 201x151 clip and reads it back in game pixels, but our framebuffer is the scaled output, so thumbnails came out black. Fixed 2026-10-14 and checked in agent mode (the Save screen preview shows the scene). Saves made before the fix keep their black thumbnails |
| Frame cap (optional) | `MaxFPS` writes `MIN_DT` into the immediate at `0x5014ea` (`MOV [0x5a574c], imm` at `0x5014e4`) | Default 0 keeps the game's 120 FPS |
| 1 GB allocation | IAT hook on `glGetIntegerv`; caps `GL_MAX_TEXTURE_SIZE` (default 2048) | See below |
| Custom key bindings | `CALL key_remap_layout` at `0x5093a6` in `key_mark` -> `KeyRemap`: the original layout swap, then a 256-entry table from `[KeyBindings]`. A watcher thread reloads the table when `summonerfix.ini` changes, so bindings change live | The game key map is hard-coded; see [Controls](../sum-exe/controls.md). Tested 2026-10-13 (E=I, A=Left) |
| Centred menus at wide resolutions | `GetMap` (viewport, bar clearing and mouse mapping) shifts the picture by `(GameWidth - 1024) / 2` game pixels while the game state is not 4 (gameplay) | Menus are a fixed 1024-wide layout; at `GameWidth=1366` they sat at the left with an empty right side. Checked by frame capture 2026-10-13: centred with even bars. `[Display] CenterMenus=0` turns it off |
| Centred in-game UI at wide resolutions (user-tested 2026-10-13/14) | `src/summonerfix/widescreen.c`. In game state 4, calls from UI code (`0x401000`-`0x430000`, vsdk ui, conversation text widgets `0x4d6600`-`0x4d7ab0`) to the 2D primitives are redirected (about 400 call sites) and x is shifted by `(GameWidth - 1024) / 2`. UI-set clips get the shift instead of their draws. UI code sees `gr_screen_width() = 1024`. The mouse is given to UI code in layout space, and the 9 world-code reads use the raw position. `interface_set_view_clip` (3D view) is excluded. So is the save thumbnail's clip (`saveload_capture_thumbnail`, 0x427100; until 2026-10-27 it was shifted while its read-back was not, so saves made in play at a wide `GameWidth` had a mostly empty thumbnail: [the save thumbnail](../experimental-build.md#the-save-thumbnail-at-a-wide-game-width-fixed-2026-10-27)). Full-screen panels (inventory, character, journal, options, save/load) instead shift the whole output like the menus, because their item and character models are rendered in screen coordinates. Side panels (map, spells, skills, item trade) stay flush left (their calls in `interface_draw`/`interface_frame` run unshifted with the raw cursor). In `interface_set_view_clip`, full panels get a 1024-wide 3D view, so models in the panel are projected around the layout centre. Side panels keep the world full width behind them (`[Display] SidePanelsOverWorld`), so the scene does not move. While a full panel is open, `gr_screen.aspect` is set to 1.0, because the projection divides by it and models were 25% too small. Checked with agent-mode screenshots 2026-10-13: the inventory matches 1024x768 exactly | HUD and in-game screens are a fixed 1024-wide layout at the left; the 3D world already uses the full width. `[Display] CenterHud=0` turns it off |
| Mouse bindings | The six `CALL mouse_mark_button` sites in the mouse message handler (`0x500f79`-`0x500fba`) -> `MouseMark`; our own handler registered with `os_add_msg_handler` (`0x530c20`) for `WM_XBUTTON*` (side buttons) and for keys bound to mouse buttons; mouse-to-key bindings are injected through `key_mark` | `[KeyBindings]` accepts `MouseLeft`, `MouseRight`, `MouseMiddle`, `Mouse4`, `Mouse5`, e.g. `Mouse4=M`, `Q=MouseRight`, `MouseMiddle=Space`. Tested 2026-10-14 in agent mode with posted window messages: `Q=MouseLeft` over the chest icon opened the inventory, and `Mouse4=R` (`WM_XBUTTONDOWN`) opened the Character screen |
| Field of view (`gameopts.c`, `[Display] FieldOfView`, 2026-11-10) | Degrees, the horizontal angle of the 4:3 in-game view (40-110; empty = the game's 73.74). At start-up the three draw lists are moved to arrays of 3200 entries (23 operands that hold the lists' addresses in Sum.exe 1.40: sort `0x22f8d84`, opaque `0x22fa6a8`, attach `0x22ea584`; every site is checked before any is written, else nothing is changed), because the game fills them with no bounds check and a wider view puts more in them. A thread then waits for GameInit's `interface_view_fov` (`0x5bd818`, the vertical angle, about 52.4) and scales it once: v' = 2 atan(tan(v/2) tan(F/2) / tan(73.74/2)). Read at game start. Not installed in a rebuilt exe, which has it in its source ([Fixed build](../fixed-build.md#field-of-view-2026-11-10)) | The game keeps the vertical angle when the view is wider, so wide screens see more at the sides; picking and culling follow the projection by themselves; cutscenes and the inventory models keep their own angles (Inferred from the code). Written 2026-11-10, **not yet run in game** |
| Speed-up key (fast travel) | `[Game] SpeedKey` (default F11) turns fast mode on and off (`SpeedMode=Toggle`, the default since 2026-10-14) or works while held (`SpeedMode=Hold`). While fast mode is on during gameplay, a "FAST x3" badge is drawn at the top left of the picture (OpenGL, in the `SwapBuffers` hook); `[Game] SpeedBadge=0` (2026-11-10, default 1, re-read live) hides it. In fast mode, `frametime_divisor` (`0x5a5748`) = `1 / SpeedFactor` | `FrameDone` reports frame time / divisor, so the whole game advances faster. Tested 2026-10-14 in agent mode (`speedkey 1`): in one real second the game clock `Timestamp_ticker` advanced 968 ms normally and 3000 ms with the key held (`SpeedFactor=3`). Combat and AI at high factors are not play-tested |
| Built-in script editor (`[Debug] ScriptEditorKey`, off by default) | A key handled on the game thread (our `os_add_msg_handler` handler) toggles bit `0x80` of `game_flags` (`0x5fbfd8`) during gameplay. `script_editor_frame` runs Volition's level script editor only while that bit is set, and nothing in the retail game sets it | For modders. Tested 2026-10-14 in agent mode with `F12`: the editor's main bar opens and closes, and the HUD comes back. **Its Save button writes `.tbl` files into the game's data folders**, so back up first. See [Script editor](../sum-exe/script-editor.md) |
| Agent mode (`[Debug] Agent=1`) | `agent.c`: commands from `Summoner\agent\cmd.txt` inject game keys/mouse buttons, set the cursor, take screenshots, report state; keeps the game from pausing | Lets scripts (`tools/agent.mjs`) play and test the game; tested 2026-10-13 (menu, load, inventory) |
| Typing ignores key bindings | `key_to_ascii` (`0x509ca0`) -> `KeyToAscii`: `KeyRemap` records which physical key produced each game key code; text entry translates back before the character lookup | With `E=I` bound, typing a save name with E gave "i" (user report 2026-10-13). Tested 2026-10-14 in agent mode: with W, A, D and E all rebound, posted key presses typed "wade" in the save description (cancelled, nothing saved) |
| Alt+Tab works | `SetWindowPos` hook: the call from the game's focus-loss handler (return address `0x5310ef`) becomes `HWND_BOTTOM` + `SWP_NOACTIVATE`, and `SWP_NOACTIVATE` is added to the focus-gain call (`0x5310b7`). The F10 hotkey (`[Game] ConfigKey`) opens the key binding app, which is topmost | The game re-activated itself on losing focus, so other programs (such as `SummonerFixConfig.exe`) could not be brought forward; see [Controls](../sum-exe/controls.md#switching-away-from-the-game-alttab). Tested 2026-10-13 |
| Diagnostics (optional) | Hooks `MessageBoxA`, `ExitProcess`, `HeapAlloc`, `VirtualAlloc`, `GlobalMemoryStatus`, `Sleep`; logs them with a heuristic stack trace; logs access violations (address, registers, stack; the CRT otherwise exits silently with code 0xC0000005); logs FPS, sleep and game-clock statistics every 5 s; optional frame captures from the back buffer | Tracing failures to game code |

### Switching original-game fixes off (`[Fixes]`)

![The Choose fixes window](../assets/screens/config-fixes.png)
*Choose fixes..., 2026-11-03: one switch per fix that changes how the game plays.*

Added 2026-10-17 (owner's decision). Every fix in `bugfix.c` that changes how the game plays, sounds or looks
has a line in `summonerfix.ini [Fixes]`: 1 (the default, also when the line or the section is missing) applies the
fix, 0 leaves the original game's behaviour. They are read when the game starts; `summonerfix.log` notes each
one that is off. The no-sound-device crash fix is always on. `Enabled=0` turns all of them off at once, whatever
their own lines say (added 2026-10-17, owner's design). Two keys default to 0 instead (2026-11-10, `FixDefault` in
`bugfix.c`, `FixDefaultOn` in the config app): `BossHeight` and `ClickRadius`, opt-in fixes for bugs the owner chose to
keep (K30, K63).

**Opt-in fixes (2026-11-10).** Two keys work the other way round: `DamageDice` (G15) and `ShadowSizes` (K272) are
off unless set to 1 (SummonerFix's `FixOptIn`; the config app leaves their boxes unticked when the line is missing;
the fixed and 64-bit builds read the same keys through `exp_fix_opt_in`). They are for fixes whose intent or look the
owner has not settled. `Enabled=0` turns them off too.

`SummonerFixConfig.exe` shows one checkbox, **Fix bugs in the original game** (`Enabled`, saved with **Save
options**), and a **Choose fixes...** button. That opens a second window with a checkbox per fix, saved with its own
**Save** button. Tested 2026-10-17: unticking one fix and saving wrote its key as 0, unticking the main box and
saving options wrote `Enabled=0`, and the game then applied none of the 20 fixes (the crash fix still patched).

| Key | Fix |
|---|---|
| `Enabled` | 0 = none of the fixes below (default 1) |
| `RobeOfRestoration` | The Robe of Restoration heals its wearer ([G300](../sum-exe/game-bugs.md)) |
| `WorldSoundVolume` | World sounds follow the sound-effects slider linearly ([K260](../sum-exe/game-bugs.md)) |
| `OpenGLTextures` | Full-detail textures on a fresh OpenGL install ([K64](../sum-exe/game-bugs.md)) |
| `MetalHitEffects` | Hit effects on metal golems ([K20](../sum-exe/game-bugs.md)) |
| `PopupRowOffset` | Popup rows light up under the cursor ([K170](../sum-exe/game-bugs.md)) |
| `SaveOverwriteQuestion` | Saving on the top row of a scrolled save list asks first ([G4](../sum-exe/game-bugs.md)) |
| `PhoenixInferno` | The Phoenix Rider's Inferno hits each party member in range once, not its target once per member; the fight becomes easier than in the original ([G215](../sum-exe/game-bugs.md)) |
| `LuminarBeamTarget` | No crash when the Luminar's beam target dies or disappears before the hit ([C250](../sum-exe/game-bugs.md)) |
| `SummonKeepsLeader` | When a summon goes, the hero you control stays in control ([G8](../sum-exe/game-bugs.md)) |
| `MessageBoxPause` | A warning box shown while you have paused the game leaves it paused when closed ([G170](../sum-exe/game-bugs.md)) |
| `CanisTenGold` | "Give him 10 gold pieces." to Canis in occupied Lenele takes 10 gold, not 100 ([G301](../sum-exe/game-bugs.md)) |
| `TriggeredShow` | The King of Talas appears in Saanavarh once he has been told what the Khosani said, so his quest can end ([G313](../sum-exe/game-bugs.md)) |
| `AiBlessCount` | An AI healer counts each party member once when choosing Bless or Protect: no stack overwrite, and Protect only when three members need it ([C210, G212](../sum-exe/game-bugs.md)) |
| `AreaCasterGone` | Fire, blizzard and dark wall areas keep burning when the caster of an earlier one has gone ([G270](../sum-exe/game-bugs.md)) |
| `SupportAiTarget` | A Support-style party member (Flece by default) keeps the enemy it chose instead of a random one ([G211](../sum-exe/game-bugs.md)) |
| `DetectionCone` | Summons notice enemies ahead of them, not behind, beyond their detection range ([G210](../sum-exe/game-bugs.md)) |
| `LeechDrain` | The leech special ability drains HP from the creature hit into the attacker ([G100](../sum-exe/game-bugs.md)); changes the balance |
| `ConversationHover` | A conversation's "more" and "end" light up only under the mouse ([K292](../sum-exe/game-bugs.md)) |
| `SaveListThumbnail` | With the save list scrolled, the top row shows its save's picture, not the current scene ([K5](../sum-exe/game-bugs.md)) |
| `ZaneEncounter` | While Zane is about (game stages 4-8), grassland encounters bring his encounter about half the time, as the code intends ([G6](../sum-exe/game-bugs.md)) |
| `MountedRiders` | The party AI knows when the Phoenix and Ghost riders are mounted, from their own fight stage ([G32](../sum-exe/game-bugs.md)) |
| `BossMusic` | The Priest King fight in the Ikaemos upper hall plays the Boss music, and Liangshan returns to its own music after both riders die ([K130, K150](../sum-exe/game-bugs.md)) |
| `RingSixtyThousand` | A ring's higher summon is usable and announced from a power of 60,000 on, as its pop-up lists it ([K100](../sum-exe/game-bugs.md)) |
| `MapLabelLimit` | A 33rd label on a map is refused instead of replacing the first ([K6](../sum-exe/game-bugs.md)) |
| `ShopCategoryButtons` | In a shop's sell list the category buttons jump to your own items of that category, and are off when you have none ([K3](../sum-exe/game-bugs.md)) |
| `InventoryCategoryButtons` | When identifying items, the category buttons jump to the unidentified items of that category ([K4](../sum-exe/game-bugs.md)) |
| `AmbientSounds` | Leaving a level frees all of its ambient sounds, so levels keep their sounds after many level changes ([K110](../sum-exe/game-bugs.md)) |
| `PickupScrollbar` | A container's scrollbar thumb is sized to the shown part of the list and stays inside its track ([K12](../sum-exe/game-bugs.md)) |
| `EdgeTurnAfterDrag` | Letting go of a drag with the cursor at a screen edge does not turn the camera until the cursor leaves the edge ([K191](../sum-exe/game-bugs.md)) |
| `LootHighlightColour` | A monster's dropped loot flashes pale gold, as in the game's data, instead of yellow ([K61](../sum-exe/game-bugs.md)) |
| `KnockDownMessage` | "Knocked Down!" is shown only when your character really falls, not while it casts ([K80](../sum-exe/game-bugs.md)) |
| `LongInstallPath` | The game starts from a folder with a long path (116+ characters) instead of crashing, by using the folder's 8.3 short name ([C310](../sum-exe/game-bugs.md)) |
| `EffectSlotSpell` | A status effect's glow no longer counts as a burning fireball, so party AI casters keep choosing fireball ([G271](../sum-exe/game-bugs.md)) |
| `AreaSpellDistances` | Enemy mages cast meteor storm and inferno only when two of your party are really within reach ([G241](../sum-exe/game-bugs.md)) |
| `SpellHitSoundPosition` | Curse, wrath of god, meteor storm and other spells play their hit sound where they land, not at a stray spot ([K300](../sum-exe/game-bugs.md)) |
| `MapLabelsFull` | With 128 map labels saved, deleting or editing a label is still saved ([K40](../sum-exe/game-bugs.md)) |
| `SupportSpellPick` | Party AI healers heal a hurt member every time they decide to, instead of often casting nothing; enemy healers heal somewhat more often than in the original game, but less than yours ([G229](../sum-exe/game-bugs.md)) |
| `PrimarySoundBuffer` | When the sound card refuses the 3D primary sound buffer, the game starts with plain sound, or without sound, instead of crashing ([C2](../sum-exe/game-bugs.md)) |
| `QpcFrequency` | On PCs whose high-resolution timer runs at 4.29 GHz or more, the game runs at normal speed instead of many times too fast ([G2](../sum-exe/game-bugs.md)) |
| `ScreenshotNumbers` | Print Screen saves each screenshot under a new number, past `screen999` and with other `screen...` files in the folder ([K193](../sum-exe/game-bugs.md)) |
| `EffectSearchGuard` | No crash in the Masad combat tutorial (and some level starts) when an arrow, spell area or status effect is around ([C272](../sum-exe/game-bugs.md)) |
| `BossAnchorsAlive` | Murod's leap (and the Luminar's teleport) no longer aims at a dead or dying hero ([G253](../sum-exe/game-bugs.md)) |
| `MurodBackBiteTimer` | Murod Oni turns to bite a hero behind it at most once per 5 s, as its timer intends ([G252](../sum-exe/game-bugs.md)) |
| `BossSpellInRange` | The Serpent's poison and the Ghost's fear and death strikes land only when the blow itself is in reach ([G31](../sum-exe/game-bugs.md)) |
| `SerpentSleepTest` | After changing target, the mounted Serpent checks whether its new target is asleep, not another hero ([G213](../sum-exe/game-bugs.md)) |
| `LiangshanWave4` | In the defence of Liangshan's shrine, General Wentao's wave waits until all three of the third wave are dead ([G132](../sum-exe/game-bugs.md)) |
| `AimedAttackSkill` | An aimed attack's blind / cripple / slow chance comes from the attacker's aimed attack skill ([G13](../sum-exe/game-bugs.md)) |
| `GoldPilesSaved` | More than 32 gold piles on the ground are all saved (as many as the save's chunk holds, at least 32) ([G41](../sum-exe/game-bugs.md)) |
| `BossHeight` | **Off by default** (2026-11-10; the owner kept K30 on 2026-10-17): tall bosses' health bar, texts and clickable body at their own height ([K30](../sum-exe/game-bugs.md)) |
| `ClickRadius` | **Off by default** (2026-11-10; the owner kept K63 on 2026-10-18): a click picks a character only within its own radius, so normal characters need closer clicks ([K63](../sum-exe/game-bugs.md)) |
| `MovieSurfaceFormat` | Direct3D only: the logo and credits movies show correctly in the game's window mode (`[Display] Windowed=1`) on a 32-bit desktop, instead of as garbage (2026-11-10; not a numbered bug, [dgVoodoo 2](../future/dgvoodoo.md)) |
| `GoldPileAmount` | A gold pile left on the ground keeps its amount after a load ([G40](../sum-exe/game-bugs.md)) |
| `SpellRecoveryTimes` | Spell cooldowns use the recovery times in `spells.tbl` (fireball 20 s, not 26); this changes the balance ([G12](../sum-exe/game-bugs.md)) |
| `HotButtonHighlight` | A hot button used with its number key stays lit for 100 ms instead of one frame ([K1](../sum-exe/game-bugs.md)) |
| `ComputerSpeedDefault` | The launcher's Speed tab ("Default Detail Level") presets fog and model detail until you save your own options ([K19](../sum-exe/game-bugs.md)) |
| `DamageDice` | **Opt-in, default 0.** Damage spell dice roll 1 to the die's size, as healing dice do, instead of 0 to one less: more spell damage, a balance change. Whether the original rolls were meant is not known; the owner decides ([G15](../sum-exe/game-bugs.md)) |
| `ShadowSizes` | **Opt-in, default 0, a trial.** Each character's blob shadow takes the size `shadows.tbl` gives it (`$Radius` x `$Scale`) instead of one size for everyone ([K272](../sum-exe/game-bugs.md)) |

Tested 2026-10-17: with `MetalHitEffects=0` the log shows that fix off and the others applied.

## Problems found and fixed

### OpenGL: "can only be used in windowed modes for now"

**Observed** at runtime: in fullscreen mode (201) the OpenGL renderer stops with
`Error: OpenGl can only be used in windowed modes for now` (`gr_opengl.cpp` line 657).
Workaround: always use windowed mode (200) and turn that window into a borderless fullscreen
window (see below).

### OpenGL: "Failed to allocate 1073741824 bytes"

**Observed.** `GlTextureInit` (`FUN_0054e690`, reached from `GrInit` via
`0x54f410`) calls `glGetIntegerv(GL_MAX_TEXTURE_SIZE)` and allocates a scratch buffer of
`size x size x 4` bytes. The test PC's driver reports **16384**, so the request is
16384² x 4 = exactly 1 GB, which fails in a 32-bit process (`memory.cpp` line 223). Stack
from diagnostics: `HeapAlloc` <- `0x5124F2` <- `0x51255E` <- `0x54E72D` <- `0x54F66D` <-
`0x54F73E` <- `0x5060A9` (`GrInit`) <- `0x43DB52` (`LoadSettings`).

Fix: report at most `MaxTextureSize` (2048, so a 16 MB buffer). The 2000-era game textures
are far smaller. *Inferred:* this should not reduce quality; not yet checked in-game.

### Direct3D: silent exit (not fixed)

**Observed.** With `Renderer=Direct3D`, the game exits with code 0 about 4 s after start.
Diagnostics show `exit(0)` called from `0x539B4D` in the Direct3D init
`FUN_005395c0`. Every failed DirectDraw/Direct3D call there jumps to one shared
`exit` block at `0x539b41`, so which call fails is **unknown**. Not pursued while OpenGL
works.

**With dgVoodoo 2 (2026-10-21):** Direct3D starts and plays. dgVoodoo's adapter description, "dgVoodoo DX API
Layer", tripped the game's refusal of 3dfx cards (`stristr(szDescription, "Voodoo")` at `0x539e9d`, message 943), whatever
card dgVoodoo was set to emulate. SummonerFix now sends that one call (with `Renderer=Direct3D`) to a function that
answers "no match" for a description starting with "dgVoodoo", so a real Voodoo card is still refused. See
[dgVoodoo 2](../future/dgvoodoo.md).

### Display scaling

**Why:** the game lays out everything in fixed pixels for its internal resolution: UI
positions, menu bitmaps, and `SetClip(x, y, w, h)` (`FUN_00506840`, 27 callers). Timeslip's
patch moved UI elements around (a position table at `0x58acbc`-`0x58bc40`), which left menus
misplaced. Running the OpenGL renderer at a larger size than 1024x768 drew everything in
the top-left 1024x768, and the uncovered area showed garbage under the mouse (user report).

**How:** the game keeps its 1024x768 coordinates. `glOrtho` stays in game pixels; only
`glViewport` is changed, mapped to a centred, aspect-correct rectangle of the real window
(`scale = min(clientW/1024, clientH/768)`). OpenGL then rasterises all geometry at the
window's native resolution. Before each `SwapBuffers` the unused bars are cleared with a
scissored `glClear`. Mouse coordinates are mapped back to game pixels.

**Observed:** main menu centred at 2560x1440 with black bars (frame capture, 2026-10-12).

### Exclusive fullscreen and anti-aliasing, 2026-11-10

From the roadmap's display candidates ([Future projects](../roadmap.md#after-the-code-fully-recompiles)). Nothing
here has been run yet: every claim is **Inferred** from the code and the API documentation until the in-game test,
except the 64-bit build's anti-aliasing, run once later that day (below).

**`[Display] Mode=Exclusive`** (SummonerFix's OpenGL output, and the 64-bit build's host,
`src/decomp/modern/display.cpp`):
- The window is the borderless one of `Mode=Fullscreen`. Before it is placed, the display mode of its monitor is set
  to `ExclusiveWidth` x `ExclusiveHeight` at `ExclusiveRefresh` Hz (`ChangeDisplaySettingsEx` with
  `CDS_FULLSCREEN`, a temporary change). A value of 0 keeps the desktop's; a mode equal to the desktop's is not set
  at all. A refresh the display does not offer at that size falls back to its default refresh; a size it does not
  offer leaves the desktop's mode (both tested first with `CDS_TEST` and logged).
- Losing the focus (Alt+Tab, Windows key) gives the desktop's mode back and minimises the window without activating
  anything. Gaining it (the taskbar, Alt+Tab) sets the mode again and restores the window, whose rectangle then
  follows the monitor's new size. This replaces the "send the window to the back" of borderless mode in the same
  hook (`SetWindowPos` from the game's window procedure; in the 64-bit build `modern_window_activate`).
- At exit the desktop's mode is put back (`atexit`; Windows also undoes a `CDS_FULLSCREEN` change when the process
  ends).
- SummonerFix: only with `Renderer=OpenGL`, on the monitor the window is on. The 64-bit host: the primary monitor
  (the host also compiles with VC6's headers, which have no monitor calls).
- What it gains (Inferred): a lower resolution or another refresh rate than the desktop's, scaled by the display or
  the GPU. Under OpenGL there is no API for exclusive ownership of the display; on Windows 10/11 a borderless window
  that covers the monitor is already presented without the desktop compositor's copy where the driver can, so at the
  desktop's own mode `Exclusive` differs from `Fullscreen` only in minimising on focus loss. Under Vulkan the 64-bit
  build also takes full-screen exclusive (`VK_EXT_full_screen_exclusive`) where the driver offers it:
  [Vulkan renderer](../future/vulkan-renderer.md#exclusive-fullscreen-and-msaa-2026-11-10).

**`[Display] Antialiasing=0|2|4|8`** (OpenGL: SummonerFix with the original exe since 2026-11-10, evening, and the
64-bit build; Vulkan: the 64-bit build): multisampling. Under OpenGL the
host asks the driver for a multisampled pixel format (`WGL_ARB_pixel_format` with `WGL_ARB_multisample`, through a
hidden window's throwaway context) in place of `gr_opengl_set_pixel_format`'s `ChoosePixelFormat`, with fewer samples
when the driver has no format with as many, and the original's format when it has none. The game draws into the
window's default framebuffer as before; reading a multisampled default framebuffer back (`glReadPixels`: the save
thumbnail, screenshots, agent captures; `glCopyTexSubImage2D`: the brightness pass) resolves it, so they need no
change (Inferred, from the OpenGL specification; to be checked in the game). The 64-bit build's OpenGL path was run
once on 2026-11-10 (**Observed**: pixel format 38, 4 samples, smooth edges; [Fixed build](../fixed-build.md)).

{: .important }
2026-11-10, evening: the sentence "SummonerFix does not have it ... left for the owner to decide" no longer holds.
SummonerFix has the key now (below).

*SummonerFix (2026-11-10; run the same night, **Observed**: the original exe with `Antialiasing=4` logged the hook and `pixel format 38, 4 samples (4 asked for), colour 32, depth 16 bits`; a capture, `savenow`, the brightness pass at gamma 1.5 and the FAST badge all worked; the save thumbnail on the Load screen was not looked at).* `display.c` hooks `Sum.exe`'s import of
`GDI32!ChoosePixelFormat` (import slot `0x57e04c`; its only call, `call dword ptr [0x57e04c]` at `0x54f6c0`, is in
`gr_opengl_set_pixel_format` `0x54f680`, which then calls `SetPixelFormat` through `0x57e044`; **Observed** in the
import table and the disassembly) when `Antialiasing` is above 1, and answers with the format found the same way as
the 64-bit host (`FindMultisampleFormat`, a port of `find_multisample_format`: the original's request, double-buffered
RGBA with at least 16-bit colour and depth, fully accelerated, with `WGL_SAMPLES_ARB` 8, 4 or 2 and fewer on a
refusal). The search runs once and the format is reused when the game sets up its context again. `wglCreateContext`
and the other `wgl` functions come from `opengl32.dll` with `GetProcAddress`, and the probe window's own plain format
uses SummonerFix's `ChoosePixelFormat`, not the hooked import. The hybrid game's `gr_opengl_set_pixel_format` calls
through `Sum.exe`'s import slot (`tools/hybrid-build.mjs`), so it is caught too, and a 32-bit clang exe running with
SummonerFix passes `modern_choose_pixel_format` through to it (`modern_host()` is false), so only one search runs
(both Inferred from the code). The log (`summonerfix.log`) names the case: `config: Antialiasing=4 (OpenGL: a
multisampled pixel format is asked for)`, then `antialiasing: pixel format N, S samples (4 asked for), colour C, depth
D bits`, or `antialiasing: no multisampled pixel format; drawing without`, or `antialiasing: the driver has no
wglChoosePixelFormatARB`.

What SummonerFix itself draws or reads in OpenGL, checked against a multisampled default framebuffer (each
**Inferred** from the code and the OpenGL specification until the in-game test):

| Part | What it does to the framebuffer | Under MSAA |
|---|---|---|
| Save thumbnail (`Hook_glReadPixels`) | `glReadPixels` of the back buffer (the game's `gr_opengl_read_backbuffer` sets `glReadBuffer(GL_BACK)`) | resolved on read; nothing to change |
| Agent `capture` and `[Debug] CaptureEvery` (`SaveFrame`) | `glReadBuffer(GL_BACK)`, `glReadPixels` | resolved on read |
| Brightness shader pass (`gamma.c`) | `glCopyTexSubImage2D` from the back buffer into a texture, then a full-window quad back | the copy is resolved; the quad covers every sample of every pixel |
| Bars and the centred menus' right strip (`Hook_SwapBuffers`) | `glScissor` + `glClear` | a clear writes every sample |
| FAST badge (`DrawSpeedIndicator`) | a quad and `glBitmap` text lists | drawn into the multisampled buffer like the game's own drawing |
| Hi-res interface | not in SummonerFix (`[Experimental] HiResInterface` is the rebuilt exes' `experimental/hires.cpp`, texture uploads only) | nothing to check |

No part binds a framebuffer object (none is used anywhere in SummonerFix or the OpenGL renderer; **Observed**, by
search), and nothing switches `GL_MULTISAMPLE` (on by default); the game's `gr_opengl_set_antialias` (`0x550630`) is
empty. Under `Renderer=Direct3D` or `Glide`, also through dgVoodoo 2, `DisplayInstall` is not run, so the hook is never
installed and the key does nothing; the log says `config: Antialiasing=4 ignored: only the OpenGL renderer has it`
([dgVoodoo 2](../future/dgvoodoo.md)). With dgVoodoo's `DDraw.dll` merely present and `Renderer=OpenGL`, the
multisampled format applies as without it (dgVoodoo does not wrap OpenGL; not verified here).

### Frame limiter: 2x speed

**Observed.** The game's frame limiter double-counts its sleep, so on a fast PC game time
runs at twice real time. Details: [Timing bugs](../sum-exe/timing-bugs.md#3-frame-limiter-double-counts-its-sleep-2x-game-speed).

`FrameSleep` (in `timing.c`) replaces the limiter's sleep. It waits with a high-resolution
waitable timer until exactly one `MIN_DT` after the previous frame's end (kept internally,
because `FrameTimer` has already overwritten its own timestamp), then sets the game's
`last` timestamp (`0x257f098`) to that time.

| Build | Real FPS | Game's own FPS | Game speed |
|---|---|---|---|
| Original | ~218 | ~115 | about 2x |
| `last` = wake-up time | ~113 | 120 | 0.94x |
| Final (`last` = scheduled time) | **120.0** | **120.0** | **1x** |

The game clock (`FrameClockRead`) was checked against QPC: 5001.2 ms vs 5001.2 ms over 5 s.

## Key binding app (`SummonerFixConfig.exe`)

![SummonerFixConfig's main window](../assets/screens/config-main.png)
*SummonerFixConfig.exe, 2026-11-03: key bindings, game options and the buttons to the other windows.*

![The Display window](../assets/screens/config-display.png)
*Display / resolution..., 2026-11-03, on a 2560x1440 screen.*

![The main menu at the left of a 1366-wide game](../assets/screens/menu-centred-off.jpg)
*`CenterMenus=0`: the 1024-wide menus at the left of a 1366-wide game.*

![The main menu centred](../assets/screens/menu-centred-on.jpg)
*`CenterMenus=1` (the default): centred. Both 2026-11-03, the original `Sum.exe` with SummonerFix.*

**Display / resolution...** (added 2026-10-24) sets the `[Display]` keys, so a player does not edit the ini: the
renderer, fullscreen or window, the game resolution, the window size and the three wide-screen switches. The game
resolution list is **Match my screen** (`GameWidth=Auto`, recommended) and the 768-high size of each common screen
shape (4:3, 16:10, 16:9, 21:9, 32:9); a size already in the ini that is none of these is listed too. All are 768
high: the 3D world is drawn at the screen's full resolution whatever the size, and the interface is laid out for
768 lines, so a taller size only makes it smaller. The window sizes are the modes the primary display reports
(`EnumDisplaySettings`), up to the desktop's size. The same calculation is in `src/summonerfix/screensize.h` for both
programs. It applies to the original game and to the rebuilt exes (the fixed and experimental builds take the size
from SummonerFix through the registry; `CustomResolution` in their source). Since 2026-11-10 the window also has a
**Field of view** box (`[Display] FieldOfView`; Save refuses anything but empty or 40-110) and the **Show "FAST x3"**
checkbox (`[Game] SpeedBadge`); the window was made 60 pixels taller for them (built, not yet clicked through).
Also 2026-11-10: an **Interface size** row under the game resolution (`[Display] InterfaceScale`: 100, 90, 80, 75, 67
or 50%; a value no row has is listed as "as set in summonerfix.ini"), and the window 32 pixels taller again (built,
not yet clicked through). With it, "All are 768 high" above holds only at 100%: the rebuilt exes take a taller size
for a smaller interface ([Interface scale](../future/interface-scale.md)).

The original launcher (`Summoner.exe`) cannot be made to list modern sizes in a useful way: it detects cards with
DirectDraw calls that modern drivers do not answer as it expects ([Video settings](../sum-exe/video-settings.md)),
and all it does is write the registry values that SummonerFix answers from its ini anyway. The game's own options
screen has no resolution setting.
Tested 2026-10-24 (2560x1440 screen): the window lists the six sizes with **Match my screen: 1366 x 768**, shows the
ini's size selected, and Save writes `GameWidth=Auto`; with it the original game and `Sum-exp.exe` both start at
1366x768 with the widescreen HUD.

**2026-11-01: the 64-bit build's settings, and sizes by screen.** A review of `main` found the config app behind the
64-bit build. Changed:
- The renderer list has **Vulkan** (64-bit build only; every other exe treats it as OpenGL, `main.c`). Before, the
  window knew only OpenGL, Direct3D and Glide, so Save turned `Renderer=Vulkan` back into `OpenGL`.
- New lists for the Vulkan renderer's `RenderScale` (1; FSR 1's 0.77, 0.67, 0.59 and 0.5; 1.5 and 2) and
  `FsrSharpness` (0 to 2). A value in the ini that no row has is listed as "as set in summonerfix.ini" and kept.
- The game resolution rows are computed as `Auto` computes them (`DisplaySizeForAspect`) and named by the screens
  of that shape in the Steam hardware survey: 16:10 (1920x1200, 2560x1600, 1280x800), 16:9 (1920x1080, 2560x1440,
  3840x2160), the ultrawides 2560x1080 (1820x768) and 3440x1440 (1834x768), 32:9 (2730x768). The old 21:9 row
  (1792x768) and 32:9 row (2732x768) matched no real screen's `Auto` size; a saved 1792 or 2732 is listed as
  "as set in summonerfix.ini".
- When the display reports no modes, the window sizes fall back to the survey's common sizes (3840x2160 down to
  1280x720), no larger than the desktop when its size is known. Before, the list held only the ini's own size.
- In the game itself (SummonerFix's `SetWindowPos` hook and the 64-bit build's host), a window size larger than
  the work area is shrunk, keeping its shape. Before, the default 1600x1200 ran off a 1080p screen.

Tested 2026-11-01 (2560x1440 screen, work area 2560x1392):
- **Observed:** the Display window, driven by window messages on a copy of the ini with `Renderer=Vulkan` and
  `RenderScale=0.75`, shows Vulkan selected, the seven game resolution rows above, the display's 27 modes and
  "0.75 (as set in summonerfix.ini)". Save keeps `Renderer=Vulkan` and `RenderScale=0.75`.
- **Observed:** with `Mode=Window` and 2000x1600, both the original game with SummonerFix and the 64-bit build open
  a 1707x1392 window at 426,0; Vulkan's swapchain is 1691x1353, which is 2000x1600 times 0.846. The main menu is drawn whole.
- **Inferred, not run:** the common-size fallback. Every display tried reports its modes.

**2026-11-10: exclusive fullscreen and anti-aliasing.** "Show the game" has a third row, **Fullscreen, exclusive**
(`Mode=Exclusive`); a new **Exclusive mode** list holds "The desktop's (no mode change)" and every mode the primary
display reports with its refresh rate, largest first (`ExclusiveWidth`, `ExclusiveHeight`, `ExclusiveRefresh`; an
ini value the display does not list is kept as its own row); a new **Anti-aliasing** list (Off, 2x, 4x, 8x MSAA:
`Antialiasing`, the 64-bit builds) sits above the Vulkan rows. The window is 82 pixels taller. Built, not yet
driven (Inferred). Later the same day the row's heading became "OpenGL and Vulkan (not Direct3D or Glide):", since
SummonerFix now has the key too.

`SummonerFixConfig.exe` (source: `src/summonerfix-config/config.c`) is installed next to `Sum.exe`. It lists the game's keyboard actions, including the four chain-attack slots (held modifier keys) and SummonerFix's own speed-up and open-this-window hotkeys, with their default keys and any extra keys bound to them:

1. Select an action and click **Change key...** (or double-click it).
2. Press the key you want. The app writes `[KeyBindings]` in `summonerfix.ini` straight away.
3. A running game reloads the bindings within a fraction of a second, so you can switch to the app, rebind and return.

**Clear** removes the extra keys from one action, and **Reset all** restores the game defaults. Mouse buttons, including the side buttons Mouse4/Mouse5, can be bound like keys: click them while the app waits for a key. The rows for left, right and middle click let a key act as a mouse button, for example a key for right-click chain attacks. Rebinding the left button away also removes it from the menus; Reset all undoes that.

**Game options** (right-hand column, added 2026-10-14) edit the optional `[Game]` settings: **Skip intro movies**,
**Speed key toggles**, the zoom-out limit, the talk/use range and the container range (each shows the standard game's value). Leave a field empty for the game's own value.
**Save options** writes them; they take effect the next time the game starts.

**Console keys** (added 2026-10-14): type a console command (for example `add_gold 1000`) in the box under the
options and click **Bind key...**, then press the key. The binding is written to `[ConsoleKeys]` and shows as a
"Console: ..." row in the list, where **Change key...** and **Clear** work on it. Checked with a real key press. The same
change fixed a bug: rebinding the speed or config hotkey in the app saved a garbled key name, because the key name was
taken from an unused buffer.

A binding adds a key; the default key keeps working. If the new key already belonged to another action, that action loses it, and the app says so. The list shows "(moved)" next to a default key that now does something else.

## Controller (gamepad) support (`[Controller]`)

{: .note }
**Tested by the user with a real controller in the game (2026-10-21): an Xbox-style controller works; a PlayStation 5
DualSense does not.** SummonerFix reads XInput, the Xbox controller interface, and a DualSense is not an XInput
device to Windows. It might work through Steam Input or DS4Windows, which can present it as an Xbox controller; that
is not tested. Before the user's test, only the input logic had been checked, by a host test of `controller.c` with
the game calls stubbed out.

SummonerFix can let an XInput controller (an Xbox-style gamepad, or any pad that Steam or DS4Windows presents as
one) play the game. This is tier 1: no game logic changes. The controller drives the game's existing mouse and
keyboard input:

- the **left stick** moves the cursor. Its speed grows with how far the stick is pushed beyond the dead zone;
- the **right stick** holds the camera arrow keys: left/right turn the camera, up/down zoom in and out
  (see [Camera](../sum-exe/camera.md#input-turning-and-zoom));
- the **buttons** press game keys and mouse buttons: press on button down, release on button up.

It goes through the same paths as agent mode: the cursor position replaces the real one in the `ScreenToClient`
hook, keys go into `key_mark` and mouse buttons into `mouse_mark_button` (`src/summonerfix/controller.c`,
`display.c`, `keys.c`). The pad is read once per frame from the `SwapBuffers` hook, on the game thread. So it needs
the OpenGL renderer (the default).

The mouse and keyboard keep working. While the controller is idle (left stick in the dead zone, nothing pressed)
SummonerFix touches neither the cursor nor the keys. When the stick moves the cursor, the Windows cursor is moved
along with it. As soon as the real mouse moves, the mouse takes over again from that point.

Off by default. Turn it on with `[Controller] Enabled=1`, or in `SummonerFixConfig.exe` with **Controller...** →
**Use a controller**. It is read when the game starts. XInput is loaded at run time (`xinput1_4.dll`, then
`xinput1_3.dll`, then `xinput9_1_0.dll`). Without it, or without a controller, nothing changes; the log says so
once. A controller plugged in later is found within a second.

### Default mapping

| Input | Game key | Action |
|---|---|---|
| Left stick | | Cursor |
| Right stick left / right | Left / Right | Turn the camera |
| Right stick up / down | Up / Down | Zoom in / out |
| A | left mouse button | Move, attack, talk; menus |
| B | right mouse button | Chain attack |
| X | X | Interact with the nearest object |
| Y | I | Inventory |
| LB | Tab | Next party member (with LT held: previous, Shift+Tab) |
| RB | H | Solo mode on/off |
| LT (hold) | LShift | Shift: with B, chain attack slot 1; Shift+click |
| RT | Space | Pause |
| Start | Esc | Play menu |
| Back | M | Automap |
| D-pad up / right / down / left | 1 / 2 / 3 / 4 | Quick slots 1-4 |
| LS (click) | C | Spells panel |
| RS (click) | F12 | Camera mode (low / high / automatic) |

The keys are the game's own (see [Controls](../sum-exe/controls.md)). `[KeyBindings]` do not apply to them:
`LB=Tab` always sends the game's Tab, whatever Tab is bound to. When a modifier (Shift, Ctrl, Alt, CapsLock) and
another button change in the same frame, the modifier goes down first and up last, so LT+B gives Shift+right click.

### Settings

| Key | Default | Meaning |
|---|---|---|
| `[Controller] Enabled` | 0 | 1 = use an XInput controller (OpenGL renderer only) |
| `[Controller] DeadZone` | 7849 | Left stick dead zone, radial, of 32767 (0-30000) |
| `[Controller] CursorSpeed` | 800 | Cursor speed at full deflection, in game pixels per second (the screen is 1024 wide); 50-5000 |
| `[Controller] CameraThreshold` | 16000 | How far (of 32767) the right stick must be pushed to hold a camera key; it lets go at three quarters of that |
| `[Controller] TriggerThreshold` | 30 | How far (of 255) a trigger must be pressed to count as pressed |
| `[Controller] A`, `B`, `X`, `Y`, `LB`, `RB`, `LT`, `RT`, `Start`, `Back`, `DPadUp`, `DPadRight`, `DPadDown`, `DPadLeft`, `LS`, `RS`, `CameraLeft`, `CameraRight`, `CameraUp`, `CameraDown` | see the table above | A game key name (as in `[KeyBindings]`, or a hex scan code), `MouseLeft`, `MouseRight`, `MouseMiddle`, or `none` |

### Testing without a controller: agent mode `pad`

Agent mode has a command that feeds a synthetic pad state into the same code, for MS milliseconds (default 100). It
works with `Enabled=0` too, and uses the `[Controller]` mapping:

```
pad LX LY RX RY BUTTONS [MS]
```

The sticks are -32768..32767 (up is positive for LY and RY, as in XInput). BUTTONS is the `XINPUT_GAMEPAD` bit mask
in hex: `1000` A, `2000` B, `4000` X, `8000` Y, `100` LB, `200` RB, `10` Start, `20` Back, `1`/`2`/`4`/`8` D-pad
up/down/left/right, `40`/`80` stick clicks, plus `10000` LT and `20000` RT (not XInput bits: they press the
triggers fully). The command returns after the state has ended and its keys are released, and prints the cursor.
Give the agent cursor a position first with `move X Y`; otherwise the stick moves the real Windows cursor.

Examples: `pad 32767 0 0 0 0 500` (cursor right for half a second), `pad 0 0 0 0 1000` (A: a left click),
`pad 0 0 0 0 12000 200` (LT+B: Shift + right click), `pad 0 0 -32768 0 0 400` (turn the camera left).


## Cheats (`[Cheats]`, 2026-11-03)

Added at the owner's request, for testing and for players who want a shorter game. **Off by default**; they change how
the game plays. The original `Sum.exe` with SummonerFix (`cheats.c`) and every rebuilt exe, fixed, experimental and
64-bit (`src/decomp/experimental/cheats.cpp`), read the same keys; the config app sets them under **Cheats...**.

| Key | Default | Meaning |
|---|---|---|
| `[Cheats] XpMultiplier` | 1 | Every experience award is multiplied (0.1-100): kills, quests and the `add_xp` console command all go through `character_add_xp` (`0x44fab0`). Read at game start. SummonerFix hooks the function's entry; a rebuilt exe does it in `Character::add_xp` (`.fixes` key `XpMultiplier`, so SummonerFix stands down) |
| `[Cheats] GoldKey`, `GoldAmount` | none, 1000 | A key that adds gold to the party in play (`party_gold`, `0x971868`) |
| `[Cheats] SkillPointKey`, `SkillPointAmount` | none, 1 | A key that gives the hero you control skill points to spend on the character screen (its Player record's `skill_points`, `+0x17c`), in play |

![The Cheats window](../assets/screens/config-cheats.png)
*Cheats..., 2026-11-03, with the defaults (all off).*

![The message a cheat key shows](../assets/screens/cheat-message.jpg)
*The gold key in play: "Cheat: +1000 gold (1030)" at the top. 2026-11-03, the original `Sum.exe` with SummonerFix.*

Each key press shows a message at the top of the screen ("Cheat: +1000 gold (1030)") and a line in the log. The keys
are re-read when the ini changes; the multiplier only at start. Gold and experience were already reachable through
`[ConsoleKeys]` (`add_gold`, `add_xp`) and the save editor; the multiplier and in-game skill points are new.

**Observed** 2026-11-03 (test saves; `XpMultiplier=10`, F7 gold 1000, F8 skill points 2, F6 `add_xp 100`; before and
after compared with `savinfo.mjs` on a `savenow` save): in the original `Sum.exe` with SummonerFix, in
`Sum-fixed.exe` and in the 64-bit experimental exe, gold +1000, the controlled hero +2 skill points, and `add_xp 100`
gave 1000 experience (once: in `Sum-fixed.exe` SummonerFix logged "XpMultiplier 10.00 is in this exe's source; hook
not applied"). The message shows at the top of the screen. The config app's window refuses a value that is not a key
name and saves the rest. `add_xp` gave its experience to Jekhar while Rosalind was controlled: the console command
picks its own "selected" character, not a cheats matter.

## Configuration (`summonerfix.ini`)

| Key | Default | Meaning |
|---|---|---|
| `[Display] Renderer` | `OpenGL` | `OpenGL`, `Direct3D` or `Glide`; the 64-bit build also `Vulkan` (others treat it as `OpenGL`) |
| `[Display] Mode` | `Fullscreen` | OpenGL output: `Fullscreen` (borderless, monitor size), `Window`, or `Exclusive` (2026-11-10: borderless with the display mode set, given back and the game minimised while it is not in front; see [Exclusive fullscreen](#exclusive-fullscreen-and-anti-aliasing-2026-11-10)). Older exes and SummonerFix builds read `Exclusive` as `Fullscreen` |
| `[Display] ExclusiveWidth`, `ExclusiveHeight`, `ExclusiveRefresh` | 0, 0, 0 | `Mode=Exclusive`'s display mode; 0 = the desktop's size or refresh (2026-11-10) |
| `[Display] Antialiasing` | 0 | Multisampling, 0 (off), 2, 4 or 8 samples (2026-11-10): OpenGL in SummonerFix and every build, Vulkan in the 64-bit build; nothing under Direct3D or Glide (dgVoodoo included). See [Exclusive fullscreen and anti-aliasing](#exclusive-fullscreen-and-anti-aliasing-2026-11-10) |
| `[Display] WindowWidth`, `WindowHeight` | 1600, 1200 | Client size for `Mode=Window` (resizable); shrunk to fit the work area, keeping its shape (2026-11-01) |
| `[Display] GameWidth`, `GameHeight` | `Auto`, 768 | The game's internal layout resolution. `Auto` (since 2026-10-24): 768 high and as wide as the primary screen's aspect (1366x768 at 16:9, 1228x768 at 16:10, 1834x768 at 3440x1440, 1024x768 at 4:3); or two numbers, e.g. 1366 and 768. Set in the config app with **Display / resolution...** |
| `[Display] InterfaceScale` | 100 | The interface's height in percent of the screen's, 50-100 (2026-11-10). Below 100, `GameWidth=Auto` makes the game taller at the screen's shape (75: 1820x1024 on 16:9), so the 768-line menus and HUD are smaller; the HUD stays at the bottom, menus and full panels are centred in y too. OpenGL or Vulkan, and only an exe whose `.fixes` file lists `InterfaceScale` (the fixed, experimental and 64-bit builds); the original `Sum.exe` keeps 100. [Interface scale](../future/interface-scale.md). Built, not yet run in the game |
| `[Display] CenterMenus` | 1 | With a wider `GameWidth`, centre the 1024-wide menus (in the rebuilt exes also a game taller than 768: the menus in y) |
| `[Display] SidePanelsOverWorld` | 1 | Wide screens: the 3D view stays full width behind the map/spells/skills panels |
| `[Display] CenterHud` | 1 | With a wider `GameWidth`, centre the HUD and in-game screens (OpenGL) |
| `[Display] Windowed` | 0 | Direct3D/Glide only: use the game's own windowed mode |
| `[Game] MaxFPS` | 0 | Frame cap; 0 = game default 120 |
| `[Display] MaxTextureSize` | 2048 | OpenGL texture-size cap |
| `[Display] Brightness` | Auto | OpenGL: how the brightness slider is applied (`Auto` shader pass, else monitor ramp; `Shader`; `Ramp`; `Off`) |
| `[Sound] Soundcard` | `DirectSound` | or `No Sound` |
| `[Debug] Diagnostics` | 0 | 1 = log dialogs, exits, access violations, large allocations, FPS and sleep statistics |
| `[Debug] CaptureEvery` | 0 | Seconds between back-buffer captures (`summonerfix-capture-N.bmp`) |
| `[Debug] FakeUptimeDays` | 0 | Testing only: the game sees this many days of Windows uptime (25+ reproduces the cutscene timer bug) |
| `[Debug] TestSaves` | 0 | Testing: 1 = save and load in `Summoner/savetest` (the `"savegame"` folder name at `0x594b00` becomes `"savetest"`), so the player's saves are never touched |
| `[Editor] Enabled`, `Key` | 0, `ScrollLock` | Since 2026-12-25: 1 = the key opens and closes the built-in level script editor in play, and its windows answer the mouse and the keys. **With `Sum.exe` its Save has the original's bugs and can lose data**: copy the data folder first ([Script editor](../sum-exe/script-editor.md#what-save-can-break)) |
| `[Debug] ScriptEditorKey` | none | The older key for the same editor; works whatever `[Editor] Enabled` says |
| `[Game] CameraZoomMax` | (empty) | Camera zoom-out limit; the game's is 1.0, Timeslip used 3 |
| `[Game] SkipIntroMovies` | 0 | 1 = skip the Volition and EAX logo movies at start-up (the credits movie still plays) |
| `[Game] InteractRange`, `ContainerRange` | (empty) | How far away you can talk to or use things, and open containers, in world units (game: 5) |
| `[ConsoleKeys]` | (empty) | `Key=command` lines, e.g. `F9=add_gold 1000`; commands are listed in [Console](../sum-exe/console.md) |
| `[Game] SpeedKey`, `SpeedFactor`, `SpeedMode` | `F11`, 3, `Toggle` | Run the game faster (1-8x): `Toggle` = press to switch on/off, `Hold` = while held; `none` disables the key |
| `[Game] SpeedBadge` | 1 | 0 = no "FAST x3" badge while fast mode is on (2026-11-10; also the 64-bit build; config app: **Display / resolution...**) |
| `[Display] FieldOfView` | (empty) | In-game field of view in degrees, the horizontal angle of the 4:3 view (40-110; the game's is 73.74); wide screens see more at the sides. Also the rebuilt builds (2026-11-10; config app: **Display / resolution...**) |
| `[Game] ConfigKey` | `F10` | Opens `SummonerFixConfig.exe` while playing; `none` disables it. The 64-bit Rust game opens its settings pages in the game instead (2026-12-25) |
| `[KeyBindings]` | (empty) | `PhysicalKey=GameKey` lines, e.g. `E=I`; key names or hex scan codes |
| `[Registry]` | | Values the game saved (`Version\*`, and later options) |

Settings the game asked for at startup that were not set: `CmdLineOptions`,
`ConnectionSpeed`, `PackedPixels`, `ComputerSpeed`, `D3D Optimizations` (Direct3D only).
The game uses its defaults for these.

## Test log

| Date | Config | Result |
|---|---|---|
| 2026-10-12 | OpenGL, fullscreen, 1920x1080 | Error: OpenGL only in windowed modes |
| 2026-10-12 | OpenGL, windowed, 1600x900 | Error: failed to allocate 1 GB |
| 2026-10-12 | Direct3D, fullscreen, 1920x1080 | Silent `exit(0)` from D3D init |
| 2026-10-12 | OpenGL, windowed, 1600x900, texture cap 2048 | **Main menu shown**; drawn at 1024x768 in the top-left corner |
| 2026-10-12 | Same, user play-test (about 5 min) | Sound and cutscenes work; image limited to 1024x768 top-left; display glitches over the uncovered area; game "super fast" |
| 2026-10-12 | OpenGL, borderless fullscreen 2560x1440, viewport scaling | Menu centred 4:3 with bars (frame capture). 218 FPS measured, 2x speed |
| 2026-10-12 | Same + FrameSleep (final) | **120.0 FPS real = 120.0 game**; 1:1 speed |
| 2026-10-12 | Same, user play-test | Everything works; game feels better |
| 2026-10-21 | dgVoodoo 2.87.5, original exe: OpenGL with DDraw.dll present | Unchanged (main menu, 120 fps) |
| 2026-10-21 | dgVoodoo 2.87.5, Glide (Voodoo 2, 12 MB, 2 TMUs), dgVoodoo windowed | **Main menu, a save loads and plays**, 60 fps |
| 2026-10-21 | dgVoodoo 2.87.5, Direct3D (GeForce Ti 4800 emulated) | "This Voodoo card cannot be run in Direct3D mode"; with the new patch **main menu, a save loads and plays**, 60 fps, game clock 1:1 |
| 2026-10-13 | Key bindings (E=I, A=Left, WASD camera, CapsLock/Home remaps) | Bindings work, including chain-attack modifiers (hold + right-click) |
| 2026-10-13 | Alt+Tab and F10 to `SummonerFixConfig.exe` while playing; rebind live | Works: the app comes forward and new bindings apply on return |

## In the standalone rebuilt exe

{: .important }
Added 2026-10-25: the clang builds (`link-build --compiler clang`, 32 and 64-bit) carry their own copy of SummonerFix's
display layer and agent mode ([Modern C++ port, L3b](../future/modern-port.md#l3b-the-in-source-host-2026-10-25)). It
reads the same `summonerfix.ini` and writes `summonerfix.log`, and it stands down when this DLL is loaded beside the
exe, so a 32-bit clang build with SummonerFix behaves as described below. A 64-bit exe cannot load SummonerFix (a
32-bit DLL; Windows skips it and loads the system `dinput.dll`), so it always uses its own.

{: .important }
Added 2026-10-24: in rebuilt mode `WidescreenInstall` patches nothing; for an exe whose `.fixes` lists `CenterHud` (the
experimental build, which centres its interface itself) it only enables the full-screen-panel shift of the display
layer. The `key_to_ascii` patch checks for `key_inited`'s translated address, so it applies to rebuilt exes too.

Added 2026-10-19. When `<exe name>.addr` sits next to the running exe (the address table `tools/link-build.mjs`
writes for `Sum-rebuilt.exe`, the exe built from the decompiled source), SummonerFix runs in that exe
(`rebuilt.c`): every Sum.exe address it uses is translated through the table (`SumVa`, and `OrigVa` for return
addresses), and it installs only the registry layer, the OpenGL texture-size fix, the display module, the timing
fixes (frame limiter and cutscene timer; FrameTimer byte-matches, so its sleep call site is the same), `[Debug]
TestSaves` (the rebuilt exe orders its string literals differently, so the `"savegame"` string is found by
searching its data, where it occurs once), the key bindings, agent mode and the bug-fix module. Code patches apply only where the rebuilt code has the original's bytes
(byte-matching functions; `PatchBytes` checks), so with `[Fixes] Enabled=0` the rebuilt game runs without gameplay
fixes, with the no-sound crash guard. Agent mode works there as in Sum.exe, so the rebuilt game can be driven and
play-tested with `tools/agent.mjs` ([tools](../tools.md), [decompilation plan](../decomp-plan.md)).

## Still to do

See the [Roadmap](../roadmap.md).

