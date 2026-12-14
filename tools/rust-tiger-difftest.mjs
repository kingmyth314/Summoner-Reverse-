// The differential test of the Rust port's tiger module (2026-12-14, round 3; src/rust/notes/tiger.md): all 50
// functions of the Tiger Rider unit on random fake worlds, the C++ reference body against the Rust export, with
// mocks that log every call into other C++ (floats as bits) and one deterministic generator for frand /
// frand_range / random_direction. See src/rust/pathfinding/src/tiger/difftest.cpp. No game files.
//
//   node tools/rust-tiger-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (100,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/tiger/difftest_root.rs). The unit is
// compiled with RUST_TIGER (its bodies become cpp_<name>), the glue modern/rust_tiger.cpp for the Rust's shims;
// the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public
// names, which call the C++ bodies, win. Game functions and data nothing here defines are generated as stubs (named by a
// first link), as in tools/rust-ghost_rider-difftest.mjs; the stub list is written to the build folder, and none of
// the mocked functions may appear in it (checked). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/tiger-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "tiger-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "unnamed_tiger_0x499e50.cpp");
const harness = join(repo, "src", "rust", "pathfinding", "src", "tiger");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line.
const MUTANTS = [
  ["cmd_tiger_stage", "command_argument_int <= 3", "command_argument_int <= 2"],
  ["cmd_tiger_unlink", "rider->flags |= CF_COMBAT_READY;", "rider->flags |= 0;"],
  ["cmd_tiger_combat", "tiger_combat = true;", "tiger_combat = false;"],
  ["tiger_find_rider", "found = c;", "{ found = c; break; }"],
  ["cmd_tiger_solo", "tiger_set_solo(c);", "tiger_setup_anims(c);"],
  ["tiger_current_move_index", "i < TIGER_NUM_MOVES", "i < TIGER_NUM_MOVES - 1"],
  ["tiger_set_ride_stand_anims", "c->anim_run_hurt = run;", "c->anim_run_hurt = walk;"],
  ["tiger_set_stage1_anims", "c->anim_walk_hurt = walk;", "c->anim_walk_hurt = ready;"],
  ["tiger_set_stage2_anims", "c->anim_stand_hurt = stand;", "c->anim_stand_hurt = -1;"],
  ["tiger_rider_set_flinch", "tiger.flinch_area[0] = tiger.flinch_area[1];", "tiger.flinch_area[0] = tiger.flinch_area[2];"],
  ["tiger_equip_weapon", "tiger_spear_uses_left = 4;", "tiger_spear_uses_left = 3;"],
  ["tiger_swap_weapon", "c->attachments[4].slot = 4;", "c->attachments[4].slot = 5;"],
  ["tiger_setup_anims", "c->attachments[4].slot = 0;", "c->attachments[4].slot = 1;"],
  ["tiger_set_ride_anims", "tiger_target_stage = 2;", "tiger_target_stage = 1;"],
  ["tiger_check_stage", "frac < 0.5f", "frac < 0.4f"],
  ["tiger_pick_wander_point", "dir.y = 0;", "dir.y = 0.5f;"],
  ["tiger_wander_start", "if (tiger_stage == 3)", "if (tiger_stage == 2)"],
  ["tiger_init_move_table", "variation = 0xb9;", "variation = 0xba;"],
  ["tiger_load_anims", "\"tigr_stage2_run\"", "\"tigr_stage2_runx\""],
  ["tiger_reset_b58", "tiger.reposition_failures = 0;", "tiger.reposition_failures = 1;"],
  ["tiger_reset_b50", "tiger.wander_failures = 0;", "tiger.wander_failures = 1;"],
  ["tiger_reset_b54", "tiger.state_b54 = -1;", "tiger.state_b54 = -2;"],
  ["tiger_reset_move_state", "tiger.charge_fired = false;", "tiger.charge_fired = true;"],
  ["tiger_cache_move_b8", "triggers[i].id == 7", "triggers[i].id == 6"],
  ["tiger_boss_load", "tiger.weapon_ready = false;", "tiger.weapon_ready = true;"],
  ["tiger_unload", "item_free(tiger_axe);", "item_free(tiger_weapon);"],
  ["tiger_seat_rider", "\"$sit\"", "\"$sat\""],
  ["tiger_ai_idle", "owner->combat.state = 0;", "owner->combat.state = 1;"],
  ["tiger_threat_find", "return i;", "return i + 1;"],
  ["tiger_pick_target", "q._unk08 = 2;", "q._unk08 = 3;"],
  ["tiger_choose_attack", "frand() > 0.7f", "frand() > 0.6f"],
  ["tiger_path_to_target", "* 0.75f", "* 0.7f"],
  ["tiger_combat_update", "dist <= 0.01f", "dist <= 0.02f"],
  ["tiger_approach_target", "> 4.0f", "> 5.0f"],
  ["tiger_wander_update", "tiger_wander_misses++;", "tiger_wander_misses += 2;"],
  ["tiger_reposition_update", "if (tiger.reposition_failures < 3)", "if (tiger.reposition_failures < 2)"],
  ["tiger_ai_frame", "GetRemainingTime() > 300", "GetRemainingTime() > 200"],
  ["tiger_anim_remap_in", "tiger.remap_slot[i] = 4;", "tiger.remap_slot[i] = 5;"],
  ["tiger_anim_remap_out", "set->weight[i] = tiger.remap_weight[i];", "set->weight[i] = 0.0f;"],
  ["tiger_stage_move_update", "id = 0xb4;", "id = 0xb6;"],
  ["tiger_set_foot_anims", "tiger_target_stage = 3;", "tiger_target_stage = 2;"],
  ["boss_dismount", "m->ai.target = -1;", "m->ai.target = -2;"],
  ["tiger_dismount", "m->ai.target = -1;", "m->ai.target = -2;"],
  ["tiger_script_hook", "{\n}", "{\n    c->flags ^= 1;\n}"],
  ["tiger_move_done_hook", "tiger_spear_uses_left--;", "tiger_spear_uses_left -= 2;"],
  ["tiger_move_in_range", "reach = spells[0x37].distance;", "reach = spells[0x36].distance;"],
  ["tiger_get_attack_range", "tiger_stage == 1 &&", "tiger_stage == 2 &&"],
  ["tiger_restore_ride_anims", "slot = 0x11;", "slot = 0x12;"],
  ["tiger_move_trigger", "move_trigger_mark(7);", "move_trigger_mark(8);"],
  ["tiger_set_solo", "tiger_combat = true;", "tiger_combat = false;"],
  // More of the unsure / non-matching ones, one per branch family.
  ["tiger_combat_update", "tiger.charge_state = 2;", "tiger.charge_state = 3;"],
  ["tiger_combat_update", "m->ai.go_mount_idle();", "m->ai.go_idle();"],
  ["tiger_combat_update", "if (reach < dist)", "if (reach <= dist * 0.999f)"],
  ["tiger_ai_frame", "set_mode(AI_STATE_COMBAT, 0x20);", "set_mode(AI_STATE_COMBAT, 0x21);"],
  ["tiger_ai_frame", "case 0x1e:", "case 0x1d:"],
  ["tiger_anim_remap_in", "tiger.remap_slot[i] = 3;", "tiger.remap_slot[i] = 0;"],
  ["tiger_choose_attack", "SetRandomTimeout(10000, 15000)", "SetRandomTimeout(10000, 15001)"],
  // The charge arithmetic, one value mutant per reach formula and the branch test (advisor, 2026-12-14).
  // (reach = trigger_time * 10.0f -> 9.0f is not caught: that branch has coast > 10 * trigger, and coast < dist when the
  // mount is below its speed cap of 10, so reach < dist either way, and moving the test up keeps it so; the test is inverted instead.)
  ["tiger_combat_update", "if (coast * 0.1f > trigger_time)", "if (coast * 0.1f < trigger_time)"],
  ["tiger_combat_update", "* accel_time * 0.5f + coast;", "* accel_time * 0.4f + coast;"],
  ["tiger_combat_update", "reach = (vmax * vmax - w * w) / (accel * 2.0f);", "reach = (vmax * vmax - w * w) / (accel * 2.5f);"],
  ["tiger_combat_update", "if (disc > 100.0f)", "if (disc > 90.0f)"],
  ["tiger_pick_target", "threat[0] * 3.0f", "threat[0] * 2.0f"],
  ["tiger_pick_target", "float base = base_threat * 0.1f;", "float base = base_threat * 0.2f;"],
  ["tiger_choose_attack", "tiger_cur_move = &tiger_move_table[4];", "tiger_cur_move = &tiger_move_table[3];"],
  // Width mutants: one f64 evaluation of the 64-bit build rounded to f32 early (the trap of rust-port.md). Visible only
  // at the decision boundary (the difftest puts half the charge cases there). A mutant that rounds v * v in disc to f32
  // was not caught in 100,000 cases (2026-12-14): that double rounding changes disc only rarely; tiger.rs's host test
  // charge_reach_branches covers the whole expression's width. The same for tiger_pick_target's weight rounded to f32
  // (phoenix's width mutant): 0 differences in 100,000 cases, dropped; the weights feed only the roll's comparison
  // (host test pick_weight_in_f64).
  ["tiger_combat_update", "float w = vmax - trigger_time * accel;", "float w = vmax - (float)(trigger_time * accel);"],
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
const lib = join(out, "libtiger.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "tiger", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(harness, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_TIGER"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_tiger.cpp"), join(out, "rust_tiger.o"));
// Every function the glue defines except the shims (rs_cb_tg_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cb_tg_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(harness, "difftest.cpp"), join(out, "difftest.o"));
// The functions the test mocks (difftest.cpp defines them): none may be left to a stub.
const mocked = (spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", testObj], { encoding: "latin1" }).stdout || "")
  .split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1]);

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `tiger-difftest${tag}.exe`);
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
  console.log(`built ${exe} (${stubs} stubs, ${fns} of them functions returning at once, never called by the tested code: build/tiger-difftest/stubs.txt)`);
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
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("tiger difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
