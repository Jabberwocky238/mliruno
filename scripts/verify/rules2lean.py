#!/usr/bin/env python3
"""规则导出记录 → Lean 定理（目标精化源），并用 lean 检查。

    MLIRUNO_EXPORT_RULES=rules.jsonl uno-opt in.mlir --instcombine     # 导出，见 mlirpass behaviors/rewrite/export.rs
    python3 scripts/verify/rules2lean.py rules.jsonl -o Rules.lean [--lean <lean 可执行文件>]

每条记录是一次规则触发：改写前后以同一个结果为根的表达式。形状相同的（叶子改名、常量照旧）并成一条定理。

语义（写在生成的 Lean 文件开头，`namespace Sem`）：值是（是不是 poison，位向量）；poison 沿运算传播，`select` 只传被选中的一臂；
溢出标记不成立、移位量越界、除以 0、有符号除溢出都给 poison（后两个在 LLVM 里是未定义行为，当作 poison 只会让"源"更弱，
证出的精化仍然成立）。叶子（块参数、读内存、调用的结果 …）是任意的非 poison 值；没建模的 op 当作未解释的函数：同样的 op、属性、
操作数给同一个变量。指针按 64 位整数。

结论四种：proved（对所有输入成立）、FAILED（片段全部建模了而 lean 没证出来：反例或超时，原文附后）、
unsure（没证出来，但片段里有未建模的 op 或被层数截断的叶子，规则可能用了它们的性质）、skipped（有没建模的类型或属性）。
"""
import argparse
import json
import re
import subprocess
import sys
from collections import OrderedDict

PRELUDE = r'''import Std.Tactic.BVDecide
set_option maxRecDepth 4096
namespace Sem

/-- 值：`p` 为真是 poison -/
structure PV (w : Nat) where
  p : Bool
  v : BitVec w

/-- `t` 精化 `s`：源是 poison 时目标任意，否则目标不是 poison 且相等 -/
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
macro "rule_decide" : tactic => `(tactic| (
  simp only [Refines, leaf, const, poison, Sem.add, Sem.sub, Sem.mul, Sem.shl, Sem.lshr, Sem.ashr, Sem.and, Sem.or, Sem.xor,
    Sem.udiv, Sem.urem, Sem.sdiv, Sem.srem, Sem.icmp, Sem.select, Sem.zext, Sem.sext, Sem.trunc]
  bv_decide (config := { timeout := 60 })))
'''

ICMP = {
    'eq': 'fun a b => a == b', 'ne': 'fun a b => a != b',
    'ult': 'fun a b => a.ult b', 'ule': 'fun a b => a.ule b', 'ugt': 'fun a b => b.ult a', 'uge': 'fun a b => b.ule a',
    'slt': 'fun a b => a.slt b', 'sle': 'fun a b => a.sle b', 'sgt': 'fun a b => b.slt a', 'sge': 'fun a b => b.sle a',
}
# MLIR 里 icmp 谓词也可能打成编号
ICMP_NUM = ['eq', 'ne', 'slt', 'sle', 'sgt', 'sge', 'ult', 'ule', 'ugt', 'uge']
FLAGGED = {'llvm.add': 'add', 'llvm.sub': 'sub', 'llvm.mul': 'mul', 'llvm.shl': 'shl'}
PLAIN = {'llvm.and': 'and', 'llvm.or': 'or', 'llvm.xor': 'xor', 'llvm.lshr': 'lshr', 'llvm.ashr': 'ashr',
         'llvm.udiv': 'udiv', 'llvm.urem': 'urem', 'llvm.sdiv': 'sdiv', 'llvm.srem': 'srem'}
CASTS = {'llvm.zext': 'zext', 'llvm.sext': 'sext', 'llvm.trunc': 'trunc'}


class Skip(Exception):
    pass


def width(ty):
    m = re.fullmatch(r'i(\d+)', ty)
    if m and 1 <= int(m.group(1)) <= 128:
        return int(m.group(1))
    if ty in ('!llvm.ptr', 'ptr'):
        return 64
    raise Skip(f'类型 {ty}')


