// The differential test of the Rust OpenGL shims (round 14 stage 2, gl2, 2026-12-22; src/rust/notes/gl_host.md): the real C++
// shims (modern/gl_shims.cpp with RUST_HOST_GL) and the Rust ones (src/rust/pathfinding/src/host_gl.rs) drawing the same random
// frames into a real OpenGL context of a hidden window (src/rust/pathfinding/src/host_gl/difftest.cpp), [Debug] RustHost=0 in
// one run and 1 in another; every frame read back and hashed. No game files.
//
//   node tools/rust-host_gl-difftest.mjs [--seeds N (6)] [--frames F (300)] [--no-run] [--keep]
//
// What it runs, each must pass:
//   - per seed: RustHost=0 twice (the driver is repeatable: else nothing below means anything), then RustHost=1: the frames'
//     lines (pixels, query answers, the check-mode replays: 0 differences and no pixel changed by a replay) identical, and the
//     C++ GlTrace files of the two hosts identical (the trace is recorded before the call in both);
//   - the planted faults [Debug] RustGlFault=1..3 under RustHost=1: the pixels must differ and GlTrace must not (the faults are
//     in the forwarding only); under RustHost=0 the key changes nothing.
// The Rust module is compiled alone with rustc (host_gl/difftest_root.rs), with windows-sys from a cargo build of the crate
// (any build/*/x86_64-pc-windows-gnullvm/release/deps: run a --rust link-build first). It links an exe: run it through the
// build lock. Output: build/host_gl-difftest (the files are deleted after each comparison unless --keep).
import { mkdirSync, existsSync, readFileSync, unlinkSync, readdirSync, statSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "host_gl-difftest");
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
// windows-sys as the crate's cargo builds compiled it (the newest rlib of any build folder; the same toolchain). Cargo 1.100 keeps
// each package's output in release/build/<package>/<hash>/out, older ones in release/deps: every folder with an rlib is given to -L.
const rlibs = [];
const walk = (d, depth) => {
  let es = [];
  try { es = readdirSync(d, { withFileTypes: true }); } catch { return; }
  for (const e of es) {
    const p = join(d, e.name);
    if (e.isDirectory() && depth < 5) walk(p, depth + 1);
    else if (/^lib(windows_sys|windows_link)-.*\.rlib$/.test(e.name)) rlibs.push({ p, dir: d, sys: e.name.startsWith("libwindows_sys"), t: statSync(p).mtimeMs });
  }
};
for (const d of readdirSync(join(repo, "build"))) walk(join(repo, "build", d, RUST_TARGET, "release"), 0);
const wsys = rlibs.filter((r) => r.sys).sort((x, y) => y.t - x.t)[0];
if (!wsys) { console.error("no windows-sys rlib under build/*/" + RUST_TARGET + "/release: build --rust first"); process.exit(2); }
const sameBuild = wsys.dir.split(RUST_TARGET)[0];      // the rlibs of the same cargo target folder only
const libDirs = [...new Set(rlibs.map((r) => r.dir))].filter((d) => d.startsWith(sameBuild));
const rustDir = join(repo, "src", "rust", "pathfinding", "src", "host_gl");
// Two exes since round 15 (harness_r15.md): both hosts and both GlTrace writers, and the --retire form (host_gl, gl_trace: the Rust alone).
const buildExe = (tag, retired) => {
const lib = join(out, `libhost_gl-${tag}.a`);
tool(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "host_gl", "--target", RUST_TARGET, "-C", "opt-level=2",
  "-C", "panic=abort", "-C", "codegen-units=1", "--extern", `windows_sys=${wsys.p}`, ...libDirs.flatMap((d) => ["-L", `dependency=${d}`]),
  ...(retired ? ["--cfg", 'feature="retired_host_gl"', "--cfg", 'feature="retired_gl_trace"'] : []), "-o", lib, join(rustDir, "difftest_root.rs")], "rustc");

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's (since round 15 with
// RUST_GL_TRACE: HOST_GL_TRACES picks the writers).
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-Wno-c++11-narrowing", "-D_MT",
  "-D_WIN32", "-DWIN32", ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_HOST_GL", "RUST_GL_TRACE", ...(retired ? ["RUST_HOST_GL_RETIRED", "RUST_GL_TRACE_RETIRED"] : [])].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "vsdk")];
const objs = [[join(src, "modern", "gl_shims.cpp"), `gl_shims-${tag}.o`], [join(src, "modern", "rust_gl_trace.cpp"), `rust_gl_trace-${tag}.o`], [join(rustDir, "difftest.cpp"), `difftest-${tag}.o`]]
  .map(([f, o]) => (tool(join(CLANG, "clang++.exe"), [...flags, "-c", f, "-o", join(out, o)], `compile ${f}`), join(out, o)));
const exe = join(out, `host_gl-difftest-${tag}.exe`);
tool(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib, "-lopengl32", "-lgdi32", "-luser32", "-lkernel32"], "link");
console.log(`built ${exe}`);
return exe;
};
const exe = buildExe("both", false), exeRetired = buildExe("retired", true);
if (args.includes("--no-run")) process.exit(0);

