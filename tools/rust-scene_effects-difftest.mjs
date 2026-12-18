// The scene_effects module's differential test (Rust port round 10, 2026-12-18; src/rust/notes/scene_effects.md): builds
// the Rust module src/rust/pathfinding/src/scene_effects.rs on its own (rustc, a no_std staticlib, crate root
// scene_effects/difftest_root.rs), the six units (shadows, shadow table, decals, projectors, lamp glows, snow) with
// RUST_SCENE_EFFECTS (their bodies the cpp_* reference functions), the glue in check mode (modern/rust_scene_effects.cpp),
// the real vector, matrix, quaternion, floatmath and polygon-clip units and scene_effects/difftest.cpp (stand-ins for the
// renderer, lights, files, characters, all logging), with the 64-bit player build's clang flags, and runs the comparison.
// No game files.
//
//   node tools/rust-scene_effects-difftest.mjs [--rounds N (300)] [--seed S (1)] [--no-run]
//   node tools/rust-scene_effects-difftest.mjs --mutate all|NAME [--rounds N (60)] [--jobs J (3)]
// Odd seeds run with [Fixes] ShadowSizes, even ones without. --mutate: per function, a copy of its unit with one
// deliberate one-line change goes to build/rust-scene_effects-difftest/mutants/ (never into the source tree); the test
// runs on it, and the function's row must show differences. Exit code 0 only if every mutant was caught.
//
// Needs CLANG_DIR (llvm-mingw) and rustc (rustup, target x86_64-pc-windows-gnullvm).
import { mkdirSync, existsSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync, spawn } from "node:child_process";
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

const out = join(repo, "build", "rust-scene_effects-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp"), rs = join(repo, "src", "rust", "pathfinding", "src", "scene_effects");
const game = (n) => join(src, "game", `unnamed_${n}.cpp`), vsdk = (n) => join(src, "vsdk", n);
const units = {
  shadows: game("shadows_0x4a37d0"), table: game("shadow_table_0x487440"), decals: game("decals_0x4bbe80"),
  projectors: game("projectors_0x4c0250"), glow: game("lamp_glow_0x4c0a40"), snow: game("snow_0x4946a0"),
};
const fixedUnits = [join(src, "modern", "rust_scene_effects.cpp"), vsdk("matrix.cpp"), vsdk("unnamed_vector_0x523f30.cpp"),
  vsdk("unnamed_quaternion_0x5225b0.cpp"), vsdk("unnamed_floatmath_0x542500.cpp"), vsdk("unnamed_poly_clip_0x5519c0.cpp"),
  join(rs, "difftest.cpp")];

// The float-relevant flags must be the 64-bit build's (tools/link-build.mjs, clangFlags for x64).
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_SCENE_EFFECTS",
    "RUST_SCENE_EFFECTS_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const run = (exe, a, timeout = 900000) => new Promise((res) => {
  const p = spawn(exe, a, { windowsHide: true, timeout });
  let text = "";
  p.stdout.on("data", (d) => (text += d.toString("latin1")));
  p.stderr.on("data", (d) => (text += d.toString("latin1")));
  p.on("error", (e) => res({ status: -1, text: String(e) }));
  p.on("close", (status) => res({ status, text }));
});
async function tool(name, exe, a) {
  const r = await run(exe, a);
  if (r.status) { console.error(`${name} failed\n${r.text}`); process.exit(1); }
}
async function pool(n, jobs) {
  const results = new Array(jobs.length);
  let next = 0;
  await Promise.all(Array.from({ length: Math.min(n, jobs.length) }, async () => { while (next < jobs.length) { const i = next++; results[i] = await jobs[i](); } }));
  return results;
}
const clang = join(CLANG, "clang++.exe");
const compile = async (u, obj) => { await tool(`compile ${u}`, clang, [...flags, "-c", u, "-o", obj]); return obj; };
const objName = (u) => join(out, u.replace(/^.*[\\/]/, "").replace(/\.cpp$/, ".o"));
const lib = join(out, "libscene_effects.a");
const link = (objs, exe) => tool("link", clang, ["--target=x86_64-w64-mingw32", "-static", "-Wl,--image-base,0x400000",
  "-Wl,--disable-dynamicbase", "-Wl,--error-limit=0", "-o", exe, ...objs, lib]);

