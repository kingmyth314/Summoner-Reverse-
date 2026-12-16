// The vfx module's differential test (Rust port round 5, 2026-12-15; src/rust/notes/vfx.md): builds the Rust module
// src/rust/pathfinding/src/vfx.rs on its own (rustc, a no_std staticlib, crate root src/rust/pathfinding/src/vfx/difftest_root.rs),
// the three units vsdk/unnamed_vfx_0x536950.cpp, unnamed_vfx_emitter_0x55ff00.cpp and unnamed_vfx_mesh_0x562a30.cpp with
// RUST_VFX (their bodies the cpp_* reference functions), the glue in check mode (modern/rust_vfx.cpp, RUST_VFX_CHECK),
// the real units the shims reach (vector, matrix, quaternion, floatmath, the key channels, materials and cameras, dummies,
// bit arrays, Perlin noise, anim_track, the attached lights) and src/rust/pathfinding/src/vfx/difftest.cpp
// (stand-ins for the renderer, bitmaps, lights, console and character bones, all logging), with the 64-bit player
// build's clang flags, and runs the comparison. No game files.
//
//   node tools/rust-vfx-difftest.mjs [--rounds N (200)] [--seed S (1)] [--no-run]
//   node tools/rust-vfx-difftest.mjs --mutate all|NAME [--rounds N (60)]
// --mutate: per function, a copy of its unit with one deliberate one-line change in that function goes to
// build/rust-vfx-difftest/mutants/ (never into the source tree); the test runs on it, and the function's row must
// show differences. Exit code 0 only if every mutant was caught.
//
// Needs CLANG_DIR (llvm-mingw) and rustc (rustup, target x86_64-pc-windows-gnullvm). Output: build/rust-vfx-difftest.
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

const out = join(repo, "build", "rust-vfx-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = {
  vfx: join(src, "vsdk", "unnamed_vfx_0x536950.cpp"),
  emitter: join(src, "vsdk", "unnamed_vfx_emitter_0x55ff00.cpp"),
  mesh: join(src, "vsdk", "unnamed_vfx_mesh_0x562a30.cpp"),
};

const lib = join(out, "libvfx.a");
function buildRust() {
  const root = join(repo, "src", "rust", "pathfinding", "src", "vfx", "difftest_root.rs");
  const r = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "vfx_dt",
    "--target", RUST_TARGET, "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (r.status) { console.error(`rustc failed\n${r.stdout}${r.stderr}`); process.exit(1); }
}

// The float-relevant flags must be the 64-bit build's (tools/link-build.mjs, clangFlags for x64).
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_VFX",
    "RUST_VFX_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const fixedUnits = [join(src, "modern", "rust_vfx.cpp"), join(src, "vsdk", "matrix.cpp"),
  join(src, "vsdk", "unnamed_vector_0x523f30.cpp"), join(src, "vsdk", "unnamed_quaternion_0x5225b0.cpp"),
  join(src, "vsdk", "unnamed_floatmath_0x542500.cpp"), join(src, "vsdk", "unnamed_vfx_channel_0x55b440.cpp"),
  join(src, "vsdk", "unnamed_vfx_material_0x564d70.cpp"), join(src, "vsdk", "unnamed_vfx_dummy_0x55fc70.cpp"),
  join(src, "vsdk", "unnamed_bitarray_0x55bd80.cpp"), join(src, "vsdk", "unnamed_perlin_0x546d00.cpp"),
  join(src, "vsdk", "unnamed_anim_track_0x550660.cpp"),
  join(src, "vsdk", "unnamed_attached_lights_0x51fb10.cpp"),
  join(repo, "src", "rust", "pathfinding", "src", "vfx", "difftest.cpp")];
function compile(u, obj) {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
}
const objName = (u) => join(out, u.replace(/^.*[\\/]/, "").replace(/\.cpp$/, ".o"));
function link(objs, exe) {
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-Wl,--error-limit=0", "-o", exe, ...objs, lib], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
}
function run(exe, rounds, seed, quiet) {
  const r = spawnSync(exe, [String(rounds), String(seed)], { encoding: "latin1", maxBuffer: 1 << 26, timeout: 600000 });
  if (!quiet) process.stdout.write((r.stdout || "") + (r.stderr || ""));
  return r;
}

