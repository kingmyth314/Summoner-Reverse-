// Finds SSE instructions that need a 16-byte aligned address and would not get one: a sure crash when reached.
// Added 2026-12-23 (round 15): C++ compiled by clang clears and sums arrays with movaps, and an array defined in Rust is only as aligned
// as its element type unless it is #[repr(align(16))]. vk_render_done was 8-aligned, and every RustHost=0 Vulkan run crashed at exit.
// Checked: aligned SSE memory operands whose address is known and not 16-aligned: through RIP, or through a register loaded from a
// .refptr.NAME (how C++ reaches a Rust static) or a RIP-relative lea. A register is dropped when written, a volatile one at a call.
// [reg + index*n] is reported as INDEX when the base part is misaligned. usage: node tools/align-check.mjs EXE   (CLANG_DIR set)
import { spawn, execFileSync } from "node:child_process"; import { createInterface } from "node:readline"; import { join } from "node:path";
const exe = process.argv[2], bin = (t) => join(process.env.CLANG_DIR, t);
const sym = new Map(execFileSync(bin("llvm-nm"), [exe], { maxBuffer: 1 << 28, encoding: "utf8" }).split(/\r?\n/).map((l) => l.split(" ")).filter((a) => a.length >= 3).map((a) => [a.slice(2).join(" "), parseInt(a[0], 16)]));
const p = spawn(bin("llvm-objdump"), ["-d", "--no-show-raw-insn", "--x86-asm-syntax=intel", exe]);
const plain = /^(movs|movups|movupd|movdqu|movh|movl|movd|movq|lddqu|cvt|comis|ucomis|push|pop|prefetch)/, vol = ["rax", "rcx", "rdx", "r8", "r9", "r10", "r11"];
const full = (r) => { const m = r.match(/^(?:e|r)?(ax|bx|cx|dx|si|di|bp|sp)$/); if (m) return "r" + m[1]; const k = r.match(/^(r\d+)[dwb]?$/); return k ? k[1] : r; };
let fn = "?", n = 0, bad = 0, idx = 0, via = 0; const regs = new Map();
for await (const l of createInterface({ input: p.stdout })) {
  let m = l.match(/^[0-9a-f]+ <(.+)>:\s*$/); if (m) { fn = m[1]; regs.clear(); continue; }
  m = l.match(/^\s*([0-9a-f]+):\s+(\S+)\s*(.*?)\s*$/); if (!m) continue; const [, at, op, rest] = m;
  if (/xmmword ptr/.test(rest) && !plain.test(op)) {
    n++; let a = null, how = "", index = false; const t = rest.match(/\[rip [+-] 0x[0-9a-f]+\]\s+# 0x([0-9a-f]+)/);
    if (t) a = parseInt(t[1], 16); else { const r = rest.match(/xmmword ptr \[(r\w+)((?: [+-] [\w*]+)*)\]/); const v = r && regs.get(r[1]);
      if (v) { via++; a = v.addr; how = " via " + v.name; for (const q of r[2].matchAll(/ ([+-]) ([\w*]+)/g)) { if (/^(0x[0-9a-f]+|\d+)$/.test(q[2])) a += (q[1] === "-" ? -1 : 1) * Number(q[2]); else index = true; } } }
    if (a !== null && a % 16) { if (index) idx++; else bad++; console.log(`${index ? "INDEX" : "BAD"} ${at} ${op} -> ${a.toString(16)}${how} in ${fn}`); }
  }
  const d = full(rest.split(",")[0].trim()); let e;
  if (op === "mov" && (e = rest.match(/# 0x[0-9a-f]+ <\.refptr\.(.+)>$/)) && sym.has(e[1])) regs.set(d, { addr: sym.get(e[1]), name: e[1] });
  else if (op === "lea" && (e = rest.match(/\[rip [+-] 0x[0-9a-f]+\]\s+# 0x([0-9a-f]+) <(.+)>$/))) regs.set(d, { addr: parseInt(e[1], 16), name: e[2] });
  else if (op === "jmp" || op === "ret") regs.clear();   // what follows is reached by a jump from elsewhere (2026-12-23: a loop body's false alarm)
  else if (op === "call") for (const r of vol) regs.delete(r);
  else if (!/^(cmp|test|push|j\w+|ucomis\w*|comis\w*)$/.test(op)) regs.delete(d);
}
console.log(`${n} aligned memory operands (${via} through a tracked register): ${bad} misaligned, ${idx} with a misaligned base and an index`);
process.exitCode = bad ? 1 : 0;
