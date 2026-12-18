// The level_load module's differential test (Rust port round 10, 2026-12-18; src/rust/notes/level_load.md): builds the
// Rust module src/rust/pathfinding/src/level_load.rs on its own (rustc, a no_std staticlib, crate root
// level_load/difftest_root.rs), the units game/s3d.cpp, game/unnamed_alt_textures_0x4aac10.cpp and
// game/unnamed_frame_0x4323e0.cpp (the C++ reference), the glue in check mode (modern/rust_level_load.cpp), the allocator
// and the string pool, and level_load/difftest.cpp (stand-ins, made-up level files), with the 64-bit player build's clang
// flags, and runs the comparison. No game files are used.
//
//   node tools/rust-level_load-difftest.mjs [--rounds N (3000)] [--seed S (1)] [--no-run]
//   node tools/rust-level_load-difftest.mjs --mutate all|NAME[,NAME...] [--rounds N (400)]
//   node tools/rust-level_load-difftest.mjs --mutate all --syntax   (only compiles the mutants)
//   node tools/rust-level_load-difftest.mjs --all [--mutate NAME,...]   (the test over three seeds, then the mutants)
// --mutate: per function, a copy of its unit with one deliberate change in that function goes to
// build/rust-level_load-difftest/mutants/ (never into the source tree); the test must report differences. Exit code 0 only
// if every mutant was caught.
//
// Needs CLANG_DIR (llvm-mingw) and rustc (rustup, target x86_64-pc-windows-gnullvm). Exit code: 0 no difference, 1
// differences, 3 a function never ran in Rust.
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

const out = join(repo, "build", "rust-level_load-difftest");
mkdirSync(join(out, "mutants"), { recursive: true });
const src = join(repo, "src", "decomp");
const rs = join(repo, "src", "rust", "pathfinding", "src", "level_load");
const units = {
  s3d: join(src, "game", "s3d.cpp"),
  alt: join(src, "game", "unnamed_alt_textures_0x4aac10.cpp"),
  frame: join(src, "game", "unnamed_frame_0x4323e0.cpp"),
};
const lib = join(out, "liblevel_load.a");
function buildRust() {
  const r = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "level_load_dt", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(rs, "difftest_root.rs")], { encoding: "latin1" });
  if (r.status) { console.error(`rustc failed\n${r.stdout}${r.stderr}`); process.exit(1); }
}
// The float-relevant flags must be the 64-bit build's (tools/link-build.mjs, clangFlags for x64).
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_LEVEL_LOAD", "RUST_LEVEL_LOAD_CHECK"]
    .map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const fixed = [join(src, "modern", "rust_level_load.cpp"), join(src, "vsdk", "memory.cpp"), join(src, "vsdk", "stringpool.cpp"),
  join(rs, "difftest.cpp")];
