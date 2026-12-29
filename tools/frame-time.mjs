// What a setting costs: the time per frame of one scene with an ini key off and on (round 21, 2026-12-29).
//
//   node tools/frame-time.mjs --save testsaves/04-undead-rider.sav --key Display.AnisotropicFilter --off 0 --on 16 --game DIR --exe NAME.exe
//        [--script tools/repro/X.txt] [--from 600] [--segment 600] [--segments 5] [--runs 3] [--set Display.Renderer=Vulkan] [--out FILE.json]
//
// Plays the scene (the save, and the scenario's commands up to frame --from) --runs times with each value, alternating off on, on off, ... so that a machine that
// slowly gets warmer or busier hits both alike. From frame --from it measures --segments stretches of --segment frames. No frame cap, VSync off, the scene the same
// in every run (fixed seed and frame time, so each run draws the same frames). Printed: each run's milliseconds per frame (the median of its stretches), then for
// off and on the median of the runs with the lowest and highest, and the difference. The graphics chip is taken from the game's log (Vulkan names it), else from Windows.
// --set SECTION.KEY=VALUE (any number): for all runs. A window as large as the player's matters: --set Display.WindowWidth=2560 and so on.
// With the defaults a scene of about 400 frames a second takes a minute. Nothing else should run: a compiler seen before or after a run is reported and
// makes the exit code 1. A difference not larger than the spread of the runs is marked: it means "not measurable here".
//
// How: the agent answers a batch of commands when the frame it waits for is reached (atframe N); the time its answer file was written is the time of that frame.
// No trace is on, nothing is read back from the card, and it works under every renderer. The first stretch starts after the scenario's commands.
import { readFileSync, writeFileSync, existsSync, copyFileSync, unlinkSync, renameSync, statSync, mkdirSync, utimesSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const tools = dirname(fileURLToPath(import.meta.url)), args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(`--${n}`); return i >= 0 ? args[i + 1] : d; };
const die = (m) => { console.error(`frame-time: ${m}`); process.exit(2); };
const save = opt("save"), script = opt("script"), key = opt("key"), values = { off: opt("off", "0"), on: opt("on") };
const game = resolve(opt("game", process.env.SUMMONER_GAME) ?? die("--game")), exe = opt("exe", process.env.SUMMONER_EXE);
const [from, segment, segments, runs] = [["from", 600], ["segment", 600], ["segments", 5], ["runs", 3]].map(([n, d]) => Number(opt(n, d)));
if (!save || !key || values.on === undefined || !exe) die("needs --save --key --on --game --exe (see the head of this file)");
if (![from, segment, segments, runs].every((n) => Number.isInteger(n) && n > 0)) die("--from, --segment, --segments, --runs: whole numbers above 0");
const parse = (t) => { const m = /^(\w+)\.(\w+)(?:=(.*))?$/.exec(t); if (!m) die(`SECTION.KEY expected: ${t}`); return m.slice(1); };
const [section, name] = parse(key), sets = args.filter((a, i) => args[i - 1] === "--set").map(parse);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ini = join(game, "summonerfix.ini"), backup = ini + ".before-frametime", dir = join(game, "agent"), res = join(dir, "result.txt");

