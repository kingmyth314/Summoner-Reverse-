// Before and after: plays one repeatable scenario twice, with an ini key off and on, and puts the same frames side by side (round 21, 2026-12-29).
//
//   node tools/picture-pairs.mjs --save testsaves/01-barbarian-fighter.sav --script tools/repro/walk-masad.txt --frames 300,900,1500
//        --key Display.AnisotropicFilter --off 0 --on 16 --out C:/somewhere/pairs --game DIR --exe NAME.exe
//        [--set Display.Renderer=Vulkan] [--set Display.Antialiasing=4] [--vkvalidate] [--crop X,Y,W,H [--zoom 3]] [--name masad] [--tolerance 8]
//
// --key SECTION.KEY with --off and --on: the setting and its two values. --set SECTION.KEY=VALUE (any number): for both runs, over the scenario's own #ini lines.
// --frames: up to 10 frames of the scenario (counted from the load); the runs end at the last one. The scenario may do anything repro-run can play.
// --crop: also the same part of both pictures, enlarged --zoom times (default 3) without smoothing.
// --vkvalidate: both runs under Vulkan with the validation layer; its messages are counted.
// --exe-off NAME: another exe for the first run (for example the base commit's: with --off and --on the same value, 0 differing pixels expected).
//
// Written to --out: NAME-FRAME.png (off on the left, on on the right), NAME-FRAME-diff.png (the difference, 4 times as strong), NAME-FRAME-crop.png, and the
// runs' traces NAME-off.trace, NAME-on.trace. Printed per frame: how many pixels differ at all, how many by more than --tolerance in a channel, the largest
// difference, the box around them. It also says whether the state traces are equal: a graphics setting must not change what the game computes.
// Exit code 0: all pictures made, the state traces are equal and (with --vkvalidate) no message; 1 otherwise. A difference in the pictures is no error.
//
// How: tools/repro-run.mjs with the picture trace. The exe saves a frame's picture when it differs from a reference (--pixref), so the reference here is a
// list of the wanted frames with a hash no picture has. The pictures are the whole window as drawn, before it is shown; the speed of the machine does not matter.
// Game exes: hold a lock if you share the machine, and give --game (the lock sets SUMMONER_GAME to its own folder).
import { readFileSync, writeFileSync, existsSync, mkdirSync, unlinkSync } from "node:fs";
import { join, resolve, dirname, basename } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import { readBmp, writePng, difference, differencePicture, crop, sideBySide } from "./lib/pictures.mjs";

const tools = dirname(fileURLToPath(import.meta.url)), args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(`--${n}`); return i >= 0 ? args[i + 1] : d; };
const flag = (n) => args.includes(`--${n}`);
const die = (m) => { console.error(`picture-pairs: ${m}`); process.exit(2); };
const save = opt("save"), script = opt("script"), out = opt("out"), key = opt("key"), off = opt("off", "0"), on = opt("on");
const game = opt("game", process.env.SUMMONER_GAME), exe = opt("exe", process.env.SUMMONER_EXE);
if (!save || !script || !out || !key || on === undefined || !opt("frames") || !game || !exe) die("needs --save --script --frames --key --on --out --game --exe (see the head of this file)");
const split = (t, what) => { const m = /^(\w+)\.(\w+)$/.exec(t); if (!m) die(`${what}: SECTION.KEY expected, got ${t}`); return [m[1], m[2]]; };
const [section, name] = split(key, "--key");
const sets = args.flatMap((a, i) => (args[i - 1] === "--set" ? [a] : [])).map((t) => {
  const e = t.indexOf("="); if (e < 0) die(`--set: SECTION.KEY=VALUE expected, got ${t}`);
  return [...split(t.slice(0, e), "--set"), t.slice(e + 1)];
});
const frames = opt("frames").split(",").map(Number);
if (frames.length > 10 || frames.some((f) => !(Number.isInteger(f) && f > 0))) die("--frames: 1 to 10 whole numbers above 0 (the exe saves 10 pictures a run)");
frames.sort((a, b) => a - b);
const last = frames[frames.length - 1], gcd = (a, b) => (b ? gcd(b, a % b) : a), every = frames.reduce(gcd);
const part = opt("crop")?.split(",").map(Number), zoom = Number(opt("zoom", 3)), label = opt("name", basename(script).replace(/\.txt$/, ""));
if (part && (part.length !== 4 || part.some((v) => !Number.isInteger(v)))) die("--crop: X,Y,W,H");
const dir = resolve(out);
mkdirSync(dir, { recursive: true });

