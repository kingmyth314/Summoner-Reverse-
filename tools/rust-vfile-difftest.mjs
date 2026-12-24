// The vfile module's differential test (Rust port round 7, 2026-12-16; src/rust/notes/vfile.md): builds the Rust module
// src/rust/pathfinding/src/vfile.rs on its own (rustc, a no_std staticlib, crate root
// src/rust/pathfinding/src/vfile/difftest_root.rs), the units vsdk/unnamed_vfile_0x5128b0.cpp,
// vsdk/unnamed_vfile_rw_0x525720.cpp and vsdk/unnamed_vfile_array_0x544e50.cpp with RUST_VFILE (their bodies the C++
// reference), the glue in check mode (modern/rust_vfile.cpp, RUST_VFILE_CHECK: the C++ live and recorded, the Rust
// replaying its world calls), the cipher unit vsdk/unnamed_lfsr_0x559db0.cpp and src/rust/pathfinding/src/vfile/difftest.cpp,
// with the 64-bit player build's clang flags, and runs the comparison on a tree of real files it writes under
// build/rust-vfile-difftest/root/ (fixed names, overwritten each run; nothing is deleted). No game files are used.
//
//   node tools/rust-vfile-difftest.mjs [--rounds N (300)] [--seed S (1)] [--no-run]
//   node tools/rust-vfile-difftest.mjs --mutate all|NAME [--rounds N (300)]
//   node tools/rust-vfile-difftest.mjs --fault   (the planted read fault on: the test must report differences)
// --mutate: per function, a copy of its unit with one deliberate one-line change in that function goes to
// build/rust-vfile-difftest/mutants/ (never into the source tree); the test runs on it, and the function's row must show
// differences. Exit code 0 only if every mutant was caught.
//
// Needs CLANG_DIR (llvm-mingw) and rustc (rustup, target x86_64-pc-windows-gnullvm). Exit code: the test's (0 = none).
import { mkdirSync, existsSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }

function findRustc() {
  const onPath = spawnSync("rustc", ["--version"], { encoding: "latin1" });
  if (!onPath.error && onPath.status === 0) return "rustc";
  const c = join(process.env.USERPROFILE || process.env.HOME || "", ".cargo", "bin", "rustc.exe");
  return existsSync(c) ? c : null;
}
const rustc = findRustc();
if (!rustc) { console.error("rustc not found (on PATH or in %USERPROFILE%\\.cargo\\bin)"); process.exit(2); }

const out = join(repo, "build", "rust-vfile-difftest");
mkdirSync(out, { recursive: true });
const root = join(out, "root");
mkdirSync(root, { recursive: true });
const src = join(repo, "src", "decomp");
const units = {
  vfile: join(src, "vsdk", "unnamed_vfile_0x5128b0.cpp"),
  rw: join(src, "vsdk", "unnamed_vfile_rw_0x525720.cpp"),
  array: join(src, "vsdk", "unnamed_vfile_array_0x544e50.cpp"),
};

const lib = join(out, "libvfile.a");
function buildRust() {
  const r = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "vfile_dt", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
    join(repo, "src", "rust", "pathfinding", "src", "vfile", "difftest_root.rs")], { encoding: "latin1" });
  if (r.status) { console.error(`rustc failed\n${r.stdout}${r.stderr}`); process.exit(1); }
}

// The float-relevant flags must be the 64-bit build's (tools/link-build.mjs, clangFlags for x64).
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_VFILE", "RUST_VFILE_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const fixedUnits = [join(src, "modern", "rust_vfile.cpp"), join(src, "vsdk", "unnamed_lfsr_0x559db0.cpp"),
  join(repo, "src", "rust", "pathfinding", "src", "vfile", "difftest.cpp")];
