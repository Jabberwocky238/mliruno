//! 单条 llvm 整数运算的常量求值 [`eval_op`]：操作数的值由调用方给（跳转穿透沿定义链递归，内联估价查已知的实参），
//! 本身不递归、不改 IR。

use crate::consts::CtxBuild;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::ApInt;
use mlircontext::{OpId, StaticSingleAssignment, ValueId};

/// 按位宽 `w` 符号扩展
pub(crate) fn sext(v: u64, w: u32) -> i64 {
    if w >= 64 { v as i64 } else { ((v << (64 - w)) as i64) >> (64 - w) }
}

/// `o` 的结果（不宽过 64 位的整数，按位宽截断）；`value` 给操作数的值。算不出、移位越界时为 `None`
pub(crate) fn eval_op(ssa: &StaticSingleAssignment<'_>, o: OpId, value: &dyn Fn(ValueId) -> Option<u64>) -> Option<u64> {
    let (op, ctx) = (ssa.op(o), ssa.ctx());
    let width = |v: ValueId| ctx.scalar_int_width(ssa.value(v).ty()).filter(|&w| w <= 64);
    let w = width(*op.results().first()?)?;
    // 操作数宽度：比较、扩展的与结果不同
    let low = |v: ValueId| Some((ApInt::low_bits(value(v)?, width(v)?), width(v)?));
    let shift = |v: ValueId| value(v).map(|k| ApInt::low_bits(k, w)).filter(|&k| k < u64::from(w)).map(|k| k as u32);
    let r = if let Some(x) = op.get::<llvm::AddOp>() {
        value(x.lhs)?.wrapping_add(value(x.rhs)?)
    } else if let Some(x) = op.get::<llvm::SubOp>() {
        value(x.lhs)?.wrapping_sub(value(x.rhs)?)
    } else if let Some(x) = op.get::<llvm::MulOp>() {
        value(x.lhs)?.wrapping_mul(value(x.rhs)?)
    } else if let Some(x) = op.get::<llvm::AndOp>() {
        value(x.lhs)? & value(x.rhs)?
    } else if let Some(x) = op.get::<llvm::OrOp>() {
        value(x.lhs)? | value(x.rhs)?
    } else if let Some(x) = op.get::<llvm::XOrOp>() {
        value(x.lhs)? ^ value(x.rhs)?
    } else if let Some(x) = op.get::<llvm::ShlOp>() {
        value(x.lhs)? << shift(x.rhs)?
    } else if let Some(x) = op.get::<llvm::LShrOp>() {
        low(x.lhs)?.0 >> shift(x.rhs)?
    } else if let Some(x) = op.get::<llvm::AShrOp>() {
        (sext(value(x.lhs)?, w) >> shift(x.rhs)?) as u64
    } else if let Some(x) = op.get::<llvm::ZExtOp>() {
        low(x.arg)?.0
    } else if let Some(x) = op.get::<llvm::SExtOp>() {
        let (v, n) = low(x.arg)?;
        sext(v, n) as u64
    } else if let Some(x) = op.get::<llvm::TruncOp>() {
        value(x.arg)?
    } else if let Some(x) = op.get::<llvm::SelectOp>() {
        if value(x.condition)? & 1 == 1 { value(x.true_value)? } else { value(x.false_value)? }
    } else if let Some(x) = op.get::<llvm::ICmpOp>() {
        let ((a, n), (c, _)) = (low(x.lhs)?, low(x.rhs)?);
        let (sa, sc) = (sext(a, n), sext(c, n));
        u64::from(match x.predicate {
            ICmpPredicate::Eq => a == c,
            ICmpPredicate::Ne => a != c,
            ICmpPredicate::Ult => a < c,
            ICmpPredicate::Ule => a <= c,
            ICmpPredicate::Ugt => a > c,
            ICmpPredicate::Uge => a >= c,
            ICmpPredicate::Slt => sa < sc,
            ICmpPredicate::Sle => sa <= sc,
            ICmpPredicate::Sgt => sa > sc,
            ICmpPredicate::Sge => sa >= sc,
        })
    } else {
        return None;
    };
    Some(ApInt::low_bits(r, w))
}
