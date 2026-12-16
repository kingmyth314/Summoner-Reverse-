// The parse_strings module's differential test (Rust port round 5, 2026-12-15; src/rust/notes/parse_strings.md): builds
// the Rust module src/rust/pathfinding/src/parse_strings.rs on its own (rustc, a no_std staticlib, crate root
// src/rust/pathfinding/src/parse_strings/difftest_root.rs), the units vsdk/parse.cpp, vsdk/unnamed_string_0x5566e0.cpp
// and vsdk/plainstring.cpp with RUST_PARSE_STRINGS (their bodies the cpp_* reference functions), the glue in check mode
// (modern/rust_parse_strings.cpp, RUST_PARSE_STRINGS_CHECK) and src/rust/pathfinding/src/parse_strings/difftest.cpp,
// with the 64-bit player build's clang flags, and runs the comparison. No game files are built in.
//
//   node tools/rust-parse_strings-difftest.mjs [--rounds N (200)] [--seed S (1)] [--tables DIR] [--no-run]
//   node tools/rust-parse_strings-difftest.mjs --mutate all|NAME [--rounds N (100)] [--tables DIR]
// --tables: every file of DIR is also parsed (read as bytes; e.g. tables a test dumped from the game's packfile). They
// are read at run time and never copied anywhere.
// --mutate: per function, a copy of its unit with one deliberate one-line change in that function goes to
// build/rust-parse_strings-difftest/mutants/ (never into the source tree); the test runs on it, and the function's row
// must show differences. Exit code 0 only if every mutant was caught.
//
// Needs CLANG_DIR (llvm-mingw) and rustc (rustup, target x86_64-pc-windows-gnullvm). Output: build/rust-parse_strings-difftest.
// Exit code: the test's (0 = no difference).
import { mkdirSync, existsSync, readFileSync, writeFileSync, readdirSync, statSync } from "node:fs";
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

const out = join(repo, "build", "rust-parse_strings-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = {
  parse: join(src, "vsdk", "parse.cpp"),
  string: join(src, "vsdk", "unnamed_string_0x5566e0.cpp"),
  plain: join(src, "vsdk", "plainstring.cpp"),
};

const lib = join(out, "libparse_strings.a");
function buildRust() {
  const root = join(repo, "src", "rust", "pathfinding", "src", "parse_strings", "difftest_root.rs");
  const r = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "parse_strings_dt",
    "--target", RUST_TARGET, "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (r.status) { console.error(`rustc failed\n${r.stdout}${r.stderr}`); process.exit(1); }
}

// The float-relevant flags must be the 64-bit build's (tools/link-build.mjs, clangFlags for x64).
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_PARSE_STRINGS",
    "RUST_PARSE_STRINGS_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const fixedUnits = [join(src, "modern", "rust_parse_strings.cpp"),
  join(repo, "src", "rust", "pathfinding", "src", "parse_strings", "difftest.cpp")];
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
let tables = [];
const tdir = opt("--tables");
if (tdir) tables = readdirSync(tdir).map((f) => join(tdir, f)).filter((f) => statSync(f).isFile() && /\.tbl$/i.test(f));
function run(exe, rounds, seed, quiet) {
  const r = spawnSync(exe, [String(rounds), String(seed), ...tables], { encoding: "latin1", maxBuffer: 1 << 26, timeout: 600000 });
  if (!quiet) process.stdout.write((r.stdout || "") + (r.stderr || ""));
  return r;
}

