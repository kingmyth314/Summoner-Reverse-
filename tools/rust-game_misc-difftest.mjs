// The differential test of the Rust port's game_misc module (round 7, 2026-12-16; src/rust/notes/game_misc.md): the
// trace test src/rust/pathfinding/src/game_misc/tracetest.cpp. Every one of the module's 55 functions, C++ (the eight
// units game/unnamed_gameseq_0x401000.cpp, _level_complete_0x4b0960, _rand_levels_0x4ee840, _containers_0x489730,
// _handleslots_0x4a3640, _cutscene_script_0x4ed050, _effectstream_0x440400, _lobj_raycast_0x4ae890 under
// RUST_GAME_MISC) against Rust, on logging mocks of every game function they call (the ray tests link the real ix and
// vector units), from random start states; the call logs, results and end states must be equal. A tenth of the cases
// go through the glue's check wrapper (src/decomp/modern/rust_game_misc.cpp with RUST_GAME_MISC_CHECK) for the 29
// compared functions. No game files.
//
//   node tools/rust-game_misc-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control per function. The function's unit is copied into the build folder with one
// deliberate one-line change in that function (never in the source tree), the test is rebuilt with the copy and run,
// and the function's row must show differences. --mutate all runs the 55 mutants in turn (20,000 cases each) and
// prints one line per mutant; exit code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/game_misc/difftest_root.rs). The game
// functions and data the units and the glue refer to but the test does not mock are generated as stubs (named by a
// first link): a `ret` per function, 64 KiB of zeros per data symbol. Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/game_misc-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "game_misc-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = {
  gameseq: "game/unnamed_gameseq_0x401000.cpp",
  level_complete: "game/unnamed_level_complete_0x4b0960.cpp",
  rand_levels: "game/unnamed_rand_levels_0x4ee840.cpp",
  containers: "game/unnamed_containers_0x489730.cpp",
  handleslots: "game/unnamed_handleslots_0x4a3640.cpp",
  cutscene_script: "game/unnamed_cutscene_script_0x4ed050.cpp",
  effectstream: "game/unnamed_effectstream_0x440400.cpp",
  lobj_raycast: "game/unnamed_lobj_raycast_0x4ae890.cpp",
  ix: "vsdk/unnamed_ix_0x53ac20.cpp",
  vector: "vsdk/unnamed_vector_0x523f30.cpp",
};

