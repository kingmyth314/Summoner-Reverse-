// The lights module's differential test (Rust port round 10, 2026-12-18; src/rust/notes/lights.md): builds the Rust module
// src/rust/pathfinding/src/lights.rs on its own (rustc, a no_std staticlib, crate root
// src/rust/pathfinding/src/lights/difftest_root.rs), the units vsdk/unnamed_lights_0x51e070.cpp,
// vsdk/unnamed_attached_lights_0x51fb10.cpp and vsdk/unnamed_ca_render_0x520420.cpp with RUST_LIGHTS (their bodies the C++
// reference), the glue modern/rust_lights.cpp, the vector, matrix, quaternion and floatmath units and
// src/rust/pathfinding/src/lights/difftest.cpp (the worlds and the stand-ins), with the 64-bit player build's clang flags,
// and runs the comparison. No game files.
//
//   node tools/rust-lights-difftest.mjs [--rounds N (2000)] [--seed S (1)] [--no-run]
//   node tools/rust-lights-difftest.mjs --check [--rounds N (2000)]     the --rust-check glue itself, every call compared
//   node tools/rust-lights-difftest.mjs --mutate all|NAME [--rounds N (300)] [--check]
// --mutate: per function, a copy of its unit with one deliberate one-line change in that function goes to
// build/rust-lights-difftest/mutants/ (never into the source tree); the test runs on it, and the function's row must show
// differences. With --check the glue must see them. Exit code 0 only if every mutant was caught.
//
// Needs CLANG_DIR (llvm-mingw) and rustc (rustup, target x86_64-pc-windows-gnullvm). Output: build/rust-lights-difftest.
// Exit code: the test's (0 = no difference).
import { mkdirSync, existsSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const check = args.includes("--check");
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

const out = join(repo, "build", "rust-lights-difftest");
mkdirSync(join(out, "mutants"), { recursive: true });
const src = join(repo, "src", "decomp");
const rustDir = join(repo, "src", "rust", "pathfinding", "src", "lights");
const UNITS = { l: "unnamed_lights_0x51e070", a: "unnamed_attached_lights_0x51fb10", c: "unnamed_ca_render_0x520420" };
const unitPath = (u) => join(src, "vsdk", `${UNITS[u]}.cpp`);

const lib = join(out, "liblights.a");
function buildRust() {
  const r = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "lights_dt",
    "--target", RUST_TARGET, "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
    join(rustDir, "difftest_root.rs")], { encoding: "latin1" });
  if (r.status) { console.error(`rustc failed\n${r.stdout}${r.stderr}`); process.exit(1); }
  if (r.stderr) process.stderr.write(r.stderr);
}

// The float-relevant flags must be the 64-bit build's (tools/link-build.mjs, clangFlags for x64).
const base = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const unitFlags = [...base, "-DRUST_LIGHTS", "-I", join(src, "vsdk")];
const testFlags = [...base, "-DRUST_LIGHTS", ...(check ? ["-DRUST_LIGHTS_CHECK", "-DLIGHTS_CHECK_TEST"] : ["-DLIGHTS_DIFFTEST"])];
function compile(u, obj, flags) {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
}
const tag = check ? "-check" : "";
const objName = (u) => join(out, u.replace(/^.*[\\/]/, "").replace(/\.cpp$/, `${tag}.o`));
function link(objs, exe) {
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
}
function run(exe, rounds, seed, quiet) {
  const r = spawnSync(exe, [String(rounds), String(seed)], { encoding: "latin1", maxBuffer: 1 << 26, timeout: 1200000 });
  if (!quiet) process.stdout.write((r.stdout || "") + (r.stderr || ""));
  return r;
}