// [unit, function as defined (member name or free function), text after the definition, replacement, row label].
const MUTANTS = [
  ["vfx", "clear", "num_rec4c = 0;", "num_rec4c = 1;", "vfx_base_clear"],
  ["vfx", "release_nodes", "insts21c = NULL;", ";", "release_nodes"],
  ["vfx", "init_nodes", "id_bits = (id_bits & ~0xb) | 0x24;", "id_bits = (id_bits & ~0xb) | 0x34;", "init_nodes"],
  ["vfx", "relocate_node", "num_emitters = 90;", "num_emitters = 89;", "relocate_node"],
  ["vfx", "load_bitmaps", "materials[i].load_bitmaps(flag);", "materials[i].load_bitmaps(flag + 1);", "load_bitmaps"],
  ["vfx", "init_vis_flags", "descs21c[i].vis_flags |= 0x80;", "descs21c[i].vis_flags |= 0x40;", "init_vis_flags"],
  ["vfx", "process", "id_bits |= 0x10;", "id_bits |= 0x18;", "process"],
  ["vfx", "stop", "em->flags |= 1;", "em->flags |= 3;", "stop"],
  ["vfx", "is_stopped", "return id_bits & 1;", "return id_bits & 3;", "is_stopped"],
  ["vfx", "set_stopped", "(stopped & 1)", "(stopped & 1) | 2", "set_stopped"],
  ["vfx", "decode_tag", "*sub = index;", "*sub = index + 1;", "decode_tag"],
  ["vfx", "get_node_name", "return base->dummies[list].parent;", "return base->dummies[list].name;", "get_node_name"],
  ["vfx", "get_tag_name", "return base->dummies[list].name;", "return base->dummies[list].parent;", "get_tag_name"],
  ["vfx", "bind_node", "v->flags |= 4;", "v->flags |= 5;", "bind_node"],
  ["vfx", "node_can_bind", "return base->dummies[list].can_bind;", "return !base->dummies[list].can_bind;", "node_can_bind"],
  ["vfx", "reset_flags", "time = 0.0f;", "time = 1.0f;", "reset_flags"],
  ["vfx", "get_node_transform", "*pos = d->v08;", "*pos = d->v08 * 2.0f;", "get_node_transform"],
  ["vfx", "get_node_world_transform", "v->flags |= 2;", "v->flags |= 3;", "get_node_world_transform"],
  ["vfx", "find_tag", "return i;", "return i + 1;", "find_tag"],
  ["vfx", "get_tag_transform", "v->flags |= 8;", "v->flags |= 9;", "get_tag_transform"],
  ["vfx", "render_node", "m->alpha = render_alpha;", "m->alpha = render_alpha + 1;", "render_node"],
  ["vfx", "get_num_tags", "return num_lights +", "return 1 + num_lights +", "get_num_tags"],
  ["vfx", "page_in_particle_bitmaps", "gr_page_in(materials[i].layers[j].bitmap, 0);", "gr_page_in(materials[i].layers[j].bitmap, 1);", "page_in_particle_bitmaps"],
  ["vfx", "vfx_get_camera", "*rot = vfx_camera_orient;", "*rot = vfx_camera_orient; rot->x += 1.0f;", "vfx_get_camera"],
  ["vfx", "vfx_instance__setup_render_state", "vfx_render_flag = (flags >> 6) & 1;", "vfx_render_flag = (flags >> 5) & 1;", "setup_render_state"],
  ["vfx", "vfx_render_state_reset", "vfx_render_flag = 0;", "vfx_render_flag = 1;", "render_state_reset"],
  ["vfx", "get_time_left", "+ length;", "+ length * 2.0f;", "get_time_left"],
  ["emitter", "spawn", "spawn_accum -= n;", "spawn_accum -= n - 1;", "emitter_spawn"],
  ["emitter", "init_particle", "num_live++;", "num_live += 2;", "emitter_init_particle"],
  ["emitter", "apply_forces", "acc.y -= 9.8f;", "acc.y -= 9.7f;", "emitter_apply_forces"],
  ["emitter", "move_particles", "total = (last - first) * (1.0f / 15.0f);", "total = (last - first) * (1.0f / 14.0f);", "emitter_move_particles"],
  ["emitter", "relocate", "ch_d0.relocate(base);", ";", "emitter_desc_relocate"],
  ["emitter", "init", "spawn_accum = 0.0f;", "spawn_accum = 0.5f;", "emitter_init"],
  ["emitter", "get_transform", "w0 = 255 - w1;", "w0 = 256 - w1;", "emitter_get_transform"],
  ["emitter", "update", "num_live = 0;", "num_live = 1;", "emitter_update"],
  ["emitter", "render", "a = (ubyte)(int)alpha;", "a = (ubyte)(int)alpha + 1;", "emitter_render"],
  ["mesh", "cmd_dump_mesh_frames", "Dump_mesh_frames ^= 1;", "Dump_mesh_frames = 1;", "cmd_dump_mesh_frames"],
  ["mesh", "init", "glow = 0;", "glow = 1;", "mesh_init"],
  ["mesh", "stub_ret10", "{", "{ glow ^= 1;", "mesh_stub_ret10"],
  ["mesh", "render", "gr_bitmap_3d(&p, 0.0f, desc->glow_radius, gr_mode_particle_additive);", "gr_bitmap_3d(&p, 1.0f, desc->glow_radius, gr_mode_particle_additive);", "mesh_render"],
  ["mesh", "render_billboards", "gr_line_quad_3d(&p0, &p1, width, gr_mode_particle_additive);", "gr_line_quad_3d(&p1, &p0, width, gr_mode_particle_additive);", "mesh_render_billboards"],
  ["mesh", "update_frame", "v80 = desc->line_axis;", "v80 = desc->line_axis * 2.0f;", "mesh_update_frame"],
  ["mesh", "relocate", "glow_bm = 0;", "glow_bm = 1;", "mesh_desc_relocate"],
  ["mesh", "load_bitmap", "glow_bm = bm_load(glow_name, -1, -1);", "glow_bm = bm_load(glow_name, -1, 0);", "mesh_desc_load_bitmap"],
  ["mesh", "render_mesh", "gr_poly_uv(eu[0], ev[0]);", "gr_poly_uv(ev[0], eu[0]);", "mesh_render_mesh"],
];