// The scenario up to the last wanted frame, its ini lines overridden by ours (the last line for a key wins). A command after that frame is left out.
const lines = [];
for (const l of readFileSync(script, "utf8").split(/\r?\n/)) {
  const m = /^\s*atframe\s+(\d+)/i.exec(l);
  if (m && Number(m[1]) > last) break;
  lines.push(l);
}
const ref = join(dir, `${label}-wanted.txt`);
writeFileSync(ref, "E 1\n" + frames.map((f) => `P ${f} 0x0 h 0`).join("\n") + "\n");

function play(side, value, exeName) {
  const trace = join(dir, `${label}-${side}.trace`), own = join(dir, `${label}-${side}.txt`);
  for (const f of frames) if (existsSync(`${trace}.odd-1-${f}.bmp`)) unlinkSync(`${trace}.odd-1-${f}.bmp`);
  writeFileSync(own, [...lines, ...sets.map(([s, k, v]) => `#ini ${s} ${k}=${v}`), `#ini ${section} ${name}=${value}`, ""].join("\n"));
  const r = spawnSync(process.execPath, [join(tools, "repro-run.mjs"), "--save", save, "--script", own, "--out", trace, "--frames", String(last), "--pixtrace", String(every), "--pixref", ref,
    "--game", resolve(game), "--exe", exeName, ...(flag("vkvalidate") ? ["--vkvalidate"] : [])], { encoding: "utf8" });
  const val = /vkvalidate: .*/.exec(r.stdout);
  const pictures = frames.map((f) => { const p = `${trace}.odd-1-${f}.bmp`; return existsSync(p) ? p : null; });
  if (r.status !== 0 || pictures.includes(null)) {
    console.error(`${r.stdout}\n${r.stderr}`);
    console.error(`picture-pairs: the run "${side}" failed${pictures.includes(null) ? `; no picture of frame ${frames.filter((_, i) => !pictures[i]).join(", ")} (a loading screen, a second load, or a script without that frame)` : ""}`);
    process.exit(1);
  }
  const scenario = /scenario: .*/.exec(r.stdout);
  console.log(`${side} (${key}=${value}, ${exeName}): ${scenario ? scenario[0].slice(10) : ""}${val ? `; ${val[0]}` : ""}`);
  unlinkSync(own);
  return { trace, pictures, clean: !flag("vkvalidate") || /: 0 errors, 0 warnings/.test(val?.[0] ?? "") };
}

const a = play("off", off, opt("exe-off", exe)), b = play("on", on, exe);
unlinkSync(ref);
let ok = a.clean && b.clean;
frames.forEach((f, i) => {
  const p = readBmp(a.pictures[i]), q = readBmp(b.pictures[i]), at = join(dir, `${label}-${f}`);
  const d = difference(p, q, Number(opt("tolerance", 8)));
  writePng(`${at}.png`, sideBySide(p, q));
  writePng(`${at}-diff.png`, differencePicture(p, q));
  if (part) writePng(`${at}-crop.png`, sideBySide(crop(p, ...part, zoom), crop(q, ...part, zoom)));
  unlinkSync(a.pictures[i]); unlinkSync(b.pictures[i]);
  const pc = (n) => `${n} (${((100 * n) / d.pixels).toFixed(2)} %)`;
  console.log(`frame ${f}: ${p.w}x${p.h}, ${pc(d.any)} pixels differ, ${pc(d.over)} by more than ${opt("tolerance", 8)}, largest ${d.max}, mean ${d.mean.toFixed(3)}${d.box ? `, box ${d.box.join(",")}` : ""} -> ${at}.png`);
});
const t = spawnSync(process.execPath, [join(tools, "trace-diff.mjs"), a.trace, b.trace], { encoding: "utf8" });
if (t.status === 0) console.log("state traces: equal");
else { ok = false; console.log(`state traces: DIFFERENT\n${(t.stdout + t.stderr).split("\n").slice(0, 12).join("\n")}`); }
process.exit(ok ? 0 : 1);
