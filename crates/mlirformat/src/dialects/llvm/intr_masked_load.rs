#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.masked.load", format = "$data `,` $mask (`,` $pass_thru^)? attr-dict `:` functional-type($data $mask $pass_thru, $res)", results(res), ods("alignment" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "nontemporal" = C::Unit), kinds(results = [K::Vector]))]
pub struct MaskedLoadOp<'a> {
    #[slot(data_ty)]
    pub data: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(pass_thru_ty)]
    pub pass_thru: Vec<ValueId>,
    #[attr(int = "i32")]
    pub alignment: Attribute<'a>,
    pub nontemporal: bool,
    pub data_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub pass_thru_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}
