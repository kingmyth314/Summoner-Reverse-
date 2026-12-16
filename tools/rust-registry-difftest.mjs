// The differential test of the Rust port's pilot `registry` (round 5, 2026-12-15; src/rust/notes/registry.md): the
// host unit modern/registry.cpp against its Rust (src/rust/pathfinding/src/registry.rs), out of the game, in the check
// build's arrangement (the glue modern/rust_registry.cpp in check mode compares every call). Random calls of the seven
// public functions over a scratch ini, one run per ini variant (the game size is read once per process), and the
// pure pieces against the CRT. See src/rust/pathfinding/src/registry/difftest.cpp. No game files; the real registry is
// only read (the test sends every write to a fake key or an invalid handle).
//
//   node tools/rust-registry-difftest.mjs [--cases N (3000)] [--seed S (1)] [--variants V (40)] [--no-run]
//                                         [--mutate NAME|all]
//
// --mutate NAME: the negative control. registry.rs is copied into the build folder with one deliberate change in the
// Rust function NAME (the table below; never in the source tree), and the row named in the table's last column must
// report differences. --mutate all runs every mutant in turn (fewer cases); exit code 0 only if every one was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/registry/difftest_root.rs). Its one crate
// dependency, windows-sys, comes from the cargo build of the crate (tools/rust-build.mjs, build/rust-pathfinding):
// rustc gets `--extern windows_sys=<its rlib>` and `-L dependency=` for it and windows-link. Needs CLANG_DIR
// (llvm-mingw) and cargo / rustc with the x86_64-pc-windows-gnullvm target. Output: build/registry-difftest.
import { mkdirSync, existsSync, writeFileSync, readFileSync, readdirSync, statSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET, cargoBuildRust } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "registry-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const rsDir = join(repo, "src", "rust", "pathfinding", "src");

// One deliberate change per Rust function: [function, text in its body, replacement, the row that must see it].
const MUTANTS = [
  ["rs_registry_RegOpenKeyExA", "return ERROR_NOT_ENOUGH_MEMORY as i32;", "return ERROR_FILE_NOT_FOUND as i32;", "RegOpenKeyExA"],
  ["rs_registry_RegCreateKeyExA", "*disp = REG_OPENED_EXISTING_KEY;", "*disp = 1;", "RegCreateKeyExA"],
  ["rs_registry_RegQueryValueExA", "b\"not set\"", "b\"not found\"", "RegQueryValueExA"],
  ["rs_registry_RegSetValueExA", "val.s(b\"dword:\").hex(v, 8, true);", "val.s(b\"dword:\").hex(v, 8, false);", "RegSetValueExA"],
  ["rs_registry_RegDeleteValueA", "write_ini(key.as_ptr(), core::ptr::null());", "write_ini(key.as_ptr(), b\"\\0\".as_ptr());", "RegDeleteValueA"],
  ["rs_registry_RegDeleteKeyA", "ERROR_SUCCESS as i32 // nothing to delete", "ERROR_FILE_NOT_FOUND as i32 // nothing to delete", "RegDeleteKeyA"],
  ["rs_registry_RegCloseKey", ".used = false;", ".used = true;", "RegCloseKey"],
  ["read_size", "registry_reg_width = if w > 0 { w } else { 1024 };", "registry_reg_width = if w > 1 { w } else { 1024 };", "RegQueryValueExA"],
  ["fake_index", "v < FAKE_BASE + MAX_FAKE &&", "v < FAKE_BASE + MAX_FAKE - 1 &&", "RegQueryValueExA"],
  ["resolve_game_key", "if *rest == b'\\\\' {", "if *rest == b'/' {", "RegOpenKeyExA"],
  ["make_fake", "lstrcpynA(f.sub.as_mut_ptr(), sub, SUB_LEN as c_int);", "lstrcpynA(f.sub.as_mut_ptr(), sub, SUB_LEN as c_int - 1);", "RegOpenKeyExA"],
  ["store_name", "let sep: &[u8] = if !sub.is_empty() { b\"\\\\\" } else { b\"\" };", "let sep: &[u8] = if !sub.is_empty() { b\"/\" } else { b\"\" };", "RegQueryValueExA"],
  ["return_value", "if cap < len {", "if cap <= len {", "RegQueryValueExA"],
  ["return_dword", "return_value(REG_DWORD, b.as_ptr(), 4,", "return_value(REG_BINARY, b.as_ptr(), 4,", "RegQueryValueExA"],
  ["return_string", "strlen(s) as u32 + 1,", "strlen(s) as u32,", "RegQueryValueExA"],
  ["query_config_value", "return return_dword(0, lp_type, lp_data, lp_cb);", "return return_dword(1, lp_type, lp_data, lp_cb);", "RegQueryValueExA"],
  ["query_stored_value", "rs_registry_strtoul16(r.add(6))", "rs_registry_strtoul16(r.add(5))", "RegQueryValueExA"],
  ["format_sz", "let prec = (if cb != 0 { cb - 1 } else { 0 }) as i32;", "let prec = cb as i32;", "RegSetValueExA"],
  ["rs_registry_atoi", "while is_space(*p) {", "while *p == b' ' {", "atoi"],
  ["rs_registry_strtoul16", "(v as u32).wrapping_neg()", "v as u32", "strtoul16"],
  ["rs_registry_scan_hex2", "let mut width = 2;", "let mut width = 3;", "scan_hex2"],
  ["clamp_scale", "if p <= 0 || p > 100 {", "if p <= 0 || p > 99 {", "clamp_scale"],
  ["cat_into", "if n >= cap - 1 {", "if n >= cap {", "cat3"],
  ["stricmp_eq", "if lower(x) != lower(y) {", "if x != y {", "RegQueryValueExA"],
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

// windows-sys: the cargo build of the crate (offline: Cargo.lock names only windows-sys 0.61.2 and windows-link 0.2.1,
// fetched by the lead) leaves their rlibs in its target folder; the newest of each is used.
process.env.CARGO_NET_OFFLINE = "true";
const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const libGame = cargoBuildRust(repo);
const targetDir = resolve(dirname(libGame), "..", "..");
function newest(dir, re, found = []) {
  for (const e of readdirSync(dir)) {
    const p = join(dir, e), s = statSync(p);
    if (s.isDirectory()) newest(p, re, found);
    else if (re.test(e)) found.push([s.mtimeMs, p]);
  }
  return found;
}
const pickNewest = (re) => {
  const f = newest(targetDir, re).sort((a, b) => b[0] - a[0]);
  if (!f.length) { console.error(`no ${re} under ${targetDir}`); process.exit(1); }
  return f[0][1];
};
const wsys = pickNewest(/^libwindows_sys-[0-9a-f]+\.rlib$/), wlink = pickNewest(/^libwindows_link-[0-9a-f]+\.rlib$/);
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
function buildRust(root, lib) {
  const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "registry", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "--extern", `windows_sys=${wsys}`,
    "-L", `dependency=${dirname(wsys)}`, "-L", `dependency=${dirname(wlink)}`, "-o", lib, root], { encoding: "latin1" });
  if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
  return lib;
}

