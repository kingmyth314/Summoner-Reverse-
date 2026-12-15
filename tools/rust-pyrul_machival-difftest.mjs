// The differential test of the Rust port's pyrul_machival module (2026-12-15, round 4; src/rust/notes/pyrul_machival.md):
// all 52 functions of the Pyrul and Machival units on random fake worlds, the C++ reference body against the Rust
// export, with mocks that log every call into other C++ (floats as bits) and one deterministic generator for frand /
// rand. See src/rust/pathfinding/src/pyrul_machival/difftest.cpp. No game files. Modelled on
// tools/rust-pyrul_machival-difftest.mjs (round 3).
//
//   node tools/rust-pyrul_machival-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit holding NAME is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (100,000 cases each) and prints one line per mutant; exit
// code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/pyrul_machival/difftest_root.rs). The units
// are compiled with RUST_PYRUL_MACHIVAL (their bodies become cpp_<name>), the glue modern/rust_pyrul_machival.cpp for
// the Rust's shims; the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the
// test's own public names, which call the C++ bodies, win. Game functions and data nothing here defines are generated
// as stubs (named by a first link); the stub list is written to the build folder, and none of the mocked functions may
// appear in it (checked). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/pyrul_machival-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "pyrul_machival-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = ["unnamed_pyrul_0x4b87c0", "unnamed_machival_0x4c0c40"];
const unitPath = (u) => join(src, "game", `${u}.cpp`);
const harness = join(repo, "src", "rust", "pathfinding", "src", "pyrul_machival");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line, in the unit that defines it.
const MUTANTS = [
  // Pyrul
  ["cmd_pyrul_stage", "command_argument_int <= 3", "command_argument_int <= 2"],
  ["cmd_pyrul_combat", "pyrul_combat_enabled = true;", "pyrul_combat_enabled = false;"],
  ["pyrul_target_filter", "t->flags |= 8;", "t->flags |= 4;"],
  ["pyrul_timer_a_reset", "pyrul_timer_a.SetTimeout(0);", "pyrul_timer_a.SetTimeout(1);"],
  ["pyrul_timer_b_reset", "pyrul_timer_b.SetTimeout(0);", "pyrul_timer_b.SetTimeout(1);"],
  ["pyrul_stage1_reset", "{\n}", "{\n    pyrul_247fd30++;\n}"],
  ["pyrul_unload", "{\n}", "{\n    pyrul_24802b4++;\n}"],
  ["pyrul_ai_idle", "pyrul_cur_move = NULL;", "pyrul_cur_move = pyrul_move_1_0;"],
  ["pyrul_boss_load", "pyrul_24802ac = -1;", "pyrul_24802ac = -2;"],
  ["pyrul_init_move_ptrs", "pyrul_move_3_3 = &pyrul_attack_table[2][3];", "pyrul_move_3_3 = &pyrul_attack_table[2][4];"],
  ["pyrul_check_stage", "frac < 0.66f", "frac < 0.6f"],
  ["pyrul_ai_frame", "combat_approach(target);", "combat_close_in(target);"],
  ["pyrul_choose_attack", "pyrul_timer_a.SetTimeout(30000);", "pyrul_timer_a.SetTimeout(30001);"],
  ["pyrul_timer_set_random", "min_ms + (int)", "min_ms + 1 + (int)"],
  ["pyrul_update_attack_points", "pt->dir = orient.uvec;", "pt->dir = orient.fvec;"],
  ["pyrul_cast_special", "c->perform_spell_cast(SPELL_PYRUL_FIREBALL, false);", "c->perform_spell_cast(SPELL_PYRUL_FIREBALL, true);"],
  // (the copy of the boss's frame without "$missile01" is a dead store: the bone call writes both outputs whatever the
  // tag, so a mutant there cannot be caught; this one changes the tag passed)
  ["pyrul_get_missile_origin", "get_bone_world_transform(pyrul_missile_bone,", "get_bone_world_transform(pyrul_missile_bone + 1,"],
  ["pyrul_fire_attack", "offset.x = dir.x * 7.0f;", "offset.x = dir.x * 6.0f;"],
  ["pyrul_move_range", "return 2.5f;", "return 2.25f;"],
  ["pyrul_is_own_move", "return 5;", "return 3;"],
  ["pyrul_attack_test_class0", "pyrul_num_hits > 0", "pyrul_num_hits > 1"],
  ["pyrul_point_in_attack_cone", "> move->range_max", "> move->range_min"],
  ["pyrul_attack_test_class2", "pyrul_num_hits = 0;", "pyrul_num_hits = 1;"],
  ["pyrul_resolve_hit", "for (i = 0;", "for (i = 1;"],
  ["random_stun_duration", "7000", "7001"],
  // Machival
  ["cmd_machival_combat", "machival_combat_enabled = true;", "machival_combat_enabled = false;"],
  ["machival_filter_target", "dist < 4.0f", "dist < 3.0f"],
  ["machival_offense_point_reaches", "< move->cos_max_angle", "< move->cos_max_angle * 0.5f"],
  ["machival_reset_timers", "rand() % 1000 * 45", "rand() % 1000 * 46"],
  ["machival_find_teleports", "i + 1", "i + 2"],
  ["machival_ai_idle", "machival_current_move = NULL;", "machival_current_move = machival_move_1;"],
  ["machival_boss_load", "machival_cast_anim = -1;", "machival_cast_anim = -2;"],
  ["machival_init_move_tables", "machival_move_5 = &machival_attack_table[0][5];", "machival_move_5 = &machival_attack_table[0][6];"],
  ["machival_ai_frame", "submode = AIS_CLOSE_COMBAT;", "submode = AIS_GET_CLOSE;"],
  ["machival_count_targets_in_reach", "(*in_reach)++;", "(*in_reach) += 2;"],
  ["machival_pick_random_party_member", "handles[count++] = p->handle;", "handles[count++] = p->handle + 1;"],
  ["machival_ai_select_action", "machival_party_spell_timer.SetRandomTimeout(3000, 5000);", "machival_party_spell_timer.SetRandomTimeout(3000, 5001);"],
  ["machival_set_attack_timer", "min_ms + (int)", "min_ms + 2 + (int)"],
  ["machival_update_offense_points", "pt->pos = pos + c->centre_offset;", "pt->pos = pos;"],
  ["machival_cast_spell_at", "add_cast_at_point(spell, pos, layer, 5000);", "add_cast_at_point(spell, pos, layer, 5001);"],
  ["machival_cast_spell", "move = owner->find_move(0, variation);", "move = owner->find_move(1, variation);"],
  ["machival_check_stage", "machival_casting_spell = -1;", "machival_casting_spell = -2;"],
  ["machival_ai_melee", "ai_move_flags |= 4;", "ai_move_flags |= 8;"],
  ["machival_knock_down_party", "frand() < 0.8f", "frand() < 0.7f"],
  ["machival_get_attack_kind", "return 4;", "return 5;"],
  ["machival_attack_test", "machival_update_offense_points(c);", "(void)0;"],
  ["machival_collect_area_hits", "machival_area_hit_count > 0", "machival_area_hit_count > 1"],
  ["machival_apply_area_hits", "for (i = 0;", "for (i = 1;"],
  ["machival_teleport", "priority = 99999;", "priority = 99998;"],
  ["machival_ai_special_move", ">= 69.0f", ">= 70.0f"],
  ["machival_ai_wait_move_end", "machival_cast_anim = -1;", "machival_cast_anim = -2;"],
  ["machival_unload", "{\n}", "{\n    machival_248b030++;\n}"],
  // Width mutants: one f64 evaluation of the 64-bit build rounded to f32 early, or one f32 rounding left out (the trap
  // of rust-port.md). Each must be caught too, or the test could not see a Rust side with the wrong width. The cone,
  // reach and "< 64" ones need the boundary cases of difftest.cpp (a quarter of those functions' calls).
  ["pyrul_timer_set_random", "(int)(frand() * (max_ms - min_ms))", "(int)(float)(frand() * (max_ms - min_ms))"],
  ["machival_set_attack_timer", "(int)(frand() * (max_ms - min_ms))", "(int)(float)(frand() * (max_ms - min_ms))"],
  ["pyrul_point_in_attack_cone", "if (d.x * pt->dir.x + d.y * pt->dir.y + d.z * pt->dir.z < move->cos_max_angle)",
   "if ((float)(d.x * pt->dir.x + d.y * pt->dir.y + d.z * pt->dir.z) < move->cos_max_angle)"],
  ["machival_offense_point_reaches", "if (d.x * pt->dir.x + d.y * pt->dir.y + d.z * pt->dir.z < move->cos_max_angle)",
   "if ((float)(d.x * pt->dir.x + d.y * pt->dir.y + d.z * pt->dir.z) < move->cos_max_angle)"],
  ["machival_count_targets_in_reach", "if (dot > machival_move_melee->cos_max_angle)",
   "if (dir.y * d.y + dir.x * d.x + d.z * dir.z > machival_move_melee->cos_max_angle)"],
  ["machival_knock_down_party", "d.len_sq() < 64.0f", "(double)d.x * d.x + (double)d.y * d.y + (double)d.z * d.z < 64.0"],
  ["machival_collect_area_hits", "dz * dz + dx * dx < 64.0f", "(float)(dz * dz + dx * dx) < 64.0f"],
  ["pyrul_fire_attack", "dir = vector3(dir.y * boss->orient.uvec.z - dir.z * boss->orient.uvec.y,",
   "dir = vector3((float)(dir.y * boss->orient.uvec.z) - (float)(dir.z * boss->orient.uvec.y),"],
  // More of the larger choice functions, one per branch family.
  ["pyrul_choose_attack", "fx_count_spells_1a_1d_4e() < 3", "fx_count_spells_1a_1d_4e() < 2"],
  ["pyrul_choose_attack", "> 8000", "> 7000"],
  ["pyrul_choose_attack", "min_ms = 5000;", "min_ms = 5001;"],
  ["machival_ai_select_action", "weights[1] = in_melee * 0.5f;", "weights[1] = in_melee * 0.25f;"],
  ["machival_ai_select_action", "machival_teleport_timer.SetTimeout(2000);", "machival_teleport_timer.SetTimeout(2001);"],
  ["machival_ai_select_action", "machival_spell101_timer.SetRandomTimeout(55999, 103999);", "machival_spell101_timer.SetRandomTimeout(55998, 103999);"],
];

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) return null;
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libpyrul_machival.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "pyrul_machival", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(harness, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_PYRUL_MACHIVAL"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_pyrul_machival.cpp"), join(out, "rust_pyrul_machival.o"));
// Every function the glue defines except the shims (pyrul_machival_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("pyrul_machival_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(harness, "difftest.cpp"), join(out, "difftest.o"));
// The functions the test mocks (difftest.cpp defines them): none may be left to a stub.
const mocked = (spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", testObj], { encoding: "latin1" }).stdout || "")
  .split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1]);
