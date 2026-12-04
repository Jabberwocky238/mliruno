#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.vector.deinterleave2", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector]))]
pub struct vector_deinterleave2<'a> {
    #[slot(vec_ty)]
    pub vec: ValueId,
    pub vec_ty: Type<'a>,
    pub res: Type<'a>,
}
