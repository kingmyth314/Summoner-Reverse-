// The differential test of the Rust port's ls_common module (2026-12-16, round 6; src/rust/notes/ls_common.md): all 103
// ported functions of game/level_scripts_common.cpp and game/script_internal.cpp on random fake worlds, the C++
// reference body against the Rust export, with mocks that log every call into other C++ (name and arguments, in order).
// See src/rust/pathfinding/src/ls_common/difftest.cpp. No game files.
//
//   node tools/rust-ls_common-difftest.mjs [--cases N (103000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit holding NAME is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (10,300 cases each, so 100 per function) and prints one
// line per mutant; exit code 0 only if every mutant was caught. A mutant run that does not end within 60 s is stopped
// and counts as caught (the mutant made a loop endless).
//
// Built as tools/rust-gameplay-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/ls_common/difftest_root.rs); the two units with RUST_LS_COMMON (the ported bodies become
// cpp_<name>); the glue modern/rust_ls_common.cpp for the Rust's shims, its other functions renamed (llvm-objcopy
// --redefine-sym) so the test's public names, which call the C++ bodies, win; every game function and datum nothing
// here defines generated as a stub (named by a first link): a function stub logs "STUB <name>" through
// difftest_stub_hit and returns 0, a datum is 64 KB of zeros. Linked at image base 0x400000 (the action texts are
// 32-bit pointers, as in the game's exe). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm
// target. Output: build/ls_common-difftest. The report is on stderr; exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "ls_common-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = { c: join(src, "game", "level_scripts_common.cpp"), i: join(src, "game", "script_internal.cpp") };

