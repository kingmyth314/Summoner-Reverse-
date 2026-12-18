// The vfx_lines module's differential test (Rust port round 10, 2026-12-18; src/rust/notes/vfx_lines.md): builds the Rust
// module src/rust/pathfinding/src/vfx_lines.rs on its own (rustc, a no_std staticlib, crate root
// src/rust/pathfinding/src/vfx_lines/difftest_root.rs), the four units with RUST_VFX_LINES (their bodies the C++
// references), the glue in check mode with every call compared, the real vector, matrix, quaternion, floatmath, clip and
// polygon-buffer units, and src/rust/pathfinding/src/vfx_lines/difftest.cpp (stand-ins for the projection, the back end,
// bitmaps, bones and the console), with the 64-bit player build's clang flags, and runs the comparison. No game files.
//
//   node tools/rust-vfx_lines-difftest.mjs [--rounds N (2000)] [--seed S (1)] [--no-run]
//   node tools/rust-vfx_lines-difftest.mjs --mutate all|NAME [--rounds N (400)]
// --mutate: per function, a copy of its unit with one deliberate change in that function goes to
// build/rust-vfx_lines-difftest/mutants/ (never into the source tree); the function's row must show differences. Exit
// code 0 only if every mutant was caught.
//
// Needs CLANG_DIR (llvm-mingw) and rustc (rustup, target x86_64-pc-windows-gnullvm). Output: build/rust-vfx_lines-difftest.
// Exit code: the test's (0 = no difference, and every function had a case).
import { mkdirSync, existsSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname, basename } from "node:path";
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

const out = join(repo, "build", "rust-vfx_lines-difftest"), mut = join(out, "mutants");
mkdirSync(mut, { recursive: true });
const src = join(repo, "src", "decomp"), rs = join(repo, "src", "rust", "pathfinding", "src", "vfx_lines");
const units = {
  channel: join(src, "vsdk", "unnamed_vfx_channel_0x55b440.cpp"),
  dummy: join(src, "vsdk", "unnamed_vfx_dummy_0x55fc70.cpp"),
  material: join(src, "vsdk", "unnamed_vfx_material_0x564d70.cpp"),
  line: join(src, "vsdk", "unnamed_gr_line_0x53e520.cpp"),
};
const others = [join(src, "modern", "rust_vfx_lines.cpp"), join(rs, "difftest.cpp"),
  ...["matrix", "unnamed_vector_0x523f30", "unnamed_quaternion_0x5225b0", "unnamed_floatmath_0x542500", "unnamed_clip_0x5590b0",
    "unnamed_gr_poly_0x5450c0"].map((u) => join(src, "vsdk", `${u}.cpp`))];

const lib = join(out, "libvfx_lines.a");
{
  const r = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "vfx_lines_dt", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(rs, "difftest_root.rs")], { encoding: "latin1" });
  if (r.status) { console.error(`rustc failed\n${r.stdout}${r.stderr}`); process.exit(1); }
}

// The float-relevant flags must be the 64-bit build's (tools/link-build.mjs, clangFlags for x64).
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_VFX_LINES",
    "RUST_VFX_LINES_CHECK", "VFX_LINES_COMPARE_ALL"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
function compile(u, obj) {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
}
const objName = (u) => join(out, basename(u).replace(/\.cpp$/, ".o"));
function link(objs, exe) {
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-Wl,--error-limit=0", "-o", exe, ...objs, lib], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
}
const run = (exe, rounds, seed) =>
  spawnSync(exe, [String(rounds), String(seed)], { encoding: "latin1", maxBuffer: 1 << 26, timeout: 600000 });

