use super::*;

use mlircontext::Attr;

/// cooperative matrix load
#[mlir::op(
    "nvvm.ldmatrix",
    format = "$ptr attr-dict `:` functional-type($ptr, $res)",
    traits(I32Attr(num), LLVM_PointerInAddressSpace<3>(ptr), NvvmLdMatrix(num, layout, shape, elt_type, res))
)]
pub struct LdMatrixOp {
    pub ptr: ValueId,
    #[attr(int = "i32")]
    pub num: Attr,
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout: Attr,
    #[attr(dialect = "nvvm.ld_st_matrix_shape")]
    pub shape: Attr,
    #[name = "eltType"]
    #[attr(dialect = "nvvm.ld_st_matrix_elt_type")]
    pub elt_type: Attr,
    pub res: Ty,
}
