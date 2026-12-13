# Notes of the parallel Rust round 1 (2026-12-13)

One file per module (`<module>.md`), written by the module's agent: the pre-port check (docs/future/rust-port.md,
"Before porting a module"), the function ledger, the check results, the times. The lead folds them into
docs/future/rust-port.md after the merge.

## Baseline (from the first two modules, 2026-12-12, one agent at a time)

- Agent speed: about 1,000 lines of C++ code per agent-hour (686 in about 40 minutes, 1,030 in about 55).
- Lead's game runs: about 2 hours per module (walk, door test, two 48-level soaks).
- A full x64 build alone: about 1 min 40 s.

## Round 1

| Module | Unit | Code lines | unsure / likely / functions |
|---|---|---|---|
| combat | game/combat.cpp | 1,989 | 0 / 7 / 69 |
| ghost_rider | game/unnamed_ghost_rider_0x4b9e70.cpp | 979 | 0 / 3 / 49 |
| camera | game/unnamed_camera_0x4778b0.cpp | 824 | 2 / 0 / 55 |
| matrix | vsdk/matrix.cpp | 616 | 1 / 1 / 53 |
| khosani_lab | game/level_script_khosani_lab.cpp | 1,017 | 0 / 2 / 48 |

Code lines: non-blank lines that are not a `//` comment.
