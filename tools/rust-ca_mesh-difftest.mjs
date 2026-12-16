// The ca_mesh module's differential test (Rust port round 5, 2026-12-15; src/rust/notes/ca_mesh.md): builds the Rust module
// src/rust/pathfinding/src/ca_mesh.rs on its own (rustc, a no_std staticlib, crate root
// src/rust/pathfinding/src/ca_mesh/difftest_root.rs), the unit vsdk/unnamed_ca_mesh_0x50af80.cpp with RUST_CA_MESH (its
// bodies the cpp_* reference functions), the glue's shims (modern/rust_ca_mesh.cpp with CA_MESH_DIFFTEST), the vector,
// matrix, floatmath and bezier units the shims reach, and src/rust/pathfinding/src/ca_mesh/difftest.cpp (recording
// stand-ins for the lights, the 3D instance and the three graphics back ends), with the 64-bit player build's clang flags,
// and runs the comparison. No game files.
//
//   node tools/rust-ca_mesh-difftest.mjs [--rounds N (2000)] [--seed S (1)] [--no-run] [--cpp-unit FILE]
//   node tools/rust-ca_mesh-difftest.mjs --mutate all|NAME [--rounds N (200)]
// --cpp-unit FILE: compile FILE instead of the unit (the mutants use it).
// --mutate: per function, a copy of the unit with one deliberate one-line change in that function goes to
// build/rust-ca_mesh-difftest/mutants/ (never into the source tree); the test runs on it, and the function's row must show
// differences. Exit code 0 only if every mutant was caught.
//
// Needs CLANG_DIR (llvm-mingw) and rustc (rustup, target x86_64-pc-windows-gnullvm). Output: build/rust-ca_mesh-difftest.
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

const out = join(repo, "build", "rust-ca_mesh-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "vsdk", "unnamed_ca_mesh_0x50af80.cpp");

const lib = join(out, "libca_mesh.a");
function buildRust() {
  const root = join(repo, "src", "rust", "pathfinding", "src", "ca_mesh", "difftest_root.rs");
  const r = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ca_mesh_dt",
    "--target", RUST_TARGET, "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (r.status) { console.error(`rustc failed\n${r.stdout}${r.stderr}`); process.exit(1); }
}

// The float-relevant flags must be the 64-bit build's (tools/link-build.mjs, clangFlags for x64).
const base = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const rustFlags = [...base, "-DRUST_CA_MESH", "-DCA_MESH_DIFFTEST"];
// The units the shims reach compile without the module's define (plain C++, as their reference).
const plainUnits = [join(src, "vsdk", "unnamed_vector_0x523f30.cpp"), join(src, "vsdk", "matrix.cpp"),
  join(src, "vsdk", "unnamed_floatmath_0x542500.cpp"), join(src, "vsdk", "unnamed_bezier_0x558a30.cpp"),
  join(src, "vsdk", "unnamed_quaternion_0x5225b0.cpp")];
const moduleUnits = [join(src, "modern", "rust_ca_mesh.cpp"),
  join(repo, "src", "rust", "pathfinding", "src", "ca_mesh", "difftest.cpp")];
function compile(u, obj, flags) {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
}
const objName = (u) => join(out, u.replace(/^.*[\\/]/, "").replace(/\.cpp$/, ".o"));
const fixedObjs = () => [...plainUnits.map((u) => compile(u, objName(u), base)),
  ...moduleUnits.map((u) => compile(u, objName(u), rustFlags))];
function link(unitObj, objs, exe) {
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, unitObj, ...objs, lib], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
}
function run(exe, rounds, seed, quiet) {
  const r = spawnSync(exe, [String(rounds), String(seed)], { encoding: "latin1", maxBuffer: 1 << 26, timeout: 600000 });
  if (!quiet) process.stdout.write((r.stdout || "") + (r.stderr || ""));
  return r;
}

