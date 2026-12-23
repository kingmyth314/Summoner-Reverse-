// The differential test of round 14 stage 2's keys host (2026-12-22; src/rust/notes/keys_host.md): modern/keys.cpp and
// experimental/controller.cpp (the C++ reference, #included by the driver src/rust/pathfinding/src/host_keys/difftest.cpp)
// against src/rust/pathfinding/src/host_keys.rs (compiled alone with rustc --cfg host_keys_difftest), out of the game, on a
// fake ini, a fake clock, a fake XInput state table and fake game globals. Each seed is one scenario (both sides' event lists
// must be equal, and the pure parsers too); then each mutant (the difftest's own, 1-13) and each planted fault of
// [Debug] RustKeysFault (1-3) must make some seed differ.
//
//   node tools/rust-host_keys-difftest.mjs [--seeds N (200)] [--seed S (1)] [--no-run] [--max-tries T (60)]
//
// Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target; no crate, no download.
// Output: build/host_keys-difftest.
import { mkdirSync, existsSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "host_keys-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const rsDir = join(repo, "src", "rust", "pathfinding", "src");

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libhost_keys.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "host_keys", "--target", RUST_TARGET,
  "--cfg", "host_keys_difftest", "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(rsDir, "host_keys", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags and defines (tools/link-build.mjs); not RUST_HOST_KEYS: the driver calls the C++ by its own names.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const obj = join(out, "difftest.o");
const c = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", join(rsDir, "host_keys", "difftest.cpp"), "-o", obj], { encoding: "latin1" });
if (c.status) { console.error(`compile failed\n${c.stdout}${c.stderr}`); process.exit(1); }
const exe = join(out, "host_keys-difftest.exe");
const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, obj, lib, "-luser32", "-lkernel32"],
  { encoding: "latin1" });
if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);

const seeds = Number(opt("--seeds", "200")), seed0 = Number(opt("--seed", "1")), maxTries = Number(opt("--max-tries", "60"));
const run = (seed, mutant = 0, fault = 0) => {
  const r = spawnSync(exe, [String(seed), String(mutant), String(fault)], { encoding: "latin1", timeout: 60000 });
  return { code: r.status, text: (r.stdout || "").trim() + (r.stderr ? " " + r.stderr.trim() : "") };
};
let bad = 0, events = 0, logs = 0;
for (let k = 0; k < seeds; k++) {
  const r = run(seed0 + k);
  if (r.code !== 0) { bad++; console.log(r.text || `seed ${seed0 + k}: exit ${r.code}`); continue; }
  const m = /\((\d+) events, (\d+) log lines/.exec(r.text);
  if (m) { events += Number(m[1]); logs += Number(m[2]); }
}
console.log(`${seeds} seeds: ${seeds - bad} same, ${bad} different (${events} events, ${logs} log lines in all)`);
const MUTANTS = { 1: "names case-sensitive", 2: "a 32-byte name accepted", 3: "0x100 accepted", 4: "Mouse4 as a binding target",
  5: "'#' lines parsed", 6: "the physical key not recorded", 7: "console command cut to 94", 8: "auto-repeat presses a bound mouse button",
  9: "SpeedFactor up to 9", 10: "no camera hysteresis", 11: "trigger >= threshold", 12: "modifiers pressed last", 13: "stick up = screen down" };
let missed = 0;
const hunt = (label, mutant, fault) => {
  for (let t = 0; t < maxTries; t++) {
    const r = run(seed0 + t, mutant, fault);
    if (r.code === 1) { console.log(`${label}: caught at seed ${seed0 + t}: ${r.text.replace(/^seed \d+: /, "")}`); return; }
    if (r.code !== 0) { console.log(`${label}: exit ${r.code} ${r.text}`); missed++; return; }
  }
  missed++;
  console.log(`${label}: NOT CAUGHT in ${maxTries} seeds`);
};
for (const [m, what] of Object.entries(MUTANTS)) hunt(`mutant ${m} (${what})`, Number(m), 0);
for (const f of [1, 2, 3]) hunt(`fault ${f}`, 0, f);
console.log(`host_keys difftest: ${bad || missed ? `${bad} different seeds, ${missed} mutants or faults not caught` : "all passed"}`);
process.exit(bad || missed ? 1 : 0);
