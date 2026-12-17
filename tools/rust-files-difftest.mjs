// The differential test of the Rust port's module `files` (round 7, 2026-12-16; src/rust/notes/files.md): the eight
// units (vsdk/file_packfile.cpp, vsdk/unnamed_linefile_0x558340.cpp, vsdk/unnamed_crc32_0x5520d0.cpp,
// vsdk/stringpool.cpp, vsdk/cmdline.cpp, vsdk/registry.cpp, game/summoner_cd.cpp,
// vsdk/unnamed_build_stamp_0x52f450.cpp) against their Rust (src/rust/pathfinding/src/files.rs), out of the game, in the
// check build's arrangement: the glue modern/rust_files.cpp in check mode runs the C++ with its world calls recorded,
// then the Rust with them replayed, and compares (results, state, written bytes, the world calls). The driver
// (src/rust/pathfinding/src/files/difftest.cpp) writes packfiles and text files into build/files-difftest/work and
// calls every ported function with random inputs; the registry is a fake in memory. No game files.
//
//   node tools/rust-files-difftest.mjs [--cases N (2000)] [--seed S (1)] [--runs R (4)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME[,NAME...]: the negative control. files.rs is copied into the build folder with one deliberate change in the Rust
// function NAME (the table below; never in the source tree), and the row named in the table's last column must report
// differences. --mutate all runs every mutant in turn (fewer cases); exit code 0 only if every one was caught.
// Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/files-difftest.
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
const out = join(repo, "build", "files-difftest");
const work = join(out, "work");
mkdirSync(work, { recursive: true });
const src = join(repo, "src", "decomp");
const rsDir = join(repo, "src", "rust", "pathfinding", "src");

