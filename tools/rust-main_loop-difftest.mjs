// The differential test of the Rust port's main_loop module (2026-12-20, round 12; src/rust/notes/main_loop.md): the 23
// ported functions of game/summoner.cpp, game/gameplay.cpp (state_game_frame, game_render_frame, level_load),
// vsdk/frametime.cpp (frametime_wait_us) and vsdk/unnamed_exceptionhandler_0x5419a0.cpp (RecordExceptionInfo, hprintf),
// the C++ reference body against the Rust export, with mocks that log every call into other code with its arguments, in
// order. See src/rust/pathfinding/src/main_loop/difftest.cpp. No game files.
//
//   node tools/rust-main_loop-difftest.mjs [--cases N (36000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// Runs three modes of one exe: "frame" (the 18 sequencers, N cases), "wait" (frametime_wait_us with the Win32 timer calls
// mocked, four processes: each mix of present / missing timer functions) and "crash" (RecordExceptionInfo on made-up
// exception records, six processes; real Win32; the report goes to errorlog.txt beside the exe, which this script deletes
// before each run, by its literal name in the build folder).
//
// --mutate NAME: the negative control: the C++ unit holding NAME is copied into the build folder with one deliberate change
// in function NAME (never in the source tree), and the run must report differences for that function. --mutate all runs
// every mutant (exit 0 only if all are caught).
//
// The mocks: hand-written ones in difftest.cpp; for every other function the objects leave undefined, a mock generated
// from its demangled name (arguments typed from the name, logged by value / string content / "local" for the stack; it
// returns 0 or 1 in rax and xmm0). Undefined data becomes 64 KB of zeros. The Win32 calls the units make through import
// pointers that must not act (CreateProcessA, SetUnhandledExceptionFilter, the timer functions) are redirected to mocks
// with llvm-objcopy. Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/main_loop-difftest.
import { mkdirSync, existsSync, writeFileSync, readFileSync, unlinkSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "main_loop-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = {
  sm: join(src, "game", "summoner.cpp"),
  gp: join(src, "game", "gameplay.cpp"),
  ft: join(src, "vsdk", "frametime.cpp"),
  ex: join(src, "vsdk", "unnamed_exceptionhandler_0x5419a0.cpp"),
};

// One deliberate change per function: [unit, function, text in its body, replacement].
const MUTANTS = [
  ["gp", "state_game_frame", "frametime = cutscene_frametime;\n            fx_frame(frametime, true);", "frametime = reported_frametime;\n            fx_frame(frametime, true);"],
  ["gp", "game_render_frame", "gr_string(10, 50, text", "gr_string(10, 51, text"],
  ["gp", "level_load", 'packfile_add("levele.vpp");', 'packfile_add("levelx.vpp");'],
  ["sm", "LoadSettings", '} else if (!_stricmp(soundcard, "No Sound")) {', '} else if (!_stricmp(soundcard, "No Sounds")) {'],
  ["sm", "GameInit", "Summoner_options.detail_14 = 2;", "Summoner_options.detail_14 = 1;"],
  ["sm", "setup_data_paths", 'file_add_path("data\\\\effects\\\\items"', 'file_add_path("data\\\\effects\\\\itemz"'],
  ["sm", "game_cleanup", "level_prev_filename[0] = 0;", "level_prev_filename[1] = 0;"],
  ["sm", "cmd_play_sound", "doing_help_for_comand = 1;", "doing_help_for_comand = 2;"],
  ["sm", "summoner_cfg_load", "if (gr_get_video_memory_mb() <= 8)", "if (gr_get_video_memory_mb() < 8)"],
  ["sm", "launch_updater", '" -straight_to_update"', '" -straight_to_updates"'],
  ["sm", "cmd_gamma", '"%s is %f\\n"', '"%s is %g\\n"'],
  ["sm", "cmdline_read_params", "mp_net_port = 10234;", "mp_net_port = 10235;"],
  ["sm", "summoner_cfg_save", 'f.open("summoner.cfg", 2, path_root)', 'f.open("summoner.cfg", 3, path_root)'],
  ["sm", "cmd_stop_sound", '"Usage: stop_sound"', '"Usage: stop_sounds"'],
  ["sm", "MainLoop", "} while (GameTick() != 3);", "} while (GameTick() != 2);"],
  ["sm", "console_sound_stop", "if (console_sound_buffer)\n        console_sound_buffer = 0;", "if (console_sound_buffer)\n        console_sound_buffer = 1;"],
  ["sm", "WinMain", "if (modern_host())\n        SetUnhandledExceptionFilter", "if (!modern_host())\n        SetUnhandledExceptionFilter"],
  ["sm", "game_shutdown_systems", "gr_close();\n    snd_close();", "snd_close();\n    gr_close();"],
  ["sm", "modern_crash_filter", 'RecordExceptionInfo(data, "Summoner Main Thread");', 'RecordExceptionInfo(data, "Summoner main Thread");'],
  ["ft", "frametime_wait_us", "due.QuadPart = -(__int64)us * 10;", "due.QuadPart = -(__int64)us * 11;"],
  ["ft", "mem_time_frametime_wait_us", "{ frametime_wait_us(us); }", "{ frametime_wait_us(us + 1); }"],
  ["ex", "RecordExceptionInfo", 'hprintf(LogFile, "Registers:\\r\\n");', 'hprintf(LogFile, "Register:\\r\\n");'],
  ["ex", "hprintf", "WriteFile(file, buffer, lstrlenA(buffer), &written, NULL);", "WriteFile(file, buffer, lstrlenA(buffer) - 1, &written, NULL);"],
];
// The mode whose report row names each mutant's function.
const MODE_OF = { frametime_wait_us: "wait", mem_time_frametime_wait_us: "wait", RecordExceptionInfo: "crash", hprintf: "crash" };
// modern_crash_filter is a static of WinMain's: its calls show in WinMain's row.
const ROW_OF = { modern_crash_filter: "WinMain" };

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*(\\{.*)?$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libmain_loop.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "main_loop", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "main_loop", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
const objcopy = (file, pairs) => {
  if (!pairs.length) return;
  const r = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...pairs.flatMap(([a, b]) => ["--redefine-sym", `${a}=${b}`]), file], { encoding: "latin1" });
  if (r.status) { console.error(`llvm-objcopy failed on ${file}\n${r.stdout}${r.stderr}`); process.exit(1); }
};
// The Rust's direct Win32 calls of frametime_wait_us go to the test's mocks.
objcopy(lib, ["GetModuleHandleA", "GetProcAddress", "WaitForSingleObject"].flatMap((n) => [[n, `difftest_${n}`], [`__imp_${n}`, `difftest_imp_${n}`]]));

