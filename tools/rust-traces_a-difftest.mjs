// The differential test of traces_a's pure part (round 14 stage 1, 2026-12-22; src/rust/notes/traces_a.md): the hashes and
// the number printing of the Rust screen trace, GrTrace and PixTrace writers (src/rust/pathfinding/src/traces_a/out.rs)
// against the C++ writers' own hashers and the C runtime's printf, out of the game.
//
//   node tools/rust-traces_a-difftest.mjs [--cases N (400000)] [--seed S (1)] [--mutate NAME|all]
//
// The C++ side (src/rust/pathfinding/src/traces_a/difftest.cpp) includes extracted.h, which this tool writes from the
// writers' source: struct st_hasher (modern/screen_trace.cpp), struct grt_hasher (modern/gr_trace.cpp) and the picture
// hash of modern_pix_trace_picture (modern/pix_trace.cpp, from its first line to the end of the loop over the cells),
// so a change there is tested without a copy to update. It is built with the 64-bit player build's clang flags, so its
// printf is the game's. The Rust (out.rs alone, traces_a/difftest_root.rs) is compiled with rustc.
// --mutate NAME: the negative control, out.rs copied with one deliberate change (the table below); the named row must
// report differences. --mutate all runs each; exit 0 only if every one is caught.
// Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/traces_a-difftest.
import { mkdirSync, existsSync, writeFileSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "traces_a-difftest");
mkdirSync(out, { recursive: true });
const modern = join(repo, "src", "decomp", "modern");
const tdir = join(repo, "src", "rust", "pathfinding", "src", "traces_a");

// [name, text in out.rs, replacement, the row that must see it]
const MUTANTS = [
  ["g-threshold", "if x < -4 || x >= p as i32 {", "if x < -5 || x >= p as i32 {", "g-float"],
  ["g-exp-digits", "if a < 10 {", "if a < 1 {", "g-float"],
  ["g-trailing", "while m.last() == Some(&b'0') {\n                m = &m[..m.len() - 1];\n            }\n            if m.last() == Some(&b'.') {\n                m = &m[..m.len() - 1];\n            }\n        }\n        o.put(m);\n    }",
    "if m.last() == Some(&b'.') {\n                m = &m[..m.len() - 1];\n            }\n        }\n        o.put(m);\n    }", "g-float"],
  ["nan-ind", "} else if neg && payload == 0 {", "} else if payload == 0 {", "g-float"],
  ["hex-pad", "if width > n {", "if width > n + 1 {", "ints"],
  ["bulk-fold", "h ^= h >> 29;\n            k += 8;", "h ^= h >> 28;\n            k += 8;", "grt_hasher"],
  ["nan-canon", "if (u & 0x7fff_ffff) > 0x7f80_0000 {", "if (u & 0x7fff_ffff) >= 0x7f80_0000 {", "grt_hasher"],
  ["s-max", "while n < max && *t.add(n) != 0 {", "while n + 1 < max && *t.add(n) != 0 {", "st_hasher"],
  ["pix-alpha", "0x00ff_ffff_00ff_ffff", "0xffff_ffff_00ff_ffff", "pix"],
  ["pix-row", "((y as i64 * PT_ROWS as i64) / h as i64) as usize", "((y as i64 * PT_ROWS as i64 + 1) / (h as i64 + 1)) as usize", "pix"],
];