// One deliberate change per Rust function: [function, text in its body, replacement, the row that must see it].
const MUTANTS = [
  ["rs_files_packfile_init", "packfile_initialized = 1;", "packfile_initialized = 2;", "packfile_init"],
  ["rs_files_packfile_release_string_pool", "if packfile_initialized != 0 {", "if packfile_initialized == 0 {", "packfile_release_string_pool"],
  ["rs_files_packfile_lookup_insert", "(*l).entry = entry;", "(*l).entry = entry.add(1);", "packfile_read_directory"],
  ["rs_files_packfile_check_header", "(*header).version < 1", "(*header).version < 2", "packfile_check_header"],
  ["rs_files_packfile_read_directory", "(*e).hdd_file = null_mut();", "(*e).hdd_file = 8 as *mut FILE;", "packfile_read_directory"],
  ["rs_files_packfile_hash", "(h as i32).wrapping_abs()", "(h as i32).wrapping_abs() ^ 1", "packfile_hash"],
  ["rs_files_packfile_assign_offsets", "(*e).sector = sector;", "(*e).sector = sector + 1;", "packfile_assign_offsets"],
  ["rs_files_packfile_alloc_directory", "packfile_num_entries = packfile_num_entries.wrapping_add((*pf).num_files);", "packfile_num_entries = packfile_num_entries.wrapping_add((*pf).num_files + 1);", "packfile_alloc_directory"],
  ["load", "let n = if remaining > 32 { 32 } else { remaining };", "let n = if remaining > 31 { 31 } else { remaining };", "packfile_add"],
  ["rs_files_packfile_load_cd", "load(pf, files_cb_cd_root_path())", "load(pf, files_cb_install_path())", "packfile_add"],
  ["rs_files_packfile_load_hdd", "load(pf, files_cb_install_path())", "load(pf, files_cb_cd_root_path())", "packfile_init"],
  ["rs_files_packfile_add", "(*pf).flags = (where_ == 2) as i32;", "(*pf).flags = (where_ == 1) as i32;", "packfile_add"],
  ["rs_files_packfile_find_packfile", "if stricmp_eq(name, (*pf).name.as_ptr()) {", "if name == (*pf).name.as_ptr() {", "packfile_find_packfile"],
  ["rs_files_packfile_find", "if (*(*l).entry).name.is_null() {", "if !(*(*l).entry).name.is_null() {", "packfile_find"],
  ["rs_files_packfile_fopen", "(*entry).sector.wrapping_mul(SECTOR), 0);\n        } else {", "(*entry).sector.wrapping_mul(SECTOR), 1);\n        } else {", "packfile_fopen"],
  ["rs_files_packfile_fclose", "(*entry).hdd_file = null_mut();", "", "packfile_fclose"],
  ["rs_files_packfile_fseek", "return 0;\n        }\n        let off", "return 1;\n        }\n        let off", "packfile_fseek"],
  ["rs_files_packfile_fread", "r as c_int", "(r as c_int) & !1", "packfile_fread"],
  ["rs_files_packfile_fread", "if rs_files_plant_fault != 0 &&", "if rs_files_plant_fault == 0 &&", "packfile_fread"],
  ["rs_files_packfile_fstatus", "    1\n", "    0\n", "packfile_fstatus"],
  ["rs_files_packfile_read_whole_file", "size, (*pf).file_size);", "(*pf).file_size, size);", "packfile_read_whole_file"],
  ["rs_files_packfile_find_in_packfile", "*offset = (*e).sector.wrapping_mul(SECTOR);", "*offset = (*e).sector;", "packfile_find_in_packfile"],
  ["rs_files_crc_init_table", "crc32_table_inited = true;", "crc32_table_inited = false;", "Crc32::init_table"],
  ["rs_files_crc_init", "(*c).value = 0;", "(*c).value = 1;", "Crc32::init"],
  ["rs_files_crc_update", "^ (v >> 8);", "^ (v >> 7);", "Crc32::update"],
  ["rs_files_crc_get", "(*c).value\n", "(*c).value ^ 1\n", "Crc32::get"],
  ["rs_files_sp_init", "(*sp).length = 0;", "(*sp).length = 1;", "StringPool::Init"],
  ["rs_files_sp_allocate", "(*sp).count = 0;", "(*sp).count = 1;", "StringPool::Allocate"],
  ["rs_files_sp_reset", "(*sp).count = 0;", "", "StringPool::Reset"],
  ["rs_files_sp_release", "(*sp).max_length = 0;", "", "StringPool::Release"],
  ["rs_files_sp_get_length", "(*sp).length\n", "(*sp).count\n", "StringPool::GetLength"],
  ["rs_files_sp_add", "(*sp).count += 1;", "(*sp).count += 2;", "StringPool::Add"],
  ["rs_files_sp_add_unique", "if stricmp_eq(p, s) {", "if *p == *s {", "StringPool::AddUnique"],
  ["rs_files_sp_add_quoted", "rs_files_sp_add(sp, buf.as_ptr())", "rs_files_sp_add(sp, buf.as_ptr().add(1))", "StringPool::AddQuoted"],
  ["rs_files_sp_add_unique_quoted", "rs_files_sp_add_unique(sp, buf.as_ptr())", "rs_files_sp_add(sp, buf.as_ptr())", "StringPool::AddUniqueQuoted"],
  ["rs_files_sp_set_length", "(*sp).length = length as i32;", "(*sp).length = length as i32 - 1;", "StringPool::SetLength"],
  ["rs_files_cmdline_init", "files_w_atexit(files_cb_cmdline_free_public);", "", "cmdline_init"],
  ["rs_files_cmdline_free", "(*p).name_found = false;", "", "cmdline_free"],
  ["rs_files_cmdline_parse", "rs_files_cmdline_split(cmd_line, skip_first);", "rs_files_cmdline_split(cmd_line, !skip_first);", "cmdline_parse"],
  ["strtok", "while *p == b' ' || *p == b'\\t' {", "while *p == b' ' {", "cmdline_parse"],
  ["rs_files_cmdline_split", "if !quote.is_null() && quote == strrchr(tok, b'\"') {", "if !quote.is_null() {", "cmdline_parse"],
  ["rs_files_cmdline_match_params", "(*p).name_found = true;", "", "cmdline_parse"],
  ["rs_files_cmdline_take_argument", "if *a == b'-' {", "if *a == b'+' {", "cmdline_parse"],
  ["rs_files_cmdline_check_unknown", "if p == head && *a == b'-' {", "if *a == b'-' {", "cmdline_check_unknown"],
  ["rs_files_clp_free_arg", "(*p).arg = null_mut();", "", "CmdLineParam::free_arg"],
  ["rs_files_clp_found", "(*p).name_found\n", "!(*p).name_found\n", "CmdLineParam::found"],
  ["rs_files_clp_get_arg_int", "atoi_bytes(core::slice::from_raw_parts(a, strlen(a)))", "atoi_bytes(core::slice::from_raw_parts(a, strlen(a))) + 1", "CmdLineParam::get_arg_int"],
  ["atoi_bytes", "v = v * 10 + (s[i] - b'0') as i64;", "v = v * 10 + (s[i] - b'0') as i64 + 1;", "CmdLineParam::get_arg_int"],
  ["rs_files_reg_write", "rval = -1;\n        } else if", "rval = -2;\n        } else if", "os_registry_write_string"],
  ["rs_files_reg_resolve_key", "strcat(out_path, b\"\\\\\\0\".as_ptr());", "strcat(out_path, b\"/\\0\".as_ptr());", "os_registry_resolve_key"],
  ["rs_files_reg_hkey_from_string", "return hkey(0x8000_0002);", "return hkey(0x8000_0001);", "os_registry_hkey_from_string"],
  ["rs_files_reg_read", "rval = 0;", "rval = 1;", "os_registry_read"],
  ["rs_files_reg_set_app_key", "os_registry_app_key_set = true;", "os_registry_app_key_set = false;", "os_registry_set_app_key"],
  ["rs_files_reg_read_string_nodefault", "strcpy(out, buf.as_ptr());\n            return 0;", "strcpy(out, buf.as_ptr().add(1));\n            return 0;", "os_registry_read_string_nodefault"],
  ["rs_files_reg_read_string", "strcpy(out, default);", "strcpy(out, default.add(1));", "os_registry_read_string"],
  ["rs_files_reg_write_string", "strlen(s) as u32)", "strlen(s) as u32 + 1)", "os_registry_write_string"],
  ["rs_files_reg_read_dword", "*out = default;", "*out = default + 1;", "os_registry_read_dword"],
  ["rs_files_reg_write_dword", "rs_files_reg_write(subkey, name, 4,", "rs_files_reg_write(subkey, name, 3,", "os_registry_write_dword"],
  ["rs_files_cd_find_drive", "if stricmp_eq(volume, b\"SUMMONER_2\\0\".as_ptr()) && has_levelm != 0 {", "if stricmp_eq(volume, b\"SUMMONER_2\\0\".as_ptr()) && has_setup != 0 {", "cd_find_drive"],
  ["rs_files_cd_select_drive", "rs_files_cd_set_root(rs_files_cd_find_drive(null()))", "rs_files_cd_set_root(rs_files_cd_find_drive(b\"SUMMONER_1\\0\".as_ptr()))", "cd_select_drive"],
  ["rs_files_cd_set_root", "if drive < 0 {", "if drive < 1 {", "cd_set_root"],
  ["rs_files_cd_has_level_data", "b\"\\\\eleh.s3d\\0\"", "b\"\\\\eleh.s3e\\0\"", "cd_has_level_data"],
  ["rs_files_cd_check", "if rs_files_cd_has_level_data() != 0 {\n            return;\n        }", "", "CdCheck"],
  ["rs_files_cd_prompt_disc2", "drive = rs_files_cd_find_drive(b\"SUMMONER_2\\0\".as_ptr());", "drive = rs_files_cd_find_drive(b\"SUMMONER_1\\0\".as_ptr());", "cd_prompt_disc2"],
  ["rs_files_build_stamp_check", "result = 2;", "result = 4;", "build_stamp_check"],
  ["stamp_sum", "sum >>= 1;", "sum = ((sum as u32) >> 1) as i32;", "build_stamp_check"],
  ["rs_files_build_stamp_get_name", "strcpy(out, addr_of_mut!(build_stamp_name) as *const u8);", "strcpy(out, (addr_of_mut!(build_stamp_name) as *const u8).add(1));", "build_stamp_get_name"],
  ["rs_files_lf_open_read", "files_w_setvbuf((*f).fp, null_mut(), 4, 0);", "files_w_setvbuf((*f).fp, null_mut(), 0, 0);", "LineFile_open"],
  ["rs_files_lf_open_write", "files_w_setvbuf((*f).fp, null_mut(), 0, size as isize as usize);", "files_w_setvbuf((*f).fp, null_mut(), 4, size as isize as usize);", "LineFile::open_write"],
  ["rs_files_lf_detect_eol", "if cr > next || (!lf.is_null() && (lf > next || lf < cr)) {", "if cr > next || (!lf.is_null() && lf > next) {", "LineFile_open"],
  ["rs_files_lf_fill_buffer", "if (got as u32) < (want as u32) {", "if (got as u32) <= (want as u32) {", "LineFile_open"],
  ["rs_files_lf_close", "(*f).buffer = null_mut();", "", "LineFile::close"],
  ["rs_files_lf_read_line", "n += if (*f).flags & LINEFILE_EOL_MASK != 0 { 1 } else { 2 };", "n += 1;", "LineFile::read_line"],
  ["rs_files_lf_write", "if cr != s\n", "if true\n", "LineFile::write"],
  ["rs_files_lf_flush", "if !(*f).fp.is_null() && (*f).flags & LINEFILE_READ == 0 {", "if !(*f).fp.is_null() {", "LineFile::flush"],
  ["rs_files_linefile_open", "if rs_files_lf_open_read(f, name, size) != 0 {", "if rs_files_lf_open_read(f, name, size + 1) != 0 {", "LineFile_open"],
];

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[ \\t]*(pub )?(unsafe )?(extern "C" )?fn ${fn}\\b`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  // the function ends at the first closing brace at its own indentation (the game side is indented by four)
  const indent = /^[ \t]*/.exec(t.slice(def.index))[0];
  const stop = t.indexOf(`\n${indent}}\n`, def.index + 1);
  if (stop < 0) throw new Error(`mutant ${fn}: end of the function not found`);
  if (at > stop) throw new Error(`mutant ${fn}: "${from}" is past the end of the function`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
function buildRust(root, lib) {
  const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "files", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-A", "warnings", "-o", lib, root], { encoding: "latin1" });
  if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
  return lib;
}

// The 64-bit player build's flags and defines (tools/link-build.mjs), plus the module's check pair.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_FILES", "RUST_FILES_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const units = ["vsdk/file_packfile", "vsdk/unnamed_linefile_0x558340", "vsdk/unnamed_crc32_0x5520d0", "vsdk/stringpool", "vsdk/cmdline",
  "vsdk/registry", "game/summoner_cd", "vsdk/unnamed_build_stamp_0x52f450", "modern/rust_files"];
const objs = [];
for (const u of units) {
  const obj = join(out, u.replace(/\//g, "_") + ".o");
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", join(src, u + ".cpp"), "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  objs.push(obj);
}
{
  const obj = join(out, "difftest.o");
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", join(rsDir, "files", "difftest.cpp"), "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: difftest.cpp\n${r.stdout}${r.stderr}`); process.exit(1); }
  objs.push(obj);
}
function link(lib, tag) {
  const exe = join(out, `files-difftest${tag}.exe`);
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib, "-luser32"],
    { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return exe;
}

