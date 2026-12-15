// The skeleton module's differential test (Rust port round 4, 2026-12-15; src/rust/notes/skeleton.md): builds the Rust
// module src/rust/pathfinding/src/skeleton.rs on its own (rustc, a no_std staticlib, crate root
// src/rust/pathfinding/src/skeleton/difftest_root.rs), the units vsdk/skeleton.cpp and vsdk/character.cpp with
// RUST_SKELETON (their bodies the cpp_* reference functions), the glue in check mode (modern/rust_skeleton.cpp,
// RUST_SKELETON_CHECK), the units the shims reach (matrix, vector, quaternion, floatmath) and
// src/rust/pathfinding/src/skeleton/difftest.cpp, with the 64-bit player build's clang flags, and runs the comparison.
// No game files.
//
//   node tools/rust-skeleton-difftest.mjs [--rounds N (300)] [--seed S (1)] [--no-run]
//   node tools/rust-skeleton-difftest.mjs --mutate all|NAME [--rounds N (60)]
// --mutate: per function, a copy of its unit with one deliberate one-line change in that function goes to
// build/rust-skeleton-difftest/mutants/ (never into the source tree); the test runs on it, and the function's row must
// show differences. Exit code 0 only if every mutant was caught.
//
// Needs CLANG_DIR (llvm-mingw) and rustc (rustup, target x86_64-pc-windows-gnullvm). Output: build/rust-skeleton-difftest.
// Exit code: the test's (0 = no difference).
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

const out = join(repo, "build", "rust-skeleton-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { skeleton: join(src, "vsdk", "skeleton.cpp"), character: join(src, "vsdk", "character.cpp") };

const lib = join(out, "libskeleton.a");
function buildRust() {
  const root = join(repo, "src", "rust", "pathfinding", "src", "skeleton", "difftest_root.rs");
  const r = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "skeleton_dt",
    "--target", RUST_TARGET, "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (r.status) { console.error(`rustc failed\n${r.stdout}${r.stderr}`); process.exit(1); }
}

// The float-relevant flags must be the 64-bit build's (tools/link-build.mjs, clangFlags for x64).
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_SKELETON",
    "RUST_SKELETON_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const fixedUnits = [join(src, "modern", "rust_skeleton.cpp"), join(src, "vsdk", "matrix.cpp"),
  join(src, "vsdk", "unnamed_vector_0x523f30.cpp"), join(src, "vsdk", "unnamed_quaternion_0x5225b0.cpp"),
  join(src, "vsdk", "unnamed_floatmath_0x542500.cpp"),
  join(repo, "src", "rust", "pathfinding", "src", "skeleton", "difftest.cpp")];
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
  const r = spawnSync(exe, [String(rounds), String(seed)], { encoding: "latin1", maxBuffer: 1 << 26, timeout: 300000 });
  if (!quiet) process.stdout.write((r.stdout || "") + (r.stderr || ""));
  return r;
}

