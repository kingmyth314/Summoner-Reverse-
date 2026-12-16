# sound_log: round 6 pilot notes (2026-12-16)

Pilot `sound_log` of round 6 (`round6-plan.md`, "New checks"; no porting): a per-frame log of the sound calls the game
makes, and a tool that compares two logs. Sound (6 units, 222 functions, 3,959 lines) had no check before: the state
trace sees no sound call.

Files: `src/decomp/modern/sound_trace.cpp` (the log), `src/decomp/include/modern/sound_trace.h` (the renames), a
four-line block at the top of `vsdk/unnamed_snd_0x5204c0.cpp`, `vsdk/unnamed_sound_emitter_0x546150.cpp` and
`vsdk/unnamed_eax_0x521e40.cpp` (under `MODERN_BUILD`), one call line in `experimental/exp_hooks.cpp`
(`exp_frame_end`), `tools/sound-trace-diff.mjs`, and one settled never-written read in `game/living_entity.cpp`.

## Times (Observed, from the clock, 2026-12-16)

| Step | Time |
|---|---|
| Start (rules, pilots, plan read; prep commit e26a2fb merged) | 06:44 |
| Entry points found, design chosen, code written | 06:50 |
| First plain x64 build (3 min 15 s), strict sweep of the 3 sound units (95 match, 0 lost) | 06:54 / 06:58 |
| First runs (the game lock waited 8.5 min; slot 1's folder was held by another exe twice) | 07:05 |
| Two plain runs, `--rust`, No Sound compared; four fixes (below) | 07:13-07:20 |
| Plain, `--rust`, settled builds; sweep with living_entity (225 match, 0 lost) | 07:27 / 07:33 |
| Acceptance session (8 runs) | 07:43 |
| First planted fault not reached; two more fault builds and their runs (the game lock waited 17 and 25 min) | 07:47-08:37 |
| Notes, docs, commit | 08:40 |

## What it logs

`[Debug] SoundTrace=1` (64-bit `FIXED_BUILD` builds only; off by default, and with it off nothing is opened and each
wrapper only tests a flag) writes `agent\soundtrace.txt` (`SoundTraceFile`), one line per call:

    <frame> <dots><name> <arguments> [= <result>]

- `<frame>` is `exp_repro_frame`, the frame numbers of the StateTrace; an `E <epoch>` line opens each epoch; nothing
  before the first epoch (`SoundTraceBeforeEpoch=1` to include it) nor after `SoundTraceLast` (default: the
  `StateTraceLast` that `repro-run.mjs` sets; the game runs on until it is stopped, about 60 to 400 frames).
- Arguments: `h<slot>:<file>` for a sound record (sounds.tbl slot and its file name), `s<sig>` for a playing instance,
  `e<n>` for an emitter, floats with `%.9g` (exact), vectors `x,y,z`, the listener's orientation as three vectors, the
  EAX listener properties as an FNV-1a hash, EAX file names without their folder. A play's result is `s<sig> ch<n>`
  (the DirectSound channel).
- `<dots>`: one per enclosing logged call. The 54 wrapped functions are the game-facing ones of the three units: the
  snd_* layer (handles, loads, the five plays, stop, stop-fade, volume, pan, frequency, group volume, listener,
  frame, pause, level page-in and release, the 3D volume, pan and Doppler sums), the emitters (create, segment,
  delete, update position, set position, pause, unpause, frequency) and EAX (mute, restore, load, save, listener
  properties; the fixed build's level reverb calls the last two). Music, cutscene soundtracks and the console sound
  are the streamed plays; their stop is `snd_stop` / `snd_stop_fade`. A call from one unit into another is logged one
  level deeper (an emitter's `.snd_play_looping`); a call inside one unit (snd_play_3d's snd_play) is not.
- A `?` name is a question whose answer comes from the device and real time: `snd_is_playing`, `snd_get_frequency`,
  `snd_get_num_playing_channels`, `snd_is_eax_enabled`.
- Only the game thread's calls (an `X` line would count others; none seen).

**How it hooks** (Observed in the build): in the three units `modern/sound_trace.h` renames the public functions to
`cpp_<name>` (their declarations in `snd.h` with them, so the unit's own calls go straight to the bodies);
`sound_trace.cpp` defines the public names. The pattern of `REGISTRY_WRAPPED`. The VC6 build sees nothing (strict
sweep of the three units and `living_entity`: 225 match, 0 lost). A Rust module that calls a sound function through
its glue reaches the wrapper too, so the log is the same whichever side made the call (Inferred; no sound function is
ported yet).

Size: 18 MB for the 4,800-frame walk (212,402 calls; 187,000 of them `sound_emitter_update_position`, 37 level
ambients every frame), 6 MB for the 6,000-frame Undead Rider (68,376 calls) (Observed).

## The tool

`node tools/sound-trace-diff.mjs A B` compares call by call and names the first difference: epoch, frame, call, the
argument or result, and its class: `call`, `result`, or `answer` (only the answer of a `?` question differs).
Options: `--top` (only the game's own calls, no dots), `--no-results` (no results, no questions, `s*` for every sig,
and the two idioms below dropped), `--no-queries`, `--channels` (compare `ch<n>`, left out by default), `--skip NAME`,
`--last N`, `--all` (every differing frame, at most 50 listed), `--context N`.

## Acceptance (Observed, 2026-12-16, `walk-masad` 4,800 frames and `undead-rider` 6,000 frames)

| Comparison | walk | Undead Rider |
|---|---|---|
| plain against plain, default | **identical**, 212,402 calls | differs at frame 3,016: an **answer** (`?snd_is_playing s165` 0 against 1) |
| plain against plain, `--top --no-results` | identical, 188,037 | **identical**, 60,653 |
| plain against `--rust`, default | differs at frame 817: `snd_set_frequency` 13212492 against 0 (below) | the same at frame 727 |
| settled (`SETTLE_UNINIT`) against `--rust`, default | **identical**, 212,402 | **identical**, 68,376 |
| settled against `--rust`, `--top --no-results` | identical | identical |
| state traces, plain against `--rust` | identical, 4,800 frames | identical, 6,000 frames |
| planted faults | see below | |

### The planted fault

Three scratch builds (not committed), each run on `walk-masad` and compared with the plain run (Observed):

| Fault | Default comparison | `--top --no-results` | State trace |
|---|---|---|---|
| `party_select_member`'s confirm sound at volume 0.9 (`game/gameplay.cpp`) | identical | identical | identical |
| the move order's confirm sound at volume 0.9 (`game/gametarget.cpp`, `player_move_to`'s `game_play_sound`) | **caught at frame 804** (`snd_play h35:interface_confirm.wav`, argument 2: 1 against 0.899999976), and at 1,204; 2 of 4,801 frames differ | **caught at frame 804** | identical, 4,800 frames |
| the 3D volume's rolloff term + 1.1 instead of + 1.0 (`snd_calc_volume_3d`, inside the library) | **caught at frame 1** (`.snd_calc_volume_3d h122:ambient\cata-light-wind.wav` = 0.232103482 against 0.217668712) | identical (the game's own calls do not change) | identical |

The first fault was in code the walk never runs (no portrait click): neither log nor trace can see it, which says
the scenario, not the check, decides the reach. Two runs of the move-order fault build gave identical logs (212,402
calls). A fault inside the library shows only in the nested lines, so `--top --no-results` is for comparing what the
game asks, the default for comparing the library too.

### A never-written read found by the log: the footstep's pitch

`Character::play_footstep` (`game/living_entity.cpp`) calls `snd_get_frequency(h, &frequency)` and then sets a random
pitch of 90-100% of `frequency`. In the 64-bit build `ds_get_frequency` fails (-1) on every footstep (Observed: 19 of
19 in the walk, 76 of 76 in the rider), so `frequency` is never written and the pitch comes from the stack: 12 to 93
million in plain (clamped to 100,000 Hz by `snd_set_frequency`), 0 in the `--rust` build, whose objects module's
update loop leaves other values below. The state trace cannot see it (the rand call is made either way since
2026-12-12). Settled to 0 under `#if defined(RUST_OBJECTS) || defined(SETTLE_UNINIT)` (the value the `--rust` runs
read); with it the settled build and `--rust` give identical logs. Count: **1 new never-written read**. Why
GetFrequency fails (a buffer without `DSBCAPS_CTRLFREQUENCY`?) and whether the shipped Sum.exe on real DirectSound
fails the same way: **Unknown**; if it does, every footstep's pitch in the original is stack garbage too (a game-bug
candidate, not confirmed in the game, so not in `game-bugs.md`).

