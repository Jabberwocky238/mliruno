#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.extractelement`: Extract an element from an LLVM vector.
#[mlir::op("llvm.extractelement", format = "$vector `[` $position `:` type($position) `]` attr-dict `:` type($vector)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Integer]))]
pub struct ExtractElementOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(position_ty)]
    pub position: ValueId,
    pub vector_ty: Type<'a>,
    pub position_ty: Type<'a>,
    #[dtype(el = vector_ty)]
    pub res: Type<'a>,
}
