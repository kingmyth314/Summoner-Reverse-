// After tools/editor-run.mjs --script tools/repro/editor-values.txt (or another scenario that saves without edits): do the saved scripts say what
// the packed ones say? (Round 17, 2026-12-25.) usage: node tools/editor-values.mjs OUTDIR --game DIR   (DIR: the folder with tables.vpp)
// For each NAME_script.tbl in OUTDIR: every number of $Position: and $Orientation: (0.01 and 0.000002 apart at most: the packed files have other
// digits), each $Name: record's +Monster, +Boss, +Miniboss, +Team:, +Level:, +Hidden, +Prop: lines, and the second Save against the first (.bak).
import { readFileSync, readdirSync, existsSync, openSync, readSync, closeSync } from "node:fs";
import { join } from "node:path";
import { readDirectory } from "./vpp.mjs";
const out = process.argv[2], g = process.argv.indexOf("--game"), game = g > 0 ? process.argv[g + 1] : process.env.SUMMONER_GAME;
if (!out || !game) { console.error("usage: node tools/editor-values.mjs OUTDIR --game DIR"); process.exit(2); }
const vpp = join(game, "tables.vpp"), dir = readDirectory(vpp).files;
const packed = (n) => { const f = dir.find((x) => x.name.toLowerCase() === n.toLowerCase()); if (!f) return null; const fd = openSync(vpp, "r"), b = Buffer.alloc(f.size); readSync(fd, b, 0, f.size, f.offset); closeSync(fd); return b.toString("latin1"); };
function parse(t) {
  const nav = new Map(), chars = new Map(); let cur = null, m;
  for (const l0 of t.replace(/;.*$/gm, "").split(/\r?\n/)) {
    const l = l0.trim();
    if ((m = /^\$Name:\s*"([^"]*)"/.exec(l))) cur = { name: m[1].toLowerCase(), nums: [], tags: [] };
    else if (cur && /^\$Position:/.test(l)) nav.set(cur.name, cur);
    else if (cur && /^\$Character:/.test(l)) { let k = cur.name; for (let i = 2; chars.has(k); i++) k = `${cur.name} (${i})`; chars.set(k, cur); }
    else if (cur && (m = /^\+(Monster|Boss|Miniboss|Team|Level|Hidden|Prop)\b:?\s*(.*)$/.exec(l))) cur.tags.push(`${m[1]} ${m[2]}`.trim());
    else if (/^\+Action|^#/.test(l)) cur = null;
    if (cur && (/^\$Position:/.test(l) || /^\[?\s*</.test(l))) cur.nums.push(...l.match(/-?\d+(?:\.\d+)?/g).map(Number));
  }
  return { nav, chars };
}
let bad = 0;
for (const f of readdirSync(out).filter((f) => /_script\.tbl$/i.test(f) && !f.includes("__"))) {
  const p = packed(f); if (!p) { console.log(`${f}: not packed`); continue; }
  const s = readFileSync(join(out, f), "latin1"), A = parse(p), B = parse(s), diffs = [];
  let far = 0, turn = 0;
  for (const [k, a] of A.nav) { const b = B.nav.get(k); if (!b || a.nums.length !== b.nums.length) { diffs.push(`navpoint ${k}: missing or other form`); continue; }
    a.nums.forEach((x, i) => { const d = Math.abs(x - b.nums[i]); if (i < 3) far = Math.max(far, d); else turn = Math.max(turn, d); }); }
  if (far > 0.0101 || turn > 0.0000021) diffs.push(`navpoints moved by up to ${far}, turned by up to ${turn}`);
  for (const [k, a] of A.chars) { const b = B.chars.get(k); if (!b) diffs.push(`${k}: missing`); else if (a.tags.slice().sort().join() !== b.tags.slice().sort().join()) diffs.push(`${k}: ${a.tags.join(", ") || "-"} -> ${b.tags.join(", ") || "-"}`); }
  const bak = join(out, f + ".bak"); if (existsSync(bak) && readFileSync(bak, "latin1") !== s) diffs.push("the second Save differs from the first");
  bad += diffs.length;
  console.log(`${f}: ${A.nav.size} navpoints (largest move ${far.toFixed(4)}), ${A.chars.size} characters: ${diffs.length ? `${diffs.length} DIFFERENCES` : "as packed"}`); for (const d of diffs.slice(0, 40)) console.log("  " + d);
}
process.exit(bad ? 1 : 0);
