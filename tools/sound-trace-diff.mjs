// Compare two sound call logs ([Debug] SoundTrace=1, src/decomp/modern/sound_trace.cpp; round 6 pilot sound_log,
// 2026-12-16, src/rust/notes/sound_log.md) and name the first call that differs: its epoch, frame, call and field.
//
//   node tools/sound-trace-diff.mjs A.txt B.txt [--top] [--no-results] [--no-queries] [--channels] [--skip NAME]... [--all]
//                                    [--last N] [--context N]
//
// The logs are compared call by call in order (a call's line "<frame> <dots><name> <args> [= <result>]"; a result on a
// line of its own, "<frame> <dots>= <result>", counts as the result of the call before it at that depth). Options:
//   --top         only the calls the game made (no dots): drops the calls made inside the sound library (an emitter's
//                 snd_play, ...), whose number depends on the device and on real time (snd_is_playing);
//   --no-results  drops every result and every question ('?' names, as --no-queries), and writes every s<sig> argument as s*: a play's sig and channel come from the
//                 device (none without one) and from which sounds have ended in real time; also drops a snd_stop or
//                 snd_stop_fade right after a ?snd_is_playing of the same sig (the game's "stop it if it still plays",
//                 whose stop depends on that hidden answer), and the calls on a sig in the frame of the play that
//                 returned it (the footstep's pitch: made only when the play got a voice);
//   --no-queries  drops the questions to the sound system ('?' names) and the calls inside them;
//   --channels    also compares the DirectSound channel of a play's result (ch<n>), left out by default: which channel
//                 is free depends on which sounds have ended in real time (it differs between two runs of one exe);
//   --skip NAME   drops every call of that name (repeatable), e.g. --skip snd_change_listener;
//   --all         also lists the frames whose calls differ (at most 50), each with its first differing call;
//   --last N      drops the frames after N (each epoch), as [Debug] SoundTraceLast would have;
//   --context N   lines of common history printed before the first difference (default 3).
// The first difference is classed: "answer" when only the result of a '?' call differs (the sound system answered
// differently: device or real time, not the game), "result" when only another result differs, else "call" (the game
// or the library asked for something else). Exit code: 0 identical, 1 differs, 2 usage or a missing file.
import { readFileSync, existsSync } from "node:fs";

const args = process.argv.slice(2);
const flag = (n) => args.includes(`--${n}`);
const optAll = (n) => args.flatMap((a, i) => (a === `--${n}` ? [args[i + 1]] : []));
const valued = new Set(["--skip", "--context", "--last"]);
const files = args.filter((a, i) => !a.startsWith("--") && !valued.has(args[i - 1]));
if (files.length !== 2 || !files.every(existsSync)) {
  console.error("usage: node tools/sound-trace-diff.mjs A.txt B.txt [--top] [--no-results] [--no-queries] [--skip NAME]... [--all] [--context N]");
  process.exit(2);
}
const channels = flag("channels");
const top = flag("top"), noResults = flag("no-results"), noQueries = flag("no-queries"), all = flag("all");
const skip = new Set(optAll("skip"));
const context = Number(optAll("context")[0] ?? 3);
const last = Number(optAll("last")[0] ?? 0);

// Each record: { ep, frame, depth, name, args: [], result: string|null, line, no }.
function load(file) {
  const recs = [];
  let ep = 0, header = "", other = 0;
  const lines = readFileSync(file, "latin1").split(/\r?\n/);
  lines.forEach((line, i) => {
    if (!line) return;
    if (line.startsWith("#")) { header ||= line; return; }
    if (line.startsWith("E ")) { ep = Number(line.slice(2)); return; }
    if (line.startsWith("X ")) { other += Number(line.split(" ")[3]) || 0; return; }
    const sp = line.indexOf(" ");
    const frame = Number(line.slice(0, sp));
    let rest = line.slice(sp + 1);
    let depth = 0;
    while (rest[depth] === ".") depth++;
    rest = rest.slice(depth);
    if (rest.startsWith("=")) {                 // a result on its own line: the last call at this depth
      for (let k = recs.length - 1; k >= 0; k--)
        if (recs[k].depth === depth) { recs[k].result = rest.slice(1).trim(); recs[k].resultLine = i + 1; break; }
        else if (recs[k].depth < depth) break;
      return;
    }
    const eq = rest.indexOf(" = ");
    const call = eq >= 0 ? rest.slice(0, eq) : rest;
    const result = eq >= 0 ? rest.slice(eq + 3) : null;
    const [name, ...a] = call.split(" ");
    recs.push({ ep, frame, depth, name, args: a, result, line, no: i + 1 });
  });
  return { recs, header, other };
}

