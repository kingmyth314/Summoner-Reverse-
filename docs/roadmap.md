---
title: Roadmap
nav_order: 6.5
---

# Roadmap

Ideas and planned work, with what we already know, so work can start from evidence instead of from scratch *(the line said
"not started yet"; many items below are done)*.

## What comes next (2026-12-30)

The plan with its reasons: [the rounds after 18](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/rounds-19-on.md). All of it is for the 64-bit game in Rust. Whatever changes how the game looks or plays becomes a setting, and the original way stays.

| Round | What | State |
|---|---|---|
| 1 to 16 | the whole 64-bit game in Rust | done 2026-12-24 ([log](future/rust-port.md)) |
| 17 to 21 | settings in the game, the script editor for players, small bugs, battles, comfort and modding, graphics and text | done 2026-12-29 |
| 22 | graphics switches that act at once, comfort, picture ([plan](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/round22-plan.md)) | done 2026-12-30 ([results](future/rust-port.md#round-22-switches-comfort-and-picture-2026-12-30)) |
| 23 | an encyclopedia in the game that fills itself with what the party hears and does, with hints for quests ([plan](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/round23-plan.md)) | done 2026-12-31 ([results](future/rust-port.md#round-23-the-encyclopedia-2026-12-31)) |
| 24 | how it plays: smarter fighters, the multiplayer levels offline, a difficulty setting, queued orders | planned |
| 25 | sound: a mixer of our own with echo and headphone sound; the old way stays as a setting | planned |
| 26 | Linux and Steam Deck | planned |
| last | everything for the controller, tried with a real one; signing and the first release. The [setup program](installer.md) for it is built (2027-01-01), not published | planned |

Network multiplayer is not planned: the owner left it out on 2026-12-24, and the battles against the computer took its place in the menu.

{: .important }
Everything below is the older roadmap, kept as history. *2026-12-30:* of its open points, later rounds settled these: SummonerFix's fixes and settings are in the 64-bit game's own code (2026-12-25); an interface above 100 % exists (2026-12-29);
the echo of the levels moves to the sound round, the controller to the last round, multiplayer is out.

## What is left (review of 2026-11-10)

A pass over the whole project with the advisor, after the test saves, side quests and agent commands were finished.
Each item says what it rests on: **Observed** (read or run on 2026-11-10) or **Inferred**. The sections further down
are the older roadmap and its history.

### A. Checks still owed (agent mode can do them)

1. ~~**C317's fix has never run in game**~~ *Done 2026-11-10:* crash without the fix, none with it, original and 64-bit exe ([SummonerFix](summonerfix/index.md)). (*Observed* in [SummonerFix](summonerfix/index.md): built and reviewed,
   2026-10-21). Reproduce: the Mist Elemental summoned just before the Ghost Rider's dismount cutscene, with
   `SummonStashNoMove` off (crash) and on.
2. *Begun 2026-11-10:* C317, G8, G40, G41, K19 and K193 run with and without the fix ([Fixed build](fixed-build.md#checked-2026-11-10-fixes-run-in-the-game)); the run found and repaired empty JPEG screenshots in every rebuilt exe. **Per-fix reproductions for the fixed build**: listed as open for its 53 fixes on [Current state](status.md)
   ([Fixed build](fixed-build.md)).
3. *Run 2026-11-10: not confirmed (no character walked into a closed door at y = -56.6; see the item below).* **The `pf_check_direct_walk` look-ahead** (game-bug candidate, not yet seen in game; see
   [After the code fully recompiles](#after-the-code-fully-recompiles)): an AI character's path through a closed door on
   a high and a low level.
4. ~~**The speed key at high factors**~~ *Done 2026-11-10: a staged boss fight at 8x ends as at 1x, and the battle of Wolong plays on at 8x without errors.* Combat, AI and scripts at 4x and 8x were never play-tested
   ([fast travel](#turn-the-frame-rate-speed-bug-into-a-fast-travel-speed-control)).
5. *Round of 2026-11-10 (eight workers): 5 new matches, 13 closer, none lost, 5,618 now; see the [plan](decomp-plan.md).* **The 310 functions that did not match** byte for byte (5,613 of 5,926 did). *Inferred:* worth it mainly where a
   function is also in a fix's path.

### B. Bugs to fix next

*Observed* from [`bug-priorities.json`](sum-exe/bug-priorities.json) minus the fixed list: 280 ranked bugs are not
fixed, and only 4 still score 9 or more:
- **G15**, damage dice roll 0 to die-1, healing dice 1 to die (priority 15, the only impact-3 bug left). To decide
  first: a slip or the designers' intent.
- **K1** (a hot button lights for one frame), **K19** (the launcher's Speed tab is overwritten), **K272** (one blob
  shadow for everyone; `shadows.tbl` loaded and unused), priority 10 each.
- Then K30 (tall bosses' health bar and click area), K63 (character click radius), G132 (Liangshan's wave 4 tests two
  of three enemies), G13, G41.

**Done 2026-11-10** (two agents, merged; [Bugs](sum-exe/game-bugs.md), [Fixed build](fixed-build.md)): all nine
re-read in the code and still holding; each fixed in SummonerFix (a `[Fixes]` switch) and in `FIXED_BUILD`. On by
default: K1, K19, G132, G13, G41. **Off by default, for the owner** (section E): G15 `DamageDice` (the intent is
not known), K272 `ShadowSizes` (a trial), K30 `BossHeight` and K63 `ClickRadius` (both kept by earlier decisions).
Run in the game (**Observed**): G41 and K19 (with and without the fix), G15 and K272 (the difference seen). *Not run:*
K1 (the harness could not make a number key use a hot button, filled through `savegame_hot_button_set`), G13, G132
(the wave enemies ignored the test commands' damage), K30 and K63.

### C. Features still open

- The speed key's on-screen indicator. *Corrected 2026-11-10:* it existed since 2026-10-14 (`FAST xN`); now with
  a switch, `[Game] SpeedBadge`.
- Display: exclusive fullscreen, anti-aliasing, field of view, interface scale. *2026-11-10:* `[Display]
  FieldOfView` (SummonerFix and the rebuilt builds), `Antialiasing` (64-bit, OpenGL and Vulkan) run in the game;
  `Mode=Exclusive` built, its Alt+Tab behaviour needs a person (section E); `InterfaceScale` (50-100 %, the rebuilt exes; [Interface scale](future/interface-scale.md)) and MSAA for SummonerFix
  run in the game the same night; above 100 % would need a new interface layout *(2026-12-29: it did not; the 64-bit game has it for what is shown in play)*.
- **Undo the matching devices** in `FIXED_BUILD` ([below](#after-the-code-fully-recompiles)), so the fixed source
  reads plainly. *Done 2026-11-10 for the 7 undefined or compiler-dependent ones* (`PLAIN_SOURCE`, D26300;
  [Matching devices](matching-devices.md)); the VC6 fixed build had two functions ending without a return.
- A DirectSound wrapper with EAX, so that `LevelReverb` can be heard (untried; sound stays on DirectSound, the owner's
  choice of 2026-11-01). Needs a third-party wrapper (a download): section E.
- Timeslip's Bink fix, only for the original exe under Direct3D or Glide (low). *Done 2026-11-10:* the problem is the game's window mode under Direct3D (K311), reproduced and fixed (`[Fixes] MovieSurfaceFormat`); fullscreen Direct3D and Glide were fine.
- ~~Multiplayer in the 64-bit build (last, the owner's order).~~ *Left out, owner, 2026-12-24.*

### D. Documentation

- Fixed in this review: [Current state](status.md) and `AGENTS.md` still carried the date 2026-11-05; C317 was missing
  from the fixed list on [Bug fix priorities](sum-exe/bug-priorities.md) (corrected there).
- 25 *Unknown* tags and eight "Open questions" sections remain in the Sum.exe pages (bosses, camera, characters,
  cutscenes, effects, shops and loot, sound, summons); answered ones should move into the page body.
  **Done 2026-11-10 (from the code and the retail tables, no game run):** 25 of the 27 questions still open on those
  eight pages are answered in the page bodies (with the *Unknown* tags that repeated them in the text), each with an
  "Answered 2026-11-10" pointer left in its list, and 5 more *Unknown* tags elsewhere (party 3, side quests 1, effect
  decals 1); two answers corrected the page they
  were on (the party's "near the leader" flag is set below 20 units, not above; on the Character screen only HP, AP
  and speed use the bonus colour). Still open: what camera `+0x19c` is meant for, why `cutscene_playing` exists, the
  inside of a `.vfx` node, and the *Unknown* tags of the world map, savegame, script editor, `vsdk-os`, video
  settings and localize pages. Four answers come from the code alone and wait for a look in game: the Ghost's
  class-4 double hit ([Bosses](sum-exe/bosses.md#how-a-boss-hit-is-resolved)), the crossed hurt walk
  ([Characters](sum-exe/characters.md)), a held member fighting back ([Party](sum-exe/party.md)), and the
  multiplayer difficulty left over in single player ([Shops and loot](sum-exe/shops-loot.md#items)).
- [Public release](public-release.md) still reads as a plan; the repository has been public since 2026-10-21.
  **Done 2026-11-10:** a dated status note at its top; the plan below it stays as history.
- `tools/link-savecheck.mjs` and `link-screencheck.mjs`: `--game` is not in their rows in [Tools](tools.md).
  **Done 2026-11-10:** both rows list every option of the scripts with its default.

### E. Waiting on the owner (last, by the owner's order of 2026-11-10)

1. **A player's test of the 64-bit build** ([Current state](status.md#next), item 1). *Observed:* it has not been
   reported yet. *Inferred:* the copy in the owner's game folder (installed 2026-11-07) predates the G313 fix
   (`[Fixes] TriggeredShow`, 2026-11-09), so a fresh install first. *2026-12-30: that was the C++ build; the player build is the Rust game now.*
2. **Code signing.** Smart App Control blocks the unsigned `dinput.dll`; the options (SignPath for open source, Azure
   Artifact Signing, an OV certificate) are the owner's choice.
3. **A first SummonerFix release.** *Observed:* the repository has no GitHub release; players can only build it. It
   is within the tier the owner chose on 2026-10-21 ([Public release](public-release.md)), and goes with item 2.
4. **Variable refresh** needs a DisplayPort connection ([Vulkan renderer](future/vulkan-renderer.md)).
5. **A real controller.** The controller code has only been driven through agent mode's `pad`.
6. **The opt-in fixes** (added 2026-11-10; off by default until the owner decides): G15 `DamageDice` (lightning
   about 60 % stronger per hit in the test), K272 `ShadowSizes` (subtle in dark levels), K30 `BossHeight` and K63
   `ClickRadius` (both kept by earlier decisions) ([Fixed build](fixed-build.md#checked-2026-11-10-fixes-run-in-the-game)).
7. **Settings to expose or not:** the launcher's Speed tab (`[Registry] ComputerSpeed`, read by K19's fix) in the
   config app; the game's own anti-aliasing option switching MSAA at run time.
8. **Things a person has to do at the screen:** exclusive fullscreen with Alt+Tab, the Windows key, minimise and
   restore; and the three fixes the harness could not drive: K1 (a number key on a filled hot button), G13 (an
   aimed attack while another hero is selected), G132 (Liangshan's defence with #w3a left alive).
9. **A DirectSound wrapper with EAX** (a third-party download) so that `LevelReverb` can be heard.
10. ~~**Multiplayer in the 64-bit build** (last).~~ *Left out, owner, 2026-12-24.*

## Custom key bindings for player actions

**Requested 2026-10-12.** Let players bind their own keys to in-game actions.

**Update 2026-10-13: the input path is mapped.** See
[Controls and keyboard map](sum-exe/controls.md).

- The keyboard does **not** use DirectInput. Keys come from window messages through
  `key_mark`; only the mouse uses DirectInput.
- The controls are a hard-coded `switch` in `hud_handle_keys` (`0x40d930`). There is no
  binding table to edit and no in-game control options.
- Every key event first goes through `key_remap_layout` (`0x509560`), a scan code → scan
  code function used for AZERTY/QWERTZ layouts.

**Done 2026-10-13:** `src/summonerfix/keys.c` redirects the single `CALL` at `0x5093a6` and reloads `summonerfix.ini` live. It was tested in game (E=I, A=Left). `SummonerFixConfig.exe` edits the bindings; see [SummonerFix](summonerfix/index.md#key-binding-app-summonerfixconfigexe).

Original plan:

1. In SummonerFix, send the key code through our own `KeyRemap(code)`. It runs the original
   layout swap, then a 256-entry table from a new `[KeyBindings]` section of
   `summonerfix.ini`. Entries are `PhysicalKey=GameKey`; for example `E=I` makes E open the
   inventory.
2. Test that remapped keys open the right screens and that held keys (camera arrows) follow
   the remap.
3. Optional later steps:
   - mouse-button remapping in `mouse_update`;
   - binding console commands to keys, as Timeslip's patch does.

Timeslip's patch already binds console commands to keys (`[console] k###=command`). That
stays a separate route for actions that only exist as console commands.

## Turn the frame-rate speed bug into a "fast travel" speed control

**Requested 2026-10-12.** The frame-limiter bug that made the game run at 2x speed (see
[Timing bugs](sum-exe/timing-bugs.md#3-frame-limiter-double-counts-its-sleep-2x-game-speed))
shows the game copes with game time running faster than real time. Offer it deliberately,
for example as a hotkey to speed up walking long distances.

**Implemented 2026-10-13 (lever 1); mechanism verified 2026-10-14** (game clock runs 3.0x with the key held): hold `[Game] SpeedKey` (default F11) to set `frametime_divisor` (`0x5a5748`) to `1 / SpeedFactor` (default 3, range 1-8). It is polled every 15 ms by SummonerFix and only applies while the game has focus. The key can be changed in `SummonerFixConfig.exe`. Still open: an on-screen indicator, and play-testing combat/AI/scripts at high factors.
*Correction 2026-11-10:* the on-screen indicator is not open. It was added on 2026-10-14 (commit 165bc84): a
"FAST x3" badge at the top left of the picture while fast mode is on in play, drawn by SummonerFix (`display.c`, in the
`SwapBuffers` hook, so also in the 32-bit rebuilt exes it runs in) and by the 64-bit build's own host
(`modern/gamma.cpp` under OpenGL, `modern/vk_post.cpp` under Vulkan). **Observed** 2026-11-10 in a play-test on the
original exe ("FAST x8" with `SpeedFactor=8`). New on 2026-11-10: `[Game] SpeedBadge` (default 1) switches it off, in
SummonerFix and the 64-bit build, live, and in the config app's **Display / resolution...** window
([SummonerFix](summonerfix/index.md#configuration-summonerfixini)). The badge uses Windows' Arial (a GL bitmap font),
not the game's own fonts. Still open: play-testing combat/AI/scripts at high factors.

*Played 2026-11-10 (Observed), original exe with SummonerFix:* the Undead Rider fight (`testsaves/04-undead-rider.sav`, party immortal, the speed key held through agent mode's `speedkey 1`) at `SpeedFactor=8` and at 1. At 8 the divisor `0x5a5748` reads 0.125, the rider's stage cutscenes come one after another (each still at normal speed: cutscenes run on `timeGetTime`) and the fight is over after about 25 seconds; at 1 after about 56 seconds. Both end with the rider gone and Joseph at the same spot (-26.54, -1.19, 14.66), with no error in the log. A `FAST x8` label already shows in the top-left corner while the key is held. The same day, a melee at 8: the battle of Wolong (`14-general-pijian.sav`, three heroes against Pijian's soldiers) played on through its cutscene to the next stage of the battle in 90 seconds, with soldiers fighting on both sides and no error in the log. *Not checked:* whether the outcome of a long melee differs at 8 (AI decisions that run per frame, not per second, see above).

What is known so far:

- Game time comes from `FrameTimer` (`FUN_00501510`). Its result `frame_dt` (`0x5a5740`)
  drives gameplay, and is read at 80+ sites.
- Three possible levers:
  1. `time_scale` (`0x5a5748`): `FrameTimer` already divides `frame_dt` by it, and it is
     always 1.0. A value of 0.5 would mean 2x speed. This is the cleanest option.
  2. SummonerFix's `FrameSleep` (`src/summonerfix/timing.c`) could report several
     `MIN_DT` per real frame. This is closest to what the bug did.
  3. Timeslip's approach: a virtual `QueryPerformanceCounter` clock running at 50-200%
     (see [Timeslip's patch](patches/timeslip.md#the-speed-control)).
- Limits to respect: `frame_dt` is clamped to `MAX_DT` = 0.25 s, and some logic is
  frame-based rather than time-based (for example the `ai_frame_update_rate` console
  variable). Very high multipliers may change gameplay or physics.
- The cutscene `cutscene_sequence_update` uses `timeGetTime`, not `FrameTimer`, so cutscene timing
  stays unaffected by levers 1 and 2. Whether that is right during a speed-up is to be
  decided.

First steps:

1. Prototype lever 1: a hotkey that toggles `time_scale` between 1.0 and 0.5 (and 0.25),
   with a small on-screen indicator.
2. Play-test walking, combat, AI and scripted events at 2x and 4x.
3. Add `[Game] FastTravelKey` and `FastTravelSpeed` to `summonerfix.ini`.

## Widescreen

**Started 2026-10-13.** The goal is to use the whole width of a 16:9 or 16:10 screen in game,
not a 4:3 picture with bars.

What is known:

- SummonerFix can already run the game at a wide internal resolution: `GameWidth=1366`,
  `GameHeight=768` goes into resolution-table slot 2. Its scaling keeps the aspect ratio, so
  1366x768 fills a 2560x1440 screen exactly. The 3D aspect follows the resolution (`gr_screen.aspect`).
- **Test 2026-10-13 (main menu, frame capture):** it runs normally at 120 FPS. The menu is
  drawn at the left in its original 1024x768 layout, and the right 342 pixels stay black.
  Table-driven menus use absolute pixel positions ([UI tables](sum-exe/vsdk-ui.md)).
- In game, layout is partly relative to the screen:
  - `gr_screen_width`/`gr_screen_height` have 91 call sites, mostly HUD code (`0x403690`-`0x4122ab`);
  - `interface_set_view_clip` sizes the 3D view from the width;
  - camera edge-scrolling uses the width.
- Every 2D draw adds `gr_screen.offset_x`, the clip origin set by `gr::set_clip`.
  Centring a 1024-wide UI could therefore be done with the clip origin, but mouse
  hit-testing for that UI would need the same offset.

- **Done 2026-10-13:** menus (every game state except 4) are centred by shifting SummonerFix's output mapping (`[Display] CenterMenus`). Checked by frame capture.
- User test 2026-10-13: works in game, but leaves empty space in the UI (in-game screens sit in the left 1024 pixels) and at the right of the menus (now fixed).

- **User capture 2026-10-13 at 1366x768:** the 3D world fills the width; the HUD bar, full-screen panels (inventory, character, journal, options) and side panels sit in the left 1024 pixels. The play menu is centred in that 1024 area.
- **Implemented 2026-10-13** (since play-tested, see below): `widescreen.c` shifts the UI layer by redirecting UI call sites (see [SummonerFix](summonerfix/index.md)).

- **User test 2026-10-13 (first version):** HUD, character screen and journal centred. Side panels shifted while the 3D view did not, so the scene appeared to jump left. In the inventory, models and equipment icons stayed at the old position. Options was not moved.
- **Second version 2026-10-13:** full-screen panels shift the whole output; side panels stay flush left with only the HUD centred.
- **User test of the second version:** the inventory model and the character portrait sat about 171 px too far right. Cause: the 3D projection is centred on the wide 3D view. Side panels still moved the scene, because the 3D view narrows to the right of the panel (original behaviour).
- **Third version 2026-10-13:** full panels get a 1024-wide 3D view, and side panels keep the full-width world behind them. User test: the portrait and side panels are fine; the inventory models were still too small.
- **Fourth version 2026-10-13:** 4:3 aspect while a full panel is open. Agent-mode screenshots show the inventory identical to 1024x768.
- **Agent-mode check of every reachable screen at 1366x768 (2026-10-13):**
  - correct: HUD, play menu (centred over the world), Options, Save, Load, Inventory, Character, Quest Journal;
  - side panels: Map, Spells and Skills flush left with the world behind;
  - world: clicking into the world walks to the right spot; the world health-bar overlay is unshifted.
  - **Dialogue (13), checked 2026-10-14** (new game, talking to Mulik in Masad): at first the frame was shifted but the text and
    choices were drawn at the far left, because the conversation text widgets (`0x4d6600`-`0x4d7ab0`) were outside the
    redirected ranges. With that range added, text, choices and choice clicks are correct. The floating speech above NPCs
    stays on the NPC (a world overlay, correctly unshifted).
  - The new-game intro's "Presents" credit (a bitmap placed by the cutscene, not a string) sits left of centre at
    1366. Not checked against 1024 yet (the intro timing differs between runs).
  - **User test 2026-10-14:** shops (buy/sell, 7) and looting/pickup work at 1366. Not seen yet: item trade (19),
    assess (20).

Still open: item trade (19) uses the multiplayer trade background, so it probably needs a multiplayer game. Assess (20)
needs the Assess skill: giving Joseph the skill byte in an edited save was not enough, because the Skills panel only lists
skills the character may have (2026-10-14). The intro credit position against a 1024 run is also unchecked.

## Decompilation

See the [Decompilation plan](decomp-plan.md): map the whole binary first (engine core
first), structured so it can become a byte-matching decompilation later.

**Status 2026-10-17.** Mapping is done (every function named) and all game and engine code is rewritten in C++
(7,725 functions; the C runtime and libjpeg 6b are not rewritten). The compiler is identified (VC6 SP5, build 8966)
and 5,613 of the 5,926 compiled functions give the original bytes, with their calls and data references checked
against the original targets (2026-10-17; the check found and fixed 25 differences, among them a wrong party sort
order and wrong text in 45 strings). What is left of the per-function matching is mostly register choice, frame slots and instruction scheduling.

Proposed next steps (2026-10-17 review, not decided yet): let a script set the Confidence markers from the sweep, then try a first **link** of a
rebuilt executable, the step the post-recompile projects below need. For a link, the C runtime can come from VC6's
own `LIBCMT.LIB` (Sum.exe links the multithreaded CRT); VC6 ships no libjpeg, so libjpeg 6b would have to be built
from the Independent JPEG Group's source with the same compiler.

**Status 2026-10-19: the hybrid game.** Instead of a full link, the whole decompiled source (5,922 functions) runs
inside the real game as a DLL that replaces the original functions, so each one can be tested in play: save
comparisons, and dual calls that run the original and the decompiled function on the same live inputs and compare
the results. This has found thirteen decompilation errors byte matching could not see, all fixed (DECISIONS
D9200-D9204, D9800-D9810). 628 of the 890 functions that do not match byte for byte have run in a checked
single-player scenario; what has not run is mostly multiplayer (left out for now), the Direct3D and Glide renderers,
functions with no caller, and a few rare branches. Details: [the hybrid game](decomp-plan.md) and
[never-run function review](hybrid-review.md).

**Status 2026-10-19: the first standalone link.** The decompiled source also links into an executable of its own
(`tools/link-build.mjs`, VC6 SP5 and its libraries, nothing from the original Sum.exe), with libjpeg 6b built from the IJG source.
SummonerFix's agent mode drives it through an address table. Comparing its data with the original's found three more
errors that the hybrid could not see, because there the byte-matched functions used Sum.exe's own data (D9811,
D9813, D9814). A new game reaches Masad and plays. A 75-minute play-test through the start of Act 1 found one
more error, the stalled prologue cinematic (D9815, fixed), and a review of the functions it ran for the first time two more (D9816), the rest of those functions one more (D9817); with the same SummonerFix timing fix, it runs at the original's frame rate. Two more play-tests (party members, the first summon, shops, compared pixel for pixel) and the level save check over 28 levels (`tools/link-savecheck.mjs`: saves and run-time memory against three original runs) found no further error. An automated screen comparison (`tools/link-screencheck.mjs`, 16 screens) found no rendering difference either. See [the standalone link](decomp-plan.md).

**Status 2026-10-20: every boss fight has run on the rebuilt exe.** The user played the riders, the Tentacle Beast,
the Jade Temple and Pyrul on the rebuilt exe in a window; the agent ran the Giant Salamanka, Titus, Luminar, the finale
and General Pijian through all their stages on both exes. The one crash was the original game's own (C317, the Mist
Elemental and cutscenes, reproduced in Sum.exe); every other oddity behaved the same in the original. Still not
compared: party pathing around Murod's throne, multiplayer, and playing the later acts from end to end rather than
warping in.

## Future projects

Added 2026-10-16 at the user's request.

### Soon

- **A save editor for players.** `tools/savedit.mjs` already edits gold and skill points from the command line and
  writes new files only; `tools/savinfo.mjs` reads every section ([Savegame](sum-exe/savegame.md) has the full
  layout). A player-facing editor would put this behind a simple window (like `SummonerFixConfig.exe`): party gold,
  levels, skill points, inventory, story flags, with a backup of the original save. *Engine done 2026-10-16:* `savedit` / `savinfo` now handle items by name, story flags by name,
  repeatable options and `savinfo --json` (shared reader `tools/lib/savedata.mjs`). *Window done 2026-10-21:* [Save editor](save-editor.md), `SummonerSaveEditor.exe` (C, the engine ported and checked byte for byte against `savedit.mjs` on 41 saves); not yet clicked through by a person.
- **More debug tools a player can reach.** What exists now is for testing: 149 console commands
  ([Console](sum-exe/console.md), cheats such as `immortal`, `Give_all_items`, `max_skills`, `add_xp`,
  `gamestage`, the boss `*_stage` commands), SummonerFix `[ConsoleKeys]`, `[Debug] ScriptEditorKey`,
  `TestSaves`, and agent-mode `flag` / `navgoto`. A player-facing version could add a console window with the
  game's own output, a cheats page in the config app, and a level-warp menu (`play_and_load_cutscene` with the
  return-to-menu bit cleared, see [Tools](tools.md)). *Cheats done 2026-11-03:* `[Cheats]` (experience multiplier,
  gold and skill-point keys), off by default, with a **Cheats...** window in the config app
  ([SummonerFix](summonerfix/index.md#cheats-cheats-2026-11-03)).

### Game mechanics the developers left switched off

- **The Tentacle Beast's grab and throw (G250).** Added 2026-10-18 at the user's request. The tentacles have a
  complete grab, hold and throw in `Sum.exe` and in `Tentacle Beast.tbl` ("Luminar grab" / "Luminar throw"), but
  the selection can never pick it (`frand() < 0` at `0x4c666d`..`0x4c667f`) and the pick would be discarded anyway
  (`0x4c66a5`). The user suspects the developers switched it off on purpose. The dead code has its own slips: the
  6-second hold tick heals the victim by 3 instead of hurting it (`push 0x40400000` at `0x4c714b`), and the release
  uses the victim without a NULL test (`0x4c6b53`). The project: work out how the mechanic was meant to play (grab
  chance, hold, throw, release on death, level end, cutscene and load), get every part working, and offer it as an
  experimental SummonerFix switch, off by default. **Done 2026-10-18:** `[Experimental] TentacleGrab=1` in
  `summonerfix.ini` turns it on (tested in game). The analysis, enable plan and test results:
  [Tentacle Beast grab and throw](future/tentacle-grab.md) (two edits switched it off; the gate meant to allow one
  grab at a time is never read; a hero held when the battle ends would stay stuck; the hold heals; the release
  mixes up the tentacle's and the victim's HP).

### After the code fully recompiles

Once `src/decomp` builds a working `Sum.exe`, these become source changes instead of byte patches. It does now:
the plan for a fixed build and an experimental build that take them up is in
[Fixed and experimental builds](builds.md) (2026-10-21).

- **dgVoodoo 2.** It wraps Glide and old DirectX for modern Direct3D 11/12. SummonerFix now forces the OpenGL
  renderer; dgVoodoo 2 would make the original Glide and Direct3D renderers usable too (with their own gamma,
  K90 does not apply there). To find out: which dgVoodoo DLLs Summoner loads, and whether the launcher-free start
  and the widescreen output can work with it. Done 2026-10-21: both renderers run through dgVoodoo 2 ([dgVoodoo 2](future/dgvoodoo.md)).
- **Higher-resolution textures.** Researched 2026-10-23 ([Texture upscaling](future/texture-upscale.md)): loose files override the packfiles, so world, character and effect textures need no code (a 4x texture was seen working in the original game); interface images and fonts need a renderer change, and every upscaled texture needs new mip files. **Done 2026-10-24/25:** the full pack (5,261 textures, 100 VBMs, 7 fonts, Real-ESRGAN, each checked) for the experimental build with `HiResInterface`, and a version without the interface art for the original game.
- **Modern C++.** Researched 2026-10-23 ([Modern C++ port](future/modern-port.md)): 257 of 259 units already parse with clang as C++17; a ladder from a clang 32-bit build to 64-bit and an idiomatic rewrite, checked by behaviour while the VC6 configuration stays the byte-match reference. **L1 done 2026-10-25:** the fixed and experimental builds also build with clang and lld (`link-build.mjs --compiler clang`). **L2 done the same day** except 6 warnings that are an original editor bug: warning-clean under `MODERN_BUILD`, string literals read-only. **L3 (64-bit) begun:** OpenGL only, FFmpeg for Bink movies, agent mode to move into the source; L3a (no inline assembly, the 64-bit crash context) done; the 64-bit exe builds, loads a save and plays (L3c first stage); it runs without SummonerFix through the in-source host and agent mode (L3b), and passes the screen checks; it plays the Bink movies through FFmpeg, and the fixed build draws movies under OpenGL; it plays 48 levels with no failure the original does not also have (`link-soak.mjs`), its saves on 14 levels match the original's within float rounding, saves load across the two exes both ways, and the world map, a full cutscene, conversations and the inventory work (2026-10-26; the shop not yet reached). The shop and a six-minute fight checked too. **The player build (2026-10-26):** the experimental configuration in 64-bit has SummonerFix's keys, brightness, registry settings and centred menus in its in-source host and runs without SummonerFix.
- **Auto-saving.** The game already has `quicksave` (`quicksave.sav`) and the rules for when saving is allowed
  (`savegame_location_allowed`, [Savegame](sum-exe/savegame.md#saving-and-loading)). An autosave could write a
  rotating slot on level change and every few minutes when saving is allowed.
- **Undo the matching devices.** Added 2026-10-20 (advisor's review). Some source is written to make VC6 emit the
  original's bytes, not because the original source read that way, and a build meant to fix things should read
  plainly. Each one is recorded in `src/decomp/include/DECISIONS.md`. Examples: `vector3::len` returning
  `(double)(float)sqrt(...)` (D12900), `ui_window::send_event` with no final `return false` (it relies on EAX
  holding zero, D15400), an int read as a float to keep a zero in a frame slot (D11703), `&(a+b)` temporaries under
  `#ifdef _MSC_VER` (D15902), a volatile dword read that stops a byte narrowing (D16500) and `#pragma optimize("w", on)`
  over the net unit (D14204). A fixed build should replace them with plain C++ that does the same thing, keeping the
  matching source as the reference.
  **2026-11-10: the part that matters is done.** The devices are now classified in
  [Matching devices](matching-devices.md#undefined-and-compiler-dependent-devices-2026-11-10): 7 are undefined or
  compiler-dependent behaviour (the two `send_event` missing returns, the int read as a float, the `float *` view,
  the `/Ow` pragma, the `&(a+b)` temporaries, two explicit constructor calls), and every build but the shipped one
  now compiles a plain form of each under `PLAIN_SOURCE` (D26300; strict sweep 0 lost, **Observed**). The other 68
  catalogued devices are well-defined C++ (among them D12900 and D16500 above) and stay as the matching reference;
  plain forms for them remain optional, for when a function is touched anyway. The int read as a float is D11702,
  not D11703 as this item said until 2026-11-10.
- **`pf_check_direct_walk`'s look-ahead (game-bug candidate, not yet seen in game).** The AI's check for a closed door
  on the path ahead clips each step to a few units of look-ahead (stopping distance + head height + 2, in
  `ai_follow_path`). The length it clips is `|(to.x - from.x, to.y, to.z - from.z)|`: the binary uses the node's
  absolute height `to->y`, not `to->y - from->y` (0x49e663, D15600). In-between path nodes keep a stale y from the
  node pool (`ai_path_node_create`). Party heights in the save checks' saves are about -29 in the Catacombs, +23 in the
  sewer and +35 in parts of the Wolong Caverns. On such levels the check reaches only about look-ahead / |y| of its
  intended distance, often under one unit, so a closed door ahead is noticed late or not at all. Near height 0 it works
  as intended. To confirm in game before any fix: walk an AI character's path through a closed door on a high and on a
  low level and compare.

  *Run 2026-11-10 (Observed), original exe, the new agent commands `doors` and `dooropen`:* the leader nudged past
  a door so that the companions' paths cross it, the door closed with `dooropen I 0` before they reach it (a closing
  door counts as open until it is below 0.4, about 3 seconds here). In the Iona catacombs (party at y = -56.6, the
  skull door 15 of `03-carados.sav`) Joseph and Rosalind stopped 4.1 units short of the closed door; closed later
  (still opening by the 0.4 test when they arrived) they walked through. In Lenele (y = 1, door 0 of `pt-34`) Jekhar
  walked up to the already closed door and stopped 2.5 units short. No one walked into a closed door on the high
  level, which the candidate predicts. The two runs differ in timing, so this is no clean comparison, but nothing seen
  supports the candidate; it stays out of the bug list.
- **Wider display options.** Today: any `GameWidth` / `GameHeight` (resolution table slot 2), borderless or
  window output, centred menus and HUD, brightness. Done 2026-10-24: `GameWidth=Auto` (the default) fits the 768-high
  layout to the screen's shape, and the config app's **Display / resolution...** window lists the sizes, the renderer,
  fullscreen or window and the window sizes the monitor reports ([SummonerFix](summonerfix/index.md)); the
  experimental build has vsync and a frame-rate cap. Candidates: ~~exclusive fullscreen, anti-aliasing~~, ~~field of
  view~~, UI scale. *Field of view written 2026-11-10* (not yet run in game): `[Display] FieldOfView` (degrees, the
  horizontal angle of the 4:3 in-game view; empty = the game's 73.74), in SummonerFix (`gameopts.c`, the original exe)
  and in the fixed, experimental and 64-bit builds (`experimental/display.cpp`), with the draw lists made big enough
  for any view; [SummonerFix](summonerfix/index.md#fixes), [Fixed build](fixed-build.md#features-from-the-experimental-build-2026-11-01).
  **Built 2026-11-10, not yet run in the game:** `[Display] Mode=Exclusive` (the display mode set and
  given back on Alt+Tab, in SummonerFix's OpenGL output and the 64-bit build; under Vulkan also
  `VK_EXT_full_screen_exclusive` where the driver has it) and `[Display] Antialiasing=2|4|8` (MSAA in the 64-bit
  build, OpenGL and Vulkan, run once under both: **Observed**, 4 samples; and since the evening of 2026-11-10 in
  SummonerFix for the original exe, a `ChoosePixelFormat` import hook, built, not yet run in the game), both in the config app ([SummonerFix](summonerfix/index.md#exclusive-fullscreen-and-anti-aliasing-2026-11-10),
  [Vulkan renderer](future/vulkan-renderer.md#exclusive-fullscreen-and-msaa-2026-11-10)).
  **UI scale, built 2026-11-10, run in the 64-bit build the same night:** `[Display] InterfaceScale` (50-100%, default 100) makes the
  menus, HUD and panels smaller while the 3D world keeps the screen's resolution: `GameWidth=Auto` becomes taller at
  the screen's shape and the 1024x768 layout is placed in it (HUD at the bottom, menus and full panels centred). Above
  100% would need the interface laid out anew (the layout already fills 768 lines). The fixed, experimental and 64-bit
  builds; not the original exe. Analysis and design: [Interface scale](future/interface-scale.md).

## Other planned work

- Widescreen (16:9) instead of 4:3 pillarboxing, with the 1024-wide UI kept centred.
- Port the remaining Timeslip features. Done 2026-10-14: intro-movie skip, camera zoom range and interaction
  ranges (`[Game]` options, see [SummonerFix](summonerfix/index.md#fixes)). The speed key was done 2026-10-13.
  Console-command keys were done the same day (`[ConsoleKeys]`, also editable in the config app). The save-image problem showed up as black thumbnails under SummonerFix's scaling and is fixed
  (`glReadPixels` hook). Timeslip's Bink 32-bit fix is not needed in the fixed and 64-bit builds: under OpenGL they copy movie frames into their own 640x480 RGB565 bitmap, not into a locked screen buffer (2026-10-25). ~~It stays open only for the original exe under Direct3D or Glide.~~ **Done 2026-11-10 (code; in-game check pending):** Timeslip's fix forces fullscreen Direct3D to 32 bits and tells Bink so ([Timeslip's patch](patches/timeslip.md#the-32-bit-fix), now **Observed**). Unpatched, fullscreen Direct3D asks for a 16-bit mode and Glide locks its frame buffer in 565 write mode, so both agree with Bink's RGB565 (*Inferred* from the code). The mismatch remains only in Direct3D's window mode (`[Display] Windowed=1`): its render target has the desktop's 32-bit format. That case is fixed in SummonerFix (`[Fixes] MovieSurfaceFormat`) and in the fixed and experimental builds' source (`movie_blit_frame`), which pass Bink the locked surface's real format; the 32-bit fixed and experimental builds have the same Direct3D window mode, so the earlier "not needed in the fixed builds" held for OpenGL only. The 64-bit build has no Direct3D. Screenshots and save thumbnails in that window mode (`gr_d3d_read_backbuffer` reads 2 bytes a pixel) are a separate open item.
- ~~Fix the cutscene uptime bug~~: done 2026-10-14 (see [SummonerFix](summonerfix/index.md#fixes)).
- **World sounds too quiet with the default sound setting: done 2026-10-16** (SummonerFix `bugfix.c`, K260; the slider is now linear).
- **Story state lost on load: no fix needed (2026-10-16).** G130 and G131 cannot happen in retail play: the game refuses saving in TempleINT2 once `mach_intro` is set and in the Jade Temple once `got_laharah_spirit` is set (`savegame_location_allowed`, tested in agent mode). See [Bugs](sum-exe/game-bugs.md).
- **Flickering right bar after cutscenes: fixed 2026-10-16** (a SummonerFix bug, K280: the strip right of the centred menus was never cleared).
- **Sounds cut off after a fade (candidate for SummonerFix, K294): not reproduced 2026-10-18** (only the music stream faded in 80 s of play and fighting; see the bug page). A sound that ends during its fade leaves the fade flag on its channel; the next sound on that channel is cut within 75 ms and the old DirectSound buffer leaks. `character_play_move`'s 100 ms fade makes it happen in normal play. A fix: wrap the `ds_channel_is_playing` call in `ds_channel_update_fade` (`0x55d6f8`) so a stopped channel also clears flag 8 and is released. To reproduce before fixing (the user's rule for fixes).
- **Bug-fix pass 2026-10-17/18:** 42 fixes in SummonerFix `[Fixes]`, each with its own switch; the list is in
  [SummonerFix](summonerfix/index.md) and [Bug fix priorities](sum-exe/bug-priorities.md). Decisions: G15 dice and K30
  boss bars kept, leech drains (G100), party healers always heal and enemy healers a little more than before (G229),
  K11 camera angle and K63 click reach kept, G250 moved to Future projects.
- **Robe of Restoration heals the attacker: fixed 2026-10-16** (G300, reproduced in game first; SummonerFix `bugfix.c`).
- **Print Screen above 1024 rows (C290): avoided 2026-10-16.** With `GameHeight` above 1024 SummonerFix switches screenshots to Targa. Not tested in game.
- **Brightness under OpenGL: done 2026-10-16** (SummonerFix `gamma.c`, K90): a shader pass, with the monitor gamma ramp as the fallback; the user chose the most compatible option with a small cost.
- **Bug fix order: ranked 2026-10-16** in [Bug fix priorities](sum-exe/bug-priorities.md) (impact on a single-player game times ease of reproduction; visual-only, multiplayer-only and latent bugs lower). Next from the top: G4, G215, C250, G8, G12.
- **Golem hit effects (K20) and the death popup's row offset (K170): fixed 2026-10-16**, both reproduced in game first (SummonerFix `bugfix.c`). K170 turned out to be multiplayer only. K272 (one shadow size for everyone) is deferred: a fix needs a design for the table's sizes.
- Direct3D renderer: find which DirectDraw/Direct3D call fails at `0x539b41`
  (low priority while OpenGL works).
