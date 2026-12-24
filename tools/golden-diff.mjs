// golden-diff.mjs: compares runs of the batch with the golden traces, the settled build's traces frozen on 2026-12-23 (round 15 step 0) as the
// reference for the time after the switch, when no C++ build stands beside the Rust one (docs/tools.md, "tools/golden-diff.mjs").
//
// usage: node tools/golden-diff.mjs --golden DIR --set batch|vk|editor --runs RUNS --kind KIND [--exe EXE] [--list FILE | --scen a,b]
//                                   [--not-golden FILE] [--ds-strict] [--jobs N] [--tsv FILE] [--wt CHECKOUT]
//   DIR       the golden folder: SET/<scenario>/<suffix>.gz (gzip of the run file RUNS/<kind>-<scenario>.<suffix>), exe/Sum-goldenset.exe and
//             its .addr (the globals image and the start-up lists are read with the exe that wrote them), not-golden.txt
//   RUNS      a batch's results folder in the layout of the round 14/15 batch scripts: <kind>-<scenario>.txt, .txt.pix.txt, .txt.gl.txt,
//             .txt.gr.txt, .txt.tables.txt, .txt.files.txt, .txt.globals.bin, .txt.startup.txt, .screen.txt, .sound.txt, .ds.txt, .host.txt,
//             .movie.txt, .md5, .log (and <kind>-<scenario>.out/ for the editor: the files it wrote)
//   --exe     the run's exe (for the globals image and the start-up lists; without it both are reported "no-exe")
//   --list    the scenarios (default: every scenario of the golden set with a run of KIND in RUNS)
// Each instrument is judged with the tool the batch's judge used (trace-diff, screen-trace-diff cut at the last atframe, file-trace-diff,
// gl-trace-diff, gr-trace-diff, sound-trace-diff (then --top --no-results), ds-trace-diff --no-results, startup-lists-diff, table-image-diff,
// globals-image-diff, host-trace-diff (then without the window-focus lines), the movie trace and the captures byte for byte, the pictures as
// the judge does: a picture differing on a load frame with the same OpenGL calls is not counted, one cell with the same calls is AGAIN).
// Then the not-golden list is applied: a difference that the list names for that scenario and instrument is shown as "ng <instrument> (<class>)"
// and not counted. Lines of not-golden.txt:   <set> <scenario|*> <instrument|*> <class> [from N | frames N,N,...]   (only the lines of --set)
//   instrument: state pix screen files gl gr sound ds startup tables:<table> globals:<object> host movie captures editor-files vkval
//   "from N": only a difference whose first frame (as the tool prints it) is N or later; "frames": the pictures of those frames only.
// Without an entry, DsTrace differences are listed as info and not counted unless --ds-strict (the batch's DsTrace is unpaced).
// Prints one line per scenario: OK, or "!!" with the parts that differ; exit code 0 when every scenario is OK.
import { readFileSync, writeFileSync, existsSync, statSync, readdirSync, mkdirSync, unlinkSync, rmdirSync } from "node:fs";
import { spawn } from "node:child_process"; import { join, dirname } from "node:path"; import { gunzipSync } from "node:zlib";
import { fileURLToPath } from "node:url"; import os from "node:os";
const a = process.argv.slice(2), opt = (n, d) => { const i = a.indexOf("--" + n); return i < 0 ? d : a[i + 1]; }, flag = (n) => a.includes("--" + n);
if (!opt("golden") || !opt("set") || !opt("runs") || !opt("kind")) {
  console.error("usage: node tools/golden-diff.mjs --golden DIR --set batch|vk|editor --runs RUNS --kind KIND [--exe EXE] [--list FILE | --scen a,b] [--not-golden FILE] [--ds-strict] [--jobs N] [--tsv FILE]");
  process.exit(2); }
