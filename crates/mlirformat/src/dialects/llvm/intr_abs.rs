#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.abs", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("is_int_min_poison" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }))]
pub struct AbsOp<'a> {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    #[attr(int = "i1")]
    pub is_int_min_poison: Attribute<'a>,
    pub in_ty: Type<'a>,
    pub res: Type<'a>,
}
