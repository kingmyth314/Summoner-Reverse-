// The order the static initialisers of a linked 64-bit exe run in, observed by running it, against the order
// tools/init-order.mjs reads from the exe (Rust port round 13, helper_b, 2026-12-21; src/rust/notes/startup.md).
//
//   node tools/init-trace.mjs EXE [--all] [--main]
//
// Starts the exe as a debuggee (tools/init-trace.cpp, built into build/init-trace) with a breakpoint on every initialiser
// and on WinMain, and ends it when WinMain is reached: no window opens, no game code runs, no game folder is needed
// (FFMPEG_DIR's bin goes on the path for its DLLs). --all prints the whole observed list. Exit code 0: the observed
// order is the predicted one, each initialiser ran exactly once and all of them before WinMain.
// --main (round 15 step 0, 2026-12-23): also a breakpoint on the C entry `main` the C runtime calls before WinMain (MinGW's own, crtexewin.c,
// in link-build's exe; the Rust one of src/rust/game in tools/spike-build.mjs's exe), and the report says how many initialisers ran before it.
// Needs CLANG_DIR, FFMPEG_DIR and the exe's map beside it.
import { spawnSync, execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2), exeArg = args.find((a) => !a.startsWith("--"));
if (!exeArg || !process.env.CLANG_DIR) { console.error("usage: node tools/init-trace.mjs EXE [--all]   (CLANG_DIR set)"); process.exit(2); }
const exe = resolve(exeArg);
const listed = execFileSync(process.execPath, [join(repo, "tools", "init-order.mjs"), exe], { encoding: "latin1", maxBuffer: 1 << 26 });
const inits = [...listed.matchAll(/^\s*\d+\s+(crt|ctors)\s+0x([0-9a-f]+)\s+(\S+)\s+\((.*)\)\s*$/gm)].map((m) => ({ rva: m[2], name: m[3], unit: m[4] }));
const main = /^([0-9a-f]{8,16}) [0-9a-f]{8,16} +\d+ +WinMain$/m.exec(readFileSync(exe.replace(/\.exe$/i, ".map"), "latin1"));
if (!main) { console.error("WinMain is not in the map"); process.exit(2); }
const withMain = args.includes("--main"), cMain = withMain && /^([0-9a-f]{8,16}) [0-9a-f]{8,16} +\d+ +main$/m.exec(readFileSync(exe.replace(/\.exe$/i, ".map"), "latin1"));
if (withMain && !cMain) { console.error("--main: no symbol main in the map"); process.exit(2); }
const out = join(repo, "build", "init-trace");
mkdirSync(out, { recursive: true });
const tracer = join(out, "init-trace.exe"), list = join(out, `rvas-${process.pid}.txt`);
const c = spawnSync(join(process.env.CLANG_DIR, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-O1", "-o", tracer, join(repo, "tools", "init-trace.cpp")], { encoding: "latin1" });
if (c.status) { console.error(c.stderr); process.exit(1); }
writeFileSync(list, [...inits.map((i) => i.rva), ...(cMain ? [cMain[1]] : []), main[1]].join("\n") + "\n");
const path = `${process.env.FFMPEG_DIR ? join(process.env.FFMPEG_DIR, "bin") + ";" : ""}${process.env.PATH}`;
const r = spawnSync(tracer, [exe, list], { encoding: "latin1", env: { ...process.env, PATH: path, Path: path } });
if (r.status) { console.error(`the run failed (${r.status})\n${r.stderr}`); process.exit(1); }
const all = [...r.stdout.matchAll(/^HIT (\d+)/gm)].map((m) => Number(m[1])), atMain = cMain ? all.indexOf(inits.length) : -1;
const hits = cMain ? all.filter((h) => h !== inits.length).map((h) => (h === inits.length + 1 ? inits.length : h)) : all, ran = hits.slice(0, -1);
if (cMain) console.log(atMain < 0 ? "main: not reached before WinMain" : `main (0x${cMain[1]}): entered after ${atMain} initialisers${all.length - 1 === atMain + 1 ? ", then WinMain" : `, ${all.length - atMain - 2} more before WinMain`}`);
if (args.includes("--all")) ran.forEach((h, i) => console.log(`${String(i).padStart(4)}  ${inits[h].name}  (${inits[h].unit})`));
const firstOff = ran.findIndex((h, i) => h !== i), missing = inits.filter((_, i) => !ran.includes(i));
if (firstOff >= 0) console.log(`differs from the predicted order at ${firstOff}: ran ${inits[ran[firstOff]].name}, predicted ${inits[firstOff].name}`);
if (missing.length) console.log(`did not run before WinMain: ${missing.map((m) => m.name).join(", ")}`);
const ok = (!cMain || atMain === all.length - 2) && firstOff < 0 && !missing.length && hits[hits.length - 1] === inits.length;
console.log(`${ran.length} of ${inits.length} initialisers ran before WinMain${ok ? ", in the predicted order (the .ctors list from its last entry to its first: reverse link order)" : ""}`);
process.exit(ok ? 0 : 1);
