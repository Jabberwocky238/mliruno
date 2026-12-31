//! `instcombine` 里 llvm 方言分支的化简（LLVM SimplifyCFG 的常用部分；做法同 cf 方言的规范化规则，见
//! `behaviors/rewrite/cf.rs`，上游的 llvm 方言没有这些规则）：
//! - `llvm.br`：后继只有这一条入边时并进来；越过只有一个 `llvm.br` 的后继（空转块）；各前驱传来同一个值的块参数换成那个值。
//! - `llvm.cond_br`：条件为常量、两个后继相同（操作数不同时用 `llvm.select` 选）→ `llvm.br`；越过空转后继；
//!   一个后继只有 `llvm.unreachable` → 跳到另一个；两臂（菱形）或一臂（三角形）只有几条纯运算、跳到同一块时把它们提上来，
//!   不同的参数用 `llvm.select` 选（同 LLVM `FoldTwoEntryPHINode` / `SpeculativelyExecuteBB`，每臂至多 [`SPECULATE_BUDGET`] 条）。
//! - `llvm.switch`：只有默认分支、值为常量 → `llvm.br`；越过空转后继；去掉与默认分支去向、操作数都相同的分支；
//!   默认分支只有 `llvm.unreachable` 时，各分支只是把分支值当参数传给同一块 → 直接跳过去，否则最后一个分支当默认分支；
//!   只剩一个分支时 → `icmp eq` + `llvm.cond_br`（同 LLVM SimplifyCFG 把两个去向的 switch 换成条件跳转）。
//!
//! 不可达块与死块参数由规范化驱动每轮的区域化简删掉。

use crate::consts::CtxBuild;
use alloc::vec::Vec;
use std::collections::{HashMap, HashSet};

use crate::consts::ConstQuery;
use mlircontext::{Attr, AttrData, BlockId, Op, OpId, ValueId, Context, Ty};
use mlirformat::{ApInt, Shaped, Const, Printer};
use mlirformat::dialects::llvm;
use mlircontext::{Def, StaticSingleAssignment};

use crate::consts::case_values;
use crate::behaviors::uniform_block_args;
use crate::{RuleRewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(Br).add(SinkCommonTail);
    t.add(CondBr);
    t.add(Switch);
    t.add(EdgeSelect);
    t.add(ThreeWaySwitch);
}

/// 按三路比较 `v = zext(x > y) - zext(x < y)`（rustc 后端的 `Ord::cmp`，有符号或无符号）分支的
/// `llvm.switch`，三个结果（-1 / 0 / 1，没有分支的走默认）里有两个去同一块时，改成一次比较跳走单独的那个、另两个跳同一块，
/// 实参不同的位置用另一次比较的 select 选（同 LLVM 对 scmp / ucmp 的 switch：不物化 Ordering）。serde_json BTreeMap insert
/// 的键比较：memcmp 之后 `cset gt; cset lt; sub; sxtb` 再 `cmn #1; b.eq` / `cmp #0; b.eq`
struct ThreeWaySwitch;

impl<'a> Rule<'a> for ThreeWaySwitch {
    type Root = llvm::SwitchOp;

    fn rewrite(&self, r: &llvm::SwitchOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        use llvm::ICmpPredicate as P;
        let ssa = rw.ssa();
        let Some(sub) = ssa.value(r.value).defining::<llvm::SubOp>() else { return false };
        let zarg = |x: ValueId| ssa.value(x).defining::<llvm::ZExtOp>().and_then(|z| ssa.value(z.arg).defining::<llvm::ICmpOp>());
        let (Some(g), Some(l)) = (zarg(sub.lhs), zarg(sub.rhs)) else { return false };
        let (gt, lt) = match (g.predicate, l.predicate) {
            (P::Sgt, P::Slt) => (P::Sgt, P::Slt),
            (P::Ugt, P::Ult) => (P::Ugt, P::Ult),
            _ => return false,
        };
        if (g.lhs, g.rhs) != (l.lhs, l.rhs) {
            return false;
        }
        let (x, y) = (g.lhs, g.rhs);
        let Some(all) = cases(ctx, r) else { return false };
        let w = Shaped::int_width_of(ssa.value(r.value).ty(), ctx).map_or(64, |(w, _)| w);
        let norm = |k: i64| if w >= 64 { k } else { (k << (64 - w)) >> (64 - w) };
        // 分支值都在 {-1, 0, 1} 里
        if all.iter().any(|c| !matches!(norm(c.value), -1..=1)) {
            return false;
        }
        let out = |k: i64| match all.iter().find(|c| norm(c.value) == k) {
            Some(c) => (c.dest, c.operands.clone()),
            None => (r.default_destination, r.default_operands.clone()),
        };
        let (m, z, p) = (out(-1), out(0), out(1));
        // （单独的那个结果的谓词，它的去向，同一块的两个结果里第一个为真的谓词，那两个结果）
        let (lone_pred, lone, pick_pred, (a, b)) = if m.0 == z.0 {
            (gt, p, lt, (m, z))
        } else if z.0 == p.0 {
            (lt, m, gt, (p, z))
        } else if m.0 == p.0 {
            (P::Eq, z, lt, (m, p))
        } else {
            return false;
        };
        if a.1.len() != b.1.len() {
            return false;
        }
        let ty = Ty::I1;
        let c1 = rw.create_value(&llvm::ICmpOp { lhs: x, rhs: y, predicate: lone_pred, res: ty, ..Default::default() }, op);
        let mut args = Vec::with_capacity(a.1.len());
        let mut c2 = None;
        for (&va, &vb) in a.1.iter().zip(&b.1) {
            if va == vb {
                args.push(va);
                continue;
            }
            let c = *c2.get_or_insert_with(|| rw.create_value(&llvm::ICmpOp { lhs: x, rhs: y, predicate: pick_pred, res: ty, ..Default::default() }, op));
            let res_id = rw.ssa().value(va).ty();
            args.push(rw.create_value(&llvm::SelectOp { condition: c, true_value: va, false_value: vb, res: res_id, ..Default::default() }, op));
        }
        let n = llvm::CondBrOp { condition: c1, true_dest: lone.0, true_dest_operands: lone.1, false_dest: a.0, false_dest_operands: args, ..Default::default() };
        rw.create(&n, op);
        rw.erase(op);
        true
    }
}

/// 块 `b` 末尾的 `llvm.br`
fn br_of(ssa: &StaticSingleAssignment<'_>, b: BlockId) -> Option<(OpId, llvm::BrOp)> {
    let t = ssa.block(b).last_op()?;
    Some((t, ssa.op(t).get::<llvm::BrOp>()?))
}

/// 后继 `succ` 只有一个无条件跳转时越过它：新的后继与传给它的操作数（MLIR 的 `collapseBranch`）
fn collapse(ssa: &StaticSingleAssignment<'_>, succ: BlockId, operands: &[ValueId]) -> Option<(BlockId, Vec<ValueId>)> {
    if ssa.block(succ).len() != 1 {
        return None;
    }
    let (t, br) = br_of(ssa, succ)?;
    if ssa.block(succ).args().iter().any(|&a| ssa.value(a).uses().iter().any(|u| u.op != t)) {
        return None;
    }
    let dest = br.dest;
    if dest == succ {
        return None;
    }
    // 不越过只由跳转组成的环
    let mut visited = HashSet::from([succ, dest]);
    let mut next = br_of(ssa, dest).filter(|_| ssa.block(dest).len() == 1);
    while let Some((_, n)) = next {
        if !visited.insert(n.dest) {
            return None;
        }
        next = br_of(ssa, n.dest).filter(|_| ssa.block(n.dest).len() == 1);
    }
    let ops = br
        .dest_operands
        .iter()
        .map(|&v| match ssa.value(v).def() {
            Def::Arg(b, i) if b == succ => operands[i as usize],
            _ => v,
        })
        .collect();
    Some((dest, ops))
}

/// 在 `root` 之前新建 `llvm.br`，再删掉 `root`
fn replace_with_br(rw: &mut RuleRewriter<'_, '_>, root: OpId, dest: BlockId, dest_operands: Vec<ValueId>) -> bool {
    rw.create(&llvm::BrOp { dest, dest_operands, ..Default::default() }, root);
    rw.replace(root, &[]);
    true
}

/// 各分支 `cs` 跳同一块，每个参数位置上要么各分支传同一个值、要么各分支传等于自己分支值的常量（类型同 `value`）：
/// 合成的参数（后一种位置换成 `value`）
fn forwarded(ssa: &StaticSingleAssignment<'_>, value: ValueId, cs: &[Case]) -> Option<Vec<ValueId>> {
    let ctx = ssa.ctx();
    let first = cs.first()?;
    if cs.iter().any(|c| c.dest != first.dest || c.operands.len() != first.operands.len()) {
        return None;
    }
    let ty = ssa.value(value).ty();
    let w = Shaped::int_width_of(ty, ctx).map_or(64, |(w, _)| w);
    let m = |x: i64| if w >= 64 { x as u64 } else { (x as u64) & ((1u64 << w) - 1) };
    (0..first.operands.len())
        .map(|i| {
            if cs.iter().all(|c| c.operands[i] == first.operands[i]) {
                return Some(first.operands[i]);
            }
            let is_value = cs.iter().all(|c| {
                let v = c.operands[i];
                ssa.value(v).ty() == ty && ssa.const_int(v).and_then(ApInt::as_u64) == Some(m(c.value))
            });
            is_value.then_some(value)
        })
        .collect()
}

/// 块里只有 `llvm.unreachable`
fn is_unreachable(ssa: &StaticSingleAssignment<'_>, b: BlockId) -> bool {
    ssa.block(b).len() == 1 && ssa.block(b).last_op().is_some_and(|t| ssa.op(t).is::<llvm::UnreachableOp>())
}

/// 各后继里统一的块参数换成传入的值
fn uniform_successors(rw: &mut RuleRewriter<'_, '_>, op: OpId) -> bool {
    let mut changed = false;
    // 大 switch 的许多分支去同一块，看一次就够
    let mut seen = HashSet::new();
    for s in rw.ssa().op(op).successors().to_vec().into_iter().filter(|&s| seen.insert(s)) {
        changed |= uniform_block_args(rw, s, true);
    }
    changed
}

// ---- 前驱里已知条件的跳转（LLVM SimplifyCFG 的 `FoldCondBranchOnValueKnownInPredecessor`，JumpThreading 的最小子集）----

/// 后继里一个值代入前驱传来的操作数后的结果
#[derive(Clone, Copy)]
enum Known {
    /// 常量（按位宽截断）
    Const(u64),
    /// 等于块外的值
    Val(ValueId),
}

/// 一条去向：后继与操作数
type Edge = (BlockId, Vec<ValueId>);

/// 整数宽度 `w` 的掩码
fn mask(w: u32, x: u64) -> u64 {
    if w >= 64 { x } else { x & ((1u64 << w) - 1) }
}

/// 宽度 `w` 的值按有符号数读
fn signed(w: u32, x: u64) -> i64 {
    if w >= 64 || w == 0 { x as i64 } else { ((x << (64 - w)) as i64) >> (64 - w) }
}

