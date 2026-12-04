#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.is.fpclass", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("bit" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct IsFPClass<'a> {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    #[attr(int = "i32")]
    pub bit: Attribute<'a>,
    pub in_ty: Type<'a>,
    pub res: Type<'a>,
}
