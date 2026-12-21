// data-to-rust.mjs: the game's data objects moved from C++ to Rust (round 12's data pilot, 2026-12-20; the C++ side and the
// unit groups, round 13, 2026-12-21; src/rust/notes/data-move.md). It reads the objects of a build whose data groups are all off:
// the symbols, the section bytes and relocations (start values, pointers) and the DWARF 4 debug information (types, source lines;
// tools/data-obj.mjs). For every data object it writes an `#[export_name]` Rust static with a `#[repr(C)]` type of the same size
// (a compile-time assert each), start value and alignment, and in the C++ source a guard: extern declarations under
// RUST_DATA_<GROUP>_AUTO, the untouched original lines otherwise (tools/data-source.mjs). Groups: tools/data-groups.mjs.
// An object it cannot move alone is guarded by RUST_DATA_<GROUP>_HAND and gets a placeholder `// BY HAND: <reasons>`:
//   start-up             its own start value is computed, or its constructor or destructor runs, at start-up (an initialiser that only
//                        takes its address does not count: "address used at start-up" is a remark, not a reason)
//   vtable               a relocation to a _ZTV (a C++ object with virtual functions)
//   static function      it holds the address of a function with internal linkage (the C++ must make it extern first)
//   by hand target       it points to an object that is itself by hand
//   optimised            clang split or shrank it (internal linkage only): its bytes are not its start value
//   pointer without relocation, pointer it cannot name, no debug info, C++ statement: <why> (the guard could not be written)
//
// usage: node tools/data-to-rust.mjs --survey  [--ref DIR] [--plain DIR] [--units RE] [--tsv FILE] [--rsdir DIR]
//        node tools/data-to-rust.mjs --write   [--ref DIR] [--plain DIR] [--units RE]
//        node tools/data-to-rust.mjs --unguard [--units RE]
//        node tools/data-to-rust.mjs OBJ [--only RE] [--except RE] [--out FILE.rs]
//   --ref: build folder of `link-build --config experimental --compiler clang --arch x64 --rust --data-ref` (the default folder is that
//          build's). It must be made from the sources as they are now; a file changed after its object stops the run.
//   --plain: a build without Rust (default build/link-exp-clang-x64): an object it does not have belongs to the glue or to a cpp_* copy
//          and is left alone.
//   --survey: counts per answer, --tsv one line per object, --rsdir each unit's Rust. --write: guards every chosen unit, and writes
//          src/rust/pathfinding/src/data/ (<group>/<unit>.rs, a hand_<unit>.rs skeleton where there is none, mod.rs, manifest.tsv).
//   --unguard: takes the guards out of the C++ again.
//   OBJ: one object's Rust, to look at.
import { readFileSync, writeFileSync, existsSync, mkdirSync, statSync } from "node:fs";
import { basename, join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { readCoff, readDwarf, makeTyper, ident } from "./data-obj.mjs";
import { CxxSource, unguard } from "./data-source.mjs";
import { GROUPS, groupOf, unitClass } from "./data-groups.mjs";
import { normalName } from "./exe-objects.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : null; };
const flag = (n) => args.includes(n);
const refDir = resolve(opt("--ref") || join(repo, "build", "link-exp-clang-x64-rust-dataref")), plainDir = resolve(opt("--plain") || join(repo, "build", "link-exp-clang-x64"));
const dataDir = join(repo, "src", "rust", "pathfinding", "src", "data");
const srcOf = (stem) => join(repo, "src", "decomp", stem.replace(/^(game|vsdk)_/, "$1/") + ".cpp");

// ---- the objects of a unit -----------------------------------------------------------------------------------------------
const SKIP = /^(\.|__imp|_ZGV|_ZTI|_ZTS|_ZTV|switch\.table|str(\.\d+)?$)/;   // the last two: clang's own
const bare = (n) => { const m = /^_ZL(\d+)/.exec(n); return m ? n.slice(m[0].length, m[0].length + Number(m[1])) : n; };   // _ZL3foo -> foo
const isRefCopy = (n) => /^_ZZ/.test(n) ? /\dcpp_|_cpp\d*cpp_|_cpp[EIS\d]/.test(n) : /^(_ZL?\d*)?cpp_/.test(n);
// The object a relocation points to: { kind: "data" | "func" | "string" | "undef", sym, off, sec }.
function resolveTarget(coff, r, add) {
  const s = r.sym;
  if (s.sec <= 0) return { kind: "undef", sym: s, off: add };
  const t = coff.secs[s.sec], at = (s.section ? 0 : s.val) + add;
  if (t.code) { const f = t.syms.filter((x) => !x.section && x.val <= at).pop(); return { kind: "func", sym: s.section ? f : s, off: s.section ? at - (f ? f.val : 0) : add, sec: t }; }
  const o = s.section || /^\.L/.test(s.name) ? t.syms.filter((x) => !x.section && x.val <= at && !/^\.(L|str|refptr)/.test(x.name)).pop() : /^\.str/.test(s.name) ? null : s;
  if (o) return { kind: "data", sym: o, off: at - o.val, sec: t };
  if (/^\.rdata/.test(t.name)) return { kind: "string", off: at, sec: t };
  return { kind: "unknown", sym: s, off: add, sec: t };
}
function unitObjects(path, only, except) {
  const coff = readCoff(readFileSync(path)), dw = readDwarf(coff), out = [], dyn = new Set();
  // What the start-up code and the exit destructors mention.
  for (const sc of coff.secs) if (sc && sc.code) for (const s of sc.syms) if (/^(_GLOBAL__sub_I_|__cxx_global_var_init|__cxx_global_array_dtor|__dtor_)/.test(s.name)) {
    const e = sc.syms.find((x) => x.val > s.val)?.val ?? sc.size;
    for (const r of sc.rels) if (r.at >= s.val && r.at < e && r.sym) { const t = resolveTarget(coff, r, coff.b.readInt32LE(sc.raw + r.at)); dyn.add(r.sym.name.replace(/^\.refptr\./, "")); if (t.sym) dyn.add(t.sym.name); }
  }
  const parts = new Map();
  for (const sc of coff.secs) {
    if (!sc || sc.code || !/^\.(data|bss|rdata)/.test(sc.name)) continue;
    for (const s of sc.syms) {
      if (s.section || SKIP.test(s.name) || (only && !only.test(s.name)) || (except && except.test(s.name))) continue;
      const next = sc.syms.find((x) => x.val > s.val), o = { name: s.name, s, sc, room: (next ? next.val : sc.size) - s.val, own: sc.name.includes("$") };
      const m = /^(_ZZ?L?.*[A-Za-z_]\w*)\.\d+$/.exec(s.name);   // clang split a static into parts: name.0, name.1
      if (m) { if (parts.has(m[1])) { parts.get(m[1]).parts.push(o); continue; } o.name = m[1]; o.parts = [o]; parts.set(m[1], o); }
      if ((sc.ch & 0x1000) && sc.sel !== 1 && s.cls === 2) o.comdat = true;
      out.push(o);
    }
  }
  return { coff, dw, dyn, objs: out };
}

// ---- values ----------------------------------------------------------------------------------------------------------
function makeValuer(coff, sec, unit, probs, used) {
  const relAt = new Map(sec.rels.map((r) => [r.at, r])), B = coff.b;
  const zero = (o, n) => { if (!sec.bss) for (let i = 0; i < n; i++) if (B[sec.raw + o + i]) return false; for (const r of sec.rels) if (r.at >= o && r.at < o + n) return false; return true; };
  const rd = (o, n, signed) => { const at = sec.raw + o; if (sec.bss) return 0n; return n === 8 ? (signed ? B.readBigInt64LE(at) : B.readBigUInt64LE(at)) : BigInt(signed ? B.readIntLE(at, n) : B.readUIntLE(at, n)); };
  const esc = (c) => c === 0x22 ? '\\"' : c === 0x5c ? "\\\\" : c >= 0x20 && c < 0x7f ? String.fromCharCode(c) : "\\x" + c.toString(16).padStart(2, "0");
  function ptr(o, kind) {
    const r = relAt.get(o);
    if (!r) { if (rd(o, 8) !== 0n) probs.add("pointer without relocation"); return kind === "fnptr" ? "None" : "core::ptr::null_mut()"; }
    used.add(o);
    const t = resolveTarget(coff, r, Number(B.readBigInt64LE(sec.raw + o)));
    if (r.type !== 1) probs.add("relocation of another type");   // IMAGE_REL_AMD64_ADDR64
    if (t.kind === "string") {
      const st = t.sec.raw + t.off, e = B.indexOf(0, st);
      if (e < 0 || e >= t.sec.raw + t.sec.size) { probs.add("pointer into .rdata that is not a literal"); return "core::ptr::null_mut()"; }
      // A literal with a NUL inside it, or a pointer into the middle of one, keeps what follows.
      if (t.off || (t.sec.name === ".rdata" && t.sec.ch & 0x1000 && e + 1 !== t.sec.raw + t.sec.size)) probs.add("literal with more than its text");
      return `c"${[...B.subarray(st, e)].map(esc).join("")}".as_ptr() as *mut core::ffi::c_void`;
    }
    if (t.kind === "unknown" || !t.sym) { probs.add("pointer it cannot name"); return "core::ptr::null_mut()"; }
    if (t.kind === "func" && t.sym.cls !== 2) { probs.add(`static function (${t.sym.name})`); return kind === "fnptr" ? "None" : "core::ptr::null_mut()"; }
    if (t.kind === "data" && t.sym.cls !== 2) unit.targets.push(t.sym.name);
    const name = t.kind === "data" && t.sym.cls !== 2 ? unit.exportOf(t.sym.name) : t.sym.name;
    if (/^_ZTV/.test(name)) probs.add("vtable");
    const id = "x_" + ident(name), isFn = kind === "fnptr" || t.kind === "func" || unit.externs.get(id)?.fn === true || (t.kind === "undef" && /^_Z(?!TV|L?\d+\w+$)/.test(name));
    unit.externs.set(id, { name, fn: isFn });
    if (kind === "fnptr") return t.off ? (probs.add("function pointer with offset"), "None") : `Some(${id})`;
    if (isFn) return t.off ? (probs.add("code address with offset"), "core::ptr::null_mut()") : `${id} as *mut core::ffi::c_void`;
    return t.off ? `(&raw const ${id} as *mut core::ffi::c_void).wrapping_byte_add(${t.off})` : `&raw const ${id} as *mut core::ffi::c_void`;
  }
  function val(t, o) {
    if (zero(o, t.size)) return "unsafe { core::mem::zeroed() }";
    switch (t.kind) {
      case "int": return `${rd(o, t.size, t.signed)}`;
      case "float": return t.size === 4 ? `f32::from_bits(0x${rd(o, 4).toString(16)})` : `f64::from_bits(0x${rd(o, 8).toString(16)})`;
      case "ptr": case "fnptr": return ptr(o, t.kind);
      case "pad": if (!zero(o, t.size)) probs.add("padding that is not zero"); return `[0; ${t.size}]`;
      case "array": {
        if (t.elem.kind === "int" && t.elem.size === 1 && !t.elem.signed) { let s = ""; for (let i = 0; i < t.n; i++) { const c = B[sec.raw + o + i]; s += c === 0 ? "\\0" : esc(c); } return `*b"${s}"`; }
        const parts = []; for (let i = 0; i < t.n; i++) parts.push(val(t.elem, o + i * t.elem.size));
        return `[${parts.join(", ")}]`;
      }
      case "struct": {
        if (t.rec.opaque) { const b = []; for (let i = 0; i < t.size; i++) b.push(sec.bss ? 0 : B[sec.raw + o + i]); return `${t.rec.name}([${b.join(", ")}])`; }
        if (t.rec.union) { probs.add("union"); return "unsafe { core::mem::zeroed() }"; }
        return `${t.rec.name} { ${t.rec.fields.map((f) => `${f.name}: ${val(f.t, o + f.off)}`).join(", ")} }`;
      }
      default: probs.add(t.prob || "unknown type"); return "unsafe { core::mem::zeroed() }";
    }
  }
  return val;
}

// ---- one unit ----------------------------------------------------------------------------------------------------------
// hasLife: the class (or an array of it) has a constructor or destructor of its own, so start-up code can be its own.
function hasLife(dw, off) {
  let d = dw.dies.get(off);
  while (d && [0x26, 0x35, 0x16, 0x01].includes(d.tag)) d = d.a[0x49] !== undefined ? dw.dies.get(d.a[0x49]) : null;
  const life = (c, depth) => !!c && [0x13, 0x02].includes(c.tag) && (!!c.a[0x3c] || c.kids.some((k) => (k.tag === 0x2e && k.a[0x03] && (k.a[0x03] === c.a[0x03] || k.a[0x03].startsWith("~")))
    || (depth < 6 && (k.tag === 0x0d || k.tag === 0x1c) && k.a[0x49] !== undefined && !k.a[0x3c] && (() => { let t = dw.dies.get(k.a[0x49]); while (t && [0x26, 0x35, 0x16, 0x01].includes(t.tag)) t = t.a[0x49] !== undefined ? dw.dies.get(t.a[0x49]) : null; return life(t, depth + 1); })())));
  return life(d, 0);
}
export function generate(path, { only, except, plain, source } = {}) {
  const stem = basename(path).replace(/\.obj$/i, ""), { coff, dw, dyn, objs } = unitObjects(path, only, except);
  if (!objs.length) return { stem, list: [], left: [], order: [] };
  if (!dw) throw new Error("no debug information in " + path);
  const { ty, order } = makeTyper(dw, path), byName = new Map(objs.map((o) => [o.name, o]));
  // A static's exported name is its symbol without the cpp_ rename of the Rust builds (normalName), so it stays when a module renames its function.
  const exportOf = (n) => { const o = byName.get(n); return o && o.s.cls === 2 ? n : `${stem}$${normalName(n)}`; };
  const raw = source ? source.text : null, un = raw !== null ? unguard(raw) : null, cxx = un ? new CxxSource(un.text) : null;
  const list = [], left = [];
  for (const o of objs) {
    const { name, s, sc } = o, probs = new Set(), notes = [];
    if (o.comdat) { left.push([name, "a header's (comdat)"]); continue; }
    // A cpp_* copy's static is left: the Rust has its own. (One moved before its function was renamed keeps its guard: its exported
    // name is the normalised one, below, and data-check matches it through the rename.)
    if (isRefCopy(name)) { left.push([name, "of a cpp_* reference copy"]); continue; }
    if (/^__const\./.test(name)) { left.push([name, "the compiler's copy of a local's start value"]); continue; }
    const v = dw.varOf(name), unit = { externs: new Map(), targets: [], exportOf };
    const e = { name, exp: exportOf(name), static: s.cls !== 2, ro: /^\.rdata/.test(sc.name), sec: sc.name.replace(/\$.*/, ""), size: o.room, align: o.own ? sc.align : 0, probs, notes, targets: unit.targets, externs: unit.externs, st: null };
    // A constant only the Rust builds have is a table of the glue (addresses for the Rust side); one the plain build folded away is data.
    // The debug information's line is of the text the reference object was compiled from: the current (guarded) text when the object is
    // newer than the source, else the text without guards (a reference older than the guards, --stale).
    const vline = cxx && v && v.line && (source.fresh ? un.lineOf(v.line) : v.line);
    if (plain && !plain.has(bare(name)) && e.ro && vline && cxx.rustOnly(cxx.starts[vline - 1])) { left.push([name, "a table of the glue"]); continue; }
    if (plain && !plain.has(bare(name))) notes.push("not in the plain build");
    list.push(e);
    if (!v) { probs.add("no debug info"); continue; }
    const t = ty(v.type); e.t = t; e.type = v.type;
    // The C++ statement.
    if (cxx) {
      const nm = /^_ZZ/.test(name) ? v.die.a[0x03] : v.die.a[0x03] || (dw.dies.get(v.die.a[0x47]) || { a: {} }).a[0x03], line = un.lineOf(v.line);
      e.short = nm;
      // The line is the source's at the reference build: of the text without guards, or (built after the guards) of the guarded text.
      let st = "no line"; for (const l of [vline]) if (l) { st = cxx.statement(l, nm); if (typeof st !== "string") { e.line = l; break; } }
      if (typeof st === "string") probs.add(`C++ statement: ${st}`);
      else { e.st = st; e.decl = st.decls.find((d) => d.name === nm); if (!e.decl) probs.add("C++ statement: its declarator was not found"); }
    }
    const init = e.decl ? e.decl.init : "", plainInit = /^(=\s*)?[\s{}0,.f]*$|^=\s*(NULL|false|nullptr|\{\s*NULL[\s,NULL]*\})$/.test(init);
    if (dyn.has(name) || dyn.has(s.name)) {
      const own = hasLife(dw, v.type) || (cxx ? !plainInit && (sc.bss || t.kind === "array" || t.kind === "struct") : true);
      if (own) probs.add("start-up"); else notes.push("address used at start-up");
    }
    if (t.prob) probs.add(t.prob);
    const partsZero = o.parts && o.parts.every((x) => x.sc.bss);
    if (o.parts || (e.static && o.own && sc.size !== t.size)) {
      e.size = t.size; e.align = Math.max(t.align, t.kind === "array" && t.size >= 16 ? 16 : 1);
      if (!((partsZero || sc.bss) && cxx && e.decl && plainInit && !hasLife(dw, v.type))) probs.add("optimised"); else notes.push("optimised by clang, zero in the source");
      e.val = "unsafe { core::mem::zeroed() }"; continue;
    }
    const used = new Set();
    e.val = makeValuer(coff, sc, unit, probs, used)(t, s.val);
    if (sc.rels.some((r) => r.at >= s.val && r.at < s.val + t.size && !used.has(r.at))) probs.add("relocation outside a pointer field");
    if (t.size > o.room) probs.add("type larger than its room"); else if (o.own && t.size !== o.room) probs.add(`type of ${t.size} bytes, object of ${o.room}`);
    e.size = t.size;
    if (!e.align) e.align = Math.max(t.align, t.kind === "array" && t.size >= 16 ? 16 : 1);
  }
  // An object pointing to a static of its unit needs that static in Rust under the same switch; a statement is moved whole.
  for (let again = true; again;) {
    again = false; const hand = new Set(list.filter((e) => e.probs.size).map((e) => e.name)), have = new Set(list.map((e) => e.name)), handSt = new Set(list.filter((e) => e.probs.size && e.st).map((e) => e.st.start));
    for (const e of list) if (!e.probs.size) {
      const t = e.targets.find((x) => !have.has(x)), h = e.targets.find((x) => hand.has(x));
      if (t) e.probs.add(`pointer to a static that stays (${t})`); else if (h) e.probs.add(`by hand target (${h})`); else if (e.st && handSt.has(e.st.start)) e.probs.add("shares its statement with one by hand");
      if (e.probs.size) again = true;
    }
  }
  return { stem, list, left, order, dw, cxx, un };
}

// ---- the Rust text -------------------------------------------------------------------------------------------------------
const oneObject = (e) => {
  if (!e.t || !e.val) return `// ${e.name}: ${e.size} bytes, align ${e.align}`;
  const wrap = e.align > e.t.align ? `Al${e.align}` : e.ro ? "S" : null;
  return `#[export_name = "${e.exp}"]\npub static${e.ro ? "" : " mut"} ${ident(e.exp.replace(/^.*\$/, ""))}: ${wrap ? `${wrap}<${e.t.rs}>` : e.t.rs} = ${wrap ? `${wrap}(${e.val})` : e.val};`;
};
function typesOf(list, order) {   // the structures the chosen objects use, in the typer's order
  const need = new Set(), add = (t) => { if (!t) return; if (t.elem) add(t.elem); if (t.rec && !need.has(t.rec)) { need.add(t.rec); if (!t.rec.opaque) t.rec.fields.forEach((f) => add(f.t)); } };
  list.forEach((e) => add(e.t)); return order.filter((r) => need.has(r)).map((r) => r.text);
}
export function rustText(u, kind) {
  const hand = kind === "hand", list = u.list.filter((e) => hand === e.probs.size > 0), ex = new Map(); if (!list.length) return null;
  for (const e of list) for (const [id, x] of e.externs) if (!ex.has(id) || x.fn) ex.set(id, x);
  const file = u.stem.replace(/^(game|vsdk)_/, "$1/") + ".cpp";
  return [
    hand ? `//! The data of ${file} that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first\n//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.`
      : `//! The data of ${file} (round 13, src/rust/notes/data-move.md). Generated by tools/data-to-rust.mjs: do not edit.`,
    `#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]`,
    `use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};`,
    ...(ex.size ? [`extern "C" {\n${[...ex].map(([id, x]) => x.fn ? `    #[link_name = "${x.name}"] fn ${id}();` : `    #[link_name = "${x.name}"] static ${id}: u8;`).join("\n")}\n}`] : []),
    ...typesOf(list, u.order),
    ...list.map((e) => (hand ? `// BY HAND: ${[...e.probs].join("; ")}\n` : "") + oneObject(e)), "",
  ].join("\n\n");
}

// ---- main ----------------------------------------------------------------------------------------------------------------
const unitRe = opt("--units") ? new RegExp(opt("--units")) : null;
function chosen() {
  const objs = readFileSync(join(refDir, "objs.rsp"), "latin1").split(/\r?\n/).map((l) => l.replace(/"/g, "").trim()).filter((p) => /\.obj$/i.test(p));
  return objs.filter((p) => { const u = basename(p, ".obj"); return /^(game|vsdk)_/.test(u) && (!unitRe || unitRe.test(u)) && (flag("--every") || groupOf(u)); });
}
function readUnit(p, forWrite) {
  const stem = basename(p, ".obj"), src = srcOf(stem), pl = join(plainDir, "obj", stem + ".obj");
  if (!existsSync(pl)) throw new Error("no plain object: " + pl);
  const plain = new Set(readCoff(readFileSync(pl)).syms.filter((s) => s && s.sec > 0 && !s.section).map((s) => bare(s.name.replace(/(?<=\w)\.\d+$/, ""))));
  if (statSync(src).mtimeMs > statSync(p).mtimeMs && !flag("--stale")) throw new Error(`${src} is newer than its reference object: build --data-ref again`);
  return generate(p, { plain, source: { text: readFileSync(src, "latin1"), fresh: statSync(p).mtimeMs >= statSync(src).mtimeMs } });
}
const kindOf = (e) => (e.probs.size ? "hand" : "auto");
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  if (flag("--unguard")) {
    let n = 0; for (const p of chosen()) { const f = srcOf(basename(p, ".obj")), t = readFileSync(f, "latin1"), c = unguard(t).text; if (c !== t) { writeFileSync(f, c, "latin1"); n++; } }
    console.log(`${n} units without guards`);
  } else if (flag("--survey") || flag("--write")) {
    const us = []; for (const p of chosen()) { const u = readUnit(p); if (u.list.length || u.left.length) us.push(u); }
    const all = us.flatMap((u) => u.list.map((e) => [u, e])), auto = all.filter(([, e]) => !e.probs.size), count = new Map();
    const key = (x) => x.replace(/ \(.*\)$/, "").replace(/of \d+ bytes, object of \d+/, "size");
    for (const [, e] of all) { const k = e.probs.size ? [...e.probs].map(key).sort().join(" + ") : "auto"; count.set(k, (count.get(k) || 0) + 1); }
    console.log(`${us.length} units, ${all.length} data objects: ${auto.length} by the tool alone (${(100 * auto.length / all.length).toFixed(1)}%), ${all.length - auto.length} by hand; left alone: ${us.reduce((s, u) => s + u.left.length, 0)}`);
    for (const [k, n] of [...count].sort((a, b) => b[1] - a[1])) console.log(`  ${String(n).padStart(6)}  ${k}`);
    console.log("by group (units, auto, hand, bytes):");
    for (const g of GROUPS) { const r = all.filter(([u]) => groupOf(u.stem) === g); console.log(`  ${g.padEnd(8)} ${String(us.filter((u) => groupOf(u.stem) === g && u.list.length).length).padStart(4)} ${String(r.filter(([, e]) => !e.probs.size).length).padStart(6)} ${String(r.filter(([, e]) => e.probs.size).length).padStart(5)} ${String(r.reduce((s, [, e]) => s + e.size, 0)).padStart(11)}`); }
    const row = (u, e) => [u.stem, groupOf(u.stem) || unitClass(u.stem), kindOf(e), e.name, e.exp, e.sec, e.size, e.align, [...e.probs, ...e.notes.map((n) => `(${n})`)].join("; ")].join("\t");
    const head = "unit\tgroup\tkind\tsymbol\texported\tsection\tsize\talign\tremarks\n";
    if (opt("--tsv")) writeFileSync(opt("--tsv"), head + all.map(([u, e]) => row(u, e)).join("\n") + "\n" + us.flatMap((u) => u.left.map(([n, w]) => `${u.stem}\t${groupOf(u.stem)}\tleft\t${n}\t\t\t\t\t${w}`)).join("\n") + "\n");
    if (opt("--rsdir")) for (const u of us) for (const k of ["auto", "hand"]) { const t = rustText(u, k); if (t) writeFileSync(join(opt("--rsdir"), (k === "hand" ? "hand_" : "") + u.stem + ".rs"), t); }
    if (flag("--write")) {
      for (const u of us) {
        if (!u.list.length) continue;
        const g = groupOf(u.stem), items = new Map();
        for (const e of u.list) if (e.st) { const it = items.get(e.st.start) || items.set(e.st.start, { st: e.st, es: [], hand: false }).get(e.st.start); it.es.push(e); if (e.probs.size) it.hand = true; }
        const guards = [...items.values()].map(({ st, es, hand }) => ({ st, define: `RUST_DATA_${g.toUpperCase()}_${hand ? "HAND" : "AUTO"}`, lines: u.cxx.externs(st, {
          keep: (n) => es.some((e) => e.short === n), countOf: (n) => { const e = es.find((x) => x.short === n); return e.t && e.t.kind === "array" ? e.t.n : 0; }, labelOf: (n) => { const e = es.find((x) => x.short === n); return e.static ? e.exp : null; }, localOf: (n) => /^_ZZ/.test(es.find((x) => x.short === n).name) }) }));
        const f = srcOf(u.stem), t = u.cxx.guard(guards); if (unguard(t).text !== u.un.text && !/\S/.test("")) u.split = true;
        if (readFileSync(f, "latin1") !== t) writeFileSync(f, t, "latin1");
        mkdirSync(join(dataDir, g), { recursive: true });
        const a = rustText(u, "auto"), h = rustText(u, "hand"), hf = join(dataDir, g, `hand_${u.stem}.rs`);
        if (a) writeFileSync(join(dataDir, g, u.stem + ".rs"), a);
        if (h && !existsSync(hf)) writeFileSync(hf, h);
      }
      const old = existsSync(join(dataDir, "manifest.tsv")) ? readFileSync(join(dataDir, "manifest.tsv"), "utf8").split(/\r?\n/).slice(1).filter(Boolean) : [], now = new Set(us.map((u) => u.stem));
      const rows = [...old.filter((l) => !now.has(l.split("\t")[0]) && groupOf(l.split("\t")[0])), ...all.map(([u, e]) => row(u, e))].sort((x, y) => { const a = x.split("\t")[0], b = y.split("\t")[0]; return a < b ? -1 : a > b ? 1 : 0; });
      writeFileSync(join(dataDir, "manifest.tsv"), head + rows.join("\n") + "\n");
      writeMod(rows.map((l) => l.split("\t")));
    }
  } else {
    const path = args.find((a, i) => !a.startsWith("--") && !["--only", "--out", "--except"].includes(args[i - 1]));
    if (!path) { console.error("usage: node tools/data-to-rust.mjs --survey | --write | --unguard [--ref DIR] [--plain DIR] [--units RE] | OBJ [--only RE] [--except RE] [--out FILE.rs]"); process.exit(2); }
    const u = generate(path, { only: opt("--only") ? new RegExp(opt("--only")) : null, except: opt("--except") ? new RegExp(opt("--except")) : null });
    const text = [rustText(u, "auto"), rustText(u, "hand")].filter(Boolean).join("\n");
    if (opt("--out")) writeFileSync(opt("--out"), text); else process.stdout.write(text);
    for (const e of u.list) if (e.probs.size) console.error(`  ${e.name}: ${[...e.probs].join("; ")}`);
  }
}
function writeMod(rows) {
  const L = ["//! The game's data objects in Rust (round 13, 2026-12-21; src/rust/notes/data-move.md). Generated by tools/data-to-rust.mjs --write:",
    "//! one module per unit group and kind, each behind its cargo feature (tools/link-build.mjs --data). With no feature this file is empty.",
    "#![allow(dead_code)]", "",
    "/// An alignment above the type's own (clang gives a global array of 16 bytes or more 16: its code reads them with movdqa / movaps).",
    ...[2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096].flatMap((n) => [`#[repr(C, align(${n}))]`, "#[derive(Clone, Copy)]", `pub struct Al${n}<T>(pub T);`, `unsafe impl<T> Sync for Al${n}<T> {}`]),
    "/// A constant (.rdata) object: immutable, Sync for its pointers.", "#[repr(transparent)]", "#[derive(Clone, Copy)]", "pub struct S<T>(pub T);", "unsafe impl<T> Sync for S<T> {}"];
  for (const g of GROUPS) for (const k of ["auto", "hand"]) {
    const us = [...new Set(rows.filter((r) => r[1] === g && r[2] === k).map((r) => r[0]))]; if (!us.length) continue;
    L.push("", `#[cfg(feature = "data_${g}_${k}")]`, `pub mod ${g}_${k} {`, ...us.flatMap((u) => [`    #[path = "../${g}/${k === "hand" ? "hand_" : ""}${u}.rs"]`, `    pub mod ${u};`]), "}");
  }
  writeFileSync(join(dataDir, "mod.rs"), L.join("\n") + "\n");
}
