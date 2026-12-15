// The differential test of the Rust port's goals_doors module (2026-12-15, round 4; src/rust/notes/goals_doors.md): all
// 65 ported functions of the goals and doors unit on random fake worlds, the C++ reference body against the Rust
// export, with mocks that log every call into other C++ and answer from the world or a generator restarted at the
// same seed for both sides. See src/rust/pathfinding/src/goals_doors/difftest.cpp. No game files.
//
//   node tools/rust-goals_doors-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (65,000 cases each: 1,000 calls of each function) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/goals_doors/difftest_root.rs). The unit is
// compiled with RUST_GOALS_DOORS (its bodies become cpp_<name>), the glue modern/rust_goals_doors.cpp for the Rust's
// shims; the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own
// public names, which call the C++ bodies, win. Game functions nothing here calls are generated as stubs (named by a
// first link), as in tools/rust-ai_think-difftest.mjs (this file's model). Needs CLANG_DIR (llvm-mingw) and rustc with
// the x86_64-pc-windows-gnullvm target. Output: build/goals_doors-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "goals_doors-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "unnamed_goals_doors_0x475180.cpp");

// One deliberate change per tested function: [function, text in its body, replacement]. Applied to the first match
// after the function's definition line.
const MUTANTS = [
  ["mp_player_find_by_addr", "nw_addr_equal(p->addr, addr, check_port) == 0", "nw_addr_equal(p->addr, addr, check_port) != 0"],
  ["mp_player_find_by_id", "if (p->id == id)", "if (p->id == id + 1)"],
  ["mp_player_find_by_name", "if (_stricmp(p->name, name) == 0)", "if (strcmp(p->name, name) == 0)"],
  ["mp_obj_from_net_handle", "return obj_from_handle(net_handle);", "return obj_from_handle(net_handle + 1);"],
  ["mp_local_handle_from_net", "return net_handle;", "return net_handle + 1;"],
  ["mp_handle_to_net", "return o->net_handle;", "return o->net_handle + 1;"],
  ["mp_map_net_handle", "mp_net_handle_map[index] = handle;", "mp_net_handle_map[index] = handle + 1;"],
  ["mp_all_players_have_status", "if (p->type != status)", "if (p->type == status)"],
  ["matrix3_pack_orientation", "out->signs |= 2;", "out->signs |= 4;"],
  ["matrix3_unpack_orientation", "1.0f - u.x * u.x - u.y * u.y", "1.0f - u.x * u.x - u.y * u.x"],
  ["mp_broadcast_packet_3e", "mp_broadcast_packet(data, packet_size, 1);", "mp_broadcast_packet(data, packet_size, 0);"],
  ["mp_quantize_position", "(1.0f / 2048.0f)", "(1.0f / 2047.0f)"],
  ["mp_dequantize_position", "- 1024.0f;", "- 1023.0f;"],
  ["character_is_locally_controlled", "case 9:", "case 10:"],
  ["ai_goal_evaluate", "if (t->flags & CF_DEAD)", "if (t->flags & CF_HIDDEN)"],
  ["ai_goal_compare", "if (a->time > b->time)", "if (a->time >= b->time)"],
  ["ai_goals_sort", "qsort(goals, 5,", "qsort(goals, 4,"],
  ["goals_remove_type9", "goal_find(1, AI_GOAL_PATHFIND,", "goal_find(1, AI_GOAL_TURN_TO,"],
  ["goals_remove_type1", "goal_find(1, AI_GOAL_ATTACK,", "goal_find(1, AI_GOAL_FOLLOW,"],
  ["goals_remove_types_3_5", "goal_find(1, AI_GOAL_CAST_LOCATION,", "goal_find(1, AI_GOAL_SWITCH_COMBAT,"],
  ["goal_find", "(unsigned int)b & ~0x30e;", "(unsigned int)b & ~0x30c;"],
  ["ai_goal_type_fields", "fields = AI_GF_POS | AI_GF_ARG;", "fields = AI_GF_POS;"],
  ["goal_alloc", "goals[best].flags |= 0x100;", "goals[best].flags |= 0x200;"],
  ["goal_add", "goals[i].priority = priority;", "goals[i].priority = priority + 1;"],
  ["goal_remove", "goals[slot].priority = -1;", "goals[slot].priority = -2;"],
  ["goals_clear", "for (i = 0; i < 5; i++)", "for (i = 0; i < 4; i++)"],
  ["process_goals", "goal_do_hide();", "goal_do_sneak();"],
  ["ai_goals_validate", "g->flags |= 8;", "g->flags |= 0x10;"],
  ["has_goal_without_flag20", "!(goals[i].flags & 0x20)", "!(goals[i].flags & 0x40)"],
  ["goals_mark_keep", "goals[i].flags |= 0x40;", "goals[i].flags |= 0x20;"],
  ["goals_remove_unmarked", "!(goals[i].flags & 0x40)", "!(goals[i].flags & 0x20)"],
  ["ai_service_request", "MP_ADD_DATA(req->_unk08);", "MP_ADD_DATA(req->_unk04);"],
  ["mp_handle_srv_req", "door_find_by_mesh(a, b, 1);", "door_find_by_mesh(a, b, 2);"],
  ["lobj_index_compare", "return *(const int *)a - *(const int *)b;", "return *(const int *)b - *(const int *)a;"],
  ["name_ptr_stricmp_compare", "return _stricmp(", "return strcmp("],
  ["door_from_lobj", "if (!(l->flags & LOBJ_FLAG_DOOR))", "if (!(l->flags & (LOBJ_FLAG_DOOR | 1)))"],
  ["door_is_open", "t = t * t + t * t;", "t = t * t + t;"],
  ["lobj_door_is_open", "return door_is_open(d, fraction);", "return door_is_open(d, fraction * 0.5f);"],
  ["door_in_use_range", "> 36.0f", "> 30.0f"],
  ["door_find_floor_point", "o->centre.y + 50.0f;", "o->centre.y + 40.0f;"],
  ["door_set_open", "if (open || (d->moving && d->opening))", "if (open || (d->moving && !d->opening))"],
  ["door_set_closed", "door_start_move(l, -1.0f, true, true);", "door_start_move(l, -1.0f, false, true);"],
  ["door_toggle_state", "level_script_use(l->name);", "level_script_use(\"x\");"],
  ["door_start_move", "d->close_delay = 1 - (int)", "d->close_delay = 2 - (int)"],
  ["door_update", "(t * t + t * t) - 1.0f;", "(t * t + t * t) - 0.5f;"],
  ["door_find_by_name", "*out_door = d;", "*out_door = d + 1;"],
  ["lobj_is_door", "->named_path >= 0", "->named_path > 0"],
  ["door_apply_saved_state", "&& open != cur)", "&& open == cur)"],
  ["door_is_open_by_name", "return door_is_open(d, fraction);", "return door_is_open(d, 0.0f);"],
  ["lobj_find_textured_record", "flags & LOBJ_FLAG_TEXTURED", "flags & LOBJ_FLAG_HIDDEN"],
  ["level_marker_find", "*pos = np->pos;", "*pos = np->orient.rvec;"],
  ["level_vis_record_find", "if (_stricmp(v->name, name) == 0)", "if (strcmp(v->name, name) == 0)"],
  ["level_trigger_record_find", "if (_stricmp(p->name, name) == 0)", "if (strcmp(p->name, name) == 0)"],
  ["lobj_get_layer", ".get_layer_n(0);", ".get_layer_n(1);"],
  ["get_layer_n", "return layers[n];", "return layers[n] & 0x7f;"],
  ["pick_layer", "pf_layer_from_edges(found[0], found[1], pos)", "pf_layer_from_edges(found[1], found[0], pos)"],
  ["set_layer_n", "layers[n] = (signed char)layer;", "layers[n] = (signed char)(layer + 1);"],
  ["lobj_index_out_of_range", "if (index >= num_lobjs)", "if (index > num_lobjs)"],
  ["lobj_get_bbox", "*maxs = lobjs[index].bbox_max;", "*maxs = lobjs[index].bbox_min;"],
  ["lobj_get_bounding_sphere", "*radius = lobjs[index].mesh->_unk30;", "*radius = -lobjs[index].mesh->_unk30;"],
  ["lobj_get_count", "return num_lobjs;", "return num_lobjs + 1;"],
  ["lobj_from_index", "return &lobjs[index];", "return &lobjs[index + 1];"],
  ["lobj_find_by_name", "if (_stricmp(name, lobjs[i].name) == 0)", "if (strcmp(name, lobjs[i].name) == 0)"],
  ["lobjs_hide_by_prefix", "flags |= LOBJ_FLAG_HIDDEN;", "flags |= LOBJ_FLAG_DOOR;"],
  ["lobjs_show_by_prefix", "flags &= ~LOBJ_FLAG_HIDDEN;", "flags &= ~LOBJ_FLAG_DOOR;"],
];

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: no definition line`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libgoals_doors.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "goals_doors", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "goals_doors", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_GOALS_DOORS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_goals_doors.cpp"), join(out, "rust_goals_doors.o"));
// Every function the glue defines except the shims (goals_doors_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ [TtDdBbRr] (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("goals_doors_cb_") && !n.startsWith(".")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "goals_doors", "difftest.cpp"), join(out, "difftest.o"));

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `goals_doors-difftest${tag}.exe`);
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
  const { exe, stubs } = build(unitPath, "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(" ")})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const text = readFileSync(unitPath, "utf8");
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant.cpp");
  writeFileSync(file, mutate(text, m));
  const { exe } = build(file, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "65000" : "100000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("goals_doors difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
