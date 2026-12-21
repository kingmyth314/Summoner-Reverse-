// data-to-rust.mjs: Rust definitions for the data objects of one C++ unit, from its clang object (round 12's data pilot,
// 2026-12-20; src/rust/notes/pilots-r12.md). It reads the object itself: the symbols, the section bytes and relocations
// (start values, pointers) and the DWARF 4 debug information (types: llvm-mingw ships no llvm-dwarfdump, so the reader is
// here). For every global data object it writes a `#[export_name]` Rust static with a `#[repr(C)]` type of the same size
// (a compile-time assert each), the same start value, and the alignment clang gives it (arrays of 16 bytes or more: 16).
// What it cannot do alone it says, per object, and writes a zeroed placeholder marked `// BY HAND:`:
//   dynamic initialiser   the unit's _GLOBAL__sub_I_* refers to it (a constructor runs at start-up)
//   vtable                a relocation to a _ZTV (a C++ object with virtual functions)
//   union, bitfield, packed, no debug info, internal linkage (file static: the C++ must make it extern first),
//   pointer without relocation (a non-zero pointer value), pointer into code or data it cannot name
//
// usage: node tools/data-to-rust.mjs OBJ [--only RE] [--except RE] [--out FILE.rs]
//        node tools/data-to-rust.mjs --survey BUILDDIR [--units RE] [--tsv FILE] [--rsdir DIR]
//   OBJ: a game/ or vsdk/ object of a 64-bit clang build (build/link-exp-clang-x64-rust/obj/game_new_journal.obj).
//   --only / --except: regular expressions of symbol names to take / to leave out (those written by hand). --out: the Rust file (default: standard output).
//   --survey: every game_/vsdk_ object of the build (objs.rsp): counts per answer, and with --tsv one line per object;
//             --rsdir DIR also writes each unit's Rust there (to compile them all: each type carries a size assert).
import { readFileSync, writeFileSync, readdirSync } from "node:fs";
import { basename, join } from "node:path";

const args = process.argv.slice(2);
const opt = (n) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : null; };

// ---- COFF ----------------------------------------------------------------------------------------------------------
const cstr = (b, o, n) => { let e = o; while (e < o + n && b[e]) e++; return b.toString("latin1", o, e); };
function readCoff(b) {
  let nsec = b.readUInt16LE(2), symp = b.readUInt32LE(8), nsym = b.readUInt32LE(12), hdr = 20 + b.readUInt16LE(16), big = false;
  if (b.readUInt16LE(0) === 0 && b.readUInt16LE(2) === 0xffff) { big = true; nsec = b.readUInt32LE(44); symp = b.readUInt32LE(48); nsym = b.readUInt32LE(52); hdr = 56; }
  const ss = big ? 20 : 18, strs = symp + nsym * ss, secs = [null];
  for (let i = 0; i < nsec; i++) {
    const o = hdr + i * 40; let name = cstr(b, o, 8);
    if (name[0] === "/") name = cstr(b, strs + Number(name.slice(1)), 4096);
    let nrel = b.readUInt16LE(o + 32), rel = b.readUInt32LE(o + 24); const ch = b.readUInt32LE(o + 36);
    if ((ch & 0x01000000) && nrel === 0xffff) { nrel = b.readUInt32LE(rel) - 1; rel += 10; }
    secs.push({ index: i + 1, name, raw: b.readUInt32LE(o + 20), size: b.readUInt32LE(o + 16), ch, code: !!(ch & 0x20), bss: !!(ch & 0x80) && !(ch & 0x40), align: ((ch >> 20) & 15) ? 1 << (((ch >> 20) & 15) - 1) : 0, rels: [], nrel, relp: rel, syms: [] });
  }
  const syms = new Array(nsym);
  for (let i = 0; i < nsym; i++) {
    const o = symp + i * ss, name = b.readUInt32LE(o) ? cstr(b, o, 8) : cstr(b, strs + b.readUInt32LE(o + 4), 1 << 16);
    const val = b.readUInt32LE(o + 8), sec = big ? b.readInt32LE(o + 12) : b.readInt16LE(o + 12), cls = b[o + ss - 2], aux = b[o + ss - 1];
    const s = (syms[i] = { name, val, sec, cls, section: cls === 3 && val === 0 && aux > 0 && sec > 0 && name === secs[sec].name });
    if (sec > 0 && !s.section && (cls === 2 || cls === 3)) secs[sec].syms.push(s);
    i += aux;
  }
  for (const sc of secs) {
    if (!sc) continue;
    for (let i = 0; i < sc.nrel; i++) { const o = sc.relp + i * 10; sc.rels.push({ at: b.readUInt32LE(o), sym: syms[b.readUInt32LE(o + 4)], type: b.readUInt16LE(o + 8) }); }
    sc.syms.sort((x, y) => x.val - y.val);
  }
  return { b, secs, syms, byName: (n) => secs.find((s) => s && s.name === n) };
}

