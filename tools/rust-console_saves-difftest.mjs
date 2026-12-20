// The differential test of the Rust port's console_saves module (2026-12-20, round 12; src/rust/notes/console_saves.md):
// the ported functions (the console's machinery, the console commands, level_create_world_effects ...) on random
// states, the C++ reference body against the Rust export, with stand-ins that log every call into other C++ and answer
// from a hash of the case and the call's place. See src/rust/pathfinding/src/console_saves/difftest.cpp. No game files.
// Made from tools/rust-saveload-difftest.mjs (round 9).
//
//   node tools/rust-console_saves-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function.
// --mutate all runs every mutant in turn (27,000 cases each); exit code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/console_saves/difftest_root.rs). The units are
// compiled with RUST_CONSOLE_SAVES (their bodies become cpp_<name>); console.cpp also with RUST_ENGINE_MISC, ai.cpp with
// RUST_AI and the cutscene unit with RUST_CUTSCENE, so print_to_console, load_script, ai_state::set_mode, cutscene_play and
// cutscene_change_level_for are public names the test's stand-ins define. The glue modern/rust_console_saves.cpp gives
// the shims and execute_command_line's setjmp; its other functions are renamed (llvm-objcopy --redefine-sym) so the
// test's own public names win. Game functions and data nothing here defines are generated as stubs. Needs CLANG_DIR
// (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/console_saves-difftest. It links an
// exe: run it through the build lock.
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
const out = join(repo, "build", "console_saves-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
// [file, extra defines]
const units = {
  console: [join(src, "vsdk", "console.cpp"), ["RUST_ENGINE_MISC"]],
  ai: [join(src, "game", "ai.cpp"), ["RUST_AI"]],
  combat: [join(src, "game", "combat.cpp"), []],
  characterinfo: [join(src, "game", "characterinfo.cpp"), ["RUST_CHARACTERINFO"]],
  level_scripts: [join(src, "game", "level_scripts.cpp"), ["RUST_LS_CORE"]],
  pathfinding: [join(src, "game", "pathfinding.cpp"), []],
  ai_move: [join(src, "game", "unnamed_ai_move_0x4b1410.cpp"), []],
  camera: [join(src, "game", "unnamed_camera_0x4778b0.cpp"), []],
  cutscene: [join(src, "game", "unnamed_cutscene_0x434900.cpp"), ["RUST_CUTSCENE"]],
  character_instance: [join(src, "vsdk", "character_instance.cpp"), []],
  gr3d: [join(src, "vsdk", "unnamed_gr_3d_0x50d9b0.cpp"), []],
  movement: [join(src, "vsdk", "unnamed_movement_0x531d20.cpp"), []],
  cmdline: [join(src, "vsdk", "cmdline.cpp"), ["RUST_FILES"]],
  saveload: [join(src, "game", "new_saveload.cpp"), ["RUST_SAVELOAD"]],
  automap: [join(src, "game", "unnamed_worldmap_automap_0x42f1e0.cpp"), ["RUST_AUTOMAP"]],
  os: [join(src, "vsdk", "unnamed_os_0x530b90.cpp"), ["RUST_INPUT_OS"]],
};

// One deliberate change per tested function: [unit, function, text in its body, replacement].
const MUTANTS = [
  ["console", "process_command", "arg_type |= ARG_MINUS;", "arg_type |= ARG_PLUS;"],
  ["console", "execute_command_line", "if (strstr(rest_of_command_line, \"?\") != NULL)", "if (strstr(rest_of_command_line, \"x\") != NULL)"],
  ["console", "cmd_script", "doing_help_for_comand = 1;", "doing_help_for_comand = 2;"],
  ["ai", "cmd_ai_state", "print_to_console(\"Error: Invalid state name\\n\", 0);", "print_to_console(\"Error: Invalid state\\n\", 0);"],
  ["ai", "cmd_pause_ai", "Ai_paused = false;", "Ai_paused = true;"],
  ["ai", "cmd_ai_wander", "\"ai_wander\", Ai_path_wandering_enabled ? \"TRUE\" : \"FALSE\");", "\"ai_wander\", Ai_path_wandering_enabled ? \"FALSE\" : \"FALSE\");"],
  ["ai", "cmd_ai_frame_update_rate", "command_argument_int >= 1 &&", "command_argument_int >= 0 &&"],
  ["ai", "cmd_slowdown_scaler", "\"Slowdown scaler is %.3f\\n\"", "\"Slowdown scaler is %.4f\\n\""],
  ["ai", "cmd_attack_point", "command_argument_int > c->info->num_target_points", "command_argument_int >= c->info->num_target_points"],
  ["ai", "cmd_offense_point", "Ai_offense_point = command_argument_int;", "Ai_offense_point = command_argument_int + 1;"],
  ["characterinfo", "cmd_levelchars", "fprintf(fp, \"Total number of chars:\\t%d\\n\", total);", "fprintf(fp, \"Total number of chars:\\t%d\\n\", total + 1);"],
  ["combat", "cmd_bloodspots", "Bloodspots ^= 1;", "Bloodspots = 1;"],
  ["combat", "cmd_death", "process_command(ARG_TRUE | ARG_FALSE | ARG_NONE);", "process_command(ARG_TRUE | ARG_NONE);"],
  ["combat", "cmd_Super_power", "\"Super_power\", \"Super_power\");", "\"Super_power\", \"Super_Power\");"],
  ["pathfinding", "cmd_precalc_vis_method", "Precalc_vis_method = true;", "Precalc_vis_method = false;"],
  ["ai_move", "cmd_Turn_anims", "Use_turn_anims ^= 1;", "Use_turn_anims = 0;"],
  ["ai_move", "cmd_turn_scaler", "turn_scaler = command_argument_float;", "turn_scaler = -command_argument_float;"],
  ["camera", "cmd_geom_avoid", "if (checking_status_for_command) {", "if (!checking_status_for_command) {"],
  ["camera", "cmd_mlook_sensitivity", "process_command(ARG_FLOAT);", "process_command(ARG_INT);"],
  ["camera", "cmd_zoom_limit", "camera_zoom_max = 1000.0f;", "camera_zoom_max = 100.0f;"],
  ["cutscene", "cmd_play_cutscene", "cutscene_play(next_arg);", "cutscene_play(original_arg);"],
  ["cutscene", "cmd_play_and_load_cutscene", "process_command(ARG_STRING);", "process_command(ARG_STRING | ARG_NONE);"],
  ["character_instance", "cmd_high_lod", "High_lod = false;", "High_lod = true;"],
  ["gr3d", "cmd_far_min", "Gr_far_min = command_argument_float;", "Gr_far_min = command_argument_float * 2;"],
  ["gr3d", "cmd_far_max", "\"%s is %f\\n\", \"far_max\"", "\"%s is %g\\n\", \"far_max\""],
  ["gr3d", "cmd_zmult", "if (doing_help_for_comand) {", "if (checking_status_for_command) {"],
  ["gr3d", "cmd_zmax", "Gr_3d_zmax = command_argument_float;", "Gr_3d_zmax = (float)command_argument_int;"],
  ["movement", "cmd_movement_vel_change", "process_command(0xc1);", "process_command(0x41);"],
  ["level_scripts", "level_create_world_effects", "level_effects[i].flag);", "!level_effects[i].flag);"],
  ["console", "console_command", "if (r > 0)", "if (r >= 0)", "console_command::console_command"],
  ["cmdline", "CmdLineParam", "cmdline_params.prev = this;", "cmdline_params.prev = tail;", "CmdLineParam::CmdLineParam"],
  ["cmdline", "CmdLineParam::~CmdLineParam", "n->prev = p;", "n->prev = n;", "CmdLineParam::~CmdLineParam"],
  ["level_scripts", "savegame", "levels[i].num_ints = 0;", "levels[i].num_floats = 0;", "savegame::savegame"],
  ["console", "cmd_print_to_file", "sprintf(line, \"%s - %s\", c->name, c->description);", "sprintf(line, \"%s: %s\", c->name, c->description);"],
  ["os", "cmd_sysinfo", "PrintSystemInfo(&tb, 1, true);", "PrintSystemInfo(&tb, 0, true);"],
  ["console", "console_printf", "char buf[2048] = \"\";", "char buf[2048] = \"x\";"],
  ["level_scripts", "savegame::write", "if (!write_living())", "if (!write_inventory())", "savegame::write"],
  ["level_scripts", "savegame::read", "f.read(buffer + start, used - start, 0, 0);", "f.read(buffer + start, used - start - 1, 0, 0);", "savegame::read"],
  ["level_scripts", "savegame::read_info", "description, NULL);", "description, version);", "savegame::read_info"],
  ["level_scripts", "savegame::read_thumbnail_file", "gr_mark_texture_dirty(savegame_thumbnail_bm);", "gr_mark_texture_dirty(savegame_thumbnail_bm + 1);", "savegame::read_thumbnail_file"],
  ["level_scripts", "savegame_build_layout", "savegame_state.layout_living();", "savegame_state.layout_items();"],
  ["saveload", "saveload_save_to_slot", "sprintf(filename, \"summoner%d%s\", i++, \".sav\");", "sprintf(filename, \"summoner%d%s\", ++i, \".sav\");"],
  ["saveload", "saveload_delete_save", "if (button == 0) {", "if (button <= 0) {"],
  ["automap", "automap_labels_save", "\"\\t$Layer:\\t%d\", lab->layer);", "\"\\t$Layer:\\t%d\", lab->layer + 1);"],
];

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const f = from.replace(/\r\n/g, "\n"), r = to.replace(/\r\n/g, "\n");
  const esc = fn.replace(/[~]/g, "\\~");
  const pat = /^\w/.test(fn) && !fn.includes("::") ? `\\b${esc}` : esc;
  const def = new RegExp(`^(?:[A-Za-z_][\\w \\*:]*)?${pat}\\([^;{]*\\)?\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(f, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + r + t.slice(at + f.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libconsole_saves.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "console_saves", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "console_saves", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const base = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_CONSOLE_SAVES"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...base, ...extra.map((d) => `-D${d}`), "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
// CONSOLE_SAVES_DIFFTEST: the glue without its public forwarders, so its shims call the test's public names (a renamed
// definition would take the shims' calls inside the object with it).
const glueObj = compile(join(src, "modern", "rust_console_saves.cpp"), join(out, "rust_console_saves.o"), ["CONSOLE_SAVES_DIFFTEST"]);
// Every function the glue defines except the shims (console_saves_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ [TDBR] (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("console_saves_cb_") && !n.startsWith(".")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "console_saves", "difftest.cpp"), join(out, "difftest.o"),
  ["RUST_ENGINE_MISC"]);

const objCache = {};
function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, [f, defs]]) => {
    const obj = join(out, `unit-${k}${f.includes("mutant-") ? "-mutant" : ""}.o`);
    if (!f.includes("mutant-") && objCache[k]) return objCache[k];
    compile(f, obj, defs);
    if (!f.includes("mutant-")) objCache[k] = obj;
    return obj;
  });
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `console_saves-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  // Functions: mangled C++ names, and the C names of other modules' glue (rs_*, *_cb_*). The rest are data.
  const isFn = (s) => s.startsWith("_Z") || /^(rs_|exp_|modern_|rust_)/.test(s);
  const fns = stubs.filter(isFn), data = stubs.filter((s) => !isFn(s));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\txorl\t%eax, %eax\n\tretq\n`).join("") +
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
  const { exe, stubs } = build(units, "");
  console.log(`built ${exe} (${stubs.length} stubs${args.includes("--stubs") ? `: ${stubs.join(" ")}` : ""})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1"), out], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(units[m[0]][0], "utf8"), m));
  const { exe } = build({ ...units, [m[0]]: [file, units[m[0]][1]] }, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "27000" : "270000"), opt("--seed", "1"), out], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${(m[4] || m[1]).replace(/[~]/g, "\\~")}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("console_saves difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[4] || m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
