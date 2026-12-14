use super::*;

/// cooperative matrix load
#[mlir::op(
    "nvvm.ldmatrix",
    format = "$ptr attr-dict `:` functional-type($ptr, $res)",
    traits(I32Attr(num), LLVM_PointerInAddressSpace<3>(ptr), LdMatrix(num, layout, shape, elt_type, res))
)]
pub struct LdMatrixOp {
    pub ptr: ValueId,
    #[attr(int = "i32")]
    pub num: Attribute<'static>,
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout: Attribute<'static>,
    #[attr(dialect = "nvvm.ld_st_matrix_shape")]
    pub shape: Attribute<'static>,
    #[name = "eltType"]
    #[attr(dialect = "nvvm.ld_st_matrix_elt_type")]
    pub elt_type: Attribute<'static>,
    pub res: Type<'static>,
}
