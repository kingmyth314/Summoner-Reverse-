// data-check.mjs: the object-file check of the data move (round 13, 2026-12-21; src/rust/notes/data-move.md). For every data object
// that a build takes from Rust it compares the C++ definition (the reference objects of `link-build --data-ref`, every group off) with
// the Rust one (the static library the build linked), without running anything:
//   size        the C++ type's size from the debug information; also the C++ object's own section, and the Rust object's own section
//   alignment   of the two sections
//   kind        constant (.rdata) or variable
//   bytes       every byte that is not a pointer the linker fills in
//   pointers    at the same offsets, and to the same thing: a name (a static's new name counts as its old one) with the same offset, or a
//               string literal with the same text, compared whole
//   the C++ of the build: the unit's object no longer defines it and, where the reference code uses it, refers to the Rust name
// What cannot be compared is listed as NOT COMPARED, never passed. Exit code 0 only with no difference and nothing not compared (objects
// whose start value start-up code computes are listed apart: their size, alignment and kind are checked, their value is the globals image's).
//
// usage: node tools/data-check.mjs --build DIR [--ref DIR] [--units RE] [--allow-uncompared] [--verbose]
//        node tools/data-check.mjs --cpp OBJ --rust LIB.a|OBJ [--only RE]
//   --build: a finished `link-build --rust|--rust-check|--retire ... --data LIST` folder: defines.txt says which groups are on, objs.rsp
//            names its objects and its library. The objects to check come from src/rust/pathfinding/src/data/manifest.tsv.
//   --groups LIST --lib LIB.a|OBJ: the same without a build (no check of the build's C++), e.g. for a Rust object compiled alone.
//   --cpp / --rust: one C++ object against a library, matching names of external objects (the journal pilot).
import { readFileSync, existsSync } from "node:fs";
import { basename, join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { readCoff, readDwarf, makeTyper } from "./data-obj.mjs";
import { normalName } from "./exe-objects.mjs";
// Names are matched without the cpp_ rename of the Rust builds' reference copies (a function renamed cpp_f renames its statics,
// _ZZ5cpp_fvE1x for _ZZ1fvE1x): normalName, as tools/exe-objects.mjs.
const nn = (n) => normalName(n.replace(/^\.refptr\./, "").replace(/(?<=\w)\.\d+$/, ""));

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2), opt = (n) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : null; }, flag = (n) => args.includes(n);

