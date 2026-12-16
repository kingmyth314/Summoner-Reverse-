// The differential test of the Rust port's visibility_states module (2026-12-15, round 5;
// src/rust/notes/visibility_states.md): all 25 ported functions of the two units (game/pathfinding_visibility.cpp,
// game/unnamed_states_0x431870.cpp) on random fake worlds, the C++ reference body against the Rust export, with mocks
// that log every call into other C++. See src/rust/pathfinding/src/visibility_states/difftest.cpp. No game files.
//
//   node tools/rust-visibility_states-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The function's unit is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (20,000 cases each) and prints one line per mutant; exit
// code 0 only if every mutant was caught.
//
// Built as tools/rust-cutscene-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/visibility_states/difftest_root.rs); the two units with RUST_VISIBILITY_STATES (their
// bodies become cpp_<name>); the geometry unit (game/unnamed_pfgeom_0x4a4ee0.cpp) plain, for the real seg2d tests and
// pf_graphs; the glue modern/rust_visibility_states.cpp for the Rust's shims, its other functions renamed
// (llvm-objcopy --redefine-sym) so the test's public names, which call the C++ bodies, win; game functions and data
// nothing here defines generated as stubs (named by a first link). The units and the glue are compiled with
// -Dexit=difftest_exit (build_stamp_show's exit(1) is a mock). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/visibility_states-difftest. Exit code: the test's (0 = no difference).
import { mkdirSync, existsSync, writeFileSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "visibility_states-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const visPath = join(src, "game", "pathfinding_visibility.cpp");
const statesPath = join(src, "game", "unnamed_states_0x431870.cpp");
const pfgeomPath = join(src, "game", "unnamed_pfgeom_0x4a4ee0.cpp");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line.
const MUTANTS = [
  ["sort_points_clockwise", "n->flags |= PFN_COLLINEAR;", "n->flags |= PFN_VISIBLE;"],
  ["make_initial_edge_tree", "n->dist = -d;", "n->dist = d;"],
  ["pathvis_add_edge_node", "e = pathvis_free_edges.next;", "e = pathvis_free_edges.prev;"],
  ["pathvis_edge_pool_init", "pathvis_edge_pool_inited = 1;", "pathvis_edge_pool_inited = 2;"],
  ["pathvis_insert_sorted", "if (e->dist <= p->dist)", "if (e->dist < p->dist)"],
  ["add_or_remove_edge", "if (dotn < dotp)", "if (dotn > dotp)"],
  ["pathvis_free_edge_node", "list_append(&pathvis_free_edges, e);", "list_insert(&pathvis_free_edges, e);"],
  ["pathvis_insert_by_side", "seg2d_point_left_of(e->a, p, 0)", "seg2d_point_left_of(e->b, p, 0)"],
  ["do_single_vis_check", "mid.x = (pb->x + a.x) * 0.5f;", "mid.x = (pb->x + a.x) * 0.25f;"],
  ["determine_point_visibility", "pathvis_ray_clear = false;", "pathvis_ray_clear = true;"],
  ["pathvis_bsp_contains", "if (!pathvis_bsp_contains(pt, node->front))", "if (pathvis_bsp_contains(pt, node->front))"],
  ["game_change_level", "level_entry_point = 1;", "level_entry_point = 2;"],
  ["cmd_us_open_demo", "US_open_demo ^= 1;", "US_open_demo = 1;"],
  ["state_boot_enter", "interface_set_screen(SCREEN_MAIN_MENU, 0);", "interface_set_screen(SCREEN_MAIN_MENU + 1, 0);"],
  ["build_stamp_show", "build_stamp_pending = 0;", "build_stamp_pending = 2;"],
  ["state_boot_leave", "cursor_visible = false;", "cursor_visible = true;"],
  ["state_boot_frame", "interface_draw();", "interface_frame(0);"],
  ["state_title_enter", "GF_MULTIPLAYER : GF_SINGLE_PLAYER", "GF_SINGLE_PLAYER : GF_MULTIPLAYER"],
  ["state_title_frame", "gameseq_set_state(STATE_GAME);", "gameseq_set_state(STATE_BOOT);"],
  ["state_loadgame_enter", "loadgame_level_listbox.margin = 2;", "loadgame_level_listbox.margin = 3;"],
  ["loadgame_level_list_cb", "loadgame_load_button.press();", "loadgame_cancel_button.press();"],
  ["loadgame_list_dblclick_cb", "loadgame_load_button.press();", "loadgame_cancel_button.press();"],
  ["loadgame_load_cb", "gr_set_vsync(false);", "gr_set_vsync(true);"],
  ["state_loadgame_frame", "else if (key == KEY_ENTER)", "else if (key == KEY_ESC)"],
  ["state_loadgame_leave", "loadgame_window.dtor();", "loadgame_cancel_button.press();"],
  // Float controls (not counted as the per-function mutants): each undoes one of the round-5 fixes D27530-D27532 in
  // the C++ (the 64-bit build's old rounding), so the test must see the difference the fix makes.
  ["sort_points_clockwise", "double pdx, pdy;", "float pdx, pdy;"],
  ["make_initial_edge_tree", "double dw = pathvis_lerp_range_wide(", "double dw = float_lerp_range("],
  ["pathvis_bsp_contains", "double nx =", "float nx ="],
];
// The unit of each mutant's function.
const VIS = ["sort_points_clockwise", "make_initial_edge_tree", "pathvis_add_edge_node", "pathvis_edge_pool_init",
  "pathvis_insert_sorted", "add_or_remove_edge", "pathvis_free_edge_node", "pathvis_insert_by_side", "do_single_vis_check",
  "determine_point_visibility", "pathvis_bsp_contains"];
const REPORT = (fn) => fn;

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libvisibility_states.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "visibility_states", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "visibility_states", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_VISIBILITY_STATES"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
// The units' and the glue's exit is the test's mock.
const unitFlags = ["-Dexit=difftest_exit"];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_visibility_states.cpp"), join(out, "rust_visibility_states.o"), unitFlags);
// Every function the glue defines except the shims (rs_visibility_states_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_visibility_states_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const pfgeomObj = compile(pfgeomPath, join(out, "pfgeom.o"), ["-URUST_VISIBILITY_STATES"]);
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "visibility_states", "difftest.cpp"), join(out, "difftest.o"));

function build(visFile, statesFile, tag) {
  const visObj = compile(visFile, join(out, `vis${tag}.o`), unitFlags);
  const statesObj = compile(statesFile, join(out, `states${tag}.o`), unitFlags);
  const objs = [visObj, statesObj, pfgeomObj, glueObj, testObj];
  const exe = join(out, `visibility_states-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  const l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return { exe, stubs };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(visPath, statesPath, "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(" ")})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant.cpp");
  const vis = VIS.includes(m[0]);
  writeFileSync(file, mutate(readFileSync(vis ? visPath : statesPath, "utf8"), m));
  const { exe } = build(vis ? file : visPath, vis ? statesPath : file, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "20000" : "100000"), opt("--seed", "1")], { encoding: "latin1" });
  const name = REPORT(m[0]).replace(/[:]/g, "\\:");
  const row = new RegExp(`^\\s+${name}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").filter((l) => l.startsWith("visibility_states difftest")).pop() || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
