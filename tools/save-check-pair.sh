#!/bin/bash
# Round 9 writer, 2026-12-17: the input tools/repro/save_check-load.txt needs (skipped in rounds 6-8), a recipe for the lead or the
# game agent. NOT RUN by the writer. Run it inside one game slot:
#   node <round folder>/lock.mjs game NAME -- bash tools/save-check-pair.sh EXE_A EXE_B OUTDIR
# EXE_A / EXE_B: two exe names in "$SUMMONER_GAME" (for example the settled build and the --rust build, each with its
# .addr). For each ordered pair (writer W, loader L) it
#   1. plays tools/repro/save_check-saves.txt on W with the file trace (three savenow saves, frames 200 / 900 / 1,400),
#   2. extracts the third written file (index 2: the frame-1,400 quicksave.sav) from W's file trace,
#   3. loads that save in L with tools/repro/save_check-load.txt (a walk, a savenow at frame 700), file trace on.
# Then it compares: the two loaders' state traces on the same writer's save (trace-diff), and the saves the loaders
# wrote (file-trace-diff). Cross-build: W=A,L=B against W=A,L=A shows whether B reads A's save as A does; W=B,L=A
# against W=B,L=B the other way. Outputs only in OUTDIR (no file is deleted; savetest\repro.sav is repro-run's own).
set -e
A="$1"; B="$2"; OUT="$3"
[ -n "$A" ] && [ -n "$B" ] && [ -n "$OUT" ] || { echo "usage: save-check-pair.sh EXE_A EXE_B OUTDIR"; exit 2; }
[ -n "$SUMMONER_GAME" ] || { echo "SUMMONER_GAME not set (run through R9/lock.mjs game)"; exit 2; }
REPO="${REPO:-$(pwd)}"   # run it from the checkout (or set REPO): tools/ and testsaves/ are read from there
[ -f "$REPO/tools/repro-run.mjs" ] || { echo "run from the repository checkout (or set REPO)"; exit 2; }
mkdir -p "$OUT"
cd "$REPO"
for W in "$A" "$B"; do
  node tools/repro-run.mjs --game "$SUMMONER_GAME" --exe "$W" --save testsaves/02-iron-golem.sav \
    --script tools/repro/save_check-saves.txt --out "$OUT/saves-$W.txt" --filetrace
  node tools/file-trace-diff.mjs "$OUT/saves-$W.txt.files.txt" --extract 2 "$OUT/x-$W.sav"
  for L in "$A" "$B"; do
    node tools/repro-run.mjs --game "$SUMMONER_GAME" --exe "$L" --save "$OUT/x-$W.sav" \
      --script tools/repro/save_check-load.txt --out "$OUT/load-$W-by-$L.txt" --filetrace
  done
  echo "== save written by $W: loaded by $A vs by $B (state trace)"
  node tools/trace-diff.mjs "$OUT/load-$W-by-$A.txt" "$OUT/load-$W-by-$B.txt" || true
  echo "== save written by $W: the loaders' own saves (file trace)"
  node tools/file-trace-diff.mjs "$OUT/load-$W-by-$A.txt.files.txt" "$OUT/load-$W-by-$B.txt.files.txt" || true
done
echo "== the writers' saves themselves ($A vs $B)"
node tools/file-trace-diff.mjs "$OUT/saves-$A.txt.files.txt" "$OUT/saves-$B.txt.files.txt" || true