// One deliberate change per function: [unit, function, text in its body, replacement]. Applied to the first match
// after the function's definition line.
const MUTANTS = [
  ["c", "cmd_dont_load_fx", "Dont_load_fx = true;", "Dont_load_fx = false;"],
  ["c", "cmd_do_frame_callback", "Do_frame_callback ^= 1;", "Do_frame_callback = 1;"],
  ["c", "cmd_eax_save_props", "print_to_console(msg, 0);", "print_to_console(msg, 1);"],
  ["c", "level_check_triggers", "dir *= 0.3f;", "dir *= 0.31f;"],
  ["c", "level_trigger_point_left_of_line", "seg2d_point_left_of(&p, &seg, 0)", "seg2d_point_left_of(&p, &seg, 1)"],
  ["c", "level_find_player_starts", "level_entry_point = 1;", "level_entry_point = 2;"],
  ["c", "script_place_party_at_starts", "camera_reset_to_player(0);", "camera_reset_to_player(1);"],
  ["c", "level_script_restart", "c->flags &= ~0x1001;", "c->flags &= ~0x1000;"],
  ["c", "level_script_reload", "if (o->type != 7)", "if (o->type != 6)"],
  ["c", "level_script_reparse", "level_music_stop_timer.SetTimeout(900);", "level_music_stop_timer.SetTimeout(901);"],
  ["c", "level_parse_ambient", "delay * 1000.0f", "delay * 999.0f"],
  ["c", "level_parse_trigger", 'strcat(buf, "_m1");', 'strcat(buf, "_m2");'],
  ["c", "level_parse_shopkeeper", "price = (int)(price * 0.7f);", "price = (int)(price * 0.71f);"],
  ["c", "level_script_init", "frand_range(0.8f, 1.2f)", "frand_range(0.8f, 1.3f)"],
  ["c", "level_script_frame", "music_stop(200);", "music_stop(201);"],
  ["c", "level_ambient_sounds_frame", "1.75f", "1.5f"],
  ["c", "level_script_entries_frame", "so->end_mode = -1;", "so->end_mode = -2;"],
  ["c", "script_character_has_pending_goal", "== true;", "== false;"],
  ["c", "level_script_leave", "fx_stop(level_effects[i].handle);", "fx_stop(level_effects[i].handle + 1);"],
  ["c", "level_apply_pending_change", "gameseq_set_state(4);", "gameseq_set_state(5);"],
  ["c", "script_cutscene_done", "level_script_frame_fn = cutscene_saved_frame_fn;", ";"],
  ["c", "cmd_No_cutscenes", "No_cutscenes = false;", "No_cutscenes = true;"],
  ["c", "script_play_cutscene", "cutscene_done_callback = done;", "cutscene_done_callback = NULL;"],
  ["c", "level_trigger_set_exit", "level_triggers[i].flags &= ~LEVEL_TRIGGER_SCRIPT_USE;", "level_triggers[i].flags &= ~LEVEL_TRIGGER_ON;"],
  ["c", "level_trigger_set_script_use", "level_triggers[i].flags |= LEVEL_TRIGGER_SCRIPT_USE;", "level_triggers[i].flags |= LEVEL_TRIGGER_MULTI;"],
  ["c", "level_trigger_set_exit_by_refname", "level_triggers[i].flags &= ~LEVEL_TRIGGER_SCRIPT_USE;", "level_triggers[i].flags &= ~LEVEL_TRIGGER_ON;"],
  ["c", "level_trigger_set_script_use_by_refname", "level_triggers[i].flags |= LEVEL_TRIGGER_SCRIPT_USE;", "level_triggers[i].flags |= LEVEL_TRIGGER_MULTI;"],
  ["c", "level_trigger_trip", "*out_index = level_triggers[i].index;", "*out_index = level_triggers[i].id;"],
  ["c", "level_ambient_add", "sound_create_emitter(sound, 100, delay_ms)", "sound_create_emitter(sound, 101, delay_ms)"],
  ["c", "level_ambient_remove", "level_ambient_count--;", ";"],
  ["c", "level_ambient_find_at", "return -1;", "return -2;"],
  ["c", "lc_entry_add", "lc_entries[lc_entry_count++].gold = 0;", "lc_entries[lc_entry_count++].gold = 1;"],
  ["c", "lc_entry_clear", "lc_entries[i].object = NULL;", ";"],
  ["c", "lc_entry_exists", "return false;", "return true;"],
  ["c", "lc_entry_mark_used", "two_stage_set(true, false,", "two_stage_set(true, true,"],
  ["c", "lc_find_by_name", "return -1;", "return -2;"],
  ["c", "lc_find_by_hash", "strncat(name, lc_entries[i].object->name, 0x40);", "strncat(name, lc_entries[i].object->name, 0x3);"],
  ["c", "script_object_resume", "so->suspended = 0;", "so->suspended = 1;"],
  ["c", "script_object_find", "return -1;", "return -2;"],
  ["c", "script_object_find_character", "o->is_dead_type() || o->is_living()", "o->is_living()"],
  ["c", "script_object_say", "c->say(text, time);", "c->say(text, time + 1.0f);"],
  ["c", "script_party_member_say", "c->say(text, time);", "c->say(text, 0.0f);"],
  ["c", "script_party_remove_item", "party_inventory_remove(slot, 1, 1);", "party_inventory_remove(slot, 0, 1);"],
  ["c", "script_eleh_strip_party_gear", 'script_party_remove_item("Ring of Light");', ";"],
  ["c", "script_object_set_disabled", "c->flags |= 0x20;", "c->flags |= 0x40;"],
  ["c", "script_npc_set_disabled", "script_object_set_disabled(index, disabled);", "script_object_set_disabled(index, !disabled);"],
  ["c", "script_object_is_type5", "return c->type == 5;", "return c->type == 4;"],
  ["c", "script_object_receive_go", "a->arg0c = 1;", "a->arg0c = 2;"],
  ["c", "script_npc_send_go", "if (index >= 0)", "if (index >= 1)"],
  ["c", "script_object_goto_label", "a.arg0c = label;", "a.arg0c = label + 1;"],
  ["c", "script_npc_goto_label", "script_object_goto_label(index, label);", "script_object_goto_label(index, label + 1);"],
  ["c", "script_check_navpoint", "< dist)", "> dist)"],
  ["c", "script_object_near_player", "< dist)", "> dist)"],
  ["c", "script_player_near_navpoint", "< dist)", "< dist + 1.0f)"],
  ["c", "script_npc_near_player", "return script_object_near_player(index, dist);", "return script_object_near_player(index, dist * 2.0f);"],
  ["c", "script_object_is_dead", "if (c->flags & CF_DEAD)", "if (c->flags & CF_SUMMON)"],
  ["c", "script_object_drop_loot", "if (index < 0)", "if (index < 1)"],
  ["c", "script_npc_is_dead", "return script_object_is_dead(index);", "return !script_object_is_dead(index);"],
  ["c", "script_npc_drop_loot", "if (index >= 0)", "if (index >= 1)"],
  ["c", "script_object_talk", "game_flags |= 0x100;", "game_flags |= 0x200;"],
  ["c", "script_npc_talk", "if (index >= 0)", "if (index >= 1)"],
  ["c", "script_guard_sees_player", "if (dist > view)", "if (dist > view + 1000.0f)"],
  ["c", "level_shopkeeper_find", "return NULL;", "return &level_shopkeepers[0];"],
  ["c", "party_count_item_by_name", "for (i = 0; i < 9; i++)", "for (i = 0; i < 10; i++)"],
  ["c", "script_player_has_equipped", "if (!cur_character)", "if (cur_character)"],
  ["c", "script_party_acquire_item", "party_inventory_add_by_name(name, count, -1, 1);", "party_inventory_add_by_name(name, count, 0, 1);"],
  ["c", "script_party_gain_xp", "c->add_xp(xp, 0, 0);", "c->add_xp(xp, 1, 0);"],
  ["c", "script_topic_toggle_by_item", "conversation_db.set_topic_available(speaker, topic, false);", "conversation_db.set_topic_available(speaker, topic, true);"],
  ["c", "script_topic_toggle_by_item_inv", "conversation_db.set_topic_available(speaker, topic, true);", "conversation_db.set_topic_available(speaker, topic, false);"],
  ["c", "party_set_level", "p->skill_cap = 10;", "p->skill_cap = 11;"],
  ["c", "script_avoid_spline_find_free", "if (script_avoid_splines[i].key == -1)", "if (script_avoid_splines[i].key == -2)"],
  ["c", "script_avoid_splines_reset", "script_avoid_splines[i].key = -1;", "script_avoid_splines[i].key = -2;"],
  ["c", "script_avoid_spline_in_use", "return false;", "return true;"],
  ["c", "script_alloc_avoid_spline", "script_avoid_splines[slot].spline = spline;", "script_avoid_splines[slot].spline = spline + 1;"],
  ["c", "script_free_avoid_spline", "script_avoid_splines[i].key = -1;", "script_avoid_splines[i].key = -2;"],
  ["i", "str_copy_append_32", "size_t room = 32 - strlen(suffix);", "size_t room = 31 - strlen(suffix);"],
  ["i", "filename_has_cscript_suffix", "if (len < suffix_len + 1)", "if (len < suffix_len + 2)"],
  ["i", "script_object_spawn_at_navpoint", "c->start_navpoint = np;", ";"],
  ["i", "script_parse_navpoint", "ray.start.y += 2.0f;", "ray.start.y += 2.5f;"],
  ["i", "script_parse_navpoints", "np->level_item = -1;", "np->level_item = -2;"],
  ["i", "script_parse_objects", "a->arg0c = 0xcdcdcd;", "a->arg0c = 0xcdcdce;"],
  ["i", "script_object_copy_from_template", "c->flags |= 0x2000000;", "c->flags |= 0x1000000;"],
  ["i", "navpoint_find", "return &cutscene_navpoints[i];", "return &cutscene_navpoints[0];"],
  ["i", "navpoint_get_position", "orient->set_from_angles(0.0f, 0.0f, navpoints[i].heading);", "orient->set_from_angles(0.0f, 0.1f, navpoints[i].heading);"],
  ["i", "script_action_walk_to", "path->flags |= 2;", "path->flags |= 4;"],
  ["i", "script_action_wait_at", "c->walk_to_point(pos, 100);", "c->walk_to_point(pos, 99);"],
  ["i", "script_action_do_state", "1.0f);", "0.5f);"],
  ["i", "script_action_play_action", "c->flags |= 0x1000;", "c->flags |= 0x2000;"],
  ["i", "script_action_die", "c->flags |= 0x80;", "c->flags |= 0x40;"],
  ["i", "script_action_goto", "so->cur_action = i;", "so->cur_action = i + 1;"],
  ["i", "script_action_wander", "c->ai.goals[g].flags |= 0x20;", "c->ai.goals[g].flags |= 0x40;"],
  ["i", "script_action_follow", "so->timer.SetTimeout(seconds * 1000);", "so->timer.SetTimeout(seconds * 999);"],
  ["i", "script_action_combat_mode", "c->prop_tag = 0;", "c->prop_tag = 1;"],
  ["i", "script_action_replace_weapon", ".slot = 9;", ".slot = 8;"],
  ["i", "script_action_replace_armor", "if (s == 6 || s == 8)", "if (s == 6)"],
  ["i", "script_entry_start", "so->timer.SetTimeout(5000);", "so->timer.SetTimeout(5001);"],
  ["i", "script_entry_advance", "so->end_mode = -1;", "so->end_mode = -2;"],
  ["i", "script_entry_check_done", "done = cutscene_data == NULL;", "done = cutscene_data != NULL;"],
  ["i", "script_object_near_player_dist", "<= dist * dist", ">= dist * dist"],
  ["i", "script_navpoint_near_player_dist", "<= dist * dist", ">= dist * dist"],
  ["i", "script_check_visit_count", ">= count", "> count"],
  ["i", "script_entry_jump_to_sequence", "c->ai.go_idle();", ";"],
  ["i", "script_build_avoid_spline", "def.count = n * 2;", "def.count = n * 2 - 1;"],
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
const lib = join(out, "libls_common.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ls_common", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "ls_common", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_LS_COMMON"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_ls_common.cpp"), join(out, "rust_ls_common.o"));
// Every function the glue defines except the shims (rs_ls_common_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_ls_common_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "ls_common", "difftest.cpp"), join(out, "difftest.o"));

