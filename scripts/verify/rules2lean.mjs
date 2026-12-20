#!/usr/bin/env node
// 规则导出记录 → Lean 定理（目标精化源），并用 lean 检查。
//
//     MLIRUNO_EXPORT_RULES=rules.jsonl uno-opt in.mlir --instcombine     # 导出，见 mlirpass behaviors/rewrite/export.rs
//     node scripts/verify/rules2lean.mjs rules.jsonl -o Rules.lean [--lean <lean 可执行文件>]
//
// 每条记录是一次规则触发：改写前后以同一个结果为根的表达式。形状相同的（叶子改名、常量照旧）并成一条定理。
//
// 语义（写在生成的 Lean 文件开头，`namespace Sem`）：值是（是不是 poison，位向量）；poison 沿运算传播，`select` 只传被选中的一臂；
// 溢出标记不成立、移位量越界、除以 0、有符号除溢出都给 poison（后两个在 LLVM 里是未定义行为，当作 poison 只会让"源"更弱，
// 证出的精化仍然成立）。叶子（块参数、读内存、调用的结果 …）是任意的非 poison 值；没建模的 op 当作未解释的函数：同样的 op、属性、
// 操作数给同一个变量。指针按 64 位整数。
//
// 结论四种：proved（对所有输入成立）、FAILED（片段全部建模了而 lean 没证出来：反例或超时，原文附后）、
// unsure（没证出来，但片段里有未建模的 op 或被层数截断的叶子，规则可能用了它们的性质）、skipped（有没建模的类型或属性）。

import { readFileSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';

const PRELUDE = `import Std.Tactic.BVDecide
set_option maxRecDepth 4096
namespace Sem

/-- 值：\`p\` 为真是 poison -/
structure PV (w : Nat) where
  p : Bool
  v : BitVec w

/-- \`t\` 精化 \`s\`：源是 poison 时目标任意，否则目标不是 poison 且相等 -/
def Refines {w : Nat} (s t : PV w) : Prop := s.p = true ∨ (t.p = false ∧ s.v = t.v)

def leaf {w} (x : BitVec w) : PV w := ⟨false, x⟩
def const {w} (x : BitVec w) : PV w := ⟨false, x⟩
def poison {w} : PV w := ⟨true, 0⟩

def add {w} (nsw nuw : Bool) (a b : PV w) : PV w :=
  ⟨a.p || b.p || (nsw && BitVec.saddOverflow a.v b.v) || (nuw && BitVec.uaddOverflow a.v b.v), a.v + b.v⟩
def sub {w} (nsw nuw : Bool) (a b : PV w) : PV w :=
  ⟨a.p || b.p || (nsw && BitVec.ssubOverflow a.v b.v) || (nuw && BitVec.usubOverflow a.v b.v), a.v - b.v⟩
def mul {w} (nsw nuw : Bool) (a b : PV w) : PV w :=
  ⟨a.p || b.p || (nsw && BitVec.smulOverflow a.v b.v) || (nuw && BitVec.umulOverflow a.v b.v), a.v * b.v⟩
def shl {w} (nsw nuw : Bool) (a b : PV w) : PV w :=
  ⟨a.p || b.p || decide (BitVec.ofNat w w ≤ b.v ∧ w < 2 ^ w) || (nuw && ((a.v <<< b.v) >>> b.v != a.v))
      || (nsw && ((a.v <<< b.v).sshiftRight' b.v != a.v)), a.v <<< b.v⟩
def lshr {w} (a b : PV w) : PV w := ⟨a.p || b.p || decide (BitVec.ofNat w w ≤ b.v ∧ w < 2 ^ w), a.v >>> b.v⟩
def ashr {w} (a b : PV w) : PV w := ⟨a.p || b.p || decide (BitVec.ofNat w w ≤ b.v ∧ w < 2 ^ w), a.v.sshiftRight' b.v⟩
def and {w} (a b : PV w) : PV w := ⟨a.p || b.p, a.v &&& b.v⟩
def or {w} (a b : PV w) : PV w := ⟨a.p || b.p, a.v ||| b.v⟩
def xor {w} (a b : PV w) : PV w := ⟨a.p || b.p, a.v ^^^ b.v⟩
def udiv {w} (a b : PV w) : PV w := ⟨a.p || b.p || b.v == 0, a.v / b.v⟩
def urem {w} (a b : PV w) : PV w := ⟨a.p || b.p || b.v == 0, a.v % b.v⟩
def sdiv {w} (a b : PV w) : PV w := ⟨a.p || b.p || b.v == 0 || (a.v == BitVec.intMin w && b.v == -1), a.v.sdiv b.v⟩
def srem {w} (a b : PV w) : PV w := ⟨a.p || b.p || b.v == 0 || (a.v == BitVec.intMin w && b.v == -1), a.v.srem b.v⟩
def icmp {w} (f : BitVec w → BitVec w → Bool) (a b : PV w) : PV 1 := ⟨a.p || b.p, BitVec.ofBool (f a.v b.v)⟩
def select {w} (c : PV 1) (a b : PV w) : PV w :=
  ⟨c.p || (bif c.v == 1#1 then a.p else b.p), bif c.v == 1#1 then a.v else b.v⟩
def zext {w} (n : Nat) (a : PV w) : PV n := ⟨a.p, a.v.zeroExtend n⟩
def sext {w} (n : Nat) (a : PV w) : PV n := ⟨a.p, a.v.signExtend n⟩
def trunc {w} (n : Nat) (a : PV w) : PV n := ⟨a.p, a.v.truncate n⟩

end Sem
open Sem

/-- 展开语义后交给位向量判定过程 -/
macro "rule_decide" : tactic => \`(tactic| (
  simp only [Refines, leaf, const, poison, Sem.add, Sem.sub, Sem.mul, Sem.shl, Sem.lshr, Sem.ashr, Sem.and, Sem.or, Sem.xor,
    Sem.udiv, Sem.urem, Sem.sdiv, Sem.srem, Sem.icmp, Sem.select, Sem.zext, Sem.sext, Sem.trunc]
  bv_decide (config := { timeout := 60 })))
`;

const ICMP = {
  eq: 'fun a b => a == b', ne: 'fun a b => a != b',
  ult: 'fun a b => a.ult b', ule: 'fun a b => a.ule b', ugt: 'fun a b => b.ult a', uge: 'fun a b => b.ule a',
  slt: 'fun a b => a.slt b', sle: 'fun a b => a.sle b', sgt: 'fun a b => b.slt a', sge: 'fun a b => b.sle a',
};
// MLIR 里 icmp 谓词也可能打成编号
const ICMP_NUM = ['eq', 'ne', 'slt', 'sle', 'sgt', 'sge', 'ult', 'ule', 'ugt', 'uge'];
const FLAGGED = { 'llvm.add': 'add', 'llvm.sub': 'sub', 'llvm.mul': 'mul', 'llvm.shl': 'shl' };
const PLAIN = {
  'llvm.and': 'and', 'llvm.or': 'or', 'llvm.xor': 'xor', 'llvm.lshr': 'lshr', 'llvm.ashr': 'ashr',
  'llvm.udiv': 'udiv', 'llvm.urem': 'urem', 'llvm.sdiv': 'sdiv', 'llvm.srem': 'srem',
};
const CASTS = { 'llvm.zext': 'zext', 'llvm.sext': 'sext', 'llvm.trunc': 'trunc' };
const has = (o, k) => Object.prototype.hasOwnProperty.call(o, k);

class Skip extends Error {}

/** 键排好序的 JSON（只用来判同一组属性） */
function sortedJson(v) {
  if (Array.isArray(v)) return `[${v.map(sortedJson).join(',')}]`;
  if (v && typeof v === 'object') return `{${Object.keys(v).sort().map((k) => `${JSON.stringify(k)}:${sortedJson(v[k])}`).join(',')}}`;
  return JSON.stringify(v);
}

function width(ty) {
  const m = /^i(\d+)$/.exec(ty);
  if (m && Number(m[1]) >= 1 && Number(m[1]) <= 128) return Number(m[1]);
  if (ty === '!llvm.ptr' || ty === 'ptr') return 64;
  throw new Skip(`类型 ${ty}`);
}

function flags(props) {
  const f = props.overflowFlags ?? '';
  return [f.includes('nsw') ? 'true' : 'false', f.includes('nuw') ? 'true' : 'false'];
}

/** 没建模的属性（exact、disjoint、nneg …）出现就跳过，免得证的不是这条 op */
function noExtra(node, allowed) {
  for (const [k, v] of Object.entries(node.props)) {
    if (allowed.has(k)) continue;
    if (['false', '<none>', 'none', '0', ''].includes(v) || v.endsWith('<none>')) continue;
    throw new Skip(`${node.op} 的属性 ${k} = ${v}`);
  }
}

/** 一条记录里两边共用的变量表 */
class Gen {
  constructor() {
    this.vars = new Map(); // 键 → [名字, 位宽]
    this.opaque = new Set(); // 当作未解释函数的 op 名
    this.cut = false; // 有只因层数到了而截断的叶子
    this.phi = false; // 有非入口块的块参数（规则可能用了入边上的事实）
  }

  var(key, w) {
    const k = JSON.stringify(key);
    if (!this.vars.has(k)) this.vars.set(k, [`x${this.vars.size}`, w]);
    const [name, w0] = this.vars.get(k);
    if (w0 !== w) throw new Skip('同一个值两种位宽');
    return name;
  }

  term(n) {
    const w = width(n.ty);
    if (has(n, 'v')) {
      this.cut ||= Boolean(n.cut);
      this.phi ||= Boolean(n.phi);
      return [`(leaf ${this.var(['v', n.v], w)})`, w];
    }
    const { op, props, args } = n;
    if (op === 'llvm.mlir.undef') throw new Skip('undef（没建模：目标可以任选它的值）');
    if (op === 'llvm.mlir.constant') {
      const m = /^\s*(-?\d+|true|false)\b/.exec(props.value ?? '');
      if (!m) throw new Skip(`常量 ${props.value}`);
      const val = m[1] === 'true' ? 1n : m[1] === 'false' ? 0n : BigInt(m[1]);
      const mod = 1n << BigInt(w);
      return [`(const (${((val % mod) + mod) % mod}#${w}))`, w];
    }
    if (op === 'llvm.mlir.poison') return [`(poison : PV ${w})`, w];
    if (has(FLAGGED, op) && args.length === 2) {
      noExtra(n, new Set(['overflowFlags']));
      const [a, wa] = this.term(args[0]);
      const [b, wb] = this.term(args[1]);
      if (wa === w && wb === w) {
        const [s, u] = flags(props);
        return [`(${FLAGGED[op]} ${s} ${u} ${a} ${b})`, w];
      }
    }
    if (has(PLAIN, op) && args.length === 2) {
      noExtra(n, new Set());
      const [a, wa] = this.term(args[0]);
      const [b, wb] = this.term(args[1]);
      if (wa === w && wb === w) return [`(${PLAIN[op]} ${a} ${b})`, w];
    }
    if (op === 'llvm.icmp' && args.length === 2 && w === 1) {
      let p = (props.predicate ?? '').replace(/^"+|"+$/g, '');
      const m = /^(\d+)( : i64)?$/.exec(p);
      if (m && Number(m[1]) < ICMP_NUM.length) p = ICMP_NUM[Number(m[1])];
      p = p.split(':')[0].replace(/[^a-z]/g, '');
      if (!has(ICMP, p)) throw new Skip(`icmp 谓词 ${props.predicate}`);
      noExtra(n, new Set(['predicate']));
      const [a, wa] = this.term(args[0]);
      const [b, wb] = this.term(args[1]);
      if (wa === wb) return [`(icmp (${ICMP[p]}) ${a} ${b})`, 1];
    }
    if (op === 'llvm.select' && args.length === 3) {
      noExtra(n, new Set());
      const [c, wc] = this.term(args[0]);
      const [a, wa] = this.term(args[1]);
      const [b, wb] = this.term(args[2]);
      if (wc === 1 && wa === w && wb === w) return [`(select ${c} ${a} ${b})`, w];
    }
    if (has(CASTS, op) && args.length === 1) {
      noExtra(n, new Set());
      const [a, wa] = this.term(args[0]);
      if ((wa < w) === (op !== 'llvm.trunc') && wa !== w) return [`(${CASTS[op]} ${w} ${a})`, w];
    }
    // 没建模：未解释的函数，同样的 op / 属性 / 操作数是同一个变量（操作数里的叶子照样登记，保证两边编号一致）
    const key = ['op', op, sortedJson(props), args.map((a) => this.termKey(a))];
    this.opaque.add(op);
    return [`(leaf ${this.var(key, w)})`, w];
  }

  termKey(n) {
    if (has(n, 'v')) {
      width(n.ty);
      return ['v', n.v];
    }
    return ['op', n.op, sortedJson(n.props), n.args.map((a) => this.termKey(a))];
  }
}

function theorem(rec) {
  const g = new Gen();
  const [src, ws] = g.term(rec.src);
  const [tgt, wt] = g.term(rec.tgt);
  if (ws !== wt) throw new Skip('两边位宽不同');
  const binders = [...g.vars.values()].map(([n, w]) => `(${n} : BitVec ${w})`).join(' ');
  const why = [...g.opaque].sort().concat(g.cut ? ['展开层数到头'] : [], g.phi ? ['块参数（入边上的事实）'] : []);
  return [binders, src, tgt, why.join('、')];
}

function parseArgs(argv) {
  const a = { jsonl: null, out: 'Rules.lean', lean: null };
  for (let i = 0; i < argv.length; i++) {
    const s = argv[i];
    const eq = s.indexOf('=');
    const [flag, inline] = s.startsWith('--') && eq > 0 ? [s.slice(0, eq), s.slice(eq + 1)] : [s, null];
    const value = () => inline ?? argv[++i];
    if (flag === '-o' || flag === '--out') a.out = value();
    else if (flag === '--lean') a.lean = value();
    else if (flag === '-h' || flag === '--help') {
      console.log('用法：node scripts/verify/rules2lean.mjs <rules.jsonl> [-o Rules.lean] [--lean <lean 可执行文件>]');
      process.exit(0);
    } else if (a.jsonl === null) a.jsonl = s;
    else throw new Error(`多余的参数 ${s}`);
  }
  if (a.jsonl === null || a.out === undefined || a.lean === undefined) {
    console.error('用法：node scripts/verify/rules2lean.mjs <rules.jsonl> [-o Rules.lean] [--lean <lean 可执行文件>]');
    process.exit(2);
  }
  return a;
}

function main() {
  const a = parseArgs(process.argv.slice(2));
  const shapes = new Map(); // JSON([规则, 定理正文]) → { rule, body, cnt }
  const skipped = new Map(); // JSON([规则, 原因]) → { rule, why, cnt }
  let total = 0;
  for (const line of readFileSync(a.jsonl, 'utf8').split('\n')) {
    if (!line.trim()) continue;
    total += 1;
    const rec = JSON.parse(line);
    const rule = rec.rule.split('::').pop();
    let body;
    try {
      body = theorem(rec);
    } catch (e) {
      if (!(e instanceof Skip)) throw e;
      const k = JSON.stringify([rule, e.message]);
      if (!skipped.has(k)) skipped.set(k, { rule, why: e.message, cnt: 0 });
      skipped.get(k).cnt += 1;
      continue;
    }
    const k = JSON.stringify([rule, body]);
    if (!shapes.has(k)) shapes.set(k, { rule, body, cnt: 0 });
    shapes.get(k).cnt += 1;
  }

  const out = [PRELUDE];
  const starts = []; // { at: 起始行, name, rule, cnt, why }
  let lines = PRELUDE.split('\n').length;
  [...shapes.values()].forEach(({ rule, body: [binders, src, tgt, why], cnt }, i) => {
    const name = `${rule.replace(/[^A-Za-z0-9_]/g, '_')}_${i}`;
    const text = `\n/-- ${rule}，触发 ${cnt} 次 -/\ntheorem ${name} ${binders} :\n    Refines ${src}\n      ${tgt} := by\n  rule_decide\n`;
    starts.push({ at: lines + 1, name, rule, cnt, why });
    out.push(text);
    lines += text.split('\n').length - 1;
  });
  writeFileSync(a.out, out.join(''));
  const nSkipped = [...skipped.values()].reduce((s, x) => s + x.cnt, 0);
  console.log(`记录 ${total} 条 → 形状 ${shapes.size} 种，跳过 ${nSkipped} 条；写到 ${a.out}`);
  for (const { rule, why, cnt } of skipped.values()) console.log(`  skipped  ${rule}: ${why}（${cnt} 次）`);
  if (!a.lean) return 0;

  const r = spawnSync(a.lean, [a.out], { encoding: 'utf8', maxBuffer: 1 << 30 });
  if (r.error) throw r.error;
  const errs = new Map();
  let cur = null;
  const outLines = (r.stdout + r.stderr).split(/\r?\n/);
  if (outLines.at(-1) === "") outLines.pop();
  for (const ln of outLines) {
    const m = /^.*?:(\d+):\d+: (error|warning)/.exec(ln);
    if (m) {
      cur = null;
      if (m[2] === 'error') {
        const at = Number(m[1]);
        // 起始行不超过报错行的最后一条定理
        cur = starts.filter((s) => s.at <= at).pop() ?? null;
        if (cur) {
          const i = ln.indexOf(': ');
          if (!errs.has(cur.name)) errs.set(cur.name, []);
          errs.get(cur.name).push(i < 0 ? ln : ln.slice(i + 2));
        }
      }
    } else if (cur) {
      errs.get(cur.name).push(ln);
    }
  }
  let bad = 0;
  let unsure = 0;
  for (const { name, rule, cnt, why } of starts) {
    if (!errs.has(name)) {
      console.log(`  proved   ${name}（${rule}，${cnt} 次）`);
    } else if (why) {
      // 片段里有当作任意值的东西：证不出不等于规则错（规则可能用了这些 op 的性质或片段以外的事实）
      unsure += 1;
      console.log(`  unsure   ${name}（${rule}，${cnt} 次）：片段含 ${why}`);
    } else {
      bad += 1;
      console.log(`  FAILED   ${name}（${rule}，${cnt} 次）`);
      for (const ln of errs.get(name).slice(0, 12)) console.log(`           ${ln}`);
    }
  }
  console.log(`lean 退出码 ${r.status}：证出 ${starts.length - bad - unsure}，失败 ${bad}，待定 ${unsure}`);
  return bad ? 1 : 0;
}

process.exitCode = main();