/// 值的整数宽度
fn width(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<u32> {
    let ctx = ssa.ctx();
    Shaped::int_width_of(ssa.value(v).ty(), ctx).map(|(w, _)| w)
}

/// `v`（在后继 `succ` 里）代入 `operands` 后的值；算不出返回 `None`
fn eval(ssa: &StaticSingleAssignment<'_>, succ: BlockId, operands: &[ValueId], v: ValueId) -> Option<Known> {
    let mut memo = HashMap::new();
    eval_at(ssa, succ, operands, v, 0, &mut memo)
}

/// 沿定义链求值的深度上限：超过就当算不出（长链递归会栈溢出）
const MAX_EVAL_DEPTH: u32 = 64;

/// [`eval`] 的递归：`memo` 记下块里每个值算过的结果，共用子表达式（x = a + a; y = x + x …）只算一次
fn eval_at(ssa: &StaticSingleAssignment<'_>, succ: BlockId, operands: &[ValueId], v: ValueId, depth: u32, memo: &mut HashMap<ValueId, Option<Known>>) -> Option<Known> {
    if depth > MAX_EVAL_DEPTH {
        return None;
    }
    if let Some(&k) = memo.get(&v) {
        return k;
    }
    let k = eval_op(ssa, succ, operands, v, depth, memo);
    memo.insert(v, k);
    k
}

fn eval_op(ssa: &StaticSingleAssignment<'_>, succ: BlockId, operands: &[ValueId], v: ValueId, depth: u32, memo: &mut HashMap<ValueId, Option<Known>>) -> Option<Known> {
    // `llvm.mlir.zero`（空指针 / 全 0）当常量 0
    let outside = |x: ValueId| match ssa.const_int(x).and_then(ApInt::as_u64) {
        Some(c) => Some(Known::Const(c)),
        None if ssa.value(x).defining::<llvm::ZeroOp>().is_some() => Some(Known::Const(0)),
        None => Some(Known::Val(x)),
    };
    let o = match ssa.value(v).def() {
        Def::Arg(b, i) if b == succ => return outside(*operands.get(i as usize)?),
        Def::Arg(..) => return outside(v),
        Def::Result(o, _) if ssa.op(o).parent_block() == Some(succ) => o,
        _ => return outside(v),
    };
    let w = width(ssa, v)?;
    // 依次试十几种 op：节点只取一次，各类型的 from_op 直接对着它判（原来每试一次都按 id 重新取节点）
    let (op, ctx) = (ssa.op(o).data(), ssa.ctx());
    if let Some(t) = llvm::TruncOp::from_op(op, ctx) {
        return match eval_at(ssa, succ, operands, t.arg, depth + 1, memo)? {
            Known::Const(c) => Some(Known::Const(mask(w, c))),
            // trunc (zext x) 截回 x 的宽度就是 x
            Known::Val(x) => {
                let z = ssa.value(x).defining::<llvm::ZExtOp>()?;
                (width(ssa, z.arg)? == w).then_some(Known::Val(z.arg))
            }
        };
    }
    if let Some(z) = llvm::ZExtOp::from_op(op, ctx) {
        return match eval_at(ssa, succ, operands, z.arg, depth + 1, memo)? {
            Known::Const(c) => Some(Known::Const(c)),
            Known::Val(_) => None,
        };
    }
    if let Some(p) = llvm::PtrToIntOp::from_op(op, ctx) {
        return match eval_at(ssa, succ, operands, p.arg, depth + 1, memo)? {
            Known::Const(c) => Some(Known::Const(mask(w, c))),
            Known::Val(_) => None,
        };
    }
    if let Some(p) = llvm::IntToPtrOp::from_op(op, ctx) {
        return match eval_at(ssa, succ, operands, p.arg, depth + 1, memo)? {
            Known::Const(c) => Some(Known::Const(c)),
            Known::Val(_) => None,
        };
    }
    if let Some(z) = llvm::SExtOp::from_op(op, ctx) {
        let n = width(ssa, z.arg)?;
        return match eval_at(ssa, succ, operands, z.arg, depth + 1, memo)? {
            Known::Const(c) => Some(Known::Const(mask(w, signed(n, c) as u64))),
            Known::Val(_) => None,
        };
    }
    let mut bin = |l: ValueId, r: ValueId, f: fn(u64, u64) -> u64| {
        let a = eval_at(ssa, succ, operands, l, depth + 1, memo)?;
        let b = eval_at(ssa, succ, operands, r, depth + 1, memo)?;
        match (a, b) {
            (Known::Const(a), Known::Const(b)) => Some(Known::Const(mask(w, f(a, b)))),
            _ => None,
        }
    };
    if let Some(x) = llvm::XOrOp::from_op(op, ctx) {
        return bin(x.lhs, x.rhs, |a, b| a ^ b);
    }
    if let Some(x) = llvm::AddOp::from_op(op, ctx) {
        return bin(x.lhs, x.rhs, u64::wrapping_add);
    }
    if let Some(x) = llvm::SubOp::from_op(op, ctx) {
        return bin(x.lhs, x.rhs, u64::wrapping_sub);
    }
    // and / or：一边是吸收元（and 的 0、or 的全 1）时另一边算不出也定得下（serde_json 的数字判断：peek 的 Option<u8> 两条路
    // 合流，空的那条传（标志 0，载荷 poison），合流后判 `标志 && 载荷 − '0' < 10`——载荷算不出，原来整个条件就算不出、不线程化，
    // 标志一直留到机器码成栈上的常量每圈重读；同 LLVM 的 JumpThreading 对 and / or 的部分求值）
    if let Some(x) = llvm::AndOp::from_op(op, ctx) {
        let (a, b) = (eval_at(ssa, succ, operands, x.lhs, depth + 1, memo), eval_at(ssa, succ, operands, x.rhs, depth + 1, memo));
        return match (a, b) {
            (Some(Known::Const(a)), Some(Known::Const(b))) => Some(Known::Const(mask(w, a & b))),
            (Some(Known::Const(z)), _) | (_, Some(Known::Const(z))) if mask(w, z) == 0 => Some(Known::Const(0)),
            _ => None,
        };
    }
    if let Some(x) = llvm::OrOp::from_op(op, ctx) {
        let ones = mask(w, u64::MAX);
        let (a, b) = (eval_at(ssa, succ, operands, x.lhs, depth + 1, memo), eval_at(ssa, succ, operands, x.rhs, depth + 1, memo));
        return match (a, b) {
            (Some(Known::Const(a)), Some(Known::Const(b))) => Some(Known::Const(mask(w, a | b))),
            (Some(Known::Const(o)), _) | (_, Some(Known::Const(o))) if mask(w, o) == ones => Some(Known::Const(ones)),
            _ => None,
        };
    }
    if let Some(x) = llvm::SelectOp::from_op(op, ctx) {
        return match eval_at(ssa, succ, operands, x.condition, depth + 1, memo)? {
            Known::Const(c) => eval_at(ssa, succ, operands, if c & 1 == 1 { x.true_value } else { x.false_value }, depth + 1, memo),
            Known::Val(_) => None,
        };
    }
    if let Some(c) = llvm::ICmpOp::from_op(op, ctx) {
        let (Known::Const(a), Known::Const(b)) = (eval_at(ssa, succ, operands, c.lhs, depth + 1, memo)?, eval_at(ssa, succ, operands, c.rhs, depth + 1, memo)?) else {
            return None;
        };
        let n = width(ssa, c.lhs)?;
        let (sa, sb) = (signed(n, a), signed(n, b));
        use llvm::ICmpPredicate as P;
        let r = match c.predicate {
            P::Eq => a == b,
            P::Ne => a != b,
            P::Ult => a < b,
            P::Ule => a <= b,
            P::Ugt => a > b,
            P::Uge => a >= b,
            P::Slt => sa < sb,
            P::Sle => sa <= sb,
            P::Sgt => sa > sb,
            P::Sge => sa >= sb,
        };
        return Some(Known::Const(u64::from(r)));
    }
    None
}

/// 后继 `succ` 只由"从块参数算条件"的纯运算（`trunc` / `zext` / `xor` / `icmp`）加 `llvm.cond_br` 组成、块里定义的值
/// 只在块里用时，代入前驱传来的 `operands` 算条件：条件，以及为真 / 为假的去向（后继的块参数换成传入的值；
/// 去向的操作数用到块里算的值时为 `None`）
fn thread(ssa: &StaticSingleAssignment<'_>, succ: BlockId, operands: &[ValueId]) -> Option<(Known, Option<Edge>, Option<Edge>)> {
    let t = ssa.block(succ).last_op()?;
    let (cb_cond, cb_t, cb_t_ops, cb_f, cb_f_ops) = cond_br(ssa, t)?;
    // 块参数与块里算的值都只在块里用（a5f6ef6d6 曾放宽到与 thread_switch 相同——在循环里会绕着循环反复线程化，
    // 编 probe sort.rs 时 instcombine 吃到 150G；放宽要另做防循环的版本）
    let local_only = |v: ValueId| ssa.value(v).uses().iter().all(|u| ssa.op(u.op).parent_block() == Some(succ));
    if !ssa.block(succ).args().iter().all(|&a| local_only(a)) {
        return None;
    }
    for o in ssa.block(succ).ops() {
        if o == t {
            break;
        }
        let op = ssa.op(o);
        // lifetime.end 也放行（见 [`skippable_marker`]）
        let pure = op.is::<llvm::TruncOp>() || op.is::<llvm::ZExtOp>() || op.is::<llvm::XOrOp>() || op.is::<llvm::ICmpOp>() || skippable_marker(op);
        if !pure || !op.results().iter().all(|&r| local_only(r)) {
            return None;
        }
    }
    let cond = eval(ssa, succ, operands, cb_cond)?;
    let edge = |dest: BlockId, ops: &[ValueId]| -> Option<Edge> {
        let mapped = ops
            .iter()
            .map(|&v| match ssa.value(v).def() {
                Def::Arg(b, i) if b == succ => Some(operands[i as usize]),
                Def::Result(o, _) if ssa.op(o).parent_block() == Some(succ) => None,
                _ => Some(v),
            })
            .collect::<Option<Vec<_>>>()?;
        Some((dest, mapped))
    };
    Some((cond, edge(cb_t, cb_t_ops), edge(cb_f, cb_f_ops)))
}

/// 块 `succ` 在终结符 `t` 之前只有纯运算时，它定义的值（块参数与各 op 的结果）；有别的 op 为 `None`
fn pure_defs(ssa: &StaticSingleAssignment<'_>, succ: BlockId, t: OpId) -> Option<Vec<ValueId>> {
    let mut defined: Vec<ValueId> = ssa.block(succ).args().to_vec();
    for o in ssa.block(succ).ops() {
        if o == t {
            break;
        }
        let op = ssa.op(o);
        let pure = op.is::<llvm::TruncOp>()
            || op.is::<llvm::ZExtOp>()
            || op.is::<llvm::SExtOp>()
            || op.is::<llvm::PtrToIntOp>()
            || op.is::<llvm::IntToPtrOp>()
            || op.is::<llvm::XOrOp>()
            || op.is::<llvm::AddOp>()
            || op.is::<llvm::SubOp>()
            || op.is::<llvm::AndOp>()
            || op.is::<llvm::OrOp>()
            || op.is::<llvm::ICmpOp>()
            || op.is::<llvm::SelectOp>()
            || skippable_marker(op);
        if !pure {
            return None;
        }
        defined.extend(op.results().iter().copied());
    }
    Some(defined)
}

/// 线程化时可以绕过（新边上不执行）的标记：`llvm.intr.lifetime.end`。绕过它只是让那个栈槽在这条路上活得更久，栈着色
/// 少合并一点，不影响正确性；`lifetime.start` 不能绕（绕过后槽在这条路上没开始就被用，栈着色可能把它与别的对象合在一起）。
/// regex PikeVM::epsilon_closure 里 `^bb(%f: i8): trunc; lifetime.end; cond_br`，两个前驱各传常量 0 / 1：标记挡着，八次
/// instcombine 都没线程化，到栈着色删掉标记以后已没有 instcombine，留成每圈 `mov x13,#0 … and x0,x13,#1; cbz`（同 LLVM
/// JumpThreading 把 lifetime 标记当作可以复制 / 绕过的指令，见 jump_threading.rs 的 JTLIFE 开关）
fn skippable_marker(op: mlircontext::OpRef<&StaticSingleAssignment<'_>>) -> bool {
    op.is::<llvm::LifetimeEndOp>()
}

/// `succ` 定义的值 `defined` 在 `succ` 外的某个用处，从 `dest` 出发（不经过 `succ`）走得到（或走太远判不了）
fn reaches_users(ssa: &StaticSingleAssignment<'_>, succ: BlockId, defined: &[ValueId], dest: BlockId) -> bool {
    let users: HashSet<BlockId> = defined
        .iter()
        .flat_map(|&v| ssa.value(v).uses().iter().filter_map(|u| ssa.op(u.op).parent_block()))
        .filter(|&b| b != succ)
        .collect();
    if users.is_empty() {
        return false;
    }
    let mut seen: HashSet<BlockId> = HashSet::new();
    let mut work = alloc::vec![dest];
    while let Some(b) = work.pop() {
        if b == succ || !seen.insert(b) {
            continue;
        }
        if users.contains(&b) || seen.len() > MAX_WALK {
            return true;
        }
        if let Some(l) = ssa.block(b).last_op() {
            work.extend(ssa.op(l).successors().iter().copied());
        }
    }
    false
}

fn thread_const(rw: &mut RuleRewriter<'_, '_>, succ: BlockId, operands: &[ValueId]) -> Option<Edge> {
    if let Some((Known::Const(c), t, f)) = thread(rw.ssa(), succ, operands) {
        return if c & 1 == 1 { t } else { f };
    }
    thread_const_wide(rw, succ, operands)
}

/// 同 [`thread_const`]，但块里可有 ptrtoint / sext / add / sub / and / or / select，块参数与结果可在块外用（改道后本块仍支配
/// 那些用处，见 [`reaches_users`]）——Option<&T> 的空指针判别（sha1 的 iter_mut().enumerate()：到头时传空指针给下一块判空，
/// 另一路还用这个指针）。只用于条件定为常量的线程化，且同 LLVM JumpThreading 不跨循环头：本块或新去向是循环头时不做
/// （否则带常量的边能绕着循环反复改道，a5f6ef6d6 不带这条守卫时编 probe sort.rs 吃到 150G）
fn thread_const_wide(rw: &mut RuleRewriter<'_, '_>, succ: BlockId, operands: &[ValueId]) -> Option<Edge> {
    let ssa = rw.ssa();
    let t = ssa.block(succ).last_op()?;
    let (cb_cond, cb_t, cb_t_ops, cb_f, cb_f_ops) = cond_br(ssa, t)?;
    // 先求条件（只沿条件的定义链走，多数时候算不出常量就停），再扫整块看是不是都是纯运算：两个都是纯判断、都得成立，
    // 先后不影响结果；大块上每条边都先整块扫一遍很贵（regex_lite instcombine 里 thread_const_wide 自身 6.6%）
    let Known::Const(c) = eval(ssa, succ, operands, cb_cond)? else { return None };
    let defined = pure_defs(ssa, succ, t)?;
    let (dest, ops) = if c & 1 == 1 { (cb_t, cb_t_ops.to_vec()) } else { (cb_f, cb_f_ops.to_vec()) };
    // 循环头判断可能要建支配树，放在便宜的检查之后（都是纯判断，先后不影响结果）
    if dest == succ || loop_header(rw, succ) || loop_header(rw, dest) {
        return None;
    }
    let ssa = rw.ssa();
    let mapped = ops
        .iter()
        .map(|&v| match ssa.value(v).def() {
            Def::Arg(b, i) if b == succ => Some(operands[i as usize]),
            Def::Result(o, _) if ssa.op(o).parent_block() == Some(succ) => None,
            _ => Some(v),
        })
        .collect::<Option<Vec<_>>>()?;
    if reaches_users(ssa, succ, &defined, dest) {
        return None;
    }
    Some((dest, mapped))
}

/// [`thread_const_wide`] 因为去向 `dest` 直接用了 `succ` 的块参数（改道后 `succ` 不再支配它）而做不了时：`dest` 只有 `succ`
/// 这一个前驱、`succ` 定义的值在块外只有 `dest` 用、且都是块参数，就先给 `dest` 加同类型的块参数、由 `succ` 那条边传入
/// （同 [`forward_tag_args`]），再线程化。两步在同一次改写里做完，免得 [`single_pred_args`] 在中间把新参数又换回去。
/// hashbrown 探测：命中 / 落空各传常量标志给汇合块，汇合块按标志分支、命中的去向用着汇合块传来的下标
fn forward_then_thread(rw: &mut RuleRewriter<'_, '_>, succ: BlockId, operands: &[ValueId]) -> Option<Edge> {
    let ssa = rw.ssa();
    let t = ssa.block(succ).last_op()?;
    let (cb_cond, cb_t, _, cb_f, _) = cond_br(ssa, t)?;
    // 先求条件（只沿条件的定义链走，多数时候算不出常量就停），再扫整块看是不是都是纯运算：两个都是纯判断、都得成立，
    // 先后不影响结果；大块上每条边都先整块扫一遍很贵（regex_lite instcombine 里 thread_const_wide 自身 6.6%）
    let Known::Const(c) = eval(ssa, succ, operands, cb_cond)? else { return None };
    let defined = pure_defs(ssa, succ, t)?;
    let (k, dest) = if c & 1 == 1 { (0, cb_t) } else { (1, cb_f) };
    if dest == succ || cb_t == cb_f || ssa.block(dest).preds().len() != 1 || loop_header(rw, succ) || loop_header(rw, dest) {
        return None;
    }
    let ssa = rw.ssa();
    let args = ssa.block(succ).args().to_vec();
    let mut used = Vec::new();
    for &v in &defined {
        for u in ssa.value(v).uses() {
            match ssa.op(u.op).parent_block() {
                Some(b) if b == succ => {}
                Some(b) if b == dest && args.contains(&v) => {
                    if !used.contains(&v) {
                        used.push(v);
                    }
                }
                _ => return None,
            }
        }
    }
    if used.is_empty() {
        return None;
    }
    let mut ops = rw.behaviors().branch().operands(ssa, t, k)?;
    let uses: Vec<(ValueId, Vec<(OpId, usize)>)> = used
        .iter()
        .map(|&a| (a, ssa.value(a).uses().iter().filter(|u| ssa.op(u.op).parent_block() == Some(dest)).map(|u| (u.op, u.index as usize)).collect()))
        .collect();
    for (a, us) in uses {
        let ty = rw.ssa().value(a).ty();
        let n = rw.add_arg(dest, ty);
        for (o, i) in us {
            rw.set_operand(o, i, n);
        }
        ops.push(a);
    }
    if !rw.set_branch_operands(t, k, ops) {
        return None;
    }
    thread_const_wide(rw, succ, operands)
}

/// 按边上已知的条件化简 select：`s = select c, x, y` 所在块以 `cond_br c` 结束时，`s` 的用处若只能从假边到达
/// （用处所在块沿唯一前驱往上走，最后从这个块的假边进来）就换成 `y`，只能从真边到达就换成 `x`（同 LLVM 按支配条件化简；
/// 切片迭代器 next = done ? p : p + 4 在循环体里就是 p + 4，归纳变量才认得出、enumerate 的溢出检查才折得掉）
struct EdgeSelect;

/// [`EdgeSelect`] 沿唯一前驱往上走的块数
const EDGE_WALK: usize = 16;

impl<'a> Rule<'a> for EdgeSelect {
    type Root = llvm::SelectOp;

    fn rewrite(&self, r: &llvm::SelectOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(home) = ssa.op(op).parent_block() else { return false };
        let Some(t) = ssa.block(home).last_op() else { return false };
        // 跳转按 c 或 !c（`xor c, true`：sha256 消息字循环里 Range::next 融合后的 has = i < 16、出口按 !has）
        let Some((cb_cond, cb_t, _, cb_f, _)) = cond_br(ssa, t).filter(|c| c.1 != c.3) else { return false };
        let inverted = if cb_cond == r.condition {
            false
        } else if ssa.value(cb_cond).defining::<llvm::XOrOp>().is_some_and(|x| {
            (x.lhs == r.condition && ssa.const_u64(x.rhs) == Some(1)) || (x.rhs == r.condition && ssa.const_u64(x.lhs) == Some(1))
        }) {
            true
        } else {
            return false;
        };
        // 用处所在块从哪条边来：Some(true / false)；判不了 None。往前驱方向搜：每个前驱都判得出且一致才算（if 两支汇合的块：
        // Range::next 的 select 在回边块里，回边块有两个前驱，都来自头的真边）；走过的块跳过（菱形汇合、环），走到入口块或超过
        // EDGE_WALK 个块判不了
        let side = |b: BlockId| -> Option<bool> {
            let mut seen: Vec<BlockId> = Vec::new();
            let mut work = alloc::vec![b];
            let mut got: Option<bool> = None;
            while let Some(x) = work.pop() {
                if seen.contains(&x) {
                    continue;
                }
                if x == home || seen.len() >= EDGE_WALK {
                    return None;
                }
                seen.push(x);
                let preds = ssa.block(x).preds();
                if preds.is_empty() {
                    return None;
                }
                for u in preds {
                    let p = ssa.op(u.op).parent_block()?;
                    if p == home {
                        let t = if x == cb_t { true } else if x == cb_f { false } else { return None };
                        if got.is_some_and(|g| g != t) {
                            return None;
                        }
                        got = Some(t);
                    } else {
                        work.push(p);
                    }
                }
            }
            got
        };
        let res = ssa.op(op).results()[0];
        let fixes: Vec<(OpId, usize, ValueId)> = ssa
            .value(res)
            .uses()
            .iter()
            .filter_map(|u| {
                let b = ssa.op(u.op).parent_block()?;
                if b == home {
                    return None;
                }
                side(b).map(|t| (u.op, u.index as usize, if t != inverted { r.true_value } else { r.false_value }))
            })
            .collect();
        if fixes.is_empty() {
            return false;
        }
        for (o, i, v) in fixes {
            rw.set_operand(o, i, v);
        }
        true
    }
}

/// `v` 判断某个浮点数是不是 NaN（自己跟自己比，可再取反）时的（那个数，`v` 为真即是 NaN 吗）
pub(super) fn nan_test(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(ValueId, bool)> {
    use llvm::FCmpPredicate as P;
    if let Some(x) = ssa.value(v).defining::<llvm::XOrOp>().filter(|x| ssa.const_u64(x.rhs).is_some_and(|k| k & 1 == 1)) {
        return nan_test(ssa, x.lhs).map(|(x, nan)| (x, !nan));
    }
    let c = ssa.value(v).defining::<llvm::FCmpOp>().filter(|c| c.lhs == c.rhs)?;
    match c.predicate {
        P::Uno | P::Une => Some((c.lhs, true)),
        P::Ord | P::Oeq => Some((c.lhs, false)),
        _ => None,
    }
}

/// [`fold_to_common_dest`] 挪进来的后继里至多这么多个纯运算
const COMMON_DEST_OPS: usize = 4;

/// 两个条件跳转共用一个去向（同 LLVM SimplifyCFG 的 FoldBranchToCommonDest）：本块 `cond_br c1, T, F`，T 只有本块一个前驱、没有
/// 块参数，里面只有几个纯运算和 `cond_br c2, Y, F`（或 `F, Y`），两条到 F 的边实参相同：T 的运算挪进本块，跳转成
/// `cond_br (c1 && c2), Y, F`（或 `c1 && !c2`）；镜像的 F 一侧（F 的 cond_br 有一边是 T）成 `c1 || c2`。之后 instcombine
/// 把同一个 x 的两个比较合成区间判断（serde_json 判数字 `b'0' <= c && c <= b'9'`）
fn fold_to_common_dest(rw: &mut RuleRewriter<'_, '_>, op: OpId, r: &llvm::CondBrOp) -> bool {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let Some(home) = ssa.op(op).parent_block() else { return false };
    let cheap = |o: OpId| {
        let x = ssa.op(o);
        x.is::<llvm::ICmpOp>()
            || x.is::<llvm::AddOp>()
            || x.is::<llvm::SubOp>()
            || x.is::<llvm::AndOp>()
            || x.is::<llvm::OrOp>()
            || x.is::<llvm::XOrOp>()
            || x.is::<llvm::ZExtOp>()
            || x.is::<llvm::TruncOp>()
            || x.is::<llvm::ConstantOp>()
            || x.get::<llvm::ShlOp>().is_some_and(|s| ssa.const_u64(s.rhs).is_some())
            || x.get::<llvm::LShrOp>().is_some_and(|s| ssa.const_u64(s.rhs).is_some())
    };
    // side：true 时 T 是本块的真去向（成 and），false 时是假去向（成 or）
    for side in [true, false] {
        let (t, t_ops, f, f_ops) = if side {
            (r.true_dest, &r.true_dest_operands, r.false_dest, &r.false_dest_operands)
        } else {
            (r.false_dest, &r.false_dest_operands, r.true_dest, &r.true_dest_operands)
        };
        // T 只有本块一个前驱时可以带块参数——参数就是这条边传来的值，合并时直接代入
        // （fastrand u32(1..1000) 的 `lo < 999` → `lo < 562` 两层分支，内层块带着循环状态的参数）
        let has_args = !t_ops.is_empty() || !ssa.block(t).args().is_empty();
        if t == home || t == f || ssa.block(t).preds().len() != 1 || (has_args && !(t_ops.len() == ssa.block(t).args().len())) {
            continue;
        }
        // T 的块参数 → 本块传来的值
        let args: Vec<(ValueId, ValueId)> = ssa.block(t).args().iter().copied().zip(t_ops.iter().copied()).collect();
        let sub = |v: ValueId| args.iter().find(|(a, _)| *a == v).map_or(v, |(_, x)| *x);
        let Some(tt) = ssa.block(t).last_op() else { continue };
        let Some((cb_cond, cb_t, cb_t_ops, cb_f, cb_f_ops)) = cond_br(ssa, tt) else { continue };
        let ops: Vec<OpId> = ssa.block(t).ops().filter(|&o| o != tt).collect();
        // 浮点比较只收"两边都是 NaN 就去 F"（`x.is_nan() || y.is_nan()`）：instcombine 随后合成一次比较
        let nan_first = nan_test(ssa, r.condition).is_some_and(|(_, nan)| nan != side);
        let nan_too = |o: OpId| nan_first && ssa.op(o).results().first().is_some_and(|&v| nan_test(ssa, v).is_some());
        if ops.len() > COMMON_DEST_OPS || !ops.iter().all(|&o| cheap(o) || nan_too(o)) {
            continue;
        }
        // T 的 cond_br 有一边是 F（实参相同），另一边是 Y
        let same = |xs: &[ValueId]| xs.len() == f_ops.len() && xs.iter().zip(f_ops.iter()).all(|(&x, &y)| sub(x) == y);
        let (y, y_ops, f_is_true) = if cb_f == f && same(cb_f_ops) && cb_t != f {
            (cb_t, cb_t_ops.iter().map(|&v| sub(v)).collect::<Vec<_>>(), false)
        } else if cb_t == f && same(cb_t_ops) && cb_f != f {
            (cb_f, cb_f_ops.iter().map(|&v| sub(v)).collect::<Vec<_>>(), true)
        } else {
            continue;
        };
        if y == t {
            continue;
        }
        let (c1, c2) = (r.condition, sub(cb_cond));
        // 块参数的使用者（T 里的运算）改读传来的值，再把运算挪进本块
        for &(a, x) in &args {
            rw.replace_all_uses(a, x);
        }
        for o in ops {
            rw.move_before(o, op);
        }
        // 走到 Y 的条件：side 真时 c1 && (f_is_true ? !c2 : c2)；side 假时 !c1 && (…)，即 F 一侧
        let t1 = rw.llvm_const_bits(ctx, 1, u64::from(true), mlircontext::At::Before(op));
        let c2y = if f_is_true { rw.create_value(&llvm::XOrOp { lhs: c2, rhs: t1, res: mlircontext::Ty::I1, ..Default::default() }, op) } else { c2 };
        let c1y = if side { c1 } else { rw.create_value(&llvm::XOrOp { lhs: c1, rhs: t1, res: mlircontext::Ty::I1, ..Default::default() }, op) };
        let cy = rw.create_value(&llvm::AndOp { lhs: c1y, rhs: c2y, res: mlircontext::Ty::I1, ..Default::default() }, op);
        let n = llvm::CondBrOp { condition: cy, true_dest: y, true_dest_operands: y_ops, false_dest: f, false_dest_operands: f_ops.clone(), ..Default::default() };
        rw.create(&n, op);
        rw.replace(op, &[]);
        // T 唯一的前驱是本块，现在没有前驱了：当场删掉（同 LLVM 每次 SimplifyCFG 迭代都删不可达块）——留着的话它的跳转
        // 还算 Y / F 的前驱，不可达的块里还会出现自己用自己的值，别的规则碰上会来回改
        rw.erase_block(t);
        return true;
    }
    false
}

/// [`thread_dup`] 复制的后继里至多这么多个纯运算
const DUP_LIMIT: usize = 12;

/// 复制线程化（同 LLVM JumpThreading 的块复制）：后继 `succ` 以 cond_br 结束、其余是至多 [`DUP_LIMIT`] 个纯运算、
/// 里面定义的值只在本块里用（含终结符），代入这条边传来的 `operands` 后条件是常量，但去向的实参是在块里算的（不能直接改道）：
/// 给这条边复制一份后继——块参数换成传来的值、末尾直接跳到定下的去向；边改到复制品。后继或去向是循环头时不做。
/// hex 解码（GenericShunt::next）里 Option<Result> 判别的汇合块：一条入边传常量判别式，块里按它 select 出要传的值
fn thread_dup(rw: &mut RuleRewriter<'_, '_>, succ: BlockId, operands: &[ValueId]) -> Option<Edge> {
    let ssa = rw.ssa();
    // 便宜的检查在前：loop_header 可能要建支配树，放到最后（每次 cond_br 规则线程化不成都会来问）
    let t = ssa.block(succ).last_op()?;
    let (cb_cond, cb_t, cb_t_ops, cb_f, cb_f_ops) = cond_br(ssa, t)?;
    let defined = pure_defs(ssa, succ, t)?;
    let args = ssa.block(succ).args().to_vec();
    if defined.len() - args.len() > DUP_LIMIT || operands.len() != args.len() {
        return None;
    }
    if defined.iter().any(|&v| ssa.value(v).uses().iter().any(|u| ssa.op(u.op).parent_block() != Some(succ))) {
        return None;
    }
    let Known::Const(c) = eval(ssa, succ, operands, cb_cond)? else { return None };
    let (dest, dops) = if c & 1 == 1 { (cb_t, cb_t_ops.to_vec()) } else { (cb_f, cb_f_ops.to_vec()) };
    if dest == succ || loop_header(rw, succ) || loop_header(rw, dest) {
        return None;
    }
    let ssa = rw.ssa();
    let r = ssa.block(succ).parent()?;
    let ops: Vec<OpId> = ssa.block(succ).ops().filter(|&o| o != t).collect();
    let nb = rw.add_block(r);
    let mut map = mlircontext::Mapping::new();
    for (&a, &v) in args.iter().zip(operands) {
        map.map_value(a, v);
    }
    for o in ops {
        rw.clone(o, &mut map, mlircontext::At::End(nb));
    }
    let mapped: Vec<ValueId> = dops.iter().map(|&v| map.value(v)).collect();
    rw.create_at(&llvm::BrOp { dest, dest_operands: mapped, ..Default::default() }, mlircontext::At::End(nb));
    Some((nb, Vec::new()))
}

/// 判循环头时不经过它从入口走得到的块数上限，超过就当作是（见 [`loop_header`]）
const LOOP_WALK: usize = 1024;

/// `b` 是循环头：有回边进来，即某个前驱块被它支配；自环、有前驱的入口块也算，有从入口走不到的前驱时也当作是。
/// 不经过它从入口走得到的块超过 [`LOOP_WALK`] 个时当作是；不在 region 里的块也当作是
fn loop_header(rw: &mut RuleRewriter<'_, '_>, b: BlockId) -> bool {
    let ssa = rw.ssa();
    let from = |ssa: &StaticSingleAssignment<'_>, u: &mlircontext::Use| ssa.op(u.op).parent_block();
    if ssa.block(b).preds().iter().any(|u| from(ssa, u) == Some(b)) {
        return true;
    }
    let Some(r) = ssa.block(b).parent() else { return true };
    if ssa.block(b).index() == 0 {
        return ssa.block(b).preds().iter().any(|u| from(ssa, u).is_some());
    }
    let dt = rw.dominators(r);
    // 不经过 b 从入口走得到的块 = 走得到的块去掉 b 的支配子树（b 走不到时就是全部走得到的块）
    if dt.reverse_postorder().len() - dt.subtree_len(b) > LOOP_WALK {
        return true;
    }
    dt.ir().block(b).preds().iter().filter_map(|u| from(dt.ir(), u)).any(|p| !dt.reachable(p) || dt.dominates(b, p))
}

/// 后继 `succ` 是"从块参数算分支值"的纯运算加 `llvm.switch`，代入前驱传来的常量后分支值确定：确定的去向
/// （同 LLVM JumpThreading 对 phi 常量入值的处理）。`succ` 定义的值可以在别的块用，只要从去向出发不经过 `succ`
/// 走不到那些块（改道后 `succ` 不再支配去向，但仍支配那些块）；去向的操作数不能用块里算的值
fn thread_switch(ssa: &StaticSingleAssignment<'_>, succ: BlockId, operands: &[ValueId]) -> Option<Edge> {
    let ctx = ssa.ctx();
    let t = ssa.block(succ).last_op()?;
    let sw = ssa.op(t).get::<llvm::SwitchOp>()?;
    let defined = pure_defs(ssa, succ, t)?;
    let Known::Const(k) = eval(ssa, succ, operands, sw.value)? else { return None };
    let w = width(ssa, sw.value)?;
    let (dest, ops) = match cases(ctx, &sw)?.into_iter().find(|c| mask(w, c.value as u64) == k) {
        Some(c) => (c.dest, c.operands),
        None => (sw.default_destination, sw.default_operands.clone()),
    };
    if dest == succ {
        return None;
    }
    let mapped = ops
        .iter()
        .map(|&v| match ssa.value(v).def() {
            Def::Arg(b, i) if b == succ => Some(operands[i as usize]),
            Def::Result(o, _) if ssa.op(o).parent_block() == Some(succ) => None,
            _ => Some(v),
        })
        .collect::<Option<Vec<_>>>()?;
    // 块外用到 `succ` 定义的值的块：从去向出发（不经过 `succ`）走不到它们
    if reaches_users(ssa, succ, &defined, dest) {
        return None;
    }
    Some((dest, mapped))
}

/// [`thread_switch`] 判可达时最多走的块数（超过就不改道）
const MAX_WALK: usize = 256;

// ---- llvm.br ----

struct Br;

/// 前驱尾部相同的 op 下沉到公共后继（LLVM SimplifyCFG SinkCommonCodeFromPredecessors 的最小版）：几个前驱都以
/// `X; br ^B(同样的实参)` 结尾、X 完全相同（同名、同属性、同操作数，没有 region，结果不用）时只留一份——全部前驱都是这样时
/// 放到 B 的开头，只是一部分时给它们新建一个块放 X 再跳 B。libm 的 rem_pio2：四个分支各自 `call medium(x, ix)` 再跳返回块，
/// 不先合并，内联就把 medium 复制四份（自身 Ir 比 LLVM 多 75%）
struct SinkCommonTail;

/// `o` 能下沉：不是终结符、没有 region、结果没人用；`llvm.landingpad` 不沉：它必须是展开出口块的第一条（落地块里存异常的
/// 两次写被删掉以后结果没人用，几个落地块的 landingpad 一模一样，沉到公共后继就只剩跳转，invoke 选不了指令——
/// MLIRUNO_UNWIND=1 编 serde 的 core::intrinsics::fabs）
fn sinkable(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let x = ssa.op(o);
    x.regions().is_empty() && x.successors().is_empty() && !x.is::<llvm::LandingpadOp>() && x.results().iter().all(|&r| !ssa.value(r).has_uses())
}

/// 两个 op 完全相同（操作数是同一批值）
fn same_op(ssa: &StaticSingleAssignment<'_>, l: OpId, r: OpId) -> bool {
    let (a, b) = (ssa.op(l).data(), ssa.op(r).data());
    a.name() == b.name() && a.same_attrs(b) && a.operands() == b.operands() && a.results().len() == b.results().len()
}

impl<'a> Rule<'a> for SinkCommonTail {
    type Root = llvm::BrOp;

    fn rewrite(&self, r: &llvm::BrOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(parent) = ssa.op(op).parent_block() else { return false };
        let dest = r.dest;
        if dest == parent {
            return false;
        }
        let Some(x) = ssa.op(op).prev() else { return false };
        if !sinkable(ssa, x) {
            return false;
        }
        // 以 `同样的 X; br ^dest(同样的实参)` 结尾的前驱（各自的 X）
        let mut group: Vec<(OpId, OpId)> = Vec::new();
        let preds: Vec<OpId> = ssa.block(dest).preds().iter().map(|u| u.op).collect();
        for &t in &preds {
            // br 的操作数就是传给后继的实参
            if !ssa.op(t).is::<llvm::BrOp>() || ssa.op(t).operands() != &r.dest_operands[..] || group.iter().any(|&(g, _)| g == t) {
                continue;
            }
            let Some(y) = ssa.op(t).prev() else { continue };
            if sinkable(ssa, y) && same_op(ssa, x, y) {
                group.push((t, y));
            }
        }
        if group.len() < 2 {
            return false;
        }
        if group.len() == preds.len() {
            // 全部前驱：留一份放到 dest 开头，其余删掉
            let Some(first) = ssa.block(dest).first_op() else { return false };
            let (_, keep) = group[0];
            rw.move_before(keep, first);
            for &(_, y) in &group[1..] {
                rw.erase(y);
            }
            return true;
        }
        // 一部分前驱：新块放一份 X 再跳 dest，这些前驱改跳新块
        let Some(region) = ssa.block(dest).parent() else { return false };
        let ops = r.dest_operands.clone();
        let n = rw.add_block(region);
        let jump = rw.create_at(&llvm::BrOp { dest, dest_operands: ops, ..Default::default() }, mlircontext::At::End(n));
        let (_, keep) = group[0];
        rw.move_before(keep, jump);
        for &(t, y) in &group {
            if y != keep {
                rw.erase(y);
            }
            rw.create(&llvm::BrOp { dest: n, dest_operands: Vec::new(), ..Default::default() }, t);
            rw.erase(t);
        }
        true
    }
}

impl<'a> Rule<'a> for Br {
    type Root = llvm::BrOp;

    fn rewrite(&self, r: &llvm::BrOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(parent) = ssa.op(op).parent_block() else { return false };
        let succ = r.dest;
        if succ == parent {
            return false;
        }
        // 后继只有这一条入边：并进来
        if ssa.block(succ).preds().len() == 1 && !r.dest_operands.iter().any(|&v| matches!(ssa.value(v).def(), Def::Arg(b, _) if b == succ)) {
            rw.erase(op);
            rw.merge_blocks(succ, parent, &r.dest_operands);
            return true;
        }
        if let Some((dest, ops)) = collapse(ssa, succ, &r.dest_operands) {
            return replace_with_br(rw, op, dest, ops);
        }
        // 后继的条件由传来的值决定：常量直接跳到去向；等于块外的 i1 值时在这里分支
        match thread(ssa, succ, &r.dest_operands) {
            Some((Known::Const(c), t, f)) => {
                if let Some((dest, ops)) = if c & 1 == 1 { t } else { f } {
                    return replace_with_br(rw, op, dest, ops);
                }
            }
            Some((Known::Val(x), Some((true_dest, true_dest_operands)), Some((false_dest, false_dest_operands)))) if width(ssa, x) == Some(1) => {
                // 条件就是后继 cond_br 的条件（同一个值、同样的真假去向）：权重照搬
                let branch_weights = ssa.block(succ).last_op().and_then(|t| ssa.op(t).get::<llvm::CondBrOp>()).and_then(|c| c.branch_weights);
                let n = llvm::CondBrOp { condition: x, branch_weights, true_dest, true_dest_operands, false_dest, false_dest_operands, ..Default::default() };
                rw.create(&n, op);
                rw.replace(op, &[]);
                return true;
            }
            _ => {}
        }
        if let Some((dest, ops)) = thread_switch(ssa, succ, &r.dest_operands) {
            return replace_with_br(rw, op, dest, ops);
        }
        uniform_block_args(rw, succ, true)
    }
}

// ---- llvm.cond_br ----

struct CondBr;

impl<'a> Rule<'a> for CondBr {
    type Root = llvm::CondBrOp;

    fn rewrite(&self, r: &llvm::CondBrOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        // 条件是常量
        if let Some(c) = ssa.const_int(r.condition) {
            return if !c.is_zero() {
                replace_with_br(rw, op, r.true_dest, r.true_dest_operands.clone())
            } else {
                replace_with_br(rw, op, r.false_dest, r.false_dest_operands.clone())
            };
        }
        // 边上传的 select 按的就是这个条件：真边上取真臂、假边上取假臂（切片迭代器的 next = done ? p : p + 4 在回边上
        // 就是 p + 4，归纳变量才认得出；同 LLVM 按边上已知的条件化简）
        let pick = |ops: &[ValueId], taken: bool| -> Option<Vec<ValueId>> {
            let mut changed = false;
            let out = ops
                .iter()
                .map(|&v| match ssa.value(v).defining::<llvm::SelectOp>() {
                    Some(sel) if sel.condition == r.condition => {
                        changed = true;
                        if taken { sel.true_value } else { sel.false_value }
                    }
                    _ => v,
                })
                .collect();
            changed.then_some(out)
        };
        if r.true_dest != r.false_dest {
            let (t, f) = (pick(&r.true_dest_operands, true), pick(&r.false_dest_operands, false));
            if t.is_some() || f.is_some() {
                let n = llvm::CondBrOp {
                    true_dest_operands: t.unwrap_or_else(|| r.true_dest_operands.clone()),
                    false_dest_operands: f.unwrap_or_else(|| r.false_dest_operands.clone()),
                    ..r.clone()
                };
                return rw.update(op, &n);
            }
        }
        // 两个后继相同
        if r.true_dest == r.false_dest {
            if r.true_dest_operands == r.false_dest_operands {
                return replace_with_br(rw, op, r.true_dest, r.true_dest_operands.clone());
            }
            let parent = ssa.op(op).parent_block();
            let only_from_here = ssa.block(r.true_dest).preds().iter().all(|u| ssa.op(u.op).parent_block() == parent);
            if only_from_here {
                let mut merged = Vec::with_capacity(r.true_dest_operands.len());
                for (&t, &f) in r.true_dest_operands.iter().zip(&r.false_dest_operands) {
                    if t == f {
                        merged.push(t);
                        continue;
                    }
                    let res_id = rw.ssa().value(t).ty();
                    merged.push(rw.create_value(&llvm::SelectOp { condition: r.condition, true_value: t, false_value: f, res: res_id, ..Default::default() }, op));
                }
                return replace_with_br(rw, op, r.true_dest, merged);
            }
        }
        // 一个后继不可达
        if is_unreachable(ssa, r.true_dest) && !is_unreachable(ssa, r.false_dest) {
            return replace_with_br(rw, op, r.false_dest, r.false_dest_operands.clone());
        }
        if is_unreachable(ssa, r.false_dest) && !is_unreachable(ssa, r.true_dest) {
            return replace_with_br(rw, op, r.true_dest, r.true_dest_operands.clone());
        }
        // 越过空转后继
        let t = collapse(ssa, r.true_dest, &r.true_dest_operands);
        let f = collapse(ssa, r.false_dest, &r.false_dest_operands);
        // 某条去向传常量、后继的条件因此确定：直接跳到后继的去向
        let parent = ssa.op(op).parent_block();
        let t = t.or_else(|| (Some(r.true_dest) != parent).then(|| thread_const(rw, r.true_dest, &r.true_dest_operands)).flatten());
        let f = f.or_else(|| (Some(r.false_dest) != parent).then(|| thread_const(rw, r.false_dest, &r.false_dest_operands)).flatten());
        let ssa = rw.ssa();
        let t = t.or_else(|| (Some(r.true_dest) != parent).then(|| thread_switch(ssa, r.true_dest, &r.true_dest_operands)).flatten());
        let f = f.or_else(|| (Some(r.false_dest) != parent).then(|| thread_switch(ssa, r.false_dest, &r.false_dest_operands)).flatten());
        // 去向用着后继的块参数挡住了改道：先转发再改道（一次只做一边）
        let (t, f) = if t.is_none() && f.is_none() {
            match (Some(r.true_dest) != parent).then(|| forward_then_thread(rw, r.true_dest, &r.true_dest_operands)).flatten() {
                Some(e) => (Some(e), None),
                None => (None, (Some(r.false_dest) != parent).then(|| forward_then_thread(rw, r.false_dest, &r.false_dest_operands)).flatten()),
            }
        } else {
            (t, f)
        };
        // 去向的实参是后继里算的：给这条边复制一份后继（一次只做一边）
        let (t, f) = if t.is_none() && f.is_none() {
            match (Some(r.true_dest) != parent).then(|| thread_dup(rw, r.true_dest, &r.true_dest_operands)).flatten() {
                Some(e) => (Some(e), None),
                None => (None, (Some(r.false_dest) != parent).then(|| thread_dup(rw, r.false_dest, &r.false_dest_operands)).flatten()),
            }
        } else {
            (t, f)
        };
        if t.is_some() || f.is_some() {
            let (true_dest, true_dest_operands) = t.unwrap_or((r.true_dest, r.true_dest_operands.clone()));
            let (false_dest, false_dest_operands) = f.unwrap_or((r.false_dest, r.false_dest_operands.clone()));
            let n = llvm::CondBrOp { condition: r.condition, branch_weights: r.branch_weights, true_dest, true_dest_operands, false_dest, false_dest_operands, ..Default::default() };
            rw.create(&n, op);
            rw.replace(op, &[]);
            return true;
        }
        // 线程化都试过之后：短臂折成 select
        if fold_arms(rw, op, r) {
            return true;
        }
        if fold_to_common_dest(rw, op, r) {
            return true;
        }
        if single_pred_args(rw, op, r.true_dest, &r.true_dest_operands, r.false_dest) | single_pred_args(rw, op, r.false_dest, &r.false_dest_operands, r.true_dest) {
            return true;
        }
        uniform_successors(rw, op)
    }
}

/// 后继 `dest` 只有 `op` 这一个前驱（另一个后继 `other` 不是它、`op` 不在它里面）：块参数的用处改用传来的值
/// （同 LLVM 只有一个入值的 phi 直接被替换；cond_br 的后继不合并，块参数留着就挡住常量传播——展开出来的循环各份收到常量下标）
fn single_pred_args(rw: &mut RuleRewriter<'_, '_>, op: OpId, dest: BlockId, operands: &[ValueId], other: BlockId) -> bool {
    let ssa = rw.ssa();
    if dest == other || ssa.op(op).parent_block() == Some(dest) || ssa.block(dest).preds().len() != 1 {
        return false;
    }
    let args = ssa.block(dest).args().to_vec();
    let mut changed = false;
    for (a, &v) in args.into_iter().zip(operands) {
        if a != v && rw.ssa().value(a).has_uses() {
            rw.replace_all_uses(a, v);
            changed = true;
        }
    }
    changed
}

/// `v` 是 `op` 所在块的块参数，或在本块里（几步之内）由块参数算出来；入口块（没有前驱可线程化）不算
fn on_own_args(ssa: &StaticSingleAssignment<'_>, op: OpId, v: ValueId) -> bool {
    let Some(here) = ssa.op(op).parent_block() else { return false };
    if ssa.block(here).preds().is_empty() {
        return false;
    }
    let mut work = alloc::vec![(v, 0u32)];
    while let Some((x, depth)) = work.pop() {
        match ssa.value(x).def() {
            Def::Arg(b, _) if b == here => return true,
            Def::Result(d, _) if depth < 8 && ssa.op(d).parent_block() == Some(here) => work.extend(ssa.op(d).operands().iter().map(|&y| (y, depth + 1))),
            _ => {}
        }
    }
    false
}

/// 分支一臂上提上来的纯运算至多这么多条（同 LLVM 的 two-entry-phi-node-folding-threshold = 4）
const SPECULATE_BUDGET: usize = 4;

/// `cond_br` 的一臂 `arm`（传入 `operands`）：只有这一条入边、没有 region 的纯运算不超过 [`SPECULATE_BUDGET`] 条、以 `llvm.br` 结尾时，
/// 给出（这些运算，跳去的块，传给它的值）
fn speculable_arm(rw: &mut RuleRewriter<'_, '_>, arm: BlockId, here: BlockId) -> Option<(Vec<OpId>, BlockId, Vec<ValueId>)> {
    let ssa = rw.ssa();
    if arm == here || ssa.block(arm).preds().len() != 1 {
        return None;
    }
    let (t, br) = br_of(ssa, arm)?;
    if br.dest == arm {
        return None;
    }
    let spec = rw.behaviors().speculation();
    // 扩展 / 截断 / 位转换不计数（同 LLVM 按代价算：ldrb 已零扩展、截断只是换用低位寄存器）。branchy 的
    // `if b < 64 {..} else if b < 128 {..} else {..}`：内层两路合成 select 后外层一臂是 icmp + zext + xor + mul + select，
    // 按条数 5 条超额，外层分支留着（随机数据误预测多）
    // 只在臂跳回循环头（目标块在本块之前：回边）时放宽——循环里投机掉分支省的是每圈的误预测；循环外的直线代码照旧按条数
    // （统筹 A/B：不分场合放宽时 branchy 快 7.6%，ryu format64 / hexrt 循环外多出 9 / 10 条，慢 8.4% / 6.7%）
    // 回边：去向是包含本块的自然循环的头（去向支配本块；只看块的先后不可靠，见 deee9ba42）。只在按条数超额时才查支配树
    let region = ssa.block(arm).parent();
    // 除法 / 取余不投机（同 LLVM：TTI 给 fdiv / sdiv / udiv / srem / urem / frem 的代价是 TCC_Expensive，超过 FoldTwoEntryPHINode /
    // SpeculativelyExecuteBB 的阈值）：两臂各一条 fdiv 合成 select 时两条都算，延迟十几拍串在路上。libm atan 的
    // `if ix < 0x3fe60000 { (2x - 1) / (2 + x) } else { (x - 1) / (x + 1) }` 原来两条 fdiv 再 fcsel
    let expensive = |o: OpId| {
        let op = ssa.op(o);
        op.is::<llvm::FDivOp>() || op.is::<llvm::FRemOp>() || op.is::<llvm::SDivOp>() || op.is::<llvm::UDivOp>() || op.is::<llvm::SRemOp>() || op.is::<llvm::URemOp>()
    };
    if ssa.block(arm).ops().take_while(|&o| o != t).any(expensive) {
        return None;
    }
    let strict_cost = ssa.block(arm).ops().take_while(|&o| o != t).count();
    // 查支配树之前先排掉无论回边与否都做不了的臂（下面的循环里同样会失败）：运算总数超过 2 × 预算、扩展 / 截断 / 位转换以外的
    // 超过预算、有带 region 或不纯的运算。纯判断换序，结果不变；免得大函数上每次都重建支配树（regex parse_inner 的 instcombine）
    if strict_cost > SPECULATE_BUDGET {
        let cast = |o: OpId| ssa.op(o).is::<llvm::ZExtOp>() || ssa.op(o).is::<llvm::TruncOp>() || ssa.op(o).is::<llvm::BitcastOp>();
        let ops: Vec<OpId> = ssa.block(arm).ops().take_while(|&o| o != t).collect();
        if ops.len() > 2 * SPECULATE_BUDGET
            || ops.iter().filter(|&&o| !cast(o)).count() > SPECULATE_BUDGET
            || ops.iter().any(|&o| !ssa.op(o).regions().is_empty() || !spec.pure(rw.ctx(), rw.dialects(), ssa, o))
        {
            return None;
        }
    }
    let free_casts = strict_cost > SPECULATE_BUDGET && region.is_some_and(|r| rw.dominators(r).dominates(br.dest, here));
    let ssa = rw.ssa();
    let mut body = Vec::new();
    let mut cost = 0usize;
    for o in ssa.block(arm).ops() {
        if o == t {
            break;
        }
        let free = free_casts && (ssa.op(o).is::<llvm::ZExtOp>() || ssa.op(o).is::<llvm::TruncOp>() || ssa.op(o).is::<llvm::BitcastOp>());
        if (!free && cost == SPECULATE_BUDGET) || body.len() == 2 * SPECULATE_BUDGET || !ssa.op(o).regions().is_empty() || !spec.pure(rw.ctx(), rw.dialects(), ssa, o) {
            return None;
        }
        if !free {
            cost += 1;
        }
        body.push(o);
    }
    Some((body, br.dest, br.dest_operands))
}

/// `cond_br c, ^T, ^F`：两臂都是可推测执行的短块、跳到同一个块（菱形），或一臂跳到另一个后继（三角形）时，
/// 把臂上的运算提到这里，不同的参数用 `llvm.select` 选，换成 `llvm.br`（同 LLVM `FoldTwoEntryPHINode` / `SpeculativelyExecuteBB`）
fn fold_arms(rw: &mut RuleRewriter<'_, '_>, op: OpId, r: &llvm::CondBrOp) -> bool {
    let ssa = rw.ssa();
    let Some(here) = ssa.op(op).parent_block() else { return false };
    if r.true_dest == r.false_dest {
        return false;
    }
    let t = speculable_arm(rw, r.true_dest, here);
    let f = speculable_arm(rw, r.false_dest, here);
    // 菱形：两臂跳同一块；三角形：一臂跳到另一个后继
    let (merge, t_arm, f_arm) = match (&t, &f) {
        (Some(a), Some(b)) if a.1 == b.1 && a.1 != here => (a.1, t.clone(), f.clone()),
        (Some(a), _) if a.1 == r.false_dest => (r.false_dest, t.clone(), None),
        (_, Some(b)) if b.1 == r.true_dest => (r.true_dest, None, f.clone()),
        _ => return false,
    };
    if merge == r.true_dest && t_arm.is_some() || merge == r.false_dest && f_arm.is_some() {
        return false;
    }
    // 臂传给汇合块的值：臂自己的块参数换成传进臂的值（先算好再改 IR）
    let through = |ssa: &StaticSingleAssignment<'_>, arm: BlockId, operands: &[ValueId], vals: &[ValueId]| -> Vec<ValueId> {
        let args = ssa.block(arm).args();
        vals.iter().map(|v| args.iter().position(|a| a == v).and_then(|i| operands.get(i).copied()).unwrap_or(*v)).collect()
    };
    let tv = match &t_arm {
        Some((_, _, vals)) => through(rw.ssa(), r.true_dest, &r.true_dest_operands, vals),
        None => r.true_dest_operands.clone(),
    };
    let fv = match &f_arm {
        Some((_, _, vals)) => through(rw.ssa(), r.false_dest, &r.false_dest_operands, vals),
        None => r.false_dest_operands.clone(),
    };
    if tv.len() != fv.len() {
        return false;
    }
    // 要选的那个块参数在汇合块里决定分支（Option 判别式一类）：留给跳转线程化，不折（折了以后各边传来的常量就丢了）
    let ssa = rw.ssa();
    let margs = ssa.block(merge).args();
    let mterm = ssa.block(merge).last_op();
    let decides = |i: usize| {
        let Some(&a) = margs.get(i) else { return false };
        let Some(t) = mterm else { return false };
        let cond = ssa.op(t).get::<llvm::CondBrOp>().map(|c| c.condition).or_else(|| ssa.op(t).get::<llvm::SwitchOp>().map(|s| s.value));
        cond.is_some_and(|c| c == a || ssa.value(c).defining_op().is_some_and(|d| ssa.op(d).parent_block() == Some(merge) && ssa.op(d).operands().contains(&a)))
    };
    if tv.iter().zip(&fv).enumerate().any(|(i, (a, b))| a != b && decides(i)) {
        return false;
    }
    // 臂的块参数换成传进来的值，运算挪到这里
    let hoist = |rw: &mut RuleRewriter<'_, '_>, arm: BlockId, operands: &[ValueId], body: &[OpId]| {
        let args = rw.ssa().block(arm).args().to_vec();
        for (&a, &v) in args.iter().zip(operands) {
            rw.replace_all_uses(a, v);
        }
        for &o in body {
            rw.move_before(o, op);
        }
    };
    if let Some((body, ..)) = &t_arm {
        hoist(rw, r.true_dest, &r.true_dest_operands, body);
    }
    if let Some((body, ..)) = &f_arm {
        hoist(rw, r.false_dest, &r.false_dest_operands, body);
    }
    let mut merged = Vec::with_capacity(tv.len());
    for (&a, &b) in tv.iter().zip(&fv) {
        if a == b {
            merged.push(a);
            continue;
        }
        let res_id = rw.ssa().value(a).ty();
        merged.push(rw.create_value(&llvm::SelectOp { condition: r.condition, true_value: a, false_value: b, res: res_id, ..Default::default() }, op));
    }
    replace_with_br(rw, op, merge, merged)
}

// ---- llvm.switch ----

/// 一个分支：值、后继、操作数
struct Case {
    value: i64,
    dest: BlockId,
    operands: Vec<ValueId>,
    /// 这个分支的 branch_weights（没有为 `None`）
    weight: Option<i64>,
}

/// `branch_weights` 的各项
fn weights_of(ctx: &Context, a: &Option<Attr>) -> Option<Vec<i64>> {
    Const::ints_of(ctx, *(a.as_ref()?))
}

/// 各项都知道时建 `branch_weights`（同 LLVM MD_prof；有一项不知道就不带，宁缺勿错）
fn make_weights(ctx: &Context, ws: &[Option<i64>]) -> Option<Attr> {
    let ws: Option<Vec<i64>> = ws.iter().copied().collect();
    let ws = ws?;
    Some(ctx.dense_array(32, &ws))
}

fn cases(ctx: &Context, s: &llvm::SwitchOp) -> Option<Vec<Case>> {
    let values = case_values(ctx, &s.case_values)?;
    let sizes = Const::ints_of(ctx, s.case_operand_segments).unwrap_or_default();
    if values.len() != s.case_destinations.len() {
        return None;
    }
    let mut at = 0;
    let mut out = Vec::with_capacity(values.len());
    // branch_weights：缺省在前，各分支依次（同 LLVM）
    let ws = weights_of(ctx, &s.branch_weights).filter(|w| w.len() == values.len() + 1);
    for (i, (&dest, value)) in s.case_destinations.iter().zip(values).enumerate() {
        let n = sizes.get(i).copied().unwrap_or(0) as usize;
        let weight = ws.as_ref().map(|w| w[i + 1]);
        out.push(Case { value, dest, operands: s.case_operands.get(at..at + n)?.to_vec(), weight });
        at += n;
    }
    Some(out)
}

/// 按分支新建 `llvm.switch`（只保留 `keep` 里的分支，各分支可换去向）
fn rebuild(rw: &mut RuleRewriter<'_, '_>, root: OpId, s: &llvm::SwitchOp, default: (BlockId, Vec<ValueId>), dw: Option<i64>, cs: Vec<Case>) -> bool {
    let ctx = rw.ctx();
    if cs.is_empty() {
        return replace_with_br(rw, root, default.0, default.1);
    }
    let ty = rw.ssa().value(s.value).ty();
    let vs: Vec<alloc::string::String> = cs.iter().map(|c| alloc::format!("{}", c.value)).collect();
    let case_values = Some(AttrData::Builtin {
        name: ctx.sym("dense"),
        body: ctx.sym(&alloc::format!("<[{}]>", vs.join(", "))),
        ty: Some(mlirformat::Cursor::fixed_type(ctx, &alloc::format!("vector<{}x{}>", vs.len(), Printer::type_text(ctx, ty)))),
    });
    let sizes: Vec<usize> = cs.iter().map(|c| c.operands.len()).collect();
    let mut ws = alloc::vec![dw];
    ws.extend(cs.iter().map(|c| c.weight));
    let mut n = llvm::SwitchOp {
        branch_weights: make_weights(ctx, &ws),
        value: s.value,
        default_destination: default.0,
        default_operands: default.1,
        case_values: case_values.map(|a| ctx.attr(a)),
        case_operand_segments: ctx.dense_array(32, &sizes),
        ..Default::default()
    };
    for c in cs {
        n.case_destinations.push(c.dest);
        n.case_operands.extend(c.operands);
    }
    rw.create(&n, root);
    rw.replace(root, &[]);
    true
}

struct Switch;

impl<'a> Rule<'a> for Switch {
    type Root = llvm::SwitchOp;

    fn rewrite(&self, r: &llvm::SwitchOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let Some(all) = cases(ctx, r) else { return false };
        let own = ssa.op(op).parent_block();
        // 缺省去向的 branch_weights（与默认分支相同而去掉的分支并进来：权重相加，同 LLVM）
        let mut dw: Option<i64> = weights_of(ctx, &r.branch_weights).filter(|w| w.len() == all.len() + 1).map(|w| w[0]);
        // 值是常量：跳到对应分支
        if let Some(k) = ssa.const_int(r.value) {
            let w = Shaped::int_width_of(ssa.value(r.value).ty(), ctx).map_or(64, |(w, _)| w);
            let m = |x: i64| if w >= 64 { x as u64 } else { (x as u64) & ((1u64 << w) - 1) };
            return match all.into_iter().find(|c| Some(m(c.value)) == k.as_u64()) {
                Some(c) => replace_with_br(rw, op, c.dest, c.operands),
                None => replace_with_br(rw, op, r.default_destination, r.default_operands.clone()),
            };
        }
        // 值是两个常量的 select：按条件直接 cond_br 到两个常量对应的去向
        if let Some(sel) = ssa.value(r.value).defining::<llvm::SelectOp>()
            && let (Some(t), Some(f)) = (ssa.const_int(sel.true_value), ssa.const_int(sel.false_value))
        {
            let w = Shaped::int_width_of(ssa.value(r.value).ty(), ctx).map_or(64, |(w, _)| w);
            let m = |x: i64| if w >= 64 { x as u64 } else { (x as u64) & ((1u64 << w) - 1) };
            let pick = |k: &ApInt| match all.iter().find(|c| Some(m(c.value)) == k.as_u64()) {
                Some(c) => (c.dest, c.operands.clone()),
                None => (r.default_destination, r.default_operands.clone()),
            };
            let ((td, tops), (fd, fops)) = (pick(&t), pick(&f));
            // 两个去向各自的权重：对应分支的（没对上分支的是缺省的）；两个常量落到同一分支时那一项各算一次（拿不准，按 LLVM 不细分）
            let weight = |k: &ApInt| match all.iter().find(|c| Some(m(c.value)) == k.as_u64()) {
                Some(c) => c.weight,
                None => dw,
            };
            let branch_weights = if t == f { None } else { make_weights(ctx, &[weight(&t), weight(&f)]) };
            let n = llvm::CondBrOp { condition: sel.condition, branch_weights, true_dest: td, true_dest_operands: tops, false_dest: fd, false_dest_operands: fops, ..Default::default() };
            rw.create(&n, op);
            rw.erase(op);
            return true;
        }
        let n = all.len();
        // 去掉与默认分支相同的分支；越过空转后继
        let mut changed = false;
        let mut kept = Vec::with_capacity(n);
        for mut c in all {
            if c.dest == r.default_destination && c.operands == r.default_operands {
                changed = true;
                dw = dw.zip(c.weight).map(|(a, b)| a + b);
                continue;
            }
            if let Some((d, ops)) = collapse(rw.ssa(), c.dest, &c.operands) {
                (c.dest, c.operands) = (d, ops);
                changed = true;
            }
            // 这条边传的常量定下了去向末尾 cond_br 的条件：直接接到 cond_br 的去向（同 cond_br 的线程化）
            if let Some((d, ops)) = (Some(c.dest) != own).then(|| thread_const(rw, c.dest, &c.operands)).flatten() {
                (c.dest, c.operands) = (d, ops);
                changed = true;
            }
            kept.push(c);
        }
        let mut default = match collapse(rw.ssa(), r.default_destination, &r.default_operands) {
            Some(x) => {
                changed = true;
                x
            }
            None => (r.default_destination, r.default_operands.clone()),
        };
        if let Some(x) = (Some(default.0) != own).then(|| thread_const(rw, default.0, &default.1)).flatten() {
            default = x;
            changed = true;
        }
        let ssa = rw.ssa();
        // 默认分支走不到（只有 `llvm.unreachable`）：各分支跳同一块、参数要么相同要么就是分支值时直接跳过去，
        // 否则最后一个分支当默认分支
        if is_unreachable(ssa, default.0) && !kept.is_empty() {
            if let Some(ops) = forwarded(ssa, r.value, &kept) {
                return replace_with_br(rw, op, kept[0].dest, ops);
            }
            if let Some(last) = kept.pop() {
                default = (last.dest, last.operands);
                dw = last.weight;
                changed = true;
            }
        }
        // 只剩一个分支：换成 icmp eq + cond_br（同 LLVM SimplifyCFG），之后 cond_br 的线程化 / 折成 select 都能用上。
        // 值取决于本块的块参数时不换：留给前驱的 switch 线程化（[`thread_switch`] 认的是 switch）
        if let [c] = &kept[..]
            && !on_own_args(ssa, op, r.value)
        {
            let ty_id = ssa.value(r.value).ty();
            let ty = ssa.value(r.value).ty();
            let k = rw.create_value(&llvm::ConstantOp { value: ctx.attr(AttrData::int((c.value) as i128, Some(ty))), res: ty_id, ..Default::default() }, op);
            let cmp = rw.create_value(&llvm::ICmpOp { lhs: r.value, rhs: k, predicate: llvm::ICmpPredicate::Eq, res: mlircontext::Ty::I1, ..Default::default() }, op);
            let n = llvm::CondBrOp { condition: cmp, branch_weights: make_weights(ctx, &[c.weight, dw]), true_dest: c.dest, true_dest_operands: c.operands.clone(), false_dest: default.0, false_dest_operands: default.1, ..Default::default() };
            rw.create(&n, op);
            rw.erase(op);
            return true;
        }
        if changed || kept.is_empty() {
            return rebuild(rw, op, r, default, dw, kept);
        }
        // 去向的实参是后继里算的：给一条边复制一份后继
        if Some(default.0) != own
            && let Some(e) = thread_dup(rw, default.0, &default.1)
        {
            return rebuild(rw, op, r, e, dw, kept);
        }
        for i in 0..kept.len() {
            if Some(kept[i].dest) != own
                && let Some((d, ops)) = thread_dup(rw, kept[i].dest, &kept[i].operands)
            {
                (kept[i].dest, kept[i].operands) = (d, ops);
                return rebuild(rw, op, r, default, dw, kept);
            }
        }
        if forward_tag_args(rw, op, r) {
            return true;
        }
        uniform_successors(rw, op)
    }
}

/// 按块参数（Option / Result 的判别式）分支的 `llvm.switch`：某个去向只有这一条入边、直接用了本块的别的块参数
/// （载荷）时，给去向加同类型的块参数、由这条边传入，去向里的用处改用新参数（同 LLVM 跳转线程化前的 phi 改写）。
/// 之后前驱传常量判别式时 [`thread_switch`] 才能把边直接改到去向（否则去向用着本块的参数，改道后本块不再支配它）
fn forward_tag_args(rw: &mut RuleRewriter<'_, '_>, op: OpId, r: &llvm::SwitchOp) -> bool {
    let ssa = rw.ssa();
    let Some(own) = ssa.op(op).parent_block() else { return false };
    // 入口块没有前驱可线程化：不必改写
    if ssa.block(own).preds().is_empty() || !matches!(ssa.value(r.value).def(), Def::Arg(b, _) if b == own) {
        return false;
    }
    let args = ssa.block(own).args().to_vec();
    let succs = ssa.op(op).successors().to_vec();
    for (k, &d) in succs.iter().enumerate() {
        if d == own || ssa.block(d).preds().len() != 1 || succs.iter().filter(|&&x| x == d).count() != 1 {
            continue;
        }
        // 去向里直接用到的本块参数（判别式本身不算，线程化后它在去向里是常量也照样正确，但多传一个没必要）
        let used: Vec<ValueId> = args.iter().copied().filter(|&a| a != r.value && ssa.value(a).uses().iter().any(|u| ssa.op(u.op).parent_block() == Some(d))).collect();
        if used.is_empty() {
            continue;
        }
        let Some(mut ops) = rw.behaviors().branch().operands(ssa, op, k) else { continue };
        let uses: Vec<(ValueId, Vec<(OpId, usize)>)> = used
            .iter()
            .map(|&a| (a, ssa.value(a).uses().iter().filter(|u| ssa.op(u.op).parent_block() == Some(d)).map(|u| (u.op, u.index as usize)).collect()))
            .collect();
        for (a, us) in uses {
            let ty = rw.ssa().value(a).ty();
            let n = rw.add_arg(d, ty);
            for (o, i) in us {
                rw.set_operand(o, i, n);
            }
            ops.push(a);
        }
        return rw.set_branch_operands(op, k, ops);
    }
    false
}

/// 条件跳转 `t` 的条件、真去向与实参、假去向与实参：按字段直接读，不转整个结构体（分支权重、循环标注等属性不用拷）
fn cond_br<'s>(ssa: &'s StaticSingleAssignment<'_>, t: OpId) -> Option<(ValueId, BlockId, &'s [ValueId], BlockId, &'s [ValueId])> {
    use llvm::CondBrOp as C;
    Some((C::condition_of(ssa, t)?, C::true_dest_of(ssa, t)?, C::true_dest_operands_of(ssa, t)?, C::false_dest_of(ssa, t)?, C::false_dest_operands_of(ssa, t)?))
}