function compile(u, obj) {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
}
const objName = (u) => join(out, u.replace(/^.*[\\/]/, "").replace(/\.cpp$/, ".o"));
function link(objs, exe) {
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`.slice(0, 6000)); process.exit(1); }
}
function run(exe, rounds, seed) {
  const r = spawnSync(exe, [String(rounds), String(seed)], { encoding: "latin1", maxBuffer: 1 << 28, timeout: 600000 });
  // The module's own printf lines (the screenshot's "EMPTY", the orientation warning).
  r.stdout = (r.stdout || "").split(/\r?\n/).filter((l) => !/^(NOT_)?EMPTY$|^WARNING: mesh /.test(l)).join("\n");
  return r;
}

buildRust();
const fixedObjs = fixed.map((u) => compile(u, objName(u)));
const unitObjs = Object.fromEntries(Object.entries(units).map(([k, u]) => [k, compile(u, objName(u))]));

// [unit, function (its definition's text), from, to]: the first `from` after the definition is changed.
const M = [
  ["s3d", "void cmd_test_meshes_on_load()\n{", "Test_meshes_on_load = true", "Test_meshes_on_load = false"],
  ["s3d", "void cmd_load_lightmaps()\n{", "S3d_load_lightmaps ^= 1", "S3d_load_lightmaps = 1"],
  ["s3d", "void cmd_p3d_files()\n{", "P3D_files = false", "P3D_files = true"],
  ["s3d", "void ccmd_lmap_reset_handler()\n{", "lmap_reset_all()", "lmap_off_all()"],
  ["s3d", "void lmap_reset_all()\n{", "~0x80000", "~0x90000"],
  ["s3d", "void ccmd_lmap_off_handler()\n{", "lmap_off_all()", "lmap_reset_all()"],
  ["s3d", "void lmap_off_all()\n{", "0x80000", "0x40000"],
  ["s3d", "void s3d_level_clear(s3d_level *level)\n{", "sizeof(s3d_level));", "sizeof(s3d_level)); level->_unkd0 = 1;"],
  ["s3d", "int level_load_s3d(const char *filename", "flags & 0x4000))\n            level_vis_base.indices[j++] = i", "flags & 0x4000))\n            level_vis_base.indices[j++] = j"],
  ["s3d", "void s3d_read_geometry(s3d_level *level, s3d_geometry *g, File *f)\n{", "s3d_uv_cursor += g->num_vertices", "s3d_uv_cursor += g->num_faces"],
  ["s3d", "void s3d_read_meshes(s3d_level *level, lobj *mesh, File *f)\n{", "\"mosaic0\", 7", "\"mosaic0\", 6"],
  ["s3d", "void s3d_load_lightmap(s3d_level *level, File *f)\n{", "gr_page_in(level->lightmap_bms[i], 1)", "gr_page_in(level->lightmap_bms[i], 0)"],
  ["s3d", "void s3d_read_vertex_set(s3d_level *level, s3d_vertex_set *rec, File *f)\n{", "&rec->_unk08[2]", "&rec->_unk08[1]"],
  ["s3d", "void s3d_read_navpoint(s3d_level *level, s3d_navpoint *np, File *f)\n{", "&np->pos, 0", "&np->orient.uvec, 0"],
  ["s3d", "void s3d_read_named_path(s3d_level *level, s3d_named_path *rec, File *f)\n{", "s3d_vertex_cursor += rec->count", "s3d_vertex_cursor += 1"],
  ["s3d", "void s3d_read_light(s3d_light *rec, File *f)\n{", "&rec->range_a", "&rec->range_b"],
  ["s3d", "void s3d_read_vis_set(s3d_level *level, s3d_vis_set *rec, File *f)\n{", "rec->indices[i] = f->read_int(0, 0)", "rec->indices[i] = f->read_int(0, 0), rec->indices[0] = 0"],
  ["s3d", "void s3d_read_texture_names(s3d_level *level, File *f)\n{", "s3d_int_cursor += level->num_textures", "s3d_int_cursor += level->num_textures + 1"],
  ["s3d", "bool s3d_read_header(s3d_level *level, File *f)\n{", "&level->ambient.y", "&level->ambient.x"],
  ["s3d", "void s3d_mark_alpha_meshes(s3d_level *level)\n{", "m->flags |= 0x10", "m->flags |= 0x30"],
  ["s3d", "void s3d_load_textures(s3d_level *level)\n{", "strlen(name) + 1", "strlen(name) + 2"],
  ["s3d", "void s3d_alloc_level_arrays(s3d_level *level)\n{", "if (level->num_pool_bytes)", "if (level->num_pool_bytes > 1)"],
  ["s3d", "void level_free_s3d(s3d_level *level)\n{", "level->num_named_paths = 0", "level->num_named_paths = 1"],
  ["s3d", "void level_page_in_textures()\n{", "flags |= 2", "flags |= 4"],
  ["s3d", "int s3d_read_face(File *f, s3d_face *face)\n{", "return f->error()", "return 0"],
  ["s3d", "int s3d_read_faces(File *f, s3d_face *faces, int count)\n{", "if (err)", "if (0)"],
  ["s3d", "int s3d_read_mesh_ref(File *f, lobj *mesh, lobj_face *ref)\n{", "ref->_unk7 = (ubyte)hi", "ref->_unk7 = (ubyte)(hi >> 1)"],
  ["s3d", "int s3d_read_mesh_refs(File *f, lobj *mesh, lobj_face *refs, unsigned int count)\n{", "if (err)", "if (0)"],
  ["s3d", "int s3d_read_box(File *f, s3d_box *box)\n{", "&box->maxs.x", "&box->mins.x"],
  ["s3d", "int s3d_read_boxes(File *f, s3d_box *boxes, unsigned int count)\n{", "&boxes[i]", "&boxes[0]"],
  ["s3d", "static inline void s3d_door_clear3(float *p)\n{", "p[1] = 0", "p[1] = 1"],
  ["s3d", "int s3d_read_door(s3d_level *level, File *f, door_info *door)\n{", "door->close_sound.handle = -1", "door->close_sound.handle = 0"],
  ["s3d", "void s3d_read_color_record(File *f, s3d_color_record *rec)\n{", "S3D_CLAMP(rec->g, 0.998f)", "S3D_CLAMP(rec->g, 1.0f)"],
  ["s3d", "int s3d_read_textured_record(File *f, s3d_textured_record *rec)\n{", "rec->bm = -1", "rec->bm = 0"],
  ["s3d", "int s3d_read_textured_records(File *f, s3d_textured_record *recs, unsigned int count)\n{", "return f->error() ? -1 : 0;", "return -1;"],
  ["alt", "void alt_textures_parse_table()\n{", "e->bitmaps[e->count] = -1", "e->bitmaps[e->count] = 0"],
  ["alt", "void alt_textures_free()\n{", "i < num_alt_texture_bases", "i + 1 < num_alt_texture_bases"],
  ["alt", "void *alt_textures_find(const char *base, int *count)\n{", "*count = 0", "*count = 1"],
  ["alt", "void *alt_textures_find_entry(const char *base, const char *name)\n{", "int j = 0", "int j = 1"],
  ["frame", "void cmd_show_framerate()\n{", "Gamewide_show_framerate = false", "Gamewide_show_framerate = true"],
  ["frame", "void screenshot_save()\n{", "v + 1 > n", "v > n"],
  ["frame", "void game_pause(int a, int b)\n{", "game_flags |= GF_PAUSED", "game_flags |= GF_PAUSED | 1"],
  ["frame", "void game_unpause()\n{", "game_flags &= ~GF_PAUSED", "game_flags &= ~(GF_PAUSED | 8)"],
  ["frame", "int PollInputEvents()\n{", "mp_player_disconnected(2, true)", "mp_player_disconnected(1, true)"],
  ["frame", "int ui_poll_and_process(void (*key_handler)(int key), bool process_ui)\n{", "ui_process(key, 1)", "ui_process(key, 0)"],
  ["frame", "void input_flush()\n{", "mouse_flush();", ";"],
  ["frame", "void FrameEnd()\n{", "gr_screen_height() - 10", "gr_screen_height() - 11"],
  ["frame", "void draw_loading_icon()\n{", "108", "109"],
  ["frame", "void game_pause_count_dec()\n{", "game_pause_count--", "game_pause_count -= 2"],
  ["frame", "void game_pause_count_inc()\n{", "game_pause_count++", "game_pause_count += 2"],
  ["frame", "bool game_is_paused()\n{", "game_flags & 4", "game_flags & 8"],
  ["frame", "void gameplay_load_cursors()\n{", "cursor-hover.vbm", "cursor-hover.tga"],
  ["frame", "void cursor_set_type(int bm)\n{", "cursor_type = bm", "cursor_type = bm | 1"],
  ["frame", "void cursor_draw(int x, int y)\n{", "scale = 1.25f", "scale = 1.2499f"],
  ["frame", "void script_disable_player_input()\n{", "player_input[0] = 0", "player_input[0] = 1"],
  ["frame", "void script_enable_player_input()\n{", "~GF_NO_INPUT", "~(GF_NO_INPUT | 1)"],
  ["frame", "void cmd_show_hud_info()\n{", "Gamewide_show_hud_info = true", "Gamewide_show_hud_info = false"],
  ["frame", "void cmd_targa()\n{", "\"targa\", \"Print", "\"targb\", \"Print"],
  ["frame", "void cmd_net_stats()\n{", "Gamewide_show_net_stats ^= 1", "Gamewide_show_net_stats = 0"],
  ["frame", "void cmd_gr_info()\n{", "\"TRUE\" : \"FALSE\"", "\"FALSE\" : \"TRUE\""],
];
const fnName = (d) => d.replace(/\(.*$/s, "").replace(/^.*[ *]/s, "");

if (args.includes("--all")) {
  const exe = join(out, "level_load-difftest.exe");
  link([...fixedObjs, ...Object.values(unitObjs)], exe);
  for (const seed of [1, 2, 3]) {
    const r = run(exe, opt("--rounds", "3000"), seed);
    process.stdout.write(`seed ${seed}: ${r.stdout}`);
    if (r.status !== 0) { console.log(`exit ${r.status ?? r.signal}`); process.exit(r.status ?? 1); }
  }
}
if (args.includes("--mutate") || args.includes("--all")) {
  const which = opt("--mutate", "all");
  const rounds = args.includes("--all") ? "400" : opt("--rounds", "400");
  let caught = 0, total = 0;
  for (const [unit, def, from, to] of M) {
    const name = fnName(def);
    if (which !== "all" && !which.split(",").includes(name)) continue;
    total++;
    const text = readFileSync(units[unit], "utf8").replace(/\r\n/g, "\n");
    // The definition, not a declaration of the same name.
    let a = text.indexOf("\n" + def);
    if (a < 0) { console.error(`${name}: the definition is not there`); process.exit(2); }
    const b = text.indexOf(from, a), end = text.indexOf("\n}\n", a);
    if (b < 0 || b > end) { console.error(`${name}: "${from}" is not in it`); process.exit(2); }
    const file = join(out, "mutants", `${unit}_${name}.cpp`);
    writeFileSync(file, text.slice(0, b) + to + text.slice(b + from.length));
    if (args.includes("--syntax")) {     // only: does each mutant compile (no link, no run)
      const c = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-fsyntax-only", file], { encoding: "latin1" });
      if (c.status) { console.log(`does not compile: ${name}\n${c.stderr.slice(0, 400)}`); } else caught++;
      continue;
    }
    const o = compile(file, file.replace(/\.cpp$/, ".o"));
    const exe = file.replace(/\.cpp$/, ".exe");
    link([...fixedObjs, ...Object.entries(unitObjs).map(([k, v]) => (k === unit ? o : v)), ], exe);
    const r = run(exe, rounds, opt("--seed", "1"));
    const first = (r.stdout || "").split("\n").find((l) => /differs|^DIFF/.test(l)) || "";
    const ok = r.status === 1;       // differences reported; a crash is not a catch
    if (ok) caught++;
    console.log(`${ok ? "caught" : "MISSED"} ${name} (exit ${r.status ?? r.signal}) ${first.slice(0, 150)}`);
  }
  console.log(`${caught} of ${total} mutants ${args.includes("--syntax") ? "compile" : "caught"}`);
  process.exit(caught === total && total ? 0 : 1);
}

const exe = join(out, "level_load-difftest.exe");
link([...fixedObjs, ...Object.values(unitObjs)], exe);
if (args.includes("--no-run")) process.exit(0);
const r = run(exe, opt("--rounds", "3000"), opt("--seed", "1"));
process.stdout.write(r.stdout || "");
process.stderr.write(r.stderr || "");
if (r.status === null) console.error(`the test ended by ${r.signal || r.error}`);
process.exit(r.status ?? 1);
