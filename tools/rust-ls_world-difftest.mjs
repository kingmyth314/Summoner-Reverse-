// The differential test of the Rust port's ls_world module (round 6, 2026-12-16; src/rust/notes/ls_world.md): the
// trace test src/rust/pathfinding/src/ls_world/tracetest.cpp. Every one of the module's 51 functions, C++ (the seven
// units game/level_script_worldmap.cpp, _rand_forest01, _rand_hills01, _rand_forestnite1, _rand_desert, _khosanistrng,
// _khosanilab2 under RUST_LS_WORLD) against Rust, on logging mocks of every game function they call, from random start
// states; the call logs, return values and end states must be equal. A tenth of the cases go through the glue's check
// wrapper (src/decomp/modern/rust_ls_world.cpp with RUST_LS_WORLD_CHECK) for the nine compared entries. No game files.
//
//   node tools/rust-ls_world-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control per function. The function's unit is copied into the build folder with one
// deliberate one-line change in that function (never in the source tree), the test is rebuilt with the copy and run,
// and the function's row must show differences. --mutate all runs the 51 mutants in turn (20,000 cases each) and
// prints one line per mutant; exit code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/ls_world/difftest_root.rs). The game functions
// and data the units and the glue refer to but the test does not mock are generated as stubs (named by a first link):
// a `ret` per function, 64 KiB of zeros per data symbol. Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/ls_world-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "ls_world-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const game = join(src, "game");
const UNITS = ["worldmap", "rand_forest01", "rand_hills01", "rand_forestnite1", "rand_desert", "khosanistrng", "khosanilab2"];

