// The differential test of the Rust port's ls_core module (2026-12-16, round 6; src/rust/notes/ls_core.md): 76 of the
// 113 ported functions of game/level_scripts.cpp (the savegame accessors and layout, the conversation, quest, level
// item, two-stage, label and hot button sections, the header, the stage, selection, quest and console code) on
// random fake worlds, the C++ reference body against the Rust export, with mocks that log every call into other C++.
// See src/rust/pathfinding/src/ls_core/difftest.cpp. No game files.
//
//   node tools/rust-ls_core-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change
// in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (3,000 cases of that function each); exit code 0 only if every
// mutant was caught.
//
// Built as tools/rust-conversation-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/ls_core/difftest_root.rs); the unit with RUST_LS_CORE (its bodies become cpp_<name>);
// the glue modern/rust_ls_core.cpp compiled with RUST_LS_CORE_CPPONLY, so its public names call the C++ bodies and
// its shims serve the Rust; vsdk's CRC-32 unit; game functions and data nothing here defines generated as stubs
// (named by a first link). The exe is linked at 0x10000000 without ASLR, because dialogue_action's pointers are
// PTR32 (4 bytes), as the game's are (it is linked below 2 GB). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/ls_core-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "ls_core-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNIT = join(src, "game", "level_scripts.cpp");