function mutate(text, name, find, repl) {
  const L = text.split("\n");
  const member = new RegExp(`^\\S.*\\b(vfx_base|vfx_instance|fx_recb0|vfx_emitter_desc|fx_rec98|vfx_node_desc)::${name}\\(`),
    free = new RegExp(`^\\S.*\\b${name}\\(`);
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
  const base = Object.fromEntries(Object.entries(units).map(([k, u]) => [k, compile(u, objName(u))]));
  let caught = 0, total = 0;
  MUTANTS.forEach(([unit, name, find, repl, label], idx) => {
    if (which !== "all" && which !== name && which !== label) return;
    total++;
    const file = join(dir, `${unit}-${idx}-${name}.cpp`);
    writeFileSync(file, mutate(readFileSync(units[unit], "latin1"), name, find, repl), "latin1");
    const obj = compile(file, join(dir, `${unit}-${idx}.o`));
    const exe = join(dir, `mutant-${idx}.exe`);
    link([...Object.keys(units).map((k) => (k === unit ? obj : base[k])), ...fixed], exe);
    const r = run(exe, rounds, 1, true);
    const m = rowRe(label).exec((r.stdout || "") + (r.stderr || ""));
    const d = m ? Number(m[2]) : -1, n = m ? Number(m[1]) : -1;
    const ok = d > 0;
    if (ok) caught++;
    console.log(`${ok ? "caught" : "MISSED"}  ${label.padEnd(28)} ${n} cases, ${d} differences${m ? "" : " (no row; exit " + r.status + ")"}`);
  });
  console.log(`mutants: ${caught} of ${total} caught`);
  process.exit(caught === total ? 0 : 1);
}
const exe = join(out, "rust-vfx-difftest.exe");
link([...Object.values(units).map((u) => compile(u, objName(u))), ...fixed], exe);
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);
const t0 = Date.now();
const r = run(exe, opt("--rounds", "200"), opt("--seed", "1"), false);
console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
process.exit(r.status ?? 1);