// [row label (the test's), unit, function as defined in the unit, text in its body, replacement]. The replacement goes
// on the first match after the function's definition line.
const MUTANTS = [
  ["gameseq_init", "gameseq", "gameseq_init", "gameseq_state_prev = 0;", "gameseq_state_prev = 1;"],
  ["gameseq_set_state", "gameseq", "gameseq_set_state", "gameseq_state_pending = true;", "gameseq_state_pending = false;"],
  ["gameseq_get_state", "gameseq", "gameseq_get_state", "return gameseq_state_cur;", "return gameseq_state_prev;"],
  ["gameseq_get_prev_state", "gameseq", "gameseq_get_prev_state", "return gameseq_state_prev;", "return gameseq_state_cur;"],
  ["gameseq_get_next_state", "gameseq", "gameseq_get_next_state", "return gameseq_state_next;", "return gameseq_state_cur;"],
  ["GameTick", "gameseq", "GameTick", "ClearFrameFlag5bd504();", ";"],
  ["GameStateSwap", "gameseq", "GameStateSwap", "gameseq_state_prev = gameseq_state_cur;", "gameseq_state_prev = gameseq_state_next;"],
  ["mp_send_level_complete", "level_complete", "mp_send_level_complete", "mp_broadcast_packet(data, packet_size, true);", "mp_broadcast_packet(data, packet_size, false);"],
  ["mp_handle_level_complete", "level_complete", "mp_handle_level_complete", "if (MP_IS_CLIENT())", "if (!MP_IS_CLIENT())"],
  ["mp_mark_level_complete", "level_complete", "mp_mark_level_complete", "p->profile_flags |= 1 << level;", "p->profile_flags |= 2 << level;"],
  ["mp_send_difficulty_complete", "level_complete", "mp_send_difficulty_complete", "MP_ADD_DATA(difficulty);", "MP_ADD_DATA(packet_size);"],
  ["mp_handle_difficulty_complete", "level_complete", "mp_handle_difficulty_complete", "memcpy(&difficulty, data, 4);", "memcpy(&difficulty, data + 1, 4);"],
  ["mp_mark_difficulty_complete", "level_complete", "mp_mark_difficulty_complete", "difficulty >= 3", "difficulty >= 2"],
  ["mp_send_living_combat", "level_complete", "mp_send_living_combat", "MP_ADD_DATA(skill);", "MP_ADD_DATA(variant);"],
  ["mp_handle_combat_sequence", "level_complete", "mp_handle_combat_sequence", "defence = data[0xc];", "defence = data[0xb];"],
  ["iceland01_init", "rand_levels", "ls_rand_iceland01_init", "\"rand-iceland01\"", "\"rand-iceland02\""],
  ["grasslandnite01_init", "rand_levels", "ls_rand_grasslandnite01_init", "\"rand-grassland01\"", "\"rand-grassland02\""],
  ["desertnite01_init", "rand_levels", "ls_rand_desertnite01_init", "\"Rand-Desert\"", "\"Rand-Desert2\""],
  ["orenianite01_init", "rand_levels", "ls_rand_orenianite01_init", "\"cat_quest_done\"", "\"cat_quest_donf\""],
  ["orenia01_init", "rand_levels", "ls_rand_orenia01_init", "script_npc_set_disabled(\"Ahlang\", true);", "script_npc_set_disabled(\"Ahlang\", false);"],
  ["grassland01_init", "rand_levels", "ls_rand_grassland01_init", "c->skill[SKILL_ICE] = 80;", "c->skill[SKILL_ICE] = 81;"],
  ["grassland01_action", "rand_levels", "ls_rand_grassland01_action", "script_npc_goto_label(\"Bandit#4\", 1);", "script_npc_goto_label(\"Bandit#4\", 2);"],
  ["hillsnite01_init", "rand_levels", "ls_rand_hillsnite01_init", "\"rand-hills01\"", "\"rand-hills02\""],
  ["containers_reset", "containers", "containers_reset", "containers[i].lock = 0.0f;", "containers[i].lock = 1.0f;"],
  ["containers_free_all", "containers", "containers_free_all", "if (containers[i].type)", "if (!containers[i].type)"],
  ["container_obj_create", "containers", "container_obj_create", "c->bound_radius = 1.0f;", "c->bound_radius = 2.0f;"],
  ["obj_mark_for_delete", "containers", "obj_mark_for_delete", "obj_flags |= 4;", "obj_flags |= 8;"],
  ["handle_slot_release", "handleslots", "handle_slot_release", "handle_slots[i].active = 0;", "handle_slots[i].active = 1;"],
  ["handle_slots_reset_thunk", "handleslots", "handle_slots_reset_thunk", "handle_slots_reset();", ";"],
  ["handle_slots_reset", "handleslots", "handle_slots_reset", "handle_slot_current = -1;", "handle_slot_current = -2;"],
  ["cutscene_script_unload", "cutscene_script", "cutscene_script_unload", "c->flags &= ~0x1000;", "c->flags &= ~0x1001;"],
  ["cutscene_script_entries_frame", "cutscene_script", "cutscene_script_entries_frame", "so->end_mode = -1;", "so->end_mode = -2;"],
  ["cutscene_script_table", "cutscene_script", "cutscene_script_table", "return cutscene_script_name;", "return cutscene_script_name + 1;"],
  ["cutscene_script_is_active", "cutscene_script", "cutscene_script_is_active", "(game_flags & GF_CUTSCENE)", "(game_flags & 0x40)"],
  ["effects_read_all_bases", "effectstream", "effects_read_all_bases", "effect_base_read(i,", "effect_base_read(i + 1,"],
  ["effect_stream_init", "effectstream", "effect_stream_init", "effect_stream_state = EFFECT_STREAM_IDLE;", "effect_stream_state = EFFECT_STREAM_DONE;"],
  ["effect_stream_queue_add", "effectstream", "effect_stream_queue_add", "effect_stream_queue_count >= EFFECT_STREAM_QUEUE_SIZE", "effect_stream_queue_count >= 5"],
  ["effect_stream_queue_contains", "effectstream", "effect_stream_queue_contains", "== 0)", "!= 0)"],
  ["effect_stream_start", "effectstream", "effect_stream_start", "effect_stream_cur = -1;", "effect_stream_cur = 0;"],
  ["effect_stream_next", "effectstream", "effect_stream_next", "return 1;", "return 2;"],
  ["file_type_from_ext", "effectstream", "file_type_from_ext", "return EFFECT_FILE_PEG;", "return EFFECT_FILE_VIM;"],
  ["effect_stream_open_current", "effectstream", "effect_stream_open_current", "effect_stream_file.seek(EFFECT_HEADER_SIZE, 0);", "effect_stream_file.seek(EFFECT_HEADER_SIZE, 1);"],
  ["effect_stream_push_mempool", "effectstream", "effect_stream_push_mempool", "set_current_mempool(pool);", "set_current_mempool(effect_stream_saved_mempool);"],
  ["effect_stream_pop_mempool", "effectstream", "effect_stream_pop_mempool", "effect_stream_saved_mempool = NULL;", ";"],
  ["effect_stream_update", "effectstream", "effect_stream_update", "effect_stream_state = EFFECT_STREAM_READING;\n        break;", "effect_stream_state = EFFECT_STREAM_DONE;\n        break;"],
  ["effect_stream_finish_entry", "effectstream", "effect_stream_finish_entry", "effect_stream_base = -1;", "effect_stream_base = -2;"],
  ["effect_stream_reset", "effectstream", "effect_stream_reset", "effect_stream_queue_count = 0;", "effect_stream_queue_count = 1;"],
  ["effect_stream_flush", "effectstream", "effect_stream_flush", "effect_stream_reset();", ";"],
  ["lobj_raycast", "lobj_raycast", "lobj_raycast", "if (ray->exclude_flags & l->flags)", "if (ray->exclude_flags & l->flags & 7)"],
  ["lobj_ray_test_geometry", "lobj_raycast", "lobj_ray_test_geometry", "ray->_unk18 < 0.0001f", "ray->_unk18 <= 0.0001f"],
  ["lobj_ray_test_faces", "lobj_raycast", "lobj_ray_test_faces", "if (!(face->flags & 0x200))", "if (!(face->flags & 0x220))"],
  ["lobj_sphere_test_faces", "lobj_raycast", "lobj_sphere_test_faces", "if (t < 0.0f || t > 1.0f) {", "if (t < 0.0f || t > 0.5f) {"],
  ["lobj_raycast_bsp", "lobj_raycast", "lobj_raycast_bsp", "local.num_hits += hit->num_hits;", "local.num_hits += hit->num_hits + 1;"],
  ["lobj_raycast_all", "lobj_raycast", "lobj_raycast_all", "if ((ray->flags & 1) && hit->num_hits > 0)", "if ((ray->flags & 1) && hit->num_hits > 1)"],
  ["lighting_sample_stub", "lobj_raycast", "lighting_sample_stub", "*g = 0xff;", "*g = 0xfe;"],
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
const lib = join(out, "libgame_misc.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "game_misc", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "game_misc", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_GAME_MISC", "RUST_GAME_MISC_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, defs = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...defs, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const unitObjs = Object.fromEntries(Object.entries(UNITS).map(([k, u]) => [k, compile(join(src, u), join(out, `${k}.o`))]));
const glueObj = compile(join(src, "modern", "rust_game_misc.cpp"), join(out, "rust_game_misc.o"));
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "game_misc", "tracetest.cpp"), join(out, "tracetest.o"));

function build(objsByUnit, tag) {
  const objs = [...Object.keys(UNITS).map((u) => objsByUnit[u]), glueObj, testObj];
  const exe = join(out, `game_misc-tracetest${tag}.exe`);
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
  writeFileSync(file, mutate(readFileSync(join(src, UNITS[unit]), "utf8"), fn, from, to));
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