// ---- DWARF 4 (and the 5 forms clang may use) -----------------------------------------------------------------------
readDwarf.n = 0;
function readDwarf(coff) {
  const { b } = coff, info = coff.byName(".debug_info"), abbr = coff.byName(".debug_abbrev"), strS = coff.byName(".debug_str");
  if (!info || !abbr) return null;
  const I = b.subarray(info.raw, info.raw + info.size), A = b.subarray(abbr.raw, abbr.raw + abbr.size), S = strS ? b.subarray(strS.raw, strS.raw + strS.size) : Buffer.alloc(0);
  let p = 0;
  const uleb = (B) => { let r = 0, s = 0, c; do { c = B[p++]; r += (c & 0x7f) * 2 ** s; s += 7; } while (c & 0x80); return r; };
  const sleb = (B) => { let r = 0, s = 0, c; do { c = B[p++]; r += (c & 0x7f) * 2 ** s; s += 7; } while (c & 0x80); if (c & 0x40) r -= 2 ** s; return r; };
  const dies = new Map(), top = [];
  let cuStart = 0;
  while (cuStart < I.length) {
    p = cuStart; const len = I.readUInt32LE(p); p += 4; const ver = I.readUInt16LE(p); p += 2;
    let abOff, asz; if (ver >= 5) { p++; asz = I[p++]; abOff = I.readUInt32LE(p); p += 4; } else { abOff = I.readUInt32LE(p); p += 4; asz = I[p++]; }
    const end = cuStart + 4 + len;
    // abbreviations
    const abbrevs = new Map(); { const save = p; p = abOff; for (;;) { const code = uleb(A); if (!code) break; const tag = uleb(A), kids = A[p++], at = []; for (;;) { const a = uleb(A), f = uleb(A); if (!a && !f) break; at.push([a, f, f === 0x21 ? sleb(A) : 0]); } abbrevs.set(code, { tag, kids, at }); } p = save; }
    const stack = [];
    while (p < end) {
      const off = p, code = uleb(I);
      if (!code) { stack.pop(); continue; }
      const ab = abbrevs.get(code), d = { off, tag: ab.tag, a: {}, kids: [] };
      for (const [an, f0, ic] of ab.at) {
        let f = f0, v;
        if (f === 0x16) f = uleb(I);
        switch (f) {
          case 0x01: v = asz === 8 ? Number(I.readBigUInt64LE(p)) : I.readUInt32LE(p); p += asz; break;
          case 0x0b: case 0x11: case 0x25: case 0x29: v = I[p]; p += 1; break;
          case 0x05: case 0x12: case 0x26: case 0x2a: v = I.readUInt16LE(p); p += 2; break;
          case 0x27: case 0x2b: v = I.readUIntLE(p, 3); p += 3; break;
          case 0x06: case 0x13: case 0x17: case 0x10: case 0x1c: case 0x1d: case 0x1f: case 0x28: case 0x2c: v = I.readUInt32LE(p); p += 4; break;
          case 0x0e: v = cstr(S, I.readUInt32LE(p), 1 << 16); p += 4; break;
          case 0x07: case 0x14: case 0x20: v = Number(I.readBigUInt64LE(p)); p += 8; break;
          case 0x1e: p += 16; break;
          case 0x08: { const e = I.indexOf(0, p); v = I.toString("latin1", p, e); p = e + 1; break; }
          case 0x0d: v = sleb(I); break;
          case 0x0f: case 0x15: case 0x1a: case 0x1b: case 0x22: case 0x23: v = uleb(I); break;
          case 0x0c: v = I[p++]; break;
          case 0x19: v = 1; break;
          case 0x21: v = ic; break;
          case 0x0a: { const n = I[p++]; v = I.subarray(p, p + n); p += n; break; }
          case 0x03: { const n = I.readUInt16LE(p); p += 2; v = I.subarray(p, p + n); p += n; break; }
          case 0x04: { const n = I.readUInt32LE(p); p += 4; v = I.subarray(p, p + n); p += n; break; }
          case 0x09: case 0x18: { const n = uleb(I); v = I.subarray(p, p + n); p += n; break; }
          default: throw new Error(`DWARF form 0x${f.toString(16)} not known`);
        }
        if ([0x11, 0x12, 0x13, 0x14, 0x15].includes(f)) v += cuStart;   // CU-relative references
        d.a[an] = v;
      }
      dies.set(off, d);
      if (stack.length) stack[stack.length - 1].kids.push(d); else top.push(d);
      if (ab.kids) stack.push(d);
    }
    cuStart = end;
  }
  // every variable, by linkage name and by name
  const vars = new Map();
  const walk = (d) => { if (d.tag === 0x34) { const spec = d.a[0x47] !== undefined ? dies.get(d.a[0x47]) : null; const nm = d.a[0x6e] || (spec && spec.a[0x6e]) || d.a[0x03] || (spec && spec.a[0x03]); const ty = d.a[0x49] !== undefined ? d.a[0x49] : spec && spec.a[0x49]; if (nm && ty !== undefined && !d.a[0x3c]) vars.set(nm, { die: d, type: ty }); } for (const k of d.kids) walk(k); };
  top.forEach(walk);
  return { dies, vars, id: ++readDwarf.n };
}

