// The character_instance module's differential test (Rust port round 3, 2026-12-14; src/rust/notes/character_instance.md):
// builds the Rust module src/rust/pathfinding/src/character_instance.rs on its own (rustc, a no_std staticlib, crate root
// src/rust/pathfinding/src/character_instance/difftest_root.rs), the unit vsdk/character_instance.cpp with
// RUST_CHARACTER_INSTANCE (its bodies the cpp_* reference members), the glue in check mode
// (modern/rust_character_instance.cpp, RUST_CHARACTER_INSTANCE_CHECK), the units the shims reach (matrix, vector,
// quaternion, floatmath, anim_track) and src/rust/pathfinding/src/character_instance/difftest.cpp, with the 64-bit
// player build's clang flags, and runs the comparison. No game files.
//
//   node tools/rust-character_instance-difftest.mjs [--rounds N (3000)] [--seed S (1)] [--no-run] [--cpp-unit FILE]
//   node tools/rust-character_instance-difftest.mjs --mutate all|NAME [--rounds N (60)]
// --cpp-unit FILE: compile FILE instead of vsdk/character_instance.cpp (the mutants use it).
// --mutate: per function, a copy of the unit with one deliberate one-line change in that function goes to
// build/rust-character_instance-difftest/mutants/ (never into the source tree); the test runs on it, and the function's
// row must show differences. Exit code 0 only if every mutant was caught.
//
// Needs CLANG_DIR (llvm-mingw) and rustc (rustup, target x86_64-pc-windows-gnullvm). Output:
// build/rust-character_instance-difftest. Exit code: the test's (0 = no difference).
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

const out = join(repo, "build", "rust-character_instance-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "vsdk", "character_instance.cpp");

const lib = join(out, "libcharacter_instance.a");
function buildRust() {
  const root = join(repo, "src", "rust", "pathfinding", "src", "character_instance", "difftest_root.rs");
  const r = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "character_instance_dt",
    "--target", RUST_TARGET, "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (r.status) { console.error(`rustc failed\n${r.stdout}${r.stderr}`); process.exit(1); }
}

// The float-relevant flags must be the 64-bit build's (tools/link-build.mjs, clangFlags for x64).
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_CHARACTER_INSTANCE",
    "RUST_CHARACTER_INSTANCE_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const fixedUnits = [join(src, "modern", "rust_character_instance.cpp"), join(src, "vsdk", "matrix.cpp"),
  join(src, "vsdk", "unnamed_vector_0x523f30.cpp"), join(src, "vsdk", "unnamed_quaternion_0x5225b0.cpp"),
  join(src, "vsdk", "unnamed_floatmath_0x542500.cpp"), join(src, "vsdk", "unnamed_anim_track_0x550660.cpp"),
  join(repo, "src", "rust", "pathfinding", "src", "character_instance", "difftest.cpp")];
function compile(u, obj) {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
}
const fixedObjs = () => fixedUnits.map((u) => compile(u, join(out, u.replace(/^.*[\\/]/, "").replace(/\.cpp$/, ".o"))));
function link(unitObj, objs, exe) {
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, unitObj, ...objs, lib], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
}
function run(exe, rounds, seed, quiet) {
  // A watchdog: a mutant whose C++ state runs away (a slerp parameter of 1e30) could loop.
  const r = spawnSync(exe, [String(rounds), String(seed)], { encoding: "latin1", maxBuffer: 1 << 26, timeout: 180000 });
  if (!quiet) process.stdout.write(r.stdout + r.stderr);
  return r;
}

