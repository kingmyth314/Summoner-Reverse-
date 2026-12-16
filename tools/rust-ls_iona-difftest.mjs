// The differential test of the Rust port's ls_iona module (round 6, 2026-12-16; src/rust/notes/ls_iona.md): the Iona,
// Ikaemosu, catacombs and sewers level scripts, C++ against Rust, on logging mocks of every game function they call
// (src/rust/pathfinding/src/ls_iona/tracetest.cpp). No game files.
//
//   node tools/rust-ls_iona-difftest.mjs [--cases N (20000)] [--seed S (1)] [--mutants] [--no-run]
//
// Two exes from one source:
// - tracetest (RUST_LS_IONA): the 25 hooks and the 9 cutscene ends from random start states; the call logs, the results
//   and the end states must be equal;
// - checktest (RUST_LS_IONA_CHECK): the two compared readers (ls_catacombs_lobj_state, ls_sewerboss_golems_dead)
//   through the real check wrapper of modern/rust_ls_iona.cpp; it must report no difference.
// --mutants then runs both exes once per Rust function (67) with the mutant switch on that function (it returns at
// once): each mutant must be caught (a difference in either exe). The Rust module is compiled alone with rustc
// (src/rust/pathfinding/src/ls_iona/difftest_root.rs, `--cfg ls_iona_mut`), so the test links none of the other
// modules. The game functions and data nothing here defines are generated as stubs (named by a first link; their list
// is written to build/ls_iona-difftest/stubs-*.txt: none of them may be a function the units call). Needs CLANG_DIR
// (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Exit code 0: no difference, every mutant caught.
import { mkdirSync, existsSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "ls_iona-difftest");
mkdirSync(out, { recursive: true });

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libls_iona.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ls_iona", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "--cfg", "ls_iona_mut",
  "-o", lib, join(repo, "src", "rust", "pathfinding", "src", "ls_iona", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

const src = join(repo, "src", "decomp");
const units = ["ionaext", "iona_ext2", "ikaemosu", "ikaemosl2", "ikaemosext", "ikaemosext2", "ikaemosbottomint", "catacombs", "sewers"]
  .map((u) => join(src, "game", `level_script_${u}.cpp`))
  .concat([join(src, "modern", "rust_ls_iona.cpp"), join(repo, "src", "rust", "pathfinding", "src", "ls_iona", "tracetest.cpp")]);

function build(kind, defines) {
  // The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
  const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
    "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
    ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", ...defines].map((d) => `-D${d}`),
    "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
  const dir = join(out, kind);
  mkdirSync(dir, { recursive: true });
  const objs = [];
  for (const u of units) {
    const obj = join(dir, u.replace(/^.*[\\/]/, "").replace(/\.cpp$/, ".o"));
    const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
    if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
    objs.push(obj);
  }
  // Stubs for every symbol nothing here defines: functions (_Z..) a `ret`, data 64 KiB of zeros.
  const exe = join(out, `ls_iona-${kind}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(out, `stubs-${kind}.txt`), stubs.join("\n") + "\n");
  writeFileSync(join(dir, "stubs.s"), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(dir, "stubs.o");
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(dir, "stubs.s"), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  const l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  console.log(`built ${exe} (${stubs.length} stubs: ${fns.length} functions, ${data.length} data)`);
  return exe;
}

const trace = build("trace", ["RUST_LS_IONA"]);
const check = build("check", ["RUST_LS_IONA", "RUST_LS_IONA_CHECK"]);
if (args.includes("--no-run")) process.exit(0);

const cases = opt("--cases", "20000"), seed = opt("--seed", "1");
const t0 = Date.now();
const r1 = spawnSync(trace, [cases, seed], { stdio: "inherit" });
const r2 = spawnSync(check, [cases, seed], { stdio: "inherit" });
console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
let status = r1.status || r2.status ? 1 : 0;

if (args.includes("--mutants")) {
  // Each mutant with fewer cases (the reach is high); caught = a non-zero exit of either exe.
  const mcases = opt("--mutant-cases", "20000");
  const missed = [];
  for (let k = 0; k < 67; k++) {
    const a = spawnSync(trace, [mcases, seed, String(k)], { encoding: "latin1" });
    const b = spawnSync(check, [mcases, seed, String(k)], { encoding: "latin1" });
    const caught = a.status === 1 || b.status === 1;
    const diff = (a.stdout.match(/: (\d+) differences/) || [])[1], cd = (b.stdout.match(/, (\d+) differences/) || [])[1];
    console.log(`mutant ${k}: ${caught ? "caught" : "MISSED"} (trace ${diff} differences, check ${cd})`);
    if (!caught) missed.push(k);
  }
  console.log(`mutants: ${67 - missed.length} of 67 caught${missed.length ? "; missed " + missed.join(", ") : ""}`);
  if (missed.length) status = 1;
}
process.exit(status);
