// The same savetest\ contents in two test folders, for the save / load screen scenarios (tools/repro/writer-saveload-*,
// round 9, 2026-12-17). Never touches savegame\. Run it with the game stopped.
// usage: node tools/savetest-setup.mjs setup|setup-future|setup-future3|restore|show GAMEFOLDER
//   setup:        moves every *.sav of GAMEFOLDER\savetest except repro.sav into GAMEFOLDER\savetest-aside\ (renamed,
//                 nothing deleted), then copies testsaves/01..10 in as w01.sav .. w10.sav with fixed file times
//                 2026-12-01 12:01 .. 12:10 (local). repro-run copies repro.sav in with the run's start time, so it is
//                 the newest file: row 0 of the Load list, row 1 of the Save list (writer-saveload-*, v1).
//   setup-future: the same with the times 2030-01-01 12:01 .. 12:10, newer than any run: w10.sav is row 0 of the Load
//                 list and row 1 of the Save list, repro.sav the last row, off the first page of 9 (writer-saveload-*-v2:
//                 the screen draws only the selected row's file time, so a run that selects only w rows draws fixed
//                 times; a w file the run overwrites gets the real time and sorts after the others).
//   setup-future3: as setup-future, but w09.sav and w10.sav are copies of testsaves/playthrough/pt-03-lenele-arrival.sav
//                 (the rows the -v3 scenarios load: a load of 09-phoenix-rider did not repeat, writer-saveload-playmenu-v2).
//   restore:      deletes exactly w01.sav .. w10.sav (the files setup made, by literal name), moves the aside files back
//                 and removes the then-empty savetest-aside folder (not recursive).
//   show:         lists savetest\ with sizes and times.
import { readdirSync, renameSync, copyFileSync, utimesSync, existsSync, mkdirSync, unlinkSync, rmdirSync, statSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const [cmd, game] = process.argv.slice(2);
if (!cmd || !game) { console.error("usage: node tools/savetest-setup.mjs setup|setup-future|setup-future3|restore|show GAMEFOLDER"); process.exit(2); }
const st = join(game, "savetest"), aside = join(game, "savetest-aside");
const sources = ["01-barbarian-fighter", "02-iron-golem", "03-carados", "04-undead-rider", "05-lord-korel", "06-zane",
  "07-fire-salamanka", "08-giant-salamanka", "09-phoenix-rider", "10-ikaemos-priest-king"];
const names = sources.map((_, i) => `w${String(i + 1).padStart(2, "0")}.sav`);

if (cmd === "show") {
  for (const f of readdirSync(st).sort()) { const s = statSync(join(st, f)); console.log(f, s.size, s.mtime.toISOString()); }
} else if (cmd === "setup" || cmd === "setup-future" || cmd === "setup-future3") {
  if (existsSync(aside)) { console.error(`${aside} exists: restore first`); process.exit(1); }
  mkdirSync(aside);
  for (const f of readdirSync(st)) if (/\.sav$/i.test(f) && f.toLowerCase() !== "repro.sav") renameSync(join(st, f), join(aside, f));
  const year = cmd === "setup" ? 2026 : 2030, month = cmd === "setup" ? 11 : 0, day = 1;
  sources.forEach((s, i) => {
    const dst = join(st, names[i]);
    const src = cmd === "setup-future3" && i >= 8 ? join(repo, "testsaves", "playthrough", "pt-03-lenele-arrival.sav") : join(repo, "testsaves", `${s}.sav`);
    copyFileSync(src, dst);
    const t = new Date(year, month, day, 12, i + 1, 0);
    utimesSync(dst, t, t);
  });
  console.log("setup done:", readdirSync(st).join(" "));
} else if (cmd === "restore") {
  for (const n of names) { const p = join(st, n); if (existsSync(p)) unlinkSync(p); }
  if (existsSync(aside)) {
    for (const f of readdirSync(aside)) renameSync(join(aside, f), join(st, f));
    rmdirSync(aside);
  }
  console.log("restored:", readdirSync(st).join(" "));
} else { console.error("unknown command " + cmd); process.exit(2); }
