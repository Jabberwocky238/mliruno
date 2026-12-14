use super::*;

/// Warp synchronous matrix-multiply accumulate using tensor cores.
#[mlir::op(
    "nvvm.wmma.mma",
    format = "$args attr-dict `:` functional-type($args, $res)",
    traits(I32Attr(m, n, k), LLVM_Type(args), LLVM_AnyStruct(res), WmmaMma(m, n, k, eltype_a, eltype_b, args, res))
)]
pub struct WMMAMmaOp {
    #[attr(int = "i32")]
    pub m: Attribute<'static>,
    #[attr(int = "i32")]
    pub n: Attribute<'static>,
    #[attr(int = "i32")]
    pub k: Attribute<'static>,
    #[name = "layoutA"]
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout_a: Attribute<'static>,
    #[name = "layoutB"]
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout_b: Attribute<'static>,
    #[name = "eltypeA"]
    #[attr(dialect = "nvvm.mma_type")]
    pub eltype_a: Attribute<'static>,
    #[name = "eltypeB"]
    #[attr(dialect = "nvvm.mma_type")]
    pub eltype_b: Attribute<'static>,
    pub args: Vec<ValueId>,
    pub res: Type<'static>,
}
