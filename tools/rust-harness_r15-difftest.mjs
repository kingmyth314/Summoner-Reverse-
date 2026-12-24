// The differential test of round 15's harness lane (2026-12-23; src/rust/notes/harness_r15.md): rand / srand and their accessor (five
// threads, before and after the side is known, the callers' log), the save screen's clock and the file dates, the alloc note
// (FillAlloc, AllocTrace), HostTrace, the DirectSound shims' handle table (also past its 512 slots) and the 51 sound hooks, the Rust
// against the real modern/repro.cpp, host_trace.cpp, ds_shims.cpp and sound_trace.cpp, out of the game.
//
//   node tools/rust-harness_r15-difftest.mjs [--seeds N (4)] [--count N (4000)] [--no-run]
//
// Each run is a process in its own folder with its own summonerfix.ini. Per seed: side 0 (RustTraces=0, RustHarness=0: the C++), side
// 1 (the Rust), side 2 (both; every trace's .rs twin byte-identical, 0 differences counted) and the exe of the --retire form (no C++
// instrument linked) must write the same files. Then the planted faults, each of which must show. Needs CLANG_DIR and rustc; no crate,
// no download. Output: build/h15-difftest. Run it through the build lock.
import { mkdirSync, existsSync, readFileSync, writeFileSync, copyFileSync, readdirSync, unlinkSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const out = join(repo, "build", "h15-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp"), rs = join(repo, "src", "rust", "pathfinding", "src");
const tool = (exe, a, what) => { const r = spawnSync(exe, a, { encoding: "latin1", maxBuffer: 1 << 26 }); if (r.status !== 0) { console.error(`${what} failed\n${r.stdout}${r.stderr}`.slice(0, 6000)); process.exit(1); } };
const defines = ["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_DS_TRACE", "RUST_HOST_DS", "RUST_TRACES_B",
  "RUST_REPRO_HOST", "RUST_HARNESS"];
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing", "-fno-exceptions",
  "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-w", "-D_MT", "-D_WIN32", "-DWIN32", ...defines.map((d) => "-D" + d),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
function build(tag, retired) {
  const lib = join(out, `libh15-${tag}.a`);
  const features = ["search", "repro_host", "traces_b", "ds_trace", "host_ds", ...(retired ? ["retired_harness", "retired_traces_b", "retired_host_ds", "retired_ds_trace"] : [])];
  tool(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "h15", "--target", RUST_TARGET, "-C", "opt-level=2", "-C", "panic=abort",
    "-C", "codegen-units=1", "-A", "warnings", ...features.flatMap((f) => ["--cfg", `feature="${f}"`]), "-o", lib, join(rs, "repro_host", "difftest_root.rs")], "rustc");
  const more = retired ? ["-DRUST_HARNESS_RETIRED", "-DRUST_TRACES_B_RETIRED", "-DRUST_HOST_DS_RETIRED", "-DRUST_DS_TRACE_RETIRED"] : ["-DREPRO_HOST_ONLY"];
  const objs = [];
  const cc = (f, x = "clang++.exe") => {
    const o = join(out, `${f.split(/[\\/]/).pop().replace(/\.\w+$/, "")}-${tag}.o`);
    tool(join(CLANG, x), [...(x === "clang.exe" ? flags.filter((q) => !/exceptions|sized/.test(q)) : [...flags, "-std=c++14"]), ...more, "-c", f, "-o", o], "clang " + f);
    objs.push(o);
  };
  cc(join(rs, "repro_host", "difftest.cpp"));
  if (!retired) for (const u of ["repro", "ds_shims", "sound_trace"]) cc(join(src, "modern", u + ".cpp"));
  cc(join(src, "modern", "host_trace.cpp"));      // the variadic front stays while a C++ host calls it
  cc(join(repo, "src", "link", "x64_stubs.c"), "clang.exe");
  const exe = join(out, `h15-${tag}.exe`);
  tool(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-Wl,--gc-sections", "-o", exe, ...objs, lib, "-ldsound", "-lwinmm", "-lmsacm32", "-lole32",
    "-luser32", "-ldxguid", "-luuid"], "link " + tag);
  return exe;
}
const exe = build("both", false), retired = build("retired", true);
console.log("built the two exes");
if (args.includes("--no-run")) process.exit(0);