def flags(props):
    f = props.get('overflowFlags', '')
    return ('true' if 'nsw' in f else 'false', 'true' if 'nuw' in f else 'false')


def no_extra(node, allowed):
    """没建模的属性（exact、disjoint、nneg …）出现就跳过，免得证的不是这条 op"""
    for k, v in node['props'].items():
        if k in allowed:
            continue
        if v in ('false', '<none>', 'none', '0', '') or v.endswith('<none>'):
            continue
        raise Skip(f"{node['op']} 的属性 {k} = {v}")


class Gen:
    """一条记录里两边共用的变量表"""

    def __init__(self):
        self.vars = OrderedDict()   # 键 → (名字, 位宽)
        self.opaque = set()         # 当作未解释函数的 op 名
        self.cut = False            # 有只因层数到了而截断的叶子
        self.phi = False            # 有非入口块的块参数（规则可能用了入边上的事实）

    def var(self, key, w):
        if key not in self.vars:
            self.vars[key] = (f'x{len(self.vars)}', w)
        name, w0 = self.vars[key]
        if w0 != w:
            raise Skip('同一个值两种位宽')
        return name

    def term(self, n):
        w = width(n['ty'])
        if 'v' in n:
            self.cut |= bool(n.get('cut'))
            self.phi |= bool(n.get('phi'))
            return f'(leaf {self.var(("v", n["v"]), w)})', w
        op, props, args = n['op'], n['props'], n['args']
        if op == 'llvm.mlir.undef':
            raise Skip('undef（没建模：目标可以任选它的值）')
        if op == 'llvm.mlir.constant':
            m = re.match(r'\s*(-?\d+|true|false)\b', props.get('value', ''))
            if not m:
                raise Skip(f"常量 {props.get('value')}")
            val = {'true': 1, 'false': 0}.get(m.group(1))
            val = int(m.group(1)) if val is None else val
            return f'(const ({val % (1 << w)}#{w}))', w
        if op in ('llvm.mlir.poison', 'llvm.mlir.undef') and op.endswith('poison'):
            return f'(poison : PV {w})', w
        if op in FLAGGED and len(args) == 2:
            no_extra(n, {'overflowFlags'})
            (a, wa), (b, wb) = self.term(args[0]), self.term(args[1])
            if wa == w and wb == w:
                s, u = flags(props)
                return f'({FLAGGED[op]} {s} {u} {a} {b})', w
        if op in PLAIN and len(args) == 2:
            no_extra(n, set())
            (a, wa), (b, wb) = self.term(args[0]), self.term(args[1])
            if wa == w and wb == w:
                return f'({PLAIN[op]} {a} {b})', w
        if op == 'llvm.icmp' and len(args) == 2 and w == 1:
            p = props.get('predicate', '').strip('"')
            m = re.fullmatch(r'(\d+)( : i64)?', p)
            if m and int(m.group(1)) < len(ICMP_NUM):
                p = ICMP_NUM[int(m.group(1))]
            p = re.sub(r'[^a-z]', '', p.split(':')[0])
            if p not in ICMP:
                raise Skip(f"icmp 谓词 {props.get('predicate')}")
            no_extra(n, {'predicate'})
            (a, wa), (b, wb) = self.term(args[0]), self.term(args[1])
            if wa == wb:
                return f'(icmp ({ICMP[p]}) {a} {b})', 1
        if op == 'llvm.select' and len(args) == 3:
            no_extra(n, set())
            (c, wc), (a, wa), (b, wb) = self.term(args[0]), self.term(args[1]), self.term(args[2])
            if wc == 1 and wa == w and wb == w:
                return f'(select {c} {a} {b})', w
        if op in CASTS and len(args) == 1:
            no_extra(n, set())
            a, wa = self.term(args[0])
            if (wa < w) == (op != 'llvm.trunc') and wa != w:
                return f'({CASTS[op]} {w} {a})', w
        # 没建模：未解释的函数，同样的 op / 属性 / 操作数是同一个变量（操作数里的叶子照样登记，保证两边编号一致）
        key = ('op', op, json.dumps(props, sort_keys=True), tuple(self.term_key(a) for a in args))
        self.opaque.add(op)
        return f'(leaf {self.var(key, w)})', w

    def term_key(self, n):
        if 'v' in n:
            width(n['ty'])
            return ('v', n['v'])
        return ('op', n['op'], json.dumps(n['props'], sort_keys=True), tuple(self.term_key(a) for a in n['args']))


