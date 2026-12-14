// src/rust/pathfinding/src/boss_ai/gen-mocks.mjs (2026-12-14): writes the difftest's mocks of the per-boss functions:
// node gen-mocks.mjs OUT (OUT = mocks.inc after its two comment lines).
// Generates the difftest's mocks of the per-boss functions (each logs its call; answers from a hash of the case salt,
// the function's id and its arguments) from gen.mjs's spec.
import { readFileSync, writeFileSync } from "node:fs";
const src = readFileSync(new URL("./gen-shims.mjs", import.meta.url), "utf8");
const specText = src.slice(src.indexOf("const spec = {"), src.indexOf("const c = [], r = []"));
const bosses = ["luminar", "tiger", "giant_salamanka", "serpent", "phoenix", "ghost", "tentacle_beast", "titus", "pyrul", "murod_oni", "murod", "evil_urath", "evil_joseph", "machival"];
const spec = new Function("bosses", specText + "; return spec;")(bosses);
const out = [];
let id = 1;
const H = (args) => `hsh(case_salt + ${id}, ${args})`;
for (const [k, ns] of Object.entries(spec)) for (const n of ns) {
  let body;
  switch (k) {
    case "A": body = `void ai_state::${n}() { logf("${n}(%d) ", ci(this)); }`; break;
    case "AB": body = `bool ai_state::${n}() { logf("${n}(%d) ", ci(this)); return ${H("ci(this)")} & 1; }`; break;
    case "V": body = `void ${n}() { logf("${n} "); }`; break;
    case "C": body = `void ${n}(Character *c) { logf("${n}(%d) ", ci(c)); if (c) c->flags ^= 0x100u << (${id} % 20); }`; break;
    case "CC": body = `void ${n}(Character *a, Character *b) { logf("${n}(%d,%d) ", ci(a), ci(b)); }`; break;
    case "B_CI": body = `bool ${n}(Character *c, int i) { logf("${n}(%d,%d) ", ci(c), i); return ${H("ci(c) * 977 + i")} & 1; }`; break;
    case "B_II": body = `bool ${n}(int a, int b) { logf("${n}(%d,%d) ", a, b); return ${H("a * 977 + b")} & 1; }`; break;
    case "I_CC": body = `int ${n}(Character *a, Character *b) { logf("${n}(%d,%d) ", ci(a), ci(b)); return (int)(${H("ci(a) * 31 + ci(b)")} % 3); }`; break;
    case "B_CC": body = `bool ${n}(Character *a, Character *b) { logf("${n}(%d,%d) ", ci(a), ci(b)); return ${H("ci(a) * 31 + ci(b)")} & 1; }`; break;
    case "B0": body = `bool ${n}() { logf("${n} "); return ${H("0")} & 1; }`; break;
    case "B_C": body = `bool ${n}(Character *c) { logf("${n}(%d) ", ci(c)); return ${H("ci(c)")} & 1; }`; break;
    case "B_I": body = `bool ${n}(int i) { logf("${n}(%d) ", i); return ${H("i")} & 1; }`; break;
    case "C_A": body = `void ${n}(Character *c, int *a) { logf("${n}(%d,%d) ", ci(c), a ? a[0] : -9); if (a) { a[1] = ${id}; ((float *)a)[3] += 1.0f; } }`; break;
    case "I0": body = `int ${n}() { logf("${n} "); return (int)(${H("0")} % 9); }`; break;
    case "I_C": body = n === "serpent_part_index"
      ? `int ${n}(Character *c) { logf("${n}(%d) ", ci(c)); return (int)(${H("ci(c) + 5")} % 3); }`
      : `int ${n}(Character *c) { logf("${n}(%d) ", ci(c)); return (int)(${H("ci(c)")} % 8); }`; break;
    case "F_C": body = `float ${n}(Character *c) { logf("${n}(%d) ", ci(c)); return (float)(${H("ci(c)")} % 1000) / 37.0f; }`; break;
    case "B_CF": body = `bool ${n}(Character *c, float *f) { logf("${n}(%d) ", ci(c)); *f = (float)(${H("ci(c)")} % 100) / 7.0f; return ${H("ci(c) + 1")} & 1; }`; break;
    case "T": body = `void ${n}(boss_target *t) { logf("${n}(%d) ", ci(t->character)); t->flags |= 1u << (${id} % 20); }`; break;
    case "C_T": body = `void ${n}(Character *b, boss_target *t) { logf("${n}(%d,%d) ", ci(b), ci(t->character)); t->flags |= 1u << (${id} % 20); }`; break;
  }
  if (!body) throw new Error(`no mock for kind ${k}`);
  out.push(body);
  id++;
}
writeFileSync(process.argv[2], out.join("\n") + "\n");
console.log(out.length, "mocks");
