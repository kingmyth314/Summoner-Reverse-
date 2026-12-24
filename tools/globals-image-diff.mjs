// Compare two globals images ([Debug] GlobalsImage, src/decomp/modern/globals_image.cpp) object by object, or two exes'
// constants (Rust port round 12, 2026-12-20; second form round 13, 2026-12-21, helper_b; src/rust/notes/table_image.md).
//
//   node tools/globals-image-diff.mjs A.bin B.bin --exe-a EXE_A --exe-b EXE_B [--max N] [--show NAME]
//   node tools/globals-image-diff.mjs --constants --exe-a EXE_A --exe-b EXE_B [--max N]
//
// The objects come from each exe (tools/exe-objects.mjs: symbol table, debug information, map): every data object of the
// game's and the engine's units (game/, vsdk/) and every Rust static under a C name. Objects are matched by name across the
// Rust port's renames (cpp_x, X_ol_cpp, "<unit>$x", a file static made extern), a file static by its unit too. The size is
// the debug information's (a Rust static's: its section's); an object compared with its Rust twin uses the C++ side's type.
//
// One form per word: a word the type says is a pointer (8 bytes, or 4 for a PTR32 field) is compared by what it points to
// (an object and offset, a function by its Sum.exe address, a string by its text, "heap", "dll", or its number when it points
// nowhere); every other word by its bytes. A number that differs but names the same place in both exes (an address kept in an
// int, a union's member) is not a difference; such words are counted and listed with --show. An address of the image that has
// no name is reported. A union counts as numbers (its live member is not known).
// Objects in --known (default: the run-to-run objects of table_image.md) are listed apart. Exit code 0: no other difference.
import { readFileSync } from "node:fs";
import { readExe } from "./exe-objects.mjs";

const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const valued = new Set(["--exe-a", "--exe-b", "--max", "--show", "--known"]);   // flags: --constants, --moved
const files = args.filter((a, i) => !a.startsWith("--") && !valued.has(args[i - 1]));
const constants = args.includes("--constants");
if (!opt("--exe-a") || !opt("--exe-b") || (constants ? files.length : files.length !== 2)) {
  console.error("usage: node tools/globals-image-diff.mjs A.bin B.bin --exe-a EXE --exe-b EXE [--max N] [--show NAME]   (or --constants --exe-a --exe-b)");
  process.exit(2);
}
const max = Number(opt("--max", 40)), show = opt("--show");
const known = new Set((opt("--known") || "gl_hwnd,gl_hdc,main_wnd,acm_dll,gl_active_texture_arb,gl_client_active_texture_arb,timer_qpc_base,timer_qpc_last,timer_tsc_ticks,ds_buffers,ds_stream_src_buffer,snd_streams,snd_acm_out_buf,joseph_model_buffer,flece_model_buffer,jekhar_model_buffer,rosalind_model_buffer,char_infos,packfile_entries,localize_non_level_buffer,os_main_thread,os_instance_mutex").split(","));

const ex = [readExe(opt("--exe-a")), readExe(opt("--exe-b"))];

