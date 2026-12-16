# Round 5 of the Rust port: plan (draft, 2026-12-15)

Drafted on 2026-12-15 at the owner's request, from the [revised plan](../../../docs/future/rust-full-port.md#revised-plan-2026-12-15)
worked out with the advisor the same day. **Not launched:** the owner has not said go, and the module list is
provisional until the reach survey (step 0.3) has run. Line counts are whole files (`wc -l`, Observed 2026-12-15);
everything else is **Inferred** unless tagged.

Round 5 is the first round of the full rewrite. It does two things at once: it keeps porting gameplay and engine, as
rounds 3 and 4 did, and it tries the parts of the plan that nothing has tested yet (a check for the level scripts, an
interface screen with its own check, a host unit, cargo building the exe), so that their results can set the order of
the later phases.

## What round 4 taught (Observed, 2026-12-15; [Parallel round 4](../../../docs/future/rust-port.md#parallel-round-4-2026-12-15))

- The FIFO lock with four build slots and one game slot worked: the lock wait fell by more than five times, and the
  porting rate about doubled (about 1,700 whole-file lines per agent-hour).
- Launch to verified still took about 4 hours, because one porter stopped without a report (its folder unchanged for
  about 40 minutes before anyone noticed) and the game agent ran to a fixed budget.
- The four fixes made during the round explain every difference between the merged plain build and the plain before
  it (a build with them reverted was identical in all 48 scenarios).
- `player-console` and `items-popup` crash every build; `avoidance-console`, `ai_think-stealth` and
  `writer-gameplay-character` were not run.

## Step 0: before launch (lead)

1. **Lock and worktree setup as in round 4** (FIFO, four build slots, one game slot; `Sum.exe` and
   `hybrid-addrs.txt` copied into each worktree, `.addr` checked after the first build).
2. **Prep commit** with every slot (defines, `RUST_MODULES`, empty glue and `.rs` files), names prefixed
   `rs_<module>_*`, pushed before launch with the owner's yes.
3. **Reach survey:** one `--profile-units` build over the candidate units below *and the multiplayer units*
   (`unnamed_mp_objects_0x47f860.cpp`, `unnamed_mp_join_0x4ab0f0.cpp`, the `net`, PXO and lobby files), with the 86
   round-4 scenarios and the 48-level text run, and a trace check against plain. The multiplayer numbers answer the
   owner's question whether single-player runs through that code (if it does, it is ported where it is reached).
4. **The two open owner decisions** are settled first, since modules of this round may build on them:
   - the identity quaternion in `blend_bone_keys` for the plain 64-bit build (`CI_RESULT_IDENTITY`, skeleton.md);
   - `avoid_add_primitive`'s VC6 y rounding (D27213 or not; avoidance.md). This one touches only the VC6 build, so it
     can also wait.

## The porting modules (provisional, about 15,800 whole-file lines)

