//! arith 方言的整数范围（MLIR `Arith/IR/InferIntRangeInterfaceImpls.cpp`）。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AttrData, OpId};
use mlirformat::{ApInt, Const};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::arith::{self, CmpIPredicate};

use super::infer::CmpPred;
use super::{all, by_args, by_cast, narrow_cmp, Behaviors, ConstantIntRanges, InferIntRange};

pub(super) fn register(b: &mut Behaviors) {
    by_args(b, |o: &arith::AddI, a| ConstantIntRanges::add(a, o.overflow_flags));
    by_args(b, |o: &arith::SubI, a| ConstantIntRanges::sub(a, o.overflow_flags));
    by_args(b, |o: &arith::MulI, a| ConstantIntRanges::mul(a, o.overflow_flags));
    by_args(b, |_: &arith::DivUI, a| ConstantIntRanges::div_u(a));
    by_args(b, |_: &arith::DivSI, a| ConstantIntRanges::div_s(a));
    by_args(b, |_: &arith::CeilDivUI, a| ConstantIntRanges::ceil_div_u(a));
    by_args(b, |_: &arith::CeilDivSI, a| ConstantIntRanges::ceil_div_s(a));
    by_args(b, |_: &arith::FloorDivSI, a| ConstantIntRanges::floor_div_s(a));
    by_args(b, |_: &arith::RemUI, a| ConstantIntRanges::rem_u(a));
    by_args(b, |_: &arith::RemSI, a| ConstantIntRanges::rem_s(a));
    by_args(b, |_: &arith::AndI, a| ConstantIntRanges::and(a));
    by_args(b, |_: &arith::OrI, a| ConstantIntRanges::or(a));
    by_args(b, |_: &arith::XOrI, a| ConstantIntRanges::xor(a));
    by_args(b, |_: &arith::MaxSI, a| ConstantIntRanges::max_s(a));
    by_args(b, |_: &arith::MaxUI, a| ConstantIntRanges::max_u(a));
    by_args(b, |_: &arith::MinSI, a| ConstantIntRanges::min_s(a));
    by_args(b, |_: &arith::MinUI, a| ConstantIntRanges::min_u(a));
    by_args(b, |o: &arith::ShLI, a| ConstantIntRanges::shl(a, o.overflow_flags));
    by_args(b, |_: &arith::ShRUI, a| ConstantIntRanges::shr_u(a));
    by_args(b, |_: &arith::ShRSI, a| ConstantIntRanges::shr_s(a));
    by_cast::<arith::ExtUI>(b, ConstantIntRanges::ext_ui);
    by_cast::<arith::ExtSI>(b, ConstantIntRanges::ext_si);
    by_cast::<arith::TruncI>(b, ConstantIntRanges::trunc);
    by_cast::<arith::IndexCast>(b, |r, w| r.resize(w, true));
    by_cast::<arith::IndexCastUI>(b, |r, w| r.resize(w, false));
    b.op::<arith::CmpI>().int_range();
    b.op::<arith::Select>().int_range();
    b.op::<arith::Constant>().int_range();
}

impl From<CmpIPredicate> for CmpPred {
    fn from(p: CmpIPredicate) -> Self {
        match p {
            CmpIPredicate::eq => Self::Eq,
            CmpIPredicate::ne => Self::Ne,
            CmpIPredicate::slt => Self::Slt,
            CmpIPredicate::sle => Self::Sle,
            CmpIPredicate::sgt => Self::Sgt,
            CmpIPredicate::sge => Self::Sge,
            CmpIPredicate::ult => Self::Ult,
            CmpIPredicate::ule => Self::Ule,
            CmpIPredicate::ugt => Self::Ugt,
            CmpIPredicate::uge => Self::Uge,
        }
    }
}

/// 常量：标量取它的值，整数 dense 取各元素的并
impl<'a> InferIntRange<'a> for arith::Constant {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        let w = ConstantIntRanges::storage_width(ctx, self.result);
        if w == 0 {
            return vec![None];
        }
        let r = match ctx.attr_data(self.value) {
            AttrData::Bool(b) => Some(ConstantIntRanges::constant(ApInt::new(1, i128::from(*b)))),
            AttrData::Int { .. } | AttrData::WideInt { .. } => ApInt::of_attr(ctx, self.value, ctx.int(w)).map(ConstantIntRanges::constant),
            _ => Const::elements(ctx, self.value).and_then(|c| {
                let n = if c.is_splat() { 1 } else { c.values.len() };
                let mut out: Option<ConstantIntRanges> = None;
                for i in 0..n {
                    let k = ConstantIntRanges::constant(c.at(i).int()?);
                    out = Some(out.map_or(k, |o| o.union(&k)));
                }
                out
            }),
        };
        vec![r.filter(|r| r.width() == w)]
    }
}

impl<'a> InferIntRange<'a> for arith::CmpI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::of_truth(ConstantIntRanges::evaluate(self.predicate.into(), &a[0], &a[1])))]
    }

    fn narrow(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>], truth: bool) -> Vec<Option<ConstantIntRanges>> {
        narrow_cmp(self.predicate.into(), args, truth)
    }
}

/// 条件已知时取那一边；否则两边的并（有一边还不知道时取整个范围）
impl<'a> InferIntRange<'a> for arith::Select {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        if let Some(c) = args[0].and_then(|r| r.constant_value()) {
            return vec![if c.is_zero() { args[2] } else { args[1] }];
        }
        match (args[1], args[2]) {
            (Some(t), Some(f)) => vec![Some(t.union(&f))],
            _ => {
                let w = ConstantIntRanges::storage_width(ctx, ssa.value(ssa.op(op).results()[0]).ty());
                vec![(w > 0).then(|| ConstantIntRanges::max_range(w))]
            }
        }
    }
}
