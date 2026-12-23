// The data objects of a linked 64-bit clang exe, from the exe itself: its symbol table, its DWARF 4 debug information (every
// variable's address, size and type) and its map (the exact size of a Rust static). A library for tools/globals-image-diff.mjs
// (Rust port round 13, helper_b, 2026-12-21; src/rust/notes/table_image.md). Not original code.
//
//   readExe(path) -> { path, base, imageSize, sections, objects, names(rva), at(rva, bytes) ... }
//   An object: { rva, size, exact, sym, name, unit, local, ptrs }. `name` is the C++ symbol without the renames of the Rust
//   port (cpp_x, X_ol_cpp, a "<unit>$" prefix); `ptrs` the offsets of its pointers by its type: [offset, 8 or 4] (4: PTR32),
//   null when the type is not known. `exact` false: the size is the distance to the next symbol.
import { readFileSync, existsSync } from "node:fs";

const cstr = (b, o) => { const e = b.indexOf(0, o); return b.toString("latin1", o, e < 0 ? b.length : e); };

// The port's renames inside a mangled or plain name: cpp_x and the reference classes X_cpp, X_ol_cpp, X_win_cpp ...
const bareId = (id) => id.replace(/^cpp_(?=[A-Za-z_])/, "").replace(/_(?:[a-z0-9]{1,4}_)?cpp$/, "");
export function normalName(sym) {
  // ".rel": clang's name for a constant that holds addresses (read-only after relocation)
  let s = sym.replace(/^[a-z]+_[A-Za-z0-9_]+\$(?=[A-Za-z_])/, "").replace(/\.rel$/, "");
  // A Rust name without its crate's hash (round 15 step 0, 2026-12-23): the v0 disambiguator (Cs<base62>_) and the legacy h<16 hex>
  // differ between two compiles of the crate (link-build's staticlib and spike-build's rlib), not between the functions.
  if (/_R/.test(s)) s = s.replace(/(?<=_R\w*)Cs[0-9A-Za-z]+_(?=\d+[A-Za-z_])/g, "C");
  else if (/^_ZN.*17h[0-9a-f]{16}E$/.test(s)) s = s.replace(/17h[0-9a-f]{16}E$/, "E");
  if (/^_Z/.test(s)) {
    let out = "", i = 0;
    while (i < s.length) {
      const m = /^\d+/.exec(s.slice(i));
      const n = m ? Number(m[0]) : 0;
      if (m && n > 0 && i + m[0].length + n <= s.length && /[A-Za-z_]/.test(s[i + m[0].length])) {
        const id = bareId(s.slice(i + m[0].length, i + m[0].length + n));
        out += id.length + id;
        i += m[0].length + n;
      } else out += s[i++];
    }
    s = out;
    s = s.replace(/^_ZL(?=\d)/, "_Z");   // a file static: the same name as an extern one
    const st = /^_Z(\d+)(\w+)$/.exec(s);
    if (st && Number(st[1]) === st[2].length) s = st[2];   // a variable under its plain name
    return s;
  }
  return bareId(s);
}

