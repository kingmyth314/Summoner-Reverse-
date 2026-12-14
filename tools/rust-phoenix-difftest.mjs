// The differential test of the Rust port's phoenix module (2026-12-13, round 2; src/rust/notes/phoenix.md): all 38
// functions of the Phoenix Rider unit on random fake worlds, the C++ reference body against the Rust export, with
// mocks that log every call into other C++ (floats as bits) and one deterministic generator for frand /
// frand_range / random_direction. See src/rust/pathfinding/src/phoenix/difftest.cpp. No game files.
//
//   node tools/rust-phoenix-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (100,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/phoenix/difftest_root.rs). The unit is
// compiled with RUST_PHOENIX (its bodies become cpp_<name>), the glue modern/rust_phoenix.cpp for the Rust's shims;
// the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public
// names, which call the C++ bodies, win. Game functions and data nothing here defines are generated as stubs (named by a
// first link), as in tools/rust-ghost_rider-difftest.mjs; the stub list is written to the build folder, and none of
// the mocked functions may appear in it (checked). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/phoenix-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "phoenix-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "unnamed_phoenix_0x497ac0.cpp");
const harness = join(repo, "src", "rust", "pathfinding", "src", "phoenix");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line.
const MUTANTS = [
  ["cmd_phoenix_stage", "command_argument_int <= 3", "command_argument_int <= 2"],
  ["cmd_phoenix_unlink", "c->flags |= CF_COMBAT_READY;", "c->flags |= 0;"],
  ["phoenix_find_rider", "found = c;", "{ found = c; break; }"],
  ["cmd_phoenix_solo", "phoenix_set_solo(c);", "phoenix_setup_anims(c);"],
  ["cmd_phoenix_combat", "phoenix_combat = true;", "phoenix_combat = false;"],
  ["phoenix_set_dive_point", "* 0.5f", "* 0.25f"],
  ["phoenix_reposition_update", "hi = 20.0f;", "hi = 21.0f;"],
  ["phoenix_wander_update", "phoenix_timer_c4_set_random(5000, 10000);", "phoenix_timer_c4_set_random(5000, 10001);"],
  ["phoenix_timer_c4_set_random", "+ lo);", "+ lo + 1);"],
  ["phoenix_end_move_3a", "SetTimeout(20000)", "SetTimeout(20001)"],
  ["phoenix_end_move_3b", "phoenix_timer_cc.invalidate();", "phoenix_timer_cc.SetTimeout(0);"],
  ["phoenix_seat_rider", "\"$sit\"", "\"$sat\""],
  ["phoenix_boss_load", "owner->attachments[0].slot = 0;", "owner->attachments[0].slot = 1;"],
  ["phoenix_rider_set_flinch", "phoenix.flinch_area[2] = phoenix.flinch_area[1];", "phoenix.flinch_area[2] = phoenix.flinch_area[0];"],
  ["phoenix_set_stage1_anims", "c->anim_tripped_liedown = -1;", "c->anim_tripped_liedown = -2;"],
  ["phoenix_setup_anims_wrapper", "phoenix_setup_anims(c);", "phoenix_set_stage1_anims(c);"],
  ["phoenix_setup_anims", "\"tripped_liedown\"", "\"tripped_liedownx\""],
  ["phoenix_unload", "phoenix_loaded = false;", "phoenix_loaded = true;"],
  ["phoenix_ai_idle", "owner->combat.state = 0;", "owner->combat.state = 1;"],
  ["phoenix_choose_attack", "phoenix_cur_attack = phoenix_move_s2_1;", "phoenix_cur_attack = phoenix_move_s2_0;"],
  ["phoenix_timer_c0_set_random", "+ lo);", "+ hi);"],
  ["phoenix_pick_weighted_move", "w *= 1.2f;", "w *= 1.25f;"],
  ["phoenix_threat_find", "return i;", "return i + 1;"],
  ["phoenix_ai_frame", "flags |= 0x10;", "flags |= 0x20;"],
  ["phoenix_stage_transition_move", "* 0.5f;", "* 0.6f;"],
  ["phoenix_check_stage", "frac < 0.66f", "frac < 0.6f"],
  ["phoenix_get_attack_range", "*out = a->range_max;", "*out = a->range_min;"],
  ["phoenix_cast_special", "c->ai.cast_point = phoenix_dive_point;", "c->ai.cast_point = c->pos;"],
  ["phoenix_special_strike", "* 1000.0f", "* 999.0f"],
  ["phoenix_select_ranged_move", "0, 4, true", "0, 3, true"],
  ["phoenix_anim_remap_in", "phoenix.remap_slot[i] = 4;", "phoenix.remap_slot[i] = 5;"],
  ["phoenix_anim_remap_out", "set->weight[i] = phoenix.remap_weight[i];", "set->weight[i] = 0.0f;"],
  ["phoenix_set_foot_anims", "phoenix_target_stage = 3;", "phoenix_target_stage = 2;"],
  ["phoenix_script_hook", "{\n}", "{\n    c->flags ^= 1;\n}"],
  ["phoenix_dismount", "m->ai.target = -1;", "m->ai.target = -2;"],
  ["phoenix_set_ride_anims", "phoenix_has_rider = true;", "phoenix_has_rider = false;"],
  ["phoenix_set_solo", "phoenix_stage = 3;", "phoenix_stage = 2;"],
  ["phoenix_evaluate_target", "2.5f", "2.0f"],
  // Width mutants: one f64 evaluation of the 64-bit build rounded to f32 early (the trap of rust-port.md). Each must
  // be caught too, or the test could not see a Rust side that evaluates in f32.
  ["phoenix_pick_weighted_move", "w = base - (phoenix_threat_table[k].threat[0] * 3.0f + phoenix_threat_table[k].threat[1]);",
   "w = base - (float)(phoenix_threat_table[k].threat[0] * 3.0f + phoenix_threat_table[k].threat[1]);"],
  ["phoenix_pick_weighted_move", "threat_sum -= phoenix_threat_table[k].threat[0] + phoenix_threat_table[k].threat[1];",
   "threat_sum -= (float)(phoenix_threat_table[k].threat[0] + phoenix_threat_table[k].threat[1]);"],
  ["phoenix_timer_c0_set_random", "(int)(frand() * (hi - lo))", "(int)(float)(frand() * (hi - lo))"],
  // More of the unsure phoenix_choose_attack, one per branch family (the first mutant above is stage 2's melee path).
  ["phoenix_choose_attack", "phoenix_cur_attack = phoenix_move_s1_1;", "phoenix_cur_attack = phoenix_move_s1_2;"],
  ["phoenix_choose_attack", "lo = 5000;", "lo = 5001;"],
  ["phoenix_choose_attack", "phoenix.pending_submode = 0x3b;", "phoenix.pending_submode = 0x3a;"],
  ["phoenix_choose_attack", "phoenix_cur_attack = phoenix_move_s3_2;", "phoenix_cur_attack = phoenix_move_s3_1;"],
  ["phoenix_choose_attack", "phoenix_dive_point = owner->pos;", "phoenix_dive_point = owner->centre_offset;"],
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
const lib = join(out, "libphoenix.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "phoenix", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(harness, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_PHOENIX"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_phoenix.cpp"), join(out, "rust_phoenix.o"));
// Every function the glue defines except the shims (rs_cb_px_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cb_px_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(harness, "difftest.cpp"), join(out, "difftest.o"));
// The functions the test mocks (difftest.cpp defines them): none may be left to a stub.
const mocked = (spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", testObj], { encoding: "latin1" }).stdout || "")
  .split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1]);

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `phoenix-difftest${tag}.exe`);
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
  return { exe, stubs: stubs.length, fns: fns.length };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs, fns } = build(unitPath, "");
  console.log(`built ${exe} (${stubs} stubs, ${fns} of them functions returning at once, never called by the tested code: build/phoenix-difftest/stubs.txt)`);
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
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("phoenix difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
