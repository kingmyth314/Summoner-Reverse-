// The data objects of a linked clang exe, for [Debug] GlobalsImage (src/decomp/modern/globals_image.cpp; Rust port
// round 12, step 0 device 6, helper_b, 2026-12-20; src/rust/notes/table_image.md).
//
// usage: node tools/globals-list.mjs EXE [--out FILE]
//   Reads EXE.map (link-build writes it) and writes EXE.globals (or FILE): one line per data object, "rva size unit name",
//   for every symbol in the .data and .bss input sections of the game's and the engine's units (obj/game_*.obj,
//   obj/vsdk_*.obj), and the unmangled symbols of the Rust library's .data and .bss (unit "rust": the data Rust owns
//   under its C name, e.g. char_infos). A symbol's size is the distance to the next symbol of its input section (or the
//   section's end): the map has no sizes. Copy EXE.globals into the test folder beside the exe.
import { readFileSync, writeFileSync } from "node:fs";

const args = process.argv.slice(2);
const exe = args.find((a, i) => !a.startsWith("--") && args[i - 1] !== "--out");
if (!exe) { console.error("usage: node tools/globals-list.mjs EXE [--out FILE]"); process.exit(2); }
const out = args.includes("--out") ? args[args.indexOf("--out") + 1] : exe.replace(/\.exe$/i, ".globals");

const sections = [];   // { addr, size, unit, syms: [{addr, name}] }
let cur = null;
for (const line of readFileSync(exe.replace(/\.exe$/i, ".map"), "latin1").split(/\r?\n/)) {
  const m = /^([0-9a-f]{8,16}) ([0-9a-f]{8,16}) +(\d+) (.*)$/.exec(line);
  if (!m) continue;
  const addr = parseInt(m[1], 16), size = parseInt(m[2], 16), rest = m[4];
  const sec = /^\s{8}(\S.*):\(([^)]+)\)\s*$/.exec(rest);
  if (sec) {
    cur = null;
    if (!/^\.(data|bss)(\$|$)/.test(sec[2])) continue;
    const u = /[\\/]obj[\\/]((?:game|vsdk)_[^\\/]+)\.obj$/.exec(sec[1]);
    const rust = !u && /rcgu\.o\)?$|pathfinding[^\\/]*\.(rlib|a|lib)/.test(sec[1]);
    if (!u && !rust) continue;
    cur = { addr, size, unit: u ? u[1] : "rust", syms: [] };
    sections.push(cur);
    continue;
  }
  if (/^\s{8}\S/.test(rest)) { cur = null; continue; }   // an output section line
  const sym = /^\s{16}(\S.*)$/.exec(rest);
  if (!sym || !cur) continue;
  const name = sym[1].trim().replace(/\s+/g, "_");   // one field: "guard variable for f()::x" -> guard_variable_for_f()::x
  if (/^\.refptr\.|^__imp_|^\.(data|bss)/.test(name)) continue;
  // Rust: only the unmangled (C) names are listed, but every symbol ends the one before it
  const keep = !(cur.unit === "rust" && (/^_ZN|^_R|\$|::| |^__declspec/.test(name) || name.startsWith(".")));
  const last = cur.syms[cur.syms.length - 1];
  if (last && last.addr === addr && last.name === name) continue;   // the map repeats names
  cur.syms.push({ addr, name, keep });
}
const rows = [];
for (const s of sections) {
  const syms = s.syms;
  for (let i = 0; i < syms.length; i++) {
    // aliases at one address: the object's size goes to the first, the others get 0 (still listed, by name)
    let j = i + 1;
    while (j < syms.length && syms[j].addr === syms[i].addr) j++;
    const end = j < syms.length ? syms[j].addr : s.addr + s.size;
    const group = syms.slice(i, j).filter((x) => x.keep);
    if (group.length) rows.push(`${group[0].addr.toString(16)} ${(end - group[0].addr).toString(16)} ${s.unit} ${group[0].name}`);
    for (const x of group.slice(1)) rows.push(`${x.addr.toString(16)} 0 ${s.unit} ${x.name}`);
    i = j - 1;
  }
}
writeFileSync(out, rows.join("\n") + "\n");
console.log(`${rows.length} data objects (${sections.length} sections) -> ${out}`);