// ---- types -----------------------------------------------------------------------------------------------------------
const KW = new Set("as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do final macro override priv typeof unsized virtual yield try union".split(" "));
const ident = (s) => { const r = s.replace(/[^A-Za-z0-9_]/g, "_"); return KW.has(r) ? r + "_" : /^\d/.test(r) ? "_" + r : r; };

// A type the object only declares (clang's debug info gives a class with an out-of-line constructor only where that
// constructor is): its definition is looked up by name in the other objects of the same folder.
const typeIndex = { dir: null, map: null, dws: new Map() };
function findDefinition(objPath, name) {
  const dir = objPath.replace(/[\\/][^\\/]+$/, "");
  if (typeIndex.dir !== dir) {
    typeIndex.dir = dir; typeIndex.map = new Map();
    for (const f of readdirSync(dir).filter((f) => /\.obj$/i.test(f))) {
      let dw; try { dw = readDwarf(readCoff(readFileSync(join(dir, f)))); } catch { continue; }
      if (!dw) continue;
      for (const d of dw.dies.values()) if ([0x13, 0x02, 0x17].includes(d.tag) && d.a[0x03] && !d.a[0x3c] && !typeIndex.map.has(d.a[0x03])) typeIndex.map.set(d.a[0x03], { dw, off: d.off, file: f });
    }
  }
  return typeIndex.map.get(name) || null;
}
function makeTyper(dw0, objPath) {
  const structs = new Map(), order = [];   // die key -> { name, size, align, text }
  let dw = dw0;
  const strip = (off) => { let d = dw.dies.get(off); while (d && [0x26, 0x35, 0x16].includes(d.tag)) d = d.a[0x49] !== undefined ? dw.dies.get(d.a[0x49]) : null; return d; };
  // returns { rs, size, align, kind, elem?, n?, fields?, prob? }
  function ty(off, other) {
    if (other) { const save = dw; dw = other; try { return ty(off); } finally { dw = save; } }
    const d = strip(off);
    if (!d) return { rs: "core::ffi::c_void", size: 0, align: 1, kind: "void" };
    switch (d.tag) {
      case 0x24: {
        const sz = d.a[0x0b], enc = d.a[0x3e];
        if (enc === 4) return { rs: sz === 4 ? "f32" : "f64", size: sz, align: sz, kind: "float" };
        if (enc === 2) return { rs: "u8", size: 1, align: 1, kind: "int", signed: false };
        const signed = enc === 5 || enc === 0x0d;   // char is u8 here (same layout)
        return { rs: (signed ? "i" : "u") + sz * 8, size: sz, align: sz, kind: "int", signed };
      }
      case 0x04: { const sz = d.a[0x0b] || 4; return { rs: "i" + sz * 8, size: sz, align: sz, kind: "int", signed: true }; }
      case 0x0f: case 0x10: case 0x42: {
        const t = d.a[0x49] !== undefined ? strip(d.a[0x49]) : null;
        return { rs: t && t.tag === 0x15 ? "Option<unsafe extern \"C\" fn()>" : "*mut core::ffi::c_void", size: 8, align: 8, kind: t && t.tag === 0x15 ? "fnptr" : "ptr" };
      }
      case 0x1f: return { rs: "[u8; 16]", size: 16, align: 8, kind: "int", prob: "pointer to member" };
      case 0x3b: return { rs: "*mut core::ffi::c_void", size: 8, align: 8, kind: "ptr" };
      case 0x01: {
        const el = ty(d.a[0x49]); let dims = d.kids.filter((k) => k.tag === 0x21).map((k) => k.a[0x37] !== undefined ? k.a[0x37] : k.a[0x2f] !== undefined ? k.a[0x2f] + 1 : 0);
        let t = el; for (const n of dims.reverse()) t = { rs: `[${t.rs}; ${n}]`, size: t.size * n, align: t.align, kind: "array", elem: t, n, prob: t.prob };
        return t;
      }
      case 0x13: case 0x02: case 0x17: {
        if (d.a[0x3c]) { const def = d.a[0x03] && objPath ? findDefinition(objPath, d.a[0x03]) : null; if (def) { const t = ty(def.off, def.dw); return { ...t, from: def.file }; } return { rs: "u8", size: 0, align: 1, kind: "opaque", prob: "incomplete type" }; }
        const key = dw === dw0 ? d.off : `${dw.id}:${d.off}`;
        if (!structs.has(key)) {
          const rec = { name: null, size: d.a[0x0b], align: 1, fields: [], prob: null, union: d.tag === 0x17 };
          structs.set(key, rec);
          const base = ident(d.a[0x03] || `anon_${d.off.toString(16)}`);
          rec.name = [...structs.values()].some((r) => r !== rec && r.name === base) ? `${base}_${d.off.toString(16)}` : base;
          if (rec.union) rec.prob = "union";
          let at = 0, padN = 0, fields = [];
          const mem = d.kids.filter((k) => (k.tag === 0x0d && !k.a[0x3c] && k.a[0x38] !== undefined) || k.tag === 0x1c || (k.tag === 0x0d && d.tag === 0x17));
          if (d.kids.some((k) => k.tag === 0x0d && (k.a[0x0d] !== undefined || k.a[0x6b] !== undefined))) rec.prob = "bitfield";
          if (d.kids.some((k) => k.tag === 0x0d && k.a[0x03] && /^_vptr/.test(k.a[0x03]))) rec.prob = rec.prob || "vtable";
          for (const k of mem) {
            const t = ty(k.a[0x49]), o = typeof k.a[0x38] === "number" ? k.a[0x38] : 0;
            if (t.prob && !rec.prob) rec.prob = t.prob;
            rec.align = Math.max(rec.align, t.align);
            if (rec.union) { fields.push({ name: ident(k.a[0x03] || `u${fields.length}`), t, off: 0 }); continue; }
            const nat = Math.ceil(at / t.align) * t.align;
            if (o > nat) { fields.push({ name: `_pad${padN++}`, t: { rs: `[u8; ${o - nat}]`, size: o - nat, align: 1, kind: "pad" }, off: nat }); }
            else if (o < nat) rec.prob = rec.prob || "packed";
            fields.push({ name: ident(k.tag === 0x1c ? `base_${(strip(k.a[0x49]) || {}).a?.[0x03] || fields.length}` : k.a[0x03] || `f${fields.length}`), t, off: o });
            at = o + t.size;
          }
          if (d.a[0x88]) rec.align = Math.max(rec.align, d.a[0x88]);
          // A C size is a multiple of its alignment: a member that claims more (PTR32 fields of the 64-bit formats) does not count.
          while (rec.size && rec.size % rec.align) rec.align /= 2;
          const end = Math.ceil(at / rec.align) * rec.align;
          if (!rec.union && rec.size > end) fields.push({ name: `_pad${padN++}`, t: { rs: `[u8; ${rec.size - end}]`, size: rec.size - end, align: 1, kind: "pad" }, off: end });
          if (!rec.union && rec.size === 0 && !fields.length) { /* empty */ }
          rec.fields = fields;
          // A union, a bitfield or a packed layout: Rust cannot spell it member by member, so the type is its bytes with the C++
          // size and alignment, and the start value is the object's image (a pointer inside it still needs a hand: flagged).
          if (["union", "bitfield", "packed"].includes(rec.prob)) {
            rec.opaque = rec.prob; rec.prob = null; if (rec.opaque === "packed") rec.align = 1;
            rec.text = `#[repr(C, align(${rec.align}))]\n#[derive(Clone, Copy)]\npub struct ${rec.name}(pub [u8; ${rec.size}]);   // C++ ${rec.opaque}: kept as bytes\nconst _: () = assert!(core::mem::size_of::<${rec.name}>() == ${rec.size});`;
            order.push(rec);
            return { rs: rec.name, size: rec.size, align: rec.align, kind: "struct", rec };
          }
          const body = fields.map((f) => `    pub ${f.name}: ${f.t.rs},`).join("\n");
          rec.text = `#[repr(C${rec.align > 1 && d.a[0x88] ? `, align(${rec.align})` : ""})]\n#[derive(Clone, Copy)]\npub ${rec.union ? "union" : "struct"} ${rec.name} {\n${body}\n}\nconst _: () = assert!(core::mem::size_of::<${rec.name}>() == ${rec.size});`;
          order.push(rec);
        }
        const r = structs.get(key);
        return { rs: r.name, size: r.size, align: r.align, kind: "struct", rec: r, prob: r.prob };
      }
      case 0x15: return { rs: "u8", size: 0, align: 1, kind: "opaque", prob: "function type" };
      default: return { rs: "u8", size: 0, align: 1, kind: "opaque", prob: `DWARF tag 0x${d.tag.toString(16)}` };
    }
  }
  return { ty, order };
}

