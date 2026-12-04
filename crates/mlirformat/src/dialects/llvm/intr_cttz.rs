#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.cttz", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("is_zero_poison" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }))]
pub struct CountTrailingZerosOp<'a> {
    #[slot(res, name = "in")]
    pub in_: ValueId,
    #[attr(int = "i1")]
    pub is_zero_poison: Attribute<'a>,
    pub res: Type<'a>,
}
