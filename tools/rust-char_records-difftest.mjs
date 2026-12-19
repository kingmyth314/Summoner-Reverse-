// The differential test of the Rust port's module char_records (round 11, 2026-12-19; src/rust/notes/char_records.md):
// the 29 record functions of game/living_entity.cpp on random worlds, the C++ body (its window cut out of the unit, so
// the test always runs the unit's current text) against the glue's public name, with a mock of every callee. Two exes:
// the plain one compares the C++ with the Rust; the check one (RUST_CHAR_RECORDS_CHECK) runs the glue's check mode and
// shows that it changes nothing: the same end state, the same random numbers, every call that changes the game made
// once, and no difference logged. See src/rust/pathfinding/src/char_records/difftest.cpp. No game files.
//
//   node tools/rust-char_records-difftest.mjs [--cases N (290000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. One deliberate change in the cut C++ text of function NAME (the table below); the
// plain exe must report differences for that function, and the check exe (except for the trace-only functions) must log
// "differs". --mutate all runs every mutant (2,000 cases of its function each, two
// mutants at a time); exit code 0 only if every one was caught by both.
//
// The Rust module is compiled alone with rustc. Symbols nothing here defines become stubs (named by a first link). The
// exe is linked as the game is (image base 0x400000, not large-address aware: 32-bit pointers in ItemType). Needs
// CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/char_records-difftest. It
// links exes: run it through the build lock.
import { mkdirSync, existsSync, writeFileSync, readFileSync } from "node:fs";
import { spawn, spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "char_records-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp"), rsDir = join(repo, "src", "rust", "pathfinding", "src");
const slash = (p) => p.replace(/\\/g, "/");

// The trace-only functions: check mode runs their C++ alone.
const TRACE_ONLY = new Set(["init", "deinit", "load_state", "cmd_chance_gold"]);
// One deliberate change each: [function, text in its body, replacement].
const MUTANTS = [
  ["scale_stats_to_level", "(float)sqrt(hp_mult) * hp_mult", "(float)sqrt(hp_mult) * hp_mult * 1.001f"],
  ["scale_stats_to_level", "if (i == SKILL_PROTECTION)", "if (i == SKILL_PROTECTION + 3)"],
  ["init", "weapon_typev = 0;\n    if (this->info->default_weapons[0] != -1)", "weapon_typev = 0;\n    if (this->info->default_weapons[0] > 0)"],
  ["init", "slot = iv + 8;", "slot = iv + 7;"],
  ["init", "attachments[0].slot = 4;", "attachments[0].slot = 1;"],
  ["init", "light_posk += this->pos;", "light_posk += *pos * 1.0001f;"],
  ["get_name", "return name;", "return name + 1;"],
  ["set_name", "strcpy(this->name, name);", "strncpy(this->name, name, 12);"],
  ["deinit", "!(flags & 0x40000)", "(flags & 0x40000)"],
  ["deinit", "if (live_next != NULL && live_prev != NULL)\n        live_list_remove(this);", "if (live_next != NULL && type == 7)\n        live_list_remove(this);"],
  ["add_xp", "ring_xp / 8", "ring_xp / 7"],
  ["add_xp", "skill[sk] += 10;", "skill[sk] += 9;"],
  ["add_xp", "if (level == max_level)\n                break;", ""],
  ["ring_add_xp", "\"Ring of Stone\"", "\"Ring of Rocks\""],
  ["ring_check_summon_unlock", "new_xp >= 60000", "new_xp > 60000"],
  ["rings_add_xp_all", "RING_XP_ADD(\"dark_ring_xp\");", "RING_XP_ADD(\"dark_ring_xp\"); ring_check_summon_unlock(\"Ring of Light\", oldv, total);"],
  ["monster_drop_loot", "roll_v -= 0.01f;", "roll_v -= 0.012f;"],
  ["monster_drop_loot", "drop_pos1 -= orient.rvec + 0.5f;", "drop_pos1 -= orient.rvec * 0.5f;"],
  ["monster_drop_loot", "chances[i_b] > 0.98f", "chances[i_b] >= 0.98f"],
  ["monster_drop_loot", "box_c->pos.y += 0.2f;", "box_c->pos.y += 0.25f;"],
  ["set_team", "team_enemy_masks[team]", "team_enemy_masks[team ^ 1]"],
  ["set_team_mask", "enemy_team_mask = mask;", "enemy_team_mask = mask | 1;"],
  ["set_flag_2_4", "arg >= 0", "arg > 0"],
  ["clear_flag_2_4", "flags &= ~CF_SUMMONLIKE;", "flags &= ~0x1;"],
  ["save_state", "0x10, 0xa, 9, 8,", "0x10, 9, 0xa, 8,"],
  ["save_state", "LE_PUT(int, -1);\n        }", "LE_PUT(int, 0);\n        }"],
  ["character_save_state_size", "0x17c", "0x178"],
  ["load_state", "else if (i != 5)", "else if (i != 6)"],
  ["load_state", "find_move(6, 0x22)", "find_move(6, 0x23)"],
  ["load_state", "xp = xp_for_level(level);", ""],
  ["is_enemy", "c->type == 1", "c->type == 9"],
  ["get_team", "return team;", "return team + 1;"],
  ["say", "best > character_speech[i].time_left", "best >= character_speech[i].time_left"],
  ["say", "lens[i] + total + 1 > 0xff", "lens[i] + total > 0xe0"],
  ["set_floating_text", "> 16", "> 17"],
  ["get_display_name", "\"#$01234567890\"", "\"#01234567890\""],
  ["is_main_hero", "\"Flece\"", "\"Flea\""],
  ["apply_hero_model", "if (t->slot == 8)", "if (t->slot == 4)"],
  ["apply_hero_model", "case SPECIES_ROSALIND:\n        if (heavy >= 1)", "case SPECIES_ROSALIND:\n        if (heavy >= 2)"],
  ["set_underwear_textures", "{ 5, 1, 0, 3, 4, 2 }", "{ 5, 1, 0, 4, 3, 2 }"],
  ["set_armour_alt_texture", "else if (!force)", "else if (force)"],
  ["living_entity_reset_tables", "spell_global_timers[i].SetTimeout(0);", "spell_global_timers[i].SetTimeout(1);"],
  ["hero_model_prefix", "hero_model_prefix_table[2]", "hero_model_prefix_table[1]"],
  ["hero_model_prefix", "strcat(model, \"heavy \");", "strcat(model, \"heavy\");"],
  ["cmd_chance_gold", "Chance_to_drop_gold = command_argument_float;", ""],
];

