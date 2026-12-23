// The differential test of round 14's ds_trace writer (stage 1, 2026-12-22; src/rust/notes/ds_trace.md, "Round 14"): the
// DirectSound shims' device log ([Debug] DsTrace) written by the C++ (modern/ds_shims.cpp) and by the Rust
// (src/rust/pathfinding/src/ds_trace.rs) in one run ([Debug] RustTraces=2), out of the game. The driver
// (src/rust/pathfinding/src/ds_trace/difftest.cpp) calls the real shims on this machine's mmio, ACM and DirectSound
// (no sound played), with a multimedia-timer thread refilling a buffer while the main thread reads files, refills a second
// buffer and ends frames and epochs. The two files must be byte-identical; each planted fault ([Debug] RustDsTraceFault=1..3)
// must make them differ; RustTraces=1 has the Rust write the plain name alone and 0 the C++.
//
//   node tools/rust-ds_trace-difftest.mjs [--runs N (12)] [--frames F (400)] [--seed S (1)] [--no-run] [--keep]
//
// Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target; no crate dependency, no download.
// Output: build/ds_trace-difftest (one folder per run; the traces are deleted after each comparison unless --keep).
import { mkdirSync, existsSync, readFileSync, unlinkSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "ds_trace-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const rsDir = join(repo, "src", "rust", "pathfinding", "src");

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libds_trace.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ds_trace", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(rsDir, "ds_trace", "difftest_root.rs")],
  { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags and defines (tools/link-build.mjs), plus the module's define.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_DS_TRACE"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, lang = "clang++.exe") => {
  const r = spawnSync(join(CLANG, lang), [...(lang === "clang.exe" ? flags.filter((f) => !/^-std=|^-f(no-)?(cxx-)?exceptions|sized-dealloc/.test(f)) : flags), "-c", u, "-o", obj],
    { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const objs = [compile(join(src, "modern", "ds_shims.cpp"), join(out, "ds_shims.o")),
  compile(join(rsDir, "ds_trace", "difftest.cpp"), join(out, "difftest.o")),
  compile(join(repo, "src", "link", "x64_stubs.c"), join(out, "x64_stubs.o"), "clang.exe")];
const exe = join(out, "ds_trace-difftest.exe");
const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib, "-ldsound", "-lwinmm",
  "-lmsacm32", "-lole32", "-luser32", "-ldxguid"], { encoding: "latin1" });
if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);

const runs = Number(opt("--runs", "12")), frames = opt("--frames", "400"), seed0 = Number(opt("--seed", "1"));
const keep = args.includes("--keep");
let bad = 0;
const read = (p) => (existsSync(p) ? readFileSync(p) : null);
const drop = (p) => { if (!keep && existsSync(p)) unlinkSync(p); };
function run(tag, traces, fault, last, before, seed) {
  const dir = join(out, tag);
  mkdirSync(join(dir, "agent"), { recursive: true });
  const cpp = join(dir, "agent", "dstrace.txt"), rs = join(dir, "agent", "dstrace.rs.txt");
  if (existsSync(cpp)) unlinkSync(cpp);
  if (existsSync(rs)) unlinkSync(rs);
  const r = spawnSync(exe, [dir, String(traces), String(fault), String(last), String(before), String(seed), frames],
    { encoding: "latin1", timeout: 120000 });
  if (r.status !== 0 && r.status !== 3) { console.log(`${tag}: driver exit ${r.status} ${r.stderr || ""}`); bad++; return null; }
  const res = { a: read(cpp), b: read(rs), device: r.status === 0, log: r.stdout || "" };
  drop(cpp); drop(rs);
  return res;
}
function firstDiff(a, b) {
  const la = a.toString("latin1").split("\n"), lb = b.toString("latin1").split("\n");
  for (let k = 0; k < Math.max(la.length, lb.length); k++)
    if (la[k] !== lb[k]) return `line ${k + 1}: C++ ${JSON.stringify(la[k])} Rust ${JSON.stringify(lb[k])}`;
  return "same lines";
}
function stats(buf) {
  const t = buf.toString("latin1");
  const n = (re) => (t.match(re) || []).length;
  return `${buf.length} bytes, ${n(/\n/g)} lines: ${n(/^E /gm)} E, ${n(/^\d+ b blk m/gm)} blk m, ${n(/^\d+ b blk a/gm)} blk a, ` +
    `${n(/^\d+ b wrt /gm)} wrt, ${n(/^\d+ t /gm)} t, ${n(/^\d+ m /gm)} m`;
}

// Dual mode, fault 0: identical. Window variants: DsTraceLast (0, inside the run), DsTraceBeforeEpoch (0, 1).
for (let k = 0; k < runs; k++) {
  const last = [0, 150, 0, 333][k % 4], before = [0, 0, 1, 1][k % 4], seed = seed0 + k;
  const r = run(`dual${k}`, 2, 0, last, before, seed);
  if (!r) continue;
  if (!r.a || !r.b) { console.log(`dual${k}: a file is missing (C++ ${!!r.a}, Rust ${!!r.b})`); bad++; continue; }
  const same = r.a.equals(r.b);
  if (!same) bad++;
  console.log(`dual${k} (last ${last}, before ${before}, seed ${seed}${r.device ? "" : ", no device"}): ${same ? "identical" : "DIFFER " + firstDiff(r.a, r.b)}; ${stats(r.a)}`);
}
// The planted faults: each must differ.
for (const fault of [1, 2, 3]) {
  const r = run(`fault${fault}`, 2, fault, 0, 0, seed0);
  if (!r || !r.a || !r.b) { bad++; console.log(`fault ${fault}: no files`); continue; }
  const caught = !r.a.equals(r.b);
  if (!caught) bad++;
  console.log(`fault ${fault}: ${caught ? "caught, " + firstDiff(r.a, r.b) : "NOT CAUGHT"}`);
}
// The switch: 0 the C++ writer only, 1 the Rust writer only (both under the plain name; the host log says who opened it).
for (const traces of [0, 1]) {
  const r = run(`traces${traces}`, traces, 0, 0, 0, seed0);
  if (!r) continue;
  const cppOpened = /^ds trace: /m.test(r.log), rsOpened = /^ds trace \(rust\): /m.test(r.log);
  const ok = !!r.a && !r.b && (traces === 0 ? cppOpened && !rsOpened : rsOpened && !cppOpened);
  if (!ok) bad++;
  console.log(`RustTraces=${traces}: dstrace.txt ${r.a ? "written" : "none"} (opened by ${cppOpened ? "C++ " : ""}${rsOpened ? "Rust" : ""}), dstrace.rs.txt ${r.b ? "written" : "none"} -> ${ok ? "ok" : "WRONG"}`);
}
console.log(`ds_trace difftest: ${bad ? bad + " failures" : "all passed"}`);
process.exit(bad ? 1 : 0);
