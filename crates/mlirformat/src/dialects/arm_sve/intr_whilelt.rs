#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sve.intr.whilelt", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Integer, K::Integer]))]
pub struct WhileLTIntrOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(n_ty)]
    pub n: ValueId,
    #[dtype(is = i64)]
    pub base_ty: Type<'a>,
    #[dtype(is = i64)]
    pub n_ty: Type<'a>,
    pub res: Type<'a>,
}
