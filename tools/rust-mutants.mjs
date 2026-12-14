// Negative controls per function for the Rust port's out-of-game differential tests (2026-12-13, the round-1 coverage
// work; src/rust/notes/coverage.md). For each function in the table, the module's C++ unit is copied into
// build/rust-mutants/<module>/ with one deliberate one-line change in that function (never in the source tree), the
// module's difftest is run on the copy (its --cpp-unit option), and the function's row in the difftest's report must
// show differences. A function whose mutant is caught is covered by the difftest in the sense of the coverage ledger's
// class (b).
//
//   node tools/rust-mutants.mjs matrix|combat [--only NAME] [--cases N (20000)] [--seed S (1)]
//
// ghost_rider has its own table: node tools/rust-ghost_rider-difftest.mjs --mutate all. Needs what the difftests need
// (CLANG_DIR, rustc / cargo). Exit code 0 only if every mutant was caught.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const module = args[0];

// [function as defined in the unit, the difftest's row label, text in its body, replacement]. The replacement goes on
// the first match after the function's definition line.
const TABLES = {
  matrix: {
    unit: "src/decomp/vsdk/matrix.cpp", tool: "tools/rust-matrix-difftest.mjs",
    row: (label) => new RegExp(`^${label.replace(/[*]/g, "\\*")}\\s+(\\d+) cases.*?\\s(\\d+) differences`, "m"),
    mutants: [
      ["matrix::multiply_by_transpose", "multiply_by_transpose", "rvec.x * m.rvec.x + uvec.x * m.uvec.x", "rvec.x * m.rvec.x - uvec.x * m.uvec.x"],
      ["matrix::rows_match", "rows_match", "> MATRIX_ROW_EPSILON)", "> MATRIX_ROW_EPSILON * 2.0f)"],
      ["matrix::set_from_sincos", "set_from_sincos", "fvec.y = -sp;", "fvec.y = sp;"],
      ["matrix::get_axis_angle", "get_axis_angle", "axis->z = rvec.y - uvec.x;", "axis->z = rvec.y + uvec.x;"],
      ["matrix::has_zero_axis", "has_zero_axis", "if (fvec.z == 0.0f && rvec.z == 0.0f && uvec.z == 0.0f)", "if (fvec.z == 0.0f && rvec.z == 0.0f)"],
      ["matrix::is_valid", "is_valid", "fvec.is_valid() && uvec.is_valid() && rvec.is_valid()", "fvec.is_valid() && uvec.is_valid()"],
      ["matrix::determinant", "determinant", "return a + b + c - d - e - f;", "return a + b + c - d - e + f;"],
      ["matrix::orthogonalized_from_fvec", "orthogonalized_from_fvec", "m.uvec = m.fvec.cross(m.rvec);", "m.uvec = m.rvec.cross(m.fvec);"],
      ["matrix::orthogonalized", "orthogonalized", "m.rvec = m.uvec.cross(m.fvec);", "m.rvec = m.fvec.cross(m.uvec);"],
      ["matrix::transpose", "transpose", "u.x = rvec.y;", "u.x = rvec.z;"],
      ["matrix::inverse", "inverse", "m.invert();", "m.transpose_in_place();"],
      ["matrix::orthogonalize_b", "orthogonalize_b", "rvec = uvec.cross(fvec);", "rvec = fvec.cross(uvec);"],
      ["matrix::transpose_in_place", "transpose_in_place", "t = fvec.y; fvec.y = uvec.z; uvec.z = t;", "t = fvec.y; fvec.y = uvec.z;"],
      ["matrix::set_random", "set_random", "v.random_direction();", "v.random_direction(); v.x = -v.x;"],
      ["matrix::invert", "invert", "rvec.x = t.rvec.x / det;", "rvec.x = t.rvec.x * det;"],
      ["matrix::set_from_unit_forward", "set_from_unit_forward", "rvec.z = -fvec.x;", "rvec.z = fvec.x;"],
      ["matrix::set_from_forward_right", "set_from_forward_right", "rvec = uvec.cross(fvec);", "rvec = fvec.cross(uvec);"],
      ["matrix::rotate_between", "rotate_between", "t = t.multiply_by_transpose(a);", "t = t.multiply_by_transpose(b);"],
      ["matrix43::equals", "m43 equals", "if (df > MATRIX_ROW_EPSILON)", "if (df > MATRIX_ROW_EPSILON * 2.0f)"],
      ["matrix43::inverse", "m43 inverse", "r.m[i][j] = m[j][i];", "r.m[i][j] = m[i][j];"],
      ["matrix43::make_identity", "m43 make_identity", "vector3(0.0f, 0.0f, 1.0f)));", "vector3(0.0f, 0.0f, -1.0f)));"],
      ["matrix43::transpose_in_place", "m43 transpose_in_place", "m[3][1] = t;", "m[3][1] = -t;"],
      ["matrix43_interpolate", "matrix43_interpolate", "r.m[3][2] = (1.0f - t) * from.m[3][2] + t * to.m[3][2];", "r.m[3][2] = (1.0f - t) * from.m[3][2] + t * to.m[3][1];"],
      ["matrix43_interpolate_quat", "matrix43_interpolate_quat", "r.m[3][2] = az + bz;", "r.m[3][2] = az - bz;"],
      ["matrix43_set_interpolated", "matrix43_set_interpolated", "out->m[3][2] = (1.0f - t) * pa.z + t * pb.z;", "out->m[3][2] = (1.0f - t) * pa.z + t * pb.y;"],
    ],
  },
  combat: {
    unit: "src/decomp/game/combat.cpp", tool: "tools/rust-combat-difftest.mjs",
    row: (label) => new RegExp(`^\\s+${label}\\s+(\\d+) calls\\s+(\\d+) differences`, "m"),
    mutants: [
      ["living_combat::send_net", "send_net", "variant = 0x20;", "variant = 0x21;"],
      ["living_combat::update_special", "update_special", "backstab_full = true;", "backstab_full = false;"],
      ["living_combat::apply_net_exchange", "apply_net_exchange", "hits = 1;", "hits = 2;"],
    ],
  },
};