// [unit, function as defined (member name or free function), text after the definition, replacement].
const MUTANTS = [
  ["skeleton", "ui_stub_ret_543030", "{", "{ skeleton_count ^= 1;"],
  ["skeleton", "vim_alloc", "mesh->flags = 0;", "mesh->flags = 2;"],
  ["skeleton", "vim_free", "delete mesh;", ";"],
  ["skeleton", "vim_write_header", "f->write_int(mesh->_unk34);", "f->write_int(mesh->_unk34 + 1);"],
  ["skeleton", "vim_read_header", "hdr->radius = r->read_float();", "hdr->radius = -r->read_float();"],
  ["skeleton", "vim_read", "mesh->textures[i] = bm_load(texname, -1, bm_arg);", "mesh->textures[i] = bm_load(texname, -1, bm_arg + 1);"],
  ["skeleton", "vim_load_file", "vim_read_header(r, &hdr);", "vim_read_header(r, &hdr); hdr.radius += 1.0f;"],
  ["skeleton", "vim_copy_bitmaps", "dst->textures[i] = src->textures[i];", "dst->textures[i] = src->textures[i] + 1;"],
  ["skeleton", "vim_save_bitmaps", "vim_saved_bitmap_count = mesh->num_textures;", "vim_saved_bitmap_count = mesh->num_textures + 1;"],
  ["skeleton", "vim_restore_bitmaps", "if (vim_saved_bitmap_count > 0)", "if (vim_saved_bitmap_count > 1)"],
  ["skeleton", "vim_find_tag", "return i;", "return i + 1;"],
  ["skeleton", "vim_get_tag_transform", "*pos = mesh->tags[index].pos;", "*pos = mesh->tags[index].pos; pos->x += 1.0f;"],
  ["skeleton", "vim_bitmaps_loaded", "if (mesh->textures[i] <= 0)", "if (mesh->textures[i] < 0)"],
  ["skeleton", "get_root_velocity", "(1.0f / 30.0f)", "(1.0f / 31.0f)"],
  ["skeleton", "get_root_rotation", "(1.0f / 30.0f))) * t", "(1.0f / 30.0f))) * t * 2.0f"],
  ["skeleton", "read", "fade_in = r->read_int() * MVF_TICKS_PER_FRAME;", "fade_in = r->read_int() * MVF_TICKS_PER_FRAME + 1;"],
  ["skeleton", "ca_init_globals_2ee4598", "skeleton_mem_peak = 0;", "skeleton_mem_peak = 1;"],
  ["skeleton", "ca_close_globals_544a40", "{", "{ skeleton_mem_peak ^= 1;"],
  ["skeleton", "skeleton_read_tag_record", "r->read_vector(&key->in);", "r->read_vector(&key->out);"],
  ["skeleton", "skeleton_read_tag_records", "int err = skeleton_read_tag_record(r, &keys[i]);", "int err = skeleton_read_tag_record(r, &keys[i ^ 1]);"],
  ["character", "add", "weights[i] = weight;", "weights[i] = weight + 1;"],
  ["character", "clear_b", "bones[3] = 0;", "bones[3] = 1;"],
  ["character", "free_skeletons", "if (!(flags & CA_IN_MEMPOOL)) {", "if (!(flags & CA_IN_MEMPOOL) && num_anims > 1) {"],
  ["character", "free_skeleton", "if (!(flags & CA_IN_MEMPOOL))", "if (!(flags & CA_IN_MEMPOOL) && index > 0)"],
  ["character", "lock_skeleton_count", "flags |= CA_SKELETONS_LOCKED;", "flags |= CA_SKELETONS_LOCKED | 0x40;"],
  ["character", "unlock_skeleton_count", "flags &= ~CA_SKELETONS_LOCKED;", ";"],
  ["character", "add_skeleton_trigger", "(int)(frames * 160.0f);", "(int)(frames * 161.0f);"],
  ["character", "ensure_skeleton_trigger", "add_skeleton_trigger(anim, name, frame);", "add_skeleton_trigger(anim, name, frame + 1.0f);"],
  ["character", "set_skeleton_trigger_time", "(int)(frames * 160.0f);", "(int)(frames * 161.0f);"],
  ["character", "load_shadow", "strcat(buf, \"_shadow.vim\");", "strcat(buf, \"_shadow2.vim\");"],
  ["character", "find_state_skeleton", "return i;", "return i + 1;"],
  ["character", "find_action_skeleton", "return i;", "return i + 1;"],
  ["character", "find_mesh_tag", "return mesh->skin->num_bones + i;", "return i;"],
  ["character", "report_memory", "int total = skel + tags + bones;", "int total = skel + tags;"],
  ["character", "reload_mesh", "set_current_mempool(NULL);", "set_current_mempool(pool);"],
  ["character", "replace_texture", ", -1);", ", 0);"],
  ["character", "get_lod_index", "return i;", "return 0;"],
  ["character", "ca_init", "pool_size = CA_DEFAULT_POOL_SIZE;", "pool_size = CA_DEFAULT_POOL_SIZE + 1;"],
  ["character", "character_clear", "c->_unk050 = 0;", "c->_unk050 = 1;"],
  ["character", "ca_close", "ca_string_pool.Release();", ";"],
  ["character", "character_unload", "ca_num_characters--;", "ca_num_characters -= 2;"],
  ["character", "ca_find_character", "if (_stricmp(name, ca_characters[i].name) == 0)", "if (strcmp(name, ca_characters[i].name) == 0)"],
  ["character", "character_load", "c->flags |= CA_KEEP_LOADED;", "c->flags |= CA_KEEP_LOADED | 0x40;"],
  ["character", "character_create_base", "ca_num_characters++;", "ca_num_characters += 2;"],
  ["character", "ca_preload_alloc_slot", "ca_preload_slots[i].vim = NULL;", ";"],
  ["character", "character_release", "c->flags &= ~CA_LOADED;", "c->flags |= 0x40;"],
  ["character", "character_release_all", "!(ca_characters[i].flags & CA_KEEP_LOADED)", "!(ca_characters[i].flags & 0)"],
  ["character", "ca_preload_find", "*size = ca_preload_sizes[i];", "*size = ca_preload_sizes[i] + 1;"],
];
// The row label of each mutant: the function table's name (modern/rust_skeleton.cpp), in the same order.
const LABELS = ["ui_stub_ret_543030", "vim_alloc", "vim_free", "vim_write_header", "vim_read_header", "vim_read",
  "vim_load_file", "vim_copy_bitmaps", "vim_save_bitmaps", "vim_restore_bitmaps", "vim_find_tag", "vim_get_tag_transform",
  "vim_bitmaps_loaded", "get_root_velocity", "get_root_rotation", "skeleton_read", "ca_init_globals_2ee4598",
  "ca_close_globals_544a40", "skeleton_read_tag_record", "skeleton_read_tag_records", "vertex_weights_add",
  "vertex_weights_clear_b", "free_skeletons", "free_skeleton", "lock_skeleton_count", "unlock_skeleton_count",
  "add_skeleton_trigger", "ensure_skeleton_trigger", "set_skeleton_trigger_time", "load_shadow", "find_state_skeleton",
  "find_action_skeleton", "find_mesh_tag", "report_memory", "reload_mesh", "replace_texture", "get_lod_index", "ca_init",
  "character_clear", "ca_close", "character_unload", "ca_find_character", "character_load", "character_create_base",
  "ca_preload_alloc_slot", "character_release", "character_release_all", "ca_preload_find"];

