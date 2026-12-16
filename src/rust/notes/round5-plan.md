# Round 5 of the Rust port: plan (draft, 2026-12-15)

Drafted on 2026-12-15 at the owner's request, from the [revised plan](../../../docs/future/rust-full-port.md#revised-plan-2026-12-15)
worked out with the advisor the same day. **Not launched:** the owner has not said go, and the module list is
provisional until the reach survey (step 0.4) has run. Line counts are whole files (`wc -l`, Observed 2026-12-15);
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
3. **The two open owner decisions**, settled before the survey:
   - the identity quaternion in `blend_bone_keys` for the plain 64-bit build (`CI_RESULT_IDENTITY`, skeleton.md).
     This one comes first: round 3's unexplained coverage-build differences came from that read, and the survey uses
     the same kind of build;
   - `avoid_add_primitive`'s VC6 y rounding (D27213 or not; avoidance.md). This one touches only the VC6 build, so it
     can also wait.
4. **Reach survey:** one `--profile-units` build over the candidate units below *and the multiplayer units*
   (`unnamed_mp_objects_0x47f860.cpp`, `unnamed_mp_join_0x4ab0f0.cpp`, the `net`, PXO and lobby files), with the 86
   round-4 scenarios and the 48-level text run, and a trace check against plain. The multiplayer numbers answer the
   owner's question whether single-player runs through that code (if it does, it is ported where it is reached).

## The porting modules (provisional, 13,978 whole-file lines)

| # | Unit(s) | Lines | Note |
|---|---|---|---|
| 1 | `characterinfo.cpp` | 3,210 | the character, skill and chain-skill tables, their parser and 15 pools; a design note first, as objects had in round 3. Listed for round 4 (module 10) but not among its final ten (Observed: no Rust define) |
| 2 | `pathfinding_visibility.cpp`, `unnamed_states_0x431870.cpp` | 992 | visibility was listed for round 4 but not among its final ten (Observed: no Rust define); `states` is the boot, title and load-game states of the game sequence |
| 3 | `conversation.cpp`, `conversationctl.cpp` | 1,416 | dialogue state; `talkto` and `dlg` drive it. The screen-13 crash rule applies |
| 4 | `unnamed_fx_0x489c40.cpp` | 1,851 | effects; already has D27205 (round 4) |
| 5 | `vsdk/effect_mem.cpp` | 1,126 | effect memory; partly seen by the trace |
| 6 | `vsdk/unnamed_vfx_0x536950.cpp`, `unnamed_vfx_emitter_0x55ff00.cpp`, `unnamed_vfx_mesh_0x562a30.cpp` | 2,377 | particle systems; what the trace sees of them is Unknown, so the survey decides |
| 7 | `vsdk/parse.cpp`, `vsdk/unnamed_string_0x5566e0.cpp`, `vsdk/plainstring.cpp` | 2,121 | leaf utilities with a pure-function shape: the difftest carries most of the proof; the text tables are byte-compared with localize's dump of round 2; the other tables they parse have no byte check yet |
| 8 | `vsdk/unnamed_ca_mesh_0x50af80.cpp` | 885 | follows skeleton (round 4) in the same chain (Inferred from the name) |

Not a porter's unit: `game/unnamed_frame_0x4323e0.cpp` (573 lines) is the end of every frame (the flip, the input poll,
pause; Observed in its header), part of the main loop, so it belongs with the inversion (phase 4). If the survey
leaves more than about 15,000 lines, module 6 goes first (least seen), then 1.

*Corrected 2026-12-15:* the first draft gave the modules as about 15,800 lines with `unnamed_frame` in module 8; they
summed to 14,551.

## The pilots (one agent each)

