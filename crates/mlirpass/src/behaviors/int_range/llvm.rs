//! llvm 方言整数运算的范围（MLIR 的 llvm 方言没有 InferIntRangeInterface，这里照 arith 的同名运算推：
//! `llvm.add` 同 `arith.addi` 等；带 nuw / nsw 的照 overflow 标志收紧）。

use mlirformat::dialects::arith;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AttrData, OpId};
use mlirformat::ApInt;
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::infer::CmpPred;
use super::{all, narrow_cmp, ConstantIntRanges, Handler, InferIntRange, Table};

pub(super) fn register(t: &mut Table<dyn Handler>) {
    t.add::<llvm::AddOp>();
    t.add::<llvm::SubOp>();
    t.add::<llvm::MulOp>();
    t.add::<llvm::ShlOp>();
    t.add::<llvm::UDivOp>();
    t.add::<llvm::SDivOp>();
    t.add::<llvm::URemOp>();
    t.add::<llvm::SRemOp>();
    t.add::<llvm::AndOp>();
    t.add::<llvm::OrOp>();
    t.add::<llvm::XOrOp>();
    t.add::<llvm::LShrOp>();
    t.add::<llvm::AShrOp>();
    t.add::<llvm::SMaxOp>();
    t.add::<llvm::SMinOp>();
    t.add::<llvm::UMaxOp>();
    t.add::<llvm::UMinOp>();
    t.add::<llvm::ZExtOp>();
    t.add::<llvm::SExtOp>();
    t.add::<llvm::TruncOp>();
    t.add::<llvm::ICmpOp>();
    t.add::<llvm::SelectOp>();
    t.add::<llvm::ConstantOp>();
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

/// 整数 / `i1` 常量
/// llvm 的溢出标志换成 arith 的（范围推导两边共用）
fn arith_overflow(f: llvm::IntegerOverflowFlags) -> arith::IntegerOverflowFlags {
    let pairs = [(llvm::IntegerOverflowFlags::nsw, arith::IntegerOverflowFlags::nsw), (llvm::IntegerOverflowFlags::nuw, arith::IntegerOverflowFlags::nuw)];
    pairs.iter().filter(|(x, _)| f.contains(*x)).fold(arith::IntegerOverflowFlags::none, |acc, (_, y)| acc | *y)
}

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

impl<'a> InferIntRange<'a> for llvm::ZExtOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        vec![args[0].map(|r| r.ext_ui(ConstantIntRanges::storage_width(ctx, self.res)))]
    }
}

impl<'a> InferIntRange<'a> for llvm::SExtOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        vec![args[0].map(|r| r.ext_si(ConstantIntRanges::storage_width(ctx, self.res)))]
    }
}

impl<'a> InferIntRange<'a> for llvm::TruncOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        vec![args[0].map(|r| r.trunc(ConstantIntRanges::storage_width(ctx, self.res)))]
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

impl<'a> InferIntRange<'a> for llvm::AddOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::add(&a, arith_overflow(self.overflow_flags)))]
    }
}

impl<'a> InferIntRange<'a> for llvm::SubOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::sub(&a, arith_overflow(self.overflow_flags)))]
    }
}

impl<'a> InferIntRange<'a> for llvm::MulOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::mul(&a, arith_overflow(self.overflow_flags)))]
    }
}

impl<'a> InferIntRange<'a> for llvm::ShlOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::shl(&a, arith_overflow(self.overflow_flags)))]
    }
}

impl<'a> InferIntRange<'a> for llvm::UDivOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::div_u(&a))]
    }
}

impl<'a> InferIntRange<'a> for llvm::SDivOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::div_s(&a))]
    }
}

impl<'a> InferIntRange<'a> for llvm::URemOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::rem_u(&a))]
    }
}

impl<'a> InferIntRange<'a> for llvm::SRemOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::rem_s(&a))]
    }
}

impl<'a> InferIntRange<'a> for llvm::AndOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::and(&a))]
    }
}

impl<'a> InferIntRange<'a> for llvm::OrOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::or(&a))]
    }
}

impl<'a> InferIntRange<'a> for llvm::XOrOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::xor(&a))]
    }
}

impl<'a> InferIntRange<'a> for llvm::LShrOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::shr_u(&a))]
    }
}

impl<'a> InferIntRange<'a> for llvm::AShrOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::shr_s(&a))]
    }
}

impl<'a> InferIntRange<'a> for llvm::SMaxOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::max_s(&a))]
    }
}

impl<'a> InferIntRange<'a> for llvm::SMinOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::min_s(&a))]
    }
}

impl<'a> InferIntRange<'a> for llvm::UMaxOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::max_u(&a))]
    }
}

impl<'a> InferIntRange<'a> for llvm::UMinOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if ConstantIntRanges::storage_width(ctx, self.res) == 0 {
            return vec![None];
        }
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::min_u(&a))]
    }
}