// The options as a filter and a normal form; dropping a call drops the calls inside it.
function normalise(recs) {
  const out = [];
  let dropBelow = Infinity, prev = null;
  const playedAt = new Map();      // sig -> "ep frame depth" of the play that returned it
  for (const r of recs) {
    if (/^snd_play/.test(r.name) && r.result && /^s\d+/.test(r.result)) playedAt.set(r.result.split(" ")[0], `${r.ep} ${r.frame} ${r.depth}`);
    // "If the play got a voice, adjust it" (play_footstep's pitch): calls on a sig in the frame of the play that returned
    // it. The other run's play may have got no voice (s-1: every channel busy, in real time) and made none.
    if (noResults && /^s\d+$/.test(r.args[0] || "") && playedAt.get(r.args[0]) === `${r.ep} ${r.frame} ${r.depth}`) continue;
    // "Stop it if it still plays" (living_entity.cpp's move sound, the console sound): with --no-results the answer is
    // hidden, so the stop it may or may not cause is dropped too.
    const p = prev;
    prev = r;
    if (noResults && p && p.name === "?snd_is_playing" && /^snd_stop(_fade)?$/.test(r.name) && p.depth === r.depth &&
        p.frame === r.frame && p.args[0] === r.args[0]) continue;
    if (last > 0 && r.frame > last) continue;
    if (r.depth > dropBelow) continue;
    dropBelow = Infinity;
    const drop = (top && r.depth > 0) || ((noQueries || noResults) && r.name.startsWith("?")) || skip.has(r.name.replace(/^\?/, ""));
    if (drop) { dropBelow = r.depth; continue; }
    const args = noResults ? r.args.map((x) => (/^s-?\d+$/.test(x) ? "s*" : x)) : r.args;
    let result = noResults ? null : r.result;
    if (result !== null && !channels) result = result.replace(/ ch-?\d+$/, "");
    out.push({ ...r, args, result });
  }
  return out;
}

const key = (r) => `${r.ep} ${r.frame} ${r.depth} ${r.name} ${r.args.join(" ")}${r.result === null ? "" : " = " + r.result}`;
const show = (r) => (r ? `E${r.ep} frame ${r.frame}: ${".".repeat(r.depth)}${r.name} ${r.args.join(" ")}${r.result === null ? "" : " = " + r.result}` : "(end of log)");

function classify(a, b) {
  if (a.ep !== b.ep || a.frame !== b.frame) return { kind: "call", field: `the frame (E${a.ep} ${a.frame} against E${b.ep} ${b.frame})` };
  if (a.depth !== b.depth || a.name !== b.name) return { kind: "call", field: "the call" };
  for (let k = 0; k < Math.max(a.args.length, b.args.length); k++)
    if (a.args[k] !== b.args[k]) return { kind: "call", field: `argument ${k + 1} (${a.args[k] ?? "-"} against ${b.args[k] ?? "-"})` };
  return { kind: a.name.startsWith("?") ? "answer" : "result", field: `the result (${a.result ?? "-"} against ${b.result ?? "-"})` };
}

const A = load(files[0]), B = load(files[1]);
const a = normalise(A.recs), b = normalise(B.recs);
const span = (x) => (x.length ? `E${x[0].ep} frame ${x[0].frame} to E${x[x.length - 1].ep} frame ${x[x.length - 1].frame}` : "empty");
console.log(`A: ${files[0]}: ${A.recs.length} calls, ${a.length} compared, ${span(a)}${A.other ? `, ${A.other} calls on other threads` : ""}`);
console.log(`B: ${files[1]}: ${B.recs.length} calls, ${b.length} compared, ${span(b)}${B.other ? `, ${B.other} calls on other threads` : ""}`);
if (A.header !== B.header) console.log(`headers differ: "${A.header}" / "${B.header}"`);

let i = 0;
const n = Math.min(a.length, b.length);
while (i < n && key(a[i]) === key(b[i])) i++;
if (i === a.length && i === b.length) {
  console.log(`identical: ${a.length} calls`);
  process.exit(0);
}
console.log(`first difference at call ${i + 1} (${i} identical before it):`);
for (let k = Math.max(0, i - context); k < i; k++) console.log(`  = ${show(a[k])}`);
console.log(`  A ${show(a[i])}${a[i] ? `   [line ${a[i].no}]` : ""}`);
console.log(`  B ${show(b[i])}${b[i] ? `   [line ${b[i].no}]` : ""}`);
if (a[i] && b[i]) {
  const c = classify(a[i], b[i]);
  console.log(`  differs in ${c.field}: ${c.kind === "answer" ? "answer (the sound system answered differently: device or real time, not the game)" : c.kind}`);
} else {
  const longer = a[i] ? "A" : "B";
  console.log(`  ${longer === "A" ? "B" : "A"} ends there; ${longer} has ${(a[i] ? a.length : b.length) - i} more calls (a shorter log is never identical: a crash, or a run stopped earlier)`);
}

if (all) {
  // Frame by frame: the calls of each (epoch, frame) as one block.
  const group = (x) => {
    const m = new Map();
    for (const r of x) {
      const k = `${r.ep} ${r.frame}`;
      if (!m.has(k)) m.set(k, []);
      m.get(k).push(r);
    }
    return m;
  };
  const ga = group(a), gb = group(b);
  const keys = [...new Set([...ga.keys(), ...gb.keys()])].sort((x, y) => {
    const [e1, f1] = x.split(" ").map(Number), [e2, f2] = y.split(" ").map(Number);
    return e1 - e2 || f1 - f2;
  });
  let shown = 0, differing = 0;
  for (const k of keys) {
    const xa = ga.get(k) || [], xb = gb.get(k) || [];
    let j = 0;
    while (j < xa.length && j < xb.length && key(xa[j]) === key(xb[j])) j++;
    if (j === xa.length && j === xb.length) continue;
    differing++;
    if (shown++ < 50)
      console.log(`E${k.split(" ")[0]} frame ${k.split(" ")[1]}:${xa.length} / ${xb.length} calls; first: A ${show(xa[j])} | B ${show(xb[j])}`);
  }
  console.log(`${differing} of ${keys.length} frames with calls differ`);
}
process.exit(1);
