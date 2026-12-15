// The differential test of the Rust port's tentacle module (2026-12-15, round 4; src/rust/notes/tentacle.md): all 24
// functions of the Tentacle Beast unit on random fake worlds, with the experimental grab's switch ([Experimental]
// TentacleGrab) on, off and not yet read, the C++ reference body against the Rust export, with mocks that log every call
// into other C++ (floats as bits) and one deterministic generator for frand and SetRandomTimeout. See
// src/rust/pathfinding/src/tentacle/difftest.cpp. No game files.
//
//   node tools/rust-tentacle-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change
// in function NAME (the table below, which covers the 24 functions, the grab's 27 static helpers and the f64
// evaluation spots; never in the source tree), and the test must report differences for the function that runs it
// (the table's third column when NAME is a static helper, reached through its callers). --mutate all runs every mutant
// in turn and prints one line per mutant; exit code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/tentacle/difftest_root.rs). The unit is
// compiled with RUST_TENTACLE (its bodies become cpp_<name>), the glue modern/rust_tentacle.cpp for the Rust's shims;
// the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public
// names, which call the C++ bodies, win. Game functions and data nothing here defines are generated as stubs (named by
// a first link), as in tools/rust-small_bosses-difftest.mjs; the stub list is written to the build folder, and none of
// the mocked functions may appear in it (checked). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/tentacle-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "tentacle-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = ["unnamed_tentacle_beast_0x4c6480"];
const unitPath = (u) => join(src, "game", `${u}.cpp`);
const harness = join(repo, "src", "rust", "pathfinding", "src", "tentacle");