// [unit, the definition's first line (its start), text after it in that function, replacement]; the row label is the
// glue's function name, in the glue's order.
const MUTANTS = [
  ["plain", "bool is_blank(const char *s)", "return true;", "return false;"],
  ["plain", "void trim_leading_whitespace(", "strcpy(dest, src + i);", "strcpy(dest, src + i / 2);"],
  ["plain", "void trim_trailing_whitespace(", "strncpy(dest, src, i + 1);", "strncpy(dest, src, i + 1); if (i > 0) dest[0] = 'X';"],
  ["plain", "void trim_whitespace(", "int count = last - first + 1;", "int count = last - first;"],
  ["plain", "char *int_to_string_with_commas(", "dest[pos++] = ',';", "dest[pos++] = '.';"],
  ["plain", "char *gr_string_truncate_ellipsis(", "strcat(buf, \"...\");", "strcat(buf, \"..\");"],
  ["plain", "char *strcat_char(", "string[len] = c;", "string[len] = c + 1;"],
  ["plain", "char *stristr(", "lsub[i] = tolower(substr[i]);", "lsub[i] = substr[i];"],
  ["plain", "char *strlwr(", "s[i] = tolower(s[i]);", "s[i] = toupper(s[i]);"],
  ["plain", "char *strupr(", "s[i] = toupper(s[i]);", "s[i] = tolower(s[i]);"],
  ["plain", "char *int_to_string(", "\"%d\", value);", "\"%d\", value + 1);"],
  ["plain", "char *int_to_hex_string(", "\"0x%x\", value);", "\"0x%x\", value + 1);"],
  ["plain", "char *float_to_string(", "precision, value);", "precision, value * 2);"],
  ["plain", "char *byte_count_to_string(", "if (bytes < 999)", "if (bytes < 1000)"],
  ["plain", "char *vector3_to_string_buf(", "precision, v->z);", "precision, v->y);"],
  ["plain", "char *ptr_to_hex_string(", "(unsigned int)value", "(unsigned int)value + 1"],
  ["plain", "void string_to_wide_charmap(", "if (c < 0 || c >= 86)", "if (c < 0 || c >= 85)"],
  ["plain", "void wide_charmap_to_string(", "dest[i] = (char)(j + 0x20);", "dest[i] = (char)(j + 0x21);"],
  ["string", "void String::assign_n(", "if (n >= 0 && n < max_len)", "if (n > 0 && n < max_len)"],
  ["string", "void String::assign_char(", "p[0] = c;", "p[0] = c ^ 1;"],
  ["string", "void String::alloc(", "max_len = len;", "max_len = len + 1;"],
  ["string", "void String::free()", "if (buf != NULL) {", "if (buf != NULL && max_len > 1) {"],
  ["string", "const char *String::c_str()", "return \"\";", "return \"x\";"],
  ["string", "int String::size()", "return strlen(buf);", "return strlen(buf) + 1;"],
  ["string", "bool String::empty()", "if (max_len <= 0)", "if (max_len <= 1)"],
  ["string", "bool String::is_blank()", "buf[i] != ' ' &&", "buf[i] != 'q' &&"],
  ["string", "void String::to_lower()", "buf[i] = tolower(buf[i]);", "buf[i] = toupper(buf[i]);"],
  ["string", "void String::to_upper()", "buf[i] = toupper(buf[i]);", "buf[i] = tolower(buf[i]);"],
  ["string", "int String::find_nocase(", "return -1;", "return -2;"],
  ["string", "void String::trim_left()", "if (i > 0)", "if (i > 1)"],
  ["string", "void String::trim_right()", "for (i = max_len - 1; i >= 0; i--)", "for (i = max_len - 2; i >= 0; i--)"],
  ["string", "float String::to_float()", "return (float)atof(buf);", "return (float)atof(buf) + 1.0f;"],
  ["string", "void String::trim()", "trim_left();", ";"],
  ["string", "bool String::clear_thunk()", "return empty();", "return !empty();"],
  ["string", "String &String::operator=(const String &other)", "strcpy(buf, other.buf);", "{ strcpy(buf, other.buf); buf[0] ^= 1; }"],
  ["string", "String &String::operator=(const char *s)", "assign_n(\"\", -1);", "assign_n(\"n\", -1);"],
  ["string", "String &String::operator=(char c)", "p[0] = c;", "p[0] = c + 1;"],
  ["string", "char &String::operator[](int n)", "if (n >= 0 && n < max_len)", "if (n > 0 && n < max_len)"],
  ["string", "bool operator==(const String &a, const String &b)", "return true;", "return false;"],
  ["string", "bool operator==(const char *s, const String &b)", "return true;", "return false;"],
  ["string", "bool operator==(const String &a, const char *s)", "return true;", "return false;"],
  ["string", "bool operator!=(const String &a, const String &b)", "return false;", "return true;"],
  ["string", "bool operator!=(const char *s, const String &b)", "return false;", "return true;"],
  ["string", "bool operator!=(const String &a, const char *s)", "return false;", "return true;"],
  ["string", "bool operator<(const String &a, const String &b)", "_stricmp(", "-_stricmp("],
  ["string", "bool operator<(const char *s, const String &b)", "_stricmp(", "-_stricmp("],
  ["string", "bool operator<(const String &a, const char *s)", "_stricmp(", "-_stricmp("],
  ["string", "bool operator>(const String &a, const String &b)", "_stricmp(", "-_stricmp("],
  ["string", "bool operator>(const char *s, const String &b)", "_stricmp(", "-_stricmp("],
  ["string", "bool operator>(const String &a, const char *s)", "_stricmp(", "-_stricmp("],
  ["string", "bool operator<=(const String &a, const String &b)", "_stricmp(", "-_stricmp("],
  ["string", "bool operator<=(const char *s, const String &b)", "_stricmp(", "-_stricmp("],
  ["string", "bool operator<=(const String &a, const char *s)", "_stricmp(", "-_stricmp("],
  ["string", "bool operator>=(const String &a, const String &b)", "_stricmp(", "-_stricmp("],
  ["string", "bool operator>=(const char *s, const String &b)", "_stricmp(", "-_stricmp("],
  ["string", "bool operator>=(const String &a, const char *s)", "_stricmp(", "-_stricmp("],
  ["string", "void TextBuffer::clear()", "num_lines = 1;", "num_lines = 2;"],
  ["string", "char *TextBuffer::get_text()", "return buf;", "return buf + 1;"],
  ["string", "int TextBuffer::get_length()", "return length;", "return length + 1;"],
  ["string", "void TextBuffer::append(", "num_lines = max_lines;", "num_lines = max_lines + 1;"],
  ["parse", "void TextFile::SkipBlockComment()", "cursor += 2;", "cursor += 1;"],
  ["parse", "void TextFile::SkipSpaces()", "if (*cursor == ' ' ||", "if (*cursor == 'X' ||"],
  ["parse", "void TextFile::SkipWhitespace()", "if (*cursor == ' ' ||", "if (*cursor == 'X' ||"],
  ["parse", "void TextFile::SkipToNextLine()", "line++;", "line += 2;"],
  ["parse", "bool TextFile::SkipToWrap(", "Rewind();", ";"],
  ["parse", "bool TextFile::SkipTo(", "line++;", "line += 2;"],
  ["parse", "bool TextFile::SkipPastWrap(", "Expect(str);", ";"],
  ["parse", "bool TextFile::SkipPast(", "Expect(str);", ";"],
  ["parse", "int TextFile::CopyUntil(", "return strlen(dest);", "return strlen(dest) + 1;"],
  ["parse", "void TextFile::GetPosition(", "pos->line = line;", "pos->line = line + 1;"],
  ["parse", "void TextFile::SetPosition(", "line = pos->line;", "line = pos->line + 1;"],
  ["parse", "void TextFile::Close()", "buffer = NULL;", ";"],
  ["parse", "void TextFile::Rewind()", "line = 1;", "line = 2;"],
  ["parse", "void TextFile::Error(", "Expected %s but found", "Expectd %s but found"],
  ["parse", "bool TextFile::SkipLine(", "out->assign_n(cursor, len);", "out->assign_n(cursor, len - 1);"],
  ["parse", "bool TextFile::ReadLine(", "if (len >= dest_size)", "if (len > dest_size)"],
  ["parse", "bool TextFile::SkipWhitespaceAndLine(", "SkipWhitespace();", "SkipSpaces();"],
  ["parse", "bool TextFile::ReadNextLine(", "SkipWhitespace();", "SkipSpaces();"],
  ["parse", "bool TextFile::Peek(", "return true;", "return false;"],
  ["parse", "bool TextFile::Accept(", "cursor += len;", "cursor += len + 1;"],
  ["parse", "bool TextFile::AcceptQuoted(", "cursor += strlen(str) + 2;", "cursor += strlen(str) + 1;"],
  ["parse", "void TextFile::Expect(", "if (!Accept(str))", "if (!Accept(str) && 0)"],
  ["parse", "bool TextFile::ParseBool()", "Accept(\"yes\")", "Accept(\"ye\")"],
  ["parse", "int TextFile::ParseInt()", "value = value * 10 + *cursor - '0';", "value = value * 10 + *cursor - '1';"],
  ["parse", "unsigned int TextFile::ParseUInt()", "value = value * 10 + *cursor - '0';", "value = value * 10 + *cursor - '1';"],
  ["parse", "float TextFile::ParseFloat()", "scale *= 0.1f;", "scale *= 0.11f;"],
  ["parse", "void TextFile::ParseVector(", "v->z = ParseFloat();", "v->z = -ParseFloat();"],
  ["parse", "void TextFile::ParseMatrix(", "ParseVector(&m->fvec);", "ParseVector(&m->uvec);"],
  ["parse", "int TextFile::ParseDelimitedString(", "cursor += len + 1;", "cursor += len;"],
  ["parse", "int TextFile::ParseString(", "cursor += len + 1;", "cursor += len;"],
  ["parse", "void TextFile::ParseMultiline(", "len--;", ";"],
  ["parse", "void TextFile::ParseMultilineJoined(", "(*out)[j++] = ' ';", "(*out)[j++] = '_';"],
  ["parse", "int TextFile::ParseStringList(", "int count = 0;", "int count = 1;"],
  ["parse", "int TextFile::ParseIntList(", "list[count] = ParseInt();", "list[count] = ParseInt() + 1;"],
  ["parse", "int TextFile::ParseFloatList(", "list[count] = ParseFloat();", "list[count] = ParseFloat() * 2;"],
  ["parse", "int TextFile::ParseFlags(", "flags |= 1 << i;", "flags |= 2 << i;"],
  ["parse", "int TextFile::ParseTypeString(", "return i;", "return i + 1;"],
  ["parse", "void bool_to_cstr(", "strcpy(dest, \"false\");", "strcpy(dest, \"fals\");"],
  ["parse", "void vector3_to_cstr(", "precision, v->z);", "precision, v->x);"],
  ["parse", "void matrix3_to_cstr(", "precision, m->fvec.z);", "precision, m->fvec.y);"],
  ["parse", "void file_write_text_block(", "f->write_line(\"$end text\", -1);", "f->write_line(\"$end txt\", -1);"],
  ["parse", "int TextFile::AtEnd()", "return *cursor ==", "return 1 + *cursor =="],
  ["parse", "void file_blast_into_buffer(", "file_blast_size = size;", "file_blast_size = size + 1;"],
];
const LABELS = ["is_blank", "trim_leading_whitespace", "trim_trailing_whitespace", "trim_whitespace", "int_to_string_with_commas",
  "gr_string_truncate_ellipsis", "strcat_char", "stristr", "strlwr", "strupr", "int_to_string", "int_to_hex_string",
  "float_to_string", "byte_count_to_string", "vector3_to_string_buf", "ptr_to_hex_string", "string_to_wide_charmap",
  "wide_charmap_to_string", "String_assign_n", "String_assign_char", "String_alloc", "String_free", "String_c_str", "String_size",
  "String_empty", "String_is_blank", "String_to_lower", "String_to_upper", "String_find_nocase", "String_trim_left",
  "String_trim_right", "String_to_float", "String_trim", "String_clear_thunk", "String_assign_String", "String_assign_cstr",
  "String_assign_char_op", "String_index", "String_eq", "cstr_eq_String", "String_eq_cstr", "String_ne", "cstr_ne_String",
  "String_ne_cstr", "String_lt", "cstr_lt_String", "String_lt_cstr", "String_gt", "cstr_gt_String", "String_gt_cstr", "String_le",
  "cstr_le_String", "String_le_cstr", "String_ge", "cstr_ge_String", "String_ge_cstr", "TextBuffer_clear", "TextBuffer_get_text",
  "TextBuffer_get_length", "TextBuffer_append", "SkipBlockComment", "SkipSpaces", "SkipWhitespace", "SkipToNextLine", "SkipToWrap",
  "SkipTo", "SkipPastWrap", "SkipPast", "CopyUntil", "GetPosition", "SetPosition", "Close", "Rewind", "Error", "SkipLine",
  "ReadLine", "SkipWhitespaceAndLine", "ReadNextLine", "Peek", "Accept", "AcceptQuoted", "Expect", "ParseBool", "ParseInt",
  "ParseUInt", "ParseFloat", "ParseVector", "ParseMatrix", "ParseDelimitedString", "ParseString", "ParseMultiline",
  "ParseMultilineJoined", "ParseStringList", "ParseIntList", "ParseFloatList", "ParseFlags", "ParseTypeString", "bool_to_cstr",
  "vector3_to_cstr", "matrix3_to_cstr", "file_write_text_block", "AtEnd", "file_blast_into_buffer"];
