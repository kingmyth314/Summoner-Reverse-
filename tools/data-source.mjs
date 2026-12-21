// The C++ side of the data move (round 13, 2026-12-21; src/rust/notes/data-move.md): finds the statement that defines a
// variable in a unit's source, from the line the debug information gives, and writes or takes out the guards
//   #ifdef RUST_DATA_<GROUP>_AUTO   // data-to-rust
//   extern int a;
//   #else
//   int a = 3;                      // the original lines, unchanged
//   #endif   // data-to-rust
// Used by tools/data-to-rust.mjs.
const MARK = "// data-to-rust";

// The text with comments, string and character contents and preprocessor lines blanked (same length, same line breaks).
export function maskSource(s) {
  const o = s.split(""), blank = (a, b) => { for (let i = a; i < b; i++) if (o[i] !== "\n" && o[i] !== "\r") o[i] = " "; };
  const directives = [];
  for (let i = 0; i < s.length;) {
    const c = s[i], d = s[i + 1];
    if (c === "/" && d === "/") { let e = i; while (e < s.length && s[e] !== "\n") e++; blank(i, e); i = e; }
    else if (c === "/" && d === "*") { let e = s.indexOf("*/", i + 2); e = e < 0 ? s.length : e + 2; blank(i, e); i = e; }
    else if (c === '"' || c === "'") { let e = i + 1; while (e < s.length && s[e] !== c) { if (s[e] === "\\") e++; e++; } blank(i + 1, e); i = e + 1; }
    else if (c === "#" && /(^|\n)[ \t]*$/.test(s.slice(Math.max(0, i - 200), i))) {
      let e = i; for (;;) { while (e < s.length && s[e] !== "\n") e++; if (/\\\r?$/.test(s.slice(i, e)) && e < s.length) { e++; continue; } break; }
      const t = s.slice(i, e), co = t.search(/\/\*(?![^]*\*\/)/);   // a block comment opened on the line goes on after it
      if (co >= 0) { let ce = s.indexOf("*/", i + co); ce = ce < 0 ? s.length : ce + 2; e = ce; }
      directives.push({ at: i, end: e, text: s.slice(i, e) }); blank(i, e); i = e;
    } else i++;
  }
  return { mask: o.join(""), directives };
}

