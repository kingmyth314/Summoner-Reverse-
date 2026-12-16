// The differential test of the Rust port's ls_lenele module (round 6, 2026-12-16; src/rust/notes/ls_lenele.md): the
// trace test src/rust/pathfinding/src/ls_lenele/tracetest.cpp runs each of the 72 ported functions of the Masad,
// Lenele, Eleh and test level scripts on the C++ (the 13 units under RUST_LS_LENELE) and on the Rust, on logging mocks
// of every game function, from random start states, and compares the call logs and the end states. It also drives the
// three compared public names through the real check wrappers (modern/rust_ls_lenele.cpp, RUST_LS_LENELE_CHECK). No
// game files.
//
//   node tools/rust-ls_lenele-difftest.mjs [--cases N (50000)] [--seed S (1)] [--no-run]
//   node tools/rust-ls_lenele-difftest.mjs --mutate NAME|all [--cases N (20000)]
//
// --mutate: the negative controls. The function's unit is copied into the build folder with one deliberate change in
// that function's body (never in the source tree): by default the first string literal of the body gets a "~"
// appended; the table below gives the change for the functions without a literal. The trace test runs on the copy and
// the function's row must show differences. `all` runs every one of the 72 in turn and prints a line each; exit code 0
// only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/ls_lenele/difftest_root.rs). The game
// functions and data the units refer to but the mocks do not define are generated as stubs (named by a first link):
// a `ret` per function, 64 KiB of zeros per data symbol; the stub list is written to build/ls_lenele-tracetest/stubs.txt.
// The exe is linked at 0x400000 and not large-address aware, as the game (dialogue_action's name is a PTR32).
// Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target.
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
const out = join(repo, "build", "ls_lenele-tracetest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = ["masad", "lenele1aa", "lenele1ab", "lenele2aa", "lenele2ab", "lenele2d", "lenele3a", "lenele3d", "tancredhouse",
  "slums", "courtyard", "eleh", "test"].map((u) => join(src, "game", `level_script_${u}.cpp`));

// Mutants without a string literal in the body: [function, text, replacement].
const MANUAL = {
  ls_lenele2aa_frame: ["lsf_lenele2aa_flag_victim_dead();", ";"],
  ls_lenele2ab_frame: ["lsf_lenele2ab_flag_ask_help();", ";"],
  ls_lenele1b_frame: ["lsf_lenele_slums_flag_ken_speaks();", ";"],
  ls_lenele1c_frame: ["lsf_lenele1c_flag_found_flece();", ";"],
  ls_test_use: ["return 0;", "return 1;"],
  ls_ionaext02_leave: ["snow_stop();", "snow_start();"],
  ls_eleh_fade_place_party_frame: ["timer.SetTimeout(500);", "timer.SetTimeout(501);"],
  ls_test_init: ["game_stage_set(0x16);", "game_stage_set(0x17);"],
  ls_test_leave: ["Max_skills = ls_test_saved_max_skills;", "Max_skills = !ls_test_saved_max_skills;"],
  // its literal "CS#" is compared on 3 characters only, so a "~" after it changes nothing
  ls_masad_game_intro_cs_end: ["set_ai_active(0);", "set_ai_active(1);"],
  // its only effect is empty_function (nothing): the mutant makes the masad_v2 branch visible
  ls_masad_leave: ["empty_function();", "snow_stop();"],
};

// The unit text with one change in function fn's body; null if fn is not in this unit.
function mutate(text, fn) {
  // the definition, not a forward declaration (no ';' on the line)
  const def = new RegExp(`^(?:void|char) ${fn}\\([^;\\n]*$`, "m").exec(text);
  if (!def) return null;
  const start = def.index + def[0].length;
  const end = text.indexOf("\n}", start);
  let body = text.slice(start, end);
  if (MANUAL[fn]) {
    const [from, to] = MANUAL[fn];
    if (!body.includes(from)) throw new Error(`mutant of ${fn}: "${from}" not in its body`);
    body = body.replace(from, to);
  } else {
    // the first literal outside a // comment
    const lines = body.split("\n");
    let done = false;
    for (let i = 0; i < lines.length && !done; i++) {
      const code = lines[i].replace(/\/\/.*$/, "");
      const m = /"((?:[^"\\]|\\.)*)"/.exec(code);
      if (m) {
        lines[i] = lines[i].slice(0, m.index) + `"${m[1]}~"` + lines[i].slice(m.index + m[0].length);
        done = true;
      }
    }
    if (!done) throw new Error(`mutant of ${fn}: no string literal and no manual entry`);
    body = lines.join("\n");
  }
  return text.slice(0, start) + body + text.slice(end);
}