// ---- reading ------------------------------------------------------------------------------------------------------------
// A library's (or object's) defined symbols: name -> { coff, s, sc }.
function readLibrary(path) {
  const b = readFileSync(path), names = new Map(), take = (buf) => {
    let c; try { c = readCoff(buf); } catch { return; }
    for (const s of c.syms) if (s && s.sec > 0 && !s.section && s.cls === 2) { if (!names.has(s.name)) names.set(s.name, { coff: c, s, sc: c.secs[s.sec] }); }
  };
  if (b.toString("latin1", 0, 8) !== "!<arch>\n") { take(b); return names; }
  for (let o = 8; o + 60 <= b.length;) {
    const size = Number(b.toString("latin1", o + 48, o + 58).trim()), nm = b.toString("latin1", o, o + 16).trim();
    if (nm !== "/" && nm !== "//" && b.readUInt16LE(o + 60) !== 0x5a4d && b.readUInt16LE(o + 60) === 0x8664 || (b.readUInt32LE(o + 60) === 0xffff0000 && size > 64)) take(b.subarray(o + 60, o + 60 + size));
    o += 60 + size + (size & 1);
  }
  return names;
}
const isLiteralName = (n) => /^(\.L|\.str|alloc_|anon\.|\.Lanon|\.Lalloc)/.test(n);
// What a relocation points to: { text } for an unnamed literal, else { name, off }.
function target(coff, r, add) {
  const s = r.sym;
  if (s.sec <= 0) return { name: s.name, off: add };
  const t = coff.secs[s.sec], at = (s.section ? 0 : s.val) + add;
  const named = t.syms.filter((x) => !x.section && !isLiteralName(x.name) && x.val <= at && !(x.cls === 3 && /^\./.test(x.name))).pop();
  const lit = s.section ? !named : isLiteralName(s.name);
  if (!lit) { const n = s.section ? named : s; return { name: n.name, off: at - n.val, code: t.code }; }
  if (!/^\.rdata/.test(t.name) || t.code) return { bad: `an unnamed place in ${t.name}` };
  // The literal: from the place to the end of its own section, or (several in one section) to the next symbol or its NUL.
  const from = t.raw + at, next = t.syms.find((x) => !x.section && x.val > at), end = next ? t.raw + next.val : t.raw + t.size;
  const nul = coff.b.indexOf(0, from); if (nul < 0 || nul >= end) return { bad: "an unnamed constant without a NUL" };
  const start = s.section ? at : s.val, rel = t.rels.some((x) => x.at >= start && x.at < end - t.raw); if (rel) return { bad: "an unnamed constant with pointers" };
  const own = !next && start === 0;
  return { text: coff.b.toString("latin1", from, own ? end : nul + 1), into: at - start };
}
function image(o, size) {   // { bytes, rels: Map(offset -> reloc) }; null when the section is shorter
  const at = o.s.val; if (at + size > o.sc.size) return null;
  const bytes = o.sc.bss ? Buffer.alloc(size) : Buffer.from(o.coff.b.subarray(o.sc.raw + at, o.sc.raw + at + size)), rels = new Map();
  for (const r of o.sc.rels) if (r.at >= at && r.at < at + size) rels.set(r.at - at, r);
  return { bytes, rels };
}
const roomOf = (o) => { const n = o.sc.syms.find((x) => !x.section && x.val > o.s.val); return (n ? n.val : o.sc.size) - o.s.val; };
const alone = (o) => o.sc.syms.filter((x) => !x.section).every((x) => x.val === o.s.val);

