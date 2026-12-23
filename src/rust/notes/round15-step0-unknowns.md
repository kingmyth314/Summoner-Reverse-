# Round 15 step 0: four Unknowns of round 14 (2026-12-23)

Agent "unknowns", base 60b12cbb. Builds: `--rust` and `--rust-check` (x64 experimental clang, short `--out` folders), rebuilt after the
crash of the test machine at 16:15 (every run before it was discarded). Runs in the shared test folders through the game lock, `Sum-orig.exe`
through the orig lock, crashes located with llvm-mingw's `lldb` attached in batch mode. Summary:

| Unknown | Answer | Kind | Fix |
|---|---|---|---|
| 1a `keys-bindings-mouse`, one more random call from frame 423 in `--rust-check` | the check glue of input_os marked a `[KeyBindings]` key twice | check-mode artifact (glue) | yes, committed |
| 1b `writer-ls-jadetemple-v2`, pictures at 6,420 and 6,480 in `--rust-check` | the loading screen's progress callback runs by wall clock; the slower check exe draws one more loading frame, which advances the fade | the original's behaviour (wall clock during a load), seen through check mode's speed | none (proposal below) |
| 2 Vulkan host trace without its shutdown lines under `RustHost=0` | the exe crashed in the C++ `vk_shutdown` at every Vulkan exit: an 8-aligned Rust array cleared with `movaps` | port bug (Rust shared state) | yes, committed |
| 3 `walk-masad` state changed by `RustGlFault=1` | not reproduced on 60b12cbb: 3 pairs, with gl2's instruments, state identical | **Unknown** | none |
| 4 four scenarios crash in every build | developer console commands and harness shortcuts; `Sum-orig.exe` crashes the same way in all four | the original's behaviour, reached by harness or console only | none |

## 1a. keys-bindings-mouse (check mode marked a key twice)

**Observed:** the `--rust` state trace pauses at frame 422 (`s 4 0 205`) and resumes at 482, after the second middle click. The
`--rust-check` trace pauses at 422 and resumes at 423 at once; from there the game runs while `--rust` is paused, hence the extra `rand`
(1,826 against 1,825) and the moved characters. The scenario binds `MouseMiddle=Space` (pause).

**Cause (Observed in the code):** `mouse_msg_handler` sends the buttons through `modern_mouse_button` (`modern/keys.cpp`), which for a
button bound to a key calls `key_mark`. In check mode the C++ `cpp_mouse_msg_handler` called `modern_mouse_button` directly, and the
Rust side then called it again through the plain callback `input_os_c_mouse_button`. The key state is outside the handler's compared groups
(`S_MOUSE`), so nothing rolled the second press back: Space was pressed twice, the pause toggled on and off. Only a binding to a key shows
it; a second `mouse_mark_button` of the same button changes nothing that survives the snapshot restore.

**Fix (3d655029):** `input_os_c_mouse_button` is a world call of the glue (`K_mouse_button`, with the call-back recording of the other
call-back kinds), and the C++ handler calls it under `RUST_INPUT_OS`, so the C++ side makes and records it and the Rust side replays it.
Outside check mode it is the same direct call. **Observed after the fix:** `--rust-check` against `--rust`, 1,500 of 1,500 frames
identical; `mouse_msg_handler` 52/52 calls, 0 differences; `rust-input_os-difftest` 4 seeds × 60,000 cases, 0 differences.

**Not checked (Inferred candidates of the same kind):** the other plain callbacks of the input_os glue that have effects outside the compared
groups and run on both sides: `input_os_c_print_to_console` (a console line twice), `input_os_c_camera_push_state` / `_pop_state`. No
scenario showed a difference from them.

## 1b. writer-ls-jadetemple-v2 (pictures 1 frame apart)

**Observed:** `--rust-check` against `--rust`, run again on the rebuilt exes: state identical in 12,000 frames; pictures differ at 6,420 and
6,480 only. The two pictures are the world map just after its load; every pixel of the 4:3 game area is 0 to 3 levels brighter in the check
run (2.3 million pixels, mean +0.8), the bars at the sides equal: the black fade-in overlay is one step further on. In the GrTrace the load
frame 6,381 has 9 flips in the check run against 8, and the fade's draw calls end one frame earlier (6,493 against 6,494).