// [unit, function as defined in the unit, the row label, text after the definition, replacement].
const MUTANTS = [
  ["l", "light_reset_all", "light_reset_all", "light_count = 0;", "light_count = 1;"],
  ["l", "light_set_all_enabled", "light_set_all_enabled", "l->enabled = on;", "l->enabled = !on;"],
  ["l", "light_transform_to_instance", "light_transform_to_instance", "l->inst_dir = l->dir.rotated(gr_light_matrix);", "l->inst_dir = l->dir.unrotated(gr_light_matrix);"],
  ["l", "light_set_ambient", "light_set_ambient", "light_ambient_b = b;", "light_ambient_b = g;"],
  ["l", "light_create_point", "light_create_point", "inner + 2.0f", "inner + 2.5f"],
  ["l", "light_get", "light_get", "&lights[index]", "&lights[index ^ 1]"],
  ["l", "light_alloc", "light_alloc", "light_count++;", "light_count += 2;"],
  ["l", "light_create_spot", "light_create_spot", "angle_a + 0.5f", "angle_a + 0.25f"],
  ["l", "light_delete", "light_delete", "l->type == 4)", "l->type == 5)"],
  ["l", "light_delete", "light_delete", "light_count--;", "light_count -= 2;"],
  ["l", "light_set_spot_angles", "light_set_spot_angles", "cos(b * 0.5f)", "cos(b * 0.5000001f)"],
  ["l", "lights_collect_enabled", "lights_collect_enabled", " && l->enabled", ""],
  ["l", "lights_select_nearest", "lights_select_nearest", "< l->outer_sq)", "< l->outer_sq * 0.99f)"],
  ["l", "light_compare_brightness", "light_compare_brightness", "return -1;", "return 1;"],
  ["l", "lights_pop_selection", "lights_pop_selection", "lights_selection_depth--;", "lights_selection_depth -= 2;"],
  ["l", "lights_transform_selection", "lights_transform_selection", "i < n;", "i < n - 1;"],
  ["l", "lights_shade_point", "lights_shade_point", "f = (1.0f - (dist - l->inner) / (l->outer - l->inner)) * dot;", "f = (1.0f - (float)((dist - l->inner) / (l->outer - l->inner))) * dot;"],
  ["l", "lights_shade_point", "lights_shade_point", "if (cosang > l->cos_a)", "if (cosang > l->cos_a + 0.01f)"],
  ["l", "light_sample_projected_bitmap", "light_sample_projected_bitmap", "* (1.0f / 64.0f)", "* (1.0f / 32.0f)"],
  ["l", "lights_shade_vertices", "lights_shade_vertices", "*b = (ubyte)(c.z * 255.0f);", "*b = (ubyte)(c.z * 255.0f + 0.01f);"],
  ["l", "lights_set_max_per_object", "lights_set_max_per_object", "= n;", "= n + 1;"],
  ["l", "lights_set_detail_flag", "lights_set_detail_flag", "= on;", "= !on;"],
  ["l", "lights_set_dynamic_enabled", "lights_set_dynamic_enabled", "= on;", "= !on;"],
  ["l", "gr_env_map_uv", "gr_env_map_uv", "0.31830987f", "0.3183099f"],
  ["a", "vfx_light_track::relocate", "vfx_light_track::relocate", "g.relocate(base);", "g.relocate(base + 1);"],
  ["a", "vfx_light_desc::create_light", "vfx_light_desc::create_light", "track->sample_b(0)", "track->sample_g(0)"],
  ["a", "vfx_light_desc::free_light", "vfx_light_desc::free_light", "slot >= 0", "slot > 0"],
  ["a", "vfx_light_desc::update_light", "vfx_light_desc::update_light", "p.unrotate(*orient);", "p.rotate(*orient);"],
  ["a", "vfx_light_desc::sample", "vfx_light_desc::sample", "wi = (int)(inv * 255.0f);", "wi = 255 - wf;"],
  ["a", "attached_lights_init_slots", "attached_lights_init_slots", "type = -1;", "type = 0;"],
  ["a", "attached_lights_clear_slots", "attached_lights_clear_slots", "type = -1;", "type = 0;"],
  ["a", "attached_light_create", "attached_light_create", "a->has_range = true;", "a->has_range = false;"],
  ["a", "attached_light_free", "attached_light_free", "type = -1;", "type = 1;"],
  ["a", "attached_light::reset", "attached_light::reset", "range_far = 40.0f;", "range_far = 41.0f;"],
  ["c", "character_instance::render", "character_instance::render", "light->_unk04 != -1", "light->_unk04 != 1"],
];

