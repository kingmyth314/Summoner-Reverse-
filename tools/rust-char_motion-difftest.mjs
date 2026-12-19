// The differential test of the Rust port's char_motion module (2026-12-19, round 11; src/rust/notes/char_motion.md):
// the 60 movement functions of game/living_entity.cpp on random small worlds, the C++ body against the Rust export,
// with mocks that log every call into other code. See src/rust/pathfinding/src/char_motion/difftest.cpp. No game files.
//
//   node tools/rust-char_motion-difftest.mjs [--cases N (300000)] [--seed S (1)] [--only NAME]
//                                            [--mutants] [--check-glue] [--naive] [--no-run]
//
// --mutants: the negative control. Every row of MUTANTS changes one expression of the C++ copy when cm_mutant has its
//   number (one build, the number on the command line); each must give a difference in its function. Exit code 0 only
//   if every mutant was caught.
// --check-glue: the glue's --rust-check wrappers run in place of the Rust exports: each must leave the C++ result and
//   world and count no difference. With --mutants: the wrappers of the compared functions must count the mutant.
// --naive: the Rust with its wide expressions in f32 (--cfg cm_naive): must give differences.
//
// The unit is compiled from a copy in the build folder: the planted changes, and without the definitions of four
// functions of other lanes that the module calls (clang would inline them past the mocks). Needs CLANG_DIR and rustc
// with the x86_64-pc-windows-gnullvm target. Output: build/char_motion-difftest.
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
const out = join(repo, "build", "char_motion-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const here = join(repo, "src", "rust", "pathfinding", "src", "char_motion");
const checkGlue = args.includes("--check-glue"), naive = args.includes("--naive");
// Each mode has its own files, so the modes can run side by side.
const tag = (checkGlue ? "-check" : "") + (naive ? "-naive" : "");

// [function, text in its body, the text with $M (true when this mutant is on)].
const MUTANTS = [
  ["is_in_view", "r * r * radius_scale >", "r * r * ($M ? radius_scale * 1.1f : radius_scale) >"],
  ["is_in_view", "1.5f * r", "($M ? 1.4f : 1.5f) * r"],
  ["place_at_party_start", "pos.y += 1.0f;", "pos.y += $M ? 0.9f : 1.0f;"],
  ["place_at_party_start", "orient = cur_character->orient;", "if (!$M) orient = cur_character->orient;"],
  ["place_at_marker", "layer = marker->layer;", "if (!$M) layer = marker->layer;"],
  ["has_line_of_sight_to_point", "ray._unk18 = 0.3f;", "ray._unk18 = $M ? 0.2f : 0.3f;"],
  ["has_line_of_sight_to", "p.y += target->size_height();", "if (!$M) p.y += target->size_height();"],
  ["update_head_look", "sign = -1.0f;", "sign = $M ? 1.0f : -1.0f;"],
  ["update_head_look", "lean > -1.5707964f", "lean > ($M ? -1.6f : -1.5707964f)"],
  ["size_radius", "if (type == 9)", "if (type == 9 && !$M)"],
  ["size_height", "character_size_heights[info->size]", "character_size_heights[$M ? 0 : info->size]"],
  ["shown_height", "return size_height();", "return $M ? 0.0f : size_height();"],
  ["distance_between_edges", "b += other->centre_offset;", "if (!$M) b += other->centre_offset;"],
  ["distance_between_edges", "(other->type == 9)", "(other->type == 9 && !$M)"],
  ["ai_travel_offset", "pos + offset", "$M ? offset : pos + offset"],
  ["walk_to_point", "!= 1.0f", "!= ($M ? 2.0f : 1.0f)"],
  ["ai_add_goal9", "ai.is_traveling_sub0() == 1", "ai.is_traveling_sub0() == ($M ? 0 : 1)"],
  ["find_ground", "flags &= ~CF_ON_GROUND;", "if (!$M) flags &= ~CF_ON_GROUND;"],
  ["find_ground", "if (!(lobjs[i0].flags & 0x40))", "if (!$M && !(lobjs[i0].flags & 0x40))"],
  ["find_ground", "get_layer_n(1) != layer", "get_layer_n($M ? 0 : 1) != layer"],
  ["character_probe_lobj_ground", "ray.dir.y = -4.0f;", "ray.dir.y = $M ? -5.0f : -4.0f;"],
  ["character_probe_lobj_ground", "hy > *best_y", "($M ? hy < *best_y : hy > *best_y)"],
  ["update_layer", "lobj_get_layer(ground_lobj)", "lobj_get_layer(ground_lobj) + ($M ? 1 : 0)"],
  ["find_overlap", "r = r_self * 0.75f;", "r = r_self * ($M ? 0.8f : 0.75f);"],
  ["find_overlap", "reach * reach", "reach * reach * ($M ? 0.9f : 1.0f)"],
  ["find_overlap", "step.y = 0.0f;", "if (!$M) step.y = 0.0f;"],
  ["anim_speed_at_blend", "loco_blend = old;", "if (!$M) loco_blend = old;"],
  ["get_698", "return 0.0f;", "return $M ? 1.0f : 0.0f;"],
  ["get_forward_velocity", "orient.fvec * forward_speed", "($M ? orient.rvec : orient.fvec) * forward_speed"],
  ["get_speed", "return 0.0f;", "return $M ? 1.0f : 0.0f;"],
  ["set_6ac", "target_speed = v;", "target_speed = $M ? -v : v;"],
  ["boss_anim_remap_in", "type == 9", "type == ($M ? 7 : 9)"],
  ["boss_anim_remap_out", "type == 9", "type == ($M ? 7 : 9)"],
  ["update_locomotion_anim", "loco_blend * 2.0f;\n        nset++;\n        mix.anim[nset] = walk;", "loco_blend * ($M ? 1.9f : 2.0f);\n        nset++;\n        mix.anim[nset] = walk;"],
  ["update_locomotion_anim", "run_speed = walk_speed;", "run_speed = $M ? 0.0f : walk_speed;"],
  ["update_locomotion_anim", "stand != combat", "(stand != combat || $M)"],
  ["update_locomotion_anim", "anim_hide_ready;", "$M ? anim_ready : anim_hide_ready;"],
  ["set_locomotion_speed", "run_speed - 0.01f <= speed", "run_speed - ($M ? 0.0f : 0.01f) <= speed"],
  ["set_locomotion_speed", "/ 2.0f + 0.5f", "/ ($M ? 2.1f : 2.0f) + 0.5f"],
  ["stopping_distance", "(rate * 2.0f)", "(rate * ($M ? 2.1f : 2.0f))"],
  ["distance_to_reach_blend", "info->speedup_rate", "($M ? info->slowdown_rate : info->speedup_rate)"],
  ["distance_to_reach_speed", "a * t * t / 2.0f", "a * t * t / ($M ? 2.1f : 2.0f)"],
  ["clip_move_to_navmesh", "ahead = target + *move;", "ahead = $M ? target : target + *move;"],
  ["clip_move_to_navmesh", "if (pf_point_is_navigable(&check, info->size, layer))", "if ($M || pf_point_is_navigable(&check, info->size, layer))"],
  ["clip_move_to_navmesh", "== 1) {\n                moved = true;", "== 1) {\n                moved = !$M;"],
  ["ai_move_frame", "speed += info->speedup_rate * speed_scale * frametime;", "speed += info->speedup_rate * speed_scale * frametime * ($M ? 1.1f : 1.0f);"],
  ["ai_move_frame", "slowdown_rate = info->slowdown_rate;", "if (!$M) slowdown_rate = info->slowdown_rate;"],
  ["ai_move_frame", "mdist > 0.01f", "mdist > ($M ? 0.02f : 0.01f)"],
  ["ai_move_frame", "h + q.w", "h + ($M ? q.x : q.w)"],
  ["ai_move_frame", "delta_v = t - centre_offset;", "delta_v = $M ? t : t - centre_offset;"],
  ["character_update_render_flag", "c->flags & 0x40000", "c->flags & ($M ? 0x20000 : 0x40000)"],
  ["move_frame", "- left) * move_turn_angle", "- ($M ? 0.0f : left)) * move_turn_angle"],
  ["move_frame", "move.len() > 0.1f", "move.len() > ($M ? 0.2f : 0.1f)"],
  ["move_frame", "pos_mod_text_timer -= reported_frametime;", "if (!$M) pos_mod_text_timer -= reported_frametime;"],
  ["move_frame", "case 0xbe:", "case 0xbe: if ($M) break;"],
  ["find_foot_bones", "\"BDBN-Foot-R\"", "$M ? \"BDBN-Foot-L\" : \"BDBN-Foot-R\""],
  ["play_footstep", "* 0.9f", "* ($M ? 0.8f : 0.9f)"],
  ["play_footstep", "else if (exp_repro_virtual)", "else if (exp_repro_virtual && !$M)"],
  ["update_footsteps", "play_footstep(&w, false);", "play_footstep(&w, $M);"],
  ["get_attack_range", "ratio > 0.25f", "ratio > ($M ? 0.3f : 0.25f)"],
  ["get_attack_range", "wpn->type->kind == 0", "(wpn->type->kind == 0 || $M)"],
  ["character_start_move_fade", "0.5f / dur", "($M ? 0.6f : 0.5f) / dur"],
  ["play_move", "case 0xb9:", "case 0xb9: if ($M) { held = true; break; }"],
  ["play_move", "pt.y += 0.77f;", "pt.y += $M ? 0.7f : 0.77f;"],
  ["play_move", "move_trigger_time_left(9) <= 0.0001f", "move_trigger_time_left(9) <= ($M ? 0.5f : 0.0001f)"],
  ["play_move", "!(game_flags & GF_CUTSCENE)", "($M || !(game_flags & GF_CUTSCENE))"],
  ["find_move", "type == 9", "type == ($M ? 7 : 9)"],
  ["find_move_alt", "category == 4", "category == ($M ? 5 : 4)"],
  ["move_progress", "(len - t) / len", "(len - t) / ($M ? len + 1.0f : len)"],
  ["move_playing", "rem < 0.0001f", "rem < ($M ? 0.001f : 0.0001f)"],
  ["move_finished", "!move_playing(anim, NULL)", "($M ? move_playing(anim, NULL) : !move_playing(anim, NULL))"],
  ["get_current_move", "return cur_move;", "return $M ? NULL : cur_move;"],
  ["pick_talk_move", "pick--;", "pick -= $M ? 2 : 1;"],
  ["move_has_trigger", "i < 3", "i < ($M ? 2 : 3)"],
  ["move_trigger_time_left", "i < 3", "i < ($M ? 2 : 3)"],
  ["move_trigger_mark", "trigger_latch[i] = 1;", "trigger_latch[i] = $M ? 0 : 1;"],
  ["move_trigger_fired", "<= 0.0001f", "<= ($M ? 0.0f : 0.0001f)"],
  ["get_move_effect", "return move_fx;", "return $M ? -1 : move_fx;"],
  ["set_ai_active", "flags &= ~0x20;", "if (!$M) flags &= ~0x20;"],
  ["set_speed_scale", "speed_scale = run_speed;", "speed_scale = $M ? walk_speed : run_speed;"],
  ["get_move_fade_alpha", "t >= 1.0f", "t >= ($M ? 0.99f : 1.0f)"],
  ["get_move_fade_alpha", "(t - end) * 255.0f", "(t - end) * ($M ? 254.0f : 255.0f)"],
  ["get_mount", "mount_flags & 2", "mount_flags & ($M ? 1 : 2)"],
  ["get_rider", "mount_flags & 1", "mount_flags & ($M ? 2 : 1)"],
  ["is_mount", "& 2", "& ($M ? 1 : 2)"],
  ["is_rider", "& 1", "& ($M ? 2 : 1)"],
  ["ai_suspended", "type == 5", "type == ($M ? 4 : 5)"],
  ["is_moving", "< 0.1f", "< ($M ? 0.2f : 0.1f)"],
];
// Trace-only in the glue: --check-glue --mutants has nothing to count for them.
const TRACE_ONLY = new Set(["place_at_party_start", "place_at_marker", "update_head_look", "ai_travel_offset", "walk_to_point",
  "ai_add_goal9", "ai_move_frame", "move_frame", "play_footstep", "update_footsteps", "play_move", "set_ai_active"]);
// Defined in the unit by other lanes and mocked in the test.
const CUT = ["has_status", "is_badly_hurt", "get_max_stat", "update_regen_and_status"];

// The copy of the unit: the mutants in, the four definitions out.
let text = readFileSync(join(src, "game", "living_entity.cpp"), "latin1").replace(/\r\n/g, "\n");
const defLine = (fn) => {
  const m = new RegExp(`^[A-Za-z_][^;{}\\n]*\\b${fn}\\([^;{]*\\)\\s*\\n\\{`, "m").exec(text);
  if (!m) throw new Error(`${fn}: definition not found`);
  return m;
};
for (const fn of CUT) {
  const m = defLine(`Character::${fn}`), end = text.indexOf("\n}\n", m.index) + 3;
  text = text.slice(0, m.index) + text.slice(end);
}
MUTANTS.forEach(([fn, from, to], i) => {
  const m = defLine(/^character_/.test(fn) ? fn : `Character::${fn}`), end = text.indexOf("\n}\n", m.index);
  const at = text.indexOf(from, m.index + m[0].length);
  if (at < 0 || at > end) throw new Error(`mutant ${i} ${fn}: "${from}" not found in the function`);
  text = text.slice(0, at) + to.replaceAll("$M", `(cm_mutant == ${i})`) + text.slice(at + from.length);
});
const unit = join(out, `unit${tag}.cpp`);
writeFileSync(unit, `extern "C" int cm_mutant;\n${text}`, "latin1");

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, `libchar_motion${tag}.a`);
const run = (what, exe, a) => {
  const r = spawnSync(exe, a, { encoding: "latin1" });
  if (r.status) { console.error(`${what} failed\n${r.stdout}${r.stderr}`); process.exit(1); }
  return r;
};
run("rustc", rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "char_motion", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-A", "warnings", ...(naive ? ["--cfg", "cm_naive"] : []),
  "-o", lib, join(here, "difftest_root.rs")]);

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_CHAR_MOTION", "SETTLE_UNINIT"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, name, extra = []) => {
  const obj = join(out, name);
  run(`compile ${u}`, join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj]);
  return obj;
};
const objcopy = (obj, pairs) => run("llvm-objcopy", join(CLANG, "llvm-objcopy.exe"), [...pairs.flatMap(([a, b]) => ["--redefine-sym", `${a}=${b}`]), obj]);
const unitObj = compile(unit, `unit${tag}.o`);
objcopy(unitObj, [["printf", "difftest_printf"]]);
const glueObj = compile(join(src, "modern", "rust_char_motion.cpp"), `glue${tag}.o`, checkGlue ? ["-DRUST_CHAR_MOTION_CHECK"] : []);
// Without --check-glue every function the glue defines except the shims gets another name, so the test's win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const own = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1]).filter((n) => !n.startsWith("char_motion_cb_"));
objcopy(glueObj, [["printf", "difftest_printf"], ...(checkGlue ? [] : own.map((n) => [n, `difftest_glue_${n}`]))]);
const testObj = compile(join(here, "difftest.cpp"), `difftest${tag}.o`, checkGlue ? ["-DCM_CHECK_GLUE"] : []);