// [row label (the test's), unit, function as defined in the unit, text in its body, replacement]. The replacement goes
// on the first match after the function's definition line.
const MUTANTS = [
  ["wm_init", "worldmap", "ls_worldmap1_init", "SetTimeout(20000)", "SetTimeout(20001)"],
  ["wm_setup_lenele", "worldmap", "ls_worldmap1_setup_lenele", "game_stage_get() >= 7", "game_stage_get() >= 8"],
  ["wm_setup_masad", "worldmap", "ls_worldmap1_setup_masad", "game_stage_get() >= 9", "game_stage_get() >= 10"],
  ["wm_setup_iona", "worldmap", "ls_worldmap1_setup_iona", "game_stage_get() >= 16", "game_stage_get() >= 17"],
  ["wm_setup_ikaemos", "worldmap", "ls_worldmap1_setup_ikaemos", "\"got_ikaemos_map\"", "\"got_ikaemos_mapX\""],
  ["wm_setup_khosani", "worldmap", "ls_worldmap1_setup_khosani", "game_stage_get() >= 20", "game_stage_get() >= 21"],
  ["wm_setup_jadetemple", "worldmap", "ls_worldmap1_setup_jadetemple", "game_stage_get() >= 14", "game_stage_get() >= 15"],
  ["wm_setup_wolong", "worldmap", "ls_worldmap1_setup_wolong", "game_stage_get() >= 13", "game_stage_get() >= 12"],
  ["wm_setup_liangshan", "worldmap", "ls_worldmap1_setup_liangshan", "game_stage_get() >= 13", "game_stage_get() >= 12"],
  ["wm_frame", "worldmap", "ls_worldmap1_frame", "level_entry_point = 1;", "level_entry_point = 2;"],
  ["wm_roll_encounter", "worldmap", "ls_worldmap1_roll_encounter", "SetTimeout(10000)", "SetTimeout(10001)"],
  ["wm_pick_early", "worldmap", "ls_worldmap1_pick_encounter_early", "strcpy(level_script_name, \"rand-hillsnite01\");", "strcpy(level_script_name, \"rand-hillsnite02\");"],
  ["wm_nearest_hills", "worldmap", "ls_worldmap1_nearest_hills_nav", "float best = 10000.0f;", "float best = 10001.0f;"],
  ["wm_nearest_forest", "worldmap", "ls_worldmap1_nearest_forest_nav", "float best = 10000.0f;", "float best = 10001.0f;"],
  ["wm_nearest_grass", "worldmap", "ls_worldmap1_nearest_grass_nav", "float best = 10000.0f;", "float best = 10001.0f;"],
  ["wm_pick_stage4", "worldmap", "ls_worldmap1_pick_encounter_stage4", "\"rand-hills01_v2\"", "\"rand-hills01_v9\""],
  ["wm_pick_stage9", "worldmap", "ls_worldmap1_pick_encounter_stage9", "strcat(level_script_name, \"_v2\");", "strcat(level_script_name, \"_v8\");"],
  ["wm_nearest_desert", "worldmap", "ls_worldmap1_nearest_desert_nav", "float best = 10000.0f;", "float best = 10001.0f;"],
  ["wm_nearest_orenian", "worldmap", "ls_worldmap1_nearest_orenian_nav", "float best = 10000.0f;", "float best = 10001.0f;"],
  ["wm_pick_stage15", "worldmap", "ls_worldmap1_pick_encounter_stage15", "\"rand-icelandnite01_v2\"", "\"rand-icelandnite01_v9\""],
  ["wm_leave", "worldmap", "ls_worldmap1_leave", "set_speed_scale(cur_character->run_speed, false)", "set_speed_scale(cur_character->run_speed, true)"],
  ["cmd_iw", "worldmap", "cmd_iw", "ls_worldmap1_init();", ";"],
  ["cmd_random_encounters", "worldmap", "cmd_random_encounters", "\"%s is %s\\n\"", "\"%s is: %s\\n\""],
  ["f01_init", "rand_forest01", "ls_rand_forest01_init", "\"rand-forest01_v6\"", "\"rand-forest01_v7\""],
  ["f01_frame", "rand_forest01", "ls_rand_forest01_frame", "\"jadetemple_v2\"", "\"jadetemple_v3\""],
  ["f01_intro_cs_end", "rand_forest01", "ls_rand_forest01_serpent_intro_cs_end", "serpent_combat = true;", "serpent_combat = false;"],
  ["f01_dismount_cs_end", "rand_forest01", "ls_rand_forest01_serpent_dismount_cs_end", "serpent_stage_trigger = true;", "serpent_stage_trigger = false;"],
  ["f01_escape_cs_end", "rand_forest01", "ls_rand_forest01_serpent_escape_cs_end", "\"serpent_killed2\"", "\"serpent_killed3\""],
  ["f01_action", "rand_forest01", "ls_rand_forest01_action", "\"EnterTome\"", "\"EnterTomb\""],
  ["h01_init", "rand_hills01", "ls_rand_hills01_init", "game_stage_set(6);", "game_stage_set(7);"],
  ["h01_frame", "rand_hills01", "ls_rand_hills01_frame", "\"PHNX-Intro\"", "\"PHNX-Intro2\""],
  ["h01_intro_cs_end", "rand_hills01", "ls_rand_hills01_phoenix_intro_cs_end", "phoenix_combat = true;", "phoenix_combat = false;"],
  ["h01_dismount_cs_end", "rand_hills01", "ls_rand_hills01_phoenix_dismount_cs_end", "phoenix_stage_trigger = true;", "phoenix_stage_trigger = false;"],
  ["h01_escape_cs_end", "rand_hills01", "ls_rand_hills01_phoenix_escape_cs_end", "\"phoenix_killed2\"", "\"phoenix_killed3\""],
  ["h01_goto_khosani", "rand_hills01", "ls_rand_hills01_goto_khosanistrng", "level_entry_point = 1;", "level_entry_point = 2;"],
  ["h01_action", "rand_hills01", "ls_rand_hills01_action", "\"GotoKhosani\"", "\"GotoKhosanj\""],
  ["fn1_init", "rand_forestnite1", "ls_rand_forestnite1_init", "game_stage_set(4);", "game_stage_set(5);"],
  ["fn1_frame", "rand_forestnite1", "ls_rand_forestnite1_frame", "ghost_minions_deactivate();", ";"],
  ["fn1_intro_cs_end", "rand_forestnite1", "ls_rand_forestnite1_ghost_intro_cs_end", "ghost_combat_enabled = true;", "ghost_combat_enabled = false;"],
  ["fn1_dismount_cs_end", "rand_forestnite1", "ls_rand_forestnite1_ghost_dismount_cs_end", "ghost_dismount_done = true;", "ghost_dismount_done = false;"],
  ["fn1_escape_cs_end", "rand_forestnite1", "ls_rand_forestnite1_ghost_escape_cs_end", "\"ghost_killed2\"", "\"ghost_killed3\""],
  ["desert_init", "rand_desert", "ls_rand_desert_init", "\"rand-desert\"", "\"rand-desert2\""],
  ["ks_init", "khosanistrng", "ls_khosanistrng_init", "game_stage_set(5);", "game_stage_set(4);"],
  ["ks_frame", "khosanistrng", "ls_khosanistrng_frame", "\"$npc064\", 3.0f", "\"$npc064\", 3.5f"],
  ["ks_talked_to_portal", "khosanistrng", "lsf_khosani_strng_talked_to_portal", "script_npc_talk(\"Guardian of the Stone Portal\");", "script_npc_talk(\"Guardian\");"],
  ["ks_action", "khosanistrng", "ls_khosanistrng_action", "i <= 7", "i <= 6"],
  ["kl2_init", "khosanilab2", "ls_khosanilab2_init", "game_stage_set(0x11);", "game_stage_set(0x12);"],
  ["kl2_frame", "khosanilab2", "ls_khosanilab2_frame", "lsf_khosanilab2_flag_pyrulstart();", ";"],
  ["kl2_pyrulstart", "khosanilab2", "lsf_khosanilab2_flag_pyrulstart", "\"$salstart\", 4.0f", "\"$salstart\", 4.5f"],
  ["kl2_intro_cs_end", "khosanilab2", "ls_khosanilab2_pyrul_intro_cs_end", "pyrul_combat_enabled = true;", "pyrul_combat_enabled = false;"],
  ["kl2_death_cs_end", "khosanilab2", "ls_khosanilab2_pyrul_death_cs_end", "script_npc_set_disabled(\"Pyrul\", true);", "script_npc_set_disabled(\"Pyrul\", false);"],
];

