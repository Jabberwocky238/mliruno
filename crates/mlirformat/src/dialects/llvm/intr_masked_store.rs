#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.masked.store", format = "$value `,` $data `,` $mask attr-dict `:` type($value) `,` type($mask) `into` qualified(type($data))", ods("alignment" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "nontemporal" = C::Unit), kinds(operands = [K::Vector, K::Any, K::Vector]))]
pub struct MaskedStoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(data_ty)]
    pub data: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attribute<'a>,
    pub nontemporal: bool,
    pub value_ty: Type<'a>,
    pub data_ty: Type<'a>,
    pub mask_ty: Type<'a>,
}