function mutate(text, name, find, repl) {
  const L = text.split("\n");
  const member = new RegExp(`^\\S.*\\b(skeleton|ca_character|ca_vertex_weights)::${name}\\(`), free = new RegExp(`^\\S.*\\b${name}\\(`);
  let def = L.findIndex((l) => member.test(l) && !l.trim().endsWith(";"));
  if (def < 0) def = L.findIndex((l) => free.test(l) && !l.trim().endsWith(";") && !l.startsWith("#") && !l.startsWith("//"));
  if (def < 0) throw new Error(`no definition of ${name}`);
  for (let i = def; i < L.length; i++) {
    const k = L[i].indexOf(find);
    if (k >= 0) {
      L[i] = L[i].slice(0, k) + repl + L[i].slice(k + find.length);
      return L.join("\n");
    }
    if (i > def && /^}\r?$/.test(L[i])) break;
  }
  throw new Error(`mutant text not found in ${name}: ${find}`);
}
const rowRe = (label) => new RegExp(`^${label}\\s+(\\d+) cases\\s+(\\d+) differences`, "m");

buildRust();
const fixed = fixedUnits.map((u) => compile(u, objName(u)));
if (args.includes("--mutate")) {
  const which = opt("--mutate", "all");
  const rounds = opt("--rounds", "60");
  const dir = join(out, "mutants");
  mkdirSync(dir, { recursive: true });
  const base = { skeleton: compile(units.skeleton, objName(units.skeleton)), character: compile(units.character, objName(units.character)) };
  let caught = 0, total = 0;
  MUTANTS.forEach(([unit, name, find, repl], idx) => {
    if (which !== "all" && which !== name && which !== LABELS[idx]) return;
    total++;
    const file = join(dir, `${unit}-${idx}-${name}.cpp`);
    writeFileSync(file, mutate(readFileSync(units[unit], "latin1"), name, find, repl), "latin1");
    const obj = compile(file, join(dir, `${unit}-${idx}.o`));
    const exe = join(dir, `mutant-${idx}.exe`);
    link([unit === "skeleton" ? obj : base.skeleton, unit === "character" ? obj : base.character, ...fixed], exe);
    const r = run(exe, rounds, 1, true);
    const m = rowRe(LABELS[idx]).exec((r.stdout || "") + (r.stderr || ""));
    const d = m ? Number(m[2]) : -1, n = m ? Number(m[1]) : -1;
    const ok = d > 0;
    if (ok) caught++;
    console.log(`${ok ? "caught" : "MISSED"}  ${LABELS[idx].padEnd(28)} ${n} cases, ${d} differences${m ? "" : " (no row; exit " + r.status + ")"}`);
  });
  console.log(`mutants: ${caught} of ${total} caught`);
  process.exit(caught === total ? 0 : 1);
}
const exe = join(out, "rust-skeleton-difftest.exe");
link([compile(units.skeleton, objName(units.skeleton)), compile(units.character, objName(units.character)), ...fixed], exe);
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);
const t0 = Date.now();
const r = run(exe, opt("--rounds", "300"), opt("--seed", "1"), false);
console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
process.exit(r.status ?? 1);
