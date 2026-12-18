// The differential test of the Rust port's game_sound module (round 9, 2026-12-17; src/rust/notes/game_sound.md):
// random module states through the real check (src/decomp/modern/rust_game_sound.cpp with RUST_GAME_SOUND_CHECK),
// which runs the C++ of game/gamesound.cpp and vsdk/unnamed_sound_emitter_0x546150.cpp first with its sound calls
// recorded (into a fake sound library, src/rust/pathfinding/src/game_sound/difftest.cpp), then the Rust with the calls
// replayed, and compares the states, the results and the call lists. No game files.
//
//   node tools/rust-game_sound-difftest.mjs [--cases N (200000)] [--seed S (1)] [--no-run] [--mutate NAME|all] [--force-3d]
//
// --force-3d: the dead DirectSound3D branches of sound_emitter_play / sound_emitter_update_position on both sides
// (sound_emitter_stub_false returns true: the Rust with --cfg gs_force_3d, the C++ from a copy with the one line
// changed); must report 0 differences. --force-3d --mutate-3d adds a change in the C++ 3D branch: must report some.
//
// --mutate NAME: the negative control. The C++ unit holding the function is copied into the build folder with one
// deliberate one-line change in that function (the MUTANTS table); the test must then report differences for it.
// --mutate all runs every mutant in turn (40,000 cases each), one line per mutant; exit code 0 only if every mutant
// was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/game_sound/difftest_root.rs). The game
// functions the units refer to but the test never calls (the table parsers' File / TextFile, bm_find, DebugError, the
// string pool) are generated as stubs (named by a first link). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/game_sound-difftest. Exit code: the test's (0 = no difference).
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
const force3d = args.includes("--force-3d");
const out = join(repo, "build", "game_sound-difftest" + (force3d ? "-3d" : ""));
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const GS = join(src, "game", "gamesound.cpp"), EM = join(src, "vsdk", "unnamed_sound_emitter_0x546150.cpp");

// [function, unit, from, to]: one change in the function's C++ body (the reference side).
const MUTANTS = [
  ["sound_ref_load", GS, "ref->params[0] * (1.0f / 255.0f)", "ref->params[0] * (1.0f / 256.0f)"],
  ["game_play_sound", GS, "if (handle > 0)", "if (handle >= 0)"],
  ["sound_play_2d", GS, "0.0f, 0, 1)", "0.0f, 0, 0)"],
  ["sound_play_3d_at", GS, "false, 0, 0)", "true, 0, 0)"],
  ["surface_play_sound", GS, "surface_sound_table[surface][kind]", "surface_sound_table[kind][surface]"],
  ["lobj_face_get_surface", GS, ".texture - 1]", ".texture]"],
  ["music_play", GS, "music_stop(200);", "music_stop(100);"],
  ["music_is_playing", GS, "return false;", "return true;"],
  ["music_get_current", GS, "return music_index;", "return music_index + 1;"],
  ["music_stop", GS, "music_index = -1;", "music_index = -2;"],
  ["music_set_volume", GS, "snd_set_group_volume(1, volume);", "snd_set_group_volume(0, volume);"],
  ["surface_sound_table_reset", GS, "SET_SURFACE_SOUND(3, 2, 0x1e);", "SET_SURFACE_SOUND(3, 2, 0x1d);"],
  ["music_find_by_name", GS, "return i;", "return i + 1;"],
  ["feedback_play", GS, "case 4:", "case 5:"],
  ["sound_emitter_reset", EM, "e->sig = -1;", "e->sig = 0;"],
  ["sound_emitter_find_free", EM, "return -1;", "return 0;"],
  ["sound_emitter_find_quietest", EM, "e->volume < min_volume", "e->volume <= min_volume"],
  ["sound_emitter_stop", EM, "if (fade_ms > 0)", "if (fade_ms >= 0)"],
  ["sound_emitter_play", EM, "if (e->repeat_delay > 0)", "if (e->repeat_delay >= 0)"],
  ["sound_emitter_stub_false", EM, "return false;", "return true;"],
  ["sound_emitter_update_volume", EM, "if (volume <= 0.1f)", "if (volume < 0.1f)"],
  ["sound_emitter_update_pan", EM, "snd_set_pan(e->sig, pan);", "snd_set_pan(e->sig, -pan);"],
  ["sound_emitter_update_frequency", EM, "> 100)", "> 101)"],
  ["sound_emitters_init", EM, "sound_emitters_num_playing = 0;", "sound_emitters_num_playing = 1;"],
  ["sound_create_emitter", EM, "e->update_timer.SetTimeout(0);", "e->update_timer.SetTimeout(1);"],
  ["sound_emitter_delete", EM, "sound_emitter_stop(emitter, fade);", "sound_emitter_stop(emitter, 0);"],
  ["sound_emitter_update_position", EM, "e->last_pos = e->pos;", "e->last_pos = e->vel;"],
  ["sound_emitter_pause", EM, "sound_emitters[emitter].volume = 0.0f;", "sound_emitters[emitter].volume = 1.0f;"],
  ["sound_emitter_unpause", EM, "&= ~SOUND_EMITTER_PAUSED;", "&= ~SOUND_EMITTER_USED;"],
];

function mutate(text, [fn, , from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  const end = t.indexOf("\n}\n", def.index);
  if (at < 0 || at > end) throw new Error(`mutant ${fn}: "${from}" not found in the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libgame_sound.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "game_sound", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", ...(force3d ? ["--cfg", "gs_force_3d"] : []), "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "game_sound", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_GAME_SOUND", "RUST_GAME_SOUND_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game"), "-I", join(src, "vsdk")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_game_sound.cpp"), join(out, "rust_game_sound.o"));
const tsObj = compile(join(src, "vsdk", "timestamp.cpp"), join(out, "timestamp.o"));
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "game_sound", "difftest.cpp"), join(out, "difftest.o"));

function build(gsFile, emFile, tag) {
  const objs = [compile(gsFile, join(out, `gamesound${tag}.o`)), compile(emFile, join(out, `emitter${tag}.o`)), glueObj, tsObj, testObj];
  const exe = join(out, `game_sound-difftest${tag}.exe`);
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
  let em = EM;
  if (force3d) {
    em = join(out, "emitter-3d.cpp");
    let t = mutate(readFileSync(EM, "utf8"), ["sound_emitter_stub_false", EM, "return false;", "return true;"]);
    // --mutate-3d: the negative control of this pass (a change in the 3D branch; must report differences).
    if (args.includes("--mutate-3d")) t = mutate(t, ["sound_emitter_update_position", EM, "e->volume_scale = scale;", "e->volume_scale = -scale;"]);
    writeFileSync(em, t);
  }
  const { exe, stubs } = build(GS, em, "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.filter((s) => !s.startsWith("_Z")).join(", ") || "no data"})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "200000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, m[1] === GS ? "mutant-gamesound.cpp" : "mutant-emitter.cpp");
  writeFileSync(file, mutate(readFileSync(m[1], "utf8"), m));
  const { exe } = build(m[1] === GS ? file : GS, m[1] === EM ? file : EM, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "40000" : "200000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /, (\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("game_sound difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
