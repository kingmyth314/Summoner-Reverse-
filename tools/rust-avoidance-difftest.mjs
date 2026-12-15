// The differential test of the Rust port's avoidance module (2026-12-15, round 4; src/rust/notes/avoidance.md): all 67
// functions of game/unnamed_avoidance_0x4a6710.cpp on random fake worlds, the C++ reference body against the Rust export,
// with mocks that log every call into other C++. See src/rust/pathfinding/src/avoidance/difftest.cpp. No game files.
//
//   node tools/rust-avoidance-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all] [--check-glue]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (20,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// --check-glue: the glue compiled with RUST_AVOIDANCE_CHECK keeps its public names and the test's "Rust side" calls
// them, so each case runs the real check wrapper (snapshot, Rust, restore, C++, compare) against the C++ body alone.
// With --mutate the C++ side is the mutant, and a mutant shows as the wrappers' own difference count (the trace-only
// functions are expected NOT CAUGHT there).
//
// Built as tools/rust-items-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/avoidance/difftest_root.rs); the unit with RUST_AVOIDANCE (its bodies become cpp_<name>);
// the glue modern/rust_avoidance.cpp for the Rust's shims, its other functions renamed (llvm-objcopy --redefine-sym)
// so the test's public names, which call the C++ bodies, win; game functions nothing here calls generated as stubs
// (named by a first link). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/avoidance-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "avoidance-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "unnamed_avoidance_0x4a6710.cpp");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line.
const MUTANTS = [
  ["cmd_avoidance", "avoidance_area_type = 1;", "avoidance_area_type = 2;"],
  ["avoid_clear_segment_flags", "w->_pad0b = 0;", "w->_pad0b = 1;"],
  ["avoid_box_contains_point", "margin + ob->half_b", "margin + ob->half_a"],
  ["avoid_circle_contains_point", "r2 * 1.1717894f", "r2 * 1.2f"],
  ["avoid_box_contains_point_exact", "avoid_box_contains_point(p, ob, 0.0f)", "avoid_box_contains_point(p, ob, 0.01f)"],
  ["avoid_circle_contains_point_exact", "avoid_circle_contains_point(p, ob, 0.0f)", "avoid_circle_contains_point(p, ob, 0.01f)"],
  ["avoid_prim_test", "return avoid_circle_contains_point(p, ob, margin);", "return avoid_box_contains_point(p, ob, margin);"],
  ["avoid_prim_from_segment", "out->half_b = 0.0f;", "out->half_b = 0.5f;"],
  ["avoid_prim_overlap", "if (a->flags & AVOID_OB_BOX)", "if (a->flags & AVOID_OB_CIRCLE)"],
  ["avoid_segment_hits_prim", "return avoid_prim_overlap(ob, &seg, margin);", "return avoid_prim_overlap(ob, &seg, -margin);"],
  ["avoid_box_box_overlap", "k_aa * a->half_a + k_ab * a->half_b + b->half_a", "k_aa * a->half_a + k_ab * a->half_b + b->half_b"],
  ["avoid_poly_points_in_box", "return true;", "return i > 0;"],
  ["avoid_poly_points_in_circle", "return true;", "return i > 0;"],
  ["rect2d_overlap", "a.max_y < b.min_y", "a.max_y < b.max_y"],
  ["seg_params_in_range", "if (*u < 0.0002f)", "if (*u < 0.0f)"],
  ["avoid_poly_nearest_edge_hit", "*edge = i;", "*edge = j;"],
  ["avoid_poly_from_obstacle", "out->count = 1;", "out->count = 2;"],
  ["avoid_prim_test_exact", "return avoid_prim_test(p, ob, 0.0f);", "return avoid_prim_test(p, ob, 0.01f);"],
  ["avoid_merge_obstacle_polys", "out[0].x = poly->points[i].x;", "out[0].x = poly->points[i].y;"],
  ["avoid_link_block_alloc", "avoid_link_blocks[i].flags |= 1;", "avoid_link_blocks[i].flags |= 3;"],
  ["avoid_link_block_free", ".flags = 0;", ".flags = 2;"],
  ["avoid_spline_point_alloc", "avoid_spline_points[i].flags = 0;", "avoid_spline_points[i].flags = 2;"],
  ["avoid_spline_point_get", "? &avoid_spline_points[i] : NULL", "? &avoid_spline_points[i] : &avoid_spline_points[0]"],
  ["avoid_spline_alloc", "p->count = 0;", "p->count = 1;"],
  ["avoid_spline_get", "? &avoid_splines[i] : NULL", "? &avoid_splines[i] : &avoid_splines[0]"],
  ["avoid_spline_point_free", "pt->layer = -1;", "pt->layer = -2;"],
  ["avoid_spline_point_free_index", "if (i >= 0 && i < AVOID_NUM_SPLINE_POINTS)", "if (i >= 1 && i < AVOID_NUM_SPLINE_POINTS)"],
  ["avoid_spline_free", "sp->count = 0;", "sp->count = 1;"],
  ["avoid_spline_point_create", "pt->wall.door = 0;", "pt->wall.door = 1;"],
  ["avoid_spline_create", "sp->count = (short)n;", "sp->count = (short)(n + 1);"],
  ["avoid_seglist_alloc", "p->poly = -1;", "p->poly = -2;"],
  ["avoid_poly_alloc", "p->num_points = 0;", "p->num_points = 1;"],
  ["avoid_obstacle_alloc", "p->num_points = 0;", "p->num_points = 1;"],
  ["avoid_area_alloc", "p->count = 0;", "p->count = 1;"],
  ["avoid_obstacle_free", "ob->flags = 0;", "ob->flags = 1;"],
  ["avoid_seglist_mark_free", "sl->flags = 0;", "sl->flags = 8;"],
  ["avoid_area_free", "*(short *)slot = 0;", "*(short *)slot = 2;"],
  ["avoid_seglists_clear_refs", "sl->segs[i].wall = NULL;", "sl->segs[i].wall = i == 1 ? sl->segs[i].wall : NULL;"],
  ["avoid_seglist_free", "sl->segs[i].wall->flags &= ~0x20;", "sl->segs[i].wall->flags &= ~0x21;"],
  ["avoid_poly_release", "(poly->flags & 1)", "(poly->flags & 2)"],
  ["avoid_area_rebuild", "for (i = 0; i < n; i++)", "for (i = 1; i < n; i++)"],
  ["avoid_seglist_calc_corner_offset", "sl->corners[corner].offset_state = -1;", "sl->corners[corner].offset_state = -2;"],
  ["avoid_seglist_calc_shared_corner_offset", "slb->corners[corner_b].offset_state = 1;", "slb->corners[corner_b].offset_state = 2;"],
  ["avoid_seglist_ensure_corner_offset", "sl->corners[corner].offset.y = 1.0f;", "sl->corners[corner].offset.y = 2.0f;"],
  ["avoid_do_poly_seg_list_links", "pf_mark_nodes_visible_from_point(&p, layer, 7);", "pf_mark_nodes_visible_from_point(&p, layer, 6);"],
  ["rect2d_add_point", "r->max_y = max_f(r->max_y, p->y);", "r->max_y = max_f(r->max_y, p->x);"],
  ["avoid_seglist_add_segment", "rect2d_add_point(&sl->bounds, &sl->corners[ib].pos);", "rect2d_add_point(&sl->bounds, &sl->corners[ia].pos);"],
  ["ptr_array_contains", "return true;", "return i > 0;"],
  ["avoid_collect_segment_refs", "r->index = i;", "r->index = i + 1;"],
  ["qsort_cmp_float_asc", "return -1;", "return 0;"],
  ["avoid_ref_entry", "return &e->list->segs[e->index];", "return &e->list->segs[e->index + 1];"],
  ["avoid_sort_refs_along_segment", "t = 1.0f - t;", "t = 2.0f - t;"],
  ["avoid_merge_shared_segments", "refs[k].list->corners[cc].pos = p->pos;", "refs[k].list->corners[cc].pos.x = p->pos.y;"],
  ["avoid_clip_segments", "c->node.flags = PFN_SKIP_DOOR_LISTS;", "c->node.flags = 0;"],
  ["avoid_qsort_cmp_poly_word", "return avoid_polys[*(const int *)b].num_points", "return avoid_polys[*(const int *)b].count"],
  ["avoid_age_segments", "w->_pad0b--;", "w->_pad0b -= 2;"],
  ["avoid_create_obstacle_polys", "poly->seglist = (short)avoid_clip_segments(poly, link);", "poly->seglist = (short)avoid_clip_segments(poly, !link);"],
  ["avoid_area_add", "centre = 0.3f * r + ", "centre = 0.4f * r + "],
  ["avoid_reset", "avoid_backup_seg_count = 0;", "avoid_backup_seg_count = 1;"],
  ["avoid_area_remove", "avoid_area_free(area);", "(void)area;"],
  ["avoid_obstacles_overlap", "return avoid_poly_points_in_box(b, a);", "return avoid_poly_points_in_box(a, b);"],
  ["avoid_add_primitive", "ob->num_points = 8;", "ob->num_points = 7;"],
  ["avoid_poly_get", "return &avoid_polys[s->poly];", "return &avoid_polys[s->poly + 1];"],
  ["avoid_poly_add_search_nodes", "return seg->half_a;", "return seg->half_b;"],
  ["avoid_point_blocked", "avoid_prim_test(&p, ob, 0.05f)", "avoid_prim_test(&p, ob, 0.5f)"],
  ["avoid_area_contains_point", "size == ob->size", "size != ob->size"],
  ["avoid_record_axis_at", "return &sl->corners[corner].offset;", "return &sl->corners[corner].pushed;"],
];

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
const lib = join(out, "libavoidance.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "avoidance", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "avoidance", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_AVOIDANCE"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const checkGlue = args.includes("--check-glue");
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_avoidance.cpp"), join(out, checkGlue ? "rust_avoidance-check.o" : "rust_avoidance.o"),
  checkGlue ? ["-DRUST_AVOIDANCE_CHECK"] : []);
