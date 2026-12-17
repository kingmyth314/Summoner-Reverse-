// Compare two state traces of repeatable runs ([Debug] StateTrace, docs/future/repeatable-runs.md, 2026-12-12).
// usage: node tools/trace-diff.mjs A B [--max N] [--common] [--epoch N | --first-epoch]
// Epochs (2026-12-16, round 7): a trace has one epoch per agent loadsave (its E line). Until 2026-12-16 only the first
// epoch was compared, so a scenario that loads a save again was compared only up to that load. Now each epoch is
// compared on its own (frames restart at each epoch), and traces with different epoch counts are different; --epoch N
// compares only epoch N, --first-epoch is the old behaviour.
// Reports "identical" over the frames both traces have, or the first frame where they differ: which parts of the frame
// line differ (rand state, clocks, game state, camera, party, living characters, other objects), the first frame where
// the game state itself differs (the rand column alone can differ first, e.g. another FixedSeed), and from the nearest
// full dump at or after it the objects and fields that differ (and the last dump before it, which should match).
// With [Debug] StateTraceScripts=1 (2026-12-15) the traces also hold the level scripts' state: the w / q / e columns,
// the T (events of the frame) and N (save variable name hashes) lines and the W Q E Y J Z dumps; the report then also
// gives the first frame where the events differ, the events of both runs at the divergent frame, and names the save's
// flags, ints and floats (by their name hashes, against the string literals of src/decomp/game).
// Exit code 0 identical, 1 different, 2 usage.
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const args = process.argv.slice(2);
const files = args.filter((a, i) => !a.startsWith("--") && !(i > 0 && (args[i - 1] === "--max" || args[i - 1] === "--epoch")));
const epochSel = args.includes("--epoch") ? Number(args[args.indexOf("--epoch") + 1]) : args.includes("--first-epoch") ? 1 : 0;
const maxShown = Number(args.includes("--max") ? args[args.indexOf("--max") + 1] : 40);
if (files.length !== 2) {
  console.error("usage: node tools/trace-diff.mjs A B [--max N] [--common]");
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
  // StateTraceScripts (2026-12-15); a trace without the key against one with it is compared without them (below)
  ["script variables (the level script units' globals)", (f) => part(f, "w")],
  ["cutscene queue (cutscene, shot, pending, cutscene script, parked hook)", (f) => part(f, "q")],
  ["script triggers and events (triggers, exit, hook calls, script object actions, conversation)", (f) => part(f, "e")],
];
const STATE_PARTS = new Set(PARTS.map(([n]) => n).filter((n) => n !== "rand" && n !== "clocks"));
// Dump lines (D <frame> <kind> ...): L character, O object, A AI and combat of a character (all by handle), P script
// object (by index); G globals, M spells, I inventory, S story, V level, C camera (one each).
const KEYED = new Set(["L", "O", "A", "P", "W", "Y", "J", "Z"]);
// StateTraceScripts dumps: W <unit>, Y <level>, J <script object>, Z <cutscene script object>, Q, E; key=value tokens.
const KV = new Set(["W", "Q", "E", "Y", "J", "Z"]);

function load(path) {
  const frames = new Map(), dumps = new Map(), rands = new Map(), events = new Map(), names = new Map();
  let epochs = 0;
  for (const line of readFileSync(path, "latin1").split(/\r?\n/)) {
    if (line.startsWith("E ")) { epochs++; if (epochs > (epochSel || 1)) break; continue; }   // epoch epochSel (default 1)
    if (epochs > 0 && epochs < (epochSel || 1)) continue;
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
    } else if (line.startsWith("T ")) {
      events.set(Number(line.split(" ")[1]), line.split(" ").slice(2));
    } else if (line.startsWith("N ")) {
      // N <level> f h,h i h,h d h,h: the name hashes of the level's flags, ints and floats
      const w = line.split(" "), lv = Number(w[1]), m = {};
      for (let i = 2; i + 1 < w.length; i += 2) m[w[i]] = w[i + 1] === "-" ? [] : w[i + 1].split(",").map((h) => parseInt(h, 16) >>> 0);
      names.set(lv, m);
    } else if (line.startsWith("D ")) {
      const w = line.split(" "), frame = Number(w[1]), kind = w[2];
      if (!dumps.has(frame)) dumps.set(frame, new Map());
      const key = KEYED.has(kind) ? `${kind} ${w[3]}` : kind;   // L / O / A by handle, P by index
      dumps.get(frame).set(key, { kind, words: w.slice(3), line });
    }
  }
  return { frames, dumps, rands, events, names };
}