function mutate(text, name, find, repl) {
  const L = text.split("\n");
  const re = new RegExp(`^[a-z].*\\b${name}\\(`);
  const def = L.findIndex((l) => re.test(l) && !l.trim().endsWith(";"));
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
const esc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
// [cases, differences] of a function: its row, or with --check its entry in the glue's last report.
function row(stdout, label) {
  if (!check) {
    const m = new RegExp(`^${esc(label)}\\s+(\\d+) cases\\s+(\\d+) differences`, "m").exec(stdout);
    return m ? [Number(m[1]), Number(m[2])] : null;
  }
  const all = [...stdout.matchAll(new RegExp(` ${esc(label)}\\([ct]\\) (\\d+)/(\\d+)/(\\d+)`, "g"))];
  const m = all[all.length - 1];
  return m ? [Number(m[2]), Number(m[3])] : null;
}

buildRust();
const common = [
  ...["unnamed_vector_0x523f30.cpp", "matrix.cpp", "unnamed_quaternion_0x5225b0.cpp", "unnamed_floatmath_0x542500.cpp"]
    .map((u) => compile(join(src, "vsdk", u), join(out, u.replace(/\.cpp$/, ".o")), base)),
  ...[join(src, "modern", "rust_lights.cpp"), join(rustDir, "difftest.cpp")].map((u) => compile(u, objName(u), testFlags))];
const unitObjs = {};
for (const u of Object.keys(UNITS)) unitObjs[u] = compile(unitPath(u), join(out, `${UNITS[u]}.o`), unitFlags);

if (args.includes("--mutate")) {
  const which = opt("--mutate", "all");
  const rounds = opt("--rounds", "300");
  let caught = 0, total = 0;
  MUTANTS.forEach(([u, name, label, find, repl], i) => {
    if (which !== "all" && which !== name) return;
    // What the glue does not compare: the trace-only render, and light_delete of a type 1 or 4 light (it unlocks a bitmap).
    if (check && (label === "character_instance::render" || find === "l->type == 4)")) return;
    total++;
    const stem = join(out, "mutants", `m${i}${tag}`);
    writeFileSync(`${stem}.cpp`, mutate(readFileSync(unitPath(u), "latin1"), name, find, repl), "latin1");
    const obj = compile(`${stem}.cpp`, `${stem}.o`, unitFlags);
    link([...common, ...Object.keys(UNITS).map((k) => (k === u ? obj : unitObjs[k]))], `${stem}.exe`);
    const r = run(`${stem}.exe`, rounds, 1, true);
    const m = row(r.stdout || "", label);
    const ok = m && m[1] > 0;
    if (ok) caught++;
    console.log(`${ok ? "caught" : "MISSED"}  ${name.padEnd(34)} ${m ? `${m[0]} cases, ${m[1]} differences` : `no row; exit ${r.status}`}  (${repl})`);
  });
  console.log(`mutants: ${caught} of ${total} caught`);
  process.exit(caught === total ? 0 : 1);
}
const exe = join(out, `rust-lights-difftest${tag}.exe`);
link([...common, ...Object.values(unitObjs)], exe);
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);
const t0 = Date.now();
const r = run(exe, opt("--rounds", "2000"), opt("--seed", "1"), false);
console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
if (check) process.exit(/ 0 differences in /.test(r.stdout || "") && !/differs \(/.test(r.stdout || "") ? r.status ?? 1 : 1);
process.exit(r.status ?? 1);