const unitObjs = Object.fromEntries(UNITS.map((u) => [u, compile(unitPath(u), join(out, `${u}.o`))]));

function build(objsOfUnits, tag) {
  const objs = [...objsOfUnits, glueObj, testObj];
  const exe = join(out, `pyrul_machival-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const clash = stubs.filter((s) => mocked.includes(s));
  if (clash.length) { console.error(`mocked functions left to stubs: ${clash.join(", ")}`); process.exit(1); }
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(out, `stubs${tag}.txt`), stubs.join("\n") + "\n");
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  const l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return { exe, stubs: stubs.length, fns: fns.length, fnList: fns };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs, fns, fnList } = build(Object.values(unitObjs), "");
  console.log(`built ${exe} (${stubs} stubs, ${fns} of them functions returning at once, never called by the tested code: build/pyrul_machival-difftest/stubs.txt)`);
  if (args.includes("--stubs")) console.log(fnList.join("\n"));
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
  let objs = null;
  for (const u of UNITS) {
    const text = mutate(readFileSync(unitPath(u), "utf8"), m);
    if (text === null) continue;
    const file = join(out, "mutant.cpp");
    writeFileSync(file, text);
    objs = UNITS.map((v) => (v === u ? compile(file, join(out, "mutant.o")) : unitObjs[v]));
    break;
  }
  if (!objs) throw new Error(`mutant ${m[0]}: definition not found in any unit`);
  const { exe } = build(objs, "-mutant");
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("pyrul_machival difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
