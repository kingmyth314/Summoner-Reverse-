# Round 7 scenario writer: targets (2026-12-16)

Written without a run (the writer never runs the game). Scenarios: `tools/repro/writer-*.txt` on the writer's branch
and in `R7\scen-queue\`. Kind: "player" = the game's own input (keys, clicks); "harness" = an agent command the game
never makes (`exitto`, `savenow`, `loadsave`, `npcgoto`, `callstr`), "console" = a developer console command bound
with a `#ini ConsoleKeys` line and sent with `postkey`. A harness or console path proves nothing about the game; it
is an equivalence test between builds.

## Step 0 (the plan's steps 0.2 and 0.4)

| Scenario | Save | What it reaches | Path | Result |
|---|---|---|---|---|
| writer-ui-options | 01-barbarian-fighter | the options screen (screen 12) three ways: from the play menu (closed by Cancel), again (closed by Esc), from the main menu (its Options entry, then F2; Cancel). The effects knob dragged 0.5 -> 0.8 -> 0.5, "invert camera" on and off; nothing accepted, so summoner.cfg is not written. ScreenTrace, ScreenTraceDraws, GrTrace on | player | RAN 20:04, two plain runs and coverage identical (2,000 frames). Screens as planned (info: 12, 0 after Cancel, 12, 0 after Esc, menu 14, 12, 14 after Cancel, 12 after F2, 14); the captures show the effects bar at 0.8 and each checkbox ticked (Observed, the second test folder's `agent\opt-*.bmp`); summoner.cfg unchanged in both folders (file time 2026-10-13) |
| writer-files-save-reload | pt-03 | a level change (lenele1b -> lenele1aa), `savenow`, `loadsave quicksave.sav` (a second epoch), `savenow` again; FileTrace on | harness | RAN 20:04, identical in both epochs (1,800 + 1,800 frames) and FileTrace identical (2 files written, 264 tables opened, 48 dumps) on two plain runs and coverage |
| writer-files-save-reload-console | pt-03 | the same with the console's `loadgame quicksave` (no epoch: one state trace over the reload) | harness, console | RAN 20:04, identical (3,600 frames, one epoch); FileTrace identical |
| writer-ls-console (fixed) | pt-03 | round 6's scenario with a door name that exists in lenele1b (`$door04-02-01`, from the level's `.s3d`), plus a `doors 500` listing | console, harness | RAN 20:04 on plain and coverage, identical (3,000 frames); the settled / --rust / check runs are the merge's |
| writer-ls-lpalaceint-sneak-v2 | pt-04 | round 6's scenario cut at frame 7,800, before `navgoto $kingtrig` | harness | RAN 20:05, identical (7,800 frames) on plain and coverage |

**Notes on step 0 (2026-12-16):**
- **The options screen and the widget lanes.** `new_options.cpp` draws its own `ui_button_state` table; it uses none of
  the vsdk widget classes (`ui_gadget`, `ui_slider`, `ui_checkbox`, ...). In reach-r6 those classes were reached beyond
  load only by `writer-states-loadgame` (the debug Load state 8, entered by `calli 401020 8`). Inferred from a source
  scan. So lanes 7 and 8 get their widget coverage from `writer-states-loadgame`, not from the options scenario.
- **writer-ls-console's crash (Observed 2026-12-16, test folders' `errorlog.txt`, 10:54):** settled, `--rust` and check
  read address 0x11 through a NULL pointer: `cmd_door_open`'s settled `lobj` (the name "SewerGrateBarHor17" is no
  door name: door names are the doors' named-path names). Plain survived on the unwritten stack value.