// One deliberate change per function: [function, text in its body, replacement, the tested function whose row must
// show the difference (default: the function itself)]. Applied to the first match after the function's definition line.
const MUTANTS = [
  // the original code (the grab off)
  ["tentacle_beast_ai_select_action", "else if (r < 0.3f)", "else if (r < 0.4f)"],
  ["tentacle_beast_start_grab", "tentacle_beast_grab_ready = 0;", "tentacle_beast_grab_ready = 1;"],
  ["tentacle_beast_ai_grab", "victim->hp * 0.75f", "victim->hp * 0.7f"],
  ["tentacle_beast_start_release", "priority = 99999;", "priority = 9999;"],
  ["tentacle_beast_ai_release", "d * (2.0f / 3.0f)", "d * (2.0f / 3.1f)"],
  ["tentacle_begin_rise", "SetTimeout(7000)", "SetTimeout(7001)"],
  ["tentacle_begin_sink", "t->flags |= TENTACLE_SINKING;", "t->flags |= TENTACLE_RISING;"],
  ["tentacle_beast_boss_load", "get_max_stat(0) - 0.3f;", "get_max_stat(0) - 0.25f;"],
  ["tentacle_beast_unload", "tentacle_beast_loaded = false;", "tentacle_beast_loaded = true;"],
  ["tentacle_beast_ai_idle", "AIS_CLOSE_COMBAT);", "AIS_GET_CLOSE);"],
  ["tentacle_beast_ai_frame", "hold_time = 11.25f;", "hold_time = 11.5f;"],
  ["tentacle_find", "for (i = 0; i < NUM_TENTACLES; i++) {\n        if (tentacle_beast_tentacles[i].character == c)", "for (i = 1; i < NUM_TENTACLES; i++) {\n        if (tentacle_beast_tentacles[i].character == c)"],
  ["tentacle_beast_check_stage", "tentacle_beast_tentacles_lost++;", "tentacle_beast_tentacles_lost += 2;"],
  ["tentacle_beast_tentacle_submerge", "set_combat_mode_goal(false, 1000)", "set_combat_mode_goal(false, 1001)"],
  ["tentacle_beast_tentacle_resurface", "if (0.0f > mark)", "if (0.1f > mark)"],
  ["tentacle_beast_battle_update", "if (alive == 1)", "if (alive == 2)"],
  ["tentacle_beast_cycle_tentacles", "(tentacle_last_cycled + 1) % 4", "(tentacle_last_cycled + 2) % 4"],
  ["tentacle_get_attack_kind", "return 2;", "return 1;"],
  ["tentacle_collect_area_hits", "!(m->flags & CF_HIDDEN)", "!(m->flags & CF_DEAD)"],
  ["tentacle_apply_area_hits", "for (i = 0;", "for (i = 1;"],
  ["tentacle_target_in_reach", "t->move == tentacle_move_1", "t->move == tentacle_move_2"],
  ["tentacle_beast_frame_hook", "r->pos.y += 0.5f;", "r->pos.y += 0.6f;"],
  ["cmd_tentacles", "vector3(2.0f, 2.0f, 2.0f)", "vector3(2.0f, 2.5f, 2.0f)"],
  ["cmd_tentacle_test", "tentacle_test_mode = true;", "tentacle_test_mode = false;"],
  // the experimental grab (the switch on), its static helpers through the functions that call them
  ["exp_tentacle_on", "chance = 100;", "chance = 99;", "tentacle_beast_ai_select_action"],
  ["exp_tentacle_trace", "if (!exp_tentacle_trace_on)", "if (exp_tentacle_trace_on)", "tentacle_beast_ai_grab"],
  ["exp_tentacle_index", "return (int)(t - tentacle_beast_tentacles);", "return (int)(t - tentacle_beast_tentacles) + 1;", "tentacle_beast_frame_hook"],
  ["exp_tentacle_index_ok", "i < NUM_TENTACLES;", "i < NUM_TENTACLES - 1;", "tentacle_beast_frame_hook"],
  ["exp_tentacle_arm_grab_timer", "SetTimeout(EXP_TENTACLE_GRAB_COOLDOWN)", "SetTimeout(EXP_TENTACLE_GRAB_COOLDOWN + 1)", "tentacle_beast_frame_hook"],
  ["exp_tentacle_is_down", "c->hp <= 0.0f", "c->hp < 0.0f", "tentacle_beast_frame_hook"],
  ["exp_tentacle_grabbable", "c->find_move(8, 1) != NULL", "c->find_move(8, 2) != NULL", "tentacle_beast_ai_select_action"],
  ["exp_tentacle_set_anims", "tentacle->anim_ready_hurt = hurt->anim;", "tentacle->anim_ready_hurt = hurt->anim + 1;", "tentacle_beast_frame_hook"],
  ["exp_tentacle_face_level", "fwd.y = 0.0f;", "fwd.y = 0.5f;", "tentacle_beast_frame_hook"],
  ["exp_tentacle_snap_to_nav", "c->pos.y = lift_y;", "c->pos.y = lift_y + 1.0f;", "tentacle_beast_frame_hook"],
  ["exp_tentacle_put_down", "(CF_TENTACLE_HELD & ~CF_HIDDEN)", "(CF_TENTACLE_HELD & ~0x20)", "tentacle_beast_frame_hook"],
  ["exp_tentacle_drop", "lift_y = exp_tentacle_throw_start_y[idx];", "lift_y = exp_tentacle_throw_start_y[idx] + 1.0f;", "tentacle_beast_frame_hook"],
  ["exp_tentacle_pickup_point", "*out = t->pickup_pos;", "*out = t->swipe_pos;", "tentacle_beast_ai_select_action"],
  ["exp_tentacle_flat_distance", "q.y = 0.0f;", "q.y = 1.0f;", "tentacle_beast_ai_select_action"],
  ["exp_tentacle_pick_target", "float best_d = 3.0f;", "float best_d = 4.0f;", "tentacle_beast_ai_select_action"],
  ["exp_tentacle_gate_watchdog", "if (tentacle_beast_grab_ready || tentacle_beast_grab_timer.valid())", "if (tentacle_beast_grab_ready)", "tentacle_beast_ai_select_action"],
  ["exp_tentacle_try_grab", "(game_flags & 2)", "(game_flags & 1)", "tentacle_beast_ai_select_action"],
  ["exp_tentacle_select_action", "t->think_timer.SetRandomTimeout(2500, 5000);", "t->think_timer.SetRandomTimeout(2500, 5001);", "tentacle_beast_ai_select_action"],
  ["exp_tentacle_move_lead_off", "(c->flags & (CF_HIDDEN | CF_DEAD))", "(c->flags & CF_DEAD)", "tentacle_beast_ai_grab"],
  ["exp_tentacle_take_victim", "tentacle->hp * 0.75f", "tentacle->hp * 0.7f", "tentacle_beast_ai_grab"],
  ["exp_tentacle_ai_grab", "move_trigger_fired(7, 0) != 1", "move_trigger_fired(7, 0) == 0", "tentacle_beast_ai_grab"],
  ["exp_tentacle_hold_tick", "v->add_hp(-3.0f", "v->add_hp(-2.0f", "tentacle_beast_ai_frame"],
  ["exp_tentacle_throw_victim", "exp_tentacle_flight_time[idx] = 0.0f;", "exp_tentacle_flight_time[idx] = 0.5f;", "tentacle_beast_ai_release"],
  ["exp_tentacle_ai_release", "move_trigger_fired(8, 0) != 1", "move_trigger_fired(8, 0) == 0", "tentacle_beast_ai_release"],
  ["exp_tentacle_begin_sink", "exp_tentacle_drop(t, \"battle end / sink\");", "exp_tentacle_drop(t, \"battle end\");", "tentacle_begin_sink"],
  ["exp_tentacle_fly", "ray._unk18 = 0.01f;", "ray._unk18 = 0.02f;", "tentacle_beast_frame_hook"],
  ["exp_tentacle_frame_hook", "v->orient.uvec.y * 1.5f", "v->orient.uvec.y * 1.25f", "tentacle_beast_frame_hook"],
  ["tentacle_collect_area_hits", "t->num_hits < 4", "t->num_hits < 3"],
  // Width mutants: one f64 evaluation of the 64-bit build rounded to f32 early (the trap of rust-port.md). Each must
  // be caught too, or the test could not see a Rust side that evaluates in f32. (cmd_tentacles' floor(frand() * 4) has
  // none: the product of a 15-bit fraction and 4 is exact in f32.)
  ["tentacle_beast_boss_load", "owner->hp / (float)owner->get_max_stat(0) - 0.3f", "(float)(owner->hp / (float)owner->get_max_stat(0)) - 0.3f"],
  ["tentacle_beast_boss_load", "t->reach = (owner->pos - t->swipe_pos).len();", "{ vector3 d_ = owner->pos - t->swipe_pos; t->reach = sqrtf((float)(d_.x * d_.x) + (float)(d_.y * d_.y) + (float)(d_.z * d_.z)); }"],
  ["tentacle_beast_tentacle_resurface", "hp / (float)t->character->get_max_stat(0) - 0.3f", "(float)(hp / (float)t->character->get_max_stat(0)) - 0.3f"],
  ["exp_tentacle_throw_victim", "(t->swipe_pos.x - victim->pos.x) * (2.0f / 3.0f)", "(float)(t->swipe_pos.x - victim->pos.x) * (float)(2.0f / 3.0f)", "tentacle_beast_ai_release"],
  ["exp_tentacle_take_victim", "!(d < t->reach + 1.0f)", "!(d < (float)(t->reach + 1.0f))", "tentacle_beast_ai_grab"],
  ["tentacle_beast_frame_hook", "damp = 1.0f - reported_frametime * 0.75f;", "damp = 1.0f - (float)(reported_frametime * 0.75f);"],
  ["tentacle_beast_frame_hook", "t->throw_velocity.y - reported_frametime * t->throw_gravity;", "t->throw_velocity.y - (float)(reported_frametime * t->throw_gravity);"],
  ["exp_tentacle_fly", "r->pos.y < floor_y - EXP_TENTACLE_FALL_LIMIT", "r->pos.y < (float)(floor_y - EXP_TENTACLE_FALL_LIMIT)", "tentacle_beast_frame_hook"],
  ["exp_tentacle_frame_hook", "p.x -= v->orient.uvec.x * 1.5f;", "p.x -= (float)(v->orient.uvec.x * 1.5f);", "tentacle_beast_frame_hook"],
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
const lib = join(out, "libtentacle.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "tentacle", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(harness, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_TENTACLE"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_tentacle.cpp"), join(out, "rust_tentacle.o"));
// Every function the glue defines except the shims (rs_tentacle_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_tentacle_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(harness, "difftest.cpp"), join(out, "difftest.o"));
// The functions the test mocks (difftest.cpp defines them): none may be left to a stub.
const mocked = (spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", testObj], { encoding: "latin1" }).stdout || "")
  .split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1]);
const unitObjs = Object.fromEntries(UNITS.map((u) => [u, compile(unitPath(u), join(out, `${u}.o`))]));

function build(objsOfUnits, tag) {
  const objs = [...objsOfUnits, glueObj, testObj];
  const exe = join(out, `tentacle-difftest${tag}.exe`);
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
  console.log(`built ${exe} (${stubs} stubs, ${fns} of them functions returning at once, never called by the tested code: build/tentacle-difftest/stubs.txt)`);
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
  const row = new RegExp(`^\\s+${m[3] || m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("tentacle difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}${m[3] ? ` (via ${m[3]})` : ""}: ${row ? `${row[2]} differences in ${row[1]} calls of ${m[3] ? "that" : "it"}` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
