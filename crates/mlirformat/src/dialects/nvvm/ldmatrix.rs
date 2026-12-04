#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.ldmatrix`: cooperative matrix load
#[mlir::op("nvvm.ldmatrix", format = "$ptr attr-dict `:` functional-type($ptr, $res)", results(res))]
pub struct LdMatrixOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(int = "i32")]
    pub num: Attribute<'a>,
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout: Attribute<'a>,
    #[attr(dialect = "nvvm.ld_st_matrix_shape")]
    pub shape: Attribute<'a>,
    #[attr(name = "eltType", dialect = "nvvm.ld_st_matrix_elt_type")]
    pub elt_type: Attribute<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    pub res: Type<'a>,
}