**Cause (Observed in the code):** `progress_update` (vsdk progress unit, 0x503e80) calls the loading screen's `LoadingScreenDraw` when
`timer_get(1000)` passes the next 100 ms mark; each call flips, and `gr_flip` runs `gr_draw_fade`, which advances a running fade by
`reported_frametime`. The number of loading frames therefore follows the wall-clock length of the load. The check exe loads more slowly
(it runs both sides), so it drew one more loading frame. Inferred: the same can happen between any two builds or runs whose load crosses a
100 ms mark differently; `--rust` and the settled build happen to agree here (3 of 3 runs in round 14).

**Proposal (not made):** under `[Debug] FixedFrameTime`, give `progress_update` a virtual clock (a fixed step per call, as the cutscene clock
`exp_repro_time_ms` does), so the number of loading frames no longer depends on the machine. It changes the harness's timing of every load,
so all golden traces would need making again: a decision for the lead.

## 2. RustHost=0 under Vulkan: the exe crashed at exit

**Observed:** desk2's runs show more than the missing lines: every `RustHost=0` Vulkan run (window, borderless and exclusive) lacks the
at-exit report lines that `RustHost=1` writes (0 against 1,051), so the process ended early. With `lldb` attached to a windowed `RustHost=0`
Vulkan run: access violation in `vk_shutdown` (C++, `modern/vk_device.cpp`) at `movaps %xmm0, 0x30(%rsi)`, the clearing of
`vk_render_done`, `rsi` = its address, which ends in 8. Called from `gr2d`'s close in `game_shutdown_systems`.

**Cause:** under `RUST_HOST_VK_DEVICE` the shared statics are defined by the Rust (`host_vk_shared.rs`); `[vk::Semaphore; 8]` is 8-aligned in
Rust, while clang compiles `memset(vk_render_done, 0, 64)` and `memset(vk_frames, 0, ...)` with 16-byte aligned stores, as the x86-64 ABI
allows for an array of 16 bytes or more (AGENTS.md has the rule since round 1). `vk_frames` happened to be 16-aligned. The crash came before
`vkReleaseFullScreenExclusiveModeEXT` and before the display unit restores the desktop mode, so those host-trace lines were missing; the
desktop mode came back because Windows restores it when the process ends. The Rust host (`RustHost=1`) clears the arrays in Rust and never
crashed. Port bug, in the glue's shared state only.

**Fix (1ef78fe2):** both arrays are wrapped in `Align16<T>` (`#[repr(C, align(16))]`). **Observed after the fix (windowed Vulkan):**
`RustHost=0` reaches its at-exit report (1,051 lines), and `RustHost=0` against `1` is identical in state (1,800 frames), pictures (30) and host
trace. The exclusive cases need a desktop-block run: requested in `R15\lead\desk3.md`.

**Not checked:** other Rust-defined statics that C++ reads as arrays. A census of `#[no_mangle] static mut ...: [T; N]` with `align_of::<T>() < 16`
and `N * size_of::<T>() >= 16`, against the C++ that touches them, would close the class (lead's `requests.md`).

## 3. walk-masad and the blend factor fault

**Observed (2026-12-23, 60b12cbb, `--rust`):** `RustGlFault=1` against no fault, three pairs: plain state trace; with `--pixtrace 60`; and with
gl2's instruments (`--pixtrace 60 --gltrace --grtrace --tableimage --filetrace --globalsimage --startuplists`, ScreenTrace, SoundTrace,
DsTrace, HostTrace). The fault was active (80 of 80 pictures differ), and the state trace was identical in all 4,800 frames each time. Two
fault-free runs and two fault runs were each identical among themselves.

