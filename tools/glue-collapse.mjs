// glue-collapse.mjs: Rust calls Rust directly where a module's C++ glue only passes the call on (round 12's glue pilot,
// 2026-12-20; src/rust/notes/pilots-r12.md).
//
// A module's Rust calls C++ through callbacks (`rs_<m>_cb_*`, `rs_cb_<x>_*`, declared in an `extern "C"` block of its Rust files,
// defined in modern/rust_<m>.cpp). Many of them only call a game function whose C++, in a --rust build, is itself a forwarder to
// another module's Rust. The tool reads a finished link build (objects and the Rust library) and follows each callback through
// the machine code: a hop counts only if the function is one `jmp` to the next symbol (nothing else but padding), so arguments
// and result pass untouched. A chain of such hops that ends in a Rust export makes the callback collapsible.
//
// With --write it then edits the sources:
//   Rust: on the callback's declaration line (no line moves) `#[cfg_attr(feature = "retired_<m>", link_name = "rs_<target>")]`: with the module retired
//         the same declaration binds to the other module's Rust export, so the call no longer enters C++.
//   C++:  the callback's one-line definition goes under `#ifndef RUST_<M>_RETIRED` (adjacent lines share one block). Definitions
//         over several lines are listed for a human.
// Callbacks that C++ also refers to (the harness, check mode) are left alone.
//
// usage: node tools/glue-collapse.mjs BUILDDIR MODULE [--write] [--tsv FILE]
//   BUILDDIR: a finished 64-bit --rust or --retire build (objs.rsp, obj/*.obj, the Rust library). Needs CLANG_DIR.
//   MODULE: the module's file name (ls_common): glue src/decomp/modern/rust_<m>.cpp, Rust src/rust/pathfinding/src/<m>.rs and <m>/.
import { readFileSync, writeFileSync, existsSync, readdirSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, resolve, dirname, basename } from "node:path";
import { fileURLToPath } from "node:url";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), ".."), args = process.argv.slice(2);
const opt = (n) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : null; };
const pos = args.filter((a, i) => !a.startsWith("--") && args[i - 1] !== "--tsv");
const [dirArg, mod] = pos, write = args.includes("--write");
const CLANG = process.env.CLANG_DIR;
if (!dirArg || !mod || !CLANG) { console.error("usage: node tools/glue-collapse.mjs BUILDDIR MODULE [--write] [--tsv FILE] (needs CLANG_DIR)"); process.exit(2); }
const dir = resolve(dirArg), M = mod.toUpperCase();
const tool = (exe, a) => execFileSync(join(CLANG, exe + ".exe"), a, { encoding: "latin1", maxBuffer: 1 << 30 });
const objs = readFileSync(join(dir, "objs.rsp"), "latin1").split(/\r?\n/).map((l) => l.replace(/"/g, "").trim()).filter(Boolean);
const rustLib = objs.find((p) => /\.a$/i.test(p)), glueObj = objs.find((p) => basename(p).toLowerCase() === `modern_rust_${mod}.obj`);
if (!rustLib || !glueObj) { console.error(`no Rust library or no modern_rust_${mod}.obj in ${dir}/objs.rsp`); process.exit(2); }

// Who defines what (functions), and who refers to what.
const defIn = new Map(), rustDef = new Set(), cppUses = new Map(), rustUses = new Set();
const nmLines = (files) => tool("llvm-nm", ["--no-sort", ...files]).split(/\r?\n/);
{
  let cur = null;
  for (const l of nmLines([rustLib])) {
    let m = /^(\S.*):$/.exec(l); if (m) { cur = m[1]; continue; }
    m = /^(?:[0-9a-f]+)?\s+([A-Za-z])\s+(\S+)$/.exec(l); if (!m) continue;
    if (m[1] === "T") rustDef.add(m[2]); else if (m[1] === "U") rustUses.add(m[2]);
  }
  const cpp = objs.filter((p) => /\.obj$/i.test(p));
  for (let i = 0; i < cpp.length; i += 60) {
    const part = cpp.slice(i, i + 60);
    for (const l of nmLines(part)) {
      let m = /^(\S.*\.obj):$/i.exec(l); if (m) { cur = m[1]; continue; }
      m = /^(?:[0-9a-f]+)?\s+([A-Za-z])\s+(\S+)$/.exec(l); if (!m) continue;
      if (m[1] === "T" && !defIn.has(m[2])) defIn.set(m[2], cur);
      if (m[1] === "U") { if (!cppUses.has(m[2])) cppUses.set(m[2], new Set()); cppUses.get(m[2]).add(basename(cur)); }
    }
  }
}

// Disassembly per object, split into functions: [{ op, rel }] without padding.
const asmCache = new Map();
function functionsOf(obj) {
  if (asmCache.has(obj)) return asmCache.get(obj);
  const fns = new Map(); let cur = null;
  for (const l of tool("llvm-objdump", ["-d", "-r", "--no-show-raw-insn", obj]).split(/\r?\n/)) {
    let m = /^[0-9a-f]{8,} <(.+)>:$/.exec(l); if (m) { cur = []; fns.set(m[1], cur); continue; }
    if (!cur) continue;
    m = /^\s+[0-9a-f]+:\s+IMAGE_REL_AMD64_\w+\s+(\S+)/.exec(l); if (m) { if (cur.length) cur[cur.length - 1].rel = m[1]; continue; }
    m = /^\s+[0-9a-f]+:\s+(\S+)\s*(.*)$/.exec(l); if (m && !/^(nop|int3)/.test(m[1])) cur.push({ op: m[1], args: m[2].trim() });
  }
  asmCache.set(obj, fns); return fns;
}
const pureJmp = (body) => body && body.length === 1 && body[0].op === "jmp" && body[0].rel ? body[0].rel : null;

// The module's callbacks: functions of its glue object that its Rust declares.
const rustFiles = [join(repo, "src/rust/pathfinding/src", mod + ".rs"), ...(existsSync(join(repo, "src/rust/pathfinding/src", mod)) ? readdirSync(join(repo, "src/rust/pathfinding/src", mod)).filter((f) => f.endsWith(".rs")).map((f) => join(repo, "src/rust/pathfinding/src", mod, f)) : [])].filter(existsSync);
const declared = new Map();   // name -> file
for (const f of rustFiles) for (const m of readFileSync(f, "latin1").matchAll(/^\s*(?:pub(?:\([a-z]+\))?\s+)?fn\s+(\w+)\s*\(/gm)) declared.set(m[1], f);
const glueFns = functionsOf(glueObj), rows = [];
for (const [name, body] of glueFns) {
  if (!declared.has(name) || !rustUses.has(name)) continue;
  const chain = [name]; let at = name, b = body, why = null, target = null;
  for (let hop = 0; hop < 4; hop++) {
    const next = pureJmp(b);
    if (!next) { why = hop === 0 ? (b.length <= 3 && b[b.length - 1].op === "jmp" ? "adjusts arguments, then jumps" : "own work") : `${at} is not one jmp`; break; }
    chain.push(next);
    if (rustDef.has(next)) { target = next; break; }
    const o = defIn.get(next); if (!o) { why = `${next}: defined nowhere in the C++ (an alias or import)`; break; }
    b = functionsOf(o).get(next); at = next;
    if (!b) { why = `${next}: no body found`; break; }
  }
  if (target && /_cb_|^rs_cb_/.test(target)) { why = "ends in another module's callback"; target = null; }
  const otherCpp = [...(cppUses.get(name) || [])].filter((o) => o !== basename(glueObj));
  if (target && otherCpp.length) { why = `C++ also calls it (${otherCpp.join(", ")})`; target = null; }
  rows.push({ name, target, why, chain, ins: body.length, file: declared.get(name) });
}
const ok = rows.filter((r) => r.target), no = rows.filter((r) => !r.target);
console.log(`${mod}: ${rows.length} callbacks its Rust calls; ${ok.length} collapse (a chain of single jmps into Rust), ${no.length} need a human:`);
const byWhy = new Map(); for (const r of no) { const k = r.why.replace(/^\S+: /, "").replace(/^\S+ is not one jmp/, "a forwarder that is not one jmp").replace(/\(.*\)/, "(...)"); byWhy.set(k, (byWhy.get(k) || 0) + 1); }
for (const [k, n] of [...byWhy].sort((a, b) => b[1] - a[1])) console.log(`  ${String(n).padStart(4)}  ${k}`);
if (opt("--tsv")) writeFileSync(opt("--tsv"), rows.map((r) => [r.name, r.target || "", r.why || "", r.ins, r.chain.join(" > ")].join("\t")).join("\n") + "\n");

if (write) {
  // Rust: one attribute per declaration.
  const feat = `retired_${mod}`, rsEdits = new Map();
  for (const r of ok) {
    const f = r.file, t = rsEdits.get(f) ?? readFileSync(f, "latin1"), nl = t.includes("\r\n") ? "\r\n" : "\n";
    const re = new RegExp(`^([ \\t]*)((?:pub(?:\\([a-z]+\\))?\\s+)?fn\\s+${r.name}\\s*\\()`, "m");
    const m = re.exec(t); if (!m) { console.log(`  Rust declaration of ${r.name} not found`); continue; }
    // On the declaration's own line: no line moves, so a normal build's panic locations (file, line) stay byte for byte.
    const before = t.slice(0, m.index), lineStart = before.lastIndexOf("\n") + 1;
    if (t.slice(lineStart, m.index + m[0].length).includes(`feature = "${feat}"`)) { rsEdits.set(f, t); continue; }
    rsEdits.set(f, before + `${m[1]}#[cfg_attr(feature = "${feat}", link_name = "${r.target}")] ` + t.slice(m.index + m[1].length));
  }
  for (const [f, t] of rsEdits) writeFileSync(f, t, "latin1");
  // C++: one-line definitions under #ifndef RUST_<M>_RETIRED.
  const cppPath = join(repo, "src/decomp/modern", `rust_${mod}.cpp`), raw = readFileSync(cppPath, "latin1"), nl = raw.includes("\r\n") ? "\r\n" : "\n";
  const L = raw.split(/\r?\n/), gone = new Set(ok.map((r) => r.name)), mark = new Array(L.length).fill(false), multi = [];
  for (let i = 0; i < L.length; i++) {
    const m = /^[A-Za-z_][\w\s\*&:<>,]*?\b(\w+)\s*\(/.exec(L[i]); if (!m || !gone.has(m[1]) || /;\s*$/.test(L[i]) && !/\{/.test(L[i])) continue;
    if (/\{.*\}\s*(\/\/.*)?$/.test(L[i])) { mark[i] = true; continue; }
    // over several lines: the head to the first line that is only "}" (the glue's style)
    let j = i + 1; while (j < L.length && j < i + 40 && L[j] !== "}" && !/^[A-Za-z#]/.test(L[j]) || (j < L.length && L[j] !== "}" && /^\s*[\w*&:<>, ]+\)?\s*$/.test(L[j]) && j < i + 4)) j++;
    if (L[j] === "}" && L.slice(i, j).some((x) => x.includes("{"))) { for (let k = i; k <= j; k++) mark[k] = true; i = j; } else multi.push(m[1]);
  }
  const out = []; const guard = `#ifndef RUST_${M}_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly`;
  for (let i = 0; i < L.length; i++) {
    if (mark[i] && (i === 0 || !mark[i - 1]) && L[i - 1] !== guard) out.push(guard);
    out.push(L[i]);
    if (mark[i] && (i + 1 >= L.length || !mark[i + 1]) && L[i + 1] !== "#endif") out.push("#endif");
  }
  if (!raw.includes(guard)) writeFileSync(cppPath, out.join(nl), "latin1");
  console.log(`--write: ${[...rsEdits.keys()].length} Rust files, ${mark.filter(Boolean).length} C++ lines guarded; by hand (several lines): ${multi.join(", ") || "none"}`);
}
