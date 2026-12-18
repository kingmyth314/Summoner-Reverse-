# Round 9 of the Rust port: plan (draft, 2026-12-17)

Drafted on 2026-12-17 at the owner's request, after round 8 (pushed, fb3a211b), with the advisor. Launched on the owner's go
(2026-12-17, evening).

## Summary

Round 9 takes **the menu and side screens and sound: 15 units, 417 functions**, in eight lanes, with up to 12 agents.
Two things are different from round 8:
- **Three multiplayer screens leave the scope.** Character select, level select and item trade (97 functions) are
  screens 16, 18 and 19 of the multiplayer lobby. Item trade is opened only by a multiplayer packet handler
  (`mp_handle_it_rqst`). Under the rule "multiplayer is stubbed" they are not ported. That leaves 214 menu functions.
- **Sound needs its own check.** The screens' pattern (run the Rust, put the state back, run the C++, compare) would
  play every sound twice and create every sound buffer twice. A timer thread also refills the music and voice
  streams, and the state trace sees no sound. So step 0 builds two things before the sound lanes can be accepted: a
  log of every call the game makes into DirectSound, and check glue that is safe across threads.

## Scope (Observed: counts from the source and reach-r6.md; callers by grep, 2026-12-17)

| Lane | Units | Functions | Never reached (r6) | Notes |
|---|---|---|---|---|
| 1, save and load | `new_saveload` | 38 | 36 | the list shows the saves' file dates and the clock (`time`, `localtime`) |
| 2, options | `new_options` | 36 | 35 | writes the settings (`summoner_cfg_save`), gamma, volumes |
| 3, automaps | `new_automap`, `unnamed_worldmap_automap_0x42f1e0` | 69 | 47 | `cmd_show_coordinates` belongs here (round 8's note) |
| 4, side screens | `new_journal`, `new_assess`, `new_tutorial`, `new_credits` | 71 | 42 | assess is opened by the Assess skill (`new_spell.cpp`), and uses none of the 21 window functions left in C++ |
| 5, sound library | `unnamed_snd_0x5204c0`, `unnamed_eax_0x521e40` | 72 | 28 | EAX: 12 of 14 never reached |
| 6, DirectSound layer | `unnamed_ds_0x55bf90`, `unnamed_ds3d_0x55ddb0` | 66 | 19 | ds3d: 4 of 6 never reached |
| 7, streams | `unnamed_sndstream_0x566560` | 26 | 3 | `snd_timer_proc` runs on a `timeSetEvent` thread, under `snd_stream_lock`; the MS-ADPCM converter (acm*) and mmio |
| 8, game sounds | `gamesound`, `unnamed_sound_emitter_0x546150` | 39 | 9 | surface sounds, 2D/3D one-shots, emitters |

Not in round 9: `new_charselect` (34), `new_levelselect` (27), `new_itemtrade` (36): multiplayer. The "never reached"
counts are round 6's; step 0 measures them again.

## How the Rust reaches the OS (Observed in the crate sources, 2026-12-17)

- `windows-sys` 0.61 (already used) has the multimedia functions (`acm*`, `mmio*`, `timeSetEvent`) under its
  `Win32_Media_Audio` and `Win32_Media_Multimedia` features: new features of an approved crate, no new download.
- **It has no DirectSound.** DirectSound is COM: objects with tables of methods. The sound code uses about 28 of
  them (IDirectSound, IDirectSoundBuffer, the 3D buffer and listener, and EAX's property set).
- **Recommended: C++ shims for now.** Each COM call the ds layer makes becomes a small C function in the glue (for
  example `ds_buffer_set_volume(buf, v)`), and the Rust calls those. The shims are where the device log records and
  where check mode replays. When the host is ported (round 12), the shims move into Rust as hand-written `#[repr(C)]`
  method tables. No new crate either way; the alternative, the `windows` crate, is large and would need the owner's
  yes.

## Step 0: before the porters (the lead and two helpers, about 1.5 hours)

1. **Prep commit (lead):** the eight module slots as in rounds 7 and 8, the `windows-sys` features, and the screen
   trace parts of the new screens (save/load, options, the automaps, journal, assess, tutorial, credits) in format 4.
   Round 8 added its parts during the round, which forced reruns and caused the pulse-phase conflict.
2. **The device log (helper A):** `[Debug] DsTrace=1` logs every DirectSound, ACM and mmio call (method, buffer,
   arguments, result) with the frame number, and `tools/ds-trace-diff.mjs` compares two logs. SoundTrace stops at the
   `snd_*` entries, so a wrong buffer flag or volume conversion in the ds layer would show in no trace today. Each
   sound lane must show its planted fault caught here.
3. **Thread-safe check glue (helper A):** the shared helpers keep their snapshot in one static buffer per module.
   Round 8's one logged difference was very likely the harness's `quit` (agent thread) calling the compared
   `gameseq_set_state` during the main thread's `lobj_raycast` check (rerun three times: it did not repeat). The
   helpers get a per-thread check state. A compared function called on another thread is either checked there, under
   the game's own lock (the stream service runs under `snd_stream_lock`), or runs one side and is counted.
4. **The batch fix (lead):** the comparison batch lost the same job twice. Jobs are assigned to the two workers in
   advance, every expected output is checked after the run, and a missing run prints "missing", never `differs: 0`.
   The batch also produces the save `save_check-load` needs (skipped in rounds 6, 7 and 8).
5. **Reach (game agent and writer, starting first):** a `--profile-units` build over today's scenarios
   (`writer-r9-help-credits`, `writer-r9-journal-automap`, `writer-states-loadgame`, `writer-ui-options` and the
   rest) gives the real "never reached" list; the writer writes player-path scenarios for every screen of lanes 1-4
   and for the sound paths (music changes, voices, 3D sounds in combat, the options' volume sliders).

## The agents (12 at most)

- **Eight porters**, one per lane, in worktrees, with round 8's rules.
- **The scenario writer** and **the game agent** (acceptance runs, planted faults, dual calls, and the three
  scenarios whose `GrTrace` does not repeat: `writer-hud-buttons` from frame 1,429, `writer-hud-keys` from 840,
  `writer-ls-lpalaceint-v2` from 644; rounds 10 and 11, rendering, rest on `GrTrace`;
  *corrected 2026-12-18:* not on it alone, see `round10-plan.md`).
- **Helper A** (step 0's device log and glue; then it supports the sound lanes).
- The lead merges, runs the batch and the rehearsal.

## How each lane is checked

- **Menu lanes (1-4):** as round 8: state functions compared in check mode, draws by the screen trace's draw hash
  and `GrTrace`, one player-path scenario per screen, a planted state fault and a draw fault each caught in the game.
- **Sound lanes (5-8):** check mode runs the C++ first and the Rust replays its device calls (round 7's template for
  files, time and input), so nothing plays twice. Accepted when the device log, SoundTrace and the state trace are
  identical between settled and `--rust`, check mode logs no difference, and a planted fault is caught in the device
  log.
- **Hazards:**
  - Save and load: both game slots need the same `savetest\` contents with fixed file dates, and the new save row
    reads the real clock (`time`). Under repeatable runs the 64-bit harness gives `time` a fixed value (a harness
    change, 64-bit only).
  - Options: it writes the settings and the registry. Every scenario restores them (the ini already is; the
    registry key is saved and put back by the run).
  - The sound device: the logs depend on the device and the sound setting. Both slots use the same device; runs with
    No Sound are compared too.
- **Never reached:** EAX and ds3d are mostly never reached (no EAX device). Those functions are class (b) with a
  written reason.

## Expected time (Inferred)

About 7 hours from launch to verified: step 0 about 1.5 hours (the menu porters start at once; the sound porters
start on the shims and can be accepted only after step 0), the agents about 3 hours, the batch and the rehearsal
about 3 hours (about 240 scenarios on three builds).

## Questions for the owner

1. **The go for round 9**, with up to 12 agents.
2. **The three multiplayer screens stay out** (character select, level select, item trade), as multiplayer is
   stubbed. Agreed?
3. **DirectSound through small C++ shims until the host round**, then in Rust with hand-written method tables; no
   new crate. Agreed?
4. **A fixed clock for the save screen under repeatable runs** (a 64-bit-only harness change). Agreed?

## After round 9

Left: rendering (634 functions, rounds 10-11), then the script editor and listbox, `summoner.cpp`, the allocators
and the host (round 12), then the switch.

## The owner's answers (2026-12-17, evening)

1. Go for round 9.
2. The three multiplayer screens may be left out or pushed to the end.
3. DirectSound through C++ shims is fine, with a note to circle back (docs/future/rust-full-port.md, "Before the
   switch").
4. The fixed clock for the save screen is fine if it helps testing, as long as everything is back to normal when the
   whole project is finished (the same list).

## Results (Observed, 2026-12-18)

The full account is on [Parallel round 9](../../../docs/future/rust-port.md#parallel-round-9-2026-12-17-to-18).
Against this plan:
- **Ported: 377 functions of the 417.** The rest stay C++ (destructor locals, compiler-generated) or have no caller,
  each with its reason in the module's notes.
- **Class (a): 343 of 377** (coverage.md, "Round 9"); every one has a caught mutant.
- **Step 0 worked as planned:** format 4 was on main 33 minutes after launch, the shims and the device log after 62,
  the thread-safe glue after 113; no lane had to rerun its acceptance for a late trace change. The device log has
  one gap (the bytes a stream refill copies), recorded for round 10.
- **The batch** ran all 253 scenarios (each scenario's three builds in one folder, the fix of round 8's cross-folder
  pairs) in 3 hours 5 minutes; 251 identical; the two others are not differences of the port.
- **The rehearsal exe** (`khosani_lab`, `phoenix`, `ghost_rider` removed): 251 of 253 identical, the same two.
- **Time:** about 6 hours 10 minutes from launch to verified, not 7 (plus an hour for the rehearsal).
