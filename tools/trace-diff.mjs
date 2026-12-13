// Compare two state traces of repeatable runs ([Debug] StateTrace, docs/future/repeatable-runs.md, 2026-12-12).
// usage: node tools/trace-diff.mjs A B [--max N]
// Reports "identical" over the frames both traces have, or the first frame where they differ: which parts of the frame
// line differ (rand state, clocks, game state, camera, party, living characters, other objects), the first frame where
// the game state itself differs (the rand column alone can differ first, e.g. another FixedSeed), and from the nearest
// full dump at or after it the objects and fields that differ (and the last dump before it, which should match).
// Exit code 0 identical, 1 different, 2 usage.
import { readFileSync } from "node:fs";

const args = process.argv.slice(2);
const files = args.filter((a, i) => !a.startsWith("--") && !(i > 0 && args[i - 1] === "--max"));
const maxShown = Number(args.includes("--max") ? args[args.indexOf("--max") + 1] : 40);
if (files.length !== 2) {
  console.error("usage: node tools/trace-diff.mjs A B [--max N]");
  process.exit(2);
}

// F <frame> r <state> <calls> t <t1> <t2> <t3> s <state> <screen> <flags> h <all> c <cam> p <party> l <living> <n> o <objs> <n>
//   a <ai> k <combat> x <status effects, spells> i <inventory> g <story flags> v <level script world> (since 2026-12-13;
//   older traces lack them, which compares as equal)
const part = (f, k) => (f[k] || []).join(" ");
const PARTS = [
  ["rand", (f) => f.r.join(" ")],
  ["clocks", (f) => f.t.join(" ")],
  ["game state / screen / flags", (f) => f.s.join(" ")],
  ["camera and level_time", (f) => f.c.join(" ")],
  ["party", (f) => f.p.join(" ")],
  ["living characters", (f) => f.l.join(" ")],
  ["other objects", (f) => f.o.join(" ")],
  ["AI (modes, goals, timers)", (f) => part(f, "a")],
  ["combat records", (f) => part(f, "k")],
  ["status effects and spells", (f) => part(f, "x")],
  ["inventory and gold", (f) => part(f, "i")],
  ["story flags (save blocks, quests, conversations, doors)", (f) => part(f, "g")],
  ["level script world (script objects, triggers, doors, level objects)", (f) => part(f, "v")],
];
const STATE_PARTS = new Set(PARTS.map(([n]) => n).filter((n) => n !== "rand" && n !== "clocks"));
// Dump lines (D <frame> <kind> ...): L character, O object, A AI and combat of a character (all by handle), P script
// object (by index); G globals, M spells, I inventory, S story, V level, C camera (one each).
const KEYED = new Set(["L", "O", "A", "P"]);

function load(path) {
  const frames = new Map(), dumps = new Map(), rands = new Map();
  let epochs = 0;
  for (const line of readFileSync(path, "latin1").split(/\r?\n/)) {
    if (line.startsWith("E ")) { epochs++; if (epochs > 1) break; continue; }   // the first epoch only
    if (line.startsWith("F ")) {
      const w = line.split(" "), f = { line, frame: Number(w[1]) };
      for (let i = 2; i < w.length;) {
        const key = w[i++], vals = [];
        while (i < w.length && !/^[a-z]$/.test(w[i])) vals.push(w[i++]);
        f[key] = vals;
      }
      frames.set(f.frame, f);
    } else if (line.startsWith("R ")) {
      rands.set(Number(line.split(" ")[1]), line);
    } else if (line.startsWith("D ")) {
      const w = line.split(" "), frame = Number(w[1]), kind = w[2];
      if (!dumps.has(frame)) dumps.set(frame, new Map());
      const key = KEYED.has(kind) ? `${kind} ${w[3]}` : kind;   // L / O / A by handle, P by index
      dumps.get(frame).set(key, { kind, words: w.slice(3), line });
    }
  }
  return { frames, dumps, rands };
}

// "name v v v name v ..." into fields; L: handle type name first, O: handle type first.
function fields(entry) {
  const w = entry.words, out = new Map();
  let i = 0;
  if (entry.kind === "L") { out.set("handle", w[0]); out.set("type", w[1]); out.set("name", w[2]); i = 3; }
  else if (entry.kind === "O") { out.set("handle", w[0]); out.set("type", w[1]); i = 2; }
  else if (entry.kind === "A" || entry.kind === "P") { out.set("id", w[0]); i = 1; }
  while (i < w.length) {
    const key = w[i++], vals = [];
    while (i < w.length && /^([-+0-9.]|nan|inf|-nan|[0-9a-f]+(,|$))/i.test(w[i])) vals.push(w[i++]);   // the keys all have a non-hex letter and no comma
    out.set(key, vals.join(" "));
  }
  return out;
}

