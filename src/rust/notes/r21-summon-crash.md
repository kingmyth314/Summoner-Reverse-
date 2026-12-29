# Round 21: the crash after `summon 38` in the Iron Golem's sewer

Agent *summon*, 2026-12-29. Claims are **Observed** (read in the source or the original's disassembly, or run), **Inferred** or **Unknown**.

**Result:** the agent command `summon` could create a creature in the middle of a cutscene. A cast cannot, so the game is unchanged and
the Rust harness command now refuses there. No way for a player to reach the crash was found.

## The cause

- A summoned creature and a cutscene's script animations (`.mvf`) share one block of memory, `summon_mempool` (`0x7592c0`, 1,024,000 bytes).
  `cutscene_play` puts the summon away and empties the pool (`summon_stash_for_cutscene`), then `charinfo_load_script_anim` fills it (Observed, source).
- Creating a summon sets the pool's offset to 0 without a test (`charinfo_select_mempool`) and writes over what is there (Observed, source).
- Which one (Observed, temporary log, removed): `testsaves/02-iron-golem.sav` with `tools/repro/combat-golems.txt` in a 1366x768 window. The cutscene loads
  `TB01.mvf` for the "Tentacle Beast" as animation 14, its skeleton at the very start of the pool (7,152 bytes used). `summon 38` (species 4) resets
  the pool, and the same skeleton is next read with `bone_weights` NULL and a nonsense bone count, for bone 14: the read of address 0xe.
- Nobody "left" `bone_weights` NULL: the new creature's data was written over the skeleton.
- Why the window size matters (Observed, traces): the script's clicks are pixels. In the window the cutscene flag is set from frame 1881 until the
  crash, so frame 2400 is inside the scene; full screen it is set in frames 431-1632 and the summon comes after it.
- The Rust game (r20b, r21m3) and the C++ build crash at the same read (Observed).

## The original

The same code (Observed, disassembly; `Sum.exe` itself was not run): `0x448f3b` stores 0 in `0x7592c8` with no test, `0x448345` picks the summon pool for a
script animation, and `0x4361d0` (`cutscene_play`) calls `0x448000` and then `0x4ed0f0`.

## Can a player reach it?

**During a cutscene, by casting: no.**

- Every cutscene that starts runs `cutscene_script_load`, which first calls `cutscene_script_unload` (`0x4ed1b4` -> `0x4ed390`). That resets the AI of
  every living character except bosses (type 9) and dragons (flag 0x800) before any animation is loaded, so a cast in progress is dropped (Observed, source
  and disassembly). A boss's own creatures do not use the summon pool: only a type 7 creature does (Observed, source).
- During the scene `interface_frame` handles only Esc, so no new cast can be ordered (Observed, source).
- Run with posted keys and clicks only, save 12 (the Tiger Rider), Golem cast from the Skills panel while Flece walks into the trigger
  (Observed, six timings, 3,000 frames each, no crash and no NaN position):

| Cutscene starts | What happened |
|---|---|
| in the middle of the cast (frame 420) | the cast is dropped: no creature, and its 7 AP stay spent |
| 5 to 80 frames after the creature appears (five runs) | the creature is put away and comes back after the scene |

**A second summon while the first still lies in the pool: not found.** `skill_is_usable` refuses while `cur_summon` is set. After a death or Banish the body
stays for a while, but the 30 s cooldown is longer: with posted clicks the banished Golem's body was gone after about 350 frames (5.8 s), and the
next cast worked (Observed). Other creatures' bodies were not timed.

**Unknown / not tested**

- The console's `Max_skills` removes the cooldown, so a second cast could meet the body. It is a developer command; not tried.
- Whether a cutscene's own script ever makes a character cast a summon.
- Multiplayer.

## The change

- `src/rust/pathfinding/src/harness/agent.rs`: `summon` answers `refused, a cutscene's animations are in the summon memory` when a cutscene runs and the pool
  is in use. The test is in `harness/summon_plan.rs`, with a unit test (a planted fault made it fail). The C++ harness keeps the fault.
- `combat-golems.txt` in the window now runs its 5,400 frames, without the golem (Observed).
- Four other summon scenarios (`writer-harm-dragons-enemies`, `r18-g70-emerge-after-cutscene`, `ai_combat-summons`, `tiger-fight`) are the same as before the
  change in state trace, picture and OpenGL calls, and none is refused (Observed). The other scenarios with `summon` were not run.

## Older crashes

- Summon 47 (the Jade Golem, `round11-writer-targets.md`): `ai_combat-summons` and two short scenarios on saves 04 and 13 ran to their end in r21m3 without a crash
  (Observed). The old crash was not reproduced; its cause stays Unknown.
- The console's `summon golem` with a golem already out (crash at `0x519c14`, 2026-10-17, `game-bugs.md`): probably the same reset, with the first golem as the
  victim (Inferred, not run). The agent's `summon` still does not refuse that; end the first creature with `calli 47f270 0`.
