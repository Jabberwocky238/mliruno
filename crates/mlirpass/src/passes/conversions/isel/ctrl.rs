//! 块内控制流的选指令规则：`llvm.br`、`llvm.cond_br`、`llvm.switch`（逐个比较）。不是 pass。
//!
//! - 跳到布局上的下一块时落空（[`IselTarget::jump`] 的 `fall`），条件跳转的一边是下一块时取反条件落空到它，
//!   两边都不是时拆块：条件跳到真分支、否则落空到拆出的块，那里再无条件跳到假分支；
//! - `cond_br` 的条件只被它用一次的 `icmp` / 只要一个条件码的 `fcmp` 合进分支，否则按寄存器非零跳
//!   （[`Isel::branch_test`]：x86 `test` + `jne`，aarch64 `cbnz`）；
//! - 传给后继块的值换成寄存器里的值（[`pass_args`]）；`switch` 的各分支先在原块里备好比较值与块参数，
//!   再逐个拆块比较（`i128` 先算 `(lo ^ klo) | (hi ^ khi)` 再与 0 比）。

use alloc::vec::Vec;

use mlircontext::{BlockId, OpId, ValueId};
use mlirformat::At;
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::super::llvm_lower::{case_values, case_values_wide, normalize};
use super::{Isel, IselTarget, R, fcmp_flags, fcmp_single, fused_into_branch, icmp, is_wide};
use crate::{Rewriter, Rule, RuleTable};

/// 条件跳转的条件：标志 + 条件码，或寄存器非零
#[derive(Clone, Copy)]
pub(in super::super) enum Test {
    Flags(ValueId, u8),
    Nonzero(ValueId),
}

/// 跳转目标与块参数
pub(in super::super) type Dest = (BlockId, Vec<ValueId>);

/// 块 `b` 在布局上的下一块
fn next_block(rw: &Rewriter<'_, '_>, b: BlockId) -> Option<BlockId> {
    let ssa = rw.ssa();
    let r = ssa.block(b).parent()?;
    let blocks = ssa.region(r).blocks();
    let i = blocks.iter().position(|&x| x == b)?;
    blocks.get(i + 1).copied()
}

/// 传给后继块的值换成寄存器里的值：与块参数的展开次序一致（见各目标的 `mod.rs`），各值的第一部分依次在前，
/// `i128` 的高半依次添在最后；物理寄存器先拷进虚拟寄存器（[`Isel::to_virt`]）
pub(in super::super) fn pass_args<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, vs: &[ValueId]) -> Option<Vec<ValueId>> {
    let mut out = Vec::with_capacity(vs.len());
    let mut his = Vec::new();
    for &v in vs {
        if is_wide(e.rw().ssa().value(v).ty()) {
            let (lo, hi) = e.pair(v)?;
            out.push(e.to_virt(lo));
            his.push(e.to_virt(hi));
        } else {
            let x = e.get(v)?;
            out.push(e.to_virt(x));
        }
    }
    out.extend(his);
    Some(out)
}

/// 在 `at` 处无条件跳到 `dest`：是 `from` 的下一块时落空
fn jump<T: IselTarget>(rw: &mut Rewriter<'_, '_>, from: BlockId, dest: Dest, at: At) {
    let fall = next_block(rw, from) == Some(dest.0);
    T::jump(rw, dest, fall, at);
}

