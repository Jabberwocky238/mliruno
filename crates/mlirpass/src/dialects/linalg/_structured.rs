//! The named structured ops of linalg (OpDSL): each folds the memref casts of its operands
//! (upstream `foldMemRefCast` in each op's `fold`)

use mlircontext::{OpId, SSA};
use mlirformat::linalg;

use super::_canonicalize::{Folder, LinalgFold, LinalgRegistry};
use crate::rewrite::{Fold, FoldResult, Operands};

/// The Fold of each named structured op: plain impls, one per op of the list
macro_rules! structured_folds {
    ($($op:ident),+ $(,)?) => {$(
        impl<'a, O: LinalgRegistry<'a>> Fold<'a, O> for linalg::$op<'a> {
            fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
                Folder { b: ssa, op, c }.fold(LinalgFold::Structured)
            }
        }
    )+};
}

structured_folds!(
    Abs,
    Add,
    BatchMatmul,
    BatchMatvec,
    BatchMmt4d,
    BatchReduceMatmul,
    BatchVecmat,
    Ceil,
    Contract,
    Conv1dNcwFcw,
    Conv1dNwcWcf,
    Conv1d,
    Conv2dNchwFchw,
    Conv2dNchwFchwQ,
    Conv2dNgchwFgchw,
    Conv2dNgchwGfchw,
    Conv2dNgchwGfchwQ,
    Conv2dNhwcFhwc,
    Conv2dNhwcFhwcQ,
    Conv2dNhwcHwcf,
    Conv2dNhwcHwcfQ,
    Conv2dNhwgcGfhwc,
    Conv2dNhwgcGfhwcQ,
    Conv2d,
    Conv3dNcdhwFcdhw,
    Conv3dNdhwcDhwcf,
    Conv3dNdhwcDhwcfQ,
    Conv3d,
    DepthwiseConv1dNcwCw,
    DepthwiseConv1dNwcWc,
    DepthwiseConv1dNwcWcm,
    DepthwiseConv2dNchwChw,
    DepthwiseConv2dNhwcHwc,
    DepthwiseConv2dNhwcHwcQ,
    DepthwiseConv2dNhwcHwcm,
    DepthwiseConv2dNhwcHwcmQ,
    DepthwiseConv3dNcdhwCdhw,
    DepthwiseConv3dNdhwcDhwc,
    DepthwiseConv3dNdhwcDhwcm,
    Div,
    DivUnsigned,
    Dot,
    Elementwise,
    Erf,
    Exp,
    FillRng2d,
    Floor,
    Log,
    Matmul,
    Matvec,
    Max,
    Min,
    Mmt4d,
    Mul,
    Negf,
    PoolingNchwMax,
    PoolingNchwSum,
    PoolingNcwMax,
    PoolingNcwSum,
    PoolingNdhwcMax,
    PoolingNdhwcMin,
    PoolingNdhwcSum,
    PoolingNhwcMax,
    PoolingNhwcMaxUnsigned,
    PoolingNhwcMin,
    PoolingNhwcMinUnsigned,
    PoolingNhwcSum,
    PoolingNwcMax,
    PoolingNwcMaxUnsigned,
    PoolingNwcMin,
    PoolingNwcMinUnsigned,
    PoolingNwcSum,
    Powf,
    QuantizedBatchMatmul,
    QuantizedMatmul,
    Reciprocal,
    Round,
    Rsqrt,
    Select,
    Sqrt,
    Square,
    Sub,
    Tanh,
    Vecmat,
);

