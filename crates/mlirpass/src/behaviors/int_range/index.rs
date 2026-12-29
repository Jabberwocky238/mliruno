//! index 方言的整数范围（MLIR `Index/IR/InferIntRangeInterfaceImpls.cpp`）：`index` 可能是 32 位或 64 位，
//! 两种都要成立。

use mlirformat::dialects::arith::IntegerOverflowFlags;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, TypeData, Context};
use mlirformat::ApInt;
use mlirformat::dialects::index::{self, IndexCmpPredicate};
use mlircontext::StaticSingleAssignment;

use super::infer::{CmpMode, CmpPred};
use super::{all, ConstantIntRanges, Handler, InferIntRange, Table, INDEX_MAX_WIDTH, INDEX_MIN_WIDTH};

pub(super) fn register(t: &mut Table<dyn Handler>) {
    t.add::<index::AddOp>();
    t.add::<index::SubOp>();
    t.add::<index::MulOp>();
    t.add::<index::DivUOp>();
    t.add::<index::DivSOp>();
    t.add::<index::CeilDivUOp>();
    t.add::<index::CeilDivSOp>();
    t.add::<index::FloorDivSOp>();
    t.add::<index::RemSOp>();
    t.add::<index::RemUOp>();
    t.add::<index::MaxSOp>();
    t.add::<index::MaxUOp>();
    t.add::<index::MinSOp>();
    t.add::<index::MinUOp>();
    t.add::<index::ShlOp>();
    t.add::<index::ShrSOp>();
    t.add::<index::ShrUOp>();
    t.add::<index::AndOp>();
    t.add::<index::OrOp>();
    t.add::<index::XOrOp>();
    t.add::<index::ConstantOp>();
    t.add::<index::BoolConstantOp>();
    t.add::<index::CastSOp>();
    t.add::<index::CastUOp>();
    t.add::<index::CmpOp>();
    t.add::<index::SizeOfOp>();
}

impl From<IndexCmpPredicate> for CmpPred {
    fn from(p: IndexCmpPredicate) -> Self {
        match p {
            IndexCmpPredicate::eq => Self::Eq,
            IndexCmpPredicate::ne => Self::Ne,
            IndexCmpPredicate::slt => Self::Slt,
            IndexCmpPredicate::sle => Self::Sle,
            IndexCmpPredicate::sgt => Self::Sgt,
            IndexCmpPredicate::sge => Self::Sge,
            IndexCmpPredicate::ult => Self::Ult,
            IndexCmpPredicate::ule => Self::Ule,
            IndexCmpPredicate::ugt => Self::Ugt,
            IndexCmpPredicate::uge => Self::Uge,
        }
    }
}

impl<'a> InferIntRange<'a> for index::ConstantOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        vec![ApInt::of_attr(ctx, self.value, ctx.int(INDEX_MAX_WIDTH)).map(ConstantIntRanges::constant)]
    }
}

impl<'a> InferIntRange<'a> for index::BoolConstantOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        let b = ctx.attr_data(self.value).as_bool() == Some(true);
        vec![Some(ConstantIntRanges::constant(ApInt::new(1, i128::from(b))))]
    }
}

/// 位宽变大时扩展、变小时截断（上游 `makeLikeDest`）
fn like_dest(r: ConstantIntRanges, src: u32, dest: u32, signed: bool) -> ConstantIntRanges {
    match src.cmp(&dest) {
        core::cmp::Ordering::Less if signed => r.ext_si(dest),
        core::cmp::Ordering::Less => r.ext_ui(dest),
        core::cmp::Ordering::Greater => r.trunc(dest),
        core::cmp::Ordering::Equal => r,
    }
}

/// 整数转 index 时，32 位的 index 截断后再扩展的结果也要算上（上游 `inferIndexCast`）
fn index_cast(ctx: &Context, r: ConstantIntRanges, src_ty: Ty, dest_ty: Ty, signed: bool) -> ConstantIntRanges {
    let src = ConstantIntRanges::storage_width(ctx, src_ty);
    let dest = ConstantIntRanges::storage_width(ctx, dest_ty);
    if matches!(ctx.elem(src_ty), Ty::INDEX) {
        return like_dest(r, src, dest, signed);
    }
    let storage = like_dest(r, src, dest, signed);
    let min = like_dest(r, src, INDEX_MIN_WIDTH, signed).ext(dest);
    storage.union(&min)
}

