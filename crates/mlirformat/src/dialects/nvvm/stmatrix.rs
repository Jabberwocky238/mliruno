#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.stmatrix`: cooperative matrix store
///
/// Collectively store one or more matrices across all threads in a warp to the
/// location indicated by the address operand $ptr in shared memory.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#warp-level-matrix-store-instruction-stmatrix)
#[mlir::op("nvvm.stmatrix", format = "$ptr `,` $sources attr-dict `:` type($ptr, $sources)", ods("layout" = C::DialectCases("nvvm.mma_layout", Pick::OneOf(&["row", "col"])), "eltType" = C::DialectCases("nvvm.ld_st_matrix_elt_type", Pick::OneOf(&["b16", "b8", "b8x16.b6x16_p32", "b8x16.b4x16_p64"]))))]
pub struct StMatrixOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(sources_ty)]
    pub sources: Vec<ValueId>,
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout: Attribute<'a>,
    #[attr(dialect = "nvvm.ld_st_matrix_shape")]
    pub shape: Attribute<'a>,
    #[attr(name = "eltType", dialect = "nvvm.ld_st_matrix_elt_type")]
    pub elt_type: Attribute<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub sources_ty: Type<'a>,
}