// ---- comparing one object -----------------------------------------------------------------------------------------------
// Returns { diffs: [...], un: [...] } (differences; what could not be compared).
export function compareObject(cpp, rust, cSize, { nameOf = (n) => n, startup = false, optimised = false } = {}) {
  const diffs = [], un = [];
  if (cSize == null) { un.push("no C++ size in the debug information"); return { diffs, un }; }
  const rSize = roomOf(rust);
  // Rust cannot give a type an alignment larger than its size's: a 24-byte array aligned to 16 is 32 bytes there. Its tail must be zero.
  let padded = false;
  // Over-aligned (2026-12-21, data_b's ls_wolongcaverns_ptrap_pos): LLVM raises a 16-byte global's alignment to 16 (a 12-byte vector3 padded
  // to 16 by Al8). A larger alignment that is a multiple of the C++ one is no difference: alignment is a minimum. Counted apart.
  let over = false;
  if (rSize !== cSize) { if (rSize > cSize && rSize === Math.ceil(cSize / rust.sc.align) * rust.sc.align && alone(rust)) padded = true; else diffs.push(`size: C++ ${cSize}, Rust ${rSize}`); }
  if (padded) { const t = image(rust, rSize); if (!t || t.bytes.subarray(cSize).some((x) => x) || [...t.rels.keys()].some((o) => o + 8 > cSize)) diffs.push(`size: C++ ${cSize}, Rust ${rSize}, and its tail is not zero`); }
  if (!optimised && alone(cpp) && cpp.sc.name.includes("$") && cpp.sc.size !== cSize) un.push(`the C++ object is ${cpp.sc.size} bytes, its type ${cSize}`);
  if (!alone(rust)) un.push("the Rust object shares its section: alignment not exact");
  if (!optimised) { if (alone(cpp) && cpp.sc.name.includes("$")) { if (rust.sc.align > cpp.sc.align && rust.sc.align % cpp.sc.align === 0) over = true; else if (cpp.sc.align !== rust.sc.align) diffs.push(`alignment: C++ ${cpp.sc.align}, Rust ${rust.sc.align}`); } else {
    const known = Math.min(cpp.sc.align, cpp.s.val ? cpp.s.val & -cpp.s.val : cpp.sc.align); if (rust.sc.align > known) diffs.push(`alignment: Rust ${rust.sc.align}, the C++ place allows ${known} at most`); else if (rust.sc.align < known) un.push(`alignment: Rust ${rust.sc.align}, C++ at most ${known} (its section holds other objects)`);
  } }
  const ro = (o) => /^\.rdata/.test(o.sc.name); if (ro(cpp) !== ro(rust)) diffs.push(`kind: C++ ${cpp.sc.name.replace(/\$.*/, "")}, Rust ${rust.sc.name.replace(/\$.*/, "")}`);
  if (startup) return { diffs, un, startup: true, padded, over };
  const n = Math.min(cSize, rSize), a = optimised ? { bytes: Buffer.alloc(n), rels: new Map() } : image(cpp, n), b = image(rust, n);
  if (!a || !b) { diffs.push("the object is longer than its section"); return { diffs, un }; }
  const at = [...new Set([...a.rels.keys(), ...b.rels.keys()])].sort((x, y) => x - y), skip = new Uint8Array(n);
  for (const o of at) {
    for (let i = o; i < Math.min(n, o + 8); i++) skip[i] = 1;
    const ra = a.rels.get(o), rb = b.rels.get(o);
    if (!ra || !rb) { diffs.push(`+${o}: a pointer only in the ${ra ? "C++" : "Rust"}`); continue; }
    if (ra.type !== 1 || rb.type !== 1) { un.push(`+${o}: a relocation that is not a 64-bit address`); continue; }
    const ta = target(cpp.coff, ra, Number(a.bytes.readBigInt64LE(o))), tb = target(rust.coff, rb, Number(b.bytes.readBigInt64LE(o)));
    if (ta.bad || tb.bad) { un.push(`+${o}: ${ta.bad ? "C++: " + ta.bad : "Rust: " + tb.bad}`); continue; }
    if ((ta.text !== undefined) !== (tb.text !== undefined)) { diffs.push(`+${o}: C++ points to ${ta.text !== undefined ? JSON.stringify(ta.text) : ta.name}, Rust to ${tb.text !== undefined ? JSON.stringify(tb.text) : tb.name}`); continue; }
    if (ta.text !== undefined) { if (ta.text !== tb.text) diffs.push(`+${o}: text: C++ ${JSON.stringify(ta.text)}, Rust ${JSON.stringify(tb.text)}`); continue; }
    if (nameOf(ta.name) !== tb.name || ta.off !== tb.off) diffs.push(`+${o}: C++ points to ${nameOf(ta.name)}+${ta.off}, Rust to ${tb.name}+${tb.off}`);
  }
  let bad = 0, first = -1; for (let i = 0; i < n; i++) if (!skip[i] && a.bytes[i] !== b.bytes[i]) { if (first < 0) first = i; bad++; }
  if (bad) { const w = first & ~3, h = (x) => x.bytes.subarray(w, Math.min(n, w + 4)).toString("hex"); diffs.push(`bytes: ${bad} differ, first at +${first} (C++ ${h(a)}, Rust ${h(b)})`); }
  return { diffs, un, padded, over };
}

