use super::*;

use mlircontext::Attr;

/// Warp synchronous matrix-multiply accumulate using tensor cores.
#[mlir::op(
    "nvvm.wmma.mma",
    format = "$args attr-dict `:` functional-type($args, $res)",
    traits(I32Attr(m, n, k), LLVM_Type(args), LLVM_AnyStruct(res), WmmaMma(m, n, k, eltype_a, eltype_b, args, res))
)]
pub struct WMMAMmaOp {
    #[attr(int = "i32")]
    pub m: Attr,
    #[attr(int = "i32")]
    pub n: Attr,
    #[attr(int = "i32")]
    pub k: Attr,
    #[name = "layoutA"]
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout_a: Attr,
    #[name = "layoutB"]
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout_b: Attr,
    #[name = "eltypeA"]
    #[attr(dialect = "nvvm.mma_type")]
    pub eltype_a: Attr,
    #[name = "eltypeB"]
    #[attr(dialect = "nvvm.mma_type")]
    pub eltype_b: Attr,
    pub args: Vec<ValueId>,
    pub res: Ty,
}