function compile(u, obj) {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
}
const objName = (u) => join(out, u.replace(/^.*[\\/]/, "").replace(/\.cpp$/, ".o"));
function link(objs, exe) {
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
}
function run(exe, rounds, seed, quiet) {
  const r = spawnSync(exe, [String(rounds), String(seed), root + "\\", ...(args.includes("--fault") ? ["fault"] : [])], { encoding: "latin1", maxBuffer: 1 << 26, timeout: 600000 });
  if (!quiet) process.stdout.write((r.stdout || "") + (r.stderr || ""));
  return r;
}

// [unit, the definition's first line (its start), text after it in that function, replacement, row label]. The row
// label is the glue's function name; the trace-only functions' rows are the driver's direct comparisons.
const MUTANTS = [
  ["vfile", "char *file_get_full_dir(", "out[strlen(out) - 1] = '\\0';", "out[strlen(out) - 2] = '\\0';", "file_get_full_dir"],
  ["vfile", "char *file_make_path(", 'strcat(out, "\\\\");', 'strcat(out, "/");', "file_make_path"],
  ["vfile", "char *file_make_cd_path(", 'strcat(out, "\\\\");', 'strcat(out, "/");', "file_make_cd_path"],
  ["vfile", "bool file_path_id_valid(", "return true;", "return false;", "file_path_id_valid"],
  ["vfile", "void file_shutdown()", "file_path_table[i].exts = NULL;", ";", "file_shutdown(direct)"],
  ["vfile", "void file_init(", "install_path[len] = '\\\\';", "install_path[len] = '/';", "file_init(direct)"],
  ["vfile", "int file_add_path(", 'strcat(exts_buf, " ");', 'strcat(exts_buf, "  ");', "file_add_path"],
  ["vfile", "void file_remove_path(", "file_path_table[path_id].exts = NULL;", ";", "file_remove_path"],
  ["vfile", "void file_change_ext(", 'strcat(out, ".");', 'strcat(out, ",");', "file_change_ext"],
  ["vfile", "void file_strip_ext(", "out[dot - name] = '\\0';", "out[dot - name] = 'q';", "file_strip_ext"],
  ["vfile", "void file_get_filename(", "strcpy(out, p + 1);", "strcpy(out, p);", "file_get_filename"],
  ["vfile", "char *file_get_ext(", 'dot = (char *)"";', 'dot = (char *)"x";', "file_get_ext"],
  ["vfile", "int file_make_path_dirs(", "return file_make_dirs(", "return 1 + file_make_dirs(", "file_make_path_dirs"],
  ["vfile", "int file_make_dirs(", "_mkdir(path);", "_mkdir(buf);", "file_make_dirs"],
  ["vfile", "void vfile_raise_access_level()", "raised to level", "raised to lvl", "vfile_raise_access_level"],
  ["vfile", "void vfile_lower_access_level()", "lowered to level", "lowered to lvl", "vfile_lower_access_level"],
  ["vfile", "void file_find_files(", "entry.attributes |= 4;", "entry.attributes |= 8;", "file_find_files(direct)"],
  ["vfile", "int File::get_attributes(", "attributes |= 4;", "attributes |= 8;", "File_get_attributes(direct)"],
  ["vfile", "void file_delete_small_files(", "fd.size < 10", "fd.size < 11", "file_delete_small_files(direct)"],
  ["vfile", "bool file_exists_on_disk(", "if (_stat(path, &st) == 0)", "if (_stat(path, &st) != 0)", "file_exists_on_disk"],
  ["vfile", "bool file_delete(", "return _unlink(path) == 0;", "return _unlink(path) != 0;", "file_delete"],
  ["vfile", "bool file_chdrive(", "return true;", "return false;", "file_chdrive"],
  ["vfile", "int file_chdir(", "return 2;", "return 3;", "file_chdir"],
  ["vfile", "void file_set_cd_root(", "strcpy(cd_root_path, path);", "strcpy(cd_root_path, path + 1);", "file_set_cd_root"],
  ["vfile", "void FileReader::attach_memory(", "pos = 0;", "pos = 1;", "FileReader_attach_memory"],
  ["vfile", "void FileReader::attach_file(", "size = -1;", "size = -2;", "FileReader_attach_file"],
  ["vfile", "int FileReader::tell()", "return pos;", "return pos + 1;", "FileReader_tell"],
  ["vfile", "int FileReader::seek(", "pos = offset;", "pos = offset + 1;", "FileReader_seek"],
  ["vfile", "int FileReader::eof()", "return pos >= size;", "return pos > size;", "FileReader_eof"],
  ["vfile", "int FileReader::error()", "return 0;", "return 1;", "FileReader_error"],
  ["vfile", "int FileReader::read(", "pos += len;", "pos += len + 1;", "FileReader_read"],
  ["vfile", "int FileReader::read_int()", "pos += 4;", "pos += 5;", "FileReader_read_int"],
  ["vfile", "float FileReader::read_float()", "pos += 4;", "pos += 3;", "FileReader_read_float"],
  ["vfile", "short FileReader::read_int16()", "pos += 2;", "pos += 3;", "FileReader_read_int16"],
  ["vfile", "ushort FileReader::read_uint16()", "pos += 2;", "pos += 3;", "FileReader_read_uint16"],
  ["vfile", "char FileReader::read_int8()", "pos += 1;", "pos += 2;", "FileReader_read_int8"],
  ["vfile", "ubyte FileReader::read_uint8()", "pos += 1;", "pos += 2;", "FileReader_read_uint8"],
  ["vfile", "void FileReader::read_vector(", "out->z = *(float *)(buffer + pos);", "out->z = *(float *)(buffer + pos - 4);", "FileReader_read_vector"],
  ["vfile", "void FileReader::read_quaternion(", "out->w = *(float *)(buffer + pos);", "out->w = *(float *)(buffer + pos - 4);", "FileReader_read_quaternion"],
  ["vfile", "void FileReader::read_string(", "if (i < max)", "if (i <= max)", "FileReader_read_string"],
  ["vfile", "bool File::find_at(", "return found = true;", "return found = false;", "find_at"],
  ["vfile", "bool File::find_in_path(", "this->path_id = path_id;", "this->path_id = path_id ^ 1;", "find_in_path"],
  ["vfile", "bool File::is_absolute_path(", "name[1] == ':'", "name[2] == ':'", "is_absolute_path"],
  ["vfile", "bool File::get_packfile_path(", "*offset = e->sector << 11;", "*offset = e->sector << 10;", "get_packfile_path"],
  ["vfile", "int File::find_free_slot()", "if (file_slots[i].mode == 0)", "if (file_slots[i].mode == 0 && i > 0)", "find_free_slot"],
  ["vfile", "int File::check_flags(", "return file_slots[slot].mode & mask;", "return file_slots[slot].mode & mask & 2;", "check_flags"],
  ["vfile", "bool File::check_version(", "return file_slots[slot].version >= min_ver;", "return file_slots[slot].version >= min_ver || min_ver == 1;", "check_version"],
  ["vfile", "int File::get_version()", "return file_slots[slot].version;", "return file_slots[slot].version + 1;", "get_version"],
  ["vfile", "void File::set_version(", "file_slots[slot].version = ver;", "file_slots[slot].version = ver + 1;", "set_version"],
  ["vfile", "char *File::get_full_path()", "return full_path;", "return full_path + 1;", "get_full_path"],
  ["vfile", "bool File::find(", "_unk10c = 0;", "_unk10c = 1;", "find"],
  ["vfile", "int File::open_found(", "fs->buf_start = -1;", "fs->buf_start = -2;", "open_found"],
  ["vfile", "int File::open(", "file_last_path_id = this->path_id;", "file_last_path_id = this->path_id + 1;", "open"],
  ["vfile", "int File::close()", "slot = -1;", "slot = -2;", "close"],
  ["vfile", "int File::get_async_status()", "return 1;", "return 2;", "get_async_status"],
  ["vfile", "int File::size(", "return file_slots[slot].size;", "return file_slots[slot].size + 1;", "size"],
  ["vfile", "int File::seek(", "s->buf_len = 0;", "s->buf_len = 1;", "seek"],
  ["vfile", "int File::tell()", "return file_slots[slot].pos;", "return file_slots[slot].pos + 1;", "tell"],
  ["vfile", "bool File::eof()", ">= file_slots[slot].size", "> file_slots[slot].size", "eof"],
  ["vfile", "int File::error()", "return file_slots[slot].error;", "return file_slots[slot].error + 1;", "error"],
  ["vfile", "bool File::is_open()", "return slot >= 0;", "return slot > 0;", "is_open"],
  ["vfile", "int File::Delete(", "found = false;", "found = true;", "Delete"],
  ["vfile", "int File::make_backup(", "strcpy(full_path, path);", "strcpy(full_path, dir);", "make_backup"],
  ["rw", "void File::read_String_raw(", "f->read(s->buf, len, 0, 0);", "f->read(s->buf, len - 1, 0, 0);", "read_String_raw(direct)"],
  ["rw", "bool File::read_bool(", "return v ? true : false;", "return v ? false : true;", "read_bool"],
  ["rw", "char File::read_int8(", "return error() ? def : v;", "return error() ? def : v + 1;", "read_int8"],
  ["rw", "ubyte File::read_uint8(", "return error() ? def : v;", "return error() ? def : v + 1;", "read_uint8"],
  ["rw", "short File::read_int16(", "read(&v, 2, 0, 0);", "read(&v, 1, 0, 0);", "read_int16"],
  ["rw", "ushort File::read_uint16(", "read(&v, 2, 0, 0);", "read(&v, 1, 0, 0);", "read_uint16"],
  ["rw", "int File::read_int(", "return error() ? def : v;", "return error() ? def : v + 1;", "read_int"],
  ["rw", "unsigned int File::read_uint(", "return error() ? def : v;", "return error() ? def : v + 1;", "read_uint"],
  ["rw", "float File::read_float(", "read(&v, 4, 0, 0);", "read(&v, 3, 0, 0);", "read_float"],
  ["rw", "void File::read_vector(", "read(v, 12, min_ver, 0);", "read(v, 8, min_ver, 0);", "read_vector"],
  ["rw", "void File::read_quaternion(", "q->y = read_float(0, 0.0f);", "q->y = -read_float(0, 0.0f);", "read_quaternion"],
  ["rw", "void File::read_matrix(", "read_vector(&m->fvec, 0, &file_zero_vector);", "read_vector(&m->uvec, 0, &file_zero_vector);", "read_matrix"],
  ["rw", "void File::read_matrix43(", "m->m[3][0] = 0.0f;", "m->m[3][0] = 1.0f;", "read_matrix43"],
  ["rw", "void File::read_String(", "*s = def;", '*s = "zz";', "read_String(direct)"],
  ["rw", "void File::read_string_buf(", "buf[max - 1] = '\\0';", "buf[max - 2] = '\\0';", "read_string_buf"],
  ["rw", "void File::read_string(", "if (i < max)", "if (i <= max)", "read_string"],
  ["rw", "int File::read_line(", "seek(-1, 1);", "seek(-2, 1);", "read_line"],
  ["rw", "int File::read(", "s->num_ops++;", "s->num_ops += 2;", "read"],
  ["rw", "void File::write_bool(", "v = (v == 1);", "v = (v != 1);", "write_bool"],
  ["rw", "void File::write_int8(", "write(&v, 1);", "v++; write(&v, 1);", "write_int8"],
  ["rw", "void File::write_uint8(", "write(&v, 1);", "v++; write(&v, 1);", "write_uint8"],
  ["rw", "void File::write_int16(", "write(&v, 2);", "v++; write(&v, 2);", "write_int16"],
  ["rw", "void File::write_uint16(", "write(&v, 2);", "v++; write(&v, 2);", "write_uint16"],
  ["rw", "void File::write_int(", "write(&v, 4);", "v++; write(&v, 4);", "write_int"],
  ["rw", "void File::write_uint(", "write(&v, 4);", "v++; write(&v, 4);", "write_uint"],
  ["rw", "void File::write_float(", "write(&v, 4);", "v += 1.0f; write(&v, 4);", "write_float"],
  ["rw", "void File::write_vector(", "write(v, 12);", "write(v, 8);", "write_vector"],
  ["rw", "void File::write_quaternion(", "write_float(q->w);", "write_float(q->z);", "write_quaternion"],
  ["rw", "void File::write_matrix(", "write_vector(&m->fvec);", "write_vector(&m->rvec);", "write_matrix"],
  ["rw", "void File::write_matrix43(", "write_float(m->m[0][0]);", "write_float(m->m[0][1]);", "write_matrix43"],
  ["rw", "void File::write_string(", "write_uint16(len);", "write_uint16(len + 1);", "write_string"],
  ["rw", "void File::write_string_z(", "write(s, strlen(s) + 1);", "write(s, strlen(s));", "write_string_z"],
  ["rw", "void File::write(", "s->pos += len;", "s->pos += len + 1;", "write"],
  ["rw", "void File::write_line(", 'fwrite("\\n", strlen("\\n"), 1, s->fp)', 'fwrite("\\r\\n", strlen("\\r\\n"), 1, s->fp)', "write_line"],
  ["rw", "void File::sync_uint8(", "write_uint8(*v);", "write_uint8(*v + 1);", "sync_uint8"],
  ["rw", "void File::sync_int16(", "write_int16(*v);", "write_int16(*v + 1);", "sync_int16"],
  ["rw", "void File::sync_uint16(", "write_uint16(*v);", "write_uint16(*v + 1);", "sync_uint16"],
  ["rw", "void File::sync_int(", "write_int(*v);", "write_int(*v + 1);", "sync_int"],
  ["rw", "void File::sync_uint(", "write_uint(*v);", "write_uint(*v + 1);", "sync_uint"],
  ["rw", "void File::sync_float(", "write_float(*v);", "write_float(*v + 1);", "sync_float"],
  ["rw", "void File::sync_vector(", "read_vector(v, min_ver, def);", "read_vector(v, min_ver + 1, def);", "sync_vector"],
  ["rw", "void File::sync_quaternion(", "read_quaternion(q, min_ver, def);", "read_quaternion(q, min_ver + 1, def);", "sync_quaternion"],
  ["rw", "void File::sync_matrix(", "read_matrix(m, min_ver, def);", "read_matrix(m, min_ver + 1, def);", "sync_matrix"],
  ["rw", "void File::sync_string_buf(", "write_string(buf, -1);", "write_string(buf, 2);", "sync_string_buf"],
  ["rw", "void File::sync_bytes(", "write(buf, len);", "write(buf, len / 2);", "sync_bytes"],
  ["array", "int file_read_vector_array(", "f->read_vector(&v[i], min_ver, def);", "f->read_vector(&v[i], min_ver + 1, def);", "file_read_vector_array"],
  ["array", "int file_write_vector_array(", "for (i = 0; i < count; i++) {", "for (i = 1; i < count; i++) {", "file_write_vector_array"],
  ["array", "void file_sync_vector_array(", "file_write_vector_array(f, v, count);", "file_write_vector_array(f, v, count - 1);", "file_sync_vector_array"],
  ["array", "void file_sync_float_pair_array(", "f->sync_float(&v[i].x, min_ver, def->x);", "f->sync_float(&v[i].y, min_ver, def->x);", "file_sync_float_pair_array"],
  ["array", "int file_read_int16_array(", "v[i] = f->read_int16(0, 0);", "v[i] = f->read_int16(0, 0) + 1;", "file_read_int16_array"],
  ["array", "int file_write_int16_array(", "f->write_int16(v[i]);", "f->write_int16(v[i] + 1);", "file_write_int16_array"],
  ["array", "void file_sync_int16_array(", "file_write_int16_array(f, v, count);", "file_write_int16_array(f, v, count - 1);", "file_sync_int16_array"],
];
if (MUTANTS.length !== 115) { console.error(`mutant table has ${MUTANTS.length} rows, not 115 (113 of round 7 and two of round 15)`); process.exit(2); }

