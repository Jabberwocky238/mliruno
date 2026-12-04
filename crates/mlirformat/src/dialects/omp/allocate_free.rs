#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.allocate_free`: free-op paired with allocate directive
///
/// At the end of the scope each list item allocated using allocate directive
/// should be deallocated(using this free operation).
///
/// `allocator` specifies the memory allocator to be used for allocations
/// associated with the construct on which the clause appears.
#[mlir::op("omp.allocate_free", format = "`(` $varList `:` type($varList) `)` oilist( `allocator` `(` $allocator `:` type($allocator) `)` ) attr-dict", traits(AttrSizedOperandSegments))]
pub struct AllocateFreeOp<'a> {
    #[slot(var_list_ty, name = "varList")]
    pub var_list: Vec<ValueId>,
    #[slot(allocator_ty)]
    pub allocator: Vec<ValueId>,
    pub var_list_ty: Vec<Type<'a>>,
    pub allocator_ty: Vec<Type<'a>>,
}
