// The Rust pilot's differential test (docs/future/rust-port.md, 2026-12-12): builds the Rust library
// (src/rust/pathfinding), the C++ reference of the pathfinding geometry unit (game/unnamed_pfgeom_0x4a4ee0.cpp with
// RUST_PFGEOM, so its functions are cpp_*), the vector unit (vector2::normalize) and src/rust/pathfinding/difftest/difftest.cpp
// with the 64-bit player build's clang flags, links them and runs the comparison. No game files.
//
//   node tools/pfgeom-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--features naive_f32|naive_int]
//   node tools/pfgeom-difftest.mjs --check-wrapper [--features naive_f32]
//
// --check-wrapper builds and runs the check mode itself instead (src/decomp/modern/rust_pfgeom.cpp with
// RUST_PFGEOM_CHECK, src/rust/pathfinding/difftest/checktest.cpp, exp_log printing): with the plain library it must log no
// difference; with --features naive_f32 it must log differences and still return the C++ results.
//
// --features builds the Rust with an experiment feature of the crate (the "obvious" port's f32 arithmetic, or Rust's
// saturating float-to-int conversions), to measure what the test catches; it rebuilds the library, so run a plain
// build afterwards before linking the game.
//
// Needs CLANG_DIR (llvm-mingw) and cargo (rustup, target x86_64-pc-windows-gnullvm). Output: build/pfgeom-difftest.
// Exit code: the test's (0 = no difference).
import { mkdirSync, existsSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { cargoBuildRust } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }

const lib = cargoBuildRust(repo, { features: opt("--features", ""), pfgeomOnly: true });
const out = join(repo, "build", "pfgeom-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
// The float-relevant flags must be the 64-bit build's (tools/link-build.mjs, clangFlags for x64): -ffp-eval-method=double
// and -O2 decide the C++ results the Rust has to match. The defines are the player build's plus RUST_PFGEOM.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_PFGEOM"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const checkWrapper = args.includes("--check-wrapper");
if (checkWrapper) flags.push("-DRUST_PFGEOM_CHECK");
const units = [join(src, "game", "unnamed_pfgeom_0x4a4ee0.cpp"), join(src, "vsdk", "unnamed_vector_0x523f30.cpp"),
  ...(checkWrapper ? [join(src, "modern", "rust_pfgeom.cpp"), join(repo, "src", "rust", "pathfinding", "difftest", "checktest.cpp")]
    : [join(repo, "src", "rust", "pathfinding", "difftest", "difftest.cpp")])];
const objs = [];
for (const u of units) {
  const obj = join(out, u.replace(/^.*[\\/]/, "").replace(/\.cpp$/, ".o"));
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  objs.push(obj);
}
const exe = join(out, checkWrapper ? "pfgeom-checktest.exe" : "pfgeom-difftest.exe");
const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib], { encoding: "latin1" });
if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);
const t0 = Date.now();
const r = spawnSync(exe, checkWrapper ? [] : [opt("--cases", "100000"), opt("--seed", "1")], { stdio: "inherit" });
console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
process.exit(r.status ?? 1);
