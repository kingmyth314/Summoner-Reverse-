---
title: A Rust port?
parent: Projects
nav_order: 6
---

# A Rust port? (assessment, 2026-12-12)

**Summary:** the owner asked what it would take to move the code to Rust and have it working. This page is an
assessment with the advisor's review, not a plan that has started. Everything on it is **Inferred** from the
measurements below and from this project's own rates. In short: a Rust port is
[L4](modern-port.md#the-ladder) in another language. It cannot byte-match, so it would rest entirely on the
behavioural checks the project already has. A full port is months of agent rounds for a faithful result, and open-ended
for the gameplay core. The sensible first step is a pilot on one self-contained module, to learn the real cost.

## The size (Observed, 2026-12-12)

| Part | Files | Lines |
|---|---|---|
| The game (`src/decomp/game`) | 167 | 125,456 |
| The engine (`src/decomp/vsdk`) | 92 | 51,604 |
| Headers (`src/decomp/include`) | 168 | 22,889 |
| The modern host and Vulkan renderer (`src/decomp/modern`) | 24 | 11,573 |
| The fixed and experimental features (`src/decomp/experimental`) | 10 | 1,836 |
| SummonerFix and its config app | 25 | 11,719 |

7,725 functions are written (5,618 of the 5,926 compiled ones byte-match the original); `symbols/sum.symbols` has
11,593 names.

## What a port would be

**The equivalence changes.** Today the C++ has two anchors: byte matching (VC6 only, the `shipped` configuration) and
behaviour (the save, memory and screen comparisons, the 48-level soak, the 66 test saves). A Rust build keeps only the
second, like the clang and 64-bit builds already do. That second anchor exists and works, which is the good news.

**The question for the owner** is not "Rust or not" alone but: a **faithful port**, verified against the original's
behaviour, or a **new engine** free to diverge? The second is a different project with its own design.

**Two ways to write it, both costly:**
- *Transliteration:* function by function, the same globals, pools and handles. In Rust that is `unsafe` code of the
  same size, harder to read than the C++ and no safer. There is no tool shortcut: c2rust handles C, not this C++.
- *Idiomatic:* real types for the handles, ownership instead of the game's pools, fewer globals (the L4 bullets on
  [Modern port](modern-port.md#the-ladder)). Every one of those is a redesign, verifiable only by behaviour.

**What blocks it regardless of language** (the same items L3 met):
- the 120 still-unknown (`_unk`) fields in 47 headers: a structure cannot be redesigned before it is understood;
- the save format stays the 32-bit one (hard rule), and every on-disk format needs bit-exact readers and writers;
- floating-point drift (x87 against SSE), already met and classified in the 64-bit build.

**A cost specific to a second language: the one-tree model breaks.** Today one tree serves every build: a
decompilation fix, or a `FIXED_BUILD` bug fix, reaches the shipped, fixed, experimental, clang and 64-bit builds at
once. A module rewritten in Rust is a fork of that module. Fixes to it would have to be made twice, and the 305
functions that still differ from the original (where decompilation errors still hide: the CTCP PING return found on
2026-11-10 is the latest) would need re-porting whenever they are corrected.

## The realistic path, if the owner wants it

1. **Module by module, inside the 64-bit build**, each Rust module behind a C ABI, with the C++ kept as the reference
   (and selectable, so the two can be run against each other). Each module is accepted only when the save check, the
   screen check, the soak and the test saves give what the C++ gives.
2. **Leaf modules first**, those with few globals and clear inputs: the table parsers, the vector / matrix /
   quaternion maths, pathfinding and avoidance (`pathfinding.cpp`, `unnamed_avoidance_0x4a6710.cpp`,
   `unnamed_pfgeom_0x4a4ee0.cpp`), the save reader and writer.
3. **Not the renderer first:** it was already rewritten once (the Vulkan renderer, 2026-10-26 onwards).
4. **The gameplay core last:** AI, combat and the 60 level-script files are where behaviour is subtlest and where the
   equivalence anchor matters most.

**Rate (Inferred from 2026-11-10's agent rounds):** a self-contained module of 3,000 to 5,000 lines is about one agent
task plus a day of in-game checking. The game and engine are about 177,000 lines, so roughly 45 modules of that size,
many of them not self-contained. That gives months of agent rounds for a faithful port, and no honest date for the
gameplay core.

## Recommendation

Do not start a full rewrite. If the owner wants to find out, run a **pilot**: one module in Rust behind a C ABI in the
64-bit build. Pathfinding is the best candidate: it is self-contained, and it has a ready harness (the agent commands
`doors` / `dooropen`, the door test of 2026-11-10, the soak's walking). Measure it with the save check and the soak,
and record the real cost per module. The owner then decides with a number in hand.

What the pilot needs that the project does not have yet: a Rust toolchain (rustup with the `x86_64-pc-windows-gnu`
target, to link with llvm-mingw's objects); that is a download, so it is the owner's call.