// ---- values ----------------------------------------------------------------------------------------------------------
function makeValuer(coff, sec, externs, probs, used, sizeOf) {
  const relAt = new Map(sec.rels.map((r) => [r.at, r]));
  // A literal: an .rdata offset no named object covers, holding printable text up to a NUL.
  const isString = (t, off) => {
    const cover = t.syms.filter((x) => !x.section && !/^(\.L|\.refptr)/.test(x.name) && x.val <= off).pop();
    if (cover) { const nx = t.syms.find((x) => x.val > cover.val), sz = sizeOf(cover.name); if (off < cover.val + (sz ?? ((nx ? nx.val : t.size) - cover.val))) return false; }
    const B = coff.b, st = t.raw + off, e = B.indexOf(0, st); if (e < 0 || e > t.raw + t.size || e - st > 4096) return false;
    for (let i = st; i < e; i++) if (B[i] < 0x20 && B[i] !== 9 && B[i] !== 10 && B[i] !== 13 || B[i] === 0x7f) return false;
    return true;
  };
  const zero = (o, n) => { if (sec.bss) return true; for (let i = 0; i < n; i++) if (coff.b[sec.raw + o + i]) return false; for (const r of sec.rels) if (r.at >= o && r.at < o + n) return false; return true; };
  const rd = (o, n, signed) => { const B = coff.b, at = sec.raw + o; if (sec.bss) return 0n; return n === 8 ? (signed ? B.readBigInt64LE(at) : B.readBigUInt64LE(at)) : BigInt(signed ? B.readIntLE(at, n) : B.readUIntLE(at, n)); };
  const strLit = (s, off) => { const B = coff.b, st = s.raw + off; const e = B.indexOf(0, st); const bytes = B.subarray(st, e); let out = ""; for (const c of bytes) out += c === 0x22 ? '\\"' : c === 0x5c ? "\\\\" : c >= 0x20 && c < 0x7f ? String.fromCharCode(c) : "\\x" + c.toString(16).padStart(2, "0"); return out; };
  function ptr(o, kind) {
    const r = relAt.get(o);
    if (r) used.add(o);
    if (!r) { if (rd(o, 8) !== 0n) probs.add("pointer without relocation"); return kind === "fnptr" ? "None" : "core::ptr::null_mut()"; }
    const s = r.sym, add = Number(coff.b.readBigInt64LE(sec.raw + o));
    if (s.sec > 0) {
      const t = coff.secs[s.sec];
      const named = t.syms.filter((x) => x.cls === 2 || x.cls === 3).find((x) => x.val <= (s.section ? add : s.val) && !x.name.startsWith(".L"));
      if (s.section && /^\.rdata/.test(t.name)) {
        if (!isString(t, add)) { probs.add("pointer into .rdata that is not a literal"); return "core::ptr::null_mut()"; }
        return `c"${strLit(t, add)}".as_ptr() as *mut core::ffi::c_void`;
      }
      if (!s.section && s.cls === 2) return symRef(s.name, add, t.code, kind);
      if (s.cls === 3 && /^\.rdata/.test(t.name) && /^\.L/.test(s.name)) if (!isString(t, s.val + add)) { probs.add("pointer into .rdata that is not a literal"); return "core::ptr::null_mut()"; } else return `c"${strLit(t, s.val + add)}".as_ptr() as *mut core::ffi::c_void`;
      probs.add(`pointer into ${t.name}${named ? " (" + named.name + ")" : ""}`); return "core::ptr::null_mut()";
    }
    return symRef(s.name, add, null, kind);
  }
  function symRef(name, add, code, kind) {
    if (/^_ZTV/.test(name)) probs.add("vtable");
    const id = "x_" + ident(name);
    const isFn = kind === "fnptr" || code === true || externs.get(id)?.fn === true;
    externs.set(id, { name, fn: isFn });
    if (kind === "fnptr") return add ? (probs.add("function pointer with offset"), "None") : `Some(${id})`;
    if (isFn) return add ? (probs.add("code address with offset"), "core::ptr::null_mut()") : `${id} as *mut core::ffi::c_void`;
    return add ? `(&raw const ${id} as *mut core::ffi::c_void).wrapping_byte_add(${add})` : `&raw const ${id} as *mut core::ffi::c_void`;
  }
  function val(t, o) {
    if (zero(o, t.size)) return "unsafe { core::mem::zeroed() }";
    switch (t.kind) {
      case "int": return t.size === 1 && !t.signed ? `${rd(o, 1)}` : `${rd(o, t.size, t.signed)}`;
      case "float": return t.size === 4 ? `f32::from_bits(0x${rd(o, 4).toString(16)})` : `f64::from_bits(0x${rd(o, 8).toString(16)})`;
      case "ptr": case "fnptr": return ptr(o, t.kind);
      case "pad": return `[0; ${t.size}]`;
      case "array": {
        if (t.elem.kind === "int" && t.elem.size === 1 && !t.elem.signed) {
          const B = coff.b, at = sec.raw + o; let s = ""; for (let i = 0; i < t.n; i++) { const c = B[at + i]; s += c === 0 ? "\\0" : c === 0x22 ? '\\"' : c === 0x5c ? "\\\\" : c >= 0x20 && c < 0x7f ? String.fromCharCode(c) : "\\x" + c.toString(16).padStart(2, "0"); }
          return `*b"${s.replace(/(\\0)+$/, (m) => m)}"`;
        }
        const parts = []; for (let i = 0; i < t.n; i++) parts.push(val(t.elem, o + i * t.elem.size));
        return `[${parts.join(", ")}]`;
      }
      case "struct": {
        if (t.rec.opaque) { const B = coff.b, at = sec.raw + o, b = []; for (let i = 0; i < t.size; i++) b.push(sec.bss ? 0 : B[at + i]); return `${t.rec.name}([${b.join(", ")}])`; }
        if (t.rec.union) { probs.add("union"); return "unsafe { core::mem::zeroed() }"; }
        return `${t.rec.name} { ${t.rec.fields.map((f) => `${f.name}: ${val(f.t, o + f.off)}`).join(", ")} }`;
      }
      default: probs.add(t.prob || "unknown type"); return "unsafe { core::mem::zeroed() }";
    }
  }
  return val;
}