function build(unitFiles, tag) {
  const objs = [compile(unitFiles.c, join(out, `c${tag}.o`)), compile(unitFiles.i, join(out, `i${tag}.o`)), glueObj, testObj];
  const exe = join(out, `ls_common-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-Wl,--image-base,0x400000",
    "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  // A function stub (a mangled name) logs itself; a datum is zeros.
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
  const r = spawnSync(exe, [opt("--cases", "103000"), opt("--seed", "1")], { stdio: "inherit" });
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
  // A mutant that makes a loop endless (level_ambient_remove's, for one: level_script_leave removes record 0 until the
  // table is empty) hangs the test: after 60 s it is stopped and counts as caught (a behaviour change the C++ shows).
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "10300" : "103000"), opt("--seed", "1")], { encoding: "latin1", timeout: 60000 });
  const text = r.stderr || "";
  if (r.error && r.error.code === "ETIMEDOUT") {
    console.log(`mutant ${m[1]}: timed out after 60 s (an endless loop) -> caught`);
    continue;
  }
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(text);
  const total = /ls_common difftest: (\d+) differences/.exec(text);
  // A mutant that crashes the test (an access violation: script_object_find's -2 indexes script_objects[-2]) changed
  // the behaviour too: caught.
  const crashed = !row && r.status !== 0 && r.status !== 1;
  const caught = (row && Number(row[2]) > 0) || crashed;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status}${crashed ? ", a crash" : ""})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
