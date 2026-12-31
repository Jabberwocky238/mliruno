//! linalg 结构化 op 的折叠（上游 `LinalgOps.cpp` 与 yamlgen 命名 op 的 `fold`）：都只是 `memref::foldMemRefCast`，
//! 把源不是无秩的 `memref.cast` 操作数换成 cast 的源。`linalg.map` / `linalg.broadcast` / `linalg.transpose` 没有这条。

use alloc::boxed::Box;
use alloc::vec::Vec;

use mlircontext::{Op, OpId, Attr};
use mlirformat::dialects;
use mlircontext::StaticSingleAssignment;

use super::memref::MemRefCastFold;
use crate::behaviors::{Behaviors, OpRow, RuleRewriter};
use super::{FoldHandler, FoldOutcome, Folded, Folds};

/// 表项：op `T` 的折叠只换掉可并的 `memref.cast` 操作数（原地）
struct CastOperands<T>(core::marker::PhantomData<fn() -> T>);

impl<T: Op + 'static> FoldHandler for CastOperands<T> {
    fn fold_alone(&self, _: &StaticSingleAssignment<'_>, _: OpId) -> Option<Vec<Folded>> {
        None
    }

    fn fold_or_in_place(&self, _: Folds<'_>, rw: &mut RuleRewriter<'_, '_>, op: OpId) -> FoldOutcome {
        let ssa = rw.ssa();
        if !ssa.op(op).is::<T>() {
            return FoldOutcome::None;
        }
        let swaps: Vec<(usize, mlircontext::ValueId)> =
            ssa.op(op).operands().iter().enumerate().filter_map(|(i, &v)| MemRefCastFold { ssa }.source(v).map(|s| (i, s))).collect();
        if swaps.is_empty() {
            return FoldOutcome::None;
        }
        for (i, s) in swaps {
            rw.set_operand(op, i, s);
        }
        FoldOutcome::InPlace
    }

    fn fold_with<'a>(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        None
    }
}

impl<T: Op + 'static> OpRow<'_, T> {
    /// 登记折叠为"吞掉 memref.cast 操作数"
    fn fold_cast_operands(self) -> Self {
        self.set(|r| r.fold = Some(Box::new(CastOperands::<T>(core::marker::PhantomData))))
    }
}

