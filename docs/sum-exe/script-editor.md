---
title: "Script editor"
parent: Sum.exe
nav_order: 6.35
---

# Script editor
{: .no_toc }

1. TOC
{:toc}

**Summary:** the retail `Sum.exe` v1.40 still contains Volition's in-game level script editor.
It edits navpoints, creatures, doors, ambient sounds, clickable objects, level items and the
action lists of level and cutscene scripts, and saves them back to `.tbl` files. It runs only
while bit `0x80` of `game_flags` (`0x5fbfd8`) is set. **No code in the retail binary sets
that bit** (**observed**), and no console command, key or command-line switch does it.
[SummonerFix](../summonerfix/index.md) can toggle it with a key (`[Debug] ScriptEditorKey`).
*Updated 2026-12-25:* every version now has it as a setting, `[Editor] Enabled=1`, and it answers the mouse and the keys; in the 64-bit game it is
also safe to save with: [The editor as a setting](#the-editor-as-a-setting).

{: .important }
**Tested 2026-10-14 in agent mode:** setting bit `0x80` during gameplay (first by writing memory,
then with `ScriptEditorKey=F12`) opens the editor at once. The main bar appears below the
middle of the screen with Save, Load, Pause, < Time, the action list, Change, Edit, the mode
button (Creature), < Prev, Next >, Pos, Ori, Y, Cutscene Script, New and Del. "Level time" is
shown, the HUD is hidden, and navpoint markers are drawn in the world. Clearing the bit closes the
editor and brings the HUD back. Nothing was edited or saved in the test. The rest of the page is
from the disassembly; the evidence table lists function addresses, not REA evidence IDs.

{: .important }
**Tested 2026-12-20: the buttons never answer in v1.40** (**observed**, code and game). Nothing in game state 4 calls
`ui_process` (`0x530330`; its only callers are `state_loadgame_frame` and `ui_poll_and_process`, used by the help, loading
and automap states), so the editor's windows are drawn but get no mouse and no keys. A click on a button goes on to
`script_editor_handle_input`, which reads the mouse itself (a click on the mode button selected the character behind it).
With `ui_process` called from `input_drain_events` while bit `0x80` is set (the 64-bit build since 2026-12-20; Sum.exe
patched in memory the same way), a whole session worked: navpoint, level item, ambient sound, new creature, Save. Save
refuses a file that is still inside a `.vpp` ("read-only ... Make sure you have the file checked out"), and writes the new
files into the game folder itself. Details, the patch and the file comparison with the 64-bit build:
[editor-trial.md](../../src/rust/notes/editor-trial.md).

{: .important }
**Tested 2026-12-21 (round 13), Sum.exe against the 64-bit build** (**observed**): the action lists, Load, placing, renaming,
dragging and deleting each kind of object, camera navpoints, the door and click-object windows, a cutscene script, a town, C221
and C222 wrote byte-identical files in both, except positions that follow the mouse. Load lists only loose script files; the door
window shows its sound values as `.0` and, with no sound in its list (packed sounds), its OK removes the door's sounds; saving a
loaded cutscene script dropped its object records. Details: [editor-trial.md](../../src/rust/notes/editor-trial.md), section 5.

## How the editor is switched on

### The gate

`game_render_frame` (`0x438dc0`) calls `script_editor_frame` (`0x4e01f0`) every frame, with no
condition of its own. The editor function then tests one bit (**observed**):

```nasm
4e01f0: mov  al, byte ptr [0x5fbfd8]   ; game_flags
4e01f8: test al, 0x80
4e01fa: jne  0x4e0205                  ; bit set: run the editor
4e01fc: call 0x4e2ad0                  ; script_editor_close (returns at once if the UI was never built)
4e0204: ret
4e0205: mov  al, byte ptr [0x256b73c]  ; script_editor_ui_created
4e020c: jne  0x4e0213
4e020e: call 0x4e0690                  ; script_editor_create_ui, first frame only
```

So the editor opens on the first rendered game frame after the bit is set. It closes, and
destroys its windows, on the first frame after the bit is cleared (**observed**).

Two other functions read the same bit (**observed**):

| Function | What bit `0x80` changes |
|---|---|
| `camera_process_input` (`0x434660`) | camera keys and mouse are ignored while `script_editor_no_window_open` (`0x4e01a0`) returns 0, that is while the action, save, load, parameter or New window is open |
| `charinfo_free_moves` (`0x4484a0`, test at `0x4484d2`) | skips freeing character move data, *inferred* so that the editor's move lists stay valid |

### Nothing in the retail game sets the bit

Every instruction that writes `game_flags` was listed with
`node tools/asm.mjs grep "(mov|or|xor|and) (dword|byte) ptr \[0x5fbfd8\],"` (29 sites), and the
value each one stores was checked (**observed**):

| Writer | Effect on the low byte |
|---|---|
| `state_boot_enter` (`0x431c60`) | sets the whole value to `1` |
| `state_title_enter` (`0x431e20`) | keeps only `0x1c`, then ors in `1` or `2`: **clears `0x80`** |
| `mp_local_player_create`, `state_mp_lobby_leave` | set the whole value to `2` or `1` |
| `game_pause` / `game_unpause` | bit `0x4` |
| `cutscene_play` / `cutscene_cleanup` / `cutscene_change_level_for` / `cutscene_play_escape` | bits `0x10`, `0x20`, and `0x8000` (`or ah, 0x80`, which is the high byte) |
| `FrameEnd` (`0x4328b0`) | clears `0x40` (screenshot) and `0x8000` |
| `PollInputEvents` (`0x432710`) | sets `0x40` (PrtSc) |
| the rest | bits `0x100`, `0x200`, `0x1000`, `0x10000`, `0x20000`, `0x40000` |

None of them sets `0x80`. The `or ah, -0x80` writes in `mainmenu_confirm_new_game_cb`,
`cutscene_play` and `cutscene_cleanup` set `0x8000`, a different bit (**observed**). The four
bytes `d8 bf 5f 00` (the flag's address) occur 633 times in the file, all inside `.text`, so no
data table, option parser or console variable points at the flag (**observed**). The
[console command list](console.md) has no editor command; the editor's only console commands are
`remove_nav` and `render_s3d_navpoints` (**observed**). The command that sets the bit was most
likely removed from the shipping build or never compiled in (*inferred*).

### The editor as a setting

Since 2026-12-25 (**Observed** in all three: the Rust game, the 64-bit C++ build, and `Sum.exe` with SummonerFix). In `summonerfix.ini`:

| Key | Default | Meaning |
|---|---|---|
| `[Editor] Enabled` | 0 | 1 = the key below opens and closes the editor in play, and its windows get the mouse and the keys |
| `[Editor] Key` | `ScrollLock` | used by neither the game nor the editor |
| `[Editor] Extras` | 1 | the Rust game only, since 2026-12-26: undo, the list of levels, saving into a mod and the questions below. 0 = the editor without them |
| `[Debug] ScriptEditorKey` | none | the older setting; works whatever `Enabled` says, and now gives the input too |

The 64-bit game has both in its settings window (`F10`).

#### In the 64-bit game

`Summoner-x64.exe` saves differently from the original (**Observed** 2026-12-25; the C++ builds and `Sum.exe` are unchanged):

- **Copies first.** Every file a Save will change is copied to `data\editor-backups\<date>_<time>\<level>\`. A file that is still packed in a `.vpp` is taken
  out of the archive for that, so packed levels can be edited and saved.
- **All or nothing.** The new files are written aside and exchanged by renaming. If one cannot be exchanged (a program has it open), every file stays as it
  was, and the editor's window names the file and the reason.
- **Undo.** The settings window's "Undo the script editor's changes..." moves everything the editor made to `data\editor-backups\<date>_undone\` and puts the
  old files back. Nothing is deleted, and a file that something else changed since is left alone. A level that is loaded keeps the changes until it is
  loaded again.
- **Load** also lists the scripts that are packed.
- **Keys.** While the editor is open its keys are not the game's as well, so Ctrl+S is only the editor's Save. F5 to F9 and F12 still go to the game.
- **Creature levels and types** are saved as the script has them. The running game scales levels on entering a level; the creature window shows the
  script's own number, the one Save writes.

Not tested: a full disk, a power cut in the middle of the exchange, a game folder that needs administrator rights.

**Since round 20** (**Observed** 2026-12-26 unless noted; `[Editor] Extras=0` turns all of it off):

- **Undo and redo.** Ctrl+Z, Ctrl+Y or the buttons above "Level time", with a text that says what will be undone. Up to 200 steps, and they stay after a Save. Undo sets
  back what a Save writes; it does not wake the dead or walk a creature back in the running level.
- **Levels.** The button lists the 136 pairs of level and script. 134 open; `endgame` has no script, and the multiplayer script `Liangshan_m1` would stop the game. Opening one **ends the
  running game**, so it asks first. Until you load a save or start a new game nothing can be saved ("Cannot save in this area."), and while the editor is open there, the level's
  triggers, exits, cutscenes and Game Over rest.
- **Save into.** The Save window has a line for the place, and "Change" lists the game's folder, each [mod](../mods.md) and a new mod. It is the game's folder unless a running mod
  has one of the files; then that mod is suggested, and the window says so. All files of a Save go to the same place. A mod that is off is saved all the same; the editor
  offers to turn it on, from the next start. What it replaced in a mod is copied to `data\editor-backups\<date>_<time>\<level>\mod\`; "Undo the script editor's changes..." leaves mods alone.
- **Questions.** Load, another level, and anything that would throw away a changed cutscene script ask first. If the game itself leaves the level, the editor says the next time it
  opens that changes were lost.
- Its windows stand in the middle of a wide screen; before, they were in the lower right corner.

Not tested: a cutscene script saved into a mod, the Vulkan renderer, a person's long session.

### What a modder can do

- **SummonerFix key (tested).** Set `[Debug] ScriptEditorKey=F12` (any key name) in
  `summonerfix.ini`. During gameplay the key toggles bit `0x80` on the game thread
  (`src/summonerfix/keys.c`). **Back up the game first:** the editor's Save button writes loose
  `.tbl` files into `data\scripts` and `data\tables`, and several editor actions write wrong data into them; see
  [What Save can break](#what-save-can-break).
- **Memory edit after reaching the game (tested).** Set bit `0x80` of the byte at `0x5fbfd8` with a
  debugger or a memory editor while a level is loaded. `state_game_enter` (mask `0xfffbffff`),
  `state_game_leave` (mask `0xfffbfcff`) and `state_game_frame` keep the bit, so it survives
  level changes. Going back to the title screen clears it.
- **One-byte patch (untested).** Changing `jne 0x4e0205` at `0x4e01fa` (`75 09`) to `jmp` (`eb 09`) runs the
  editor in every game frame. Camera input and `charinfo_free_moves` would then still behave as
  if the editor were off, so setting the flag itself is the cleaner route.
- The editor lists files with `file_find_files` in `data\sounds\ambient`, `data\sounds\Doors`
  and the script folders. Whether those calls see files packed in `.vpp` archives, or only loose
  files, is *unknown*. Saving writes loose files into `data\scripts` and `data\tables`.

## Screen layout and modes

`script_editor_create_ui` (`0x4e0690`) builds every gadget once. The main bar
`script_editor_window` (`0x254c4e0`) is 640 by 60 pixels at y 420 (**observed**:
`ui_window__init(0, 0x1a4, 0x280, 0x3c, ...)`). Each frame `script_editor_frame` casts a mouse ray
(`gr_screen_to_world_ray`), runs `script_editor_pick_hover`, `script_editor_update_buttons` and
`script_editor_handle_input`, draws markers and prints "Cutscene time: %.1f" or "Level time: %.1f"
(**observed**).

The mode button `script_editor_mode_button` (`0x2556260`) shows the name of the current mode
from `script_editor_mode_names` (`0x5a08a8`). Its callback `script_editor_mode_button_cb` (`0x4e68e0`) opens
`script_editor_choice_window`, and `script_editor_choice_ok_cb` (`0x4eb780`) stores the choice in
`script_editor_mode` (`0x25629c0`) (**observed**). The table has six entries (**observed**, read
from the file):

| Mode | Name | What a click does (*inferred* from `script_editor_handle_input` callees) |
|---|---|---|
| 0 | Creature | select or place a creature on a navpoint (`script_editor_place_creature`) |
| 1 | Navpoint | add `$npc%.3d` level or `$cut%.3d` cutscene navpoints (`script_editor_add_navpoint`) |
| 2 | Camera | New adds a `$camera%.3d` navpoint at the camera's eye, heading 0, no layer (`0x4e6a30`, the function sum.symbols calls `script_editor_add_camera_navpoint`; no limit check, see [Bugs](game-bugs.md)) |
| 3 | Ambient sound | add or edit an emitter (`$ambient%.3d`, ambient window) |
| 4 | Door | open the door window for the picked door (`door_from_lobj`) |
| 5 | Click object | mark an object clickable (`lc_entry_add`); arrows drawn for every `lc_entries` record (**observed** in `script_editor_frame`) |

### Main bar buttons

Hotkeys are DirectInput scan codes passed to `ui_gadget__set_hotkey` (**observed**). In them `0x4000` is Ctrl and
`0x1000` Shift (**observed** in `key_mark`; `0x2000` is Alt).

| Button | Callback | Hotkey | Action |
|---|---|---|---|
| mode name | `0x4e68e0` | | opens the mode list |
| Pos / Ori / Y | `script_editor_on_pos_ori` (`0x4e6930`) | Q / W / E | latches one drag mode: move, rotate, height (*inferred*) |
| New | `script_editor_on_new` (`0x4e69a0`) | Insert, C | Creature mode: opens `script_editor_new_window` (the character list), then latches New for a click on a navpoint; Navpoint and Ambient sound modes: latches New; Camera mode: adds a `$camera` navpoint at once |
| Del | `script_editor_on_delete` (`0x4e6ad0`) | Delete, D | deletes the selection; refuses players and navpoints in use (live characters' starts, level script actions, location triggers only) |
| Save | `0x4e6fa0` | Ctrl+S | pauses, `script_editor_show_script_dialog`, opens the save window |
| Load | `script_editor_on_load` (`0x4e70e0`) | Ctrl+L | pauses, lists scripts, opens the load window |
| Pause | `script_editor_on_pause` (`0x4e7340`) | Space | toggles `game_pause` |
| < Time | `script_editor_on_time_back` (`0x4e7380`) | Backspace | resurrects characters and restarts the level script |
| < Prev / Next > | `script_editor_on_prev_next` (`0x4e7410`) | `,` / `.` | steps through characters or navpoints |
| Cutscene Script | `0x4e7920` | | toggles editing the cutscene script instead of the level script; event `0xf` unloads it |
| name box | `0x4e73d0` | | renames the selected navpoint or character (`navpoint_set_name`) |

The action panel next to it holds the action list `script_editor_action_listbox` (`0x254c9d0`),
append and insert (`script_editor_add_action_cb`, `0x4e7970`, Ctrl+A), Del (`0x4e7c70`), up and
down (`script_editor_action_up_cb` `0x4e7dc0`, `script_editor_action_down_cb` `0x4e7ee0`, Shift+Up
and Shift+Down), Change (`0x4e8000`) and Edit (`script_editor_edit_button_cb`, `0x4e8020`, Ctrl+E)
(**observed**).

## Windows

`script_editor_close` (`0x4e2ad0`) destroys twelve windows (**observed**). All are static
`ui_window` objects built by start-up initialisers.

| Window | Address | Contents and OK handler |
|---|---|---|
| main bar | `0x254c4e0` | buttons above |
| New | `0x25508e0` | creature or object list; Ok `0x4e83a0` stores `script_editor_new_selection` |
| action type | `0x2554d28` | list of action types; `script_editor_action_window_cb` (`0x4e8440`) |
| parameters | `0x2553110` | "Edit Script Parameters"; Ok `script_editor_params_ok_cb` (`0x4eb5c0`) reads the boxes with `atoi` |
| choice | `0x2550dd0` | mode list, and lists filled by `script_editor_fill_action_lists` (moves, `*.mvf`, `*.vfx`) |
| save | `0x2552c20` | "Script name:", "Filename:", Level script / Cutscene script radios, Save |
| load | `0x254f208` | name box, script list, Level scripts / Cutscene scripts radios, Load |
| ambient sound | `0x254a8d8` | `.wav` list from `data\sounds\ambient`, Min range, Volume, Roll-off, Loop Delay; OK `script_editor_ambient_ok` (`0x4eb3d0`) |
| door | `0x25629c8` | Opening / Closing sound lists from `data\sounds\Doors`, ranges, "Originally locked", "Pick skill modifier:", key item; OK `script_editor_door_ok` (`0x4ec270`) |
| door lock | `0x254b1f0` | clickable object (Click object mode): message text box, a "Give item" check box with a list and a count box, OK / Remove; OK (`script_editor_door_lock_ok_cb`, `0x4ec570`) stores the text (`+Messagebox:`) and the count as gold (`+Give:`), not an item (the list choice is not stored) |
| creature | `0x256b250` | Team radios (Friendly, Neutral, Hostile, Evil), Level; OK `script_editor_creature_ok` (`0x4ec730`) |
| level item | `0x2564540` | item name, list, Count; OK `script_editor_level_item_ok` (`0x4ecbe0`) |

## Data it edits

| Data | Address | Editor functions |
|---|---|---|
| level navpoints (750 x 0x30) | `navpoints` `0x24e4950`, count `0x2539f2c` | `script_editor_add_navpoint`, `script_editor_add_camera_navpoint`, `script_replace_navpoint_references` |
| cutscene navpoints | `cutscene_navpoints` `0x256b750` | same, with `$cut` names |
| script objects and their actions | `script_objects` `0x24f6230` (0x550 bytes each) | `script_create` (`0x4e88a0`), `script_editor_apply_action_params` (`0x4e84b0`) |
| script strings | `level_script_stringpool` `0x2539f18`, `cutscene_script_stringpool` `0x2571750` | `script_editor_store_string` (`0x4e4890`) |
| clickable objects, door locks | `lc_entries` `0x248ce40`, count `0x2491a68` | `lc_entry_add`, `script_editor_door_lock_ok_cb` |
| level items | `level_items` `0x24e3b50` | `script_editor_level_item_ok` |
| ambient emitters | level ambient list | `level_ambient_add` / `level_ambient_remove` |

The action types and their per-type parameter labels ("Time:", "dist from nav:", "Walk?",
"Label id", "Goto id", "NPC to follow", "synch_point") come from
`script_editor_delete_selected_action` (`0x4e7cd0`). They match the runtime actions run by
`script_entry_check_done` (`0x4dd780`); see [Level scripts](level-scripts.md) (*inferred*).

## Saving and loading

Save Ok (`script_editor_save_ok_cb`, `0x4eaf00`) calls `script_save_files` (`0x4e8e80`) and then
`script_save` (`0x4eac70`) (**observed**). The files are:

| File | Folder | Written by | Sections |
|---|---|---|---|
| `<level>_script.tbl`, or `<name>_cscript.tbl` for a cutscene script | `data\scripts` (*inferred* from `path_scripts`) | `script_write_level_script` (`0x4e9310`) with `script_write_navpoint` and `script_write_objects` | `$Level:` (cutscene scripts only), `#Town` (towns only), `#Navpoints`, `#Objects`, then for level scripts `#Doors`, `#Clicks` and a comment listing the level script creatures; `#End` |
| `<level>.tbl` (only after an ambient sound was changed) | `data\tables\levels` | `script_write_level_table` (`0x4ea1e0`), which copies the old file up to the `#Ambient Sounds` line, writes the ambient sounds of the current script's ambient navpoints and copies the rest from `#Triggers` on | `#Ambient Sounds` |
| `level_items.tbl` (only after a level item was changed) | `data\tables` | `level_items_write_table` (`0x4ea500`), which copies the other levels' sections and the other scripts' records of this level and writes this level's records again | `#Level:`, `$Name:`, `$Script:`, `$Item:`, `$Navpoint:`, `+Count:`, `+Event:` |

**Correction (2026-12-20, Observed in Sum.exe and the 64-bit build):** the Folder column is where the old files are found,
not where the new ones go. In a test the three new files appeared in the game folder itself; the old script file became
`data\scripts\masad_script.tbl.bak`, and the old `data\tables\levels\masad.tbl` and `data\tables\level_items.tbl` were
deleted. Save also refuses a file that is still inside a `.vpp` (read-only), so the tables must be loose first. Why
`File::open` puts a new file in the game folder is Unknown
([editor-trial.md](../../src/rust/notes/editor-trial.md)).

Only the script file gets a backup: `script_write_level_script` deletes an old `<file>.bak` and renames the
current file to it (`File__make_backup`, `0x514ae0`, is a `rename`) before it writes the new one. The two table
writers write a temporary file, delete the old table (`File__delete`) and rename the temporary file over it, so
the old level table and `level_items.tbl` are not kept (**observed**). `script_save` shows
"Script \"%s\" saved." on the editor's status line (`script_editor_set_status`, `0x4eacf1`). A read-only
file, a write error or "Unknown error occurred... Don't panic -- get Niq!" opens an "Error!" box with
`editor_dialog_show` (`0x4eadad`, `0x4eade4`), and `script_write_objects` opens a "Warning!" box for walk or
run-through commands that do not terminate (`0x4ea0d4`). All three pass a width of 400, the OK button, no
callbacks and window flags `0xb`. The box is a modal `ui_window` (flag `0x20` added at `0x430ebc`) with up to
10 lines of text; the other button sets (OK/Cancel, Retry/Cancel, Yes/No, Yes/No/Cancel) are never asked
for. `GameTick` frees closed boxes each frame (`editor_dialogs_free_closed`, `0x431640`) (**observed**).
`script_write_level_script` also counts names that occur twice ("*** DUPLICATE NAME ***")
(**observed**). The `"%d.int"` names that `script_save_files` formats (the first number not yet used in the
levels or tables folder) are those temporary files (**observed**). Whether a cutscene script is saved in the same layout that
`cutscene_script_load` (`0x4ed0f0`) reads (`$Num navpoints:`) is *unknown*.

Load (`script_editor_load_selected_script`, `0x4eb080`) calls `level_script_reload`, or
`cutscene_set_data_path` and `cutscene_script_load` when the Cutscene scripts radio is checked
(**observed**).

### What Save can break

*Since 2026-12-25 this section is about `Sum.exe` and the C++ builds. The Rust game fixes these bugs; see [Bug fixes in the 64-bit game](../rust-game-fixes.md).*

{: .warning }
Save writes what the editor holds in memory, and several slips make that wrong. Keep a copy of `data\scripts` and
`data\tables` (the tables are not backed up at all). From the disassembly (**observed** code; the in-game effect
*inferred*, *except C221, C222, G223 and K220: seen in both exes on 2026-12-21, see above*); details and addresses in [Bugs](game-bugs.md) (C220-C222, G220-G227, K220):

- **Ambient sounds of the whole level.** The level table is shared by all script variants of a level, but Save
  writes back only the ambients of the navpoints in the script being edited. Many variant scripts have none
  (`sewer_v2`, `masad_v2`, `Wolong2_v2`, `LPalaceInt_v2`, `TempleInt_v2` and others), so one ambient edit there
  deletes every ambient sound of the level; from a base script it still drops names no script defines.
- **`level_items.tbl`.** In a level whose section serves several scripts (`sewer`, `LPalaceInt`, `Wolong2`,
  `IonaExt02`, `Rand-Iceland01`, `Rand-OreniaNite01`), items of the other scripts can be written a second time
  under a navpoint of the current level.
- **Deleting a navpoint** moves the later navpoints down, but level items, cutscene script actions and dead
  characters keep pointing at the old slots and are saved under the neighbouring navpoint's name. The "in use"
  check does not look at them either.
- **Deleting the last action of a cutscene script** removes the last level script record instead; that character
  is saved without its level-script actions.
- **`+Prop:` lines** (a character's held item) are never written, so they disappear from the script.
- **Creature types and levels** (G314, found 2026-12-25): Save writes what the running game has, not the script. Entering a level scales weaker creatures
  to the leader's level, and scripts change types. In Liangshan 15 levels of 16 to 19 became 20; Masad's barbarian gets a `+Monster` line it never had.
- **The door window's OK** stores the sound range, volume and roll-off shown in the window, which the window fills
  wrongly (usually 0.0): the door's sounds go silent, also in the saved script.
- **A character on a navpoint of the other kind** (a camera or ambient navpoint, or a cutscene navpoint in a level
  script) is saved as bare `+Action:` lines, which the next load gives to the character before it.
- **A hang:** a level table without a line that is exactly `#Ambient Sounds`, or a `level_items.tbl` with neither
  this level's `#Level:` line nor `#End`, makes Save loop forever while the temporary file grows.
- **A crash:** Save while the Cutscene Script button is still latched after the cutscene script was unloaded.
- On an install whose tables exist only in `tables.vpp`, `File__delete` refuses the packed file (-3), so Save stops
  with an error after the script file is written and leaves the `<n>.int` file behind (*inferred*).

## How gadget callbacks are wired

Every callback is stored straight into slot `+0x244` of a static gadget, for example
`mov dword ptr [0x25564a4], 0x4e68e0` (`0x2556260 + 0x244`) (**observed**). Input boxes that
share one handler get it through a register (`mov esi, 0x4e0160` for the decimal filter, `mov edi,
0x4eb2e0` for the field handler).

`ui_gadget__send_event` (`0x52c330`) calls `callback(event, id)`. When the caller passes
`0xfffe7961`, `id` is the sender's own id at `+0x120`. A callback returns 1 when it handled the
event. Otherwise the event goes on to the parent container (`+0x268`) or the window (`+0x25c`)
(**observed**). That is why window-level handlers such as `script_editor_params_window_cb`
(`0x4eb530`) see their children's keys. Each button callback first compares `id` with the id
of its own button, for example (**observed**):

```nasm
4eb3d0: mov eax, dword ptr [esp + 0x8]   ; id
4eb3d4: mov ecx, dword ptr [0x256a570]   ; ambient OK button (0x256a450) + 0x120
4eb3e0: cmp eax, ecx
4eb3e8: cmp dword ptr [esp + 0x110], 0xc ; event 0xc
```

Events seen in the editor callbacks (meanings *inferred* from what the handlers do):

| Event | Sender | Meaning |
|---|---|---|
| `0x4` | input box | editing ended; handlers `atoi` the text |
| `0xc` | button | pressed |
| `0xf` | Cutscene Script button | second action; unloads the cutscene script |
| `0x13` | check box, radio button | state changed |
| `0x14` | input box | key typed; handlers test `ui_key` for Esc (`1`), Enter (`0x1c`) and Tab |
| `0x15` | input box | text changed; the `__complete` case blocks autocomplete the paired list |
| `0x18` | list box | selection changed; copies the entry into the paired input box |
| `0x19` | list box | double click; acts like Ok |

## Evidence

Function addresses stand in for REA evidence IDs on this page.

| Claim | Where |
|---|---|
| bit `0x80` gates the editor | `0x4e01f0` (`test al, 0x80` at `0x4e01f8`) |
| caller of the editor frame | `0x438e2b` in `game_render_frame` |
| other readers of bit `0x80` | `0x434671` (`camera_process_input`), `0x4484d2` (`charinfo_free_moves`) |
| no writer sets bit `0x80` | 29 write sites listed by `asm.mjs grep`; `0x431e56` clears it |
| six mode names | pointer table `0x5a08a8`: Creature, Navpoint, Camera, Ambient sound, Door, Click object |
| windows and callbacks | `script_editor_create_ui` `0x4e0690`, `script_editor_close` `0x4e2ad0` |
| callback convention | `ui_gadget__send_event` `0x52c330` |
| save path | `0x4eaf00` -> `0x4e8e80` -> `0x4e9310`, `0x4ea1e0`, `0x4ea500`; `0x4eac70` |
| load path | `0x4eb080` |
