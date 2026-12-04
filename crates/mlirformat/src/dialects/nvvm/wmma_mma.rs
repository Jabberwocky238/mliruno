#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.wmma.mma`: Warp synchronous matrix-multiply accumulate using tensor cores.
#[mlir::op("nvvm.wmma.mma", format = "$args attr-dict `:` functional-type($args, $res)", results(res))]
pub struct WMMAMmaOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[attr(int = "i32")]
    pub m: Attribute<'a>,
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
    #[attr(int = "i32")]
    pub k: Attribute<'a>,
    #[attr(name = "layoutA", dialect = "nvvm.mma_layout")]
    pub layout_a: Attribute<'a>,
    #[attr(name = "layoutB", dialect = "nvvm.mma_layout")]
    pub layout_b: Attribute<'a>,
    #[attr(name = "eltypeA", dialect = "nvvm.mma_type")]
    pub eltype_a: Attribute<'a>,
    #[attr(name = "eltypeB", dialect = "nvvm.mma_type")]
    pub eltype_b: Attribute<'a>,
    pub args_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}