// ---- main -----------------------------------------------------------------------------------------------------------------
function cppUnit(path) {
  const coff = readCoff(readFileSync(path)), dw = readDwarf(coff), { ty } = dw ? makeTyper(dw, path) : {}, syms = new Map(), parts = new Set();
  for (const s of coff.syms) if (s && s.sec > 0 && !s.section) { if (!syms.has(s.name)) syms.set(s.name, { coff, s, sc: coff.secs[s.sec] }); if (!syms.has(nn(s.name))) syms.set(nn(s.name), { coff, s, sc: coff.secs[s.sec], real: s.name.replace(/(?<=\w)\.\d+$/, "") }); const m = /^(.*\w)\.\d+$/.exec(s.name); if (m && !syms.has(m[1])) { syms.set(m[1], { coff, s, sc: coff.secs[s.sec] }); parts.add(m[1]); } }
  return { coff, syms, parts, sizeOf: (n) => { const v = dw && (dw.varOf(n) || (syms.get(n) && syms.get(n).real && dw.varOf(syms.get(n).real))); try { return v ? ty(v.type).size : null; } catch { return null; } } };
}
let checked = 0, overN = 0, padN = 0, same = 0, starts = 0, diffN = 0, unN = 0; const bytes = { n: 0 };
const say = (who, r) => {
  checked++; for (const d of r.diffs) console.log(`DIFFERENT     ${who}: ${d}`); for (const d of r.un) console.log(`NOT COMPARED  ${who}: ${d}`);
  if (r.diffs.length) diffN++; if (r.un.length) unN++; if (r.startup) starts++; if (r.padded) padN++; if (r.over) overN++;
  if (!r.diffs.length && !r.un.length) same++;
};
if (opt("--cpp")) {
  const u = cppUnit(opt("--cpp")), lib = readLibrary(opt("--rust")), only = opt("--only") ? new RegExp(opt("--only")) : /./;
  for (const [n, o] of u.syms) {
    if (o.sc.code || o.s.cls !== 2 || !/^\.(data|bss|rdata)/.test(o.sc.name) || /^(\.|_ZT|_ZGV|__imp)/.test(n) || !only.test(n)) continue;
    const r = lib.get(n); if (!r) { say(n, { diffs: [], un: ["not in the Rust library"] }); continue; }
    const size = u.sizeOf(n); say(n, compareObject(o, r, size)); bytes.n += size || 0;
  }
} else {
  const build = opt("--build"); if (!build && !(opt("--groups") && opt("--lib"))) { console.error("usage: node tools/data-check.mjs --build DIR [--ref DIR] [--units RE] | --cpp OBJ --rust LIB [--only RE]"); process.exit(2); }
  const ref = resolve(opt("--ref") || join(repo, "build", "link-exp-clang-x64-rust-dataref")), unitRe = opt("--units") ? new RegExp(opt("--units")) : null;
  const defs = build ? readFileSync(join(build, "defines.txt"), "latin1").split("|")[0].split(/\s+/) : opt("--groups").split(",").map((g) => "RUST_DATA_" + g.toUpperCase()), on = new Set(defs.map((d) => /^RUST_DATA_(\w+)_(AUTO|HAND)$/.exec(d)).filter(Boolean).map((m) => `${m[1].toLowerCase()}\t${m[2].toLowerCase()}`));
  if (/RUST_DATA/.test(readFileSync(join(ref, "defines.txt"), "latin1"))) { console.error("the reference has data groups on"); process.exit(2); }
  const files = build ? readFileSync(join(build, "objs.rsp"), "latin1").split(/\r?\n/).map((l) => l.replace(/"/g, "").trim()).filter(Boolean) : [], libPath = opt("--lib") || files.find((f) => /\.a$/i.test(f));
  if (!build) console.log("no --build: the build's own C++ objects are not checked");
  console.log(`library: ${libPath}; groups on: ${[...on].map((x) => x.replace("\t", "_")).join(", ") || "none"}`);
  const rows = readFileSync(join(repo, "src", "rust", "pathfinding", "src", "data", "manifest.tsv"), "utf8").split(/\r?\n/).slice(1).filter(Boolean).map((l) => l.split("\t")).filter((r) => on.has(`${r[1]}\t${r[2]}`) && (!unitRe || unitRe.test(r[0])));
  const lib = readLibrary(libPath), byUnit = new Map(); for (const r of rows) (byUnit.get(r[0]) || byUnit.set(r[0], []).get(r[0])).push(r);
  const known = new Set(rows.map((r) => r[4]));
  // A --retire build (2026-12-21, the all-data build): the retired modules' C++ bodies are gone, so the uses the reference code had are the
  // Rust's now (or gone with the body: 49 of 1,529 in the first all-data build had no Rust reference by name, e.g. characterinfo's party
  // buffers). There the rule is not applied; that the C++ no longer defines the object is still checked, and the link says the rest.
  const retired = defs.some((d) => /^RUST_\w+_RETIRED$/.test(d));
  for (const n of lib.keys()) if (/^(game|vsdk)_\w+\$/.test(n) && !known.has(n) && !unitRe) { console.log(`NOT COMPARED  ${n}: in the Rust library, not in the manifest of the groups that are on`); unN++; }
  for (const [unit, rs] of byUnit) {
    const u = cppUnit(join(ref, "obj", unit + ".obj")), exp = new Map(rs.map((r) => [nn(r[3]), r[4]])), nameOf = (n) => exp.get(nn(n)) ?? n;
    const now = files.find((f) => basename(f) === unit + ".obj"), after = now && existsSync(now) ? readCoff(readFileSync(now)) : null;
    const defined = new Set(after ? after.syms.filter((s) => s && s.sec > 0 && !s.section && !/^\.refptr\./.test(s.name)).flatMap((s) => [s.name.replace(/(?<=\w)\.\d+$/, ""), nn(s.name)]) : []);
    const movedSec = new Set(rs.flatMap((r) => [r[3], nn(r[3])])), ownSec = (n) => { const m = /^\.(data|rdata|bss)\$(.+)$/.exec(n); return !!m && movedSec.has(m[2]); };
    // A reference made from inside another moved object's own section (levelrender_fan_tables -> levelrender_fan3) is that object's pointer,
    // compared above; only code and the objects that stay count as "the reference code uses it" (2026-12-21, wave 2).
    // 2026-12-21 (data_a): a use inside the reference's static initialiser (_GLOBAL__sub_I_*, __cxx_global_var_init*) or exit destructor
    // (__dtor_*, dropped: startup.md section 4) is the start-up code that a hand object's start value or its unit's rs_startup_<unit>
    // replaces: it is not a use the build's C++ must keep.
    const initRanges = (s) => { const fs = s.syms.slice().sort((a, b) => a.val - b.val); return fs.flatMap((f, i) => /^(_GLOBAL__sub_I_|__cxx_global_var_init|__dtor_)/.test(f.name) ? [[f.val, i + 1 < fs.length ? fs[i + 1].val : s.size]] : []); };
    const usedIn = (c, ref) => new Set(c.secs.flatMap((s) => { if (!s || /^\.debug/.test(s.name) || (ref && ownSec(s.name))) return []; const rg = ref && s.code ? initRanges(s) : []; return s.rels.filter((r) => !rg.some(([a, e]) => r.at >= a && r.at < e)).flatMap((r) => [r.sym.name.replace(/^\.refptr\./, "").replace(/(?<=\w)\.\d+$/, ""), nn(r.sym.name)]); })), used = usedIn(u.coff, true), usedNow = after ? usedIn(after) : new Set();
    for (const [, , , sym, name, , , , remarks] of rs) {
      const who = `${unit} ${sym}`, o = u.syms.get(sym) || u.syms.get(nn(sym)), r = lib.get(name);
      if (!o) { say(who, { diffs: [], un: ["not in the reference object"] }); continue; }
      if (!r) { say(who, { diffs: [], un: [`${name} is not in the Rust library`] }); continue; }
      const size = u.sizeOf(sym), res = compareObject(o, r, size, { nameOf, startup: /(^|; )start-up/.test(remarks), optimised: /optimised/.test(remarks) }); bytes.n += size || 0;
      if (!after) { if (build) res.un.push("the build's own C++ object was not found"); }
      else { if (defined.has(sym) || defined.has(nn(sym)) || defined.has(name)) res.diffs.push("the build's C++ still defines it"); else if ((used.has(sym) || used.has(nn(sym))) && !usedNow.has(name) && !retired) res.diffs.push("the reference code uses it, the build's C++ does not refer to the Rust name"); }
      say(who, res);
    }
  }
}
console.log(`${checked} objects (${bytes.n} bytes): ${same} the same, ${diffN} different, ${unN} not (fully) compared; of all, ${starts} with a start-up value (size, alignment and kind only), ${padN} padded to their alignment in Rust, ${overN} with a larger alignment in Rust`);
process.exit(diffN || (unN && !flag("--allow-uncompared")) || !checked ? 1 : 0);
