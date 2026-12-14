use super::*;

/// cooperative matrix store
#[mlir::op(
    "nvvm.stmatrix",
    format = "$ptr `,` $sources attr-dict `:` type(operands)",
    traits(LLVM_PointerInAddressSpace<3>(ptr), I32(sources), StMatrix(sources, layout, shape, elt_type))
)]
pub struct StMatrixOp {
    pub ptr: ValueId,
    pub sources: Vec<ValueId>,
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout: Attribute<'static>,
    #[attr(dialect = "nvvm.ld_st_matrix_shape")]
    pub shape: Attribute<'static>,
    #[name = "eltType"]
    #[attr(dialect = "nvvm.ld_st_matrix_elt_type")]
    pub elt_type: Attribute<'static>,
}
