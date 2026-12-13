// The differential test of the Rust port's khosani_lab module (round 1, 2026-12-13; src/rust/notes/khosani_lab.md):
// random flipper boards through the real check wrapper (src/decomp/modern/rust_khosani_lab.cpp with
// RUST_KHOSANI_LAB_CHECK), which runs the C++ puzzle of game/level_script_khosani_lab.cpp and the Rust and compares
// the grid, the path buffer, the spline ids and every spline created and freed. No game files.
//
//   node tools/rust-khosani_lab-difftest.mjs [--cases N (100000)] [--seed S (1)] [--mode board|all] [--naive] [--no-run]
//
// --trace builds and runs src/rust/pathfinding/src/khosani_lab/tracetest.cpp instead: the trace-only functions (the
// hooks and the cutscene ends), C++ against Rust, on logging mocks of every game function they call, from random start
// states (--cases default 20000). The call logs (names, arguments, order) and the end states must be equal.
//
// --mode board: only the 33 board cells that hold a flipper are raised (the boards the game can make are a subset);
// all: any of the 40 grid cells (boards the game cannot make; the original's beam can loop for ever on them). --naive builds the Rust with `--cfg kl_naive_f32` (cell_to_world and the distance in
// f32: the "obvious" port), the negative control: it must report differences.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/khosani_lab/difftest_root.rs), so the test
// links none of the other modules. The game functions the unit and the glue refer to but the puzzle never calls are
// generated as stubs (named by a first link). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target.
// Output: build/khosani_lab-difftest. Exit code: the test's (0 = no difference; 3 = the watchdog: a case ran > 5 s).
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
const naive = args.includes("--naive"), traceTest = args.includes("--trace");
const out = join(repo, "build", "khosani_lab-" + (traceTest ? "tracetest" : "difftest") + (naive ? "-naive" : ""));
mkdirSync(out, { recursive: true });

// rustc sits next to cargo.
const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libkhosani_lab.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "khosani_lab", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", ...(naive ? ["--cfg", "kl_naive_f32"] : []),
  "-o", lib, join(repo, "src", "rust", "pathfinding", "src", "khosani_lab", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const src = join(repo, "src", "decomp");
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_KHOSANI_LAB", "RUST_KHOSANI_LAB_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const units = [join(src, "game", "level_script_khosani_lab.cpp"), join(src, "modern", "rust_khosani_lab.cpp"),
  join(repo, "src", "rust", "pathfinding", "src", "khosani_lab", traceTest ? "tracetest.cpp" : "difftest.cpp")];
const objs = [];
for (const u of units) {
  const obj = join(out, u.replace(/^.*[\\/]/, "").replace(/\.cpp$/, ".o"));
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  objs.push(obj);
}

// Stubs for every symbol nothing here defines (the game functions and data the puzzle never touches): a first link
// without them names the undefined symbols (the C runtime and Windows resolve from the libraries); functions (_Z..)
// become a `ret` each, data 4 KiB of zeros each.
const exe = join(out, traceTest ? "khosani_lab-tracetest.exe" : "khosani_lab-difftest.exe");
const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
writeFileSync(join(out, "stubs.s"), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
  "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
const so = join(out, "stubs.o");
const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, "stubs.s"), "-o", so], { encoding: "latin1" });
if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }

const l = link([so]);
if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
console.log(`built ${exe} (${stubs.length} stubs)`);
if (args.includes("--no-run")) process.exit(0);
const t0 = Date.now();
const r = spawnSync(exe, traceTest ? [opt("--cases", "20000"), opt("--seed", "1")] : [opt("--cases", "100000"), opt("--seed", "1"), opt("--mode", "board")], { stdio: "inherit" });
console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
process.exit(r.status ?? 1);
