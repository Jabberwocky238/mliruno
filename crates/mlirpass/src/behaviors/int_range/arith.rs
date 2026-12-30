//! arith 方言的整数范围（MLIR `Arith/IR/InferIntRangeInterfaceImpls.cpp`）。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AttrData, OpId};
use mlirformat::{ApInt, Const};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::arith::{self, CmpIPredicate};

use super::infer::CmpPred;
use super::{all, narrow_cmp, ConstantIntRanges, Handler, InferIntRange, Table};

pub(super) fn register(t: &mut Table<dyn Handler>) {
    t.add::<arith::AddI>();
    t.add::<arith::SubI>();
    t.add::<arith::MulI>();
    t.add::<arith::DivUI>();
    t.add::<arith::DivSI>();
    t.add::<arith::CeilDivUI>();
    t.add::<arith::CeilDivSI>();
    t.add::<arith::FloorDivSI>();
    t.add::<arith::RemUI>();
    t.add::<arith::RemSI>();
    t.add::<arith::AndI>();
    t.add::<arith::OrI>();
    t.add::<arith::XOrI>();
    t.add::<arith::MaxSI>();
    t.add::<arith::MaxUI>();
    t.add::<arith::MinSI>();
    t.add::<arith::MinUI>();
    t.add::<arith::ShLI>();
    t.add::<arith::ShRUI>();
    t.add::<arith::ShRSI>();
    t.add::<arith::ExtUI>();
    t.add::<arith::ExtSI>();
    t.add::<arith::TruncI>();
    t.add::<arith::IndexCast>();
    t.add::<arith::IndexCastUI>();
    t.add::<arith::CmpI>();
    t.add::<arith::Select>();
    t.add::<arith::Constant>();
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

impl<'a> InferIntRange<'a> for arith::ExtUI {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        vec![args[0].map(|r| r.ext_ui(ConstantIntRanges::storage_width(ctx, self.out)))]
    }
}

impl<'a> InferIntRange<'a> for arith::ExtSI {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        vec![args[0].map(|r| r.ext_si(ConstantIntRanges::storage_width(ctx, self.out)))]
    }
}

impl<'a> InferIntRange<'a> for arith::TruncI {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        vec![args[0].map(|r| r.trunc(ConstantIntRanges::storage_width(ctx, self.out)))]
    }
}

/// 位宽变大时扩展、变小时截断
fn cast(r: ConstantIntRanges, dest: u32, signed: bool) -> ConstantIntRanges {
    match r.width().cmp(&dest) {
        core::cmp::Ordering::Less if signed => r.ext_si(dest),
        core::cmp::Ordering::Less => r.ext_ui(dest),
        core::cmp::Ordering::Greater => r.trunc(dest),
        core::cmp::Ordering::Equal => r,
    }
}

impl<'a> InferIntRange<'a> for arith::IndexCast {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        vec![args[0].map(|r| cast(r, ConstantIntRanges::storage_width(ctx, self.out), true))]
    }
}

impl<'a> InferIntRange<'a> for arith::IndexCastUI {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        vec![args[0].map(|r| cast(r, ConstantIntRanges::storage_width(ctx, self.out), false))]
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

impl<'a> InferIntRange<'a> for arith::AddI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::add(&a, self.overflow_flags))]
    }
}

impl<'a> InferIntRange<'a> for arith::SubI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::sub(&a, self.overflow_flags))]
    }
}

impl<'a> InferIntRange<'a> for arith::MulI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::mul(&a, self.overflow_flags))]
    }
}

impl<'a> InferIntRange<'a> for arith::DivUI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::div_u(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::DivSI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::div_s(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::CeilDivUI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::ceil_div_u(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::CeilDivSI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::ceil_div_s(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::FloorDivSI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::floor_div_s(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::RemUI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::rem_u(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::RemSI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::rem_s(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::AndI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::and(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::OrI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::or(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::XOrI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::xor(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::MaxSI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::max_s(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::MaxUI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::max_u(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::MinSI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::min_s(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::MinUI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::min_u(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::ShLI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::shl(&a, self.overflow_flags))]
    }
}

impl<'a> InferIntRange<'a> for arith::ShRUI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::shr_u(&a))]
    }
}

impl<'a> InferIntRange<'a> for arith::ShRSI {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::shr_s(&a))]
    }
}
