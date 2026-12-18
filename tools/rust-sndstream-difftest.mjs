// The differential test of the Rust port's module sndstream (round 9, 2026-12-17; src/rust/notes/sndstream.md): the unit
// vsdk/unnamed_sndstream_0x566560.cpp (its C++ bodies, cpp_*) against its Rust (src/rust/pathfinding/src/sndstream.rs),
// out of the game. Both sides run the same random cases one after the other on the same world (real mmio and ACM over
// wave files the test writes, a fake DirectSound buffer and a fake multimedia timer, one injected failure per case);
// their logs of world calls, results and state must be equal (src/rust/pathfinding/src/sndstream/difftest.cpp). No
// game files.
//
//   node tools/rust-sndstream-difftest.mjs [--check] [--cases N (3000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --check: the check mode itself instead of the two-sided run: the unit, the glue modern/rust_sndstream.cpp in
// RUST_SNDSTREAM_CHECK and helper_sound's shims (modern/ds_shims.cpp: the per-thread record / replay) are linked; every
// call to a public name is compared by the glue (the C++ first, the Rust replayed), with real mmio, real ACM, real
// multimedia timers (snd_timer_proc compared on the timer's own thread) and the fake ring behind a shim proxy. The
// count is the glue's own "differs" lines. Mutants then count as caught when the check logs a difference.
//
// --mutate NAME: the negative control. sndstream.rs is copied into the build folder with one deliberate change in the
// Rust function NAME (the table below; never in the source tree), and the run must report differences. --mutate all
// runs every mutant in turn; exit code 0 only if every one was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/sndstream/difftest_root.rs). Needs CLANG_DIR
// (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/sndstream-difftest.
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
const out = join(repo, "build", "sndstream-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const rsDir = join(repo, "src", "rust", "pathfinding", "src");

// One deliberate change per Rust function: [function, text in its body, replacement].
const MUTANTS = [
  ["start_timer", "TIME_PERIODIC)", "0)"],
  ["rs_sndstream_snd_timer_proc", "sndstream_w_LeaveCriticalSection(lock_ptr());", ""],
  ["kill_timer", "(*s).timer = 0;", "(*s).timer = 1;"],
  ["get_writable", "writable((*s).write_pos, play, (*s).ring_size)", "writable((*s).write_pos, play, (*s).ring_size).wrapping_add(1)"],
  ["fill_acm", "(*s).flags |= SND_STREAM_ENDED;", "(*s).flags |= SND_STREAM_LOOPING;"],
  // the seek back over a rest the converter left (src_used < got): reached through the fake converter's injected short use
  ["fill_acm", "src_used.wrapping_sub(got) as i32", "got.wrapping_sub(src_used) as i32"],
  ["fill_pcm", "if *written < bytes {", "if *written <= bytes {"],
  ["fill_silence", "fill = 0;", "fill = 1;"],
  ["stop", "(*s).buffer = -1;", "(*s).buffer = 0;"],
  ["rewind", "addr_of_mut!((*b).riff_ck)", "addr_of_mut!((*b).data_ck)"],
  ["service", "(*s).ring_size.wrapping_mul(4)", "(*s).ring_size.wrapping_mul(2)"],
  ["find_free", "if i as usize >= SND_MAX_STREAMS {", "if i as usize >= SND_MAX_STREAMS - 1 {"],
  ["rs_sndstream_snd_stream_start", ".avg_bytes_per_sec.wrapping_mul(2)", ".avg_bytes_per_sec.wrapping_mul(3)"],
  ["rs_sndstream_snd_stream_init", "(*s).channel = -1;", "(*s).channel = 0;"],
  ["rs_sndstream_snd_stream_close_all", "sndstream_w_timeEndPeriod(1);", "sndstream_w_timeEndPeriod(2);"],
  ["rs_sndstream_acm_driver_enum_callback", "{ null_mut() } else { id }", "{ id } else { id }"],
  ["rs_sndstream_acm_stream_open", "(*dst).cb_size = 0;", "(*dst).cb_size = 1;"],
  ["rs_sndstream_acm_stream_close", "sndstream_w_acmStreamClose(s, 0)", "sndstream_w_acmStreamClose(s, 1)"],
  ["convert", "*src_used = h.cb_src_length_used;", "*src_used = h.cb_dst_length_used;"],
  ["acm_size", "ACM_STREAMSIZEF_DESTINATION)", "ACM_STREAMSIZEF_SOURCE)"],
  ["rs_sndstream_acm_stream_size_b", "n as i32", "n as i32 + 1"],
  ["acm_init_impl", "sndstream_w_acmDriverPriority(acm_driver_id, 0, 0)", "sndstream_w_acmDriverPriority(acm_driver_id, 1, 0)"],
  ["rs_sndstream_acm_close", "acm_initialized = 0;", ""],
  ["rs_sndstream_wav_open", "(*p).cb_size = 0;", "(*p).cb_size = 2;"],
  ["descend_data", ".wrapping_add(4)", ".wrapping_add(0)"],
  ["wav_read_impl", "(*ck).cksize = (*ck).cksize.wrapping_sub(bytes);", "(*ck).cksize = (*ck).cksize.wrapping_sub(bytes / 2);"],
  ["rs_sndstream_wav_close", "*h = null_mut();", ""],
];

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^\\s*(pub )?(unsafe )?(extern "C" )?fn ${fn}\\b`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  const end = t.indexOf("\n    }\n", def.index);
  if (end >= 0 && at > end) throw new Error(`mutant ${fn}: "${from}" is past the end of the function`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
function buildRust(root, lib) {
  const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "sndstream", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
  return lib;
}

// The 64-bit player build's flags and defines (tools/link-build.mjs), the module's pair, and the check build's side
// calls (RUST_SNDSTREAM_CHECK: the unit's lock, DLL and malloc calls come to the test's sndstream_w_*).
const defs = ["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_SNDSTREAM", "RUST_SNDSTREAM_CHECK"];
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...defs.map((d) => `-D${d}`), "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const world = join(rsDir, "sndstream", "difftest_world.h");
const checkMode = args.includes("--check");
const objs = checkMode ? [
  compile(join(src, "vsdk", "unnamed_sndstream_0x566560.cpp"), join(out, "unit-check.o")),
  compile(join(src, "modern", "rust_sndstream.cpp"), join(out, "glue-check.o")),
  compile(join(src, "modern", "ds_shims.cpp"), join(out, "ds_shims.o")),
  compile(join(rsDir, "sndstream", "difftest.cpp"), join(out, "difftest-check.o"), ["-DSNDSTREAM_DIFFTEST_CHECK"]),
] : [
  compile(join(src, "vsdk", "unnamed_sndstream_0x566560.cpp"), join(out, "unit.o"), ["-DSNDSTREAM_DIFFTEST_UNIT", "-include", world]),
  compile(join(rsDir, "sndstream", "difftest.cpp"), join(out, "difftest.o"), ["-include", world]),
];

function link(lib, tag) {
  const exe = join(out, `sndstream-difftest${checkMode ? "-check" : ""}${tag}.exe`);
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib, "-lmsacm32", "-lwinmm",
    "-lole32", "-luuid"],
    { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return exe;
}
function run(exe, cases, seed) {
  const p = spawnSync(exe, [String(cases), String(seed), out], { encoding: "latin1", maxBuffer: 1 << 26, timeout: 900000 });
  const o = (p.stdout || "") + (p.stderr || "");
  const m = checkMode ? /rust sndstream: at exit: (\d+) differences in (\d+) compared calls/.exec(o)
    : /sndstream difftest: (\d+) cases, (\d+) files, (\d+) differences/.exec(o);
  return { o, status: p.status, diffs: m ? Number(checkMode ? m[1] : m[3]) : -1 };
}

const lib = buildRust(join(rsDir, "sndstream", "difftest_root.rs"), join(out, "libsndstream.a"));
const mut = opt("--mutate");
const cases = Number(opt("--cases", "3000")), seed = Number(opt("--seed", "1"));
if (!mut) {
  const exe = link(lib, "");
  console.log(`built ${exe}`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const { o, status, diffs } = run(exe, cases, seed);
  console.log(o.trim());
  const calls = /rust calls:(.*)/.exec(o);
  const zero = calls ? [...calls[1].matchAll(/ (\S+)=0\b/g)].map((m) => m[1]) : ["(no counts)"];
  if (zero.length) console.log(`not called on the Rust side: ${zero.join(", ")}`);
  console.log(`sndstream difftest: ${cases} cases, seed ${seed}: ${diffs} differences, exit ${status} (${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(diffs || zero.length || status ? 1 : 0);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);   // a name can have two rows (fill_acm)
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const text = readFileSync(join(rsDir, "sndstream.rs"), "utf8");
const glueRs = join(rsDir, "glue.rs").replace(/\\/g, "/");
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant_sndstream.rs");
  writeFileSync(file, mutate(text, m));
  const root = join(out, "mutant_root.rs");
  writeFileSync(root, readFileSync(join(rsDir, "sndstream", "difftest_root.rs"), "utf8")
    .replace('#[path = "../glue.rs"]', `#[path = "${glueRs}"]`).replace('#[path = "../sndstream.rs"]', `#[path = "${file.replace(/\\/g, "/")}"]`));
  const exe = link(buildRust(root, join(out, "libsndstream-mutant.a")), "-mutant");
  const { diffs, status } = run(exe, Math.min(cases, 1500), seed);
  const caught = diffs > 0 || (diffs < 0 && status !== 0);
  if (!caught) missed++;
  console.log(`mutant ${m[0]} (${m[1].slice(0, 50)}): ${diffs < 0 ? `no result, exit ${status}` : `${diffs} differing cases`} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
