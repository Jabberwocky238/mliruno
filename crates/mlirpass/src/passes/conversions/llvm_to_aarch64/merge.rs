//! 掩码合并展开（aarch64 `bic`）：`((x ^ y) & m) ^ y` 选成 `(x & m) | (y & ~m)`。
//!
//! 外层 `xor` 的规则（优先级高于公共的整数二元运算）连同链上的 `and`、内层 `xor` 一起选；那两个先不转换
//! （[`RuleTable::defer`]），由这条规则删掉。

use mlircontext::{OpId, ValueId, Context};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::llvm;

use crate::behaviors::ISel as _;
use super::emit::{Class, Emit};
use crate::{RuleRewriter, Rule, RuleTable};

/// 掩码合并 `((x ^ y) & m) ^ y`（各操作数次序都认）：外层 `xor` 是 `outer`，（中间的 `and`，内层的 `xor`，x，y，m）。
/// 内层 `xor` 与 `and` 都只给这条链用、m 不是常量、宽度不超过寄存器宽时才算（同 LLVM DAGCombiner::unfoldMaskedMerge 的认法）
fn masked_merge(ssa: &StaticSingleAssignment<'_>, outer: OpId) -> Option<(OpId, OpId, ValueId, ValueId, ValueId)> {
    let o = ssa.op(outer).get::<llvm::XOrOp>()?;
    let single = |v: ValueId| ssa.value(v).uses().len() == 1;
    for (a, y) in [(o.lhs, o.rhs), (o.rhs, o.lhs)] {
        let Some(and_op) = ssa.value(a).defining_op().filter(|&d| ssa.op(d).is::<llvm::AndOp>()) else { continue };
        let and = ssa.op(and_op).get::<llvm::AndOp>()?;
        if !single(a) {
            continue;
        }
        for (b, m) in [(and.lhs, and.rhs), (and.rhs, and.lhs)] {
            let Some(xor_op) = ssa.value(b).defining_op().filter(|&d| ssa.op(d).is::<llvm::XOrOp>()) else { continue };
            let xo = ssa.op(xor_op).get::<llvm::XOrOp>()?;
            let x = if xo.lhs == y {
                xo.rhs
            } else if xo.rhs == y {
                xo.lhs
            } else {
                continue;
            };
            if !single(b) || ssa.value(m).defining::<llvm::ConstantOp>().is_some() || ssa.value(x).defining::<llvm::ConstantOp>().is_some() {
                continue;
            }
            return Some((and_op, xor_op, x, y, m));
        }
    }
    None
}

/// `op`（`and` 或内层 `xor`）是某个掩码合并链的一环、整条链由外层 `xor` 一起展开：先不转换它
fn in_masked_merge(ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
    let ctx = ssa.ctx();
    let up = |o: OpId| -> Option<OpId> {
        let r = *ssa.op(o).results().first()?;
        match ssa.value(r).uses() {
            [u] => Some(u.op),
            _ => None,
        }
    };
    // 自己是 `and`：唯一用处是外层；自己是内层 `xor`：唯一用处是 `and`，它的唯一用处是外层
    let outer = if ssa.op(op).is::<llvm::AndOp>() { up(op) } else { up(op).and_then(up) };
    // 与外层展开同样的宽度条件，否则外层不展开、这里又跳过，链上的 op 没人转换
    // 使用者可能是没有结果的 op（store 等）：先认外层是 `xor`，再取结果
    let fits = |x: OpId| ssa.op(x).is::<llvm::XOrOp>() && ssa.op(x).results().first().is_some_and(|&r| Class::of(ctx, ssa.value(r).ty()).and_then(Class::width).is_some_and(|w| w > 1 && w <= 64));
    outer.filter(|&x| fits(x)).and_then(|x| masked_merge(ssa, x)).is_some_and(|(a, b, ..)| a == op || b == op)
}

/// 掩码合并展开成 `(x & m) | (y & ~m)`（同 LLVM DAGCombiner::unfoldMaskedMerge：目标有与非时，`and` 与 `bic` 并行、再 `orr`，
/// 掩码 m 上比 `eor; and; eor` 少一级依赖）。sha1 前 20 轮的 Ch = (b & c) | (~b & d) 被中端规范成 `((c ^ d) & b) ^ d`，b 是
/// 上一轮刚算出的值、在关键路径上（A510 顺序核每轮多一拍）
fn unfold(ctx: &Context, e: &mut Emit<'_, '_, '_>, op: OpId) -> Option<bool> {
    let (and_op, xor_op, x, y, m) = masked_merge(e.ir(), op)?;
    let r = e.ir().op(op).results()[0];
    if !Class::of(ctx, e.ir().value(r).ty()).and_then(Class::width).is_some_and(|w| w > 1 && w <= 64) {
        return None;
    }
    let (Some(xr), Some(yr), Some(mr)) = (e.get(x), e.get(y), e.get(m)) else { return Some(false) };
    let t = e.and(xr, mr);
    let n = e.bic(yr, mr);
    let v = e.or(t, n);
    e.replace(op, &[v]);
    e.rw().erase(and_op);
    e.rw().erase(xor_op);
    Some(true)
}


/// 外层 `xor`：掩码合并展开；不是掩码合并的交给公共规则
struct MaskedMerge;

impl<'a> Rule<'a> for MaskedMerge {
    type Root = llvm::XOrOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, _: &llvm::XOrOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mut e = Emit::new(rw, op);
        unfold(ctx, &mut e, op) == Some(true)
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(MaskedMerge);
    t.defer::<llvm::AndOp>(|op, rw| in_masked_merge(rw.ssa(), op));
    t.defer::<llvm::XOrOp>(|op, rw| in_masked_merge(rw.ssa(), op));
}
