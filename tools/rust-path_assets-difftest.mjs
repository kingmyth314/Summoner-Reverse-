// The differential test of the Rust port's path_assets module (2026-12-20, round 12; src/rust/notes/path_assets.md): the C++
// reference bodies (the units compiled with RUST_PATH_ASSETS) against the Rust exports, on every path graph, font, icam table,
// effect base, preload index, skeleton, vim and cutscene camera file and script of the game's archives (read-only, from a test
// folder) and on made-up broken ones. See src/rust/pathfinding/src/path_assets/difftest.cpp. Made from
// tools/rust-bitmaps-difftest.mjs (round 11).
//
//   node tools/rust-path_assets-difftest.mjs [--game DIR] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME|all]
//
// --game DIR: the folder with the .vpp archives (default SUMMONER_GAME). Without one only the made-up files are used.
// --mutate NAME: the negative control: the unit is copied into the build folder with one deliberate change in function NAME
// (the table below; never in the source tree), and the test must report a difference (the readers of the path graph are
// called only by the loader: their mutants must be caught through pathfinding_load_graph). --mutate all runs every mutant.
//
// The Rust module is compiled alone with rustc (path_assets/difftest_root.rs), the units with RUST_PATH_ASSETS (skeleton.cpp
// also with RUST_SKELETON, so that vim_read and skeleton::read are the test's stand-ins), the glue for the Rust's shims; its
// other functions are renamed (llvm-objcopy), so the test's own public names, which call the C++ bodies, win. What nothing
// here defines is a generated stub (--stubs lists them). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/path_assets-difftest. It links an exe: run it through the build lock.
import { mkdirSync, existsSync, writeFileSync, readFileSync, readdirSync } from "node:fs";
import { spawnSync, spawn } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "path_assets-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = {
  pf: join(src, "game", "pathfinding.cpp"), cs: join(src, "game", "unnamed_cutscene_0x434900.cpp"),
  css: join(src, "game", "unnamed_cutscene_script_0x4ed050.cpp"), icam: join(src, "game", "unnamed_icam_0x410760.cpp"),
  ch: join(src, "vsdk", "character.cpp"), em: join(src, "vsdk", "effect_mem.cpp"), font: join(src, "vsdk", "gr_font.cpp"),
  sk: join(src, "vsdk", "skeleton.cpp"), parse: join(src, "vsdk", "parse.cpp"), sp: join(src, "vsdk", "stringpool.cpp"),
};
const unitDefines = { sk: ["RUST_SKELETON"], css: ["RUST_GAME_MISC"] };

