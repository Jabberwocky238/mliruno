use super::*;

/// Warp-level matrix transpose
#[mlir::op(
    "nvvm.movmatrix",
    format = "$src attr-dict `:` type($src)",
    traits(I32(src, dst), MovMatrix(shape, layout, elt_type))
)]
pub struct MovMatrixOp {
    pub src: ValueId,
    pub shape: LdStMatrixShape,
    #[attr(default = "col")]
    pub layout: Option<MMALayout>,
    #[name = "eltType"]
    pub elt_type: LdStMatrixEltType,
    #[dtype(is = i32)]
    pub dst: Ty,
}