if (MUTANTS.length !== LABELS.length) { console.error(`mutant table ${MUTANTS.length} != labels ${LABELS.length}`); process.exit(2); }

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
const rowRe = (label) => new RegExp(`^${label}\\s+(\\d+) cases\\s+(\\d+) differences`, "m");

buildRust();
const fixed = fixedUnits.map((u) => compile(u, objName(u)));
const base = Object.fromEntries(Object.entries(units).map(([k, u]) => [k, compile(u, objName(u))]));
if (args.includes("--mutate")) {
  const which = opt("--mutate", "all");
  const rounds = opt("--rounds", "100");
  const dir = join(out, "mutants");
  mkdirSync(dir, { recursive: true });
  let caught = 0, total = 0;
  const missed = [];
  MUTANTS.forEach(([unit, defStart, find, repl], idx) => {
    if (which !== "all" && which !== LABELS[idx]) return;
    total++;
    const file = join(dir, `${unit}-${idx}.cpp`);
    writeFileSync(file, mutate(readFileSync(units[unit], "latin1"), defStart, find, repl), "latin1");
    const obj = compile(file, join(dir, `${unit}-${idx}.o`));
    const exe = join(dir, `mutant-${idx}.exe`);
    link([...Object.keys(units).map((k) => (k === unit ? obj : base[k])), ...fixed], exe);
    const r = run(exe, rounds, 1, true);
    const m = rowRe(LABELS[idx]).exec((r.stdout || "") + (r.stderr || ""));
    const d = m ? Number(m[2]) : -1, n = m ? Number(m[1]) : -1;
    const ok = d > 0 || (!m && r.status !== 0 && r.status !== 1 ? false : false);
    if (d > 0) caught++;
    else missed.push(LABELS[idx]);
    console.log(`${d > 0 ? "caught" : "MISSED"}  ${LABELS[idx].padEnd(28)} ${n} cases, ${d} differences${m ? "" : " (no row; exit " + r.status + ")"}`);
    void ok;
  });
  console.log(`mutants: ${caught} of ${total} caught${missed.length ? "; missed: " + missed.join(", ") : ""}`);
  process.exit(caught === total ? 0 : 1);
}
const exe = join(out, "rust-parse_strings-difftest.exe");
link([...Object.values(base), ...fixed], exe);
console.log(`built ${exe}${tables.length ? `; ${tables.length} table files` : ""}`);
if (args.includes("--no-run")) process.exit(0);
const t0 = Date.now();
const r = run(exe, opt("--rounds", "200"), opt("--seed", "1"), false);
console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
process.exit(r.status ?? 1);