// ---- the images ----------------------------------------------------------------------------------------------------------
function readImage(file, exe) {
  const b = readFileSync(file), points = [];
  if (b.toString("latin1", 0, 5) !== "GIMG2") throw new Error(`${file}: not a globals image of the second form (GIMG2)`);
  let p = 8, cur = null;
  while (p + 4 <= b.length) {
    const tag = b.readUInt32LE(p); p += 4;
    if (tag === 0x50) {
      const label = b.toString("latin1", p, p + 16).replace(/\0.*$/s, ""), base = b.readBigUInt64LE(p + 16), size = b.readUInt32LE(p + 24), n = b.readUInt32LE(p + 28);
      p += 32;
      const regions = [];
      for (let i = 0; i < n; i++, p += 24) regions.push([b.readBigUInt64LE(p), b.readBigUInt64LE(p + 8), b.readUInt32LE(p + 16)]);
      if (size !== exe.imageSize) throw new Error(`${file}: the image is ${size} bytes, ${exe.path} ${exe.imageSize}: another exe`);
      // the read-only sections from the exe file (an object one build keeps read-only and the other writable is compared too);
      // the writable ones are all in the image (a block it leaves out is zero)
      cur = { label, base, mem: Buffer.alloc(size), regions };
      readOnly(exe, cur.mem, base);
      points.push(cur);
    } else if (tag === 0x43) {
      const rva = b.readUInt32LE(p), len = b.readUInt32LE(p + 4);
      b.copy(cur.mem, rva, p + 8, p + 8 + len);
      p += 8 + len;
    } else if (tag === 0x45) cur = null;
    else throw new Error(`${file}: bad record at ${p - 4}`);
  }
  return points;
}
// The read-only sections as loaded at BASE: the file's bytes with the base relocations applied (the exe loads where the
// system puts it; the file's addresses are for its preferred base).
function readOnly(exe, mem, base) {
  const ro = exe.sections.filter((s) => !/^\.debug/.test(s.name) && !(s.ch & 0x80000000));
  for (const s of ro) exe.file.copy(mem, s.rva, s.raw, s.raw + Math.min(s.rawSize, s.vsize || s.rawSize));
  const delta = base - BigInt(exe.base), rel = exe.sections.find((s) => s.name === ".reloc");
  if (!delta || !rel) return;
  const b = exe.file;
  for (let p = rel.raw; p + 8 <= rel.raw + rel.vsize;) {
    const page = b.readUInt32LE(p), size = b.readUInt32LE(p + 4);
    if (size < 8) break;
    for (let q = p + 8; q + 2 <= p + size; q += 2) {
      const e = b.readUInt16LE(q), at = page + (e & 0xfff);
      if (e >> 12 === 10 && ro.some((s) => at >= s.rva && at < s.rva + s.vsize)) mem.writeBigUInt64LE((mem.readBigUInt64LE(at) + delta) & 0xffffffffffffffffn, at);
    }
    p += size;
  }
}
// The constants: the exe file's own bytes, at its preferred base, no memory outside it.
function constImage(exe) {
  const mem = Buffer.alloc(exe.imageSize);
  for (const s of exe.sections) if (!/^\.debug/.test(s.name)) exe.file.copy(mem, s.rva, s.raw, s.raw + Math.min(s.rawSize, s.vsize || s.rawSize));
  return [{ label: "constants", base: BigInt(exe.base), mem, regions: [] }];
}
const imgs = constants ? ex.map(constImage) : files.map((f, i) => readImage(f, ex[i]));

// ---- the objects, matched --------------------------------------------------------------------------------------------------
// Not compared: the pieces of a global clang split (x.0), and the virtual tables and type information (_ZTV, _ZTI, _ZTS: the
// compiler's; the glue's virtual tables are round 15's).
const ours = (o) => !/\.\d+$|^_ZT[VIS]/.test(o.sym) && ( /^(game|vsdk)_/.test(o.unit || "") || (o.unit === "rust" && !/^_R|^\.|^__|^anon|^alloc_|^str(\.|$)/.test(o.sym)) || /\$/.test(o.sym));
const keyOf = (o) => { const u = /^([a-z]+_[A-Za-z0-9_]+)\$/.exec(o.sym); return u ? `${u[1]}$${o.name}` : o.local ? `${o.unit}$${o.name}` : o.name; };
function pick(exe) {
  const m = new Map();
  // the images: every object (a read-only one from the exe file); --constants: the read-only ones
  for (const o of exe.objects) if (ours(o) && (!constants || !o.writable) && o.size > 0) { const k = keyOf(o); if (!m.has(k)) m.set(k, o); }
  return m;
}
const [MA, MB] = ex.map(pick);
const pairs = [], onlyA = [], onlyB = [];
const loose = (m) => { const c = new Map(); for (const [k, o] of m) c.set(o.name, (c.get(o.name) || 0) + 1); return c; };
const ca = loose(MA), cb = loose(MB), usedB = new Set();
for (const [k, a] of MA) {
  let b = MB.get(k);
  if (!b && ca.get(a.name) === 1 && cb.get(a.name) === 1) b = [...MB.values()].find((x) => x.name === a.name);   // a file static made extern
  if (b && !usedB.has(b)) { pairs.push([a, b]); usedB.add(b); } else onlyA.push(a);
}
for (const b of MB.values()) if (!usedB.has(b)) onlyB.push(b);
// The objects one exe takes from Rust and the other from C++ (the data that moved): listed with --moved.
const moved = pairs.filter(([a, b]) => (a.unit === "rust") !== (b.unit === "rust"));
console.log(`${moved.length} objects are C++ in one exe and Rust in the other${args.includes("--moved") ? ":\n  " + moved.map(([a, b]) => `${a.unit}:${a.sym} | ${b.unit}:${b.sym}`).join("\n  ") : " (--moved lists them)"}`);

