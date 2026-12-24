// The differential test of the crate's formatting and number reading (src/rust/pathfinding/src/cfmt.rs, round 15 stage 1,
// 2026-12-23; src/rust/notes/format.md) against the C runtime the game links: builds
// src/rust/pathfinding/src/cfmt/difftest.rs with rustc and llvm-mingw's linker and libraries and runs it. Every format
// literal of the crate goes in (read from its source), and the formats of text tables with --tables. No game file is built in.
//
//   node tools/rust-format-difftest.mjs [--rounds N (1000000)] [--seed S (1)] [--tables DIR] [--no-run]
//   node tools/rust-format-difftest.mjs --mutate all|NAME [--rounds N (20000)]
// --tables: every *.tbl of DIR (e.g. extracted with tools/vpp.mjs) gives its quoted texts that contain a conversion.
// --mutate: a copy of cfmt.rs with one deliberate change goes to build/rust-format-difftest/m/ (never into the source
// tree); the test must report differences. Exit code 0 only if every mutant was caught.
//
// Needs CLANG_DIR (llvm-mingw) and rustc. Exit code: the test's (0 = no difference).
import { mkdirSync, existsSync, readFileSync, writeFileSync, readdirSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const crate = join(repo, "src", "rust", "pathfinding", "src");
const out = join(repo, "build", "rust-format-difftest");
mkdirSync(out, { recursive: true });

// The formats: every string literal of the crate's Rust with a % (plain, c"" and b"" forms; \0 at the end dropped).
const conv = /%[-+ #0]*[0-9*]*(\.[0-9*]*)?(hh|h|ll|l|I64|I32|I|z)?[diouxXcsfFeEgGpaA]/;
const formats = new Set();
function walk(d) {
  for (const e of readdirSync(d, { withFileTypes: true })) {
    const p = join(d, e.name);
    if (e.isDirectory()) { if (e.name !== "cfmt") walk(p); }
    else if (/\.(rs|inc)$/.test(e.name))
      for (const m of readFileSync(p, "utf8").matchAll(/"((?:[^"\\]|\\[\s\S])*)"/g)) add(m[1]);
  }
}
function add(s) {
  s = s.replace(/\\\r?\n\s*/g, "").replace(/\\0$/, "").replace(/\\"/g, '"').replace(/\\x([0-9a-f]{2})/gi, (_, h) => String.fromCharCode(parseInt(h, 16)));
  if (conv.test(s) && !/[\n\0]/.test(s) && !/%[ln]?[SCnZ]|%l[sc]/.test(s)) formats.add(s);
}
walk(crate);
const inCrate = formats.size;
const tdir = opt("--tables");
if (tdir) for (const f of readdirSync(tdir).filter((f) => /\.tbl$/i.test(f)))
  for (const m of readFileSync(join(tdir, f), "latin1").matchAll(/["{]([^"{}\r\n]*%[^"{}\r\n]*)["}]/g)) add(m[1]);
const list = join(out, "formats.txt");
writeFileSync(list, [...formats].join("\n"), "latin1");
console.log(`${inCrate} format literals of the crate, ${formats.size - inCrate} of the text tables`);

function build(glue, exe) {
  // The test includes ../glue.rs; a mutant has its own copy of the three files.
  const r = spawnSync("rustc", ["--edition", "2021", "--crate-name", "format_dt", "--target", RUST_TARGET, "-A", "warnings", "-C", "opt-level=2",
    "-C", `linker=${join(CLANG, "x86_64-w64-mingw32-clang.exe")}`, "-o", exe, join(glue, "cfmt", "difftest.rs")], { encoding: "latin1" });
  if (r.error || r.status) { console.error(`rustc failed\n${r.stdout}${r.stderr}`); return false; }
  return true;
}
const run = (exe, rounds) => spawnSync(exe, [String(rounds), opt("--seed", "1"), list], { encoding: "latin1", maxBuffer: 1 << 26, timeout: 3600000 });

// name, text, replacement (each text occurs once in cfmt.rs)
const mutants = [
  ["tie", "(self.n > k + 1 || odd)", "true"],
  ["carry", "self.point += 1;\n            } else {", "} else {"],
  ["g-threshold", "exp_form = e < -4 ||", "exp_form = e < -5 ||"],
  ["g-strip", "prec = prec.min(used.max(0) as usize);", "prec = prec.min(used.max(1) as usize);"],
  ["exp-digits", "if m >= 100 {", "if m >= 10 {"],
  ["zero-with-precision", "self.zero && self.prec.is_none()", "self.zero"],
  ["minus-zero", "x.is_sign_negative());\n        if !x", "x < 0.0);\n        if !x"],
  ["nan", "m >> 51 != 0", "m >> 50 != 0"],
  ["short", "(Size::Short, true) => bits as i16 as i64 as u64", "(Size::Short, true) => bits as i32 as i64 as u64"],
  ["null-text", "b\"(null)\\0\"", "b\"(nil)\\0\""],
  ["star-minus", "s.minus |= w < 0;", "s.minus = w < 0;"],
  ["negative-precision", "if p < 0 { None }", "if p < 0 { Some(0) }"],
  ["c99-end", "b.n.min(cap - 1)", "b.n.min(cap)"],
  ["nan-zeros", "self.zero && dot && x.is_sign_negative()", "false"],
  ["size-i", "while *f == b'I' && is_size(*f.add(1)) {", "while *f == b'I' && *f.add(1) == b'I' {"],
  ["invalid", "if is_size(*f) {\n                return false;", "if is_size(*f) {\n                return true;"],
  ["literal", "_ => o.raw(f, 1),", "_ => {}"],
  ["star-then-digits", "if (*f).is_ascii_digit() {\n                match number(&mut f) {\n                    Some(p)", "if s.prec == Some(0) \u0026\u0026 (*f).is_ascii_digit() {\n                match number(\u0026mut f) {\n                    Some(p)"],
  ["truncated-result", "!buf.is_null() && n > cap { -1 }", "!buf.is_null() && n >= cap { -1 }"],
  ["truncated-end", "if !buf.is_null() && b.n < cap {", "if !buf.is_null() {"],
  ["small-digits", "let sh = (-e2).min(9);", "let sh = (-e2).min(9); if e2 > -10 && b > unit + 100 { g[b - 1] ^= 1; }"],
  ["hex-tie", "rest > half || rest == half && m & 1 == 1", "rest >= half"],
  ["hex-read", "(more || q & 1 == 1)", "q & 1 == 1"],
  ["hex-denormal", "let low = (1 - T::BIAS - top).max(0);", "let low = (2 - T::BIAS - top).max(0);"],
  ["nan-read", "infinity | 1), k + 5", "infinity | 3), k + 5"],
  ["file-buffer", "if self.n == self.b.len() {", "if self.n == self.b.len() - 1 { self.n -= 1; } if self.n == self.b.len() {"],
  ["strtol-range", "if r.m > 1 << 31 { i32::MIN }", "if r.m > 1 << 32 { i32::MIN }"],
  ["strtoul-sign", "(r.m as u32).wrapping_neg()\n    } else {\n        r.m as u32", "r.m as u32\n    } else {\n        r.m as u32"],
  ["base-0", "if at(i) == b'0' { 8 } else { 10 }", "10"],
  ["space", "(9..=13).contains(&c)", "(9..=12).contains(&c)"],
  ["infinity", "n if n == 3 || n > 3 && !strict", "n if n >= 3"],
  ["tie-slip", "part >> 32 != 0 && m & 3 == 1", "part >> 33 != 0 && m & 3 == 1"],
  ["scan-width", "while n < width && *s != 0", "while n <= width && *s != 0"],
  ["scan-eof", "return fail(got, s);\n        }\n        let Some", "return got;\n        }\n        let Some"],
  ["scan-double-rounding", "match read_real::<f32>(s, width, true) {\n                        Ok(r) => r,", "match read_real::<f64>(s, width, true) {\n                        Ok(r) => (r.0 as f32, r.1),"],
];
const pick = opt("--mutate");
if (!pick) {
  const exe = join(out, "format_dt.exe");
  if (!build(crate, exe)) process.exit(1);
  if (args.includes("--no-run")) process.exit(0);
  const r = run(exe, opt("--rounds", "1000000"));
  process.stdout.write((r.stdout || "") + (r.stderr || ""));
  if (r.status !== 0 && r.status !== 1) console.error(`the test ended with status ${r.status} ${r.signal ?? ""}`);
  process.exit(r.status ?? 1);
}
const dir = join(out, "m");
mkdirSync(join(dir, "cfmt"), { recursive: true });
const src = readFileSync(join(crate, "cfmt.rs"), "utf8").replace(/\r\n/g, "\n");
writeFileSync(join(dir, "glue.rs"), readFileSync(join(crate, "glue.rs")));
writeFileSync(join(dir, "cfmt", "difftest.rs"), readFileSync(join(crate, "cfmt", "difftest.rs")));
let missed = 0, n = 0;
for (const [name, from, to] of mutants.filter((m) => pick === "all" || m[0] === pick)) {
  n++;
  if (src.split(from).length !== 2) { console.log(`${name}: its text occurs ${src.split(from).length - 1} times`); missed++; continue; }
  writeFileSync(join(dir, "cfmt.rs"), src.replace(from, () => to));
  const exe = join(dir, "mutant.exe");
  if (!build(dir, exe)) { console.log(`${name}: does not build`); missed++; continue; }
  const r = run(exe, opt("--rounds", "20000"));
  const rows = (r.stdout || "").split("\n").filter((l) => /cases +[1-9]\d* differences/.test(l)).map((l) => l.trim().replace(/ {2,}/g, " "));
  const caught = r.status === 1 && rows.length > 0;
  if (!caught) missed++;
  console.log(`${name}: ${caught ? "caught" : `MISSED (status ${r.status})`} ${rows.join("; ")}`);
}
console.log(`${n} mutants, ${missed} missed`);
process.exit(missed || !n ? 1 : 0);