## Does the log depend on the sound hardware?

Yes, in three ways (Observed):
1. **Real time.** Whether a sound still plays, and so which DirectSound channel a play gets and whether it gets one at
   all (`s-1` when every channel is busy), depends on the wall clock, not the game's frames. The game itself asks
   (`Character` move sounds: "stop it if it still plays", `living_entity.cpp`; `music_is_playing`; the console
   sound), and the emitters retry a play that got no voice. So two runs of one exe can differ in the calls the game
   makes, not only in answers: the Undead Rider at frame 3,016 (a `snd_stop_fade` in one run only). `--top
   --no-results` removes exactly these (questions, sigs, the stop after a question, the calls on a sig in the frame
   of its play) and was identical on every pair.
2. **No device.** Run with `[Sound] Soundcard=No Sound` (`snd_disabled`; plays return -1, emitters are off): the walk
   logs 11,054 calls against 224,579. Even with `--top --no-results` they differ from frame 0: no emitter exists, so
   the game makes none of its emitter calls, and the music is restarted when `music_is_playing` says no. With the
   emitter, streamed-play and stop calls skipped as well, the rest (every footstep, hit, voice and interface sound,
   with its position and volume) was identical except the music's handle and stop calls (2 frames in the walk, 3 in
   the rider). A machine with no sound device takes a different path (`ds_init` fails and leaves `snd_disabled`
   clear, docs/sum-exe/sound.md) whose log was not run: **Inferred** to be like No Sound, since every play returns -1.