// The 64-bit player build's flags and defines (tools/link-build.mjs), plus the module's check pair.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_REGISTRY", "RUST_REGISTRY_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const objs = [compile(join(src, "modern", "registry.cpp"), join(out, "registry.o")),
  compile(join(src, "modern", "rust_registry.cpp"), join(out, "rust_registry.o")),
  compile(join(rsDir, "registry", "difftest.cpp"), join(out, "difftest.o"))];

function link(lib, tag) {
  const exe = join(out, `registry-difftest${tag}.exe`);
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib, "-ladvapi32", "-luser32"],
    { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return exe;
}

// Runs every ini variant; returns the summed rows.
function runAll(exe, cases, variants) {
  const rows = new Map();
  let firstDiffs = "";
  for (let v = 0; v < variants; v++) {
    const r = spawnSync(exe, [String(cases), opt("--seed", "1"), String(v), join(out, `variant${v % 4}.ini`)], { encoding: "latin1", maxBuffer: 1 << 26 });
    const o = (r.stdout || "") + (r.stderr || "");
    if (!/registry difftest:/.test(o)) { console.error(`variant ${v}: no result (exit ${r.status})\n${o.slice(-2000)}`); process.exit(1); }
    for (const m of o.matchAll(/^\s+(\S+)\s+(\d+) calls (\d+) differences/gm)) {
      const p = rows.get(m[1]) || [0, 0];
      rows.set(m[1], [p[0] + Number(m[2]), p[1] + Number(m[3])]);
    }
    if (/differs/.test(o) && firstDiffs.length < 4000) firstDiffs += `variant ${v}:\n` + o.split("\n").filter((l) => /differs/.test(l)).slice(0, 4).join("\n") + "\n";
  }
  return { rows, firstDiffs };
}

const lib = buildRust(join(rsDir, "registry", "difftest_root.rs"), join(out, "libregistry.a"));
const mut = opt("--mutate");
if (!mut) {
  const exe = link(lib, "");
  console.log(`built ${exe} (windows-sys ${wsys})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now(), cases = Number(opt("--cases", "3000")), variants = Number(opt("--variants", "40"));
  const { rows, firstDiffs } = runAll(exe, cases, variants);
  let total = 0;
  for (const [name, [n, d]] of rows) { console.log(`  ${name.padEnd(18)} ${n} calls ${d} differences`); total += d; }
  if (firstDiffs) console.log(firstDiffs);
  console.log(`registry difftest: ${variants} ini variants x ${cases} cases: ${total} differences (${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(total ? 1 : 0);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const text = readFileSync(join(rsDir, "registry.rs"), "utf8");
const glueRs = join(rsDir, "glue.rs").replace(/\\/g, "/");
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant_registry.rs");
  writeFileSync(file, mutate(text, m));
  const root = join(out, "mutant_root.rs");
  writeFileSync(root, readFileSync(join(rsDir, "registry", "difftest_root.rs"), "utf8")
    .replace('#[path = "../glue.rs"]', `#[path = "${glueRs}"]`).replace('#[path = "../registry.rs"]', `#[path = "${file.replace(/\\/g, "/")}"]`));
  const exe = link(buildRust(root, join(out, "libregistry-mutant.a")), "-mutant");
  const { rows } = runAll(exe, mut === "all" ? 800 : 3000, mut === "all" ? 12 : 40);
  const row = rows.get(m[3]);
  const caught = row && row[1] > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[1]} differences in ${row[0]} ${m[3]} calls` : "no row"} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
