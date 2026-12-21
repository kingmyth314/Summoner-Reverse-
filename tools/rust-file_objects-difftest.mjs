// The differential test of round 12's step-0 modules file_objects and allocators (helper_a, 2026-12-20;
// src/rust/notes/file_objects.md, allocators.md, devices.md): the frame objects' constructors and destructors,
// TextFile::Open / Checksum, TextBuffer_printf (device 3), the allocators (operator new / delete, Mempool, the common
// block, NoRlsAllocPool), a class with a vtable built by Rust (device 2) and wvsprintfA through a Rust variadic (the
// form hprintf needs). Out of the game: the driver (src/rust/pathfinding/src/file_objects/difftest.cpp) runs the Rust
// and the C++ reference of each function from the same world and compares objects, results, heap, pool and the
// FillAlloc notes. No game files.
//
//   node tools/rust-file_objects-difftest.mjs [--cases N (3000)] [--seed S (1)] [--runs R (3)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME[,NAME...]: the negative control: the Rust file is copied into the build folder with one deliberate change
// in the function NAME (the table below; never in the source tree); the row named in the table must report differences.
// --mutate all runs every mutant; exit code 0 only if every one was caught. Needs CLANG_DIR and rustc (gnullvm target).
// Output: build/file_objects-difftest.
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
const out = join(repo, "build", "file_objects-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const rsDir = join(repo, "src", "rust", "pathfinding", "src");

// [file, function, text in its body, replacement, the row that must see it]
const MUTANTS = [
  ["file_objects", "rs_file_objects_TextFile_ctor", "(*t).cursor = null_mut();", "(*t).cursor = 1 as *mut c_char;", "TextFile::TextFile"],
  ["file_objects", "rs_file_objects_TextFile_dtor", "file_objects_cb_TextFile_Close(t);", "", "TextFile::~TextFile"],
  ["file_objects", "rs_file_objects_TextFile_Open", "return 1;", "return 2;", "TextFile::Open"],
  ["file_objects", "rs_file_objects_TextFile_Open", "file_blast_buffer.offset(offset as isize)", "file_blast_buffer.offset(offset as isize + 1)", "TextFile::Open"],
  ["file_objects", "rs_file_objects_TextFile_Checksum", "(*t).buffer as *const c_void, (*t).size)", "(*t).buffer as *const c_void, (*t).size - 1)", "TextFile::Checksum"],
  ["file_objects", "rs_file_objects_StringPool_ctor", "(*p).count = 0;", "(*p).count = 1;", "StringPool::StringPool()"],
  ["file_objects", "rs_file_objects_StringPool_ctor_buf", "max_length, allocated);", "max_length, !allocated);", "StringPool::StringPool(buf)"],
  ["file_objects", "rs_file_objects_StringPool_ctor_size", "(p, max_length);", "(p, max_length + 1);", "StringPool::StringPool(int)"],
  ["file_objects", "rs_file_objects_StringPool_dtor", "file_objects_cb_StringPool_Release(p);", "", "StringPool::~StringPool"],
  ["file_objects", "rs_file_objects_GameTimer_ctor", "(*t).value = -1;", "(*t).value = 0;", "GameTimer::GameTimer"],
  ["file_objects", "rs_file_objects_RealtimeTimer_ctor", "(*t).value = -1;", "(*t).value = -2;", "RealtimeTimer::RealtimeTimer"],
  ["file_objects", "rs_file_objects_LineFile_ctor", "(*l).flags = 0;", "", "LineFile::LineFile"],
  ["file_objects", "rs_file_objects_LineFile_dtor", "file_objects_cb_deallocate_from_commonblock((*l).buffer as *mut c_void);", "", "LineFile::~LineFile"],
  ["file_objects", "rs_file_objects_TextBuffer_ctor", "sz = min_size;", "sz = min_size + 1;", "TextBuffer::TextBuffer"],
  ["file_objects", "rs_file_objects_TextBuffer_ctor", "wrapping_add(2)", "wrapping_add(3)", "TextBuffer::TextBuffer"],
  ["file_objects", "rs_file_objects_TextBuffer_dtor", "&& !(*t).external", "&& (*t).external", "TextBuffer::~TextBuffer"],
  ["file_objects", "rs_file_objects_TextBuffer_printf", "file_objects_cb_TextBuffer_append(tb, tmp.as_ptr());", "file_objects_cb_TextBuffer_append(tb, tmp.as_ptr().add(1));", "TextBuffer_printf"],
  ["file_objects", "rs_file_objects_File_ctor", "(*f).slot = -1;", "(*f).slot = 0;", "File::File"],
  ["file_objects", "rs_file_objects_File_dtor", "if (*f).slot >= 0 {", "if (*f).slot >= -1 {", "File::~File"],
  ["file_objects", "rs_file_objects_FileReader_ctor", "(*r).mode = -1;", "(*r).mode = 1;", "FileReader::FileReader"],
  ["allocators", "rs_allocators_new_dbg", "note(0, size, core::ptr::null(), 0, p);", "note(0, size + 1, core::ptr::null(), 0, p);", "operator_new(dbg)"],
  ["allocators", "rs_allocators_new_array_dbg", "rs_allocators_new_dbg(size, file, line)", "rs_allocators_new_dbg(size + 16, file, line)", "operator_new[](dbg)"],
  ["allocators", "rs_allocators_new", "rs_allocators_new_dbg(size, core::ptr::null(), 0)", "rs_allocators_new_dbg(size | 1, core::ptr::null(), 0)", "operator_new"],
  ["allocators", "rs_allocators_Mempool_Copy", "(*m).offset = 0;", "(*m).offset = 16;", "Mempool::Copy"],
  ["allocators", "rs_allocators_Mempool_allocate_in_mempool", "size.wrapping_add(15) & !15", "size.wrapping_add(7) & !7", "Mempool::allocate_in_mempool"],
  ["allocators", "rs_allocators_Mempool_allocate_in_mempool", "> (*m).size {", ">= (*m).size {", "Mempool::allocate_in_mempool"],
  ["allocators", "rs_allocators_set_current_mempool", "Pool = pool;", "Pool = null_mut();", "set_current_mempool"],
  ["allocators", "rs_allocators_get_current_mempool", "    Pool\n", "    null_mut()\n", "get_current_mempool"],
  ["allocators", "rs_allocators_is_mempool_active", "!Pool.is_null()", "Pool.is_null()", "is_mempool_active"],
  ["allocators", "rs_allocators_allocate_in_commonblock", "598,", "599,", "allocate_in_commonblock"],
  ["allocators", "rs_allocators_allocate_in_commonblock", "Common_block_index = i.wrapping_add(1);", "Common_block_index = i;", "allocate_in_commonblock"],
  ["allocators", "rs_allocators_deallocate_from_commonblock", "*arr.offset(Common_block_index as isize) = null_mut();", "", "deallocate_from_commonblock"],
  ["allocators", "rs_allocators_NoRlsAllocPool_ctor", "(*n).last_allocation = null_mut();", "", "NoRlsAllocPool::NoRlsAllocPool"],
  ["allocators", "rs_allocators_NoRlsAllocPool_Release", "(*n).start = null_mut();", "", "NoRlsAllocPool::Release"],
  ["allocators", "rs_allocators_NoRlsAllocPool_AddBlock", "wrapping_add(8)", "wrapping_add(4)", "NoRlsAllocPool::AddBlock"],
  ["allocators", "rs_allocators_NoRlsAllocPool_InitBlocks", "(*n).bits |= OWNS;", "", "NoRlsAllocPool::InitBlocks"],
  ["allocators", "rs_allocators_NoRlsAllocPool_Init", "(*n).block_size = size as c_uint;", "(*n).block_size = size as c_uint + 4;", "NoRlsAllocPool::Init"],
  ["allocators", "rs_allocators_NoRlsAllocPool_Reset", "if !(*n).start.is_null() {", "if true {", "NoRlsAllocPool::Reset"],
  ["allocators", "rs_allocators_NoRlsAllocPool_Alloc", "(*n).last_allocation = p;", "", "NoRlsAllocPool::Alloc"],
  ["allocators", "rs_allocators_NoRlsAllocPool_Align", "if r < 0 { 0 }", "if r < 4 { 0 }", "NoRlsAllocPool::Align"],
  ["allocators", "rs_allocators_NoRlsAllocPool_dtor", "rs_allocators_NoRlsAllocPool_Release(n);", "", "NoRlsAllocPool::~NoRlsAllocPool"],
];

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[ \\t]*(pub )?(unsafe )?(extern "C" )?fn ${fn}\\b`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  const stop = t.indexOf("\n}\n", def.index + 1);
  if (at < 0 || at > stop) throw new Error(`mutant ${fn}: "${from}" not found in the function`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
function buildRust(dir, lib) {
  const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "file_objects", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-A", "warnings", "-o", lib, join(dir, "file_objects", "difftest_root.rs")], { encoding: "latin1" });
  if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
  return lib;
}

const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "MODERN_BUILD", "SETTLE_UNINIT", "RUST_FILE_OBJECTS", "RUST_FILE_OBJECTS_CHECK", "RUST_ALLOCATORS", "RUST_ALLOCATORS_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const units = ["vsdk/parse", "vsdk/stringpool", "vsdk/timestamp", "vsdk/unnamed_linefile_0x558340", "vsdk/unnamed_string_0x5566e0",
  "vsdk/unnamed_vfile_0x5128b0", "vsdk/memory", "vsdk/norlsallocpool", "modern/rust_file_objects", "modern/rust_allocators"];
const objs = [];
for (const u of [...units.map((u) => join(src, u + ".cpp")), join(rsDir, "file_objects", "difftest.cpp")]) {
  const obj = join(out, u.replace(/^.*[\\/](vsdk|modern|file_objects)[\\/]/, "$1_").replace(/\.cpp$/, ".o"));
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  objs.push(obj);
}
function link(lib, tag) {
  const exe = join(out, `file_objects-difftest${tag}.exe`);
  // The units call much of the game they never reach here (packfiles, paths, the parser's other members): left unresolved.
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib, "-luser32",
    "-Wl,-Xlink=-force:unresolved"], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return exe;
}
function runAll(exe, cases, runs) {
  const rows = new Map();
  let fail = "", firsts = "", glueDiffs = "";
  for (let v = 0; v < runs; v++) {
    const r = spawnSync(exe, [String(cases), String(Number(opt("--seed", "1")) + v)], { cwd: out, encoding: "latin1", maxBuffer: 1 << 28, timeout: 300000 });
    const o = (r.stdout || "") + (r.stderr || "");
    if (!/file_objects difftest: done/.test(o)) { fail += `run ${v}: no result (exit ${r.status})\n${o.slice(-1500)}\n`; continue; }
    for (const m of o.matchAll(/^row (\S+) (\d+) (\d+)(?: first: (.*))?$/gm)) {
      const p = rows.get(m[1]) || [0, 0];
      rows.set(m[1], [p[0] + Number(m[2]), p[1] + Number(m[3])]);
      if (m[4] && firsts.length < 4000) firsts += `  ${m[1]}: ${m[4]}\n`;
    }
    for (const l of o.split("\n").filter((l) => / differs /.test(l)).slice(0, 4)) glueDiffs += `  glue check: ${l}\n`;
  }
  return { rows, fail, firsts, glueDiffs };
}

const mut = opt("--mutate");
const cases = Number(opt("--cases", mut ? "600" : "3000")), runs = Number(opt("--runs", mut ? "1" : "3"));
if (!mut) {
  const exe = link(buildRust(rsDir, join(out, "libfile_objects.a")), "");
  console.log(`built ${exe}`);
  if (args.includes("--no-run")) process.exit(0);
  const { rows, fail, firsts, glueDiffs } = runAll(exe, cases, runs);
  let total = 0;
  for (const [n, [c, d]] of rows) { console.log(`  ${n.padEnd(36)} ${String(c).padStart(8)} calls ${d} differences`); total += d; if (!c) console.log(`  NOT CALLED ${n}`); }
  if (firsts) console.log(firsts);
  if (glueDiffs) console.log(glueDiffs);
  if (fail) console.log(fail);
  console.log(`file_objects difftest: ${runs} runs x ${cases} cases: ${total} differences, ${rows.size} rows${glueDiffs ? ", glue check differences" : ""}`);
  process.exit(total || fail || glueDiffs ? 1 : 0);
}
const todo = mut === "all" ? MUTANTS : MUTANTS.filter((m) => mut.split(",").includes(m[1]));
let caught = 0;
for (const [i, m] of todo.entries()) {
  const dir = join(out, "mut");
  mkdirSync(join(dir, "file_objects"), { recursive: true });
  for (const f of ["glue.rs", "file_objects.rs", "allocators.rs"]) {
    const t = readFileSync(join(rsDir, f), "utf8");
    writeFileSync(join(dir, f), f === `${m[0]}.rs` ? mutate(t, m) : t);
  }
  writeFileSync(join(dir, "file_objects", "difftest_root.rs"), readFileSync(join(rsDir, "file_objects", "difftest_root.rs"), "utf8"));
  const exe = link(buildRust(dir, join(out, `libmut${i}.a`)), `-mut${i}`);   // one name per mutant: a just-run exe can stay locked for a moment
  const { rows, fail, glueDiffs } = runAll(exe, cases, runs);
  const d = rows.get(m[4]) ? rows.get(m[4])[1] : 0;
  const crashed = /no result/.test(fail);   // a run that crashes under the mutant has seen it too
  const ok = d > 0 || /differs/.test(glueDiffs) || crashed;
  if (ok) caught++;
  console.log(`  mutant ${i + 1} ${m[1]} -> ${m[4]}: ${ok ? (d > 0 ? `caught (${d} differences)` : crashed ? "caught (the run crashed)" : "caught (glue check)") : "NOT CAUGHT"}${fail ? " (a run failed: " + fail.slice(0, 200) + ")" : ""}`);
}
console.log(`file_objects difftest mutants: ${caught} of ${todo.length} caught`);
process.exit(caught === todo.length ? 0 : 1);