// Every function the glue defines except the shims (avoidance_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("avoidance_cb_") && !checkGlue).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "avoidance", "difftest.cpp"), join(out, checkGlue ? "difftest-check.o" : "difftest.o"),
  checkGlue ? ["-DAV_CHECK_GLUE"] : []);

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `avoidance-difftest${tag}.exe`);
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

// Runs the test until `cases` cases are done: a run the C++ reference crashes in (exit code 3: the original's
// segs[-1] reads, see difftest.cpp) is summed and the next seed continues. Returns the summed counts.
function runCases(exe, cases, seed0, echo) {
  const sum = { cases: 0, total: 0, glue: 0, calls: {}, diffs: {}, crashes: 0, rustCrashes: 0, lines: [] };
  let seed = seed0;
  while (sum.cases < cases) {
    const r = spawnSync(exe, [String(cases - sum.cases), String(seed)], { encoding: "latin1", maxBuffer: 1 << 26 });
    const outText = r.stdout || "";
    for (const l of outText.split(/\r?\n/))
      if (/^case \d+:|^  (C\+\+|Rust):|^CRASH|^exp_log/.test(l)) sum.lines.push(`[seed ${seed}] ${l}`);
    const head = /avoidance difftest: seed \d+, (\d+) cases, (\d+) differences/.exec(outText);
    if (!head) { console.error(`no result from seed ${seed} (exit ${r.status})\n${outText.slice(-2000)}${r.stderr || ""}`); process.exit(1); }
    sum.cases += Number(head[1]);
    sum.total += Number(head[2]);
    const g = /check wrappers counted (\d+) differences/.exec(outText);
    if (g) sum.glue += Number(g[1]);
    for (const m of outText.matchAll(/^\s+(\S+)\s+(\d+) calls\s+(\d+) differences/gm)) {
      sum.calls[m[1]] = (sum.calls[m[1]] || 0) + Number(m[2]);
      sum.diffs[m[1]] = (sum.diffs[m[1]] || 0) + Number(m[3]);
    }
    if (r.status === 3) sum.crashes++;
    else if (r.status === 4) { sum.rustCrashes++; break; }
    else break;
    if (Number(head[1]) === 0) seed += 1; // crashed at once: move on
    seed += 1000;
  }
  if (echo) {
    for (const l of sum.lines.slice(0, 30)) console.log(l);
    console.log(`avoidance difftest: ${sum.cases} cases from seed ${seed0}, ${sum.total} differences; ${sum.crashes} runs ended by a crash of the C++ reference (restarted), ${sum.rustCrashes} by a crash of the Rust alone${checkGlue ? `; check wrappers counted ${sum.glue} differences` : ""}`);
    for (const k of Object.keys(sum.calls)) console.log(`  ${k.padEnd(42)} ${String(sum.calls[k]).padStart(8)} calls ${String(sum.diffs[k]).padStart(7)} differences`);
  }
  return sum;
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(unitPath, "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(" ")})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const sum = runCases(exe, Number(opt("--cases", "100000")), Number(opt("--seed", "1")), true);
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(sum.total || sum.rustCrashes || (checkGlue && sum.glue) ? 1 : 0);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const text = readFileSync(unitPath, "utf8");
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant.cpp");
  writeFileSync(file, mutate(text, m));
  const { exe } = build(file, "-mutant");
  const sum = runCases(exe, Number(opt("--cases", mut === "all" ? "20000" : "100000")), Number(opt("--seed", "1")), false);
  const d = sum.diffs[m[0]] || 0;
  const caught = checkGlue ? sum.glue > 0 : d > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${checkGlue ? `check wrappers counted ${sum.glue} differences` : `${d} differences in ${sum.calls[m[0]] || 0} calls of it, ${sum.total} in all`}${sum.crashes ? ` (${sum.crashes} restarts)` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
