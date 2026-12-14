// The differential test of the Rust port's ai module (2026-12-14, round 3; src/rust/notes/ai.md): all 80 ported
// functions of the AI unit (game/ai.cpp) on random fake worlds, the C++ reference body against the Rust export, with
// mocks that log every call into other C++ and answer from the world or a generator restarted at the same seed for
// both sides. See src/rust/pathfinding/src/ai/difftest.cpp. No game files.
//
//   node tools/rust-ai-difftest.mjs [--cases N (240000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (16,000 cases each, 200 calls per function) and prints one line per
// mutant; exit code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/ai/difftest_root.rs). The unit is compiled
// with RUST_AI (its bodies become cpp_<name>), the glue modern/rust_ai.cpp for the Rust's shims; the glue object's
// functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public names, which call
// the C++ bodies, win. The unit and the glue are compiled with -Dprintf=dt_printf (class_die's two lines go to the
// call log). Game functions nothing here calls are generated as stubs (named by a first link), as in
// tools/rust-ai_think-difftest.mjs (this file's model). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/ai-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "ai-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "ai.cpp");

// One deliberate change per tested function: [function, text in its body, replacement]. Applied to the first match
// after the function's definition line.
const MUTANTS = [
  ["call_for_help", "c->ai_add_goal9(&owner->pos, owner->layer, 1000, 1);", "c->ai_add_goal9(&owner->pos, owner->layer, 999, 1);"],
  ["init", "perception_timer.SetRandomTimeout(0, 50);", "perception_timer.SetRandomTimeout(0, 51);"],
  ["shutdown", "    ai_path_free(path);", "    ai_path_free(NULL);"],
  ["reset", "owner->stance_blend = 1.0f;", "owner->stance_blend = 0.5f;"],
  ["reset_party_member", "owner->ground_face = -1;", "owner->ground_face = -2;"],
  ["count_attack_slots_used", "n++;", "n += 2;"],
  ["attack_slot_direction", "case 2: out->x = -0.8090169f;", "case 2: out->x = -0.809f;"],
  ["pick_attack_slot", "best_slot = i;", "best_slot = i & 3;"],
  ["claim_attack_slot", "attackers[slot].timer.SetTimeout(ms);", "attackers[slot].timer.SetTimeout(ms + 1);"],
  ["offset_point_sideways", "d.y = 0.0f;", "d.y = 0.5f;"],
  ["ai_frame", "ai_prof_frame_us += t1 - t0;", "ai_prof_frame_us += t1 - t0 + 1;"],
  ["ai_update_perception", "radius *= 5.0f;", "radius *= 4.0f;"],
  ["is_traveling_sub0", "submode == 0)", "submode == 1)"],
  ["is_traveling_sub1", "submode == 1)", "submode == 2)"],
  ["is_following_leader", "goals[0].id == cur_goal", "goals[0].id != cur_goal"],
  ["is_combat_e_or_sneak_attack", "submode == AIS_LEAVE_SNEAKING", "submode == AIS_ENTER_HIDING"],
  ["is_attacking", "submode == 0x1f", "submode == 0x1e"],
  ["is_combat_sub10", "submode == AIS_RANGED_COMBAT", "submode == AIS_CLOSE_COMBAT"],
  ["is_combat_sub16_17", "submode == AIS_GET_FAR", "submode == AIS_TRANSITION"],
  ["is_combat_sub16", "submode == AIS_GET_CLOSE", "submode == AIS_GET_FAR"],
  ["is_casting", "if (mode == AI_STATE_CAST_SPELL)", "if (mode == AI_STATE_COMBAT)"],
  ["is_combat_sub11", "submode == AIS_BACKSTAB", "submode == AIS_RANGED_COMBAT"],
  ["is_mode", "(sub == -1 || submode == sub)", "(sub == -1 || submode != sub)"],
  ["set_mode", "flags &= ~0x90;", "flags &= ~0x80;"],
  ["get_mode", "return mode;", "return submode;"],
  ["set_18", "combat_style = style;", "combat_style = style + 1;"],
  ["get_combat_style", "return 2;", "return 3;"],
  ["path_get_destination", "*out = n->pos;", "*out = path->pos;"],
  ["count_engaged_attackers", "c->ai.goal_find(4, AI_GOAL_ATTACK", "c->ai.goal_find(5, AI_GOAL_ATTACK"],
  ["count_attackers", "c->ai.is_attacking()", "c->ai.is_combat_sub10()"],
  ["can_backstab_target", "if (d.dot(back) > 0.707f)", "if (d.dot(back) > 0.5f)"],
  ["go_inactive", "set_mode(AI_STATE_INACTIVE, -1);", "set_mode(AI_STATE_INACTIVE, 0);"],
  ["go_idle", "flags &= ~0x10000010;", "flags &= ~0x10000000;"],
  ["go_mount_idle", "set_mode(AI_STATE_MOUNT_IDLE, -1);", "set_mode(AI_STATE_MOUNT_IDLE, 0);"],
  ["begin_emerge", "owner->obj_flags |= 1;", "owner->obj_flags |= 3;"],
  ["class_die", "owner->obj_flags |= 4;", "owner->obj_flags |= 6;"],
  ["travel_to_xyz", "set_mode(AI_STATE_TRAVELING, 1);", "set_mode(AI_STATE_TRAVELING, 2);"],
  ["travel_to_point", "set_mode(AI_STATE_TRAVELING, 2);", "set_mode(AI_STATE_TRAVELING, 3);"],
  ["path_begin", "path_step = 0;", "path_step = 1;"],
  ["set_path", "path_begin();", "path_step = 5;"],
  ["path_find_new", "ai->path_timer_a.SetTimeout(1000);", "ai->path_timer_a.SetTimeout(1001);"],
  ["path_find_append", "n->next = piece;", "n->next = NULL;"],
  ["path_to", "if (!ai_do_frame_active)", "if (ai_do_frame_active)"],
  ["add_travel", "f = 0x200;", "f = 0x201;"],
  ["add_attack", "goals_remove_type1();", "goals_clear();"],
  ["set_combat_mode_goal", "goal_remove(g);", "goal_remove(g + 1);"],
  ["add_cast_spell", "goal_add(AI_GOAL_CAST_SPELL, priority", "goal_add(AI_GOAL_CAST_SPELL, priority + 1"],
  ["add_cast_at_target", "spell != 5 && spell != 3", "spell != 5 && spell != 4"],
  ["add_cast_at_point", "pos, layer, spell, 0.0f);", "pos, layer + 1, spell, 0.0f);"],
  ["add_move_to", "f = 0x10;", "f = 0x11;"],
  ["add_move_to_timed", "AI_NO_SPELL, f);", "AI_NO_SPELL, f + 1.0f);"],
  ["add_skill_from_behind", "<= 2.0f)", "<= 3.0f)"],
  ["knock_down_local", "timer.SetTimeout(0);", "timer.SetTimeout(1);"],
  ["knock_down", "mp_broadcast_ai_disable(owner, 0, disable_ms);", "mp_broadcast_ai_disable(owner, 2, disable_ms);"],
  ["disable_2f_local", "set_mode(AI_STATE_DISABLED, AIS_PUSHED);", "set_mode(AI_STATE_DISABLED, AIS_STUNNED);"],
  ["disable_2f", "mp_broadcast_ai_disable(owner, 1, 0);", "mp_broadcast_ai_disable(owner, 1, 1);"],
  ["disable_31", "owner->set_flag_2_4(-1);", "owner->set_flag_2_4(-2);"],
  ["add_hide", "return 0;", "return 1;"],
  ["add_sneak", "goal_add(AI_GOAL_SNEAK, AI_DIRECT_PRIORITY", "goal_add(AI_GOAL_SNEAK, AI_DIRECT_PRIORITY - 1"],
  ["attack_target", "target = t->handle;", "target = t->handle + 1;"],
  ["attack_target_sub10", "target = t->handle;", "target = t->handle + 1;"],
  ["net_attack_target", "set_mode(AI_STATE_COMBAT, AIS_BACKSTAB);", "set_mode(AI_STATE_COMBAT, AIS_CHARGE);"],
  ["start_travel", "path_step = 0;", "path_step = 2;"],
  ["charge_target", "travel_dest = t->pos;", "travel_dest = owner->pos;"],
  ["travel_to_current_dest", "flags &= ~0x10000000;", "flags &= ~0x1000000;"],
  ["enter_sneaking", "timer44.invalidate();", "timer44.reset();"],
  ["enter_hiding", "set_mode(AI_STATE_HIDING, AIS_ENTER_HIDING);", "set_mode(AI_STATE_HIDING, AIS_LEAVE_HIDING);"],
  ["save", "*(int *)(out + n) = goals[i].layer;", "*(int *)(out + n) = goals[i].spell;"],
  ["load", "goals[i].target = -1;", "goals[i].target = -2;"],
  ["ai_global_init", "v->y = 0.0f;", "v->y = 1.0f;"],
  ["ai_do_frame", "((Character *)o)->flags &= ~0x4000;", "((Character *)o)->flags &= ~0x4001;"],
  ["enter_combat", "set_mode(AI_STATE_COMBAT, -1);", "set_mode(AI_STATE_COMBAT, 0);"],
  ["is_disabled_2c", "AIS_TRIPPED_FALL);", "AIS_TRIPPED_UP);"],
  ["is_knocked_down", "AIS_TRIPPED_DOWN);", "AIS_TRIPPED_FALL);"],
  ["is_disabled_2e", "AIS_TRIPPED_UP);", "AIS_TRIPPED_DOWN);"],
  ["is_disabled_any", "is_disabled_2c() || is_knocked_down()", "is_disabled_2c() && is_knocked_down()"],
  ["can_be_knocked_down", "owner->has_status(STATUS_PARALYZE) == true", "owner->has_status(STATUS_PARALYZE + 1) == true"],
  ["cast_effect_tracks_reset", "cast_effect_tracks[i].spell = -1;", "cast_effect_tracks[i].spell = -2;"],
  ["cast_effect_track_add", "cast_effect_tracks[i].handle = handle;", "cast_effect_tracks[i].handle = handle + 1;"],
  ["cast_effect_track_count", "n++;", "n += 2;"],
];

// The four one-line think hooks have no definition line of their own (their body is on it): their text is searched
// from the top.
function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  const at = t.indexOf(from, def ? def.index : 0);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found${def ? " after the definition" : ""}`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libai.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ai_rs", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "ai", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_AI"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_ai.cpp"), join(out, "rust_ai.o"), ["-Dprintf=dt_printf"]);
// Every function the glue defines except the shims (rs_cb_ai_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cb_ai_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "ai", "difftest.cpp"), join(out, "difftest.o"));

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`), ["-Dprintf=dt_printf"]);
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `ai-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  // The last mutant's exe can still be locked for a moment (a transient "Permission denied", Observed 2026-12-14):
  // the link is retried up to five times, a second apart.
  let l = link([so]);
  for (let k = 0; k < 5 && l.status && /Permission denied/.test((l.stdout || "") + (l.stderr || "")); k++) {
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 1000);
    l = link([so]);
  }
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return { exe, stubs: stubs.length };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(unitPath, "");
  console.log(`built ${exe} (${stubs} stubs)`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "240000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const text = readFileSync(unitPath, "utf8");
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant.cpp");
  writeFileSync(file, mutate(text, m));
  const { exe } = build(file, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "16000" : "80000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("ai difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