let bad = 0;
const count = opt("--count", "4000");
function run(name, x, seed, side, more = {}) {
  const dir = join(out, name);
  mkdirSync(dir, { recursive: true });
  for (const d of ["agent", "out"]) if (existsSync(join(dir, d))) for (const f of readdirSync(join(dir, d))) unlinkSync(join(dir, d, f));
  copyFileSync(x, join(dir, "t.exe"));
  const keys = { RustTraces: side, RustHarness: side, FixedFrameTime: "1/60", AllocTrace: 1, FillAlloc: "0xcd", HostTrace: 1, SoundTrace: 1, SoundTraceBeforeEpoch: 1, DsTrace: 1, ...more };
  writeFileSync(join(dir, "summonerfix.ini"), "[Debug]\r\n" + Object.entries(keys).map(([k, v]) => `${k}=${v}\r\n`).join(""));
  const r = spawnSync(join(dir, "t.exe"), [String(seed), count], { cwd: dir, encoding: "latin1", timeout: 300000 });
  if (r.status !== 0) { console.log(`${name}: exit ${r.status} ${r.stdout}${r.stderr}`); bad++; }
  const files = {};
  for (const d of ["agent", "out"]) if (existsSync(join(dir, d))) for (const f of readdirSync(join(dir, d))) if (f !== "dstrace.txt" && f !== "dstrace.rs.txt") { if (files[f]) { console.log(`two files named ${f}`); bad++; } files[f] = readFileSync(join(dir, d, f)); }
  unlinkSync(join(dir, "t.exe"));
  return { files, text: (r.stdout || "").trim() };
}
function first(a, b) {
  const x = a.toString("latin1").split("\n"), y = b.toString("latin1").split("\n");
  for (let k = 0; k < Math.max(x.length, y.length); k++) if (x[k] !== y[k]) return `line ${k + 1}: ${JSON.stringify(x[k])} / ${JSON.stringify(y[k])}`;
  return "same";
}
function differ(a, b, skipTwins = true) {
  const names = [...new Set([...Object.keys(a.files), ...Object.keys(b.files)])].filter((f) => !(skipTwins && /\.rs\.txt$/.test(f)));
  return names.filter((f) => !a.files[f] || !b.files[f] || !a.files[f].equals(b.files[f])).map((f) => `${f}: ${a.files[f] && b.files[f] ? first(a.files[f], b.files[f]) : "missing on one side"}`);
}
const say = (what, d) => { if (d.length) bad++; console.log(`${what}: ${d.length ? "DIFFER\n  " + d.slice(0, 6).join("\n  ") : "identical"}`); };
for (let seed = 1; seed <= Number(opt("--seeds", "4")); seed++) {
  const c = run("side0", exe, seed, 0), r = run("side1", exe, seed, 1), b = run("side2", exe, seed, 2);
  console.log(`seed ${seed}: ${Object.entries(c.files).map(([f, t]) => `${f} ${t.length}`).join(", ")}`);
  say("  the C++ against the Rust", differ(c, r));
  say("  the C++ against both", differ(c, b));
  const twins = Object.keys(b.files).filter((f) => /\.rs\.txt$/.test(f));
  say(`  both: the twins (${twins.join(" ")})`, twins.length === 3 ? twins.filter((f) => !b.files[f].equals(b.files[f.replace(".rs", "")] || Buffer.alloc(0))).map((f) => f + ": " + first(b.files[f.replace(".rs", "")], b.files[f])) : ["not three twins"]);
  console.log("  " + b.text.replace(/\r?\n/g, "\n  "));
  if (!/rand compared [1-9]\d*, differences 0; clock compared [1-9]\d*, differences 0/.test(b.text) || !/, 0 of 256 entries differ, 0 empty, callers told apart/.test(b.text)) { console.log("  the comparison inside the exe: WRONG"); bad++; }
  const c8 = run("side0-8", exe, seed, 0, { TestNoGone: 1 }), t = run("retired", retired, seed, 1);
  say("  the C++ against the --retire form (without the eight hooks that leave)", differ(c8, t));
}
const ref = run("side0", exe, 1, 0);
for (const [k, v, file] of [["RustHarnessFault", 1, "rand.txt"], ["RustHarnessFault", 2, "hosttrace.txt"], ["RustHarnessFault", 3, "alloctrace.txt"], ["RustHarnessFault", 4, "clock.txt"],
  ["RustHarnessFault", 5, "soundtrace.txt"], ["RustDsTraceFault", 4, "handles.txt"]]) {
  const d = differ(ref, run("fault", exe, 1, 1, { [k]: v })), hit = d.find((l) => l.startsWith(file));
  if (!hit) bad++;
  console.log(`fault ${k}=${v}: ${hit ? "caught, " + hit : "NOT CAUGHT in " + file}${d.length > 1 ? ` (${d.length} files)` : ""}`);
}
console.log(`harness_r15 difftest: ${bad ? bad + " failures" : "all passed"}`);
process.exit(bad ? 1 : 0);
