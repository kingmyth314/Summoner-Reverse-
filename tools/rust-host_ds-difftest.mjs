// The differential test of round 14 stage 2's ds lane (ds2, 2026-12-22; src/rust/notes/ds_host.md): the DirectSound, ACM, mmio and
// timer shims of the Rust host (src/rust/pathfinding/src/host_ds.rs) against the C++ host (modern/ds_shims.cpp, RUST_HOST_DS) in one
// exe, [Debug] RustHost=0 against 1, out of the game, on this machine's real devices (no sound played). The driver
// (src/rust/pathfinding/src/host_ds/difftest.cpp) makes every shim's call, the 3D buffer, the listener, the property set, ACM's
// enumeration and drivers, a WAV file's chunks, a slot that is not shimmed, and frames and epochs.
//
//   node tools/rust-host_ds-difftest.mjs [--runs N (8)] [--frames F (300)] [--seed S (1)] [--fmt N (200000)] [--no-run] [--keep]
//
// Parts: 1 the number words (%.9g, %lld, 0x%llx, %p, %016llx) against the C runtime; 2 the method tables against vsdk/snd/ds.h,
// slot by slot by method name; 3 deterministic runs (one thread): the device log of RustHost=0 and 1 byte-identical, with and
// without [Debug] DsReadBack, and each host's RustTraces=2 pair identical; 4 the planted faults [Debug] RustDsFault=1..3, each
// caught by the log (1 and 3 are in the forwarding only: 1 by DsReadBack, 3 by the data hashes); 5 runs with the timer thread
// (real time: each RustTraces=2 pair identical, both hosts); 6 the rehearsal form (RUST_HOST_DS_RETIRED, the Rust alone) against
// RustHost=1 (since round 15 with RUST_DS_TRACE_RETIRED: ds_shims.cpp empty, the writer, the table and the lock Rust alone);
// 7 (round 15) the Rust writers' entry points: RustTraces 0 against 1. Needs CLANG_DIR and rustc (x86_64-pc-windows-gnullvm); no crate, no download. Output: build/host_ds-difftest.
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
const out = join(repo, "build", "host_ds-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const rsDir = join(repo, "src", "rust", "pathfinding", "src");
let bad = 0;

// ---- 2: the tables against ds.h (no build needed) --------------------------------------------------------------------------
{
  const dsh = readFileSync(join(src, "include", "vsdk", "snd", "ds.h"), "latin1");
  const methods = (iface) => {
    const m = dsh.match(new RegExp(`struct ${iface}\\b[^{]*\\{([\\s\\S]*?)\\n\\};`));
    if (!m) throw new Error("ds.h: no " + iface);
    const own = [...m[1].matchAll(/virtual\s+\w+\s+__stdcall\s+(\w+)\s*\(/g)].map((x) => x[1]);
    return own[0] === "QueryInterface" ? own : ["QueryInterface", "AddRef", "Release", ...own];
  };
  const rs = readFileSync(join(rsDir, "host_ds.rs"), "latin1");
  const camel = (s) => s.split("_").map((w) => w[0].toUpperCase() + w.slice(1)).join("");
  let checked = 0;
  for (const [kind, iface, prefix] of [["D", "IDirectSound", "ds_"], ["B", "IDirectSoundBuffer", "dsb_"], ["P", "IDirectSound3DBuffer", "ds3db_"],
    ["L", "IDirectSound3DListener", "ds3dl_"], ["K", "IKsPropertySet", "ksps_"]]) {
    const want = methods(iface);
    const m = rs.match(new RegExp(`pub static ds_rs_vt_${kind}: Table<(\\d+)> = Table\\(\\[([\\s\\S]*?)\\]\\);`));
    if (!m) { console.log(`tables: no ds_rs_vt_${kind}`); bad++; continue; }
    const slots = m[2].split(",").map((t) => t.trim()).filter(Boolean);
    if (slots.length !== want.length || Number(m[1]) !== want.length) { console.log(`tables: ${kind} has ${slots.length} slots (Table<${m[1]}>), ${iface} ${want.length}`); bad++; continue; }
    slots.forEach((t, k) => {
      if (t === "U") return;
      const fn = (t.match(/f!\((\w+)\)/) || [])[1] || "";
      const base = fn.replace(/^ds_shim_/, "");
      const meth = ["query_interface", "add_ref", "release"].includes(base) ? camel(base) : camel(base.startsWith(prefix) ? base.slice(prefix.length) : base);
      checked++;
      if (meth !== want[k]) { console.log(`tables: ${kind} slot ${k} is ${fn}, ${iface} has ${want[k]}`); bad++; }
    });
  }
  console.log(`tables: ${checked} named slots checked against ds.h, ${bad ? "DIFFER" : "all in place"}`);
}

// ---- the build ---------------------------------------------------------------------------------------------------------------
const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_DS_TRACE", "RUST_HOST_DS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
function build(tag, retired) {
  const lib = join(out, `libhost_ds-${tag}.a`);
  const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "host_ds", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", ...(retired ? ["--cfg", 'feature="retired_host_ds"', "--cfg", 'feature="retired_ds_trace"'] : []),
    "-o", lib, join(rsDir, "host_ds", "difftest_root.rs")], { encoding: "latin1" });
  if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
  const compile = (u, obj, lang = "clang++.exe") => {
    const f = [...(lang === "clang.exe" ? flags.filter((x) => !/^-std=|^-f(no-)?(cxx-)?exceptions|sized-dealloc/.test(x)) : flags), ...(retired ? ["-DRUST_HOST_DS_RETIRED", "-DRUST_DS_TRACE_RETIRED"] : [])];
    const r = spawnSync(join(CLANG, lang), [...f, "-c", u, "-o", obj], { encoding: "latin1" });
    if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
    return obj;
  };
  const objs = [compile(join(src, "modern", "ds_shims.cpp"), join(out, `ds_shims-${tag}.o`)),
    compile(join(rsDir, "host_ds", "difftest.cpp"), join(out, `difftest-${tag}.o`)),
    compile(join(repo, "src", "link", "x64_stubs.c"), join(out, `x64_stubs-${tag}.o`), "clang.exe")];
  const exe = join(out, `host_ds-difftest-${tag}.exe`);
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib, "-ldsound", "-lwinmm",
    "-lmsacm32", "-lole32", "-luser32", "-ldxguid", "-luuid"], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return exe;
}
const exe = build("both", false);
const exeRetired = build("retired", true);
console.log(`built ${exe}\nbuilt ${exeRetired}`);
if (args.includes("--no-run")) process.exit(bad ? 1 : 0);

