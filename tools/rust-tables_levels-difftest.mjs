// The differential test of the Rust port's tables_levels module (2026-12-20, round 12; src/rust/notes/tables_levels.md):
// the nine level table parsers, the C++ reference bodies against the Rust exports, on every table of the game (read-only,
// from tables.vpp of a test folder; no game file in the repository) and on made-up broken ones, with an ordered log of
// every call into other code and a byte compare of every datum. See src/rust/pathfinding/src/tables_levels/difftest.cpp.
//
//   node tools/rust-tables_levels-difftest.mjs [--vpp PATH] [--no-run] [--mutate NAME|all [--show]]
//
// --vpp: tables.vpp (default: $SUMMONER_GAME/tables.vpp, else the main test folder's,
//        C:/Users/<user>/SummonerToolchain/rebuilt-test/tables.vpp through %USERPROFILE%). Opened read-only.
// --mutate NAME: the negative control. The nine bodies are extracted from the units' rename windows into the build
// folder (never the source tree) with one deliberate one-line change in function NAME (the table below), and the test
// must report differences for that function. --mutate all runs every mutant in turn (the mutated function's cases only)
// and prints one line per mutant; exit code 0 only if every mutant was caught. --show adds the cases that caught it.
//
// Built as tools/rust-characterinfo-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/tables_levels/difftest_root.rs); the nine reference bodies (the text of the windows, with the
// units' includes) as one file; vsdk/parse.cpp and vsdk/norlsallocpool.cpp unchanged (the real TextFile and pool); the
// glue modern/rust_tables_levels.cpp for the Rust's shims, its other functions renamed (llvm-objcopy --redefine-sym);
// the world (tables_levels/world_data.cpp) and the mocks (tables_levels/difftest.cpp); every other function or datum
// generated as a stub (a function logs "STUB <name>" and returns 0, a datum is 64 KB of zeros). Needs CLANG_DIR
// (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/tables_levels-difftest. The report is
// on stderr; exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "tables_levels-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const tdir = join(repo, "src", "rust", "pathfinding", "src", "tables_levels");
const UNITS = ["game/gameplay.cpp", "game/level_scripts.cpp", "game/level_scripts_common.cpp", "game/unnamed_cutscene_0x434900.cpp",
  "game/unnamed_worldmap_automap_0x42f1e0.cpp"];
const vpp = opt("--vpp", process.env.SUMMONER_GAME ? join(process.env.SUMMONER_GAME, "tables.vpp")
  : join(process.env.USERPROFILE || "", "SummonerToolchain", "rebuilt-test", "tables.vpp"));

// One deliberate change per function: [function, text in its body, replacement] (the first match after the definition).
const MUTANTS = [
  ["level_script_read_town_characters", "(*num_models)++;", "(*num_models) += 2;"],
  ["events_parse_table", "events_int_pool_offset += num_ints * 4;", "events_int_pool_offset += num_ints * 8;"],
  ["level_parse_automap_table", "if (!psx && layers <= n)", "if (!psx && layers < n - 1)"],
  ["script_filenames_parse_table", "->level_cap = 100;", "->level_cap = 99;"],
  ["level_items_parse_table", "li->count = 1;", "li->count = 2;"],
  ["level_parse_table", "else if (r > 255)\n                    r = 255;", "else if (r > 254)\n                    r = 254;"],
  ["level_script_parse_table", "d->open_sound.params[0] = (ubyte)(open_b * 255.0f);", "d->open_sound.params[0] = (ubyte)(open_b * 254.0f);"],
  ["cutscene_parse_table", "(length > 1 ? length : (short)1)", "(length > 2 ? length : (short)1)"],
  ["automap_labels_parse_table", "lab->text[0x1f] = '\\0';", "lab->text[0x1e] = '\\0';"],
  // the hardest to see: the PTR32 key, the fog-layer default colour, the stale level item type
  ["level_script_parse_table", "d->key = &item_types[item_type_find(name)];", "d->key = &item_types[item_type_find(name) + 1];"],
  ["level_parse_table", "lb = b;", "lb = g;"],
  ["level_items_parse_table", "if (type >= 0)\n                li->type = &item_types[type];", "li->type = &item_types[type < 0 ? 0 : type];"],
];

