// Compare two screen traces ([Debug] ScreenTrace=1, src/decomp/modern/screen_trace.cpp; round 5 pilot mainmenu,
// 2026-12-15, src/rust/notes/mainmenu.md; round 6 ui_screens, 2026-12-16, src/rust/notes/ui_screens.md) frame by
// frame, and name the interface field that differs first.
//
//   node tools/screen-trace-diff.mjs A.txt B.txt [--all]
//
// The S lines ("S <frame> st <state> scr <screen> m <x>,<y> h <hash>", with ScreenTraceDraws "d <hash> n <count>") are
// matched by epoch and frame; the summary counts the frames whose state hash h and whose draw hash d differ. At the first
// frame whose line differs (or that only one trace has), the state of each side is its last D lines at or before that
// frame in the same epoch (the trace writes them whenever the hash changes); the D fields that differ are printed by
// name. --all: list every differing frame's S lines (at most 50), not only the first. Exit code: 0 identical, 1 differs,
// 2 usage, a missing file, or two traces of different formats ("# screentrace N", 2 since 2026-12-16, 3 since 2026-12-17).
// Since 2026-12-16 (round 6): a trace without S lines is an error, not "identical"; a frame or epoch that only one trace
// has counts as a difference (so a run that ended early differs); the records of every screen (B9, B14 ...) are keyed
// by screen and index.
import { readFileSync, existsSync } from "node:fs";

const args = process.argv.slice(2);
const files = args.filter((a) => !a.startsWith("--"));
if (files.length !== 2 || !files.every(existsSync)) {
  console.error("usage: node tools/screen-trace-diff.mjs A.txt B.txt [--all]");
  process.exit(2);
}

// Per epoch: the S lines by frame, and the D blocks by frame (the frame's D lines, in order).
function load(file) {
  const epochs = new Map();
  let ep = null;
  epochs.format = null;
  for (const line of readFileSync(file, "latin1").split(/\r?\n/)) {
    if (line.startsWith("# screentrace ")) epochs.format = line.slice(14).trim();
    else if (line.startsWith("E ")) {
      ep = { s: new Map(), d: new Map(), frames: [] };
      epochs.set(Number(line.slice(2)), ep);
    } else if (ep && line.startsWith("S ")) {
      const f = Number(line.split(" ")[1]);
      ep.s.set(f, line);
      ep.frames.push(f);
    } else if (ep && line.startsWith("D ")) {
      const f = Number(line.split(" ")[1]);
      if (!ep.d.has(f)) ep.d.set(f, []);
      ep.d.get(f).push(line);
    }
  }
  return epochs;
}

function stateAt(ep, frame) {
  let best = -1;
  for (const f of ep.d.keys()) if (f <= frame && f > best) best = f;
  return best < 0 ? { frame: -1, lines: [] } : { frame: best, lines: ep.d.get(best) };
}

// A D line without its frame number, keyed by its kind and record ("G", "P", "M", "S14", "B14 3", "W 12"). Format 3
// (2026-12-17, round 8) adds the records "X13 <box>", "E13 <topic>", "WN <window>", "P0 <portrait>", "C0 head" /
// "C0 <k>" and "B101 <i>" (the item info popup); its single lines (S1 .. S13, R2, IP, H0, U0) key by kind. Format 4
// (2026-12-17, round 9) adds the records "L3 <label>", "R8 <row>" and "WL <location>"; its single lines S3, S8, S10,
// S12, O12, S20, S21, T0 and WM key by kind.
const RECORD_KINDS = /^(B\d+|W|X\d+|E\d+|WN|P0|C0|L3|R8|WL)$/;
function keyed(lines) {
  const m = new Map();
  for (const l of lines) {
    const t = l.split(" ").slice(2);
    const key = RECORD_KINDS.test(t[0]) ? `${t[0]} ${t[1]}` : t[0];
    m.set(key, t.slice(key.split(" ").length));
  }
  return m;
}

function fieldDiffs(a, b) {
  const ka = keyed(a), kb = keyed(b), out = [];
  for (const key of new Set([...ka.keys(), ...kb.keys()])) {
    const x = ka.get(key), y = kb.get(key);
    if (!x || !y) { out.push(`${key}: only in ${x ? "A" : "B"}`); continue; }
    for (let i = 0; i < Math.max(x.length, y.length); i += 2) {
      const name = x[i] ?? y[i];
      if (x[i + 1] !== y[i + 1]) out.push(`${key} ${name}: ${x[i + 1]} / ${y[i + 1]}`);
    }
  }
  return out;
}

const A = load(files[0]), B = load(files[1]);
if (A.format !== B.format) {
  console.error(`different trace formats: ${A.format ?? "none"} / ${B.format ?? "none"} (rebuild both exes from one source)`);
  process.exit(2);
}
const nS = (E) => [...E.values()].reduce((n, ep) => n + ep.frames.length, 0);
if (!nS(A) || !nS(B)) {
  console.error(`no S lines in ${!nS(A) ? files[0] : files[1]} (ScreenTrace off, no save loaded, or the run ended before the first epoch)`);
  process.exit(2);
}
let frames = 0, first = null, hDiff = 0, dDiff = 0;
const field = (s, k) => { const w = (s || "").split(" "); const i = w.indexOf(k); return i >= 0 ? w[i + 1] : undefined; };
const diffs = [];
for (const e of new Set([...A.keys(), ...B.keys()])) {
  const a = A.get(e), b = B.get(e);
  if (!a || !b) { diffs.push({ e, f: null, why: `epoch ${e} only in ${a ? "A" : "B"}` }); continue; }
  for (const f of [...new Set([...a.frames, ...b.frames])].sort((x, y) => x - y)) {
    const sa = a.s.get(f), sb = b.s.get(f);
    frames++;
    if (sa === sb) continue;
    diffs.push({ e, f, sa, sb });
    if (field(sa, "h") !== field(sb, "h") || field(sa, "m") !== field(sb, "m")) hDiff++;
    if (field(sa, "d") !== field(sb, "d") || field(sa, "n") !== field(sb, "n")) dDiff++;
    if (!first) first = { e, f, a, b, sa, sb };
  }
}
if (!diffs.length) {
  console.log(`identical: ${frames} frames in ${A.size} epoch(s)`);
  process.exit(0);
}
console.log(`${diffs.length} of ${frames} frames differ (state hash or mouse in ${hDiff}, draw hash in ${dDiff})`);
if (first) {
  console.log(`first difference: epoch ${first.e} frame ${first.f}`);
  console.log(`  A: ${first.sa ?? "(no line)"}`);
  console.log(`  B: ${first.sb ?? "(no line)"}`);
  const da = stateAt(first.a, first.f), db = stateAt(first.b, first.f);
  console.log(`  state from the D lines of frame ${da.frame} (A) and ${db.frame} (B):`);
  const fd = fieldDiffs(da.lines, db.lines);
  for (const l of fd.length ? fd : ["(the D lines are the same: the difference is in a field the D lines do not print)"]) console.log(`    ${l}`);
} else console.log(diffs[0].why);
if (args.includes("--all"))
  for (const d of diffs.slice(0, 50)) console.log(d.f === null ? d.why : `  ${d.e}/${d.f}: ${d.sa ?? "-"} | ${d.sb ?? "-"}`);
process.exit(1);
