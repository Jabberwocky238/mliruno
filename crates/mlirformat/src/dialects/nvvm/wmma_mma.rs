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
    pub layout_a: MMALayout,
    #[name = "layoutB"]
    pub layout_b: MMALayout,
    #[name = "eltypeA"]
    pub eltype_a: MMATypes,
    #[name = "eltypeB"]
    pub eltype_b: MMATypes,
    pub args: Vec<ValueId>,
    pub res: Ty,
}