const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_MAIN_LOOP", "RUST_MEM_TIME", "RUST_GAMEPLAY"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const IMP = ["CreateProcessA", "SetUnhandledExceptionFilter", "GetModuleHandleA", "GetProcAddress", "WaitForSingleObject"].map((n) => [`__imp_${n}`, `difftest_imp_${n}`]);
// MAIN_LOOP_DIFFTEST: the glue without its public names (the test defines them; the shims keep calling them).
const glueObj = compile(join(src, "modern", "rust_main_loop.cpp"), join(out, "rust_main_loop.o"), ["-DMAIN_LOOP_DIFFTEST"]);
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
// Every function the glue defines except the shims gets another name, so the test's public names win.
objcopy(glueObj, [...(nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_main_loop_cb_")).map((n) => [n, `difftest_glue_${n}`]), ...IMP]);
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "main_loop", "difftest.cpp"), join(out, "difftest.o"));

const NAMESPACES = new Set(["gr"]);
function kindsOf(demangled) {
  // "a::b::name(params) const" -> kinds; a qualified name whose qualifier is a class is a member (first slot: this)
  const open = demangled.indexOf("(");
  if (open < 0) return null;
  const qual = demangled.slice(0, open);
  let depth = 0, close = -1;
  for (let i = open; i < demangled.length; i++) { if (demangled[i] === "(") depth++; else if (demangled[i] === ")" && --depth === 0) { close = i; break; } }
  const inner = demangled.slice(open + 1, close);
  const params = [];
  let cur = "", d = 0;
  for (const ch of inner) { if ("(<".includes(ch)) d++; if (")>".includes(ch)) d--; if (ch === "," && d === 0) { params.push(cur.trim()); cur = ""; } else cur += ch; }
  if (cur.trim()) params.push(cur.trim());
  const parts = qual.split("::");
  const member = parts.length > 1 && !NAMESPACES.has(parts[0]);
  let k = member ? "t" : "";
  for (const p of params) {
    if (p === "void") continue;
    if (p === "char const*") k += "s";
    else if (/[*&]$/.test(p) || /\(\*\)/.test(p)) k += "p";
    else if (p === "float") k += "f";
    else if (p === "double") k += "d";
    else if (p === "bool") k += "b";
    else if (/^(unsigned )?(short)$/.test(p)) k += "h";
    else if (/^((un)?signed )?char$/.test(p)) k += "c";
    else if (/^(unsigned )?(int|long|long long)$/.test(p) || p === "unsigned") k += "i";
    else k += "v";
  }
  return k;
}

function build(unitFiles, tag) {
  const objs = Object.entries(unitFiles).map(([k, f]) => {
    const o = compile(f, join(out, `${k}${tag}.o`));
    objcopy(o, IMP);
    return o;
  });
  objs.push(glueObj, testObj);
  const exe = join(out, `main_loop-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib,
    "-ladvapi32", "-luser32", "-lkernel32"], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const undef = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const isFn = (s) => s.startsWith("_Z") && !/^_ZT[VIS]/.test(s);
  const fns = undef.filter(isFn), data = undef.filter((s) => !isFn(s) && s !== "difftest_mocks");
  const dm = spawnSync(join(CLANG, "llvm-cxxfilt.exe"), fns, { encoding: "latin1" });
  const names = (dm.stdout || "").split(/\r?\n/).slice(0, fns.length);
  const descs = fns.map((s, i) => ({ s, name: names[i] || s, kinds: kindsOf(names[i] || "") ?? "" }));
  const esc = (t) => t.replace(/\\/g, "\\\\").replace(/"/g, '\\"');
  let asm = "\t.text\n";
  descs.forEach((d, i) => {
    asm += `\t.globl\t${d.s}\n${d.s}:\n\tsubq\t$0x98, %rsp\n\tmovq\t%rcx, 0x20(%rsp)\n\tmovq\t%rdx, 0x28(%rsp)\n\tmovq\t%r8, 0x30(%rsp)\n\tmovq\t%r9, 0x38(%rsp)\n` +
      `\tmovsd\t%xmm0, 0x40(%rsp)\n\tmovsd\t%xmm1, 0x48(%rsp)\n\tmovsd\t%xmm2, 0x50(%rsp)\n\tmovsd\t%xmm3, 0x58(%rsp)\n` +
      [0, 1, 2, 3].map((k) => `\tmovq\t${0xc0 + 8 * k}(%rsp), %rax\n\tmovq\t%rax, ${0x60 + 8 * k}(%rsp)\n`).join("") +
      `\tmovl\t$${i}, %ecx\n\tleaq\t0x20(%rsp), %rdx\n\tcallq\tdifftest_mock\n\tmovq\t%rax, %xmm0\n\taddq\t$0x98, %rsp\n\tretq\n`;
  });
  asm += "\t.section\t.rdata,\"dr\"\n" + descs.map((d, i) => `.Ln${i}:\n\t.asciz\t"${esc(d.name)}"\n.Lk${i}:\n\t.asciz\t"${d.kinds}"\n`).join("");
  asm += "\t.globl\tdifftest_mocks\n\t.p2align\t3\ndifftest_mocks:\n" + descs.map((d, i) => `\t.quad\t.Ln${i}\n\t.quad\t.Lk${i}\n`).join("") + "\t.quad\t0\n\t.quad\t0\n";
  asm += "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join("");
  writeFileSync(join(out, `stubs${tag}.s`), asm);
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  const l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return { exe, nfn: fns.length, data };
}

const cases = opt("--cases", "36000"), seed = opt("--seed", "1");
const errlog = join(out, "errorlog.txt");
function runAll(exe, quiet, only) {
  const res = [];
  const run = (a) => {
    if (a[2] === "crash" && existsSync(errlog)) unlinkSync(errlog);
    const r = spawnSync(exe, a, { encoding: "latin1" });
    res.push({ a, status: r.status, text: (r.stderr || "") + (r.stdout || "") });
    if (!quiet) process.stderr.write(r.stderr || "");
  };
  if (!only || only === "frame") run([cases, seed, "frame"]);
  if (!only || only === "wait") for (const m of [0, 1, 2, 3]) run([String(Math.max(200, Math.floor(cases / 20))), String(Number(seed) + m), "wait", String(m)]);
  // Crash seeds (difftest.cpp: code = seed % 6, parameters = seed / 6 % 3, write = seed / 18 & 1, message = seed & 8): 12 an
  // access violation reading, 30 one writing (both with two parameters), 13 divide by zero, 26 a breakpoint, 39 a C++
  // exception, 47 an unknown code; --seed moves them by multiples of 36, which keeps each one's kind.
  if (!only || only === "crash") for (const s of [12, 30, 13, 26, 39, 47]) run(["1", String((Number(seed) - 1) * 36 + s), "crash"]);
  return res;
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, nfn, data } = build(UNITS, "");
  console.log(`built ${exe} (${nfn} generated mocks, ${data.length} data stubs)`);
  if (args.includes("--no-run")) process.exit(0);
  const res = runAll(exe, false);
  const bad = res.filter((r) => r.status !== 0);
  console.log(bad.length ? `${bad.length} of ${res.length} runs report differences` : `all ${res.length} runs: 0 differences`);
  process.exit(bad.length ? 1 : 0);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(UNITS[m[0]], "utf8"), m));
  const { exe } = build({ ...UNITS, [m[0]]: file }, "-mutant");
  const row = ROW_OF[m[1]] || m[1];
  const res = runAll(exe, true, MODE_OF[m[1]] || "frame");
  let d = 0, calls = 0;
  for (const r of res) {
    const x = new RegExp(`^\\s+${row}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.text);
    if (x) { calls += Number(x[1]); d += Number(x[2]); }
  }
  const caught = d > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${d} differences in ${calls} calls of ${row} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
