// The differential test of the Rust port's gameplay module (2026-12-15, round 4; src/rust/notes/gameplay.md): all 42
// ported functions of game/gameplay.cpp and game/unnamed_experience_0x489930.cpp on random fake worlds, the C++
// reference body against the Rust export, with mocks that log every call into other C++ (name and arguments, in
// order). See src/rust/pathfinding/src/gameplay/difftest.cpp. No game files.
//
//   node tools/rust-gameplay-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit holding NAME is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (20,000 cases each, so about 476 per function) and prints
// one line per mutant; exit code 0 only if every mutant was caught.
//
// Built as tools/rust-player-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/gameplay/difftest_root.rs); the two units with RUST_GAMEPLAY (the ported bodies become
// cpp_<name>); the glue modern/rust_gameplay.cpp for the Rust's shims, its other functions renamed (llvm-objcopy
// --redefine-sym) so the test's public names, which call the C++ bodies, win; every game function and datum nothing
// here defines generated as a stub (named by a first link): a function stub logs "STUB <name>" through
// difftest_stub_hit and returns 0, a datum is 64 KB of zeros. Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/gameplay-difftest. The report is on stderr; exit code: the test's
// (0 = no difference).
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
const out = join(repo, "build", "gameplay-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = { gp: join(src, "game", "gameplay.cpp"), xp: join(src, "game", "unnamed_experience_0x489930.cpp") };

// One deliberate change per function: [unit, function, text in its body, replacement]. Applied to the first match
// after the function's definition line.
const MUTANTS = [
  ["gp", "cmd_full_party", "Full_party ^= 1;", "Full_party = 1;"],
  ["gp", "cmd_dump_sound_usage", "Dump_sound_usage = false;", "Dump_sound_usage = true;"],
  ["gp", "cmd_add_xp", "add_xp(command_argument_int, false, false)", "add_xp(command_argument_int, true, false)"],
  ["gp", "loading_screen_load_bitmap", "if (resolution_index == 2)", "if (resolution_index == 1)"],
  ["gp", "LoadingScreenDraw", "done = 1.0f;", "done = 0.5f;"],
  ["gp", "level_load_report", "loading_screen_bm = -1;", "loading_screen_bm = -2;"],
  ["gp", "level_unload", "party_level_reset(leaving_game);", "party_level_reset(!leaving_game);"],
  ["gp", "party_level_reset", "flece_joined = false;", "flece_joined = true;"],
  ["gp", "cmd_Give_all_items", "Give_all_items ^= 1;", "Give_all_items = 0;"],
  ["gp", "state_game_enter", "combat_mode = false;", "combat_mode = true;"],
  ["gp", "level_load_files", "game_camera.num_saved_states = 0;", "game_camera.num_saved_states = 1;"],
  ["gp", "level_load_layers", "lobjs[k].flags |= 0x40;", "lobjs[k].flags |= 0x80;"],
  ["gp", "level_restore_doors", "door_set_open(&lobjs[i], -1.0f, 1, 0);", "door_set_open(&lobjs[i], -2.0f, 1, 0);"],
  ["gp", "level_spawn_party", "c->prop_tag = 0;", "c->prop_tag = 1;"],
  ["gp", "state_game_leave", "frame_debug_flag_5fc01e = false;", "frame_debug_flag_5fc01e = true;"],
  ["gp", "gameplay_update_cursor", "bm = cursor_hover_bm;", "bm = cursor_target_bm;"],
  ["gp", "party_check_all_dead", "gr_fade_in(0);", "gr_fade_in(1);"],
  ["gp", "camera_reset_to_player", "game_camera.zoom = 1.1f;", "game_camera.zoom = 1.2f;"],
  ["gp", "combat_mode_set", "c->ai.process_goals();", ";"],
  ["gp", "party_toggle_hold", "p->flags |= PF_HOLD;", "p->flags |= 8;"],
  ["gp", "party_select_member", "game_play_sound(0x23,", "game_play_sound(0x25,"],
  ["gp", "party_teleport_to", "p.x += 0.75f;", "p.x += 0.5f;"],
  ["gp", "items_reset_for_new_game", "item_types_reset_identified();", ";"],
  ["gp", "cmd_render_3d_obstacles", "Render_3d_obstacles = true;", "Render_3d_obstacles = false;"],
  ["gp", "cmd_character", "party_leader->char_info = index;", "party_leader->char_info = index + 1;"],
  ["gp", "party_member_join", "if (known >= MAX_PLAYERS)", "if (known >= 2)"],
  ["gp", "cmd_flece", 'party_member_join("Flece", 1,', 'party_member_join("Flece", 2,'],
  ["gp", "cmd_jekhar", 'party_member_join("Jekhar", 1,', 'party_member_join("Jekhar", 2,'],
  ["gp", "cmd_rosalind", 'party_member_join("Rosalind", 1,', 'party_member_join("Rosalind", 2,'],
  ["gp", "help_controls_window_draw", "gr_string(10, y, help_mouse_controls[i]", "gr_string(11, y, help_mouse_controls[i]"],
  ["gp", "help_draw_page", "gr_set_color(0, 255, 0, 128);", "gr_set_color(0, 255, 0, 127);"],
  ["gp", "state_help_key_handler", "if (--state_help_page < 0)", "if (--state_help_page < -1)"],
  ["gp", "state_help_enter", "state_help_active = 1;", "state_help_active = 2;"],
  ["gp", "state_help_frame", "ui_poll_and_process(state_help_key_handler, true);", "ui_poll_and_process(state_help_key_handler, false);"],
  ["gp", "state_help_leave", "state_help_active = 0;", "state_help_active = 1;"],
  ["xp", "experience_parse_level", "level->skill_cap = (ubyte)tf->ParseInt();", "level->skill_cap = (ubyte)(tf->ParseInt() + 1);"],
  ["xp", "experience_parse_stat_gain", '*random = tf->Accept("D");', '*random = !tf->Accept("D");'],
  ["xp", "xp_for_level", "xp *= 5;", "xp *= 4;"],
  ["xp", "xp_level_reached", "level + 1", "level + 2"],
  ["xp", "xp_level_up_gains", "if (3.0f > gain)", "if (4.0f > gain)"],
  ["xp", "xp_level_skill_cap", "return 10.0f;", "return 9.0f;"],
  ["xp", "xp_max_level", "? 75 : 50", "? 75 : 51"],
];

function mutate(text, [, fn, from, to]) {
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
const lib = join(out, "libgameplay.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "gameplay", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "gameplay", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_GAMEPLAY"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_gameplay.cpp"), join(out, "rust_gameplay.o"));
// Every function the glue defines except the shims (rs_gameplay_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_gameplay_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "gameplay", "difftest.cpp"), join(out, "difftest.o"));

function build(unitFiles, tag) {
  const objs = [compile(unitFiles.gp, join(out, `gp${tag}.o`)), compile(unitFiles.xp, join(out, `xp${tag}.o`)), glueObj, testObj];
  const exe = join(out, `gameplay-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  // A function stub (a mangled name, or a name the C++ calls) logs itself; a datum is zeros.
  const isFn = (s) => s.startsWith("_Z") && !s.startsWith("_ZTV") && !s.startsWith("_ZTI") && !s.startsWith("_ZTS");
  const fns = stubs.filter(isFn), data = stubs.filter((s) => !isFn(s));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s, i) =>
    `\t.globl\t${s}\n${s}:\n\tleaq\t.Lname${i}(%rip), %rcx\n\tjmp\tdifftest_stub_hit\n`).join("") +
    "\t.section\t.rdata,\"dr\"\n" + fns.map((s, i) => `.Lname${i}:\n\t.asciz\t"${s}"\n`).join("") +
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
  const { exe, stubs } = build(UNITS, "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(" ")})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(UNITS[m[0]], "utf8"), m));
  const { exe } = build({ ...UNITS, [m[0]]: file }, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "20000" : "100000"), opt("--seed", "1")], { encoding: "latin1" });
  const text = r.stderr || "";
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(text);
  const total = /gameplay difftest: (\d+) differences/.exec(text);
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
