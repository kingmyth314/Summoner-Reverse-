// The Rust port round 1, combat module (docs/future/rust-port.md, 2026-12-13): the differential test of game/combat.cpp
// against its Rust port (src/rust/pathfinding/src/combat.rs), outside the game. No game files.
//
//   node tools/rust-combat-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--features naive_f32]
// --cpp-unit FILE (2026-12-13): compile FILE instead of game/combat.cpp (tools/rust-mutants.mjs passes a mutated copy).
//
// --features naive_f32 (a negative control): five of combat.rs's float expressions in plain f32; the test must report
// differences (the library goes to its own build folder, so the game's is not touched).
//
// Builds the Rust library (src/rust/pathfinding, all modules), compiles game/combat.cpp and modern/rust_combat.cpp
// with the 64-bit player build's clang flags plus RUST_COMBAT and RUST_COMBAT_CHECK (the check build's hooks and
// comparison), src/rust/pathfinding/difftest/combat/difftest.cpp (stubs for everything the unit calls, over random
// fake worlds, and the driver) and data.c (the globals), links them and runs. Each case calls one of the 58 ported
// functions through its public C++ name and through its Rust export, on the same world and the same CRT rand seed, and
// compares the result, every byte of the fake world and the log of world-changing calls; the compared functions are
// also checked by the glue's own check mode (its "differs" lines are counted). See difftest.cpp.
//
// The library refers to the other modules' C++ (the pathfinding globals and the other round-1 modules' shims), which
// this test does not link: they are left unresolved (lld /force:unresolved); nothing in the test calls them.
//
// Needs CLANG_DIR (llvm-mingw) and cargo (rustup, target x86_64-pc-windows-gnullvm). Output: build/rust-combat-difftest.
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
const features = opt("--features", "");
const lib = cargoBuildRust(repo, { features });
const out = join(repo, "build", "rust-combat-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const dt = join(repo, "src", "rust", "pathfinding", "difftest", "combat");
// The float-relevant flags are the 64-bit build's (tools/link-build.mjs, clangFlags for x64).
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_COMBAT", "RUST_COMBAT_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const units = [opt("--cpp-unit") ? resolve(opt("--cpp-unit")) : join(src, "game", "combat.cpp"), join(src, "modern", "rust_combat.cpp"), join(dt, "difftest.cpp"), join(dt, "data.c")];
const objs = [];
for (const u of units) {
  const obj = join(out, u.replace(/^.*[\\/]/, "").replace(/\.cp*$/, "") + ".o");
  const c = u.endsWith(".c");
  const r = spawnSync(join(CLANG, c ? "clang.exe" : "clang++.exe"), [...flags, ...(c ? ["-std=c11"] : ["-std=c++14"]), "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  objs.push(obj);
}
const exe = join(out, "combat-difftest.exe");
// A first link without /force:unresolved: a symbol our own objects need and nobody defines would become a call to
// address 0, so any undefined symbol referenced from them fails the build; only the library's may stay unresolved.
const l0 = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib], { encoding: "latin1" });
const ours = [...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (.*)\r?\n>>> referenced by [^\n]*\n>>>\s+(\S+\.o):/g)]
  .filter((m) => !/libpathfinding/.test(m[2])).map((m) => `${m[1]} (${m[2]})`);
if (ours.length) { console.error(`undefined symbols referenced by the test's objects:\n  ${[...new Set(ours)].join("\n  ")}`); process.exit(1); }
const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib,
  "-Wl,--Xlink=/force:unresolved"], { encoding: "latin1" });
if (!existsSync(exe) || (l.status && !/force/i.test(l.stderr || ""))) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);
const t0 = Date.now();
const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { stdio: "inherit" });
console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
process.exit(r.status ?? 1);
