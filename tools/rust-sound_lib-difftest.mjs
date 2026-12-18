// The differential test of the Rust port's sound_lib module (2026-12-17, round 9; src/rust/notes/sound_lib.md): the 53
// public ported functions of vsdk/unnamed_snd_0x5204c0.cpp and vsdk/unnamed_eax_0x521e40.cpp (snd_params_equal through
// snd_get_handle) on random sound states, the C++ reference body against the Rust export, with stand-ins that log every
// call into the DirectSound layer, the files, the parser and a fake EAX property set, and answer from a hash of the
// case and the call's place. See src/rust/pathfinding/src/sound_lib/difftest.cpp. No game files. Made from
// tools/rust-mainmenu-difftest.mjs.
//
//   node tools/rust-sound_lib-difftest.mjs [--cases N (162000)] [--seed S (1)] [--no-run] [--mutate NAME|all] [--check]
//
// --check: the check mode itself (RUST_SOUND_LIB_CHECK): the units' world calls go through the glue's recorder and the
// test calls the glue's public names against the C++ body alone. Each world call must be made once (the two call logs
// equal), the results and states equal, and the glue must log no "differs" (a mutant is caught by that line). Output:
// build/sound_lib-difftest-check.
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function (snd_params_equal: in snd_get_handle's row). --mutate all runs every mutant in turn (27,000 cases each) and
// prints one line per mutant; exit code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/sound_lib/difftest_root.rs). The units are
// compiled with RUST_SOUND_LIB (their bodies become sound_lib_cpp_<name>), the glue modern/rust_sound_lib.cpp for the
// Rust's shims; the glue object's functions other than the shims (sound_lib_*) are renamed (llvm-objcopy
// --redefine-sym) so they do not clash. Game functions nothing here calls are generated as stubs (named by a first
// link). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/sound_lib-difftest. Exit code: the test's (0 = no difference).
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
const checkMode = args.includes("--check");
const out = join(repo, "build", checkMode ? "sound_lib-difftest-check" : "sound_lib-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { snd: join(src, "vsdk", "unnamed_snd_0x5204c0.cpp"), eax: join(src, "vsdk", "unnamed_eax_0x521e40.cpp") };

// One deliberate change per tested function: [function, text in its body, replacement, unit, row (default: the
// function)]. Applied to the first match after the function's definition line.
const MUTANTS = [
  ["snd_params_equal", "if (s->min_range != min_range)", "if (s->min_range == min_range)", "snd", "snd_get_handle"],
  ["snd_init", "snd_backend = 1;", "snd_backend = 2;", "snd"],
  ["snd_init_sounds", "s->handle = -1;", "s->handle = -2;", "snd"],
  ["snd_init_group_volumes", "snd_group_volumes[i] = 1.0f;", "snd_group_volumes[i] = 0.5f;", "snd"],
  ["snd_close", "sounds[i].name[0] = '\\0';", "sounds[i].name[0] = 'x';", "snd"],
  ["snd_change_listener", "snd_listener_vel = *vel;", "snd_listener_vel = *pos;", "snd"],
  ["snd_do_frame", "ds_do_frame();", "ds_do_frame(); ds_do_frame();", "snd"],
  ["snd_pause_all", "ds_pause_all(b);", "ds_pause_all(a);", "snd"],
  ["snd_unpause_all", "ds_unpause_all();", "ds_stop_all();", "snd"],
  ["snd_get_handle", "if (strlen(buf) >= 0x28)", "if (strlen(buf) >= 0x29)", "snd"],
  ["snd_unload", "s->handle = -1;", "s->handle = -3;", "snd"],
  ["snd_free", "sounds[handle].load_failed = 0;", "sounds[handle].load_failed = 1;", "snd"],
  ["snd_level_page_in", "s->level_refs++;", "s->level_refs += 2;", "snd"],
  ["snd_level_release", "s->level_refs--;", "s->level_refs -= 2;", "snd"],
  ["snd_play", "rval = ds_play(sounds[handle].handle, v, pan, 0, a);", "rval = ds_play(sounds[handle].handle, v, pan, 0, a + 1);", "snd"],
  ["snd_get_volume", "* s->volume * scale;", "* s->volume * scale * 1.0001f;", "snd"],
  ["snd_play_looping", "ds_play(sounds[handle].handle, v, pan, 1, a)", "ds_play(sounds[handle].handle, v, pan, 0, a)", "snd"],
  ["snd_play_streamed", "v, pan, 0, 1.0f)", "v, pan, 0, 2.0f)", "snd"],
  ["snd_play_streamed_looping", "v, pan, 1, 1.0f)", "v, pan, 0, 1.0f)", "snd"],
  ["snd_calc_volume_3d", "v *= scale;", "v *= scale * 0.5f;", "snd"],
  ["sound_emitter_calc_volume", "v *= scale;", "v *= scale * 0.5f;", "snd"],
  ["snd_calc_pan", "pan = snd_listener_orient.rvec.dot(dir);", "pan = snd_listener_orient.uvec.dot(dir);", "snd"],
  ["sound_emitter_calc_pan", "pan = snd_listener_orient.rvec.dot(d);", "pan = snd_listener_orient.uvec.dot(d);", "snd"],
  ["sound_emitter_calc_doppler", "+ 600.0f) / (600.0f", "+ 601.0f) / (600.0f", "snd"],
  ["sound_emitter_calc_doppler_segment", "+ 600.0f) / (600.0f", "+ 601.0f) / (600.0f", "snd"],
  ["snd_play_3d", "snd_calc_volume_3d(handle, pos, 1.75f)", "snd_calc_volume_3d(handle, pos, 1.5f)", "snd"],
  ["snd_stop", "ds_stop(sig);", "ds_stop(sig + 1);", "snd"],
  ["snd_stop_all", "ds_stop_all();", "ds_do_frame();", "snd"],
  ["snd_stop_fade", "ds_stop_fade(sig, ms);", "ds_stop_fade(sig, ms + 1);", "snd"],
  ["snd_is_playing", "rval = ds_is_playing(sig);", "rval = !ds_is_playing(sig);", "snd"],
  ["snd_set_volume", "{ volume = 1.0f; break; }", "{ volume = 0.9f; break; }", "snd"],
  ["snd_set_pan", "{ pan = -1.0f; break; }", "{ pan = -0.9f; break; }", "snd"],
  ["snd_set_frequency", "100, 100000);", "100, 99999);", "snd"],
  ["snd_get_frequency", "return ds_get_frequency(sig, freq);", "return ds_get_frequency(sig + 1, freq);", "snd"],
  ["snd_get_format", "ds_get_format(sounds[handle].handle, a, b, c);", "ds_get_format(sounds[handle].handle, b, a, c);", "snd"],
  ["snd_set_group_volume", "snd_group_volumes[group] = volume;", "snd_group_volumes[group] = volume * 0.5f;", "snd"],
  ["snd_get_sound", "return &sounds[handle];", "return &sounds[handle + 1];", "snd"],
  ["snd_get_sound_info", "*out = sounds[handle];", "*out = sounds[0];", "snd"],
  ["sounds_parse_entry", "s->volume = tf->ParseFloat();", "s->volume = -tf->ParseFloat();", "snd"],
  ["snd_is_ds3d_enabled", "return ds_is_ds3d_enabled();", "return !ds_is_ds3d_enabled();", "snd"],
  ["snd_is_eax_enabled", "return ds_is_eax_enabled();", "return !ds_is_eax_enabled();", "snd"],
  ["snd_calc_rolloff", "(rolloff * 0.1f)", "(rolloff * 0.2f)", "snd"],
  ["snd_set_eax_environment", "ds_set_eax_environment(name);", "ds_set_eax_environment(\"cave\");", "snd"],
  ["eax_set_environment", "return 0;", "return 1;", "eax"],
  ["eax_set_environment_by_name", "return eax_set_environment(i);", "return eax_set_environment(i + 1);", "eax"],
  ["eax_close", "if (eax_enabled)", "if (!eax_enabled)", "eax"],
  ["eax_init", "eax_set_environment(EAX_ENVIRONMENT_CAVE);", "eax_set_environment(EAX_ENVIRONMENT_CAVE + 1);", "eax"],
  ["eax_buffer_init", "room = EAX_ROOM_MIN;", "room = EAX_ROOM_MIN + 1;", "eax"],
  ["eax_mute_reverb", "eax_reverb_muted = 1;", "eax_reverb_muted = 2;", "eax"],
  ["eax_restore_reverb", "eax_reverb_muted = 0;", "eax_reverb_muted = 3;", "eax"],
  ["eax_save_props", "fprintf(f, \"%d\\n\", p.lReverb);", "fprintf(f, \"%d\\n\", p.lReflections);", "eax"],
  ["eax_get_listener_props", "3, NULL, 0, &props->lRoomHF", "2, NULL, 0, &props->lRoomHF", "eax"],
  ["eax_load_props", "eax_set_listener_props(&p);", "p.lRoom++; eax_set_listener_props(&p);", "eax"],
  ["eax_set_listener_props", "sizeof(*props)", "sizeof(*props) - 4", "eax"],
];

function mutate(text, [fn, from, to]) {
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
const lib = join(out, "libsound_lib.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "sound_lib", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "sound_lib", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_SOUND_LIB", ...(checkMode ? ["RUST_SOUND_LIB_CHECK"] : [])].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_sound_lib.cpp"), join(out, "rust_sound_lib.o"));
// Every function the glue defines except the shims (sound_lib_*) gets another name.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("sound_lib_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = checkMode ? { status: 0 } : spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "sound_lib", "difftest.cpp"), join(out, "difftest.o"));

function build(files, tag) {
  const objs = [compile(files.snd, join(out, `snd${tag}.o`)), compile(files.eax, join(out, `eax${tag}.o`)), glueObj, testObj];
  const exe = join(out, `sound_lib-difftest${tag}.exe`);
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
  const { exe, stubs } = build(units, "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(", ")})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "162000"), opt("--seed", "1"), out], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const texts = { snd: readFileSync(units.snd, "utf8"), eax: readFileSync(units.eax, "utf8") };
let missed = 0;
for (const m of list) {
  const file = join(out, `mutant-${m[3]}.cpp`);
  writeFileSync(file, mutate(texts[m[3]], m));
  const files = { ...units, [m[3]]: file };
  const { exe } = build(files, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "27000" : "162000"), opt("--seed", "1"), out], { encoding: "latin1" });
  const row = m[4] || m[0];
  const hit = checkMode ? ((x) => x && [x[0], "-", x[1]])(/check mode: (\d+) glue differs/.exec(r.stdout || ""))
    : new RegExp(`^\\s+${row}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /total: (\d+) differences/.exec(r.stdout || "");
  const caught = hit && Number(hit[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${hit ? `${hit[2]} differences in ${hit[1]} calls of ${row}` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