#[cfg(test)]
mod tests {
    use mlircontext::StaticSingleAssignment;
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use crate::{InstCombine, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(InstCombine::new()).run(&crate::test_exec(), &ds, &crate::Behaviors::upstream(&ds), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
    }

    /// 判循环头：`src` 里第一个函数的各块，按次序；`cut` 块的终结符先删掉
    fn loop_heads(src: &str, cut: Option<usize>) -> Vec<bool> {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        crate::analysis::Shared::over(&mut ssa, &ds, &crate::Behaviors::upstream(&ds), |rw| {
            let f = rw.ssa().block(rw.ssa().cfg().top()).first_op().unwrap();
            let blocks = rw.ssa().region(rw.ssa().op(f).regions()[0]).blocks().to_vec();
            let mut rw = rw.tracked();
            let heads = |rw: &mut crate::RuleRewriter<'_, '_>| blocks.iter().map(|&b| super::loop_header(rw, b)).collect::<Vec<_>>();
            let before = heads(&mut rw);
            let Some(c) = cut else { return before };
            let t = rw.ssa().block(blocks[c]).last_op().unwrap();
            rw.erase(t);
            heads(&mut rw)
        })
    }

    /// 回边的去向、自环、有走不到的前驱的块是循环头，其余不是；改了控制流再问，答的是改过之后的
    #[test]
    fn loop_header_cases() {
        let src = "llvm.func @f(%c: i1) {
  llvm.br ^bb1
^bb1:
  llvm.cond_br %c, ^bb2, ^bb3
^bb2:
  llvm.br ^bb3
^bb3:
  llvm.return
^bb4:
  llvm.br ^bb5
^bb5:
  llvm.br ^bb3
}
";
        assert_eq!(loop_heads(src, None), [false, false, false, true, false, true]);
        assert_eq!(loop_heads(src, Some(5)), [false, false, false, false, false, true], "bb3 的前驱都走得到了");
        assert_eq!(loop_heads(src, Some(1)), [false, false, false, true, false, true], "bb2 没有前驱了");
        let src = "llvm.func @f(%c: i1) {
  llvm.br ^bb1
^bb1:
  llvm.cond_br %c, ^bb2, ^bb3
^bb2:
  llvm.cond_br %c, ^bb2, ^bb1
^bb3:
  llvm.return
}
";
        assert_eq!(loop_heads(src, None), [false, true, true, false]);
        assert_eq!(loop_heads(src, Some(2)), [false, false, false, false]);
    }

    /// 不经过它从入口走得到的块超过 [`LOOP_WALK`](super::LOOP_WALK) 个时当作是循环头，刚好这么多个时不是
    #[test]
    fn loop_header_walk_limit() {
        for (n, want) in [(super::LOOP_WALK, false), (super::LOOP_WALK + 1, true)] {
            // n 块的链，末块之后是要问的块
            let mut src = alloc::string::String::from("llvm.func @f() {\n");
            for i in 1..=n {
                src += &alloc::format!("  llvm.br ^bb{i}\n^bb{i}:\n");
            }
            src += "  llvm.return\n}\n";
            assert_eq!(loop_heads(&src, None).last(), Some(&want), "{n}");
        }
    }

    /// serde_json 跳空白：switch 的缺省边给只有这一个前驱的块传常量 true，块里 `xor %arg, true` 再分支：块参数换成常量后
    /// xor 折成 false，分支折成直接跳
    #[test]
    fn switch_single_pred_const_arg() {
        let src = r#"llvm.func @g()
llvm.func @h()
llvm.func @f(%b: i8) {
  %t = llvm.mlir.constant(true) : i1
  llvm.switch %b : i8, ^bb2(%t : i1) [
    32: ^bb1,
    10: ^bb1
  ]
^bb1:
  llvm.call @g() : () -> ()
  llvm.return
^bb2(%x: i1):
  %y = llvm.xor %x, %t : i1
  llvm.cond_br %y, ^bb3, ^bb4
^bb3:
  llvm.call @g() : () -> ()
  llvm.return
^bb4:
  llvm.call @h() : () -> ()
  llvm.return
}
"#;
        let out = run(src);
        assert!(!out.contains("llvm.xor") && !out.contains("llvm.cond_br"), "{out}");
    }

    /// serde_json 的数字判断：peek 的 Option<u8> 空的那条路传（0，poison）、有的那条传（1，字节），合流后判
    /// `trunc(标志) && 字节 − '0' < 10`。空的那条边上载荷算不出，但 and 的一边是 0，条件定为假：线程化到假的去向，
    /// 合流块只剩一个前驱、标志成常量 1，trunc / and 都折掉
    #[test]
    fn thread_and_with_false_side() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %i: i64, %n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i8) : i8
  %c1 = llvm.mlir.constant(1 : i8) : i8
  %pz = llvm.mlir.poison : i8
  %m48 = llvm.mlir.constant(-48 : i8) : i8
  %c10 = llvm.mlir.constant(10 : i8) : i8
  %r0 = llvm.mlir.constant(0 : i64) : i64
  %r1 = llvm.mlir.constant(1 : i64) : i64
  %has = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %has, ^bb1, ^bb2(%c0, %pz : i8, i8)