// ---- one unit ----------------------------------------------------------------------------------------------------------
function unitObjects(path, only, except) {
  const coff = readCoff(readFileSync(path)), dw = readDwarf(coff), out = [];
  const dyn = new Set();
  for (const sc of coff.secs) if (sc && sc.code) for (const s of sc.syms) if (/^_GLOBAL__sub_I_/.test(s.name)) {
    const e = sc.syms.find((x) => x.val > s.val)?.val ?? sc.size;
    for (const r of sc.rels) if (r.at >= s.val && r.at < e && r.sym) dyn.add(r.sym.name);
  }
  for (const sc of coff.secs) {
    if (!sc || sc.code || !/^\.(data|bss|rdata)/.test(sc.name)) continue;
    const ss = sc.syms.filter((s) => !s.section && !/^(\.L|\.refptr|__imp|_ZGV|_ZTI|_ZTS|_ZTV|\.)/.test(s.name));
    for (const s of ss) {
      if (only && !only.test(s.name)) continue;
      if (except && except.test(s.name)) continue;
      const next = sc.syms.find((x) => x.val > s.val);
      out.push({ s, sc, room: (next ? next.val : sc.size) - s.val });
    }
  }
  return { coff, dw, dyn, objs: out };
}

function generate(path, only, modName, except) {
  const { coff, dw, dyn, objs } = unitObjects(path, only, except);
  if (!dw) throw new Error("no DWARF in " + path);
  const { ty, order } = makeTyper(dw, path), externs = new Map(), lines = [], report = [];
  // An object's size from its DWARF type (the room up to the next symbol can hold string literals).
  const sizeOf = (name) => { const v = dw.vars.get(name); if (!v) return null; try { return ty(v.type).size; } catch { return null; } };
  for (const { s, sc, room } of objs) {
    const v = dw.vars.get(s.name), probs = new Set();
    if (s.cls === 3) probs.add("internal linkage");
    if (dyn.has(s.name)) probs.add("dynamic initialiser");
    if (!v) { probs.add("no debug info"); report.push([s.name, [...probs]]); lines.push(`// BY HAND: ${s.name} (${[...probs].join(", ")}), ${room} bytes of room`); continue; }
    const t = ty(v.type);
    if (t.prob) probs.add(t.prob);
    const used = new Set(), val = makeValuer(coff, sc, externs, probs, used, sizeOf)(t, s.val);
    if (sc.rels.some((r) => r.at >= s.val && r.at < s.val + t.size && !used.has(r.at))) probs.add("relocation outside a pointer field");
    if (t.size > room) probs.add("type larger than the symbol's room");
    const ro = /^\.rdata/.test(sc.name);
    const a16 = t.kind === "array" && t.size >= 16;
    const rsT = a16 ? `A16<${t.rs}>` : ro ? `S<${t.rs}>` : t.rs;
    const rsV = a16 ? `A16(${val})` : ro ? `S(${val})` : val;
    const id = ident(s.name);
    const head = probs.size ? `// BY HAND: ${[...probs].join(", ")}\n` : "";
    lines.push(`${head}#[export_name = "${s.name}"]\npub static${ro ? "" : " mut"} ${id}: ${rsT} = ${rsV};`);
    report.push([s.name, [...probs], sc.name, t.size]);
  }
  const ex = [...externs].map(([id, e]) => e.fn ? `    #[link_name = "${e.name}"] fn ${id}();` : `    #[link_name = "${e.name}"] static ${id}: u8;`);
  const text = [
    `// Generated by tools/data-to-rust.mjs from ${basename(path)} (${new Date().toISOString().slice(0, 10)}). Do not edit: hand changes go in the`,
    `// including file. Lines marked BY HAND are placeholders the tool could not fill.`,
    `#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, clippy::all)]`,
    `/// The alignment clang gives a global array of 16 bytes or more (its code reads them with movdqa / movaps).`,
    `#[repr(C, align(16))]\n#[derive(Clone, Copy)]\npub struct A16<T>(pub T);\nunsafe impl<T> Sync for A16<T> {}`,
    `/// A constant (.rdata) object: immutable, Sync for its pointers.`,
    `#[repr(transparent)]\n#[derive(Clone, Copy)]\npub struct S<T>(pub T);\nunsafe impl<T> Sync for S<T> {}`,
    ...(ex.length ? [`extern "C" {\n${ex.join("\n")}\n}`] : []),
    ...order.map((r) => r.text),
    ...lines,
    "",
  ].join("\n\n");
  return { text, report, module: modName };
}

