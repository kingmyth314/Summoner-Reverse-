// The static initialisers of a linked clang exe, in the order they run (Rust port round 12, step 0 device 6, helper_b,
// 2026-12-20; src/rust/notes/table_image.md "The start-up order").
//
// usage: node tools/init-order.mjs EXE [EXE2] [--all]
//   EXE: a link-build exe with its map beside it (EXE.map, as link-build writes it). With EXE2: both lists and the
//   first place they differ (by function name; addresses differ between builds by nature). --all: the whole list even
//   with two exes.
//
// What it reads: the exe's .ctors entries (clang + lld for mingw put every unit's _GLOBAL__sub_I_<unit> pointer in a
// .ctors input section, between lld's __CTOR_LIST__ (-1) and __CTOR_END__ (0)) and the .CRT$XC* entries (MSVC style:
// _initterm(__xc_a, __xc_z) of the mingw CRT; Rust would use .CRT$XCU). Order: the CRT runs .CRT$XCA..XCZ first, in
// address order (_initterm, crtexe.c's pre_cpp_init), then __main runs __do_global_ctors, which calls __CTOR_LIST__
// from its LAST entry to its first (mingw-w64 gccmain.c: "for (i = nptrs; i >= 1; i--)"). So the .ctors list runs in
// reverse link order. (Inferred from mingw-w64's source, not observed by running: see the notes.)
//
// A --retire startup exe (round 15 stage 2, 2026-12-23) has no such entry for the game's units: its WinMain calls the functions of the
// table rs_startup_order (src/rust/pathfinding/src/startup/order.rs). They are listed after the others as kind "rust". Compared with
// an exe that has the C++ slots, an initialiser counts as the start-up functions its unit names (STARTUP_SLOT(x) in src/decomp).
import { readFileSync, existsSync, readdirSync } from "node:fs";
import { join, resolve, dirname, relative } from "node:path";
import { fileURLToPath } from "node:url";

const args = process.argv.slice(2);
const exes = args.filter((a) => !a.startsWith("--"));
if (exes.length < 1 || exes.length > 2) { console.error("usage: node tools/init-order.mjs EXE [EXE2] [--all]"); process.exit(2); }

function pe(buf) {
  const e = buf.readUInt32LE(0x3c), nsec = buf.readUInt16LE(e + 6), opt = e + 24, optSize = buf.readUInt16LE(e + 20);
  const magic = buf.readUInt16LE(opt), base = magic === 0x20b ? buf.readBigUInt64LE(opt + 24) : BigInt(buf.readUInt32LE(opt + 28));
  const secs = [];
  for (let i = 0; i < nsec; i++) {
    const s = opt + optSize + i * 40;
    secs.push({ name: buf.toString("latin1", s, s + 8).replace(/\0.*$/, ""), vsize: buf.readUInt32LE(s + 8), va: buf.readUInt32LE(s + 12), rawSize: buf.readUInt32LE(s + 16), raw: buf.readUInt32LE(s + 20) });
  }
  const wide = magic === 0x20b;
  return { base, wide, read: (rva) => { const s = secs.find((x) => rva >= x.va && rva < x.va + Math.max(x.vsize, x.rawSize)); if (!s) return null; const o = s.raw + rva - s.va; return wide ? buf.readBigUInt64LE(o) : BigInt(buf.readUInt32LE(o)); } };
}

// The lld map: "Address Size Align Out In Symbol"; an input section line names the object and section, a symbol line
// (Out and In empty) one symbol.
function readMap(file) {
  const inputs = [], syms = [];
  for (const line of readFileSync(file, "latin1").split(/\r?\n/)) {
    const m = /^([0-9a-f]{8,16}) ([0-9a-f]{8,16}) +(\d+) (.*)$/.exec(line);
    if (!m) continue;
    const addr = parseInt(m[1], 16), size = parseInt(m[2], 16), rest = m[4];
    const sec = /^\s{8}(\S.*):\(([^)]+)\)\s*$/.exec(rest);
    if (sec) { inputs.push({ addr, size, obj: sec[1], section: sec[2] }); continue; }
    const sym = /^\s{16}(\S.*)$/.exec(rest);
    if (sym) syms.push({ addr, name: sym[1].trim() });
  }
  syms.sort((a, b) => a.addr - b.addr);
  return { inputs, syms };
}
const unitOf = (obj) => (/[\\/]obj[\\/]([^\\/]+)\.obj$/.exec(obj) || [, obj.replace(/^.*[\\/]/, "")])[1];

