# Round 7 scenario writer: targets (2026-12-16)

Written without a run (the writer never runs the game). Scenarios: `tools/repro/writer-*.txt` on the writer's branch
and in `R7\scen-queue\`. Kind: "player" = the game's own input (keys, clicks); "harness" = an agent command the game
never makes (`exitto`, `savenow`, `loadsave`, `npcgoto`, `callstr`), "console" = a developer console command bound
with a `#ini ConsoleKeys` line and sent with `postkey`. A harness or console path proves nothing about the game; it
is an equivalence test between builds.

## Step 0 (the plan's steps 0.2 and 0.4)

| Scenario | Save | What it reaches | Path | Result |
|---|---|---|---|---|
| writer-ui-options | 01-barbarian-fighter | the options screen (screen 12) three ways: from the play menu (closed by Cancel), again (closed by Esc), from the main menu (its Options entry, then F2; Cancel). The effects knob dragged 0.5 -> 0.8 -> 0.5, "invert camera" on and off; nothing accepted, so summoner.cfg is not written. ScreenTrace, ScreenTraceDraws, GrTrace on | player | queued 19:58 |
| writer-files-save-reload | pt-03 | a level change (lenele1b -> lenele1aa), `savenow`, `loadsave quicksave.sav` (a second epoch), `savenow` again; FileTrace on | harness | queued 19:58 |
| writer-files-save-reload-console | pt-03 | the same with the console's `loadgame quicksave` (no epoch: one state trace over the reload) | harness, console | queued 19:58 |
| writer-ls-console (fixed) | pt-03 | round 6's scenario with a door name that exists in lenele1b (`$door04-02-01`, from the level's `.s3d`), plus a `doors 500` listing | console, harness | queued 19:58 |
| writer-ls-lpalaceint-sneak-v2 | pt-04 | round 6's scenario cut at frame 7,800, before `navgoto $kingtrig` | harness | queued 19:58 |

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