/// 条件跳转：在块 `from` 末尾按 `test` 跳到 `t`，否则到 `f`；`op` 是被替换的终结 op（之后删掉）
pub(in super::super) fn branch<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, from: BlockId, test: Test, t: Dest, f: Dest) {
    let next = next_block(rw, from);
    if next == Some(f.0) {
        T::cond_jump(rw, test, false, t, f, At::Before(op));
    } else if next == Some(t.0) {
        T::cond_jump(rw, test, true, f, t, At::Before(op));
    } else {
        let cont = rw.split_block(op);
        T::cond_jump(rw, test, false, t, (cont, Vec::new()), At::End(from));
        T::jump(rw, f, false, At::Before(op));
    }
    rw.erase(op);
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::BrOp> {
    type Root = llvm::BrOp;

    fn rewrite(&self, r: &llvm::BrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(from) = rw.ssa().op(op).parent_block() else { return false };
        let mut e = T::emit(rw, op);
        let Some(args) = pass_args(&mut e, &r.dest_operands) else { return false };
        jump::<T>(e.rw(), from, (r.dest, args), At::Before(op));
        e.rw().erase(op);
        true
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::CondBrOp> {
    type Root = llvm::CondBrOp;

    fn rewrite(&self, r: &llvm::CondBrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(from) = rw.ssa().op(op).parent_block() else { return false };
        let cmp = rw.ssa().value(r.condition).defining_op().filter(|&d| fused_into_branch(rw, d) == Some(op));
        let ic = cmp.and_then(|d| rw.ssa().op(d).get::<llvm::ICmpOp>());
        // 浮点比较里要两个条件的不合成
        let fc = cmp
            .and_then(|d| rw.ssa().op(d).get::<llvm::FCmpOp>())
            .and_then(|c| fcmp_single::<T::E<'_, '_, '_>>(c.predicate).map(|(cond, swap)| (c, cond, swap)));
        let mut e = T::emit(rw, op);
        let test = if let Some(c) = ic {
            let Some((flags, cond)) = icmp(&mut e, &c) else { return false };
            Test::Flags(flags, cond)
        } else if let Some((c, cond, swap)) = fc {
            let Some(flags) = fcmp_flags(&mut e, &c, swap) else { return false };
            Test::Flags(flags, cond)
        } else {
            let Some(c) = e.get(r.condition) else { return false };
            e.branch_test(c)
        };
        let dead = if matches!(test, Test::Flags(..)) { cmp } else { None };
        // 块参数的拷贝不改标志，可以放在比较之后
        let (Some(ta), Some(fa)) = (pass_args(&mut e, &r.true_dest_operands), pass_args(&mut e, &r.false_dest_operands)) else { return false };
        branch::<T>(e.rw(), op, from, test, (r.true_dest, ta), (r.false_dest, fa));
        if let Some(d) = dead {
            e.rw().erase(d);
        }
        true
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::SwitchOp> {
    type Root = llvm::SwitchOp;

    fn rewrite(&self, r: &llvm::SwitchOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.value).ty();
        let wide = is_wide(ty);
        let Some(w) = (if wide { Some(128) } else { T::width_of(ty) }) else { return false };
        let Some(ks) = (if wide { case_values_wide(&r.case_values) } else { case_values(&r.case_values).map(|v| v.into_iter().map(i128::from).collect()) }) else {
            return false;
        };
        let sizes = r.case_operand_segments.dense_values().unwrap_or_default();
        if ks.len() != r.case_destinations.len() {
            return false;
        }
        let Some(mut from) = rw.ssa().op(op).parent_block() else { return false };
        let mut e = T::emit(rw, op);
        let (v, halves) = if wide {
            let Some(p) = e.pair(r.value) else { return false };
            (p.0, Some(p))
        } else {
            let Some(v) = e.get(r.value) else { return false };
            // 二分用有符号比较：窄值显式按位宽符号扩展一次（取数、zext 等来的可能是零扩展的，不依赖约定）
            let v = if ks.len() > BISECT_MIN && w < 64 { e.sext(v, w) } else { v };
            (v, None)
        };
        // 先在原块里备好各分支的比较值（放不进立即数的）与块参数
        let mut cases = Vec::with_capacity(ks.len());
        let mut pos = 0usize;
        for (i, (&k, &d)) in ks.iter().zip(&r.case_destinations).enumerate() {
            let n = usize::try_from(sizes.get(i).copied().unwrap_or(0)).unwrap_or(0);
            let Some(args) = r.case_operands.get(pos..pos + n).and_then(|vs| pass_args(&mut e, vs)) else { return false };
            pos += n;
            let key = if halves.is_some() { 0 } else { normalize(k as i64, w) };
            let (lhs, rhs) = match halves {
                Some((lo, hi)) => {
                    let mut half = |v, k: i64| {
                        if k == 0 {
                            v
                        } else {
                            let c = e.li(k);
                            e.xor(v, c)
                        }
                    };
                    let x = half(lo, k as i64);
                    let y = half(hi, (k >> 64) as i64);
                    (e.or(x, y), Err(0))
                }
                None => {
                    let k = normalize(k as i64, w);
                    (v, if <T::E<'_, '_, '_> as Isel<'_, '_>>::imm_arith(k) { Err(k) } else { Ok(e.li(k)) })
                }
            };
            cases.push((lhs, rhs, d, args, key));
        }
        let Some(default_args) = pass_args(&mut e, &r.default_operands) else { return false };
        let eq = <T::E<'_, '_, '_> as Isel<'_, '_>>::EQ;
        let rw = e.rw();
        if !wide && cases.len() > BISECT_MIN {
            bisect::<T>(rw, op, from, cases, (r.default_destination, default_args));
            return true;
        }
        for (v, rhs, d, args, _) in cases {
            let cont = rw.split_block(op);
            let end = At::End(from);
            let flags = T::cmp_at(rw, v, rhs, end);
            T::cond_jump(rw, Test::Flags(flags, eq), false, (d, args), (cont, Vec::new()), end);
            from = cont;
        }
        jump::<T>(rw, from, (r.default_destination, default_args), At::Before(op));
        rw.erase(op);
        true
    }
}

/// case 多于这么多个时按二分比较（同 LLVM 的 `SwitchLowering`：先按值二分，剩下不多于这么多个的逐个比较）
const BISECT_MIN: usize = 3;

/// 二分比较的一步（按块的布局次序排好）
enum Step {
    /// 与第 `case` 个 case 的值比较：小于时落空到下一块（左半），不小于时跳到第 `right` 步的块（右半）
    Pivot { case: usize, right: usize },
    /// 与第 `case` 个 case 的值比较相等则跳到它的去向，否则落空到下一块
    Case(usize),
    /// 跳到 default
    Default,
}

/// `cases[lo..hi]`（按值升序）的步骤按先序排进 `steps`
fn plan(steps: &mut Vec<Step>, lo: usize, hi: usize) {
    if hi - lo <= BISECT_MIN {
        steps.extend((lo..hi).map(Step::Case));
        steps.push(Step::Default);
        return;
    }
    let mid = lo + (hi - lo) / 2;
    let at = steps.len();
    steps.push(Step::Pivot { case: mid, right: 0 });
    plan(steps, lo, mid);
    let right = steps.len();
    steps[at] = Step::Pivot { case: mid, right };
    plan(steps, mid, hi);
}

/// 一个 case：（比较的值，右边：寄存器或立即数，去向，块参数，规范化后的值）
type Case = (ValueId, Result<ValueId, i64>, BlockId, Vec<ValueId>, i64);

/// switch 按 case 值二分：值已按位宽符号扩展到 64 位（见 `Switch` 规则），用有符号比较。先在 switch 处一次切出所有要用的块（布局次序同
/// [`plan`] 的先序，落空的边都连到布局上的下一块），再逐块填比较与跳转
fn bisect<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, from: BlockId, mut cases: Vec<Case>, default: Dest) {
    cases.sort_by_key(|c| c.4);
    let mut steps = Vec::new();
    plan(&mut steps, 0, cases.len());
    let mut blocks = alloc::vec![from];
    for _ in 1..steps.len() {
        blocks.push(rw.split_block(op));
    }
    rw.erase(op);
    let eq = <T::E<'_, '_, '_> as Isel<'_, '_>>::EQ;
    let ge = <T::E<'_, '_, '_> as Isel<'_, '_>>::cc(ICmpPredicate::Sge);
    for (i, s) in steps.iter().enumerate() {
        let end = At::End(blocks[i]);
        match *s {
            Step::Pivot { case, right } => {
                let (v, rhs) = (cases[case].0, cases[case].1);
                let flags = T::cmp_at(rw, v, rhs, end);
                T::cond_jump(rw, Test::Flags(flags, ge), false, (blocks[right], Vec::new()), (blocks[i + 1], Vec::new()), end);
            }
            Step::Case(c) => {
                let (v, rhs, d) = (cases[c].0, cases[c].1, cases[c].2);
                let args = core::mem::take(&mut cases[c].3);
                let flags = T::cmp_at(rw, v, rhs, end);
                T::cond_jump(rw, Test::Flags(flags, eq), false, (d, args), (blocks[i + 1], Vec::new()), end);
            }
            Step::Default => {
                let fall = blocks.get(i + 1) == Some(&default.0);
                T::jump(rw, (default.0, default.1.clone()), fall, end);
            }
        }
    }
}

/// 登记本文件的规则（目标 `T`）
pub(in super::super) fn register<T: IselTarget>(t: &mut RuleTable) {
    t.add(R::<T, llvm::BrOp>::new()).add(R::<T, llvm::CondBrOp>::new()).add(R::<T, llvm::SwitchOp>::new());
}
