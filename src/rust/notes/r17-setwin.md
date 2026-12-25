# Round 17, setwin: the settings window in the game's exe (2026-12-25)

`Summoner-x64.exe -settings` opens the settings window; F10 in play does the same. Port of `src/summonerfix-config/config.c` (which stays, for Sum.exe).

## Files
- `settings.rs`: command line, one window per game folder, DPI, the windows' life. `settings/ini.rs`: read and write. `settings/keys.rs`: actions, key names.
  `settings/main_window.rs`, `pages.rs`, `display.rs`: the windows. `settings/win.rs`: Win32 helpers.
- `game/src/main.rs` looks for `-settings` before anything of the game starts: no log, no mutex, no game window.
- `host_keys.rs open_config_app`: brings this folder's window forward (class `SummonerSettings`, property `SummonerSettingsFolder` = a hash of the exe's
  folder), or starts its own exe with `-settings`. Agent command `configkey` calls the same code without a key press.
- Script editor: the marked block in `pages.rs`: `[Editor] Enabled`, `Key` (default ScrollLock), and "Undo the script editor's changes...", which calls `editor_backup.rs`
  (`rs_editor_backup_count`, `rs_editor_backup_undo`) with the exe's folder; those need nothing of the game. Grey when there is nothing to undo; it works at once, not with Save.
  After a failed undo it names the files of `editor-files.txt` that cannot be opened for moving.

## Rules of the window
- A value is written only if it differs from what the page showed when it was filled; pairs (width and height) go together. No change: no write, no file.
- Without an ini it shows the game's defaults and the first change makes the file.
- Keys are captured in the message loop, not with hooks.

## All 146 keys of summonerfix.ini
**Observed** in the source (`node tools/check.mjs --quick --list-keys`). [KeyBindings], [ConsoleKeys] and [Registry] are lists, not single keys: all three are read by the game,
the first two are written by the main window. `[Editor]` (Enabled, Key; read by the game, in the window) came with lane edsave.

| Section | Keys | Count | Read by the Rust game | In the window | Why |
|---|---|---|---|---|---|
| [Display] | Renderer, Mode, WindowWidth, WindowHeight, ExclusiveWidth, ExclusiveHeight, ExclusiveRefresh, Antialiasing, GameWidth, GameHeight, InterfaceScale, CenterMenus, CenterHud, SidePanelsOverWorld, RenderScale, FsrSharpness, FieldOfView | 17 | yes | yes | the Display page |
| [Display] | MaxTextureSize | 1 | no | no | SummonerFix only (Sum.exe) |
| [Display] | Brightness, Windowed, VulkanPresent | 3 | yes | no | the C app does not show them either; edit the ini. Windowed is for Direct3D and Glide, which the 64-bit game does not have |
| [Game] | MaxFPS | 1 | no | no | SummonerFix only (Sum.exe); the 64-bit game has [Experimental] FrameRateCap |
| [Game] | ConfigKey, SpeedKey, SpeedMode, SpeedBadge, CameraZoomMax, SkipIntroMovies, InteractRange, ContainerRange | 8 | yes | yes | main window |
| [Game] | SpeedFactor | 1 | yes | no | the C app does not show it either; edit the ini |
| [Sound] | Soundcard | 1 | yes | no | the C app does not show it either; edit the ini |
| [Fixes] | Enabled, BossHeight, ClickRadius, DamageDice, ShadowSizes | 5 | yes | yes | the four opt-in fixes; Enabled has no box, it is written as 1 only when one of the two fixes it gates is ticked |
| [Fixes] | RobeOfRestoration, WorldSoundVolume, OpenGLTextures, MetalHitEffects, PopupRowOffset, SaveOverwriteQuestion, PhoenixInferno, LuminarBeamTarget, SummonStashNoMove, SummonKeepsLeader, SpellRecoveryTimes, GoldPileAmount, MessageBoxPause, CanisTenGold, AiBlessCount, AreaCasterGone, SupportAiTarget, DetectionCone, LeechDrain, ConversationHover, SaveListThumbnail, ZaneEncounter, TriggeredShow, MountedRiders, BossMusic, RingSixtyThousand, MapLabelLimit, ShopCategoryButtons, InventoryCategoryButtons, AmbientSounds, PickupScrollbar, EdgeTurnAfterDrag, LootHighlightColour, KnockDownMessage, LongInstallPath, EffectSlotSpell, AreaSpellDistances, SpellHitSoundPosition, MapLabelsFull, SupportSpellPick, PrimarySoundBuffer, QpcFrequency, ScreenshotNumbers, EffectSearchGuard, BossAnchorsAlive, MurodBackBiteTimer, BossSpellInRange, SerpentSleepTest, LiangshanWave4, AimedAttackSkill, GoldPilesSaved, HotButtonHighlight, ComputerSpeedDefault, MovieSurfaceFormat | 54 | no | no | always on in the 64-bit game (owner, 2026-12-25): switches for Sum.exe only |
| [Experimental] | TentacleGrab, TentacleGrabChance, Autosave, AutosaveMinutes, AutosaveOnLevelChange, AutosaveSlots, FrameRateCap, VSync, HiResInterface, LevelReverb | 10 | yes | yes | Features page; TentacleGrab in the main window |
| [Cheats] | XpMultiplier, GoldKey, GoldAmount, SkillPointKey, SkillPointAmount | 5 | yes | yes | Cheats page |
| [Controller] | Enabled, DeadZone, CursorSpeed, CameraThreshold, TriggerThreshold, A, B, X, Y, LB, RB, LT, RT, Start, Back, DPadUp, DPadRight, DPadDown, DPadLeft, LS, RS, CameraLeft, CameraRight, CameraUp, CameraDown | 25 | yes | yes | Controller page |
| [Hybrid] | Dll, Skip, Only, Coverage, Dual, DualSamples, DualIgnore | 7 | no | no | developer builds of Sum.exe only |
| [Debug] | Diagnostics, CaptureEvery, FakeUptimeDays | 3 | no | no | SummonerFix only |
| [Debug] | ExperimentalLog, ScriptEditorKey, TestSaves, VulkanValidation, VulkanTiming | 5 | yes | no | test keys: never in the window |