// [unit, function, text after its definition, replacement].
const MUTANTS = [
  ["shadows", "frame_sleep_when_inactive", "timer_wait(10);", "timer_wait(11);"],
  ["shadows", "pf_debug_search_step", "{", "{ obstacle_height_offset += 1.0f;"],
  ["shadows", "obstacles_debug_render", "+ sl->corners[ia].pos;", "+ sl->corners[ib].pos;"],
  ["shadows", "cmd_obstacle_height_offset", "%.3f", "%.2f"],
  ["shadows", "shadow_list_clear", "num_blob_shadows = 0;", "num_blob_shadows = 1;"],
  ["shadows", "shadow_record_add", "h = (near_dist + far_dist) * 0.5f;", "h = (near_dist + far_dist) * 0.50001f;"],
  ["shadows", "shadows_render", "if (m & 1)", "if (!(m & 1))"],
  ["shadows", "shadow_render_on_face", "0, 0, 0, 0xff, 0);", "0, 0, 0, 0xfe, 0);"],
  ["shadows", "shadow_project_face", "-0.07f", "-0.0701f"],
  ["shadows", "shadow_transform_to_lobj", "f = f * f * 2.0f;", "f = f * f * 2.0001f;"],
  ["shadows", "shadow_collect_for_lobj", "n++;", "n += 2;"],
  ["shadows", "lobj_raycast_draw_lists", "*(char *)blocked = 2;", "*(char *)blocked = 3;"],
  ["shadows", "nearly_equal", "dy > -0.001f", "dy > -0.0009f"],
  ["shadows", "to_vector3", "r.y = 0.0f;", "r.y = 1.0f;"],
  ["table", "shadow_get_character_anchor", "pos->y = shadow_anchor_height + pos->y;", "pos->y = shadow_anchor_height + pos->y + 0.001f;"],
  ["table", "shadows_parse_table", "entry.flags |= 1;", "entry.flags |= 2;"],
  ["table", "shadow_draw_character", "c->info->species == 9)", "c->info->species == 3)"],
  ["table", "shadows_draw_characters", "e->dist > 20.0f", "e->dist > 19.0f"],
  ["table", "move_target_set_bitmap", "move_target_bm = bm;", "move_target_bm = bm + 1;"],
  ["table", "move_target_draw_decal", "vector3 v(0.0f, 0.0f, 0.5f);", "vector3 v(0.0f, 0.0f, 0.501f);"],
  ["table", "place_ground_decal", "yaw = -yaw;", ";"],
  ["decals", "decal_build_clip_planes", "if (lu > lv)", "if (lu < lv)"],
  ["decals", "set_frame", "radius, p", "radius * 1.001f, p"],
  ["decals", "set_u_axis", "proj.num_planes - 1", "proj.num_planes"],
  ["decals", "set_v_axis", "v_scale = scale;", "v_scale = scale * 2.0f;"],
  ["decals", "decal_place", "left = 0x7fffffff;", "left = 0;"],
  ["decals", "decal_recycle", "d->in_use = 0;", "d->in_use = 1;"],
  ["decals", "decals_reset", "d->in_use = 0;", "d->in_use = 1;"],
  ["decals", "decals_draw_for_lobj", "* 0.001f;", "* 0.00101f;"],
  ["decals", "decals_collect_for_lobj", "found++;", "found += 2;"],
  ["decals", "decals_recycle_unused", "if (d->lifetime == 0)", "if (d->lifetime != 0)"],
  ["decals", "clear", "_unk0c = 0;", "_unk0c = 1;"],
  ["decals", "read", "_unk10 * 2, 0, 0", "_unk10 * 2 - 1, 0, 0"],
  ["projectors", "projector_collect_lobj_faces", "lobj_face_marks[lobj_face_mark_offsets[lobj_index] + face / 8] |=", "lobj_face_marks[lobj_face_mark_offsets[lobj_index] + face / 8] ^="],
  ["projectors", "clear_planes", "num_planes = 0;", "num_planes = 1;"],
  ["projectors", "set", "num_planes = 0;", "num_planes = 1;"],
  ["projectors", "add_plane", "num_planes < PROJECTOR_MAX_PLANES", "num_planes < PROJECTOR_MAX_PLANES - 1"],
  ["projectors", "to_lobj_space", "pt += lo->pos;", "pt -= lo->pos;"],
  ["projectors", "test_bounds", "inside = 1;", "inside = 0;"],
  ["projectors", "lobj_project_records", "recs[i]->inside = 0;", ";"],
  ["projectors", "lobj_face_marks_init", "& 0x440", "& 0x400"],
  ["projectors", "lobj_face_marks_clear", "sizeof(lobj_face_marks)", "sizeof(lobj_face_marks) / 64"],
  ["glow", "lamp_glow_load", "lamp_glow_count = 0;", ";"],
  ["glow", "lamp_glow_add", "radius * 5.0f", "radius * 5.001f"],
  ["glow", "lamp_glow_forget", "lamp_glow_count = 0;", "lamp_glow_count = 1;"],
  ["glow", "lamp_glow_set", "radius * 5.0f", "radius * 5.001f"],
  ["glow", "lamp_glow_draw", "g->size * g->alpha", "g->size"],
  ["glow", "lamp_glow_fade_out", "frametime * 3.0f", "frametime * 3.001f"],
  ["glow", "lamp_glow_fade_in", ">= 1.0f ? 1.0f", ">= 1.0f ? 0.5f"],
  ["snow", "snow_cell_alloc", "snow_cell_used[b] |= mask;", ";"],
  ["snow", "snow_cell_free", "& ~mask", "| mask"],
  ["snow", "reset", "flakes = NULL;", ";"],
  ["snow", "fill", "t -= 0.375f;", "t -= 0.374f;"],
  ["snow", "fill_count", "t -= step;", ";"],
  ["snow", "update", "return flakes == NULL;", "return flakes != NULL;"],
  ["snow", "snow_start", "snow_offsets[i].y -= 1.5f;", "snow_offsets[i].y -= 1.4f;"],
  ["snow", "snow_stop", "snow_active = false;", ";"],
  ["snow", "snow_update", "if (c->update())", "if (!c->update())"],
  ["snow", "snow_render", "0.07f", "0.071f"],
  ["snow", "cmd_snow", "Snow_enabled ^= 1;", ";"],
  ["snow", "cmd_snow_render", "Snow_render ^= 1;", ";"],
];
const CLASSES = { nearly_equal: "vector2", to_vector3: "vector2", set_frame: "decal_record", set_u_axis: "decal_record", set_v_axis: "decal_record",
  clear: "s3d_geom_block", read: "s3d_geom_block", clear_planes: "projector_record", set: "projector_record", add_plane: "projector_record",
  to_lobj_space: "projector_record", test_bounds: "projector_record", reset: "snow_cell", fill: "snow_cell", fill_count: "snow_cell", update: "snow_cell" };