/// The named structured ops, a type list of their folds
/// Every linalg op that folds (the ops of their own files, then the named ops), a type list
pub(super) type LinalgFolds<'a> = (linalg::Transpose<'a>, (linalg::IndexOp<'a>, (linalg::PackOp<'a>, (linalg::UnPackOp<'a>, (linalg::SoftmaxOp<'a>, (linalg::Copy<'a>, (linalg::Fill<'a>, (linalg::Generic<'a>, (linalg::Abs<'a>, (linalg::Add<'a>, (linalg::BatchMatmul<'a>, (linalg::BatchMatvec<'a>, (linalg::BatchMmt4d<'a>, (linalg::BatchReduceMatmul<'a>, (linalg::BatchVecmat<'a>, (linalg::Ceil<'a>, (linalg::Contract<'a>, (linalg::Conv1dNcwFcw<'a>, (linalg::Conv1dNwcWcf<'a>, (linalg::Conv1d<'a>, (linalg::Conv2dNchwFchw<'a>, (linalg::Conv2dNchwFchwQ<'a>, (linalg::Conv2dNgchwFgchw<'a>, (linalg::Conv2dNgchwGfchw<'a>, (linalg::Conv2dNgchwGfchwQ<'a>, (linalg::Conv2dNhwcFhwc<'a>, (linalg::Conv2dNhwcFhwcQ<'a>, (linalg::Conv2dNhwcHwcf<'a>, (linalg::Conv2dNhwcHwcfQ<'a>, (linalg::Conv2dNhwgcGfhwc<'a>, (linalg::Conv2dNhwgcGfhwcQ<'a>, (linalg::Conv2d<'a>, (linalg::Conv3dNcdhwFcdhw<'a>, (linalg::Conv3dNdhwcDhwcf<'a>, (linalg::Conv3dNdhwcDhwcfQ<'a>, (linalg::Conv3d<'a>, (linalg::DepthwiseConv1dNcwCw<'a>, (linalg::DepthwiseConv1dNwcWc<'a>, (linalg::DepthwiseConv1dNwcWcm<'a>, (linalg::DepthwiseConv2dNchwChw<'a>, (linalg::DepthwiseConv2dNhwcHwc<'a>, (linalg::DepthwiseConv2dNhwcHwcQ<'a>, (linalg::DepthwiseConv2dNhwcHwcm<'a>, (linalg::DepthwiseConv2dNhwcHwcmQ<'a>, (linalg::DepthwiseConv3dNcdhwCdhw<'a>, (linalg::DepthwiseConv3dNdhwcDhwc<'a>, (linalg::DepthwiseConv3dNdhwcDhwcm<'a>, (linalg::Div<'a>, (linalg::DivUnsigned<'a>, (linalg::Dot<'a>, (linalg::Elementwise<'a>, (linalg::Erf<'a>, (linalg::Exp<'a>, (linalg::FillRng2d<'a>, (linalg::Floor<'a>, (linalg::Log<'a>, (linalg::Matmul<'a>, (linalg::Matvec<'a>, (linalg::Max<'a>, (linalg::Min<'a>, (linalg::Mmt4d<'a>, (linalg::Mul<'a>, (linalg::Negf<'a>, (linalg::PoolingNchwMax<'a>, (linalg::PoolingNchwSum<'a>, (linalg::PoolingNcwMax<'a>, (linalg::PoolingNcwSum<'a>, (linalg::PoolingNdhwcMax<'a>, (linalg::PoolingNdhwcMin<'a>, (linalg::PoolingNdhwcSum<'a>, (linalg::PoolingNhwcMax<'a>, (linalg::PoolingNhwcMaxUnsigned<'a>, (linalg::PoolingNhwcMin<'a>, (linalg::PoolingNhwcMinUnsigned<'a>, (linalg::PoolingNhwcSum<'a>, (linalg::PoolingNwcMax<'a>, (linalg::PoolingNwcMaxUnsigned<'a>, (linalg::PoolingNwcMin<'a>, (linalg::PoolingNwcMinUnsigned<'a>, (linalg::PoolingNwcSum<'a>, (linalg::Powf<'a>, (linalg::QuantizedBatchMatmul<'a>, (linalg::QuantizedMatmul<'a>, (linalg::Reciprocal<'a>, (linalg::Round<'a>, (linalg::Rsqrt<'a>, (linalg::Select<'a>, (linalg::Sqrt<'a>, (linalg::Square<'a>, (linalg::Sub<'a>, (linalg::Tanh<'a>, (linalg::Vecmat<'a>, ()))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));