- **writer-ls-lpalaceint-sneak's crash (Observed, the same logs: plain 08:56, 08:56, 09:06 and 12:13, settled 11:25,
  `--rust` 11:26):** every build reads `ffffffffffffffff` in `ai_state::follow_path` (game/unnamed_ai_move_0x4b1410.cpp;
  the Rust port at the same load), with RAX = `ffffffff80000000`. The site is
  `ai_turn_speed_factors[(int)(dot(nd, dir) * 5.0f + 5.5f)]`, where `nd` is `path->next->pos - owner->pos`, normalized.
  When a character stands exactly on its next path node, `nd` is NaN and the conversion gives `0x80000000`.
  - Sum.exe at 0x4b3b92 calls `_ftol`, then `fld [eax*4 + 0x59d6e8]` (Observed bytes). In 32-bit addressing
    `0x80000000 * 4` wraps to 0, so the original reads entry 0 and goes on (Inferred).
  - The 64-bit build sign-extends the index and crashes. **A 64-bit port defect, not a game bug** (candidate for the
    lead: the C++ `MODERN_BUILD` form and the Rust ai_move port both need the 32-bit wrap or a NaN guard that gives
    index 0).
  - Which character, and whether the harness teleport puts it on its node, is Unknown.
  - The function is found by searching the crash's instruction bytes in a current plain build and reading its map
    (RVA 0xc5ebe; the same RVA as round 6's plain-b crash).

## The 88 functions whose caller runs but does not make the call, and the named paths

The 88 rows of reach-r6.md ("Never reached, with a reason", "a caller runs, the call is not made") in the round's 52
units, grouped by what would make the call (each checked in the source, 2026-12-16; Inferred unless a run is named):

| Group | Functions | What makes the call | Scenario |
|---|---|---|---|
| The console parser and its commands | `read_quoted_string` (console); the engine_misc porter's requests: `cmd_script`, `load_script`, `cmd_print_to_file`, `cmd_movement_vel_change` (never-reached for other reasons) | a quoted argument, `script`, `print_to_file`, the bool command's branches, `?` / `help` / `debug` | writer-console-engine |
| Typing into a screen | `key_to_ascii` (key) | the Save screen's description box (new_saveload.cpp), the automap's labels, the trade screen, ui_listbox | writer-files-saveload-screens; writer-ui-state8-widgets (the listbox) |
| The vsdk widgets in state 8 | `ui_gadget::clear_focus`, `ui_gadget::is_selectable`, `ui_button::is_selectable`, `ui_button::fire_click`, `ui_play_sound` | Tab (focus), a click on a button, a click in a list | writer-ui-state8-widgets |
| The vsdk widgets nothing in the single-player game creates | `ui_checkbox` (7), `ui_radio_button` (2), `ui_inputbox` (7), `ui_container` (5), `ui_container::get_mask_buffer`, `ui_gadget::get_mask_pixel`, `ui_state_bitmap::set`, `ui_pop_group`, `ui_static::set_text` / `get_text`, `ui_button::get_text` / `get_flags` / `get_drag_origin` / `can_accept_drop`, `ui_gadget::fill_inset`, `ui_tooltip::draw` | created only by the script editor and the multiplayer layout (unnamed_script_editor, unnamed_mlayout, editor_dialogs); the scan's "callers that run" are name matches of other classes' virtual functions | none: class (b) |
| The File write family | `File::write_int` / `_uint` / `_int16` / `_uint16` / `_uint8` / `_float` / `_vector` / `_matrix` / `_quaternion` / `_string`, `file_write_int16_array`, `file_write_vector_array` | `File::sync_*` in write mode; the only sync user is s3d.cpp, which opens level files for reading (`f.open(filename, 1, ...)`) | none: no write-mode sync in the game, class (b) |
| The cipher | `lfsr_cipher::crypt`, `get_key`, `set_key` | a file slot with the encrypted flag, set only by `File::set_cipher_key`, which has no caller | none: class (b) |
| LineFile | `LineFile::write`, `LineFile::close` | `close`: load_script with an existing .vcs file (none in the test folders); `write`: no caller outside LineFile | none (a .vcs file would have to be put in the test folder) |
| Timers of the free-running frame | `frametime_wait_us`, `timer_wait`, `debug_noop_frame_end` | the frame limiter in FrameDone and PollInputEvents' inactive-window wait; repeatable runs take the virtual-clock branch (`exp_repro_virtual`), which skips both | none in repeatable runs: class (b) |
| Command line, registry, CD | `cmdline_check_unknown`, `cmdline_take_argument`, `CmdLineParam::get_arg_int`, `os_registry_hkey_from_string`, `packfile_load_cd`, `packfile_fstatus` | start-up arguments, an unusual registry key string, a CD packfile, async file status | none: repro-run starts the exe with fixed arguments |
| Numlock and the key queue | `key_numlock_is_on`, `key_numlock_off`, `key_numlock_on`, `key_queue_not_empty` | `key_init(.., fix_numlock)` and the Pause key (0xc5); the progress callback's key test | not written (start-up options; Unknown whether the progress path can be timed) |
| Others | `bezier::eval`, `bezier4::eval`, `bezier::set_points`, `anim_track::calc_scale_controls`, `BitArray::fill` / `free` / `set`, `float_wrapper::get` / `set`, `Crc32::get`, `File::is_open`, `FileReader::seek` / `tell`, `GameTimer::read` / `write`, `RealtimeTimer::GetElapsedTime` / `reset`, `DebugError`, `mouse_clear_clicks`, `mouse_di_read` | data-dependent branches (a vfx channel of bezier type, a tga or vbm layout, an effect stream's state) or name matches; the anim_track one is unreachable per its porter | none written |

| Scenario | Save | What it reaches | Path | Result |
|---|---|---|---|---|
| writer-files-saveload-screens | pt-03 | the Save screen by F3: row 0 selected, the description edited (Backspace, W R T, Enter), Save (summoner<N>.sav through savegame::write); the play menu's Load: the newest save loaded (an epoch); Esc, Quit, Yes, L on the main menu, Load again (a third epoch). FileTrace and ScreenTrace on | player | queued 20:06 |
| writer-console-engine | 01-barbarian-fighter | the console parser's quoted strings, `script` (three forms), the bool command's branches with `?`, `help`, `debug`, a hex argument, an unknown command, `print_to_file` (writes console_commands.txt) | console | queued 20:06 |
| writer-ui-state8-widgets | pt-03 | the debug Load state 8: Down, Tab x3, C and A typed, a click in the level list, a click on Cancel (to the main menu) | harness (`calli 401020 8`), then keys and clicks | queued 20:06 |

**level_complete (0 of 10):** every caller is multiplayer-gated (the game_misc porter, requests.md, 2026-12-16; checked
in the source here: `mp_level_complete_check` from `mp_game_frame` under `MP_IS_HOST()`, the handlers only through
`mp_packet_table`). No single-player path: no scenario.