// ---- a word ------------------------------------------------------------------------------------------------------------
// wide false: a 32-bit half. The heaps of this process lie below 4 GB (Observed 2026-12-20), so a half can hold a heap address
// (the model buffers', the effect pools' 32-bit pointers); one below 16 MB is taken for a number.
function token(exe, pt, v, wide) {
  if (v === 0n) return "0";
  const lo = pt.base, hi = pt.base + BigInt(exe.imageSize);
  if (v >= lo && v < hi) return exe.nameOf(Number(v - lo)) || `unnamed:${exe === ex[0] ? "A" : "B"}+${(v - lo).toString(16)}`;
  if (v < (wide ? 0x100000n : 0x1000000n)) return null;
  const R = pt.regions;   // in address order (VirtualQuery's walk)
  let i0 = 0, i1 = R.length;
  while (i0 < i1) { const m = (i0 + i1) >> 1; if (R[m][0] <= v) i0 = m + 1; else i1 = m; }
  if (!i0 || v >= R[i0 - 1][1]) return null;
  const k = R[i0 - 1][2];
  return k === 2 ? (v >= 0x100000000n ? "dll" : null) : wide ? "heap" : "heap32";
}
// Two tokens name the same place: equal, or two functions with the same name or the same Sum.exe address.
const same = (x, y) => {
  if (x === y) return true;
  if (!x || !y || !x.startsWith("fn:") || !y.startsWith("fn:")) return false;
  const [nx, sx] = x.split("@"), [ny, sy] = y.split("@");
  return (nx === ny && nx !== "fn:?") || (!!sx && sx === sy);
};
const sameTok = (x, y) => same(x, y);
const rd = (m, o, w) => (w === 8 ? m.readBigUInt64LE(o) : BigInt(m.readUInt32LE(o)));
let totalDiff = 0;
for (let pi = 0; pi < Math.min(imgs[0].length, imgs[1].length); pi++) {
  const pa = imgs[0][pi], pb = imgs[1][pi];
  const differ = [], knownDiffer = [], sizes = [], unnamed = new Map(), narrowed = [];
  let identical = 0, named = 0, namedObjs = 0, heap = 0, heap32 = 0;
  for (const [a, b] of pairs) {
    // narrowed in one build only: the two hold other forms of the value (narrowed in both: the same form, compared)
    if (a.narrow !== b.narrow) { narrowed.push(`${a.name}${a.narrow ? " (A)" : " (B)"}`); continue; }
    const size = a.exact && b.exact ? Math.min(a.size, b.size) : a.exact ? Math.min(a.size, b.room) : b.exact ? Math.min(b.size, a.room) : Math.min(a.size, b.size);
    // A Rust static is a whole number of its alignment (an align(16) array of 1,000 bytes takes 1,008): that is not another size.
    const padded = (x, y) => y.unit === "rust" && y.size > x.size && y.size - x.size < 16 && y.size % 16 === 0;
    if (a.exact && b.exact && a.size !== b.size && !padded(a, b) && !padded(b, a)) sizes.push(`${a.name} (${a.size} | ${b.size})`);
    else if ((a.exact && !b.exact && a.size > b.room) || (b.exact && !a.exact && b.size > a.room)) sizes.push(`${a.name} (${a.size}${a.exact ? "" : "?"} | ${b.size}${b.exact ? "" : "?"})`);
    const ptrs = new Map(a.ptrs || b.ptrs || []);
    const shown = show && (show === a.name || show === "all");
    const bad = [];
    let nNamed = 0;
    // two halves, each its bytes or a 32-bit address (of the image, or of the heap in both)
    function halvesSame(ra, rb) {
      return [0, 4].every((h) => {
        const x = rd(pa.mem, ra + h, 4), y = rd(pb.mem, rb + h, 4);
        if (x === y) return true;
        const tx = token(ex[0], pa, x, false), ty = token(ex[1], pb, y, false);
        if (tx === "heap32" && ty === "heap32") heap32++;
        return tx !== null && sameTok(tx, ty) && !tx.startsWith("unnamed:");
      });
    }
    const note = (t) => { if (t && t.startsWith("unnamed:") && !known.has(a.name)) unnamed.set(`${a.name}`, t); };
    for (let off = 0; off < size;) {
      const w = ptrs.get(off);
      if (w && off + w <= size) {
        const va = rd(pa.mem, a.rva + off, w), vb = rd(pb.mem, b.rva + off, w);
        const ta = token(ex[0], pa, va, w === 8), tb = token(ex[1], pb, vb, w === 8);
        if (ta === "heap" && tb === "heap") heap++;
        // A pointer field that holds two 32-bit addresses (a relocated file record laid out for 32 bits) is read as its halves.
        const halves = w === 8 && ta === null && tb === null && va !== vb && halvesSame(a.rva + off, b.rva + off);
        if (halves) { nNamed++; off += w; continue; }
        // Equal values below 1 MB are numbers (a handle, such as gl_hglrc's 0x10000), also when one exe happens to be loaded there (2026-12-24).
        const small = va === vb && va < 0x100000n;
        if (!small) { note(ta); note(tb); }
        if (!small && !(ta === null && tb === null ? va === vb : same(ta, tb)) || (!small && ta && ta.startsWith("unnamed:"))) bad.push(`+${off} ${ta ?? va.toString(16)} | ${tb ?? vb.toString(16)}`);
        else if (shown) console.log(`  ${a.name}+${off} pointer ${ta ?? va.toString(16)}`);
        off += w;
        continue;
      }
      // numbers up to the next pointer (or a word's end): equal bytes, or each word names the same place
      let end = off + 1;
      while (end < size && !ptrs.has(end) && (end - off < 8)) end++;
      if (pa.mem.compare(pb.mem, b.rva + off, b.rva + end, a.rva + off, a.rva + end) !== 0) {
        let same = false;
        if (end - off === 8) {
          const va = rd(pa.mem, a.rva + off, 8), vb = rd(pb.mem, b.rva + off, 8);
          const ta = token(ex[0], pa, va, true), tb = token(ex[1], pb, vb, true);
          same = ta !== null && sameTok(ta, tb) && !ta.startsWith("unnamed:");
          if (!same) same = halvesSame(a.rva + off, b.rva + off);   // a PTR32 the type does not say
          if (same) { nNamed++; if (shown) console.log(`  ${a.name}+${off} number naming ${ta ?? "(halves)"}`); }
        }
        if (!same) bad.push(`+${off} ${pa.mem.toString("hex", a.rva + off, a.rva + end)} | ${pb.mem.toString("hex", b.rva + off, b.rva + end)}`);
      }
      off = end;
    }
    if (nNamed) { named += nNamed; namedObjs++; }
    if (!bad.length) { identical++; continue; }
    const line = `${a.name}${a.unit !== b.unit ? ` (${a.unit} | ${b.unit})` : ""}: ${bad.length} words, ${bad.slice(0, 3).join("; ")}`;
    (known.has(a.name) ? knownDiffer : differ).push(line);
  }
  totalDiff += differ.length + sizes.length + unnamed.size + (pi === 0 ? onlyA.length : 0);   // only in B: what the Rust build adds (listed)
  console.log(`point ${pi} (${pa.label} | ${pb.label}): ${pairs.length} objects in both, ${identical} identical, ${differ.length} differ, ${knownDiffer.length} known run-to-run, ${sizes.length} other size; ${onlyA.length} only in A, ${onlyB.length} only in B`);
  console.log(`  ${named} number words in ${namedObjs} objects name the same place in both (${heap32} of their halves a heap address in both); ${heap} pointer words point into the heap in both`);
  const list = (t, l) => { if (l.length) console.log(`  ${t}:\n    ${l.slice(0, max).join("\n    ")}${l.length > max ? `\n    ... (${l.length - max} more)` : ""}`); };
  list("narrowed by the compiler (not compared)", narrowed);
  list("differ", differ); list("known run-to-run", knownDiffer); list("other size", sizes);
  list("addresses without a name", [...unnamed].map(([n, t]) => `${n}: ${t}`));
  if (pi === 0) { list("only in A", onlyA.map((o) => `${o.unit}:${o.sym}`)); list("only in B", onlyB.map((o) => `${o.unit}:${o.sym}`)); }
}
if (imgs[0].length !== imgs[1].length) { console.log(`different number of points: ${imgs[0].length} | ${imgs[1].length}`); totalDiff++; }
console.log(totalDiff ? "different" : "identical");
process.exit(totalDiff ? 1 : 0);