// "name v v v name v ..." into fields; L: handle type name first, O: handle type first.
function fields(entry) {
  const w = entry.words, out = new Map();
  let i = 0;
  if (entry.kind === "L") { out.set("handle", w[0]); out.set("type", w[1]); out.set("name", w[2]); i = 3; }
  else if (entry.kind === "O") { out.set("handle", w[0]); out.set("type", w[1]); i = 2; }
  else if (entry.kind === "A" || entry.kind === "P") { out.set("id", w[0]); i = 1; }
  if (KV.has(entry.kind)) {
    for (const t of w.slice(KEYED.has(entry.kind) ? 1 : 0)) {
      const e = t.indexOf("=");
      if (e > 0) out.set(t.slice(0, e), t.slice(e + 1));
    }
    return out;
  }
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
    const KIND_NAMES = { G: "globals", M: "spells", I: "inventory", S: "story", V: "level", C: "camera", Q: "cutscene queue", E: "script triggers and events" };
    const SCRIPT_LABELS = { W: (x) => `script variables of ${x}`, Y: (x) => `save variables of level ${x}`, J: (x) => `actions of script object ${x}`, Z: (x) => `cutscene script object ${x}` };
    const label = (e) => e.kind === "L" ? `character ${e.words[0]} (${e.words[2]}, type ${e.words[1]})` : e.kind === "O" ? `object ${e.words[0]} (type ${e.words[1]})` : e.kind === "A" ? `AI and combat of character ${e.words[0]}` : e.kind === "P" ? `script object ${e.words[0]}` : SCRIPT_LABELS[e.kind] ? SCRIPT_LABELS[e.kind](e.words[0]) : KIND_NAMES[e.kind] || e.kind;
    if (!ea || !eb) { lines.push(`  ${label(ea || eb)}: only in ${ea ? "A" : "B"}`); continue; }
    if (ea.line === eb.line) continue;
    const fa = fields(ea), fb = fields(eb);
    const diffs = [];
    for (const f of new Set([...fa.keys(), ...fb.keys()]))
      if (fa.get(f) !== fb.get(f)) diffs.push(ea.kind === "Y" ? saveVarDiff(Number(ea.words[0]), f, fa.get(f), fb.get(f)) : `${f}: ${fa.get(f) ?? "-"} | ${fb.get(f) ?? "-"}`);
    lines.push(`  ${label(ea)}: ${diffs.join("; ")}`);
  }
  return lines;
}

