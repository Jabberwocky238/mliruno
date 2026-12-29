//! linalg 结构化 op 的折叠（上游 `LinalgOps.cpp` 与 yamlgen 命名 op 的 `fold`）：都只是 `memref::foldMemRefCast`，
//! 把源不是无秩的 `memref.cast` 操作数换成 cast 的源。`linalg.map` / `linalg.broadcast` / `linalg.transpose` 没有这条。

use alloc::boxed::Box;
use alloc::vec::Vec;

use mlircontext::{Context, Op, OpId, Attr};
use mlirformat::dialects;
use mlircontext::StaticSingleAssignment;

use super::memref::MemRefCastFold;
use super::{FoldHandler, FoldOutcome, FoldTable, Folded};

/// 表项：op `T` 的折叠只换掉可并的 `memref.cast` 操作数（原地）
struct CastOperands<T>(core::marker::PhantomData<fn() -> T>);

impl<T: Op + 'static> FoldHandler for CastOperands<T> {
    fn fold_alone(&self, _: &StaticSingleAssignment<'_>, _: OpId) -> Option<Vec<Folded>> {
        None
    }

    fn fold_or_in_place(&self, _: &FoldTable, _: &Context, ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> FoldOutcome {
        if !ssa.op(op).is::<T>() {
            return FoldOutcome::None;
        }
        let swaps: Vec<(usize, mlircontext::ValueId)> =
            ssa.op(op).operands().iter().enumerate().filter_map(|(i, &v)| MemRefCastFold { ssa }.source(v).map(|s| (i, s))).collect();
        if swaps.is_empty() {
            return FoldOutcome::None;
        }
        for (i, s) in swaps {
            ssa.op_mut(op).set_operand(i, s);
        }
        FoldOutcome::InPlace
    }

    fn fold_with<'a>(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        None
    }
}

