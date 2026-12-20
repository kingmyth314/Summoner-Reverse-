// Compares two allocation logs of [Debug] AllocTrace=1 (round 12, helper_a, 2026-12-20; modern/repro_alloc.h,
// src/rust/notes/allocators.md): one line per block the game's allocator handed out on the main thread,
// "<ordinal> h <size>" (heap) or "<ordinal> m <size> <pool> <offset>" (a Mempool), "E <n>" at each epoch; "#" lines
// are comments (other threads' counts, which differ between runs) and are skipped.
//
//   node tools/alloc-trace-diff.mjs A.txt B.txt [--from-epoch N] [--context K]
//
// Reports "identical (<lines> blocks, <epochs> epochs)" or the first differing line with K lines of context (default 5),
// per epoch the block counts of both sides, and exits 1 when they differ (a shorter log is a difference).
// --from-epoch N: compare from the line "E N" on (before it the menu's allocations depend on how long it was shown).
import { readFileSync } from "node:fs";

const args = process.argv.slice(2);
const files = args.filter((a, i) => !a.startsWith("--") && !/^--/.test(args[i - 1] || ""));
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
if (files.length !== 2) { console.error("usage: node tools/alloc-trace-diff.mjs A.txt B.txt [--from-epoch N] [--context K]"); process.exit(2); }
const from = opt("--from-epoch");
const K = Number(opt("--context", "5"));

function load(f) {
  let L = readFileSync(f, "latin1").split(/\r?\n/).filter((l) => l && !l.startsWith("#"));
  if (from !== undefined) {
    const i = L.indexOf(`E ${from}`);
    if (i < 0) { console.error(`${f}: no line "E ${from}"`); process.exit(2); }
    L = L.slice(i);
  }
  // the ordinal counts from the start of the run: compare the rest of the line, keep the ordinal for the report
  return L.map((l) => { const m = /^(\d+) (.*)$/.exec(l); return m ? { n: m[1], k: m[2] } : { n: "", k: l }; });
}
const A = load(files[0]), B = load(files[1]);
const epochs = (L) => { const c = []; let e = -1; for (const x of L) { if (/^E /.test(x.k)) { e = Number(x.k.slice(2)); c[e] = 0; } else if (e >= 0) c[e]++; } return c; };
const n = Math.min(A.length, B.length);
let i = 0;
while (i < n && A[i].k === B[i].k) i++;
const ea = epochs(A), eb = epochs(B);
if (i === n && A.length === B.length) {
  console.log(`identical (${A.filter((x) => x.n).length} blocks, ${ea.filter((x) => x !== undefined).length} epochs)`);
  process.exit(0);
}
console.log(`differ at line ${i + 1} of the compared part (${A.length} / ${B.length} lines)`);
for (let j = Math.max(0, i - K); j < Math.min(Math.max(A.length, B.length), i + K + 1); j++) {
  const a = A[j] ? `${A[j].n} ${A[j].k}` : "(end)", b = B[j] ? `${B[j].n} ${B[j].k}` : "(end)";
  console.log(`${j === i ? ">" : " "} ${a.padEnd(48)} | ${b}`);
}
console.log("blocks per epoch (A / B): " + ea.map((x, e) => `E${e} ${x}/${eb[e] ?? "-"}`).filter(Boolean).join(", "));
process.exit(1);