// ---- 1: the number words -------------------------------------------------------------------------------------------------------
{
  const r = spawnSync(exe, ["fmt", opt("--seed", "1"), opt("--fmt", "200000")], { encoding: "latin1", timeout: 300000 });
  process.stdout.write(r.stdout || "");
  if (r.status !== 0) bad++;
}

const runs = Number(opt("--runs", "8")), frames = opt("--frames", "300"), seed0 = Number(opt("--seed", "1"));
const keep = args.includes("--keep");
const read = (p) => (existsSync(p) ? readFileSync(p) : null);
const drop = (p) => { if (!keep && existsSync(p)) unlinkSync(p); };
let n = 0;
function run(x, { traces = 0, host = 1, readback = 0, fault = 0, det = 1, seed = seed0 }) {
  const dir = join(out, `run${n++}`);
  mkdirSync(join(dir, "agent"), { recursive: true });
  const cpp = join(dir, "agent", "dstrace.txt"), rs = join(dir, "agent", "dstrace.rs.txt");
  drop(cpp); drop(rs);
  if (existsSync(cpp)) unlinkSync(cpp);
  if (existsSync(rs)) unlinkSync(rs);
  const r = spawnSync(x, [dir, String(traces), String(host), String(readback), String(fault), String(det), String(seed), frames],
    { encoding: "latin1", timeout: 180000 });
  if (r.status !== 0 && r.status !== 3) { console.log(`run: driver exit ${r.status} ${r.stderr || ""}`); bad++; return null; }
  const res = { a: read(cpp), b: read(rs), device: r.status === 0 };
  drop(cpp); drop(rs);
  return res;
}
function firstDiff(a, b) {
  const la = a.toString("latin1").split("\n"), lb = b.toString("latin1").split("\n");
  for (let k = 0; k < Math.max(la.length, lb.length); k++)
    if (la[k] !== lb[k]) return `line ${k + 1}: ${JSON.stringify(la[k])} / ${JSON.stringify(lb[k])}`;
  return "same lines";
}
const names = (buf) => { const s = new Set(); for (const l of buf.toString("latin1").split("\n")) { const w = l.split(" "); if (/^\d+$/.test(w[0]) && w[1] !== "b") s.add(w[2]); } return s; };
const stats = (buf) => { const t = buf.toString("latin1"); const c = (re) => (t.match(re) || []).length; return `${buf.length} bytes, ${c(/\n/g)} lines, ${c(/ rb 0x/g)} rb, ${c(/^\d+ t /gm)} t`; };

