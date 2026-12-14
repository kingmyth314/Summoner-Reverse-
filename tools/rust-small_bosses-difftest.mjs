// The differential test of the Rust port's small_bosses module (2026-12-14, round 3; src/rust/notes/small_bosses.md):
// all 51 functions of the Murod, Murod Oni and Giant Salamanka units on random fake worlds, the C++ reference body
// against the Rust export, with mocks that log every call into other C++ (floats as bits) and one deterministic
// generator for frand / rand. See src/rust/pathfinding/src/small_bosses/difftest.cpp. No game files.
//
//   node tools/rust-small_bosses-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit holding NAME is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (100,000 cases each) and prints one line per mutant; exit
// code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/small_bosses/difftest_root.rs). The units are
// compiled with RUST_SMALL_BOSSES (their bodies become cpp_<name>), the glue modern/rust_small_bosses.cpp for the
// Rust's shims; the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the
// test's own public names, which call the C++ bodies, win. Game functions and data nothing here defines are generated
// as stubs (named by a first link), as in tools/rust-phoenix-difftest.mjs; the stub list is written to the build
// folder, and none of the mocked functions may appear in it (checked). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/small_bosses-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "small_bosses-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = ["unnamed_murod_0x4c5140", "unnamed_murod_oni_0x4c5c20", "unnamed_giant_salamanka_0x4c8030"];
const unitPath = (u) => join(src, "game", `${u}.cpp`);
const harness = join(repo, "src", "rust", "pathfinding", "src", "small_bosses");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line, in the unit that defines it.
const MUTANTS = [
  // the Murod
  ["murod_start_leap", "dir *= 15.0f;", "dir *= 14.0f;"],
  ["murod_ai_leap", "(t - 85.0f) * 25.5f", "(t - 85.0f) * 25.0f"],
  ["murod_end_move", "go_idle();", "enter_combat();"],
  ["murod_try_self_heal", "< 0.8f", "< 0.7f"],
  ["murod_cast_spell", "murod_casting_spell = spell;", "murod_casting_spell = spell + 1;"],
  ["murod_ai_idle", "owner->combat.state = COMBAT_IDLE;", "owner->combat.state = 1;"],
  ["murod_unload", "{\n}", "{\n    murod_engaged = !murod_engaged;\n}"],
  ["murod_boss_load", "murod_spell_timer.SetTimeout(15000);", "murod_spell_timer.SetTimeout(15001);"],
  ["murod_check_stage", "murod_casting_spell = -1;", "murod_casting_spell = -2;"],
  ["murod_ai_select_action", "murod_action22_count < 2", "murod_action22_count < 3"],
  ["murod_set_attack_timer", "min_ms + (int)", "min_ms + 1 + (int)"],
  ["murod_ai_frame", "combat_melee_attack(target);", "combat_close_in(target);"],
  ["murod_filter_target", "t->flags |= 0x10;", "t->flags |= 0x20;"],
  // the Murod Oni
  ["murod_oni_ai_idle", "murod_oni_current_move = NULL;", "murod_oni_current_move = murod_oni_move_0;"],
  ["murod_oni_boss_load", "murod_oni_saved_target_handle = -1;", "murod_oni_saved_target_handle = -2;"],
  ["murod_oni_init_move_tables", "murod_oni_move_4 = &murod_oni_moves[0][4];", "murod_oni_move_4 = &murod_oni_moves[0][3];"],
  ["murod_oni_init_timers", "SetTimeout(5000)", "SetTimeout(5001)"],
  ["murod_oni_ai_select_action", "frand() < 0.3f", "frand() < 0.4f"],
  ["murod_oni_update_offense_points", "pt->dir = orient.uvec;", "pt->dir = orient.fvec;"],
  ["murod_oni_set_attack_timer", "min_ms + (int)", "min_ms + 2 + (int)"],
  ["murod_oni_ai_frame", "combat_close_in(target);", "combat_melee_attack(target);"],
  ["murod_oni_evaluate_target", "t->flags |= 2;", "t->flags |= 8;"],
  ["murod_oni_offense_point_reaches", "< move->cos_max_angle", "< move->cos_max_angle * 0.5f"],
  ["murod_oni_get_attack_kind", "return 3;", "return 1;"],
  ["murod_oni_collect_area_hits", "<= murod_oni_current_move->range_max", "<= murod_oni_current_move->range_min"],
  ["murod_oni_apply_area_hits", "for (i = 0;", "for (i = 1;"],
  ["murod_oni_move_is_kick", "murod_oni_move_3 ?", "murod_oni_move_2 ?"],
  ["murod_oni_unload", "{\n}", "{\n    murod_oni_248c000++;\n}"],
  ["murod_oni_check_stage", "{\n}", "{\n    priority++;\n}"],
  ["murod_oni_fire_attack", "{\n}", "{\n    boss->flags ^= 1;\n}"],
  ["murod_oni_cast_special", "return false;", "return anim > 3;"],
  // the Giant Salamanka
  ["cmd_gs_stage", "command_argument_int < 4", "command_argument_int < 5"],
  ["cmd_gsal_combat", "giant_salamanka_combat_enabled = true;", "giant_salamanka_combat_enabled = false;"],
  ["character_set_locomotion_anims", "c->anim_walk_hurt = anim;", "c->anim_walk_hurt = anim + 1;"],
  ["giant_salamanka_place_boss1", "\"walk\"", "\"walk1\""],
  ["giant_salamanka_place_boss2", "\"$boss2\"", "\"$boss3\""],
  ["giant_salamanka_place_boss3", "nav->heading)", "-nav->heading)"],
  ["giant_salamanka_set_flinch", "gsal.flinch_left[stage] = m;", "gsal.flinch_right[stage] = m;"],
  ["giant_salamanka_boss_load", "giant_salamanka_stage3_attacks[6] = true;", "giant_salamanka_stage3_attacks[1] = true;"],
  ["giant_salamanka_free_bitmap", "giant_salamanka_bitmap = -1;", "giant_salamanka_bitmap = -2;"],
  ["giant_salamanka_check_stage", "frac < 0.3333f", "frac < 0.4f"],
  ["giant_salamanka_ai_idle", "{\n}", "{\n    priority++;\n}"],
  ["giant_salamanka_ai_frame", "ai_move_flags |= 4;", "ai_move_flags |= 8;"],
  ["giant_salamanka_ai_select_action", "e->score = 5.0f;", "e->score = 4.0f;"],
  ["giant_salamanka_get_missile_bone", "(giant_salamanka_missile_tag,", "(giant_salamanka_missile_tag + 1,"],
  ["giant_salamanka_move_has_spell", "giant_salamanka_current_move->spell != -1", "giant_salamanka_current_move->spell != 5"],
  ["giant_salamanka_fire_attack", "SetTimeout(5000)", "SetTimeout(5001)"],
  ["giant_salamanka_move_pushes", "BOSS_ATTACK_PUSH", "BOSS_ATTACK_TRIP"],
  ["giant_salamanka_move_knocks_down", "BOSS_ATTACK_TRIP", "BOSS_ATTACK_PUSH"],
  ["giant_salamanka_target_in_reach", "range_max + 1.0f", "range_max + 1.5f"],
  ["giant_salamanka_stage_attack_enabled", "giant_salamanka_stage2_attacks[index] == true", "giant_salamanka_stage3_attacks[index] == true"],
  // Width mutants: one f64 evaluation of the 64-bit build rounded to f32 early (the trap of rust-port.md). Each must
  // be caught too, or the test could not see a Rust side that evaluates in f32. (The Giant Salamanka's score, distance
  // and cone test only decide a pick, so a rounding difference almost never shows: their width is cargo test's.
  // murod_filter_target's `threat[2] / threat[3] > 0.25f` has none: with a power of two the f32 quotient rounds to
  // 0.25 only when the f64 one equals it, so the two forms always agree, and a width mutant there cannot be caught.)
  ["murod_ai_leap", "k = (t - 73.0f) * (1.0f / 12.0f);", "k = (t - 73.0f) * (float)(1.0f / 12.0f);"],
  ["murod_try_self_heal", "owner->hp / murod_last_health < 0.8f", "(float)(owner->hp / murod_last_health) < 0.8f"],
  ["murod_set_attack_timer", "(int)(frand() * (max_ms - min_ms))", "(int)(float)(frand() * (max_ms - min_ms))"],
  // More of the larger choice functions, one per branch family.
  ["murod_ai_select_action", "murod_cast_spell(8, target);", "murod_cast_spell(7, target);"],
  ["murod_ai_select_action", "murod_leap_timer.SetTimeout(5000);", "murod_leap_timer.SetTimeout(5002);"],
  ["murod_oni_ai_select_action", "murod_oni_current_move = murod_oni_move_3;", "murod_oni_current_move = murod_oni_move_1;"],
  ["murod_oni_ai_select_action", "murod_oni_crowd_timer.SetTimeout(20000);\n        return 3;", "murod_oni_crowd_timer.SetTimeout(20001);\n        return 3;"],
  ["giant_salamanka_ai_select_action", "dist > m->range_min", "dist >= m->range_max"],
  ["giant_salamanka_ai_select_action", "pick = moves[rand() % num_moves];", "pick = moves[(rand() + 1) % num_moves];"],
  ["giant_salamanka_check_stage", "giant_salamanka_stage2_ack = false;", "giant_salamanka_stage2_ack = true;"],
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
const lib = join(out, "libsmall_bosses.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "small_bosses", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(harness, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_SMALL_BOSSES"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_small_bosses.cpp"), join(out, "rust_small_bosses.o"));
// Every function the glue defines except the shims (rs_cb_sb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cb_sb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(harness, "difftest.cpp"), join(out, "difftest.o"));
// The functions the test mocks (difftest.cpp defines them): none may be left to a stub.
const mocked = (spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", testObj], { encoding: "latin1" }).stdout || "")
  .split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1]);
const unitObjs = Object.fromEntries(UNITS.map((u) => [u, compile(unitPath(u), join(out, `${u}.o`))]));

function build(objsOfUnits, tag) {
  const objs = [...objsOfUnits, glueObj, testObj];
  const exe = join(out, `small_bosses-difftest${tag}.exe`);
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
  console.log(`built ${exe} (${stubs} stubs, ${fns} of them functions returning at once, never called by the tested code: build/small_bosses-difftest/stubs.txt)`);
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
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("small_bosses difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
