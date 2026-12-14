// The differential test of the Rust port's module characters (round 3, 2026-12-14; src/rust/notes/characters.md):
// living_entity_create's C++ source (cut out of game/living_entity.cpp, so the test always runs the unit's current
// text) against the Rust (src/rust/pathfinding/src/characters.rs) through the real glue (modern/rust_characters.cpp,
// RUST_CHARACTERS), on random pools and living lists with logging mocks of every callee
// (src/rust/pathfinding/src/characters/difftest.cpp). Call logs, end states and results must be equal; the glue's
// runtime layout check must report "same on both sides". No game files.
//
//   node tools/rust-characters-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. characters.rs is copied into the build folder with one deliberate one-line
// change in one function (the table below) and the test must report differences; --mutate all runs every mutant
// (20,000 cases each) and prints one line per mutant; exit code 0 only when every mutant was caught.
// The Rust module is compiled alone with rustc (a crate root generated in the build folder), so the test links none of
// the other modules. Symbols nothing here defines become stubs (named by a first link), as the khosani_lab test does.
// Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/characters-difftest.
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
const out = join(repo, "build", "characters-difftest");
mkdirSync(out, { recursive: true });
const rsDir = join(repo, "src", "rust", "pathfinding", "src");

// One mutant per function of characters.rs: [function, text, replacement] (the text is searched after `fn <function>(`).
const MUTANTS = [
  ["rs_characters_first_free", "let mut i = 0usize;", "let mut i = 1usize;"],
  ["format_name", "put(b'#', &mut len);", "put(b'_', &mut len);"],
  ["pick_name", "let mut n: i32 = 1;", "let mut n: i32 = 2;"],
  ["pick_name", "o as *const u8 != skip && ", ""],
  ["rs_living_entity_create", "write_unaligned(layer);", "write_unaligned(layer + 1);"],
  ["rs_living_entity_create", "if t == 5 {", "if t == 6 {"],
  ["rs_living_entity_create", "OFF_TYPE) == 4 {", "OFF_TYPE) == 3 {"],
  ["rs_living_entity_create", "OFF_TYPE) == 7 || placed", "OFF_TYPE) == 7 && placed"],
  ["rs_living_entity_create", "as f64 + 1.0) as f32", "as f64 + 2.0) as f32"],
  ["rs_living_entity_create", ".read_unaligned() == -1 {", ".read_unaligned() == 0 {"],
  ["rs_living_entity_create", "0x40, pos, 1);", "0x40, c.add(OFF_POS), 1);"],
  ["rs_living_entity_create", "loop {\n            rs_cb_characters_error_full();\n        }", "rs_cb_characters_error_full();\n        return core::ptr::null_mut();"],
  ["rs_living_entity_create", "    rs_cb_characters_ai_reset(c);\n", ""],
  ["rs_living_entity_create", "rd_i32(info, INFO_OFF_SIZE), ", "rd_i32(info, INFO_OFF_SIZE) + 1, "],
  ["rs_characters_audit", "sum += (d / CHAR_SIZE) as i64 + 1;", "sum += (d / CHAR_SIZE) as i64;"],
  ["rs_characters_layout", "        OFF_LIVE_NEXT as i64,\n", "        OFF_LIVE_NEXT as i64 + 8,\n"],
];

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = t.indexOf(`fn ${fn}(`);
  if (def < 0) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const slash = (p) => p.replace(/\\/g, "/");

// The C++ reference: living_entity_create's text, from its address comment to the end of its rename window.
const unit = readFileSync(join(repo, "src", "decomp", "game", "living_entity.cpp"), "latin1").replace(/\r\n/g, "\n");
const from = unit.indexOf("// 0x461b80  Confidence: exact.");
const to = unit.indexOf("#ifdef RUST_CHARACTERS\n#undef living_entity_create", from);
if (from < 0 || to < 0) { console.error("living_entity_create (0x461b80) or its rename window not found in living_entity.cpp"); process.exit(1); }
writeFileSync(join(out, "create_extract.inc"), "// Cut from game/living_entity.cpp by tools/rust-characters-difftest.mjs.\n" +
  "#define living_entity_create cpp_living_entity_create\n" + unit.slice(from, to) + "#undef living_entity_create\n");