// ---- 3: deterministic, RustHost=0 against 1 ------------------------------------------------------------------------------------
const allNames = new Set();
for (let k = 0; k < runs; k++) {
  const seed = seed0 + k, readback = k % 2;
  const a = run(exe, { host: 0, readback, seed }), b = run(exe, { host: 1, readback, seed });
  if (!a || !b || !a.a || !b.a) { console.log(`det ${seed}: a file is missing`); bad++; continue; }
  const same = a.a.equals(b.a);
  if (!same) bad++;
  for (const x of names(b.a)) allNames.add(x);
  console.log(`det seed ${seed} readback ${readback}${a.device ? "" : " (no device)"}: RustHost 0 / 1 ${same ? "identical" : "DIFFER " + firstDiff(a.a, b.a)}; ${stats(b.a)}`);
}
console.log(`names logged: ${allNames.size} (${[...allNames].sort().join(" ")})`);
for (const host of [0, 1]) {
  const r = run(exe, { host, traces: 2, readback: 1 });
  const same = r && r.a && r.b && r.a.equals(r.b);
  if (!same) bad++;
  console.log(`det RustHost=${host} RustTraces=2: ${same ? "identical" : "DIFFER " + (r && r.a && r.b ? firstDiff(r.a, r.b) : "missing")}`);
}

// ---- 4: the planted faults ------------------------------------------------------------------------------------------------------
{
  const ref = run(exe, { host: 0, readback: 1 });
  for (const fault of [1, 2, 3]) {
    const r = run(exe, { host: 1, readback: 1, fault });
    const caught = ref && r && ref.a && r.a && !ref.a.equals(r.a);
    if (!caught) bad++;
    console.log(`fault ${fault}: ${caught ? "caught, " + firstDiff(ref.a, r.a) : "NOT CAUGHT"}`);
  }
  // fault 1 without DsReadBack: the line shows the game's volume, so only the device's answer can show it
  const r0 = run(exe, { host: 0, readback: 0 }), r1 = run(exe, { host: 1, readback: 0, fault: 1 });
  console.log(`fault 1 without DsReadBack: ${r0 && r1 && r0.a && r1.a && r0.a.equals(r1.a) ? "not seen (as expected: DsReadBack is its witness)" : "seen " + firstDiff(r0.a, r1.a)}`);
}

// ---- 5: with the timer thread (real time) ---------------------------------------------------------------------------------------
for (const host of [0, 1]) {
  for (let k = 0; k < 2; k++) {
    const r = run(exe, { host, traces: 2, det: 0, readback: k, seed: seed0 + 100 + k });
    const same = r && r.a && r.b && r.a.equals(r.b);
    if (!same) bad++;
    console.log(`timer RustHost=${host} readback ${k} RustTraces=2: ${same ? "identical" : "DIFFER " + (r && r.a && r.b ? firstDiff(r.a, r.b) : "missing")}; ${r && r.a ? stats(r.a) : ""}`);
  }
}

// ---- 6: the rehearsal form ------------------------------------------------------------------------------------------------------
for (let k = 0; k < 2; k++) {
  const a = run(exe, { host: 1, readback: k, seed: seed0 + 50 + k }), b = run(exeRetired, { host: 1, readback: k, seed: seed0 + 50 + k });
  const same = a && b && a.a && b.a && a.a.equals(b.a);
  if (!same) bad++;
  console.log(`retired (the Rust alone) against RustHost=1, readback ${k}: ${same ? "identical" : "DIFFER " + (a && b && a.a && b.a ? firstDiff(a.a, b.a) : "missing")}`);
}
// ---- 7: the entry points of either language (host_ds/state.rs, round 15) ------------------------------------------------------------
for (let k = 0; k < 2; k++) {
  const a = run(exe, { host: 1, traces: 0, readback: k, seed: seed0 + 70 + k }), b = run(exe, { host: 1, traces: 1, readback: k, seed: seed0 + 70 + k });
  const same = a && b && a.a && b.a && a.a.equals(b.a);
  if (!same) bad++;
  console.log(`RustTraces 0 against 1, readback ${k}: ${same ? "identical" : "DIFFER " + (a && b && a.a && b.a ? firstDiff(a.a, b.a) : "missing")}`);
}
console.log(`host_ds difftest: ${bad ? bad + " failures" : "all passed"}`);
process.exit(bad ? 1 : 0);