// One deliberate change per function: [definition name, text in its body, replacement, the test's report name].
// Applied to the first match after the function's definition line.
const MUTANTS = [
  ["savegame::data_offset", "offset += index;", "offset += index + 1;", "data_offset"],
  ["savegame::get_visit_count", "return visit_counts[level];", "return visit_counts[level] + 1;", "get_visit_count"],
  ["savegame::set_visit_count", "visit_counts[level] = count;", "visit_counts[level] = count + 1;", "set_visit_count"],
  ["savegame::inc_visit_count", "get_visit_count(level) + 1", "get_visit_count(level) + 2", "inc_visit_count"],
  ["savegame::get_flag", "(1 << (index & 7))) != 0", "(2 << (index & 7))) != 0", "get_flag"],
  ["savegame::set_flag", "levels[level].data[byte] |= mask;", "levels[level].data[byte] ^= mask;", "set_flag"],
  ["savegame::get_bit", "if ((unsigned int)index >= levels[level].num_bits << 3)", "if ((unsigned int)index >= levels[level].num_bits << 2)", "get_bit"],
  ["savegame::set_bit", "levels[level].data[byte] |= mask;", "levels[level].data[byte] ^= mask;", "set_bit"],
  ["savegame::get_int", "data_offset(level, 2, index) >> 3", "data_offset(level, 3, index) >> 3", "get_int"],
  ["savegame::set_int", "= value;", "= value + 1;", "set_int"],
  ["savegame::get_float", "return 0.0f;\n    float value;", "return 1.0f;\n    float value;", "get_float"],
  ["savegame::set_float", "float v = value;", "float v = -value;", "set_float"],
  ["savegame::find_flag_level", "index = data_offset(level, 0, index);", "index = data_offset(level, 0, index + 1);", "find_flag_level"],
  ["savegame::init_conversation_slot", "*(int *)data = 1;", "*(int *)data = 2;", "init_conversation_slot"],
  ["savegame::has_conversation_data", "return v != 0;", "return v == 0;", "has_conversation_data"],
  ["savegame::get_speaker_bit", "int bit = i + kind;", "int bit = i + kind + 1;", "get_speaker_bit"],
  ["savegame::set_speaker_bit", "data[byte] |= mask;", "data[byte] ^= mask;", "set_speaker_bit"],
  ["savegame::get_topic_bit", "i = kind + (j + first) * 4;", "i = kind + (j + first) * 3;", "get_topic_bit"],
  ["savegame::set_topic_bit", "data[byte] &= ~mask;", "data[byte] = 0;", "set_topic_bit"],
  ["savegame::get_quest_bit", "(1 << (quest % 8))", "(1 << (quest % 7))", "get_quest_bit"],
  ["savegame::set_quest_bit", "if (value == true)", "if (value != true)", "set_quest_bit"],
  ["savegame::quest_evaluate", "set_quest_bit(i, false);", "set_quest_bit(i, true);", "quest_evaluate"],
  ["savegame::level_item_add", "if (i < SAVEGAME_MAX_LEVEL_ITEMS) {", "if (i < 5) {", "level_item_add"],
  ["savegame::level_item_remove", "LEVEL_ITEM_LIST->count = count - 1;", ";", "level_item_remove"],
  ["savegame::level_item_has", "return 0;\n}", "return 1;\n}", "level_item_has"],
  ["savegame::two_stage_set", "if (locked)\n                v |= 2;", "if (!locked)\n                v |= 2;", "two_stage_set"],
  ["savegame::two_stage_get", "*locked = (v >> 1) & 1;", "*locked = v & 1;", "two_stage_get"],
  ["savegame::automap_label_add", "*(int *)map_labels.data = count + 1;", "*(int *)map_labels.data = count + 2;", "automap_label_add"],
  ["savegame::automap_label_remove", "rxz[1] == label->z", "rxz[1] != label->z", "automap_label_remove"],
  ["savegame::automap_labels_reset_level", "*(int *)map_labels.data = count;", "*(int *)map_labels.data = count + 1;", "automap_labels_reset_level"],
  ["savegame::automap_label_count", "return *(int *)map_labels.data;", "return *(int *)map_labels.data + 1;", "automap_label_count"],
  ["savegame::hot_buttons_clear_member", "if (member >= 0 && member < 5)", "if (member >= 1 && member < 5)", "hot_buttons_clear_member"],
  ["savegame::hot_button_clear", "slot >= 0 && slot < 6", "slot >= 0 && slot < 5", "hot_button_clear"],
  ["savegame::hot_button_set", "hot_buttons.data[off] = has_kind;", "hot_buttons.data[off] = 2;", "hot_button_set"],
  ["savegame::hot_button_get", "return used != 0;", "return used == 1;", "hot_button_get"],
  ["savegame::clear_buffer", "memset(buffer, 0, buffer_size);", "memset(buffer, 1, buffer_size);", "clear_buffer"],
  ["savegame::init_buffer", "buffer_size = size;", "buffer_size = size / 2;", "init_buffer"],
  ["savegame::layout_conversation", "sec->size += (info->num_speakers + 7) & ~7;", "sec->size += info->num_speakers;", "layouts"],
  ["savegame::report_sizes", "SAVEGAME_PUT_SIZE(\"hot_buttons_size\", hot_buttons.size);", ";", "report_sizes"],
  ["savegame::report_read_sizes", "SAVEGAME_CHECK_SIZE(\"hot_buttons_size\", hot_buttons.size);", ";", "report_read_sizes"],
  ["savegame::write_header", "if (strlen(description) > 0xff)", "if (strlen(description) > 0x3)", "write_header"],
  ["savegame::write_thumbnail", "return 1;", "return 2;", "write_thumbnail"],
  ["savegame::write_items", "*(int *)(items.data + 4) = num_item_types;", "*(int *)(items.data + 4) = 0;", "write_items"],
  ["savegame::write_inventory", "return off + 4 <= inventory.size;", "return off + 4 > inventory.size;", "write_inventory"],
  ["savegame::chunk_stub", "return 1;", "return 0;", "chunk_stub"],
  ["savegame::read_header", "return off == stored;", "return off != stored;", "read_header"],
  ["savegame::set_pending_load", "pending_slot = slot;", "pending_slot = slot + 1;", "set_pending_load"],
  ["savegame::pending_load_length", "return strlen(pending_load);", "return strlen(pending_load) + 1;", "pending_load_length"],
  ["level_script_event_flag_clear", "level_script_event_active = false;", "level_script_event_active = true;", "level_script_event_flag_clear"],
  ["game_stage_set", "party_set_level(9);", "party_set_level(8);", "game_stage_set"],
  ["game_stage_get", "return 17;", "return 16;", "game_stage_get"],
  ["savegame_location_allowed", "result = savegame_state.get_flag(cur_level_index, \"room8\") ? 0 : 2;", "result = 0;", "savegame_location_allowed"],
  ["cmd_Preparse_scripts", "Preparse_scripts = false;", "Preparse_scripts = true;", "cmd_Preparse_scripts"],
  ["cmd_gamestage", "game_stage_set(command_argument_int);", "game_stage_set(command_argument_int + 1);", "cmd_gamestage"],
  ["cmd_savegame", "\"Filename is too long.\"", "\"Filename is long.\"", "cmd_savegame"],
  ["cmd_loadgame", "if (len <= 0) {", "if (len < 0) {", "cmd_loadgame"],
  ["level_script_select", "level_script_reparse();", ";", "level_script_select"],
  ["level_script_load_steps", "return 10000;", "return 10001;", "level_script_load_steps"],
  ["navpoints_reset", "level_item_count = 0;", ";", "navpoints_reset"],
  ["conversation_execute_action", "party_gold = 0;", "party_gold = 1;", "conversation_execute_action"],
  ["level_script_use", "return 0;", "return 1;", "level_script_use"],
  ["level_script_flag_hash_known", "return 1;", "return 2;", "level_script_flag_hash_known"],
  ["level_script_int_hash_known", "return 0;\n}", "return 3;\n}", "level_script_int_hash_known"],
  ["name_hash_nocase", "buf[i] = tolower(buf[i]);", "buf[i] = buf[i];", "name_hash_nocase"],
  ["quest_find_by_name", "return -1;", "return -2;", "quest_find_by_name"],
  ["quest_journal_set_entry", "if (value)", "if (!value)", "quest_journal_set_entry"],
  ["quest_get_current_step", "step++;", "step += 2;", "quest_get_current_step"],
  ["level_script_find", "return -1;", "return 0;", "level_script_find"],
  ["level_script_find_index", "return i;", "return i + 1;", "level_script_find_index"],
  ["level_table_find_id", "return -1;", "return 0;", "level_table_find_id"],
  ["level_format_display_name", "out[n] = 0;", "out[n - 1] = 0;", "level_format_display_name"],
  ["level_table_display_name", "if (level < 0 || level >= 26)", "if (level < 0 || level >= 25)", "level_table_display_name"],
  ["level_ambient_pause_all", "sound_emitter_pause(level_ambients[i].emitter);", "sound_emitter_unpause(level_ambients[i].emitter);", "level_ambient_pause_all"],
  ["level_ambient_unpause_all", "for (i = 0; i < level_ambient_count; i++)", "for (i = 1; i < level_ambient_count; i++)", "level_ambient_unpause_all"],
  ["savegame_refresh_object_flags", "    level_item_rec *li;\n", "    level_item_rec *li;\n    party_set_level(-7);\n", "savegame_refresh_object_flags"],
  ["savegame_refresh_character_flags", "    Character *c;\n    int so;\n", "    Character *c;\n    int so;\n    party_set_level(-8);\n", "savegame_refresh_character_flags"],
];

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const esc = fn.replace(/[:]/g, "\\:");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${esc}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libls_core.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ls_core", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "ls_core", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_LS_CORE"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_ls_core.cpp"), join(out, "rust_ls_core.o"), ["-DRUST_LS_CORE_CPPONLY"]);
const crcObj = compile(join(src, "vsdk", "unnamed_crc32_0x5520d0.cpp"), join(out, "crc32.o"));
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "ls_core", "difftest.cpp"), join(out, "difftest.o"));
const unitObj = compile(UNIT, join(out, "unit.o"));