function readDwarf(sec, onVar) {
  const I = sec(".debug_info"), A = sec(".debug_abbrev"), S = sec(".debug_str");
  if (!I || !A) return;
  const abbrevCache = new Map(), complete = new Map(), pending = [];
  let p = 0;
  const uleb = (B) => { let r = 0, s = 1, c; do { c = B[p++]; r += (c & 0x7f) * s; s *= 128; } while (c & 0x80); return r; };
  const sleb = (B) => { let r = 0, s = 1, c; do { c = B[p++]; r += (c & 0x7f) * s; s *= 128; } while (c & 0x80); return c & 0x40 ? r - s : r; };
  const strs = new Map(), str = (o) => { let v = strs.get(o); if (v === undefined) strs.set(o, (v = cstr(S, o))); return v; };
  for (let cu = 0; cu < I.length;) {
    p = cu;
    const len = I.readUInt32LE(p), ver = I.readUInt16LE(p + 4);
    if (!len) { cu += 4; continue; }
    if (ver !== 4) throw new Error(`DWARF ${ver} at 0x${cu.toString(16)}: only 4 is read here`);
    const abOff = I.readUInt32LE(p + 6), end = cu + 4 + len;
    p += 11;
    let abbrevs = abbrevCache.get(abOff);
    if (!abbrevs) {
      const save = p; p = abOff; abbrevs = new Map(); abbrevCache.set(abOff, abbrevs);
      for (;;) { const code = uleb(A); if (!code) break; const tag = uleb(A), kids = A[p++], at = []; for (;;) { const a = uleb(A), f = uleb(A); if (!a && !f) break; at.push([a, f]); } abbrevs.set(code, { tag, kids, at }); }
      p = save;
    }
    const dies = new Map(), stack = [];
    let unit = null;
    const vars = [];
    while (p < end) {
      const off = p, code = uleb(I);
      if (!code) { stack.pop(); continue; }
      const ab = abbrevs.get(code), d = { off, tag: ab.tag, a: {}, kids: null };
      for (const [an, f0] of ab.at) {
        let f = f0, v;
        if (f === 0x16) f = uleb(I);
        switch (f) {
          case 0x01: v = Number(I.readBigUInt64LE(p)); p += 8; break;
          case 0x0b: v = I[p++]; break;
          case 0x11: v = I[p++] + cu; break;
          case 0x05: v = I.readUInt16LE(p); p += 2; break;
          case 0x12: v = I.readUInt16LE(p) + cu; p += 2; break;
          case 0x06: case 0x17: case 0x10: v = I.readUInt32LE(p); p += 4; break;
          case 0x13: v = I.readUInt32LE(p) + cu; p += 4; break;
          case 0x0e: v = I.readUInt32LE(p); p += 4; if (an === 3 || an === 0x6e) v = str(v); break;
          case 0x07: case 0x14: case 0x20: v = Number(I.readBigUInt64LE(p)); p += 8; break;
          case 0x08: { const e = I.indexOf(0, p); v = I.toString("latin1", p, e); p = e + 1; break; }
          case 0x0d: v = sleb(I); break;
          case 0x0f: v = uleb(I); break;
          case 0x15: v = uleb(I) + cu; break;
          case 0x0c: v = I[p++]; break;
          case 0x19: v = 1; break;
          case 0x0a: { const n = I[p++]; v = I.subarray(p, p + n); p += n; break; }
          case 0x03: { const n = I.readUInt16LE(p); p += 2; v = I.subarray(p, p + n); p += n; break; }
          case 0x04: { const n = I.readUInt32LE(p); p += 4; v = I.subarray(p, p + n); p += n; break; }
          case 0x09: case 0x18: { const n = uleb(I); v = I.subarray(p, p + n); p += n; break; }
          default: throw new Error(`DWARF form 0x${f.toString(16)} not known`);
        }
        d.a[an] = v;
      }
      if (!unit && ab.tag === 0x11) unit = String(d.a[3] || "");
      // subprograms and blocks only carry their static variables; types keep their members
      dies.set(off, d);
      const top = stack[stack.length - 1];
      if (top && [0x13, 0x02, 0x17, 0x01].includes(top.tag)) (top.kids ||= []).push(d);
      if (ab.kids) stack.push(d);
      if (ab.tag === 0x34) vars.push(d);
      if ([0x13, 0x02, 0x17].includes(ab.tag) && d.a[3] && !d.a[0x3c] && !complete.has(d.a[3])) complete.set(d.a[3], { dies, d });
    }
    for (const d of vars) {
      const spec = d.a[0x47] !== undefined ? dies.get(d.a[0x47]) : null, loc = d.a[0x02], ty = d.a[0x49] ?? spec?.a[0x49];
      // DW_OP_addr, sometimes followed by more (a global clang narrowed to a bool: the address, then how to read it)
      if (Buffer.isBuffer(loc) && loc.length >= 9 && loc[0] === 0x03 && ty !== undefined)
        pending.push({ va: Number(loc.readBigUInt64LE(1)), unit, name: d.a[0x6e] || spec?.a[0x6e] || d.a[3] || spec?.a[3], dies, ty, narrow: loc.length > 9 });
    }
    cu = end;
  }
  // a type: { size, ptrs }, by DIE
  const memo = new Map();
  function layout(dies, off, depth = 0) {
    let d = dies.get(off);
    while (d && [0x26, 0x35, 0x16].includes(d.tag)) d = d.a[0x49] !== undefined ? dies.get(d.a[0x49]) : null;
    if (!d || depth > 40) return { size: 0, ptrs: [] };
    if (memo.has(d)) return memo.get(d);
    let r = { size: d.a[0x0b] || 0, ptrs: [] };
    if ([0x0f, 0x10, 0x42, 0x3b].includes(d.tag)) r = { size: 8, ptrs: [[0, 8]] };
    else if (d.tag === 0x01) {
      const el = layout(dies, d.a[0x49], depth + 1);
      let n = 1;
      for (const k of d.kids || []) if (k.tag === 0x21) n *= k.a[0x37] ?? (k.a[0x2f] !== undefined ? k.a[0x2f] + 1 : 0);
      r = { size: el.size * n, ptrs: [] };
      if (el.ptrs.length) for (let i = 0; i < n; i++) for (const [o, w] of el.ptrs) r.ptrs.push([i * el.size + o, w]);
    } else if ([0x13, 0x02, 0x17].includes(d.tag)) {
      if (d.a[0x3c]) { const c = d.a[3] && complete.get(d.a[3]); return c ? layout(c.dies, c.d.off, depth + 1) : r; }
      if (/^(ptr32|PTR32)\b/i.test(d.a[3] || "") && r.size === 4) r.ptrs = [[0, 4]];
      else if (d.tag !== 0x17)   // a union's live member is not known: its words count as numbers
        for (const k of d.kids || []) {
          if (k.tag !== 0x0d && k.tag !== 0x1c || k.a[0x3c] || typeof k.a[0x38] !== "number" || k.a[0x49] === undefined) continue;
          for (const [o, w] of layout(dies, k.a[0x49], depth + 1).ptrs) r.ptrs.push([k.a[0x38] + o, w]);
        }
    }
    memo.set(d, r);
    return r;
  }
  for (const v of pending) onVar(v, layout(v.dies, v.ty));
}

