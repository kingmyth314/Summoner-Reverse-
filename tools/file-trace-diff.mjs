// Compare two file traces ([Debug] FileTrace=1, src/decomp/modern/file_trace.cpp; round 6 pilot save_check,
// 2026-12-16; src/rust/notes/save_check.md): the files the game wrote (the saves) and the parsed records of its tables.
//
// usage: node tools/file-trace-diff.mjs A B [--all] [--thumbnail] [--extract N OUT]
//   Names the first written file or table dump that differs: for a file the first differing byte offset and the save
//   section it lies in (the M lines); for a table the first differing record, its name, and the first differing byte
//   offset in the record or the pointer field (P line). --all: every differing block, not only the first.
//   --extract N OUT (with A only): write the bytes of A's N-th written file (0-based) to OUT, e.g. a save to load.
// A save's thumbnail section (the picture saveload_capture_thumbnail reads back from the frame) is not compared
// unless --thumbnail is given: two runs of one exe give a few dozen different bytes there (Observed 2026-12-16, notes),
// so its differences are only counted. The other sections are compared byte for byte, with a count per section.
// Blocks are compared in order: E (epoch), O (table opened), F (file written), T (table dump). Exit 0 identical,
// 1 different, 2 usage. A "T ... same" line is compared by its hash only.
import { readFileSync, writeFileSync } from "node:fs";

const args = process.argv.slice(2);
const all = args.includes("--all");
const withThumb = args.includes("--thumbnail");
const xi = args.indexOf("--extract");
const files = args.filter((a, i) => !a.startsWith("--") && !(xi >= 0 && (i === xi + 1 || i === xi + 2)));

function parse(path) {
  const blocks = [];
  let cur = null;
  for (const line of readFileSync(path, "latin1").split(/\r?\n/)) {
    if (!line || line.startsWith("#")) continue;
    const k = line[0];
    if (k === "E" || k === "O" || k === "F" || k === "T") {
      cur = { kind: k, head: line, body: [], line };
      blocks.push(cur);
    } else if (cur) cur.body.push(line);
  }
  return blocks;
}

function fileBytes(b) {
  const parts = [];
  for (const l of b.body) if (l.startsWith("X ")) parts.push(Buffer.from(l.split(" ")[2] || "", "hex"));
  return Buffer.concat(parts);
}
function sections(b) {
  return b.body.filter((l) => l.startsWith("M ")).map((l) => { const [, o, s, n] = l.split(" "); return { off: parseInt(o, 16), size: parseInt(s, 16), name: n }; });
}
// Records: index -> { bytes, fields: Map(name -> text) }
function records(b) {
  const recs = new Map();
  const get = (i) => { if (!recs.has(i)) recs.set(i, { hex: [], fields: new Map() }); return recs.get(i); };
  for (const l of b.body) {
    if (l.startsWith("R ")) { const [, i, h] = l.split(" "); get(Number(i)).hex.push(h || ""); }
    else if (l.startsWith("P ")) { const m = /^P (\d+) (\S+) ?(.*)$/.exec(l); if (m) get(Number(m[1])).fields.set(m[2], m[3]); }
  }
  for (const r of recs.values()) r.bytes = Buffer.from(r.hex.join(""), "hex");
  return recs;
}
// Head without the frame for O / F / T (field 1); kept for E.
const headKey = (b) => b.kind === "E" ? b.head : b.head.split(" ").filter((_, i) => i !== 1).join(" ").replace(/ same$/, "");
const frameOf = (b) => b.kind === "E" ? "" : b.head.split(" ")[1];

// Differing bytes of a written file per section ("-" outside the section map); the thumbnail apart unless --thumbnail.
function fileDiff(a, b) {
  const x = fileBytes(a), y = fileBytes(b), secs = sections(a);
  const n = Math.min(x.length, y.length), per = new Map();
  let first = -1, thumbOnly = 0;
  for (let i = 0; i < n; i++) {
    if (x[i] === y[i]) continue;
    const sec = secs.find((s) => i >= s.off && i < s.off + s.size);
    const name = sec ? sec.name : "-";
    per.set(name, (per.get(name) || 0) + 1);
    if (name === "thumbnail" && !withThumb) { thumbOnly++; continue; }
    if (first < 0) first = i;
  }
  if (first < 0 && x.length !== y.length) first = n;
  return { x, y, first, per, thumbOnly, secs };
}
function firstByteDiff(x, y) {
  const n = Math.min(x.length, y.length);
  for (let i = 0; i < n; i++) if (x[i] !== y[i]) return i;
  return x.length === y.length ? -1 : n;
}