**Ruled out (Observed in the code):** the game reads pixels back only for the save thumbnail (`gr_read_backbuffer` from `new_saveload.cpp`),
screenshots and the harness's PixTrace; `walk-masad` saves nothing. The fault sits after GlTrace's record (gl2's summary: GlTrace identical),
yet gl2's run differed in GlTrace and GrTrace from frame 3,021, before the state at 3,022: the game itself drew differently first.

**Unknown:** what made gl2's single run (on its lane's tree 9db02ca9) diverge. Inferred candidates, both wall-clock paths of the original:
the loading screen's 100 ms callbacks (item 1b; walk-masad's one load in play is at frame 1,248, not 3,021) and the DirectSound play
position, which the game reads to see whether a voice or stream is still playing (gl2's DsTrace also differed, from frame 3,031). A fault that
makes drawing slower changes the wall-clock time per frame, and so both. Not reproduced, so not shown.

## 4. The four scenarios that crash in every build

All four use developer console commands (`[ConsoleKeys]`) or harness calls that a player has no way to make: the retail v1.40 has no way to
open the console (`docs/sum-exe/console.md`). Each was located with `lldb` on `--rust-check` and tried on `Sum-orig.exe` by wall clock
(`agent.mjs`, the menu's Load of the scenario's save; console commands through `callstr 50a210 "..."`, i.e. `execute_command_line`).

| Scenario | 64-bit crash (Observed, lldb) | Sum-orig.exe (Observed) | Kind |
|---|---|---|---|
| `writer-gameplay-character`, `player-console` | `character Joseph`: `cmd_character` → `Player::create(…, name = NULL)` → `Character::set_name` → `strcpy` from NULL | access violation at 0x44edcb (`character_set_name`), stack `player_create` 0x4338de, `cmd_character` 0x439acf | the original's, console only |
| `ai_think-stealth` | after `max_skills` and a direct `character_use_skill(0x16)` (sneak) for Joseph: `get_anim_root_speed(anim = -1)` from `update_locomotion_anim` / `ai_move_frame` | the same (0x51b262 `get_anim_root_speed`, from 0x45a350 `update_locomotion_anim`, `ai_move_frame`), 3 s after the call | the original's, console and a direct call |
| `avoidance-console` | two causes, each enough: (a) the third `summon` 100 frames after `summon_dismiss`: `get_anim_time_left` of the dying creature from `Character::move_frame`; (b) `avoidance no_remove` during a dismissal: later the old summon's `get_root_velocity` / `sum_root_velocity` read freed data (also with 600 and 1,900 frames between summons; the variant without `no_remove` plays to its end) | (a) `summon` 1.7 s after the dismissal: access violation at 0x51b008 (`get_anim_time_left`); (b) `no_remove` during the dismissal, the next `summon` 10 s later: access violation at 0x51a142 | the original's, harness summon and console |

Notes:
- **Scenario fault in `ai_think-stealth` for the original:** `callt 429410 0x16 0 0` works only in the 64-bit build, where the "this" slot is the
  first argument; `character_use_skill(int skill, void *target, Character *user)` is cdecl, so on `Sum-orig.exe` it called skill 0 and
  returned 0. `callt 429410 0 0x16 0 0` (stack arguments 0x16, 0, 0) is the original's form, and with it the original crashes.
- **(a) is a harness shortcut:** `summon_dismiss` ends the creature (`class_die`); `cur_summon` is cleared and the summon skill's cooldown
  starts while its death plays on. A player cannot summon again before the cooldown ends (`skill_is_usable`, 30 s, round 12), the harness's
  `summon` (`summon_create` directly) can. The scenario's 100 frames are 1.7 s. `ai_combat-summons`, with 600 frames, plays on.
- **(b)** is the developer command's purpose (areas kept on removal), and the next summon of the same Player record then reads the old
  creature's freed data. Inferred from the two runs; the exact read was not followed further.
- `Joseph` with the sneak skill: whether a player can give Joseph sneak without `max_skills` decides whether the `ai_think-stealth` crash is a
  player's bug (**Unknown**; the sneak-in move of a character without the cloaked animations leaves flag 0x400 set, `src/rust/notes/ai_move.md`).
  Until that is shown, none of the four belongs in `docs/sum-exe/game-bugs.md`.
- The scenarios stay as they are (they record the original's behaviour); they cannot be golden.

## Files

Fixes: `src/decomp/modern/rust_input_os.cpp`, `src/decomp/vsdk/unnamed_mouse_0x500a30.cpp` (under `MODERN_BUILD` and `RUST_INPUT_OS` only;
`VC6_STRICT=1` sweep after the change: 5,618 matched, 0 lost), `src/rust/pathfinding/src/host_vk_shared.rs`,
`src/rust/pathfinding/src/host_vk_device/device.rs`. `--rust` and `--rust-check` link with `unresolved 0; multiply defined 0`.
Requests to the lead: an exclusive-mode check of item 2 in `R15\lead\desk3.md`; the census of item 2 and the proposal of item 1b in
`R15\lead\requests.md`.