// One run per seed; returns the summed rows {name: [rust calls, C++ calls, differences]}.
function runAll(exe, cases, runs) {
  const rows = new Map();
  let firstDiffs = "", fail = "";
  for (let v = 0; v < runs; v++) {
    const r = spawnSync(exe, [String(cases), String(Number(opt("--seed", "1")) + v)], { cwd: work, encoding: "latin1", maxBuffer: 1 << 28, timeout: 120000 });
    const o = (r.stdout || "") + (r.stderr || "");
    if (!/files difftest: done/.test(o) || !/at exit: per function/.test(o)) { fail += `run ${v}: no result (exit ${r.status})\n${o.slice(-1500)}\n`; continue; }
    for (const line of o.split("\n").filter((l) => /at exit: per function/.test(l)))
      for (const m of line.matchAll(/ (\S+)\((?:c|t)\) (\d+)\/(\d+)\/(\d+)/g)) {
        const p = rows.get(m[1]) || [0, 0, 0];
        rows.set(m[1], [p[0] + Number(m[2]), p[1] + Number(m[3]), p[2] + Number(m[4])]);
      }
    if (/differs/.test(o) && firstDiffs.length < 6000) firstDiffs += `run ${v}:\n` + o.split("\n").filter((l) => /differs/.test(l)).slice(0, 6).join("\n") + "\n";
  }
  return { rows, firstDiffs, fail };
}