/// linalg 结构化 op 的折叠
pub(super) fn register(b: &mut Behaviors) {
    b.op::<dialects::linalg::Generic>().fold_cast_operands();
    b.op::<dialects::linalg::SoftmaxOp>().fold_cast_operands();
    b.op::<dialects::linalg::Abs>().fold_cast_operands();
    b.op::<dialects::linalg::Add>().fold_cast_operands();
    b.op::<dialects::linalg::BatchMatmul>().fold_cast_operands();
    b.op::<dialects::linalg::BatchMatvec>().fold_cast_operands();
    b.op::<dialects::linalg::BatchMmt4D>().fold_cast_operands();
    b.op::<dialects::linalg::BatchReduceMatmul>().fold_cast_operands();
    b.op::<dialects::linalg::BatchVecmat>().fold_cast_operands();
    b.op::<dialects::linalg::Ceil>().fold_cast_operands();
    b.op::<dialects::linalg::Contract>().fold_cast_operands();
    b.op::<dialects::linalg::Conv1d>().fold_cast_operands();
    b.op::<dialects::linalg::Conv1dNcwFcw>().fold_cast_operands();
    b.op::<dialects::linalg::Conv1dNwcWcf>().fold_cast_operands();
    b.op::<dialects::linalg::Conv2d>().fold_cast_operands();
    b.op::<dialects::linalg::Conv2dNchwFchw>().fold_cast_operands();
    b.op::<dialects::linalg::Conv2dNchwFchwQ>().fold_cast_operands();
    b.op::<dialects::linalg::Conv2dNgchwFgchw>().fold_cast_operands();
    b.op::<dialects::linalg::Conv2dNgchwGfchw>().fold_cast_operands();
    b.op::<dialects::linalg::Conv2dNgchwGfchwQ>().fold_cast_operands();
    b.op::<dialects::linalg::Conv2dNhwcFhwc>().fold_cast_operands();
    b.op::<dialects::linalg::Conv2dNhwcFhwcQ>().fold_cast_operands();
    b.op::<dialects::linalg::Conv2dNhwcHwcf>().fold_cast_operands();
    b.op::<dialects::linalg::Conv2dNhwcHwcfQ>().fold_cast_operands();
    b.op::<dialects::linalg::Conv2dNhwgcGfhwc>().fold_cast_operands();
    b.op::<dialects::linalg::Conv2dNhwgcGfhwcQ>().fold_cast_operands();
    b.op::<dialects::linalg::Conv3d>().fold_cast_operands();
    b.op::<dialects::linalg::Conv3dNcdhwFcdhw>().fold_cast_operands();
    b.op::<dialects::linalg::Conv3dNdhwcDhwcf>().fold_cast_operands();
    b.op::<dialects::linalg::Conv3dNdhwcDhwcfQ>().fold_cast_operands();
    b.op::<dialects::linalg::Copy>().fold_cast_operands();
    b.op::<dialects::linalg::DepthwiseConv1dNcwCw>().fold_cast_operands();
    b.op::<dialects::linalg::DepthwiseConv1dNwcWc>().fold_cast_operands();
    b.op::<dialects::linalg::DepthwiseConv1dNwcWcm>().fold_cast_operands();
    b.op::<dialects::linalg::DepthwiseConv2dNchwChw>().fold_cast_operands();
    b.op::<dialects::linalg::DepthwiseConv2dNhwcHwc>().fold_cast_operands();
    b.op::<dialects::linalg::DepthwiseConv2dNhwcHwcQ>().fold_cast_operands();
    b.op::<dialects::linalg::DepthwiseConv2dNhwcHwcm>().fold_cast_operands();
    b.op::<dialects::linalg::DepthwiseConv2dNhwcHwcmQ>().fold_cast_operands();
    b.op::<dialects::linalg::DepthwiseConv3dNcdhwCdhw>().fold_cast_operands();
    b.op::<dialects::linalg::DepthwiseConv3dNdhwcDhwc>().fold_cast_operands();
    b.op::<dialects::linalg::DepthwiseConv3dNdhwcDhwcm>().fold_cast_operands();
    b.op::<dialects::linalg::Div>().fold_cast_operands();
    b.op::<dialects::linalg::Elementwise>().fold_cast_operands();
    b.op::<dialects::linalg::DivUnsigned>().fold_cast_operands();
    b.op::<dialects::linalg::Dot>().fold_cast_operands();
    b.op::<dialects::linalg::Erf>().fold_cast_operands();
    b.op::<dialects::linalg::Exp>().fold_cast_operands();
    b.op::<dialects::linalg::Fill>().fold_cast_operands();
    b.op::<dialects::linalg::FillRng2d>().fold_cast_operands();
    b.op::<dialects::linalg::Floor>().fold_cast_operands();
    b.op::<dialects::linalg::Log>().fold_cast_operands();
    b.op::<dialects::linalg::Matmul>().fold_cast_operands();
    b.op::<dialects::linalg::Matvec>().fold_cast_operands();
    b.op::<dialects::linalg::Max>().fold_cast_operands();
    b.op::<dialects::linalg::Min>().fold_cast_operands();
    b.op::<dialects::linalg::Mmt4D>().fold_cast_operands();
    b.op::<dialects::linalg::Mul>().fold_cast_operands();
    b.op::<dialects::linalg::Negf>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNchwMax>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNchwSum>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNcwMax>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNcwSum>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNdhwcMax>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNdhwcMin>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNdhwcSum>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNhwcMax>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNhwcMaxUnsigned>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNhwcMin>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNhwcMinUnsigned>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNhwcSum>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNwcMax>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNwcMaxUnsigned>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNwcMin>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNwcMinUnsigned>().fold_cast_operands();
    b.op::<dialects::linalg::PoolingNwcSum>().fold_cast_operands();
    b.op::<dialects::linalg::Powf>().fold_cast_operands();
    b.op::<dialects::linalg::QuantizedBatchMatmul>().fold_cast_operands();
    b.op::<dialects::linalg::QuantizedMatmul>().fold_cast_operands();
    b.op::<dialects::linalg::Reciprocal>().fold_cast_operands();
    b.op::<dialects::linalg::Round>().fold_cast_operands();
    b.op::<dialects::linalg::Rsqrt>().fold_cast_operands();
    b.op::<dialects::linalg::Select>().fold_cast_operands();
    b.op::<dialects::linalg::Sqrt>().fold_cast_operands();
    b.op::<dialects::linalg::Square>().fold_cast_operands();
    b.op::<dialects::linalg::Sub>().fold_cast_operands();
    b.op::<dialects::linalg::Tanh>().fold_cast_operands();
    b.op::<dialects::linalg::Vecmat>().fold_cast_operands();
}