| # | Unit(s) | Lines | Note |
|---|---|---|---|
| 1 | `characterinfo.cpp` | 3,210 | the character, skill and chain-skill tables, their parser and 15 pools; a design note first, as objects had in round 3. Dropped from round 4 |
| 2 | `pathfinding_visibility.cpp`, `unnamed_states_0x431870.cpp` | 992 | visibility was trimmed from round 4 by the survey |
| 3 | `conversation.cpp`, `conversationctl.cpp` | 1,416 | dialogue state; `talkto` and `dlg` drive it. The screen-13 crash rule applies |
| 4 | `unnamed_fx_0x489c40.cpp` | 1,851 | effects; already has D27205 (round 4) |
| 5 | `vsdk/effect_mem.cpp` | 1,126 | effect memory; partly seen by the trace |
| 6 | `vsdk/unnamed_vfx_0x536950.cpp`, `unnamed_vfx_emitter_0x55ff00.cpp`, `unnamed_vfx_mesh_0x562a30.cpp` | 2,377 | particle systems; what the trace sees of them is Unknown, so the survey decides |
| 7 | `vsdk/parse.cpp`, `vsdk/unnamed_string_0x5566e0.cpp`, `vsdk/plainstring.cpp` | 2,121 | leaf utilities with a pure-function shape: the difftest carries most of the proof; the tables they parse are byte-compared (localize's dump of round 2) |
| 8 | `vsdk/unnamed_ca_mesh_0x50af80.cpp`, `game/unnamed_frame_0x4323e0.cpp` | 1,458 | follow skeleton (round 4) in the same chain |

If the survey leaves more than about 16,000 lines, module 6 goes first (least seen), then 1.

## The pilots (one agent each)

| Pilot | Job | Done when |
|---|---|---|
| **Script-state check** | add the level scripts' state to `StateTrace`: game flags, script variables, which triggers fired, the cutscene queue. The first workstream-0 check | it catches a deliberate fault in one level script, and the 48-level run is identical between two plain runs |
| **Interface screen** | port `new_mainmenu.cpp` (319 lines; reached by every run) and build a screen-state hash per frame (screen, focused widget, strings drawn) plus captures at fixed frames | the hash catches a mutant in the screen, and plain against `--rust` is identical in hash and captures |
| **Host unit** | port `modern/registry.cpp` (283 lines; the ini and registry layer) under a define, with hand-written FFI to the few advapi32 and kernel32 calls (no crate needed) | every setting read gives the same value in both builds (a dump of the settings at start) |
| **Inversion spike** | in its own worktree, a cargo-built exe whose Rust `main` calls the existing C++ linked as a library | the spike exe starts, loads a test save and plays one repeatable scenario with the same trace as plain; or a written reason why not, with what it would take |

The pilots do not merge into `main` unless they pass; the spike stays a branch either way and is written up.

## The agents (15 at most)

| Agents | Job | Game? |
|---|---|---|
| 8 porters | modules 1-8: port, difftest, one mutant per function, names prefixed | no |
| 4 pilots | as above | the script, screen and spike pilots through the game lock |
| 1 game agent | runs the survey's and the porters' scenarios on plain before the merge; scenarios for the conversation and characterinfo gaps; ends when the porters are done, not at a fixed budget | yes |
| 1 dual-call agent | dual calls of the new float functions against Sum-orig.exe | yes |
| 1 scenario writer | console and `callt` scenarios for the class-(b) gaps of round 4 (74 functions) and the new units | through the game agent |

## Rules carried over and new

- Carried: no `rm -rf` / `Remove-Item -Recurse` on variable, glob or computed paths; test saves only; one prep commit;
  difftest and a caught mutant per function; names prefixed; scenarios on plain before the merge; game work only
  through the game lock; the `.addr` check.
- New: **the lead checks every agent's folder every 30 minutes**, and an agent with no change for 30 minutes is
  asked or replaced. **No new crates in round 5**: the pilots use hand-written FFI, so nothing is downloaded; crates
  for the later host work (below) need the owner's yes one by one.

## Crates for the later host and renderer work (found 2026-12-15, not downloaded)

What the C++ host uses (Observed by grep, 2026-12-15): 26 FFmpeg functions in `modern/bink.cpp`, 95 Vulkan functions
at `VK_API_VERSION_1_3` in `modern/vk_*.cpp`, 11 WGL functions, XInput in `experimental/controller.cpp`, and the
Win32 window, registry and DirectSound calls. Candidates (versions as docs.rs listed them on 2026-12-15):

| Need | Crate | Note |
|---|---|---|
| Win32, WGL, XInput, DirectSound, registry | `windows-sys` 0.61 (Microsoft) | raw declarations only, no wrappers; one crate for all the OS calls |
| Vulkan | `ash` 0.38 (Vulkan 1.3.281 headers) | matches the renderer's 1.3 target; the newer 1.4 headers are only in forks |
| OpenGL | `gl` / `gl_generator` 0.14 | a loader generated at build time through `wglGetProcAddress`; hand-written is also reasonable for the original's OpenGL 1.1-era calls |
| FFmpeg | `rusty_ffmpeg` (raw bindings) or `rsmpeg` | both list FFmpeg 8; the project uses FFmpeg n9.0, so a version mismatch is likely (Unknown). With 26 functions, hand-written FFI with the few structure layouts checked against the headers is the alternative |
| Controller | `gilrs` 0.11 | not needed if XInput is called through `windows-sys`, as the C++ does |

Every crate also brings its own dependencies, each a download. Recommended: `windows-sys` and `ash` (large, stable,
and hand-writing them is error-prone); hand-written FFI for FFmpeg and OpenGL (small surfaces, and FFmpeg's version
fit is uncertain); no `gilrs`.

## Expected time (Inferred)

Round 4: about 1,700 whole-file lines per porter-hour. At that rate, eight porters on about 15,800 lines take about 1.5
hours of porting, about 3 hours from launch to verified with the merge and the game runs. The pilots are new work with
no rate; the spike can take longer than the round, and the round does not wait for it.

## Questions for the owner

1. Go for round 5 with 15 agents as above, after step 0?
2. Push the prep commit before launch (as for rounds 3 and 4)?
3. The two open decisions in step 0.4: the identity quaternion in the plain build; and `avoid_add_primitive`'s VC6
   rounding (now or later).
4. The crates for the later host work: `windows-sys` and `ash` as recommended, or a different set?
