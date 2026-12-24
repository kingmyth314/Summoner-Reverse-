// Which C runtime functions the Rust crate declares and where (round 15 stage 1, 2026-12-23; the table of
// src/rust/notes/crt_inventory.md). Reads src/rust/pathfinding/src (no build needed): every `fn` inside an `extern "C"`
// block (or its link_name) that llvm-mingw's libucrt.a or libmingwex.a defines, its declaring files and its call sites.
// The stand-alone tests (difftest*, tracetest*) are left out.
//   node tools/crt-inventory.mjs [--lib libpathfinding.a] [--exe GAME.exe] [--md]
// --lib: also marks the functions a built library still refers to (after inlining: sqrt and floor become instructions).
// --exe: the DLL each function is imported from. --md: a Markdown table. Needs CLANG_DIR (llvm-mingw).
import { readFileSync, readdirSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : null; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const tool = (n, a) => spawnSync(join(CLANG, n), a, { encoding: "latin1", maxBuffer: 1 << 29 }).stdout || "";

const crt = new Set();
for (const l of ["libucrt.a", "libmingwex.a"])
  for (const m of tool("llvm-nm.exe", [join(CLANG, "..", "x86_64-w64-mingw32", "lib", l)]).matchAll(/^[0-9a-f]+ [TW] (\S+)$/gm)) crt.add(m[1]);

const crate = join(repo, "src", "rust", "pathfinding", "src");
const found = new Map(); // C name -> { files: Map(file -> calls), sig }
const files = [];
(function walk(d, rel) {
  for (const e of readdirSync(d, { withFileTypes: true })) {
    if (/^(difftest|tracetest)/.test(e.name)) continue;
    if (e.isDirectory()) walk(join(d, e.name), `${rel}${e.name}/`);
    else if (/\.(rs|inc)$/.test(e.name)) files.push([`${rel}${e.name}`, readFileSync(join(d, e.name), "utf8")]);
  }
})(crate, "");
const strip = (t) => t.replace(/\/\*[\s\S]*?\*\//g, "").replace(/\/\/.*$/gm, "");
for (const [name, raw] of files) {
  const t = strip(raw);
  const decl = /extern\s+"(?:C|system)(?:-unwind)?"\s*\{/g;
  let m;
  const mine = new Map(); // Rust name -> C name
  while ((m = decl.exec(t))) {
    let i = decl.lastIndex, d = 1;
    while (d && i < t.length) { if (t[i] === "{") d++; else if (t[i] === "}") d--; i++; }
    for (const f of t.slice(decl.lastIndex, i).matchAll(/((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?(?:safe\s+|unsafe\s+)?fn\s+(\w+)\s*(\([\s\S]*?\)\s*(?:->\s*[^;]+)?);/g)) {
      const c = (f[1].match(/link_name\s*=\s*"([^"]+)"/) || [])[1] || f[2];
      if (!crt.has(c)) continue;
      mine.set(f[2], c);
      if (!found.has(c)) found.set(c, { files: new Map(), sig: `(${f[3].replace(/\s+/g, " ").slice(1)}` });
    }
  }
  // Call sites: this file and the files of its folder (a sys.rs / ffi.rs / defs.rs serves its module).
  const dir = name.includes("/") ? name.slice(0, name.lastIndexOf("/")) : null;
  for (const [r, c] of mine) {
    let n = 0;
    for (const [other, o] of files)
      if (other === name || other.startsWith(`${name.replace(/\.rs$/, "")}/`) || dir && (other.startsWith(`${dir}/`) || other === `${dir}.rs`))
        n += (strip(o).match(new RegExp(`(?<!fn )(?<![\\w.])${r}\\s*\\(`, "g")) || []).length;
    const fs = found.get(c).files;
    fs.set(name, (fs.get(name) || 0) + n);
  }
}
const kept = opt("--lib") && new Set([...tool("llvm-nm.exe", ["-u", opt("--lib")]).matchAll(/^\s*U (\S+)$/gm)].map((m) => m[1]));
const from = new Map();
if (opt("--exe")) {
  let dll = "";
  for (const l of tool("llvm-objdump.exe", ["-p", opt("--exe")]).split("\n")) {
    const d = l.match(/DLL Name: (\S+)/), f = l.match(/^\s+[0-9a-f]+\s+(\w+)\s*$/);
    if (d) dll = d[1]; else if (f) from.set(f[1], dll.replace(/^api-ms-win-crt-|-l1-1-0\.dll$/g, ""));
  }
}
const md = args.includes("--md");
if (md) console.log("| Function | Declared in | Calls | Referred to after optimisation | Imported from |\n|---|---|---|---|---|");
for (const [c, f] of [...found].sort((a, b) => (a[0] < b[0] ? -1 : 1))) {
  const calls = [...f.files.values()].reduce((a, b) => a + b, 0);
  const row = [`\`${c}\``, f.files.size, calls, kept ? (kept.has(c) ? "yes" : "no") : "", from.get(c) || (from.size ? "a wrapper in libucrt.a or not imported" : "")];
  console.log(md ? `| ${row.join(" | ")} |` : `${c.padEnd(18)} ${String(f.files.size).padStart(3)} files ${String(calls).padStart(4)} calls  ${row[3]} ${row[4]}  ${[...f.files].map(([a, n]) => `${a}:${n}`).join(" ")}`);
}
console.log(`${md ? "\n" : ""}${found.size} functions`);