// ---- The C++ reference: the windows and the macros they use ---------------------------------------------------------------
const unit = readFileSync(join(src, "game", "living_entity.cpp"), "latin1").replace(/\r\n/g, "\n").split("\n");
const windows = new Map();
for (let i = 0; i < unit.length; i++) {
  const m = unit[i] === "#ifdef RUST_CHAR_RECORDS" && /^#define (\w+) cpp_\1$/.exec(unit[i + 1]);
  if (!m) continue;
  let e = i;
  while (unit[e] !== "}") e++;
  if (unit[e + 1] !== "#ifdef RUST_CHAR_RECORDS") { console.error(`window ${m[1]}: no end after its body`); process.exit(1); }
  for (let d = 0; ; ) { e++; if (/^#if/.test(unit[e])) d++; else if (unit[e] === "#endif" && --d === 0) break; }
  windows.set(m[1], unit.slice(i, e + 1).join("\n") + "\n");
  i = e;
}
if (windows.size !== 29) { console.error(`${windows.size} windows found, 29 expected`); process.exit(1); }
const macro = (name) => {
  let i = unit.findIndex((l) => new RegExp(`^#define ${name}\\b`).test(l));
  if (i < 0) { console.error(`macro ${name} not found`); process.exit(1); }
  const l = [unit[i]];
  while (/\\$/.test(unit[i])) l.push(unit[++i]);
  return l.join("\n") + "\n";
};
const inline = (name) => {
  const i = unit.findIndex((l) => new RegExp(`^inline .*\\b${name}\\(`).test(l));
  if (i < 0) { console.error(`inline ${name} not found`); process.exit(1); }
  return unit.slice(i, unit.indexOf("}", i) + 1).join("\n") + "\n";
};
// The unit's own tables, with their real values. (Until 2026-12-19 they were zeroed stubs here, and the test could not see
// set_team's mask or say's line width: two mutants showed it.)
const table = (name) => {
  const l = unit.find((x) => new RegExp(`^(const unsigned )?int ${name}\\[\\d\\] = \\{.*\\};`).test(x));
  if (!l) { console.error(`table ${name} not found`); process.exit(1); }
  return l + "\n";
};
const head = ["team_enemy_masks", "character_speech_times", "hero_model_prefix_table"].map(table).join("") + "#undef XSTR\n" + ["XSTR", "ASSIGN_MAX", "ASSIGN_MIN", "RING_XP_ADD", "LOOT_SCATTER", "LOOT_UNIQUE", "LE_PUT", "LE_PUT_VECTOR",
  "LE_PUT_BOOL", "LE_GET", "LE_GET_VECTOR", "LE_GET_BOOL", "LE_PUT_STATUSES", "LE_PUT_SCRIPT", "LE_GET_STATUSES", "LE_GET_SCRIPT"].map(macro).join("") +
  inline("mesh_tag") + inline("round_to_step");
const test = readFileSync(join(rsDir, "char_records", "difftest.cpp"), "utf8");
const includes = test.split(/\r?\n/).filter((l) => /^#include/.test(l) && !/repro_rand/.test(l)).join("\n") + "\n#include <math.h>\n";
const printfOut = "int mock_printf(const char *fmt, ...);\n#define printf mock_printf\n";

const defs = ["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_CHAR_RECORDS"];
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing", "-fno-exceptions",
  "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32", ...defs.map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const compile = (cpp, obj, check) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...(check ? ["-DRUST_CHAR_RECORDS_CHECK"] : []), "-c", cpp, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${cpp}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
// As spawnSync, without blocking: the mutants are built and run two at a time.
const start = (cmd, a, timeout = 0) => new Promise((done) => {
  const p = spawn(cmd, a, { timeout });
  let text = "";
  for (const s of [p.stdout, p.stderr]) { s.setEncoding("latin1"); s.on("data", (d) => { text += d; }); }
  p.on("error", (e) => done({ status: -1, text: String(e) }));
  p.on("close", (status) => done({ status, text }));
});
const SIDES = [["rust", false], ["check", true]];
// The glue and the test, once per side.
writeFileSync(join(out, "glue.cpp"), includes + printfOut + `#include "${slash(join(src, "modern", "rust_char_records.cpp"))}"\n`);
const fixed = Object.fromEntries(SIDES.map(([s, c]) => [s, [compile(join(out, "glue.cpp"), join(out, `glue-${s}.o`), c),
  compile(join(rsDir, "char_records", "difftest.cpp"), join(out, `test-${s}.o`), c)]]));

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
writeFileSync(join(out, "root.rs"), `#![no_std]\n#[macro_use]\n#[path = "${slash(join(rsDir, "glue.rs"))}"]\npub mod glue;\n` +
  // char_records.rs itself, inline: rustc looks for the submodules of a #[path] file beside it, not in char_records/.
  `pub mod char_records {\n${readFileSync(join(rsDir, "char_records.rs"), "utf8").replace(/^pub mod (\w+);/gm, (_, m) => `#[path = "${slash(join(rsDir, "char_records", m + ".rs"))}"]\npub mod ${m};`)}\n}\n` +
  `#[panic_handler]\nfn panic(_: &core::panic::PanicInfo) -> ! { extern "C" { fn abort() -> !; } unsafe { abort() } }\n` +
  `#[no_mangle]\npub extern "C" fn rust_eh_personality() {}\n`);
const lib = join(out, "libchar_records.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "char_records", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-A", "warnings", "-o", lib, join(out, "root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

async function build(side, check, ws, tag) {
  const cpp = join(out, `extract${tag}-${side}.cpp`);
  writeFileSync(cpp, "// Cut from game/living_entity.cpp by tools/rust-char_records-difftest.mjs.\n" + includes + printfOut + head + [...ws.values()].join("\n"));
  const obj = join(out, `extract${tag}-${side}.o`);
  const c = await start(join(CLANG, "clang++.exe"), [...flags, ...(check ? ["-DRUST_CHAR_RECORDS_CHECK"] : []), "-c", cpp, "-o", obj]);
  if (c.status) { console.error(`compile failed: ${cpp}\n${c.text}`); process.exit(1); }
  const objs = [obj, ...fixed[side]];
  const exe = join(out, `char_records-difftest-${side}${tag}.exe`);
  const link = (extra) => start(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-Wl,--image-base,0x400000",
    "-Wl,-Xlink=-largeaddressaware:no", "-Wl,-Xlink=-highentropyva:no", "-o", exe, ...objs, ...extra, lib]);
  const so = join(out, `stubs-${side}.o`);
  if (!build.stubs[side]) {
    const l0 = await link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
    const stubs = [...new Set([...l0.text.matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
    const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
    const odd = [...fns, ...data.filter((s) => !DATA.has(s))];
    if (odd.length) { console.error(`undefined, and not in the test's list of zeroed data: ${odd.join(" ")}`); process.exit(1); }
    writeFileSync(join(out, `stubs-${side}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tud2\n`).join("") +
      "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
    const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs-${side}.s`), "-o", so], { encoding: "latin1" });
    if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
    build.stubs[side] = stubs;
  }
  const l = await link([so]);
  if (l.status) { console.error(`link failed\n${l.text}`); process.exit(1); }
  return exe;
}
// The game's data the test fills in itself (zeroed storage at the start).
const DATA = new Set(["Chance_to_drop_gold", "Max_skills", "calling_a_command_function", "character_speech", "checking_status_for_command",
  "command_argument_float", "cur_character", "cur_level_index", "cur_summon", "doing_help_for_comand", "game_flags", "item_types", "level_info",
  "level_mempool", "living_list", "living_list_inactive", "localize_strings", "move_fades", "mp_local_player", "mp_netgame", "resolution_index",
  "savegame_state", "script_objects", "spell_cooldowns", "spell_global_timers", "spells", "string_buffer", "summon_mempool"]);
build.stubs = {};
const run = (exe, cases, ...only) => start(exe, [String(cases), opt("--seed", "1"), ...only.map(String)], 120000);

const mut = opt("--mutate");
if (!mut) {
  let bad = 0;
  for (const [side, check] of SIDES) {
    const exe = await build(side, check, windows, "");
    console.log(`built ${exe} (${build.stubs[side].length} stubs: ${build.stubs[side].join(" ")})`);
    if (args.includes("--no-run")) continue;
    const r = await run(exe, opt("--cases", "290000"));
    process.stdout.write(r.text);
    if (r.status !== 0 || !/^total: 0 differences, 0 logged by the glue\r?$/m.test(r.text)) { bad++; console.log(`FAIL (${side}, exit ${r.status})`); }
  }
  process.exit(bad ? 1 : 0);
}
const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}`); process.exit(2); }
for (const f of windows.keys()) if (!MUTANTS.some((m) => m[0] === f)) { console.error(`no mutant for ${f}`); process.exit(2); }
const order = [...windows.keys()];          // the functions' numbers in the test (address order)
for (const [side, check] of SIDES) await build(side, check, windows, "");   // names the stubs, once
let missed = 0, next = 0;
const worker = async (w) => {
  while (next < list.length) {
    const [fn, from, to] = list[next++];
    const text = windows.get(fn);
    const at = text.indexOf(from, Math.max(0, text.indexOf("\n{\n")));
    if (at < 0) { console.error(`mutant ${fn}: "${from}" not found`); process.exit(2); }
    const ws = new Map(windows);
    ws.set(fn, text.slice(0, at) + to + text.slice(at + from.length));
    const res = [];
    for (const [side, check] of SIDES) {
      if (check && TRACE_ONLY.has(fn)) { res.push("check: trace-only"); continue; }
      const r = await run(await build(side, check, ws, `-mutant${w}`), opt("--cases", "2000"), order.indexOf(fn));
      const row = new RegExp(`^  ${fn} (\\d+) calls (\\d+) differences (\\d+) logged by the glue`, "m").exec(r.text);
      // A mutated body that crashes is caught too.
      const crashed = /^crash: .* C\+\+ side/m.test(r.text);
      const n = row ? Number(row[check ? 3 : 2]) : crashed ? 1 : -1;
      if (n <= 0) missed++;
      res.push(`${side}: ${row ? `${n} of ${row[1]}` : `${crashed ? "crashed in it" : "no result"} (exit ${r.status})`}${n > 0 ? "" : " NOT CAUGHT"}`);
    }
    console.log(`mutant ${fn} (${JSON.stringify(from.split("\n").pop().trim().slice(0, 50))}): ${res.join(", ")}`);
  }
};
await Promise.all([worker(0), worker(1)]);
console.log(missed ? `${missed} NOT CAUGHT` : `all ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
