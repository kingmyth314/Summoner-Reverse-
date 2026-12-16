// The planted faults of the harness check (src/rust/notes/harness.md, "Mutants"), for a scratch build only, never
// committed applied. In src/rust/pathfinding/src: `node harness/mutants.mjs apply`, link-build --rust, run with
// [Debug] RustHarnessMutant=N (1-10) in the scenario's #ini lines, then `node harness/mutants.mjs revert`.
import { readFileSync, writeFileSync } from "node:fs";
const mode = process.argv[2];
if (mode !== "apply" && mode !== "revert") { console.log("usage: node harness/mutants.mjs apply|revert"); process.exit(2); }
const rep = (f, pairs) => {
  if (mode === "revert") pairs = pairs.map(([a, b]) => [b, a]);
  let t = readFileSync(f, "utf8");
  for (const [a, b] of pairs) {
    const n = t.split(a).length - 1;
    if (n !== 1) { console.log(`${f}: ${n} matches for ${a.slice(0, 70)}`); process.exit(1); }
    t = t.replace(a, b);
  }
  writeFileSync(f, t);
};
rep("harness/trace.rs", [
  ["            self.h ^= self.h >> 29;", "            self.h ^= self.h >> if super::mutant(1) { 28 } else { 29 };"],
  ["    h.u(ru(o, CH_OBJ_FLAGS));\n}", "    if !super::mutant(2) {\n        h.u(ru(o, CH_OBJ_FLAGS));\n    }\n}"],
  ["            dst[k] = if c == b' ' { b'_' } else { c };", "            dst[k] = if c == b' ' && !super::mutant(3) { b'_' } else { c };"],
  ["        let s = (w(0.3f32) / w(sqrtf(len))) as f32;", "        let s = (w(if super::mutant(4) { 3.0f32 } else { 0.3f32 }) / w(sqrtf(len))) as f32;"],
  ["                dput!(self, \"-,\");", "                if super::mutant(6) {\n                    dput!(self, \"x,\");\n                } else {\n                    dput!(self, \"-,\");\n                }"],
  ["            lh.u(ru(lobj_at(k as usize), LO_FLAGS));", "            lh.u(ru(lobj_at(k as usize), LO_FLAGS) ^ super::mutant(8) as u32);"],
  ["cs!(\" %.9g\"), *v.add(i) as f64);", "if super::mutant(10) { cs!(\" %.8g\") } else { cs!(\" %.9g\") }, *v.add(i) as f64);"],
  ["        SV_I => {\n            for k in 0..(var.size / 4) as usize {\n                let x = ld_i(b.add(4 * k));\n                if k != 0 {",
   "        SV_I => {\n            for k in 0..(var.size / 4) as usize {\n                let x = ld_i(b.add(4 * k));\n                if k != 0 && super::mutant(5) {\n                    dput!(d, \";%d\", x);\n                } else if k != 0 {"],
]);
rep("harness/agent.rs", [
  ["        if argc >= ai + 2 {\n            emit!(l, \"move %s %s\", a(ai), a(ai + 1));\n            emit!(l, \"waitframes 4\");",
   "        if argc >= ai + 2 {\n            emit!(l, \"move %s %s\", a(ai), a(ai + 1));\n            emit!(l, \"waitframes %d\", if super::mutant(7) { 3 } else { 4 });"],
  ["rf(o, CH_HP) as f64, ru(o, CH_FLAGS));", "rf(o, CH_HP) as f64 + super::mutant(9) as i32 as f64, ru(o, CH_FLAGS));"],
]);
const ON = "#[cfg(not(test))]\nstatic mut ON: bool = false;";
const BLOCK = `
/// [Debug] RustHarnessMutant=N (0 off): a planted fault in one function, for the check's acceptance (notes, "Mutants"):
/// 1 fnv blob, 2 hash_character, 3 dump_name, 4 trigger_status, 5 sv_format, 6 dline ti, 7 frame_expand,
/// 8 hash of the level objects' flags (V line), 9 the party command's line, 10 dump_floats.
static mut MUTANT: i32 = 0;
#[inline(always)]
pub fn mutant(n: i32) -> bool {
    unsafe { MUTANT == n }
}
#[cfg(not(test))]
unsafe fn read_mutant() {
    MUTANT = sys::harness_ini_int(sys::cs!("Debug"), sys::cs!("RustHarnessMutant"), 0);
    if MUTANT != 0 {
        hlog!("rust harness: mutant %d (a planted fault, for the check only)", MUTANT);
    }
}
`;
rep("harness.rs", [
  [ON, ON + "\n" + BLOCK],
  ["    }\n    agent::init();", "    }\n    read_mutant();\n    agent::init();"],
  ["    }\n    ON = trace::init(dual != 0);", "    }\n    read_mutant();\n    ON = trace::init(dual != 0);"],
]);
console.log(mode + ": ok");