// [function as defined in the unit (member name or free function), the row label, text after the definition, replacement].
const MUTANTS = [
  ["free_buffers", "free_buffers", "if (weights) {", "if (weights && false) {"],
  ["alloc_buffers", "alloc_buffers", "times[i] = ch->skeletons[i]->start;", "times[i] = ch->skeletons[i]->start + 1;"],
  ["reset_anims", "reset_anims", "t[i] = ch->skeletons[i]->start;", "t[i] = ch->skeletons[i]->start + 1;"],
  ["rewind_anim", "rewind_anim", "weights[anim] = 0.0f;", "weights[anim] = 0.5f;"],
  ["blend_bone_keys", "blend_bone_keys", "p2 = positions[0] * weights[0] + positions[1] * weights[1];", "p2 = positions[0] * weights[0] - positions[1] * weights[1];"],
  ["build_bone_matrices", "build_bone_matrices", "float inv = 1.0f / total;", "float inv = 0.9f / total;"],
  ["skeleton_get_bone_blend_weight", "skeleton_get_bone_blend_weight", "w = 10;", "w = 9;"],
  ["advance_anim_time", "advance_anim_time", "times[anim] += (int)(dt * scale);", "times[anim] += (int)(dt * scale) + 1;"],
  ["increment_tick", "increment_tick", "lengths[i] = 4800;", "lengths[i] = 4801;"],
  ["get_active_anims", "get_active_anims", "if (n == CI_MAX_ACTIVE)", "if (n == 3)"],
  ["setup_matrices", "setup_matrices", "int count = get_active_anims(this, anims);", "int count = get_active_anims(this, anims) > 0 ? 1 : 0;"],
  ["setup_matrices_b", "setup_matrices_b", "if (culled)", "if (!culled)"],
  ["ca_noop_1arg", "ca_noop_1arg", "{", "{ tint_r ^= 1;"],
  ["ca_noop_2arg", "ca_noop_2arg", "{", "{ tint_g ^= 1;"],
  ["process", "process", "lod = new_lod;", "lod = new_lod + 1;"],
  ["get_root_velocity", "get_root_velocity", "root_velocity *= 1.0f / total;", "root_velocity *= 0.5f / total;"],
  ["get_motion_delta", "get_motion_delta", "root_offset = -motion_prev;", "root_offset = motion_prev;"],
  ["get_root_offset", "get_root_offset", "return root_offset;", "return -root_offset;"],
  ["sum_root_velocity", "sum_root_velocity", "root_velocity += v * weights[i];", "root_velocity += v;"],
  ["take_turn_delta", "take_turn_delta", "quaternion q(0.0f, 0.0f, 0.0f, d);", "quaternion q(0.0f, 0.0f, 1.0f, d);"],
  ["get_tag_pos", "get_tag_pos", "*value = character->mesh->skin->bones[bone].tag_value;", "*value = character->mesh->skin->bones[bone].tag_value + 1;"],
  ["get_bounding_sphere", "get_bounding_sphere", "*radius = character->mesh->vim->radius;", "*radius = character->mesh->vim->radius * 2;"],
  ["get_bone_bind_inverse", "get_bone_bind_inverse", "*out_pos = character->mesh->skin->bones[bone].base_pos;", "*out_pos = character->mesh->skin->bones[bone].tag_offset;"],
  ["ca_system_init_stub", "ca_system_init_stub", "{", "{ High_lod = !High_lod;"],
  ["ca_system_close_stub", "ca_system_close_stub", "{", "{ ci_root_to_position = !ci_root_to_position;"],
  ["set_state_weight", "set_state_weight", "state_anim = anim;", "state_anim = anim + 1;"],
  ["start_anim", "start_anim", "speeds[i].scale = speed;", "speeds[i].scale = speed * 2;"],
  ["set_anim_speed", "set_anim_speed", "speeds[i].scale = scale;", "speeds[i].scale = scale * 2;"],
  ["get_set_time", "get_set_time", "*value = phase;", "*value = phase + 1;"],
  ["get_anim_time_left", "get_anim_time_left", "int left = s->end - times[anim];", "int left = s->end - times[anim] + 1;"],
  ["get_anim_elapsed", "get_anim_elapsed", "return secs * 30.0f;", "return secs * 31.0f;"],
  ["get_anim_length", "get_anim_length", "int len = s->end - s->start;", "int len = s->end - s->start + 1;"],
  ["clear_state_anims", "clear_state_anims", "state_anim = -1;", "state_anim = -2;"],
  ["clear_action_anims", "clear_action_anims", "held_anim = -1;", "held_anim = -2;"],
  ["stop_anim", "stop_anim", "weights[anim] = 0.0f;", "weights[anim] = 0.25f;"],
  ["get_anim_root_velocity", "get_anim_root_velocity", "*out = character->skeletons[anim]->get_root_velocity();", "*out = character->skeletons[anim]->get_root_velocity() * 2.0f;"],
  ["get_anim_root_speed", "get_anim_root_speed", "return character->skeletons[anim]->get_root_velocity().len();", "return character->skeletons[anim]->get_root_velocity().len() + 1.0f;"],
  ["anim_trigger_hit", "anim_trigger_hit", "trigger_hit[i] = false;", "trigger_hit[i] = true;"],
  ["page_in_textures", "page_in_textures", "gr_page_in(character->mesh->vim->textures[i], 0);", "gr_page_in(character->mesh->vim->textures[i], 1);"],
  ["ca_stub_ret30_51b380", "ca_stub_ret30_51b380", "{", "{ tint_b ^= 1;"],
  ["set_pos", "set_pos", "pos = *v;", "pos = -*v;"],
  ["compute_bone_matrix", "compute_bone_matrix", "int count = get_active_anims(this, anims);", "int count = get_active_anims(this, anims) > 0 ? 1 : 0;"],
  ["get_bone_world_transform", "get_bone_world_transform", "*out_pos += *inst_pos;", "*out_pos -= *inst_pos;"],
  ["get_bone_transform", "get_bone_transform", "m.get_position(out_pos);", "m.get_position(out_pos); out_pos->x += 1.0f;"],
  ["report_memory", "report_memory", "int total = bone_size + time_size + pct_size;", "int total = bone_size + time_size;"],
  ["ca_system_init", "ca_system_init", "ca_init(arg);", "ca_init(arg + 1);"],
  ["ca_system_close", "ca_system_close", "ca_close_globals_544a40();", "ca_close_globals_544a40(); ca_close();"],
  ["set_tint", "set_tint", "tint_g = g;", "tint_g = r;"],
  ["imax", "imax", "return a > b ? a : b;", "return a < b ? a : b;"],
];