function build(obj, tag) {
  const exe = join(out, `ls_core-difftest${tag}.exe`);
  const all = [obj, glueObj, crcObj, testObj];
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-Wl,--image-base=0x10000000", "-Wl,--disable-dynamicbase", "-Wl,--disable-high-entropy-va", "-o", exe, ...all, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t131072\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  const l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return { exe, stubs };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(unitObj, "");
  console.log(`built ${exe} (${stubs.length} stubs)`);
  writeFileSync(join(out, "stubs.txt"), stubs.join("\n"));
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  // The unit's printf output (stdout) is discarded; the report is stderr's.
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { stdio: ["ignore", "ignore", "inherit"] });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut || m[3] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
// The test's function index of a report name: the order of fn_names in difftest.cpp.
const testSrc = readFileSync(join(repo, "src", "rust", "pathfinding", "src", "ls_core", "difftest.cpp"), "utf8");
const namesBlock = /static const char \*const fn_names\[\] = \{([\s\S]*?)\};/.exec(testSrc)[1];
const testNames = [...namesBlock.matchAll(/"([^"]+)"/g)].map((m) => m[1]);
let missed = 0;
for (const m of list) {
  const index = testNames.indexOf(m[3]);
  if (index < 0) { console.log(`mutant ${m[0]}: no test function ${m[3]}`); missed++; continue; }
  const file = join(out, "mutant.cpp");
  writeFileSync(file, mutate(readFileSync(UNIT, "utf8"), m));
  const mobj = compile(file, join(out, "mutant.o"));
  const { exe } = build(mobj, "-mutant");
  const r = spawnSync(exe, [opt("--cases", "3000"), opt("--seed", "1"), String(index)], { encoding: "latin1", timeout: 120000, stdio: ["ignore", "ignore", "pipe"] });
  const row = new RegExp(`^\\s+${m[3]}\\s+(\\d+) calls (\\d+) differences`, "m").exec(r.stderr || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status}${r.error ? ", " + r.error.code : ""})`} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
