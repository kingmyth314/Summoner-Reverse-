// Compare two device logs ([Debug] DsTrace=1, src/decomp/modern/ds_shims.cpp; round 9, helper_sound, 2026-12-17,
// src/rust/notes/ds_trace.md) and name the first DirectSound / ACM / mmio / timer call that differs.
//
//   node tools/ds-trace-diff.mjs A.txt B.txt [--no-results] [--no-queries] [--strict-timer] [--skip NAME]... [--all]
//                                 [--last N] [--context N]
//
// A log line: "<frame> <m|t> <name> <object> <arguments> = <result> [<out values>]" (m: the game thread, t: another
// thread, the stream timer), or "<frame> b blk <buffer> <n> #<hash>" (the n-th 64 KiB of the data unlocked into one
// buffer, on any thread). The log has three parts, compared apart:
//   1. the game thread's calls, in order, frame by frame (frame, name, object, arguments, result, out values);
//   2. the other threads' calls, in order, without their frames and without the calls whose number depends on real
//      time: the stream timer refills a buffer from where the device has played to (?dsb.get_current_position), so how
//      many dsb.lock / dsb.unlock / mmio* / acmStream* calls a refill makes, and in which frame, changes from run to
//      run. What is left (stops, plays, volumes, timer kills ...) must come in the same order. --strict-timer compares
//      every call of part 2 with its frame;
//   3. the data: each buffer's blk hashes. Two runs write a stream's data in other chunks but the same bytes in the
//      same order, so the blocks must agree up to the shorter run's count (a run that went on longer in real time
//      wrote more blocks: reported, not a difference). "b wrt" lines (round 10): the same, per 16 KiB of what an ACM
//      stream's refills copied into the sound buffer (exactly the converter's count of bytes).
// Options:
//   --no-results  drops every result and out value, and every '?' call (a device answer that depends on real time:
//                 ?dsb.get_status, ?dsb.get_current_position, ?dsb.get_frequency);
//   --no-queries  drops the '?' calls only;
//   --skip NAME   drops every call of that name (repeatable);
//   --all         lists every differing frame of part 1 (at most 50);
//   --last N      drops the frames after N (each epoch);
//   --context N   lines of common history before the first difference (default 3);
//   --mmio-blocks also compares the mmio files' data blocks (left out by default: a stream's refill seeks back over
//                 the source bytes ACM did not convert, so what passes through mmio depends on the refill sizes);
//   --raw-ids     keeps the logged object ids (by default renumbered per kind by first appearance, game thread first).
// The first difference of part 1 is classed: "answer" when only the result of a '?' call differs (the device or real
// time, not the code), "result" when only another result or out value differs, else "call" (the code asked the device
// for something else). Exit code: 0 identical, 1 differs, 2 usage or a missing file.
import { readFileSync, existsSync } from "node:fs";

const args = process.argv.slice(2);
const flag = (n) => args.includes(`--${n}`);
const optAll = (n) => args.flatMap((a, i) => (a === `--${n}` ? [args[i + 1]] : []));
const valued = new Set(["--skip", "--context", "--last"]);
const files = args.filter((a, i) => !a.startsWith("--") && !valued.has(args[i - 1]));
if (files.length !== 2 || !files.every(existsSync)) {
  console.error("usage: node tools/ds-trace-diff.mjs A.txt B.txt [--no-results] [--no-queries] [--strict-timer] [--skip NAME]... [--all] [--last N] [--context N]");
  process.exit(2);
}
const noResults = flag("no-results"), noQueries = flag("no-queries") || noResults, strictTimer = flag("strict-timer");
const all = flag("all");
const skip = new Set(optAll("skip"));
const context = Number(optAll("context")[0] ?? 3);
const last = Number(optAll("last")[0] ?? 0);
const rawIds = flag("raw-ids"), mmioBlocks = flag("mmio-blocks");
const lifecycle = new Set(["dsb.stop", "release", "add_ref"]);
const timing = (name) => /^(\?dsb\.get_current_position|dsb\.lock|dsb\.unlock|mmio|acmStream(Size|PrepareHeader|Convert|UnprepareHeader))/.test(name);