// ---- main ----------------------------------------------------------------------------------------------------------------
if (args.includes("--survey")) {
  const dir = opt("--survey"), unitsRe = opt("--units") ? new RegExp(opt("--units")) : /^(game|vsdk)_/;
  const objs = readFileSync(join(dir, "objs.rsp"), "latin1").split(/\r?\n/).map((l) => l.replace(/"/g, "").trim()).filter((p) => /\.obj$/i.test(p) && unitsRe.test(basename(p)));
  const count = new Map(), tsv = []; let total = 0, auto = 0, units = 0;
  for (const p of objs) {
    let r; try { r = generate(p, null, null); } catch (e) { console.error(basename(p) + ": " + e.message); continue; }
    if (!r.report.length) continue; units++;
    if (opt("--rsdir")) writeFileSync(join(opt("--rsdir"), basename(p, ".obj") + ".rs"), r.text);
    for (const [name, probs, sec, size] of r.report) {
      total++; if (!probs.length) auto++;
      const key = probs.length ? probs.map((x) => x.replace(/ \(.*\)$/, "").replace(/into \.[a-z$.]+/, "into another section")).sort().join(" + ") : "auto";
      count.set(key, (count.get(key) || 0) + 1);
      tsv.push([basename(p, ".obj"), name, sec || "", size ?? "", probs.join("; ") || "auto"].join("\t"));
    }
  }
  console.log(`${units} units, ${total} data objects; the tool alone: ${auto} (${(100 * auto / total).toFixed(1)}%)`);
  for (const [k, n] of [...count].sort((a, b) => b[1] - a[1])) console.log(`  ${String(n).padStart(6)}  ${k}`);
  if (opt("--tsv")) writeFileSync(opt("--tsv"), tsv.join("\n") + "\n");
} else {
  const path = args.find((a, i) => !a.startsWith("--") && !["--only", "--out", "--module", "--except"].includes(args[i - 1]));
  if (!path) { console.error("usage: node tools/data-to-rust.mjs OBJ [--only RE] [--out FILE.rs] | --survey BUILDDIR [--units RE] [--tsv FILE]"); process.exit(2); }
  const r = generate(path, opt("--only") ? new RegExp(opt("--only")) : null, opt("--module"), opt("--except") ? new RegExp(opt("--except")) : null);
  if (opt("--out")) writeFileSync(opt("--out"), r.text); else process.stdout.write(r.text);
  const hand = r.report.filter((x) => x[1].length);
  console.error(`${r.report.length} objects, ${r.report.length - hand.length} by the tool alone, ${hand.length} by hand:`);
  for (const [n, p] of hand) console.error(`  ${n}: ${p.join(", ")}`);
}
