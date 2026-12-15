// The differential test of the Rust port's late_bosses module (2026-12-15, round 4; src/rust/notes/late_bosses.md):
// all 72 functions of the Evil Urath, Luminar and Titus units on random fake worlds, the C++ reference body against the
// Rust export, with mocks that log every call into other C++ (floats as bits) and one deterministic generator for
// frand / rand. See src/rust/pathfinding/src/late_bosses/difftest.cpp. No game files.
//
//   node tools/rust-late_bosses-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--hist] [--mutate NAME|all]
//
// --hist prints each function's return values (proof of reach). --mutate NAME: the negative control. The C++ unit
// holding NAME is copied into the build folder with one deliberate one-line change in function NAME (the table below;
// never in the source tree), and the test must report differences for that function. --mutate all runs every mutant
// in turn and prints one line per mutant; exit code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/late_bosses/difftest_root.rs). The units are
// compiled with RUST_LATE_BOSSES (their bodies become cpp_<name>), the glue modern/rust_late_bosses.cpp for the Rust's
// shims; the glue object's functions other than the shims (rs_late_bosses_cb_*) are renamed (llvm-objcopy
// --redefine-sym) so the test's own public names, which call the C++ bodies, win. Game functions and data nothing here
// defines are generated as stubs (named by a first link), as in tools/rust-small_bosses-difftest.mjs; the stub list is
// written to the build folder, and none of the mocked functions may appear in it (checked). Needs CLANG_DIR
// (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/late_bosses-difftest. Exit code: the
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
const out = join(repo, "build", "late_bosses-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = ["unnamed_evil_urath_0x4c4170", "unnamed_luminar_0x4c8d10", "unnamed_titus_0x4c20e0"];
const unitPath = (u) => join(src, "game", `${u}.cpp`);
const harness = join(repo, "src", "rust", "pathfinding", "src", "late_bosses");

// One deliberate change per function, then more for the branch families of the larger functions and width mutants
// (an f64 evaluation of the 64-bit build rounded to f32 early): [function, text in its body, replacement]. Applied to
// the first match after the function's definition line, in the unit that defines it.
const MUTANTS = [
  // Evil Urath
  ["cmd_urath_combat", "evil_urath_combat_enabled = true;", "evil_urath_combat_enabled = false;"],
  ["evil_urath_leap_check_path", "len = d.len() * t;", "len = d.len() * u;"],
  ["evil_urath_pick_teleport_point", "frand() > 0.5f", "frand() > 0.4f"],
  ["evil_urath_cast_spell", "find_move(7, variation)", "find_move(6, variation)"],
  ["evil_urath_filter_target", "t->flags |= 0x10;", "t->flags |= 0x80;"],
  ["boss_target_list_find_b", "return i;", "return i + 1;"],
  ["evil_urath_load_hook", "{\n}", "{\n    evil_urath_248bd04++;\n}"],
  ["evil_urath_unload", "{\n}", "{\n    evil_urath_248bd00++;\n}"],
  ["evil_urath_boss_load", "owner->ap = 10000;", "owner->ap = 10001;"],
  ["evil_urath_find_teleports", "\"$temple_0%d\", i + 1", "\"$temple_0%d\", i"],
  ["evil_urath_hold_height", "submode == AIS_URATH_LEAP_TRAVEL ||", "submode == AIS_URATH_LEAP_START ||"],
  ["evil_urath_ai_idle", "owner->flags &= ~0x1000;", "owner->flags &= ~0x1001;"],
  ["evil_urath_ai_frame", "evil_urath_pending_mode = -1;", "evil_urath_pending_mode = -2;"],
  ["evil_urath_check_stage", "evil_urath_casting_spell = -1;", "evil_urath_casting_spell = -2;"],
  ["evil_urath_ai_leap_start", "evil_urath_leap_start_y = owner->pos.y;", "evil_urath_leap_start_y = owner->pos.y + 1.0f;"],
  ["evil_urath_ai_leap_rise", "evil_urath_leap_rise_speed = 1.5f;", "evil_urath_leap_rise_speed = 1.25f;"],
  ["evil_urath_ai_leap_rise", "evil_urath_leap_fall_speed = a / b + a / b;", "evil_urath_leap_fall_speed = a / b;"],
  ["evil_urath_ai_leap_rise", "if (speed < 3.0f)", "if (speed < 2.0f)"],
  ["evil_urath_ai_leap_rise", "((top - evil_urath_leap_height) * 0.5f)", "(float)((top - evil_urath_leap_height) * 0.5f)"],
  ["evil_urath_ai_leap_rise", "a = evil_urath_leap_peak_y * (1.0f / 3.0f);", "a = evil_urath_leap_peak_y * (float)(1.0f / 3.0f);"],
  ["evil_urath_ai_leap_travel", "if (left < evil_urath_leap_peak_y)", "if (left > evil_urath_leap_peak_y)"],
  ["evil_urath_ai_leap_travel", "set_mode(AI_STATE_COMBAT, AIS_URATH_LEAP_LAND);", "set_mode(AI_STATE_COMBAT, AIS_URATH_LEAP_RISE);"],
  ["evil_urath_ai_leap_travel", "evil_urath_leap_height - evil_urath_leap_fall_speed * reported_frametime;",
    "evil_urath_leap_height - (float)(evil_urath_leap_fall_speed * reported_frametime);"],
  ["evil_urath_ai_leap_land", "owner->layer = evil_urath_leap_target->layer;", "owner->layer = evil_urath_leap_target->layer + 1;"],
  ["evil_urath_ai_leap_land", "| URATH_ON_BALCONY;", "| URATH_ON_FLOOR;"],
  ["evil_urath_ai_select_action", "list[index].dist > 15.0f", "list[index].dist > 14.0f"],
  ["evil_urath_ai_select_action", "weights[1] = 0.8571429f;", "weights[1] = 0.857f;"],
  ["evil_urath_ai_select_action", "frac < 0.4f", "frac < 0.45f"],
  ["evil_urath_ai_select_action", "index = rand() % 6;", "index = rand() % 7;"],
  ["evil_urath_ai_select_action", "(float)fabs(owner->pos.y - t->pos.y) > 7.0f", "(float)fabs(owner->pos.y - t->pos.y) > 6.0f"],
  ["evil_urath_ai_select_action", "evil_urath_set_attack_timer(5000, 15000);", "evil_urath_set_attack_timer(5000, 15001);"],
  ["evil_urath_set_attack_timer", "min_ms + (int)", "min_ms + 1 + (int)"],
  ["evil_urath_set_attack_timer", "(int)(frand() * (max_ms - min_ms))", "(int)(float)(frand() * (max_ms - min_ms))"],
  // Luminar
  ["cmd_stage", "command_argument_int < 4", "command_argument_int < 5"],
  ["luminar_boss_load", "owner->type = 9;", "owner->type = 8;"],
  ["luminar_boss_load", "luminar_pickup_reach = (float)(sqrt(z * z + x * x) + 0.02f);", "luminar_pickup_reach = (float)sqrt(z * z + x * x) + 0.02f;"],
  ["luminar_boss_load", "+ sqrt(swing.x * swing.x + swing.y * swing.y + swing.z * swing.z)) * 0.5f);",
    "+ (float)sqrt(swing.x * swing.x + swing.y * swing.y + swing.z * swing.z)) * 0.5f);"],
  ["luminar_free_bitmap", "level_light_scale = 1.0f;", "level_light_scale = 0.5f;"],
  ["luminar_frame_hook", "ray._unk18 = 0.01f;", "ray._unk18 = 0.02f;"],
  ["luminar_frame_hook", "luminar_throw_gravity = 0.0f;", "luminar_throw_gravity = 1.0f;"],
  ["luminar_frame_hook", "h->pos.y += 0.5f;", "h->pos.y += 0.25f;"],
  ["luminar_frame_hook", "damp = 1.0f - reported_frametime * 0.75f;", "damp = 1.0f - reported_frametime * 0.7f;"],
  ["luminar_frame_hook", "h->find_move(8, 1)", "h->find_move(8, 2)"],
  ["luminar_frame_hook", "luminar_throw_velocity.y - luminar_throw_gravity * reported_frametime;",
    "luminar_throw_velocity.y - (float)(luminar_throw_gravity * reported_frametime);"],
  ["luminar_frame_hook", "luminar_throw_gravity = reported_frametime * 9.8f + luminar_throw_gravity;",
    "luminar_throw_gravity = (float)(reported_frametime * 9.8f) + luminar_throw_gravity;"],
  ["luminar_ai_select_action", "frac < 0.3333f", "frac < 0.34f"],
  ["luminar_ai_select_action", "luminar_grab_cooldown = 30.0f;", "luminar_grab_cooldown = 31.0f;"],
  ["luminar_ai_select_action", "luminar_stage == 3 && luminar_teleport_timer.elapsed()", "luminar_stage == 2 && luminar_teleport_timer.elapsed()"],
  ["luminar_ai_select_action", "luminar_grab_cooldown < 0.0f", "luminar_grab_cooldown < 1.0f"],
  ["luminar_ai_select_action", "owner->flags |= CF_HIDDEN;", "owner->flags |= 0x10;"],
  ["luminar_ai_idle", "luminar_ai_select_action(NULL);", "luminar_ai_select_action(owner);"],
  ["luminar_ai_frame", "luminar_beam_timer.SetTimeout(6000);", "luminar_beam_timer.SetTimeout(6001);"],
  ["luminar_ai_frame", "attack_range = luminar_melee_reach - off;", "attack_range = luminar_melee_reach + off;"],
  ["luminar_ai_frame", "set_mode(mode, AIS_CLOSE_COMBAT);", "set_mode(mode, AIS_GET_CLOSE);"],
  ["luminar_ai_frame", "luminar_ai_release();\n        choose = false;", "luminar_ai_release();\n        choose = true;"],
  ["luminar_choose_melee_move", "if (d > -0.5f)", "if (d > -0.4f)"],
  ["luminar_choose_melee_move", "< 0.15f", "< 0.2f"],
  ["luminar_ai_melee", "owner->info->attack_radius + 0.19f", "owner->info->attack_radius + 0.2f"],
  ["luminar_ai_melee", "claim_attack_slot(owner, t, 0, -1);", "claim_attack_slot(owner, t, 1, -1);"],
  ["luminar_try_start_grab", "if (t->type != 7)", "if (t->type != 4)"],
  ["luminar_ai_grab_approach", "find_move(0, 0x86)", "find_move(0, 0x85)"],
  ["luminar_ai_grab", "t->add_hp(-96.0f", "t->add_hp(-95.0f"],
  ["luminar_ai_grab", "owner->hp - 250.0f", "owner->hp - 251.0f"],
  ["luminar_start_release", "1.0f, true, false, false", "1.0f, false, false, false"],
  ["luminar_ai_release", "luminar_release_timer.SetTimeout(10000);", "luminar_release_timer.SetTimeout(10001);"],
  ["luminar_teleport_out", "d.x *= 14.0f;", "d.x *= 13.0f;"],
  ["luminar_teleport_out", "luminar_teleport_timer.SetTimeout(500);", "luminar_teleport_timer.SetTimeout(501);"],
  ["luminar_teleport_out", "!(c->flags & (CF_DEAD | CF_HIDDEN))", "!(c->flags & CF_DEAD)"],
  ["luminar_teleport_in", "(t - 85.0f) * 25.5f", "(t - 85.0f) * 25.0f"],
  ["luminar_teleport_in", "k = (t - 73.0f) * (1.0f / 12.0f);", "k = (t - 73.0f) * (float)(1.0f / 12.0f);"],
  ["luminar_teleport_in", "owner->flags &= ~CF_ON_GROUND;", "owner->flags &= ~CF_HIDDEN;"],
  ["luminar_ai_beam_move_end", "if (luminar_stage == 3) {", "if (luminar_stage == 2) {"],
  ["luminar_beam_start", "d2 > 400.0f", "d2 > 300.0f"],
  ["luminar_beam_start", "> 2.0f", "> 3.0f"],
  ["luminar_beam_start", "luminar_move_anim = owner->play_move((int)m, 1.0f, true, false, false);",
    "luminar_move_anim = owner->play_move((int)m, 1.0f, false, true, false);"],
  ["luminar_beam_hit", "* 1.05f", "* 1.1f"],
  ["luminar_beam_hit", "t->add_hp(-125.0f", "t->add_hp(-124.0f"],
  ["luminar_beam_hit", "if (!t || !t->add_hp(-125.0f, owner->handle, 1, false))\n        return;",
    "if (!t || !t->add_hp(-125.0f, owner->handle, 1, false)) {\n        luminar_beam_hit_done = 2;\n        return;\n    }"],
  ["luminar_beam_hit", "luminar_beam_timer.SetTimeout(20000);", "luminar_beam_timer.SetTimeout(20001);"],
  ["luminar_hold_attack", "? false : true", "? true : true"],
  ["luminar_can_switch_target", "SetTimeout(5000)", "SetTimeout(5001)"],
  ["luminar_delay_next_attack", "ms += 100;", "ms += 101;"],
  ["predict_owner_position", "*out = owner->orient.fvec * s + owner->pos;", "*out = owner->orient.uvec * s + owner->pos;"],
  // Titus
  ["cmd_titus_stage", "command_argument_int <= 3", "command_argument_int <= 4"],
  ["cmd_titus_combat", "titus_combat_enabled = true;", "titus_combat_enabled = false;"],
  ["titus_filter_target", "t->flags |= 4;", "t->flags |= 0x10;"],
  ["titus_target_list_any_within", "list[i].character && list[i].dist < range", "list[i].dist < range"],
  ["titus_update_turn_lock", "c->cur_move->id == 5", "c->cur_move->id == 4"],
  ["titus_reset_attack_timers", "SetTimeout(10000);", "SetTimeout(10001);"],
  ["titus_reset_stage_timers", "SetTimeout(25000);", "SetTimeout(25001);"],
  ["titus_stage1_reset", "{\n}", "{\n    titus_flags ^= 4;\n}"],
  ["titus_unload", "{\n}", "{\n    titus_248b950++;\n}"],
  ["titus_boss_load", "titus_rock_erupt_move = owner->find_move(9, 1);", "titus_rock_erupt_move = owner->find_move(9, 2);"],
  ["titus_init_move_tables", "titus_move_22 = &titus_moves[2][2];", "titus_move_22 = &titus_moves[2][3];"],
  ["titus_check_stage", "frac < 0.66f", "frac < 0.7f"],
  ["titus_check_stage", "titus_forced_stage = 0;", "titus_forced_stage = 1;"],
  ["titus_check_stage", "owner->flags |= CF_HIDDEN;", "owner->flags |= 0x10;"],
  ["titus_end_attack", "titus_current_move = NULL;", "titus_current_move = titus_move_0;"],
  ["titus_ai_frame", "disable_timer.invalidate();", "disable_timer.reset();"],
  ["titus_ai_frame", "combat_close_in(target);", "combat_melee_attack(target);"],
  ["titus_ai_frame", "if (result == 3)", "if (result == 1)"],
  ["titus_ai_select_action", "return titus_current_move ? 5 : 0;", "return titus_current_move ? 5 : 1;"],
  ["titus_ai_select_action", "titus_action_timer.GetElapsedTime() > 8000", "titus_action_timer.GetElapsedTime() > 7000"],
  ["titus_ai_select_action", "    if (titus_current_move)\n        return 5;", "    if (titus_current_move)\n        return 4;"],
  ["titus_ai_select_action", "weights[2] = 0.2f;", "weights[2] = 0.25f;"],
  ["titus_ai_select_action", "handle, false, 0x80000000);", "handle, false, 0x40000000);"],
  ["titus_ai_select_action", "titus_flags &= ~1;", "titus_flags &= ~3;"],
  ["titus_ai_select_action", "if (frand() > 0.5f)", "if (frand() > 0.6f)"],
  ["titus_ai_select_action", "titus_move10_timer.SetTimeout(20000);", "titus_move10_timer.SetTimeout(20003);"],
  ["titus_ai_select_action", "weights[0] = 0.5f;", "weights[0] = 0.6f;"],
  ["titus_ai_select_action", "titus_stage_timer_a.SetTimeout(50000);", "titus_stage_timer_a.SetTimeout(50001);"],
  ["titus_ai_select_action", "titus_stage_timer_a.SetTimeout(15000);", "titus_stage_timer_a.SetTimeout(15001);"],
  ["titus_ai_select_action", "titus_target_handle, false, 8);", "titus_target_handle, false, 9);"],
  ["titus_ai_select_action", "titus_pending_mode = AIS_TITUS_ROCK_ERUPT;", "titus_pending_mode = 0x3d;"],
  ["titus_ai_select_action", "weights[1] = 0.6f;", "weights[1] = 0.7f;"],
  ["titus_set_attack_timer", "min_ms + (int)", "min_ms + 1 + (int)"],
  ["titus_set_attack_timer", "(int)(frand() * (max_ms - min_ms))", "(int)(float)(frand() * (max_ms - min_ms))"],
  ["titus_update_offense_points", "pt->dir = orient.uvec;", "pt->dir = orient.fvec;"],
  ["titus_ai_idle", "titus_current_move = NULL;", "titus_current_move = titus_move_0;"],
  ["titus_get_attack_reach", "return 10.0f;", "return 9.0f;"],
  ["titus_knock_down_party", "< 36.0f", "< 30.0f"],
  ["titus_knock_down_party", "rand_int_range(6000, 9000)", "rand_int_range(6000, 9001)"],
  ["titus_knock_down_party", "frand() < 0.8f", "frand() < 0.7f"],
  ["titus_knock_down_party", "target->handle, NULL, -1, 0, 0, 0);", "target->handle, NULL, -1, 1, 0, 0);"],
  ["titus_get_attack_kind", "return 3;", "return 2;"],
  ["titus_hold_attack", "titus_get_attack_kind(boss) == 4", "titus_get_attack_kind(boss) == 3"],
  ["titus_collect_area_hits", "dz * dz + dx * dx < 36.0f", "dz * dz + dx * dx < 30.0f"],
  ["titus_apply_area_hits", "for (i = 0;", "for (i = 1;"],
  ["titus_ai_rock_erupt", "set_mode(AI_STATE_COMBAT, AIS_TITUS_ERUPT_NEXT);", "set_mode(AI_STATE_COMBAT, AIS_TITUS_ERUPT_WAIT);"],
  ["titus_start_rock_erupt", "AIS_TITUS_ERUPT_WAIT", "AIS_TITUS_ERUPT_NEXT"],
  ["titus_ai_wait_rock_erupt_fx", "if (fx_is_finished(", "if (!fx_is_finished("],
  ["titus_cast_special", "999999", "999998"],
  ["titus_cast_special", "perform_spell_cast(SPELL_TITUS_CAST, false)", "perform_spell_cast(SPELL_TITUS_CAST, true)"],
  ["titus_rock_erupt_damage", "< 64.0f", "< 60.0f"],
  ["titus_rock_erupt_damage", "for (p = party_list.next;", "for (p = party_list.next->next;"],
  ["titus_rock_erupt_damage", "float damage = (frand() * 0.6f + 0.7f) * 120.0f;", "float damage = (float)(frand() * 0.6f + 0.7f) * 120.0f;"],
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
const lib = join(out, "liblate_bosses.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "late_bosses", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(harness, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_LATE_BOSSES"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_late_bosses.cpp"), join(out, "rust_late_bosses.o"));
// Every function the glue defines except the shims (rs_late_bosses_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_late_bosses_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(harness, "difftest.cpp"), join(out, "difftest.o"));
// The functions the test mocks (difftest.cpp defines them): none may be left to a stub.
const mocked = (spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", testObj], { encoding: "latin1" }).stdout || "")
  .split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1]);
const unitObjs = Object.fromEntries(UNITS.map((u) => [u, compile(unitPath(u), join(out, `${u}.o`))]));

function build(objsOfUnits, tag) {
  const objs = [...objsOfUnits, glueObj, testObj];
  const exe = join(out, `late_bosses-difftest${tag}.exe`);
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
  return { exe, stubs: stubs.length, fns: fns.length, fnList: fns };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs, fns, fnList } = build(Object.values(unitObjs), "");
  console.log(`built ${exe} (${stubs} stubs, ${fns} of them functions returning at once, never called by the tested code: build/late_bosses-difftest/stubs.txt)`);
  if (args.includes("--stubs")) console.log(fnList.join("\n"));
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1"), ...(args.includes("--hist") ? ["hist"] : args.includes("--trace") ? ["trace"] : [])], { stdio: "inherit" });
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
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("late_bosses difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]} [${m[2].split("\n")[0].slice(0, 60)}]: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