function describe(a, b) {
  const out = [];
  if (frameOf(a) !== frameOf(b)) out.push(`  frame ${frameOf(a)} against ${frameOf(b)}`);
  if (a.kind === "F") {
    const { x, y, first: off, per, secs } = fileDiff(a, b);
    if (per.size) out.push(`  differing bytes per section: ${[...per].map(([k, v]) => `${k} ${v}`).join(", ")}${withThumb ? "" : " (thumbnail not compared)"}`);
    if (off >= 0) {
      const sec = secs.find((s) => off >= s.off && off < s.off + s.size);
      out.push(`  first differing byte at offset 0x${off.toString(16)}${sec ? ` (section ${sec.name} +0x${(off - sec.off).toString(16)})` : ""}: ` +
        `${off < x.length ? "0x" + x[off].toString(16).padStart(2, "0") : "end"} against ${off < y.length ? "0x" + y[off].toString(16).padStart(2, "0") : "end"}` +
        (x.length !== y.length ? `; sizes ${x.length} and ${y.length}` : ""));
    }
  } else if (a.kind === "T") {
    const sameA = / same$/.test(a.head), sameB = / same$/.test(b.head);
    if (sameA || sameB) { out.push(`  hashes differ (one side wrote "same": an earlier dump of this table already differed)`); return out; }
    const ra = records(a), rb = records(b);
    const idx = [...new Set([...ra.keys(), ...rb.keys()])].sort((p, q) => p - q);
    for (const i of idx) {
      const x = ra.get(i), y = rb.get(i);
      if (!x || !y) { out.push(`  record ${i} only in ${x ? "A" : "B"}`); break; }
      const nm = x.fields.get("name") ?? x.fields.get("text") ?? "";
      const off = firstByteDiff(x.bytes, y.bytes);
      const fd = [...new Set([...x.fields.keys(), ...y.fields.keys()])].filter((k) => x.fields.get(k) !== y.fields.get(k));
      if (off < 0 && !fd.length) continue;
      out.push(`  first differing record ${i}${nm ? ` (${nm})` : ""}`);
      if (off >= 0) out.push(`    byte offset 0x${off.toString(16)} in the record (pointer fields zeroed): ` +
        `${off < x.bytes.length ? "0x" + x.bytes[off].toString(16).padStart(2, "0") : "end"} against ${off < y.bytes.length ? "0x" + y.bytes[off].toString(16).padStart(2, "0") : "end"}`);
      for (const k of fd.slice(0, 5)) out.push(`    field ${k}: ${x.fields.get(k) ?? "(none)"} against ${y.fields.get(k) ?? "(none)"}`);
      break;
    }
  }
  return out;
}

if (xi >= 0) {
  const [n, outPath] = [Number(args[xi + 1]), args[xi + 2]];
  const fs = parse(files[0]).filter((b) => b.kind === "F");
  if (!fs[n]) { console.error(`no written file ${n} (the trace has ${fs.length})`); process.exit(2); }
  writeFileSync(outPath, fileBytes(fs[n]));
  console.log(`${fs[n].head.split(" ")[2]}: ${fileBytes(fs[n]).length} bytes to ${outPath}`);
  process.exit(0);
}
if (files.length !== 2) {
  console.error("usage: node tools/file-trace-diff.mjs A B [--all] | A --extract N OUT");
  process.exit(2);
}
const A = parse(files[0]), B = parse(files[1]);
const count = (bs, k) => bs.filter((b) => b.kind === k).length;
console.log(`A: ${count(A, "F")} files written, ${count(A, "O")} tables opened, ${count(A, "T")} table dumps`);
console.log(`B: ${count(B, "F")} files written, ${count(B, "O")} tables opened, ${count(B, "T")} table dumps`);
let diffs = 0;
const thumbNotes = [];
const n = Math.min(A.length, B.length);
for (let i = 0; i < n; i++) {
  const a = A[i], b = B[i];
  let same = headKey(a) === headKey(b) && frameOf(a) === frameOf(b) && (a.kind === "T" && / same$/.test(a.head) ? true : a.body.join("\n") === b.body.join("\n"));
  if (!same && a.kind === "F" && b.kind === "F" && frameOf(a) === frameOf(b) && a.head.split(" ")[2] === b.head.split(" ")[2] && !withThumb) {
    const d = fileDiff(a, b);
    if (d.first < 0) { same = true; if (d.thumbOnly) thumbNotes.push(`block ${i} ${a.head.split(" ").slice(0, 3).join(" ")}: ${d.thumbOnly} thumbnail bytes differ (not compared)`); }
  }
  if (same) continue;
  diffs++;
  console.log(`block ${i} differs:\n  A: ${a.head}\n  B: ${b.head}`);
  if (a.kind === b.kind && (a.kind !== "O" && a.kind !== "E")) for (const l of describe(a, b)) console.log(l);
  if (!all) break;
}
if ((diffs === 0 || all) && A.length !== B.length) {
  diffs++;
  const longer = A.length > B.length ? "A" : "B", extra = (A.length > B.length ? A : B)[n];
  console.log(`lengths differ: ${A.length} and ${B.length} blocks; ${longer} goes on with ${extra.head}`);
}
for (const l of thumbNotes) console.log(l);
console.log(diffs ? "different" : "identical");
process.exit(diffs ? 1 : 0);
