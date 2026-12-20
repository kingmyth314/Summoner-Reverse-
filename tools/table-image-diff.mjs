// Compare two table images ([Debug] TableImage, src/decomp/modern/table_image.cpp; round 12, 2026-12-20,
// src/rust/notes/table_image.md): which point, which table, which record and, when both files have the table's fields
// (TableImageDump), which field.
//
// usage: node tools/table-image-diff.mjs A.tables.txt B.tables.txt [--all] [--max N]
//   --all: every point that differs (default: the first point with a difference, then a one-line count of the rest)
//   --max N: records listed per table (default 10)
// Exit code 0 identical, 1 different, 2 usage. Files of different lengths (one run crashed or loaded more levels) are
// different. A table whose "fallbacks" (pointers not resolved: ptr? / str?) are not 0 is named, in both files.
import { readFileSync } from "node:fs";

const args = process.argv.slice(2);
const files = args.filter((a, i) => !a.startsWith("--") && args[i - 1] !== "--max");
if (files.length !== 2) { console.error("usage: node tools/table-image-diff.mjs A B [--all] [--max N]"); process.exit(2); }
const all = args.includes("--all"), max = Number(args[args.indexOf("--max") + 1]) || 10;

// points[i] = { label, tables: Map(name -> {count, hash, fallbacks, recs: [hash...] (carried), dump: Map(index -> Map(path -> value)) | null}) }
function read(file) {
  const points = [], last = new Map(), lastDump = new Map();
  let p = null, header = "";
  for (const line of readFileSync(file, "latin1").split(/\r?\n/)) {
    if (!line) continue;
    if (line[0] === "#") { header ||= line; continue; }
    const sp = line.indexOf(" ");
    const kind = line.slice(0, sp), rest = line.slice(sp + 1);
    if (kind === "P") { p = { label: rest.replace(/^\d+ /, ""), tables: new Map() }; points.push(p); continue; }
    if (!p) continue;
    if (kind === "T") {
      const [name, count, hash, , fb] = rest.split(" ");
      const prev = last.get(name);
      const t = { count: Number(count), hash, fallbacks: Number(fb || 0), recs: prev && prev.hash === hash ? prev.recs : null, dump: lastDump.get(name) || null, fresh: false };
      p.tables.set(name, t); last.set(name, t);
    } else if (kind === "R") {
      const [name, index, hash] = rest.split(" ");
      const t = p.tables.get(name);
      if (!t.fresh) { t.recs = []; t.fresh = true; }
      t.recs[Number(index)] = hash;
    } else if (kind === "D") {
      const m = /^(\S+) (\d+) (\S+) (.*)$/.exec(rest);
      if (!m) continue;
      const t = p.tables.get(m[1]);
      if (!t.dumpFresh) { t.dump = new Map(); t.dumpFresh = true; lastDump.set(m[1], t.dump); }
      const i = Number(m[2]);
      if (!t.dump.has(i)) t.dump.set(i, new Map());
      const rec = t.dump.get(i);
      let key = m[3], k = 2;
      while (rec.has(key)) key = `${m[3]}#${k++}`;   // the same path twice in one record (walkers): keep both
      rec.set(key, m[4]);
    }
  }
  return { header, points };
}

const A = read(files[0]), B = read(files[1]);
let differs = false, shown = 0, more = 0;
if (A.points.length !== B.points.length) {
  differs = true;
  console.log(`different lengths: ${A.points.length} points against ${B.points.length}`);
}
const n = Math.min(A.points.length, B.points.length);
const fallbackNote = new Set();
let tablesCompared = 0;
for (let i = 0; i < n; i++) {
  const pa = A.points[i], pb = B.points[i];
  for (const [name, t] of pa.tables) if (t.fallbacks) fallbackNote.add(`${name} (A ${t.fallbacks})`);
  for (const [name, t] of pb.tables) if (t.fallbacks) fallbackNote.add(`${name} (B ${t.fallbacks})`);
  const out = [];
  if (pa.label !== pb.label) out.push(`  point labels differ: "${pa.label}" against "${pb.label}"`);
  const names = [...new Set([...pa.tables.keys(), ...pb.tables.keys()])];
  for (const name of names) {
    tablesCompared++;
    const ta = pa.tables.get(name), tb = pb.tables.get(name);
    if (!ta || !tb) { out.push(`  ${name}: only in ${ta ? "A" : "B"}`); continue; }
    if (ta.hash === tb.hash) continue;
    out.push(`  ${name}: ${ta.count} records against ${tb.count}`);
    if (!ta.recs || !tb.recs) { out.push(`    (no record hashes in one file)`); continue; }
    const diffRecs = [];
    for (let r = 0; r < Math.max(ta.recs.length, tb.recs.length); r++) if (ta.recs[r] !== tb.recs[r]) diffRecs.push(r);
    out.push(`    records that differ: ${diffRecs.length}${diffRecs.length ? ` (first: ${diffRecs.slice(0, max).join(", ")})` : ""}`);
    if (ta.dump && tb.dump) {
      for (const r of diffRecs.slice(0, max)) {
        const da = ta.dump.get(r) || new Map(), db = tb.dump.get(r) || new Map();
        const keys = [...new Set([...da.keys(), ...db.keys()])].filter((k) => da.get(k) !== db.get(k));
        for (const k of keys.slice(0, 8)) out.push(`    [${r}] ${k}: ${da.has(k) ? da.get(k) : "(none)"} | ${db.has(k) ? db.get(k) : "(none)"}`);
        if (keys.length > 8) out.push(`    [${r}] ... ${keys.length - 8} more fields`);
      }
    } else if (diffRecs.length) {
      out.push(`    (fields: rerun both with --tableimage-dump ${name})`);
    }
  }
  if (out.length) {
    differs = true;
    if (shown === 0 || all) { console.log(`point ${i} (${pa.label}):`); console.log(out.join("\n")); shown++; }
    else more++;
  }
}
if (more) console.log(`${more} more points differ (--all lists them)`);
if (fallbackNote.size) console.log(`unresolved pointers (ptr? / str?): ${[...fallbackNote].slice(0, 20).join(", ")}${fallbackNote.size > 20 ? " ..." : ""}`);
if (!differs) console.log(`identical: ${n} points, ${tablesCompared} table images`);
process.exit(differs ? 1 : 0);
