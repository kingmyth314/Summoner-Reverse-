// The differential test of the Rust port's cutscene module (2026-12-15, round 4; src/rust/notes/cutscene.md): all 19
// ported functions of the cutscene unit (game/unnamed_cutscene_0x434900.cpp) on random fake worlds, the C++ reference
// body against the Rust export, with mocks that log every call into other C++. See
// src/rust/pathfinding/src/cutscene/difftest.cpp. No game files.
//
//   node tools/rust-cutscene-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (20,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// Built as tools/rust-player-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/cutscene/difftest_root.rs); the unit with RUST_CUTSCENE (its bodies become cpp_<name>, the
// members cutscene_cs_cpp::cpp_<name>); the glue modern/rust_cutscene.cpp for the Rust's shims, its other functions
// renamed (llvm-objcopy --redefine-sym) so the test's public names, which call the C++ bodies, win; game functions
// and data nothing here defines generated as stubs (named by a first link). The unit and the glue are compiled with
// -Dprintf=difftest_printf, so their printf calls are logged. Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/cutscene-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "cutscene-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "unnamed_cutscene_0x434900.cpp");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line.
const MUTANTS = [
  ["bind_actors", "if (effect_handles[i] == -1)", "if (effect_handles[i] == -2)"],
  ["load_sounds", "minitrack_sounds[i] = -1;", "minitrack_sounds[i] = -2;"],
  ["unload", "time_offset = -1.0f;", "time_offset = -2.0f;"],
  ["set_data_path", "*p = 0;", "p[1] = 0;"],
  ["clear_data_path", "path_id = -1;", "path_id = -2;"],
  ["load_data", "cutscene_loading_finish();", "cutscene_draw_loading();"],
  ["get_fog_distances", "*far_out = data->fogs[i - 1]->far_dist;", "*far_out = data->fogs[i - 1]->near_dist;"],
  ["apply_vis_overrides", "vis_index = nexti;", "vis_index = nexti + 1;"],
  ["cutscene_parse_visset", "if (vs->count >= 16)", "if (vs->count >= 2)"],
  ["cutscene_play", "Gr_level_fog_multiplier = 1.0f;", "Gr_level_fog_multiplier = 2.0f;"],
  ["cutscene_start_special_cases", "Snow_enabled = false;", "Snow_enabled = true;"],
  ["cutscene_cleanup", "cutscene_active_count--;", "cutscene_active_count -= 2;"],
  ["cutscene_end_special_cases", "Snow_enabled = true;", "Snow_enabled = false;"],
  ["cutscene_sequence_update", "cutscene_last_time = 0;", "cutscene_last_time = 1;"],
  ["cutscene_events_frame", "cutscene_cur_fade_event++;", "cutscene_cur_fade_event += 2;"],
  ["cutscene_shutdown_stub", "{\n}", "{ Snow_enabled = !Snow_enabled; }"],
  ["cutscene_play_escape", "tiger_target_stage = 3;", "tiger_target_stage = 2;"],
  ["cutscene_change_level_for", "game_flags |= GF_ESCAPE_CUTSCENE | 8;", "game_flags |= GF_ESCAPE_CUTSCENE;"],
  ["cmd_stop_cutscene", "cutscene_cleanup();", "cutscene_end_special_cases(\"Nar-LeneleAct4\");"],
];
// The difftest's names of the members (its report prints cutscene::<name>).
const MEMBERS = ["bind_actors", "load_sounds", "unload", "set_data_path", "clear_data_path", "load_data", "get_fog_distances",
  "apply_vis_overrides"];
const REPORT = (fn) => (MEMBERS.includes(fn) ? `cutscene::${fn}` : fn);

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libcutscene.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "cutscene", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "cutscene", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_CUTSCENE"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
// The unit and the glue log their printf calls (difftest_printf); the test's own report is a plain printf.
const unitFlags = ["-Dprintf=difftest_printf"];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_cutscene.cpp"), join(out, "rust_cutscene.o"), unitFlags);
// Every function the glue defines except the shims (rs_cutscene_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cutscene_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "cutscene", "difftest.cpp"), join(out, "difftest.o"));

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`), unitFlags);
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `cutscene-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  const l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return { exe, stubs };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(unitPath, "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(" ")})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const text = readFileSync(unitPath, "utf8");
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant.cpp");
  writeFileSync(file, mutate(text, m));
  const { exe } = build(file, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "20000" : "100000"), opt("--seed", "1")], { encoding: "latin1" });
  const name = REPORT(m[0]).replace(/[:]/g, "\\:");
  const row = new RegExp(`^\\s+${name}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").filter((l) => l.startsWith("cutscene difftest")).pop() || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