// The guards taken out: the text as it was, and the line of the clean text for a line of the guarded one.
export function unguard(s) {
  const lines = s.split("\n"), out = [], map = [0]; let st = 0;
  for (const l of lines) {
    if (st === 0 && /^#ifdef RUST_DATA_\w+/.test(l) && l.includes(MARK)) st = 1;
    else if (st === 1) { if (/^#else/.test(l)) st = 2; }
    else if (st === 2 && /^#endif/.test(l) && l.includes(MARK)) st = 0;
    else { out.push(l); map.push(out.length); continue; }
    map.push(0);
  }
  if (st) throw new Error("an open data-to-rust guard");
  return { text: out.join("\n"), lineOf: (n) => map[n] ?? 0 };
}

const splitTop = (t) => { const r = []; let d = 0, a = 0; for (let i = 0; i < t.length; i++) { const c = t[i]; if ("([{".includes(c)) d++; else if (")]}".includes(c)) d--; else if (c === "," && !d) { r.push([a, i]); a = i + 1; } } r.push([a, t.length]); return r; };

export class CxxSource {
  constructor(text) { this.text = text; Object.assign(this, maskSource(text)); this.starts = [0]; for (let i = 0; i < text.length; i++) if (text[i] === "\n") this.starts.push(i + 1); }
  lineAt(p) { let lo = 0, hi = this.starts.length; while (hi - lo > 1) { const m = (lo + hi) >> 1; if (this.starts[m] <= p) lo = m; else hi = m; } return lo + 1; }
  // Whether a place lies in a branch that only a Rust build compiles (#ifdef RUST_X, #if defined(RUST_X) ...).
  rustOnly(p) {
    const st = []; for (const x of this.directives) { if (x.at > p) break; if (/^#\s*if/.test(x.text)) st.push(/^#\s*ifdef\s+RUST_|^#\s*if\b(?!.*(!|SETTLE)).*\bRUST_/.test(x.text)); else if (/^#\s*(else|elif)/.test(x.text)) st[st.length - 1] = false; else if (/^#\s*endif/.test(x.text)) st.pop(); }
    return st.some(Boolean);
  }
  // The statement that declares `name` on line n: { start, end (after the ;), decls: [{ name, decl, init }], spec, inline } or an error text.
  statement(n, name) {
    const M = this.mask, ls = this.starts[n - 1], le = this.starts[n] ?? M.length; if (ls === undefined) return "no such line";
    const m = new RegExp(`(?<![\\w])${name}(?![\\w])`).exec(M.slice(ls, le)); if (!m) return "name not on its line";
    const p = ls + m.index; let d = /\(\s*\*+\s*(const\s+)?$/.test(M.slice(Math.max(0, p - 40), p)) ? 1 : 0, end = p;   // 1: a function pointer, (*name)(...)
    for (; end < M.length; end++) { const c = M[end]; if ("([{".includes(c)) d++; else if (")]}".includes(c)) { if (--d < 0) return "not a plain statement"; } else if (c === ";" && !d) break; }
    let i = p - 1; d = 0; let inline = false;
    for (; i >= 0; i--) {
      const c = M[i];
      if (c === ")" || c === "]") d++; else if (c === "(" || c === "[") { if (--d < 0) { if (c === "(" && /^\(\s*\*/.test(M.slice(i, p))) d = 0; else return "inside brackets"; } }
      else if (c === "}" && d === 0) { const between = M.slice(i + 1, p); if (/^\s*,/.test(between)) d++; else if (/^[\s*&]*(\w+\s*(\[[^\]]*\]\s*)*(=[^;]*)?,[^;]*)?$/.test(between)) { inline = true; d++; } else break; }
      else if (c === "}") d++; else if (c === "{") { if (d === 0) break; d--; }
      else if (c === ";" && !d) break;
    }
    let start = i + 1; while (/\s/.test(M[start])) start++;
    // A conditional that begins before the statement and ends in it ("#ifdef X / uint a[3] = { / #else / const uint a[3] = { / #endif"):
    // the guard begins at its #if, when that holds nothing else.
    let guardStart = start;
    const crossing = (from) => { let b = 0; for (const x of this.directives) if (x.at > from && x.at < end) { if (/^#\s*if/.test(x.text)) b++; else if (/^#\s*endif/.test(x.text)) b--; if (b < 0 || (b === 0 && /^#\s*(else|elif)/.test(x.text))) return -1; } return b; };
    if (crossing(start) < 0) {
      let b = 0, open = null; for (const x of this.directives.filter((x) => x.at < start).reverse()) { if (/^#\s*endif/.test(x.text)) b++; else if (/^#\s*if/.test(x.text) && --b < 0) { open = x; break; } }
      if (!open || M.slice(open.at, start).includes(";") || M.slice(open.at, start).includes("}")) return "a conditional crosses it";
      guardStart = open.at - 1; if (crossing(guardStart) !== 0) return "a conditional crosses it"; guardStart++;
    }
    const inner = this.directives.filter((x) => x.at > start && x.at < end); let bal = guardStart < start ? 1 : 0;
    for (const x of inner) { if (/^#\s*if/.test(x.text)) bal++; else if (/^#\s*endif/.test(x.text)) bal--; if (bal < 0) return "a conditional crosses it"; if (/^#\s*(define|undef|include)/.test(x.text) && !inline) return "a #define inside it"; }
    if (bal) return "a conditional crosses it";
    const st = { start, end: end + 1, inline, guardStart }, r = this.#split(M.slice(start, end), st); return r || st;
  }
  #split(T, st) {
    st.decls = [];
    for (const [k, [a, b]] of splitTop(T).entries()) {
      let s = T.slice(a, b), base = 0;
      if (k === 0 && st.inline) { let d = 0, last = -1; for (let i = 0; i < s.length; i++) { if (s[i] === "{") d++; else if (s[i] === "}") { if (--d === 0) { last = i; break; } } } base = last + 1; }
      // where the start value begins: a top-level "=" or "{", or a constructor's "("
      let d = 0, cut = s.length;
      for (let i = base; i < s.length; i++) { const c = s[i]; if (!d && (c === "=" || c === "{")) { cut = i; break; } if ("([{".includes(c)) d++; else if (")]}".includes(c)) d--; }
      let h = s.slice(0, cut), init = s.slice(cut).trim(), nm;
      const fp = /\(\s*\*+\s*(?:const\s+)?(\w+)/.exec(h.slice(base));
      if (fp) nm = [fp[1], base + fp.index + fp[0].length - fp[1].length];
      else {
        const pr = /\(([^]*)\)\s*$/.exec(h.slice(base)); if (pr) { init = pr[0].trim(); h = h.slice(0, base + pr.index); }
        const x = /((?:\w+::)*\w+)\s*(?:\[[^\]]*\]\s*)*$/.exec(h); if (!x) return "a declarator it cannot read"; nm = [x[1], x.index];
      }
      let decl = h.slice(nm[1]), pre = h.slice(0, nm[1]);
      if (k === 0) {
        const at = fp ? h.slice(0, nm[1]).lastIndexOf("(") : pre.length - /((?:[*&]\s*(?:const\b\s*|volatile\b\s*)?)*)$/.exec(pre)[1].length;
        st.specEnd = at; decl = h.slice(at); st.spec = h.slice(0, at);
      } else decl = h;
      st.decls.push({ name: nm[0].split("::").pop(), member: nm[0].includes("::"), decl: decl.replace(/\s+/g, " ").trim(), init });
    }
    return null;
  }
  // The extern declaration of one statement. sizeOf(name): the element count for "[]"; labelOf(name): the asm label or null.
  // keep(name): false for a declarator that has no object (the compiler folded it away): its definition stays.
  // localOf(name): a function's static. Block-scope extern declarations of one name are one entity in C++ (two functions' "local"
  // would clash), so a function's static becomes a reference to an extern of its own name: data_<symbol>.
  externs(st, { countOf, labelOf, keep, localOf = () => false }) {
    const spec = (st.inline ? this.text.slice(st.start, st.start + st.specEnd) : st.spec.replace(/\s+/g, " ")).trim();
    const ext = spec.replace(/\b(static|extern)\s+/g, ""), out = [], T = this.text.slice(st.start, st.end - 1), segs = splitTop(this.mask.slice(st.start, st.end - 1));
    for (const [k, d] of st.decls.entries()) {
      if (!keep(d.name)) { out.push(k === 0 ? `${T.slice(...segs[0]).trim()};` : `${st.spec.replace(/\s+/g, " ").trim()} ${T.slice(...segs[k]).trim()};`); continue; }
      if (d.member) { out.push(`// ${d.name}: declared by its class`); continue; }
      const n = countOf(d.name), label = labelOf(d.name), dc = n ? d.decl.replace(/\[\s*\]/, `[${n}]`) : d.decl;
      // The type of an inline struct is defined once, by the first declarator.
      const t = k > 0 && st.inline ? ext.replace(/\{[^]*\}/, "") : ext, re = new RegExp(`(?<![\\w])${d.name}(?![\\w])`);
      if (localOf(d.name)) { const id = "data_" + label.replace(/^.*\$/, "").replace(/\W/g, "_"); out.push(`extern ${t} ${dc.replace(re, id)} __asm__("${label}");`, `${t} ${dc.replace(re, `(&${d.name})`)} = ${id};`); continue; }
      out.push(`extern ${t} ${dc}${label ? ` __asm__("${label}")` : ""};`);
    }
    return out;
  }
  // items: [{ st, define, lines }], any order. Returns the guarded text.
  guard(items) {
    const nl = this.text.includes("\r\n") ? "\r\n" : "\n", M = this.mask, its = items.slice().sort((a, b) => a.st.guardStart - b.st.guardStart), blocks = [];
    for (const it of its) {
      const p = blocks[blocks.length - 1];
      // Neighbours with nothing but blanks and comments between them share one guard.
      if (p && p.define === it.define && !M.slice(p.end, it.st.guardStart).trim() && !this.directives.some((x) => x.at >= p.end && x.at < it.st.guardStart)) { p.end = it.st.end; p.lines.push(...it.lines); }
      else blocks.push({ start: it.st.guardStart, end: it.st.end, define: it.define, lines: [...it.lines] });
    }
    let out = "", at = 0;
    for (const b of blocks) {
      let ls = this.text.lastIndexOf("\n", b.start - 1) + 1, le = this.text.indexOf("\n", b.end); if (le < 0) le = this.text.length;
      const before = M.slice(Math.max(ls, at), b.start).trim(), after = M.slice(b.end, le).trim();
      const s = before || at > ls ? b.start : ls; let e;
      if (after) e = b.end; else { e = le; const rest = this.text.slice(b.end, le), c = rest.lastIndexOf("/*"); if (c >= 0 && rest.indexOf("*/", c) < 0) { const ce = this.text.indexOf("*/", b.end + c); e = this.text.indexOf("\n", ce); if (e < 0) e = this.text.length; } }
      out += this.text.slice(at, s) + (s === ls ? "" : nl) + `#ifdef ${b.define}   ${MARK}${nl}` + b.lines.map((l) => /^\s*$/.exec(this.text.slice(ls, b.start)) ? this.text.slice(ls, b.start) + l.replace(/\r?\n/g, nl) + nl : l + nl).join("") + `#else${nl}` + this.text.slice(s, e).replace(/\r$/, "") + `${nl}#endif   ${MARK}` + (after ? nl : this.text[e - 1] === "\r" ? "\r" : "");
      at = e;
    }
    return out + this.text.slice(at);
  }
}
