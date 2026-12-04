#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.vector.interleave2", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector]))]
pub struct vector_interleave2<'a> {
    #[slot(vec1_ty)]
    pub vec1: ValueId,
    #[slot(vec1_ty)]
    pub vec2: ValueId,
    pub vec1_ty: Type<'a>,
    pub res: Type<'a>,
}
