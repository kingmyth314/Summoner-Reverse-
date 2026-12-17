// The differential test of the Rust port's module mem_time (round 7, 2026-12-16; src/rust/notes/mem_time.md): the
// units vsdk/timer.cpp, timestamp.cpp, frametime.cpp, debug.cpp and unnamed_debug_stubs_0x531c10.cpp against their
// Rust (src/rust/pathfinding/src/mem_time.rs), out of the game, in the check build's arrangement: the glue
// modern/rust_mem_time.cpp in check mode compares every call (C++ first with the clock recorded and replayed to the
// Rust, or Rust first in dry mode), so this test is the check mode itself, driven by random calls over random states
// (src/rust/pathfinding/src/mem_time/difftest.cpp). No game files.
//
//   node tools/rust-mem_time-difftest.mjs [--cases N (20000)] [--seed S (1)] [--runs R (4)] [--debug-runs D (40)]
//                                         [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. mem_time.rs is copied into the build folder with one deliberate change in the
// Rust function NAME (the table below; never in the source tree), and the row named in the table's last column must
// report differences in the check's own report. --mutate all runs every mutant in turn; exit code 0 only if every one
// was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/mem_time/difftest_root.rs). Needs CLANG_DIR
// (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/mem_time-difftest.
import { mkdirSync, existsSync, writeFileSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "mem_time-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const rsDir = join(repo, "src", "rust", "pathfinding", "src");

// One deliberate change per Rust function: [function, text in its body, replacement, the row that must see it].
const MUTANTS = [
  ["rs_mem_time_timer_close", "*d.initialized = false;", "*d.initialized = true;", "timer_close"],
  ["rs_mem_time_timer_init", "read_tsc().wrapping_sub(tsc) / 2", "read_tsc().wrapping_sub(tsc) / 3", "timer_init"],
  ["timer_get", "*d.qpc_base = reading;", "*d.qpc_base = reading - 1;", "timer_get"],
  ["read_tsc", "mem_time_w_rdtsc()", "mem_time_w_rdtsc().wrapping_add(1)", "read_tsc"],
  ["tick_add", "ms.wrapping_sub(room)", "ms.wrapping_sub(room).wrapping_add(1)", "UpdateTicker"],
  ["update_ticker", "if *d.paused == 0 {", "if *d.paused <= 0 {", "UpdateTicker"],
  ["rs_mem_time_IncrementPauseCounter", "wrapping_add(1)", "wrapping_add(2)", "IncrementPauseCounter"],
  ["rs_mem_time_DecrementPauseCounter", "wrapping_sub(1)", "wrapping_sub(2)", "DecrementPauseCounter"],
  ["rs_mem_time_gt_reset", "*t = -1;", "*t = -2;", "GameTimer::reset"],
  ["set_timeout", "v.wrapping_add(MAX_TIME)", "v.wrapping_add(MAX_TIME - 1)", "GameTimer::SetTimeout"],
  ["gt_set_timeout", "*t = set_timeout(*mem_time_ts_d.ticker, ms);", "*t = set_timeout(*mem_time_ts_d.realtime, ms);", "GameTimer::SetTimeout"],
  ["random_timeout", "max_ms.wrapping_sub(min_ms).wrapping_add(1)", "max_ms.wrapping_sub(min_ms).wrapping_add(2)", "GameTimer::SetRandomTimeout"],
  ["rs_mem_time_gt_SetRandomTimeout", "gt_set_timeout(t, random_timeout(min_ms, max_ms));", "gt_set_timeout(t, random_timeout(min_ms, max_ms) + 1);", "GameTimer::SetRandomTimeout"],
  ["rs_mem_time_gt_invalidate", "*t = -1;", "*t = 0;", "GameTimer::invalidate"],
  ["elapsed", "return v.wrapping_sub(ticker) > HALF_MAX_TIME;", "return v.wrapping_sub(ticker) >= HALF_MAX_TIME - 100;", "GameTimer::elapsed"],
  ["rs_mem_time_gt_elapsed", "elapsed(*t, *mem_time_ts_d.ticker)", "elapsed(*t, *mem_time_ts_d.realtime)", "GameTimer::elapsed"],
  ["remaining", "return d.wrapping_sub(MAX_TIME);", "return d;", "GameTimer::GetRemainingTime"],
  ["gt_remaining", "remaining(*t, *mem_time_ts_d.ticker)", "remaining(*t, *mem_time_ts_d.realtime)", "GameTimer::GetRemainingTime"],
  ["rs_mem_time_gt_GetElapsedTime", "gt_remaining(t).wrapping_neg()", "gt_remaining(t)", "GameTimer::GetElapsedTime"],
  ["rs_mem_time_gt_valid", "*t >= 0", "*t > 0", "GameTimer::valid"],
  ["rs_mem_time_gt_read", "gt_set_timeout(t, mem_time_w_read_int(f));", "gt_set_timeout(t, mem_time_w_read_int(f) + 1);", "GameTimer::read"],
  ["rs_mem_time_gt_write", "mem_time_w_write_int(f, v);", "mem_time_w_write_int(f, v + 1);", "GameTimer::write"],
  ["rs_mem_time_rt_reset", "*t = -1;", "*t = -2;", "RealtimeTimer::reset"],
  ["rt_set_timeout", "*t = set_timeout(*mem_time_ts_d.realtime, ms);", "*t = set_timeout(*mem_time_ts_d.ticker, ms);", "RealtimeTimer::SetTimeout"],
  ["rs_mem_time_rt_SetRandomTimeout", "rt_set_timeout(t, random_timeout(min_ms, max_ms));", "rt_set_timeout(t, random_timeout(min_ms, max_ms) + 1);", "RealtimeTimer::SetRandomTimeout"],
  ["rs_mem_time_rt_invalidate", "*t = -1;", "*t = 0;", "RealtimeTimer::invalidate"],
  ["rs_mem_time_rt_elapsed", "elapsed(*t, *mem_time_ts_d.realtime)", "elapsed(*t, *mem_time_ts_d.ticker)", "RealtimeTimer::elapsed"],
  ["rt_remaining", "remaining(*t, *mem_time_ts_d.realtime)", "remaining(*t, *mem_time_ts_d.ticker)", "RealtimeTimer::GetRemainingTime"],
  ["rs_mem_time_rt_GetElapsedTime", "rt_remaining(t).wrapping_neg()", "rt_remaining(t)", "RealtimeTimer::GetElapsedTime"],
  ["rs_mem_time_rt_valid", "*t >= 0", "*t > 0", "RealtimeTimer::valid"],
  ["frametime_initialize", "*d.max = 0.25;", "*d.max = 0.5;", "frametime_initialize"],
  ["frame_done", "*d.fps = (1.0f64 / dt as f64) as f32;", "*d.fps = (2.0f64 / dt as f64) as f32;", "FrameDone"],
  ["frame_done", "update_ticker(ms);\n            if", "update_ticker(ms.wrapping_add(1));\n            if", "FrameDone"],
  ["frame_done", "cvtt(*d.reported as f64 * 1000000.0)", "cvtt(*d.reported as f64 * 1000.0)", "FrameDone"],
  ["frame_done", "(delta as f64 * (0.000001f32 as f64)) as f32", "delta as f32 * 0.000001f32", "FrameDone"],
  ["frame_done", "if remain as u32 > 1500 {", "if remain as u32 > 1000 {", "FrameDone"],
  ["frame_done", "if target <= t {", "if target < t {", "FrameDone"],
  ["frame_done", "*d.previous_done_time = target;", "*d.previous_done_time = now;", "FrameDone"],
  ["frame_done", "*d.reported = *d.max;", "*d.reported = *d.min;", "FrameDone"],
  ["frame_done", "*d.total_history = 0.0;\n    }", "*d.total_history = 1.0;\n    }", "FrameDone"],
  ["frame_done", "((*d.total_history as f64 - *slot as f64) + *d.reported as f64) as f32", "*d.total_history - *slot + *d.reported", "FrameDone"],
  ["frame_done", ".wrapping_rem(16)", ".wrapping_rem(15)", "FrameDone"],
  ["frame_done", "(*d.frames_rendered as f64 / total as f64)", "(*d.frames_rendered as f64 / total as f64 + 1.0)", "FrameDone"],
  ["frame_done", "*d.ms_carry = (exact as f64 - ms as f32 as f64) as f32;", "*d.ms_carry = 0.0;", "FrameDone"],
  ["frame_done", "ms = cvtt(*d.reported as f64 * 1000.0);", "ms = cvtt(*d.reported as f64 * 1000.5);", "FrameDone"],
  ["frame_done", "*d.reported = (*d.reported as f64 / *d.divisor as f64) as f32;", "*d.reported = (*d.reported as f64 * *d.divisor as f64) as f32;", "FrameDone"],
  ["set_limits", "*(d.min as *mut u32) = b.to_bits();", "*d.min = a;", "frametime_set_limits"],
  ["rs_mem_time_frametime_restore_limits", "set_limits(*d.saved_min, *d.saved_max);", "set_limits(*d.saved_min, *d.saved_min);", "frametime_restore_limits"],
  ["rs_mem_time_increase_animation_pause_counter", "wrapping_add(1)", "wrapping_add(2)", "increase_animation_pause_counter"],
  ["rs_mem_time_decrease_animation_pause_counter", "wrapping_sub(1)", "wrapping_sub(2)", "decrease_animation_pause_counter"],
  ["deactivate_gr", "mem_time_w_gr_deactivate();", "", "debug_error_deactivate_gr"],
  ["rs_mem_time_DebugError", "t.put(b\" - Line: \");", "t.put(b\" - line: \");", "DebugError"],
  ["rs_mem_time_debug_noop_frame_end", "count(F_NOOP_FRAME_END);", "count(F_NOOP_FRAME_END); mem_time_w_timer_wait(0);", "debug_noop_frame_end"],
  ["rs_mem_time_debug_noop_cleanup", "count(F_NOOP_CLEANUP);", "count(F_NOOP_CLEANUP); mem_time_w_timer_wait(0);", "debug_noop_cleanup"],
  ["rs_mem_time_debug_noop_disp_rate", "count(F_NOOP_DISP_RATE);", "count(F_NOOP_DISP_RATE); mem_time_w_timer_wait(0);", "debug_noop_disp_rate"],
];

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^(pub )?(unsafe )?(extern "C" )?fn ${fn}\\b`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  const end = t.indexOf("\n}\n", def.index);
  if (end >= 0 && at > end) throw new Error(`mutant ${fn}: "${from}" is past the end of the function`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
function buildRust(root, lib) {
  const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "mem_time", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
  return lib;
}

// The 64-bit player build's flags and defines (tools/link-build.mjs), plus the module's check pair.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_MEM_TIME", "RUST_MEM_TIME_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const units = ["vsdk/timer.cpp", "vsdk/timestamp.cpp", "vsdk/frametime.cpp", "vsdk/debug.cpp", "vsdk/unnamed_debug_stubs_0x531c10.cpp",
  "modern/rust_mem_time.cpp"];
const objs = units.map((u) => compile(join(src, u), join(out, u.replace(/.*\//, "").replace(".cpp", ".o"))));
objs.push(compile(join(rsDir, "mem_time", "difftest.cpp"), join(out, "difftest.o")));

function link(lib, tag) {
  const exe = join(out, `mem_time-difftest${tag}.exe`);
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return exe;
}

// Runs the main mode R times and the DebugError mode D times; returns the rows of the check's at-exit report summed.
function runAll(exe, cases, runs, debugRuns) {
  const rows = new Map();
  let firstDiffs = "", info = "";
  const add = (o) => {
    for (const line of o.split("\n")) {
      if (!/rust mem_time: at exit: per function/.test(line)) continue;
      for (const m of line.matchAll(/ (\S+)\([ct]\) (\d+)\/(\d+)\/(\d+)/g)) {
        const p = rows.get(m[1]) || [0, 0, 0];
        rows.set(m[1], [p[0] + Number(m[2]), p[1] + Number(m[3]), p[2] + Number(m[4])]);
      }
    }
    if (/differs/.test(o) && firstDiffs.length < 3000) firstDiffs += o.split("\n").filter((l) => /differs/.test(l)).slice(0, 4).join("\n") + "\n";
  };
  const seed = Number(opt("--seed", "1"));
  for (let r = 0; r < runs; r++) {
    const p = spawnSync(exe, [String(cases), String(seed * 1000 + r), "main"], { encoding: "latin1", maxBuffer: 1 << 26, timeout: 600000 });
    const o = (p.stdout || "") + (p.stderr || "");
    // (exit 3: the glue stopped a Rust that did not return; its report is still written)
    if (!/at exit: per function/.test(o)) { console.error(`run ${r}: no result (exit ${p.status})\n${o.slice(-2000)}`); process.exit(1); }
    if (!info) info = o.split("\n").find((l) => /mem_time difftest:/.test(l)) || "";
    if (p.status) firstDiffs += `run ${r}: exit ${p.status}\n`;
    add(o);
  }
  for (let r = 0; r < debugRuns; r++) {
    const p = spawnSync(exe, ["1", String(seed * 1000 + r), "debug"], { encoding: "latin1", maxBuffer: 1 << 26, timeout: 600000 });
    const o = (p.stdout || "") + (p.stderr || "");
    if (p.status !== 1 || !/at exit: per function/.test(o)) { console.error(`debug run ${r}: exit ${p.status}\n${o.slice(-2000)}`); process.exit(1); }
    add(o);
  }
  return { rows, firstDiffs, info };
}

const lib = buildRust(join(rsDir, "mem_time", "difftest_root.rs"), join(out, "libmem_time.a"));
const mut = opt("--mutate");
const cases = Number(opt("--cases", "20000")), runs = Number(opt("--runs", "4")), debugRuns = Number(opt("--debug-runs", "40"));
if (!mut) {
  const exe = link(lib, "");
  console.log(`built ${exe}`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const { rows, firstDiffs, info } = runAll(exe, cases, runs, debugRuns);
  let total = 0, notCalled = [];
  for (const [name, [rs, cpp, d]] of rows) {
    console.log(`  ${name.padEnd(34)} ${String(rs).padStart(8)} Rust calls ${String(cpp).padStart(8)} C++ calls ${d} differences`);
    total += d;
    if (!rs) notCalled.push(name);
  }
  if (firstDiffs) console.log(firstDiffs);
  if (notCalled.length) console.log(`not called on the Rust side: ${notCalled.join(", ")}`);
  console.log(info);
  console.log(`mem_time difftest (the check mode): ${runs} runs x ${cases} cases + ${debugRuns} DebugError runs: ${total} differences (${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(total || notCalled.length ? 1 : 0);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${[...new Set(MUTANTS.map((m) => m[0]))].join(", ")}`); process.exit(2); }
const text = readFileSync(join(rsDir, "mem_time.rs"), "utf8");
const glueRs = join(rsDir, "glue.rs").replace(/\\/g, "/");
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant_mem_time.rs");
  writeFileSync(file, mutate(text, m));
  const root = join(out, "mutant_root.rs");
  writeFileSync(root, readFileSync(join(rsDir, "mem_time", "difftest_root.rs"), "utf8")
    .replace('#[path = "../glue.rs"]', `#[path = "${glueRs}"]`).replace('#[path = "../mem_time.rs"]', `#[path = "${file.replace(/\\/g, "/")}"]`));
  const exe = link(buildRust(root, join(out, "libmem_time-mutant.a")), "-mutant");
  const isDebug = m[3] === "DebugError";
  const { rows } = runAll(exe, isDebug ? 10 : Math.min(cases, 8000), isDebug ? 0 : 1, isDebug ? 8 : 0);
  const row = rows.get(m[3]);
  const caught = row && row[2] > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]} (${m[1].replace(/\n/g, "\\n").slice(0, 50)}): ${row ? `${row[2]} differences in ${row[0]} ${m[3]} calls` : "no row"} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
