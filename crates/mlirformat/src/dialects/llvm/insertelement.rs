#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.insertelement`: Insert an element into an LLVM vector.
#[mlir::op("llvm.insertelement", format = "$value `,` $vector `[` $position `:` type($position) `]` attr-dict `:` type($vector)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Any, K::Integer], results = [K::Vector]))]
pub struct InsertElementOp<'a> {
    #[slot(res)]
    pub vector: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(position_ty)]
    pub position: ValueId,
    #[dtype(el = res)]
    pub value_ty: Type<'a>,
    pub position_ty: Type<'a>,
    pub res: Type<'a>,
}