^bb1:
  %a = llvm.getelementptr %p[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i8
  %b = llvm.load %a : !llvm.ptr -> i8
  llvm.br ^bb2(%c1, %b : i8, i8)
^bb2(%t: i8, %x: i8):
  %tb = llvm.trunc %t : i8 to i1
  %d = llvm.add %x, %m48 : i8
  %ok = llvm.icmp "ult" %d, %c10 : i8
  %c = llvm.and %tb, %ok : i1
  llvm.cond_br %c, ^bb3, ^bb4
^bb3:
  llvm.return %r1 : i64
^bb4:
  llvm.return %r0 : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.trunc") && !got.contains("llvm.and"), "{got}");
    }

    /// hashbrown 探测：命中传 (1, 下标)、落空传 (0, _) 给汇合块，汇合块判标志、命中的去向用着汇合块的下标参数：
    /// 下标改由边传入去向，命中那条边直接改到去向（不再经过汇合块判标志）
    /// branchy：一臂是 icmp + zext + xor + mul + select（扩展不计数，4 条），两臂合成 select、分支去掉
    #[test]
    fn speculate_arm_with_free_zext() {
        // 两臂跳回循环头（回边）：扩展不计数，合成 select；同样的两臂向前汇合（循环外直线代码）：照旧按条数，不合
        let body = |merge_back: bool| {
            let (tail, ret) = if merge_back { ("^bb1(%v, %i2 : i64, i64)", "") } else { ("^bb5(%v : i64)", "^bb5(%r: i64):\n  llvm.return %r : i64\n") };
            let tail_a = if merge_back { "^bb1(%a, %i2 : i64, i64)" } else { "^bb5(%a : i64)" };
            alloc::format!(
                r#"llvm.func @f(%s0: i64, %b: i8, %n: i64) -> i64 {{
  %c64 = llvm.mlir.constant(64 : i8) : i8
  %c128 = llvm.mlir.constant(-128 : i8) : i8
  %c3 = llvm.mlir.constant(3 : i64) : i64
  %z = llvm.mlir.constant(0 : i64) : i64
  %one = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%s0, %z : i64, i64)
^bb1(%s: i64, %i: i64):
  %c = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %c, ^bb2, ^bb6
^bb2:
  %i2 = llvm.add %i, %one : i64
  %lt = llvm.icmp "ult" %b, %c64 : i8
  llvm.cond_br %lt, ^bb3, ^bb4
^bb3:
  %a = llvm.add %s, %c3 : i64
  llvm.br {tail_a}
^bb4:
  %l2 = llvm.icmp "ult" %b, %c128 : i8
  %zb = llvm.zext %b : i8 to i64
  %x = llvm.xor %s, %zb : i64
  %m = llvm.mul %s, %c3 : i64
  %v = llvm.select %l2, %x, %m : i1, i64
  llvm.br {tail}
{ret}^bb6:
  llvm.return %s : i64
}}
"#
            )
        };
        let got = run(&body(true));
        assert_eq!(got.matches("llvm.cond_br").count(), 1, "回边上合成 select：{got}");
        let got = run(&body(false));
        assert!(got.matches("llvm.cond_br").count() >= 2, "向前汇合不放宽：{got}");
    }

    #[test]
    fn forward_then_thread_flag() {
        // 两个前驱都以 cond_br 结尾（探测循环里的命中 / 落空判断），另一边去 ^bb6
        let src = r#"llvm.func @g(i64)
llvm.func @f(%a: i1, %b: i1, %i: i64, %n: i64) {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.cond_br %a, ^bb4, ^bb5
^bb4:
  llvm.cond_br %b, ^bb1(%c1, %i : i64, i64), ^bb6
^bb5:
  llvm.cond_br %b, ^bb1(%c0, %n : i64, i64), ^bb6
^bb6:
  llvm.return
^bb1(%flag: i64, %idx: i64):
  %z = llvm.icmp "eq" %flag, %c0 : i64
  llvm.cond_br %z, ^bb3, ^bb2
^bb2:
  llvm.call @g(%idx) : (i64) -> ()
  llvm.return
^bb3:
  llvm.return
}
"#;
        let got = run(src);
        // 不再有按标志判断的 icmp
        assert!(!got.contains("llvm.icmp"), "{got}");
        assert!(got.contains("llvm.call @g(%arg2)"), "{got}");
    }

    /// 汇合块按入边传的常量判别式 select 出要传的值再分支（GenericShunt::next 的 Option<Result>）：传常量那条边
    /// 复制一份汇合块，复制品直接跳到去向、传的就是参数本身（汇合块只剩另一条入边）
    #[test]
    fn thread_by_duplication() {
        let src = r#"llvm.func @g(i64)
llvm.func @f(%a: i1, %x: i64, %y: i64) {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c7 = llvm.mlir.constant(7 : i64) : i64
  llvm.cond_br %a, ^bb1(%c1, %x : i64, i64), ^bb2
^bb2:
  %t = llvm.add %y, %c1 : i64
  llvm.br ^bb1(%t, %y : i64, i64)
^bb1(%f: i64, %v: i64):
  %z = llvm.icmp "eq" %f, %c0 : i64
  %s = llvm.select %z, %c7, %v : i1, i64
  llvm.cond_br %z, ^bb3, ^bb4(%s : i64)
^bb3:
  llvm.return
^bb4(%q: i64):
  llvm.call @g(%q) : (i64) -> ()
  llvm.return
}
"#;
        let got = run(src);
        // 传 1 的那条边：复制品里条件定为假，直接带着 %x 跳到 ^bb4
        assert!(got.contains("(%arg1 : i64)"), "{got}");
        assert_eq!(got.matches("llvm.icmp \"eq\"").count(), 1, "原来的汇合块还在、复制品里的比较折掉了：{got}");
    }

    /// 切片迭代器：next = done ? p : p + 4，回边（!done 那边）传的就是 p + 4，出口那边传的就是 p
    #[test]
    fn select_on_branch_condition() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> !llvm.ptr {
  llvm.br ^bb1(%p : !llvm.ptr)
^bb1(%q: !llvm.ptr):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  %q4 = llvm.getelementptr %q[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %next = llvm.select %done, %q, %q4 : i1, !llvm.ptr
  llvm.cond_br %done, ^bb2(%next : !llvm.ptr), ^bb1(%next : !llvm.ptr)
^bb2(%r: !llvm.ptr):
  llvm.return %r : !llvm.ptr
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.select"), "两条边各取一臂，select 没人用了：{got}");
    }

    /// bsearch 建表（iter_mut().enumerate()）：头里 next = done ? p : p + 4、cur = done ? null : p，循环体（只能从
    /// !done 那边进来）用的就是 p + 4 与 p
    #[test]
    fn select_known_in_body() {
        let src = r#"llvm.func @g(!llvm.ptr)
llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) {
  %null = llvm.mlir.zero : !llvm.ptr
  llvm.br ^bb1(%p : !llvm.ptr)
^bb1(%q: !llvm.ptr):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  %q4 = llvm.getelementptr %q[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %cur = llvm.select %done, %null, %q : i1, !llvm.ptr
  %next = llvm.select %done, %q, %q4 : i1, !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  llvm.call @g(%cur) : (!llvm.ptr) -> ()
  llvm.br ^bb1(%next : !llvm.ptr)
^bb3:
  llvm.return
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.select"), "{got}");
    }

    /// 判数字 `b'0' <= c && c <= b'9'`：两个 cond_br 共用"不是数字"那个去向，合成一个 cond_br (c >= 48 && c <= 57)
    #[test]
    fn fold_to_common_dest_and() {
        let src = r#"llvm.func @g()
llvm.func @h()
llvm.func @f(%c: i8) {
  %lo = llvm.mlir.constant(48 : i8) : i8
  %hi = llvm.mlir.constant(57 : i8) : i8
  %a = llvm.icmp "uge" %c, %lo : i8
  llvm.cond_br %a, ^bb1, ^bb3
^bb1:
  %b = llvm.icmp "ule" %c, %hi : i8
  llvm.cond_br %b, ^bb2, ^bb3
^bb2:
  llvm.call @g() : () -> ()
  llvm.return
^bb3:
  llvm.call @h() : () -> ()
  llvm.return
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.cond_br").count(), 1, "{got}");
    }

    /// `x.is_nan() || y.is_nan()` 成一次比较；第二个不是判 NaN 的浮点比较不合并
    #[test]
    fn nan_tests_share_one_compare() {
        let src = |second: &str| {
            alloc::format!(
                r#"llvm.func @g()
llvm.func @h()
llvm.func @f(%x: f64, %y: f64) {{
  %a = llvm.fcmp "une" %x, %x : f64
  llvm.cond_br %a, ^bb2, ^bb1
^bb1:
  %b = llvm.fcmp {second} : f64
  llvm.cond_br %b, ^bb2, ^bb3
^bb2:
  llvm.call @g() : () -> ()
  llvm.return
^bb3:
  llvm.call @h() : () -> ()
  llvm.return
}}
"#
            )
        };
        let got = run(&src(r#""une" %y, %y"#));
        assert_eq!((got.matches("llvm.fcmp").count(), got.matches("llvm.cond_br").count()), (1, 1), "{got}");
        assert!(got.contains(r#"llvm.fcmp "ord""#) || got.contains(r#"llvm.fcmp "uno""#), "{got}");
        let kept = run(&src(r#""olt" %y, %x"#));
        assert_eq!((kept.matches("llvm.fcmp").count(), kept.matches("llvm.cond_br").count()), (2, 2), "{kept}");
    }

    /// Range::next 的 select 在 if 两支汇合后的回边块里：回边块两个前驱都来自头的真边，next 就是 i + 1
    #[test]
    fn select_known_after_diamond() {
        let src = r#"llvm.func @g(i64)
llvm.func @h(i64)
llvm.func @f(%n: i64, %c: i1) {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%c0 : i64)
^bb1(%i: i64):
  %lt = llvm.icmp "ult" %i, %n : i64
  %i1 = llvm.add %i, %c1 : i64
  %next = llvm.select %lt, %i1, %i : i1, i64
  llvm.cond_br %lt, ^bb2, ^bb5
^bb2:
  llvm.cond_br %c, ^bb3, ^bb4
^bb3:
  llvm.call @g(%i) : (i64) -> ()
  llvm.br ^bb6
^bb4:
  llvm.call @h(%i) : (i64) -> ()
  llvm.br ^bb6
^bb6:
  llvm.br ^bb1(%next : i64)
^bb5:
  llvm.return
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.select"), "汇合块从两支来、两支都来自头的真边：{got}");
    }

    /// bsearch 的 `if let Ok(i) = .. { s += i } else { s ^= 1 }`：两臂各一条纯运算、跳回同一个循环头（循环头另有入口边）→
    /// 提上来，传回的累加值用 select 选，不再分支（同 LLVM FoldTwoEntryPHINode）
    #[test]
    fn diamond_to_select() {
        let src = r#"llvm.func @f(%n: i64, %x: i64, %k: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%s: i64, %i: i64):
  %done = llvm.icmp "uge" %i, %n : i64
  llvm.cond_br %done, ^bb5, ^bb2
^bb2:
  %eq = llvm.icmp "eq" %x, %i : i64
  %i1 = llvm.add %i, %c1 : i64
  llvm.cond_br %eq, ^bb3(%k : i64), ^bb4
^bb3(%v: i64):
  %a = llvm.add %s, %v : i64
  llvm.br ^bb1(%a, %i1 : i64, i64)
^bb4:
  %b = llvm.xor %s, %c1 : i64
  llvm.br ^bb1(%b, %i1 : i64, i64)
^bb5:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(got.contains("llvm.select"), "{got}");
        assert_eq!(got.matches("llvm.cond_br").count(), 1, "{got}");
    }

    /// 只剩一个分支的 switch → icmp eq + cond_br
    #[test]
    fn single_case_switch() {
        let src = r#"llvm.func @f(%x: i8) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c7 = llvm.mlir.constant(7 : i64) : i64
  llvm.switch %x : i8, ^bb2 [
    3: ^bb1
  ]
^bb1:
  "llvm.intr.trap"() : () -> ()
  llvm.return %c7 : i64
^bb2:
  llvm.return %c0 : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.switch") && got.contains("llvm.icmp \"eq\"") && got.contains("llvm.cond_br"), "{got}");
    }

    /// hashbrown 的探测：BitMask 非零判断 `select(x <= 0, x, 1)` 上的 switch → cond_br；Option<usize>（判别式, 载荷）
    /// 作块参数、下一块按判别式 switch 且去向用载荷：载荷先改由去向的块参数传入，再把传常量判别式的边直接线程化到去向
    #[test]
    fn bitmask_option_threaded() {
        let src = r#"llvm.func @f(%x: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %z = llvm.icmp "ule" %x, %c0 : i64
  %s = llvm.select %z, %x, %c1 : i1, i64
  llvm.switch %s : i64, ^bb1(%c0, %c0 : i64, i64) [
    1: ^bb2
  ]
^bb2:
  %t = "llvm.intr.cttz"(%x) <{is_zero_poison = true}> : (i64) -> i64
  llvm.br ^bb1(%c1, %t : i64, i64)
^bb1(%tag: i64, %v: i64):
  llvm.switch %tag : i64, ^bb4 [
    1: ^bb3
  ]
^bb3:
  %r = llvm.add %v, %c1 : i64
  llvm.return %r : i64
^bb4:
  llvm.return %c0 : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.switch") && !got.contains("llvm.select"), "{got}");
    }

    /// 切片迭代器的 Option<&T>（sha1 的 words.iter_mut().enumerate()）：到头时传空指针给下一块判空、判空后另一路还用这个指针——
    /// 传空指针的那条边直接线程化到出口（判空块与出口都不是循环头）
    #[test]
    fn option_ptr_niche_threaded() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i32 {
  %null = llvm.mlir.zero : !llvm.ptr
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %z = llvm.mlir.constant(0 : i32) : i32
  llvm.br ^bb1(%p, %z : !llvm.ptr, i32)
^bb1(%q: !llvm.ptr, %s: i32):
  %end = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %end, ^bb3(%null, %q : !llvm.ptr, !llvm.ptr), ^bb2
^bb2:
  %n = llvm.getelementptr %q[4] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb3(%q, %n : !llvm.ptr, !llvm.ptr)
^bb3(%x: !llvm.ptr, %nx: !llvm.ptr):
  %xi = llvm.ptrtoint %x : !llvm.ptr to i64
  %none = llvm.icmp "eq" %xi, %c0 : i64
  llvm.cond_br %none, ^bb4, ^bb5
^bb5:
  %v = llvm.load %x : !llvm.ptr -> i32
  %s2 = llvm.add %s, %v : i32
  llvm.br ^bb1(%nx, %s2 : !llvm.ptr, i32)
^bb4:
  llvm.return %s : i32
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.mlir.zero"), "空指针那条边应直接到出口：{got}");
    }

    /// branch_weights 跟着改写走（同 LLVM MD_prof）：去向与缺省相同的分支并进缺省（权重相加），只剩一个分支换成
    /// icmp eq + cond_br 时权重是 [分支, 缺省]
    #[test]
    fn switch_weights_follow() {
        let src = r#"llvm.func @f(%x: i32, %a: i64, %b: i64) -> i64 {
  llvm.switch %x : i32, ^d [
    1: ^one,
    2: ^d
  ] {branch_weights = array<i32: 10, 70, 20>}
^one:
  llvm.return %a : i64
^d:
  llvm.return %b : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.switch"), "{got}");
        assert!(got.contains("weights([70, 30])"), "分支 70、缺省 10 + 20：{got}");
    }

    /// 默认分支走不到：只是把分支值传下去的 switch 直接跳；别的 switch 最后一个分支当默认分支
    #[test]
    fn switch_unreachable_default() {
        let src = r#"llvm.func @f(%x: i64, %y: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.switch %x : i64, ^bb1 [
    0: ^bb2(%c0, %y : i64, i64),
    1: ^bb2(%c1, %y : i64, i64)
  ]
^bb1:
  llvm.unreachable
^bb2(%a: i64, %b: i64):
  llvm.switch %a : i64, ^bb1 [
    0: ^bb3,
    1: ^bb4
  ]
^bb3:
  llvm.return %b : i64
^bb4:
  llvm.return %a : i64
}
"#;
        // 两个分支各自跳走、默认分支走不到：最后剩 `%arg0 == 0` 一个条件（同 LLVM：单分支的 switch 换成 icmp eq + cond_br），
        // 去向不带块参数，直接返回各自的值
        let got = run(src);
        assert!(!got.contains("llvm.switch") && !got.contains("llvm.unreachable"), "{got}");
        assert!(got.contains("llvm.icmp \"eq\" %arg0") && got.contains("llvm.cond_br"), "{got}");
        assert!(got.contains("llvm.return %arg1 : i64") && got.contains("llvm.return %arg0 : i64") && !got.contains("^bb1("), "{got}");
    }

    /// 条件由前驱传来的值决定（regex 的 epsilon_closure）：传常量的直接跳到去向，传 `zext x` 的在前驱里按 `x` 分支
    #[test]
    fn thread_switch_on_tag() {
        // hex 解码里 Result 判别值的样子：前驱传 0 / -1，合流块算 tag + 1 ≤ 0 ? tag + 1 : 1 再 switch；
        // 块参数 %v 还在 ^bb4 里用（^bb4 只能经 ^bb3 到达），传 -1 的前驱可以直接跳 ^bb5
        let src = r#"llvm.func @f(%c: i1, %x: i64, %y: i64) -> i64 {
  %m1 = llvm.mlir.constant(-1 : i32) : i32
  %z = llvm.mlir.constant(0 : i32) : i32
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.br ^bb3(%z, %x : i32, i64)
^bb2:
  llvm.br ^bb3(%m1, %y : i32, i64)
^bb3(%t: i32, %v: i64):
  %one = llvm.mlir.constant(1 : i32) : i32
  %a = llvm.add %t, %one : i32
  %le = llvm.icmp "ule" %a, %z : i32
  %w = llvm.zext %a : i32 to i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %s = llvm.select %le, %w, %c1 : i1, i64
  llvm.switch %s : i64, ^bb4 [
    0: ^bb5
  ]
^bb4:
  llvm.return %v : i64
^bb5:
  llvm.return %y : i64
}
"#;
        let got = run(src);
        // 传 -1 的边直接接到出口 ^bb5；传 0 的边去向（^bb4）用到块参数 %v：先把 %v 改由边传入 ^bb4 再改道
        // （forward_then_thread），合流块与 switch 都没了，按 %c 直接分到两个 return
        assert!(!got.contains("llvm.switch") && !got.contains("llvm.icmp"), "{got}");
        assert!(got.contains("llvm.cond_br %arg0, ^bb1, ^bb2") && got.contains("llvm.return %arg1 : i64") && got.contains("llvm.return %arg2 : i64"), "{got}");
    }

    /// sha1 取数据循环的样子：空指针传进 Option 的 niche 块参数，块里 switch(select(ptrtoint p ≤ 0, …))；
    /// 传 null 的边直接接到出口
    #[test]
    fn thread_switch_on_null() {
        let src = r#"llvm.func @f(%c: i1, %p: !llvm.ptr) -> i64 {
  %null = llvm.mlir.zero : !llvm.ptr
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c7 = llvm.mlir.constant(7 : i64) : i64
  llvm.cond_br %c, ^bba, ^bbb
^bba:
  llvm.br ^bb1(%null : !llvm.ptr)
^bbb:
  llvm.br ^bb1(%p : !llvm.ptr)
^bb1(%q: !llvm.ptr):
  %i = llvm.ptrtoint %q : !llvm.ptr to i64
  %le = llvm.icmp "ule" %i, %c0 : i64
  %s = llvm.select %le, %i, %c1 : i1, i64
  llvm.switch %s : i64, ^bb3 [
    0: ^bb2
  ]
^bb2:
  llvm.return %c7 : i64
^bb3:
  %v = llvm.load %q : !llvm.ptr -> i64
  llvm.return %v : i64
}
"#;
        let got = run(src);
        // 传 null 的那条边改道后空指针不再有人用
        assert!(!got.contains("llvm.mlir.zero"), "{got}");
    }

    /// 跳转线程（FoldCondBranchOnValueKnownInPredecessor）：c 为假时汇合块的条件已知为真（常量 1 截成 i1），c 为真时是
    /// trunc (zext d) = d；两条去向又共用出口，合成一个分支：只有 c && !d 时返回 y（同 LLVM FoldBranchToCommonDest）
    /// 汇合块里夹着 lifetime.end 也照样线程化（regex epsilon_closure 的样子）：两个前驱各传常量，汇合块只有 trunc、
    /// lifetime.end、cond_br——两条边都直接改到去向，i8 标志块参数没了
    #[test]
    fn thread_past_lifetime_end() {
        let src = r#"llvm.func @g()
llvm.func @f(%c: i1, %p: !llvm.ptr, %x: i64, %y: i64) -> i64 {
  %z = llvm.mlir.constant(0 : i8) : i8
  %o = llvm.mlir.constant(1 : i8) : i8
  llvm.cond_br %c, ^bb1(%z : i8), ^bb2
^bb2:
  llvm.call @g() : () -> ()
  llvm.br ^bb1(%o : i8)
^bb1(%f: i8):
  %b = llvm.trunc %f : i8 to i1
  llvm.intr.lifetime.end %p : !llvm.ptr
  llvm.cond_br %b, ^bb3, ^bb4
^bb3:
  llvm.return %x : i64
^bb4:
  llvm.return %y : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.trunc") && !got.contains(": i8)"), "两条边都绕过汇合块：{got}");
    }

    #[test]
    fn thread_known_condition() {
        let src = r#"llvm.func @f(%c: i1, %d: i1, %x: i64, %y: i64) -> i64 {
  %t = llvm.mlir.constant(1 : i8) : i8
  llvm.cond_br %c, ^bb1, ^bb2(%t : i8)
^bb1:
  %z = llvm.zext %d : i1 to i8
  llvm.br ^bb2(%z : i8)
^bb2(%a: i8):
  %b = llvm.trunc %a : i8 to i1
  llvm.cond_br %b, ^bb3, ^bb4
^bb3:
  llvm.return %x : i64
^bb4:
  llvm.return %y : i64
}
"#;
        let want = r#"llvm.func @f(%arg0: i1, %arg1: i1, %arg2: i64, %arg3: i64) -> i64 {
  %0 = llvm.mlir.constant(true) : i1
  %1 = llvm.xor %arg1, %0 : i1
  %2 = llvm.and %arg0, %1 : i1
  llvm.cond_br %2, ^bb2, ^bb1
^bb1:  // pred: ^bb0
  llvm.return %arg2 : i64
^bb2:  // pred: ^bb0
  llvm.return %arg3 : i64
}
"#;
        let got = run(src);
        assert_eq!(got, want, "{got}");
    }
}