const iniLines = [], commands = [];
for (const raw of script ? readFileSync(script, "utf8").split(/\r?\n/) : []) {
  const m = /^#ini\s+(\w+)\s+([^=\s]+)=(.*)$/.exec(raw.trim());
  if (m) { iniLines.push([m[1], m[2], m[3].trim()]); continue; }
  const l = raw.replace(/(^|\s)#.*/, "").trim(), at = /^atframe\s+(\d+)/i.exec(l);
  if (at && Number(at[1]) > from) break;
  if (l && !/^capture/i.test(l)) commands.push(l);
}
function setIni(text, sec, k, v) {
  const m = new RegExp(`(^\\[${sec}\\][^\\[]*)`, "m").exec(text);
  if (!m) return `${text}\r\n[${sec}]\r\n${k}=${v}\r\n`;
  const line = new RegExp(`^${k}=.*$`, "m"), body = line.test(m[1]) ? m[1].replace(line, () => `${k}=${v}`) : m[1].replace(/\s*$/, () => `\r\n${k}=${v}\r\n`);
  return text.replace(m[1], () => body);
}
const tasks = () => execFileSync("tasklist", ["/NH", "/FO", "CSV"], { encoding: "utf8" }).toLowerCase();
const running = () => tasks().includes(`"${exe.toLowerCase()}"`);
const builds = () => [...new Set(tasks().match(/"(cargo|rustc|lld|ld\.lld|clang|clang\+\+|cl|link|glslc)\.exe"/g) ?? [])].join(" ").replaceAll('"', "");
const agent = (...a) => execFileSync(process.execPath, [join(tools, "agent.mjs"), ...a], { encoding: "utf8", env: { ...process.env, SUMMONER_GAME: game, SUMMONER_EXE: exe } });

/** Sends commands and returns [the answer, the time it was written in ms]. */
async function ask(list) {
  if (existsSync(res)) unlinkSync(res);
  writeFileSync(join(dir, "cmd.tmp"), list.join("\n"));
  renameSync(join(dir, "cmd.tmp"), join(dir, "cmd.txt"));
  for (let n = 1; !existsSync(res); n++) {
    if (n % 1000 === 0 && !running()) throw new Error(`${exe} ended`);
    if (n > 60000) throw new Error("no answer from the game (is another window in front?)");
    await sleep(3);
  }
  const t = statSync(res).mtimeMs;
  let text = "";
  for (let n = 0; n < 20 && !/^done/m.test(text); n++) { try { text = readFileSync(res, "utf8"); } catch {} await sleep(2); }
  return [text, t];
}

let chip = "", busy = "";
async function run(side) {
  let text = readFileSync(backup, "latin1");
  const all = [["Debug", "Agent", "1"], ["Debug", "TestSaves", "1"], ["Debug", "FixedSeed", "12345"], ["Debug", "FixedFrameTime", "1/60"], ["Debug", "FixedFramePace", "0"],
    ["Debug", "StateTrace", "0"], ["Game", "SkipIntroMovies", "1"], ["Experimental", "Autosave", "0"], ...iniLines, ...sets, ["Experimental", "VSync", "0"], ["Experimental", "FrameRateCap", "0"],
    [section, name, values[side]]];
  for (const [s, k, v] of all) text = setIni(text, s, k, v);
  writeFileSync(ini, text, "latin1");
  mkdirSync(join(game, "savetest"), { recursive: true });
  const dst = join(game, "savetest", "repro.sav"), date = new Date("2027-01-01T00:00:00Z");
  copyFileSync(save, dst); utimesSync(dst, date, date);
  busy ||= builds();
  agent("start", "--wait", "90");
  try {
    let [answer, t] = await ask(["loadsave repro.sav", ...commands, `atframe ${from}`, "info"]);
    if (/foreground=0/.test(answer)) console.log("  note: the game's window is not in front");
    const ms = [];
    for (let i = 1; i <= segments; i++) {
      const [a, u] = await ask([`atframe ${from + i * segment}`, "frame"]);
      if (/LATE/.test(a)) throw new Error(`a stretch of ${segment} frames is over before the next command arrives: use a larger --segment`);
      ms.push((u - t) / segment); t = u;
    }
    const log = existsSync(join(game, "summonerfix.log")) ? readFileSync(join(game, "summonerfix.log"), "latin1") : "";
    chip ||= /vulkan: using (.*)/.exec(log)?.[1].trim() ?? "";
    busy ||= builds();
    return ms;
  } finally { agent("stop"); }
}
const median = (a) => { const s = [...a].sort((x, y) => x - y), n = s.length >> 1; return s.length % 2 ? s[n] : (s[n - 1] + s[n]) / 2; };

if (existsSync(backup)) die(`${backup} exists: an earlier run did not finish. Copy it over summonerfix.ini by hand first.`);
if (running()) die(`${exe} is running already`);
copyFileSync(ini, backup);
const results = { off: [], on: [] }, t0 = Date.now();
let code = 0;
try {
  for (let i = 0; i < runs; i++) for (const side of i % 2 ? ["on", "off"] : ["off", "on"]) {
    const ms = await run(side), m = median(ms);
    results[side].push(m);
    console.log(`run ${i + 1} ${side.padEnd(3)} ${key}=${values[side]}: ${m.toFixed(3)} ms a frame (${(1000 / m).toFixed(0)} fps); stretches ${ms.map((x) => x.toFixed(3)).join(" ")}`);
  }
  if (!chip) try {
    chip = execFileSync("powershell", ["-NoProfile", "-Command", "(Get-CimInstance Win32_VideoController).Name -join ', '"], { encoding: "utf8" }).trim() + " (from Windows, the log does not name it)";
  } catch { chip = "unknown"; }
  const [a, b] = [results.off, results.on].map((r) => ({ median: median(r), lo: Math.min(...r), hi: Math.max(...r) }));
  const show = (r) => `${r.median.toFixed(3)} ms (${r.lo.toFixed(3)} to ${r.hi.toFixed(3)})`, d = b.median - a.median, spread = Math.max(a.hi - a.lo, b.hi - b.lo);
  console.log(`graphics chip: ${chip}\noff: ${show(a)}\non:  ${show(b)}\ndifference: ${d >= 0 ? "+" : ""}${d.toFixed(3)} ms a frame (${((100 * d) / a.median).toFixed(1)} %)`
    + `${Math.abs(d) <= spread ? `; not more than the spread of ${spread.toFixed(3)} ms` : ""}; ${runs} runs each, ${((Date.now() - t0) / 1000).toFixed(0)} s in all`);
  if (busy) { console.log(`NOT RELIABLE: a build was running (${busy})`); code = 1; }
  if (opt("out")) writeFileSync(resolve(opt("out")), JSON.stringify({ save, script, key, values, sets, from, segment, segments, chip, busy, results, off: a, on: b }, null, 1));
} catch (e) { console.error(`frame-time: ${e.message}`); code = 1; } finally {
  copyFileSync(backup, ini); unlinkSync(backup);
}
process.exit(code);