function load(file) {
  const main = [], timer = [], blocks = new Map();
  let ep = 0, header = "";
  // Object and handle ids count from the process start (the menu before the save load creates buffers too):
  // renumbered per kind by first appearance in the log, unless --raw-ids.
  const ids = new Map(), perKind = new Map();
  const renum = (t) => {
    if (rawIds || !/^[DBPLKmarti]\d+$/.test(t)) return t;
    if (!ids.has(t)) { const k = t[0], n = (perKind.get(k) ?? 0) + 1; perKind.set(k, n); ids.set(t, k + n); }
    return ids.get(t);
  };
  const text = readFileSync(file, "latin1").split(/\r?\n/);
  // The game thread's lines number the ids first (in order), then the other threads' and the data lines: where a
  // timer-thread line falls among the game thread's depends on real time.
  for (const pass of ["m", "other"])
    for (const line of text) {
      const w = line.split(" ");
      if (w.length < 4 || line.startsWith("#") || line.startsWith("E ") || (w[1] === "m") !== (pass === "m")) continue;
      w.slice(3).forEach(renum);
    }
  text.forEach((line, i) => {
    if (!line) return;
    if (line.startsWith("#")) { header ||= line; return; }
    if (line.startsWith("E ")) { ep = Number(line.slice(2)); return; }
    const w = line.split(" ").map((t, k) => (k >= 3 ? renum(t) : t));
    const frame = Number(w[0]), thr = w[1], name = w[2];
    w.line = w.join(" ");
    if (last > 0 && frame > last) return;
    if (thr === "b") {
      // mmio blocks only with --mmio-blocks: a stream's refill seeks back over the source bytes ACM did not use, so
      // what passes through mmio depends on the refill sizes (real time); the game thread's reads are compared in part 1.
      if (w[3][0] === "m" && !mmioBlocks) return;
      const key = `${ep}:${w[3]}${name === "wrt" ? " (written)" : ""}`;
      if (!blocks.has(key)) blocks.set(key, []);
      blocks.get(key).push({ n: Number(w[4]), h: w[5], frame, ep, no: i + 1 });
      return;
    }
    if (skip.has(name) || skip.has(name.replace(/^\?/, ""))) return;
    if (noQueries && name.startsWith("?")) return;
    // --no-results: a channel's end (stop, release) follows the device's ?dsb.get_status answers, so it is dropped.
    if (noResults && lifecycle.has(name)) return;
    const eq = w.indexOf("=", 3);
    const callPart = (eq < 0 ? w.slice(3) : w.slice(3, eq)).join(" ");
    const resPart = eq < 0 ? "" : w.slice(eq + 1).join(" ");
    const rec = { ep, frame, thr, name, call: callPart, result: noResults ? "" : resPart, line: w.line, no: i + 1 };
    if (thr === "m") main.push(rec);
    else if (strictTimer || !timing(name)) timer.push(rec);
  });
  return { main, timer, blocks, header };
}

const A = load(files[0]), B = load(files[1]);
if (A.header !== B.header) console.log(`headers differ: ${A.header} / ${B.header}`);
let differs = false;
const show = (r) => (r ? `line ${r.no}: ${r.line}` : "(end of log)");