impl<'a> InferIntRange<'a> for index::CastSOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        vec![args[0].map(|r| index_cast(ctx, r, ssa.value(self.input).ty(), self.output, true))]
    }
}

impl<'a> InferIntRange<'a> for index::CastUOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        vec![args[0].map(|r| index_cast(ctx, r, ssa.value(self.input).ty(), self.output, false))]
    }
}

/// 64 位与 32 位都定得下来且一致时才给出结果
impl<'a> InferIntRange<'a> for index::CmpOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        let pred: CmpPred = self.pred.into();
        let t64 = ConstantIntRanges::evaluate(pred, &a[0], &a[1]);
        let t32 = ConstantIntRanges::evaluate(pred, &a[0].trunc(INDEX_MIN_WIDTH), &a[1].trunc(INDEX_MIN_WIDTH));
        vec![Some(ConstantIntRanges::of_truth(if t64 == t32 { t64 } else { None }))]
    }
}

impl<'a> InferIntRange<'a> for index::SizeOfOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let ctx = ssa.ctx();
        let w = ConstantIntRanges::storage_width(ctx, self.result);
        vec![Some(ConstantIntRanges::from_unsigned(ApInt::new(w, i128::from(INDEX_MIN_WIDTH)), ApInt::new(w, i128::from(INDEX_MAX_WIDTH))))]
    }
}

impl<'a> InferIntRange<'a> for index::AddOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::add(x, IntegerOverflowFlags::none), &a, CmpMode::Both))]
    }
}

impl<'a> InferIntRange<'a> for index::SubOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::sub(x, IntegerOverflowFlags::none), &a, CmpMode::Both))]
    }
}

impl<'a> InferIntRange<'a> for index::MulOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::mul(x, IntegerOverflowFlags::none), &a, CmpMode::Both))]
    }
}

impl<'a> InferIntRange<'a> for index::DivUOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::div_u(x), &a, CmpMode::Unsigned))]
    }
}

impl<'a> InferIntRange<'a> for index::DivSOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::div_s(x), &a, CmpMode::Signed))]
    }
}

impl<'a> InferIntRange<'a> for index::CeilDivUOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::ceil_div_u(x), &a, CmpMode::Unsigned))]
    }
}

impl<'a> InferIntRange<'a> for index::CeilDivSOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::ceil_div_s(x), &a, CmpMode::Signed))]
    }
}

impl<'a> InferIntRange<'a> for index::FloorDivSOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::floor_div_s(x), &a, CmpMode::Signed))]
    }
}

impl<'a> InferIntRange<'a> for index::RemSOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::rem_s(x), &a, CmpMode::Signed))]
    }
}

impl<'a> InferIntRange<'a> for index::RemUOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::rem_u(x), &a, CmpMode::Unsigned))]
    }
}

impl<'a> InferIntRange<'a> for index::MaxSOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::max_s(x), &a, CmpMode::Signed))]
    }
}

impl<'a> InferIntRange<'a> for index::MaxUOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::max_u(x), &a, CmpMode::Unsigned))]
    }
}

impl<'a> InferIntRange<'a> for index::MinSOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::min_s(x), &a, CmpMode::Signed))]
    }
}

impl<'a> InferIntRange<'a> for index::MinUOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::min_u(x), &a, CmpMode::Unsigned))]
    }
}

impl<'a> InferIntRange<'a> for index::ShlOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::shl(x, IntegerOverflowFlags::none), &a, CmpMode::Both))]
    }
}

impl<'a> InferIntRange<'a> for index::ShrSOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::shr_s(x), &a, CmpMode::Signed))]
    }
}

impl<'a> InferIntRange<'a> for index::ShrUOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::shr_u(x), &a, CmpMode::Unsigned))]
    }
}

impl<'a> InferIntRange<'a> for index::AndOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::and(x), &a, CmpMode::Unsigned))]
    }
}

impl<'a> InferIntRange<'a> for index::OrOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::or(x), &a, CmpMode::Unsigned))]
    }
}

impl<'a> InferIntRange<'a> for index::XOrOp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let Some(a) = all(args) else { return vec![None] };
        vec![Some(ConstantIntRanges::index_op(|x| ConstantIntRanges::xor(x), &a, CmpMode::Unsigned))]
    }
}
