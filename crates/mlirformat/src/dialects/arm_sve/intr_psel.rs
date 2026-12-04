#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sve.intr.psel", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector, K::Integer]))]
pub struct PselIntrOp<'a> {
    #[slot(p1_ty)]
    pub p1: ValueId,
    #[slot(p2_ty)]
    pub p2: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub p1_ty: Type<'a>,
    pub p2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub index_ty: Type<'a>,
    pub res: Type<'a>,
}