// One deliberate change per ported function: [unit, function, text in its body, replacement, the function that must report it].
const MUTANTS = [
  ["pf", "pathfinding_load_graph", "pf_layer_links[w->layer_b] |= 1 << w->layer_a;", "", "pathfinding_load_graph"],
  ["pf", "pf_read_region", "grid->_unk28 = f->read_int(0, 0);", "grid->_unk28 = f->read_int(0, 0) + 1;", "pathfinding_load_graph"],
  ["pf", "pf_read_typed_refs", "b->back = NULL;", "b->back = b;", "pathfinding_load_graph"],
  ["pf", "pathfinding_free_graph", "pf_border_edge_count = 0;", "", "pathfinding_free_graph"],
  ["pf", "pf_compute_graph_bounds", "if (c->bounds.max_y > pf_bounds.max_y)", "if (c->bounds.max_y >= pf_bounds.max_y + 1.0f)", "pf_compute_graph_bounds"],
  ["pf", "pf_read_edges", "e->_pad0b = 0;", "e->_pad0b = 1;", "pathfinding_load_graph"],
  ["pf", "pf_read_edge_list", "cell->_unk00 = f->read_int(0, 0);", "cell->_unk00 = -f->read_int(0, 0);", "pathfinding_load_graph"],
  ["pf", "pathfinding_init", "pf_grid_row_pool = NULL;", "", "pathfinding_init"],
  ["pf", "ai_path_pool_init", "ai_path_peak_used = 500;", "ai_path_peak_used = 501;", "ai_path_pool_init"],
  ["pf", "pf_skip_node_floats", "for (i = 0; i < pf_node_count; i++) {", "for (i = 1; i < pf_node_count; i++) {", "pathfinding_load_graph"],
  ["pf", "pathfinding_atexit_free", "ai_path_free(pf_debug_path);", "", "pathfinding_atexit_free"],
  ["cs", "cutscene::load_files", "if (ix == 0)\n            time_offset = first;", "if (ix == 1)\n            time_offset = first;", "cutscene_load_files"],
  ["css", "cutscene_script_load", "strcpy(cutscene_script_name, filename);", "strcpy(cutscene_script_name, name);", "cutscene_script_load"],
  ["icam", "new_icam_load", "table->pbh[table->count].y = b;", "table->pbh[table->count].y = h;", "new_icam_load"],
  ["ch", "ca_character::add_skeleton", "i = num_anims - 1;", "i = num_anims;", "add_skeleton"],
  ["ch", "ca_load_preload_index", "ca_preload_loaded = 1;", "ca_preload_loaded = 2;", "ca_load_preload_index"],
  ["em", "effects_load_bases", "effect_base_slot[effects_num_names] = 0xff;", "effect_base_slot[effects_num_names] = 0xfe;", "effects_load_bases"],
  ["em", "effect_base_read", "*out_version = hdr.version;", "*out_version = hdr.num_nodes;", "effect_base_read"],
  ["font", "gr_font_read_file", "f->height2 = f->height = file.read_int(0, 0);", "f->height = file.read_int(0, 0);", "gr_font_read_file"],
  ["sk", "vim_load", "vim *mesh = vim_load_file(&r, bm_arg);", "vim *mesh = vim_load_file(&r, 0);", "vim_load"],
  ["sk", "vim_reload_bitmaps", "vim_read(&r, mesh, 1, -1, &hdr);", "vim_read(&r, mesh, 0, -1, &hdr);", "vim_reload_bitmaps"],
  ["test", "vfx_face_uv_anim::relocate", "", "", "face_uv_anim_relocate"],   // the test's reference with -DPA_MUTATE_RELOCATE
];
// Not here: charinfo_load_script_anim (needs living characters and the character tables: class (a) only, notes) and
// vfx_face_uv_anim::relocate (an inline in vsdk/geom/vfx.h, no unit to mutate: its mutant changes the test's reference call).
const header = readFileSync(join(src, "include", "engine", "rust", "path_assets_rust.h"), "utf8");
const FUNCTIONS = [...header.slice(header.indexOf("#define PATH_ASSETS_FUNCTIONS"), header.indexOf("enum {")).matchAll(/X\([A-Z0-9_]+, (\w+)\)/g)].map((m) => m[1]);

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const esc = fn.replace(/[:]/g, ":");
  const def = new RegExp(`^[A-Za-z_][\\w ]*[ *]${esc}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index), end = t.indexOf("\n}\n", def.index) + 3;
  if (at < 0 || at >= end) throw new Error(`mutant ${fn}: "${from}" not found in the body`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}
for (const m of MUTANTS) if (m[0] !== "test") mutate(readFileSync(units[m[0]], "utf8"), m);   // each must apply, in every run

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const tool = (exe, argv, what) => {
  const r = spawnSync(exe, argv, { encoding: "latin1", maxBuffer: 1 << 28 });
  if (r.status !== 0 && what) { console.error(`${what} failed\n${r.stdout}${r.stderr}`); process.exit(1); }
  return r;
};
const lib = join(out, "libpath_assets.a"), rustDir = join(repo, "src", "rust", "pathfinding", "src", "path_assets");
tool(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "path_assets", "--target", RUST_TARGET, "-C", "opt-level=2",
  "-C", "panic=abort", "-C", "codegen-units=1", "-A", "warnings", "-o", lib, join(rustDir, "difftest_root.rs")], "rustc");

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-Wno-c++11-narrowing", "-D_MT",
  "-D_WIN32", "-DWIN32", ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_PATH_ASSETS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "vsdk")];
const compile = (u, obj, extra = []) => (tool(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], `compile ${u}`), obj);

// Not large-address aware, no high-entropy ASLR (as link-build.mjs patches the game's exe): everything below 4 GB, which the
// PTR32 fields (effect bases, skeletons, the fx records) need.
function patchPe(exe) {
  const pe = readFileSync(exe), at = pe.readUInt32LE(0x3c);
  pe.writeUInt16LE(pe.readUInt16LE(at + 0x16) & ~0x20, at + 0x16);
  pe.writeUInt16LE(pe.readUInt16LE(at + 24 + 70) & ~0x20, at + 24 + 70);
  writeFileSync(exe, pe);
}

const built = {};
const unitObj = {};
function build(changed, tag) {
  const glueObj = join(out, "rust_path_assets.o"), testObj = join(out, "difftest.o");
  if (!built.base) {
    compile(join(src, "modern", "rust_path_assets.cpp"), glueObj);
    compile(join(rustDir, "difftest.cpp"), testObj);
    // Every function the glue defines except the shims gets another name, so the test's public names win.
    const nm = tool(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], "llvm-nm");
    const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ [TDB] (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
      .filter((n) => !/^path_assets_/.test(n)).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
    tool(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], "llvm-objcopy");
    for (const k of Object.keys(units)) unitObj[k] = compile(units[k], join(out, `unit-${k}.o`), (unitDefines[k] || []).map((d) => `-D${d}`));
    built.base = true;
  }
  const testUse = changed.test ? compile(join(rustDir, "difftest.cpp"), join(out, "difftest-mutant.o"), ["-DPA_MUTATE_RELOCATE"]) : testObj;
  const unitObjs = Object.keys(units).map((k) => changed[k] ? compile(changed[k], join(out, `unit-${k}${tag}.o`), (unitDefines[k] || []).map((d) => `-D${d}`)) : unitObj[k]);
  const objs = [...unitObjs, glueObj, testUse];
  const exe = join(out, `path_assets-difftest${tag}.exe`);
  const link = (more, what) => tool(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-Wl,--image-base,0x400000", "-o", exe, ...objs, ...more, lib], what);
  const so = join(out, "stubs.o");
  if (!built.stubs) {
    const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
    const text = (l0.stdout || "") + (l0.stderr || "");
    const multi = [...text.matchAll(/duplicate symbol: (\S+)/g)].map((m) => m[1]);
    if (multi.length) { console.error(`multiply defined: ${[...new Set(multi)].join(" ")}`); process.exit(1); }
    const stubs = [...new Set([...text.matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
    const fns = stubs.filter((s) => /^_Z/.test(s) && !/^_ZTV/.test(s)), data = stubs.filter((s) => !/^_Z/.test(s) || /^_ZTV/.test(s));
    writeFileSync(join(out, "stubs.s"), "\t.text\n" + fns.map((s, i) => `\t.globl\t${s}\n${s}:\n\tleaq\t.Lsn${i}(%rip), %rcx\n\tjmp\tdifftest_stub_hit\n`).join("") + "\t.section\t.rdata\n" + fns.map((s, i) => `.Lsn${i}:\n\t.asciz\t"${s}"\n`).join("") + "\t.text\n" +
      "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
    tool(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, "stubs.s"), "-o", so], "stubs");
    built.stubs = stubs;
  }
  link([so], "link");
  patchPe(exe);
  return { exe, stubs: built.stubs };
}

const game = opt("--game", process.env.SUMMONER_GAME);
const archives = game ? readdirSync(game).filter((f) => /\.vpp$/i.test(f)).sort().map((f) => join(game, f)) : [];
if (!archives.length) console.log("no archives (--game DIR or SUMMONER_GAME): made-up files only");

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build({}, "");
  console.log(`built ${exe} (${stubs.length} stubs${args.includes("--stubs") ? `: ${stubs.join(" ")}` : ""}); ${MUTANTS.length} mutants apply`);
  if (args.includes("--no-run")) process.exit(0);
  const r = spawnSync(exe, [opt("--seed", "1"), "-1", ...archives], { stdio: "inherit", cwd: out });
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
build({}, "");
const runMutant = (exe, f) => new Promise((done) => {
  const p = spawn(exe, [opt("--seed", "1"), String(f), ...archives], { cwd: out });
  let text = "";
  p.stdout.on("data", (d) => { text += d; });
  const timer = setTimeout(() => p.kill(), 300000);
  p.on("close", (code) => { clearTimeout(timer); done({ text, code }); });
});
let missed = 0;
for (const [mi, m] of list.entries()) {
  const file = join(out, `mutant-${m[1].replace(/:/g, "_")}.cpp`);
  if (m[0] !== "test") writeFileSync(file, mutate(readFileSync(units[m[0]], "utf8"), m));
  const { exe } = build({ [m[0]]: m[0] === "test" ? true : file }, `-mutant${mi % 3}-${m[0]}`);
  const target = m[4];
  const { text, code } = await runMutant(exe, FUNCTIONS.indexOf(target));
  const row = new RegExp(`^caught: ${target} after (\\d+) calls`, "m").exec(text);
  if (!row) missed++;
  console.log(`mutant ${m[1]}: ${row ? `a difference of ${target} at its call ${row[1]} -> caught` : `no difference (exit ${code}) -> NOT CAUGHT`}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
