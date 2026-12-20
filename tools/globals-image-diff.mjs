// Compare two globals images ([Debug] GlobalsImage, src/decomp/modern/globals_image.cpp; round 12, 2026-12-20,
// src/rust/notes/table_image.md): per point (winmain, init), each data object that differs, is only in one file, or
// has another size. Objects are matched by name (a name two units both use, a static, by unit and name), so data that
// moved to Rust (unit "rust" in a --rust exe, under its C name) is compared with its C++ original.
//
// usage: node tools/globals-image-diff.mjs A.globals.txt B.globals.txt [--max N] [--only-differ]
//   --max N: objects listed per point and kind (default 60). With D lines (GlobalsImageDump) in both files: the
//   offsets that differ, for the objects dumped.
// Exit code 0 identical, 1 different.
import { readFileSync } from "node:fs";

const args = process.argv.slice(2);
const files = args.filter((a, i) => !a.startsWith("--") && args[i - 1] !== "--max");
if (files.length !== 2) { console.error("usage: node tools/globals-image-diff.mjs A B [--max N]"); process.exit(2); }
const max = Number(args[args.indexOf("--max") + 1]) || 60;

function read(file) {
  const points = [];
  let p = null;
  for (const line of readFileSync(file, "latin1").split(/\r?\n/)) {
    if (line.startsWith("P ")) { p = { label: line.split(" ")[2], objs: [], dumps: new Map() }; points.push(p); continue; }
    if (!p) continue;
    if (line.startsWith("G ")) { const [, unit, name, size, hash, raw] = line.split(" "); p.objs.push({ unit, name, size: Number(size), hash, raw }); }
    else if (line.startsWith("D ")) {
      const m = /^D (\S+) (\d+) (\S+)(?: (\S+))?$/.exec(line);
      if (!m) continue;
      if (!p.dumps.has(m[1])) p.dumps.set(m[1], new Map());
      p.dumps.get(m[1]).set(Number(m[2]), { text: m[3], raw: m[4] });
    }
  }
  for (const pt of points) {
    const count = new Map();
    for (const o of pt.objs) count.set(o.name, (count.get(o.name) || 0) + 1);
    pt.byKey = new Map(pt.objs.map((o) => [count.get(o.name) > 1 ? `${o.unit}:${o.name}` : o.name, o]));
  }
  return points;
}

const A = read(files[0]), B = read(files[1]);
let differs = A.length !== B.length;
if (differs) console.log(`different number of points: ${A.length} against ${B.length}`);
for (let i = 0; i < Math.min(A.length, B.length); i++) {
  const pa = A[i], pb = B[i], diff = [], onlyA = [], onlyB = [], size = [];
  for (const [k, oa] of pa.byKey) {
    const ob = pb.byKey.get(k);
    if (!ob) { onlyA.push(`${oa.unit}:${oa.name}`); continue; }
    if (oa.size !== ob.size) size.push(`${k} (${oa.size} | ${ob.size})`);
    else if (oa.hash !== ob.hash && !(oa.raw && oa.raw === ob.raw)) diff.push(oa.unit === ob.unit ? `${oa.unit}:${oa.name}` : `${oa.name} (${oa.unit} | ${ob.unit})`);
  }
  for (const [k, ob] of pb.byKey) if (!pa.byKey.has(k)) onlyB.push(`${ob.unit}:${ob.name}`);
  const total = diff.length + onlyA.length + onlyB.length + size.length;
  console.log(`point ${i} (${pa.label}): ${pa.byKey.size} | ${pb.byKey.size} objects, ${diff.length} differ, ${size.length} other size, ${onlyA.length} only in A, ${onlyB.length} only in B`);
  if (!total) continue;
  differs = true;
  const list = (title, l) => { if (l.length) console.log(`  ${title}: ${l.slice(0, max).join(", ")}${l.length > max ? ` ... (${l.length - max} more)` : ""}`); };
  list("differ", diff); list("other size", size); list("only in A", onlyA); list("only in B", onlyB);
  for (const name of diff.map((d) => d.replace(/^[^:]*:/, "").replace(/ \(.*$/, ""))) {
    const da = pa.dumps.get(name), db = pb.dumps.get(name);
    if (!da || !db) continue;
    const same = (x, y) => x && y && (x.text === y.text || (x.raw !== undefined && x.raw === y.raw));
    const offs = [...new Set([...da.keys(), ...db.keys()])].sort((x, y) => x - y).filter((o) => !same(da.get(o), db.get(o)));
    if (!offs.length) console.log(`    ${name}: every word equal as text or as raw bytes (numbers that look like addresses)`);
    for (const o of offs.slice(0, 12)) console.log(`    ${name}+${o}: ${da.get(o)?.text} | ${db.get(o)?.text}`);
    if (offs.length > 12) console.log(`    ${name}: ${offs.length - 12} more words`);
  }
}
if (!differs) console.log("identical");
process.exit(differs ? 1 : 0);