// ---- part 1: the game thread ---------------------------------------------------------------------------------------
function cls(a, b) {
  if (!a || !b || a.ep !== b.ep || a.frame !== b.frame || a.name !== b.name || a.call !== b.call) return "call";
  return a.name.startsWith("?") ? "answer" : "result";
}
const same = (a, b) => a.ep === b.ep && a.frame === b.frame && a.name === b.name && a.call === b.call && a.result === b.result;
{
  const n = Math.max(A.main.length, B.main.length);
  let first = -1;
  const frames = [];
  for (let k = 0; k < n; k++) {
    const a = A.main[k], b = B.main[k];
    if (a && b && same(a, b)) continue;
    if (first < 0) first = k;
    if (!all) break;
    const f = `${(a ?? b).ep}:${(a ?? b).frame}`;
    if (!frames.includes(f)) frames.push(f);
    if (frames.length >= 50 || !a || !b) break;
  }
  if (first < 0) {
    console.log(`game thread: identical, ${A.main.length} calls`);
  } else {
    differs = true;
    const a = A.main[first], b = B.main[first];
    const r = a ?? b;
    console.log(`game thread: differs at call ${first} (epoch ${r.ep}, frame ${r.frame}), class ${cls(a, b)}; ${A.main.length} against ${B.main.length} calls`);
    for (let k = Math.max(0, first - context); k < first; k++) console.log(`  same   ${A.main[k].line}`);
    console.log(`  A      ${show(a)}`);
    console.log(`  B      ${show(b)}`);
    if (cls(a, b) !== "answer") {
      // An earlier device answer that differs explains a later call that differs (the code branched on it).
      for (let k = 0; k < first; k++) if (A.main[k].name.startsWith("?") && A.main[k].result !== B.main[k].result) { console.log(`  (an answer differed before: call ${k})`); break; }
    } else {
      // Where the calls themselves part, after the answer.
      for (let k = first + 1; k < n; k++) {
        const x = A.main[k], y = B.main[k];
        if (x && y && x.ep === y.ep && x.frame === y.frame && x.name === y.name && x.call === y.call && (x.name.startsWith("?") || x.result === y.result)) continue;
        console.log(`  first non-answer difference after it: call ${k}, class ${cls(x, y)}`);
        console.log(`    A    ${show(x)}`);
        console.log(`    B    ${show(y)}`);
        break;
      }
    }
    if (all && frames.length) console.log(`  differing frames (epoch:frame, at most 50): ${frames.join(" ")}`);
  }
}

// ---- part 2: the other threads -------------------------------------------------------------------------------------
{
  const n = Math.max(A.timer.length, B.timer.length);
  const eqT = (a, b) => a && b && a.ep === b.ep && a.name === b.name && a.call === b.call && a.result === b.result && (!strictTimer || a.frame === b.frame);
  let k = 0;
  while (k < n && eqT(A.timer[k], B.timer[k])) k++;
  if (k === n) {
    console.log(`other threads: identical, ${A.timer.length} calls${strictTimer ? "" : " (without the refill calls)"}`);
  } else {
    differs = true;
    console.log(`other threads: differ at call ${k}; ${A.timer.length} against ${B.timer.length} calls${strictTimer ? "" : " (without the refill calls)"}`);
    for (let j = Math.max(0, k - context); j < k; j++) console.log(`  same   ${A.timer[j].line}`);
    console.log(`  A      ${show(A.timer[k])}`);
    console.log(`  B      ${show(B.timer[k])}`);
  }
}

// ---- part 3: the data blocks ---------------------------------------------------------------------------------------
{
  const keys = [...new Set([...A.blocks.keys(), ...B.blocks.keys()])];
  let total = 0, bad = 0, longer = [];
  for (const key of keys) {
    const a = A.blocks.get(key) ?? [], b = B.blocks.get(key) ?? [];
    const bn = new Map(b.map((x) => [x.n, x]));
    let common = 0;
    for (const x of a) {
      const y = bn.get(x.n);
      if (!y) continue;
      common++;
      if (x.h !== y.h) {
        if (bad++ === 0) {
          differs = true;
          console.log(`data: ${key.split(":")[1]} (epoch ${key.split(":")[0]}) differs at block ${x.n}`);
          console.log(`  A      line ${x.no}: frame ${x.frame} ${x.h}`);
          console.log(`  B      line ${y.no}: frame ${y.frame} ${y.h}`);
        }
        break;
      }
    }
    total += common;
    if (a.length !== b.length) longer.push(`${key.split(":")[1]} ${a.length}/${b.length}`);
  }
  if (!bad) console.log(`data: identical, ${total} blocks in ${keys.length} handles` +
    (longer.length ? `; written longer in one run (the shorter's blocks equal): ${longer.slice(0, 8).join(", ")}${longer.length > 8 ? " ..." : ""}` : ""));
  else if (bad > 1) console.log(`  ${bad} buffers differ`);
}

console.log(differs ? "differs" : "identical");
process.exit(differs ? 1 : 0);