function mutate(text, name, find, repl) {
  const L = text.split("\n");
  const member = new RegExp(`^\\S.*\\bcharacter_instance::${name}\\(`), free = new RegExp(`^\\S.*\\b${name}\\(`);
  let def = L.findIndex((l) => member.test(l) && !l.trim().endsWith(";"));
  if (def < 0) def = L.findIndex((l) => free.test(l) && !l.trim().endsWith(";") && !l.startsWith("#"));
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
  const rounds = opt("--rounds", "60");
  const text = readFileSync(unitPath, "latin1");
  const dir = join(out, "mutants");
  mkdirSync(dir, { recursive: true });
  let caught = 0, total = 0;
  for (const [name, label, find, repl] of MUTANTS) {
    if (which !== "all" && which !== name) continue;
    total++;
    const file = join(dir, `character_instance-${name}.cpp`);
    writeFileSync(file, mutate(text, name, find, repl), "latin1");
    const obj = compile(file, join(dir, `character_instance-${name}.o`));
    const exe = join(dir, `mutant-${name}.exe`);
    link(obj, objs, exe);
    const r = run(exe, rounds, 1, true);
    const m = rowRe(label).exec(r.stdout || "");
    const d = m ? Number(m[2]) : -1, n = m ? Number(m[1]) : -1;
    const ok = d > 0;
    if (ok) caught++;
    console.log(`${ok ? "caught" : "MISSED"}  ${name.padEnd(32)} ${n} cases, ${d} differences${m ? "" : " (no row; exit " + r.status + ")"}`);
  }
  console.log(`mutants: ${caught} of ${total} caught`);
  process.exit(caught === total ? 0 : 1);
}
const unitObj = compile(opt("--cpp-unit") ? resolve(opt("--cpp-unit")) : unitPath, join(out, "character_instance.o"));
const exe = join(out, "rust-character_instance-difftest.exe");
link(unitObj, objs, exe);
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);
const t0 = Date.now();
const r = run(exe, opt("--rounds", "3000"), opt("--seed", "1"), false);
console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
process.exit(r.status ?? 1);
