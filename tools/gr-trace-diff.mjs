// Compare two renderer call traces ([Debug] GrTrace=1, modern/gr_trace.cpp; round 6 pilot gr_hash, 2026-12-16) and
// name the first frame, the first kind of call and, when both traces have C lines for that frame, the first call
// that differs.
//
// usage: node tools/gr-trace-diff.mjs A.txt B.txt [--all] [--common]
//   --all     list every differing frame (default: the first, plus a count)
//   --common  compare only the frames both traces have (default: a different frame count is a difference, as
//             tools/trace-diff.mjs since 2026-12-16)
// Also reads OpenGL call traces ([Debug] GlTrace=1, modern/gl_shims.cpp; round 10): the same format under another header.
// tools/gl-trace-diff.mjs is that use's name.
// Exit code: 0 identical, 1 different, 2 usage or unreadable input.
import { readFileSync } from "node:fs";

const args = process.argv.slice(2);
const files = args.filter((a) => !a.startsWith("--"));
const all = args.includes("--all"), common = args.includes("--common");
if (files.length !== 2) {
  console.error("usage: node tools/gr-trace-diff.mjs A.txt B.txt [--all] [--common]");
  process.exit(2);
}

// A trace as a list of frames in file order, keyed "epoch:frame": { key, hash, n, kinds: Map(kind -> "count hash"),
// calls: [ { i, kind, hash, text } ] }.
function load(file) {
  let text;
  try { text = readFileSync(file, "utf8"); } catch (e) { console.error(`cannot read ${file}: ${e.message}`); process.exit(2); }
  const lines = text.split(/\r?\n/);
  const head = /^# (gr|gl)trace /.exec(lines[0]);
  if (!head) { console.error(`${file}: not a gr or gl trace (no "# grtrace" / "# gltrace" header)`); process.exit(2); }
  const frames = [], byKey = new Map();
  let epoch = 0, pending = [];
  for (const l of lines) {
    if (l.startsWith("E ")) { epoch = Number(l.slice(2)); continue; }
    if (l.startsWith("C ")) {
      const m = /^C (-?\d+) (\d+) (\S+) ([0-9a-f]{16})(.*)$/.exec(l);
      if (m) pending.push({ i: Number(m[2]), kind: m[3], hash: m[4], text: m[5].trim() });
      continue;
    }
    if (l.startsWith("F ")) {
      const [head, ...parts] = l.split(" | ");
      const m = /^F (-?\d+) h ([0-9a-f]{16}) n (\d+)/.exec(head);
      if (!m) continue;
      const kinds = new Map();
      for (const p of parts) { const [k, c, h] = p.trim().split(/\s+/); kinds.set(k, `${c} ${h}`); }
      const f = { key: `${epoch}:${m[1]}`, epoch, frame: Number(m[1]), hash: m[2], n: Number(m[3]), kinds, calls: pending };
      pending = [];
      frames.push(f);
      byKey.set(f.key, f);
    }
  }
  return { frames, byKey, type: head[1] };
}

const A = load(files[0]), B = load(files[1]);
if (A.type !== B.type) { console.error("one file is a gr trace, the other a gl trace"); process.exit(2); }
const key = A.type === "gl" ? "GlTrace" : "GrTrace";
const diffs = [];
for (const fa of A.frames) {
  const fb = B.byKey.get(fa.key);
  if (!fb) continue;
  if (fa.hash !== fb.hash || fa.n !== fb.n) diffs.push([fa, fb]);
}
const onlyA = A.frames.filter((f) => !B.byKey.has(f.key)).length;
const onlyB = B.frames.filter((f) => !A.byKey.has(f.key)).length;
const lengthDiffers = !common && (onlyA > 0 || onlyB > 0);

function explain(fa, fb) {
  console.log(`first difference: epoch ${fa.epoch} frame ${fa.frame}: A ${fa.hash} (${fa.n} calls), B ${fb.hash} (${fb.n} calls)`);
  const kinds = [...new Set([...fa.kinds.keys(), ...fb.kinds.keys()])];
  const kd = kinds.filter((k) => fa.kinds.get(k) !== fb.kinds.get(k));
  for (const k of kd) console.log(`  kind ${k}: A ${fa.kinds.get(k) || "none"}, B ${fb.kinds.get(k) || "none"}  (count sub-hash)`);
  if (!kd.length) console.log("  every kind has the same count and sub-hash: the calls are the same but in another order");
  if (fa.calls.length && fb.calls.length) {
    const n = Math.max(fa.calls.length, fb.calls.length);
    for (let i = 0; i < n; i++) {
      const ca = fa.calls[i], cb = fb.calls[i];
      if (ca && cb && ca.hash === cb.hash) continue;
      console.log(`  first differing call: #${i}`);
      console.log(`    A: ${ca ? `${ca.kind} ${ca.hash} ${ca.text}` : "(none)"}`);
      console.log(`    B: ${cb ? `${cb.kind} ${cb.hash} ${cb.text}` : "(none)"}`);
      if (ca && cb && ca.kind === cb.kind && ca.text === cb.text)
        console.log("    (the readable arguments are the same: the difference is in hashed data not printed, such as vertex arrays)");
      break;
    }
  } else
    console.log(`  no C lines for this frame in ${fa.calls.length ? "B" : fb.calls.length ? "A" : "either trace"}: rerun with ` +
      `"#ini Debug ${key}DumpFrom=${fa.frame}" and "#ini Debug ${key}DumpTo=${fa.frame}" to name the call`);
}

console.log(`A: ${A.frames.length} frames, B: ${B.frames.length} frames, ${A.frames.length - onlyA} in common`);
if (diffs.length) {
  explain(...diffs[0]);
  if (all) for (const [fa] of diffs) console.log(`  differs: epoch ${fa.epoch} frame ${fa.frame}`);
  console.log(`${diffs.length} of ${A.frames.length - onlyA} common frames differ`);
}
if (onlyA || onlyB) console.log(`frames only in A: ${onlyA}, only in B: ${onlyB}${common ? " (ignored: --common)" : ""}`);
if (!diffs.length && !lengthDiffers) { console.log("identical"); process.exit(0); }
if (!diffs.length) console.log("the common frames are identical, but the traces have different lengths: different");
process.exit(1);
