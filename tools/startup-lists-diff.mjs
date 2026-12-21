// Compare two start-up list files ([Debug] StartupLists, src/decomp/modern/startup_lists.cpp; Rust port round 13, helper_b,
// 2026-12-21; src/rust/notes/startup.md): the command-line parameters, the console commands and the window list at WinMain,
// element by element, in order.
//
//   node tools/startup-lists-diff.mjs A.startup.txt B.startup.txt [--exe-a EXE --exe-b EXE]
// With the exes, a callback (rva:X) is named as tools/exe-objects.mjs names it (a function by its Sum.exe address, else by name).
// Exit code 0 when every list is the same in the same order; else each list's first element that differs, and the elements
// only one file has.
import { readFileSync } from "node:fs";
import { readExe } from "./exe-objects.mjs";

const args = process.argv.slice(2), opt = (n) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : null; };
const files = args.filter((a, i) => !a.startsWith("--") && !["--exe-a", "--exe-b"].includes(args[i - 1]));
const exes = [opt("--exe-a"), opt("--exe-b")].map((e) => (e ? readExe(e) : null));
if (files.length !== 2) { console.error("usage: node tools/startup-lists-diff.mjs A B"); process.exit(2); }
const read = (f, exe) => {
  const lists = new Map();
  for (const line of readFileSync(f, "latin1").split(/\r?\n/)) {
    const m = /^(\w+) (.*)$/.exec(line);
    if (!m) continue;
    if (!lists.has(m[1])) lists.set(m[1], []);
    lists.get(m[1]).push(m[2].replace(/^\d+ /, "").replace(/rva:([0-9a-f]+)/, (all, r) => (exe && exe.nameOf(parseInt(r, 16))) || all));
  }
  return lists;
};
const [A, B] = files.map((f, i) => read(f, exes[i]));
let bad = 0;
for (const name of new Set([...A.keys(), ...B.keys()])) {
  const a = A.get(name) || [], b = B.get(name) || [];
  let i = 0;
  while (i < a.length && i < b.length && a[i] === b[i]) i++;
  if (i === a.length && i === b.length) { console.log(`${name}: ${a.length - 1} elements, the same in the same order`); continue; }
  bad++;
  console.log(`${name}: differs at element ${i}: ${a[i] ?? "(end)"} | ${b[i] ?? "(end)"}`);
  const sa = new Set(a), sb = new Set(b), onlyA = a.filter((x) => !sb.has(x)), onlyB = b.filter((x) => !sa.has(x));
  if (!onlyA.length && !onlyB.length) console.log("  the same elements in another order");
  if (onlyA.length) console.log(`  only in A: ${onlyA.slice(0, 10).join("; ")}`);
  if (onlyB.length) console.log(`  only in B: ${onlyB.slice(0, 10).join("; ")}`);
}
console.log(bad ? "different" : "identical");
process.exit(bad ? 1 : 0);
