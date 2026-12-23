// The differential test of round 14's traces_b number printing (2026-12-22; src/rust/notes/traces_b.md): the Rust
// formatting of the sound and file trace writers (src/rust/pathfinding/src/traces_b/fmt.rs: %.9g, %d, %u, %lld, %x,
// %016llx, FNV-1a, the two "word" sanitisers) against the C runtime's printf as the 64-bit game build calls it (the same
// clang flags), out of the game. Every float of [2^20, 2^24) (the 9-digit ties), of the %e / %f switches near 1e-4 and
// 1e9 and of the denormals' low end, NaN and infinity patterns, random floats and doubles; then 300,000 lines through
// fprintf to a text-mode file against the Rust bytes through fwrite, compared byte for byte.
//
//   node tools/rust-traces_b-difftest.mjs [--cases N (2000000)] [--seed S (1)] [--mutate NAME|all]
//
// --mutate: the negative control; fmt.rs is copied into the build folder with one deliberate change (the table below),
// and the test must report differences. Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target.
// Output: build/traces_b-difftest.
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
const out = join(repo, "build", "traces_b-difftest");
mkdirSync(out, { recursive: true });
const dir = join(repo, "src", "rust", "pathfinding", "src", "traces_b");
const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");

// [name, text, replacement]: each must make the test report differences.
const MUTANTS = [
  ["g9-switch-high", "if x < -4 || x >= 9 {", "if x < -4 || x >= 10 {"],
  ["g9-switch-low", "if x < -4 || x >= 9 {", "if x < -5 || x >= 9 {"],
  ["g9-precision", "write!(e, \"{:.8e}\", a)", "write!(e, \"{:.7e}\", a)"],
  ["g9-trailing-zeros", "while keep > 1 && digits[keep - 1] == b'0' {", "while keep > 2 && digits[keep - 1] == b'0' {"],
  ["g9-exponent-digits", "put(b'0' + ((ax / 10) % 10) as u8, &mut n);", ""],
  ["g9-nan", "b\"nan(ind)\"", "b\"nan\""],
  ["g9-neg-zero", "if neg {\n        put(b'-', &mut n);\n    }\n    let a", "let a"],
  ["hex32-zero", "if d != 0 || started || i == 0 {", "if d != 0 || started {"],
  ["dec64-min", "(v as i128).unsigned_abs() as u64", "(-(v as i128)) as u64 & 0x7fff_ffff_ffff_ffff"],
  ["fnv-seed", "pub const FNV0: u64 = 1469598103934665603;", "pub const FNV0: u64 = 1469598103934665604;"],
  ["word-ft-percent", "|| c == b'%' { b'_' }", "{ b'_' }"],
  ["word-ft-cap", "while *t.add(j) != 0 && j < max && k + 1 < cap {", "while *t.add(j) != 0 && j < max && k < cap {"],
  ["word-sl-empty", "    if k == 0 {\n        o.c(b'~');\n    }\n}\n\n/// file_trace", "}\n\n/// file_trace"],
];

const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32", "-DMODERN_BUILD", "-DFIXED_BUILD"];
const obj = join(out, "difftest.o");
{
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", join(dir, "difftest.cpp"), "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed\n${r.stdout}${r.stderr}`); process.exit(1); }
}
function build(root, tag) {
  const lib = join(out, `libtraces_b${tag}.a`), exe = join(out, `traces_b-difftest${tag}.exe`);
  const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "traces_b", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, obj, lib], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return exe;
}
function run(exe, cases) {
  const fc = join(out, "fprintf-cpp.txt"), fr = join(out, "fprintf-rust.txt");
  const r = spawnSync(exe, [String(cases), opt("--seed", "1"), fc, fr], { encoding: "latin1", maxBuffer: 1 << 26 });
  const o = (r.stdout || "") + (r.stderr || "");
  if (!/traces_b difftest:/.test(o)) { console.error(`no result (exit ${r.status})\n${o.slice(-2000)}`); process.exit(1); }
  const a = readFileSync(fc), b = readFileSync(fr);
  let fileDiff = "";
  if (!a.equals(b)) {
    let i = 0;
    while (i < a.length && i < b.length && a[i] === b[i]) i++;
    const line = a.subarray(0, i).toString("latin1").split("\n").length;
    fileDiff = `fprintf files differ at byte ${i} (line ${line}; sizes ${a.length} / ${b.length})`;
  }
  const total = Number(/traces_b difftest: (\d+) differences/.exec(o)[1]);
  return { o, total, fileDiff, lines: a.toString("latin1").split("\n").length - 1 };
}

const mut = opt("--mutate");
if (!mut) {
  const t0 = Date.now();
  const { o, total, fileDiff, lines } = run(build(join(dir, "difftest_root.rs"), ""), Number(opt("--cases", "2000000")));
  process.stdout.write(o);
  console.log(fileDiff || `fprintf path: ${lines} lines, byte-identical`);
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(total || fileDiff ? 1 : 0);
}
const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const text = readFileSync(join(dir, "fmt.rs"), "utf8").replace(/\r\n/g, "\n");
let missed = 0;
for (const [name, from, to] of list) {
  if (!text.includes(from)) { console.error(`mutant ${name}: text not found`); process.exit(2); }
  const f = join(out, "mutant_fmt.rs");
  writeFileSync(f, text.replace(from, to));
  const root = join(out, "mutant_root.rs");
  writeFileSync(root, readFileSync(join(dir, "difftest_root.rs"), "utf8").replace('#[path = "fmt.rs"]', `#[path = "${f.replace(/\\/g, "/")}"]`));
  const { total, fileDiff } = run(build(root, "-mutant"), 200000);
  const caught = total > 0 || !!fileDiff;
  if (!caught) missed++;
  console.log(`mutant ${name}: ${total} differences${fileDiff ? ", " + fileDiff : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
