// The virtual tables of two 64-bit exes, slot by slot: the function each slot ends at (Rust port round 15 stage 2, 2026-12-23;
// src/rust/notes/objects_r15.md). Not original code.
//   node tools/vtable-diff.mjs OLD.exe NEW.exe [--list] [--fault CLASS:SLOT]
// OLD: a --rust build, whose tables are clang's; NEW: a --retire build, whose tables are Rust statics (object_life/vtables.rs). A slot of
// OLD holds the C++ public function, which jumps to the Rust export, and the retired one holds the export: from each slot the jumps are followed
// (a function whose first instruction is a jump) until a name of the Rust (`rs_...`), and the names at both ends are compared. A name stands
// for all names at its address (the linker folds identical functions).
// Exceptions: `__cxa_pure_virtual` (the C++ runtime's) is the Rust's `pure_virtual`; a destructor with code of its own is the Rust `rs_dtor_<class>`
// or `rs_delete_<class>`; an abstract class's deleting destructor, `ud2` in the C++, is `pure_virtual`. Each is listed as "by rule".
// The type information (slot 1): any address in OLD, 0 in NEW. --fault: compares as if that slot of NEW held its table's first function (the test
// of the test). Needs CLANG_DIR (llvm-nm). Exit 1 on a difference.
import { execFileSync } from "node:child_process"; import { readFileSync } from "node:fs"; import { join } from "node:path";
const argv = process.argv.slice(2), list = argv.includes("--list"), fi = argv.indexOf("--fault"), fault = fi >= 0 ? argv.splice(fi, 2)[1].split(":") : null;
const [oldExe, newExe] = argv.filter((a) => !a.startsWith("--"));
if (!newExe) { console.error("usage: node tools/vtable-diff.mjs OLD.exe NEW.exe [--list] [--fault CLASS:SLOT]"); process.exit(2); }
function read(path) {
  const b = readFileSync(path), e = b.readUInt32LE(0x3c), n = b.readUInt16LE(e + 6), opt = e + 24, base = Number(b.readBigUInt64LE(opt + 24)), secs = [];
  for (let i = 0; i < n; i++) { const s = opt + b.readUInt16LE(e + 20) + i * 40; secs.push({ va: base + b.readUInt32LE(s + 12), size: b.readUInt32LE(s + 8), raw: b.readUInt32LE(s + 20), rs: b.readUInt32LE(s + 16), text: !!(b.readUInt32LE(s + 36) & 0x20000000) }); }
  const sec = (va) => secs.find((s) => va >= s.va && va < s.va + s.size);
  const at = (va) => { const s = sec(va); return s && va - s.va < s.rs ? b.subarray(s.raw + va - s.va) : null; };
  const names = new Map(), tabs = new Map(), all = [];
  for (const l of execFileSync(join(process.env.CLANG_DIR, "llvm-nm.exe"), [path], { encoding: "latin1", maxBuffer: 1 << 29 }).split(/\r?\n/)) {
    const m = /^([0-9a-f]+) (\w) (\S+)$/.exec(l); if (!m) continue;
    const va = parseInt(m[1], 16); if (!names.has(va)) names.set(va, new Set()); names.get(va).add(m[3]); all.push(va);
    if (/^_ZTV/.test(m[3])) tabs.set(m[3], va);
  }
  all.sort((x, y) => x - y);
  const isCode = (va) => !!sec(va)?.text;
  const nameSet = (va) => [...(names.get(va) || [])];
  function end(va) {
    for (let i = 0; i < 12; i++) {
      const ns = nameSet(va); if (ns.some((x) => /^rs_/.test(x) || /pure_virtual/.test(x))) break;
      const c = at(va); if (!c) break;
      if (c[0] === 0xe9) va = va + 5 + c.readInt32LE(1); else if (c[0] === 0xeb) va = va + 2 + c.readInt8(1); else break;
    }
    return { va, names: nameSet(va), ud2: at(va)?.readUInt16LE(0) === 0x0b0f };
  }
  const table = (sym) => { const va = tabs.get(sym), next = all.find((x) => x > va), f = []; for (let p = va + 16; p < (next ?? va + 16); p += 8) { const v = Number(at(p).readBigUInt64LE(0)); if (!isCode(v)) break; f.push(v); } const w = (o) => Number(at(va + o).readBigUInt64LE(0)); return { off: w(0), ti: w(8), f }; };
  return { tabs, table, end };
}
const A = read(oldExe), B = read(newExe); let bad = 0, slots = 0, rule = 0;
const cls = (s) => s.replace(/^_ZTV\d+/, "");
// X_ol_cpp: the reference classes of object_life (the C++ constructors kept for the check build), not in a retired exe
const game = [...A.tabs.keys()].filter((s) => /^_ZTV\d/.test(s) && !/_ol_cpp$/.test(s)).sort();
for (const s of game) {
  if (!B.tabs.has(s)) { console.log(`${cls(s)}: no table in ${newExe}`); bad++; continue; }
  const a = A.table(s), b = B.table(s), why = [];
  if (fault && fault[0] === cls(s)) b.f[+fault[1]] = +fault[1] ? b.f[0] : b.f[1] ?? b.f[0] + 1;
  if (a.off || b.off) why.push(`offset to top ${a.off} / ${b.off}`);
  if (!a.ti || b.ti) why.push(`type information ${a.ti.toString(16)} / ${b.ti.toString(16)}`);
  if (a.f.length !== b.f.length) why.push(`${a.f.length} slots / ${b.f.length}`);
  for (let i = 0; i < Math.max(a.f.length, b.f.length); i++) {
    if (!a.f[i] || !b.f[i]) continue;
    slots++;
    const x = A.end(a.f[i]), y = B.end(b.f[i]), same = x.names.filter((n) => y.names.includes(n) && /^rs_/.test(n)); let ok = same.length > 0, by = "";
    if (!ok && y.names.some((n) => /pure_virtual/.test(n)) && (x.ud2 || x.names.includes("__cxa_pure_virtual"))) ok = by = "pure virtual";
    if (!ok && x.names.some((n) => new RegExp(`^_ZN\\d+${cls(s)}D[012]Ev$`).test(n) && y.names.includes(`rs_${/D0Ev$/.test(n) ? "delete" : "dtor"}_${cls(s)}`))) ok = by = "destructor";
    if (by) rule++;
    if (!ok) why.push(`slot ${i}: ${x.names.join("=") || x.va.toString(16)} / ${y.names.join("=") || y.va.toString(16)}`);
    if (list) console.log(`  ${cls(s)} ${i}: ${same[0] ?? `${x.names[0]} / ${y.names[0]}`}${by ? ` (by rule: ${by})` : ""}${ok ? "" : "  DIFFERS"}`);
  }
  if (why.length) { bad++; console.log(`${cls(s)}: ${why.join("; ")}`); }
}
for (const s of B.tabs.keys()) if (/^_ZTV\d/.test(s) && !A.tabs.has(s)) { bad++; console.log(`${cls(s)}: only in ${newExe}`); }
console.log(`${game.length} tables, ${slots} slots (${rule} by rule); ${bad} tables differ`);
process.exit(bad ? 1 : 0);