| Pilot | Job | Done when |
|---|---|---|
| **Script-state check** | add the level scripts' state to `StateTrace` behind its own opt-in key, so the 86 reference traces stay comparable: game flags, script variables, which triggers fired, the cutscene queue. The first workstream-0 check | it catches a deliberate fault in one level script, and the 48-level run is identical between two plain runs |
| **Interface screen** | port `new_mainmenu.cpp` (319 lines; reached by every run) and build a screen-state hash per frame (screen, focused widget, strings drawn), written to its own file or behind its own key, plus captures at fixed frames | the hash catches a mutant in the screen, and plain against `--rust` is identical in hash and captures |
| **Host unit** | port `modern/registry.cpp` (283 lines; the ini and registry layer) under a define, through `windows-sys` if the owner allows that download, so the round also tests a cargo dependency through `link-build`; otherwise hand-written FFI to the few advapi32 and kernel32 calls | every setting read gives the same value in both builds (a dump of the settings at start) |
| **Inversion spike** | in its own worktree, a cargo-built exe whose Rust `main` calls the existing C++ linked as a library. It must keep what `link-build` does today: the image linked below 2 GB (the `PTR32` fields need it) and the `<exe>.addr` file the agent commands need | the spike exe starts, loads a test save and plays one repeatable scenario with the same trace as plain; or a written reason why not, with what it would take |

The pilots do not merge into `main` unless they pass; the spike stays a branch either way and is written up. The
pilots take the game slot only for their acceptance runs; development runs go through the game agent's queue.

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
  asked or replaced. **Crates:** only those the owner has allowed by name are downloaded (below); a porter needs none.

## Crates (found 2026-12-15, not downloaded)

The owner's direction (2026-12-15): use existing crates where they exist. Each is still a download and needs the
owner's yes by name, with its own dependencies.

What the C++ host uses (Observed by grep, 2026-12-15): 26 FFmpeg functions in `modern/bink.cpp`, 95 Vulkan functions
at `VK_API_VERSION_1_3` in `modern/vk_*.cpp`, 11 WGL functions, XInput in `experimental/controller.cpp`, and the
Win32 window, registry and DirectSound calls. Candidates (versions as docs.rs listed them on 2026-12-15):

| Need | Crate | Note |
|---|---|---|
| Win32, WGL, XInput, registry | `windows-sys` 0.61 (Microsoft) | raw declarations only, no wrappers. Its `Win32::Graphics::OpenGL` module has the WGL calls (glutin uses it) and the `Win32_UI_Input_XboxController` feature has XInput (both from search results, 2026-12-15). Whether it covers DirectSound, a COM interface, is Unknown; COM may need the larger `windows` crate. One dependency, `windows-link` |
| Vulkan | `ash` 0.38 (Vulkan 1.3.281 headers) | matches the renderer's 1.3 target; the newer 1.4 headers are only in forks |
| OpenGL | `gl` 0.14 (with `gl_generator`) | a loader generated at build time, loaded through `wglGetProcAddress` |
| FFmpeg | `ffmpeg-sys-next` 9.0 (raw bindings), or `ffmpeg-next` 9.0 on top | `ffmpeg-sys-next` 9.0 has an `ffmpeg_9_0` feature, matching the project's FFmpeg n9.0; `ffmpeg-next` 9.0's own page names FFmpeg up to 8.0, so the safe wrapper's fit is Unknown. Both generate bindings at build time with bindgen, which needs libclang (llvm-mingw has clang; whether its libclang suits is Unknown). `rsmpeg` and `rusty_ffmpeg` list FFmpeg 8 only |
| Controller | `gilrs` 0.11 | not needed if XInput is called through `windows-sys`, as the C++ does |

Recommended set: `windows-sys`, `ash`, `gl` and `ffmpeg-sys-next`; no `gilrs`. Only `windows-sys` is wanted in round 5
(the registry pilot); the others come with the host and renderer work in later rounds.

## Expected time (Inferred)

Round 4: about 1,700 whole-file lines per porter-hour. At that rate, eight porters on about 14,000 lines take about 1 to 1.5
hours of porting. Five jobs share the one game slot (round 4 had two), so the game is the bottleneck: about 3 to 4
hours from launch to verified. The pilots are new work with
no rate; the spike can take longer than the round, and the round does not wait for it.

## Questions for the owner

1. Go for round 5 with 15 agents as above, after step 0?
2. Push the prep commit before launch (as for rounds 3 and 4)?
3. The two open decisions in step 0.3: the identity quaternion in the plain build; and `avoid_add_primitive`'s VC6
   rounding (now or later).
4. May I download `windows-sys` 0.61 (and its one dependency, `windows-link`) from crates.io for the registry pilot?
   The other crates are asked for when their rounds come.
