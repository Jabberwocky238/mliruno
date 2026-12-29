use super::*;

use mlircontext::Attr;

/// Warp-level matrix transpose
#[mlir::op(
    "nvvm.movmatrix",
    format = "$src attr-dict `:` type($src)",
    traits(I32(src, dst), MovMatrix(shape, layout, elt_type))
)]
pub struct MovMatrixOp {
    pub src: ValueId,
    #[attr(dialect = "nvvm.ld_st_matrix_shape")]
    pub shape: Attr,
    #[attr(dialect = "nvvm.mma_layout", default = "<col>")]
    pub layout: Option<Attr>,
    #[name = "eltType"]
    #[attr(dialect = "nvvm.ld_st_matrix_elt_type")]
    pub elt_type: Attr,
    #[dtype(is = i32)]
    pub dst: Ty,
}
