// The differential test of the Rust port's evil_joseph module (2026-12-15, round 4; src/rust/notes/evil_joseph.md):
// all 26 ported functions of the Evil Joseph unit and the cutscene camera unit on random fake worlds, the C++ reference
// body against the Rust export, with mocks that log every call into other C++ (floats as bits) and one deterministic
// generator for frand / rand. See src/rust/pathfinding/src/evil_joseph/difftest.cpp. No game files.
//
//   node tools/rust-evil_joseph-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit holding NAME is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (100,000 cases each) and prints one line per mutant; exit
// code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/evil_joseph/difftest_root.rs). The units are
// compiled with RUST_EVIL_JOSEPH (their bodies become cpp_<name>), the glue modern/rust_evil_joseph.cpp for the Rust's
// shims; the glue object's functions other than the shims (rs_evil_joseph_cb_*) are renamed (llvm-objcopy
// --redefine-sym) so the test's own public names, which call the C++ bodies, win. Game functions and data nothing here
// defines are generated as stubs (named by a first link), as in tools/rust-small_bosses-difftest.mjs; the stub list is
// written to the build folder, and none of the mocked functions may appear in it (checked). The exe is linked at
// image base 0x400000 and not large-address aware, as tools/link-build.mjs links the game: the camera shot's key
// pointers are 4-byte PTR32 fields in the 64-bit build, so the key pools must lie below 4 GB. Needs CLANG_DIR
// (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/evil_joseph-difftest. Exit code: the
// test's (0 = no difference).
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
const out = join(repo, "build", "evil_joseph-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = ["unnamed_evil_joseph_0x4c3470", "unnamed_cutscene_camera_0x493e50"];
const unitPath = (u) => join(src, "game", `${u}.cpp`);
const harness = join(repo, "src", "rust", "pathfinding", "src", "evil_joseph");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line, in the unit that defines it.
const MUTANTS = [
  // Evil Joseph
  ["cmd_darkjo_combat", "evil_joseph_combat_enabled = true;", "evil_joseph_combat_enabled = false;"],
  ["evil_joseph_spawn_helpers", "c->set_ai_active(0);", "c->set_ai_active(1);"],
  ["evil_joseph_boss_load", "evil_joseph_248b9a8 = 1;", "evil_joseph_248b9a8 = 2;"],
  ["evil_joseph_find_teleports", "numbers[3] = 5;", "numbers[3] = 4;"],
  ["evil_joseph_init_move_tables", "evil_joseph_move_7 = &evil_joseph_moves[0][7];", "evil_joseph_move_7 = &evil_joseph_moves[0][6];"],
  ["evil_joseph_unload", "evil_joseph_loaded = false;", "evil_joseph_loaded = true;"],
  ["evil_joseph_ai_idle", "evil_joseph_248bcec = -1;", "evil_joseph_248bcec = -2;"],
  ["evil_joseph_ai_frame", "combat_melee_attack(target);", "combat_close_in(target);"],
  ["evil_joseph_cast_special", "c->perform_spell_cast(spell, false);", "c->perform_spell_cast(spell, true);"],
  ["evil_joseph_ai_select_action", "frac < 0.6f", "frac < 0.65f"],
  ["boss_target_list_find", "return i;", "return i + 1;"],
  ["evil_joseph_set_attack_timer", "min_ms + (int)", "min_ms + 1 + (int)"],
  ["evil_joseph_pick_helper_summon", "frand_range(4.0f, 8.0f)", "frand_range(4.0f, 8.5f)"],
  ["evil_joseph_check_stage", "> 0.0001f", "> 0.0002f"],
  ["evil_joseph_check_stage_b", "{\n}", "{\n    priority++;\n}"],
  ["boss_resurrect_full", "c->instance->process(0.0f, false, 0);", "c->instance->process(0.0f, true, 0);"],
  ["evil_joseph_fire_attack", "evil_joseph_resurrect_count++;", "evil_joseph_resurrect_count += 2;"],
  ["evil_joseph_filter_target", "* 0.9f >", "* 0.91f >"],
  ["evil_joseph_get_attack_move_id", "return evil_joseph_current_move->variation;", "return evil_joseph_current_move->spell;"],
  ["evil_joseph_destroy_effects", "fx->kind == 8", "fx->kind == 7"],
  // the camera sequences
  ["get_state", "return state;", "return state + 1;"],
  ["read_track", "* 16383.0f", "* 16384.0f"],
  ["sample", "int time = (int)(t * CAM_TICKS_PER_SECOND);", "int time = (int)(t * 4801.0f);"],
  ["time_left", "- elapsed;", "+ elapsed;"],
  ["advance", "tcb_ease(t, 0.25f, 0.25f)", "tcb_ease(t, 0.25f, 0.3f)"],
  ["cutscene_camera_tracks_clear", "cutscene_cam_keys12_count = 0;", "cutscene_cam_keys12_count = 1;"],
  // More of the larger choice functions, one per branch family.
  ["evil_joseph_ai_select_action", "evil_joseph_attack_move_id = 2;", "evil_joseph_attack_move_id = 3;"],
  ["evil_joseph_ai_select_action", "evil_joseph_set_attack_timer(20000, 30000);", "evil_joseph_set_attack_timer(20000, 30001);"],
  ["evil_joseph_pick_helper_summon", "tries < 5", "tries < 4"],
  ["read_track", "* 2.54f", "* 2.55f"],
  // Width mutants: one f64 evaluation of the 64-bit build rounded to f32 early (the trap of rust-port.md). Each must
  // be caught too, or the test could not see a Rust side that evaluates in f32.
  ["evil_joseph_set_attack_timer", "(int)(frand() * (max_ms - min_ms))", "(int)(float)(frand() * (max_ms - min_ms))"],
  ["evil_joseph_filter_target", "boss->info->fov_range * 0.9f > t->dist", "(float)(boss->info->fov_range * 0.9f) > t->dist"],
  ["evil_joseph_pick_helper_summon", "(float)sqrt(dd + dz * dz) < 4.0f", "(float)sqrt((float)(dd + dz * dz)) < 4.0f"],
  ["read_track", "base = (int)(d * CAM_TICKS_PER_SECOND);", "base = (int)(float)(d * CAM_TICKS_PER_SECOND);"],
  ["sample", "(float)(unsigned int)(timeGetTime() - sequence_start_time) * 0.001f + cutscene_time_offset",
    "(float)((float)(unsigned int)(timeGetTime() - sequence_start_time) * 0.001f) + cutscene_time_offset"],
  ["time_left", "blend_out + blend_in + hold - elapsed", "(float)(blend_out + blend_in) + hold - elapsed"],
  ["advance", "orient.set_from_angles(p0 * u + p1 * w,", "orient.set_from_angles((float)(p0 * u) + p1 * w,"],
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
const lib = join(out, "libevil_joseph.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "evil_joseph", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(harness, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_EVIL_JOSEPH"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_evil_joseph.cpp"), join(out, "rust_evil_joseph.o"));
// Every function the glue defines except the shims (rs_evil_joseph_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_evil_joseph_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(harness, "difftest.cpp"), join(out, "difftest.o"));
// The functions the test mocks (difftest.cpp defines them): none may be left to a stub.
const mocked = (spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", testObj], { encoding: "latin1" }).stdout || "")
  .split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1]);
const unitObjs = Object.fromEntries(UNITS.map((u) => [u, compile(unitPath(u), join(out, `${u}.o`))]));

// Not large-address aware, no high-entropy ASLR (as link-build.mjs patches the game's exe): everything below 4 GB.
function patchPe(exe) {
  const pe = readFileSync(exe), at = pe.readUInt32LE(0x3c);
  pe.writeUInt16LE(pe.readUInt16LE(at + 0x16) & ~0x20, at + 0x16);
  pe.writeUInt16LE(pe.readUInt16LE(at + 24 + 70) & ~0x20, at + 24 + 70);
  writeFileSync(exe, pe);
}

function build(objsOfUnits, tag) {
  const objs = [...objsOfUnits, glueObj, testObj];
  const exe = join(out, `evil_joseph-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-Wl,--image-base,0x400000",
    "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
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
  patchPe(exe);
  return { exe, stubs: stubs.length, fns: fns.length, fnList: fns };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs, fns, fnList } = build(Object.values(unitObjs), "");
  console.log(`built ${exe} (${stubs} stubs, ${fns} of them functions returning at once, never called by the tested code: build/evil_joseph-difftest/stubs.txt)`);
  if (args.includes("--stubs")) console.log(fnList.join("\n"));
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1"), ...(args.includes("--trace") ? ["trace"] : [])], { stdio: "inherit" });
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
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("evil_joseph difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
