// The differential test of the Rust port's localize module (2026-12-13, round 2; src/rust/notes/localize.md): the
// module where Rust owns the data. Two live instances, as in the --rust-check build: the C++ unit compiled with
// RUST_LOCALIZE_CHECK (functions and statics cpp_*) and the Rust module in shadow mode, fed the same calls on random
// synthetic tables (escapes, the German and French remaps, the font-remap exceptions, full buffers and pools); every
// result is compared by content and the whole state after each load. See src/rust/pathfinding/src/localize/difftest.cpp.
// No game files.
//
//   node tools/rust-localize-difftest.mjs [--cases N (2000)] [--seed S (1)] [--no-run] [--cpp-unit FILE]
//                                         [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test's row for that function (the
// table's third column: the comparison that must see it) must report differences. --mutate all runs every mutant in
// turn (300 cases each); exit code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/localize/difftest_root.rs); the glue
// modern/rust_localize.cpp (check mode) gives the Rust its file shims and the test its state comparison; the real
// vsdk/stringpool.cpp. Game functions nothing here calls are generated as stubs (named by a first link), as in
// tools/rust-ghost_rider-difftest.mjs. Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm
// target. Output: build/localize-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "localize-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = resolve(opt("--cpp-unit", join(src, "vsdk", "unnamed_localize_0x503f60.cpp")));

// One deliberate change per function: [function, text in its body, replacement, the row that must see it]. Applied to
// the first match after the function's definition line.
const MUTANTS = [
  ["localize_unescape", "c = '\\n';", "c = '\\r';", "unescape"],
  ["localize_strdup", "allocate_in_mempool(strlen(text) + 1)", "allocate_in_mempool(strlen(text) + 17)", "level_init"],
  ["localize_table_add", "if (p->hash == english_hash && _stricmp(p->text, text) == 0)", "if (p->hash == english_hash)", "load_non_level"],
  ["localize_set_string_raw", "localize_strings[id] = localize_strdup(text);", "localize_strings[id] = (char *)text;", "set_string_raw"],
  ["localize_table_lookup", "return (char *)english;", "return (char *)\"INVALID\";", "item_name"],
  ["localize_hash", "hash = _rotl(hash, 6) ^ *text;", "hash = _rotl(hash, 6) ^ (unsigned char)*text;", "hash"],
  ["localize_load_strings", "for (int i = localize_max_string_id + 1; i < 1000; i++)", "for (int i = localize_max_string_id + 1; i < 999; i++)", "init"],
  ["localize_set_string", "case 942:", "case 943:", "load_non_level"],
  ["localize_parse_string_line", "tf->ParseString(text, sizeof(text), '{', '}');", "tf->ParseString(text, 24, '{', '}');", "init"],
  ["localize_load_names", "hashes[id] = localize_hash(text);", "hashes[id] = localize_hash(text) + 1;", "load_non_level"],
  ["localize_load_non_level", "localize_names2_loaded = 1;", "localize_names2_loaded = 2;", "init"],
  ["localize_add_if_missing", "if (*hashes == hash)", "if (*hashes == hash + 1)", "level_init"],
  ["localize_load_level_table", "char *comment = strstr(text, \"#\");", "char *comment = strstr(text, \"@\");", "level_init"],
  ["localize_clear_level", "localize_level_loaded = 0;", "localize_level_loaded = 2;", "clear_level"],
  ["localize_level_init", "localize_level_loaded = 1;", "localize_level_loaded = 0;", "level_init"],
  ["localize_init", "localize_names1_loaded = 0;", "localize_names1_loaded = 0; localize_level_loading = 1;", "init"],
  ["localize_topic_name", "localize_topic_table", "localize_script_table", "topic_name"],
  ["localize_item_name", "localize_item_table", "localize_quest_table", "item_name"],
  ["localize_stub_ret0", "return 0;", "return 1;", "stub_ret0"],
  ["localize_quest_name", "localize_quest_table", "localize_item_table", "quest_name"],
  ["localize_script_name", "localize_script_table", "localize_topic_table", "script_name"],
  ["localize_set_language", "localize_french_punct = 1;", "localize_french_punct = 0;", "set_language"],
  ["localize_get_language_name_buf", ".name);", ".code);", "get_language_name_buf"],
  ["localize_get_language_code_buf", ".code);", ".name);", "get_language_code_buf"],
  ["localize_remap_charset", "case '\\xdf': text[i] = '\\xbc'; break;", "case '\\xdf': text[i] = '\\xbd'; break;", "remap_charset"],
  ["localize_get_string_ptr", "return &localize_strings[id];", "return &localize_strings[id ? id - 1 : 0];", "get_string_ptr"],
  ["localize_string_or_invalid", "if (p != NULL && *p != NULL)", "if (p != NULL)", "string_or_invalid"],
  ["localize_get_language_name", ".name;", ".code;", "get_language_name"],
];

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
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
const lib = join(out, "liblocalize.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "localize", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "localize", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's check pair.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_LOCALIZE", "RUST_LOCALIZE_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_localize.cpp"), join(out, "rust_localize.o"));
const poolObj = compile(join(src, "vsdk", "stringpool.cpp"), join(out, "stringpool.o"));
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "localize", "difftest.cpp"), join(out, "difftest.o"));

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, poolObj, testObj];
  const exe = join(out, `localize-difftest${tag}.exe`);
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
  const r = spawnSync(exe, [opt("--cases", "2000"), opt("--seed", "1")], { encoding: "latin1", maxBuffer: 1 << 26 });
  process.stdout.write((r.stdout || "") + (r.stderr || ""));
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "300" : "2000"), opt("--seed", "1")], { encoding: "latin1", maxBuffer: 1 << 26 });
  const o = (r.stdout || "") + (r.stderr || "");
  const row = new RegExp(`^\\s+${m[3]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(o);
  const total = /(\d+) differences\s*$/m.exec(o.split("\n").find((l) => l.startsWith("localize difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} ${m[3]} comparisons` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