const table = TABLES[module];
if (!table) { console.error(`usage: node tools/rust-mutants.mjs ${Object.keys(TABLES).join("|")} [--only NAME] [--cases N] [--seed S]`); process.exit(2); }
const only = opt("--only");
const list = table.mutants.filter((m) => !only || m[0] === only || m[1] === only);
if (!list.length) { console.error(`no mutant ${only}`); process.exit(2); }

function mutate(text, fn, from, to) {
  const t = text.replace(/\r\n/g, "\n");
  const esc = fn.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:&]*?(?<![\\w:])${esc}\\(`, "m").exec(t);
  if (!def) throw new Error(`${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`${fn}: "${from}" not found after the definition`);
  const end = t.indexOf("\n}\n", def.index);
  if (end >= 0 && at > end) throw new Error(`${fn}: "${from}" is past the end of the function`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const out = join(repo, "build", "rust-mutants", module);
mkdirSync(out, { recursive: true });
const text = readFileSync(join(repo, table.unit), "utf8");
let missed = 0;
for (const [fn, label, from, to] of list) {
  const file = join(out, table.unit.replace(/^.*\//, ""));
  writeFileSync(file, mutate(text, fn, from, to));
  const r = spawnSync(process.execPath, [join(repo, table.tool), "--cpp-unit", file, "--cases", opt("--cases", "20000"), "--seed", opt("--seed", "1")],
    { encoding: "latin1", cwd: repo });
  const row = table.row(label).exec(r.stdout || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${fn}: ${row ? `${row[2]} differences in ${row[1]} cases of it` : `no row (exit ${r.status}) ${(r.stderr || "").slice(0, 300)}`} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