// [unit, the window's address, text inside that window, replacement, row].
const MUTANTS = [
  ["channel", "0x55b440", "_bit31 = 0;", "_bit31 = 1;", "force_clear"],
  ["channel", "0x55b460", "time = (float)(n - 1);", "time = (float)n;", "force_update"],
  ["channel", "0x55b730", "f->get_channel94(f0) * inv", "f->get_channel94(f0) * frac", "force_get_transform"],
  ["channel", "0x55b960", "ch88.relocate(base);", ";", "force_relocate"],
  ["channel", "0x55b9c0", "pos.eval(frame)", "pos.eval(frame + 1)", "node_get_pos"],
  ["channel", "0x55b9e0", "fixed8_to_float(y.eval(frame))", "fixed8_to_float(x.eval(frame))", "vec_eval"],
  ["channel", "0x55ba30", "orient.eval(frame)", "orient.eval(frame + 1)", "node_get_orient"],
  ["channel", "0x55ba50", "w.eval(frame)", "z.eval(frame)", "quat_eval"],
  ["channel", "0x55baa0", "2000.0f", "2001.0f", "get_channel64"],
  ["channel", "0x55bad0", "ch70.eval", "ch7c.eval", "get_channel70"],
  ["channel", "0x55baf0", "ch7c.eval", "ch88.eval", "get_channel7c"],
  ["channel", "0x55bb10", "ch88.eval", "ch94.eval", "get_channel88"],
  ["channel", "0x55bb30", "ch94.eval", "ch88.eval", "get_channel94"],
  ["channel", "0x55bb50", "y.relocate(base);", ";", "vec_relocate"],
  ["channel", "0x55bb80", "w.relocate(base);", ";", "quat_relocate"],
  ["channel", "0x55bbd0", "reloc_ptr(&link, header_base);", "reloc_ptr(&link, base);", "header_relocate"],
  ["channel", "0x55bc00", "f < frame + n", "f <= frame + n", "channel_eval"],
  ["dummy", "0x55fc70", "hidden = 0;", ";", "dummy_reset"],
  ["dummy", "0x55fc90", "v08 = world.transform(v08);", ";", "dummy_update"],
  ["dummy", "0x55fed0", "orient.relocate(base);", ";", "dummy_relocate"],
  ["material", "0x564d90", "fps * VFX_INV_15", "(float)fps * (1.0f / 15.0f)", "frame_bitmap"],   // the fault D27610 fixed
  ["material", "0x564e40", "f += n;", "f += n - 1;", "frame_bitmap_frac"],
  ["material", "0x564ff0", "case 1:", "case 3:", "curve34"],
  ["material", "0x5650e0", "VFX_EVAL_CURVE(num44, curve44)", "VFX_EVAL_CURVE(num44 - 1, curve44)", "curve44"],
  ["material", "0x5651b0", "VFX_EVAL_CURVE(num48, curve48)", "VFX_EVAL_CURVE(num48 + 1, curve48)", "curve48"],
  ["material", "0x565280", "ptr_relocate(&curve48, base);", "ptr_relocate(&curve48, header_base);", "material_relocate"],
  ["material", "0x5652e0", "name[0] != '$'", "name[0] != '#'", "material_load_bitmaps"],
  ["material", "0x565360", "bitmap = 0;", ";", "tex_relocate"],
  ["material", "0x565380", "bitmap = bm_load(name, -1, -1);", "bitmap = bm_load(name, -1, 0);", "tex_load_bitmap"],
  ["material", "0x565400", "i < count;", "i < count - 1;", "tag_relocate"],
  ["material", "0x565470", "next >= end_frame", "next > end_frame", "camera_get_transform"],
  ["material", "0x5655c0", "pos.relocate(base);", ";", "camera_relocate"],
  ["line", "0x53e520", "if (v0->codes | v1->codes) {", "if (v0->codes & v1->codes) {", "line_3d"],
  ["line", "0x53e610", "gr_rotate_vertex(&p1, b);", "gr_rotate_vertex(&p1, a);", "line_3d_world"],
  ["line", "0x53e6a0", "Use_buffered_alpha_polys ^= 1;", "Use_buffered_alpha_polys = 1;", "cmd_buffered"],
  ["line", "0x53e760", "= on;", "= !on;", "set_buffered"],
  ["line", "0x53e770", "verts[i]->z > z", "verts[i]->z < z", "poly"],
  ["line", "0x53e9d0", "if (n == 0 || codes[1]) {", "if (n == 0) {", "clip_and_project"],
  ["line", "0x53eae0", "width = size * bw / (bh * 1.0f);", "width = size * bh / (bw * 1.0f);", "bitmap_3d_projected"],
  ["line", "0x53edd0", "off = gr_scale_by_far_clip(width);", "off = gr_scale_by_far_clip(height);", "oriented_quad"],
  ["line", "0x53f3b0", "angle, size, mode);", "angle, size * 1.001f, mode);", "bitmap_3d"],
  ["line", "0x53f410", "angle, width, height, mode);", "angle, height, width, mode);", "bitmap_3d_oriented"],
  ["line", "0x53f470", "gr_poly_uv(1.0f, 1.0f);", "gr_poly_uv(1.0f, 0.0f);", "line_quad_3d"],
];
function mutate(text, addr, find, repl) {
  const a = text.indexOf(`\n// ${addr} `), b = text.indexOf("\n#undef ", a);
  const body = text.indexOf("\n{", a), k = text.indexOf(find, body);
  if (a < 0 || b < 0 || k < 0 || k > b) throw new Error(`mutant text not found at ${addr}: ${find}`);
  return text.slice(0, k) + repl + text.slice(k + find.length);
}

const fixed = others.map((u) => compile(u, objName(u)));
const base = Object.fromEntries(Object.entries(units).map(([k, u]) => [k, compile(u, objName(u))]));
if (args.includes("--mutate")) {
  const which = opt("--mutate", "all"), rounds = opt("--rounds", "400");
  let caught = 0, total = 0;
  MUTANTS.forEach(([unit, addr, find, repl, row], idx) => {
    if (which !== "all" && which !== row) return;
    total++;
    const file = join(mut, `${idx}-${row}.cpp`), exe = join(mut, `${idx}-${row}.exe`);
    writeFileSync(file, mutate(readFileSync(units[unit], "latin1"), addr, find, repl), "latin1");
    const obj = compile(file, join(mut, `${idx}-${row}.o`));
    link([...Object.keys(units).map((k) => (k === unit ? obj : base[k])), ...fixed], exe);
    const r = run(exe, rounds, 1);
    const m = new RegExp(`^${row}\\s+(\\d+) cases\\s+(\\d+) differences`, "m").exec(r.stdout || "");
    const ok = m && Number(m[2]) > 0;
    if (ok) caught++;
    console.log(`${ok ? "caught" : "MISSED"}  ${row.padEnd(24)} ${m ? `${m[1]} cases, ${m[2]} differences` : `no row; exit ${r.status}`}`);
  });
  console.log(`mutants: ${caught} of ${total} caught`);
  process.exit(caught === total ? 0 : 1);
}
const exe = join(out, "rust-vfx_lines-difftest.exe");
link([...Object.values(base), ...fixed], exe);
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);
const r = run(exe, opt("--rounds", "2000"), opt("--seed", "1"));
process.stdout.write((r.stdout || "") + (r.stderr || ""));
process.exit(r.status ?? 1);
