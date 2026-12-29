//! 整数值最多用到几位（同 LLVM 的 `ComputeMaxSignificantBits` 与 `KnownBits::countMaxActiveBits`）：按值怎么算出来的往回看，
//! 不要求字面上是一条扩展。看不出来的就是类型的位宽。

use mlircontext::{Ty, TypeData, ValueId};
use mlirformat::dialects::llvm;
use mlircontext::StaticSingleAssignment;
use mlirformat::ConstQuery;

/// 往回看几层（同 LLVM `MaxAnalysisRecursionDepth`）
const DEPTH: u32 = 6;

/// 按什么读
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Sign {
    /// 有符号：连符号位在内（`-1`、`0` 是 1 位）
    Signed,
    /// 无符号
    Unsigned,
}

/// 标量整数的位宽
pub(super) fn int_width(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<u32> {
    let ctx = ssa.ctx();
    match ctx.ty_data(ssa.value(v).ty()) {
        TypeData::Integer { width, .. } => Some(*width),
        _ => None,
    }
}

impl Sign {
    /// `v` 最多用到几位；不是标量整数时 `None`
    pub(super) fn bits(self, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<u32> {
        self.at(ssa, v, DEPTH)
    }

    fn at(self, ssa: &StaticSingleAssignment<'_>, v: ValueId, depth: u32) -> Option<u32> {
        let w = int_width(ssa, v)?;
        if let Some(k) = ssa.const_int(v) {
            let k = k.as_i64();
            return Some(match (self, k) {
                (Self::Signed, Some(k)) => 65 - if k < 0 { k.leading_ones() } else { k.leading_zeros() },
                (Self::Unsigned, Some(k)) if k >= 0 => 64 - k.leading_zeros(),
                _ => w,
            }
            .min(w));
        }
        let known = depth.checked_sub(1).and_then(|d| match self {
            Self::Signed => Self::signed(ssa, v, w, d),
            Self::Unsigned => Self::unsigned(ssa, v, d),
        });
        Some(known.map_or(w, |n| n.min(w)))
    }

    fn shift(ssa: &StaticSingleAssignment<'_>, by: ValueId, w: u32) -> Option<u32> {
        ssa.const_int(by).and_then(|k| k.as_i64()).and_then(|k| u32::try_from(k).ok()).filter(|&k| k < w)
    }

    fn signed(ssa: &StaticSingleAssignment<'_>, v: ValueId, w: u32, d: u32) -> Option<u32> {
        let s = |x: ValueId| Self::Signed.at(ssa, x, d);
        let max = |a: ValueId, b: ValueId| Some(s(a)?.max(s(b)?));
        let o = ssa.op(ssa.value(v).defining_op()?);
        if let Some(x) = o.get::<llvm::SExtOp>() {
            s(x.arg)
        } else if let Some(x) = o.get::<llvm::ZExtOp>() {
            Some(Self::Unsigned.at(ssa, x.arg, d)? + 1)
        } else if let Some(x) = o.get::<llvm::TruncOp>() {
            s(x.arg)
        } else if let Some(x) = o.get::<llvm::AShrOp>() {
            Some(s(x.lhs)?.saturating_sub(Self::shift(ssa, x.rhs, w)?).max(1))
        } else if let Some(x) = o.get::<llvm::LShrOp>() {
            Self::shift(ssa, x.rhs, w).filter(|&k| k > 0).map(|k| w - k + 1)
        } else if let Some(x) = o.get::<llvm::ShlOp>() {
            Some(s(x.lhs)? + Self::shift(ssa, x.rhs, w)?)
        } else if let Some(x) = o.get::<llvm::AndOp>() {
            // 一边非负时结果不超过它
            let nonneg = |y: ValueId| Self::Unsigned.at(ssa, y, d).filter(|&n| n < w).map(|n| n + 1);
            [max(x.lhs, x.rhs), nonneg(x.lhs), nonneg(x.rhs)].into_iter().flatten().min()
        } else if let Some(x) = o.get::<llvm::OrOp>() {
            max(x.lhs, x.rhs)
        } else if let Some(x) = o.get::<llvm::XOrOp>() {
            max(x.lhs, x.rhs)
        } else if let Some(x) = o.get::<llvm::AddOp>() {
            Some(max(x.lhs, x.rhs)? + 1)
        } else if let Some(x) = o.get::<llvm::SubOp>() {
            Some(max(x.lhs, x.rhs)? + 1)
        } else if let Some(x) = o.get::<llvm::MulOp>() {
            Some(s(x.lhs)? + s(x.rhs)?)
        } else if let Some(x) = o.get::<llvm::SelectOp>() {
            max(x.true_value, x.false_value)
        } else if let Some(x) = o.get::<llvm::SMaxOp>() {
            max(x.a, x.b)
        } else if let Some(x) = o.get::<llvm::SMinOp>() {
            max(x.a, x.b)
        } else {
            None
        }
    }

    fn unsigned(ssa: &StaticSingleAssignment<'_>, v: ValueId, d: u32) -> Option<u32> {
        let u = |x: ValueId| Self::Unsigned.at(ssa, x, d);
        let max = |a: ValueId, b: ValueId| Some(u(a)?.max(u(b)?));
        let o = ssa.op(ssa.value(v).defining_op()?);
        let w = int_width(ssa, v)?;
        if let Some(x) = o.get::<llvm::ZExtOp>() {
            u(x.arg)
        } else if let Some(x) = o.get::<llvm::TruncOp>() {
            u(x.arg)
        } else if let Some(x) = o.get::<llvm::LShrOp>() {
            Some(u(x.lhs)?.saturating_sub(Self::shift(ssa, x.rhs, w)?))
        } else if let Some(x) = o.get::<llvm::ShlOp>() {
            Some(u(x.lhs)? + Self::shift(ssa, x.rhs, w)?)
        } else if let Some(x) = o.get::<llvm::AndOp>() {
            Some(u(x.lhs)?.min(u(x.rhs)?))
        } else if let Some(x) = o.get::<llvm::OrOp>() {
            max(x.lhs, x.rhs)
        } else if let Some(x) = o.get::<llvm::XOrOp>() {
            max(x.lhs, x.rhs)
        } else if let Some(x) = o.get::<llvm::AddOp>() {
            Some(max(x.lhs, x.rhs)? + 1)
        } else if let Some(x) = o.get::<llvm::MulOp>() {
            Some(u(x.lhs)? + u(x.rhs)?)
        } else if let Some(x) = o.get::<llvm::UDivOp>() {
            u(x.lhs)
        } else if let Some(x) = o.get::<llvm::URemOp>() {
            max(x.lhs, x.rhs)
        } else if let Some(x) = o.get::<llvm::SelectOp>() {
            max(x.true_value, x.false_value)
        } else {
            None
        }
    }
}
