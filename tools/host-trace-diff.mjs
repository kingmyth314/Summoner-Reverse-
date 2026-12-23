// Compares two host traces ([Debug] HostTrace=1, src/decomp/modern/host_trace.cpp; round 14, 2026-12-22): the C++ host
// against the Rust host ([Debug] RustHost=0 and 1), or two builds.
//
//   node tools/host-trace-diff.mjs A B [--context K] [--no-threads]
//
// The lines of the game's thread (a frame number, "-" or "E <epoch>") are compared in order; the first difference is
// printed with K lines of context (default 3). Lines from other threads ("T ...") are not in a repeatable place, so they
// are compared as a multiset (each line the same number of times in both); --no-threads leaves them out. "#" lines
// are comments. Prints "identical (...)" and exits 0, or the differences and exits 1 (also when one trace is shorter).
import { readFileSync } from "node:fs";

const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const files = args.filter((a, i) => !a.startsWith("--") && args[i - 1] !== "--context");
if (files.length !== 2) { console.error("usage: node tools/host-trace-diff.mjs A B [--context K] [--no-threads]"); process.exit(2); }
const K = Number(opt("--context", 3)), threads = !args.includes("--no-threads");

const read = (f) => {
  const main = [], other = new Map();
  for (const [i, l] of readFileSync(f, "latin1").split(/\r?\n/).entries()) {
    if (!l || l.startsWith("#")) continue;
    if (l.startsWith("T ")) other.set(l, (other.get(l) || 0) + 1);
    else main.push({ n: i + 1, l });
  }
  return { main, other };
};
const [a, b] = files.map(read);
let bad = 0;
const n = Math.min(a.main.length, b.main.length);
let at = -1;
for (let i = 0; i < n; i++) if (a.main[i].l !== b.main[i].l) { at = i; break; }
if (at < 0 && a.main.length !== b.main.length) at = n;
if (at >= 0) {
  bad = 1;
  console.log(`game thread: first difference at entry ${at + 1} (A line ${a.main[at]?.n ?? "end"}, B line ${b.main[at]?.n ?? "end"})`);
  for (let i = Math.max(0, at - K); i <= at + K; i++) {
    const x = a.main[i]?.l, y = b.main[i]?.l;
    if (x === undefined && y === undefined) break;
    console.log(`${i === at ? ">" : " "} A: ${x ?? "(end)"}`);
    if (x !== y) console.log(`${i === at ? ">" : " "} B: ${y ?? "(end)"}`);
  }
}
if (threads) {
  const keys = new Set([...a.other.keys(), ...b.other.keys()]);
  const diff = [...keys].filter((k) => (a.other.get(k) || 0) !== (b.other.get(k) || 0));
  if (diff.length) {
    bad = 1;
    console.log(`other threads: ${diff.length} lines differ in count`);
    for (const k of diff.slice(0, 20)) console.log(`  A ${a.other.get(k) || 0} B ${b.other.get(k) || 0}: ${k}`);
  }
}
if (!bad) console.log(`identical (${a.main.length} game-thread lines${threads ? `, ${[...a.other.values()].reduce((s, x) => s + x, 0)} from other threads` : ""})`);
process.exit(bad);