// [function as defined in the unit, the row label, text after the definition, replacement].
const MUTANTS = [
  ["gr_load_reflection_map", "gr_load_reflection_map", "bm_load(\"refmap01.tga\", -1, -1)", "bm_load(\"refmap01.tga\", -1, 0)"],
  ["ca_render_morph_vertices", "ca_render_morph_vertices", "ca_x87 u = 1.0f - t;", "ca_x87 u = 1.0f - (float)t;"],
  ["ca_ramp_curve_eval", "ca_ramp_curve_eval", "return (int)(out.x * 255.0f);", "return (int)(out.x * 256.0f);"],
  ["gr_glide_render_character_mesh", "gr_glide_render_character_mesh", "ca_skin_positions[j].y += pos_y * wt;", "ca_skin_positions[j].y += (float)pos_y * wt;"],
  ["gr_d3d_render_character_mesh", "gr_d3d_render_character_mesh", "v->sz = gr_calc_depth(ca_skin_positions[j].z);", "v->sz = ca_skin_positions[j].z;"],
  ["gr_opengl_render_character_mesh", "gr_opengl_render_character_mesh", "ca_skin_positions[j].y += pos_y * wt;", "ca_skin_positions[j].y += (float)pos_y * wt;"],
  ["ca_render_set_instance", "ca_render_set_instance", "ca_render_instance = instance;", "ca_render_instance = NULL;"],
  ["ca_render_set_mesh", "ca_render_set_mesh", "ca_render_current_mesh = (vim *)mesh;", "ca_render_current_mesh = NULL;"],
  ["ca_render_mesh", "ca_render_mesh", "light->_unk08 = gr_get_point_fog_value(light->_unk08, pos);", "light->_unk08 = gr_get_point_fog_value(light->_unk08 + 1, pos);"],
  ["ca_render_has_mesh", "ca_render_has_mesh", "return ca_render_current_mesh != NULL;", "return ca_render_current_mesh == NULL;"],
  ["ca_render_set_flags", "ca_render_set_flags", "ca_render_flags = flags;", "ca_render_flags = flags + 1;"],
  ["ca_render_stub_ret", "ca_render_stub_ret", "{", "{ ca_render_flags ^= 1;"],
];

function mutate(text, name, find, repl) {
  const L = text.split("\n");
  const def = L.findIndex((l) => new RegExp(`^\\S.*\\b${name}\\(`).test(l) && !l.trim().endsWith(";") && !l.startsWith("#"));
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
const objs = fixedObjs();
if (args.includes("--mutate")) {
  const which = opt("--mutate", "all");
  const rounds = opt("--rounds", "200");
  const text = readFileSync(unitPath, "latin1");
  const dir = join(out, "mutants");
  mkdirSync(dir, { recursive: true });
  let caught = 0, total = 0;
  for (const [name, label, find, repl] of MUTANTS) {
    if (which !== "all" && which !== name) continue;
    total++;
    const file = join(dir, `ca_mesh-${name}.cpp`);
    writeFileSync(file, mutate(text, name, find, repl), "latin1");
    const obj = compile(file, join(dir, `ca_mesh-${name}.o`), [...base, "-DRUST_CA_MESH", "-I", join(src, "vsdk")]);
    const exe = join(dir, `mutant-${name}.exe`);
    link(obj, objs, exe);
    const r = run(exe, rounds, 1, true);
    const m = rowRe(label).exec(r.stdout || "");
    const d = m ? Number(m[2]) : -1, n = m ? Number(m[1]) : -1;
    const ok = d > 0;
    if (ok) caught++;
    console.log(`${ok ? "caught" : "MISSED"}  ${name.padEnd(34)} ${n} cases, ${d} differences${m ? "" : " (no row; exit " + r.status + ")"}`);
  }
  console.log(`mutants: ${caught} of ${total} caught`);
  process.exit(caught === total ? 0 : 1);
}
const unitObj = compile(opt("--cpp-unit") ? resolve(opt("--cpp-unit")) : unitPath, join(out, "unnamed_ca_mesh_0x50af80.o"),
  [...base, "-DRUST_CA_MESH"]);
const exe = join(out, "rust-ca_mesh-difftest.exe");
link(unitObj, objs, exe);
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);
const t0 = Date.now();
const r = run(exe, opt("--rounds", "2000"), opt("--seed", "1"), false);
console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
process.exit(r.status ?? 1);
