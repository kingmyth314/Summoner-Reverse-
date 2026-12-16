// harness_rust.h's HARNESS_FIELDS list -> harness/fields_list.rs (names and indices). Run from the repository root:
// node src/rust/pathfinding/src/harness/genfields.mjs src/decomp/include/engine/rust/harness_rust.h src/rust/pathfinding/src/harness/fields_list.rs
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
const [hdr, out] = process.argv.slice(2);
const t = readFileSync(hdr, "utf8");
const body = t.slice(t.indexOf("#define HARNESS_FIELDS"), t.indexOf("// clang-format on"));
const names = [...body.matchAll(/\b([FGSK])\((\w+),/g)].filter((m) => m[2] !== "NAME" && m.index > 30).map((m) => m[2]);
let s = "//! The field list of the harness (generated from src/decomp/include/engine/rust/harness_rust.h's HARNESS_FIELDS,\n" +
  "//! same names, same order): one index per descriptor of the C++ table rs_harness_fields[]. Checked against the\n" +
  "//! table's names at start (fields::check).\n#![allow(dead_code)]\n\n";
names.forEach((n, i) => (s += `pub const ${n}: usize = ${i};\n`));
s += `\npub const COUNT: usize = ${names.length};\npub static NAMES: [&str; COUNT] = [\n`;
for (let i = 0; i < names.length; i += 6) s += "    " + names.slice(i, i + 6).map((n) => `"${n}"`).join(", ") + ",\n";
s += "];\n";
mkdirSync(out.replace(/[\\/][^\\/]+$/, ""), { recursive: true });
writeFileSync(out, s);
console.log(names.length, "fields");
