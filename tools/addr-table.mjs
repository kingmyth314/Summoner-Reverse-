// The 64-bit exe's address table (<exe>.addr), shared by tools/link-build.mjs and tools/spike-build.mjs (the
// inversion spike, src/rust/notes/spike.md; until 2026-12-15 this code was inside link-build). For the in-source
// agent mode (src/decomp/modern/; peek, poke and the call commands take Sum.exe addresses): Sum.exe address, size (up
// to the next sum.symbols entry) and the exe's address of every symbol both builds know, joined through the names
// hybrid-build resolved (build/hybrid-all/hybrid-addrs.txt). lld's MinGW map lists demangled names ("quicksave()",
// "vfx_base::relocate_node(char*, char*)", plain data names) at offsets from the image base; hybrid-build's names are
// MSVC-mangled. Both are reduced to the qualified name without the parameter list, and only names that occur once on
// each side are joined. Addresses are written against the preferred base 0x400000; the agent adds the actual load
// offset.
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

// Returns the number of rows written. aliases: [qualified name, (unused), Rust export name] rows of link-build's
// --retire, whose names exist only as /alternatename aliases (not in the map); each takes the Rust export's address.
export function writeX64AddrTable(repo, mapPath, outPath, aliases = []) {
  const dump = join(repo, "build", "hybrid-all", "hybrid-addrs.txt");
  const byQual = new Map();
  // A file static moved to Rust by the data move (round 13, src/rust/notes/data-move.md) is a public symbol <unit>$_ZL<n><name>:
  // it gets the row of the dump's static of that unit and name.
  const moved = new Map();
  for (const l of readFileSync(mapPath, "latin1").split(/\r?\n/)) {
    const m = /^([0-9a-f]{8}) 00000000 +0 +(game|vsdk)_(\w+)\$_ZL(\d+)(\w+)$/.exec(l);
    if (m && m[5].length === Number(m[4])) moved.set(`${m[3]}\t${m[5]}`, 0x400000 + parseInt(m[1], 16));
  }
  for (const l of readFileSync(mapPath, "latin1").split(/\r?\n/)) {
    const m = /^([0-9a-f]{8}) 00000000 +0 +(.+)$/.exec(l);
    if (!m || m[2].startsWith(".") || m[2].includes("/")) continue;
    const q = m[2].replace(/\(.*$/, "").trim(), va = 0x400000 + parseInt(m[1], 16);
    byQual.set(q, byQual.has(q) && byQual.get(q) !== va ? null : va);
  }
  for (const [q, , rs] of aliases) if (!byQual.has(q) && byQual.get(rs) != null) byQual.set(q, byQual.get(rs));
  // ?name@Scope@Outer@@... -> Outer::Scope::name; ??0X@@ / ??1X@@ -> X::X / X::~X; other special names are skipped.
  const msvcQual = (n) => {
    let special = null, s = n;
    if (s.startsWith("??0")) { special = "ctor"; s = s.slice(3); } else if (s.startsWith("??1")) { special = "dtor"; s = s.slice(3); }
    else if (s.startsWith("?") && !s.startsWith("??") && !s.startsWith("?$")) s = s.slice(1); else return null;
    const end = s.indexOf("@@");
    if (end < 0 || s.slice(0, end).includes("?$")) return null;
    const parts = s.slice(0, end).split("@").reverse();
    if (special) { const cls = parts[parts.length - 1]; parts.push(special === "ctor" ? cls : `~${cls}`); }
    return parts.join("::");
  };
  const starts = readFileSync(join(repo, "symbols", "sum.symbols"), "latin1").split(/\r?\n/).map((l) => /^0x([0-9a-f]+)\s/i.exec(l)).filter(Boolean)
    .map((m) => parseInt(m[1], 16)).sort((a, b) => a - b);
  const nextStart = (a) => { let lo = 0, hi = starts.length; while (lo < hi) { const mid = (lo + hi) >> 1; if (starts[mid] <= a) lo = mid + 1; else hi = mid; } return starts[lo] ?? a + 4; };
  const rows = new Map();
  for (const l of readFileSync(dump, "latin1").split(/\r?\n/)) {
    const [name, stem, a] = l.split("\t");
    if (stem) { const va = moved.get(`${stem}\t${name.replace(/^_/, "")}`), orig = parseInt(a, 16); if (va != null && !rows.has(orig)) rows.set(orig, va); continue; }
    if (!name) continue;   // other file statics are not in the map
    const q = /^[A-Za-z_]/.test(name) ? name : msvcQual(name);   // C names are unmangled on both sides
    const va = q ? byQual.get(q) : null, orig = parseInt(a, 16);
    if (va == null || rows.has(orig)) continue;
    rows.set(orig, va);
  }
  const sorted = [...rows].sort((x, y) => x[0] - y[0]);
  const lines = sorted.map(([o, v], i) => { const next = i + 1 < sorted.length ? sorted[i + 1][0] : o + 4; const size = o < 0x57db40 ? nextStart(o) - o : next - o; return `${o.toString(16)} ${size.toString(16)} ${v.toString(16)}`; });
  writeFileSync(outPath, lines.join("\n") + "\n");
  return lines.length;
}