impl FoldTable {
    /// 登记 `T` 的折叠为"吞掉 memref.cast 操作数"
    fn cast_operands<T: Op + 'static>(&mut self) -> &mut Self {
        self.folds.push(alloc::format!("{}.{}", <T as Op>::DIALECT, <T as Op>::NAME), Box::new(CastOperands::<T>(core::marker::PhantomData)));
        self
    }

    /// linalg 结构化 op 的折叠
    pub(super) fn linalg(&mut self) -> &mut Self {
        self.cast_operands::<dialects::linalg::Generic>();
        self.cast_operands::<dialects::linalg::SoftmaxOp>();
        self.cast_operands::<dialects::linalg::Abs>();
        self.cast_operands::<dialects::linalg::Add>();
        self.cast_operands::<dialects::linalg::BatchMatmul>();
        self.cast_operands::<dialects::linalg::BatchMatvec>();
        self.cast_operands::<dialects::linalg::BatchMmt4D>();
        self.cast_operands::<dialects::linalg::BatchReduceMatmul>();
        self.cast_operands::<dialects::linalg::BatchVecmat>();
        self.cast_operands::<dialects::linalg::Ceil>();
        self.cast_operands::<dialects::linalg::Contract>();
        self.cast_operands::<dialects::linalg::Conv1d>();
        self.cast_operands::<dialects::linalg::Conv1dNcwFcw>();
        self.cast_operands::<dialects::linalg::Conv1dNwcWcf>();
        self.cast_operands::<dialects::linalg::Conv2d>();
        self.cast_operands::<dialects::linalg::Conv2dNchwFchw>();
        self.cast_operands::<dialects::linalg::Conv2dNchwFchwQ>();
        self.cast_operands::<dialects::linalg::Conv2dNgchwFgchw>();
        self.cast_operands::<dialects::linalg::Conv2dNgchwGfchw>();
        self.cast_operands::<dialects::linalg::Conv2dNgchwGfchwQ>();
        self.cast_operands::<dialects::linalg::Conv2dNhwcFhwc>();
        self.cast_operands::<dialects::linalg::Conv2dNhwcFhwcQ>();
        self.cast_operands::<dialects::linalg::Conv2dNhwcHwcf>();
        self.cast_operands::<dialects::linalg::Conv2dNhwcHwcfQ>();
        self.cast_operands::<dialects::linalg::Conv2dNhwgcGfhwc>();
        self.cast_operands::<dialects::linalg::Conv2dNhwgcGfhwcQ>();
        self.cast_operands::<dialects::linalg::Conv3d>();
        self.cast_operands::<dialects::linalg::Conv3dNcdhwFcdhw>();
        self.cast_operands::<dialects::linalg::Conv3dNdhwcDhwcf>();
        self.cast_operands::<dialects::linalg::Conv3dNdhwcDhwcfQ>();
        self.cast_operands::<dialects::linalg::Copy>();
        self.cast_operands::<dialects::linalg::DepthwiseConv1dNcwCw>();
        self.cast_operands::<dialects::linalg::DepthwiseConv1dNwcWc>();
        self.cast_operands::<dialects::linalg::DepthwiseConv1dNwcWcm>();
        self.cast_operands::<dialects::linalg::DepthwiseConv2dNchwChw>();
        self.cast_operands::<dialects::linalg::DepthwiseConv2dNhwcHwc>();
        self.cast_operands::<dialects::linalg::DepthwiseConv2dNhwcHwcQ>();
        self.cast_operands::<dialects::linalg::DepthwiseConv2dNhwcHwcm>();
        self.cast_operands::<dialects::linalg::DepthwiseConv2dNhwcHwcmQ>();
        self.cast_operands::<dialects::linalg::DepthwiseConv3dNcdhwCdhw>();
        self.cast_operands::<dialects::linalg::DepthwiseConv3dNdhwcDhwc>();
        self.cast_operands::<dialects::linalg::DepthwiseConv3dNdhwcDhwcm>();
        self.cast_operands::<dialects::linalg::Div>();
        self.cast_operands::<dialects::linalg::Elementwise>();
        self.cast_operands::<dialects::linalg::DivUnsigned>();
        self.cast_operands::<dialects::linalg::Dot>();
        self.cast_operands::<dialects::linalg::Erf>();
        self.cast_operands::<dialects::linalg::Exp>();
        self.cast_operands::<dialects::linalg::Fill>();
        self.cast_operands::<dialects::linalg::FillRng2d>();
        self.cast_operands::<dialects::linalg::Floor>();
        self.cast_operands::<dialects::linalg::Log>();
        self.cast_operands::<dialects::linalg::Matmul>();
        self.cast_operands::<dialects::linalg::Matvec>();
        self.cast_operands::<dialects::linalg::Max>();
        self.cast_operands::<dialects::linalg::Min>();
        self.cast_operands::<dialects::linalg::Mmt4D>();
        self.cast_operands::<dialects::linalg::Mul>();
        self.cast_operands::<dialects::linalg::Negf>();
        self.cast_operands::<dialects::linalg::PoolingNchwMax>();
        self.cast_operands::<dialects::linalg::PoolingNchwSum>();
        self.cast_operands::<dialects::linalg::PoolingNcwMax>();
        self.cast_operands::<dialects::linalg::PoolingNcwSum>();
        self.cast_operands::<dialects::linalg::PoolingNdhwcMax>();
        self.cast_operands::<dialects::linalg::PoolingNdhwcMin>();
        self.cast_operands::<dialects::linalg::PoolingNdhwcSum>();
        self.cast_operands::<dialects::linalg::PoolingNhwcMax>();
        self.cast_operands::<dialects::linalg::PoolingNhwcMaxUnsigned>();
        self.cast_operands::<dialects::linalg::PoolingNhwcMin>();
        self.cast_operands::<dialects::linalg::PoolingNhwcMinUnsigned>();
        self.cast_operands::<dialects::linalg::PoolingNhwcSum>();
        self.cast_operands::<dialects::linalg::PoolingNwcMax>();
        self.cast_operands::<dialects::linalg::PoolingNwcMaxUnsigned>();
        self.cast_operands::<dialects::linalg::PoolingNwcMin>();
        self.cast_operands::<dialects::linalg::PoolingNwcMinUnsigned>();
        self.cast_operands::<dialects::linalg::PoolingNwcSum>();
        self.cast_operands::<dialects::linalg::Powf>();
        self.cast_operands::<dialects::linalg::QuantizedBatchMatmul>();
        self.cast_operands::<dialects::linalg::QuantizedMatmul>();
        self.cast_operands::<dialects::linalg::Reciprocal>();
        self.cast_operands::<dialects::linalg::Round>();
        self.cast_operands::<dialects::linalg::Rsqrt>();
        self.cast_operands::<dialects::linalg::Select>();
        self.cast_operands::<dialects::linalg::Sqrt>();
        self.cast_operands::<dialects::linalg::Square>();
        self.cast_operands::<dialects::linalg::Sub>();
        self.cast_operands::<dialects::linalg::Tanh>();
        self.cast_operands::<dialects::linalg::Vecmat>();
        self
    }
}