3. **Garbage.** The footstep's pitch above came from the device failing a call.

So the log is a check for builds compared **on one machine with one sound setting**, with `--top --no-results` when
the scenario has more than about 16 sounds at once.

## What did not work, and the fixes made during the round

- The EAX file name carried the test folder (`rebuilt-test` against `rebuilt-test2`): logged without its folder.
- The log ran on after the scenario's last frame: `SoundTraceLast` now defaults to `StateTraceLast`.
- The channel number differed in every run with overlapping sounds: left out of the default comparison.
- `snd_get_frequency` logged the caller's unwritten value on failure: now `-1 -`.
- Twice the second game slot's folder was held by another agent's exe (`EBUSY` on `repro-statetrace.txt`); a retry a
  minute later worked.

## For the later rounds

- Round 16 (the sound port) can be checked with this log at the wrappers' line: it is the boundary between the game
  and the library. Port the library under the wrappers and the game's calls stay comparable; the nested lines then
  check the emitters.
- Compare against the settled reference build, as for the state trace.
- If a strict comparison is wanted on busy scenarios, the repeatable-run mode needs a virtual sound clock
  (`snd_is_playing` and the free channel answered from the game's frames and each sample's length); not done here,
  because it changes what the game does (as `FixedFrameTime` does) and was not asked for.
- The log is large; a per-frame hash with the readable lines only on change (as the screen trace) would cut it by
  about 20 times if many scenarios are kept.
