// The differential test of the Rust GlTrace writer (round 14 stage 1, 2026-12-22; src/rust/notes/gl_trace.md): the real C++
// shims and writer (modern/gl_shims.cpp with RUST_GL_TRACE) and the Rust writer (src/rust/pathfinding/src/gl_trace.rs) on
// random OpenGL calls (src/rust/pathfinding/src/gl_trace/difftest.cpp), each writing its own file, compared byte for byte.
// No game files; OpenGL is opengl32.dll with no context (every call a no-op).
//
//   node tools/rust-gl_trace-difftest.mjs [--seeds N (8)] [--frames F (3000)] [--fmt N (400000)] [--no-run] [--keep]
//
// What it runs, each must pass:
//   - fmt: the Rust %g and %.9g against the C runtime's _snprintf on N doubles (any bits, ties, edges);
//   - per seed, [Debug] RustTraces=2 (both writers, one run): gltrace.txt and gltrace.rs.txt byte-identical, with C lines
//     (GlTraceDumpFrom/To) in half the seeds and GlTraceLast in a quarter;
//   - per seed, RustTraces=0 and RustTraces=1 in two runs: the C++ file of the one and the Rust file of the other identical;
//   - the planted faults [Debug] RustGlTraceFault=1..3 under RustTraces=2: each file pair must differ.
// The Rust module is compiled alone with rustc (gl_trace/difftest_root.rs). It links an exe: run it through the build lock.
// Output: build/gl_trace-difftest (the traces are deleted after each comparison unless --keep).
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
const out = join(repo, "build", "gl_trace-difftest");
mkdirSync(join(out, "agent"), { recursive: true });
const src = join(repo, "src", "decomp");

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const tool = (exe, argv, what) => {
  const r = spawnSync(exe, argv, { encoding: "latin1", maxBuffer: 1 << 28 });
  if (r.status !== 0 && what) { console.error(`${what} failed\n${r.stdout}${r.stderr}`); process.exit(1); }
  return r;
};
const lib = join(out, "libgl_trace.a"), rustDir = join(repo, "src", "rust", "pathfinding", "src", "gl_trace");
tool(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "gl_trace", "--target", RUST_TARGET, "-C", "opt-level=2",
  "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(rustDir, "difftest_root.rs")], "rustc");

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-Wno-c++11-narrowing", "-D_MT",
  "-D_WIN32", "-DWIN32", ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_GL_TRACE"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "vsdk")];
const objs = [[join(src, "modern", "gl_shims.cpp"), "gl_shims.o"], [join(src, "modern", "rust_gl_trace.cpp"), "rust_gl_trace.o"],
  [join(rustDir, "difftest.cpp"), "difftest.o"]].map(([f, o]) => (tool(join(CLANG, "clang++.exe"), [...flags, "-c", f, "-o", join(out, o)], `compile ${f}`), join(out, o)));
const exe = join(out, "gl_trace-difftest.exe");
tool(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib, "-lopengl32", "-lkernel32"], "link");
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);

let bad = 0;
const run = (argv) => spawnSync(exe, argv, { encoding: "latin1", maxBuffer: 1 << 28, cwd: out });
{
  const r = run(["fmt", opt("--fmt", "400000"), "1"]);
  const ok = r.status === 0;
  if (!ok) bad++;
  console.log(`${(r.stdout || "").trim()} -> ${ok ? "ok" : "WRONG"}`);
}
const read = (f) => (existsSync(f) ? readFileSync(f) : null);
const drop = (...fs) => { if (!args.includes("--keep")) for (const f of fs) if (existsSync(f)) unlinkSync(f); };
const lines = (b) => { const t = b.toString("latin1"); return { F: (t.match(/^F /gm) || []).length, C: (t.match(/^C /gm) || []).length, E: (t.match(/^E /gm) || []).length }; };
const firstDiff = (a, b) => {
  const x = a.toString("latin1").split("\n"), y = b.toString("latin1").split("\n");
  for (let i = 0; i < Math.max(x.length, y.length); i++) if (x[i] !== y[i]) return `line ${i + 1}: C++ "${(x[i] || "").slice(0, 120)}" Rust "${(y[i] || "").slice(0, 120)}"`;
  return "same lines";
};
const frames = opt("--frames", "3000");
const seeds = Number(opt("--seeds", "8"));
for (let s = 1; s <= seeds; s++) {
  const last = s % 4 === 0 ? String(400 + s * 37) : "0";
  const [from, to] = s % 2 ? ["5", String(60 + s * 40)] : ["-1", "-1"];
  // dual: one run, both files; the name relative (agent\...) or absolute
  const rel = s % 3 !== 0;
  const name = rel ? `agent\\gl${s}.txt` : join(out, `gl${s}.txt`).replace(/\//g, "\\");
  const cf = join(out, rel ? `agent/gl${s}.txt` : `gl${s}.txt`), rf = cf.replace(/\.txt$/, ".rs.txt");
  const r = run(["trace", String(s), frames, "2", "0", last, from, to, name]);
  const a = read(cf), b = read(rf);
  const ok = r.status === 0 && a && b && a.length > 100 && a.equals(b);
  if (!ok) bad++;
  const n = a ? lines(a) : {};
  console.log(`seed ${s} RustTraces=2 (last ${last}, dump ${from}..${to}, ${rel ? "relative" : "absolute"}): ${(r.stdout || "").trim()}; ` +
    `${a ? a.length : "no"} bytes, F ${n.F} C ${n.C} E ${n.E} -> ${ok ? "identical" : `DIFFERENT (${a && b ? firstDiff(a, b) : `exit ${r.status}`})`}`);
  if (!ok) console.log(r.stderr);
  drop(cf, rf);
  // one writer per run: the C++ alone, then the Rust alone
  const f0 = join(out, `agent/one${s}.txt`);
  run(["trace", String(s), frames, "0", "0", last, from, to, `agent\\one${s}.txt`]);
  const a0 = read(f0);
  drop(f0);
  run(["trace", String(s), frames, "1", "0", last, from, to, `agent\\one${s}.txt`]);
  const b1 = read(f0), extra = existsSync(f0.replace(/\.txt$/, ".rs.txt"));
  const ok1 = a0 && b1 && a0.equals(b1) && !extra;
  if (!ok1) bad++;
  console.log(`seed ${s} RustTraces=0 against 1: ${ok1 ? "identical" : `DIFFERENT (${a0 && b1 ? firstDiff(a0, b1) : "a file is missing"}${extra ? "; a .rs file under 1" : ""})`}`);
  drop(f0);
}
for (const fault of [1, 2, 3]) {
  const cf = join(out, "agent/fault.txt"), rf = join(out, "agent/fault.rs.txt");
  const r = run(["trace", "1", frames, "2", String(fault), "0", "-1", "-1", "agent\\fault.txt"]);
  const a = read(cf), b = read(rf);
  const caught = r.status === 0 && a && b && !a.equals(b);
  if (!caught) bad++;
  console.log(`fault ${fault}: ${caught ? `caught (${firstDiff(a, b)})` : "NOT CAUGHT"}`);
  drop(cf, rf);
}
console.log(bad ? `${bad} checks failed` : "all checks passed");
process.exit(bad ? 1 : 0);
