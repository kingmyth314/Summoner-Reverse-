// Compare two picture hash traces ([Debug] PixTrace=N, src/decomp/modern/pix_trace.cpp; round 11, 2026-12-19) and name the
// first frame whose picture differs and the cells of the 16 x 9 grid in which it does.
//
// usage: node tools/pix-trace-diff.mjs A.txt B.txt [--all] [--common]
//   --all     every differing frame with its cells (default: the first, and the count)
//   --common  compare only the frames both traces have (default: other frames are a difference)
// Cells are column,row from the top left (0,0 to 15,8); the pixel area of each is printed, at the window's size.
//        node tools/pix-trace-diff.mjs A.bmp B.bmp     the pixels in which two saved pictures differ (repro-run --pixref)
// Two traces without a picture are never "identical". Exit code: 0 identical, 1 different, 2 usage or not comparable
// (another renderer, window size or grid).
import { readFileSync } from "node:fs";

const args = process.argv.slice(2), files = args.filter((a) => !a.startsWith("--"));
const all = args.includes("--all"), common = args.includes("--common");
const stop = (m) => { console.error(m); process.exit(2); };
if (files.length !== 2) stop("usage: node tools/pix-trace-diff.mjs A.txt B.txt [--all] [--common]");

if (files.every((f) => /\.bmp$/i.test(f))) {
  const pic = (f) => {
    const b = readFileSync(f), off = b.readUInt32LE(10), w = b.readInt32LE(18), hh = b.readInt32LE(22), bytes = b.readUInt16LE(28) / 8;
    const h = Math.abs(hh), stride = (w * bytes + 3) & ~3;
    return { w, h, at: (x, y) => { const p = off + (hh > 0 ? h - 1 - y : y) * stride + x * bytes; return (b[p + 2] << 16) | (b[p + 1] << 8) | b[p]; } };
  };
  const P = pic(files[0]), Q = pic(files[1]), rgb = (v) => `${v >> 16},${(v >> 8) & 255},${v & 255}`;
  if (P.w !== Q.w || P.h !== Q.h) stop("not comparable: other sizes");
  let n = 0;
  for (let y = 0; y < P.h; y++) for (let x = 0; x < P.w; x++) {
    const a = P.at(x, y), b = Q.at(x, y);
    if (a !== b && n++ < 12) console.log(`  pixel ${x},${y}: ${rgb(a)} against ${rgb(b)}`);
  }
  console.log(n ? `different: ${n} pixels` : "identical");
  process.exit(n ? 1 : 0);
}

function load(file) {
  let text;
  try { text = readFileSync(file, "utf8"); } catch (e) { stop(`cannot read ${file}: ${e.message}`); }
  const lines = text.split(/\r?\n/);
  const head = /^# pixtrace 1 every (\d+) grid (\d+)x(\d+) renderer (\w+)/.exec(lines[0]);
  if (!head) stop(`${file}: not a pixtrace`);
  const t = { cols: +head[2], rows: +head[3], renderer: head[4], frames: new Map() };
  let epoch = 0;
  for (const l of lines) {
    if (l.startsWith("E ")) epoch = Number(l.slice(2));
    const m = /^P (\d+) (\d+)x(\d+) h ([0-9a-f]{16}) (.*)$/.exec(l);
    if (!m) continue;
    const cells = m[5].split(" ");
    if (cells.length !== t.cols * t.rows) continue;      // cut off: the run was stopped while writing
    t.frames.set(`epoch ${epoch} frame ${m[1]}`, { w: +m[2], h: +m[3], hash: m[4], cells });
  }
  return t;
}

const A = load(files[0]), B = load(files[1]);
if (A.renderer !== B.renderer) stop(`not comparable: renderer ${A.renderer} against ${B.renderer}`);
if (A.cols !== B.cols || A.rows !== B.rows) stop("not comparable: other grids");
const shared = [...A.frames.keys()].filter((k) => B.frames.has(k));
const onlyA = A.frames.size - shared.length, onlyB = B.frames.size - shared.length;
let differing = 0;
for (const k of shared) {
  const a = A.frames.get(k), b = B.frames.get(k);
  if (a.w !== b.w || a.h !== b.h) stop(`not comparable: ${k}: window ${a.w}x${a.h} against ${b.w}x${b.h}`);
  if (a.hash === b.hash) continue;
  if (differing++ && !all) continue;
  const cells = a.cells.map((c, i) => (c === b.cells[i] ? null : [i % A.cols, Math.floor(i / A.cols)])).filter(Boolean);
  console.log(`${differing === 1 ? "first difference" : "differs"}: ${k}: ${cells.length} of ${a.cells.length} cells`);
  for (const [c, r] of cells.slice(0, all ? 144 : 12)) {
    const x0 = Math.floor((a.w * c) / A.cols), x1 = Math.floor((a.w * (c + 1)) / A.cols) - 1;
    const y0 = Math.ceil((a.h * r) / A.rows), y1 = Math.ceil((a.h * (r + 1)) / A.rows) - 1;
    console.log(`  cell ${c},${r}: pixels x ${x0}-${x1}, y ${y0}-${y1}`);
  }
  if (!all && cells.length > 12) console.log(`  ... and ${cells.length - 12} more`);
}
if (differing) console.log(`different: ${differing} of ${shared.length} pictures`);
if (onlyA || onlyB) console.log(`pictures only in A: ${onlyA}, only in B: ${onlyB}${common ? " (ignored: --common)" : ""}`);
if (!shared.length) { console.log("different: no picture in common"); process.exit(1); }
if (!differing && (common || (!onlyA && !onlyB))) { console.log(`identical: ${shared.length} pictures`); process.exit(0); }
if (!differing) console.log("different: the shared pictures are identical, but one trace has others");
process.exit(1);