let bad = 0;
const read = (f) => (existsSync(f) ? readFileSync(f) : null);
const drop = (...fs) => { if (!args.includes("--keep")) for (const f of fs) if (existsSync(f)) unlinkSync(f); };
const firstDiff = (a, b) => {
  if (!a || !b) return "a file is missing";
  const x = a.toString("latin1").split("\n"), y = b.toString("latin1").split("\n");
  for (let i = 0; i < Math.max(x.length, y.length); i++) if (x[i] !== y[i]) return `line ${i + 1}: "${(x[i] || "").slice(0, 110)}" / "${(y[i] || "").slice(0, 110)}"`;
  return "same lines";
};
const frames = opt("--frames", "300");
// one run: [lines, trace, status, stdout]
const run = (seed, host, fault, tag, traces = 0, x = exe) => {
  const o = join(out, `${tag}.txt`), t = join(out, "agent", `${tag}.gl.txt`), t2 = join(out, "agent", `${tag}.gl.rs.txt`);
  drop(o, t, t2);
  const r = spawnSync(x, [String(seed), frames, String(host), String(fault), o, `agent\\${tag}.gl.txt`], { encoding: "latin1", cwd: out, env: { ...process.env, HOST_GL_TRACES: String(traces) } });
  const res = { lines: read(o), trace: read(t), twin: read(t2), status: r.status, say: ((r.stdout || "") + (r.stderr || "")).trim() };
  drop(o, t, t2);
  return res;
};
const stats = (b) => {
  if (!b) return "no lines";
  const t = b.toString("latin1"), lit = [...t.matchAll(/ lit (\d+)/g)].map((m) => +m[1]);
  return `${t.split("\n")[0]}; ${lit.length} frames, ${lit.filter((n) => n > 0).length} with lit pixels, max ${Math.max(0, ...lit)}, ` +
    `${(t.match(/^R /gm) || []).length} replays`;
};
const seeds = Number(opt("--seeds", "6"));
for (let s = 1; s <= seeds; s++) {
  const a = run(s, 0, 0, `s${s}-h0`), a2 = run(s, 0, 0, `s${s}-h0b`), b = run(s, 1, 0, `s${s}-h1`);
  const rep = a.status === 0 && a2.status === 0 && a.lines && a2.lines && a.lines.equals(a2.lines) && a.trace && a2.trace && a.trace.equals(a2.trace);
  const same = rep && b.status === 0 && b.lines && a.lines.equals(b.lines);
  const tsame = rep && b.trace && a.trace.equals(b.trace);
  if (!rep || !same || !tsame) bad++;
  console.log(`seed ${s}: ${stats(a.lines)}; GlTrace ${a.trace ? a.trace.length : "no"} bytes; ${a.say}`);
  console.log(`  RustHost=0 twice: ${rep ? "identical" : `NOT REPEATABLE (${firstDiff(a.lines, a2.lines)}; ${a.say} / ${a2.say})`}; ` +
    `0 against 1: frames ${same ? "identical" : `DIFFERENT (${firstDiff(a.lines, b.lines)}; ${b.say})`}, GlTrace ${tsame ? "identical" : `DIFFERENT (${firstDiff(a.trace, b.trace)})`}`);
}
// Round 15 (harness_r15.md): the Rust writer fed by the Rust shims (RustTraces 1, 2), and the --retire form.
for (let s = 1; s <= Math.min(seeds, 3); s++) {
  const a = run(s, 1, 0, "t0"), b = run(s, 1, 0, "t1", 1), c = run(s, 1, 0, "t2", 2), d = run(s, 1, 0, "tr", 1, exeRetired), h = run(s, 0, 0, "th", 2);
  const eq = (x, y) => !!(x && y && x.equals(y));
  const pix = (l) => l && Buffer.from(l.toString("latin1").replace(/ answers \w+/g, ""), "latin1");   // (a replay's answers are not in the retired form)
  const checks = { "RustTraces=1 against 0": eq(a.trace, b.trace) && eq(a.lines, b.lines), "=2, the twin": eq(c.trace, c.twin) && eq(a.trace, c.trace), "=2 under RustHost=0": eq(h.trace, h.twin),
    "retired: GlTrace": eq(a.trace, d.trace), "retired: pixels": eq(pix(a.lines), pix(d.lines)) };
  for (const v of Object.values(checks)) if (!v) bad++;
  console.log(`writers, seed ${s}: ${Object.entries(checks).map(([k, v]) => `${k} ${v ? "identical" : "DIFFERENT"}`).join("; ")}${eq(a.trace, d.trace) ? "" : ` (${firstDiff(a.trace, d.trace)}; ${d.say})`}`);
}
{
  const ref = run(1, 0, 0, "fault-ref");
  for (const fault of [1, 2, 3]) {
    const f1 = run(1, 1, fault, `fault${fault}`), f0 = run(1, 0, fault, `fault${fault}-h0`);
    const caught = ref.lines && f1.lines && !ref.lines.equals(f1.lines);
    const traceSame = ref.trace && f1.trace && ref.trace.equals(f1.trace);
    const h0same = ref.lines && f0.lines && ref.lines.equals(f0.lines);
    if (!caught || !traceSame || !h0same) bad++;
    console.log(`fault ${fault}: RustHost=1 ${caught ? `caught (${firstDiff(ref.lines, f1.lines)})` : "NOT CAUGHT"}; GlTrace ${traceSame ? "unchanged (forwarding only)" : "CHANGED"}; ` +
      `RustHost=0 ${h0same ? "unchanged" : "CHANGED"}`);
  }
}
console.log(bad ? `${bad} checks failed` : "all checks passed");
process.exit(bad ? 1 : 0);