function windows(text) {
  const t = text.replace(/\r\n/g, "\n");
  const re = /#ifndef RUST_TABLES_LEVELS_RETIRED[^\n]*\n([\s\S]*?)#endif \/\/ RUST_TABLES_LEVELS_RETIRED/g;
  const out = [];
  for (let m; (m = re.exec(t));) out.push(m[0]);
  return out;
}
function mutate(text, [fn, from, to]) {
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(text);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = text.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return text.slice(0, at) + to + text.slice(at + from.length);
}
// The reference bodies: the units' includes (not ui_shift.h, the widescreen macros), their *_FILE defines, the windows.
function bodies() {
  const incs = new Set(), defs = new Set(), blocks = [];
  for (const u of UNITS) {
    const t = readFileSync(join(src, u), "latin1").replace(/\r\n/g, "\n");
    for (const l of t.split("\n")) {
      if (/^#include\s/.test(l) && !/ui_shift\.h/.test(l)) incs.add(l.replace(/\s*\/\/.*$/, ""));
      if (/^#define [A-Z_]+_FILE /.test(l)) defs.add(l);
    }
    const w = windows(t);
    if (!w.length) throw new Error(`${u}: no RUST_TABLES_LEVELS window`);
    blocks.push(`// ---- ${u}`, ...w);
  }
  return `// Generated by tools/rust-tables_levels-difftest.mjs from the units' rename windows. Not original source.\n` +
    [...incs].join("\n") + "\n" + [...defs].join("\n") + "\n" + blocks.join("\n\n") + "\n";
}
// dt_level_names: the 51 names of level_script_table (game/level_scripts.cpp).
function names() {
  const t = readFileSync(join(src, "game", "level_scripts.cpp"), "latin1");
  const at = t.indexOf("level_script_info level_script_table[NUM_LEVEL_SCRIPTS] = {");
  if (at < 0) throw new Error("level_script_table not found");
  const body = t.slice(at, t.indexOf("};", at));
  const list = [...body.matchAll(/\{\s*"([^"]*)"/g)].map((m) => m[1]);
  if (list.length !== 51) throw new Error(`level_script_table: ${list.length} names, not 51`);
  return `static const char *const dt_level_names[51] = {\n${list.map((n) => `    "${n}",`).join("\n")}\n};\n`;
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libtables_levels.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "tables_levels", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(tdir, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
writeFileSync(join(out, "names.inc"), names());

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines.
const base = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game"), "-I", out];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...base, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const MOD = ["-DRUST_TABLES_LEVELS"];
const glueObj = compile(join(src, "modern", "rust_tables_levels.cpp"), join(out, "rust_tables_levels.o"), MOD);
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ [TD] (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("tables_levels_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const fixed = [glueObj,
  compile(join(src, "vsdk", "parse.cpp"), join(out, "parse.o")),
  compile(join(src, "vsdk", "norlsallocpool.cpp"), join(out, "norlsallocpool.o")),
  compile(join(tdir, "world_data.cpp"), join(out, "world_data.o")),
  compile(join(tdir, "difftest.cpp"), join(out, "difftest.o"), MOD)];

function build(text, tag) {
  const bfile = join(out, `bodies${tag}.cpp`);
  writeFileSync(bfile, text);
  const objs = [compile(bfile, join(out, `bodies${tag}.o`), MOD), ...fixed];
  const exe = join(out, `tables_levels-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const isFn = (s) => s.startsWith("_Z") && !s.startsWith("_ZTV") && !s.startsWith("_ZTI") && !s.startsWith("_ZTS");
  const fns = stubs.filter(isFn), data = stubs.filter((s) => !isFn(s));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s, i) =>
    `\t.globl\t${s}\n${s}:\n\tleaq\t.Lname${i}(%rip), %rcx\n\tjmp\tdifftest_stub_hit\n`).join("") +
    "\t.section\t.rdata,\"dr\"\n" + fns.map((s, i) => `.Lname${i}:\n\t.asciz\t"${s}"\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  const l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return { exe, stubs };
}

const text = bodies();
const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(text, "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(" ")})`);
  if (args.includes("--no-run")) process.exit(0);
  if (!existsSync(vpp)) { console.error(`tables.vpp not found: ${vpp} (--vpp)`); process.exit(2); }
  const t0 = Date.now();
  const r = spawnSync(exe, [vpp], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const { exe } = build(mutate(text, m), "-mutant");
  const r = spawnSync(exe, [vpp], { encoding: "latin1", env: { ...process.env, TL_DIFFTEST_ONLY: m[0] } });
  const err = r.stderr || "";
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(err);
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]} (${m[1].split("\n")[0].trim()}): ${row ? `${row[2]} differences in ${row[1]} cases` : `no result (exit ${r.status})`} -> ${caught ? "caught" : "NOT CAUGHT"}`);
  if (args.includes("--show")) for (const l of err.split(/\r?\n/).filter((l) => l.startsWith("DIFF "))) console.log(`  ${l.slice(0, 160)}`);
}
process.exit(missed ? 1 : 0);
