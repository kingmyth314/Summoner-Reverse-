// The object-file reader of the data move (rounds 12 and 13; src/rust/notes/data-move.md): the COFF symbols, sections and relocations
// of a 64-bit clang object, its DWARF 4 debug information, and the Rust spelling of its C++ types. Split out of data-to-rust.mjs on
// 2026-12-21, so that tools/data-check.mjs reads the same objects without the generator.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

// ---- COFF ----------------------------------------------------------------------------------------------------------
export const cstr = (b, o, n) => { let e = o; while (e < o + n && b[e]) e++; return b.toString("latin1", o, e); };
export function readCoff(b) {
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
    if (s.section) secs[sec].sel = b[o + ss + 14];   // COMDAT selection: 1 this object only (-fdata-sections), 2 any copy (a header's)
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
export function readDwarf(coff) {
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
  const locals = new Map();   // a function's static by its plain name: [{ die, type, fn }], fn = the function's linkage name or name
  const fnName = (d) => { for (let n = d; n; n = dies.get(n.a[0x47] ?? n.a[0x31])) if (n.a[0x6e] || n.a[0x03]) return n.a[0x6e] || n.a[0x03]; return ""; };
  const walk = (d, fn) => { if (d.tag === 0x2e) fn = fnName(d); if (d.tag === 0x34) { const spec = d.a[0x47] !== undefined ? dies.get(d.a[0x47]) : null; const nm = d.a[0x6e] || (spec && spec.a[0x6e]) || d.a[0x03] || (spec && spec.a[0x03]); const ty = d.a[0x49] !== undefined ? d.a[0x49] : spec && spec.a[0x49]; if (nm && ty !== undefined && !d.a[0x3c]) { const v = { die: d, type: ty, line: d.a[0x3b] ?? (spec && spec.a[0x3b]), fn }; if (fn === undefined || !vars.has(nm)) vars.set(nm, v); if (fn !== undefined) (locals.get(nm) || locals.set(nm, []).get(nm)).push(v); } } for (const k of d.kids) walk(k, fn); };
  top.forEach((d) => walk(d, undefined));
  // A symbol's variable: by its linkage name; a function's static (_ZZ<function>E<n>name) by its plain name in that function.
  const varOf = (sym) => {
    if (!/^_ZZ/.test(sym)) return vars.get(sym);
    const m = /E(\d+)([A-Za-z_].*?)(?:\.\d+)?$/.exec(sym); if (!m) return undefined;
    const nm = m[2].slice(0, Number(m[1])), all = locals.get(nm) || [];
    const mine = all.filter((v) => v.fn && sym.startsWith("_ZZ" + v.fn.replace(/^_Z/, "") + "E"));
    return mine.length === 1 ? mine[0] : mine.length ? undefined : all.length === 1 ? all[0] : undefined;
  };
  return { dies, vars, varOf, id: ++readDwarf.n };
}

// ---- types -----------------------------------------------------------------------------------------------------------
const KW = new Set("as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do final macro override priv typeof unsized virtual yield try union".split(" "));
export const ident = (s) => { const r = s.replace(/[^A-Za-z0-9_]/g, "_"); return KW.has(r) ? r + "_" : /^\d/.test(r) ? "_" + r : r; };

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
export function makeTyper(dw0, objPath) {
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