const exe = join(out, `char_motion-difftest${tag}.exe`);
const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, unitObj, glueObj, testObj, ...extra, lib], { encoding: "latin1" });
// Game functions and data nothing here defines: zeroed data, functions that return (none is reached by the 60).
const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
const fns = stubs.filter((s) => s.startsWith("_Z") && !s.startsWith("_ZTV")), data = stubs.filter((s) => !fns.includes(s));
writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\txorl\t%eax, %eax\n\tretq\n`).join("") +
  "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
run("stubs", join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", join(out, `stubs${tag}.o`)]);
const l = link([join(out, `stubs${tag}.o`)]);
if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
console.log(`built ${exe} (${fns.length} function and ${data.length} data stubs)`);
if (args.includes("--no-run")) process.exit(0);

const seed = opt("--seed", "1");
if (!args.includes("--mutants")) {
  const t0 = Date.now();
  const only = opt("--only");
  const r = spawnSync(exe, [opt("--cases", "300000"), seed, "-1", ...(only ? [only] : [])], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}
let missed = 0, tried = 0;
MUTANTS.forEach(([fn, from], i) => {
  if (checkGlue && TRACE_ONLY.has(fn)) return;
  tried++;
  let d = 0, calls = 0, code = null;
  for (const s of [seed, String(Number(seed) + 1)]) {      // shown_height reads its key once a run: both parities
    const r = spawnSync(exe, [opt("--cases", "300000"), s, String(i), fn], { encoding: "latin1" });
    const row = new RegExp(`^\\s+${fn} (\\d+) calls (\\d+) differences`, "m").exec(r.stdout || "");
    code = r.status;
    if (row) { calls += Number(row[1]); d += Number(row[2]); }
    if (d) break;
  }
  if (!d) missed++;
  console.log(`mutant ${i} ${fn} (${from.split("\n")[0]}): ${d ? `${d} differences in ${calls} calls -> caught` : `NOT CAUGHT (exit ${code})`}`);
});
console.log(`${tried - missed} of ${tried} mutants caught${checkGlue ? " by the check wrappers" : ""}`);
process.exit(missed ? 1 : 0);
