#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.vector.reduce.smin", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultElementType), effects(), kinds(operands = [K::Vector]))]
pub struct vector_reduce_smin<'a> {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    pub in_ty: Type<'a>,
    pub res: Type<'a>,
}