const label = (name) => (CLASSES[name] ? `${CLASSES[name]}::${name}` : name);
function mutate(text, name, find, repl) {
  const L = text.split("\n");
  const re = new RegExp(`^[a-z][\\w ]*[ *]${label(name)}\\(`);
  const def = L.findIndex((l) => re.test(l) && !/;\s*$/.test(l));
  if (def < 0) throw new Error(`no definition of ${name}`);
  for (let i = def; i < L.length && !(i > def && /^}\r?$/.test(L[i])); i++) {
    const k = L[i].indexOf(find);
    if (k >= 0) { L[i] = L[i].slice(0, k) + repl + L[i].slice(k + find.length); return L.join("\n"); }
  }
  throw new Error(`mutant text not found in ${name}: ${find}`);
}

const t0 = Date.now();
const jobs = Number(opt("--jobs", "3"));
const buildRust = () => tool("rustc", rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "scene_effects_dt", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(rs, "difftest_root.rs")]);
const all = [...Object.values(units), ...fixedUnits];
await pool(jobs, [buildRust, ...all.map((u) => () => compile(u, objName(u)))]);
if (args.includes("--mutate")) {
  const which = opt("--mutate", "all"), rounds = opt("--rounds", "60");
  const dir = join(out, "mutants");
  mkdirSync(dir, { recursive: true });
  const list = MUTANTS.filter(([, name]) => which === "all" || which === name);
  // every mutant's text first, so a stale one stops the run before anything is built
  const files = list.map(([unit, name, find, repl]) => {
    const file = join(dir, `${unit}-${name}.cpp`);
    writeFileSync(file, mutate(readFileSync(units[unit], "latin1"), name, find, repl), "latin1");
    return file;
  });
  const caught = await pool(jobs, list.map(([unit, name], i) => async () => {
    const obj = await compile(files[i], files[i].replace(/\.cpp$/, ".o"));
    const exe = files[i].replace(/\.cpp$/, ".exe");
    await link([...Object.keys(units).map((k) => (k === unit ? obj : objName(units[k]))), ...fixedUnits.map(objName)], exe);
    const r = await run(exe, [rounds, "1"], 300000);
    const m = new RegExp(`^${label(name)}\\s+(\\d+) cases\\s+(\\d+) differences`, "m").exec(r.text);
    const ok = !!m && Number(m[2]) > 0;
    console.log(`${ok ? "caught" : "MISSED"}  ${label(name).padEnd(34)} ${m ? `${m[1]} cases, ${m[2]} differences` : `no row (exit ${r.status})`}`);
    return ok;
  }));
  const n = caught.filter(Boolean).length;
  console.log(`mutants: ${n} of ${list.length} caught (${((Date.now() - t0) / 1000).toFixed(0)} s)`);
  process.exit(n === list.length ? 0 : 1);
}
const exe = join(out, "rust-scene_effects-difftest.exe");
await link(all.map(objName), exe);
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);
const r = await run(exe, [opt("--rounds", "300"), opt("--seed", "1")]);
process.stdout.write(r.text);
console.log(`(exit ${r.status}, ${((Date.now() - t0) / 1000).toFixed(1)} s)`);
process.exit(r.status ?? 1);