def theorem(rec):
    g = Gen()
    src, ws = g.term(rec['src'])
    tgt, wt = g.term(rec['tgt'])
    if ws != wt:
        raise Skip('两边位宽不同')
    binders = ' '.join(f'({n} : BitVec {w})' for n, w in g.vars.values())
    why = sorted(g.opaque) + (['展开层数到头'] if g.cut else []) + (['块参数（入边上的事实）'] if g.phi else [])
    return binders, src, tgt, '、'.join(why)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('jsonl')
    ap.add_argument('-o', '--out', default='Rules.lean')
    ap.add_argument('--lean', help='lean 可执行文件；给了就检查')
    a = ap.parse_args()

    shapes = OrderedDict()   # (规则, 定理正文) → 次数
    skipped = OrderedDict()
    total = 0
    for line in open(a.jsonl):
        if not line.strip():
            continue
        total += 1
        rec = json.loads(line)
        rule = rec['rule'].split('::')[-1]
        try:
            body = theorem(rec)
        except Skip as e:
            skipped[(rule, str(e))] = skipped.get((rule, str(e)), 0) + 1
            continue
        shapes[(rule, body)] = shapes.get((rule, body), 0) + 1

    out = [PRELUDE]
    starts = []   # (起始行, 名字, 规则, 次数)
    lines = PRELUDE.count('\n') + 1
    for i, ((rule, (binders, src, tgt, why)), cnt) in enumerate(shapes.items()):
        name = f'{re.sub(r"[^A-Za-z0-9_]", "_", rule)}_{i}'
        text = f'\n/-- {rule}，触发 {cnt} 次 -/\ntheorem {name} {binders} :\n    Refines {src}\n      {tgt} := by\n  rule_decide\n'
        starts.append((lines + 1, name, rule, cnt, why))
        out.append(text)
        lines += text.count('\n')
    open(a.out, 'w').write(''.join(out))
    print(f'记录 {total} 条 → 形状 {len(shapes)} 种，跳过 {sum(skipped.values())} 条；写到 {a.out}')
    for (rule, why), cnt in skipped.items():
        print(f'  skipped  {rule}: {why}（{cnt} 次）')
    if not a.lean:
        return 0
    r = subprocess.run([a.lean, a.out], capture_output=True, text=True)
    errs = {}
    cur = None
    for ln in (r.stdout + r.stderr).splitlines():
        m = re.match(r'.*?:(\d+):\d+: (error|warning)', ln)
        if m:
            cur = None
            if m.group(2) == 'error':
                at = int(m.group(1))
                cur = max((s for s in starts if s[0] <= at), default=None)
                if cur:
                    errs.setdefault(cur[1], []).append(ln.split(': ', 1)[-1])
        elif cur:
            errs[cur[1]].append(ln)
    bad = unsure = 0
    for _, name, rule, cnt, why in starts:
        if name not in errs:
            print(f'  proved   {name}（{rule}，{cnt} 次）')
        elif why:
            # 片段里有当作任意值的东西：证不出不等于规则错（规则可能用了这些 op 的性质或片段以外的事实）
            unsure += 1
            print(f'  unsure   {name}（{rule}，{cnt} 次）：片段含 {why}')
        else:
            bad += 1
            print(f'  FAILED   {name}（{rule}，{cnt} 次）')
            for ln in errs[name][:12]:
                print('           ' + ln)
    print(f'lean 退出码 {r.returncode}：证出 {len(starts) - bad - unsure}，失败 {bad}，待定 {unsure}')
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main())
