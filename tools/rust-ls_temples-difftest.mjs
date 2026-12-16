// The differential test of the Rust port's ls_temples module (round 6, 2026-12-16; src/rust/notes/ls_temples.md):
// all 43 ported functions of the palace and temple interior level scripts (game/level_script_lpalaceint.cpp,
// _lpalaceint02.cpp, _templeint2.cpp, _temple_inside.cpp) on random fake worlds, the C++ reference body against the
// Rust export, with mocks that log every call into other C++ (floats in hex) and one seeded generator. Each hook is
// followed by the cutscene continuations it passed, so the cutscene ends run too. See
// src/rust/pathfinding/src/ls_temples/tracetest.cpp. No game files.
//
//   node tools/rust-ls_temples-difftest.mjs [--cases N (20000)] [--seed S (1)] [--naive] [--no-run] [--mutate NAME|all]
//
// --naive builds the Rust with `--cfg lt_naive_f32` (the Black Knights' revive roll in f32: the "obvious" port), the
// negative control of the one float expression: it must report differences.
// --mutate NAME: the per-function negative control. The C++ unit defining NAME is copied into the build folder with
// one deliberate one-line change in that function (the table below; never in the source tree), and the test must
// report differences. --mutate all runs every mutant in turn and prints one line per mutant; exit code 0 only if
// every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/ls_temples/difftest_root.rs). The units and
// the glue modern/rust_ls_temples.cpp are compiled with RUST_LS_TEMPLES and RUST_LS_TEMPLES_CHECK (the units' bodies
// become cpp_<name>; the C++ sneak frame calls the glue's compared guard_in_group). Game functions and data nothing
// here defines are generated as stubs (named by a first link); none of the mocked functions may be among them
// (checked). The exe is linked at image base 0x400000 and not large-address aware, as tools/link-build.mjs links the
// game: dialogue_action's name is a 4-byte PTR32 field in the 64-bit build. Needs CLANG_DIR (llvm-mingw) and rustc
// with the x86_64-pc-windows-gnullvm target. Output: build/ls_temples-difftest. Exit code: the test's (0 = no
// difference and every Rust function called).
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
const naive = args.includes("--naive");
const out = join(repo, "build", "ls_temples-difftest" + (naive ? "-naive" : ""));
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = ["level_script_lpalaceint", "level_script_lpalaceint02", "level_script_templeint2", "level_script_temple_inside"];
const unitPath = (u) => join(src, "game", `${u}.cpp`);
const harness = join(repo, "src", "rust", "pathfinding", "src", "ls_temples");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line, in the unit that defines it.
const MUTANTS = [
  // level_script_templeint2.cpp
  ["ls_templeint2_init", "game_stage_set(0x15)", "game_stage_set(0x14)"],
  ["ls_templeint2_frame", "\"Nar-TempleAct4\"", "\"Nar-TempleAct5\""],
  ["ls_templeint2_act4_cs_end", "\"T-CRoom-L0WoodDoor02\", true", "\"T-CRoom-L0WoodDoor02\", false"],
  ["ls_templeint2_machival_intro_cs_end", "\"Evil Urath\", 2", "\"Evil Urath\", 3"],
  ["lsf_urath_killed", "\"Machival-Trans1\"", "\"Machival-Trans3\""],
  ["ls_templeint2_machival_trans1_cs_end", "evil_joseph_combat_enabled = true", "evil_joseph_combat_enabled = false"],
  ["lsf_joseph_killed", "evil_joseph_destroy_effects();", ";"],
  ["ls_templeint2_machival_trans2_cs_end", "machival_combat_enabled = true", "machival_combat_enabled = false"],
  ["lsf_mach_killed", "\"Black Knight#5\"", "\"Black Knight#4\""],
  ["ls_templeint2_machival_death_cs_end", "fx_end_owned(c->handle, false)", "fx_end_owned(c->handle, true)"],
  ["ls_templeint2_enter_forge", "\"$end2trig\", 5.0f", "\"$end2trig\", 6.0f"],
  ["ls_templeint2_enter_forge_cs_end", "\"End1-Montage\"", "\"End1-Montagx\""],
  ["goto_credits", "gameseq_set_state(9)", "gameseq_set_state(8)"],
  ["ls_templeint2_black_knight_revive", "knight->get_max_stat(0)", "knight->get_max_stat(1)"],
  ["ls_templeint2_use", "\"End2-LeaveTemple\"", "\"End2-LeaveTemplx\""],
  ["ls_templeint2_leave_temple_cs_end", "\"End2-Montage\"", "\"End2-Montagx\""],
  // level_script_lpalaceint02.cpp
  ["ls_lpalaceint02_init", "game_stage_set(0x10)", "game_stage_set(0x11)"],
  ["ls_lpalaceint02_frame", "\"Sornehan\", 10.0f", "\"Sornehan\", 11.0f"],
  ["ls_lpalaceint02_sg_intro_cs_end", "script_npc_send_go(\"Galienne\")", "script_npc_send_go(\"Galiennx\")"],
  ["ls_lpalaceint02_leave", ">= 0x11", ">= 0x12"],
  ["ls_lpalaceint02_use", "\"worldmap1\"", "\"worldmap2\""],
  // level_script_lpalaceint.cpp
  ["ls_lpalaceint_init", "ls_lpalaceint_remark_stage = 0;", "ls_lpalaceint_remark_stage = 1;"],
  ["ls_lpalaceint_frame", "\"$kingtrig\", 3.0f", "\"$kingtrig\", 4.0f"],
  ["ls_lpalaceint_sneak_frame", "ls_lpalaceint_guard_servant_lines[r % 5]", "ls_lpalaceint_guard_servant_lines[r % 4]"],
  ["ls_lpalaceint_guard_in_group", "count = upper ? 4 : 7;", "count = upper ? 3 : 7;"],
  ["ls_lpalaceint_sneak_remark", "XSTR(\"So where's Yago?\", 533), 3.0f", "XSTR(\"So where's Yago?\", 533), 3.5f"],
  ["lsf_lpalaceint_talked_to_joe", "script_npc_talk(\"Joseph#npc\")", "script_npc_talk(\"Joseph#np\")"],
  ["ls_lpalaceint_king_meeting_aoqi_cs_end", "\"King Bellias\", 1", "\"King Bellias\", 2"],
  ["ls_lpalaceint_meeting_with_yago_cs_end", "level_entry_point = 3;", "level_entry_point = 4;"],
  ["ls_lpalaceint_king_audience_b_cs_end", "level_entry_point = 3;", "level_entry_point = 2;"],
  ["ls_lpalaceint_talk_to_king", "\"King Bellias\"", "\"King Bellia\""],
  ["ls_lpalaceint_action", "xp = 200;", "xp = 250;"],
  ["ls_lpalaceint_use", "\"lenele1e\"", "\"lenele1f\""],
  // level_script_temple_inside.cpp
  ["ls_templeint_init", "game_stage_set(8)", "game_stage_set(9)"],
  ["ls_templeint_frame", "\"UrathMyth2c\"", "\"UrathMyth2C\""],
  ["ls_templeint_urathmyth_cs_end", "\"Hierophant\", 1", "\"Hierophant\", 2"],
  ["ls_templeint_tiger_intro_cs_end", "tiger_combat = true;", "tiger_combat = false;"],
  ["ls_templeint_tiger_dismount_cs_end", "tiger_stage_trigger = true;", "tiger_stage_trigger = false;"],
  ["ls_templeint_tiger_escape_cs_end", "\"WarHorse1#1\"", "\"WarHorse1#2\""],
  ["ls_templeint_act2_outro_cs_end", "level_entry_point = 1;", "level_entry_point = 2;"],
  ["ls_templeint_eavesdropping_cs_end", "\"Pijian\"", "\"Pijiax\""],
  ["ls_templeint_action", "ls_templeint_play_urathmyth2b = true;", "ls_templeint_play_urathmyth2c = true;"],
  ["ls_templeint_use", "\"lenele1c\"", "\"lenele1d\""],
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
const lib = join(out, "libls_temples.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ls_temples", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", ...(naive ? ["--cfg", "lt_naive_f32"] : []),
  "-o", lib, join(harness, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_LS_TEMPLES", "RUST_LS_TEMPLES_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_ls_temples.cpp"), join(out, "rust_ls_temples.o"));
const testObj = compile(join(harness, "tracetest.cpp"), join(out, "tracetest.o"));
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
  const exe = join(out, `ls_temples-tracetest${tag}.exe`);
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
  console.log(`built ${exe} (${stubs} stubs, ${fns} of them functions returning at once: build/ls_temples-difftest/stubs.txt)`);
  if (args.includes("--stubs")) console.log(fnList.join("\n"));
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "20000"), opt("--seed", "1")], { stdio: "inherit" });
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
  const r = spawnSync(exe, [opt("--cases", "20000"), opt("--seed", "1")], { encoding: "latin1" });
  const text = (r.stdout || "") + (r.stderr || "");
  const total = /: (\d+) differences;/.exec(text);
  const check = /compared on the way: (\d+) calls, (\d+) differences/.exec(text);
  const caught = total && (Number(total[1]) > 0 || (check && Number(check[2]) > 0));
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${total ? `${total[1]} differing cases` : `no result (exit ${r.status})`}` +
    `${check && Number(check[2]) ? `, ${check[2]} check-wrapper differences` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