// ---- extracted.h: the C++ writers' own code ----
function between(file, start, end, inclusiveEnd) {
  const t = readFileSync(file, "latin1").replace(/\r\n/g, "\n");
  const a = t.indexOf(start);
  if (a < 0) throw new Error(`${file}: "${start}" not found`);
  const b = t.indexOf(end, a);
  if (b < 0) throw new Error(`${file}: "${end}" not found after "${start}"`);
  return t.slice(a, inclusiveEnd ? b + end.length : b);
}
const st = between(join(modern, "screen_trace.cpp"), "struct st_hasher {", "\n};\n", true);
const grt = between(join(modern, "gr_trace.cpp"), "struct grt_hasher {", "\n};\n", true);
const pixConst = between(join(modern, "pix_trace.cpp"), "enum { PT_COLS", "\nstatic int pt_every", false);
const pixBody = between(join(modern, "pix_trace.cpp"), "    unsigned long long cell[PT_ROWS][PT_COLS], all = PT_H0;", "    if (!pt_file) {", false);
writeFileSync(join(out, "extracted.h"), `// Written by tools/rust-traces_a-difftest.mjs from the writers' source; do not edit.
#pragma once
#include <string.h>
#include <stddef.h>
// modern/screen_trace.cpp
${st}
// modern/gr_trace.cpp
${grt}
// modern/pix_trace.cpp
${pixConst}
static void cpp_pix_hash(const unsigned char *px, int w, int h, bool bottom_up, unsigned long long out_cell[PT_ROWS][PT_COLS],
                         unsigned long long *out_all)
{
${pixBody}
    memcpy(out_cell, cell, sizeof cell);
    *out_all = all;
}
`);

const cargo = findCargo();
if (!cargo) { console.error("rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
function buildRust(root, lib) {
  const r = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "traces_a_dt", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (r.status) { console.error(`rustc failed\n${r.stdout}${r.stderr}`); process.exit(1); }
  return lib;
}
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  "-DFIXED_BUILD", "-DEXPERIMENTAL_BUILD", "-DMODERN_BUILD", "-I", out];
const obj = join(out, "difftest.o");
{
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", join(tdir, "difftest.cpp"), "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed\n${r.stdout}${r.stderr}`); process.exit(1); }
}
function link(lib, tag) {
  const exe = join(out, `traces_a-difftest${tag}.exe`);
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, obj, lib], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return exe;
}
function run(exe, cases) {
  const r = spawnSync(exe, [String(cases), opt("--seed", "1"), join(out, "fprintf.tmp")], { encoding: "latin1", maxBuffer: 1 << 26 });
  const o = (r.stdout || "") + (r.stderr || "");
  if (!/traces_a difftest:/.test(o)) { console.error(`no result (exit ${r.status})\n${o.slice(-3000)}`); process.exit(1); }
  const rows = new Map();
  for (const m of o.matchAll(/^\s+(\S+)\s+(\d+) cases (\d+) differences/gm)) rows.set(m[1], [Number(m[2]), Number(m[3])]);
  return { o, rows };
}

const mut = opt("--mutate");
if (!mut) {
  const exe = link(buildRust(join(tdir, "difftest_root.rs"), join(out, "libtraces_a_dt.a")), "");
  const t0 = Date.now();
  const { o, rows } = run(exe, Number(opt("--cases", "400000")));
  process.stdout.write(o);
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit([...rows.values()].some((r) => r[1]) || !rows.size ? 1 : 0);
}
const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const text = readFileSync(join(tdir, "out.rs"), "utf8").replace(/\r\n/g, "\n");
let missed = 0;
for (const [name, from, to, rowName] of list) {
  if (!text.includes(from)) { console.error(`mutant ${name}: text not found in out.rs`); process.exit(2); }
  writeFileSync(join(out, "mutant_out.rs"), text.replace(from, to));
  writeFileSync(join(out, "mutant_root.rs"), readFileSync(join(tdir, "difftest_root.rs"), "utf8")
    .replace('#[path = "out.rs"]', `#[path = "${join(out, "mutant_out.rs").replace(/\\/g, "/")}"]`));
  const exe = link(buildRust(join(out, "mutant_root.rs"), join(out, "libtraces_a_dt-mutant.a")), "-mutant");
  const { rows } = run(exe, 60000);
  const r = rows.get(rowName);
  const caught = r && r[1] > 0;
  if (!caught) missed++;
  console.log(`mutant ${name}: ${r ? `${r[1]} differences in ${r[0]} ${rowName} cases` : "no row"} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
