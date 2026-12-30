//! index 方言的整数范围（MLIR `Index/IR/InferIntRangeInterfaceImpls.cpp`）：`index` 可能是 32 位或 64 位，
//! 两种都要成立。

use mlirformat::dialects::arith::IntegerOverflowFlags;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Op, OpId, Ty, Context};
use mlirformat::ApInt;
use mlirformat::dialects::index::{self, IndexCmpPredicate};
use mlircontext::StaticSingleAssignment;

use super::infer::{CmpMode, CmpPred};
use super::{all, by_args, Behaviors, ConstantIntRanges, InferIntRange, INDEX_MAX_WIDTH, INDEX_MIN_WIDTH};

pub(super) fn register(b: &mut Behaviors) {
    by_index::<index::AddOp>(b, CmpMode::Both, |x| ConstantIntRanges::add(x, IntegerOverflowFlags::none));
    by_index::<index::SubOp>(b, CmpMode::Both, |x| ConstantIntRanges::sub(x, IntegerOverflowFlags::none));
    by_index::<index::MulOp>(b, CmpMode::Both, |x| ConstantIntRanges::mul(x, IntegerOverflowFlags::none));
    by_index::<index::DivUOp>(b, CmpMode::Unsigned, ConstantIntRanges::div_u);
    by_index::<index::DivSOp>(b, CmpMode::Signed, ConstantIntRanges::div_s);
    by_index::<index::CeilDivUOp>(b, CmpMode::Unsigned, ConstantIntRanges::ceil_div_u);
    by_index::<index::CeilDivSOp>(b, CmpMode::Signed, ConstantIntRanges::ceil_div_s);
    by_index::<index::FloorDivSOp>(b, CmpMode::Signed, ConstantIntRanges::floor_div_s);
    by_index::<index::RemSOp>(b, CmpMode::Signed, ConstantIntRanges::rem_s);
    by_index::<index::RemUOp>(b, CmpMode::Unsigned, ConstantIntRanges::rem_u);
    by_index::<index::MaxSOp>(b, CmpMode::Signed, ConstantIntRanges::max_s);
    by_index::<index::MaxUOp>(b, CmpMode::Unsigned, ConstantIntRanges::max_u);
    by_index::<index::MinSOp>(b, CmpMode::Signed, ConstantIntRanges::min_s);
    by_index::<index::MinUOp>(b, CmpMode::Unsigned, ConstantIntRanges::min_u);
    by_index::<index::ShlOp>(b, CmpMode::Both, |x| ConstantIntRanges::shl(x, IntegerOverflowFlags::none));
    by_index::<index::ShrSOp>(b, CmpMode::Signed, ConstantIntRanges::shr_s);
    by_index::<index::ShrUOp>(b, CmpMode::Unsigned, ConstantIntRanges::shr_u);
    by_index::<index::AndOp>(b, CmpMode::Unsigned, ConstantIntRanges::and);
    by_index::<index::OrOp>(b, CmpMode::Unsigned, ConstantIntRanges::or);
    by_index::<index::XOrOp>(b, CmpMode::Unsigned, ConstantIntRanges::xor);
    b.op::<index::ConstantOp>().int_range();
    b.op::<index::BoolConstantOp>().int_range();
    b.op::<index::CastSOp>().int_range();
    b.op::<index::CastUOp>().int_range();
    b.op::<index::CmpOp>().int_range();
    b.op::<index::SizeOfOp>().int_range();
}

/// 登记 op `T`：按 64 位与 32 位各用 `f` 推一次（[`ConstantIntRanges::index_op`]）
fn by_index<T: Op + 'static>(b: &mut Behaviors, mode: CmpMode, f: impl Fn(&[ConstantIntRanges]) -> ConstantIntRanges + Send + Sync + 'static) {
    by_args(b, move |_: &T, a| ConstantIntRanges::index_op(&f, a, mode));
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

/// 整数转 index 时，32 位的 index 截断后再扩展的结果也要算上（上游 `inferIndexCast`）
fn index_cast(ctx: &Context, r: ConstantIntRanges, src_ty: Ty, dest_ty: Ty, signed: bool) -> ConstantIntRanges {
    let dest = ConstantIntRanges::storage_width(ctx, dest_ty);
    let storage = r.resize(dest, signed);
    if matches!(ctx.elem(src_ty), Ty::INDEX) {
        return storage;
    }
    storage.union(&r.resize(INDEX_MIN_WIDTH, signed).ext(dest))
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
