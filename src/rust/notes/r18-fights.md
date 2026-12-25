# Round 18, lane "fights": G214, G240, G242, K251 (2026-12-25)

Written before any code change: what the code does (the original's instructions, `node tools/asm.mjs fn NAME`, and the Rust), and which golden
scenarios a fix may move. The results are below.

## What the code does

**G214, `phoenix_reposition_update` `0x497da0`. Holds (Observed, code).** Stage 3 with the dive flag, two or more members in sub-mode `0x2d`: `mid` is
the point between the first two, `dir` the unit vector across their line, and the first path goes to `mid + dir * 4.5` (`0x497f42`). When there is no
path, `0x497f5b`..`0x497f8a` load that finished world point, `fchs` all three numbers, and path to the result. No other use of the negated point.
The only reading that makes sense is the other side of the pair, `mid - dir * 4.5` (the negation was meant for `dir`, or for the offset).
After both fail the function goes on to its random point 3-6 m from `mid`, so the fallback is a preference, not a condition for the dive.

**G240, `ai_consider_life_drain` `0x4bf5a0`. The code is as described; the effect is not (Observed, code).** The total is added to the old score
(`0x4bf66f`..`0x4bf674`). But the function never says *whom* it picked: it has the list, the count and the current target **by value** (`ret 0xc`,
no store through the third argument) and returns the spell number at the first record whose share exceeds the roll (`0x4bf6c4`..`0x4bf6e7`).
`ai_combat_cast_frame` casts at `*out`, the caster's current target, set before the test. So the scores only decide *whether* the
spell is cast, and that does not change either: the last eligible record's share is `(old + total) / total`, at least 1 for an old score of 0 or
more, and `frand` is at most 32767/32768 (`0x581e9c` = 2^-15). With the scores set instead of added, the last share is exactly 1: the same answer.
Every old score is 0 or more (shares of earlier tests, or 0 in the Rust's zeroed list). One exception: earlier shares are NaN when a test's total was 0
(0 / 0); the original's `fcomp; test ah, 1; jne` takes a NaN as "cast", the 64-bit builds do not.

**G242, `pf_first_edge_crossing` `0x4a53d0`. Holds (Observed, code).** `0x4a544c` loads `a.x`, subtracts `hit.x`, and that difference is squared
twice. Five callers: `pf_trace_edge_crossings`, `pf_straight_walk_clear`, `pf_mark_nodes_visible_from_point`, `ai_probe_move_for_walls`,
`script_build_avoid_spline`. The first four move the start to the crossing found and go on from there on its layer.

**K251, `evil_urath_leap_check_path` `0x4c4200`. Holds (Observed, code).** Every crossing stores its distance to `*out` (`0x4c4327`); the smallest is
kept in `[esp + 0x10]` (`0x4c4329`..`0x4c4334`) and never read. The last crossing is the last wall of the last grid cell on the line.

## Golden scenarios that may differ
- G214: only a Phoenix fight that reaches stage 3 with two members down: `phoenix-*`, `combat-phoenix`, `writer-vfx-phoenix-dive`.
- G240: none (nothing to fix).
- K251: `lateboss-evil_urath`, `late_bosses-urath-console`, and `ls_temples-templeint2-*` if he leaps there.
- G242: any level with more than one layer; counted with a probe build first (below).

*Correction, 2026-12-25, after the counts below:* "Holds" for G242 and K251 is true of the code only. Neither has the effect `game-bugs.md` infers.

## Results

| Bug | Outcome |
|---|---|
| G214 | fixed, seen in the game before and after |
| G240 | no effect on whom the spell hits, nor on whether it is cast: not fixed |
| G242 | the x-only distance picks the nearest crossing except on a move exactly along z; there the "right" distance is worse in most cases counted: not fixed, intent open |
| K251 | never reached in the shipped level: every leap crosses one edge: not fixed |

The probe builds (not committed) added a log to the functions and gave the game the original's answers.

### G214 (fixed, `RUST_FIX: G214` in `phoenix.rs`)
- **Observed** (`tools/repro/phoenix-other-side.txt`, frame 3,529): Joseph and Flece down at the foot of the north wall of `rand-hills01`, the first point
  inside the wall. Before: destination (6.00, -6.14, 13.89), the Phoenix walks 24 m away and is there at frame 3,742. After: destination
  (-5.14, 6.14, -4.93), there by frame 3,622, and attacks. The scenario places the party and knocks two down with harness commands.
- **Observed** without that help: the golden scenario `writer-ls-worldmap-phoenix` (party moved with `npcgoto`, stage by `npchp`, nobody knocked down by the
  harness) reaches the fallback at frame 7,553: destination (3.82, -6.20, 11.54) before, (-5.47, 6.20, -1.78) after. The later frames differ from the
  golden trace for that reason; the story ends the same (`phoenix_killed` set, the escape scene played, at 10,193 instead of 10,501).
- Difficulty: in this case only (two down, the first side blocked) his next attack comes about 2 to 4 seconds sooner and at the pair, as it already does
  whenever the first side is free. In the scenario Joseph, Flece and Rosalind have lost 28, 41 and 27 HP more by frame 3,900. **Inferred:** nobody tuned for
  a mirror image through the level's origin.
- Unit test `phoenix::tests::other_side_of_the_pair`.

### G240 (not fixed)
From the code alone (above). No probed scenario, `ai_combat-summons` with its wraith included, got past the function's two gates, so it was not seen running. **Observed** in the tables: the only wraiths of the shipped game are Joseph's summon and the friendly Munorus in `IkaemosTopInt`; no enemy wraith.
Beside it, not in this lane: `ai_consider_blind_or_silence` *does* write its pick through its last argument, and leaves it there when neither spell fits, so the
spells tried after it can go to that record instead of the caster's target. **Observed** in the code only.

### G242 (not fixed)
- All crossings lie on one straight segment from its start, so their x distances are in the same order as their distances. The x-only measure
  goes wrong only when the move has no x part (or so little that it is lost in rounding): then all distances are 0 and the first edge of the list wins.
- **Observed**, geometry of 47 levels (`levels48`): segments laid across every pair of layer edges, starting on a navigable point: 246,298 of
  5,915,608 had a choice between edges; the two measures never disagreed. The same with segments exactly along z: 53,951 disagreements of 56,172.
- Which answer is right there? The code's own test is that the middle of every part lies on a cell of the layer the trace says:

| Level | Disagree | All parts valid with x only, not with the full distance | The reverse |
|---|---|---|---|
| TempleInt | 24,578 | 21,346 | 29 |
| TempleInt2 | 25,359 | 21,800 | 28 |
| eleh | 2,256 | 48 | 693 |
| lenele1d | 818 | 259 | 245 |
| lenele2d | 801 | 242 | 223 |
| IonaExt02 | 133 | 43 | 0 |
| Liangshan | 6 | 0 | 0 |

- On the map (TempleInt, x = -44): layer 10 runs from the edge to layer 16 at z = 13.78 to the edge to layer 15 at z = -13.78, and an edge between
  layers 10 and 11 lies over it at z = -4.13. By list order the trace goes 16, 10, 15 and every part is on the floor; the nearest edge sends it to layer 11,
  where there is none. An edge has no height in this data, so a stacked layer's edge catches a move that passes under or over it; the distance is not the cause.
- **Golden scenarios**: 257 of the 421 played with the probe, those in levels with many layers first. **Observed:** no call where the two measures differ (the probe
  writes such a call at once). At least 7,450,000 calls, at least 40 of them with a choice between edges, in 15 scenarios. Both are minimums: the totals are written
  every 5,000 calls, and 24 short runs never got that far. **Inferred:** a fix would move none of these traces, and a player is unlikely to meet the case.
- Levels were counted at the size class the search had selected (1, medium, in most).

### K251 (not fixed)
- **Observed** (`TempleInt2`, his size class, the walls the function reads): going up from every navigable point of layer 0 (a 2 m grid, 5,562 lines to the six
  balcony points) and coming down from every navigable point within 2 m of a balcony point to the three floor points: never two different edges.
  Counts of two or three are one wall listed in several grid cells. Farther along the balconies it is the same up to x = 38.8, about
  5 m past the points. **Observed** in the code: his own choices are spells and leaps, no walking, so he leaps from the floor, layer 0, or from a balcony
  point (whether a cast can make him step closer was not checked). The five leaps in the golden runs (`lateboss-evil_urath`, `late_bosses-urath-console`,
  three in `pyrul_machival-machival-teleport`, one of them coming down) crossed one edge each.
- Lines with several edges exist from layers he does not stand on, and from the rooms behind the balconies (x beyond 38.8 on both sides).
- Coming down, the nearest edge would not be plainly right either: the height starts to fall 3 m past the edge used, so with a second edge still ahead he
  would sink before clearing it. Going up, nearest is right. If the lead wants it: `if len < *dist { *dist = len; }` in place of `*dist = len;`.

## Golden traces (exe with the G214 fix)
30 scenarios (the Phoenix, Evil Urath, the endings, two with summons, 16 with much walking) against `golden-2026-12-23`: 27 the same. The other three:
- `writer-ls-worldmap-phoenix`: G214, above. The base exe in the same folder: OK.
- `writer-ls-catacombs`: the table image's `pf_grid`; the base exe differs from it in the same records, and so
  did the exes of rounds 16 and 17. Two runs of one exe agree, two exes do not, and 1,159 values there are unresolved pointers. Not this change.
- `goals_doors-doors-v2`: one picture cell at frame 600 with the same OpenGL calls; a second run was identical.

## Not checked
The other 164 golden scenarios with the probe, and the other 391 with the fixed exe (only `phoenix.rs` changed; of the 257 probed, `writer-ls-worldmap-phoenix` alone
reaches the changed branch); G240 in a running fight; G242 for size classes other than the one selected, and with a real move exactly along z; the fixed game with Vulkan.