function mutate(text, fn, from, to) {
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
const lib = join(out, "libls_world.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ls_world", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "ls_world", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_LS_WORLD", "RUST_LS_WORLD_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", game];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const unitObjs = Object.fromEntries(UNITS.map((u) => [u, compile(join(game, `level_script_${u}.cpp`), join(out, `${u}.o`))]));
const glueObj = compile(join(src, "modern", "rust_ls_world.cpp"), join(out, "rust_ls_world.o"));
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "ls_world", "tracetest.cpp"), join(out, "tracetest.o"));

function build(objsByUnit, tag) {
  const objs = [...UNITS.map((u) => objsByUnit[u]), glueObj, testObj];
  const exe = join(out, `ls_world-tracetest${tag}.exe`);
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
  const { exe, stubs } = build(unitObjs, "");
  console.log(`built ${exe} (${stubs.length} stubs)`);
  if (args.includes("--list-stubs")) console.log(stubs.join("\n"));
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const [label, unit, fn, from, to] of list) {
  const file = join(out, `mutant_${unit}.cpp`);
  writeFileSync(file, mutate(readFileSync(join(game, `level_script_${unit}.cpp`), "utf8"), fn, from, to));
  const objs = { ...unitObjs, [unit]: compile(file, join(out, `mutant_${unit}.o`)) };
  const { exe } = build(objs, `-mutant-${label}`);   // one exe per mutant: Windows may still hold the last one
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "20000" : "100000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${label}\\s+(\\d+) cases\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${label}: ${row ? `${row[2]} differences in ${row[1]} cases of it` : "no result"} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