## Different from the C app, on purpose
- The C app cuts the list's "Game key" column at 15 letters (display only, not changed). Until 2026-12-25 it also cut hotkey names at 7 letters (`char name[8]` in `Assign` and
  `AssignConsole`): "PageDow", "Backspa", which nothing reads. Fixed in config.c.
- Everything is checked before anything is written; the C app writes the options up to the first bad one. A file that cannot be written is reported and the page stays open.
- "Clear" on an action without extra keys writes nothing. Cheat keys must be keyboard keys (the game ignores others).
- Left out: single-fix boxes, "Enabled", Direct3D, Glide, dgVoodoo, ExperimentalLog, the Smart App Control warning. Direct3D or Glide in the ini shows as OpenGL and stays in
  the file until the renderer is changed.
- Tab works on every page; the field-of-view hint no longer lies over a check box; the controller page's right column is 40 px further right (three texts were cut); child windows
  stay on the screen; the layout scales with the monitor's DPI. A second `-settings` brings the open window forward.

## Evidence
All **Observed**, 2026-12-25, unless marked.
- `tools/settings-window-test.ps1` (43 s) drives the C app and the Rust window through window messages, each on its own copy of an ini, and compares the files byte
  for byte: options 138 checks, display 315, keys and lists 645 (PageDown and Backspace included), the Rust window alone 30 (no ini, refusals,
  write-protected file, second start, no log written, undo with hand-made files: Cancel, a file in use, done), text widths 4;
  0 different. The ini is first saved once by the C app, because it writes every key of a page and the Rust window only the changed ones. The C side is config.c compiled with
  a replaced `GetMessageA`: posted messages do not reach its hooks. The test allows the 15-letter cut of the C list.
- Unit tests: 304 passed (with edsave's), 9 of them of this module.
- The game in a window: with a settings window already open, and `MultiInstance=0`, the game started. `configkey` started the window; a second one brought it forward (still two
  processes). Inventory put on E in the window: E opened the inventory in the running game (screen 0 to 1), and no longer after "Clear". A console key worked at once.
  The game's log kept its first line. Closing the window left the game running.
- Texts fit at 96, 120, 144 and 192 dpi (`-dpi N`, measured, and pictures looked at).

- The script editor in play, on edsave's code (df181f2c), with `[Debug] Agent` set to 0 after the start: with the setting off ScrollLock opened nothing; Enabled and Key=F11 set in the
  window acted at once (ScrollLock nothing, F11 opened and closed it), and so did ScrollLock again.
- Undo with files of a real Save (the edits of `editor-masad.txt` from packed files: three loose files). Cancel: the same files, same hashes. OK with the game running: all three moved, only the
  packed level left. After loading the level again, Save wrote a script of 35,723 bytes instead of 36,292: the game had read the packed one. Undo with the editor open, and after the
  game was closed: the same. The game then started and loaded the level from the packed files.

## Not checked
- A real press of F10 (no real keys in this round): `configkey` replaces only the key test, `GetAsyncKeyState` and "the game is in front".
- F10 in exclusive full screen; the code that minimises the game was not changed (**Inferred**: works as before).
- A monitor really set to another scale, two monitors with different scales, Windows 10.
- **Inferred**: an edited level that is still open writes its changes again at the next Save after an undo (the question says to load it again). Undo during a Save was not tried.
- The undo button turning on by itself when the page comes to the front again after a Save (the page was opened anew each time).
- That the opened window really is in front of the game: only the log line and the process count were read.