const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_CHARACTERS"].map((d) => `-D${d}`),
  "-I", join(repo, "src", "decomp", "include"), "-I", join(repo, "src", "decomp", "include", "vsdk"), "-I", out];
const objs = [];
for (const u of [join(repo, "src", "decomp", "modern", "rust_characters.cpp"), join(rsDir, "characters", "difftest.cpp"),
  join(rsDir, "characters", "difftest_lists.c")]) {
  const obj = join(out, u.replace(/^.*[\\/]/, "").replace(/\.(cpp|c)$/, ".o"));
  const r = spawnSync(join(CLANG, u.endsWith(".c") ? "clang.exe" : "clang++.exe"), [...flags, ...(u.endsWith(".c") ? [] : ["-std=c++14"]), "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  objs.push(obj);
}

function buildRust(tag, rsText) {
  const dir = join(out, tag);
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, "characters.rs"), rsText);
  writeFileSync(join(dir, "root.rs"), `#![no_std]\n#[macro_use]\n#[path = "${slash(join(rsDir, "glue.rs"))}"]\npub mod glue;\n` +
    `#[path = "${slash(join(dir, "characters.rs"))}"]\npub mod characters;\n` +
    `#[panic_handler]\nfn panic(_: &core::panic::PanicInfo) -> ! { extern "C" { fn abort() -> !; } unsafe { abort() } }\n` +
    `#[no_mangle]\npub extern "C" fn rust_eh_personality() {}\n`);
  const lib = join(dir, "libcharacters.a");
  const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "characters", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(dir, "root.rs")], { encoding: "latin1" });
  if (rr.status) throw new Error(`rustc failed (${tag})\n${rr.stdout}${rr.stderr}`);
  const exe = join(dir, "characters-difftest.exe");
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(dir, "stubs.s"), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tud2\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(dir, "stubs.o");
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(dir, "stubs.s"), "-o", so], { encoding: "latin1" });
  if (rs.status) throw new Error(`stubs failed\n${rs.stdout}${rs.stderr}`);
  const l = link([so]);
  if (l.status) throw new Error(`link failed\n${l.stdout}${l.stderr}`);
  return { exe, stubs };
}
const run = (exe, cases) => {
  const r = spawnSync(exe, [String(cases), opt("--seed", "1")], { encoding: "latin1", maxBuffer: 1 << 26, timeout: 600000 });
  const text = (r.stdout || "") + (r.stderr || "");
  const layoutSame = /rust characters: layout same on both sides/.test(text);
  const clean = /^characters difftest: .*, 0 differences\r?$/m.test(text);   // the summary line, so a crash or an early exit fails
  return { status: r.status, text, layoutSame, ok: r.status === 0 && layoutSame && clean };
};

const original = readFileSync(join(rsDir, "characters.rs"), "latin1");
const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = buildRust("plain", original.replace(/\r\n/g, "\n"));
  console.log(`built ${exe} (${stubs.length} stubs${stubs.length ? ": " + stubs.join(" ") : ""})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = run(exe, opt("--cases", "100000"));
  process.stdout.write(r.text);
  if (!r.layoutSame) console.log("FAIL: the glue's runtime layout check did not report \"same on both sides\"");
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.ok ? 0 : 1);
}
const list = mut === "all" ? MUTANTS.map((m, i) => i) : MUTANTS.map((m, i) => i).filter((i) => MUTANTS[i][0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}`); process.exit(2); }
let missed = 0;
for (const i of list) {
  const m = MUTANTS[i];
  const { exe } = buildRust(`mutant${i}`, mutate(original, m));
  const r = run(exe, mut === "all" ? "20000" : opt("--cases", "20000"));
  const caught = !r.ok;
  if (!caught) missed++;
  const line = r.text.split(/\n/).filter((l) => /^characters difftest:/.test(l))[0] || `(exit ${r.status})`;
  console.log(`mutant ${i} ${m[0]}: ${caught ? "caught" : "NOT CAUGHT"}${r.layoutSame ? "" : " (layout check)"} - ${line.trim()}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