// rustc sits next to cargo.
const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libls_lenele.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ls_lenele", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "ls_lenele", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_LS_LENELE", "RUST_LS_LENELE_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
function compile(file, obj) {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-I", join(src, "game"), "-c", file, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${file}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
}
const base = (f) => f.replace(/^.*[\\/]/, "").replace(/\.cpp$/, "");
const objs = new Map();
for (const u of [...UNITS, join(src, "modern", "rust_ls_lenele.cpp"), join(repo, "src", "rust", "pathfinding", "src", "ls_lenele", "tracetest.cpp")])
  objs.set(u, compile(u, join(out, base(u) + ".o")));

const exe = join(out, "ls_lenele-tracetest.exe");
const linkFlags = ["--target=x86_64-w64-mingw32", "-static", "-Wl,--image-base,0x400000", "-Wl,-Xlink=-largeaddressaware:no",
  "-Wl,-Xlink=-highentropyva:no"];
let stubObj = null;
function link(objList, target) {
  const extra = stubObj ? [stubObj] : ["-Wl,--no-demangle", "-Wl,--error-limit=0"];
  return spawnSync(join(CLANG, "clang++.exe"), [...linkFlags, "-o", target, ...objList, ...extra, lib], { encoding: "latin1" });
}
const l0 = link([...objs.values()], exe);
const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
const fns = stubs.filter((s) => s.startsWith("_Z") && !s.startsWith("_ZTV")), data = stubs.filter((s) => !fns.includes(s));
writeFileSync(join(out, "stubs.s"), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
  "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
writeFileSync(join(out, "stubs.txt"), stubs.join("\n") + "\n");
stubObj = join(out, "stubs.o");
const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, "stubs.s"), "-o", stubObj], { encoding: "latin1" });
if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
const l = link([...objs.values()], exe);
if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
console.log(`built ${exe} (${stubs.length} stubs: ${fns.length} functions, ${data.length} data)`);
if (args.includes("--no-run")) process.exit(0);

const mut = opt("--mutate");
if (!mut) {
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "50000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

// The mutants.
const header = readFileSync(join(src, "include", "engine", "rust", "ls_lenele_rust.h"), "latin1");
const all = [...header.matchAll(/X\([VUA], ([a-z0-9_]+), /g)].map((m) => m[1]);
const list = mut === "all" ? all : [mut];
let missed = 0;
for (const fn of list) {
  let unit = null, text = null;
  for (const u of UNITS) {
    const t = mutate(readFileSync(u, "latin1"), fn);
    if (t) { unit = u; text = t; break; }
  }
  if (!unit) { console.error(`${fn}: not found in the units`); missed++; continue; }
  const file = join(out, "mutant_" + base(unit) + ".cpp");
  writeFileSync(file, text, "latin1");
  const mobj = compile(file, join(out, "mutant_" + base(unit) + ".o"));
  const mexe = join(out, "ls_lenele-mutant.exe");
  const lm = link([...objs.entries()].map(([u, o]) => (u === unit ? mobj : o)), mexe);
  if (lm.status) { console.error(`${fn}: link failed\n${lm.stdout}${lm.stderr}`); missed++; continue; }
  const r = spawnSync(mexe, [opt("--cases", "20000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^${fn}\\s+(\\d+) cases\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const caught = row && +row[2] > 0;
  if (!caught) missed++;
  console.log(`${caught ? "caught" : "MISSED"} ${fn}: ${row ? `${row[2]} differences in ${row[1]} cases` : "no row"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