// ---- naming the save's script variables (StateTraceScripts) ----
// name_hash_nocase (game/level_scripts.cpp): CRC-32 (reflected 0xedb88320, start 0, no final xor) of the lower case.
const CRC = new Uint32Array(256).map((_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
const nameHash = (s) => { let v = 0; for (const ch of Buffer.from(s.toLowerCase(), "latin1")) v = (CRC[(v ^ ch) & 0xff] ^ (v >>> 8)) >>> 0; return v; };
let literalNames = null;
function literals() {
  // the string literals of the game's code: the scripts name their flags, ints and floats so
  if (literalNames) return literalNames;
  literalNames = new Map();
  const dir = join(resolve(dirname(fileURLToPath(import.meta.url)), ".."), "src", "decomp", "game");
  try {
    for (const f of readdirSync(dir).filter((x) => x.endsWith(".cpp")))
      for (const m of readFileSync(join(dir, f), "latin1").matchAll(/"([A-Za-z_][A-Za-z0-9_ ]{0,60})"/g))
        if (!literalNames.has(nameHash(m[1]))) literalNames.set(nameHash(m[1]), m[1].toLowerCase());
  } catch {}
  return literalNames;
}
let NAMES = new Map();
function varName(level, kind, index) {
  const hs = NAMES.get(level)?.[kind];
  if (!hs || index >= hs.length) return "";
  const n = literals().get(hs[index]);
  return n ? ` ${n}` : ` #${hs[index].toString(16)}`;
}
function saveVarDiff(level, field, va, vb) {
  if (field === "flags") {
    const sa = new Set(va && va !== "-" ? va.split(",") : []), sb = new Set(vb && vb !== "-" ? vb.split(",") : []);
    const d = [...sa].filter((x) => !sb.has(x)).map((x) => `flag ${x}${varName(level, "f", Number(x))} set in A only`)
      .concat([...sb].filter((x) => !sa.has(x)).map((x) => `flag ${x}${varName(level, "f", Number(x))} set in B only`));
    return d.join("; ");
  }
  if (field === "ints" || field === "floats") {
    const a = (va || "").split(","), b = (vb || "").split(","), d = [];
    for (let k = 0; k < Math.max(a.length, b.length); k++)
      if (a[k] !== b[k]) d.push(`${field.slice(0, -1)} ${k}${varName(level, field === "ints" ? "i" : "d", k)}: ${a[k] ?? "-"} | ${b[k] ?? "-"}`);
    return d.join("; ");
  }
  return `${field}: ${va ?? "-"} | ${vb ?? "-"}`;
}
// an event with its save variable named: flag:L.I:.. int:L.I:.. float:L.I:..
const nameEvent = (ev) => ev.replace(/^(flag|int|float):(\d+)\.(\d+):/, (m, k, l, i) => `${k}:${l}.${i}(${varName(Number(l), k[0] === "f" && k !== "float" ? "f" : k === "int" ? "i" : "d", Number(i)).trim() || "?"}):`);
const showEvents = (t, f) => (t.events.has(f) ? t.events.get(f).map(nameEvent).join(" ") : "none");

// Without --epoch / --first-epoch: count the epochs; with more than one in either trace, compare each epoch by running
// this script with --epoch i, and report per epoch.
if (!epochSel && files.length === 2) {
  const count = (f) => readFileSync(f, "latin1").split(/\r?\n/).filter((l) => l.startsWith("E ")).length;
  const ea = count(files[0]), eb = count(files[1]);
  if (ea > 1 || eb > 1) {
    const { spawnSync } = await import("node:child_process");
    const rest = args.filter((a, i) => !files.includes(a));
    let bad = ea !== eb, firstLine = null;
    for (let i = 1; i <= Math.min(ea, eb); i++) {
      const r = spawnSync(process.execPath, [process.argv[1], files[0], files[1], ...rest, "--epoch", String(i)], { encoding: "utf8" });
      const out = (r.stdout || "") + (r.stderr || "");
      if (r.status !== 0) { bad = true; if (!firstLine) { firstLine = `epoch ${i}: ${out.split(/\r?\n/)[0]}`; console.log(firstLine); console.log(out.split(/\r?\n/).slice(1).join("\n")); } }
      else if (!firstLine) console.log(`epoch ${i}: ${out.split(/\r?\n/)[0]}`);
    }
    if (ea !== eb) console.log(`different: epoch counts differ (A has ${ea}, B ${eb})`);
    else if (!bad) console.log(`identical: all ${ea} epochs`);
    else console.log(`different: see the first differing epoch above`);
    process.exit(bad ? 1 : 0);
  }
}
const A = load(files[0]), B = load(files[1]);
NAMES = A.names.size ? A.names : B.names;
// One trace with StateTraceScripts and one without: compare what both have (the frame lines without w / q / e, no
// event lines, no script dumps).
const scripted = (t) => [...t.frames.values()].some((f) => f.w);
const scriptedA = scripted(A);
if (scriptedA !== scripted(B)) {
  for (const t of [A, B]) {
    for (const f of t.frames.values()) {
      f.line = f.line.replace(/ w [0-9a-f]+ q [0-9a-f]+ e [0-9a-f]+$/, "");
      delete f.w; delete f.q; delete f.e;
    }
    t.events.clear();
    for (const d of t.dumps.values()) for (const [k, e] of [...d]) if (KV.has(e.kind)) d.delete(k);
  }
  console.log(`note: only ${scriptedA ? "A" : "B"} has StateTraceScripts; its script columns, events and dumps are left out`);
}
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
  // the frame lines agree; with StateTraceScripts the event lines must too
  const evDiff = common.find((f) => (A.events.get(f) || []).join(" ") !== (B.events.get(f) || []).join(" "));
  if (evDiff !== undefined) {
    console.log(`different: the frame lines agree (${common.length} frames, ${span}), but the script events differ first at frame ${evDiff}`);
    console.log(`  A: ${showEvents(A, evDiff)}\n  B: ${showEvents(B, evDiff)}`);
    process.exit(1);
  }
  const ev = A.events.size || B.events.size ? `; script events identical (${A.events.size} event lines)` : "";
  // Since 2026-12-16 (Rust port round 6): traces of different lengths are "different", even when every common frame
  // agrees, since a run that stopped early (a crash) must not count as identical. --common keeps the old verdict.
  if (A.frames.size !== B.frames.size && !args.includes("--common")) {
    console.log(`different: the lengths differ (A has ${A.frames.size} frames, B ${B.frames.size}); the ${common.length} common frames (${span}) agree${ev}`);
    process.exit(1);
  }
  console.log(`identical: ${common.length} frames (${span}); A has ${A.frames.size}, B ${B.frames.size}${ev}`);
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
if (A.events.size || B.events.size) {
  const evFirst = common.find((f) => (A.events.get(f) || []).join(" ") !== (B.events.get(f) || []).join(" "));
  console.log(`  script events at frame ${first}: A: ${showEvents(A, first)}\n                         B: ${showEvents(B, first)}`);
  if (evFirst !== undefined && evFirst !== first)
    console.log(`  first frame where the script events differ: ${evFirst}\n    A: ${showEvents(A, evFirst)}\n    B: ${showEvents(B, evFirst)}`);
  else if (evFirst === undefined) console.log("  the script events are the same in every common frame");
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