function mutate(text, defStart, find, repl) {
  const L = text.split("\n");
  const def = L.findIndex((l) => l.startsWith(defStart) && !l.trim().endsWith(";"));
  if (def < 0) throw new Error(`no definition ${defStart}`);
  for (let i = def; i < L.length; i++) {
    const k = L[i].indexOf(find);
    if (k >= 0) {
      L[i] = L[i].slice(0, k) + repl + L[i].slice(k + find.length);
      return L.join("\n");
    }
    if (i > def && /^}\r?$/.test(L[i])) break;
  }
  throw new Error(`mutant text not found in ${defStart}: ${find}`);
}
const esc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const rowRe = (label) => new RegExp(`^${esc(label)}\\s+(\\d+) cases (\\d+) differences`, "m");

buildRust();
const fixed = fixedUnits.map((u) => compile(u, objName(u)));
const base = Object.fromEntries(Object.entries(units).map(([k, u]) => [k, compile(u, objName(u))]));
if (args.includes("--mutate")) {
  const which = opt("--mutate", "all");
  const rounds = opt("--rounds", "300");
  const dir = join(out, "mutants");
  mkdirSync(dir, { recursive: true });
  let caught = 0, total = 0;
  const missed = [];
  MUTANTS.forEach(([unit, defStart, find, repl, label], idx) => {
    if (which !== "all" && which !== label) return;
    total++;
    const file = join(dir, `${unit}-${idx}.cpp`);
    writeFileSync(file, mutate(readFileSync(units[unit], "latin1"), defStart, find, repl), "latin1");
    const obj = compile(file, join(dir, `${unit}-${idx}.o`));
    const exe = join(dir, `mutant-${idx}.exe`);
    link([...Object.keys(units).map((k) => (k === unit ? obj : base[k])), ...fixed], exe);
    const r = run(exe, rounds, 1, true);
    const m = rowRe(label).exec(r.stdout || "");
    const d = m ? Number(m[2]) : -1, n = m ? Number(m[1]) : -1;
    if (d > 0) caught++;
    else missed.push(label);
    console.log(`${d > 0 ? "caught" : "MISSED"}  ${label.padEnd(28)} ${n} cases, ${d} differences${m ? "" : " (no row; exit " + r.status + ")"}`);
  });
  console.log(`mutants: ${caught} of ${total} caught${missed.length ? "; missed: " + missed.join(", ") : ""}`);
  process.exit(caught === total ? 0 : 1);
}
const exe = join(out, "rust-vfile-difftest.exe");
link([...Object.values(base), ...fixed], exe);
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);
const t0 = Date.now();
const r = run(exe, opt("--rounds", "300"), opt("--seed", "1"), false);
console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
if (args.includes("--fault")) {
  const fired = /events: \d+ \d+ \d+ \d+ \d+ (\d+)/.exec(r.stdout || "");
  const caught = r.status === 1;
  console.log(`planted fault: fired ${fired ? fired[1] : "?"} times, ${caught ? "caught" : "NOT caught"} by the comparison`);
  process.exit(caught && fired && Number(fired[1]) > 0 ? 0 : 1);
}
process.exit(r.status ?? 1);