const TOOLS = join(opt("wt", join(dirname(fileURLToPath(import.meta.url)), "..")), "tools");
const G = opt("golden"), SET = opt("set"), O = opt("runs"), KIND = opt("kind"), GS = join(G, SET);
const GEXE = join(G, "exe", "Sum-goldenset.exe"), REXE = opt("exe");
const has = (f) => existsSync(f) && statSync(f).size > 0;
// the not-golden list
const NG = [];
const ngf = opt("not-golden", join(G, "not-golden.txt"));
if (existsSync(ngf)) for (const l of readFileSync(ngf, "utf8").split(/\r?\n/)) { const t = l.replace(/#.*/, "").trim(); if (!t) continue;
  const w = t.split(/\s+/); if (w.shift() !== SET) continue; const e = { s: w[0], inst: w[1], cls: w[2] || "?", from: null, frames: null };
  for (let i = 3; i < w.length; i++) { if (w[i] === "from") e.from = +w[++i]; else if (w[i] === "frames") e.frames = new Set(w[++i].split(",").map(Number)); }
  NG.push(e); }
const ngFor = (s, inst) => NG.filter((e) => (e.s === "*" || e.s === s) && (e.inst === inst || e.inst === "*"));
// the scenarios
let list;
if (opt("list")) list = readFileSync(opt("list"), "utf8").split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
else if (opt("scen")) list = opt("scen").split(",");
else { list = readdirSync(GS).filter((s) => has(join(O, `${KIND}-${s}.txt`)) || existsSync(join(O, `${KIND}-${s}.out`))).sort();
  console.log(`${list.length} of ${readdirSync(GS).length} golden scenarios of ${SET} have a run of ${KIND} in ${O}`); }
const TMP = join(os.tmpdir(), `golden-diff-${process.pid}`); mkdirSync(TMP, { recursive: true });
const run = (tool, args) => new Promise((ok) => { const p = spawn(process.execPath, [join(TOOLS, tool), ...args], { stdio: ["ignore", "pipe", "pipe"] }); let t = "", n = 0;
  const eat = (d) => { n += d.length; if (n < 4e6) t += d; }; p.stdout.on("data", eat); p.stderr.on("data", eat); p.on("close", (code) => ok({ code, t })); p.on("error", (e) => ok({ code: 2, t: String(e) })); });
const short = (t, re) => (t.split(/\r?\n/).filter((l) => re.test(l)).slice(0, 2).join(" ").replace(/\s+/g, " ") || t.trim().split(/\r?\n/)[0] || "").slice(0, 160);
const firstFrame = (t) => { const m = /frame (\d+)/.exec(t); return m ? +m[1] : null; };
const rd = (p, k) => { const m = new Map(); let e = 0; if (existsSync(p)) for (const l of readFileSync(p, "latin1").split(/\r?\n/)) { if (l.startsWith("E ")) e = +l.slice(2); else if (l.startsWith(k + " ")) m.set(e + ":" + l.split(" ")[1], l); } return m; };
const focusless = (t) => t.split("\n").map((l) => l.replace(/^(.* SetForegroundWindow [^ ]+) -> [0-9]+/, "$1"))
  .filter((l) => !/ SetWindowPos game HWND_BOTTOM SWP_NOMOVE\|SWP_NOSIZE\|SWP_NOACTIVATE|^E [0-9]+$| SetWindowPos game HWND_TOP 0 0 [0-9]+ [0-9]+ SWP_NOACTIVATE -> 1$/.test(l)).join("\n");
// globals that differ between two settled runs by nature (round 14's judge: Vulkan handles, the OS's tables, counters, the mouse, a critical section)
const GX = /^(vk[A-Z]\w*$|switch\.table\.|os_msg_handlers$|install_path$|localize_strings$|rs_\w*counters$|help_page_draw_table$|gameseq_state_table$|mp_packet_table$|(game_)?mouse(_prev)?_[xy]$|mouse_d[xy]$|interface_input_delay_timer$|snd_stream_lock$)/;
const EDSKIP = /^(agent\.log|run\.log|fill\.txt|trace\.txt.*|.*\.png|experimental\.log|summonerfix\.log|errorlog\.txt)$/i;
const tsv = [];
async function judge(s) {
  const D = join(GS, s), T = join(TMP, s), written = [], out = [], ng = [], info = [], verdict = {};
  if (!existsSync(join(D, ".stored"))) { const e = ngFor(s, "*")[0]; return e ? { out: [], ng: [`ng * (${e.cls}: no golden run)`], info } : { out: ["MISSING golden"], ng, info }; }
  mkdirSync(T, { recursive: true });
  const gold = (suf) => { const z = join(D, suf + ".gz"); if (!existsSync(z)) return null; const p = join(T, "gold." + suf.replace(/[\\/]/g, "_")); if (!written.includes(p)) { writeFileSync(p, gunzipSync(readFileSync(z))); written.push(p); } return p; };
  const mine = (suf) => join(O, `${KIND}-${s}.${suf}`);
  try {
    // the scenario as it was run (its atframe lines: the screen trace's cut, the load frames of the pictures)
    const sp = gold("script.txt"), script = sp ? readFileSync(sp, "utf8") : "";
    const last = Math.max(0, ...[...script.matchAll(/^atframe (\d+)/gm)].map((m) => +m[1]));
    const cut = (p) => { if (!has(p)) return p; const L = readFileSync(p, "latin1").split(/\r?\n/); let e = -1; L.forEach((l, i) => { if (l.startsWith("E ")) e = i; });
      const q = join(T, `cut${written.length}.txt`); writeFileSync(q, L.filter((l, i) => !(i > e && /^[A-Z]\d* \d+/.test(l) && +l.split(" ")[1] > last)).join("\n"), "latin1"); written.push(q); return q; };
    // a difference: counted, or not golden by the list
    const differ = (inst, text, frame) => { const e = ngFor(s, inst).find((x) => x.from === null || frame === null || frame >= x.from);
      if (e) { ng.push(`ng ${inst} (${e.cls}${frame !== null ? `, frame ${frame}` : ""})`); verdict[inst] = "not-golden"; } else { out.push(`DIFF ${inst}: ${text}`); verdict[inst] = "differs"; } };
    const t = async (inst, tool, p, q, ex, re) => { if (!p || !has(p) || !has(q)) { verdict[inst] = "missing"; if ((p && has(p)) || has(q)) out.push(`MISSING ${inst} (${!p || !has(p) ? "golden" : "run"})`); return null; }
      const r = await run(tool, [p, q, ...ex]); if (r.code) differ(inst, short(r.t, re), firstFrame(r.t)); else verdict[inst] = "same"; return r; };
    if (SET !== "editor" || has(mine("txt"))) {
      const A = gold("txt"), B = mine("txt");
      if (!A || !has(B)) out.push(`MISSING run (${!A ? "golden" : KIND})${existsSync(join(O, `${KIND}-${s}.crash.log`)) ? " CRASHED" : ""}`);
      else {
        await t("state", "trace-diff.mjs", A, B, [], /^(different|epoch)/);
        // pictures (judge14's rule)
        { const pa = gold("txt.pix.txt"), pb = mine("txt.pix.txt");
          if (!pa || !has(pb)) { if (pa || has(pb)) out.push("MISSING pix"); }
          else { const load = new Set(); let f = 0; for (const l of script.split(/\r?\n/)) { const m = /^atframe (\d+)/.exec(l); if (m) f = +m[1]; if (/^(level|exitto|loadsave) /.test(l)) load.add(f); }
            const P = rd(pa, "P"), Q = rd(pb, "P"), ga = gold("txt.gl.txt"), X = ga ? rd(ga, "F") : new Map(), Y = rd(mine("txt.gl.txt"), "F");
            const frm = ngFor(s, "pix"), bad = [], again = [], skipped = []; let left = 0;
            for (const k of new Set([...P.keys(), ...Q.keys()])) { const x = P.get(k), y = Q.get(k); if (x === y) continue; const fr = +k.split(":")[1];
              const e = frm.find((z) => (z.frames && z.frames.has(fr)) || (z.from !== null && fr >= z.from) || (!z.frames && z.from === null)); if (e) { skipped.push(`${fr}:${e.cls}`); continue; }
              const gl = X.has(k) && X.get(k) === Y.get(k), c = x && y ? x.trim().split(" ").slice(5).filter((v, i) => v !== y.trim().split(" ").slice(5)[i]).length : -1;
              if (gl && load.has(fr)) left++; else if (c === 1 && (gl || !X.size)) again.push(k); else bad.push(`${k} (${c} cells${gl ? ", gl same" : ""})`); }
            if (skipped.length) ng.push(`ng pix (${[...new Set(skipped.map((x) => x.split(":")[1]))].join(",")}, frames ${skipped.map((x) => x.split(":")[0]).slice(0, 6).join(",")})`);
            if (bad.length) { out.push(`DIFF pix ${bad.length} of ${P.size}: ${bad.slice(0, 2).join(", ")}`); verdict.pix = "differs"; } else if (again.length) { out.push(`AGAIN pix one cell at ${again.slice(0, 3).join(", ")}`); verdict.pix = "again"; } else verdict.pix = P.size ? "same" : "missing"; } }
        { const p = gold("screen.txt"); if (p) await t("screen", "screen-trace-diff.mjs", cut(p), cut(mine("screen.txt")), [], /first difference|differ|only in|no S/); }
        await t("files", "file-trace-diff.mjs", gold("txt.files.txt"), mine("txt.files.txt"), [], /differ/);
        await t("gl", "gl-trace-diff.mjs", gold("txt.gl.txt"), mine("txt.gl.txt"), [], /first difference|^different|only in|frames differ/);
        await t("gr", "gr-trace-diff.mjs", gold("txt.gr.txt"), mine("txt.gr.txt"), [], /first difference|^different|only in|frames differ/);
        { const p = gold("sound.txt"), q = mine("sound.txt"); if (p && has(q)) { if ((await run("sound-trace-diff.mjs", [p, q])).code) { const r = await run("sound-trace-diff.mjs", [p, q, "--top", "--no-results"]); if (r.code) differ("sound", short(r.t, /first difference|ends there/), null); else verdict.sound = "same(top,no-results)"; } else verdict.sound = "same"; } else if (p || has(q)) out.push("MISSING sound"); }
        { const p = gold("ds.txt"), q = mine("ds.txt"); if (p && has(q)) { const r = await run("ds-trace-diff.mjs", [p, q, "--no-results"]);
            if (r.code) { if (ngFor(s, "ds").length || flag("ds-strict")) differ("ds", short(r.t, /first|differ|ends/), firstFrame(r.t)); else { info.push(`ds (unpaced, not counted): ${short(r.t, /first|differ|ends/)}`); verdict.ds = "differs(info)"; } } else verdict.ds = "same"; } }
        { const p = gold("txt.startup.txt"); if (p) await t("startup", "startup-lists-diff.mjs", p, mine("txt.startup.txt"), REXE ? ["--exe-a", GEXE, "--exe-b", REXE] : [], /differ|only/); }
        { const p = gold("txt.tables.txt"), q = mine("txt.tables.txt"); if (p && has(q)) { const r = await run("table-image-diff.mjs", [p, q, "--all", "--max", "100000"]); verdict.tables = "same";
            if (r.code) { let pt = "?", tb = "?", seen = 0; const nw = [], kn = new Set();
              for (const l of r.t.split(/\r?\n/)) { let m = /^(point \d+ \(.*\)):$/.exec(l); if (m) { pt = m[1]; continue; } m = /^  (\w+): (.*)/.exec(l);
                if (m) { tb = m[1]; if (/^(\d+) records against \1$/.test(m[2])) continue; nw.push(`${pt} ${tb} ${m[2]}`); seen++; continue; }
                if (/^  point labels/.test(l)) { nw.push(l.trim()); seen++; continue; }
                m = /records that differ: \d+(?: \(first: ([\d, ]+)\))?/.exec(l); if (m) { seen++; const e = ngFor(s, "tables:" + tb)[0]; if (e) kn.add(`${tb}:${e.cls}`); else nw.push(`${pt} ${tb}[${m[1] || "?"}]`); } }
              if (!seen || nw.length) { out.push(`DIFF tables: ${nw.length ? nw.slice(0, 3).join("; ") + (nw.length > 3 ? ` and ${nw.length - 3} more` : "") : short(r.t, /./)}`); verdict.tables = "differs"; }
              else { ng.push(`ng tables (${[...kn].join(",")})`); verdict.tables = "not-golden"; } } } else if (p || has(q)) out.push("MISSING tables"); }
        { const p = gold("txt.globals.bin"), q = mine("txt.globals.bin"); if (p || has(q)) { if (!p || !has(q)) out.push("MISSING globals"); else if (!REXE) { verdict.globals = "no-exe"; info.push("globals not compared (no --exe)"); }
            else { const r = await run("globals-image-diff.mjs", [p, q, "--exe-a", GEXE, "--exe-b", REXE]); let sec = ""; const bad = new Set(), ngs = new Set();
              for (const l of r.t.split(/\r?\n/)) { const m = /^  (\w[\w -]*):\s*$/.exec(l); if (m) { sec = m[1]; continue; } if (/^\S/.test(l)) sec = ""; const o = /^    (\S+?):? /.exec(l + " ");
                if (sec === "differ" && o && !GX.test(o[1])) { const e = ngFor(s, "globals:" + o[1])[0] || ngFor(s, "globals:*")[0]; if (e) ngs.add(`${o[1]}:${e.cls}`); else bad.add(o[1]); } if (/no name/i.test(l)) bad.add(l.trim().slice(0, 80)); }
              verdict.globals = r.code ? (bad.size ? "differs" : "same(GX)") : "same"; if (r.code && bad.size) out.push(`DIFF globals: ${[...bad].slice(0, 6).join(", ")}`); if (ngs.size) ng.push(`ng globals (${[...ngs].slice(0, 4).join(", ")})`); } } }
      }
    }
    // the host trace (then without the window-focus lines, which depend on which of several game windows has the focus)
    { const p = gold("host.txt"), q = mine("host.txt"); if (p && has(q)) { const r = await run("host-trace-diff.mjs", [p, q]);
        if (r.code) { const fa = join(T, "fl-a.txt"), fb = join(T, "fl-b.txt"); writeFileSync(fa, focusless(readFileSync(p, "latin1")), "latin1"); writeFileSync(fb, focusless(readFileSync(q, "latin1")), "latin1"); written.push(fa, fb);
          const r2 = await run("host-trace-diff.mjs", [fa, fb]); if (r2.code) differ("host", short(r2.t, /first difference|differ/), null); else { verdict.host = "same(focus)"; info.push("host: same without the focus lines"); } } else verdict.host = "same"; }
      else if (p || has(q)) out.push(`MISSING host (${p ? "run" : "golden"})`); }
    // the movie trace, byte for byte
    { const p = gold("movie.txt"), q = mine("movie.txt"); if (p || has(q)) { if (!p || !has(q)) out.push(`MISSING movie (${p ? "run" : "golden"})`); else if (!readFileSync(p).equals(readFileSync(q))) { const A = readFileSync(p, "latin1").split("\n"), B = readFileSync(q, "latin1").split("\n"); let i = 0; while (A[i] === B[i]) i++; differ("movie", `line ${i + 1}: ${JSON.stringify((A[i] ?? "<end>").slice(0, 60))} / ${JSON.stringify((B[i] ?? "<end>").slice(0, 60))}`, null); } else verdict.movie = "same"; } }
    // the captures (md5 of each picture the scenario took)
    { const p = gold("md5"), q = mine("md5"); if (p && existsSync(q)) { const u = readFileSync(p, "utf8"), v = readFileSync(q, "utf8"); if (u !== v) differ("captures", u.split("\n").filter((l) => l && !v.includes(l)).map((l) => l.replace(/^\S+ [ *]/, "")).slice(0, 3).join(","), null); else verdict.captures = "same"; } else if (p) out.push("MISSING captures"); }
    // Vulkan: the run's validation counts
    if (SET === "vk") { const l = existsSync(mine("log")) ? readFileSync(mine("log"), "latin1").split(/\r?\n/).filter((x) => /vkvalidate: [0-9]/.test(x)).pop() : null;
      if (!l) out.push("MISSING vkvalidate line"); else if (!/ 0 errors, 0 warnings/.test(l)) differ("vkval", l.slice(0, 100), null); else verdict.vkval = "0/0"; }
    // the editor: the files it wrote
    if (SET === "editor") { const od = join(D, "out"), md = join(O, `${KIND}-${s}.out`);
      if (!existsSync(od) || !existsSync(md)) out.push("MISSING editor files");
      else { const fa = readdirSync(od).map((f) => f.replace(/\.gz$/, "")).filter((f) => !EDSKIP.test(f)).sort(), fb = readdirSync(md).filter((f) => !EDSKIP.test(f)).sort(), d = [];
        for (const f of new Set([...fa, ...fb])) { if (!fa.includes(f) || !fb.includes(f)) { d.push(`only in ${fa.includes(f) ? "golden" : KIND}: ${f}`); continue; }
          let x = gunzipSync(readFileSync(join(od, f + ".gz"))), y = readFileSync(join(md, f));
          if (f === "files.txt") { const c = (b) => Buffer.from(b.toString("latin1").split("\n").filter((l) => !/ experimental\.log /.test(l)).join("\n"), "latin1"); x = c(x); y = c(y); }
          if (!x.equals(y)) d.push(`${f} differs (sizes ${x.length}/${y.length})`); }
        if (d.length) differ("editor-files", d.slice(0, 3).join("; "), null); else verdict["editor-files"] = `${fa.length} same`; } }
  } finally { for (const p of written) { try { unlinkSync(p); } catch {} } try { rmdirSync(T); } catch {} }
  for (const [k, v] of Object.entries(verdict)) tsv.push([s, k, v].join("\t"));
  // the test folder each run was played in (from its summonerfix.log): a scenario that lists the folder's saves differs between folders
  if (out.length) { const fo = (txt) => { const m = /modern host[^\n]*?[\\/]([^\\/\n]+)[\\/][^\\/\n]+\.exe, 64-bit/.exec(txt || ""); return m ? m[1] : "?"; };
    let g = "?", r = "?"; try { const z = join(D, "sfx.log.gz"); if (existsSync(z)) g = fo(gunzipSync(readFileSync(z)).toString("latin1")); } catch {}
    try { const q = mine("sfx.log"); if (existsSync(q)) r = fo(readFileSync(q, "latin1")); else if (existsSync(join(O, `${KIND}-${s}.out`, "summonerfix.log"))) r = fo(readFileSync(join(O, `${KIND}-${s}.out`, "summonerfix.log"), "latin1")); } catch {}
    info.push(`folders: golden ${g}, run ${r}${g !== r ? " (DIFFERENT folders: a scenario that lists the saves can differ by folder)" : ""}`); }
  return { out, ng, info };
}
const res = []; let i = 0;
await Promise.all(Array.from({ length: +opt("jobs", Math.max(2, os.cpus().length >> 1)) }, async () => { while (i < list.length) { const n = i++; res[n] = await judge(list[n]); } }));
try { rmdirSync(TMP); } catch {}
let bad = 0; list.forEach((s, n) => { const { out, ng, info } = res[n]; if (out.length) bad++;
  console.log(`${out.length ? "!!" : "OK"} ${s} | ${KIND} vs golden ${SET}: ${[...out, ...ng].join(" | ") || "identical"}${info.length ? `   [info: ${info.join("; ")}]` : ""}`); });
console.log(`${list.length} scenarios of ${SET} against golden: ${list.length - bad} OK, ${bad} not (${NG.length} not-golden entries applied from ${ngf})`);
if (opt("tsv")) writeFileSync(opt("tsv"), tsv.join("\n") + "\n");
process.exit(bad ? 1 : 0);