function compareDumps(da, db, frame) {
  const lines = [];
  const keys = new Set([...da.keys(), ...db.keys()]);
  for (const k of keys) {
    const ea = da.get(k), eb = db.get(k);
    const KIND_NAMES = { G: "globals", M: "spells", I: "inventory", S: "story", V: "level", C: "camera" };
    const label = (e) => e.kind === "L" ? `character ${e.words[0]} (${e.words[2]}, type ${e.words[1]})` : e.kind === "O" ? `object ${e.words[0]} (type ${e.words[1]})` : e.kind === "A" ? `AI and combat of character ${e.words[0]}` : e.kind === "P" ? `script object ${e.words[0]}` : KIND_NAMES[e.kind] || e.kind;
    if (!ea || !eb) { lines.push(`  ${label(ea || eb)}: only in ${ea ? "A" : "B"}`); continue; }
    if (ea.line === eb.line) continue;
    const fa = fields(ea), fb = fields(eb);
    const diffs = [];
    for (const f of new Set([...fa.keys(), ...fb.keys()]))
      if (fa.get(f) !== fb.get(f)) diffs.push(`${f}: ${fa.get(f) ?? "-"} | ${fb.get(f) ?? "-"}`);
    lines.push(`  ${label(ea)}: ${diffs.join("; ")}`);
  }
  return lines;
}

const A = load(files[0]), B = load(files[1]);
const common = [...A.frames.keys()].filter((f) => B.frames.has(f)).sort((x, y) => x - y);
if (!common.length) { console.log("no common frames (is StateTrace on, and did both runs reach an epoch?)"); process.exit(1); }
let first = -1, firstState = -1;
for (const f of common) {
  const a = A.frames.get(f), b = B.frames.get(f);
  if (first < 0 && a.line !== b.line) first = f;
  if (firstState < 0 && PARTS.some(([n, g]) => STATE_PARTS.has(n) && g(a) !== g(b))) { firstState = f; break; }
}
const span = `frames ${common[0]}-${common[common.length - 1]}`;
if (first < 0) {
  console.log(`identical: ${common.length} frames (${span}); A has ${A.frames.size}, B ${B.frames.size}`);
  process.exit(0);
}
const a = A.frames.get(first), b = B.frames.get(first);
console.log(`different: first divergent frame ${first} (of ${span}); identical before it`);
console.log(`  parts that differ at frame ${first}: ${PARTS.filter(([, g]) => g(a) !== g(b)).map(([n]) => n).join(", ")}`);
console.log(`  A: ${a.line}\n  B: ${b.line}`);
if (A.rands.has(first) || B.rands.has(first)) {
  // StateTraceRand: the rand callers of the frame (image offsets; look them up in the exe's .map)
  console.log(`  rand callers A: ${A.rands.get(first) ?? "none"}\n  rand callers B: ${B.rands.get(first) ?? "none"}`);
}
if (firstState < 0) console.log("  the game state never differs in the common frames (only the rand state or the clocks)");
else {
  const sa = A.frames.get(firstState), sb = B.frames.get(firstState);
  console.log(`first frame where the game state differs: ${firstState} (${PARTS.filter(([n, g]) => STATE_PARTS.has(n) && g(sa) !== g(sb)).map(([n]) => n).join(", ")})`);
}
const at = firstState >= 0 ? firstState : first;
const dumpFrames = [...A.dumps.keys()].filter((f) => B.dumps.has(f)).sort((x, y) => x - y);
const before = dumpFrames.filter((f) => f < at).pop();
if (before !== undefined) {
  const l = compareDumps(A.dumps.get(before), B.dumps.get(before), before);
  console.log(`dump at frame ${before} (last before ${at}): ${l.length ? `${l.length} entries differ` : "identical"}`);
  for (const x of l.slice(0, maxShown)) console.log(x);
}
const after = dumpFrames.find((f) => f >= at);
if (after === undefined) console.log(`no dump at or after frame ${at}: rerun with --dump-from ${at} --dump-to ${at + 10} (runs repeat, so the rerun diverges at the same frame)`);
else {
  const l = compareDumps(A.dumps.get(after), B.dumps.get(after), after);
  console.log(`dump at frame ${after} (first at or after ${at}): ${l.length} entries differ`);
  for (const x of l.slice(0, maxShown)) console.log(x);
  if (l.length > maxShown) console.log(`  ... ${l.length - maxShown} more (--max)`);
}
process.exit(1);
