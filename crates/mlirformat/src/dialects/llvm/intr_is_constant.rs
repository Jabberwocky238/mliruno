#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.is.constant", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Integer]))]
pub struct IsConstantOp<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    pub val_ty: Type<'a>,
    #[dtype(is = i1)]
    pub res: Type<'a>,
}
