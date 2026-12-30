//! llvm 方言整数运算的范围（MLIR 的 llvm 方言没有 InferIntRangeInterface，这里照 arith 的同名运算推：
//! `llvm.add` 同 `arith.addi` 等；带 nuw / nsw 的照 overflow 标志收紧）。

use mlirformat::dialects::arith;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AttrData, Op, OpId};
use mlirformat::ApInt;
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::infer::CmpPred;
use super::{all, by_cast, by_fn, narrow_cmp, result_width, Behaviors, ConstantIntRanges, InferIntRange};

pub(super) fn register(b: &mut Behaviors) {
    int_args(b, |o: &llvm::AddOp, a| ConstantIntRanges::add(a, arith_overflow(o.overflow_flags)));
    int_args(b, |o: &llvm::SubOp, a| ConstantIntRanges::sub(a, arith_overflow(o.overflow_flags)));
    int_args(b, |o: &llvm::MulOp, a| ConstantIntRanges::mul(a, arith_overflow(o.overflow_flags)));
    int_args(b, |o: &llvm::ShlOp, a| ConstantIntRanges::shl(a, arith_overflow(o.overflow_flags)));
    int_args(b, |_: &llvm::UDivOp, a| ConstantIntRanges::div_u(a));
    int_args(b, |_: &llvm::SDivOp, a| ConstantIntRanges::div_s(a));
    int_args(b, |_: &llvm::URemOp, a| ConstantIntRanges::rem_u(a));
    int_args(b, |_: &llvm::SRemOp, a| ConstantIntRanges::rem_s(a));
    int_args(b, |_: &llvm::AndOp, a| ConstantIntRanges::and(a));
    int_args(b, |_: &llvm::OrOp, a| ConstantIntRanges::or(a));
    int_args(b, |_: &llvm::XOrOp, a| ConstantIntRanges::xor(a));
    int_args(b, |_: &llvm::LShrOp, a| ConstantIntRanges::shr_u(a));
    int_args(b, |_: &llvm::AShrOp, a| ConstantIntRanges::shr_s(a));
    int_args(b, |_: &llvm::SMaxOp, a| ConstantIntRanges::max_s(a));
    int_args(b, |_: &llvm::SMinOp, a| ConstantIntRanges::min_s(a));
    int_args(b, |_: &llvm::UMaxOp, a| ConstantIntRanges::max_u(a));
    int_args(b, |_: &llvm::UMinOp, a| ConstantIntRanges::min_u(a));
    by_cast::<llvm::ZExtOp>(b, ConstantIntRanges::ext_ui);
    by_cast::<llvm::SExtOp>(b, ConstantIntRanges::ext_si);
    by_cast::<llvm::TruncOp>(b, ConstantIntRanges::trunc);
    b.op::<llvm::ICmpOp>().int_range();
    b.op::<llvm::SelectOp>().int_range();
    b.op::<llvm::ConstantOp>().int_range();
}

/// 同 [`super::by_args`]；结果不是整数时不给
fn int_args<T: Op + 'static>(b: &mut Behaviors, f: impl Fn(&T, &[ConstantIntRanges]) -> ConstantIntRanges + Send + Sync + 'static) {
    by_fn(b, move |o, ssa, op, args| if result_width(ssa, op) == 0 { None } else { Some(f(o, &all(args)?)) });
}

impl From<ICmpPredicate> for CmpPred {
    fn from(p: ICmpPredicate) -> Self {
        match p {
            ICmpPredicate::Eq => Self::Eq,
            ICmpPredicate::Ne => Self::Ne,
            ICmpPredicate::Slt => Self::Slt,
            ICmpPredicate::Sle => Self::Sle,
            ICmpPredicate::Sgt => Self::Sgt,
            ICmpPredicate::Sge => Self::Sge,
            ICmpPredicate::Ult => Self::Ult,
            ICmpPredicate::Ule => Self::Ule,
            ICmpPredicate::Ugt => Self::Ugt,
            ICmpPredicate::Uge => Self::Uge,
        }
    }
}

/// llvm 的溢出标志换成 arith 的（范围推导两边共用）
fn arith_overflow(f: llvm::IntegerOverflowFlags) -> arith::IntegerOverflowFlags {
    let pairs = [(llvm::IntegerOverflowFlags::nsw, arith::IntegerOverflowFlags::nsw), (llvm::IntegerOverflowFlags::nuw, arith::IntegerOverflowFlags::nuw)];
    pairs.iter().filter(|(x, _)| f.contains(*x)).fold(arith::IntegerOverflowFlags::none, |acc, (_, y)| acc | *y)
}

/// 整数 / `i1` 常量
impl<'a> InferIntRange<'a> for llvm::ConstantOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        let w = ConstantIntRanges::storage_width(ctx, self.res);
        if w == 0 {
            return vec![None];
        }
        let r = match ctx.attr_data(self.value) {
            AttrData::Bool(b) => Some(ConstantIntRanges::constant(ApInt::new(1, i128::from(*b)))),
            AttrData::Int { .. } | AttrData::WideInt { .. } => ApInt::of_attr(ctx, self.value, ctx.int(w)).map(ConstantIntRanges::constant),
            _ => None,
        };
        vec![r.filter(|r| r.width() == w)]
    }
}

impl<'a> InferIntRange<'a> for llvm::ICmpOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::of_truth(ConstantIntRanges::evaluate(self.predicate.into(), &a[0], &a[1])))]
    }

    fn narrow(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>], truth: bool) -> Vec<Option<ConstantIntRanges>> {
        narrow_cmp(self.predicate.into(), args, truth)
    }
}

/// 条件已知时取那一边；否则两边的并（有一边还不知道时取整个范围）
impl<'a> InferIntRange<'a> for llvm::SelectOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        let w = ConstantIntRanges::storage_width(ctx, self.res);
        if w == 0 {
            return vec![None];
        }
        if let Some(c) = args[0].and_then(|r| r.constant_value()) {
            return vec![if c.is_zero() { args[2] } else { args[1] }];
        }
        match (args[1], args[2]) {
            (Some(t), Some(f)) => vec![Some(t.union(&f))],
            _ => vec![Some(ConstantIntRanges::max_range(w))],
        }
    }
}