export function readExe(path) {
  const b = readFileSync(path), e = b.readUInt32LE(0x3c), nsec = b.readUInt16LE(e + 6), symp = b.readUInt32LE(e + 12), nsym = b.readUInt32LE(e + 16);
  const opt = e + 24, base = Number(b.readBigUInt64LE(opt + 24)), imageSize = b.readUInt32LE(opt + 56), strs = symp + nsym * 18;
  const sections = [];
  for (let i = 0; i < nsec; i++) {
    const s = opt + b.readUInt16LE(e + 20) + i * 40;
    let name = cstr(b.subarray(s, s + 9 > b.length ? b.length : s + 8), 0);
    if (name[0] === "/") name = cstr(b, strs + Number(name.slice(1)));
    sections.push({ name, vsize: b.readUInt32LE(s + 8), rva: b.readUInt32LE(s + 12), rawSize: b.readUInt32LE(s + 16), raw: b.readUInt32LE(s + 20), ch: b.readUInt32LE(s + 36) });
  }
  const sec = (n) => { const s = sections.find((x) => x.name === n); return s && b.subarray(s.raw, s.raw + Math.min(s.vsize || s.rawSize, s.rawSize)); };
  // the symbol table: every symbol of a loaded section
  const syms = [];
  for (let i = 0; i < nsym; i++) {
    const o = symp + i * 18, secn = b.readInt16LE(o + 12), cls = b[o + 16], aux = b[o + 17];
    if (secn > 0 && (cls === 2 || cls === 3)) {
      const name = b.readUInt32LE(o) ? cstr(b.subarray(o, o + 8), 0) : cstr(b, strs + b.readUInt32LE(o + 4));
      const s = sections[secn - 1];
      if (s && !/^\.debug/.test(s.name) && !/^\.(text|data|bss|rdata|pdata|xdata|refptr)\b/.test(name)) syms.push({ rva: s.rva + b.readUInt32LE(o + 8), name, local: cls === 3, sec: s });
    }
    i += aux;
  }
  syms.sort((x, y) => x.rva - y.rva);
  // the Rust statics' exact sizes: rustc gives each its own input section, .data$NAME / .bss$NAME / .rdata$NAME
  const rust = new Map(), mapFile = path.replace(/\.exe$/i, ".map");
  if (existsSync(mapFile))
    for (const m of readFileSync(mapFile, "latin1").matchAll(/^([0-9a-f]{8,16}) ([0-9a-f]{8,16}) +\d+ +\S*rcgu\.o:\(\.(?:data|bss|rdata)\$?(\S*)\)\r?$/gm))
      if (parseInt(m[2], 16)) rust.set(parseInt(m[1], 16), parseInt(m[2], 16));
  const dwarf = new Map();
  readDwarf(sec, (v, t) => { const rva = v.va - base; if (rva > 0 && rva < imageSize && !dwarf.has(rva)) dwarf.set(rva, { unit: v.unit, size: t.size, ptrs: t.ptrs, name: v.name, narrow: v.narrow }); });
  const objects = [];
  for (let i = 0; i < syms.length; i++) {
    const s = syms[i];
    if (s.sec.name === ".text" || objects.length && objects[objects.length - 1].rva === s.rva && objects[objects.length - 1].sym === s.name) continue;
    let j = i + 1;
    while (j < syms.length && syms[j].rva === s.rva) j++;
    const room = (j < syms.length && syms[j].sec === s.sec ? syms[j].rva : s.sec.rva + s.sec.vsize) - s.rva;
    const dw = dwarf.get(s.rva), m = dw && /[\\/](game|vsdk|modern|experimental)[\\/]([^\\/]+)\.cpp$/.exec(dw.unit);
    // a virtual table or type info: the debug information describes only its first pointer
    // narrow: the compiler keeps the variable in another form (a bool for "was set", one field of a structure); its bytes are not
    // the C++ value, so it is not compared
    const narrow = !!(dw && dw.narrow) || /\.\d+$/.test(s.name);
    const exact = /^_ZT[VIS]/.test(s.name) || narrow ? undefined : dw && dw.size ? dw.size : rust.get(s.rva);
    objects.push({ rva: s.rva, size: exact || room, room, exact: !!exact, sym: s.name, name: normalName(s.name), local: s.local, writable: !!(s.sec.ch & 0x80000000),
      unit: m ? `${m[1]}_${m[2]}` : rust.has(s.rva) ? "rust" : null, ptrs: dw ? dw.ptrs : null, narrow });
  }
  const code = syms.filter((s) => s.sec.name === ".text");
  // <exe>.addr: Sum.exe address, size, this exe's address
  const addrFile = path.replace(/\.exe$/i, ".addr"), addr = [];
  if (existsSync(addrFile))
    for (const m of readFileSync(addrFile, "latin1").matchAll(/^([0-9a-f]+) ([0-9a-f]+) ([0-9a-f]+)/gm)) addr.push({ orig: parseInt(m[1], 16), size: parseInt(m[2], 16) || 1, rva: parseInt(m[3], 16) - base });
  addr.sort((x, y) => x.rva - y.rva);
  const below = (l, rva) => { let lo = 0, hi = l.length; while (lo < hi) { const m = (lo + hi) >> 1; if (l[m].rva <= rva) lo = m + 1; else hi = m; } return lo - 1; };
  const rdata = sections.find((s) => s.name === ".rdata"), text = sections.find((s) => s.name === ".text");
  const cache = new Map();
  // What an address inside the image is: the object that holds it, a function (by its Sum.exe address, else its name), a string
  // literal by its text. null: it has no name.
  function nameOf(rva) {
    if (cache.has(rva)) return cache.get(rva);
    let r = null;
    if (rva >= text.rva && rva < text.rva + text.vsize) {
      // "fn:NAME[+off]" and, when the address table has the address, "@S:ADDR": two tokens of code are the same place when
      // either part is (a C++ function and the Rust or glue function of the same name, or of the same Sum.exe address)
      const i = below(addr, rva), a = i >= 0 ? addr[i] : null, k = below(code, rva);
      if (k >= 0) r = `fn:${normalName(code[k].name)}${rva - code[k].rva ? `+${rva - code[k].rva}` : ""}`;
      if (a && a.rva === rva) r = `${r || "fn:?"}@S:${a.orig.toString(16)}`;
    } else {
      let i = below(objects, rva);
      for (let k = i; k >= 0 && k > i - 8 && !r; k--) {
        const o = objects[k];
        if (/^(alloc_|anon\.|\.L|str\.)/.test(o.sym)) continue;
        if (rva - o.rva >= o.size) continue;
        const inRdata = rva >= rdata.rva && rva < rdata.rva + rdata.vsize;
        // in .rdata a symbol without a known size names only its start, or a slot of a virtual table (an 8-aligned word that
        // holds an address of code): the bytes after a symbol there are often other objects' string literals
        const slot = () => { const q = rdata.raw + rva - rdata.rva, v = Number(b.readBigUInt64LE(q)) - base; return (rva - o.rva) % 8 === 0 && v >= text.rva && v < text.rva + text.vsize; };
        if (o.exact || o.rva === rva || !inRdata || (/^_ZTV/.test(o.sym) && slot())) r = `${o.name}${rva - o.rva ? `+${rva - o.rva}` : ""}`;
      }
      if (!r && rva >= rdata.rva && rva < rdata.rva + rdata.vsize) {
        const at = rdata.raw + rva - rdata.rva, s = cstr(b, at);
        if (/^[\t\n\r\x20-\x7e\x80-\xff]*$/.test(s)) r = JSON.stringify(s);
      }
    }
    cache.set(rva, r);
    return r;
  }
  return { path, base, imageSize, sections, objects, nameOf, file: b };
}