function list(exe) {
  const mapFile = exe.replace(/\.exe$/i, ".map");
  if (!existsSync(mapFile)) { console.error(`no map beside ${exe} (${mapFile})`); process.exit(2); }
  const { base, wide, read } = pe(readFileSync(exe));
  const { inputs, syms } = readMap(mapFile);
  const exact = new Map(syms.map((s) => [s.addr, s.name]));
  const nameAt = (rva) => exact.get(rva) || (() => { let lo = 0, hi = syms.length; while (lo < hi) { const m = (lo + hi) >> 1; if (syms[m].addr <= rva) lo = m + 1; else hi = m; } return lo ? `${syms[lo - 1].name}+0x${(rva - syms[lo - 1].addr).toString(16)}` : `0x${rva.toString(16)}`; })();
  const step = wide ? 8 : 4;
  const entries = (pred) => {
    const out = [];
    for (const s of inputs.filter(pred).sort((a, b) => a.addr - b.addr))
      for (let o = 0; o + step <= s.size; o += step) {
        const v = read(s.addr + o);
        if (v === null || v === 0n || v === (wide ? 0xffffffffffffffffn : 0xffffffffn)) continue;
        const rva = Number(v - base);
        out.push({ rva, name: nameAt(rva), unit: unitOf(s.obj), section: s.section });
      }
    return out;
  };
  const crt = entries((s) => /^\.CRT\$XC/.test(s.section)).filter((e) => !/^\.CRT\$XC[AZ]$/.test(e.section));
  const ctors = entries((s) => /^\.ctors(\.|$)/.test(s.section)).reverse();
  const rust = [], at = (n) => (syms.find((s) => s.name === n) || {}).addr, table = at("rs_startup_order"), count = at("rs_startup_order_count");
  if (table !== undefined && count !== undefined)
    for (let k = 0, n = Number(read(count) & 0xffffffffn); k < n; k++) {
      const rva = Number(read(table + k * step) - base), names = syms.filter((s) => s.addr === rva).map((s) => s.name);
      rust.push({ rva, name: names.find((x) => /^rs_startup_/.test(x)) || nameAt(rva), names, unit: "startup/order.rs", kind: "rust" });
    }
  return [...crt.map((e) => ({ ...e, kind: "crt" })), ...ctors.map((e) => ({ ...e, kind: "ctors" })), ...rust];
}

const lists = exes.map(list);
const show = (l) => l.forEach((e, i) => console.log(`${String(i).padStart(4)}  ${e.kind.padEnd(5)}  0x${e.rva.toString(16).padStart(8, "0")}  ${e.name}  (${e.unit})`));
if (lists.length === 1) { show(lists[0]); console.log(`${lists[0].length} initialisers`); process.exit(0); }
// One exe with the table, one with slots: the slots' entries become the functions they call.
if (lists.some((l) => l.some((e) => e.kind === "rust"))) {
  const src = resolve(dirname(fileURLToPath(import.meta.url)), "..", "src", "decomp"), slots = new Map();
  for (const f of readdirSync(src, { recursive: true }).map((x) => join(src, x)).filter((x) => /\.cpp$/.test(x))) {
    const m = [...readFileSync(f, "latin1").matchAll(/^STARTUP_SLOT\((\w+)\)/gm)].map((x) => x[1]);
    if (m.length) slots.set(relative(src, f).replace(/[\\/]/g, "_").replace(/\.cpp$/, ""), m);
  }
  lists.forEach((l, i) => { lists[i] = l.flatMap((e) => e.kind === "rust" ? [e] : (slots.get(e.unit) || []).length ? slots.get(e.unit).map((x) => ({ ...e, kind: "rust", name: "rs_startup_" + x })) : [e]); });
}
const [a, b] = lists;
if (args.includes("--all")) { console.log(`== ${exes[0]}`); show(a); console.log(`== ${exes[1]}`); show(b); }
const key = (e) => `${e.kind} ${e.name.replace(/\+0x[0-9a-f]+$/, "")}`;
// The units both exes have, in the order each runs them: the same order is what matters (a --rust exe adds the Rust
// glue units' initialisers, listed apart with the initialiser that runs just before each).
const sa = new Set(a.map(key)), sb = new Set(b.map(key));
const ca = a.filter((e) => sb.has(key(e))), cb = b.filter((e) => sa.has(key(e)));
let i = 0;
while (i < ca.length && key(ca[i]) === key(cb[i])) i++;
const extra = (l, other) => l.map((e, k) => ({ e, k })).filter(({ e }) => !other.has(key(e))).map(({ e, k }) => `${e.name} (${e.unit}; after ${k ? l[k - 1].name : "(first)"})`);
const onlyA = extra(a, sb), onlyB = extra(b, sa);
if (i === ca.length) console.log(`same order of the ${ca.length} initialisers both have (A ${a.length}, B ${b.length})`);
else {
  console.log(`the common initialisers (${ca.length}) differ in order at ${i}:`);
  for (let k = Math.max(0, i - 2); k < Math.min(ca.length, i + 6); k++) console.log(`${String(k).padStart(4)}  A ${ca[k].name} (${ca[k].unit})  |  B ${cb[k].name} (${cb[k].unit})`);
}
if (onlyA.length) console.log(`only in A (${onlyA.length}):\n  ${onlyA.join("\n  ")}`);
if (onlyB.length) console.log(`only in B (${onlyB.length}):\n  ${onlyB.join("\n  ")}`);
process.exit(i === ca.length && !onlyA.length && !onlyB.length ? 0 : 1);