const lib = buildRust(join(rsDir, "files", "difftest_root.rs"), join(out, "libfiles.a"));
const mut = opt("--mutate");
if (!mut) {
  const exe = link(lib, "");
  console.log(`built ${exe}`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now(), cases = Number(opt("--cases", "2000")), runs = Number(opt("--runs", "4"));
  const { rows, firstDiffs, fail } = runAll(exe, cases, runs);
  let total = 0, notCalled = [];
  for (const [name, [rs, cpp, d]] of rows) {
    console.log(`  ${name.padEnd(36)} ${String(cpp).padStart(9)} calls ${d} differences`);
    total += d;
    if (!cpp) notCalled.push(name);
  }
  if (firstDiffs) console.log(firstDiffs);
  if (fail) console.log(fail);
  if (notCalled.length) console.log(`not called: ${notCalled.join(", ")}`);
  console.log(`files difftest: ${runs} runs x ${cases} cases: ${total} differences, ${rows.size} rows (${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(total || fail ? 1 : 0);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => mut.split(",").includes(m[0]));
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const text = readFileSync(join(rsDir, "files.rs"), "utf8");
const glueRs = join(rsDir, "glue.rs").replace(/\\/g, "/");
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant_files.rs");
  writeFileSync(file, mutate(text, m));
  const root = join(out, "mutant_root.rs");
  writeFileSync(root, readFileSync(join(rsDir, "files", "difftest_root.rs"), "utf8")
    .replace('#[path = "../glue.rs"]', `#[path = "${glueRs}"]`).replace('#[path = "../files.rs"]', `#[path = "${file.replace(/\\/g, "/")}"]`));
  const exe = link(buildRust(root, join(out, "libfiles-mutant.a")), "-mutant");
  const { rows, fail } = runAll(exe, list.length > 1 ? 600 : 2000, list.length > 1 ? 2 : 4);
  const row = rows.get(m[3]);
  // a mutant that makes the run stop (a crash, a DebugError) is caught as well
  const caught = (row && row[2] > 0) || !!fail;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} ${m[3]} calls` : "no row"}${fail ? " (run stopped)" : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
